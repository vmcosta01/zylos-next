//! O gateway como servidor MCP: `POST /api/v1/mcp` (transporte HTTP "streamable", respostas
//! JSON). Claude Code, Cursor, Hermes e outros clientes MCP usam as ferramentas do zylos com
//! a mesma política: só as que não pedem aprovação por padrão são chamáveis por aqui; as
//! outras respondem com erro explicando que precisam passar por um bot.
//!
//! Se `ZYLOS_MCP_TOKEN` estiver definido, o cliente precisa mandar `Authorization: Bearer`.
//! Cada sessão MCP ganha um espaço de trabalho próprio (`<espacos>/mcp-<sessão>`).

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, ErroFerramenta};
use zylos_pensar::conversa::Parte;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::IdentidadeAdmin;

pub const VERSAO: &str = "2025-06-18";

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/mcp", post(post_mcp))
}

fn resposta(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn erro_rpc(id: &Value, codigo: i64, msg: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": msg}})
}

fn token_ok(cab: &HeaderMap) -> bool {
    let Some(esperado) = std::env::var("ZYLOS_MCP_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
    else {
        return true;
    };
    cab.get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| {
            // Comparação em tempo constante.
            t.len() == esperado.len()
                && t.bytes()
                    .zip(esperado.bytes())
                    .fold(0u8, |a, (x, y)| a | (x ^ y))
                    == 0
        })
}

/// Política do operador para o servidor MCP (`ZYLOS_MCP_POLITICA`, arquivo TOML). Lida a
/// cada pedido para valer na hora em que o arquivo muda. Arquivo com erro recusa tudo
/// (falha fechada) em vez de liberar sem política.
fn politica() -> Result<zylos_ferramentas::politica_mcp::PoliticaMcp, String> {
    zylos_ferramentas::politica_mcp::PoliticaMcp::do_ambiente()
        .map_err(|e| format!("política MCP (ZYLOS_MCP_POLITICA) com erro, nada liberado: {e}"))
}

fn sessao_valida(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

async fn post_mcp(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    cab: HeaderMap,
    Json(m): Json<Value>,
) -> Response {
    if !token_ok(&cab) {
        return (StatusCode::UNAUTHORIZED, "token MCP inválido").into_response();
    }
    let id = m.get("id").cloned().unwrap_or(Value::Null);
    let metodo = m.get("method").and_then(Value::as_str).unwrap_or("");
    // Notificação: nada a responder.
    if m.get("id").is_none() {
        return StatusCode::ACCEPTED.into_response();
    }
    let sessao = cab
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .filter(|s| sessao_valida(s))
        .map(str::to_string);
    match metodo {
        "initialize" => {
            let nova = uuid::Uuid::new_v4().to_string();
            (
                [("mcp-session-id", nova)],
                Json(resposta(
                    &id,
                    json!({
                        "protocolVersion": VERSAO,
                        "capabilities": {"tools": {"listChanged": false}},
                        "serverInfo": {"name": "zylos", "version": env!("CARGO_PKG_VERSION")},
                        "instructions": "Ferramentas do zylos. As que mudam algo fora da máquina pedem aprovação e só rodam por um bot do zylos."
                    }),
                )),
            )
                .into_response()
        }
        "ping" => Json(resposta(&id, json!({}))).into_response(),
        "tools/list" => {
            let politica = match politica() {
                Ok(p) => p,
                Err(e) => return Json(erro_rpc(&id, -32603, &e)).into_response(),
            };
            let ferramentas: Vec<Value> = match st.ferramentas.read() {
                Ok(r) => {
                    let candidatas: Vec<(String, String, bool)> = r
                        .nomes()
                        .filter(|n| {
                            *n != zylos_ferramentas::PERGUNTA && !zylos_ferramentas::interna(n)
                        })
                        .filter_map(|n| r.perfil(n))
                        .map(|p| (p.nome.clone(), p.descricao.clone(), p.efeito.so_le()))
                        .collect();
                    politica
                        .expor(&candidatas)
                        .into_iter()
                        .filter_map(|e| r.perfil(&e.nome_real).map(|p| (e, p)))
                        .map(|(e, p)| {
                        json!({
                            "name": e.nome,
                            "description": e.descricao,
                            "inputSchema": p.esquema,
                            "annotations": {
                                "readOnlyHint": p.efeito.so_le(),
                                "destructiveHint": p.efeito == zylos_ferramentas::Efeito::Irreversivel,
                                "openWorldHint": matches!(p.efeito, zylos_ferramentas::Efeito::Rede | zylos_ferramentas::Efeito::EscritaExterna),
                            }
                        })
                    })
                    .collect()
                }
                Err(_) => Vec::new(),
            };
            Json(resposta(&id, json!({ "tools": ferramentas }))).into_response()
        }
        "tools/call" => {
            let nome = m
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            let args = m
                .pointer("/params/arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let registro = match st.ferramentas.read() {
                Ok(r) => r.clone(),
                Err(_) => {
                    return Json(erro_rpc(&id, -32603, "registro indisponível")).into_response()
                }
            };
            // F39.33: a política do operador decide o que o cliente MCP vê e chama, troca o
            // nome que o cliente usou pelo real e põe os argumentos fixos por cima.
            let politica = match politica() {
                Ok(p) => p,
                Err(e) => return Json(erro_rpc(&id, -32603, &e)).into_response(),
            };
            let (nome_real, args) = match politica.decidir_chamada(nome, args, &|n| {
                registro.perfil(n).map(|p| p.efeito.so_le())
            }) {
                Ok(r) => r,
                Err(motivo) => {
                    return Json(resposta(
                        &id,
                        json!({"content": [{"type": "text", "text": motivo}], "isError": true}),
                    ))
                    .into_response()
                }
            };
            let nome = nome_real.as_str();
            let Some(perfil) = registro.perfil(nome) else {
                return Json(erro_rpc(
                    &id,
                    -32602,
                    &format!("ferramenta desconhecida: {nome}"),
                ))
                .into_response();
            };
            if perfil.pede_aprovacao_por_padrao() {
                return Json(resposta(
                    &id,
                    json!({
                        "content": [{"type": "text", "text": format!(
                            "{nome} pede aprovação humana e não pode ser chamada direto pelo MCP. \
                             Use POST /api/v1/bots/:nome/executar com um bot que tenha a ferramenta."
                        )}],
                        "isError": true
                    }),
                ))
                .into_response();
            }
            let ctx = Contexto {
                id_execucao: format!("mcp-{}", sessao.clone().unwrap_or_else(|| "anonima".into())),
                pasta_trabalho: Some(st.espacos.join(format!(
                    "mcp-{}",
                    sessao.unwrap_or_else(|| "anonima".into())
                ))),
                ..Default::default()
            };
            let r = registro.chamar(nome, args, &ctx).await;
            let (partes, erro) = match r {
                Ok(s) => (s.partes, false),
                Err(ErroFerramenta::Desconhecida(n)) => {
                    return Json(erro_rpc(
                        &id,
                        -32602,
                        &format!("ferramenta desconhecida: {n}"),
                    ))
                    .into_response()
                }
                Err(e) => (vec![Parte::texto(e.to_string())], true),
            };
            let content: Vec<Value> = partes
                .into_iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(json!({"type": "text", "text": texto})),
                    Parte::Imagem { mime, base64 } => {
                        Some(json!({"type": "image", "mimeType": mime, "data": base64}))
                    }
                    Parte::Raciocinio { .. } => None,
                })
                .collect();
            Json(resposta(&id, json!({"content": content, "isError": erro}))).into_response()
        }
        _ => Json(erro_rpc(
            &id,
            -32601,
            &format!("método não suportado: {metodo}"),
        ))
        .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn rpc(app: &Router, corpo: Value, sessao: Option<&str>) -> (HeaderMap, Value) {
        let mut b = Request::builder()
            .method("POST")
            .uri("/mcp")
            .header("content-type", "application/json");
        if let Some(s) = sessao {
            b = b.header("mcp-session-id", s);
        }
        let r = app
            .clone()
            .oneshot(b.body(Body::from(corpo.to_string())).unwrap())
            .await
            .unwrap();
        let cab = r.headers().clone();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (cab, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn fala_mcp() {
        let d = tempfile::tempdir().unwrap();
        let mut reg = zylos_ferramentas::Registro::com_nativas();
        reg.registrar_arc(
            crate::ferramentas_integracoes::do_ambiente(&|n| {
                (n == "SLACK_BOT_TOKEN").then(|| "x".to_string())
            })[0]
                .clone(),
        )
        .unwrap();
        let st = ExecucoesState::novo(
            zylos_pensar::Config {
                pasta_bots: d.path().into(),
                arquivo_chaves: d.path().join(".env"),
                provedores_extra: None,
                tempo_limite: std::time::Duration::from_secs(5),
            },
            Default::default(),
            reg,
        )
        .com_espacos(d.path().join("espacos"));
        let app = rotas()
            .with_state(st)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (cab, v) = rpc(
            &app,
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
            None,
        )
        .await;
        let sessao = cab["mcp-session-id"].to_str().unwrap().to_string();
        assert_eq!(v["result"]["serverInfo"]["name"], "zylos");
        let (_, v) = rpc(
            &app,
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            Some(&sessao),
        )
        .await;
        assert!(v["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "matematica.calcular"));
        let (_, v) = rpc(
            &app,
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"matematica.calcular","arguments":{"expressao":"6*7"}}}),
            Some(&sessao),
        )
        .await;
        assert_eq!(v["result"]["content"][0]["text"], "42");
        assert_eq!(v["result"]["isError"], false);
        // Escreve no espaço da sessão.
        let (_, v) = rpc(
            &app,
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"arquivos.escrever","arguments":{"caminho":"a.txt","conteudo":"x"}}}),
            Some(&sessao),
        )
        .await;
        assert_eq!(v["result"]["isError"], false, "{v}");
        assert!(d
            .path()
            .join(format!("espacos/mcp-{sessao}/a.txt"))
            .exists());
        // Envio externo é recusado.
        let (_, v) = rpc(
            &app,
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"integracoes.slack.enviar","arguments":{"destino":"C","conteudo":"x"}}}),
            Some(&sessao),
        )
        .await;
        assert_eq!(v["result"]["isError"], true);
        let (_, v) = rpc(&app, json!({"jsonrpc":"2.0","id":6,"method":"nada"}), None).await;
        assert_eq!(v["error"]["code"], -32601);
    }
}
