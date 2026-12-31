//! `/api/v1/sandboxes` com Docker de verdade (F25.1f).
//!
//! Aceite do plano: criar sandbox, instalar pacote, rodar servidor e abrir a URL de
//! pré-visualização, tudo pela API, em menos de 5 s (com a imagem já baixada). Sem Docker o
//! teste é pulado, a não ser com `ZYLOS_EXIGIR_DOCKER=1` (o job "Test Docker" do CI), em que
//! falha. A imagem é `python:3.12-slim`; o pacote vem do PyPI. Atrás de um proxy que troca o
//! certificado, `ZYLOS_TESTE_CA_EXTRA=<arquivo .crt>` manda a CA para o pip do sandbox.

use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;
use zylos_sandbox::sandboxes::{ErroSandbox, Gerente, Limites, PedidoSandbox};

const IMAGEM: &str = "python:3.12-slim";

async fn docker_ok() -> bool {
    let exigir = std::env::var("ZYLOS_EXIGIR_DOCKER").as_deref() == Ok("1");
    // O Docker dos runners Windows roda contêineres Windows: a imagem Linux não sobe.
    if cfg!(windows) && !exigir {
        eprintln!("Windows sem contêineres Linux: teste pulado");
        return false;
    }
    let ok = match Gerente::novo(Limites::default()) {
        Ok(g) => g.disponivel().await,
        Err(_) => false,
    };
    if !ok && std::env::var("ZYLOS_EXIGIR_DOCKER").as_deref() == Ok("1") {
        panic!("ZYLOS_EXIGIR_DOCKER=1 e o Docker não responde");
    }
    if !ok {
        eprintln!("Docker indisponível: teste pulado");
    }
    ok
}

