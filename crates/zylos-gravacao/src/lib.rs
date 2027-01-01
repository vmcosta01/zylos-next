//! Ensinar uma tarefa gravando a tela (F65.17): a pessoa grava o procedimento falando o que faz,
//! e a gravação vira um roteiro em Markdown, com a fala, os cliques, as pausas e as fotos. O
//! roteiro alimenta a entrevista de tarefa (F47.1), que escreve a skill.
//!
//! - [`capturar`]: grava a tela e o microfone com o ffmpeg e anota os cliques (Windows). O que a
//!   pessoa digita nunca é anotado: ali passam senhas.
//! - [`midia`]: roda o ffmpeg e o whisper.cpp, com cancelamento.
//! - [`transcricao`]: lê e limpa a saída do whisper.cpp (também usada em `zylos audiencia`).
//! - [`fotos`]: escolhe os momentos e tira as fotos do vídeo.
//! - [`marcas`]: o arquivo `marcas.jsonl`, uma marca por linha.
//! - [`roteiro`]: monta o Markdown.
//! - [`processar`]: junta tudo.
//! - [`guia`]: o passo a passo com fotos, para outra pessoa seguir, em Word.
//! - [`tarja`]: cobre dados sigilosos nas fotos e nos textos.
//! - [`cortar`]: tira um trecho do vídeo.
//!
//! Tudo roda nesta máquina: não há aqui caminho para mandar vídeo, áudio ou foto para fora.

pub mod capturar;
pub mod cortar;
pub mod fotos;
pub mod guia;
pub mod marcas;
pub mod midia;
pub mod processar;
pub mod rapida;
pub mod roteiro;
pub mod tarja;
pub mod transcricao;

/// O que pode dar errado ao gravar ou ao transformar a gravação em roteiro.
#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// Falta instalar ou configurar algo; o texto diz o quê.
    #[error("{0}")]
    Falta(String),
    /// Um programa externo terminou com erro.
    #[error("o {nome} falhou: {detalhe}")]
    Programa { nome: String, detalhe: String },
    #[error("cancelado")]
    Cancelado,
    #[error("{caminho}: {origem}")]
    Arquivo {
        caminho: String,
        origem: std::io::Error,
    },
    /// Arquivo ou resposta fora do formato esperado.
    #[error("{0}")]
    Formato(String),
}

impl Erro {
    /// Para `map_err`: junta o caminho ao erro do sistema.
    pub(crate) fn arquivo(caminho: &std::path::Path) -> impl FnOnce(std::io::Error) -> Erro + '_ {
        move |origem| Erro::Arquivo {
            caminho: caminho.display().to_string(),
            origem,
        }
    }
}
