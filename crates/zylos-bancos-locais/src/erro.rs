//! Erro com tipo, chance de dar certo de novo e remédio (F73.13).

use serde::{Deserialize, Serialize};

pub type Resultado<T> = Result<T, ErroBanco>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClasseErro {
    /// O pedido aponta para algo que não existe (tabela, coluna, página).
    Selecao,
    NaoReconhecido,
    NaoSuportado,
    Malformado,
    Truncado,
    Integridade,
    /// O banco mudou entre duas leituras.
    Mudou,
    Acesso,
    Io,
}

/// O que adianta fazer depois do erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NovaTentativa {
    /// A mesma chamada pode dar certo.
    Igual,
    /// Só com outros argumentos.
    ComOutroPedido,
    /// Recomeçar a leitura do início.
    DoInicio,
    /// Não adianta: falta algo fora da chamada.
    Nao,
}

impl ClasseErro {
    pub fn nova_tentativa(self) -> NovaTentativa {
        match self {
            ClasseErro::Io => NovaTentativa::Igual,
            ClasseErro::Selecao => NovaTentativa::ComOutroPedido,
            ClasseErro::Mudou => NovaTentativa::DoInicio,
            _ => NovaTentativa::Nao,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[error("{mensagem} (o que fazer: {remedio})")]
pub struct ErroBanco {
    pub classe: ClasseErro,
    pub mensagem: String,
    pub remedio: String,
}

impl ErroBanco {
    /// O remédio é obrigatório: um erro sem saída trava o agente.
    pub fn novo(
        classe: ClasseErro,
        mensagem: impl Into<String>,
        remedio: impl Into<String>,
    ) -> Self {
        Self {
            classe,
            mensagem: mensagem.into(),
            remedio: remedio.into(),
        }
    }
}

impl From<std::io::Error> for ErroBanco {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind;
        // Sem o caminho: a mensagem vai ao modelo.
        match e.kind() {
            ErrorKind::PermissionDenied => Self::novo(
                ClasseErro::Acesso,
                "sem permissão para ler o arquivo",
                "peça à pessoa para liberar a leitura ou feche o programa que o prende",
            ),
            ErrorKind::NotFound => Self::novo(
                ClasseErro::Selecao,
                "arquivo não encontrado",
                "procure de novo onde o dado mora",
            ),
            ErrorKind::UnexpectedEof => Self::novo(
                ClasseErro::Truncado,
                "o arquivo acaba antes do esperado",
                "copie o banco de novo com o programa fechado",
            ),
            k => Self::novo(
                ClasseErro::Io,
                format!("falha de leitura: {k}"),
                "tente de novo; se repetir, confira o disco",
            ),
        }
    }
}
