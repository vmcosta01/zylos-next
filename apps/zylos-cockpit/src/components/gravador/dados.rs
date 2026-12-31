//! O que o app manda e recebe sobre as gravações (`gravacao.rs` do desktop).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    /// "parada", "gravando", "pausada", "fechando" ou "trabalhando".
    pub fase: String,
    pub nome: Option<String>,
    pub segundos: u64,
    pub trabalho: Option<String>,
    pub erro: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub nome: String,
    pub quando: u64,
    pub tem_roteiro: bool,
    pub tem_word: bool,
    pub tem_pdf: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conferencia {
    pub fotos: usize,
    pub tarjadas: usize,
    pub areas: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Montado {
    pub conferencia: Option<Conferencia>,
    pub aviso: Option<String>,
}

/// Retângulo em pontos da imagem original.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub largura: u32,
    pub altura: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aberta {
    pub guia: Option<Guia>,
    pub roteiro: String,
    pub fotos: Vec<String>,
    pub sem_conferir: Vec<String>,
    pub duracao_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guia {
    pub titulo: String,
    pub objetivo: String,
    pub em_maos: Vec<String>,
    pub passos: Vec<Passo>,
    pub quando_parar: Vec<String>,
    pub pronto: String,
    pub perguntas: Vec<Pergunta>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Passo {
    pub titulo: String,
    pub fazer: String,
    pub conferir: String,
    pub atencao: String,
    pub fotos: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pergunta {
    pub pergunta: String,
    pub resposta: String,
}

/// Uma por linha, sem as vazias.
pub fn linhas(texto: &str) -> Vec<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// 65000 → "1:05".
pub fn relogio(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}
