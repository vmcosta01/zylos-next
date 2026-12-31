//! 93.14: site e blog no WordPress contra um servidor simulado.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use base64::Engine;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::wordpress;
use zylos_ferramentas::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Saida};

/// (método, caminho com consulta, Authorization, corpo)
type Chamada = (Method, String, String, Vec<u8>);

#[derive(Clone, Default)]
struct Site {
    chamadas: Arc<Mutex<Vec<Chamada>>>,
}

async fn responder(
    State(s): State<Site>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: Bytes,
) -> (StatusCode, Json<Value>) {
    let autorizacao = h["authorization"].to_str().unwrap().to_string();
    let caminho = uri.path().to_string();
    s.chamadas
        .lock()
        .unwrap()
        .push((metodo.clone(), uri.to_string(), autorizacao, corpo.to_vec()));
    let ok = |v: Value| (StatusCode::OK, Json(v));
    let erro = |s: u16, codigo: &str, m: &str| {
        (
            StatusCode::from_u16(s).unwrap(),
            Json(json!({ "code": codigo, "message": m, "data": { "status": s } })),
        )
    };
    match (metodo.as_str(), caminho.as_str()) {
        ("GET", "/wp-json/wp/v2/posts") => ok(json!([
            { "id": 1, "status": "draft", "title": { "rendered": "Rascunho" }, "link": "https://site/1" },
            { "id": 2, "status": "publish", "title": { "rendered": "No ar" }, "link": "https://site/2" },
        ])),
        ("GET", "/wp-json/wp/v2/posts/1") => ok(json!({
            "id": 1, "status": "draft", "link": "https://site/1",
            "title": { "raw": "Rascunho", "rendered": "Rascunho" },
            "content": { "raw": "Texto do rascunho", "rendered": "Texto do rascunho" },
            "excerpt": { "raw": "Resumo" },
        })),
        ("GET", "/wp-json/wp/v2/posts/2") => ok(json!({
            "id": 2, "status": "publish", "link": "https://site/2",
            "title": { "raw": "No ar", "rendered": "No ar &#8211;" },
            "content": { "raw": "Texto no ar", "rendered": "Texto no ar" },
            "excerpt": { "raw": "" },
        })),
        ("GET", "/wp-json/wp/v2/pages/3") => ok(json!({
            "id": 3, "status": "publish", "link": "https://site/3",
            "title": { "raw": "Página no ar", "rendered": "Página no ar" },
            "content": { "raw": "Texto da página", "rendered": "Texto da página" },
            "excerpt": { "raw": "" },
        })),
        ("POST", "/wp-json/wp/v2/posts") => ok(json!({
            "id": 9, "status": "draft", "link": "https://site/9",
        })),
        ("POST", "/wp-json/wp/v2/posts/2") => {
            let v: Value = serde_json::from_slice(&corpo).unwrap();
            ok(json!({ "id": 2, "status": v["status"], "link": "https://site/2" }))
        }
        ("POST", "/wp-json/wp/v2/posts/1") => ok(json!({
            "id": 1, "status": "pending", "link": "https://site/1",
        })),
        ("POST", "/wp-json/wp/v2/media") => ok(json!({
            "id": 42, "source_url": "https://site/media/42.jpg",
        })),
        ("GET", "/wp-json/wp/v2/posts/99") => erro(404, "rest_post_invalid_id", "não há"),
        _ => erro(404, "rest_no_route", "sem rota"),
    }
}

struct Mesa {
    pasta: tempfile::TempDir,
    url: String,
    site: Site,
    ferramentas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova() -> Self {
        Self::com_rede(OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        })
        .await
    }

    async fn com_rede(rede: OpcoesHttp) -> Self {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", porta.local_addr().unwrap());
        let site = Site::default();
        let app = Router::new().fallback(responder).with_state(site.clone());
        tokio::spawn(async move { axum::serve(porta, app).await });
        Mesa {
            pasta: tempfile::tempdir().unwrap(),
            url,
            site,
            ferramentas: wordpress::ferramentas(rede),
        }
    }

    fn ctx(&self) -> Contexto {
        Contexto {
            pasta_trabalho: Some(self.pasta.path().to_path_buf()),
            segredos: Segredos::de_pares(&[
                ("WORDPRESS_SITE", &self.url),
                ("WORDPRESS_USUARIO", "ana"),
                ("WORDPRESS_SENHA", "senha"),
            ]),
            ..Default::default()
        }
    }

    fn achar(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.ferramentas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<Saida, ErroFerramenta> {
        self.achar(nome).executar(a, &self.ctx()).await
    }

    fn enviados(&self) -> Vec<(String, String)> {
        let c = self.site.chamadas.lock().unwrap();
        c.iter()
            .filter(|c| c.0 == Method::POST)
            .map(|c| (c.1.clone(), String::from_utf8_lossy(&c.3).into_owned()))
            .collect()
    }

    fn autorizacoes(&self) -> Vec<String> {
        let c = self.site.chamadas.lock().unwrap();
        c.iter().map(|c| c.2.clone()).collect()
    }
}

