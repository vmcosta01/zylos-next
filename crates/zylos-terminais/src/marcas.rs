//! O que as marcas do shell (OSC 633/133) contam sobre um terminal aberto: se há comando
//! rodando, com que código o último terminou e em que pasta ele está (76.9).

pub use zylos_acp::terminal::{LeitorDeMarcas, TipoMarca};

/// Estado do shell lido das marcas 633, para mostrar na interface.
///
/// Não autenticado: qualquer programa pode imprimir uma marca, então isto
/// serve para mostrar, nunca para decidir permissão.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Situacao {
    /// Pasta atual, se o shell avisou.
    pub pasta: Option<String>,
    /// Código do último comando, se o shell avisou.
    pub codigo: Option<i32>,
    /// `Some(true)` rodando, `Some(false)` livre, `None` sem aviso ainda.
    pub ocupado: Option<bool>,
    /// `true` quando o shell avisou a pasta por marca (PastaCrua ou Cwd).
    pub avisa_pasta: bool,
}

impl Situacao {
    /// Aplica uma marca; as demais não mudam nada.
    pub fn aplicar(&mut self, tipo: &TipoMarca) {
        match tipo {
            TipoMarca::InicioComando => self.ocupado = Some(true),
            TipoMarca::FimComando { codigo } => {
                self.codigo = *codigo;
                // Só quem avisou o começo pode dizer que ficou livre.
                if self.ocupado.is_some() {
                    self.ocupado = Some(false);
                }
            }
            TipoMarca::Propriedade { chave, valor }
                if !valor.is_empty() && (chave == "Cwd" || chave == "PastaCrua") =>
            {
                self.pasta = Some(valor.clone());
                self.avisa_pasta = true;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn avisa_pasta_so_com_marca() {
        let mut s = Situacao::default();
        assert!(!s.avisa_pasta);
        s.aplicar(&TipoMarca::InicioComando);
        s.aplicar(&TipoMarca::FimComando { codigo: Some(0) });
        assert!(!s.avisa_pasta);
        s.aplicar(&TipoMarca::Propriedade {
            chave: "PastaCrua".into(),
            valor: "C:\\x".into(),
        });
        assert!(s.avisa_pasta);
        let mut s = Situacao::default();
        s.aplicar(&TipoMarca::Propriedade {
            chave: "Cwd".into(),
            valor: "/tmp".into(),
        });
        assert!(s.avisa_pasta);
    }

    #[test]
    fn situacao_ocupado_none_nao_vira_false() {
        let mut s = Situacao::default();
        s.aplicar(&TipoMarca::FimComando { codigo: Some(3) });
        assert_eq!(s.codigo, Some(3));
        assert_eq!(s.ocupado, None);
        s.aplicar(&TipoMarca::InicioComando);
        assert_eq!(s.ocupado, Some(true));
        s.aplicar(&TipoMarca::FimComando { codigo: None });
        assert_eq!(s.codigo, None);
        assert_eq!(s.ocupado, Some(false));
    }

    #[test]
    fn situacao_c_depois_d_e_pasta() {
        let mut s = Situacao::default();
        s.aplicar(&TipoMarca::Propriedade {
            chave: "Cwd".into(),
            valor: "/tmp".into(),
        });
        assert_eq!(s.pasta.as_deref(), Some("/tmp"));
        s.aplicar(&TipoMarca::Propriedade {
            chave: "PastaCrua".into(),
            valor: "".into(),
        });
        assert_eq!(s.pasta.as_deref(), Some("/tmp"));
        s.aplicar(&TipoMarca::InicioComando);
        s.aplicar(&TipoMarca::FimComando { codigo: Some(7) });
        assert_eq!(
            s,
            Situacao {
                pasta: Some("/tmp".into()),
                codigo: Some(7),
                ocupado: Some(false),
                avisa_pasta: true,
            }
        );
    }
}
