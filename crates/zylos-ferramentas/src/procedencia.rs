//! Procedência de um dado raspado: de onde ele veio.

use serde::{Deserialize, Serialize};

/// De onde veio o dado: fonte oficial, leitura local, cache, navegador, nuvem ou plano B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Procedencia {
    /// Fonte oficial (API ou página da fonte).
    ApiOficial,
    /// Lido agora, direto da fonte.
    #[default]
    Local,
    /// Veio do cache sem o site confirmar que ainda vale.
    Cache,
    /// Renderizado no navegador local.
    NavegadorLocal,
    /// Veio de um serviço em nuvem.
    Nuvem,
    /// Plano B, quando o caminho principal falhou.
    PlanoB,
}

impl Procedencia {
    /// Rótulo curto em português.
    pub fn rotulo(self) -> &'static str {
        match self {
            Procedencia::ApiOficial => "API oficial",
            Procedencia::Local => "local",
            Procedencia::Cache => "cache",
            Procedencia::NavegadorLocal => "navegador local",
            Procedencia::Nuvem => "nuvem",
            Procedencia::PlanoB => "plano B",
        }
    }

    /// O que vai ao lado da fonte no texto lido pelo modelo e pelo juiz; vazio se a prova é boa.
    pub fn marca(self) -> String {
        if self.prova_fraca() {
            format!(" [prova fraca: {}]", self.rotulo())
        } else {
            String::new()
        }
    }

    /// Se a prova é fraca: não foi visto agora na fonte.
    pub fn prova_fraca(self) -> bool {
        matches!(
            self,
            Procedencia::Cache | Procedencia::Nuvem | Procedencia::PlanoB
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cache_e_fraco_e_local_nao() {
        assert!(Procedencia::Cache.prova_fraca());
        assert!(Procedencia::Nuvem.prova_fraca());
        assert!(Procedencia::PlanoB.prova_fraca());
        assert!(!Procedencia::Local.prova_fraca());
        assert!(!Procedencia::ApiOficial.prova_fraca());
        assert!(!Procedencia::NavegadorLocal.prova_fraca());
    }

    #[test]
    fn padrao_e_local_e_rotulo_em_portugues() {
        assert_eq!(Procedencia::default(), Procedencia::Local);
        assert_eq!(Procedencia::Local.rotulo(), "local");
        assert_eq!(Procedencia::Cache.rotulo(), "cache");
        assert_eq!(Procedencia::NavegadorLocal.rotulo(), "navegador local");
    }
}
