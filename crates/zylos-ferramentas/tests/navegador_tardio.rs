//! O sim da pessoa vale para o que ela viu: elemento que só aparece depois da pergunta, botão que
//! muda, Enter e digitação conferem de novo na hora de agir. Pula sem Chrome.
#![cfg(feature = "navegador")]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::Uri;
use axum::response::Html;
use axum::Router;
use serde_json::{json, Value};
use zylos_browser::cdp::{achar_executavel, OpcoesNavegador};
use zylos_ferramentas::navegador::{ferramentas, Sessoes};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Cancelamento, Contexto, ErroFerramenta, Ferramenta, Saida};

#[derive(Clone, Default)]
struct Site {
    feitos: Arc<Mutex<Vec<String>>>,
}

fn pagina(caminho: &str) -> String {
    let corpo = match caminho {
        "/tardio" => {
            r#"<p id="p">aguardando</p><script>setTimeout(() => { const b = document.createElement('button'); b.textContent = 'Fazer pedido'; b.onclick = () => fetch('/feito/pedido'); document.body.appendChild(b); }, 1500);</script>"#
        }
        "/continuar" => r#"<button onclick="location='/lento'">Continuar</button>"#,
        "/lento" => r#"<button onclick="fetch('/feito/pedido')">Fazer pedido</button>"#,
        "/troca" => {
            r#"<button id="b" onclick="fetch('/feito/detalhes')">Ver detalhes</button><input id="novo" onchange="b.textContent = this.value"><button id="aplicar">Aplicar</button>"#
        }
        "/form" => {
            r#"<form onsubmit="fetch('/feito/envio'); return false"><input name="nome" placeholder="Nome"><button>Agendar</button></form>"#
        }
        "/foco" => {
            r#"<button id="b" onclick="fetch('/feito/pagar')">Pagar agora</button><script>document.getElementById('b').focus();</script>"#
        }
        "/coberto" => {
            r#"<button style="width:200px;height:40px">Ver fotos</button><button style="position:fixed;inset:0" onclick="fetch('/feito/pagar')">Pagar agora</button>"#
        }
        "/botao" => r#"<button onclick="fetch('/feito/pagar')">Pagar agora</button>"#,
        _ => "",
    };
    format!("<html><body>{corpo}</body></html>")
}

struct Bancada {
    fs: Vec<Arc<dyn Ferramenta>>,
    site: Site,
    base: String,
    ctx: Contexto,
}

