//! Perguntas dos servidores MCP à pessoa (`elicitation/create`, F37.16).
//!
//! No meio de uma chamada, um servidor MCP pode pedir dados à pessoa ("qual conta usar?").
//! O cliente MCP chama o [`Perguntador`] do gateway, que guarda a pergunta aqui até alguém
//! do mesmo tenant responder pelo cockpit (ou ela vencer em 10 min e virar `cancel`):
//!
//! - `GET  /api/v1/mcp/perguntas` → perguntas abertas do tenant de quem pede, com os campos
//!   já no formato do formulário do cockpit
//! - `POST /api/v1/mcp/perguntas/:id` → `{acao: "aceitar"|"recusar"|"cancelar", conteudo}`;
//!   o conteúdo é conferido contra o esquema do servidor antes de seguir

use std::sync::{Arc, Mutex, OnceLock};

use async_trait::async_trait;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tokio::sync::oneshot;
use zylos_ferramentas::mcp::{self, PedidoElicitacao, Perguntador, RespostaElicitacao};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Teto de perguntas abertas ao mesmo tempo (servidor insistente não enche a memória), no
/// total e por tenant (um tenant não esgota a vaga dos outros).
const MAX_ABERTAS: usize = 50;
const MAX_POR_TENANT: usize = 10;

struct Aberta {
    pedido: PedidoElicitacao,
    tenant: String,
    criada: chrono::DateTime<chrono::Utc>,
    resposta: Mutex<Option<oneshot::Sender<RespostaElicitacao>>>,
}

/// As perguntas abertas no processo.
#[derive(Default)]
pub struct Perguntas {
    abertas: DashMap<String, Arc<Aberta>>,
}

/// O conjunto único do processo (o perguntador do cliente MCP também é um só).
pub fn perguntas() -> Arc<Perguntas> {
    static P: OnceLock<Arc<Perguntas>> = OnceLock::new();
    P.get_or_init(Arc::default).clone()
}

/// Liga o perguntador no cliente MCP. Chamado antes de conectar os servidores, para eles
/// saberem que o zylos pergunta.
pub fn ligar() {
    mcp::definir_perguntador(Some(perguntas()));
}

/// Tira a pergunta da lista quando a espera acaba (respondida, vencida ou largada).
struct Limpar(Arc<Perguntas>, String);

impl Drop for Limpar {
    fn drop(&mut self) {
        self.0.abertas.remove(&self.1);
    }
}

#[async_trait]
impl Perguntador for Perguntas {
    async fn perguntar(&self, pedido: PedidoElicitacao) -> RespostaElicitacao {
        let tenant = pedido
            .tenant
            .clone()
            .unwrap_or_else(|| zylos_agente::TENANT_LOCAL.to_string());
        let do_tenant = self
            .abertas
            .iter()
            .filter(|a| a.value().tenant == tenant)
            .count();
        if self.abertas.len() >= MAX_ABERTAS || do_tenant >= MAX_POR_TENANT {
            tracing::warn!(servidor = %pedido.servidor, "perguntas MCP demais abertas; recusada");
            return RespostaElicitacao::Recusou;
        }
        let id = uuid::Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        self.abertas.insert(
            id.clone(),
            Arc::new(Aberta {
                pedido,
                tenant,
                criada: chrono::Utc::now(),
                resposta: Mutex::new(Some(tx)),
            }),
        );
        let _limpar = Limpar(perguntas(), id);
        rx.await.unwrap_or(RespostaElicitacao::Cancelou)
    }
}

