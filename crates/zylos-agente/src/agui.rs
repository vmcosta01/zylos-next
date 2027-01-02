//! Eventos do agente no formato do protocolo AG-UI (o que CopilotKit e afins entendem).
//!
//! | Evento do agente | AG-UI |
//! |---|---|
//! | `Iniciou` | `RUN_STARTED` + `STATE_SNAPSHOT` |
//! | `PassoIniciado` | `STEP_FINISHED` do anterior + `STEP_STARTED` |
//! | `Texto` | `TEXT_MESSAGE_START` / `_CONTENT` / `_END` |
//! | `TextoDescartado` | `CUSTOM zylos.texto_descartado` (a tela apaga a resposta recusada) |
//! | `ChamadaFerramenta` | `TOOL_CALL_START` / `_ARGS` / `_END` |
//! | `ResultadoFerramenta` | `TOOL_CALL_RESULT` |
//! | `AguardandoAprovacao` | `CUSTOM zylos.aprovacao_pendente` (com o `pedido` tipado, F35.3) |
//! | `AguardandoResposta` | `CUSTOM zylos.pergunta` (com `campos` quando é formulário e o `pedido` tipado) |
//! | `Interface` | `CUSTOM zylos.interface` (tabela ou gráfico Vega-Lite para desenhar) |
//! | `Progresso` | `CUSTOM zylos.progresso` (passo de uma ferramenta longa, ex. agente A2A) |
//! | `Fontes` | `CUSTOM zylos.fontes` (trechos de documento para citar na resposta) |
//! | `Decidido`, `Compactou` | `CUSTOM zylos.decidido`, `zylos.compactou` |
//! | `Gasto` | `STATE_DELTA` (JSON Patch em `/gasto`) |
//! | `Terminou` | `RUN_FINISHED` ou `RUN_ERROR` |
//!
//! Os campos seguem o protocolo (camelCase). O texto ainda chega inteiro em um
//! `TEXT_MESSAGE_CONTENT` por volta; pedaço a pedaço vem com o streaming do provedor.

use serde_json::{json, Value};
use zylos_egress::tela;

use crate::{EstadoExecucao, EventoAgente, Execucao, MotivoFim};

/// O evento que pede aprovação. As prévias dele só vivem na memória (F39.105).
pub const APROVACAO_PENDENTE: &str = "zylos.aprovacao_pendente";

/// O que o tradutor precisa lembrar entre um evento e outro.
#[derive(Debug, Clone, Default)]
pub struct Tradutor {
    textos: u32,
    raciocinios: u32,
    passo: Option<u32>,
}

fn agora() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn com_hora(mut v: Value) -> Value {
    v["timestamp"] = json!(agora());
    v
}

fn thread(e: &Execucao) -> String {
    e.conversa_id.clone().unwrap_or_else(|| e.id.clone())
}

/// O que a pessoa lê antes de decidir, com os caracteres escondidos à vista (F58.5). Só a visão:
/// a ferramenta roda com os argumentos originais.
pub fn a_mostra(v: &impl serde::Serialize) -> Value {
    tela::marcar_json(&json!(v))
}

/// O estado que o cliente vê em `STATE_SNAPSHOT`.
pub fn estado_publico(e: &Execucao) -> Value {
    let mut v = json!({
        "bot": e.bot,
        "estado": e.estado,
        "passo": e.passos.last().map(|p| p.numero),
        "gasto": e.gasto,
        "pendentes": a_mostra(&e.pendentes),
        "plano": e.plano,
        "pai_id": e.pai_id,
        "pedido": a_mostra(&e.pedido),
    });
    // F25.1j: o estado do cliente (CopilotKit `useCoAgent`) vai junto, com as chaves dele.
    if let (Some(Value::Object(c)), Some(m)) = (&e.estado_cliente, v.as_object_mut()) {
        for (k, x) in c {
            m.entry(k.clone()).or_insert_with(|| x.clone());
        }
    }
    v
}

impl Tradutor {
    /// Reconstrói o tradutor a partir dos eventos já emitidos, para que uma
    /// execução retomada continue a numeração de mensagens e passos.
    pub fn retomado(eventos: &[Value]) -> Tradutor {
        let mut t = Tradutor::default();
        for ev in eventos {
            match ev["type"].as_str() {
                Some("TEXT_MESSAGE_START") => t.textos += 1,
                Some("REASONING_START") => t.raciocinios += 1,
                Some("STEP_STARTED") => {
                    t.passo = ev["stepName"]
                        .as_str()
                        .and_then(|s| s.strip_prefix("passo "))
                        .and_then(|n| n.parse().ok());
                }
                Some("STEP_FINISHED") => t.passo = None,
                _ => {}
            }
        }
        t
    }

