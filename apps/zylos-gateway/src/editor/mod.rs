//! Conversas abertas num editor de código (27.23 e 27.24): os arquivos, o terminal e os
//! servidores MCP que o bot usa são os do editor, pela ponte que o `zylos-cli acp` mantém.
//!
//! O contrato entre os dois lados está em [`zylos_ferramentas::editor`].

mod ferramentas;
mod ponte;

use std::path::Path;

use zylos_agente::PonteEditor;

pub(crate) use ferramentas::NoEditor;
pub(crate) use ponte::Endereco;
pub use ponte::{rotas, Pontes};

/// O que a execução guarda do editor ligado; `None` se ele não está ligado para esta pessoa.
pub(crate) fn uso(pontes: &Pontes, e: &Endereco) -> Option<PonteEditor> {
    pontes.anuncio(e).map(|a| PonteEditor {
        ponte: e.ponte.clone(),
        arquivos: a.arquivos,
        terminal: a.terminal,
        sistema: a.sistema,
        pasta: a.pasta,
        mesma_maquina: a.mesma_maquina,
    })
}

/// O editor abriu a mesma pasta em que o bot já trabalha?
pub(crate) fn mesma_pasta(uso: &PonteEditor, pasta_do_bot: Option<&Path>) -> bool {
    let canonica = |p: &Path| p.canonicalize().ok();
    uso.mesma_maquina
        && pasta_do_bot
            .and_then(canonica)
            .is_some_and(|p| canonica(Path::new(&uso.pasta)) == Some(p))
}
