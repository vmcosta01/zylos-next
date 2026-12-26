//! Versões de mensagens do bot (F37.26): editar mensagem enviada, refazer resposta
//! com versões naveáveis (‹ 2/3 ›), conversa temporária e histórico por pedido.
//!
//! Funções puras, testáveis em desktop (#[cfg(test)]) e usáveis em WASM.

use serde::{Deserialize, Serialize};

use super::chat_panel::{ChatMessage, MessageRole};

/// Uma versão de resposta do bot: texto + modelo + raciocínio usados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Versao {
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raciocinio: Option<String>,
}

/// Comando que a própria tela responde (`/estado`, `/ajuda`, `/modelo`): a resposta é uma
/// mensagem System. Não vai ao bot nem fica guardado na thread.
fn comando_da_tela(msgs: &[ChatMessage], i: usize) -> bool {
    msgs[i].role == MessageRole::User
        && msgs[i].content.trim_start().starts_with('/')
        && msgs
            .get(i + 1)
            .is_some_and(|m| m.role == MessageRole::System)
}

/// A mensagem `i` faz parte da conversa com o bot (as da tela ficam de fora).
fn da_conversa(msgs: &[ChatMessage], i: usize) -> bool {
    msgs[i].role != MessageRole::System && !comando_da_tela(msgs, i)
}

/// Depois da mensagem `i` só há mensagens da tela: ela ainda pode ser refeita.
pub fn ultima_da_conversa(msgs: &[ChatMessage], i: usize) -> bool {
    (i + 1..msgs.len()).all(|j| !da_conversa(msgs, j))
}

/// Monta o histórico (User/Bot anteriores, sem System) até o índice `ate`
/// (exclusivo), na versão ativa de cada resposta. Formato esperado pelo gateway:
/// `{"papel": "usuario"|"assistente", "texto": "..."}`.
///
/// O gateway recusa o pedido inteiro acima dos limites de `zylos_contrato::historico`; numa
/// conversa longa vão só as mensagens mais recentes que cabem, começando por uma da pessoa.
pub fn historico_ate(msgs: &[ChatMessage], ate: usize) -> Vec<serde_json::Value> {
    use zylos_contrato::historico::{
        MAX_TEXTO, MAX_TOTAL, MAX_TURNOS, PAPEL_ASSISTENTE, PAPEL_USUARIO,
    };
    let mut total = 0;
    let mut recentes: Vec<(&str, String)> = msgs
        .iter()
        .enumerate()
        .take(ate)
        .filter(|(i, _)| da_conversa(msgs, *i))
        .map(|(_, m)| m)
        .rev()
        .filter_map(|m| match m.role {
            MessageRole::User => Some((PAPEL_USUARIO, m)),
            MessageRole::Bot => Some((PAPEL_ASSISTENTE, m)),
            MessageRole::System => None,
        })
        .filter(|(_, m)| !m.content.trim().is_empty())
        .take(MAX_TURNOS)
        .map(|(papel, m)| (papel, m.content.chars().take(MAX_TEXTO).collect::<String>()))
        .take_while(|(_, texto)| {
            total += texto.chars().count();
            total <= MAX_TOTAL
        })
        .collect();
    let cortou = recentes.len() < guardadas_antes(msgs, ate);
    while cortou && recentes.last().is_some_and(|(p, _)| *p == PAPEL_ASSISTENTE) {
        recentes.pop();
    }
    recentes
        .into_iter()
        .rev()
        .map(|(papel, texto)| serde_json::json!({ "papel": papel, "texto": texto }))
        .collect()
}

/// Quantas mensagens User/Bot vêm antes de `ate`: é o `manter` do corte
/// da thread no gateway (System e comando da tela não contam).
pub fn guardadas_antes(msgs: &[ChatMessage], ate: usize) -> usize {
    (0..ate.min(msgs.len()))
        .filter(|&i| da_conversa(msgs, i))
        .count()
}