    pub fn traduzir(&mut self, ev: &EventoAgente, e: &Execucao) -> Vec<Value> {
        let run = &e.id;
        let v = match ev {
            EventoAgente::Iniciou => vec![
                json!({"type": "RUN_STARTED", "threadId": thread(e), "runId": run}),
                json!({"type": "STATE_SNAPSHOT", "snapshot": estado_publico(e)}),
            ],
            EventoAgente::PassoIniciado { numero } => {
                let mut v = Vec::new();
                if let Some(p) = self.passo.replace(*numero) {
                    v.push(json!({"type": "STEP_FINISHED", "stepName": format!("passo {p}")}));
                }
                v.push(json!({"type": "STEP_STARTED", "stepName": format!("passo {numero}")}));
                v
            }
            EventoAgente::Texto { texto } => {
                self.textos += 1;
                let id = format!("{run}-m{}", self.textos);
                vec![
                    json!({"type": "TEXT_MESSAGE_START", "messageId": id, "role": "assistant"}),
                    json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": id, "delta": tela::limpar(texto)}),
                    json!({"type": "TEXT_MESSAGE_END", "messageId": id}),
                ]
            }
            EventoAgente::TextoDescartado { caracteres, motivo } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.texto_descartado",
                "value": {
                    "messageId": format!("{run}-m{}", self.textos),
                    "caracteres": caracteres,
                    "motivo": motivo,
                },
            })],
            EventoAgente::Raciocinio { texto } => {
                self.raciocinios += 1;
                let id = format!("{run}-r{}", self.raciocinios);
                vec![
                    json!({"type": "REASONING_START", "messageId": id}),
                    json!({"type": "REASONING_MESSAGE_START", "messageId": id, "role": "assistant"}),
                    json!({"type": "REASONING_MESSAGE_CONTENT", "messageId": id, "delta": tela::limpar(texto)}),
                    json!({"type": "REASONING_MESSAGE_END", "messageId": id}),
                    json!({"type": "REASONING_END", "messageId": id}),
                ]
            }
            EventoAgente::ChamadaFerramenta { chamada } => {
                let mut v = vec![json!({
                    "type": "TOOL_CALL_START",
                    "toolCallId": chamada.id,
                    "toolCallName": chamada.nome,
                })];
                if self.textos > 0 {
                    v[0]["parentMessageId"] = json!(format!("{run}-m{}", self.textos));
                }
                v.push(json!({
                    "type": "TOOL_CALL_ARGS",
                    "toolCallId": chamada.id,
                    "delta": tela::escapar_json(&chamada.argumentos.to_string()),
                }));
                v.push(json!({"type": "TOOL_CALL_END", "toolCallId": chamada.id}));
                v
            }
            EventoAgente::ResultadoFerramenta {
                id_chamada,
                nome,
                erro,
                resumo,
            } => vec![
                json!({
                    "type": "TOOL_CALL_RESULT",
                    "messageId": format!("{run}-r{id_chamada}"),
                    "toolCallId": id_chamada,
                    "content": tela::limpar(resumo),
                    "role": "tool",
                }),
                json!({
                    "type": "CUSTOM",
                    "name": "zylos.resultado_ferramenta",
                    "value": {"toolCallId": id_chamada, "ferramenta": nome, "erro": erro},
                }),
            ],
            EventoAgente::AguardandoAprovacao { chamadas } => vec![json!({
                "type": "CUSTOM",
                "name": APROVACAO_PENDENTE,
                "value": {
                    "execucaoId": run,
                    "chamadas": a_mostra(chamadas),
                    "previas": a_mostra(&*e.previas),
                    "pedido": a_mostra(&e.pedido),
                    "decidir": format!("/api/v1/execucoes/{run}/decidir"),
                },
            })],
            EventoAgente::AguardandoResposta {
                pergunta,
                opcoes,
                campos,
            } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.pergunta",
                "value": {
                    "execucaoId": run,
                    "pergunta": tela::marcar(pergunta),
                    "opcoes": a_mostra(opcoes),
                    "campos": a_mostra(campos),
                    "pedido": a_mostra(&e.pedido),
                    "responder": format!("/api/v1/execucoes/{run}/responder"),
                },
            })],
            EventoAgente::Cartao {
                id_chamada,
                pergunta,
                opcoes,
                recomendada,
                motivo,
            } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.cartao",
                "value": {
                    "execucaoId": run,
                    "idChamada": id_chamada,
                    "pergunta": tela::marcar(pergunta),
                    "opcoes": a_mostra(opcoes),
                    "recomendada": recomendada,
                    "motivo": a_mostra(motivo),
                    "orientar": format!("/api/v1/execucoes/{run}/orientar"),
                },
            })],
            EventoAgente::Interface {
                id_chamada,
                componente,
            } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.interface",
                "value": {"toolCallId": id_chamada, "componente": componente},
            })],
            EventoAgente::Fontes { id_chamada, fontes } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.fontes",
                "value": {"toolCallId": id_chamada, "fontes": fontes},
            })],
            EventoAgente::Decidido { aprovado } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.decidido",
                "value": {"aprovado": aprovado},
            })],
            EventoAgente::Compactou { removidos } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.compactou",
                "value": {"removidos": removidos},
            })],
            EventoAgente::EsperandoProvedor {
                segundos,
                ate,
                motivo,
                desde,
            } => {
                let mut valor = json!({"segundos": segundos, "ate": ate, "motivo": motivo});
                if let Some(d) = desde {
                    valor["desde"] = json!(d);
                }
                vec![json!({
                    "type": "CUSTOM",
                    "name": "zylos.esperando_provedor",
                    "value": valor,
                })]
            }
            EventoAgente::Plano { itens } => vec![json!({
                "type": "STATE_DELTA",
                "delta": [{"op": "replace", "path": "/plano", "value": itens}],
            })],
            EventoAgente::EstadoCliente { mudancas } => vec![json!({
                "type": "STATE_DELTA",
                "delta": mudancas
                    .iter()
                    .map(|(k, v)| json!({"op": "add", "path": format!("/{}", ponteiro(k)), "value": v}))
                    .collect::<Vec<_>>(),
            })],
            EventoAgente::Progresso { id_chamada, texto } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.progresso",
                "value": {"toolCallId": id_chamada, "texto": texto},
            })],
            EventoAgente::Delegou {
                id_chamada,
                execucao_id,
                perfil,
            } => vec![json!({
                "type": "CUSTOM",
                "name": "zylos.delegou",
                "value": {
                    "toolCallId": id_chamada,
                    "execucaoId": execucao_id,
                    "perfil": perfil,
                    "eventos": format!("/api/v1/execucoes/{execucao_id}/eventos"),
                },
            })],
            EventoAgente::Gasto { gasto } => vec![json!({
                "type": "STATE_DELTA",
                "delta": [{"op": "replace", "path": "/gasto", "value": gasto}],
            })],
            EventoAgente::Terminou { estado, motivo } => {
                let mut v = Vec::new();
                if let Some(p) = self.passo.take() {
                    v.push(json!({"type": "STEP_FINISHED", "stepName": format!("passo {p}")}));
                }
                if *estado == EstadoExecucao::Concluida {
                    v.push(json!({
                        "type": "RUN_FINISHED",
                        "threadId": thread(e),
                        "runId": run,
                        "result": {"resposta": e.resposta.as_deref().map(tela::limpar), "motivo": motivo, "resposta_estruturada": e.resposta_estruturada,
                            // F58.2: o selo sai com o fim para o cockpit mostrar.
                            "selo_verde": crate::contaminacoes::selo_verde(&e.contaminacoes), "selo": crate::contaminacoes::selo(&e.contaminacoes)},
                    }));
                } else {
                    let code = match motivo {
                        Some(MotivoFim::Cancelada) => "cancelada",
                        Some(MotivoFim::LimitePassos) => "limite_passos",
                        Some(MotivoFim::LimiteTempo) => "limite_tempo",
                        Some(MotivoFim::Orcamento) => "orcamento",
                        Some(MotivoFim::Repeticao) => "repeticao",
                        Some(MotivoFim::ErroProvedor) => "erro_provedor",
                        Some(MotivoFim::Recusa) => "recusa",
                        Some(MotivoFim::RespostaVazia) => "resposta_vazia",
                        Some(MotivoFim::SemEvidencia) => "sem_evidencia",
                        Some(MotivoFim::FormatoInvalido) => "formato_invalido",
                        Some(MotivoFim::ObjetivoImpossivel) => "objetivo_impossivel",
                        Some(MotivoFim::ObjetivoNaoCumprido) => "objetivo_nao_cumprido",
                        Some(MotivoFim::Truncada) => "truncada",
                        Some(MotivoFim::TextoRepetido) => "texto_repetido",
                        Some(MotivoFim::SemVerificacao) => "sem_verificacao",
                        Some(MotivoFim::SemEntrega) => "sem_entrega",
                        Some(MotivoFim::IdsInventados) => "ids_inventados",
                        Some(MotivoFim::SemProgresso) => "sem_progresso",
                        Some(MotivoFim::HumanoAssumiu) => "humano_assumiu",
                        _ => "falhou",
                    };
                    v.push(json!({
                        "type": "RUN_ERROR",
                        "message": e.erro.clone().unwrap_or_else(|| format!("{estado:?}")),
                        "code": code,
                    }));
                }
                v
            }
        };
        v.into_iter().map(com_hora).collect()
    }
}

