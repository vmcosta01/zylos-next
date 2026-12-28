//! F85.8: a tela ao vivo só faz o que o bot dela já pode, e pergunta o que ele perguntaria.

mod mcp_comum;
use mcp_comum::*;

fn bot(a: &Ambiente, nome: &str, resto: &str) {
    let b = a._d.path().join("bots").join(nome);
    std::fs::create_dir_all(&b).unwrap();
    let toml = format!("provedor = \"falso\"\nmodelo = \"m\"\n\n{resto}");
    std::fs::write(b.join("bot.toml"), toml).unwrap();
    std::fs::write(b.join("ALMA.md"), "Você ajuda.").unwrap();
}

async fn tela(a: &Ambiente, bot: &str, corpo: Value) -> (StatusCode, Value) {
    let uri = format!("/api/v1/bots/{bot}/tela");
    pedir(&a.app, Method::POST, &uri, Some(corpo)).await
}

fn envio(muda: bool) -> Value {
    json!({ "ferramenta": "teste.enviar", "argumentos": {"para": "ana", "texto": "oi"}, "muda": muda })
}

#[tokio::test]
async fn a_consulta_roda_so_com_ferramenta_de_leitura_do_bot() {
    let a = montar(local()).await;
    bot(
        &a,
        "carteiro",
        "[ferramentas]\npermitidas = [\"teste.*\"]\n",
    );
    let conta = json!({ "ferramenta": "matematica.calcular", "argumentos": {"expressao": "6*7"} });

    let (s, v) = tela(&a, "calc", conta.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["dados"].to_string().contains("42"), "{v}");

    // A mesma conta num bot sem a ferramenta, e um envio disfarçado de consulta.
    assert_eq!(tela(&a, "carteiro", conta).await.0, StatusCode::NOT_FOUND);
    let (s, v) = tela(&a, "carteiro", envio(false)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert!(v["detail"].as_str().unwrap().contains("Mutation"), "{v}");
    assert_eq!(tela(&a, "calc", envio(true)).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn o_botao_que_altera_espera_o_sim_da_pessoa() {
    let a = montar(local()).await;
    let permite = "[ferramentas]\npermitidas = [\"teste.*\"]\n\n[aprovacao]\n";
    bot(&a, "carteiro", permite);
    bot(
        &a,
        "mudo",
        &format!("{permite}negar = [\"teste.enviar\"]\n"),
    );

    for (aprovar, certo) in [(true, StatusCode::OK), (false, StatusCode::FORBIDDEN)] {
        let decidir = async {
            let pedido = loop {
                let (_, v) = pedir(&a.app, Method::GET, "/api/v1/aprovacoes", None).await;
                let lista = v["aprovacoes"].as_array().cloned().unwrap_or_default();
                if let Some(p) = lista.into_iter().find(|p| p["bot_id"] == "carteiro") {
                    break p;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            let id = pedido["id"].as_str().unwrap();
            let uri = format!("/api/v1/aprovacoes/{id}/decidir");
            let (s, v) = pedir(
                &a.app,
                Method::POST,
                &uri,
                Some(json!({"decisao": if aprovar { "aprovar" } else { "negar" }})),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{v}");
        };
        let ((s, v), ()) = tokio::join!(tela(&a, "carteiro", envio(true)), decidir);
        assert_eq!(s, certo, "{v}");
    }
    // O que o bot nunca pode, a tela também não: nem chega a perguntar.
    assert_eq!(tela(&a, "mudo", envio(true)).await.0, StatusCode::FORBIDDEN);
}
