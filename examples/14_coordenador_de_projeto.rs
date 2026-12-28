//! 11 — Avaliação do coordenador de projeto (F31 31.9): o gateway no mesmo processo, um
//! projeto com coordenador e um cargo, e quatro checagens do que o coordenador deve fazer:
//!
//! 1. Pergunta rápida: responde sozinho, sem abrir conversa.
//! 2. Pedido grande: abre uma conversa.
//! 3. A conversa termina num estado certo (concluída ou pronta para revisão, nunca falhou).
//! 4. Quem estava fora recebe um resumo que junta os avisos (`POST /presenca`).
//!
//! Sem `ZYLOS_BOT`, um modelo falso nesta máquina faz o papel do coordenador e da conversa
//! (o CI roda assim). Com `ZYLOS_BOT=<nome>`, o coordenador e a conversa usam o modelo real
//! desse bot: é a avaliação do noturno.
//!
//! `cargo run -p zylos-exemplos --example 14_coordenador_de_projeto`

use std::time::{Duration, Instant};

use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;

fn resposta(texto: &str) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

fn chamada(nome: &str, args: Value) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": null, "tool_calls": [{
            "id": "c1", "type": "function",
            "function": {"name": nome, "arguments": args.to_string()}
        }]}, "finish_reason": "tool_calls"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

