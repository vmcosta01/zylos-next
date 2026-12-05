//! Notificações do sistema (F19.B3 e F19.B4).
//!
//! - Aprovação pendente: "O agente *pesquisador* quer usar integracoes.slack.enviar".
//!   Botões **Aprovar**, **Negar** e **Ver detalhes**. Quando a ferramenta muda algo fora da
//!   máquina ou não dá para desfazer (`alto_risco`), não há "Aprovar" na notificação: só
//!   "Ver detalhes" (abre o cartão para a pessoa ler antes) e "Negar".
//! - Pergunta de um agente: botão "Responder" (abre o Zylos).
//! - Execução longa terminou (só com a janela fora de foco), execução falhou.
//!
//! Cada tipo liga e desliga em [`PrefNotificacoes`], com um "não perturbe" geral.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_notification::{Action, ActionType, NotificationExt};

use crate::eventos::Mudanca;

/// Execução que terminou em menos que isto não vira notificação de "terminou".
pub const DURACAO_MINIMA_S: i64 = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrefNotificacoes {
    pub aprovacoes: bool,
    pub perguntas: bool,
    pub concluidas: bool,
    pub falhas: bool,
    pub nao_perturbe: bool,
}

impl Default for PrefNotificacoes {
    fn default() -> Self {
        Self {
            aprovacoes: true,
            perguntas: true,
            concluidas: true,
            falhas: true,
            nao_perturbe: false,
        }
    }
}

/// Os conjuntos de botões.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Botoes {
    Aprovacao,
    AprovacaoArriscada,
    Pergunta,
    Nenhum,
}

impl Botoes {
    fn tipo(self) -> Option<&'static str> {
        match self {
            Botoes::Aprovacao => Some("zylos_aprovacao"),
            Botoes::AprovacaoArriscada => Some("zylos_aprovacao_risco"),
            Botoes::Pergunta => Some("zylos_pergunta"),
            Botoes::Nenhum => None,
        }
    }
}

/// Uma notificação pronta para mostrar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub titulo: String,
    pub corpo: String,
    pub botoes: Botoes,
    pub execucao_id: String,
    /// Para onde "Ver detalhes" leva no cockpit.
    pub destino: &'static str,
}

/// Decide se a mudança vira notificação e com que texto e botões.
pub fn montar(m: &Mudanca, janela_em_foco: bool, pref: &PrefNotificacoes) -> Option<Aviso> {
    if pref.nao_perturbe {
        return None;
    }
    match m {
        Mudanca::NovaPendencia(p) if p.tipo == "pergunta" => pref.perguntas.then(|| Aviso {
            titulo: format!("{} tem uma pergunta", p.bot),
            corpo: p
                .pergunta
                .clone()
                .unwrap_or_else(|| "O agente precisa de uma resposta para continuar.".into()),
            botoes: Botoes::Pergunta,
            execucao_id: p.execucao_id.clone(),
            destino: "execucao",
        }),
        Mudanca::NovaPendencia(p) => pref.aprovacoes.then(|| Aviso {
            titulo: if p.alto_risco {
                "Aprovação pendente (revise antes)".into()
            } else {
                "Aprovação pendente".into()
            },
            corpo: format!(
                "O agente {} quer usar {}: {}",
                p.bot, p.ferramenta, p.resumo
            ),
            botoes: if p.alto_risco {
                Botoes::AprovacaoArriscada
            } else {
                Botoes::Aprovacao
            },
            execucao_id: p.execucao_id.clone(),
            destino: "aprovacoes",
        }),
        Mudanca::Concluida {
            execucao_id,
            bot,
            duracao_s,
        } => {
            (pref.concluidas && !janela_em_foco && *duracao_s >= DURACAO_MINIMA_S).then(|| Aviso {
                titulo: format!("{bot} terminou"),
                corpo: format!("A tarefa terminou em {}.", duracao_legivel(*duracao_s)),
                botoes: Botoes::Nenhum,
                execucao_id: execucao_id.clone(),
                destino: "execucao",
            })
        }
        // Decisão de projeto: segue a preferência das perguntas.
        Mudanca::ProjetoPrecisa { nome, total } => pref.perguntas.then(|| Aviso {
            titulo: format!("Projeto {nome} precisa de você"),
            corpo: match total {
                1 => "Uma decisão está esperando você.".into(),
                n => format!("{n} decisões estão esperando você."),
            },
            botoes: Botoes::Nenhum,
            execucao_id: nome.clone(),
            destino: "projeto",
        }),
        Mudanca::Falhou {
            execucao_id,
            bot,
            erro,
        } => pref.falhas.then(|| Aviso {
            titulo: format!("{bot} falhou"),
            corpo: erro
                .clone()
                .unwrap_or_else(|| "A execução parou com erro.".into()),
            botoes: Botoes::Nenhum,
            execucao_id: execucao_id.clone(),
            destino: "execucao",
        }),
    }
}

