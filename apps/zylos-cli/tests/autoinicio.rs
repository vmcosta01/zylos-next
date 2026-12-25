//! 149: a primeira chamada, que liga o serviço, já fala com o endereço que ele anunciou.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

use axum::{routing::get, Json, Router};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comando_que_liga_o_servico_usa_o_endereco_novo() {
    let ok = || async { Json(json!({"status": "healthy"})) };
    let app = Router::new()
        .route("/api/v1/health", get(ok))
        .route("/gateway/health", get(ok));
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, app).await.unwrap() });

    let d = tempfile::tempdir().unwrap();
    // O endereço da última vez, onde ninguém mais atende.
    let morta = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let anuncio = |porta: u16| json!({"host": "127.0.0.1", "porta": porta}).to_string();
    std::fs::write(d.path().join("gateway.json"), anuncio(morta)).unwrap();
    // O serviço só anuncia a porta nova e fica de pé.
    let daemon = d.path().join("daemon.sh");
    std::fs::write(
        &daemon,
        format!(
            "#!/bin/sh\necho '{}' > \"$ZYLOS_DADOS/gateway.json\"\nexec sleep 20\n",
            anuncio(porta)
        ),
    )
    .unwrap();
    std::fs::set_permissions(&daemon, std::fs::Permissions::from_mode(0o755)).unwrap();

    let saida = tokio::process::Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .arg("status")
        .env("ZYLOS_DADOS", d.path())
        .env("ZYLOS_DAEMON_BIN", &daemon)
        .env_remove("ZYLOS_GATEWAY_URL")
        .env_remove("ZYLOS_SEM_AUTOINICIO")
        .output()
        .await
        .unwrap();
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("iniciado automaticamente"), "{erro}");
    assert!(saida.status.success(), "{erro}");
    assert!(String::from_utf8_lossy(&saida.stdout).contains("healthy"));
}
