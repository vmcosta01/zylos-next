//! O caderno de gastos da criação de mídia: cotações, o que já saiu hoje e o teto por dia.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const TETO_PADRAO_USD: f64 = 1.0; // por dia
pub const TETO_MAXIMO_USD: f64 = 100.0;

/// Quanto tempo uma cotação vale, em segundos.
const VALIDADE_S: i64 = 24 * 60 * 60;

const MIGRACOES: &[&str] = &[include_str!("../../migracoes/midia_001.sql")];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Preco {
    Exato(f64),
    Aproximado { previsto: f64, maximo: Option<f64> },
    Desconhecido,
}

impl Preco {
    /// Quanto reservar no teto: o máximo quando o preço é aproximado e o serviço diz o máximo; None = desconhecido.
    pub fn reserva(&self) -> Option<f64> {
        match self {
            Preco::Exato(valor) => Some(*valor),
            Preco::Aproximado { maximo, .. } => *maximo,
            Preco::Desconhecido => None,
        }
    }

    /// "US$ 0,0400", "cerca de US$ 0,50 (até US$ 0,80)" ou "preço desconhecido".
    pub fn texto(&self) -> String {
        match self {
            Preco::Exato(valor) => format!("US$ {}", formatar(*valor, 4)),
            Preco::Aproximado { previsto, maximo } => match maximo {
                Some(maximo) => format!(
                    "cerca de US$ {} (até US$ {})",
                    formatar(*previsto, 2),
                    formatar(*maximo, 2)
                ),
                None => format!("cerca de US$ {}", formatar(*previsto, 2)),
            },
            Preco::Desconhecido => "preço desconhecido".to_string(),
        }
    }
}

