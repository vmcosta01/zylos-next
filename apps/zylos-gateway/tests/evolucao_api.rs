//! F33: rotas `/api/v1/evolucao/*` e o trecho de memória que entra no começo da execução.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::Value;
use tower::ServiceExt;
use zylos_evolucao::{Acao, Escrita, Mudanca, Nivel, Origem};
use zylos_gateway::evolucao_api::{self, EvolucaoGateway};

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