/// Adiciona uma nova versão a uma mensagem de bot. Na primeira vez, guarda a
/// resposta atual como versão 1. A nova fica ativa e atualiza os campos de topo.
pub fn adicionar_versao(m: &mut ChatMessage, nova: Versao) {
    if m.versoes.is_empty() {
        // Primeira versão é a resposta que já estava na tela.
        m.versoes.push(Versao {
            content: m.content.clone(),
            model: m.model.clone(),
            raciocinio: m.raciocinio.clone(),
        });
        m.versao = 0;
    }
    m.versoes.push(nova);
    m.versao = m.versoes.len() - 1;
    let ativa = m.versoes.last().cloned().unwrap_or(Versao {
        content: String::new(),
        model: None,
        raciocinio: None,
    });
    m.content = ativa.content;
    m.model = ativa.model;
    m.raciocinio = ativa.raciocinio;
}

/// Troca para a versão `passo` posições além da atual; não passa das pontas.
pub fn trocar_versao(m: &mut ChatMessage, passo: i32) {
    if m.versoes.len() < 2 {
        return;
    }
    let atual = m.versao as i32;
    let alvo = (atual + passo).clamp(0, m.versoes.len() as i32 - 1);
    m.versao = alvo as usize;
    let v = &m.versoes[m.versao];
    m.content = v.content.clone();
    m.model = v.model.clone();
    m.raciocinio = v.raciocinio.clone();
}

