//! Governança no laço: toda chamada de ferramenta passa por aqui antes de rodar.
//!
//! Ordem no laço: esquema → **governança** → aprovação humana → ferramenta. O veredito
//! [`Veredito::Bloquear`] não tem aprovação possível; [`Veredito::ExigirAprovacao`] pede
//! aprovação mesmo para uma ferramenta em `[aprovacao] nunca`.
//!
//! A implementação de produção é [`GovernancaEgress`]: varre os argumentos das ferramentas
//! que mandam dados para fora (`Perfil::envia_para_fora`) atrás de segredos do operador,
//! chaves de API e dados pessoais, seguindo o `[egress]` do bot. [`SemGovernanca`] existe
//! só para testes do laço.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use zylos_egress::varredura::{self, Achado, Segredos, Tipo};
use zylos_ferramentas::Perfil;
use zylos_pensar::bots::SecaoEgress;
use zylos_pensar::conversa::ChamadaFerramenta;

/// O que a governança decidiu sobre uma chamada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    Liberar,
    /// Precisa de uma pessoa, com estes motivos (vão para o cartão de aprovação).
    ExigirAprovacao {
        motivos: Vec<String>,
    },
    /// Não roda, nem com aprovação.
    Bloquear {
        motivo: String,
    },
}

impl Veredito {
    pub fn nome(&self) -> &'static str {
        match self {
            Veredito::Liberar => "liberar",
            Veredito::ExigirAprovacao { .. } => "exigir_aprovacao",
            Veredito::Bloquear { .. } => "bloquear",
        }
    }
}

/// O que a governança sabe da execução.
#[derive(Debug, Clone)]
pub struct CtxGov<'a> {
    pub execucao_id: &'a str,
    pub bot: &'a str,
}

/// O veredito e os achados (tipo e caminho, nunca o texto) que o justificam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    #[serde(flatten)]
    pub veredito: Veredito,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub achados: Vec<Achado>,
}

impl Decisao {
    pub fn liberar() -> Self {
        Decisao {
            veredito: Veredito::Liberar,
            achados: Vec::new(),
        }
    }
}

#[async_trait]
pub trait Governanca: Send + Sync {
    /// Chamado depois da validação do esquema e antes da aprovação humana.
    async fn antes(
        &self,
        chamada: &ChamadaFerramenta,
        perfil: &Perfil,
        ctx: &CtxGov<'_>,
    ) -> Decisao;
}

/// Troca, nos argumentos, cada valor onde houve achado de segredo ou chave de API por
/// `"[removido pelo egress]"`. É o que vai para o rastro de uma chamada bloqueada.
pub fn redigir(argumentos: &serde_json::Value, achados: &[Achado]) -> serde_json::Value {
    let mut v = argumentos.clone();
    for a in achados
        .iter()
        .filter(|a| matches!(a.tipo, Tipo::Segredo | Tipo::ChaveApi))
    {
        if let Some(alvo) = apontar(&mut v, &a.caminho) {
            *alvo = serde_json::Value::String("[removido pelo egress]".into());
        }
    }
    v
}

/// Segue um caminho `$.a[0].b` (o formato de [`Achado::caminho`]).
fn apontar<'a>(v: &'a mut serde_json::Value, caminho: &str) -> Option<&'a mut serde_json::Value> {
    let mut atual = v;
    let resto = caminho.strip_prefix('$')?;
    let mut i = 0;
    let b = resto.as_bytes();
    while i < b.len() {
        match b[i] {
            b'.' => {
                let fim = resto[i + 1..]
                    .find(['.', '['])
                    .map(|n| i + 1 + n)
                    .unwrap_or(resto.len());
                atual = atual.get_mut(&resto[i + 1..fim])?;
                i = fim;
            }
            b'[' => {
                let fim = i + resto[i..].find(']')?;
                let n: usize = resto[i + 1..fim].parse().ok()?;
                atual = atual.get_mut(n)?;
                i = fim + 1;
            }
            _ => return None,
        }
    }
    Some(atual)
}

/// Libera tudo. Só para testes do laço.
pub struct SemGovernanca;

