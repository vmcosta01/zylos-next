//! Login (cookies e perfil), ações no navegador, filtro de relevância e orçamento (F25.1a),
//! contra um site falso nesta máquina.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Router;
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::roteiro::{AcaoPagina, CookieSimples, Roteiro};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_rastreador::{
    Credenciais, Embutidor, FiltroRelevancia, Orcamento, Pedido, Rastreador, Renderizador, Sessao,
    SessaoPronta, Situacao,
};

fn pagina(titulo: &str, corpo: &str, links: &[&str]) -> String {
    let ls: String = links
        .iter()
        .map(|l| format!("<a href=\"{l}\">{}</a> ", l.trim_matches('/')))
        .collect();
    format!(
        "<html><head><title>{titulo}</title></head><body><nav>{ls}</nav><article><h1>{titulo}</h1>\
         <p>{corpo} Mais um pouco de texto para o conteúdo principal ficar com corpo suficiente \
         e a leitura funcionar como numa página de verdade.</p></article></body></html>"
    )
}

async fn servir(uri: Uri, h: HeaderMap) -> Response {
    let logado = h
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| c.contains("sessao=biscoito-secreto-7q"));
    let html = match uri.path() {
        "/" if logado => pagina("Minha conta", "Olá, Victor.", &["/conta/pedidos"]),
        "/" => pagina(
            "Entrar",
            "Faça login para ver a conta.",
            &["/conta/pedidos"],
        ),
        "/conta/pedidos" if logado => pagina("Pedidos", "Pedido 42: caneca.", &[]),
        "/conta/pedidos" => return StatusCode::UNAUTHORIZED.into_response(),
        "/r/" => pagina(
            "Rust: ownership",
            "Ownership e borrow em Rust.",
            &["/r/a", "/r/b", "/r/lixo-qualquer"],
        ),
        "/r/a" => pagina(
            "Borrow checker",
            "O borrow checker do Rust e lifetimes.",
            &["/r/a2"],
        ),
        "/r/a2" => pagina("Lifetimes", "Lifetimes em Rust explicados.", &[]),
        "/r/b" => pagina(
            "Receitas",
            "Bolo de cenoura com cobertura.",
            &["/r/b2", "/r/b3"],
        ),
        "/r/b2" => pagina("Bolo 2", "Outro bolo.", &[]),
        "/r/b3" => pagina("Bolo 3", "Mais um bolo.", &[]),
        "/r/lixo-qualquer" => pagina("Rust", "Rust de novo sobre ownership.", &[]),
        "/app" => r#"<html><head><title>Loja</title></head><body><div id="root"></div>
            <p>Carregando os preços</p><script src="/a.js"></script></body></html>"#
            .to_string(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([("content-type", "text/html; charset=utf-8")], html).into_response()
}

async fn subir() -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move {
        axum::serve(l, Router::new().fallback(servir))
            .await
            .unwrap()
    });
    end
}

fn op() -> OpcoesWeb {
    OpcoesWeb {
        permitir_privados: true,
        ..Default::default()
    }
}

fn pedido(url: String) -> Pedido {
    let mut p = Pedido::novo(url);
    p.por_segundo = 50.0;
    p.respeitar_robots = false;
    p.paralelo = 1;
    p
}

async fn rodar(r: &Rastreador, p: Pedido) -> zylos_rastreador::Estado {
    let e = r.criar(p).unwrap();
    r.rodar(&e.id, CancellationToken::new(), None)
        .await
        .unwrap()
}

#[tokio::test]
async fn cookies_da_sessao_abrem_a_area_logada_e_nao_vao_ao_cache() {
    let end = subir().await;
    let d = tempfile::tempdir().unwrap();
    let r = Rastreador::novo(d.path(), op());

    let e = rodar(&r, pedido(format!("{end}/"))).await;
    assert_eq!(e.paginas, 1, "sem login, a área da conta dá 401");
    assert_eq!(e.erros.len(), 1);

    let mut p = pedido(format!("{end}/"));
    p.sessao = Some(Sessao {
        cookies: vec![CookieSimples {
            nome: "sessao".into(),
            valor: "biscoito-secreto-7q".into(),
            dominio: None,
            caminho: "/".into(),
        }],
        ..Default::default()
    });
    let e = rodar(&r, p).await;
    assert_eq!(e.paginas, 2, "{:?}", e.erros);
    let pgs = r.paginas(&e.id, 1, 10);
    assert_eq!(pgs[0].documento.titulo, "Minha conta");
    assert!(pgs[1].documento.markdown.contains("Pedido 42"));
    assert!(
        !d.path().join("cache").exists(),
        "página logada não vai ao cache"
    );

    // Perfil e cofre precisam de quem resolva.
    let mut p = pedido(format!("{end}/"));
    p.sessao = Some(Sessao {
        cofre: Some("COOKIES_LOJA".into()),
        ..Default::default()
    });
    assert!(r.criar(p).unwrap_err().contains("cofre"));
}

