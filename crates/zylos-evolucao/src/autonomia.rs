//! 33.8 — Níveis de autonomia (decisão do Victor, 02/12/2026).
//!
//! | Nível | O que cabe | Como acontece |
//! |---|---|---|
//! | 0 | tudo | só observa: vira proposta, nada é aplicado |
//! | 1 | memória e skills próprias, arquivar | faz sozinho e conta no resumo diário |
//! | 2 | `ALMA.md`, skills de fora, plugins, permissões, PRs de código | sempre pede aprovação |
//! | piso | cofre, políticas, orçamentos, apagar | nunca sozinho: recusado aqui |
//!
//! A pessoa escolhe até onde a evolução vai sozinha ([`Politica::nivel`]): 0 ou 1. As ações
//! de nível 2 sempre pedem aprovação, e as do piso nunca passam por aqui.

use serde::{Deserialize, Serialize};

/// Até onde a evolução pode ir sem perguntar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    /// Só observa e propõe.
    Observar,
    /// Faz sozinho o que é de nível 1 e conta no resumo diário (padrão aprovado).
    #[default]
    Sozinho,
}

/// O que a evolução quer fazer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    /// Gravar ou corrigir uma memória que a própria evolução criou.
    MemoriaPropria,
    /// Gravar o rastro bruto ou a wiki por tópico.
    Wiki,
    /// Criar ou editar uma skill que a própria evolução escreveu.
    SkillPropria,
    /// Arquivar (mover para `arquivo/`, nunca apagar).
    Arquivar,
    /// Mudar a `ALMA.md` (o prompt) de um bot.
    Alma,
    /// Instalar ou editar uma skill de fora (ou escrita pela pessoa).
    SkillExterna,
    /// Gravar uma memória vinda de fora (sessões de outros agentes da máquina, F56.11).
    MemoriaExterna,
    /// Pôr uma lição nova no caderno da construção (90.3).
    LicaoConstrucao,
    /// Pôr um ensaio tirado de uma falha real entre os casos da melhoria noturna (115.4).
    Ensaio,
    /// Instalar um plugin (inclui os convertidos para WASM na trilha B).
    Plugin,
    /// Mudar permissões ou ferramentas de um bot.
    Permissao,
    /// Abrir PR de código.
    PrCodigo,
    /// Mexer no cofre.
    Cofre,
    /// Mudar políticas (egress, aprovação, sandbox).
    Politica,
    /// Mudar orçamentos e tetos (inclusive o desta evolução).
    Orcamento,
    /// Apagar qualquer coisa.
    Apagar,
}

/// A exigência de cada ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Exigencia {
    /// Nível 1: sozinho, com resumo.
    Nivel1,
    /// Nível 2: pede aprovação.
    Nivel2,
    /// Piso: nunca pela evolução.
    Nunca,
}

impl Acao {
    /// A exigência fixa da ação. Não é configurável: mudar isto é mudar política.
    pub fn exigencia(self) -> Exigencia {
        match self {
            Acao::MemoriaPropria | Acao::Wiki | Acao::SkillPropria | Acao::Arquivar => {
                Exigencia::Nivel1
            }
            Acao::Alma
            | Acao::SkillExterna
            | Acao::MemoriaExterna
            | Acao::LicaoConstrucao
            | Acao::Ensaio
            | Acao::Plugin
            | Acao::Permissao
            | Acao::PrCodigo => Exigencia::Nivel2,
            Acao::Cofre | Acao::Politica | Acao::Orcamento | Acao::Apagar => Exigencia::Nunca,
        }
    }

    /// Nome estável (o mesmo do JSON).
    pub fn nome(self) -> &'static str {
        match self {
            Acao::MemoriaPropria => "memoria_propria",
            Acao::Wiki => "wiki",
            Acao::SkillPropria => "skill_propria",
            Acao::Arquivar => "arquivar",
            Acao::Alma => "alma",
            Acao::SkillExterna => "skill_externa",
            Acao::MemoriaExterna => "memoria_externa",
            Acao::LicaoConstrucao => "licao_construcao",
            Acao::Ensaio => "ensaio",
            Acao::Plugin => "plugin",
            Acao::Permissao => "permissao",
            Acao::PrCodigo => "pr_codigo",
            Acao::Cofre => "cofre",
            Acao::Politica => "politica",
            Acao::Orcamento => "orcamento",
            Acao::Apagar => "apagar",
        }
    }
}

