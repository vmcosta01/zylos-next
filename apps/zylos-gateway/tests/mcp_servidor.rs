//! O servidor MCP do gateway (F27, `docs/mcp.md`) pelo HTTP: ferramentas com aprovação na
//! caixa única, egress, livro de evidências, elicitation, bots como ferramentas, recursos,
//! prompts, perfil Hermes e escopos dos tokens pessoais.

mod mcp_comum;
use mcp_comum::*;

#[tokio::test]
async fn lista_chama_recursos_e_prompts() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    let tools = v[0]["result"]["tools"].as_array().unwrap().clone();
    let achar = |n: &str| tools.iter().find(|t| t["name"] == n).cloned();
    let enviar = achar("teste.enviar").expect("ferramenta que pede aprovação aparece");
    assert!(enviar["description"]
        .as_str()
        .unwrap()
        .contains("aprovação"));
    assert_eq!(enviar["annotations"]["openWorldHint"], true);
    assert_eq!(
        achar("matematica.calcular").unwrap()["annotations"]["readOnlyHint"],
        true
    );
    assert!(achar("humano.perguntar").is_none());
    // Nenhum bot por padrão.
    assert!(tools
        .iter()
        .all(|t| !t["name"].as_str().unwrap().starts_with("bot.")));

    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
        "params":{"name":"matematica.calcular","arguments":{"expressao":"6*7"}}}),
        false,
    )
    .await;
    assert_eq!(v[0]["result"]["content"][0]["text"], "42");
    assert_eq!(v[0]["result"]["isError"], false);
    // Argumento errado é falha da ferramenta (o modelo corrige), não erro de protocolo.
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
        "params":{"name":"matematica.calcular","arguments":{}}}),
        false,
    )
    .await;
    assert_eq!(v[0]["result"]["isError"], true);
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call",
        "params":{"name":"nao.existe","arguments":{}}}),
        false,
    )
    .await;
    assert_eq!(v[0]["error"]["code"], -32602);

    // Recursos: memória dos bots e modelos; rastro de uma execução feita antes.
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":5,"method":"resources/list"}),
        false,
    )
    .await;
    let rs = v[0]["result"]["resources"].as_array().unwrap();
    assert!(
        rs.iter().any(|r| r["uri"] == "zylos://bots/calc/memoria"),
        "{rs:?}"
    );
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":6,"method":"resources/templates/list"}),
        false,
    )
    .await;
    assert_eq!(
        v[0]["result"]["resourceTemplates"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":7,"method":"resources/read",
        "params":{"uri":"zylos://bots/calc/memoria"}}),
        false,
    )
    .await;
    assert!(v[0]["result"]["contents"][0]["text"].is_string(), "{v:?}");
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":8,"method":"resources/read",
        "params":{"uri":"zylos://documentos/nao-existe"}}),
        false,
    )
    .await;
    assert_eq!(v[0]["error"]["code"], -32002);

    // Coleção de documentos com um documento: aparece, lê e busca.
    let indice =
        a.st.areas
            .documentos
            .indice(zylos_agente::TENANT_LOCAL)
            .unwrap();
    indice
        .adicionar(
            "Manual do Produto",
            "instalar.md",
            "teste",
            "# Instalar\nRode o instalador e reinicie.",
        )
        .await
        .unwrap();
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":9,"method":"resources/list"}),
        false,
    )
    .await;
    let uri = v[0]["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["uri"]
                .as_str()
                .unwrap()
                .starts_with("zylos://documentos/")
        })
        .unwrap()["uri"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(uri, "zylos://documentos/Manual%20do%20Produto");
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":10,"method":"resources/read","params":{"uri":uri}}),
        false,
    )
    .await;
    assert!(v[0]["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .contains("instalar.md"));
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":11,"method":"resources/read",
        "params":{"uri":"zylos://documentos/Manual%20do%20Produto/buscar/instalador"}}),
        false,
    )
    .await;
    assert!(
        v[0]["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("instalador"),
        "{v:?}"
    );

    // Prompts: as personas.
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":12,"method":"prompts/list"}),
        false,
    )
    .await;
    assert!(v[0]["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["name"] == "persona.pesquisador"));
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":13,"method":"prompts/get",
        "params":{"name":"persona.pesquisador","arguments":{"tarefa":"preço do cobre"}}}),
        false,
    )
    .await;
    let t = v[0]["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(
        t.contains("Pesquisador") && t.contains("preço do cobre"),
        "{t}"
    );

    // Sessão: desconhecida é 404; DELETE encerra.
    let (st, _, _) = mcp(
        &a.app,
        "",
        Some("nao-existe"),
        json!({"jsonrpc":"2.0","id":14,"method":"ping"}),
        false,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let r = a
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri("/api/v1/mcp")
                .header("mcp-session-id", &s)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::NO_CONTENT);
    let (st, _, _) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":15,"method":"ping"}),
        false,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ferramenta_com_aprovacao_espera_a_caixa_e_grava_evidencia() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "", json!({})).await;
    let chamada = {
        let (app, s) = (a.app.clone(), s.clone());
        tokio::spawn(async move {
            mcp(&app, "", Some(&s), json!({"jsonrpc":"2.0","id":"e1","method":"tools/call",
                "params":{"name":"teste.enviar","arguments":{"para":"ana","texto":"oi"},"_meta":{"progressToken":"p"}}}), true).await
        })
    };
    let p = pedido_pendente(&a.app).await;
    assert_eq!(p["tool_name"], "teste.enviar");
    assert!(
        p["summary"].as_str().unwrap().contains("Cliente de Teste"),
        "{p}"
    );
    let (st, v) = pedir(
        &a.app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{}/decidir", p["id"].as_str().unwrap()),
        Some(json!({"decisao": "aprovar"})),
    )
    .await;
    assert!(st.is_success(), "{st} {v}");
    let (_, cab, msgs) = chamada.await.unwrap();
    assert!(cab[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/event-stream"));
    assert!(
        msgs.iter().any(|m| m["method"] == "notifications/progress"
            && m["params"]["message"]
                .as_str()
                .unwrap()
                .contains("aguardando aprovação")),
        "{msgs:?}"
    );
    let r = resultado(&msgs);
    assert_eq!(r["id"], "e1");
    assert_eq!(r["result"]["isError"], false, "{r}");
    assert_eq!(r["result"]["content"][0]["text"], "enviado para ana");
    // Evidência da chamada, com quem aprovou.
    let entradas = a
        .livro
        .ledger
        .list_by_tag(&format!("mcp-{s}"), 0, 10)
        .await
        .unwrap();
    assert_eq!(entradas.len(), 1, "{entradas:?}");
    let txt = serde_json::to_string(&entradas[0]).unwrap();
    assert!(txt.contains("teste.enviar"), "{txt}");

    // Recusa: nada roda.
    let chamada = {
        let (app, s) = (a.app.clone(), s.clone());
        tokio::spawn(async move {
            mcp(
                &app,
                "",
                Some(&s),
                json!({"jsonrpc":"2.0","id":"e2","method":"tools/call",
                "params":{"name":"teste.enviar","arguments":{"para":"bia","texto":"oi"}}}),
                false,
            )
            .await
        })
    };
    let p = pedido_pendente(&a.app).await;
    pedir(
        &a.app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{}/decidir", p["id"].as_str().unwrap()),
        Some(json!({"decisao": "negar", "motivo": "não agora"})),
    )
    .await;
    let (_, _, msgs) = chamada.await.unwrap();
    let r = resultado(&msgs);
    assert_eq!(r["result"]["isError"], true);
    assert!(
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("recusada"),
        "{r}"
    );
}

#[tokio::test]
async fn egress_bloqueia_segredo_sem_abrir_pedido() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "", json!({})).await;
    let (_, _, msgs) = mcp(&a.app, "", Some(&s), json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"teste.enviar","arguments":{"para":"x","texto":format!("a chave é {CHAVE}")}}}), false).await;
    let r = resultado(&msgs);
    assert_eq!(r["result"]["isError"], true);
    assert!(
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("egress"),
        "{r}"
    );
    let (_, v) = pedir(&a.app, Method::GET, "/api/v1/aprovacoes", None).await;
    assert!(v["aprovacoes"].as_array().unwrap().is_empty(), "{v}");
}