fn caminhos(e: &[(String, String)]) -> Vec<&str> {
    e.iter().map(|(c, _)| c.as_str()).collect()
}

#[tokio::test]
async fn pagina_nova_nasce_como_rascunho() {
    let m = Mesa::nova().await;
    std::fs::write(m.pasta.path().join("capa.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let s = m
        .rodar(
            "wordpress.guardar",
            json!({ "tipo": "post", "titulo": "Novo", "conteudo": "Texto", "imagem": "capa.png", "descricao_da_imagem": "a capa" }),
        )
        .await
        .unwrap();
    assert!(format!("{:?}", s.partes).contains("id 9"));
    let e = m.enviados();
    assert_eq!(
        caminhos(&e),
        vec!["/wp-json/wp/v2/media", "/wp-json/wp/v2/posts"]
    );
    assert!(e[0].1.contains("filename=\"imagem.png\""), "{}", e[0].1);
    let v: Value = serde_json::from_str(&e[1].1).unwrap();
    assert_eq!(v["status"], "draft");
    assert_eq!(v["featured_media"], 42);
}

#[tokio::test]
async fn guardar_em_pagina_no_ar_recusa_sem_escrever() {
    let m = Mesa::nova().await;
    let e = m
        .rodar(
            "wordpress.guardar",
            json!({ "tipo": "pagina", "id": 3, "titulo": "Outro" }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("wordpress.publicar"), "{e}");
    assert!(m.enviados().is_empty());
}

#[tokio::test]
async fn publicar_com_titulo_trocado_recusa() {
    let m = Mesa::nova().await;
    let e = m
        .rodar(
            "wordpress.publicar",
            json!({ "tipo": "post", "id": 2, "titulo": "Título trocado" }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("No ar"), "{e}");
    assert!(m.enviados().is_empty());
}

#[tokio::test]
async fn publicar_certo_manda_publish() {
    let m = Mesa::nova().await;
    let s = m
        .rodar(
            "wordpress.publicar",
            json!({ "tipo": "post", "id": 2, "titulo": "No ar" }),
        )
        .await
        .unwrap();
    assert!(format!("{:?}", s.partes).contains("https://site/2"));
    let e = m.enviados();
    assert_eq!(caminhos(&e), vec!["/wp-json/wp/v2/posts/2"]);
    assert!(e[0].1.contains("\"status\":\"publish\""), "{}", e[0].1);
}

#[tokio::test]
async fn agendar_manda_future_com_hora_em_gmt() {
    let m = Mesa::nova().await;
    m.rodar(
        "wordpress.publicar",
        json!({ "tipo": "post", "id": 2, "titulo": "No ar", "quando": "2099-01-05T12:00:00-03:00" }),
    )
    .await
    .unwrap();
    let e = m.enviados();
    assert!(e[0].1.contains("\"status\":\"future\""), "{}", e[0].1);
    assert!(e[0].1.contains("2099-01-05T15:00:00"), "{}", e[0].1);
}

#[tokio::test]
async fn perfil_de_publicar_obriga_aprovacao() {
    let m = Mesa::nova().await;
    let f = m.achar("wordpress.publicar");
    assert!(f.perfil().aprovacao_obrigatoria);
    assert_eq!(f.perfil().efeito, Efeito::EscritaExterna);
    let sim = f
        .aprovacao_pelo_alvo(
            &json!({ "tipo": "post", "id": 2, "titulo": "No ar", "quando": "2099-01-05T12:00:00-03:00" }),
            &Cancelamento::default(),
        )
        .await
        .unwrap();
    assert!(sim.contains("No ar"), "{sim}");
    assert!(sim.contains("2099-01-05T12:00:00-03:00"), "{sim}");
}

#[tokio::test]
async fn cabecalho_authorization_e_o_basic_certo() {
    let m = Mesa::nova().await;
    m.rodar("wordpress.ler", json!({ "tipo": "post" }))
        .await
        .unwrap();
    let esperado = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode("ana:senha")
    );
    assert_eq!(m.autorizacoes(), vec![esperado]);
}

#[tokio::test]
async fn site_sem_https_nao_recebe_a_senha() {
    let m = Mesa::com_rede(OpcoesHttp::default()).await;
    let e = m
        .rodar("wordpress.ler", json!({ "tipo": "post" }))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("https"), "{e}");
    assert!(m.autorizacoes().is_empty());
}

#[tokio::test]
async fn usuario_sem_permissao_nao_vira_publicado() {
    let m = Mesa::nova().await;
    let e = m
        .rodar(
            "wordpress.publicar",
            json!({ "tipo": "post", "id": 1, "titulo": "Rascunho" }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("pending"), "{e}");
}

#[tokio::test]
async fn site_sem_api_diz_o_que_conferir() {
    let m = Mesa::nova().await;
    let e = m
        .rodar("wordpress.ler", json!({ "tipo": "pagina" }))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("links permanentes"), "{e}");
}
