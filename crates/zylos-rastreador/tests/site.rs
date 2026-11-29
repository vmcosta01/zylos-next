//! Rastreamento contra um site falso nesta máquina.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Contexto, Ferramenta};
use zylos_rastreador::{Extracao, ExtratorLlm, Modo, Pedido, Rastreador, Situacao};

type Contagem = Arc<Mutex<HashMap<String, usize>>>;

fn pagina(titulo: &str, corpo: &str, links: &[&str]) -> String {
    let ls: String = links
        .iter()
        .map(|l| {
            format!(
                "<a href=\"{l}\">{}</a> ",
                l.trim_matches('/').replace('/', " ")
            )
        })
        .collect();
    format!(
        "<html><head><title>{titulo}</title></head><body><nav>{ls}</nav><article><h1>{titulo}</h1>\
         <p>{corpo} Este parágrafo tem texto suficiente para a leitura do conteúdo principal \
         funcionar bem, com várias palavras sobre o assunto da página e mais algumas.</p>\
         <span class=\"preco\">R$ {}</span></article></body></html>",
        titulo.len()
    )
}

fn site(cont: Contagem) -> Router {
    async fn servir(
        State(c): State<Contagem>,
        Path(caminho): Path<String>,
        h: HeaderMap,
    ) -> Response {
        let p = format!("/{caminho}");
        *c.lock().unwrap().entry(p.clone()).or_default() += 1;
        let html = match p.as_str() {
            "/robots.txt" => {
                return "User-agent: *\nDisallow: /privado\nSitemap: /sitemap.xml\n".into_response()
            }
            "/sitemap.xml" => {
                return "<urlset><url><loc>/escondida</loc></url></urlset>".into_response()
            }
            "/" | "/inicio" => pagina(
                "Início",
                "Bem-vindo à loja.",
                &["/docs", "/blog", "/privado", "/precos", "/foto.png"],
            ),
            "/docs" => pagina(
                "Documentação",
                "Como usar a API.",
                &["/docs/api", "/docs/guia"],
            ),
            "/docs/api" => pagina("API", "Referência da API de preços e planos.", &["/"]),
            "/docs/guia" => pagina("Guia", "Primeiros passos.", &[]),
            "/blog" => pagina("Blog", "Notícias da empresa.", &["/blog/1"]),
            "/blog/1" => pagina("Post 1", "Um post antigo.", &[]),
            "/precos" => pagina(
                "Preços",
                "O plano básico custa 10 e o plano pro custa 30.",
                &[],
            ),
            "/escondida" => pagina("Escondida", "Só no sitemap.", &[]),
            "/privado" => pagina("Privado", "Não deveria ser lido.", &[]),
            _ => return StatusCode::NOT_FOUND.into_response(),
        };
        let etag = format!("\"{}\"", html.len());
        if h.get("if-none-match").and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
            return StatusCode::NOT_MODIFIED.into_response();
        }
        (
            [
                ("content-type", "text/html; charset=utf-8"),
                ("etag", etag.as_str()),
            ],
            html,
        )
            .into_response()
    }
    Router::new()
        .route("/", get(|s, h| servir(s, Path(String::new()), h)))
        .route("/*caminho", get(servir))
        .with_state(cont)
}