#[tokio::test]
async fn elicitation_aprova_na_tela_do_cliente() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "", json!({"elicitation": {}})).await;
    // A pergunta chega pelo SSE; o cliente responde num POST separado com a mesma sessão.
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/mcp")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header("mcp-session-id", &s)
        .body(Body::from(
            json!({"jsonrpc":"2.0","id":"x","method":"tools/call",
            "params":{"name":"teste.enviar","arguments":{"para":"caio","texto":"oi"}}})
            .to_string(),
        ))
        .unwrap();
    let r = a.app.clone().oneshot(req).await.unwrap();
    let mut corpo = r.into_body().into_data_stream();
    use futures_util::StreamExt;
    let mut buf = String::new();
    let mut respondido = false;
    let mut fim = Value::Null;
    while let Some(Ok(b)) = tokio::time::timeout(Duration::from_secs(10), corpo.next())
        .await
        .unwrap()
    {
        buf.push_str(&String::from_utf8_lossy(&b));
        for l in buf.clone().lines() {
            let Some(d) = l.strip_prefix("data: ") else {
                continue;
            };
            let Ok(m) = serde_json::from_str::<Value>(d) else {
                continue;
            };
            if m["method"] == "elicitation/create" && !respondido {
                respondido = true;
                assert!(m["params"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("teste.enviar"));
                let (st, _, _) = mcp(
                    &a.app,
                    "",
                    Some(&s),
                    json!({"jsonrpc":"2.0","id":m["id"],
                    "result":{"action":"accept","content":{"aprovar":true}}}),
                    false,
                )
                .await;
                assert_eq!(st, StatusCode::ACCEPTED);
            }
            if m["id"] == "x" {
                fim = m;
            }
        }
        if !fim.is_null() {
            break;
        }
    }
    assert!(respondido);
    assert_eq!(fim["result"]["isError"], false, "{fim}");
    // A decisão ficou registrada na caixa, por quem tem o token (o dono local).
    let (_, v) = pedir(
        &a.app,
        Method::GET,
        "/api/v1/aprovacoes?estado=aprovada",
        None,
    )
    .await;
    let p = &v["aprovacoes"][0];
    assert_eq!(p["bot_id"], "mcp");
    assert_eq!(p["decidido_por"], zylos_agente::DONO_LOCAL, "{p}");
}

