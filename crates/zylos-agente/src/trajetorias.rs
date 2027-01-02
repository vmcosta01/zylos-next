//! Trajetórias para ajuste fino (F25.1n), na linha do smithtune (langchain-ai/smithtune): as
//! execuções que deram certo viram exemplos de treino no formato de chat com ferramentas da
//! OpenAI (`{"messages": [...], "tools": [...]}`, uma linha por exemplo), que Fireworks,
//! Together, OpenAI e o `trl` leem.
//!
//! O que fica de fora, e por quê (o `descartadas` diz):
//!
//! - `nao_concluida`: falhou, foi cancelada ou parou no limite.
//! - `pendente`: ainda espera aprovação.
//! - `erro_de_ferramenta`: alguma ferramenta falhou (a não ser com `aceitar_erros`).
//! - `compactada`: o histórico foi resumido no meio; a conversa guardada não é a que o modelo viu.
//! - `dado_sensivel`: o egress achou segredo ou dado pessoal, ou houve suspeita de injeção.
//!   Treino não deve aprender nem guardar isso.
//!
//! A divisão treino/validação é pelo hash do id com uma semente: a mesma execução cai sempre
//! do mesmo lado, e uma execução nova não embaralha as antigas.

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{nome_no_fio, DefinicaoFerramenta, Mensagem, Parte};

use crate::{EstadoExecucao, Execucao, TipoPasso};

/// Por que uma execução ficou de fora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Descarte {
    NaoConcluida,
    Pendente,
    ErroDeFerramenta,
    Compactada,
    DadoSensivel,
}

fn texto(partes: &[Parte]) -> String {
    partes
        .iter()
        .map(|p| match p {
            Parte::Texto { texto } => texto.as_str(),
            Parte::Imagem { .. } => "[imagem]",
            // O raciocínio escondido do modelo não entra no treino.
            Parte::Raciocinio { .. } => "",
            // Bloco desconhecido da API (ferramenta do servidor etc.): não é texto.
            Parte::Bloco { .. } => "",
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Por que a execução não serve, ou `None` se serve.
pub fn motivo_de_fora(e: &Execucao, aceitar_erros: bool) -> Option<Descarte> {
    if !e.pendentes.is_empty() {
        return Some(Descarte::Pendente);
    }
    if e.estado != EstadoExecucao::Concluida {
        return Some(Descarte::NaoConcluida);
    }
    if e.passos
        .iter()
        .any(|p| matches!(p.tipo, TipoPasso::Compactacao))
    {
        return Some(Descarte::Compactada);
    }
    let sensivel = e.passos.iter().any(|p| {
        let eg = &p.detalhe["egress"];
        eg["achados"].as_array().is_some_and(|a| !a.is_empty())
            || p.detalhe["injecao"]["suspeita"].as_bool() == Some(true)
    });
    if sensivel {
        return Some(Descarte::DadoSensivel);
    }
    if !aceitar_erros
        && e.mensagens
            .iter()
            .any(|m| matches!(m, Mensagem::ResultadoFerramenta { erro: true, .. }))
    {
        return Some(Descarte::ErroDeFerramenta);
    }
    None
}

/// Um exemplo de treino. `defs` dá a definição de cada ferramenta usada.
pub fn para_sft(e: &Execucao, defs: &dyn Fn(&str) -> Option<DefinicaoFerramenta>) -> Value {
    let mut msgs = Vec::new();
    if !e.sistema.trim().is_empty() {
        msgs.push(json!({"role": "system", "content": e.sistema}));
    }
    let mut usadas: Vec<String> = Vec::new();
    for m in &e.mensagens {
        match m {
            Mensagem::Usuario { partes } => {
                msgs.push(json!({"role": "user", "content": texto(partes)}));
            }
            Mensagem::Assistente { partes, chamadas } => {
                let mut a = json!({"role": "assistant"});
                let t = texto(partes);
                if !t.is_empty() || chamadas.is_empty() {
                    a["content"] = json!(t);
                }
                if !chamadas.is_empty() {
                    a["tool_calls"] = Value::Array(
                        chamadas
                            .iter()
                            .map(|c| {
                                if !usadas.contains(&c.nome) {
                                    usadas.push(c.nome.clone());
                                }
                                json!({
                                    "id": c.id,
                                    "type": "function",
                                    "function": {"name": nome_no_fio(&c.nome), "arguments": c.argumentos.to_string()}
                                })
                            })
                            .collect(),
                    );
                }
                msgs.push(a);
            }
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } => msgs.push(
                json!({"role": "tool", "tool_call_id": id_chamada, "content": texto(partes)}),
            ),
        }
    }
    let termina_com_resposta = matches!(
        e.mensagens.last(),
        Some(Mensagem::Assistente { chamadas, .. }) if chamadas.is_empty()
    );
    if !termina_com_resposta {
        if let Some(r) = &e.resposta {
            msgs.push(json!({"role": "assistant", "content": r}));
        }
    }
    let mut v = json!({"messages": msgs});
    let tools: Vec<Value> = usadas
        .iter()
        .filter_map(|n| defs(n))
        .map(|d| {
            json!({"type": "function", "function": {
                "name": nome_no_fio(&d.nome),
                "description": d.descricao,
                "parameters": d.esquema,
            }})
        })
        .collect();
    if !tools.is_empty() {
        v["tools"] = Value::Array(tools);
    }
    v
}

/// `true` se a execução vai para a validação.
pub fn na_validacao(id: &str, semente: &str, fracao: f64) -> bool {
    if fracao <= 0.0 {
        return false;
    }
    let h = Sha256::digest(format!("{semente}:{id}").as_bytes());
    let n = u64::from_be_bytes(h[..8].try_into().expect("8 bytes"));
    (n as f64 / u64::MAX as f64) < fracao.min(1.0)
}

/// O conjunto exportado.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Exportacao {
    pub treino: Vec<Value>,
    pub validacao: Vec<Value>,
    /// Ids na ordem das linhas: `treino` e depois `validacao`.
    pub manifesto: Vec<Value>,
    pub descartadas: Vec<Value>,
}

/// Exporta as execuções (na ordem dada).
pub fn exportar(
    execucoes: &[Execucao],
    defs: &dyn Fn(&str) -> Option<DefinicaoFerramenta>,
    aceitar_erros: bool,
    fracao_validacao: f64,
    semente: &str,
) -> Exportacao {
    let mut x = Exportacao::default();
    let mut man_val = Vec::new();
    for e in execucoes {
        if let Some(m) = motivo_de_fora(e, aceitar_erros) {
            x.descartadas.push(json!({"id": e.id, "motivo": m}));
            continue;
        }
        let ex = para_sft(e, defs);
        let item = json!({"id": e.id, "bot": e.bot});
        if na_validacao(&e.id, semente, fracao_validacao) {
            x.validacao.push(ex);
            man_val.push(json!({"conjunto": "validacao", "execucao": item}));
        } else {
            x.treino.push(ex);
            x.manifesto
                .push(json!({"conjunto": "treino", "execucao": item}));
        }
    }
    x.manifesto.extend(man_val);
    x
}

/// Motivo de um exemplo de decisor descartado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DescarteDecisor {
    /// A opção certa não está entre as opções do caso.
    AlvoInvalido,
}