/// Valor em dólares com vírgula.
pub fn formatar(valor: f64, casas: usize) -> String {
    let texto = format!("{valor:.prec$}", prec = casas);
    texto.replacen('.', ",", 1)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cotacao {
    pub id: String,
    pub tenant: String,
    pub tipo: String,
    pub modelo: String,
    pub entrada: Value,
    pub preco: Preco,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dia {
    pub gasto_usd: f64,
    pub sem_preco: i64,
    pub teto_usd: f64,
}

impl Dia {
    /// A folga cobre o arredondamento de somar centavos em ponto flutuante.
    pub fn cabe(&self, usd: f64) -> bool {
        self.gasto_usd + usd <= self.teto_usd + 1e-9
    }
}

pub enum Reserva {
    Feita,
    PassaDoTeto(Dia),
    JaUsada,
}

pub struct Livro {
    banco: Mutex<Connection>,
}

impl Livro {
    pub fn abrir(casa: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(casa)
            .map_err(|e| format!("não consegui criar a pasta {}: {e}", casa.display()))?;
        let caminho = casa.join("midia.db");
        let banco = Connection::open(&caminho)
            .map_err(|e| format!("não consegui abrir o banco {}: {e}", caminho.display()))?;
        banco
            .busy_timeout(std::time::Duration::from_secs(10))
            .map_err(|e| format!("não consegui ajustar o banco {}: {e}", caminho.display()))?;
        zylos_migracoes::aplicar(&banco, MIGRACOES)
            .map_err(|e| format!("não consegui preparar o banco {}: {e}", caminho.display()))?;
        Ok(Self {
            banco: Mutex::new(banco),
        })
    }

    pub fn cotar(
        &self,
        tenant: &str,
        tipo: &str,
        modelo: &str,
        entrada: &Value,
        preco: Preco,
    ) -> Result<Cotacao, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let criado_em = chrono::Utc::now().timestamp();
        let preco_json = serde_json::to_string(&preco)
            .map_err(|e| format!("não consegui guardar o preço: {e}"))?;
        let entrada_json = serde_json::to_string(entrada)
            .map_err(|e| format!("não consegui guardar a entrada: {e}"))?;
        let banco = self.banco.lock().unwrap_or_else(|e| e.into_inner());
        // Cotação vencida não serve mais, e o pedido da pessoa não precisa ficar guardado.
        banco
            .execute(
                "DELETE FROM pedidos WHERE dia IS NULL AND criado_em <= ?1",
                [criado_em - VALIDADE_S],
            )
            .map_err(|e| format!("não consegui limpar as cotações vencidas: {e}"))?;
        banco
            .execute(
                "INSERT INTO pedidos (id, tenant, tipo, modelo, entrada, preco, criado_em) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    id,
                    tenant,
                    tipo,
                    modelo,
                    entrada_json,
                    preco_json,
                    criado_em
                ],
            )
            .map_err(|e| format!("não consegui guardar a cotação: {e}"))?;
        Ok(Cotacao {
            id,
            tenant: tenant.to_string(),
            tipo: tipo.to_string(),
            modelo: modelo.to_string(),
            entrada: entrada.clone(),
            preco,
        })
    }

    pub fn cotacao(&self, id: &str) -> Result<Option<Cotacao>, String> {
        let banco = self.banco.lock().unwrap_or_else(|e| e.into_inner());
        let limite = chrono::Utc::now().timestamp() - VALIDADE_S;
        let linha: Option<(String, String, String, String, String)> = banco
            .query_row(
                "SELECT tenant, tipo, modelo, entrada, preco FROM pedidos \
                 WHERE id = ?1 AND dia IS NULL AND criado_em > ?2",
                rusqlite::params![id, limite],
                |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?, l.get(4)?)),
            )
            .optional()
            .map_err(|e| format!("não consegui buscar a cotação: {e}"))?;
        let Some((tenant, tipo, modelo, entrada_json, preco_json)) = linha else {
            return Ok(None);
        };
        let entrada: Value = serde_json::from_str(&entrada_json)
            .map_err(|e| format!("a entrada da cotação está danificada: {e}"))?;
        let preco: Preco = serde_json::from_str(&preco_json)
            .map_err(|e| format!("o preço da cotação está danificado: {e}"))?;
        Ok(Some(Cotacao {
            id: id.to_string(),
            tenant,
            tipo,
            modelo,
            entrada,
            preco,
        }))
    }

    pub fn reservar(&self, c: &Cotacao, bot: &str, hoje: &str) -> Result<Reserva, String> {
        let mut banco = self.banco.lock().unwrap_or_else(|e| e.into_inner());
        let tx = banco
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| format!("não consegui reservar: {e}"))?;
        let dia_usado: Option<String> = tx
            .query_row(
                "SELECT dia FROM pedidos WHERE id = ?1",
                rusqlite::params![c.id],
                |linha| linha.get(0),
            )
            .map_err(|e| format!("não consegui reservar: {e}"))?;
        if dia_usado.is_some() {
            return Ok(Reserva::JaUsada);
        }
        let teto = teto_da_tx(&tx, &c.tenant).map_err(|e| format!("não consegui reservar: {e}"))?;
        let dia = dia_da_tx(&tx, &c.tenant, hoje, teto)
            .map_err(|e| format!("não consegui reservar: {e}"))?;
        if let Some(valor) = c.preco.reserva() {
            if !dia.cabe(valor) {
                return Ok(Reserva::PassaDoTeto(dia));
            }
        }
        tx.execute(
            "UPDATE pedidos SET dia = ?1, bot = ?2, usd = ?3 WHERE id = ?4",
            rusqlite::params![hoje, bot, c.preco.reserva(), c.id],
        )
        .map_err(|e| format!("não consegui reservar: {e}"))?;
        tx.commit()
            .map_err(|e| format!("não consegui reservar: {e}"))?;
        Ok(Reserva::Feita)
    }

    pub fn devolver(&self, id: &str) -> Result<(), String> {
        self.banco
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .execute(
                "UPDATE pedidos SET usd = 0 WHERE id = ?1 AND dia IS NOT NULL",
                [id],
            )
            .map_err(|e| format!("não consegui devolver o valor: {e}"))?;
        Ok(())
    }

    pub fn dia(&self, tenant: &str, hoje: &str) -> Result<Dia, String> {
        let banco = self.banco.lock().unwrap_or_else(|e| e.into_inner());
        teto_da_tx(&banco, tenant)
            .and_then(|teto| dia_da_tx(&banco, tenant, hoje, teto))
            .map_err(|e| format!("não consegui ler o dia: {e}"))
    }

    pub fn guardar_teto(&self, tenant: &str, usd: f64) -> Result<(), String> {
        if !usd.is_finite() || !(0.0..=TETO_MAXIMO_USD).contains(&usd) {
            return Err(format!(
                "teto inválido: use um valor entre US$ 0,00 e US$ {} por dia",
                formatar(TETO_MAXIMO_USD, 2)
            ));
        }
        let banco = self.banco.lock().unwrap_or_else(|e| e.into_inner());
        banco
            .execute(
                "INSERT INTO tetos (tenant, usd) VALUES (?1, ?2) \
                 ON CONFLICT (tenant) DO UPDATE SET usd = excluded.usd",
                rusqlite::params![tenant, usd],
            )
            .map_err(|e| format!("não consegui guardar o teto: {e}"))?;
        Ok(())
    }
}