#[tokio::test]
async fn bot_como_ferramenta() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "?bot=calc", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "?bot=calc",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    let tools = v[0]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1, "com --bot só o bot aparece: {tools:?}");
    assert_eq!(tools[0]["name"], "bot.calc");
    assert!(tools[0]["outputSchema"].is_object());
    let (_, _, msgs) = mcp(&a.app, "?bot=calc", Some(&s), json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
        "params":{"name":"bot.calc","arguments":{"tarefa":"quanto é 6*7?","arquivos":[{"nome":"dados.txt","conteudo":"x"}]},
        "_meta":{"progressToken":1}}}), true).await;
    let r = resultado(&msgs);
    assert_eq!(r["result"]["isError"], false, "{r}");
    assert_eq!(r["result"]["content"][0]["text"], "Dá 42.");
    let sc = &r["result"]["structuredContent"];
    assert_eq!(sc["resposta"], "Dá 42.");
    assert_eq!(sc["estado"], "concluida");
    let id = sc["execucao_id"].as_str().unwrap();
    assert!(msgs.iter().any(|m| m["method"] == "notifications/progress"));
    // É uma execução normal do zylos.
    let (st, e) = pedir(
        &a.app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(e["bot"], "calc");
    // Bot fora da lista não roda.
    let (_, _, msgs) = mcp(
        &a.app,
        "?bot=calc",
        Some(&s),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
        "params":{"name":"bot.cuidadoso","arguments":{"tarefa":"x"}}}),
        false,
    )
    .await;
    assert_eq!(resultado(&msgs)["error"]["code"], -32602);
}

