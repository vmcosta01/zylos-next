//! O que depende do ambiente no servidor MCP (binário próprio, para não mexer nos outros
//! testes): prazo da aprovação (`ZYLOS_MCP_PRAZO_APROVACAO`) e `[mcp] expor_bots` do
//! `mcp.toml` (`ZYLOS_MCP_FILE`).

mod mcp_comum;
use mcp_comum::*;

#[tokio::test]
async fn prazo_da_aprovacao_e_bots_expostos() {
    let cfg = tempfile::tempdir().unwrap();
    let toml = cfg.path().join("mcp.toml");
    std::fs::write(&toml, "[mcp]\nexpor_bots = [\"calc\", \"nao-existe\"]\n").unwrap();
    std::env::set_var("ZYLOS_MCP_FILE", &toml);
    std::env::set_var("ZYLOS_MCP_PRAZO_APROVACAO", "1");

    let a = montar(local()).await;
    let s = iniciar(&a.app, "", json!({})).await;

    // Só os bots do mcp.toml que existem.
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    let nomes: Vec<&str> = v[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .filter(|n| n.starts_with("bot."))
        .collect();
    assert_eq!(nomes, vec!["bot.calc"]);

    // Sem elicitation e ninguém na caixa: o prazo vence, nada roda e o pedido sai da fila.
    let (_, _, msgs) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":"p","method":"tools/call",
        "params":{"name":"teste.enviar","arguments":{"para":"ana","texto":"oi"}}}),
        true,
    )
    .await;
    let r = resultado(&msgs);
    assert_eq!(r["result"]["isError"], true, "{r}");
    let texto = r["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        texto.contains("ninguém aprovou teste.enviar em 1 s"),
        "{texto}"
    );
    let (_, v) = pedir(&a.app, Method::GET, "/api/v1/aprovacoes", None).await;
    assert!(
        !v["aprovacoes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["bot_id"] == "mcp"),
        "pedido vencido ainda pendente: {v}"
    );
    // E nada foi registrado como feito.
    let feitos = a
        .livro
        .ledger
        .list_by_tag(&format!("mcp-{s}"), 0, 10)
        .await
        .unwrap();
    assert!(
        feitos
            .iter()
            .all(|e| !serde_json::to_string(e).unwrap().contains("enviado para")),
        "{feitos:?}"
    );
}