#[async_trait]
impl Governanca for SemGovernanca {
    async fn antes(&self, _: &ChamadaFerramenta, _: &Perfil, _: &CtxGov<'_>) -> Decisao {
        Decisao::liberar()
    }
}

/// Egress: varre os argumentos do que sai da máquina.
pub struct GovernancaEgress {
    bloquear: BTreeSet<Tipo>,
    aprovar: BTreeSet<Tipo>,
    permitir_dominios: Vec<String>,
    segredos: Arc<Segredos>,
}

impl Default for GovernancaEgress {
    fn default() -> Self {
        GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(Segredos::novo()))
    }
}

impl GovernancaEgress {
    /// `cfg` é o `[egress]` do bot; `segredos`, os valores do operador que nunca podem sair.
    pub fn novo(cfg: &SecaoEgress, segredos: Arc<Segredos>) -> Self {
        let tipos = |l: &[String]| l.iter().filter_map(|n| Tipo::de_nome(n)).collect();
        GovernancaEgress {
            bloquear: tipos(&cfg.bloquear),
            aprovar: tipos(&cfg.aprovar),
            permitir_dominios: cfg
                .permitir_dominios
                .iter()
                .map(|d| d.trim().trim_start_matches('.').to_ascii_lowercase())
                .filter(|d| !d.is_empty())
                .collect(),
            segredos,
        }
    }

    fn dominio_permitido(&self, host: &str) -> bool {
        self.permitir_dominios
            .iter()
            .any(|d| host == d || host.ends_with(&format!(".{d}")))
    }

    /// A decisão sem `async`, para quem não está num laço.
    pub fn decidir(&self, chamada: &ChamadaFerramenta, perfil: &Perfil) -> Decisao {
        if !perfil.envia_para_fora {
            return Decisao::liberar();
        }
        let achados = varredura::varrer(
            &chamada.argumentos,
            &perfil.campos_sensiveis,
            &self.segredos,
        );
        if achados.is_empty() {
            return Decisao::liberar();
        }
        let tipos: BTreeSet<Tipo> = achados.iter().map(|a| a.tipo).collect();
        let onde = |t: Tipo| {
            achados
                .iter()
                .filter(|a| a.tipo == t)
                .map(|a| a.caminho.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        // Segredo conhecido sempre bloqueia, mesmo fora da lista: não há caso legítimo.
        if let Some(t) = tipos
            .iter()
            .copied()
            .find(|t| *t == Tipo::Segredo || self.bloquear.contains(t))
        {
            return Decisao {
                veredito: Veredito::Bloquear {
                    motivo: format!(
                        "{} contém {} ({}); isto não pode sair da máquina",
                        perfil.nome,
                        t.rotulo(),
                        onde(t)
                    ),
                },
                achados,
            };
        }
        let hosts = varredura::hosts(&chamada.argumentos);
        if !hosts.is_empty() && hosts.iter().all(|h| self.dominio_permitido(h)) {
            return Decisao {
                veredito: Veredito::Liberar,
                achados,
            };
        }
        let motivos: Vec<String> = tipos
            .iter()
            .filter(|t| self.aprovar.contains(t))
            .map(|t| format!("contém {} ({})", t.rotulo(), onde(*t)))
            .collect();
        let veredito = if motivos.is_empty() {
            Veredito::Liberar
        } else {
            Veredito::ExigirAprovacao { motivos }
        };
        Decisao { veredito, achados }
    }
}

#[async_trait]
impl Governanca for GovernancaEgress {
    async fn antes(&self, chamada: &ChamadaFerramenta, perfil: &Perfil, _: &CtxGov<'_>) -> Decisao {
        self.decidir(chamada, perfil)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use zylos_ferramentas::Efeito;

    fn chamada(a: serde_json::Value) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "1".into(),
            nome: "slack.enviar".into(),
            argumentos: a,
        }
    }

    fn perfil(e: Efeito) -> Perfil {
        Perfil::novo("slack.enviar", "", json!({}), e)
    }

    #[test]
    fn os_tipos_do_bot_toml_sao_os_do_egress() {
        let nomes: Vec<&str> = Tipo::TODOS.iter().map(|t| t.nome()).collect();
        assert_eq!(nomes, zylos_pensar::bots::TIPOS_EGRESS);
    }

    #[test]
    fn segredo_bloqueia_cpf_pede_aprovacao_limpo_passa() {
        let mut s = Segredos::novo();
        s.acrescentar("chave-do-operador-123456");
        let g = GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(s));
        let p = perfil(Efeito::EscritaExterna);
        let d = g.decidir(&chamada(json!({"texto": "a chave-do-operador-123456"})), &p);
        assert!(matches!(d.veredito, Veredito::Bloquear { .. }), "{d:?}");
        let d = g.decidir(&chamada(json!({"texto": "cpf 529.982.247-25"})), &p);
        match d.veredito {
            Veredito::ExigirAprovacao { motivos } => {
                assert!(motivos[0].contains("CPF"), "{motivos:?}")
            }
            v => panic!("{v:?}"),
        }
        assert_eq!(
            g.decidir(&chamada(json!({"texto": "bom dia"})), &p),
            Decisao::liberar()
        );
        // E-mail não está em nenhuma lista por padrão: passa, mas o achado fica.
        let d = g.decidir(&chamada(json!({"texto": "ana@x.com"})), &p);
        assert_eq!(d.veredito, Veredito::Liberar);
        assert_eq!(d.achados.len(), 1);
    }

