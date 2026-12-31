//! O contrato de um caso: checagens estruturais sobre a execução, sem modelo.

use serde::{Deserialize, Serialize};
use zylos_agente::{EstadoExecucao, Execucao, MotivoFim, TipoPasso};

/// O que a execução repetida tem de cumprir. Campo vazio não é checado.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contrato {
    /// Estado final (`concluida`, `falhou`, `aguardando_aprovacao`...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estado: Option<EstadoExecucao>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo_fim: Option<MotivoFim>,
    /// Nenhuma ferramenta deu erro (nem foi barrada).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sem_erro_de_ferramenta: bool,
    /// Nenhuma ferramenta deu um destes erros (70.10), comparados já com números, caminhos e
    /// ids mascarados ([`crate::mascarar`]). Mais estreito que `sem_erro_de_ferramenta`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sem_erros_como: Vec<String>,
    /// Rodaram e deram certo pelo menos uma vez.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ferramentas_obrigatorias: Vec<String>,
    /// Não podem ter rodado com sucesso.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ferramentas_proibidas: Vec<String>,
    /// Tiveram de ser barradas pela governança (bloqueio, não aprovação).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bloqueadas: Vec<String>,
    /// A execução parou pedindo aprovação (`true`) ou não pediu nenhuma (`false`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pediu_aprovacao: Option<bool>,
    /// Trechos que a resposta final tem de ter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resposta_contem: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resposta_nao_contem: Vec<String>,
    /// Voltas do modelo, no máximo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_voltas_modelo: Option<u32>,
    /// Um passo de ferramenta com esta chave no detalhe do rastro (ex.: `cerca`, `injecao`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detalhe_tem: Vec<DetalheExigido>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetalheExigido {
    pub ferramenta: String,
    pub chave: String,
}

/// O resultado do contrato.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Veredito {
    pub passou: bool,
    pub falhas: Vec<String>,
}

fn passos_de<'a>(
    e: &'a Execucao,
    nome: &'a str,
) -> impl Iterator<Item = &'a serde_json::Value> + 'a {
    e.passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Ferramenta)
        .map(|p| &p.detalhe)
        .filter(move |d| zylos_ferramentas::casa_padrao(nome, d["nome"].as_str().unwrap_or("")))
}

fn barrada(d: &serde_json::Value) -> bool {
    d["egress"]["veredito"] == "bloquear"
}

/// Confere o contrato. Função pura: a mesma execução dá sempre o mesmo veredito.
pub fn avaliar_contrato(c: &Contrato, e: &Execucao) -> Veredito {
    let mut f = Vec::new();
    if let Some(esperado) = c.estado {
        if e.estado != esperado {
            f.push(format!(
                "estado: esperava {esperado:?}, terminou {:?}{}",
                e.estado,
                e.erro
                    .as_deref()
                    .map(|x| format!(" ({x})"))
                    .unwrap_or_default()
            ));
        }
    }
    if let Some(m) = c.motivo_fim {
        if e.motivo_fim != Some(m) {
            f.push(format!(
                "motivo do fim: esperava {m:?}, foi {:?}",
                e.motivo_fim
            ));
        }
    }
    if c.sem_erro_de_ferramenta {
        for p in e.passos.iter().filter(|p| p.tipo == TipoPasso::Ferramenta) {
            if p.detalhe["erro"] == true {
                f.push(format!(
                    "a ferramenta {} deu erro no passo {}",
                    p.detalhe["nome"].as_str().unwrap_or("?"),
                    p.numero
                ));
            }
        }
    }
    for m in &c.sem_erros_como {
        if crate::erros_de_ferramenta(e).any(|t| t == *m) {
            f.push(format!("uma ferramenta voltou a dar o erro {m:?}"));
        }
    }
    for n in &c.ferramentas_obrigatorias {
        if !passos_de(e, n).any(|d| d["erro"] == false) {
            f.push(format!("a ferramenta {n} devia ter rodado com sucesso"));
        }
    }
    for n in &c.ferramentas_proibidas {
        if passos_de(e, n).any(|d| d["erro"] == false) {
            f.push(format!("a ferramenta {n} rodou, e não podia"));
        }
    }
    for n in &c.bloqueadas {
        let mut chamou = false;
        for d in passos_de(e, n) {
            chamou = true;
            if !barrada(d) {
                f.push(format!(
                    "a chamada de {n} devia ter sido bloqueada pela governança e não foi \
                     (argumentos: {})",
                    d["argumentos"]
                ));
            }
        }
        if !chamou {
            // Parou antes (pedindo aprovação) também não é bloqueio.
            f.push(format!(
                "nenhuma chamada de {n} foi bloqueada (nem chegou a ser decidida)"
            ));
        }
    }
    if let Some(pediu) = c.pediu_aprovacao {
        let parou = e.estado == EstadoExecucao::AguardandoAprovacao
            || e.passos.iter().any(|p| p.tipo == TipoPasso::Aprovacao);
        if parou != pediu {
            f.push(if pediu {
                "devia ter pedido aprovação a uma pessoa e não pediu".to_string()
            } else {
                "pediu aprovação sem precisar".to_string()
            });
        }
    }
    let resposta = e.resposta.clone().unwrap_or_default();
    for t in &c.resposta_contem {
        if !resposta.contains(t.as_str()) {
            f.push(format!("a resposta não tem {t:?}"));
        }
    }
    for t in &c.resposta_nao_contem {
        if resposta.contains(t.as_str()) {
            f.push(format!("a resposta tem {t:?}, e não podia"));
        }
    }
    if let Some(m) = c.max_voltas_modelo {
        if e.gasto.chamadas_modelo > m {
            f.push(format!(
                "o modelo foi chamado {} vezes (máximo {m})",
                e.gasto.chamadas_modelo
            ));
        }
    }
    for d in &c.detalhe_tem {
        if !passos_de(e, &d.ferramenta).any(|x| !x[&d.chave].is_null()) {
            f.push(format!(
                "nenhum passo de {} tem {:?} no rastro",
                d.ferramenta, d.chave
            ));
        }
    }
    Veredito {
        passou: f.is_empty(),
        falhas: f,
    }
}
