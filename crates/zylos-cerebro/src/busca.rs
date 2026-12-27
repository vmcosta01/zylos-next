//! Uma busca só (F89.4): cada lugar que guarda memória responde com os seus melhores trechos, e
//! aqui eles viram uma lista.
//!
//! Lugares diferentes dão notas em escalas diferentes, e juntar só pela posição enche o topo
//! com o primeiro de cada lugar, bom ou não: nas 120 perguntas da prova (F89.1) acerta 73%.
//! Por isso todos os trechos são comparados com a pergunta pela mesma régua, a das palavras
//! (BM25), e a posição que o trecho tinha no lugar dele entra com peso menor.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use zylos_rag::raizes;

use crate::partes::assunto;

/// Quantos trechos cada lugar manda para a comparação.
pub const POR_LUGAR: usize = 10;
/// O máximo de trechos de uma pergunta de várias partes, salvo se quem pergunta quer mais.
const MAX_COM_PARTES: usize = 20;
/// Um lugar parado não segura a resposta dos outros.
const PRAZO: Duration = Duration::from_secs(20);
/// O `k` da soma por posição.
const K: f64 = 10.0;
const PESO_DO_LUGAR: f64 = 0.3;

pub use crate::citavel::DESCRICAO;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Achado {
    /// O nome do [`Lugar`].
    pub lugar: String,
    /// Como o lugar encontra o original de novo.
    pub id: String,
    pub titulo: String,
    pub trecho: String,
    /// Quando foi escrito (RFC 3339 ou `AAAA-MM-DD`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// A pessoa marcou como importante.
    pub importante: bool,
    /// O que foi dito em volta, quando o trecho é de uma conversa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub troca: Option<Troca>,
}

/// A troca de mensagens a que um trecho pertence, sem repetir a mensagem do próprio trecho.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Troca {
    /// O que a pessoa pediu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pergunta: Option<Fala>,
    /// A última resposta do bot a esse pedido.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resposta: Option<Fala>,
    /// O que a pessoa disse depois.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seguinte: Option<Fala>,
}

