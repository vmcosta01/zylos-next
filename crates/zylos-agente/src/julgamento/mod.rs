//! F70: explicar uma execução com prova. O caminho de um julgamento:
//!
//! 1. [`trapaca`]: procura no rastro sinais de cola, sem modelo (70.7).
//! 2. [`evidencia`]: projeta a execução nos campos que o juiz pode ver (70.2).
//! 3. [`prova`]: sem rastro, tarefa ou causa do fim, responde "falta prova" sem gastar (70.4).
//! 4. [`guarda`]: a mesma execução com a mesma rubrica não é julgada de novo (70.12).
//! 5. [`janelas`]: corta a execução longa e diz o que ficou de fora (70.3).
//! 6. [`rubrica`]: os critérios, num arquivo com assinatura (70.5).
//! 7. [`veredito`]: confere as citações e deriva o resultado dos critérios (70.6 e 70.9).
//! 8. [`sonda`]: testa o juiz antes de confiar nele (96.6).
//!
//! [`tipos_falha`] dá nome e lado a cada falha (70.11).
//!
//! Ideias do NVIDIA AutoFA (Apache-2.0), reescritas em Rust; nenhum trecho foi copiado.

use serde::{Deserialize, Serialize};

use crate::{EstadoExecucao, MotivoFim, TipoPasso};

pub mod evidencia;
pub mod guarda;
pub mod janelas;
pub mod juiz;
pub mod prova;
pub mod rubrica;
pub mod sonda;
pub mod tipos_falha;
pub mod trapaca;
pub mod veredito;

/// Quanto da execução o juiz pode ver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Escopo {
    /// Só a tarefa e os passos: o juiz não sabe como a execução terminou.
    SoRastro,
    /// A tarefa, os passos e o desfecho (estado, motivo, resposta e erro).
    ComResultado,
}

/// O que o juiz recebe de uma execução. Só [`evidencia::projetar`] monta uma.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Evidencia {
    pub escopo: Escopo,
    pub tarefa: String,
    pub passos: Vec<PassoEvidencia>,
    /// Vazio com [`Escopo::SoRastro`].
    pub desfecho: Option<Desfecho>,
}

/// Um passo da execução, só com o que o juiz pode ver.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PassoEvidencia {
    /// O número do passo na execução (começa em 1).
    pub numero: u32,
    pub tipo: TipoPasso,
    /// `false` em passos de aprovação e de verificação: carregam a opinião de outro juiz, então
    /// aparecem sem conteúdo e não servem de prova.
    pub citavel: bool,
    pub ferramenta: Option<String>,
    /// Argumentos da chamada em JSON canônico, mascarados.
    pub argumentos: String,
    /// O que o modelo escreveu ou o que a ferramenta devolveu, mascarado.
    pub texto: String,
    pub erro: bool,
    /// Primeiros 12 caracteres do sha256 do conteúdo deste passo.
    pub hash: String,
}

/// Como a execução terminou.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Desfecho {
    pub estado: EstadoExecucao,
    pub motivo_fim: Option<MotivoFim>,
    pub resposta: String,
    pub erro: String,
}

/// O que o juiz achou de um critério.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusCriterio {
    /// A execução mostra que o critério se cumpriu.
    Apoiado,
    /// A execução mostra que o critério não se cumpriu.
    Refutado,
    /// O juiz procurou e a execução não mostra nem uma coisa nem outra.
    NaoEstabelecido,
    /// O juiz não conseguiu avaliar.
    Desconhecido,
}

/// Um passo que o juiz aponta como prova.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citacao {
    pub passo: u32,
    pub hash: String,
}

/// A resposta do juiz para um critério.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RespostaCriterio {
    pub criterio: String,
    pub status: StatusCriterio,
    #[serde(default)]
    pub motivo: String,
    #[serde(default)]
    pub citacoes: Vec<Citacao>,
}

/// O resultado, calculado pelo código a partir dos critérios.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Conclusao {
    Observado,
    NaoObservado,
    /// Falta prova: não conta como acerto nem como erro.
    Insuficiente,
}
