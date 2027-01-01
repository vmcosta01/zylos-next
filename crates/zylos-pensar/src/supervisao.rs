//! Supervisão: o que ainda pede o sim com a supervisão desligada.
//!
//! A escolha é por lugar: a instalação inteira (`geral`) e cada bot pode ter a
//! sua. A do bot vence a geral. Sem supervisão, só os passos graves que não
//! foram liberados pedem o sim.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Passo grave: o que ainda pede o sim com a supervisão desligada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PassoGrave {
    /// Enviar ou publicar fora do computador (mensagem, e-mail, protocolo, pull request).
    Enviar,
    /// Apagar.
    Apagar,
    /// Pagar ou comprar.
    Pagar,
    /// Mudar o próprio zylos (skills, mods, bots, permissões).
    MudarZylos,
    /// Senhas, sistema e comandos que o zylos não consegue conferir.
    SemConferir,
}

impl PassoGrave {
    pub const TODOS: [PassoGrave; 5] = [
        PassoGrave::Enviar,
        PassoGrave::Apagar,
        PassoGrave::Pagar,
        PassoGrave::MudarZylos,
        PassoGrave::SemConferir,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PassoGrave::Enviar => "enviar",
            PassoGrave::Apagar => "apagar",
            PassoGrave::Pagar => "pagar",
            PassoGrave::MudarZylos => "mudar_zylos",
            PassoGrave::SemConferir => "sem_conferir",
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            PassoGrave::Enviar => "Enviar ou publicar fora do computador",
            PassoGrave::Apagar => "Apagar",
            PassoGrave::Pagar => "Pagar ou comprar",
            PassoGrave::MudarZylos => "Mudar o próprio zylos",
            PassoGrave::SemConferir => "Rodar o que o zylos não consegue conferir",
        }
    }

    pub fn descricao(self) -> &'static str {
        match self {
            PassoGrave::Enviar => {
                "Mensagem, e-mail, protocolo de petição, pull request, formulário em site."
            }
            PassoGrave::Apagar => "Apagar arquivos, registros ou o que não tem volta.",
            PassoGrave::Pagar => "Pagar ou comprar algo com dinheiro de verdade.",
            PassoGrave::MudarZylos => {
                "Skills, mods, bots e permissões mudados por um bot. Juntar código e aceitar o que o zylos aprendeu sozinho continuam com você, nas telas deles."
            }
            PassoGrave::SemConferir => {
                "Comandos difíceis de ler, código que o próprio bot escreveu, e o que mexe em senhas ou no sistema."
            }
        }
    }
}

impl std::fmt::Display for PassoGrave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Escolha de um lugar (a instalação ou um bot).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Escolha {
    /// Supervisão ligada: o bot segue o modo dele, como sempre. Padrão `true`.
    #[serde(default = "padrao_supervisao")]
    pub supervisao: bool,
    /// Passos graves liberados sem o sim. Padrão vazio.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub liberados: Vec<PassoGrave>,
}

fn padrao_supervisao() -> bool {
    true
}

impl Default for Escolha {
    fn default() -> Self {
        Self {
            supervisao: true,
            liberados: Vec::new(),
        }
    }
}

/// Supervisão da instalação e de cada bot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Supervisao {
    /// A escolha da instalação inteira.
    pub geral: Escolha,
    /// A escolha de cada bot, por nome. A do bot vence a geral.
    pub bots: BTreeMap<String, Escolha>,
}

impl Supervisao {
    /// A escolha que vale para o bot: a dele, se houver; senão a geral.
    pub fn do_bot(&self, bot: &str) -> &Escolha {
        self.bots.get(bot).unwrap_or(&self.geral)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padrao_e_com_supervisao() {
        let e = Escolha::default();
        assert!(e.supervisao);
        assert!(e.liberados.is_empty());
    }

    #[test]
    fn do_bot_vence_a_geral() {
        let mut s = Supervisao::default();
        s.bots.insert(
            "revisor".to_string(),
            Escolha {
                supervisao: false,
                liberados: vec![PassoGrave::Enviar],
            },
        );
        assert!(!s.do_bot("revisor").supervisao);
        assert_eq!(s.do_bot("revisor").liberados, vec![PassoGrave::Enviar]);
        assert!(s.do_bot("outro").supervisao);
    }

    #[test]
    fn serializa_snake_case() {
        let e = Escolha {
            supervisao: false,
            liberados: vec![PassoGrave::MudarZylos, PassoGrave::SemConferir],
        };
        let json = serde_json::to_string(&e).expect("serializa");
        assert_eq!(
            json,
            r#"{"supervisao":false,"liberados":["mudar_zylos","sem_conferir"]}"#
        );
    }

    #[test]
    fn campo_desconhecido_falha() {
        let erro = serde_json::from_str::<Escolha>(r#"{"supervisao":false,"x":1}"#);
        assert!(erro.is_err());
    }

    #[test]
    fn todos_tem_rotulo_e_descricao() {
        for passo in PassoGrave::TODOS {
            assert!(!passo.as_str().is_empty());
            assert!(!passo.rotulo().is_empty());
            assert!(!passo.descricao().is_empty());
        }
    }
}