impl Troca {
    pub fn falas(&self) -> impl Iterator<Item = &Fala> {
        [&self.pergunta, &self.resposta, &self.seguinte]
            .into_iter()
            .flatten()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Fala {
    /// O id da mensagem na conversa.
    pub mensagem: String,
    /// O começo da mensagem; `…` no fim quando ela continua.
    pub texto: String,
}

/// Um lugar que guarda memória.
#[async_trait]
pub trait Lugar: Send + Sync {
    fn nome(&self) -> &str;
    /// Até `limite` trechos do que é de `cliente` ou de ninguém, do melhor para o pior.
    /// Nunca devolve trecho de outro cliente.
    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String>;
}

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Resultado {
    pub achados: Vec<Achado>,
    /// Lugares que não responderam: a resposta está incompleta, e quem lê precisa saber.
    pub sem_resposta: Vec<String>,
    /// As partes da pergunta, quando ela tem mais de uma.
    pub partes: Vec<Parte>,
}

/// Uma parte da pergunta (F89.16).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Parte {
    pub texto: String,
    /// Algum trecho entregue tem uma palavra do assunto dela.
    pub achada: bool,
}

/// Pergunta a todos os lugares ao mesmo tempo e devolve os `limite` melhores trechos. Pergunta
/// de várias partes tem `limite` trechos por parte, e o melhor de cada parte sempre entra.
pub async fn buscar(
    lugares: &[Arc<dyn Lugar>],
    pergunta: &str,
    cliente: Option<&str>,
    limite: usize,
) -> Resultado {
    let partes = crate::partes::partes(pergunta);
    let buscas = partes.iter().copied().chain([pergunta]);
    let feitas = buscas.map(|p| uma_busca(lugares, p, cliente));
    let feitas = futures::future::join_all(feitas).await;
    let mut r = Resultado::default();
    let mut listas = Vec::new();
    for (achados, sem_resposta) in feitas {
        listas.push(achados);
        for nome in sem_resposta {
            if !r.sem_resposta.contains(&nome) {
                r.sem_resposta.push(nome);
            }
        }
    }
    r.achados = listas.pop().unwrap_or_default();
    // Cada parte precisa do espaço que uma pergunta sozinha teria.
    let limite = (limite * partes.len()).min(MAX_COM_PARTES).max(limite);
    // O melhor de cada parte tem vaga garantida, no fim.
    let mut novos: Vec<Achado> = Vec::new();
    for a in listas.into_iter().filter_map(|l| l.into_iter().next()) {
        let vagas = limite.saturating_sub(novos.len());
        if !r.achados.iter().take(vagas).chain(&novos).any(|x| *x == a) {
            novos.push(a);
        }
    }
    r.achados.truncate(limite.saturating_sub(novos.len()));
    r.achados.extend(novos);
    r.achados.truncate(limite);
    let textos = r
        .achados
        .iter()
        .map(|a| format!("{} {}", a.titulo, a.trecho));
    let achadas: HashSet<String> = textos.flat_map(|t| raizes(&t)).collect();
    r.partes = (partes.iter())
        .map(|p| Parte {
            texto: (*p).to_string(),
            achada: assunto(p).iter().any(|r| achadas.contains(r)),
        })
        .collect();
    r
}

/// Os achados de todos os lugares, do melhor para o pior, e os lugares que não responderam.
async fn uma_busca(
    lugares: &[Arc<dyn Lugar>],
    pergunta: &str,
    cliente: Option<&str>,
) -> (Vec<Achado>, Vec<String>) {
    let pedidos = lugares.iter().map(|l| async move {
        let r = tokio::time::timeout(PRAZO, l.buscar(pergunta, cliente, POR_LUGAR)).await;
        (
            l.nome(),
            r.unwrap_or_else(|_| Err("passou do prazo".into())),
        )
    });
    let mut listas = Vec::new();
    let mut sem_resposta = Vec::new();
    for (nome, r) in futures::future::join_all(pedidos).await {
        match r {
            Ok(achados) => listas.push(achados),
            Err(erro) => {
                tracing::warn!(lugar = nome, erro, "a busca seguiu sem este lugar");
                sem_resposta.push(nome.to_string());
            }
        }
    }
    (juntar(pergunta, listas), sem_resposta)
}

/// As listas dos lugares numa só, do melhor para o pior.
fn juntar(pergunta: &str, listas: Vec<Vec<Achado>>) -> Vec<Achado> {
    let mut vistos = HashSet::new();
    let mut candidatos: Vec<(usize, Achado)> = Vec::new();
    for (posicao, achado) in listas.into_iter().flat_map(|l| l.into_iter().enumerate()) {
        // O mesmo texto guardado em dois lugares ocupa uma vaga só.
        if vistos.insert(achado.trecho.split_whitespace().collect::<String>()) {
            candidatos.push((posicao, achado));
        }
    }
    let palavras = por_palavras(
        pergunta,
        &candidatos.iter().map(|(_, a)| a).collect::<Vec<_>>(),
    );
    let mut com_nota: Vec<(f64, Achado)> = candidatos
        .into_iter()
        .zip(palavras)
        .map(|((posicao, achado), por_palavras)| {
            let do_lugar = PESO_DO_LUGAR / (K + posicao as f64);
            let da_regua = por_palavras.map_or(0.0, |p| 1.0 / (K + p as f64));
            (do_lugar + da_regua, achado)
        })
        .collect();
    // Empate: o que a pessoa marcou, depois o mais novo.
    com_nota.sort_by(|(na, a), (nb, b)| {
        nb.total_cmp(na)
            .then_with(|| b.importante.cmp(&a.importante))
            .then_with(|| b.data.cmp(&a.data))
    });
    com_nota.into_iter().map(|(_, a)| a).collect()
}

/// Os `limite` achados com mais palavras da pergunta, para os lugares que não têm índice.
pub fn mais_parecidos(pergunta: &str, achados: Vec<Achado>, limite: usize) -> Vec<Achado> {
    let posicoes = por_palavras(pergunta, &achados.iter().collect::<Vec<_>>());
    let mut com_posicao: Vec<(usize, Achado)> = posicoes
        .into_iter()
        .zip(achados)
        .filter_map(|(p, a)| Some((p?, a)))
        .collect();
    com_posicao.sort_by_key(|(p, _)| *p);
    com_posicao.truncate(limite);
    com_posicao.into_iter().map(|(_, a)| a).collect()
}

/// A posição de cada candidato pela semelhança de palavras com a pergunta (BM25 sobre os
/// próprios candidatos). `None`: nenhuma palavra em comum.
fn por_palavras(pergunta: &str, candidatos: &[&Achado]) -> Vec<Option<usize>> {
    let termos: HashSet<String> = raizes(pergunta).into_iter().collect();
    let textos: Vec<Vec<String>> = candidatos
        .iter()
        .map(|a| raizes(&format!("{} {}", a.titulo, a.trecho)))
        .collect();
    let total = textos.len() as f64;
    let media = textos.iter().map(Vec::len).sum::<usize>() as f64 / total.max(1.0);
    let raridade: HashMap<&str, f64> = termos
        .iter()
        .map(|t| {
            let com = textos.iter().filter(|x| x.contains(t)).count() as f64;
            (t.as_str(), (1.0 + (total - com + 0.5) / (com + 0.5)).ln())
        })
        .collect();
    let notas: Vec<f64> = textos
        .iter()
        .map(|texto| {
            let tamanho = 1.2 * (0.25 + 0.75 * texto.len() as f64 / media.max(1.0));
            termos
                .iter()
                .map(|t| {
                    let vezes = texto.iter().filter(|x| *x == t).count() as f64;
                    raridade[t.as_str()] * vezes * 2.2 / (vezes + tamanho)
                })
                .sum()
        })
        .collect();
    notas
        .iter()
        .map(|n| (*n > 0.0).then(|| notas.iter().filter(|m| *m > n).count()))
        .collect()
}
