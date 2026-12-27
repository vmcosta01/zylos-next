//! `web.aprender` e `web.consultar` (F34.6) contra um site falso nesta máquina, com Chromium.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_browser::cdp::OpcoesNavegador;
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Contexto, ErroFerramenta, Ferramenta, Saida};
use zylos_pensar::conversa::Parte;
use zylos_rastreador::ferramenta_aprender::ferramentas;

#[derive(Default)]
struct Loja {
    mudou: AtomicBool,
    /// A página passa a montar tudo sozinha, sem pedir dados: não há o que aprender.
    sem_chamada: AtomicBool,
    paginas: AtomicUsize,
}

type Estado = Arc<Loja>;

#[derive(serde::Deserialize, Default)]
struct Q {
    #[serde(default)]
    q: String,
}

/// Uma página que só mostra algo depois de pedir os dados.
fn casca(pedido: &str) -> Html<String> {
    Html(format!(
        r#"<html><body><h1>Loja</h1><input id="campo"><button id="ir">Procurar</button><ul id="r"></ul><script>
const q = new URLSearchParams(location.search).get('q');
const mostrar = (l) => document.getElementById('r').innerHTML = l.map((i) => `<li>${{i.titulo || i.nome}}</li>`).join('');
{pedido}
</script></body></html>"#
    ))
}

fn itens(q: &str) -> Value {
    json!([{"titulo": format!("{q} azul grande"), "preco": q.len()}, {"titulo": format!("{q} verde pequeno"), "preco": 7}])
}

async fn busca(State(e): State<Estado>) -> Html<String> {
    e.paginas.fetch_add(1, Ordering::SeqCst);
    if e.sem_chamada.load(Ordering::SeqCst) {
        return casca("mostrar([{titulo: q + ' feito na página'}]);");
    }
    casca(if e.mudou.load(Ordering::SeqCst) {
        "fetch('/v2/itens?termo=' + encodeURIComponent(q)).then((r) => r.json()).then((d) => mostrar(d.lista));"
    } else {
        "fetch('/api/search', {method: 'POST', headers: {'content-type': 'application/json'}, body: JSON.stringify({q})}).then((r) => r.json()).then((d) => mostrar(d.itens));"
    })
}

async fn api(State(e): State<Estado>, Json(c): Json<Value>) -> Response {
    if e.mudou.load(Ordering::SeqCst) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let q = c["q"].as_str().unwrap_or_default();
    let achados = if q == "nada" { json!([]) } else { itens(q) };
    Json(json!({"itens": achados, "total": 2})).into_response()
}

async fn api_nova(Query(m): Query<std::collections::HashMap<String, String>>) -> Json<Value> {
    let q = m.get("termo").cloned().unwrap_or_default();
    Json(json!({"lista": [{"nome": format!("{q} de seda nova"), "codigo": 1}]}))
}

async fn com_sessao() -> Response {
    (
        [(header::SET_COOKIE, "visita=1; Path=/")],
        casca("fetch('/api/sessao?q=' + encodeURIComponent(q)).then((r) => r.json()).then((d) => mostrar(d.itens));"),
    )
        .into_response()
}

