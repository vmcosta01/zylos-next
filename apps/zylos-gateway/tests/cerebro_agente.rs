//! Agente externo como cérebro de um bot (F27 27.13/27.26): um provedor `agente_cli` faz o
//! bot pensar pelo `claude -p` logado na assinatura, sem chave, e vem desligado por padrão.
//!
//! Binário de teste próprio: mexe em variáveis do processo (`ZYLOS_CLAUDE_BIN`, `HOME`,
//! `ZYLOS_ASSINATURA_COMO_CEREBRO`), o que atrapalharia os testes do `execucoes_api`.

#![allow(
    unsafe_code,
    reason = "set_var no processo deste binário, que tem um teste só"
)]
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Um `claude` falso: na 1ª volta pede `matematica.calcular` pelo bloco JSON; quando a
/// conversa já traz o resultado (403), responde em texto. Guarda os argumentos recebidos.
const CLAUDE_FALSO: &str = r#"#!/bin/sh
printf '%s\n' "$@" >> "$(dirname "$0")/args.txt"
case "$*" in
  *403*) R='Dá 403.' ;;
  *) R='```json\n{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"expressao\": \"(17*23)+sqrt(144)\"}}\n```' ;;
esac
echo '{"type":"system","subtype":"init","session_id":"s-1","model":"falso"}'
printf '%s\n' "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"$R\",\"usage\":{\"input_tokens\":7,\"output_tokens\":3}}"
"#;

async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(metodo).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header(header::CONTENT_TYPE, "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn bot_pensa_pelo_agente_da_assinatura_so_quando_ligado() {
    let d = tempfile::tempdir().unwrap();
    let bin = d.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let claude = bin.join("claude");
    std::fs::write(&claude, CLAUDE_FALSO).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        "[[provedor]]\nnome = \"assinatura\"\nlingua = \"agente_cli\"\nendereco = \"claude\"\n",
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "").unwrap();
    let b = d.path().join("bots").join("pela-assinatura");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(
        b.join("bot.toml"),
        "provedor = \"assinatura\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n",
    )
    .unwrap();
    std::fs::write(b.join("ALMA.md"), "Responda curto.").unwrap();
    // SAFETY: único teste deste binário; nada mais lê o ambiente ao mesmo tempo.
    unsafe {
        std::env::set_var("ZYLOS_CLAUDE_BIN", &claude);
        std::env::set_var("HOME", d.path());
        std::env::set_var("ZYLOS_DADOS", d.path().join(".zylos"));
        std::env::remove_var("USERPROFILE");
        std::env::remove_var("ZYLOS_ASSINATURA_COMO_CEREBRO");
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json(r#"{"modelos": {}}"#).unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"));
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    let tarefa = json!({"tarefa": "Quanto é (17*23)+sqrt(144)?"});

    // Desligado por padrão: o bot nem começa, e o agente não roda.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/pela-assinatura/executar",
        Some(tarefa.clone()),
    )
    .await;
    assert!(s.is_client_error(), "{s} {v}");
    assert!(
        v.to_string().contains("ZYLOS_ASSINATURA_COMO_CEREBRO"),
        "{v}"
    );
    assert!(!bin.join("args.txt").exists());

    // Ligado: o bot pensa pelo agente, a ferramenta roda no laço do zylos.
    // SAFETY: Único teste deste binário: nenhuma outra thread lê o ambiente enquanto ele muda.
    unsafe { std::env::set_var("ZYLOS_ASSINATURA_COMO_CEREBRO", "1") };
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/pela-assinatura/executar",
        Some(tarefa),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let mut fim = Value::Null;
    for _ in 0..400 {
        let (_, v) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if matches!(v["estado"].as_str(), Some("concluida" | "falhou")) {
            fim = v;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(fim["estado"], "concluida", "{fim}");
    assert_eq!(fim["resposta"], "Dá 403.");
    assert_eq!(fim["gasto"]["chamadas_ferramenta"], 1, "{fim}");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    // Só leitura, numa pasta própria do bot; as instruções e a ALMA vão na tarefa.
    assert!(
        args.contains("Read,Glob,Grep,LS") && !args.contains("Bash"),
        "{args}"
    );
    assert!(
        args.contains("Responda curto.") && args.contains("## Ferramentas"),
        "{args}"
    );
    assert!(d
        .path()
        .join(".zylos/cerebro-agente/pela-assinatura")
        .is_dir());
}
