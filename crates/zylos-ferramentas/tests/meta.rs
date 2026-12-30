//! 93.19: Instagram e Página do Facebook contra uma Graph API simulada.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::meta::{self, graph::Meta};
use zylos_ferramentas::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Saida};

/// (método, caminho com consulta, Authorization, corpo)
type Chamada = (Method, String, String, Vec<u8>);

#[derive(Clone, Default)]
struct Graph {
    chamadas: Arc<Mutex<Vec<Chamada>>>,
    pessoal: bool,
    fora_do_ar_ao_publicar: bool,
}

async fn responder(
    State(g): State<Graph>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: Bytes,
) -> (StatusCode, Json<Value>) {
    let autorizacao = h["authorization"].to_str().unwrap().to_string();
    let caminho = uri.path().to_string();
    let quantas = {
        let mut c = g.chamadas.lock().unwrap();
        c.push((metodo.clone(), uri.to_string(), autorizacao, corpo.to_vec()));
        c.iter().filter(|c| c.0 == metodo).count()
    };
    let ok = |v: Value| (StatusCode::OK, Json(v));
    let erro = |s: u16, codigo: i64, m: &str| {
        (
            StatusCode::from_u16(s).unwrap(),
            Json(json!({ "error": { "message": m, "code": codigo } })),
        )
    };
    match (metodo.as_str(), caminho.as_str()) {
        ("GET", "/ig/me") if g.pessoal => {
            ok(json!({ "username": "ana", "account_type": "PERSONAL" }))
        }
        ("GET", "/ig/me") => ok(json!({ "username": "escritorio", "account_type": "Business" })),
        ("GET", "/fb/me") if g.pessoal => {
            erro(400, 100, "Tried accessing nonexisting field (category)")
        }
        ("GET", "/fb/me") => ok(json!({ "id": "1", "name": "Escritório", "category": "Lawyer" })),
        ("GET", "/ig/m1/comments") => ok(json!({
            "data": [{ "id": "c1", "text": "Atende sábado?", "username": "joana" }],
            "paging": { "cursors": { "after": "CUR" }, "next": "https://x/?access_token=ig-segredo" }
        })),
        ("GET", "/fb/t_1") => ok(json!({ "messages": { "data": [
            { "id": "m2", "message": "E amanhã?", "from": { "id": "77", "name": "Joana" } },
            { "id": "m1", "message": "Bom dia", "from": { "id": "77", "name": "Joana" } },
        ] } })),
        ("GET", "/fb/venceu/comments") => erro(400, 190, "Session has expired"),
        ("GET", "/fb/f1" | "/fb/f3") => {
            ok(json!({ "images": [{ "source": format!("https://cdn{caminho}.jpg") }] }))
        }
        ("GET", "/ig/pub") => ok(json!({ "permalink": "https://instagram.com/p/x" })),
        ("GET", c) if c.starts_with("/ig/r") => {
            // A primeira consulta ainda não está pronta.
            let pronto = g
                .chamadas
                .lock()
                .unwrap()
                .iter()
                .filter(|x| x.1.starts_with(c))
                .count()
                > 1;
            ok(json!({ "status_code": if pronto { "FINISHED" } else { "IN_PROGRESS" } }))
        }
        ("POST", "/ig/me/media") => ok(json!({ "id": format!("r{quantas}") })),
        ("POST", "/ig/me/media_publish") if g.fora_do_ar_ao_publicar => erro(503, 2, "fora do ar"),
        ("POST", "/ig/me/media_publish") => ok(json!({ "id": "pub" })),
        ("POST", "/fb/me/photos") => ok(json!({ "id": format!("f{quantas}") })),
        ("POST", "/fb/me/feed") => ok(json!({ "id": "1_9" })),
        ("GET", "/fb/1_9") => ok(json!({ "permalink_url": "/1/posts/9" })),
        ("POST", "/ig/c1/replies") => ok(json!({ "id": "c9" })),
        ("POST", "/fb/me/messages") => ok(json!({ "message_id": "m9" })),
        _ => erro(404, 100, &format!("rota inesperada: {metodo} {caminho}")),
    }
}

struct Mesa {
    pasta: tempfile::TempDir,
    graph: Graph,
    ferramentas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova(graph: Graph) -> Self {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", porta.local_addr().unwrap());
        let app = Router::new().fallback(responder).with_state(graph.clone());
        tokio::spawn(async move { axum::serve(porta, app).await });
        let ferramentas = meta::ferramentas(Meta {
            instagram: format!("{url}/ig"),
            facebook: format!("{url}/fb"),
            rede: OpcoesHttp {
                permitir_privados: true,
                ..Default::default()
            },
        });
        Mesa {
            pasta: tempfile::tempdir().unwrap(),
            graph,
            ferramentas,
        }
    }

    fn ctx(&self) -> Contexto {
        Contexto {
            pasta_trabalho: Some(self.pasta.path().to_path_buf()),
            segredos: Segredos::de_pares(&[
                ("INSTAGRAM_TOKEN", "ig-segredo"),
                ("FACEBOOK_PAGINA_TOKEN", "fb-segredo"),
            ]),
            ..Default::default()
        }
    }