/// Navegador falso: guarda o roteiro e devolve o HTML do site com uma marca.
#[derive(Default)]
struct NavegadorFalso(Mutex<Vec<(String, Roteiro)>>);

#[async_trait]
impl Renderizador for NavegadorFalso {
    async fn renderizar(&self, url: &str) -> Result<String, String> {
        self.renderizar_roteiro(url, &Roteiro::default()).await
    }
    async fn renderizar_roteiro(&self, url: &str, r: &Roteiro) -> Result<String, String> {
        self.0.lock().unwrap().push((url.to_string(), r.clone()));
        let logado =
            r.perfil.is_some() || r.cookies.iter().any(|c| c.valor == "biscoito-secreto-7q");
        Ok(if logado {
            pagina(
                "Minha conta (navegador)",
                "Itens carregados depois de rolar.",
                &[],
            )
        } else {
            pagina("Entrar", "Faça login.", &[])
        })
    }
}

struct CofreFalso;

#[async_trait]
impl Credenciais for CofreFalso {
    async fn resolver(&self, _id: &str, s: &Sessao) -> Result<SessaoPronta, String> {
        match s.perfil.as_deref() {
            Some("loja") => Ok(SessaoPronta {
                perfil: Some(PathBuf::from("/perfis/loja")),
                cookies: vec![CookieSimples {
                    nome: "sessao".into(),
                    valor: "biscoito-secreto-7q".into(),
                    dominio: None,
                    caminho: "/".into(),
                }],
            }),
            Some(outro) => Err(format!("perfil {outro} não existe")),
            None => Ok(SessaoPronta::default()),
        }
    }
}

#[tokio::test]
async fn perfil_e_acoes_vao_ao_navegador() {
    let end = subir().await;
    let d = tempfile::tempdir().unwrap();
    let nav = Arc::new(NavegadorFalso::default());
    let r = Rastreador::novo(d.path(), op())
        .com_renderizador(nav.clone())
        .com_credenciais(Arc::new(CofreFalso));
    let mut p = pedido(format!("{end}/"));
    p.max_paginas = 1;
    p.sessao = Some(Sessao {
        perfil: Some("loja".into()),
        ..Default::default()
    });
    p.acoes = serde_json::from_str(
        r#"[{"tipo":"rolar","vezes":3},{"tipo":"clicar","seletor":"button.mais","vezes":2,"opcional":true}]"#,
    )
    .unwrap();
    let e = rodar(&r, p.clone()).await;
    assert_eq!(e.situacao, Situacao::Concluido);
    let pg = &r.paginas(&e.id, 1, 1)[0];
    assert!(pg.renderizada);
    assert_eq!(pg.documento.titulo, "Minha conta (navegador)");
    let vistos = nav.0.lock().unwrap().clone();
    assert_eq!(vistos.len(), 1);
    let rot = &vistos[0].1;
    assert_eq!(
        rot.perfil.as_deref(),
        Some(std::path::Path::new("/perfis/loja"))
    );
    assert_eq!(rot.cookies.len(), 1);
    assert!(matches!(rot.acoes[0], AcaoPagina::Rolar { vezes: 3, .. }));
    // O cookie do perfil nunca vai para o disco.
    let estado = std::fs::read_to_string(r.pasta(&e.id).join("estado.json")).unwrap();
    assert!(!estado.contains("biscoito-secreto-7q"));

    // Perfil que não existe: o rastreamento falha com o motivo.
    p.sessao = Some(Sessao {
        perfil: Some("outra".into()),
        ..Default::default()
    });
    let e = rodar(&r, p).await;
    assert_eq!(e.situacao, Situacao::Falhou);
    assert!(e.motivo.unwrap().contains("outra não existe"));

    // Sem navegador, ações são recusadas na criação.
    let mut p = pedido(format!("{end}/"));
    p.acoes = vec![AcaoPagina::Rolar {
        vezes: 1,
        espera_ms: 10,
    }];
    assert!(Rastreador::novo(d.path(), op()).criar(p).is_err());
}

