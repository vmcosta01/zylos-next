//! 08 — Um fluxo montado em código: os mesmos blocos do editor visual, criados em Rust,
//! validados e executados pelo motor de fluxos do gateway (no mesmo processo).
//!
//! `cargo run -p zylos-exemplos --example 08_fluxo_programatico`

use axum::Router;
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_fluxos::{Aresta, Fluxo, No, Posicao, TipoNo};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;

fn no(id: &str, tipo: TipoNo, config: Value) -> No {
    No {
        id: id.into(),
        tipo,
        rotulo: String::new(),
        config,
        posicao: Posicao::default(),
    }
}

fn liga(de: &str, para: &str) -> Aresta {
    Aresta {
        de: de.into(),
        para: para.into(),
        porta: None,
    }
}

#[tokio::main]
async fn main() {
    // entrada → ferramenta (calculadora) → saída
    let fluxo = Fluxo {
        id: "orcamento".into(),
        nome: "Orçamento com imposto".into(),
        descricao: "Soma o imposto ao valor".into(),
        versao: 0,
        nos: vec![
            no("inicio", TipoNo::Entrada, json!({})),
            no(
                "conta",
                TipoNo::Ferramenta,
                json!({"ferramenta": "matematica.calcular",
                       "argumentos": {"expressao": "{{inicio.valor}} * 1.1"}}),
            ),
            no("fim", TipoNo::Saida, json!({})),
        ],
        arestas: vec![liga("inicio", "conta"), liga("conta", "fim")],
        entradas_schema: None,
        saidas_schema: None,
        agenda: None,
        entradas_agenda: None,
        webhook: false,
        incidente: None,
        gatilho_evento: None,
        base: None,
        encaixes: Default::default(),
        pasta: None,
    };
    let problemas = zylos_fluxos::validar(&fluxo);
    assert!(problemas.is_empty(), "fluxo inválido: {problemas:?}");
    println!("{}", zylos_fluxos::para_toml(&fluxo).unwrap());

    // Gateway no mesmo processo, só com as ferramentas embutidas.
    let pasta = tempfile::tempdir().unwrap();
    let cfg = zylos_pensar::Config {
        pasta_bots: pasta.path().join("bots"),
        arquivo_chaves: pasta.path().join(".env"),
        provedores_extra: None,
        tempo_limite: std::time::Duration::from_secs(30),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json(r#"{"modelos": {}}"#).unwrap(),
        Registro::com_embutidas(),
    )
    .com_fluxos(pasta.path().join("fluxos"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

    let http = reqwest::Client::new();
    let r = http
        .post(format!("{base}/fluxos"))
        .json(&fluxo)
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "gravar: {}", r.status());
    let r: Value = http
        .post(format!("{base}/fluxos/orcamento/executar"))
        .json(&json!({"entradas": {"valor": 250}, "esperar": true}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    println!("execução: {r}");
    assert!(r["saidas"].to_string().contains("275"), "{r}");
}
