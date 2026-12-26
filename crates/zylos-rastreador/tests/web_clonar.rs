//! `web.clonar` de ponta a ponta, com um site de teste local. O último teste usa o navegador de
//! verdade e é pulado (com aviso) onde não há Chrome.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::http::header::CONTENT_TYPE;
use axum::{routing::get, Router};
use serde_json::{json, Value};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{previa, Contexto, ErroFerramenta, Ferramenta};
use zylos_rastreador::Clonar;

fn png(cor: [u8; 3]) -> Vec<u8> {
    let mut s = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(120, 60, image::Rgb(cor))
        .write_to(&mut s, image::ImageFormat::Png)
        .unwrap();
    s.into_inner()
}

/// Um site com estilo em subpasta, imagem de fundo relativa, logo e uma parte que só o
/// JavaScript desenha (`/js`).
async fn site() -> String {
    site_contado().await.0
}

/// O site e quantos pedidos ele recebeu.
async fn site_contado() -> (String, Arc<AtomicUsize>) {
    const PAGINA: &str = r#"<!doctype html><html lang="pt"><head><meta charset="utf-8">
<title>Padaria de teste</title><link rel="stylesheet" href="/css/site.css"></head><body>
<header><img class="logo" src="/img/logo.png" width="120" height="60" alt="logo da padaria"></header>
<main><h1>Pão quente às 7h</h1><p>Três fornadas por dia.</p><div class="faixa"></div></main>
<script>document.querySelector('h1').style.color = 'rgb(200, 30, 30)';</script></body></html>"#;
    const PAGINA_JS: &str = r#"<!doctype html><html><head><link rel="stylesheet" href="/css/site.css">
</head><body><div id="app"></div><script>
document.getElementById('app').innerHTML = '<h1>Montado na hora</h1>' + '<p>linha</p>'.repeat(20);
</script></body></html>"#;
    // O conteúdo chega de uma busca lenta, depois da página carregada; e um estilo que só
    // existe na memória do navegador some do HTML: pede os três ajustes.
    const PAGINA_TARDIA: &str = r#"<!doctype html><html><head><link rel="stylesheet" href="/css/site.css">
</head><body><h1>Pedidos</h1><ul id="lista"></ul><script>
const folha = new CSSStyleSheet();
folha.replaceSync('body{background:rgb(30, 60, 110);color:white} li{background:rgb(250, 220, 120);height:70px;width:500px}');
document.adoptedStyleSheets = [folha];
setTimeout(async () => {
  const itens = await (await fetch('/itens')).json();
  for (const i of itens) { const li = document.createElement('li'); li.textContent = i;
    document.getElementById('lista').append(li); }
}, 1500);
</script></body></html>"#;
    // Parece pronta na carga e completa a lista aos 4 s, sem busca nenhuma que avise.
    const PAGINA_COMPLETA_DEPOIS: &str = r#"<!doctype html><html><body><h1>Pedidos</h1>
<p>Os pedidos de hoje.</p><ul id="lista"></ul><script>
setTimeout(() => { for (let i = 0; i < 6; i++) { const li = document.createElement('li');
  li.textContent = 'item ' + i; document.getElementById('lista').append(li); } }, 4000);
</script></body></html>"#;
    const CSS: &str = "body{margin:0;font-family:sans-serif;background:#fff8ee}\
        h1{font-size:40px;margin:20px}p{margin:20px;padding:10px;background:#dfd}\
        .faixa{height:300px;background:url(../img/fundo.png)}";
    let app = Router::new()
        .route(
            "/",
            get(|| async { ([(CONTENT_TYPE, "text/html")], PAGINA) }),
        )
        .route(
            "/js",
            get(|| async { ([(CONTENT_TYPE, "text/html")], PAGINA_JS) }),
        )
        .route(
            "/tardia",
            get(|| async { ([(CONTENT_TYPE, "text/html")], PAGINA_TARDIA) }),
        )
        .route(
            "/depois",
            get(|| async { ([(CONTENT_TYPE, "text/html")], PAGINA_COMPLETA_DEPOIS) }),
        )
        .route(
            "/itens",
            get(|| async {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                axum::Json(["um", "dois", "três", "quatro", "cinco", "seis"])
            }),
        )
        .route(
            "/css/site.css",
            get(|| async { ([(CONTENT_TYPE, "text/css")], CSS) }),
        )
        .route(
            "/img/logo.png",
            get(|| async { ([(CONTENT_TYPE, "image/png")], png([250, 0, 0])) }),
        )
        .route(
            "/img/fundo.png",
            get(|| async { ([(CONTENT_TYPE, "image/png")], png([0, 90, 200])) }),
        );
    let pedidos = Arc::new(AtomicUsize::new(0));
    let conta = pedidos.clone();
    let app = app.layer(axum::middleware::map_request(
        move |r: axum::extract::Request| {
            conta.fetch_add(1, Ordering::SeqCst);
            async move { r }
        },
    ));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (url, pedidos)
}

