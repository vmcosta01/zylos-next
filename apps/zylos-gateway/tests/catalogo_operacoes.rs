//! F56.8: uma operação nova no catálogo aparece na API HTTP e no MCP, roda igual pelos dois,
//! e a versão fixada protege contra mudança.

mod mcp_comum;
use mcp_comum::*;

/// Operação nova, só leitura: devolve o texto ao contrário.
struct Inverter(Perfil);

#[async_trait]
impl Ferramenta for Inverter {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(
            a["texto"]
                .as_str()
                .unwrap_or("")
                .chars()
                .rev()
                .collect::<String>(),
        ))
    }
}

fn inverter(descricao: &str) -> Inverter {
    Inverter(Perfil::novo(
        "teste.inverter",
        descricao,
        json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]}),
        Efeito::Leitura,
    ))
}

#[tokio::test]
async fn operacao_nova_aparece_e_roda_na_api_e_no_mcp() {
    std::env::set_var("ZYLOS_OPERACOES_PRAZO_APROVACAO", "1");
    let a = montar(local()).await;
    a.st.ferramentas
        .write()
        .unwrap()
        .registrar(inverter("Inverte um texto."))
        .unwrap();

    // Catálogo da API.
    let (s, v) = pedir(&a.app, Method::GET, "/api/v1/operacoes", None).await;
    assert_eq!(s, StatusCode::OK);
    let op = v["operacoes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["nome"] == "teste.inverter")
        .cloned()
        .expect("operação nova no catálogo da API");
    assert_eq!(op["risco"], "baixo");
    assert_eq!(op["efeito"], "leitura");
    let versao = op["versao"].as_str().unwrap().to_string();
    assert_eq!(versao.len(), 12);
    // `GET /ferramentas` é o mesmo catálogo.
    let (_, f) = pedir(&a.app, Method::GET, "/api/v1/ferramentas", None).await;
    assert!(f["ferramentas"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["nome"] == "teste.inverter" && o["versao"] == versao.as_str()));

    // E no MCP.
    let sessao = iniciar(&a.app, "", json!({})).await;
    let (_, _, l) = mcp(
        &a.app,
        "",
        Some(&sessao),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        false,
    )
    .await;
    assert!(l[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["name"] == "teste.inverter"));

    // Mesma chamada, mesmo resultado.
    let (s, r) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/teste.inverter",
        Some(json!({"argumentos": {"texto": "abc"}, "versao": versao})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["erro"], false);
    assert_eq!(r["versao"], versao.as_str());
    let (_, _, m) = mcp(
        &a.app,
        "",
        Some(&sessao),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":"teste.inverter","arguments":{"texto":"abc"}}}),
        false,
    )
    .await;
    assert_eq!(r["conteudo"][0]["texto"], "cba");
    assert_eq!(
        m[0]["result"]["content"][0]["text"],
        r["conteudo"][0]["texto"]
    );

    // A evidência guarda a versão que rodou.
    let execucao = r["execucao_id"].as_str().unwrap();
    let entradas = a.livro.ledger.list_by_tag(execucao, 0, 10).await.unwrap();
    assert_eq!(entradas.len(), 1, "{entradas:?}");
    let txt = serde_json::to_string(&entradas[0]).unwrap();
    assert!(txt.contains(&format!("v{versao}-")), "{txt}");

    // Argumento errado: recusado sem rodar, igual ao MCP.
    let (s, _) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/teste.inverter",
        Some(json!({"argumentos": {}})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/nao.existe",
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // A operação mudou (um mod novo, por exemplo): a versão fixada antes não roda mais.
    {
        let mut r = a.st.ferramentas.write().unwrap();
        let mut novo = Registro::com_nativas();
        novo.registrar(Enviar::novo()).unwrap();
        novo.registrar(inverter("Inverte um texto, agora diferente."))
            .unwrap();
        *r = novo;
    }
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/teste.inverter",
        Some(json!({"argumentos": {"texto": "abc"}, "versao": versao})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert!(v["detail"].as_str().unwrap().contains(&versao));

    // O que pede aprovação espera a caixa; sem decisão no prazo, nada roda.
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/teste.enviar",
        Some(json!({"argumentos": {"para": "ana", "texto": "oi"}})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    assert!(
        v["detail"].as_str().unwrap().contains("ninguém aprovou"),
        "{v}"
    );
}

#[tokio::test]
async fn so_leitura_nao_executa_o_que_muda() {
    let a = montar(Quem(
        Identidade {
            papeis: vec![Papel::Leitor],
            ..Identidade::local()
        },
        None,
    ))
    .await;
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/teste.enviar",
        Some(json!({"argumentos": {"para": "ana", "texto": "oi"}})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    assert!(v["detail"].as_str().unwrap().contains("só lê"), "{v}");
}

#[tokio::test]
async fn token_sem_escopo_nao_ve_operacoes() {
    let a = montar(Quem(Identidade::local(), Some(vec!["ler".into()]))).await;
    let (_, v) = pedir(&a.app, Method::GET, "/api/v1/operacoes", None).await;
    assert_eq!(v["operacoes"].as_array().unwrap().len(), 0);
}
