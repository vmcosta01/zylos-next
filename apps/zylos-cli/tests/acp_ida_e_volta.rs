//! ACP zylos → zylos em processos de verdade (F27 27.28): o adaptador ACP do zylos
//! (`codigo.delegar_acp` por baixo) abre o `zylos-cli acp` como agente, que fala com um
//! gateway (falso aqui) e devolve a resposta do bot.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_acp::fichas::FichaAgente;
use zylos_ferramentas::agentes_externos::acp::AgenteAcp;
use zylos_ferramentas::agentes_externos::{AgenteExterno, EventoAgente, PedidoAgente, Permissoes};

type Tarefas = Arc<Mutex<Vec<String>>>;

async fn gateway_falso() -> (String, Tarefas) {
    let tarefas: Tarefas = Arc::default();
    let app = Router::new()
        .route("/api/v1/bots", get(|| async { Json(json!({"bots": [{"nome": "calc"}]})) }))
        .route(
            "/api/v1/bots/:nome/executar",
            post(|State(t): State<Tarefas>, Path(nome): Path<String>, Json(c): Json<Value>| async move {
                assert_eq!(nome, "calc");
                t.lock().unwrap().push(c["tarefa"].as_str().unwrap().to_string());
                Json(json!({"execucao_id": "e1"}))
            }),
        )
        .route(
            "/api/v1/execucoes/:id",
            get(|| async {
                Json(json!({"id": "e1", "estado": "concluida", "resposta": "Dá 403.", "atualizada_em": "t",
                    "mensagens": [
                        {"papel": "assistente", "partes": [], "chamadas": [{"id": "c1", "nome": "matematica.calcular", "argumentos": {"expressao": "17*23+12"}}]},
                        {"papel": "resultado_ferramenta", "id_chamada": "c1", "partes": [{"tipo": "texto", "texto": "403"}], "erro": false},
                        {"papel": "assistente", "partes": [{"tipo": "texto", "texto": "Dá 403."}], "chamadas": []}],
                    "pendentes": []}))
            }),
        )
        .route("/api/v1/aprovacoes", get(|| async { Json(json!({"aprovacoes": []})) }))
        .with_state(tarefas.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (base, tarefas)
}

#[tokio::test]
async fn zylos_abre_zylos_pelo_acp() {
    let (base, tarefas) = gateway_falso().await;
    let pasta = tempfile::tempdir().unwrap();
    let ficha = FichaAgente {
        nome: "zylos".into(),
        comando: env!("CARGO_BIN_EXE_zylos-cli").into(),
        args: vec![
            "--gateway-url".into(),
            base,
            "acp".into(),
            "--bot".into(),
            "calc".into(),
        ],
        env: [("HOME".to_string(), pasta.path().display().to_string())].into(),
        pasta: None,
        titulo: Some("zylos (calc)".into()),
        herdar_env: vec![],
    };
    let agente = AgenteAcp::novo(ficha);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let r = agente
        .executar(
            &PedidoAgente {
                tarefa: "Quanto é 17*23+12?".into(),
                pasta: pasta.path().to_path_buf(),
                permissoes: Permissoes::SoLeitura,
                orcamento_tempo: Duration::from_secs(60),
                modelo: None,
                retomar: None,
            },
            tx,
            CancellationToken::new(),
        )
        .await
        .unwrap();
    assert!(r.erro.is_none(), "{:?}", r.erro);
    assert_eq!(r.resposta.trim(), "Dá 403.");
    assert!(
        r.sessao.as_deref().is_some_and(|s| s.starts_with("zylos-")),
        "{:?}",
        r.sessao
    );
    let t = tarefas.lock().unwrap().clone();
    assert_eq!(t.len(), 1);
    assert!(
        t[0].starts_with("Quanto é 17*23+12?") && t[0].contains("editor de código"),
        "{t:?}"
    );
    // A ferramenta que o bot usou do outro lado chegou como passo.
    let mut evs = Vec::new();
    while let Ok(e) = rx.try_recv() {
        evs.push(e);
    }
    assert!(
        evs.iter().any(|e| matches!(e, EventoAgente::Ferramenta { nome, .. } if nome.contains("matematica.calcular"))),
        "{evs:?}"
    );
}