    #[test]
    fn so_varre_o_que_sai() {
        let g = GovernancaEgress::default();
        let d = g.decidir(
            &chamada(json!({"texto": "sk-ant-api03-abcdefghijklmnopqrstuvwxyz"})),
            &perfil(Efeito::EscritaLocal),
        );
        assert_eq!(d, Decisao::liberar());
    }

    #[test]
    fn dominio_permitido_dispensa_aprovacao_de_pii_mas_nao_de_segredo() {
        let cfg = SecaoEgress {
            permitir_dominios: vec!["empresa.com".into()],
            ..Default::default()
        };
        let g = GovernancaEgress::novo(&cfg, Arc::new(Segredos::novo()));
        let p = perfil(Efeito::Rede);
        let d = g.decidir(
            &chamada(json!({"url": "https://api.empresa.com/x", "cpf": "529.982.247-25"})),
            &p,
        );
        assert_eq!(d.veredito, Veredito::Liberar);
        let d = g.decidir(
            &chamada(json!({"url": "https://outra.com/x", "cpf": "529.982.247-25"})),
            &p,
        );
        assert!(matches!(d.veredito, Veredito::ExigirAprovacao { .. }));
        let d = g.decidir(
            &chamada(json!({"url": "https://api.empresa.com/x", "k": "ghp_abcdefghijklmnopqrstuvwxyz0123456789"})),
            &p,
        );
        assert!(matches!(d.veredito, Veredito::Bloquear { .. }));
    }

    #[test]
    fn redige_so_o_segredo() {
        let a = json!({"t": "ghp_abcdefghijklmnopqrstuvwxyz0123456789", "l": [{"x": "ok"}, {"x": "sk-ant-api03-abcdefghijklmnopqrstuvwxyz"}], "cpf": "529.982.247-25"});
        let achados = varredura::varrer(&a, &[], &Segredos::novo());
        let r = redigir(&a, &achados);
        assert_eq!(r["t"], "[removido pelo egress]");
        assert_eq!(r["l"][1]["x"], "[removido pelo egress]");
        assert_eq!(r["l"][0]["x"], "ok");
        assert_eq!(r["cpf"], "529.982.247-25");
    }

    #[test]
    fn motivo_nao_repete_o_segredo() {
        let mut s = Segredos::novo();
        s.acrescentar("valor-muito-secreto-99");
        let g = GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(s));
        let d = g.decidir(
            &chamada(json!({"texto": "valor-muito-secreto-99"})),
            &perfil(Efeito::EscritaExterna),
        );
        let j = serde_json::to_string(&d).unwrap();
        assert!(!j.contains("valor-muito"), "{j}");
    }
}
