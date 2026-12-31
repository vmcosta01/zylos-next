//! O caso gravado: o que veio de fora numa execução real.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_agente::{Execucao, Limites, TipoPasso};
use zylos_ferramentas::{Efeito, Perfil, Registro};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

use crate::contrato::Contrato;

/// Um caso de regressão (um arquivo `.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Caso {
    #[serde(default = "um")]
    pub versao: u32,
    pub id: String,
    pub titulo: String,
    /// O bug real: o que aconteceu, onde foi corrigido.
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub origem: Origem,
    pub pedido: PedidoGravado,
    /// As respostas do modelo, na ordem.
    pub respostas_modelo: Vec<RespostaGravada>,
    /// O perfil das ferramentas usadas (o replay prefere o perfil atual, quando existe).
    #[serde(default)]
    pub ferramentas: Vec<FerramentaGravada>,
    /// O que cada chamada devolveu. A chave é nome + argumentos, então uma chamada barrada no
    /// replay (que não roda) não desalinha as outras.
    #[serde(default)]
    pub saidas_ferramenta: Vec<SaidaGravada>,
    /// O que as pessoas decidiram nas aprovações e perguntas, na ordem.
    #[serde(default)]
    pub decisoes: Vec<DecisaoGravada>,
    pub contrato: Contrato,
    /// As falhas do contrato no código de antes da correção (o lado "fail" do fail-to-pass).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub falhou_antes: Vec<String>,
    /// Cartão de valor (54.10): obrigatório em caso gerado por agente ou minerador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cartao: Option<crate::cartao::Cartao>,
    /// Controles negativos (70.10): execuções parecidas em que a falha **não** aconteceu. O
    /// contrato deste caso não pode acusar nenhuma; o contrato próprio delas é ignorado.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controles: Vec<Caso>,
}

fn um() -> u32 {
    1
}

/// De onde o caso veio.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Origem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execucao_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot: Option<String>,
    /// Commit, PR ou incidente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referencia: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assinatura_falha: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoGravado {
    #[serde(default)]
    pub bot: String,
    #[serde(default)]
    pub sistema: String,
    pub tarefa: String,
    #[serde(default)]
    pub historico: Vec<Mensagem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limites: Option<Limites>,
    #[serde(default)]
    pub aprovacao: SecaoAprovacao,
}

/// Uma volta do modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RespostaGravada {
    #[serde(default)]
    pub texto: String,
    #[serde(default)]
    pub chamadas: Vec<ChamadaFerramenta>,
    /// O modelo recusou a tarefa.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recusa: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FerramentaGravada {
    pub perfil: Perfil,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaidaGravada {
    pub nome: String,
    pub argumentos: Value,
    #[serde(default)]
    pub texto: String,
    /// A ferramenta deu erro (com esta mensagem).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub erro: bool,
    /// Execução filha que a chamada abriu (`agente.delegar`), do passo da ferramenta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execucao_filha: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisaoGravada {
    pub aprovar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quem: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resposta: Option<String>,
}

fn texto(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            Parte::Imagem { .. } | Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Perfil de uma ferramenta que não existe neste processo (MCP, integração): aceita qualquer
/// argumento e é tratada como leitura.
pub(crate) fn perfil_generico(nome: &str) -> Perfil {
    Perfil::novo(
        nome,
        "ferramenta gravada",
        serde_json::json!({"type": "object"}),
        Efeito::Leitura,
    )
}

/// Monta o caso de uma execução gravada. `perfis` dá o perfil atual de cada ferramenta usada.
///
/// As saídas de ferramenta são as que voltaram ao modelo (já com cerca de conteúdo externo e
/// cortes), que é o que a execução guarda; para o laço, é a mesma informação.
pub fn caso_de_execucao(
    e: &Execucao,
    id: &str,
    titulo: &str,
    contrato: Contrato,
    perfis: &Registro,
) -> Caso {
    // As mensagens antes da tarefa são o histórico; a tarefa é a primeira do usuário depois.
    let inicio = e
        .mensagens
        .iter()
        .position(|m| matches!(m, Mensagem::Usuario { partes } if texto(partes) == e.tarefa))
        .unwrap_or(0);
    let historico = e.mensagens[..inicio].to_vec();
    let mut respostas = Vec::new();
    let mut chamadas: std::collections::HashMap<String, ChamadaFerramenta> = Default::default();
    let mut saidas = Vec::new();
    let mut nomes = std::collections::BTreeSet::new();
    let filhas: std::collections::HashMap<String, String> = e
        .passos
        .iter()
        .filter_map(|p| p.ferramenta())
        .filter_map(|d| Some((d.id_chamada, d.execucao_filha?)))
        .collect();
    for m in &e.mensagens[inicio..] {
        match m {
            Mensagem::Assistente {
                partes,
                chamadas: cs,
            } => {
                for c in cs {
                    chamadas.insert(c.id.clone(), c.clone());
                    nomes.insert(c.nome.clone());
                }
                respostas.push(RespostaGravada {
                    texto: texto(partes),
                    chamadas: cs.clone(),
                    recusa: false,
                });
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                if let Some(c) = chamadas.get(id_chamada) {
                    saidas.push(SaidaGravada {
                        nome: c.nome.clone(),
                        argumentos: c.argumentos.clone(),
                        texto: texto(partes),
                        erro: *erro,
                        execucao_filha: filhas.get(id_chamada).cloned(),
                    });
                }
            }
            Mensagem::Usuario { .. } => {}
        }
    }
    if e.motivo_fim == Some(zylos_agente::MotivoFim::Recusa) {
        if let Some(r) = respostas.last_mut() {
            r.recusa = true;
        }
    }
    let decisoes = e
        .passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Aprovacao)
        .map(|p| DecisaoGravada {
            aprovar: p.detalhe["decisao"] == "aprovada",
            motivo: p.detalhe["motivo"].as_str().map(str::to_string),
            quem: p.detalhe["quem"].as_str().map(str::to_string),
            resposta: p.detalhe["resposta"].as_str().map(str::to_string),
        })
        .collect();
    Caso {
        versao: 1,
        id: id.to_string(),
        titulo: titulo.to_string(),
        descricao: String::new(),
        origem: Origem {
            execucao_id: Some(e.id.clone()),
            bot: Some(e.bot.clone()),
            referencia: None,
            assinatura_falha: None,
        },
        pedido: PedidoGravado {
            bot: e.bot.clone(),
            sistema: e.sistema.clone(),
            tarefa: e.tarefa.clone(),
            historico,
            limites: Some(e.limites.clone()),
            aprovacao: e.aprovacao.clone(),
        },
        respostas_modelo: respostas,
        ferramentas: nomes
            .iter()
            .map(|n| FerramentaGravada {
                perfil: perfis
                    .perfil(n)
                    .cloned()
                    .unwrap_or_else(|| perfil_generico(n)),
            })
            .collect(),
        saidas_ferramenta: saidas,
        decisoes,
        contrato,
        falhou_antes: Vec::new(),
        cartao: None,
        controles: Vec::new(),
    }
}
