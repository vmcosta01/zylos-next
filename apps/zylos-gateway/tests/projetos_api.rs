//! `/api/v1/projetos` (F31): chat, conversas com estado, cartões, memória e presença sobre
//! uma empresa da F9. Nada aqui chama modelo: as conversas vêm do quadro.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_empresa::projeto::{Autor, Aviso, EstadoConversa, FilaAvisos};
use zylos_empresa::Loja;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn montar() -> (tempfile::TempDir, Router) {
    let d = tempfile::tempdir().unwrap();
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let precos = Precos::de_json(r#"{"modelos": {}}"#).unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.path().join("espacos"))
        .com_empresas(d.path().join("empresas"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (d, app)
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

const SITE: &str = r#"
nome = "site"
missao = "Manter o site no ar"
instrucoes = "Responda em português."

[[cargos]]
id = "coordenador"
titulo = "Coordenador"
bot = "coordenador"

[[cargos]]
id = "dev"
titulo = "Dev"
bot = "dev"
chefe = "coordenador"
"#;

async fn criar(app: &Router) -> u64 {
    let (s, v) = pedir(
        app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": SITE})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = pedir(
        app,
        Method::POST,
        "/api/v1/empresas/site/tarefas",
        Some(json!({"titulo": "Consertar o login", "cargo": "dev"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    v["id"].as_u64().unwrap()
}

#[tokio::test]
async fn biblioteca_diz_de_que_conversa_veio_o_arquivo() {
    let (d, app) = montar();
    let id = criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    for caminho in ["relatorios/fim.md", "solto.md"] {
        loja.guardar_na_biblioteca("site", caminho, b"# Fim\n")
            .unwrap();
    }
    let m = loja
        .postar_com_anexos(
            "site",
            Autor::Conversa { tarefa: id },
            "Relatório pronto.",
            Some(id),
            vec!["relatorios/fim.md".into()],
        )
        .unwrap();

    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/biblioteca", None).await;
    assert_eq!(s, StatusCode::OK);
    let arquivos = v["arquivos"].as_array().unwrap();
    assert_eq!(arquivos.len(), 2);
    assert_eq!(
        arquivos[0]["origem"],
        json!({"mensagem": m.id, "conversa": id, "titulo": "Consertar o login", "em": m.em})
    );
    assert_eq!(arquivos[1]["caminho"], "solto.md");
    assert!(arquivos[1]["origem"].is_null());
}

#[tokio::test]
async fn biblioteca_mostra_e_baixa_nome_com_espaco_e_acento() {
    let (d, app) = montar();
    criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    loja.guardar_na_biblioteca("site", "Petição João.txt", b"conteudo")
        .unwrap();
    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/biblioteca", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["recusados"], json!(0));
    let arquivos = v["arquivos"].as_array().unwrap();
    assert_eq!(arquivos.len(), 1);
    assert_eq!(arquivos[0]["caminho"], "Petição João.txt");
    let b = Request::builder()
        .uri("/api/v1/projetos/site/biblioteca/Peti%C3%A7%C3%A3o%20Jo%C3%A3o.txt");
    let r = app
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(
        r.headers()
            .get(axum::http::header::CONTENT_DISPOSITION)
            .unwrap()
            .to_str()
            .unwrap(),
        "inline; filename=\"Peti__o Jo_o.txt\"; filename*=UTF-8''Peti%C3%A7%C3%A3o%20Jo%C3%A3o.txt"
    );
}

fn cartao(tarefa: u64, sem_volta: bool) -> Value {
    json!({
        "pergunta": "Trocar a biblioteca de login?",
        "opcoes": [
            {"rotulo": "Trocar", "consequencia": "Mais trabalho agora."},
            {"rotulo": "Manter", "consequencia": "Conserto pontual."}
        ],
        "recomendada": 1,
        "motivo": "menos risco",
        "tarefa": tarefa,
        "sem_volta": sem_volta
    })
}

#[tokio::test]
async fn arquivar_e_desarquivar_conversa() {
    let (_d, app) = montar();
    let id = criar(&app).await;
    let uri = format!("/api/v1/projetos/site/conversas/{id}/arquivar");
    let (status, _) = pedir(&app, Method::POST, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, corpo) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/conversas/{id}/concluir"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corpo["estado"], "concluida");
    let (status, corpo) = pedir(&app, Method::POST, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corpo["estado"], "arquivada");
    assert!(corpo["arquivada_em"].is_string());
    let (status, corpo) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site?arquivadas=true",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corpo["conversas"].as_array().map(Vec::len), Some(1));
    assert_eq!(corpo["contagem"], json!({"arquivada": 1}));
    let (status, corpo) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site?arquivadas=false",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corpo["conversas"].as_array().map(Vec::len), Some(0));
    let (status, corpo) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/conversas/{id}/desarquivar"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corpo["estado"], "concluida");
    assert!(corpo["arquivada_em"].is_null());
}

#[tokio::test]
async fn projeto_mostra_conversas_com_estado_e_cartoes() {
    let (_d, app) = montar();
    let t = criar(&app).await;

    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["projetos"][0]["nome"], "site");
    assert_eq!(v["projetos"][0]["coordenador"], "coordenador");
    assert_eq!(v["projetos"][0]["conversas"]["trabalhando"], 1, "{v}");

    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["projeto"]["instrucoes"], "Responda em português.");
    assert_eq!(
        v["conversas"][0]["estado"],
        json!(EstadoConversa::Trabalhando)
    );
    assert_eq!(v["conversas"][0]["rotulo"], "trabalhando");
    // 43.10: aberta e sem execução rodando = ociosa.
    assert_eq!(v["conversas"][0]["estagio"], "ociosa", "{v}");
    assert_eq!(v["conversas"][0]["estagio_rotulo"], "ociosa");

    // Um cartão aberto põe a conversa em "precisa de você" e aparece no chat dela.
    let (s, c) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(cartao(t, false)),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    let cid = c["id"].as_u64().unwrap();
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(
        v["conversas"][0]["estado"],
        json!(EstadoConversa::PrecisaDeVoce)
    );
    assert_eq!(v["cartoes_abertos"].as_array().unwrap().len(), 1);
    let (_, ch) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/projetos/site/chat?conversa={t}"),
        None,
    )
    .await;
    assert_eq!(ch["mensagens"][0]["cartao"], cid);

    // Cartão inválido e para conversa que não existe.
    let mut ruim = cartao(t, false);
    ruim["recomendada"] = json!(9);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(ruim),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(cartao(99, false)),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // A pessoa escolhe uma vez; a segunda dá conflito.
    let uri = format!("/api/v1/projetos/site/cartoes/{cid}/escolher");
    let (s, v) = pedir(&app, Method::POST, &uri, Some(json!({"opcao": 0}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["escolha"]["opcao"], 0);
    let (s, _) = pedir(&app, Method::POST, &uri, Some(json!({"opcao": 1}))).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes/77/escolher",
        Some(json!({"opcao": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // Retirar um cartão que deixou de importar.
    let (_, c2) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(cartao(t, true)),
    )
    .await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/cartoes/{}/fechar", c2["id"]),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["escolha"]["opcao"], Value::Null);
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/cartoes?abertos=true",
        None,
    )
    .await;
    assert_eq!(v["cartoes"], json!([]));
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(
        v["conversas"][0]["estado"],
        json!(EstadoConversa::Trabalhando)
    );
}

#[tokio::test]
async fn reacoes_recebi_e_correcao_no_chat() {
    // F42 42.4 e 42.8: o coordenador marca 👀 ao receber; a pessoa reage e corrige a sua.
    let (_d, app) = montar();
    criar(&app).await;
    let (s, m) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Publica amanhã."})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    let id = m["id"].as_u64().unwrap();
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/chat", None).await;
    assert_eq!(v["mensagens"].as_array().unwrap().len(), 1);
    assert_eq!(
        v["mensagens"][0]["reacoes"],
        json!([{"emoji": "👀", "autor": {"tipo": "coordenador"}}])
    );
    let url = format!("/api/v1/projetos/site/chat/{id}/reagir");
    let (s, r) = pedir(&app, Method::POST, &url, Some(json!({"emoji": "👍"}))).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["reacoes"].as_array().unwrap().len(), 2);
    let (s, r) = pedir(
        &app,
        Method::POST,
        &url,
        Some(json!({"emoji": "👍", "tirar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["reacoes"].as_array().unwrap().len(), 1);
    let (s, _) = pedir(&app, Method::POST, &url, Some(json!({"emoji": "ok"}))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat/99/reagir",
        Some(json!({"emoji": "👍"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/chat/{id}/editar"),
        Some(json!({"texto": "Publica sexta.", "nota": "data corrigida"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["texto"], "Publica sexta.\n\n_Editado: data corrigida_");
    assert!(r["editada_em"].is_string());
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/chat", None).await;
    assert_eq!(v["mensagens"].as_array().unwrap().len(), 1);
    assert_eq!(v["mensagens"][0]["texto"], r["texto"]);
}

#[tokio::test]
async fn chat_separa_principal_e_conversas() {
    let (_d, app) = montar();
    let t = criar(&app).await;
    let (s, m) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Como está o login?"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    assert_eq!(m["autor"]["tipo"], "pessoa");
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Use o teste novo.", "conversa": t})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "x", "conversa": 42})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "   "})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let n = |v: &Value| v["mensagens"].as_array().unwrap().len();
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/chat", None).await;
    assert_eq!(n(&v), 1);
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/chat?conversa=todas",
        None,
    )
    .await;
    assert_eq!(n(&v), 2);
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/chat?conversa=x",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/projetos/nada/chat", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn parar_com_lembrete_e_retomar() {
    let (_d, app) = montar();
    let t = criar(&app).await;
    let parar = format!("/api/v1/projetos/site/conversas/{t}/parar");
    let retomar = format!("/api/v1/projetos/site/conversas/{t}/retomar");

    let (s, v) = pedir(
        &app,
        Method::POST,
        &parar,
        Some(json!({"lembrar_em": "amanhã"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        &parar,
        Some(json!({"lembrar_em": "2099-01-01T08:00:00Z"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["estado"], json!(EstadoConversa::Parada));
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(v["conversas"][0]["estado"], json!(EstadoConversa::Parada));

    let (s, v) = pedir(&app, Method::POST, &retomar, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["estado"], json!(EstadoConversa::Trabalhando));
    let (s, _) = pedir(&app, Method::POST, &retomar, None).await;
    assert_eq!(s, StatusCode::CONFLICT);

    // Lembrete vencido: a conversa volta sozinha quando o projeto é lido.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &parar,
        Some(json!({"lembrar_em": "2020-01-01T08:00:00Z"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(
        v["conversas"][0]["estado"],
        json!(EstadoConversa::Trabalhando),
        "{v}"
    );
    assert_eq!(v["conversas"][0]["lembrar_em"], Value::Null);
}

#[tokio::test]
async fn memoria_por_assunto() {
    let (_d, app) = montar();
    criar(&app).await;
    let (s, v) = pedir(
        &app,
        Method::PUT,
        "/api/v1/projetos/site/memoria/estilo",
        Some(json!({"texto": "# Tom\nFrases curtas."})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/projetos/site/memoria/Assunto%20Ruim",
        Some(json!({"texto": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/projetos/site/memoria/grande",
        Some(json!({"texto": "a".repeat(5000)})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/memoria", None).await;
    assert_eq!(v["assuntos"][0]["assunto"], "estilo");
    assert_eq!(v["assuntos"][0]["resumo"], "Tom");
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/memoria/estilo",
        None,
    )
    .await;
    assert_eq!(v["texto"], "# Tom\nFrases curtas.");

    // 75.9: sem versão só cria; por cima de outro texto, precisa dizer a versão lida.
    let versao = v["versao"].clone();
    let estilo = "/api/v1/projetos/site/memoria/estilo";
    let gravar = |corpo| pedir(&app, Method::PUT, estilo, Some(corpo));
    let (s, v) = gravar(json!({"texto": "# Outro"})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let (s, v) = gravar(json!({"texto": "# Tom\nFrases curtas."})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = gravar(json!({"texto": "# Tom\nFrases longas.", "versao": versao})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(v["memoria"].as_array().unwrap().len(), 1);

    let (s, _) = pedir(
        &app,
        Method::DELETE,
        "/api/v1/projetos/site/memoria/estilo",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/memoria/estilo",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(
        &app,
        Method::DELETE,
        "/api/v1/projetos/site/memoria/estilo",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ao_voltar_os_avisos_viram_um_resumo() {
    let (d, app) = montar();
    criar(&app).await;
    // Avisos que chegaram enquanto a pessoa estava fora.
    let loja = Loja::nova(d.path().join("empresas"));
    let aviso = |t: u64, titulo: &str, estado| Aviso {
        em: "2026-12-01T10:00:00Z".into(),
        tarefa: Some(t),
        titulo: titulo.into(),
        estado,
        texto: String::new(),
    };
    let fila = FilaAvisos {
        pendentes: vec![
            aviso(1, "Consertar o login", EstadoConversa::Trabalhando),
            aviso(1, "Consertar o login", EstadoConversa::ProntaParaRevisao),
            aviso(2, "Deploy", EstadoConversa::Falhou),
        ],
        ..Default::default()
    };
    loja.gravar_avisos("site", &fila).unwrap();
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(v["avisos_esperando"], 3);

    let (s, v) = pedir(&app, Method::POST, "/api/v1/projetos/site/presenca", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["estava_fora"], true);
    let r = v["resumo"].as_str().unwrap();
    assert!(
        r.contains("Pronto para revisão (1):\n- Consertar o login"),
        "{r}"
    );
    assert!(r.contains("Falhou (1):\n- Deploy"), "{r}");
    assert_eq!(loja.avisos("site").pendentes.len(), 0);

    // Logo depois a pessoa está presente: nada para resumir.
    let (_, v) = pedir(&app, Method::POST, "/api/v1/projetos/site/presenca", None).await;
    assert_eq!(v["estava_fora"], false);
    assert_eq!(v["resumo"], Value::Null);
    let (s, _) = pedir(&app, Method::POST, "/api/v1/projetos/nada/presenca", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

/// Auditoria de 2026-12-03: o número da mensagem vem da última linha do chat, e o
/// `POST .../chat` não pegava a trava. Mensagens ao mesmo tempo saíam com o mesmo número.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mensagens_ao_mesmo_tempo_tem_numeros_diferentes() {
    let (_d, app) = montar();
    criar(&app).await;
    let mut tarefas = Vec::new();
    for i in 0..24 {
        let app = app.clone();
        tarefas.push(tokio::spawn(async move {
            let (s, m) = pedir(
                &app,
                Method::POST,
                "/api/v1/projetos/site/chat",
                Some(json!({"texto": format!("mensagem {i}")})),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{m}");
            m["id"].as_u64().unwrap()
        }));
    }
    let mut ids = Vec::new();
    for t in tarefas {
        ids.push(t.await.unwrap());
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 24, "números repetidos: {ids:?}");
}

#[tokio::test]
async fn biblioteca_lista_e_serve_sem_rodar_html() {
    // F42 42.7: o que as conversas anexam fica na biblioteca do projeto.
    let (d, app) = montar();
    criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    loja.guardar_na_biblioteca("site", "relatorios/fim.md", b"# Fim\n")
        .unwrap();
    loja.guardar_na_biblioteca("site", "pagina.html", b"<script>x()</script>")
        .unwrap();
    assert!(loja
        .guardar_na_biblioteca("site", "../fora.md", b"x")
        .is_err());
    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/biblioteca", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let caminhos: Vec<&str> = v["arquivos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["caminho"].as_str().unwrap())
        .collect();
    assert!(caminhos.contains(&"relatorios/fim.md"), "{v}");
    assert!(caminhos.contains(&"pagina.html"), "{v}");
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/projetos/site/biblioteca/pagina.html")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert!(r.headers()["content-type"]
        .to_str()
        .unwrap()
        .starts_with("text/plain"));
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/biblioteca/nao-existe.md",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/biblioteca/..%2Fsite.toml",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn conversa_exportada_volta_em_outro_projeto() {
    // F42 42.10: exporta a conversa com o chat e importa noutra máquina (aqui, noutra loja).
    let (_d, app) = montar();
    let t = criar(&app).await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/chat",
        Some(json!({"texto": "Olha o formulário primeiro.", "conversa": t})),
    )
    .await;
    assert!(s.is_success(), "{s}");
    let loja = Loja::nova(_d.path().join("empresas"));
    loja.guardar_na_biblioteca("site", "notas/plano.md", b"# Plano\n")
        .unwrap();
    loja.postar_com_anexos(
        "site",
        zylos_empresa::projeto::Autor::Conversa { tarefa: t },
        "Segue o plano.",
        Some(t),
        vec!["notas/plano.md".into()],
    )
    .unwrap();
    let (s, x) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/projetos/site/conversas/{t}/exportar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{x}");
    assert_eq!(x["versao"], 1);
    assert!(!x["mensagens"].as_array().unwrap().is_empty(), "{x}");
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/conversas/999/exportar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (_d2, outro) = montar();
    criar(&outro).await;
    let (s, r) = pedir(
        &outro,
        Method::POST,
        "/api/v1/projetos/site/conversas/importar",
        Some(x.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let novo = r["id"].as_u64().unwrap();
    // O anexo foi junto e vale na outra máquina.
    assert_eq!(x["arquivos"][0]["caminho"], "notas/plano.md");
    let (s, _) = pedir(
        &outro,
        Method::GET,
        "/api/v1/projetos/site/biblioteca/notas/plano.md",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, v) = pedir(
        &outro,
        Method::GET,
        &format!("/api/v1/projetos/site/chat?conversa={novo}"),
        None,
    )
    .await;
    let textos: Vec<String> = v["mensagens"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["tarefa"].as_u64() == Some(novo))
        .map(|m| m["texto"].as_str().unwrap_or_default().to_string())
        .collect();
    assert!(textos.iter().any(|t| t.contains("formulário")), "{v}");
    let mut ruim = x;
    ruim["versao"] = json!(99);
    let (s, _) = pedir(
        &outro,
        Method::POST,
        "/api/v1/projetos/site/conversas/importar",
        Some(ruim),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn lista_de_conversas_filtra_por_estado() {
    // F42 42.15: a lista pode esconder as concluídas e ficar só com alguns estados.
    let (_d, app) = montar();
    let t = criar(&app).await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/site/tarefas",
        Some(json!({"titulo": "Trocar o logo", "cargo": "dev"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/projetos/site/conversas/{t}/concluir"),
        Some(json!({})),
    )
    .await;
    assert!(s.is_success(), "{r}");
    let n = |v: &Value| v["conversas"].as_array().unwrap().len();
    let (_, todas) = pedir(&app, Method::GET, "/api/v1/projetos/site", None).await;
    assert_eq!(n(&todas), 2);
    let (_, sem) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site?concluidas=false",
        None,
    )
    .await;
    assert_eq!(n(&sem), 1, "{sem}");
    assert_eq!(sem["contagem"], todas["contagem"]);
    let (_, so) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site?estado=concluida",
        None,
    )
    .await;
    assert_eq!(n(&so), 1);
    assert_eq!(so["conversas"][0]["id"], json!(t));
}

#[tokio::test]
async fn artefato_abre_isolado_e_comentario_vai_para_a_conversa() {
    // F42 42.14: a página publicada abre no cockpit e o comentário chega a quem publicou.
    let (d, app) = montar();
    let t = criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    loja.publicar_artefato("site", "plano", "Plano", Some(t), "<h1>Plano</h1>")
        .unwrap();
    let (s, v) = pedir(&app, Method::GET, "/api/v1/projetos/site/artefatos", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["artefatos"][0]["slug"], "plano");
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/projetos/site/artefatos/plano")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let csp = r.headers()["content-security-policy"].to_str().unwrap();
    assert!(csp.starts_with("sandbox"), "{csp}");
    assert!(!csp.contains("allow-same-origin"), "{csp}");
    let (s, c) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/artefatos/plano/comentarios",
        Some(json!({"texto": "Troque o título"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    assert_eq!(c["versao"], 1);
    let (_, v) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/projetos/site/chat?conversa={t}"),
        None,
    )
    .await;
    let ultimo = v["mensagens"].as_array().unwrap().last().unwrap().clone();
    assert!(
        ultimo["texto"]
            .as_str()
            .unwrap()
            .contains("Troque o título"),
        "{v}"
    );
    assert_eq!(ultimo["autor"]["tipo"], "pessoa");
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/artefatos/nada/comentarios",
        Some(json!({"texto": "oi"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/artefatos/plano/comentarios",
        Some(json!({"texto": "  "})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// F79.7: três conversas pedem algo que só a pessoa faz; nada notifica e a lista sai completa.
#[tokio::test]
async fn pendencias_de_tres_conversas_sem_notificar() {
    let (d, app) = montar();
    criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    for (tarefa, pedido) in [(1, "Aprovar o deploy"), (2, "Pagar"), (3, "Assinar")] {
        let autor = zylos_empresa::projeto::Autor::Conversa { tarefa };
        loja.pedir_a_pessoa("site", autor, pedido, "o lançamento")
            .unwrap();
    }
    assert!(loja.avisos("site").pendentes.is_empty());
    assert!(loja.chat("site", None).is_empty());

    let lista = "/api/v1/projetos/site/pendencias";
    let (s, v) = pedir(&app, Method::GET, lista, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let ps = v["pendencias"].as_array().unwrap();
    assert_eq!(ps.len(), 3, "{v}");
    assert_eq!(ps[0]["pedido"], "Aprovar o deploy");
    assert_eq!(ps[0]["destrava"], "o lançamento");
    assert_eq!(ps[2]["autor"], json!({"tipo": "conversa", "tarefa": 3}));

    let (s, v) = pedir(&app, Method::POST, &format!("{lista}/1/concluir"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = pedir(&app, Method::GET, lista, None).await;
    assert_eq!(v["pendencias"][0]["id"], 2, "as abertas vêm primeiro: {v}");
    assert_eq!(v["pendencias"][2]["id"], 1);
    assert!(v["pendencias"][2]["feito_em"].is_string());
    let (s, _) = pedir(&app, Method::POST, &format!("{lista}/9/concluir"), None).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// F44.11: três listas com fonte; decisão já resolvida some; não esvazia a fila.
#[tokio::test]
async fn precisa_de_mim_em_tres_listas_com_fonte() {
    let (d, app) = montar();
    let t = criar(&app).await;
    let loja = Loja::nova(d.path().join("empresas"));
    let aviso = |tarefa: u64, em: &str, titulo: &str, estado| Aviso {
        em: em.into(),
        tarefa: Some(tarefa),
        titulo: titulo.into(),
        estado,
        texto: String::new(),
    };
    let fila = FilaAvisos {
        pendentes: vec![
            // A conversa t pediu revisão, mas já seguiu: não aparece.
            aviso(
                t,
                "2026-12-01T10:00:00Z",
                "Consertar o login",
                EstadoConversa::ProntaParaRevisao,
            ),
            aviso(98, "2026-12-01T11:00:00Z", "Deploy", EstadoConversa::Falhou),
            aviso(
                99,
                "2026-12-01T12:00:00Z",
                "Escolher o tema",
                EstadoConversa::PrecisaDeVoce,
            ),
        ],
        ..Default::default()
    };
    loja.gravar_avisos("site", &fila).unwrap();

    let (s, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/precisa-de-mim",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let l = &v["listas"];
    assert_eq!(l["resposta"].as_array().unwrap().len(), 0, "{v}");
    let decisao = l["decisao"].as_array().unwrap();
    assert_eq!(decisao.len(), 1, "{v}");
    assert_eq!(decisao[0]["titulo"], "Escolher o tema");
    assert_eq!(decisao[0]["fonte"], "/projetos/site/conversas/99");
    assert_eq!(l["mudanca"][0]["titulo"], "Deploy", "{v}");
    let texto = v["texto"].as_str().unwrap();
    assert!(texto.contains("nada nas fontes conferidas"), "{texto}");

    // Cartão aberto entra como decisão, com o link do cartão.
    let (s, c) = pedir(
        &app,
        Method::POST,
        "/api/v1/projetos/site/cartoes",
        Some(cartao(t, false)),
    )
    .await;
    assert!(s.is_success(), "{c}");
    let (_, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/site/precisa-de-mim",
        None,
    )
    .await;
    let decisao = v["listas"]["decisao"].as_array().unwrap();
    assert_eq!(decisao.len(), 2, "{v}");
    assert!(decisao.iter().any(|i| i["fonte"]
        .as_str()
        .unwrap()
        .starts_with("/projetos/site/cartoes/")));

    // Só lê: a fila continua lá para o resumo de quando a pessoa voltar.
    assert_eq!(loja.avisos("site").pendentes.len(), 3);
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/projetos/nada/precisa-de-mim",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn planilha_pela_tela_janela_escrita_desfazer_grafico_e_xlsx() {
    // F47.11: a tela lê só a janela à vista e cada escrita dá para desfazer de uma vez.
    let (_d, app) = montar();
    criar(&app).await;
    let base = "/api/v1/projetos/site/planilhas";
    let (s, v) = pedir(&app, Method::POST, base, Some(json!({"nome": "Orçamento"}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let p = format!("{base}/{}", v["nome"].as_str().unwrap());
    let (s, _) = pedir(&app, Method::POST, base, Some(json!({"nome": "orçamento"}))).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (_, v) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(v["planilhas"], json!(["orçamento"]));

    let celulas: Vec<Value> = (1..=3)
        .map(|i| json!({"celula": format!("B{i}"), "valor": (i * 10).to_string()}))
        .chain([
            json!({"celula": "A1", "valor": "x"}),
            json!({"celula": "B100000", "valor": "=SUM(B1:B3)"}),
        ])
        .collect();
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{p}/celulas"),
        Some(json!({"celulas": celulas})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("{p}/janela?linha=99999&linhas=5000&colunas=2"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["usado"], json!([100000, 2]));
    assert_eq!(
        v["grade"]["celulas"].as_array().unwrap().len(),
        200,
        "a janela é cortada em 200 linhas"
    );
    assert_eq!(v["grade"]["celulas"][1][1]["valor"], "60");
    assert_eq!(v["grade"]["celulas"][1][1]["formula"], "=SUM(B1:B3)");

    // Congela a 1ª linha e a 1ª coluna: a janela traz as fixas e o filtro pula o cabeçalho.
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{p}/congelar"),
        Some(json!({"linhas": 1, "colunas": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{p}/congelar"),
        Some(json!({"linhas": 99, "colunas": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (_, v) = pedir(
        &app,
        Method::GET,
        &format!("{p}/janela?linha=50&colunas=2"),
        None,
    )
    .await;
    assert_eq!(v["congeladas"], json!([1, 1]), "{v}");
    assert_eq!(v["fixas"]["celulas"][0][0]["valor"], "x", "{v}");
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("{p}/filtro?coluna=2&texto=2&colunas=2"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let achadas = v["linhas"].as_array().unwrap();
    assert_eq!(achadas.len(), 1, "{v}");
    assert_eq!(achadas[0]["linha"], 2);
    assert_eq!(achadas[0]["celulas"][1]["valor"], "20");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{p}/formatar"),
        Some(json!({"intervalo": "B1:B3", "formato": {"numero": "moeda"}})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("{p}/grafico?intervalo=A1:B3&tipo=barras&titulo=T"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()["content-type"], "image/svg+xml");
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("{p}/xlsx"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    assert!(bytes.starts_with(b"PK"), "xlsx é um zip");

    // Desfaz o formato, o congelamento e depois a escrita inteira.
    for _ in 0..3 {
        let (s, v) = pedir(&app, Method::POST, &format!("{p}/desfazer"), None).await;
        assert_eq!((s, v["desfeito"].clone()), (StatusCode::OK, json!(true)));
    }
    let (_, v) = pedir(&app, Method::GET, &format!("{p}/janela"), None).await;
    assert_eq!(v["usado"], json!([0, 0]), "{v}");
    let (s, _) = pedir(&app, Method::GET, &format!("{base}/nada/janela"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/projetos/outro/planilhas", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn meu_mes_e_mapa_de_automacao_pela_tela() {
    // F47.7 e F47.2 na tela: o resumo do período e o mapa calculado pelo gateway.
    let (_d, app) = montar();
    let (s, v) = pedir(&app, Method::GET, "/api/v1/resumo?meses=3", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["meses"], 3);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/resumo?meses=2", None).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (s, v) = pedir(&app, Method::GET, "/api/v1/automatizar/mapa", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["perguntas"].as_array().map(Vec::len), Some(4));
    let t = |nome: &str, notas: [u8; 4], min: f64| {
        json!({"nome": nome, "repete": notas[0], "regra": notas[1], "digital": notas[2],
               "erro_barato": notas[3], "minutos_por_mes": min})
    };
    let corpo = json!({"tarefas": [t("Conciliar banco", [2, 2, 2, 0], 600.0), t("Relatório", [2, 2, 2, 2], 120.0)]});
    let (s, v) = pedir(&app, Method::POST, "/api/v1/automatizar/mapa", Some(corpo)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // A cara desce para depois da primeira segura, mesmo com mais ganho.
    assert_eq!(v["linhas"][0]["nome"], "Relatório");
    assert!(v["linhas"][1]["aviso"].as_str().unwrap().contains("caro"));
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/automatizar/mapa",
        Some(json!({"tarefas": [t("x", [3, 0, 0, 0], 1.0)]})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/automatizar/mapa",
        Some(json!({"tarefas": [t("x", [1, 1, 1, 1], 1e300)]})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}