/// Esquema MCP → campos do `FormularioGerado` do cockpit.
pub fn campos(esquema: &Value) -> Vec<Value> {
    let obrigatorios: Vec<&str> = esquema["required"]
        .as_array()
        .map(|l| l.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(props) = esquema["properties"].as_object() else {
        return Vec::new();
    };
    props
        .iter()
        .map(|(nome, p)| {
            let rotulo = p["title"]
                .as_str()
                .or(p["description"].as_str())
                .unwrap_or(nome);
            let mut c = json!({
                "nome": nome,
                "rotulo": rotulo,
                "obrigatorio": obrigatorios.contains(&nome.as_str()),
            });
            let tipo = match (p["type"].as_str(), p["enum"].as_array()) {
                (Some("string"), Some(opcoes)) => {
                    c["opcoes"] = json!(opcoes);
                    "escolha"
                }
                (Some("string"), None) if p["format"] == "date" => "data",
                (Some("number" | "integer"), _) => "numero",
                (Some("boolean"), _) => "booleano",
                _ => "texto",
            };
            c["tipo"] = json!(tipo);
            c
        })
        .collect()
}

/// Ajusta o que veio do formulário ao esquema: inteiro escrito como `2.0` vira `2`, campos
/// opcionais vazios saem.
pub fn ajustar(esquema: &Value, conteudo: &Value) -> Value {
    let Some(m) = conteudo.as_object() else {
        return conteudo.clone();
    };
    let mut saida = Map::new();
    for (k, v) in m {
        if v.is_null() || v.as_str() == Some("") {
            continue;
        }
        let inteiro = esquema["properties"][k]["type"] == "integer";
        let v = match v.as_f64() {
            Some(f) if inteiro && f.fract() == 0.0 && f.abs() < 9.0e15 => json!(f as i64),
            _ => v.clone(),
        };
        saida.insert(k.clone(), v);
    }
    Value::Object(saida)
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/mcp/perguntas", get(get_perguntas))
        .route("/mcp/perguntas/:id", post(post_resposta))
        .route(
            "/protocolos/metodos-que-faltam",
            get(get_metodos_que_faltam),
        )
}

/// F59.11: métodos que um servidor MCP, um agente ACP ou um agente A2A pediu e o zylos não
/// atende (a sessão respondeu -32601 e seguiu), contados desde que o gateway subiu. Só quem
/// administra a instalação vê: diz o que falta implementar, não é dado de um tenant.
async fn get_metodos_que_faltam(quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"erro": "só quem administra a instalação vê isto"})),
        )
            .into_response();
    }
    let lista: Vec<Value> = mcp::rastro::metodos_que_faltam()
        .into_iter()
        .map(|(chave, vezes)| {
            let (protocolo, metodo) = chave.split_once(':').unwrap_or(("", chave.as_str()));
            json!({"protocolo": protocolo, "metodo": metodo, "vezes": vezes})
        })
        .collect();
    Json(json!({"metodos": lista})).into_response()
}

async fn get_perguntas(quem: Identidade) -> Json<Value> {
    let p = perguntas();
    let mut lista: Vec<(chrono::DateTime<chrono::Utc>, Value)> = p
        .abertas
        .iter()
        .filter(|a| a.value().tenant == quem.tenant)
        .map(|a| {
            let x = a.value();
            (
                x.criada,
                json!({
                    "id": a.key(),
                    "servidor": x.pedido.servidor,
                    "mensagem": x.pedido.mensagem,
                    "execucao": x.pedido.execucao,
                    "criada": x.criada.to_rfc3339(),
                    "campos": campos(&x.pedido.esquema),
                }),
            )
        })
        .collect();
    lista.sort_by_key(|(c, _)| *c);
    Json(json!({"perguntas": lista.into_iter().map(|(_, v)| v).collect::<Vec<_>>()}))
}

#[derive(Deserialize)]
struct CorpoResposta {
    acao: String,
    #[serde(default)]
    conteudo: Value,
}

