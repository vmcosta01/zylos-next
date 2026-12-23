//! O gateway com os bots `copiloto` e `cauteloso`, para testar clientes AG-UI de verdade (F25.1j): o
//! `@ag-ui/client` oficial e o runtime do CopilotKit em `sdk/typescript/agui/teste`.
//!
//! `cargo run -p zylos-e2e --example modelo_falso -- 8790 &`
//! `cargo run -p zylos-e2e --example servidor_agui -- http://127.0.0.1:8790/v1 8791`
//!
//! Imprime `pronto http://127.0.0.1:8791` quando aceita pedidos.

use std::time::Duration;

use axum::Router;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let provedor = a
        .get(1)
        .cloned()
        .unwrap_or("http://127.0.0.1:8790/v1".into());
    let porta: u16 = a.get(2).and_then(|p| p.parse().ok()).unwrap_or(8791);
    let d = tempfile::tempdir()?;
    let p = d.path();
    std::fs::write(
        p.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{provedor}\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )?;
    std::fs::write(p.join(".env"), "FALSA_KEY=sk-falsa\n")?;
    let b = p.join("bots").join("copiloto");
    std::fs::create_dir_all(&b)?;
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n")?;
    std::fs::write(b.join("ALMA.md"), "[papel:copiloto] Você ajuda na tela.")?;
    // F78.5: para a pausa oficial, um bot que pede aprovação antes da conta.
    let c = p.join("bots").join("cauteloso");
    std::fs::create_dir_all(&c)?;
    std::fs::write(c.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\", \"humano.*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n")?;
    std::fs::write(c.join("ALMA.md"), "[papel:copiloto] Você confere antes.")?;
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: Some(p.join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").map_err(anyhow::Error::msg)?,
        Registro::com_nativas(),
    )
    .com_espacos(p.join("espacos"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    let l = tokio::net::TcpListener::bind(("127.0.0.1", porta)).await?;
    println!("pronto http://127.0.0.1:{porta}");
    axum::serve(l, app).await?;
    Ok(())
}