#[tokio::test]
async fn bot_parado_pergunta_pelo_elicitation() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "?bot=curioso", json!({"elicitation": {}})).await;
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/mcp?bot=curioso")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "text/event-stream")
        .header("mcp-session-id", &s)
        .body(Body::from(
            json!({"jsonrpc":"2.0","id":"b","method":"tools/call",
            "params":{"name":"bot.curioso","arguments":{"tarefa":"pergunte a cor"}}})
            .to_string(),
        ))
        .unwrap();
    let r = a.app.clone().oneshot(req).await.unwrap();
    let mut corpo = r.into_body().into_data_stream();
    use futures_util::StreamExt;
    let mut buf = String::new();
    let mut fim = Value::Null;
    let mut perguntou = false;
    while let Some(Ok(b)) = tokio::time::timeout(Duration::from_secs(10), corpo.next())
        .await
        .unwrap()
    {
        buf.push_str(&String::from_utf8_lossy(&b));
        let linhas: Vec<String> = buf.lines().map(str::to_string).collect();
        for l in linhas {
            let Some(d) = l.strip_prefix("data: ") else {
                continue;
            };
            let Ok(m) = serde_json::from_str::<Value>(d) else {
                continue;
            };
            if m["method"] == "elicitation/create" && !perguntou {
                perguntou = true;
                assert!(
                    m["params"]["message"]
                        .as_str()
                        .unwrap()
                        .contains("Qual a cor?"),
                    "{m}"
                );
                mcp(
                    &a.app,
                    "?bot=curioso",
                    Some(&s),
                    json!({"jsonrpc":"2.0","id":m["id"],
                    "result":{"action":"accept","content":{"resposta":"azul"}}}),
                    false,
                )
                .await;
            }
            if m["id"] == "b" {
                fim = m;
            }
        }
        if !fim.is_null() {
            break;
        }
    }
    assert!(perguntou);
    // A resposta chega ao bot com o autor (o `humano.perguntar` de sempre).
    let texto = fim["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(texto.contains("local:dono: azul"), "{fim}");
    assert_eq!(fim["result"]["structuredContent"]["estado"], "concluida");
}

#[tokio::test]
async fn escopos_e_papeis() {
    // Token só com mcp:ferramentas: não vê nem chama bots.
    let a = montar(Quem(
        Identidade::local(),
        Some(vec!["mcp:ferramentas".into()]),
    ))
    .await;
    let s = iniciar(&a.app, "?bot=calc&ferramentas=matematica.*", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "?bot=calc&ferramentas=matematica.*",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    let nomes: Vec<&str> = v[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(nomes.contains(&"matematica.calcular"));
    assert!(!nomes.iter().any(|n| n.starts_with("bot.")), "{nomes:?}");
    assert!(
        !nomes.contains(&"teste.enviar"),
        "--ferramentas filtra: {nomes:?}"
    );

    // Token sem escopo do MCP: recusado.
    let a = montar(Quem(Identidade::local(), Some(vec!["ler".into()]))).await;
    let (st, _, _) = mcp(
        &a.app,
        "",
        None,
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}),
        false,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Leitor: lê, mas não chama o que escreve.
    let leitor = Identidade {
        tenant: "acme".into(),
        dono: "acme:li".into(),
        papeis: vec![Papel::Leitor],
    };
    let a = montar(Quem(leitor, None)).await;
    let s = iniciar(&a.app, "", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"teste.enviar","arguments":{"para":"x","texto":"y"}}}),
        false,
    )
    .await;
    assert_eq!(v[0]["result"]["isError"], true);
    assert!(v[0]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("só lê"));
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
        "params":{"name":"matematica.calcular","arguments":{"expressao":"1+1"}}}),
        false,
    )
    .await;
    assert_eq!(v[0]["result"]["content"][0]["text"], "2");
    // Perfil Hermes é só de quem administra a instalação.
    let (st, _, _) = mcp(
        &a.app,
        "?perfil=hermes",
        None,
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}),
        false,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn perfil_hermes() {
    let a = montar(local()).await;
    let s = iniciar(&a.app, "?perfil=hermes", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "?perfil=hermes",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    let nomes: Vec<String> = v[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    for n in [
        "hermes.skills.buscar",
        "hermes.skills.ler",
        "hermes.memoria.consultar",
        "hermes.memoria.lembrar",
        "hermes.aprovacao.pedir",
        "hermes.orquestrar",
    ] {
        assert!(nomes.iter().any(|x| x == n), "{n} em {nomes:?}");
    }
    // Orquestrar: qualquer bot do zylos.
    let (_, _, msgs) = mcp(
        &a.app,
        "?perfil=hermes",
        Some(&s),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
        "params":{"name":"hermes.orquestrar","arguments":{"bot":"calc","tarefa":"6*7"}}}),
        false,
    )
    .await;
    let r = resultado(&msgs);
    assert_eq!(
        r["result"]["structuredContent"]["resposta"], "Dá 42.",
        "{r}"
    );
    // Pedir aprovação: vai para a caixa como pedido do MCP e volta a decisão.
    let chamada = {
        let (app, s) = (a.app.clone(), s.clone());
        tokio::spawn(async move {
            mcp(&app, "?perfil=hermes", Some(&s), json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
                "params":{"name":"hermes.aprovacao.pedir","arguments":{"resumo":"publicar o relatório","risco":"alto"}}}), false).await
        })
    };
    let p = pedido_pendente(&a.app).await;
    assert!(p["tool_name"]
        .as_str()
        .unwrap()
        .contains("publicar o relatório"));
    assert_eq!(p["action_category"], "delete_resource");
    pedir(
        &a.app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{}/decidir", p["id"].as_str().unwrap()),
        Some(json!({"decisao": "aprovar"})),
    )
    .await;
    let (_, _, msgs) = chamada.await.unwrap();
    assert_eq!(
        resultado(&msgs)["result"]["structuredContent"]["aprovado"],
        true
    );
    // Recursos valem também no perfil Hermes.
    let (_, _, v) = mcp(
        &a.app,
        "?perfil=hermes",
        Some(&s),
        json!({"jsonrpc":"2.0","id":4,"method":"resources/read",
        "params":{"uri":"zylos://bots/calc/memoria"}}),
        false,
    )
    .await;
    assert!(v[0]["result"]["contents"].is_array());
}