async fn api_sessao(h: HeaderMap, Query(q): Query<Q>) -> Response {
    let tem = h
        .get(header::COOKIE)
        .is_some_and(|c| c.to_str().is_ok_and(|c| c.contains("visita=1")));
    if tem {
        Json(json!({"itens": itens(&q.q)})).into_response()
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

async fn verbete(Path(v): Path<String>) -> Html<String> {
    Html(format!(
        "<html><body><h1>{v}</h1><p>{v} é um verbete desta enciclopédia falsa; o texto sobre {v} é \
         curto, mas tem palavras bastantes para a página não parecer vazia nem um aviso de erro \
         do servidor, e cita {v}-origem, {v}-uso e {v}-historia.</p></body></html>"
    ))
}

async fn ligar() -> (String, Estado) {
    let e = Estado::default();
    let r = Router::new()
        .route("/busca", get(busca))
        .route("/api/search", post(api))
        .route("/v2/itens", get(api_nova))
        .route(
            "/clicar",
            get(|| async {
                casca("document.getElementById('ir').onclick = () => fetch('/api/search', {method: 'POST', headers: {'content-type': 'application/json'}, body: JSON.stringify({q: document.getElementById('campo').value})}).then((r) => r.json()).then((d) => mostrar(d.itens));")
            }),
        )
        .route("/sessao", get(com_sessao))
        .route("/api/sessao", get(api_sessao))
        .route("/verbete/:v", get(verbete))
        .route(
            "/contato",
            get(|| async {
                casca("fetch('/api/mensagem', {method: 'POST', headers: {'content-type': 'application/json'}, body: JSON.stringify({nome: q})});")
            }),
        )
        .route(
            "/assinar",
            get(|| async {
                Html(r#"<html><body><form method="post" action="/assinar"><input id="campo" name="nome"><button>Mandar</button></form></body></html>"#)
            })
            .post(|| async { axum::response::Redirect::to("/fixa") }),
        )
        .route("/api/mensagem", post(|| async { "ok" }))
        .route("/fixa", get(|| async { Html("<p>sempre a mesma coisa</p>") }))
        .route(
            "/robots.txt",
            get(|| async { "User-agent: *\nDisallow: /verbete/segredo\n" }),
        )
        .with_state(e.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, r).await.unwrap() });
    (base, e)
}

struct Bancada {
    base: String,
    loja: Estado,
    aprender: Arc<dyn Ferramenta>,
    consultar: Arc<dyn Ferramenta>,
    ctx: Contexto,
    _pasta: tempfile::TempDir,
}

/// `None` onde não há navegador instalado.
async fn bancada() -> Option<Bancada> {
    let executavel = std::env::var_os("ZYLOS_CHROME").map(Into::into);
    if executavel.is_none() && zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("sem Chromium: teste pulado");
        return None;
    }
    let (base, loja) = ligar().await;
    let op = OpcoesWeb {
        permitir_privados: true,
        ..Default::default()
    };
    let nav = OpcoesNavegador {
        executavel,
        sem_janela: true,
        ..Default::default()
    };
    let pasta = tempfile::tempdir().unwrap();
    let mut fs = ferramentas(
        op.clone(),
        Sessoes::nova(nav, op),
        pasta.path().to_path_buf(),
    );
    let consultar = fs.pop().unwrap();
    let aprender = fs.pop().unwrap();
    Some(Bancada {
        base,
        loja,
        aprender,
        consultar,
        ctx: Contexto {
            tenant: Some("t".into()),
            dono: Some("ana".into()),
            ..Default::default()
        },
        _pasta: pasta,
    })
}

impl Bancada {
    async fn aprender(&self, caminho: &str, a: &str, b: &str) -> Result<Saida, ErroFerramenta> {
        self.aprender
            .executar(
                json!({"nome": "site", "descricao": "o que a loja vende",
                    "url": format!("{}{caminho}", self.base), "exemplos": [{"q": a}, {"q": b}]}),
                &self.ctx,
            )
            .await
    }

    async fn consultar(&self, q: &str) -> Saida {
        self.consultar
            .executar(json!({"nome": "site", "argumentos": {"q": q}}), &self.ctx)
            .await
            .unwrap()
    }
}

fn texto(s: &Saida) -> &str {
    match s.partes.first() {
        Some(Parte::Texto { texto }) => texto,
        _ => "",
    }
}

#[tokio::test]
async fn aprende_consulta_sem_navegador_e_conserta_quando_o_site_muda() {
    let Some(b) = bancada().await else { return };
    let s = b
        .aprender("/busca?q={{q}}", "caneta", "caderno")
        .await
        .unwrap();
    let d = s.dados.unwrap();
    assert_eq!((&d["nivel"], &d["versao"]), (&json!("http"), &json!(1)));

    let abertas = b.loja.paginas.load(Ordering::SeqCst);
    let s = b.consultar("lápis & cia").await;
    assert!(
        texto(&s).contains("lápis & cia azul grande"),
        "{}",
        texto(&s)
    );
    assert_eq!(s.dados.unwrap()["nivel"], "http");
    // Busca sem resultado é resposta, não defeito.
    assert_eq!(b.consultar("nada").await.dados.unwrap()["nivel"], "http");
    assert_eq!(
        b.loja.paginas.load(Ordering::SeqCst),
        abertas,
        "abriu a página"
    );

    b.loja.mudou.store(true, Ordering::SeqCst);
    let s = b.consultar("régua").await;
    assert!(texto(&s).contains("régua de seda nova"), "{}", texto(&s));
    let d = s.dados.unwrap();
    assert_eq!(
        (&d["nivel"], &d["consertada"]),
        (&json!("navegador"), &json!(true))
    );
    let s = b.consultar("cola").await;
    assert!(texto(&s).contains("cola de seda nova"), "{}", texto(&s));
    assert_eq!(s.dados.unwrap()["nivel"], "http");

    // O que a Ana ensinou não aparece para o Beto.
    let beto = Contexto {
        dono: Some("beto".into()),
        ..b.ctx.clone()
    };
    let lista = b.consultar.executar(json!({}), &beto).await.unwrap();
    assert!(texto(&lista).starts_with("Nenhum"));
    let pedido = json!({"nome": "site", "argumentos": {"q": "x"}});
    assert!(b.consultar.executar(pedido, &beto).await.is_err());
    let lista = b.consultar.executar(json!({}), &b.ctx).await.unwrap();
    assert_eq!(texto(&lista), "- site: o que a loja vende (parâmetros: q)");
}

