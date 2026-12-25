//! F33: rotas `/api/v1/evolucao/*` e o trecho de memória que entra no começo da execução.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::post, Extension, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_evolucao::{Acao, Escrita, Mudanca, Nivel, Origem};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_gateway::analytics_api::{create_analytics_router, AnalyticsHandle};
use zylos_gateway::evolucao_api::{self, EvolucaoGateway};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(metodo).uri(uri);
    let body = match corpo {
        Some(v) => {
            b = b.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let st = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 22)
        .await
        .unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn app(evo: Option<Arc<EvolucaoGateway>>) -> Router {
    Router::new().nest(
        "/api/v1",
        evolucao_api::router(evo).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    )
}

fn memoria(texto: &str) -> Mudanca {
    Mudanca {
        origem: Origem::automatica("revisor-memoria"),
        motivo: "Revisor guarda memória".into(),
        acao: None,
        escritas: vec![Escrita::texto(
            zylos_evolucao::memoria::caminho("local"),
            format!("# Memórias\n\n- [correcao] {texto} (2026-12-02)\n"),
        )],
    }
}

#[tokio::test]
async fn desligada_responde_503() {
    let (st, _) = pedir(&app(None), Method::GET, "/api/v1/evolucao/resumo", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn memoria_entra_no_prompt_aparece_no_resumo_e_volta_atras() {
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    evo.evolucao()
        .propor(
            Acao::MemoriaPropria,
            memoria("A pessoa usa vírgula decimal"),
        )
        .await
        .unwrap();
    let trecho = evolucao_api::trecho_de_memoria(&evo, "local").unwrap();
    assert!(trecho.contains("A pessoa usa vírgula decimal"));
    assert!(evolucao_api::trecho_de_memoria(&evo, "outro").is_none());

    let a = app(Some(evo.clone()));
    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/resumo", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["resumo"]["sozinhas"].as_array().unwrap().len(), 1);
    assert!(v["markdown"].as_str().unwrap().contains("Fiz sozinho"));

    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/historico?limite=5", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["commits"].as_array().unwrap().len(), 2);

    // Sem corpo: desfaz tudo que mudou sozinho hoje.
    let (st, v) = pedir(&a, Method::POST, "/api/v1/evolucao/desfazer", None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["desfeitos"].as_array().unwrap().len(), 1);
    assert!(evolucao_api::trecho_de_memoria(&evo, "local").is_none());
}

#[tokio::test]
async fn proposta_aprovada_e_rejeitada_pelas_rotas() {
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Observar, None).unwrap());
    let a = app(Some(evo.clone()));
    let d1 = evo
        .evolucao()
        .propor(Acao::MemoriaPropria, memoria("A pessoa prefere tabelas"))
        .await
        .unwrap();
    let zylos_evolucao::Desfecho::Pendente { proposta: p1 } = d1 else {
        panic!("nível 0 devia propor");
    };
    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/propostas", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["propostas"][0]["estado"], "pendente");

    let (st, v) = pedir(
        &a,
        Method::POST,
        &format!("/api/v1/evolucao/propostas/{p1}/aprovar"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["desfecho"]["tipo"], "aplicada");
    assert!(evolucao_api::trecho_de_memoria(&evo, "local").is_some());

    let (st, _) = pedir(
        &a,
        Method::POST,
        &format!("/api/v1/evolucao/propostas/{p1}/rejeitar"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = pedir(
        &a,
        Method::POST,
        "/api/v1/evolucao/propostas/nao-e-uuid/aprovar",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[test]
fn resumo_sai_uma_vez_quando_o_dia_vira() {
    use chrono::NaiveDate;
    let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    // Ligou agora: só marca hoje.
    assert_eq!(
        evolucao_api::dia_a_resumir(None, d("2026-12-02")),
        (None, d("2026-12-02"))
    );
    // Mesmo dia: nada.
    assert_eq!(
        evolucao_api::dia_a_resumir(Some(d("2026-12-02")), d("2026-12-02")),
        (None, d("2026-12-02"))
    );
    // Virou: resume ontem.
    assert_eq!(
        evolucao_api::dia_a_resumir(Some(d("2026-12-02")), d("2026-12-03")),
        (Some(d("2026-12-02")), d("2026-12-03"))
    );
}

#[tokio::test]
async fn resumo_do_dia_grava_o_arquivo_de_ontem() {
    use chrono::NaiveDate;
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    let ontem = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
    let hoje = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    assert!(evolucao_api::resumo_do_dia(&evo, ontem).await.is_none());
    let md = evolucao_api::resumo_do_dia(&evo, hoje).await.unwrap();
    assert!(md.contains("02/12/2026"), "{md}");
    let arq = evo.evolucao().pastas().estado.join("resumos/2026-12-02.md");
    assert!(arq.exists());
    // Não repete.
    assert!(evolucao_api::resumo_do_dia(&evo, hoje).await.is_none());
}

#[tokio::test]
async fn minerador_roda_uma_vez_por_dia_e_saude_sem_casos() {
    use chrono::NaiveDate;
    use zylos_gateway::execucoes_api::ExecucoesState;
    use zylos_pensar::Config;
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: casa.path().join("bots"),
            arquivo_chaves: casa.path().join(".env"),
            provedores_extra: None,
            tempo_limite: std::time::Duration::from_secs(5),
        },
        zylos_gateway::precos::Precos::de_json("{\"modelos\":{}}").unwrap(),
        zylos_ferramentas::Registro::novo(),
    );
    let hoje = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let m = evolucao_api::minerar_do_dia(&evo, &st, hoje).await.unwrap();
    assert_eq!((m.execucoes, m.novos.len()), (0, 0));
    assert!(evolucao_api::minerar_do_dia(&evo, &st, hoje)
        .await
        .is_none());

    // Sem as execuções do gateway o minerador não roda; com elas, roda na hora.
    let (s, _) = pedir(
        &app(Some(evo.clone())),
        Method::POST,
        "/api/v1/evolucao/minerar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    let com = Router::new().nest(
        "/api/v1",
        evolucao_api::router(Some(evo.clone()))
            .layer(axum::Extension(st.clone()))
            .layer(axum::middleware::from_fn(
                zylos_gateway::identidade::modo_local,
            )),
    );
    let (s, v) = pedir(&com, Method::POST, "/api/v1/evolucao/minerar", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["mineracao"]["execucoes"], 0);

    let (s, v) = pedir(
        &app(Some(evo)),
        Method::GET,
        "/api/v1/evolucao/saude?k=1",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["saude"]["conhecidos"], 0);
    assert_eq!(v["saude"]["falhando"], serde_json::json!([]));
}

#[tokio::test]
async fn lacos_pausados_listados_e_descartados() {
    use zylos_evolucao::portao::Laco;
    use zylos_evolucao::retomada::{salvar, Checkpoint};
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    let cp = Checkpoint {
        id: "skill-relatorio".into(),
        laco: Laco {
            rodada: 4,
            sem_ganho: 1,
            recusados: ["x".to_string()].into(),
            auditoria: vec![],
            vazio: None,
        },
        heldout_hash: "h".into(),
        semente_hex: None,
        placar_base: None,
        atualizado: chrono::Utc::now(),
    };
    salvar(&evo.evolucao().pastas().lacos(), &cp).unwrap();
    let a = app(Some(evo.clone()));
    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/lacos", None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["lacos"][0]["id"], "skill-relatorio");
    assert_eq!(v["lacos"][0]["rodada"], 4);
    let (st, _) = pedir(
        &a,
        Method::POST,
        "/api/v1/evolucao/lacos/skill-relatorio/descartar",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (_, v) = pedir(&a, Method::GET, "/api/v1/evolucao/lacos", None).await;
    assert_eq!(v["lacos"].as_array().unwrap().len(), 0);
    // id fora de [A-Za-z0-9_-] é recusado já na rota.
    let (st, _) = pedir(
        &a,
        Method::POST,
        "/api/v1/evolucao/lacos/a.b/descartar",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

/// 63.24: "faltou X" só conta; a mesma pessoa no mesmo dia não vale como outro pedido.
#[tokio::test]
async fn faltou_conta_pedido_sem_repetir_pessoa_no_mesmo_dia() {
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(evolucao_api::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    let a = app(Some(evo));
    let corpo = serde_json::json!({"texto": "faltou exportar o relatório em PDF"});
    for _ in 0..2 {
        let (st, v) = pedir(
            &a,
            Method::POST,
            "/api/v1/evolucao/faltou",
            Some(corpo.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(v["situacao"], "contando", "{v}");
        assert_eq!(v["vezes"], 1, "{v}");
        assert_eq!(v["precisa"], 3);
    }
    let (st, _) = pedir(
        &a,
        Method::POST,
        "/api/v1/evolucao/faltou",
        Some(serde_json::json!({"texto": "faltou"})),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

/// Um comando que falha sempre do mesmo jeito, no arquivo que está na pasta da execução.
struct Quebra(Perfil);

#[async_trait::async_trait]
impl Ferramenta for Quebra {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pasta = ctx.pasta_trabalho.as_ref().expect("a execução tem pasta");
        std::fs::create_dir_all(pasta).unwrap();
        std::fs::write(pasta.join("importar.py"), "linha['nome']").unwrap();
        let erro =
            "Traceback (most recent call last):\n  File \"importar.py\", line 1\nKeyError: 'nome'";
        Ok(Saida::texto(erro).com_dados(json!({"codigo_saida": 1})))
    }
}

/// Chama o comando uma vez e responde; a quem pede o porquê das falhas, explica. Guarda as
/// mensagens de sistema das conversas.
async fn subir_modelo(sistemas: Arc<Mutex<Vec<String>>>) -> String {
    let falso = post(move |Json(c): Json<Value>| {
        let sistemas = sistemas.clone();
        async move {
            let msgs = c["messages"].as_array().unwrap();
            let sistema = msgs[0]["content"].as_str().unwrap_or_default().to_string();
            let m = if sistema.contains("Você explica falhas") {
                let r = json!({"porques": [{"n": 1, "porque": "a coluna mudou de nome; leia o cabeçalho antes"}]});
                json!({"content": r.to_string()})
            } else if msgs.last().unwrap()["role"] == "tool" || c["tools"].is_null() {
                json!({"content": "Não consegui."})
            } else {
                sistemas.lock().unwrap().push(sistema);
                let nome = c["tools"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|t| t["function"]["name"].as_str())
                    .find(|n| n.ends_with("importar"));
                json!({"content": null, "tool_calls": [{"id": "c1", "type": "function",
                    "function": {"name": nome, "arguments": "{}"}}]})
            };
            Json(json!({"choices": [{"message": m, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5}}))
        }
    });
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    let app = Router::new().route("/v1/chat/completions", falso);
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// Defeito 153: três execuções que falham igual viram regra com causa, porquê e arquivo, sem
/// ninguém mandar evento, e a quarta já começa sabendo.
#[tokio::test]
async fn falha_repetida_vira_regra_e_chega_a_proxima_execucao() {
    let sistemas = Arc::new(Mutex::new(Vec::new()));
    let end = subir_modelo(sistemas.clone()).await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let bot = d.path().join("bots/dev");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(
        bot.join("bot.toml"),
        "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"teste.*\"]\n",
    )
    .unwrap();
    std::fs::write(bot.join("ALMA.md"), "Você importa planilhas.").unwrap();

    let mut ferramentas = Registro::novo();
    ferramentas
        .registrar(Quebra(Perfil::novo(
            "teste.importar",
            "Importa a planilha.",
            json!({"type": "object", "properties": {}}),
            Efeito::Leitura,
        )))
        .unwrap();
    let evo = Arc::new(evolucao_api::abrir(&d.path().join("casa"), Nivel::Sozinho, None).unwrap());
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        ferramentas,
    )
    .com_espacos(d.path().join("espacos"))
    .com_evolucao(Some(evo.clone()));
    let banco = zylos_analytics::AnalyticsStore::open_in_memory().unwrap();
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st)
            .merge(create_analytics_router(AnalyticsHandle::new(banco)).layer(Extension(evo)))
            .layer(axum::middleware::from_fn(
                zylos_gateway::identidade::modo_local,
            )),
    );
    let regras = || pedir(&app, Method::GET, "/api/v1/analytics/regras", None);
    // A falha é gravada em segundo plano, depois do fim da execução.
    let esperar = |campo: &'static str, quantos: u64| async move {
        for _ in 0..400 {
            let (st, v) = regras().await;
            assert_eq!(st, StatusCode::OK, "{v}");
            let n = v[campo]
                .as_u64()
                .or_else(|| v[campo].as_array().map(|a| a.len() as u64));
            if n == Some(quantos) {
                return v;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("{campo} não chegou a {quantos}: {}", regras().await.1);
    };
    let executar = || async {
        let corpo = json!({"tarefa": "importe a planilha"});
        let (st, v) = pedir(&app, Method::POST, "/api/v1/bots/dev/executar", Some(corpo)).await;
        assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    };
    for n in 1..=3 {
        executar().await;
        esperar("ocorrencias", n).await;
    }
    let v = esperar("em_vigor", 1).await;
    let r = &v["em_vigor"][0]["regra"];
    assert_eq!(r["causa"], "keyerror nome", "{v}");
    assert_eq!(
        r["porque"],
        "a coluna mudou de nome; leia o cabeçalho antes"
    );
    assert_eq!(r["arquivos"], json!(["importar.py"]));
    assert_eq!(v["em_vigor"][0]["servida"], 0);

    executar().await;
    let v = esperar("ocorrencias", 4).await;
    assert_eq!(v["em_vigor"][0]["servida"], 1, "{v}");
    let sistemas = sistemas.lock().unwrap();
    assert_eq!(sistemas.len(), 4);
    assert!(!sistemas[2].contains("Falhas que já se repetiram aqui"));
    assert!(
        sistemas[3].contains("keyerror nome: a coluna mudou de nome"),
        "{}",
        sistemas[3]
    );
}