/// Achados da auditoria isolada: o cliente não abre bot escondido com `?bot=`, um token só
/// de bots não lê recursos nem prompts, e com token pessoal a resposta do cliente
/// (elicitation) não aprova nada: a decisão fica na caixa do zylos.
#[tokio::test]
async fn cliente_nao_passa_por_cima_da_governanca() {
    let operador = Identidade {
        tenant: "acme".into(),
        dono: "acme:op".into(),
        papeis: vec![Papel::Operador],
    };
    let a = montar(Quem(operador.clone(), Some(vec!["mcp:bots".into()]))).await;
    let s = iniciar(&a.app, "?bot=calc", json!({})).await;
    let (_, _, v) = mcp(
        &a.app,
        "?bot=calc",
        Some(&s),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    assert_eq!(v[0]["result"]["tools"], json!([]), "{v:?}");
    let (_, _, v) = mcp(
        &a.app,
        "?bot=calc",
        Some(&s),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":"bot.calc","arguments":{"tarefa":"1+1"}}}),
        false,
    )
    .await;
    assert!(v[0].get("error").is_some(), "bot fora do expor_bots: {v:?}");
    for (id, metodo, params) in [
        (3, "resources/list", json!({})),
        (4, "prompts/list", json!({})),
    ] {
        let (_, _, v) = mcp(
            &a.app,
            "",
            Some(&s),
            json!({"jsonrpc":"2.0","id":id,"method":metodo,"params":params}),
            false,
        )
        .await;
        let r = &v[0]["result"];
        let lista = r["resources"]
            .as_array()
            .or(r["prompts"].as_array())
            .unwrap();
        assert!(lista.is_empty(), "{metodo} sem mcp:ferramentas: {v:?}");
    }
    let (_, _, v) = mcp(
        &a.app,
        "",
        Some(&s),
        json!({"jsonrpc":"2.0","id":5,"method":"resources/read",
            "params":{"uri":"zylos://bots/calc/memoria"}}),
        false,
    )
    .await;
    assert!(v[0].get("error").is_some(), "{v:?}");

    // Token pessoal com elicitation: a pergunta não vai para o cliente; só a caixa decide.
    let a = montar(Quem(
        operador,
        Some(vec!["mcp:ferramentas".into(), "mcp:bots".into()]),
    ))
    .await;
    let s = iniciar(&a.app, "", json!({"elicitation": {}})).await;
    let chamada = {
        let (app, s) = (a.app.clone(), s.clone());
        tokio::spawn(async move {
            mcp(
                &app,
                "",
                Some(&s),
                json!({"jsonrpc":"2.0","id":"e","method":"tools/call",
                "params":{"name":"teste.enviar","arguments":{"para":"ana","texto":"oi"}}}),
                true,
            )
            .await
        })
    };
    let p = pedido_pendente(&a.app).await;
    pedir(
        &a.app,
        Method::POST,
        &format!("/api/v1/aprovacoes/{}/decidir", p["id"].as_str().unwrap()),
        Some(json!({"decisao": "negar", "motivo": "teste"})),
    )
    .await;
    let (_, _, msgs) = chamada.await.unwrap();
    assert!(
        !msgs.iter().any(|m| m["method"] == "elicitation/create"),
        "com token pessoal o cliente não aprova: {msgs:?}"
    );
    assert_eq!(resultado(&msgs)["result"]["isError"], true);
}