/// 353: a página que pede navegador e ficou sem ele diz que a prova é fraca.
#[tokio::test]
async fn pagina_sem_o_navegador_e_prova_fraca() {
    let end = subir().await;
    let d = tempfile::tempdir().unwrap();
    for (navegador, fraca) in [(false, true), (true, false)] {
        let mut r = Rastreador::novo(d.path(), op());
        if navegador {
            r = r.com_renderizador(Arc::new(NavegadorFalso::default()));
        }
        let mut p = pedido(format!("{end}/app"));
        p.max_paginas = 1;
        let e = rodar(&r, p).await;
        let pg = &r.paginas(&e.id, 1, 1)[0];
        assert_eq!(pg.renderizada, navegador);
        assert_eq!(pg.procedencia.prova_fraca(), fraca, "{pg:?}");
    }
}

/// "Embeddings" falsos: 1 para texto que fala de Rust, 0 para o resto.
struct SemanticaFalsa;

#[async_trait]
impl Embutidor for SemanticaFalsa {
    async fn similaridade(&self, _consulta: &str, texto: &str) -> Result<f64, String> {
        Ok(if texto.contains("Rust") { 1.0 } else { 0.0 })
    }
}

#[tokio::test]
async fn filtro_de_relevancia_poda_e_orcamento_para() {
    let end = subir().await;
    let d = tempfile::tempdir().unwrap();
    let r = Rastreador::novo(d.path(), op()).com_embutidor(Arc::new(SemanticaFalsa));
    let mut p = pedido(format!("{end}/r/"));
    p.profundidade = 3;
    p.consulta = Some("rust borrow lifetimes ownership".into());
    p.filtro = Some(FiltroRelevancia {
        consulta: None,
        minimo: 0.4,
        peso_embedding: 0.5,
    });
    let e = rodar(&r, p.clone()).await;
    let pgs = r.paginas(&e.id, 1, 20);
    let nota = |caminho: &str| {
        pgs.iter()
            .find(|x| x.url.ends_with(caminho))
            .map(|x| (x.relevancia.unwrap(), x.relevante.unwrap()))
    };
    let (n_b, rel_b) = nota("/r/b").unwrap();
    assert!(!rel_b && n_b < 0.1, "receita é irrelevante ({n_b})");
    let (n_a, rel_a) = nota("/r/a").unwrap();
    assert!(rel_a && n_a > 0.6, "{n_a}");
    assert!(
        nota("/r/a2").is_some(),
        "link de página relevante é seguido"
    );
    assert!(
        nota("/r/b2").is_none(),
        "link de página irrelevante não é seguido"
    );
    assert_eq!(e.irrelevantes, 1);

    // Nota mínima de link: "lixo-qualquer" não tem palavra da consulta no link.
    let mut p2 = p.clone();
    p2.nota_minima_link = Some(0.2);
    let e2 = rodar(&r, p2).await;
    assert!(!r
        .paginas(&e2.id, 1, 20)
        .iter()
        .any(|x| x.url.ends_with("/r/lixo-qualquer")));

    // Orçamento: para na primeira página irrelevante.
    let mut p3 = p.clone();
    p3.orcamento = Some(Orcamento {
        irrelevantes_seguidas: Some(1),
        ..Default::default()
    });
    let e3 = rodar(&r, p3).await;
    assert!(
        e3.motivo.as_deref().unwrap().contains("irrelevantes"),
        "{:?}",
        e3.motivo
    );
    assert!(e3.paginas < e.paginas);

    // Orçamento de bytes: uma página já passa de 10 bytes.
    let mut p4 = p.clone();
    p4.orcamento = Some(Orcamento {
        bytes: Some(10),
        ..Default::default()
    });
    let e4 = rodar(&r, p4).await;
    assert_eq!(e4.paginas, 1);
    assert!(e4.motivo.unwrap().contains("bytes"));

    // Filtro sem consulta é recusado.
    let mut p5 = pedido(format!("{end}/r/"));
    p5.filtro = p.filtro.clone();
    assert!(r.criar(p5).is_err());
}