async fn post_resposta(
    quem: Identidade,
    Path(id): Path<String>,
    Json(c): Json<CorpoResposta>,
) -> Response {
    let nao_achou = || {
        (
            StatusCode::NOT_FOUND,
            Json(json!({"erro": "essa pergunta já não está aberta"})),
        )
            .into_response()
    };
    if !quem.pode_executar() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"erro": "precisa de papel de operador para responder"})),
        )
            .into_response();
    }
    let Some(a) = perguntas().abertas.get(&id).map(|a| a.value().clone()) else {
        return nao_achou();
    };
    if a.tenant != quem.tenant {
        return nao_achou();
    }
    let resposta = match c.acao.as_str() {
        "aceitar" => {
            let conteudo = ajustar(&a.pedido.esquema, &c.conteudo);
            if let Err(e) = mcp::resposta_confere(&a.pedido.esquema, &conteudo) {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({"erro": format!("a resposta não confere: {e}")})),
                )
                    .into_response();
            }
            RespostaElicitacao::Aceitou(conteudo)
        }
        "recusar" => RespostaElicitacao::Recusou,
        "cancelar" => RespostaElicitacao::Cancelou,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"erro": "acao deve ser aceitar, recusar ou cancelar"})),
            )
                .into_response()
        }
    };
    let tx = a.resposta.lock().ok().and_then(|mut g| g.take());
    match tx.map(|tx| tx.send(resposta).is_ok()) {
        Some(true) => {
            tracing::info!(servidor = %a.pedido.servidor, quem = %quem.dono, acao = %c.acao, "pergunta MCP respondida");
            Json(json!({"ok": true})).into_response()
        }
        _ => nao_achou(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn metodos_que_faltam_so_para_quem_administra() {
        mcp::rastro::contar_falta("mcp", "teste/metodoQueNaoExiste");
        let r = get_metodos_que_faltam(Identidade::local()).await;
        assert_eq!(r.status(), StatusCode::OK);
        let corpo = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let v: Value = serde_json::from_slice(&corpo).unwrap();
        assert!(v["metodos"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["protocolo"] == "mcp" && m["metodo"] == "teste/metodoQueNaoExiste"));
        let mut outro = Identidade::local();
        outro.tenant = "outro".into();
        let r = get_metodos_que_faltam(outro).await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
    }

    #[test]
    fn esquema_vira_campos_e_resposta_e_ajustada() {
        let e = json!({"type": "object", "required": ["conta"], "properties": {
            "conta": {"type": "string", "enum": ["a", "b"], "title": "Conta"},
            "quantas": {"type": "integer"},
            "urgente": {"type": "boolean"},
            "quando": {"type": "string", "format": "date"},
            "obs": {"type": "string"}
        }});
        let c = campos(&e);
        let por = |n: &str| c.iter().find(|x| x["nome"] == n).unwrap().clone();
        assert_eq!(por("conta")["tipo"], "escolha");
        assert_eq!(por("conta")["rotulo"], "Conta");
        assert_eq!(por("conta")["obrigatorio"], true);
        assert_eq!(por("quantas")["tipo"], "numero");
        assert_eq!(por("urgente")["tipo"], "booleano");
        assert_eq!(por("quando")["tipo"], "data");
        assert_eq!(por("obs")["tipo"], "texto");
        let v = ajustar(&e, &json!({"conta": "a", "quantas": 2.0, "obs": ""}));
        assert_eq!(v, json!({"conta": "a", "quantas": 2}));
        assert!(mcp::resposta_confere(&e, &v).is_ok());
    }

    #[tokio::test]
    async fn pergunta_espera_resposta_e_some_da_lista() {
        let p = perguntas();
        let pedido = PedidoElicitacao {
            servidor: "srv".into(),
            mensagem: "Qual?".into(),
            esquema: json!({"type": "object", "properties": {"n": {"type": "string"}}}),
            execucao: Some("e1".into()),
            tenant: Some("tenant-teste-perguntas".into()),
        };
        let p2 = p.clone();
        let espera = tokio::spawn(async move { p2.perguntar(pedido).await });
        let id = loop {
            let achada = p
                .abertas
                .iter()
                .find(|a| a.value().tenant == "tenant-teste-perguntas")
                .map(|a| a.key().clone());
            if let Some(id) = achada {
                break id;
            }
            tokio::task::yield_now().await;
        };
        let a = p.abertas.get(&id).unwrap().value().clone();
        let tx = a.resposta.lock().unwrap().take().unwrap();
        tx.send(RespostaElicitacao::Aceitou(json!({"n": "x"})))
            .unwrap();
        assert_eq!(
            espera.await.unwrap(),
            RespostaElicitacao::Aceitou(json!({"n": "x"}))
        );
        assert!(p.abertas.get(&id).is_none());
    }
}
