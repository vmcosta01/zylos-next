//! As integrações (Slack, Notion, Linear) como ferramentas do agente.
//!
//! Para cada integração com token no ambiente (`SLACK_BOT_TOKEN`, `NOTION_TOKEN`,
//! `LINEAR_TOKEN`; endereço opcional em `ZYLOS_<NOME>_API_URL`):
//! - `integracoes.<nome>.enviar` `{destino, conteudo}`: escrita externa, pede aprovação; a
//!   aprovação vale para outras mensagens ao mesmo destino na mesma execução.
//! - `integracoes.<nome>.listar_conversas` e `.listar_usuarios`: leitura pela rede.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_integrations::channel::{ChannelAdapter, OutboundMessage};
use zylos_integrations::linear::LinearAdapter;
use zylos_integrations::notion::NotionAdapter;
use zylos_integrations::slack::SlackAdapter;

#[derive(Clone, Copy)]
enum Acao {
    Enviar,
    ListarConversas,
    ListarUsuarios,
}

struct FerramentaIntegracao {
    perfil: Perfil,
    adaptador: Arc<dyn ChannelAdapter>,
    acao: Acao,
}

fn falha(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

#[async_trait]
impl Ferramenta for FerramentaIntegracao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        match self.acao {
            Acao::Enviar => {
                let msg = OutboundMessage {
                    recipient: a["destino"].as_str().unwrap_or_default().to_string(),
                    content: a["conteudo"].as_str().unwrap_or_default().to_string(),
                    msg_type: a.get("tipo").and_then(Value::as_str).map(str::to_string),
                    extra: HashMap::new(),
                };
                let r = self.adaptador.send_message(&msg).await.map_err(falha)?;
                if !r.success {
                    return Err(falha(r.error.unwrap_or_else(|| "o envio falhou".into())));
                }
                Ok(Saida::texto(format!("Enviado (id {}).", r.message_id.0))
                    .com_dados(json!({"id": r.message_id.0})))
            }
            Acao::ListarConversas => {
                let l = self
                    .adaptador
                    .list_chats(None, Some(100))
                    .await
                    .map_err(falha)?;
                let texto = l
                    .iter()
                    .map(|c| format!("{} — {}", c.chat_id, c.name))
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok(Saida::texto(if texto.is_empty() {
                    "nenhuma".into()
                } else {
                    texto
                }))
            }
            Acao::ListarUsuarios => {
                let l = self
                    .adaptador
                    .list_users(None, Some(100))
                    .await
                    .map_err(falha)?;
                let texto = l
                    .iter()
                    .map(|u| format!("{} — {}", u.user_id, u.name))
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok(Saida::texto(if texto.is_empty() {
                    "nenhum".into()
                } else {
                    texto
                }))
            }
        }
    }
}

fn ferramentas_de(
    nome: &str,
    exibicao: &str,
    destino: &str,
    adaptador: Arc<dyn ChannelAdapter>,
) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(FerramentaIntegracao {
            perfil: Perfil::novo(
                format!("integracoes.{nome}.enviar"),
                format!("Envia uma mensagem pelo {exibicao}. destino = {destino}."),
                json!({
                    "type": "object",
                    "properties": {
                        "destino": {"type": "string", "minLength": 1},
                        "conteudo": {"type": "string", "minLength": 1, "maxLength": 40000},
                        "tipo": {"type": "string"}
                    },
                    "required": ["destino", "conteudo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_equivalencia(&["destino"]),
            adaptador: adaptador.clone(),
            acao: Acao::Enviar,
        }),
        Arc::new(FerramentaIntegracao {
            perfil: Perfil::novo(
                format!("integracoes.{nome}.listar_conversas"),
                format!("Lista canais, páginas ou equipes visíveis no {exibicao}."),
                json!({"type": "object", "additionalProperties": false}),
                Efeito::Rede,
            ),
            adaptador: adaptador.clone(),
            acao: Acao::ListarConversas,
        }),
        Arc::new(FerramentaIntegracao {
            perfil: Perfil::novo(
                format!("integracoes.{nome}.listar_usuarios"),
                format!("Lista as pessoas visíveis no {exibicao}."),
                json!({"type": "object", "additionalProperties": false}),
                Efeito::Rede,
            ),
            adaptador,
            acao: Acao::ListarUsuarios,
        }),
    ]
}

/// As ferramentas das integrações que têm token no ambiente.
pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    let var = |n: &str| ambiente(n).filter(|v| !v.trim().is_empty());
    let mut v = Vec::new();
    if let Some(t) = var("SLACK_BOT_TOKEN") {
        let a: Arc<dyn ChannelAdapter> = match var("ZYLOS_SLACK_API_URL") {
            Some(u) => Arc::new(SlackAdapter::with_base_url(t, u)),
            None => Arc::new(SlackAdapter::new(t)),
        };
        v.extend(ferramentas_de(
            "slack",
            "Slack",
            "id do canal (C...) ou do usuário",
            a,
        ));
    }
    if let Some(t) = var("NOTION_TOKEN") {
        let a: Arc<dyn ChannelAdapter> = match var("ZYLOS_NOTION_API_URL") {
            Some(u) => Arc::new(NotionAdapter::with_base_url(t, u)),
            None => Arc::new(NotionAdapter::new(t)),
        };
        v.extend(ferramentas_de("notion", "Notion", "id da página", a));
    }
    if let Some(t) = var("LINEAR_TOKEN") {
        let a: Arc<dyn ChannelAdapter> = match var("ZYLOS_LINEAR_API_URL") {
            Some(u) => Arc::new(LinearAdapter::with_base_url(t, u)),
            None => Arc::new(LinearAdapter::new(t)),
        };
        v.extend(ferramentas_de(
            "linear",
            "Linear",
            "id da issue (comentário)",
            a,
        ));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_com_token() {
        assert!(do_ambiente(&|_| None).is_empty());
        let fs = do_ambiente(&|n| (n == "SLACK_BOT_TOKEN").then(|| "xoxb-1".to_string()));
        let nomes: Vec<&str> = fs.iter().map(|f| f.perfil().nome.as_str()).collect();
        assert_eq!(
            nomes,
            vec![
                "integracoes.slack.enviar",
                "integracoes.slack.listar_conversas",
                "integracoes.slack.listar_usuarios"
            ]
        );
        assert!(fs[0].perfil().efeito.pede_aprovacao_por_padrao());
        // Mesma assinatura para o mesmo destino, conteúdo diferente.
        let p = fs[0].perfil();
        assert_eq!(
            p.assinatura(&json!({"destino": "C1", "conteudo": "a"})),
            p.assinatura(&json!({"destino": "C1", "conteudo": "b"}))
        );
    }

    #[tokio::test]
    async fn envia_pelo_slack_falso() {
        use axum::routing::post;
        let app = axum::Router::new().route(
            "/chat.postMessage",
            post(|axum::Json(c): axum::Json<Value>| async move {
                assert_eq!(c["channel"], "C1");
                axum::Json(json!({"ok": true, "ts": "123.4"}))
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let fs = do_ambiente(&|n| match n {
            "SLACK_BOT_TOKEN" => Some("xoxb-1".into()),
            "ZYLOS_SLACK_API_URL" => Some(end.clone()),
            _ => None,
        });
        let s = fs[0]
            .executar(
                json!({"destino": "C1", "conteudo": "oi"}),
                &Contexto::default(),
            )
            .await
            .unwrap();
        assert!(
            matches!(&s.partes[0], zylos_pensar::conversa::Parte::Texto { texto } if texto.contains("123.4"))
        );
    }
}
