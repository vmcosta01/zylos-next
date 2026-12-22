//! 63.24 — Construir só depois de N pedidos.
//!
//! Cada vez que alguém diz que faltou alguma coisa ("faltou exportar em PDF"), o pedido vai
//! para `estado/faltou/pedidos.jsonl`. Pedidos com as mesmas palavras de conteúdo contam
//! juntos; a mesma pessoa no mesmo dia conta uma vez só. Quando um pedido chega a
//! [`N_PEDIDOS`], ele entra na lista de melhorias como função grande (que ainda passa pela
//! ideia aprovada da trilha D). Antes disso, nada é construído por palpite.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::evolucao::Pastas;
use crate::melhorias::{Backlog, Fonte, Melhoria, Situacao, Tamanho};

/// Quantos pedidos diferentes autorizam construir.
pub const N_PEDIDOS: usize = 3;

/// Palavras que não mudam o pedido.
const VAZIAS: &[&str] = &[
    "faltou", "falta", "faltando", "queria", "quero", "seria", "bom", "legal", "poder", "pode",
    "podia", "ter", "tem", "uma", "um", "para", "pra", "com", "sem", "que", "de", "da", "do", "em",
    "no", "na", "os", "as", "o", "a", "e", "eu", "me", "isso", "aqui", "também", "ainda",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedido {
    pub chave: String,
    pub texto: String,
    pub quem: String,
    pub quando: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Andamento {
    /// Ainda não: `vezes` pedidos diferentes de [`N_PEDIDOS`].
    Contando { vezes: usize },
    /// Chegou a N agora: entrou na lista de melhorias.
    Autorizado { vezes: usize },
    /// Já tinha chegado antes (a melhoria já está na lista).
    JaNaLista { vezes: usize },
}

/// Chave do pedido: palavras de conteúdo, sem acento de caixa, em ordem.
pub fn chave_de(texto: &str) -> String {
    let palavras: BTreeSet<String> = texto
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|p| p.chars().count() >= 2 && !VAZIAS.contains(&p.as_str()))
        .collect();
    palavras.into_iter().collect::<Vec<_>>().join("-")
}

fn arquivo(p: &Pastas) -> PathBuf {
    p.estado.join("faltou").join("pedidos.jsonl")
}

/// Todos os pedidos gravados. Linha estragada é pulada.
pub fn ler(p: &Pastas) -> Result<Vec<Pedido>, String> {
    match std::fs::read_to_string(arquivo(p)) {
        Ok(t) => Ok(t
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.to_string()),
    }
}

/// Quantos pedidos diferentes (pessoa + dia) existem para a chave.
pub fn vezes(pedidos: &[Pedido], chave: &str) -> usize {
    pedidos
        .iter()
        .filter(|x| x.chave == chave)
        .map(|x| (x.quem.as_str(), x.quando.date_naive()))
        .collect::<BTreeSet<_>>()
        .len()
}

fn id_de(chave: &str) -> String {
    let mut id = hex::encode(sha2::Sha256::digest(format!("faltou:{chave}").as_bytes()));
    id.truncate(16);
    id
}

/// Registra o pedido e, se chegou a N, põe na lista de melhorias.
pub fn registrar(
    p: &Pastas,
    texto: &str,
    quem: &str,
    agora: DateTime<Utc>,
) -> Result<Andamento, String> {
    let chave = chave_de(texto);
    if chave.is_empty() {
        return Err("o pedido não diz o que faltou".into());
    }
    let a = arquivo(p);
    if let Some(d) = a.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let ped = Pedido {
        chave: chave.clone(),
        texto: texto.trim().chars().take(500).collect(),
        quem: quem.to_string(),
        quando: agora,
    };
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&a)
        .map_err(|e| e.to_string())?;
    writeln!(
        f,
        "{}",
        serde_json::to_string(&ped).map_err(|e| e.to_string())?
    )
    .map_err(|e| e.to_string())?;
    let n = vezes(&ler(p)?, &chave);
    if n < N_PEDIDOS {
        return Ok(Andamento::Contando { vezes: n });
    }
    let mut lista = Backlog::ler(p)?;
    let entrou = lista.adicionar(Melhoria {
        id: id_de(&chave),
        fonte: Fonte::Pessoa,
        titulo: format!(
            "Pedido repetido: {}",
            ped.texto.chars().take(80).collect::<String>()
        ),
        descricao: format!(
            "{n} pedidos diferentes disseram que isto faltou (63.24). Precisa da ideia aprovada \
             antes de construir."
        ),
        dor: 30u32.saturating_add(10 * n as u32).min(80),
        tamanho: Tamanho::Grande,
        ideia: None,
        situacao: Situacao::Aberta,
        criada: agora,
        arquivos: vec![],
    });
    if !entrou {
        return Ok(Andamento::JaNaLista { vezes: n });
    }
    lista.gravar(p)?;
    Ok(Andamento::Autorizado { vezes: n })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_entra_na_lista_com_n_pedidos_diferentes() {
        let d = tempfile::tempdir().unwrap();
        let p = Pastas::na_casa(d.path());
        let dia1 = Utc::now();
        let dia2 = dia1 + chrono::Duration::days(1);
        assert_eq!(
            registrar(&p, "Faltou exportar em PDF", "u1", dia1).unwrap(),
            Andamento::Contando { vezes: 1 }
        );
        // A mesma pessoa no mesmo dia não conta de novo.
        assert_eq!(
            registrar(&p, "falta exportar PDF", "u1", dia1).unwrap(),
            Andamento::Contando { vezes: 1 }
        );
        assert_eq!(
            registrar(&p, "queria exportar pdf", "u1", dia2).unwrap(),
            Andamento::Contando { vezes: 2 }
        );
        assert!(
            Backlog::ler(&p).unwrap().itens.is_empty(),
            "nada por palpite"
        );
        assert_eq!(
            registrar(&p, "exportar PDF", "u2", dia2).unwrap(),
            Andamento::Autorizado { vezes: 3 }
        );
        let lista = Backlog::ler(&p).unwrap();
        assert_eq!(lista.itens.len(), 1);
        assert_eq!(lista.itens[0].situacao, Situacao::EsperaIdeia);
        assert!(matches!(
            registrar(&p, "exportar pdf", "u3", dia2).unwrap(),
            Andamento::JaNaLista { vezes: 4 }
        ));
        assert!(registrar(&p, "faltou isso aqui", "u1", dia1).is_err());
    }

    #[test]
    fn chave_ignora_ordem_caixa_e_enchimento() {
        assert_eq!(
            chave_de("Faltou exportar em PDF"),
            chave_de("pdf: exportar, queria")
        );
        assert_ne!(chave_de("exportar PDF"), chave_de("importar PDF"));
    }
}
