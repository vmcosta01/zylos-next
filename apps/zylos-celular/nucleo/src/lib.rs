pub mod arquivos;
pub mod canal;
pub mod cofre;
pub mod espera;
pub mod notificar;
pub mod pareamento;
pub mod pin;
pub mod proxy;
pub mod sessao;
#[cfg(test)]
mod teste;
pub mod tls;
pub mod travas;

use thiserror::Error;

/// Erro do núcleo do celular. Nenhuma mensagem leva token nem código.
#[derive(Debug, Error)]
pub enum ErroNucleo {
    /// O PC respondeu com outra identidade; gere um QR novo.
    #[error("o PC respondeu com outra identidade; gere um QR novo")]
    OutraIdentidade,
    /// O PC não respondeu (conexão ou prazo).
    #[error("{0}")]
    ForaDoAlcance(String),
    /// O PC devolveu 401: o aparelho não é mais reconhecido.
    #[error("aparelho")]
    Desconectado,
    /// Código errado ou vencido.
    #[error("código errado ou vencido")]
    Codigo,
    /// Espere `segundos` antes de tentar de novo.
    #[error("espere {0} segundos")]
    Espere(u64),
    /// O PC recusou a operação.
    #[error("{0}")]
    Recusado(String),
    /// O convite (QR ou código) não pôde ser lido.
    #[error("{0}")]
    Convite(String),
    /// O cofre do aparelho falhou.
    #[error("{0}")]
    Cofre(String),
    /// Falha interna.
    #[error("{0}")]
    Interno(String),
    /// Ainda não há PIN neste aparelho.
    #[error("crie um PIN primeiro")]
    SemPin,
    /// O PIN não tem 6 dígitos ou é fácil demais.
    #[error("use 6 dígitos que não sejam uma sequência")]
    PinInvalido,
    /// O PIN atual não confere.
    #[error("PIN errado")]
    PinErrado,
    /// Erros demais: só o PC destrava.
    #[error("PIN travado; destrave no PC")]
    PinTravado,
}