fn duracao_legivel(s: i64) -> String {
    if s < 60 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min {} s", s / 60, s % 60)
    } else {
        format!("{} h {} min", s / 3600, (s % 3600) / 60)
    }
}

/// O que um clique numa notificação pede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    Aprovar(String),
    Negar(String),
    Abrir {
        destino: &'static str,
        execucao_id: String,
    },
}

/// Traduz o botão clicado. Um "aprovar" numa notificação arriscada nunca aprova (o sistema
/// não mostra esse botão nela, mas o identificador é conferido de novo aqui).
pub fn interpretar(acao: &str, aviso: &Aviso) -> Option<Pedido> {
    let id = aviso.execucao_id.clone();
    match acao {
        "aprovar" if aviso.botoes == Botoes::Aprovacao => Some(Pedido::Aprovar(id)),
        "negar" if matches!(aviso.botoes, Botoes::Aprovacao | Botoes::AprovacaoArriscada) => {
            Some(Pedido::Negar(id))
        }
        "aprovar" | "negar" => None,
        // "ver", "responder", clique na própria notificação ("tap")
        _ => Some(Pedido::Abrir {
            destino: aviso.destino,
            execucao_id: id,
        }),
    }
}

/// Notificações mostradas, por id, para saber a que execução um clique se refere.
#[derive(Default)]
pub struct Mostradas {
    proximo: AtomicI32,
    avisos: Mutex<HashMap<i32, Aviso>>,
}

/// Registra os botões e o tratador de cliques. Chamar uma vez na montagem do app.
pub fn registrar<R: Runtime>(
    app: &AppHandle<R>,
    mostradas: Arc<Mostradas>,
    ao_pedir: impl Fn(Pedido) + Send + Sync + 'static,
) {
    let n = app.notification();
    let tipos = vec![
        ActionType::builder("zylos_aprovacao")
            .actions(vec![
                Action::builder("aprovar", "Aprovar").build(),
                Action::builder("negar", "Negar").build(),
                Action::builder("ver", "Ver detalhes").build(),
            ])
            .build(),
        ActionType::builder("zylos_aprovacao_risco")
            .actions(vec![
                Action::builder("ver", "Ver detalhes").build(),
                Action::builder("negar", "Negar").build(),
            ])
            .build(),
        ActionType::builder("zylos_pergunta")
            .actions(vec![Action::builder("responder", "Responder").build()])
            .build(),
    ];
    if let Err(e) = n.register_action_types(tipos) {
        tracing::warn!("botões de notificação não registrados: {e}");
    }
    let _ = n.on_action(move |feito| {
        let Some(id) = feito.notification().map(|x| x.id()) else {
            return;
        };
        let aviso = mostradas
            .avisos
            .lock()
            .ok()
            .and_then(|m| m.get(&id).cloned());
        if let Some(aviso) = aviso {
            if let Some(p) = interpretar(feito.action_id(), &aviso) {
                ao_pedir(p);
            }
        }
    });
}

pub fn mostrar<R: Runtime>(app: &AppHandle<R>, mostradas: &Mostradas, aviso: Aviso) {
    let id = mostradas.proximo.fetch_add(1, Ordering::Relaxed) + 1;
    let mut b = app
        .notification()
        .builder()
        .id(id)
        .title(&aviso.titulo)
        .body(&aviso.corpo);
    if let Some(t) = aviso.botoes.tipo() {
        b = b.action_type_id(t);
    }
    let (titulo, aviso_id_execucao) = (aviso.titulo.clone(), aviso.execucao_id.clone());
    if let Ok(mut m) = mostradas.avisos.lock() {
        // Guarda só as últimas 200.
        if m.len() > 200 {
            let menor = m.keys().min().copied();
            if let Some(k) = menor {
                m.remove(&k);
            }
        }
        m.insert(id, aviso);
    }
    // O E2E (19.B4) confere esta linha no log do app.
    tracing::info!(execucao = %aviso_id_execucao, "notificação mostrada: {titulo}");
    if let Err(e) = b.show() {
        tracing::warn!("notificação não mostrada: {e}");
    }
}

