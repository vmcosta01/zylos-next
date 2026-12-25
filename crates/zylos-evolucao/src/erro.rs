//! Erros do crate.

use std::path::Path;

/// Tudo que pode dar errado na evolução.
#[derive(Debug, thiserror::Error)]
pub enum ErroEvolucao {
    /// O `git` não está instalado ou o comando falhou.
    #[error("git falhou em `{comando}`: {saida}")]
    Git { comando: String, saida: String },
    /// O caminho sai da área gravável (camadas do conhecimento).
    #[error("caminho fora da área gravável: {0}")]
    CaminhoProibido(String),
    /// Erro de leitura ou escrita.
    #[error("E/S em {caminho}: {fonte}")]
    Io {
        caminho: String,
        #[source]
        fonte: std::io::Error,
    },
    /// JSON inválido num arquivo de estado.
    #[error("JSON inválido em {caminho}: {fonte}")]
    Json {
        caminho: String,
        #[source]
        fonte: serde_json::Error,
    },
    /// O teto do dia já foi atingido.
    #[error("orçamento do dia esgotado: US$ {gasto:.4} de US$ {teto:.2}")]
    OrcamentoEsgotado { gasto: f64, teto: f64 },
    /// O laço gastou o sub-teto dele (36.5); o diário pode ter sobra.
    #[error("o laço esgotou o sub-teto: US$ {gasto:.4} de US$ {sub_teto:.2}")]
    OrcamentoLacoEsgotado { gasto: f64, sub_teto: f64 },
    /// 63.2 — A cota do provedor está no limite numa janela (5 h, semana, mês).
    #[error("cota do provedor no limite na janela {janela}")]
    CotaBloqueada { janela: String },
    /// 63.2 — Não deu para medir a cota; para por cautela (não é "gastei demais").
    #[error("não consegui medir a cota do provedor: {motivo}")]
    CotaNaoMedida { motivo: String },
    /// O manifesto da superfície editável (36.7) é inválido.
    #[error("manifesto da superfície inválido: {0}")]
    Manifesto(String),
    /// O propositor da wiki (71.31) não devolveu uma proposta que se possa usar.
    #[error("propositor: {0}")]
    Propositor(String),
    /// Nada para gravar.
    #[error("mudança vazia")]
    MudancaVazia,
    /// O commit pedido não existe no conhecimento.
    #[error("commit não encontrado: {0}")]
    CommitDesconhecido(String),
    /// A proposta pedida não existe ou já foi decidida.
    #[error("proposta não encontrada ou já decidida: {0}")]
    PropostaDesconhecida(String),
    /// O livro de evidências recusou a entrada.
    #[error("livro de evidências: {0}")]
    Livro(String),
}

impl ErroEvolucao {
    pub(crate) fn io(caminho: &Path, fonte: std::io::Error) -> Self {
        Self::Io {
            caminho: caminho.display().to_string(),
            fonte,
        }
    }

    pub(crate) fn json(caminho: &Path, fonte: serde_json::Error) -> Self {
        Self::Json {
            caminho: caminho.display().to_string(),
            fonte,
        }
    }
}

/// Atalho.
pub type Resultado<T> = Result<T, ErroEvolucao>;