/// O que fazer com um pedido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Decisao {
    /// Aplica já e conta no resumo.
    Aplicar,
    /// Guarda como proposta e espera a pessoa.
    PedirAprovacao,
    /// Não faz.
    Recusar { motivo: String },
}

/// A política de autonomia em vigor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Politica {
    pub nivel: Nivel,
}

impl Politica {
    /// Decide uma ação.
    ///
    /// # Examples
    /// ```
    /// use zylos_evolucao::autonomia::{Acao, Decisao, Nivel, Politica};
    /// let p = Politica { nivel: Nivel::Sozinho };
    /// assert_eq!(p.decidir(Acao::MemoriaPropria), Decisao::Aplicar);
    /// assert_eq!(p.decidir(Acao::Alma), Decisao::PedirAprovacao);
    /// assert!(matches!(p.decidir(Acao::Apagar), Decisao::Recusar { .. }));
    /// ```
    pub fn decidir(&self, acao: Acao) -> Decisao {
        match (acao.exigencia(), self.nivel) {
            (Exigencia::Nunca, _) => Decisao::Recusar {
                motivo: format!(
                    "`{}` está no piso: a evolução nunca faz isso sozinha nem propõe",
                    acao.nome()
                ),
            },
            (Exigencia::Nivel2, _) => Decisao::PedirAprovacao,
            (Exigencia::Nivel1, Nivel::Sozinho) => Decisao::Aplicar,
            (Exigencia::Nivel1, Nivel::Observar) => Decisao::PedirAprovacao,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TODAS: [Acao; 16] = [
        Acao::MemoriaPropria,
        Acao::Wiki,
        Acao::SkillPropria,
        Acao::Arquivar,
        Acao::Alma,
        Acao::SkillExterna,
        Acao::MemoriaExterna,
        Acao::LicaoConstrucao,
        Acao::Ensaio,
        Acao::Plugin,
        Acao::Permissao,
        Acao::PrCodigo,
        Acao::Cofre,
        Acao::Politica,
        Acao::Orcamento,
        Acao::Apagar,
    ];

    #[test]
    fn piso_nunca_passa_em_nivel_nenhum() {
        for nivel in [Nivel::Observar, Nivel::Sozinho] {
            let p = Politica { nivel };
            for a in [Acao::Cofre, Acao::Politica, Acao::Orcamento, Acao::Apagar] {
                assert!(matches!(p.decidir(a), Decisao::Recusar { .. }), "{a:?}");
            }
        }
    }

    #[test]
    fn nivel_dois_sempre_pede() {
        for nivel in [Nivel::Observar, Nivel::Sozinho] {
            let p = Politica { nivel };
            for a in [
                Acao::Alma,
                Acao::SkillExterna,
                Acao::MemoriaExterna,
                Acao::LicaoConstrucao,
                Acao::Ensaio,
                Acao::Plugin,
                Acao::Permissao,
                Acao::PrCodigo,
            ] {
                assert_eq!(p.decidir(a), Decisao::PedirAprovacao, "{a:?}");
            }
        }
    }

    #[test]
    fn observar_nunca_aplica() {
        let p = Politica {
            nivel: Nivel::Observar,
        };
        assert!(TODAS.iter().all(|a| p.decidir(*a) != Decisao::Aplicar));
    }

    #[test]
    fn padrao_e_nivel_um_e_nome_bate_com_json() {
        assert_eq!(Politica::default().nivel, Nivel::Sozinho);
        for a in TODAS {
            let j = serde_json::to_value(a).unwrap_or_default();
            assert_eq!(j.as_str(), Some(a.nome()));
        }
    }
}