/// Rótulo "2/3" das versões; None com menos de 2 versões.
pub fn rotulo_versao(m: &ChatMessage) -> Option<String> {
    if m.versoes.len() < 2 {
        None
    } else {
        Some(format!("{}/{}", m.versao + 1, m.versoes.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(role: MessageRole, content: &str) -> ChatMessage {
        ChatMessage {
            role,
            content: content.to_string(),
            timestamp_ms: 0,
            model: None,
            raciocinio: None,
            versoes: Vec::new(),
            versao: 0,
        }
    }

    fn bot(content: &str, model: Option<&str>) -> ChatMessage {
        let mut m = msg(MessageRole::Bot, content);
        m.model = model.map(|s| s.to_string());
        m
    }

    #[test]
    fn comando_da_tela_nao_entra_na_conversa() {
        let msgs = vec![
            msg(MessageRole::User, "conta"),
            bot("37", None),
            msg(MessageRole::User, "/estado"),
            msg(MessageRole::System, "terminou"),
        ];
        assert!(ultima_da_conversa(&msgs, 1));
        assert_eq!(guardadas_antes(&msgs, msgs.len()), 2);
        assert_eq!(historico_ate(&msgs, msgs.len()).len(), 2);
    }

    #[test]
    fn comando_que_vai_ao_bot_entra_na_conversa() {
        let msgs = vec![
            msg(MessageRole::User, "conta"),
            bot("37", None),
            msg(MessageRole::User, "/resumir tudo"),
            bot("resumo", None),
        ];
        assert!(!ultima_da_conversa(&msgs, 1));
        assert!(ultima_da_conversa(&msgs, 3));
        assert_eq!(guardadas_antes(&msgs, msgs.len()), 4);
    }

    #[test]
    fn historico_pula_system_e_usa_versao_ativa() {
        let mut b = bot("v1", Some("m1"));
        adicionar_versao(
            &mut b,
            Versao {
                content: "v2".into(),
                model: Some("m2".into()),
                raciocinio: None,
            },
        );
        let msgs = vec![
            msg(MessageRole::System, "sys"),
            msg(MessageRole::User, "oi"),
            b,
        ];
        let h = historico_ate(&msgs, msgs.len());
        assert_eq!(h.len(), 2);
        assert_eq!(h[0]["papel"], "usuario");
        assert_eq!(h[1]["texto"], "v2");
    }

    #[test]
    fn historico_ate_limita() {
        let msgs = vec![msg(MessageRole::User, "a"), bot("b", None)];
        assert_eq!(historico_ate(&msgs, 1).len(), 1);
        assert_eq!(historico_ate(&msgs, 99).len(), 2);
    }

    /// Aceite de 23/12: com 148 mensagens antes da nova, o gateway recusava o pedido (422) e o
    /// chat parava.
    #[test]
    fn conversa_longa_manda_so_as_mensagens_recentes_que_cabem() {
        let par = |i: usize, texto: String| match i % 2 {
            0 => msg(MessageRole::User, &texto),
            _ => bot(&texto, None),
        };
        let msgs: Vec<_> = (0..149).map(|i| par(i, format!("m{i}"))).collect();
        let h = historico_ate(&msgs, 148);
        assert_eq!(h.len(), 100);
        assert_eq!(h[0]["texto"], "m48");
        assert_eq!(h[99]["texto"], "m147");

        // O corte cairia numa resposta do bot: começa na mensagem da pessoa seguinte.
        let h = historico_ate(&msgs, 149);
        assert_eq!(h.len(), 99);
        assert_eq!(
            (h[0]["papel"].as_str(), h[0]["texto"].as_str()),
            (Some("usuario"), Some("m50"))
        );

        // Textos enormes: 40 000 caracteres por mensagem e 400 000 no total.
        let msgs: Vec<_> = (0..20).map(|i| par(i, "é".repeat(50_000))).collect();
        let h = historico_ate(&msgs, 20);
        assert_eq!(h.len(), 10);
        assert!(h
            .iter()
            .all(|t| t["texto"].as_str().unwrap().chars().count() == 40_000));
    }

    #[test]
    fn guardadas_antes_conta_user_e_bot() {
        let msgs = vec![
            msg(MessageRole::System, "sys"),
            msg(MessageRole::User, "a"),
            bot("b", None),
            msg(MessageRole::User, "c"),
        ];
        assert_eq!(guardadas_antes(&msgs, 3), 2);
        assert_eq!(guardadas_antes(&msgs, 4), 3);
    }

    #[test]
    fn primeira_versao_preserva_resposta_atual() {
        let mut b = bot("v1", Some("m1"));
        b.raciocinio = Some("r1".into());
        adicionar_versao(
            &mut b,
            Versao {
                content: "v2".into(),
                model: Some("m2".into()),
                raciocinio: Some("r2".into()),
            },
        );
        assert_eq!(b.versoes.len(), 2);
        assert_eq!(b.versao, 1);
        assert_eq!(b.content, "v2");
        assert_eq!(b.model.as_deref(), Some("m2"));
        // Voltando, a versão 1 é a original.
        trocar_versao(&mut b, -1);
        assert_eq!(b.content, "v1");
        assert_eq!(b.model.as_deref(), Some("m1"));
    }

    #[test]
    fn trocar_versao_nao_passa_das_pontas() {
        let mut b = bot("v1", None);
        adicionar_versao(
            &mut b,
            Versao {
                content: "v2".into(),
                model: None,
                raciocinio: None,
            },
        );
        trocar_versao(&mut b, -5);
        assert_eq!(b.content, "v1");
        trocar_versao(&mut b, 5);
        assert_eq!(b.content, "v2");
        trocar_versao(&mut b, 1);
        assert_eq!(b.content, "v2");
    }

    #[test]
    fn rotulo_das_versoes() {
        let mut b = bot("v1", None);
        assert_eq!(rotulo_versao(&b), None);
        adicionar_versao(
            &mut b,
            Versao {
                content: "v2".into(),
                model: None,
                raciocinio: None,
            },
        );
        assert_eq!(rotulo_versao(&b).as_deref(), Some("2/2"));
        trocar_versao(&mut b, -1);
        assert_eq!(rotulo_versao(&b).as_deref(), Some("1/2"));
    }

    #[test]
    fn versoes_sobrevivem_a_serializacao() {
        let mut b = bot("v1", None);
        adicionar_versao(
            &mut b,
            Versao {
                content: "v2".into(),
                model: None,
                raciocinio: None,
            },
        );
        let s = serde_json::to_string(&b).unwrap();
        let de: ChatMessage = serde_json::from_str(&s).unwrap();
        assert_eq!(de.versoes.len(), 2);
        assert_eq!(de.versao, 1);
    }
}