fn teto_da_tx(tx: &Connection, tenant: &str) -> rusqlite::Result<f64> {
    let teto = tx
        .query_row("SELECT usd FROM tetos WHERE tenant = ?1", [tenant], |l| {
            l.get(0)
        })
        .optional()?;
    Ok(teto.unwrap_or(TETO_PADRAO_USD))
}

fn dia_da_tx(tx: &Connection, tenant: &str, hoje: &str, teto: f64) -> rusqlite::Result<Dia> {
    tx.query_row(
        "SELECT COALESCE(SUM(usd), 0.0), COUNT(*) FILTER (WHERE usd IS NULL) \
         FROM pedidos WHERE tenant = ?1 AND dia = ?2",
        [tenant, hoje],
        |l| {
            Ok(Dia {
                gasto_usd: l.get(0)?,
                sem_preco: l.get(1)?,
                teto_usd: teto,
            })
        },
    )
}

pub fn hoje() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;

    fn abrir_temporario() -> (tempfile::TempDir, Livro) {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let livro = Livro::abrir(pasta.path()).expect("abrir o livro");
        (pasta, livro)
    }

    fn entrada() -> Value {
        serde_json::json!({"prompt": "um gato"})
    }

    #[test]
    fn soma_dois_bots_contra_o_mesmo_teto() {
        let (_pasta, livro) = abrir_temporario();
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        let dia = hoje();
        let c1 = livro
            .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.6))
            .expect("cotar");
        let c2 = livro
            .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.6))
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c1, "bot-1", &dia).expect("reservar"),
            Reserva::Feita
        ));
        assert!(matches!(
            livro.reservar(&c2, "bot-2", &dia).expect("reservar"),
            Reserva::PassaDoTeto(_)
        ));
        let dia = livro.dia("acme", &dia).expect("dia");
        assert!((dia.gasto_usd - 0.6).abs() < 1e-9);
        assert_eq!(dia.sem_preco, 0);
        assert!((dia.teto_usd - 1.0).abs() < 1e-9);
    }

    #[test]
    fn oito_threads_reservam_exatamente_tres() {
        let (_pasta, livro) = abrir_temporario();
        let livro = Arc::new(livro);
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        let dia = hoje();
        let mut fios = Vec::new();
        for _ in 0..8 {
            let livro = Arc::clone(&livro);
            let dia = dia.clone();
            fios.push(std::thread::spawn(move || {
                let c = livro
                    .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.3))
                    .expect("cotar");
                matches!(
                    livro.reservar(&c, "bot", &dia).expect("reservar"),
                    Reserva::Feita
                )
            }));
        }
        let feitas = fios
            .into_iter()
            .map(|fio| fio.join().expect("thread"))
            .filter(|feita| *feita)
            .count();
        assert_eq!(feitas, 3);
    }

    #[test]
    fn cotacao_so_serve_uma_vez() {
        let (_pasta, livro) = abrir_temporario();
        let c = livro
            .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.1))
            .expect("cotar");
        assert!(livro.cotacao(&c.id).expect("buscar").is_some());
        assert!(matches!(
            livro.reservar(&c, "bot", &hoje()).expect("reservar"),
            Reserva::Feita
        ));
        assert!(livro.cotacao(&c.id).expect("buscar").is_none());
        assert!(matches!(
            livro.reservar(&c, "bot", &hoje()).expect("reservar"),
            Reserva::JaUsada
        ));
    }

    #[test]
    fn desconhecido_nao_soma_mas_aparece_em_sem_preco() {
        let (_pasta, livro) = abrir_temporario();
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        let dia = hoje();
        let c = livro
            .cotar("acme", "voz", "modelo-a", &entrada(), Preco::Desconhecido)
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
        let dia = livro.dia("acme", &dia).expect("dia");
        assert_eq!(dia.gasto_usd, 0.0);
        assert_eq!(dia.sem_preco, 1);
    }

    #[test]
    fn devolver_libera_o_valor() {
        let (_pasta, livro) = abrir_temporario();
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        let dia = hoje();
        let c = livro
            .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.9))
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
        livro.devolver(&c.id).expect("devolver");
        let dia = livro.dia("acme", &dia).expect("dia");
        assert_eq!(dia.gasto_usd, 0.0);
        assert_eq!(dia.sem_preco, 0);
    }

    #[test]
    fn devolver_desconhecido_deixa_de_contar() {
        let (_pasta, livro) = abrir_temporario();
        let dia = hoje();
        let c = livro
            .cotar("acme", "voz", "modelo-a", &entrada(), Preco::Desconhecido)
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
        livro.devolver(&c.id).expect("devolver");
        let dia = livro.dia("acme", &dia).expect("dia");
        assert_eq!(dia.sem_preco, 0);
    }

    #[test]
    fn tenants_separados() {
        let (_pasta, livro) = abrir_temporario();
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        livro.guardar_teto("outro", 1.0).expect("guardar teto");
        let dia = hoje();
        let c1 = livro
            .cotar("acme", "imagem", "modelo-a", &entrada(), Preco::Exato(0.9))
            .expect("cotar");
        let c2 = livro
            .cotar("outro", "imagem", "modelo-a", &entrada(), Preco::Exato(0.9))
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c1, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
        assert!(matches!(
            livro.reservar(&c2, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
    }

    #[test]
    fn teto_invalido_recusado() {
        let (_pasta, livro) = abrir_temporario();
        assert!(livro.guardar_teto("acme", -0.1).is_err());
        assert!(livro.guardar_teto("acme", TETO_MAXIMO_USD + 0.1).is_err());
        assert!(livro.guardar_teto("acme", f64::NAN).is_err());
        assert!(livro.guardar_teto("acme", f64::INFINITY).is_err());
        assert!(livro.guardar_teto("acme", 0.0).is_ok());
        assert!(livro.guardar_teto("acme", TETO_MAXIMO_USD).is_ok());
    }

    #[test]
    fn aproximado_reserva_o_maximo() {
        let (_pasta, livro) = abrir_temporario();
        livro.guardar_teto("acme", 1.0).expect("guardar teto");
        let dia = hoje();
        let c = livro
            .cotar(
                "acme",
                "vídeo",
                "modelo-a",
                &entrada(),
                Preco::Aproximado {
                    previsto: 0.5,
                    maximo: Some(0.8),
                },
            )
            .expect("cotar");
        assert!(matches!(
            livro.reservar(&c, "bot", &dia).expect("reservar"),
            Reserva::Feita
        ));
        let dia = livro.dia("acme", &dia).expect("dia");
        assert!((dia.gasto_usd - 0.8).abs() < 1e-9);
    }

    #[test]
    fn texto_do_preco() {
        assert_eq!(Preco::Exato(0.04).texto(), "US$ 0,0400");
        assert_eq!(
            Preco::Aproximado {
                previsto: 0.5,
                maximo: Some(0.8),
            }
            .texto(),
            "cerca de US$ 0,50 (até US$ 0,80)"
        );
        assert_eq!(Preco::Desconhecido.texto(), "preço desconhecido");
    }
}
