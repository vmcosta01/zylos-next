//! Os fatos do caso e o que liga um ao outro, para o mapa dos autos (F92.6). Só lê.

use std::path::Path;

use rusqlite::Connection;

use super::{resumo, ErroCaso};
use crate::cnj::Numero;

/// De onde o bot disse que tirou um trecho. Quem confere é o [`crate::mapa_autos`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Citado {
    pub fonte: String,
    pub descricao: Option<String>,
    pub pagina: Option<usize>,
    pub trecho: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pessoa {
    pub nome: String,
    pub papel: Option<String>,
}

/// Uma declaração do caso.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fato {
    pub id: String,
    pub pessoa: Pessoa,
    /// Do que ela fala, como a chave foi descrita.
    pub sobre: String,
    pub valor: String,
    pub citado: Citado,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ligacoes {
    pub fatos: Vec<Fato>,
    /// Pares de `Fato::id`.
    pub contradizem: Vec<(String, String)>,
    /// Quem sabia de qual `Fato::id`, com o trecho que mostra isso.
    pub sabiam: Vec<(Pessoa, String, Citado)>,
}

/// `None` se o arquivo não é um caso ou não fala de `processo`.
pub fn do_processo(banco: &Path, processo: &Numero) -> Result<Option<Ligacoes>, ErroCaso> {
    resumo::abrir(banco, processo)?
        .map(|db| ler(&db))
        .transpose()
}

fn ler(db: &Connection) -> Result<Ligacoes, ErroCaso> {
    let mut st = db.prepare(
        "SELECT d.id, p.nome, p.papel, c.descricao, d.valor, d.fonte_id, f.descricao, d.pagina, d.trecho
         FROM declaracoes d
         JOIN pessoas p ON p.id = d.pessoa_id
         JOIN chaves c ON c.chave = d.chave
         JOIN fontes f ON f.id = d.fonte_id
         ORDER BY d.rowid",
    )?;
    let fatos = st
        .query_map([], |l| {
            Ok(Fato {
                id: l.get(0)?,
                pessoa: Pessoa {
                    nome: l.get(1)?,
                    papel: l.get(2)?,
                },
                sobre: l.get(3)?,
                valor: l.get(4)?,
                citado: Citado {
                    fonte: l.get(5)?,
                    descricao: l.get(6)?,
                    pagina: l.get(7)?,
                    trecho: l.get(8)?,
                },
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut st = db.prepare(
        "SELECT origem, alvo FROM arestas
         WHERE tipo = 'contradiz' AND invalida_em IS NULL ORDER BY id",
    )?;
    let contradizem = st
        .query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut st = db.prepare(
        "SELECT p.nome, p.papel, e.alvo, COALESCE(e.fonte_id, ''), f.descricao, COALESCE(e.trecho, '')
         FROM arestas e
         JOIN pessoas p ON p.id = e.origem
         LEFT JOIN fontes f ON f.id = e.fonte_id
         WHERE e.tipo = 'sabia_de' AND e.invalida_em IS NULL ORDER BY e.id",
    )?;
    let sabiam = st
        .query_map([], |l| {
            let pessoa = Pessoa {
                nome: l.get(0)?,
                papel: l.get(1)?,
            };
            let citado = Citado {
                fonte: l.get(3)?,
                descricao: l.get(4)?,
                pagina: None,
                trecho: l.get(5)?,
            };
            Ok((pessoa, l.get(2)?, citado))
        })?
        .collect::<Result<_, _>>()?;
    Ok(Ligacoes {
        fatos,
        contradizem,
        sabiam,
    })
}