    fn achar(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        let mut f = self.ferramentas.iter();
        f.find(|f| f.perfil().nome == nome).unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<Saida, ErroFerramenta> {
        self.achar(nome).executar(a, &self.ctx()).await
    }

    async fn pedido_de_sim(&self, nome: &str, a: &Value) -> String {
        let f = self.achar(nome);
        // Só ação sem volta não aceita o sim que vale para a conversa toda.
        assert!(f.perfil().aprovacao_obrigatoria && f.perfil().efeito == Efeito::Irreversivel);
        let c = Cancelamento::default();
        f.aprovacao_pelo_alvo(a, &c).await.unwrap()
    }

    /// (caminho, corpo) de cada POST, em ordem.
    fn enviados(&self) -> Vec<(String, String)> {
        let c = self.graph.chamadas.lock().unwrap();
        c.iter()
            .filter(|c| c.0 == Method::POST)
            .map(|c| (c.1.clone(), String::from_utf8_lossy(&c.3).into_owned()))
            .collect()
    }

    fn png(&self, nome: &str) {
        let mut b = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(8, 8)
            .write_to(&mut b, image::ImageFormat::Png)
            .unwrap();
        std::fs::write(self.pasta.path().join(nome), b.into_inner()).unwrap();
    }
}

fn caminhos(e: &[(String, String)]) -> Vec<&str> {
    e.iter().map(|(c, _)| c.as_str()).collect()
}

#[tokio::test(start_paused = true)]
async fn instagram_com_imagens_do_computador() {
    let m = Mesa::nova(Graph::default()).await;
    m.png("a.png");
    m.png("b.png");
    let a = json!({ "rede": "instagram", "texto": "Plantão & dúvidas", "imagens": [
        { "arquivo": "a.png", "descricao": "fachada" }, { "arquivo": "b.png" }
    ] });
    let sim = m.pedido_de_sim("meta.publicar", &a).await;
    for t in [
        "Instagram",
        "Plantão & dúvidas",
        "a.png",
        "b.png",
        "fachada",
        "Página do Facebook",
    ] {
        assert!(sim.contains(t), "{t}: {sim}");
    }
    assert!(m.enviados().is_empty());

    let s = m.rodar("meta.publicar", a).await.unwrap();
    assert_eq!(s.dados.unwrap()["url"], "https://instagram.com/p/x");
    let e = m.enviados();
    assert_eq!(
        caminhos(&e),
        [
            "/fb/me/photos",
            "/ig/me/media",
            "/fb/me/photos",
            "/ig/me/media",
            "/ig/me/media",
            "/ig/me/media_publish"
        ]
    );
    // A foto não aparece na Página, e o PNG vira JPEG.
    assert!(e[0].1.contains("name=\"published\"\r\n\r\nfalse"));
    assert!(e[0].1.contains("Content-Type: image/jpeg"));
    assert!(e[1].1.contains("alt_text=fachada") && e[1].1.contains("is_carousel_item=true"));
    assert!(e[4].1.contains("children=r2%2Cr4"), "{}", e[4].1);
    assert!(e[4].1.contains("caption=Plant%C3%A3o+%26+d%C3%BAvidas"));
    assert_eq!(e[5].1, "creation_id=r5");
}

#[tokio::test]
async fn pagina_com_imagem_e_so_com_link() {
    let m = Mesa::nova(Graph::default()).await;
    m.png("a.png");
    let a = json!({ "rede": "facebook", "texto": "Oi", "imagens": [{ "arquivo": "a.png" }] });
    let s = m.rodar("meta.publicar", a).await.unwrap();
    assert_eq!(
        s.dados.unwrap()["url"],
        "https://www.facebook.com/1/posts/9"
    );
    let a = json!({ "rede": "facebook", "texto": "Leia", "link": "https://exemplo.com" });
    assert!(m
        .pedido_de_sim("meta.publicar", &a)
        .await
        .contains("https://exemplo.com"));
    m.rodar("meta.publicar", a).await.unwrap();
    let e = m.enviados();
    assert_eq!(
        caminhos(&e),
        ["/fb/me/photos", "/fb/me/feed", "/fb/me/feed"]
    );
    assert!(e[0].1.contains("Content-Type: image/png"));
    assert!(e[1]
        .1
        .contains("attached_media%5B0%5D=%7B%22media_fbid%22%3A%22f1%22%7D"));
    assert_eq!(e[2].1, "message=Leia&link=https%3A%2F%2Fexemplo.com");
}

#[tokio::test]
async fn conta_pessoal_recebe_o_motivo() {
    let m = Mesa::nova(Graph {
        pessoal: true,
        ..Default::default()
    })
    .await;
    for (rede, motivo) in [
        ("instagram", "conta profissional"),
        ("facebook", "perfil pessoal"),
    ] {
        let a = json!({ "rede": rede, "texto": "Oi", "imagens": [{ "url": "https://x/a.jpg" }] });
        let e = m.rodar("meta.publicar", a).await.unwrap_err().to_string();
        assert!(e.contains(motivo), "{e}");
        let a = json!({ "rede": rede, "o_que": "conta" });
        assert!(m.rodar("meta.ler", a).await.is_err());
    }
    assert!(m.enviados().is_empty());
}

#[tokio::test]
async fn responde_so_o_que_leu() {
    let m = Mesa::nova(Graph::default()).await;
    let a =
        json!({ "rede": "instagram", "tipo": "comentario", "id": "c1", "texto": "Sim, até 12h" });
    assert!(m.rodar("meta.responder", a.clone()).await.is_err());

    let lido = json!({ "rede": "instagram", "o_que": "comentarios", "id": "m1" });
    let s = m.rodar("meta.ler", lido).await.unwrap();
    assert!(!format!("{s:?}").contains("access_token"));
    assert_eq!(s.dados.unwrap()["depois"], "CUR");
    let sim = m.pedido_de_sim("meta.responder", &a).await;
    for t in ["Instagram", "joana", "Atende sábado?", "Sim, até 12h"] {
        assert!(sim.contains(t), "{t}: {sim}");
    }
    let outro = Contexto {
        tenant: Some("outro".into()),
        ..m.ctx()
    };
    let f = m.achar("meta.responder");
    assert!(f.executar(a.clone(), &outro).await.is_err());
    f.executar(a, &m.ctx()).await.unwrap();

    let lido = json!({ "rede": "facebook", "o_que": "mensagens", "id": "t_1" });
    m.rodar("meta.ler", lido).await.unwrap();
    let a = json!({ "rede": "facebook", "tipo": "mensagem", "id": "77", "texto": "Também" });
    // A pessoa vê a última mensagem, não a primeira.
    assert!(m
        .pedido_de_sim("meta.responder", &a)
        .await
        .contains("E amanhã?"));
    m.rodar("meta.responder", a).await.unwrap();

    let e = m.enviados();
    assert_eq!(caminhos(&e), ["/ig/c1/replies", "/fb/me/messages"]);
    let corpo: Value = serde_json::from_str(&e[1].1).unwrap();
    assert_eq!(corpo["recipient"]["id"], "77");
    assert_eq!(corpo["messaging_type"], "RESPONSE");
}

#[tokio::test]
async fn credencial_so_vai_para_a_rede_dela() {
    let m = Mesa::nova(Graph::default()).await;
    m.png("a.png");
    let a = json!({ "rede": "instagram", "texto": "Oi", "imagens": [{ "arquivo": "a.png" }] });
    m.rodar("meta.publicar", a).await.unwrap();
    for (_, caminho, autorizacao, _) in m.graph.chamadas.lock().unwrap().iter() {
        let certa = if caminho.starts_with("/ig") {
            "Bearer ig-segredo"
        } else {
            "Bearer fb-segredo"
        };
        assert_eq!(autorizacao, certa, "{caminho}");
        assert!(!caminho.contains("segredo"), "{caminho}");
    }
}

#[tokio::test]
async fn o_texto_nao_publica_um_segredo() {
    let m = Mesa::nova(Graph::default()).await;
    let a = json!({ "rede": "facebook", "texto": "veja {{cofre:FACEBOOK_PAGINA_TOKEN}}" });
    let e = m.rodar("meta.publicar", a).await.unwrap_err();
    assert!(matches!(e, ErroFerramenta::Negada(_)), "{e}");
    assert!(m.enviados().is_empty());
}

#[tokio::test]
async fn falha_ao_publicar_nao_se_repete_sozinha() {
    let m = Mesa::nova(Graph {
        fora_do_ar_ao_publicar: true,
        ..Default::default()
    })
    .await;
    let a =
        json!({ "rede": "instagram", "texto": "Oi", "imagens": [{ "url": "https://x/a.jpg" }] });
    let e = m.rodar("meta.publicar", a).await.unwrap_err();
    assert!(
        matches!(&e, ErroFerramenta::Falhou { mensagem, repetivel: false } if mensagem.contains("antes de repetir")),
        "{e}"
    );
}

#[tokio::test]
async fn erros_dizem_o_que_fazer() {
    let m = Mesa::nova(Graph::default()).await;
    let a = json!({ "rede": "facebook", "o_que": "comentarios", "id": "venceu" });
    let e = m.rodar("meta.ler", a).await.unwrap_err().to_string();
    assert!(
        e.contains("venceu") && e.contains("FACEBOOK_PAGINA_TOKEN"),
        "{e}"
    );
    let a = json!({ "rede": "facebook", "o_que": "comentarios", "id": "../outra?x" });
    assert!(m.rodar("meta.ler", a).await.is_err());

    let sem = Contexto {
        segredos: Segredos::default(),
        ..m.ctx()
    };
    let a = json!({ "rede": "instagram", "o_que": "conta" });
    let e = m.achar("meta.ler").executar(a, &sem).await.unwrap_err();
    let e = e.to_string();
    assert!(
        e.contains("INSTAGRAM_TOKEN") && e.contains("não usa a senha"),
        "{e}"
    );
}
