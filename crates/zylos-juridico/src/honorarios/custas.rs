//! Custas a reembolsar (F91.6). Cada uma tem número próprio: duas iguais no mesmo dia viram
//! pergunta, nunca descarte. Entram na fatura pelo valor pago, fora do teto e da nota fiscal.

use chrono::NaiveDate;
use rusqlite::{params, OptionalExtension};

use super::contas::{reais, ErroHonorarios};
use super::livro::{
    buscar_contrato, em_fatura_viva, parse_dia, registrar, validar_motivo, validar_quem, Livro,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Custa {
    pub id: i64,
    pub contrato: i64,
    pub dia: NaiveDate,
    pub centavos: i64,
    pub descricao: String,
    /// A fatura viva que já a cobrou.
    pub fatura: Option<i64>,
}

impl Livro {
    /// Anota uma custa que o escritório pagou pelo cliente. `repetida`: a pessoa confirmou que são
    /// duas de verdade, no mesmo dia e com o mesmo valor.
    #[allow(
        clippy::too_many_arguments,
        reason = "são os campos da custa, sem um tipo só para eles"
    )]
    pub fn anotar_custa(
        &mut self,
        quem: &str,
        contrato: i64,
        dia: NaiveDate,
        centavos: i64,
        descricao: &str,
        repetida: bool,
        hoje: NaiveDate,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        if descricao.trim().is_empty() {
            return Err(ErroHonorarios::Regra(
                "a descrição da custa não pode ser vazia".to_string(),
            ));
        }
        if centavos <= 0 {
            return Err(ErroHonorarios::Regra(
                "o valor da custa precisa ser maior que zero".to_string(),
            ));
        }
        if dia > hoje {
            return Err(ErroHonorarios::Regra(
                "não dá para anotar custa no futuro".to_string(),
            ));
        }
        let tx = self.conn.transaction()?;
        let c = buscar_contrato(&tx, contrato)?;
        if dia < c.dados.inicio {
            return Err(ErroHonorarios::Regra(
                "a custa não pode ser antes do início do contrato".to_string(),
            ));
        }
        if !repetida {
            let igual: Option<(i64, String)> = tx
                .query_row(
                    "SELECT id, descricao FROM custas
                     WHERE contrato = ?1 AND dia = ?2 AND centavos = ?3 ORDER BY id LIMIT 1",
                    params![contrato, dia.to_string(), centavos],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            if let Some((id, outra)) = igual {
                return Err(ErroHonorarios::Regra(format!(
                    "já existe a custa {id} ({outra}) de {} neste dia; se são duas de verdade, confirme que é repetida",
                    reais(centavos)
                )));
            }
        }
        tx.execute(
            "INSERT INTO custas (contrato, dia, centavos, descricao) VALUES (?1, ?2, ?3, ?4)",
            params![contrato, dia.to_string(), centavos, descricao],
        )?;
        let id = tx.last_insert_rowid();
        registrar(
            &tx,
            quem,
            "custa anotada",
            &format!("custa {id}"),
            &format!(
                "{}, {descricao}, {}",
                dia.format("%d/%m/%Y"),
                reais(centavos)
            ),
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Apaga uma custa que não está em fatura viva.
    pub fn apagar_custa(
        &mut self,
        quem: &str,
        custa: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let achada: Option<(String, i64, String)> = tx
            .query_row(
                "SELECT dia, centavos, descricao FROM custas WHERE id = ?1",
                params![custa],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((dia, centavos, descricao)) = achada else {
            return Err(ErroHonorarios::Regra(format!(
                "custa {custa} não encontrada"
            )));
        };
        if em_fatura_viva(&tx, &format!("custa:{custa}"))? {
            return Err(ErroHonorarios::Regra(
                "esta custa está em fatura viva e não pode ser apagada; cancele a fatura antes"
                    .to_string(),
            ));
        }
        tx.execute("DELETE FROM custas WHERE id = ?1", params![custa])?;
        registrar(
            &tx,
            quem,
            "custa apagada",
            &format!("custa {custa}"),
            &format!(
                "{}, {descricao}, {}; motivo: {motivo}",
                parse_dia(&dia)?.format("%d/%m/%Y"),
                reais(centavos)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Todas as custas do contrato, na ordem do dia.
    pub fn custas(&self, contrato: i64) -> Result<Vec<Custa>, ErroHonorarios> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.contrato, c.dia, c.centavos, c.descricao,
                   (SELECT fatura FROM fatura_itens WHERE chave = 'custa:' || c.id AND viva = 1)
             FROM custas c WHERE c.contrato = ?1 ORDER BY c.dia, c.id",
        )?;
        let linhas = stmt.query_map(params![contrato], |r| {
            Ok(Custa {
                id: r.get(0)?,
                contrato: r.get(1)?,
                dia: parse_dia(&r.get::<_, String>(2)?)?,
                centavos: r.get(3)?,
                descricao: r.get(4)?,
                fatura: r.get(5)?,
            })
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }
}