fn app(d: &std::path::Path) -> Router {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(d.join("espacos"));
    Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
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

async fn bytes(app: &Router, m: Method, uri: &str, corpo: Vec<u8>) -> (StatusCode, Vec<u8>) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(m)
                .uri(uri)
                .body(Body::from(corpo))
                .unwrap(),
        )
        .await
        .unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, b.to_vec())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn criar_instalar_servir_e_abrir_a_url_em_menos_de_5_s() {
    if !docker_ok().await {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let ca = std::env::var("ZYLOS_TESTE_CA_EXTRA").ok();
    // O aceite conta "com a imagem já baixada": baixa antes de começar a medir.
    let _ = std::process::Command::new("docker")
        .args(["pull", "-q", IMAGEM])
        .status();
    // Com o armazenamento de imagens do containerd (padrão no Docker novo do runner), o pull
    // não desempacota as camadas: o primeiro contêiner da imagem paga isso (no CI, 4,6 s só
    // para criar). Um contêiner descartável antes da medida deixa a imagem pronta, como na
    // máquina de quem usa.
    let _ = std::process::Command::new("docker")
        .args(["run", "--rm", IMAGEM, "true"])
        .status();

    let ini = Instant::now();
    let (s, sbx) = pedir(
        &app,
        Method::POST,
        "/api/v1/sandboxes",
        Some(json!({"imagem": IMAGEM, "portas": [8000], "ttl_s": 300})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{sbx}");
    let id = sbx["id"].as_str().unwrap().to_string();
    let url = sbx["portas"][0]["url"].as_str().unwrap().to_string();
    let t_criar = ini.elapsed();

    let mut instalar = "pip install --no-cache-dir --disable-pip-version-check -q six".to_string();
    if let Some(ca) = &ca {
        let (s, _) = bytes(
            &app,
            Method::PUT,
            &format!("/api/v1/sandboxes/{id}/arquivos?caminho=/tmp/ca.crt"),
            std::fs::read(ca).unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        instalar = format!("PIP_CERT=/tmp/ca.crt {instalar}");
    }
    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/sandboxes/{id}/exec"),
        Some(json!({"comando": format!("{instalar} && python -c 'import six; print(six.__version__)'"), "prazo_s": 60})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["codigo"], 0, "{r}");
    let t_instalar = ini.elapsed();

    let (s, _) = bytes(
        &app,
        Method::PUT,
        &format!("/api/v1/sandboxes/{id}/arquivos?caminho=site/index.html"),
        b"<h1>ola do sandbox</h1>".to_vec(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/sandboxes/{id}/exec"),
        Some(json!({"comando": "python -m http.server 8000", "pasta": "/work/site", "segundo_plano": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["segundo_plano"], true);

    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let mut pagina = String::new();
    for _ in 0..100 {
        if let Ok(r) = http.get(&url).send().await {
            if r.status().is_success() {
                pagina = r.text().await.unwrap_or_default();
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let total = ini.elapsed();
    assert!(pagina.contains("ola do sandbox"), "a URL {url} não abriu");
    eprintln!(
        "criar {:?}, +instalar {:?}, total até abrir a URL {:?}",
        t_criar, t_instalar, total
    );
    assert!(
        total < Duration::from_secs(5),
        "criar + instalar + servir + abrir levou {total:?}"
    );

    // Arquivo de volta, instantâneo e um sandbox novo a partir dele.
    let (s, b) = bytes(
        &app,
        Method::GET,
        &format!("/api/v1/sandboxes/{id}/arquivos?caminho=site/index.html"),
        vec![],
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b, b"<h1>ola do sandbox</h1>");
    let (s, inst) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/sandboxes/{id}/instantaneo"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{inst}");
    let imagem = inst["instantaneo"].as_str().unwrap().to_string();
    let (s, filho) = pedir(
        &app,
        Method::POST,
        "/api/v1/sandboxes",
        Some(json!({"instantaneo": imagem, "rede": false})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{filho}");
    let fid = filho["id"].as_str().unwrap().to_string();
    let (_, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/sandboxes/{fid}/exec"),
        Some(json!({"comando": "cat /work/site/index.html; python -c 'import six'"})),
    )
    .await;
    assert_eq!(r["codigo"], 0, "{r}");
    assert!(r["stdout"].as_str().unwrap().contains("ola do sandbox"));

    let (s, lista) = pedir(&app, Method::GET, "/api/v1/sandboxes", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(lista["sandboxes"].as_array().unwrap().len(), 2);
    for x in [&id, &fid] {
        let (s, _) = pedir(
            &app,
            Method::DELETE,
            &format!("/api/v1/sandboxes/{x}"),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (s, _) = pedir(&app, Method::GET, &format!("/api/v1/sandboxes/{x}"), None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }
    let _ = std::process::Command::new("docker")
        .args(["rmi", "-f", &imagem])
        .output();
}

#[tokio::test]
async fn pedidos_invalidos_e_isolamento_por_tenant() {
    if !docker_ok().await {
        return;
    }
    let g = Gerente::novo(Limites {
        imagens: vec!["alpine:3.19".into()],
        imagem_padrao: "alpine:3.19".into(),
        ..Default::default()
    })
    .unwrap();
    let base = PedidoSandbox {
        rede: Some(false),
        ..Default::default()
    };
    // Imagem fora da lista, instantâneo de outro tenant, portas sem rede.
    for p in [
        PedidoSandbox {
            imagem: Some("ubuntu:latest".into()),
            ..base.clone()
        },
        PedidoSandbox {
            instantaneo: Some("zylos-instantaneo/outro:x".into()),
            ..base.clone()
        },
        PedidoSandbox {
            portas: vec![80],
            ..base.clone()
        },
    ] {
        assert!(matches!(
            g.criar("acme", "acme:ana", p, None).await,
            Err(ErroSandbox::Invalido(_))
        ));
    }
    let a = g
        .criar("acme", "acme:ana", base.clone(), Some(1))
        .await
        .unwrap();
    // Cota de 1 por tenant.
    assert!(matches!(
        g.criar("acme", "acme:ana", base.clone(), Some(1)).await,
        Err(ErroSandbox::Cota(_))
    ));
    // Outro tenant não vê, não roda, não apaga.
    assert!(g.listar("globex").is_empty());
    assert!(matches!(
        g.info("globex", &a.id),
        Err(ErroSandbox::NaoEncontrado)
    ));
    assert!(matches!(
        g.apagar("globex", &a.id).await,
        Err(ErroSandbox::NaoEncontrado)
    ));
    // Sem rede de verdade.
    let r = g
        .executar(
            "acme",
            &a.id,
            zylos_sandbox::sandboxes::PedidoComando {
                comando: "wget -T 2 -q -O- http://1.1.1.1 && echo saiu || echo sem-rede".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(r.stdout.contains("sem-rede"), "{r:?}");
    // Prazo do comando.
    let r = g
        .executar(
            "acme",
            &a.id,
            zylos_sandbox::sandboxes::PedidoComando {
                comando: "sleep 5".into(),
                prazo_s: Some(1),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(r.tempo_esgotado && r.codigo.is_none());
    // Tempo de vida: renovado para 0 s vira o mínimo, e o faxineiro apaga.
    g.renovar("acme", &a.id, 0).unwrap();
    assert_eq!(g.limpar_expirados().await, 1);
    assert!(g.listar("acme").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sdk_rust_conversa_com_o_gateway() {
    if !docker_ok().await {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let c = zylos_sandbox::cliente::Cliente::novo(&end, None);
    let s = c
        .criar(json!({"imagem": IMAGEM, "rede": false}))
        .await
        .unwrap();
    c.escrever(&s.id, "app.py", b"print(6*7)").await.unwrap();
    let r = c.exec(&s.id, "python app.py").await.unwrap();
    assert_eq!((r.codigo, r.stdout.trim()), (Some(0), "42"));
    assert_eq!(c.ler(&s.id, "app.py").await.unwrap(), b"print(6*7)");
    assert_eq!(c.listar().await.unwrap().len(), 1);
    c.apagar(&s.id).await.unwrap();
    let e = c.exec(&s.id, "true").await.unwrap_err();
    assert!(matches!(
        e,
        zylos_sandbox::cliente::ErroCliente::Api { status: 404, .. }
    ));
}

/// O primeiro comando pode chegar antes de o programa do contêiner rodar: a pasta de trabalho
/// tem de existir desde a criação. O `mkdir` lento da imagem deixa essa ordem sempre igual.
#[tokio::test]
async fn comando_logo_apos_criar_encontra_a_pasta_de_trabalho() {
    if !docker_ok().await {
        return;
    }
    let imagem = format!("zylos-teste-mkdir-lento:{}", std::process::id());
    let mut construir = std::process::Command::new("docker")
        .args(["build", "-q", "--network", "none", "-t", &imagem, "-"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(
        &mut construir.stdin.take().unwrap(),
        b"FROM alpine:3.19\n\
          RUN rm /bin/mkdir && printf '#!/bin/sh\\nsleep 3\\nexec busybox mkdir \"$@\"\\n' \
          > /bin/mkdir && chmod +x /bin/mkdir\n",
    )
    .unwrap();
    assert!(construir.wait().unwrap().success());

    let g = Gerente::novo(Limites {
        imagens: vec![imagem.clone()],
        imagem_padrao: imagem.clone(),
        ..Default::default()
    })
    .unwrap();
    let pedido = PedidoSandbox {
        rede: Some(false),
        ..Default::default()
    };
    let a = g.criar("acme", "acme:ana", pedido, None).await.unwrap();
    let r = g
        .executar(
            "acme",
            &a.id,
            zylos_sandbox::sandboxes::PedidoComando {
                comando: "pwd".into(),
                ..Default::default()
            },
        )
        .await;
    g.apagar("acme", &a.id).await.unwrap();
    let _ = std::process::Command::new("docker")
        .args(["rmi", "-f", &imagem])
        .output();
    let r = r.unwrap();
    assert_eq!(r.codigo, Some(0), "{r:?}");
    assert_eq!(r.stdout.trim(), "/work");
}
