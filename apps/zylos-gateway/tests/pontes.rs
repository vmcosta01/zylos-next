//! F73: uma ponte do zero até a consulta, com o cofre e o livro do gateway. A API mostra o nome
//! da pessoa (fica na máquina) e o MCP não (do outro lado há outro modelo).

mod mcp_comum;
use mcp_comum::*;

/// Chama a ferramenta direto, sem a caixa de aprovação, que tem os próprios testes.
async fn passo(r: &Registro, nome: &str, mut args: Value) -> String {
    args["ponte"] = json!("loja");
    let s = r
        .chamar(&format!("ponte.{nome}"), args, &Contexto::default())
        .await
        .unwrap_or_else(|e| panic!("{nome}: {e}"));
    s.partes
        .iter()
        .map(|p| serde_json::to_value(p).unwrap()["texto"].to_string())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn do_zero_a_consulta_e_o_nome_so_aparece_na_maquina() {
    let a = montar(local()).await;
    let d = tempfile::tempdir().unwrap();
    let programa = d.path().join("loja");
    std::fs::create_dir(&programa).unwrap();
    let banco = programa.join("loja.db");
    let sql = |s: &str| {
        rusqlite::Connection::open(&banco)
            .unwrap()
            .execute_batch(s)
            .unwrap();
    };
    sql("CREATE TABLE CLI (ID INTEGER PRIMARY KEY, NOMECLI TEXT);
         INSERT INTO CLI VALUES (1,'Ana Inventada'),(2,'Bruno Suposto'),(3,'Carla Falsa');");
    std::fs::write(
        programa.join("tela.sql"),
        "UPDATE CLI SET NOMECLI = :n WHERE ID = :i",
    )
    .unwrap();

    let casa = d.path().join("casa");
    let senha = Some("senha-de-teste".to_string());
    for f in zylos_gateway::pontes::ferramentas(&casa, senha, a.livro.clone()) {
        a.st.ferramentas.write().unwrap().registrar_arc(f).unwrap();
    }
    let r = a.st.ferramentas.read().unwrap().clone();

    let autorizacao = json!({
        "programa": "Loja", "pastas": [programa], "dono": "Dona Inventada",
        "autorizado_por": "Dona Inventada", "oferta_oficial": "nenhuma",
        "finalidade": "ler os clientes da própria loja para emitir relatório",
        "entradas": ["banco_aberto"], "dados_pessoais": []
    });
    passo(&r, "autorizar", autorizacao).await;
    assert!(passo(&r, "procurar", json!({})).await.contains("Sqlite"));
    let fonte = json!({"origem": {"tipo": "sqlite", "arquivo": banco}});
    passo(&r, "fonte", fonte).await;
    passo(&r, "estrutura", json!({"tabelas": ["CLI"]})).await;
    passo(&r, "codigo", json!({})).await;
    let foto = |m: &str| json!({"momento": m, "acao": "trocar o nome"});
    passo(&r, "fotografar", foto("antes")).await;
    sql("UPDATE CLI SET NOMECLI = 'Ana Trocada' WHERE ID = 1");
    passo(&r, "fotografar", foto("depois")).await;
    for (id, nome) in [
        ("1", "Ana Trocada"),
        ("2", "Bruno Suposto"),
        ("3", "Carla Falsa"),
    ] {
        let tela = json!({"tabela": "CLI", "chave": {"ID": id}, "visto": {"NOMECLI": nome}});
        passo(&r, "conferir_tela", tela).await;
    }
    let nomes = json!({
        "tabela": "CLI", "area": "cadastro", "recurso": "clientes",
        "campos": {"codigo": "ID", "nome": "NOMECLI"}
    });
    passo(&r, "mapear", nomes).await;
    passo(&r, "gerar", json!({})).await;
    // Guarda o mapa de volta no cofre das pontes e lê de novo.
    passo(&r, "copia_teste", json!({})).await;
    passo(&r, "copia_teste", json!({})).await;
    assert!(casa.join("cofres-ponte").is_dir());

    let args = json!({"ponte": "loja", "recurso": "clientes", "filtros": {"codigo": "2"}});
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/operacoes/ponte.consultar",
        Some(json!({ "argumentos": args })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let texto = v["conteudo"][0]["texto"].as_str().unwrap();
    assert!(texto.contains(r#""nome":"Bruno Suposto""#), "{texto}");

    let sessao = iniciar(&a.app, "", json!({})).await;
    let (_, _, m) = mcp(
        &a.app,
        "",
        Some(&sessao),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":"ponte.consultar","arguments":args}}),
        false,
    )
    .await;
    let texto = m[0]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        texto.contains("[NOME]") && !texto.contains("Suposto"),
        "{texto}"
    );

    let livro = a.livro.ledger.list_by_tag("ponte", 0, 100).await.unwrap();
    let tudo = serde_json::to_string(&livro).unwrap();
    assert!(tudo.contains("ponte.autorizada") && tudo.contains("ponte.contrato_gerado"));
    assert!(!tudo.contains("Suposto") && !tudo.contains("Trocada"));
}