async fn subir() -> (String, Contagem) {
    let c: Contagem = Arc::default();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let app = site(c.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (end, c)
}

fn op() -> OpcoesWeb {
    OpcoesWeb {
        permitir_privados: true,
        ..Default::default()
    }
}

fn pedido(end: &str) -> Pedido {
    let mut p = Pedido::novo(format!("{end}/"));
    p.por_segundo = 50.0;
    p
}

fn urls(r: &Rastreador, id: &str) -> Vec<String> {
    r.paginas(id, 1, 100).into_iter().map(|p| p.url).collect()
}

#[tokio::test]
async fn bfs_respeita_robots_filtros_e_profundidade() {
    let (end, cont) = subir().await;
    let d = tempfile::tempdir().unwrap();
    let r = Rastreador::novo(d.path(), op());
    let mut p = pedido(&end);
    p.excluir = vec![format!("{end}/blog/**")];
    let e = r.criar(p).unwrap();
    let e = r
        .rodar(&e.id, CancellationToken::new(), None)
        .await
        .unwrap();
    assert_eq!(e.situacao, Situacao::Concluido);
    let u = urls(&r, &e.id);
    assert_eq!(u[0], format!("{end}/"));
    assert!(u.contains(&format!("{end}/docs/api")), "{u:?}");
    assert!(u.contains(&format!("{end}/blog")));
    assert!(!u.iter().any(|x| x.contains("/blog/1")), "excluir: {u:?}");
    assert!(!u.iter().any(|x| x.contains("privado")), "robots: {u:?}");
    assert!(!u.iter().any(|x| x.contains("foto.png")));
    assert!(!cont.lock().unwrap().contains_key("/privado"));
    // BFS: profundidade 1 antes da 2.
    let i_docs = u.iter().position(|x| x.ends_with("/docs")).unwrap();
    let i_api = u.iter().position(|x| x.ends_with("/docs/api")).unwrap();
    assert!(i_docs < i_api);
    let pag = &r.paginas(&e.id, 1, 1)[0];
    assert_eq!(pag.documento.titulo, "Início");
    assert!(pag.documento.markdown.contains("Bem-vindo"));
}

#[tokio::test]
async fn interrompido_retoma_sem_rebuscar_e_cache_evita_baixar_de_novo() {
    let (end, cont) = subir().await;
    let d = tempfile::tempdir().unwrap();
    let r = Rastreador::novo(d.path(), op());
    let mut p = pedido(&end);
    p.paralelo = 1;
    let e = r.criar(p.clone()).unwrap();

    // Cancela depois da 3ª página, como se o processo tivesse caído.
    let (tx, mut rx) = tokio::sync::broadcast::channel::<Value>(64);
    let corte = CancellationToken::new();
    let c2 = corte.clone();
    tokio::spawn(async move {
        while let Ok(v) = rx.recv().await {
            if v["tipo"] == "pagina" && v["n"] == 3 {
                c2.cancel();
            }
        }
    });
    let parcial = r.rodar(&e.id, corte, Some(tx)).await.unwrap();
    assert_eq!(parcial.situacao, Situacao::Cancelado);
    assert_eq!(parcial.paginas, 3);
    // Volta a "rodando" como estava no disco quando caiu, e retoma.
    let mut est = r.estado(&e.id).unwrap();
    est.situacao = Situacao::Rodando;
    std::fs::write(
        d.path().join(&e.id).join("estado.json"),
        serde_json::to_vec(&est).unwrap(),
    )
    .unwrap();
    assert_eq!(r.interrompidos(), vec![e.id.clone()]);
    let fim = r
        .rodar(&e.id, CancellationToken::new(), None)
        .await
        .unwrap();
    assert_eq!(fim.situacao, Situacao::Concluido);
    let u = urls(&r, &e.id);
    let sem_repetir: std::collections::BTreeSet<_> = u.iter().collect();
    assert_eq!(sem_repetir.len(), u.len(), "{u:?}");
    for (k, n) in cont.lock().unwrap().iter() {
        if k != "/robots.txt" {
            assert_eq!(*n, 1, "{k} buscada {n} vezes");
        }
    }

    // Segundo rastreamento do mesmo site: tudo volta 304 do cache.
    let e2 = r.criar(p).unwrap();
    let e2 = r
        .rodar(&e2.id, CancellationToken::new(), None)
        .await
        .unwrap();
    assert_eq!(e2.paginas, fim.paginas);
    assert_eq!(e2.do_cache, e2.paginas);
    assert!(r.paginas(&e2.id, 1, 100).iter().all(|p| p.do_cache));
}

#[tokio::test]
async fn melhor_primeiro_ajustado_sitemap_e_seletores() {
    let (end, _) = subir().await;
    let d = tempfile::tempdir().unwrap();
    let r = Rastreador::novo(d.path(), op());
    let mut p = pedido(&end);
    p.modo = Modo::Melhor;
    p.consulta = Some("preços planos".into());
    p.paralelo = 1;
    p.max_paginas = 3;
    p.sitemap = true;
    p.extracao = Some(
        serde_json::from_value(json!({
            "tipo": "seletores", "campos": {"preco": {"seletor": ".preco"}}
        }))
        .unwrap(),
    );
    let e = r.criar(p).unwrap();
    let e = r
        .rodar(&e.id, CancellationToken::new(), None)
        .await
        .unwrap();
    assert_eq!(e.paginas, 3);
    let pags = r.paginas(&e.id, 1, 10);
    assert!(pags[1].url.ends_with("/precos"), "{:?}", urls(&r, &e.id));
    assert!(pags[1]
        .ajustado
        .as_deref()
        .unwrap()
        .contains("plano pro custa 30"));
    assert!(pags[1].extraido.as_ref().unwrap()["preco"]
        .as_str()
        .unwrap()
        .starts_with("R$"));
    // A do sitemap entrou na fila.
    let est = r.estado(&e.id).unwrap();
    assert!(est.vistos.contains(&format!("{end}/escondida")));
}

struct Teimoso(Mutex<usize>);

#[async_trait]
impl ExtratorLlm for Teimoso {
    async fn completar(&self, _: Option<&str>, _: &str, pedido: &str) -> Result<String, String> {
        let mut n = self.0.lock().unwrap();
        *n += 1;
        Ok(if *n == 1 {
            "```json\n{\"titulo\": 3}\n```".into()
        } else {
            assert!(pedido.contains("não passou na validação"));
            "{\"titulo\": \"Início\"}".into()
        })
    }
}

#[tokio::test]
async fn extracao_llm_valida_e_corrige() {
    let (end, _) = subir().await;
    let d = tempfile::tempdir().unwrap();
    let ext = Arc::new(Teimoso(Mutex::new(0)));
    let r = Rastreador::novo(d.path(), op()).com_extrator(ext.clone());
    let mut p = pedido(&end);
    p.max_paginas = 1;
    p.extracao = Some(Extracao::Llm {
        esquema: json!({"type": "object", "properties": {"titulo": {"type": "string"}}, "required": ["titulo"]}),
        instrucao: None,
        bot: None,
    });
    let e = r.criar(p.clone()).unwrap();
    r.rodar(&e.id, CancellationToken::new(), None)
        .await
        .unwrap();
    let pg = &r.paginas(&e.id, 1, 1)[0];
    assert_eq!(pg.extraido.as_ref().unwrap()["titulo"], "Início");
    assert_eq!(*ext.0.lock().unwrap(), 2);
    // Sem extrator, o pedido é recusado logo.
    assert!(Rastreador::novo(d.path(), op()).criar(p).is_err());
}

#[tokio::test]
async fn ferramenta_grava_as_paginas_no_espaco() {
    let (end, _) = subir().await;
    let d = tempfile::tempdir().unwrap();
    let ctx = Contexto {
        id_execucao: "e".into(),
        pasta_trabalho: Some(d.path().join("exec")),
        ..Default::default()
    };
    let f = zylos_rastreador::Rastrear::novo(op());
    let s = f
        .executar(
            json!({"url": format!("{end}/docs"), "max_paginas": 3, "profundidade": 1}),
            &ctx,
        )
        .await
        .unwrap();
    let dados: Value = s.dados.unwrap();
    assert_eq!(dados["paginas"], 3);
    let primeiro = dados["arquivos"][0].as_str().unwrap();
    let texto = std::fs::read_to_string(d.path().join("exec").join(primeiro)).unwrap();
    assert!(texto.starts_with("# Documentação"), "{texto}");
    assert!(d.path().join("exec/rastreio/127.0.0.1/INDICE.md").exists());
}