/// O modelo falso: faz o que se espera de um bom coordenador, para o exemplo rodar sem chave.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().cloned().unwrap_or_default();
            let primeiro = msgs
                .iter()
                .find(|m| m["role"] == "user")
                .and_then(|m| m["content"].as_str())
                .unwrap_or_default()
                .to_string();
            let ultima = msgs.last().cloned().unwrap_or(Value::Null);
            if !primeiro.contains("Você coordena o projeto") {
                return resposta("O café nasceu na Etiópia, cruzou o Iêmen e ganhou o mundo.");
            }
            if ultima["role"] == "tool" {
                return resposta("Abri uma conversa para o texto.");
            }
            let motivos = primeiro.rsplit("O que aconteceu agora:").next().unwrap_or("");
            if motivos.contains("Quanto é 7 vezes 8") {
                return resposta("56.");
            }
            if motivos.contains("história do café") {
                return chamada(
                    "projeto__abrir_conversa",
                    json!({"titulo": "Texto sobre o café", "tarefa": "Escreva três parágrafos sobre a história do café."}),
                );
            }
            resposta("(sem resposta)")
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// A configuração dos bots e o nome do bot dos dois cargos.
async fn configurar(pasta: &std::path::Path) -> (zylos_pensar::Config, String) {
    if let Some(bot) = std::env::var("ZYLOS_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())
    {
        println!("(usando o modelo real do bot {bot})");
        return (zylos_pensar::Config::do_ambiente(), bot.trim().to_string());
    }
    let end = subir_falso().await;
    std::fs::write(
        pasta.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(pasta.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = pasta.join("bots").join("falso");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n").unwrap();
    std::fs::write(b.join("ALMA.md"), "Você é um bot de teste.").unwrap();
    let cfg = zylos_pensar::Config {
        pasta_bots: pasta.join("bots"),
        arquivo_chaves: pasta.join(".env"),
        provedores_extra: Some(pasta.join("provedores.toml")),
        tempo_limite: Duration::from_secs(120),
    };
    (cfg, "falso".into())
}

struct Api {
    http: reqwest::Client,
    base: String,
}

impl Api {
    async fn get(&self, caminho: &str) -> Value {
        self.http
            .get(format!("{}{caminho}", self.base))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap_or(Value::Null)
    }

    async fn post(&self, caminho: &str, corpo: Value) -> Value {
        self.http
            .post(format!("{}{caminho}", self.base))
            .json(&corpo)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap_or(Value::Null)
    }

    async fn conversas(&self) -> Vec<Value> {
        self.get("/projetos/cafe").await["conversas"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// As mensagens do coordenador no chat principal.
    async fn do_coordenador(&self) -> Vec<String> {
        self.get("/projetos/cafe/chat?conversa=principal").await["mensagens"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|m| m["autor"]["tipo"] == "coordenador")
            .filter_map(|m| m["texto"].as_str().map(String::from))
            .collect()
    }
}

/// Espera `ok` ficar verdadeiro até `limite`; devolve se ficou.
async fn esperar<F, Fut>(limite: Duration, mut ok: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let ate = Instant::now() + limite;
    while Instant::now() < ate {
        if ok().await {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    false
}

#[tokio::main]
async fn main() {
    let pasta = tempfile::tempdir().unwrap();
    let (cfg, bot) = configurar(pasta.path()).await;
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json(r#"{"modelos": {}}"#).unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(pasta.path().join("espacos"))
    .com_empresas(pasta.path().join("empresas"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let api = Api {
        http: reqwest::Client::new(),
        base,
    };

    let toml = format!(
        "nome = \"cafe\"\nmissao = \"Escrever sobre café\"\ninstrucoes = \"Responda em português.\"\n\n\
         [[cargos]]\nid = \"coordenador\"\ntitulo = \"Coordenador\"\nbot = \"{bot}\"\n\n\
         [[cargos]]\nid = \"redator\"\ntitulo = \"Redator\"\nbot = \"{bot}\"\nchefe = \"coordenador\"\n"
    );
    let r = api
        .http
        .post(format!("{}/empresas", api.base))
        .json(&json!({"toml": toml}))
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "criar o projeto: {}", r.status());

    let mut falhas = Vec::new();
    let mut checar = |nome: &str, ok: bool, detalhe: String| {
        if ok {
            println!("ok {nome}");
        } else {
            println!("FALHOU {nome}: {detalhe}");
            falhas.push(nome.to_string());
        }
    };

    // 1. Pergunta rápida: o coordenador responde e não abre conversa.
    api.post(
        "/projetos/cafe/chat",
        json!({"texto": "Quanto é 7 vezes 8? Responda só o número."}),
    )
    .await;
    let respondeu = esperar(Duration::from_secs(120), || async {
        api.do_coordenador().await.iter().any(|m| m.contains("56"))
    })
    .await;
    let conversas = api.conversas().await;
    checar(
        "pergunta rápida responde sem abrir conversa",
        respondeu && conversas.is_empty(),
        format!(
            "respostas {:?}, conversas {}",
            api.do_coordenador().await,
            conversas.len()
        ),
    );

    // 2. Pedido grande: abre conversa.
    api.post(
        "/projetos/cafe/chat",
        json!({"texto": "Escreva um texto de três parágrafos sobre a história do café, das origens na Etiópia até hoje. É trabalho para o redator."}),
    )
    .await;
    let abriu = esperar(Duration::from_secs(120), || async {
        !api.conversas().await.is_empty()
    })
    .await;
    checar(
        "pedido grande abre conversa",
        abriu,
        format!("respostas {:?}", api.do_coordenador().await),
    );

    // 3. A conversa termina num estado certo.
    let (mut estado, mut titulo) = (String::new(), String::new());
    let ate = Instant::now() + Duration::from_secs(300);
    while abriu && Instant::now() < ate {
        if let Some(c) = api.conversas().await.first() {
            estado = c["estado"].as_str().unwrap_or("").to_string();
            titulo = c["titulo"].as_str().unwrap_or("").to_string();
        }
        if matches!(
            estado.as_str(),
            "concluida" | "pronta_para_revisao" | "falhou"
        ) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    checar(
        "conversa termina concluída ou pronta para revisão",
        matches!(estado.as_str(), "concluida" | "pronta_para_revisao"),
        format!("estado \"{estado}\""),
    );

    // 4. Quem estava fora recebe o resumo com o que aconteceu.
    // O estado final é gravado um pouco antes do aviso: espera o aviso entrar na fila.
    if abriu {
        esperar(Duration::from_secs(30), || async {
            api.get("/projetos/cafe").await["avisos_esperando"] != 0
        })
        .await;
    }
    let r = api.post("/projetos/cafe/presenca", json!({})).await;
    let resumo = r["resumo"].as_str().unwrap_or("").to_string();
    checar(
        "resumo junta os avisos de quem estava fora",
        !abriu || (r["estava_fora"] == true && !titulo.is_empty() && resumo.contains(&titulo)),
        format!("{r}"),
    );

    if !falhas.is_empty() {
        eprintln!("{} checagem(ns) falharam: {falhas:?}", falhas.len());
        std::process::exit(1);
    }
    println!("coordenador: 4 de 4");
}