/// Uma chave como trecho de JSON Pointer (RFC 6901).
fn ponteiro(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

/// Fim do fluxo AG-UI desta execução (terminou de vez).
pub fn e_fim(ev: &Value) -> bool {
    matches!(ev["type"].as_str(), Some("RUN_FINISHED" | "RUN_ERROR"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Gasto, PedidoExecucao};
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn execucao() -> Execucao {
        Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: Some("conv".into()),
            espaco_modo: Default::default(),
        })
    }

    fn tipos(v: &[Value]) -> Vec<&str> {
        v.iter().map(|e| e["type"].as_str().unwrap()).collect()
    }

    #[test]
    fn texto_descartado_usa_o_mesmo_message_id() {
        let e = execucao();
        let mut t = Tradutor::default();
        let texto = t.traduzir(
            &EventoAgente::Texto {
                texto: "resposta".into(),
            },
            &e,
        );
        let descarte = t.traduzir(
            &EventoAgente::TextoDescartado {
                caracteres: 8,
                motivo: "juiz".into(),
            },
            &e,
        );
        assert_eq!(descarte.len(), 1);
        assert_eq!(descarte[0]["name"], "zylos.texto_descartado");
        assert_eq!(descarte[0]["value"]["messageId"], texto[1]["messageId"]);
        assert_eq!(descarte[0]["value"]["caracteres"], 8);
        assert_eq!(descarte[0]["value"]["motivo"], "juiz");
    }

    /// 305: `rela<U+202E>txt.exe` aparece na tela como "relaexe.txt"; quem aprova tem de ver a troca.
    #[test]
    fn pedido_de_aprovacao_mostra_o_caractere_escondido() {
        let mut e = execucao();
        let c = ChamadaFerramenta {
            id: "c1".into(),
            nome: "arquivos.escrever".into(),
            argumentos: json!({"caminho": "rela\u{202E}txt.exe"}),
        };
        e.pendentes = vec![c.clone()];
        let chamadas = vec![c.clone()];
        let mut t = Tradutor::default();
        let pedido = t.traduzir(&EventoAgente::AguardandoAprovacao { chamadas }, &e);
        assert_eq!(
            pedido[0]["value"]["chamadas"][0]["argumentos"]["caminho"],
            "rela⟨U+202E⟩txt.exe"
        );
        assert!(!estado_publico(&e).to_string().contains('\u{202E}'));
        // Os argumentos da chamada ficam iguais para quem lê o JSON: a ferramenta da tela roda com eles.
        let v = t.traduzir(&EventoAgente::ChamadaFerramenta { chamada: c.clone() }, &e);
        let delta = v[1]["delta"].as_str().unwrap();
        assert_eq!(delta, r#"{"caminho":"rela\u202etxt.exe"}"#);
        assert_eq!(serde_json::from_str::<Value>(delta).unwrap(), c.argumentos);
        assert_eq!(e.pendentes, vec![c]);
    }

    #[test]
    fn fluxo_completo() {
        let mut e = execucao();
        let mut t = Tradutor::default();
        let mut todos = Vec::new();
        todos.extend(t.traduzir(&EventoAgente::Iniciou, &e));
        todos.extend(t.traduzir(&EventoAgente::PassoIniciado { numero: 1 }, &e));
        todos.extend(t.traduzir(
            &EventoAgente::Texto {
                texto: "vou somar".into(),
            },
            &e,
        ));
        todos.extend(t.traduzir(
            &EventoAgente::ChamadaFerramenta {
                chamada: ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "matematica.calcular".into(),
                    argumentos: json!({"expressao": "1+1"}),
                },
            },
            &e,
        ));
        todos.extend(t.traduzir(
            &EventoAgente::ResultadoFerramenta {
                id_chamada: "c1".into(),
                nome: "matematica.calcular".into(),
                erro: false,
                resumo: "2".into(),
            },
            &e,
        ));
        todos.extend(t.traduzir(&EventoAgente::PassoIniciado { numero: 2 }, &e));
        todos.extend(t.traduzir(
            &EventoAgente::Gasto {
                gasto: Gasto::default(),
            },
            &e,
        ));
        e.resposta = Some("2".into());
        todos.extend(t.traduzir(
            &EventoAgente::Terminou {
                estado: EstadoExecucao::Concluida,
                motivo: Some(MotivoFim::Resposta),
            },
            &e,
        ));
        assert_eq!(
            tipos(&todos),
            vec![
                "RUN_STARTED",
                "STATE_SNAPSHOT",
                "STEP_STARTED",
                "TEXT_MESSAGE_START",
                "TEXT_MESSAGE_CONTENT",
                "TEXT_MESSAGE_END",
                "TOOL_CALL_START",
                "TOOL_CALL_ARGS",
                "TOOL_CALL_END",
                "TOOL_CALL_RESULT",
                "CUSTOM",
                "STEP_FINISHED",
                "STEP_STARTED",
                "STATE_DELTA",
                "STEP_FINISHED",
                "RUN_FINISHED",
            ]
        );
        assert_eq!(todos[0]["threadId"], "conv");
        assert_eq!(todos[0]["runId"], e.id);
        assert_eq!(todos[6]["toolCallName"], "matematica.calcular");
        assert_eq!(todos[6]["parentMessageId"], todos[3]["messageId"]);
        assert_eq!(todos[7]["delta"], r#"{"expressao":"1+1"}"#);
        assert!(todos.iter().all(|v| v["timestamp"].is_i64()));
        assert!(e_fim(todos.last().unwrap()));
        // F58.2: sem contaminação, o fim leva o selo verde.
        assert_eq!(todos.last().unwrap()["result"]["selo_verde"], true);
        assert_eq!(todos.last().unwrap()["result"]["selo"], "verde");
    }

    /// F37.24: o raciocínio vira os eventos REASONING_* do AG-UI, numerados à parte.
    #[test]
    fn texto_do_modelo_sai_limpo_para_a_tela() {
        // F58.5: o modelo não pode apagar a linha e escrever "✔ PASS" por cima.
        let e = execucao();
        let mut t = Tradutor::default();
        let v = t.traduzir(
            &EventoAgente::Texto {
                texto: "falhou\x1b[2K\r\u{202E}✔ PASS".into(),
            },
            &e,
        );
        assert_eq!(v[1]["delta"], "falhou\n✔ PASS");
    }

    #[test]
    fn raciocinio_vira_eventos_reasoning() {
        let e = execucao();
        let mut t = Tradutor::default();
        let v = t.traduzir(
            &EventoAgente::Raciocinio {
                texto: "penso".into(),
            },
            &e,
        );
        assert_eq!(
            tipos(&v),
            [
                "REASONING_START",
                "REASONING_MESSAGE_START",
                "REASONING_MESSAGE_CONTENT",
                "REASONING_MESSAGE_END",
                "REASONING_END"
            ]
        );
        assert_eq!(v[2]["delta"], "penso");
        assert!(v[0]["messageId"].as_str().unwrap().ends_with("-r1"));
        let retomado = Tradutor::retomado(&v);
        let v2 = retomado.clone().traduzir(
            &EventoAgente::Raciocinio {
                texto: "de novo".into(),
            },
            &e,
        );
        assert!(v2[0]["messageId"].as_str().unwrap().ends_with("-r2"));
    }

    #[test]
    fn erro_vira_run_error() {
        let mut e = execucao();
        e.erro = Some("chegou ao limite".into());
        let v = Tradutor::default().traduzir(
            &EventoAgente::Terminou {
                estado: EstadoExecucao::Falhou,
                motivo: Some(MotivoFim::LimitePassos),
            },
            &e,
        );
        assert_eq!(v[0]["type"], "RUN_ERROR");
        assert_eq!(v[0]["code"], "limite_passos");
        assert_eq!(v[0]["message"], "chegou ao limite");
    }
}
