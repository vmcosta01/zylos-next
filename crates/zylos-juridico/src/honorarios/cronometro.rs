//! O cronômetro das horas (F91.6): um aberto por vez, gravado no livro ao começar, para
//! sobreviver ao fechamento do zylos. Parado, só vira hora quando a pessoa confere o tempo.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension, Params};

use super::contas::{horas, ErroHonorarios};
use super::livro::{buscar_contrato, gravar_horas, registrar, validar_motivo, validar_quem, Livro};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cronometro {
    pub id: i64,
    pub contrato: i64,
    pub descricao: String,
    pub inicio: DateTime<Utc>,
    pub fim: Option<DateTime<Utc>>,
}

impl Cronometro {
    /// Minutos sugeridos: sobe o segundo para o minuto de cima, mínimo 1.
    /// `None` se aberto, se passou de 24 h ou se o fim é antes do início.
    pub fn minutos(&self) -> Option<i64> {
        let fim = self.fim?;
        let decorrido = fim - self.inicio;
        if decorrido < Duration::zero() || decorrido > Duration::hours(24) {
            return None;
        }
        let segundos = decorrido.num_seconds();
        let minutos = (segundos + 59) / 60;
        Some(minutos.max(1))
    }
}

impl Livro {
    /// Começa a contar o tempo de um contrato.
    pub fn iniciar_cronometro(
        &mut self,
        quem: &str,
        contrato: i64,
        descricao: &str,
        agora: DateTime<Utc>,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        if descricao.trim().is_empty() {
            return recusa("a descrição do cronômetro não pode ser vazia");
        }
        let tx = self.conn.transaction()?;
        let c = buscar_contrato(&tx, contrato)?;
        if c.encerrado_em.is_some() {
            return recusa("o contrato está encerrado e não recebe cronômetro");
        }
        if c.dados.hora_centavos.is_none() {
            return recusa("este contrato não tem valor de hora");
        }
        if let Some(aberto) = achar(&tx, "fim IS NULL", [])? {
            return recusa(&format!(
                "já há um cronômetro aberto: {} ({}); pare-o antes de começar outro",
                aberto.id, aberto.descricao
            ));
        }
        tx.execute(
            "INSERT INTO cronometros (contrato, descricao, inicio) VALUES (?1, ?2, ?3)",
            params![contrato, descricao, agora.to_rfc3339()],
        )?;
        let id = tx.last_insert_rowid();
        anotar(&tx, quem, "cronômetro iniciado", id, descricao)?;
        tx.commit()?;
        Ok(id)
    }

    /// Para o cronômetro aberto e o devolve, à espera de conferência.
    pub fn parar_cronometro(
        &mut self,
        quem: &str,
        agora: DateTime<Utc>,
    ) -> Result<Cronometro, ErroHonorarios> {
        validar_quem(quem)?;
        let tx = self.conn.transaction()?;
        let Some(mut c) = achar(&tx, "fim IS NULL", [])? else {
            return recusa("não há cronômetro aberto");
        };
        tx.execute(
            "UPDATE cronometros SET fim = ?1 WHERE id = ?2",
            params![agora.to_rfc3339(), c.id],
        )?;
        anotar(&tx, quem, "cronômetro parado", c.id, &c.descricao)?;
        tx.commit()?;
        c.fim = Some(agora);
        Ok(c)
    }

    /// O cronômetro aberto e os parados à espera de conferência.
    pub fn cronometros(&self) -> Result<Vec<Cronometro>, ErroHonorarios> {
        let mut stmt = self.conn.prepare(&format!("{SELECT} ORDER BY id"))?;
        let linhas = stmt.query_map([], linha)?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    /// A pessoa conferiu: grava a hora com o dia e o tempo que ela disse e tira o cronômetro.
    pub fn confirmar_cronometro(
        &mut self,
        quem: &str,
        id: i64,
        dia: NaiveDate,
        minutos: i64,
        hoje: NaiveDate,
    ) -> Result<i64, ErroHonorarios> {
        let tx = self.conn.transaction()?;
        let c = tirar_parado(&tx, id)?;
        let hora = gravar_horas(&tx, quem, c.contrato, dia, minutos, &c.descricao, hoje)?;
        let detalhe = format!("hora {hora}, {}", horas(minutos));
        anotar(&tx, quem, "cronômetro confirmado", id, &detalhe)?;
        tx.commit()?;
        Ok(hora)
    }

    /// Joga fora um cronômetro parado, sem virar hora.
    pub fn descartar_cronometro(
        &mut self,
        quem: &str,
        id: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let c = tirar_parado(&tx, id)?;
        let detalhe = format!("{}; motivo: {motivo}", c.descricao);
        anotar(&tx, quem, "cronômetro descartado", id, &detalhe)?;
        tx.commit()?;
        Ok(())
    }
}

const SELECT: &str = "SELECT id, contrato, descricao, inicio, fim FROM cronometros";

fn linha(r: &rusqlite::Row<'_>) -> Result<Cronometro, rusqlite::Error> {
    Ok(Cronometro {
        id: r.get(0)?,
        contrato: r.get(1)?,
        descricao: r.get(2)?,
        inicio: instante(3, r.get(3)?)?,
        fim: r
            .get::<_, Option<String>>(4)?
            .map(|t| instante(4, t))
            .transpose()?,
    })
}

fn instante(coluna: usize, texto: String) -> Result<DateTime<Utc>, rusqlite::Error> {
    texto.parse().map_err(|e: chrono::ParseError| {
        rusqlite::Error::FromSqlConversionFailure(coluna, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn achar(
    conn: &Connection,
    onde: &str,
    valores: impl Params,
) -> Result<Option<Cronometro>, ErroHonorarios> {
    let sql = format!("{SELECT} WHERE {onde}");
    Ok(conn.query_row(&sql, valores, linha).optional()?)
}

fn tirar_parado(tx: &Connection, id: i64) -> Result<Cronometro, ErroHonorarios> {
    let Some(c) = achar(tx, "id = ?1", params![id])? else {
        return recusa(&format!("cronômetro {id} não encontrado"));
    };
    if c.fim.is_none() {
        return recusa("o cronômetro ainda está aberto; pare-o antes");
    }
    tx.execute("DELETE FROM cronometros WHERE id = ?1", params![id])?;
    Ok(c)
}

fn anotar(
    tx: &rusqlite::Transaction<'_>,
    quem: &str,
    acao: &str,
    id: i64,
    detalhe: &str,
) -> Result<(), ErroHonorarios> {
    registrar(tx, quem, acao, &format!("cronômetro {id}"), detalhe)
}

fn recusa<T>(motivo: &str) -> Result<T, ErroHonorarios> {
    Err(ErroHonorarios::Regra(motivo.to_string()))
}
