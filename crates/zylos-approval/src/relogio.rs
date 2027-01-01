use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::SqlitePool;

/// Diferença máxima tolerada antes de emitir aviso de retrocesso.
pub const TOLERANCIA_SEGUNDOS: i64 = 120;

/// SQL para garantir que a tabela de marca exista.
pub const CRIAR_TABELA: &str =
    "CREATE TABLE IF NOT EXISTS relogio_marca (id INTEGER PRIMARY KEY CHECK (id = 1), maior_visto TEXT NOT NULL)";

/// Representa um retrocesso detectado no relógio do sistema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retrocesso {
    pub relogio: DateTime<Utc>,
    pub maior_visto: DateTime<Utc>,
}

impl Retrocesso {
    /// Quantos segundos o relógio está atrás da maior marca já vista.
    pub fn segundos(&self) -> i64 {
        self.maior_visto
            .signed_duration_since(self.relogio)
            .num_seconds()
    }
}

/// Decide qual instante usar: o relógio atual ou a maior marca já registrada.
///
/// - Sem marca prévia ou relógio à frente: devolve o relógio, sem aviso.
/// - Relógio atrás por mais que a tolerância: devolve a marca e avisa.
/// - Relógio atrás dentro da tolerância: devolve a marca, sem aviso.
pub fn decidir_tempo(
    relogio: DateTime<Utc>,
    maior_visto: Option<DateTime<Utc>>,
) -> (DateTime<Utc>, Option<Retrocesso>) {
    let Some(marca) = maior_visto else {
        return (relogio, None);
    };

    if relogio >= marca {
        return (relogio, None);
    }

    let diff = marca.signed_duration_since(relogio).num_seconds();
    if diff > TOLERANCIA_SEGUNDOS {
        (
            marca,
            Some(Retrocesso {
                relogio,
                maior_visto: marca,
            }),
        )
    } else {
        (marca, None)
    }
}

/// Formata um instante em texto comparável lexicograficamente.
fn formatar(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

/// Lê a marca persistida, decide o tempo confiável e grava o resultado.
///
/// Se a marca no banco estiver ilegível, trata como ausente.
pub async fn agora_confiavel(
    pool: &SqlitePool,
    relogio: DateTime<Utc>,
) -> Result<(DateTime<Utc>, Option<Retrocesso>), crate::ApprovalError> {
    sqlx::query(CRIAR_TABELA)
        .execute(pool)
        .await
        .map_err(crate::ApprovalError::Database)?;

    let linha: Option<(String,)> =
        sqlx::query_as("SELECT maior_visto FROM relogio_marca WHERE id = 1")
            .fetch_optional(pool)
            .await
            .map_err(crate::ApprovalError::Database)?;

    let maior_visto = linha.and_then(|(texto,)| {
        DateTime::parse_from_rfc3339(&texto)
            .ok()
            .map(|dt| dt.with_timezone(&Utc))
    });

    let (tempo, retrocesso) = decidir_tempo(relogio, maior_visto);

    let texto = formatar(tempo);
    sqlx::query(
        "INSERT INTO relogio_marca (id, maior_visto) VALUES (1, ?1) \
         ON CONFLICT(id) DO UPDATE SET maior_visto = MAX(maior_visto, excluded.maior_visto)",
    )
    .bind(texto)
    .execute(pool)
    .await
    .map_err(crate::ApprovalError::Database)?;

    Ok((tempo, retrocesso))
}

/// Grava uma marca específica no banco (útil para testes e importação de backup).
#[cfg(test)]
pub async fn gravar_marca(pool: &SqlitePool, t: DateTime<Utc>) -> Result<(), crate::ApprovalError> {
    sqlx::query(CRIAR_TABELA)
        .execute(pool)
        .await
        .map_err(crate::ApprovalError::Database)?;

    let texto = formatar(t);
    sqlx::query(
        "INSERT INTO relogio_marca (id, maior_visto) VALUES (1, ?1) \
         ON CONFLICT(id) DO UPDATE SET maior_visto = MAX(maior_visto, excluded.maior_visto)",
    )
    .bind(texto)
    .execute(pool)
    .await
    .map_err(crate::ApprovalError::Database)?;

    Ok(())
}

/// Saída de emergência para um relógio que esteve adiantado por engano (ex.: ano 2099):
/// troca a marca pelo instante dado, mesmo que seja menor. Só para a CLI do operador; nunca
/// exponha numa rota que o agente alcance.
pub async fn forcar_marca(pool: &SqlitePool, t: DateTime<Utc>) -> Result<(), crate::ApprovalError> {
    sqlx::query(CRIAR_TABELA)
        .execute(pool)
        .await
        .map_err(crate::ApprovalError::Database)?;
    sqlx::query(
        "INSERT INTO relogio_marca (id, maior_visto) VALUES (1, ?1) \
         ON CONFLICT(id) DO UPDATE SET maior_visto = excluded.maior_visto",
    )
    .bind(formatar(t))
    .execute(pool)
    .await
    .map_err(crate::ApprovalError::Database)?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::Duration;

    #[test]
    fn avancar_relogio_devolve_novo_instante() {
        let base = Utc::now();
        let futuro = base + Duration::hours(1);
        let (tempo, aviso) = decidir_tempo(futuro, Some(base));
        assert_eq!(tempo, futuro);
        assert_eq!(aviso, None);
    }

    #[test]
    fn retrocesso_grande_gera_aviso() {
        let base = Utc::now();
        let atras = base - Duration::hours(1);
        let (tempo, aviso) = decidir_tempo(atras, Some(base));
        assert_eq!(tempo, base);
        let ret = aviso.unwrap();
        assert_eq!(ret.relogio, atras);
        assert_eq!(ret.maior_visto, base);
        assert_eq!(ret.segundos(), 3600);
    }

    #[test]
    fn retrocesso_pequeno_dentro_da_tolerancia() {
        let base = Utc::now();
        let atras = base - Duration::seconds(60);
        let (tempo, aviso) = decidir_tempo(atras, Some(base));
        assert_eq!(tempo, base);
        assert_eq!(aviso, None);
    }

    #[tokio::test]
    async fn agora_confiavel_detecta_retrocesso_e_avanca() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

        // Marca 1 hora no futuro simulando relógio adiantado anteriormente
        let futuro = Utc::now() + Duration::hours(1);
        gravar_marca(&pool, futuro).await.unwrap();

        // Relógio voltou ao normal: deve detectar retrocesso
        let agora = Utc::now();
        let (tempo, aviso) = agora_confiavel(&pool, agora).await.unwrap();
        assert_eq!(tempo, futuro);
        assert!(aviso.is_some());
        assert!(aviso.unwrap().segundos() > TOLERANCIA_SEGUNDOS);

        // Relógio avança 2 horas além da marca original: deve aceitar
        let bem_futuro = futuro + Duration::hours(2);
        let (tempo2, aviso2) = agora_confiavel(&pool, bem_futuro).await.unwrap();
        assert_eq!(tempo2, bem_futuro);
        assert_eq!(aviso2, None);
    }

    #[tokio::test]
    async fn forcar_marca_desfaz_relogio_adiantado() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        gravar_marca(&pool, Utc::now() + Duration::days(365 * 70))
            .await
            .unwrap();
        forcar_marca(&pool, Utc::now()).await.unwrap();
        let (_, aviso) = agora_confiavel(&pool, Utc::now() + Duration::seconds(1))
            .await
            .unwrap();
        assert_eq!(aviso, None);
    }
}