/// Mostra a janela e pede ao cockpit para abrir o destino (aba de aprovações ou a execução).
pub fn abrir_no_cockpit<R: Runtime>(app: &AppHandle<R>, destino: &str, execucao_id: &str) {
    crate::mostrar_principal(app);
    if let Some(j) = app.get_webview_window(crate::JANELA_PRINCIPAL) {
        let _ = j.emit(
            "zylos:abrir",
            serde_json::json!({ "destino": destino, "execucao_id": execucao_id }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eventos::Pendencia;

    fn p(tipo: &str, risco: bool) -> Mudanca {
        Mudanca::NovaPendencia(Pendencia {
            execucao_id: "e1".into(),
            bot: "pesquisador".into(),
            ferramenta: "integracoes.slack.enviar".into(),
            tipo: tipo.into(),
            alto_risco: risco,
            resumo: "{\"canal\":\"#vendas\"}".into(),
            pergunta: Some("Qual planilha?".into()),
        })
    }

    #[test]
    fn aprovacao_comum_tem_aprovar_e_negar_lado_a_lado() {
        let a = montar(&p("aprovacao", false), true, &Default::default()).unwrap();
        assert_eq!(a.botoes, Botoes::Aprovacao);
        assert_eq!(
            a.corpo,
            "O agente pesquisador quer usar integracoes.slack.enviar: {\"canal\":\"#vendas\"}"
        );
        assert_eq!(
            interpretar("aprovar", &a),
            Some(Pedido::Aprovar("e1".into()))
        );
        assert_eq!(interpretar("negar", &a), Some(Pedido::Negar("e1".into())));
        assert_eq!(
            interpretar("tap", &a),
            Some(Pedido::Abrir {
                destino: "aprovacoes",
                execucao_id: "e1".into()
            })
        );
    }

    #[test]
    fn aprovacao_arriscada_nunca_aprova_pela_notificacao() {
        let a = montar(&p("aprovacao", true), true, &Default::default()).unwrap();
        assert_eq!(a.botoes, Botoes::AprovacaoArriscada);
        assert!(a.titulo.contains("revise"));
        assert_eq!(interpretar("aprovar", &a), None);
        assert_eq!(interpretar("negar", &a), Some(Pedido::Negar("e1".into())));
        assert!(matches!(interpretar("ver", &a), Some(Pedido::Abrir { .. })));
    }

    #[test]
    fn projeto_esperando_abre_o_projeto() {
        let m = Mudanca::ProjetoPrecisa {
            nome: "site".into(),
            total: 2,
        };
        let a = montar(&m, true, &Default::default()).unwrap();
        assert_eq!(a.titulo, "Projeto site precisa de você");
        assert_eq!(a.corpo, "2 decisões estão esperando você.");
        assert_eq!(
            interpretar("tap", &a),
            Some(Pedido::Abrir {
                destino: "projeto",
                execucao_id: "site".into()
            })
        );
    }

    #[test]
    fn pergunta_abre_o_zylos() {
        let a = montar(&p("pergunta", false), true, &Default::default()).unwrap();
        assert_eq!(a.corpo, "Qual planilha?");
        assert_eq!(a.botoes, Botoes::Pergunta);
        assert_eq!(interpretar("aprovar", &a), None);
        assert!(matches!(
            interpretar("responder", &a),
            Some(Pedido::Abrir {
                destino: "execucao",
                ..
            })
        ));
    }

    #[test]
    fn terminou_so_longa_e_com_janela_fora_de_foco() {
        let m = |d| Mudanca::Concluida {
            execucao_id: "x".into(),
            bot: "b".into(),
            duracao_s: d,
        };
        let pref = PrefNotificacoes::default();
        assert!(montar(&m(5), false, &pref).is_none());
        assert!(montar(&m(90), true, &pref).is_none());
        let a = montar(&m(90), false, &pref).unwrap();
        assert_eq!(a.corpo, "A tarefa terminou em 1 min 30 s.");
    }

    #[test]
    fn preferencias_e_nao_perturbe() {
        let falha = Mudanca::Falhou {
            execucao_id: "x".into(),
            bot: "b".into(),
            erro: Some("chave inválida".into()),
        };
        assert_eq!(
            montar(&falha, true, &Default::default()).unwrap().corpo,
            "chave inválida"
        );
        let sem_falhas = PrefNotificacoes {
            falhas: false,
            ..Default::default()
        };
        assert!(montar(&falha, true, &sem_falhas).is_none());
        let quieto = PrefNotificacoes {
            nao_perturbe: true,
            ..Default::default()
        };
        assert!(montar(&p("aprovacao", false), false, &quieto).is_none());
        let sem_aprov = PrefNotificacoes {
            aprovacoes: false,
            ..Default::default()
        };
        assert!(montar(&p("aprovacao", false), false, &sem_aprov).is_none());
    }
}