#[tokio::test]
async fn conserto_que_falha_espera_para_tentar_de_novo() {
    let Some(b) = bancada().await else { return };
    b.aprender("/busca?q={{q}}", "caneta", "caderno")
        .await
        .unwrap();
    b.loja.mudou.store(true, Ordering::SeqCst);
    b.loja.sem_chamada.store(true, Ordering::SeqCst);
    let mut abertas = Vec::new();
    for q in ["cola", "fita"] {
        let antes = b.loja.paginas.load(Ordering::SeqCst);
        let s = b.consultar(q).await;
        let esperado = format!("{q} feito na página");
        assert!(texto(&s).contains(&esperado), "{}", texto(&s));
        assert_eq!(s.dados.unwrap()["consertada"], false);
        abertas.push(b.loja.paginas.load(Ordering::SeqCst) - antes);
    }
    // A consulta abre duas: o pedido de dentro da página e a leitura no navegador. Só a
    // primeira tenta consertar, o que abre outras.
    assert!(abertas[0] > 2 && abertas[1] == 2, "{abertas:?}");
}

#[tokio::test]
async fn site_que_exige_a_visita_responde_de_dentro_da_pagina() {
    let Some(b) = bancada().await else { return };
    let s = b
        .aprender("/sessao?q={{q}}", "caneta", "caderno")
        .await
        .unwrap();
    assert_eq!(s.dados.unwrap()["nivel"], "fetch_na_pagina");
    let s = b.consultar("lousa").await;
    assert!(texto(&s).contains("lousa azul grande"), "{}", texto(&s));
    let d = s.dados.unwrap();
    assert_eq!(d["nivel"], "fetch_na_pagina");
    // Já sabe que sem navegador não dá: nem tenta.
    assert_eq!(d["tentativas"], json!([]));
}

#[tokio::test]
async fn pagina_pronta_e_lida_sem_navegador_e_respeita_o_robots() {
    let Some(b) = bancada().await else { return };
    let s = b
        .aprender("/verbete/{{q}}", "gato", "jaguatirica")
        .await
        .unwrap();
    assert_eq!(s.dados.unwrap()["nivel"], "http");
    let s = b.consultar("onça").await;
    assert!(texto(&s).contains("onça-historia"), "{}", texto(&s));
    let pedido = json!({"nome": "site", "argumentos": {"q": "segredo"}});
    let e = b.consultar.executar(pedido, &b.ctx).await.unwrap_err();
    assert!(e.to_string().contains("robots.txt"), "{e}");
}

#[tokio::test]
async fn digitar_e_clicar_tambem_ensinam() {
    let Some(b) = bancada().await else { return };
    let pedido = |acoes: Value| {
        json!({"nome": "site", "descricao": "d", "url": format!("{}/clicar", b.base),
            "acoes": acoes, "exemplos": [{"q": "caneta"}, {"q": "caderno"}]})
    };
    let acoes = json!([{"tipo": "digitar", "seletor": "#campo", "texto": "{{q}}"},
        {"tipo": "clicar", "texto_visivel": "Procurar"}]);
    let s = b.aprender.executar(pedido(acoes), &b.ctx).await.unwrap();
    assert_eq!(s.dados.unwrap()["nivel"], "http");
    let s = b.consultar("lousa").await;
    assert!(texto(&s).contains("lousa azul grande"), "{}", texto(&s));

    let js = json!([{"tipo": "js", "codigo": "'{{q}}'"}]);
    let e = b.aprender.executar(pedido(js), &b.ctx).await.unwrap_err();
    assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e}");
}

#[tokio::test]
async fn recusa_site_que_grava_e_exemplos_que_nao_mudam_nada() {
    let Some(b) = bancada().await else { return };
    let e = b
        .aprender("/contato?q={{q}}", "ana maria", "joao pedro")
        .await
        .unwrap_err();
    assert!(matches!(e, ErroFerramenta::Negada(_)), "{e}");
    let e = b
        .aprender("/fixa?q={{q}}", "caneta", "caderno")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("mesma resposta"), "{e}");
    let e = b
        .aprender("/fixa?remover={{q}}", "1", "2")
        .await
        .unwrap_err();
    assert!(matches!(e, ErroFerramenta::Negada(_)), "{e}");
    // Formulário comum: a página troca com POST, sem fetch, e ainda manda para outra.
    let e = b
        .aprender
        .executar(
            json!({"nome": "site", "descricao": "d", "url": format!("{}/assinar", b.base),
                "acoes": [{"tipo": "digitar", "seletor": "#campo", "texto": "{{q}}"},
                    {"tipo": "clicar", "texto_visivel": "Mandar"}],
                "exemplos": [{"q": "ana maria"}, {"q": "joao pedro"}]}),
            &b.ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("formulário enviado"), "{e}");
    let lista = b.consultar.executar(json!({}), &b.ctx).await.unwrap();
    assert!(texto(&lista).starts_with("Nenhum"));
}