/// Exporta os exemplos do decisor (na ordem dada).
///
/// Cada exemplo vira uma linha JSON com `id`, `ponto` (rótulo do ponto
/// de decisão), `estado`, `opcoes` (id e descrição), `alvo` (a opção
/// certa), `regra` (a escolha da regra), `sombra` (pares id/prob
/// ou `null`) e `fonte`. A divisão treino/validação usa
/// [`na_validacao`] sobre o id do caso com a semente dada; o
/// manifesto lista primeiro o treino e depois a validação, cada
/// entrada com `conjunto` e `caso` (`id` e `ponto`). Exemplos cujo
/// alvo não está entre as opções vão para `descartadas`, com o
/// motivo [`DescarteDecisor::AlvoInvalido`].
pub fn exportar_decisor(
    exemplos: &[zylos_decisor::registro::Exemplo],
    fracao_validacao: f64,
    semente: &str,
) -> Exportacao {
    let mut x = Exportacao::default();
    let mut man_val = Vec::new();
    for exemplo in exemplos {
        let caso = &exemplo.caso;
        if !caso
            .opcoes
            .iter()
            .any(|opcao| opcao.id == exemplo.opcao_certa)
        {
            x.descartadas.push(json!({
            "id": caso.id,
             "motivo": DescarteDecisor::AlvoInvalido,
            }));
            continue;
        }
        let sombra = exemplo.sombra.as_ref().map(|distribuicao| {
            Value::Array(
                distribuicao
                    .pares()
                    .iter()
                    .map(|(id, prob)| Value::Array(vec![Value::String(id.clone()), json!(prob)]))
                    .collect(),
            )
        });
        let linha = json!({
        "id": caso.id,
         "ponto": caso.ponto.rotulo(),
        "estado": caso.estado,
        "opcoes": caso.opcoes.iter().map(|opcao| json!({
        "id": opcao.id,
         "descricao": opcao.descricao,
          })).collect::<Vec<_>>(),
        "alvo": exemplo.opcao_certa,
         "regra": exemplo.escolha_da_regra,
        "sombra": sombra,
        "fonte": exemplo.fonte,
        });
        let item = json!({"id": caso.id, "ponto": caso.ponto.rotulo()});
        if na_validacao(&caso.id, semente, fracao_validacao) {
            x.validacao.push(linha);
            man_val.push(json!({"conjunto": "validacao", "caso": item}));
        } else {
            x.treino.push(linha);
            x.manifesto
                .push(json!({"conjunto": "treino", "caso": item}));
        }
    }
    x.manifesto.extend(man_val);
    x
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{Limites, PedidoExecucao};
    use zylos_pensar::bots::SecaoAprovacao;
    use zylos_pensar::conversa::ChamadaFerramenta;

    pub(crate) fn exec(id: &str) -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "pesquisa".into(),
            sistema: "Você pesquisa.".into(),
            tarefa: "Qual a capital?".into(),
            historico: vec![],
            limites: Limites::default(),
            aprovacao: SecaoAprovacao::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.id = id.into();
        e.mensagens = vec![
            Mensagem::usuario("Qual a capital?"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "web.buscar".into(),
                    argumentos: json!({"consulta": "capital"}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![
                    Parte::texto("Brasília"),
                    Parte::Imagem {
                        mime: "image/png".into(),
                        base64: "AAAA".into(),
                    },
                ],
                erro: false,
            },
            Mensagem::Assistente {
                partes: vec![Parte::texto("É Brasília.")],
                chamadas: vec![],
            },
        ];
        e.estado = EstadoExecucao::Concluida;
        e.resposta = Some("É Brasília.".into());
        e
    }

    fn defs(n: &str) -> Option<DefinicaoFerramenta> {
        (n == "web.buscar").then(|| DefinicaoFerramenta {
            nome: n.into(),
            descricao: "Busca na web.".into(),
            esquema: json!({"type": "object", "properties": {"consulta": {"type": "string"}}}),
        })
    }

    #[test]
    fn exemplo_no_formato_de_chat_com_ferramentas() {
        let v = para_sft(&exec("a"), &defs);
        let m = v["messages"].as_array().unwrap();
        let papeis: Vec<&str> = m.iter().map(|x| x["role"].as_str().unwrap()).collect();
        assert_eq!(
            papeis,
            vec!["system", "user", "assistant", "tool", "assistant"]
        );
        assert_eq!(
            m[2]["tool_calls"][0]["function"]["name"],
            nome_no_fio("web.buscar")
        );
        assert_eq!(
            m[2]["tool_calls"][0]["function"]["arguments"],
            "{\"consulta\":\"capital\"}"
        );
        assert!(m[2].get("content").is_none());
        assert_eq!(
            m[3]["content"], "Brasília\n[imagem]",
            "imagem não vai para o treino"
        );
        assert_eq!(m[4]["content"], "É Brasília.");
        assert_eq!(v["tools"][0]["function"]["description"], "Busca na web.");
        // Sem a resposta final na conversa, ela entra do campo `resposta`.
        let mut e = exec("b");
        e.mensagens.pop();
        let v = para_sft(&e, &defs);
        assert_eq!(
            v["messages"].as_array().unwrap().last().unwrap()["content"],
            "É Brasília."
        );
    }

    #[test]
    fn descarta_com_motivo_e_divide_de_forma_estavel() {
        let ok: Vec<Execucao> = (0..200).map(|i| exec(&format!("e{i}"))).collect();
        let mut todas = ok.clone();
        let mut falhou = exec("falhou");
        falhou.estado = EstadoExecucao::Falhou;
        let mut erro = exec("erro");
        if let Mensagem::ResultadoFerramenta { erro: x, .. } = &mut erro.mensagens[2] {
            *x = true;
        }
        let mut sens = exec("sensivel");
        sens.novo_passo(
            TipoPasso::Ferramenta,
            json!({"egress": {"achados": [{"tipo": "cpf"}]}}),
        );
        let mut comp = exec("compactada");
        comp.novo_passo(TipoPasso::Compactacao, json!({}));
        todas.extend([falhou, erro.clone(), sens, comp]);
        let x = exportar(&todas, &defs, false, 0.1, "s");
        let motivos: Vec<(String, String)> = x
            .descartadas
            .iter()
            .map(|d| {
                (
                    d["id"].as_str().unwrap().into(),
                    d["motivo"].as_str().unwrap().into(),
                )
            })
            .collect();
        assert_eq!(
            motivos,
            vec![
                ("falhou".into(), "nao_concluida".into()),
                ("erro".into(), "erro_de_ferramenta".into()),
                ("sensivel".into(), "dado_sensivel".into()),
                ("compactada".into(), "compactada".into()),
            ]
        );
        assert_eq!(x.treino.len() + x.validacao.len(), 200);
        assert!(
            (10..=35).contains(&x.validacao.len()),
            "{}",
            x.validacao.len()
        );
        assert_eq!(x.manifesto.len(), 200);
        assert_eq!(x.manifesto[x.treino.len()]["conjunto"], "validacao");
        // Estável: a mesma semente põe as mesmas execuções na validação, com mais execuções.
        let antes: Vec<bool> = ok.iter().map(|e| na_validacao(&e.id, "s", 0.1)).collect();
        let y = exportar(&ok[..100], &defs, false, 0.1, "s");
        assert_eq!(
            y.validacao.len(),
            antes[..100].iter().filter(|b| **b).count()
        );
        assert_ne!(
            antes,
            ok.iter()
                .map(|e| na_validacao(&e.id, "outra", 0.1))
                .collect::<Vec<_>>()
        );
        // Com aceitar_erros, a de erro entra.
        let z = exportar(&[erro], &defs, true, 0.0, "s");
        assert_eq!(z.treino.len(), 1);
        assert!(!na_validacao("x", "s", 0.0));
    }

    fn exemplo_decisor(id: &str, opcao_certa: &str) -> zylos_decisor::registro::Exemplo {
        zylos_decisor::registro::Exemplo {
            caso: zylos_decisor::Caso {
                id: id.to_string(),
                ponto: zylos_decisor::Ponto::Roteador,
                estado: "estado".to_string(),
                opcoes: vec![
                    zylos_decisor::Opcao {
                        id: "a".to_string(),
                        descricao: "opção a".to_string(),
                    },
                    zylos_decisor::Opcao {
                        id: "b".to_string(),
                        descricao: "opção b".to_string(),
                    },
                ],
            },
            escolha_da_regra: "a".to_string(),
            sombra: None,
            opcao_certa: opcao_certa.to_string(),
            fonte: "regra".to_string(),
        }
    }

    #[test]
    fn exportar_decisor_separa_de_forma_estavel() {
        let exemplos: Vec<_> = (0..200)
            .map(|i| exemplo_decisor(&format!("d{i}"), "a"))
            .collect();
        let x = exportar_decisor(&exemplos, 0.1, "semente");
        let y = exportar_decisor(&exemplos, 0.1, "semente");
        assert_eq!(x.manifesto, y.manifesto);
        assert_eq!(x.treino.len() + x.validacao.len(), 200);
        assert!(x.descartadas.is_empty());
        assert!(
            (10..=35).contains(&x.validacao.len()),
            "{}",
            x.validacao.len()
        );
        assert_eq!(x.manifesto.len(), 200);
        assert_eq!(x.manifesto[x.treino.len()]["conjunto"], "validacao");
        assert_eq!(x.treino[0]["ponto"], "roteador");
        assert_eq!(x.treino[0]["alvo"], "a");
        assert_eq!(x.treino[0]["regra"], "a");
        assert_eq!(x.treino[0]["fonte"], "regra");
        assert!(x.treino[0]["sombra"].is_null());
        assert_eq!(x.treino[0]["opcoes"][0]["id"], "a");
        assert_eq!(x.treino[0]["opcoes"][0]["descricao"], "opção a");
        // Fração 0: tudo treino.
        let z = exportar_decisor(&exemplos, 0.0, "semente");
        assert!(z.validacao.is_empty());
        assert_eq!(z.treino.len(), 200);
    }

    #[test]
    fn exportar_decisor_descarta_alvo_invalido() {
        let exemplos = vec![
            exemplo_decisor("ok", "a"),
            exemplo_decisor("ruim", "inexistente"),
        ];
        let x = exportar_decisor(&exemplos, 0.0, "semente");
        assert_eq!(x.treino.len(), 1);
        assert_eq!(x.treino[0]["id"], "ok");
        assert_eq!(x.descartadas.len(), 1);
        assert_eq!(x.descartadas[0]["id"], "ruim");
        assert_eq!(x.descartadas[0]["motivo"], "alvo_invalido");
    }
}