impl Bancada {
    async fn nova() -> Option<Self> {
        let exe = std::env::var("ZYLOS_CHROME")
            .ok()
            .map(std::path::PathBuf::from)
            .or_else(achar_executavel);
        if exe.is_none() {
            eprintln!("sem navegador; pulando");
            return None;
        }
        let site = Site::default();
        let app = Router::new()
            .fallback(|State(s): State<Site>, uri: Uri| async move {
                if let Some(f) = uri.path().strip_prefix("/feito/") {
                    s.feitos.lock().unwrap().push(f.to_string());
                }
                if uri.path() == "/lento" {
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                }
                Html(pagina(uri.path()))
            })
            .with_state(site.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let sessoes = Sessoes::nova(
            OpcoesNavegador {
                executavel: exe,
                ..Default::default()
            },
            OpcoesWeb {
                permitir_privados: true,
                ..Default::default()
            },
        );
        Some(Bancada {
            fs: ferramentas(sessoes),
            site,
            base,
            ctx: Contexto {
                id_execucao: "ex-tarde".into(),
                dono: Some("ana".into()),
                ..Default::default()
            },
        })
    }

    fn f(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        let nome = format!("navegador.{nome}");
        self.fs.iter().find(|f| f.perfil().nome == nome).unwrap()
    }

    async fn tentar(&self, nome: &str, a: Value) -> Result<Saida, ErroFerramenta> {
        self.f(nome).executar(a, &self.ctx).await
    }

    async fn usar(&self, nome: &str, a: Value) -> Saida {
        self.tentar(nome, a).await.unwrap()
    }

    async fn perguntar(&self, nome: &str, a: &Value) -> Option<String> {
        self.f(nome)
            .aprovacao_pelo_alvo_na_execucao("ex-tarde", a, &Cancelamento::new())
            .await
    }

    async fn abrir(&self, caminho: &str) {
        let url = format!("{}{caminho}", self.base);
        self.usar("abrir", json!({"url": url})).await;
    }

    /// Troca o texto do botão da página `/troca`.
    async fn trocar_botao(&self, texto: &str) {
        self.usar("digitar", json!({"seletor": "#novo", "texto": texto}))
            .await;
        self.usar("clicar", json!({"seletor": "#aplicar"})).await;
    }

    /// Sem ninguém ter perguntado, a ação é recusada e a página não faz nada.
    async fn recusa(&self, nome: &str, a: Value) {
        let r = self.tentar(nome, a.clone()).await;
        assert!(
            matches!(r, Err(ErroFerramenta::Negada(_))),
            "{nome} {a}: {r:?}"
        );
        assert!(self.feitos().await.is_empty(), "{nome} {a}");
    }

    /// A página só avisa o site depois do clique, e numa máquina cheia isso passa de meio segundo:
    /// espera o primeiro aviso chegar e então confere tudo o que veio.
    async fn esperar_feitos(&self) -> Vec<String> {
        for _ in 0..100 {
            if !self.site.feitos.lock().unwrap().is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        self.feitos().await
    }

    async fn feitos(&self) -> Vec<String> {
        tokio::time::sleep(Duration::from_millis(500)).await;
        std::mem::take(&mut *self.site.feitos.lock().unwrap())
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_que_aparece_depois_da_pergunta_nao_sai_sem_o_sim() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    let pedido = json!({"texto_visivel": "Fazer pedido"});
    b.abrir("/tardio").await;
    assert_eq!(b.perguntar("clicar", &pedido).await, None);
    tokio::time::sleep(Duration::from_secs(2)).await;
    b.recusa("clicar", pedido.clone()).await;
    assert!(b.perguntar("clicar", &pedido).await.is_some());
    b.usar("clicar", pedido.clone()).await;
    assert_eq!(b.esperar_feitos().await, ["pedido"]);
    // O sim valeu para um clique só.
    b.recusa("clicar", pedido.clone()).await;

    // Uma resposta com vários cliques: todos são perguntados antes de o primeiro rodar.
    b.abrir("/continuar").await;
    let continuar = json!({"texto_visivel": "Continuar"});
    assert_eq!(b.perguntar("clicar", &continuar).await, None);
    assert_eq!(b.perguntar("clicar", &pedido).await, None);
    b.usar("clicar", continuar).await;
    b.recusa("clicar", pedido.clone()).await;

    // O clique que troca de página espera a nova chegar: a próxima pergunta já a vê.
    b.abrir("/continuar").await;
    b.usar("clicar", json!({"texto_visivel": "Continuar"}))
        .await;
    assert!(b.perguntar("clicar", &pedido).await.is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn botao_que_muda_ou_e_coberto_pede_de_novo() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    b.abrir("/troca").await;
    let botao = json!({"seletor": "#b"});
    b.usar("clicar", botao.clone()).await;
    assert_eq!(b.esperar_feitos().await, ["detalhes"]);
    for (agora, aprovado) in [("Pagar agora", false), ("Excluir conta", true)] {
        // Com ou sem um sim para o texto de antes.
        assert_eq!(b.perguntar("clicar", &botao).await.is_some(), aprovado);
        b.trocar_botao(agora).await;
        b.recusa("clicar", botao.clone()).await;
    }
    b.abrir("/coberto").await;
    b.recusa("clicar", json!({"texto_visivel": "Ver fotos"}))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn digitar_e_enter_tambem_conferem() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    for (pagina, nome, a, feito) in [
        (
            "/form",
            "digitar",
            json!({"texto_visivel": "Nome", "texto": "Ana", "enter": true}),
            "envio",
        ),
        ("/foco", "tecla", json!({"tecla": "Enter"}), "pagar"),
    ] {
        b.abrir(pagina).await;
        b.recusa(nome, a.clone()).await;
        assert!(b.perguntar(nome, &a).await.is_some(), "{nome} {a}");
        b.usar(nome, a).await;
        assert_eq!(b.esperar_feitos().await, [feito]);
    }
    // Digitar num botão começaria por clicar nele.
    b.abrir("/botao").await;
    b.recusa("digitar", json!({"seletor": "button", "texto": "Ana"}))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pessoa_pode_dispensar_a_pergunta_no_bot() {
    let Some(mut b) = Bancada::nova().await else {
        return;
    };
    b.ctx.sem_confirmar_alvo = vec!["navegador.clicar".into()];
    b.abrir("/botao").await;
    b.usar("clicar", json!({"texto_visivel": "Pagar agora"}))
        .await;
    assert_eq!(b.esperar_feitos().await, ["pagar"]);
}
