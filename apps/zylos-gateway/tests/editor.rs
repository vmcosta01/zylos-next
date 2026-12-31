//! Uma conversa vinda de um editor de código (27.23 e 27.24): o pedido da ferramenta só chega
//! ao editor depois da aprovação, e o que o editor responde volta para o bot.

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::codigo;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const PONTE: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90";

fn pedido_na_fala(dito: &str) -> Option<Value> {
    serde_json::from_str(dito.get(dito.find('{')?..=dito.rfind('}')?)?).ok()
}

/// Um modelo falso que pede a ferramenta escrita na tarefa (`{"nome":…,"argumentos":…}`) e
/// depois repete o resultado dela.
async fn modelo(Json(c): Json<Value>) -> Json<Value> {
    let mensagens = c["messages"].as_array().unwrap();
    let ultima = mensagens.last().unwrap();
    let dito = ultima["content"].as_str().unwrap();
    let mensagem = if ultima["role"] == "tool" {
        json!({"content": format!("Resultado: {dito}")})
    } else if let Some(pedido) = pedido_na_fala(dito) {
        json!({"content": null, "tool_calls": [{"id": "c1", "type": "function", "function": {
            "name": pedido["nome"].as_str().unwrap().replace('.', "__"),
            "arguments": pedido["argumentos"].to_string()
        }}]})
    } else {
        // O zylos também pergunta ao modelo sobre conteúdo de fora (o resultado do MCP).
        json!({"content": "ok"})
    };
    Json(json!({
        "choices": [{"message": mensagem, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
    }))
}

struct Cena {
    _d: tempfile::TempDir,
    app: Router,
}

impl Cena {
    /// O gateway com o bot `dev` e um editor ligado, com um servidor MCP.
    async fn abrir() -> Cena {
        let porta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", porta.local_addr().unwrap());
        let falso = Router::new().route("/v1/chat/completions", post(modelo));
        tokio::spawn(async move { axum::serve(porta, falso).await.unwrap() });

        let d = tempfile::tempdir().unwrap();
        let bot = d.path().join("bots/dev");
        std::fs::create_dir_all(&bot).unwrap();
        std::fs::write(
            bot.join("bot.toml"),
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\", \"codigo.*\"]\n",
        )
        .unwrap();
        std::fs::write(bot.join("ALMA.md"), "Você programa.").unwrap();
        std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
        std::fs::write(
            d.path().join("provedores.toml"),
            format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{base}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
        )
        .unwrap();
        let cfg = Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        };
        let mut ferramentas = Registro::com_nativas();
        for f in codigo::ferramentas(codigo::OpcoesCodigo::do_ambiente(&|_| None)) {
            ferramentas.registrar_arc(f).unwrap();
        }
        let precos = Precos::de_json(r#"{"modelos": {}}"#).unwrap();
        let st = ExecucoesState::novo(cfg, precos, ferramentas)
            .com_espacos(d.path().join("espacos"))
            .com_cofres(zylos_gateway::cofre_tenant::para_teste(
                &d.path().join("cofres"),
            ))
            .com_tokens(zylos_gateway::tokens_pessoais::em(
                d.path().join("tokens.db"),
            ))
            .com_cotas(zylos_gateway::cotas::Cotas::novo(
                d.path().join("cotas.json"),
                Default::default(),
            ));
        let rotas = create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
        let app = Router::new().nest("/api/v1", rotas);
        let cena = Cena { _d: d, app };
        let anuncio = json!({
            "editor": "zed", "sistema": "linux", "pasta": "/projeto",
            "arquivos": true, "terminal": true,
            "mcp": [{"nome": "mcp.editor_eco.ecoar", "descricao": "Devolve o texto.",
                     "esquema": {"type": "object", "properties": {"texto": {"type": "string"}}}}]
        });
        let (s, v) = cena.pedir(Method::PUT, "", Some(anuncio)).await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
        cena
    }

    /// `uri` que começa com `/api` vai como está; o resto é um caminho da ponte.
    async fn pedir(&self, metodo: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
        let uri = match uri.starts_with("/api") {
            true => uri.to_string(),
            false => format!("/api/v1/editor/pontes/{PONTE}{uri}"),
        };
        let r = Request::builder()
            .method(metodo)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(corpo.map_or_else(Body::empty, |c| Body::from(c.to_string())))
            .unwrap();
        let r = self.app.clone().oneshot(r).await.unwrap();
        let s = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
        (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// Uma pergunta em que o bot chama `nome`.
    async fn perguntar(&self, ponte: &str, nome: &str, argumentos: Value) -> (StatusCode, Value) {
        let tarefa = json!({"nome": nome, "argumentos": argumentos}).to_string();
        let corpo = json!({"tarefa": tarefa, "editor": ponte});
        self.pedir(Method::POST, "/api/v1/bots/dev/executar", Some(corpo))
            .await
    }

    async fn esperar(&self, id: &str, estado: &str) -> Value {
        let mut v = Value::Null;
        for _ in 0..200 {
            let uri = format!("/api/v1/execucoes/{id}");
            v = self.pedir(Method::GET, &uri, None).await.1;
            if v["estado"] == estado {
                return v;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("a execução não chegou a {estado}: {v}");
    }

    async fn decidir(&self, id: &str, aprovar: bool) {
        let uri = format!("/api/v1/execucoes/{id}/decidir");
        let corpo = json!({"aprovar": aprovar, "quem": "ana"});
        let (s, v) = self.pedir(Method::POST, &uri, Some(corpo)).await;
        assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    }

    /// O que o editor recebe ao buscar pedidos.
    async fn no_editor(&self, esperar: u8) -> Vec<Value> {
        let uri = format!("/pedidos?esperar={esperar}");
        let (s, v) = self.pedir(Method::GET, &uri, None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["pedidos"].as_array().unwrap().clone()
    }

    async fn responder(&self, pedido: &Value, texto: &str) {
        let corpo = json!({"id": pedido["id"],
            "feito": {"saida": {"partes": [{"tipo": "texto", "texto": texto}]}}});
        let (s, v) = self.pedir(Method::POST, "/respostas", Some(corpo)).await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    }
}

#[tokio::test]
async fn ler_vem_do_editor_sem_perguntar() {
    let cena = Cena::abrir().await;
    let (s, v) = cena
        .perguntar(PONTE, "arquivos.ler", json!({"caminho": "a.txt"}))
        .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let pedidos = cena.no_editor(10).await;
    assert_eq!(pedidos[0]["ferramenta"], "arquivos.ler");
    assert_eq!(pedidos[0]["argumentos"]["caminho"], "a.txt");
    cena.responder(&pedidos[0], "ainda não salvo").await;
    let id = v["execucao_id"].as_str().unwrap();
    let fim = cena.esperar(id, "concluida").await;
    assert!(
        fim["resposta"]
            .as_str()
            .unwrap()
            .contains("ainda não salvo"),
        "{fim}"
    );
}

#[tokio::test]
async fn escrita_comando_e_mcp_so_chegam_ao_editor_depois_do_sim() {
    let cena = Cena::abrir().await;
    for (nome, argumentos) in [
        (
            "arquivos.escrever",
            json!({"caminho": "a.txt", "conteudo": "oi"}),
        ),
        (
            "codigo.executar",
            json!({"linguagem": "bash", "codigo": "cargo test"}),
        ),
        ("mcp.editor_eco.ecoar", json!({"texto": "oi"})),
    ] {
        let (s, v) = cena.perguntar(PONTE, nome, argumentos.clone()).await;
        assert_eq!(s, StatusCode::ACCEPTED, "{v}");
        let id = v["execucao_id"].as_str().unwrap();
        let parada = cena.esperar(id, "aguardando_aprovacao").await;
        assert_eq!(parada["pendentes"][0]["nome"], nome);
        assert!(cena.no_editor(0).await.is_empty(), "{nome} chegou antes");

        cena.decidir(id, true).await;
        let pedidos = cena.no_editor(10).await;
        assert_eq!(pedidos[0]["ferramenta"], nome);
        assert_eq!(pedidos[0]["argumentos"], argumentos);
        cena.responder(&pedidos[0], "feito no editor").await;
        let fim = cena.esperar(id, "concluida").await;
        assert!(
            fim["resposta"]
                .as_str()
                .unwrap()
                .contains("feito no editor"),
            "{fim}"
        );
    }
}

#[tokio::test]
async fn o_nao_da_pessoa_nao_chega_ao_editor() {
    let cena = Cena::abrir().await;
    let (_, v) = cena
        .perguntar(
            PONTE,
            "arquivos.escrever",
            json!({"caminho": "a.txt", "conteudo": "oi"}),
        )
        .await;
    let id = v["execucao_id"].as_str().unwrap();
    cena.esperar(id, "aguardando_aprovacao").await;
    cena.decidir(id, false).await;
    cena.esperar(id, "concluida").await;
    assert!(cena.no_editor(0).await.is_empty());
}

#[tokio::test]
async fn editor_que_nao_esta_ligado_e_recusado_na_hora() {
    let cena = Cena::abrir().await;
    let outra = PONTE.replace('a', "b");
    let (s, v) = cena
        .perguntar(&outra, "arquivos.ler", json!({"caminho": "a.txt"}))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}