fn ferramenta(cache: &Path) -> Clonar {
    let op = OpcoesWeb {
        permitir_privados: true,
        ..OpcoesWeb::do_ambiente(&|_| None)
    };
    let ambiente = |n: &str| std::env::var(n).ok();
    Clonar::novo(
        op.clone(),
        Sessoes::do_ambiente_com(&ambiente, op),
        cache.to_path_buf(),
    )
}

fn contexto(pasta: &Path) -> Contexto {
    Contexto {
        id_execucao: "web-clonar-teste".into(),
        pasta_trabalho: Some(pasta.to_path_buf()),
        declaracao: Some("sou_dono".into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn so_clona_com_declaracao_e_em_pasta_segura() {
    let d = tempfile::tempdir().unwrap();
    let ctx = contexto(d.path());
    let cache = tempfile::tempdir().unwrap();
    let f = ferramenta(cache.path());
    assert!(f.perfil().aprovacao_obrigatoria);
    std::fs::create_dir(d.path().join("minha")).unwrap();
    std::fs::write(d.path().join("minha/nota.txt"), "x").unwrap();
    let url = site().await;
    for args in [
        json!({"url": url, "pasta": "../fora"}),
        json!({"url": url, "pasta": "/tmp/fora"}),
        json!({"url": url, "pasta": "a/.zylos"}),
        json!({"url": url, "pasta": "minha"}),
    ] {
        let r = f.executar(args.clone(), &ctx).await;
        assert!(
            matches!(r, Err(ErroFerramenta::ArgumentosInvalidos(_))),
            "{args}"
        );
    }
    // O modelo não declara pela pessoa: o argumento nem existe, e escrevê-lo não adianta.
    let esquema = &f.perfil().esquema["properties"];
    assert!(esquema["declaracao"].is_null() && esquema["manter_marcas"].is_null());
    for declaracao in [None, Some("".to_string()), Some("talvez".to_string())] {
        let ctx = Contexto {
            declaracao,
            ..ctx.clone()
        };
        let r = f
            .executar(json!({"url": url, "declaracao": "sou_dono"}), &ctx)
            .await;
        assert!(r.unwrap_err().to_string().contains("Só a pessoa declara"));
    }
    let itens: Vec<_> = std::fs::read_dir(d.path()).unwrap().collect();
    assert_eq!(itens.len(), 1, "nada foi gravado: {itens:?}");
}

#[tokio::test]
async fn sem_comparar_grava_e_abre_a_previa() {
    let d = tempfile::tempdir().unwrap();
    let ctx = contexto(d.path());
    let cache = tempfile::tempdir().unwrap();
    let url = site().await;
    let s = ferramenta(cache.path())
        .executar(json!({"url": url, "comparar": false}), &ctx)
        .await
        .unwrap();
    let dados = s.dados.unwrap();
    assert_eq!(dados["pasta"], "clone/127.0.0.1");
    assert_eq!(dados["clone"]["recursos_baixados"], 2, "{dados}");
    let p = previa::de(&ctx).expect("prévia registrada");
    assert_eq!(p.url, dados["previa"]);
    assert!(p.ultima.unwrap().ok);
    assert!(
        previa::conferir_http(&format!("{}recursos/css-1.css", p.url))
            .await
            .ok
    );
    assert!(previa::fechar(&p.chave));
}

fn igualdade(dados: &Value) -> (f64, f64) {
    let i = &dados["igualdade"];
    let n = |c: &str| {
        i[c].as_f64()
            .unwrap_or_else(|| panic!("sem comparação: {dados}"))
    };
    (n("nota_inicial"), n("nota_final"))
}

#[tokio::test(flavor = "multi_thread")]
async fn no_navegador_o_clone_fica_igual() {
    if std::env::var("ZYLOS_CHROME").is_err() && zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("PULADO: sem Chrome neste computador");
        return;
    }
    let cache = tempfile::tempdir().unwrap();
    let url = site().await;
    let f = ferramenta(cache.path());
    let clonar = |rota: &'static str| {
        let (f, url) = (&f, &url);
        async move {
            let d = tempfile::tempdir().unwrap();
            let ctx = contexto(d.path());
            let s = f
                .executar(json!({"url": format!("{url}{rota}")}), &ctx)
                .await
                .unwrap();
            println!("{:?}", s.partes);
            previa::fechar(&previa::chave(&ctx));
            (d, s.dados.unwrap())
        }
    };

    // A cor que o JavaScript pinta no título falta no clone e volta no ajuste de estilos.
    let (d, dados) = clonar("/").await;
    let (antes, depois) = igualdade(&dados);
    assert!(
        antes < 100.0 && depois > antes && depois >= 99.0,
        "{antes} → {depois}"
    );
    assert_eq!(dados["igualdade"]["marcas_ignoradas"], 1);
    let pasta = d.path().join("clone/127.0.0.1");
    let css = std::fs::read_to_string(pasta.join("recursos/ajustes.css")).unwrap();
    assert!(css.contains("color:rgb(200, 30, 30)!important"), "{css}");
    assert!(pasta.join("igualdade.json").exists());

    // Página montada por JavaScript: o clone é refeito com o que o navegador desenhou.
    let (d, dados) = clonar("/js").await;
    let (antes, depois) = igualdade(&dados);
    assert!(depois > antes && depois >= 99.0, "{antes} → {depois}");
    let html = std::fs::read_to_string(d.path().join("clone/127.0.0.1/index.html")).unwrap();
    assert!(
        html.contains("Montado na hora") && !html.contains("<script"),
        "{html}"
    );

    let (d, dados) = clonar("/tardia").await;
    let tentativas = dados["igualdade"]["tentativas"].as_array().unwrap();
    assert_eq!(tentativas.len(), 3, "{tentativas:?}");
    assert!(
        tentativas.iter().all(|t| t["valeu"] == true),
        "{tentativas:?}"
    );
    assert!(igualdade(&dados).1 >= 99.0);
    let html = std::fs::read_to_string(d.path().join("clone/127.0.0.1/index.html")).unwrap();
    assert_eq!(html.matches("<li>").count(), 6, "{html}");

    let (d, dados) = clonar("/depois").await;
    assert!(igualdade(&dados).1 >= 99.0);
    let html = std::fs::read_to_string(d.path().join("clone/127.0.0.1/index.html")).unwrap();
    assert_eq!(html.matches("<li>").count(), 6, "{html}");
}

/// F39.103: clonar de novo não pede nada ao site, dá a mesma nota e avisa de onde veio o original.
#[tokio::test(flavor = "multi_thread")]
async fn clonar_de_novo_nao_carrega_o_original() {
    if std::env::var("ZYLOS_CHROME").is_err() && zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("PULADO: sem Chrome neste computador");
        return;
    }
    let cache = tempfile::tempdir().unwrap();
    let f = ferramenta(cache.path());
    let (url, pedidos) = site_contado().await;
    let clonar = |url: String, atualizar: bool| {
        let f = &f;
        async move {
            let d = tempfile::tempdir().unwrap();
            let ctx = contexto(d.path());
            let r = f
                .executar(json!({"url": url, "atualizar": atualizar}), &ctx)
                .await;
            previa::fechar(&previa::chave(&ctx));
            let s = r.unwrap();
            (format!("{:?}", s.partes), s.dados.unwrap())
        }
    };
    let ler = || pedidos.load(Ordering::SeqCst);

    let (texto, primeira) = clonar(url.clone(), false).await;
    assert!(!texto.contains("Usei a cópia"), "{texto}");
    let carregados = ler();
    assert!(carregados > 0);

    let (texto, segunda) = clonar(url.clone(), false).await;
    assert_eq!(ler(), carregados, "o original foi carregado de novo");
    assert!(
        texto.contains("Usei a cópia do original guardada há menos de 1 h"),
        "{texto}"
    );
    assert_eq!(igualdade(&primeira), igualdade(&segunda));

    let (texto, _) = clonar(url, true).await;
    assert!(
        ler() > carregados && !texto.contains("Usei a cópia"),
        "{texto}"
    );
}
