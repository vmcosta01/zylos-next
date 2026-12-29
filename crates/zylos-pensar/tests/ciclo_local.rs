use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    routing::{get, post},
    Json, Router,
};
use reqwest::Client;
use serde_json::json;
use zylos_pensar::ciclo_local::{acordar, dormir, estado, raiz, ErroCiclo, EstadoLocal, Motor};

#[tokio::test]
async fn vllm_ciclo_completo() {
    // Antes do modelo falso: criar o cliente lê os certificados e pode gastar os 300 ms da carga.
    let cli = Client::new();
    let falso = zylos_modelo_falso::ModeloFalso::iniciar(zylos_modelo_falso::Config {
        tempo_carga: Duration::from_millis(300),
        ..Default::default()
    })
    .await
    .expect("falha ao iniciar modelo falso");

    let endereco = falso.endereco_v1();

    // Logo após iniciar deve estar carregando
    let est = estado(&cli, &endereco, Motor::Vllm, None).await;
    assert_eq!(est, EstadoLocal::Carregando);

    // Acordar com prazo suficiente deve concluir e ficar pronto
    let res = acordar(&cli, &endereco, Motor::Vllm, Duration::from_secs(3)).await;
    assert!(res.is_ok(), "acordar falhou: {:?}", res);

    let est = estado(&cli, &endereco, Motor::Vllm, None).await;
    assert_eq!(est, EstadoLocal::Pronto);

    // Dormir deve confirmar sono e incrementar contador
    let res = dormir(&cli, &endereco, Motor::Vllm, None, Duration::from_secs(3)).await;
    assert!(res.is_ok(), "dormir falhou: {:?}", res);

    let est = estado(&cli, &endereco, Motor::Vllm, None).await;
    assert_eq!(est, EstadoLocal::Dormindo);

    let contadores = falso.contadores();
    assert_eq!(contadores.sonos, 1);

    // Acordar novamente deve passar por carregando sem erro
    let res = acordar(&cli, &endereco, Motor::Vllm, Duration::from_secs(3)).await;
    assert!(res.is_ok(), "segundo acordar falhou: {:?}", res);

    let contadores = falso.contadores();
    assert_eq!(contadores.despertares, 1);
}

#[tokio::test]
async fn vllm_prazo_expirado_sem_repetir_wake() {
    let falso = zylos_modelo_falso::ModeloFalso::iniciar(zylos_modelo_falso::Config {
        tempo_carga: Duration::from_secs(2),
        ..Default::default()
    })
    .await
    .expect("falha ao iniciar modelo falso");

    let cli = Client::new();
    let endereco = falso.endereco_v1();

    // Prazo curto deve resultar em erro de prazo
    let res = acordar(&cli, &endereco, Motor::Vllm, Duration::from_millis(500)).await;

    match res {
        Err(ErroCiclo::Prazo {
            esperado, ultimo, ..
        }) => {
            assert_eq!(esperado, "pronto");
            assert_eq!(ultimo, EstadoLocal::Carregando);
        }
        other => panic!("esperava Err(Prazo), obteve: {:?}", other),
    }

    // Não deve ter enviado wake_up porque estava carregando, não dormindo
    let contadores = falso.contadores();
    assert_eq!(contadores.despertares, 0);
}

#[tokio::test]
async fn ollama_dormir_confirma_descarregamento() {
    let modelos: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec!["m1".to_string()]));

    let app = Router::new()
        .route("/", get(|| async { "Ollama is running" }))
        .route(
            "/api/ps",
            get({
                let modelos = modelos.clone();
                move || async move {
                    let lista = modelos.lock().unwrap().clone();
                    let arr: Vec<serde_json::Value> =
                        lista.iter().map(|n| json!({"name": n})).collect();
                    Json(json!({"models": arr}))
                }
            }),
        )
        .route(
            "/api/generate",
            post({
                let modelos = modelos.clone();
                move |body: Json<serde_json::Value>| async move {
                    let keep_alive = body.get("keep_alive").and_then(|v| v.as_i64()).unwrap_or(1);
                    if keep_alive == 0 {
                        let modelos = modelos.clone();
                        tokio::spawn(async move {
                            tokio::time::sleep(Duration::from_millis(150)).await;
                            modelos.lock().unwrap().clear();
                        });
                    }
                    Json(json!({}))
                }
            }),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let cli = Client::new();
    let endereco = format!("http://127.0.0.1:{}/v1", porta);

    let inicio = Instant::now();
    let res = dormir(
        &cli,
        &endereco,
        Motor::Ollama,
        Some("m1"),
        Duration::from_secs(5),
    )
    .await;
    let decorrido = inicio.elapsed();

    assert!(res.is_ok(), "dormir falhou: {:?}", res);
    assert!(
        decorrido >= Duration::from_millis(140),
        "descarregamento rápido demais: {:?}",
        decorrido
    );

    let est = estado(&cli, &endereco, Motor::Ollama, Some("m1")).await;
    assert_eq!(est, EstadoLocal::Dormindo);
}

#[tokio::test]
async fn porta_sem_servidor() {
    // Porta 1 em 127.0.0.1: conexão recusada, sem a corrida de liberar e reusar uma porta.
    let porta = 1;

    let cli = Client::new();
    let endereco = format!("http://127.0.0.1:{}/v1", porta);

    let est = estado(&cli, &endereco, Motor::Vllm, None).await;
    assert_eq!(est, EstadoLocal::Desligado);

    let res = dormir(&cli, &endereco, Motor::Vllm, None, Duration::from_secs(1)).await;

    assert!(
        matches!(res, Err(ErroCiclo::SemResposta(_))),
        "esperava SemResposta, obteve: {:?}",
        res
    );
}

#[tokio::test]
async fn motor_nenhum_dormir_erro() {
    let cli = Client::new();
    let res = dormir(
        &cli,
        "http://127.0.0.1:9999/v1",
        Motor::Nenhum,
        None,
        Duration::from_secs(1),
    )
    .await;

    assert!(
        matches!(res, Err(ErroCiclo::NaoSuporta)),
        "esperava NaoSuporta, obteve: {:?}",
        res
    );
}

#[test]
fn raiz_remove_v1_e_barra() {
    assert_eq!(raiz("http://h:8000/v1/"), "http://h:8000");
    assert_eq!(raiz("http://h:8000"), "http://h:8000");
    assert_eq!(raiz("http://h:8000/v1"), "http://h:8000");
    assert_eq!(raiz("http://h:8000/"), "http://h:8000");
}
