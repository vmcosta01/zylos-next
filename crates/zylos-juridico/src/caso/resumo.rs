//! O que falta resolver no caso de um processo, para a ficha dele (F89.10). Só lê: o banco é do
//! bot que montou o caso.

use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use super::ErroCaso;
use crate::cnj::Numero;
use crate::impacto::Ponto;

/// Uma declaração, com a peça de onde ela saiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dito {
    pub pessoa: String,
    pub valor: String,
    pub trecho: String,
    pub fonte: String,
    pub pagina: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Divergencia {
    /// O que está em disputa, como a chave foi descrita no caso.
    pub sobre: String,
    pub um: Dito,
    pub outro: Dito,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Resumo {
    pub contradicoes: Vec<Divergencia>,
    /// Conclusões que um documento novo mandou analisar de novo.
    pub a_refazer: Vec<String>,
}

/// O resumo do caso em `banco`, ou `None` se o arquivo não é um caso ou não fala de `processo`.
pub fn do_processo(banco: &Path, processo: &Numero) -> Result<Option<Resumo>, ErroCaso> {
    let Some(db) = abrir(banco, processo)? else {
        return Ok(None);
    };
    Ok(Some(Resumo {
        contradicoes: contradicoes(&db)?,
        a_refazer: a_refazer(&db)?,
    }))
}

/// O banco, só para ler, se ele é um caso que fala de `processo`.
pub(super) fn abrir(banco: &Path, processo: &Numero) -> Result<Option<Connection>, ErroCaso> {
    let db = Connection::open_with_flags(
        banco,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(std::time::Duration::from_secs(1))?;
    if !tem_tabela(&db, "declaracoes")? || !tem_tabela(&db, "arestas")? {
        return Ok(None);
    }
    let formatado = processo.formatado();
    let digitos: String = formatado.chars().filter(char::is_ascii_digit).collect();
    let fala: bool = db.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM (
                SELECT id || ' ' || COALESCE(descricao, '') AS t FROM fontes
                UNION ALL SELECT descricao FROM eventos
                UNION ALL SELECT trecho FROM declaracoes)
            WHERE instr(t, ?1) > 0 OR instr(t, ?2) > 0)",
        [&formatado, &digitos],
        |l| l.get(0),
    )?;
    Ok(fala.then_some(db))
}

fn tem_tabela(db: &Connection, nome: &str) -> Result<bool, ErroCaso> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [nome],
        |l| l.get(0),
    )?)
}

fn contradicoes(db: &Connection) -> Result<Vec<Divergencia>, ErroCaso> {
    let mut st = db.prepare(
        "SELECT c.descricao,
                pa.nome, a.valor, a.trecho, COALESCE(fa.descricao, fa.id), a.pagina,
                pb.nome, b.valor, b.trecho, COALESCE(fb.descricao, fb.id), b.pagina
         FROM arestas e
         JOIN declaracoes a ON a.id = e.origem
         JOIN declaracoes b ON b.id = e.alvo
         JOIN chaves c ON c.chave = a.chave
         JOIN pessoas pa ON pa.id = a.pessoa_id JOIN fontes fa ON fa.id = a.fonte_id
         JOIN pessoas pb ON pb.id = b.pessoa_id JOIN fontes fb ON fb.id = b.fonte_id
         WHERE e.tipo = 'contradiz' AND e.invalida_em IS NULL
         ORDER BY e.id",
    )?;
    let dito = |l: &rusqlite::Row<'_>, de: usize| -> rusqlite::Result<Dito> {
        Ok(Dito {
            pessoa: l.get(de)?,
            valor: l.get(de + 1)?,
            trecho: l.get(de + 2)?,
            fonte: l.get(de + 3)?,
            pagina: l.get(de + 4)?,
        })
    };
    let linhas = st.query_map([], |l| {
        Ok(Divergencia {
            sobre: l.get(0)?,
            um: dito(l, 1)?,
            outro: dito(l, 6)?,
        })
    })?;
    Ok(linhas.collect::<Result<_, _>>()?)
}

fn a_refazer(db: &Connection) -> Result<Vec<String>, ErroCaso> {
    // Casos de antes da F82.10 não têm a tabela.
    if !tem_tabela(db, "pontos")? {
        return Ok(Vec::new());
    }
    let mut st = db.prepare("SELECT dados FROM pontos WHERE refazer = 1 ORDER BY rowid")?;
    let linhas = st.query_map([], |l| l.get::<_, String>(0))?;
    linhas
        .map(|dados| {
            serde_json::from_str::<Ponto>(&dados?)
                .map(|p| p.conclusao)
                .map_err(|e| ErroCaso::Contrato(format!("falha ao ler ponto: {e}")))
        })
        .collect()
}
