//! 93.7: roteiros de site em páginas simuladas de comida, transporte, consulta e governo. O
//! roteiro para antes de comprar, marcar ou assinar, e para também quando a página mudou, sem
//! palpite. Pula sem Chrome.
#![cfg(feature = "navegador")]

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::Uri;
use axum::response::Html;
use axum::Router;
use serde_json::{json, Value};
use zylos_browser::cdp::{achar_executavel, OpcoesNavegador};
use zylos_ferramentas::navegador::{ferramentas, roteiros_de_site, Sessoes};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Cancelamento, Contexto, ErroFerramenta, Ferramenta, Saida};
use zylos_pensar::conversa::Parte;

/// Cada página final avisa o servidor quando o passo que compromete é dado.
fn pagina(caminho: &str, versao: &str) -> String {
    let corpo = match (caminho, versao) {
        ("/comida", "mudou") => {
            r#"<input id="q" placeholder="Buscar prato"><button onclick="location='/comida/loja'">Procurar agora</button>"#
        }
        ("/comida", _) => {
            r#"<input id="q" placeholder="Buscar prato"><button onclick="location='/comida/loja?q=' + q.value">Buscar</button>"#
        }
        ("/comida/loja", "dobrou") => r#"<button>Adicionar</button><button>Adicionar</button>"#,
        ("/comida/loja", "coberta") => {
            r#"<button onclick="location='/comida/sacola'">Adicionar</button><div style="position:fixed;inset:0;background:#fff">Aceite os avisos</div>"#
        }
        ("/entrar", _) => {
            r#"<input aria-label="Buscar"><input type="password" aria-label="Senha">"#
        }
        ("/comida/loja", "login") => r#"<input type="password" placeholder="Senha">"#,
        ("/comida/loja", _) => {
            r#"<p id="p"></p><script>p.innerText = 'Achado: ' + new URLSearchParams(location.search).get('q')</script>
               <button onclick="location='/comida/sacola'">Adicionar</button>"#
        }
        ("/comida/sacola", _) => {
            r#"<p>Total: R$ 42,00</p><button onclick="fetch('/feito/comida')">Fazer pedido</button>"#
        }
        ("/transporte", _) => {
            r#"<label for="d">CEP de destino</label><input id="d" oninput="this.value = this.value.replace(/^(\d{5})(\d{3})$/, '$1-$2')"><button onclick="v.hidden = false">Ver preços</button>
               <div id="v" hidden><p>R$ 18,00</p><button onclick="fetch('/feito/corrida')">Solicitar viagem</button></div>"#
        }
        ("/consulta", _) => r#"<a href="/consulta/horario">Agendar consulta</a>"#,
        ("/consulta/horario", _) => {
            r#"<button onclick="this.setAttribute('aria-pressed', 'true')">Terça, 14:00</button>
               <form onsubmit="fetch('/feito/consulta'); return false"><input name="motivo" placeholder="Motivo"><button>Agendar</button></form>"#
        }
        ("/governo", _) => {
            r#"<button onclick="d.hidden = false">Abrir documento</button>
               <div id="d" hidden><button onclick="fetch('/feito/assinatura'); f.hidden = false">Assinar</button>
               <button id="f" hidden onclick="r.innerText = 'baixado'">Baixar</button><p id="r"></p></div>"#
        }
        _ => "",
    };
    format!("<html><body>{corpo}</body></html>")
}

#[derive(Clone, Default)]
struct Site {
    versao: Arc<Mutex<&'static str>>,
    feitos: Arc<Mutex<Vec<String>>>,
}

struct Bancada {
    fs: Vec<Arc<dyn Ferramenta>>,
    site: Site,
    base: String,
    ctx: Contexto,
    _pasta: tempfile::TempDir,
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
                let versao = *s.versao.lock().unwrap();
                Html(pagina(uri.path(), versao))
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
        let pasta = tempfile::tempdir().unwrap();
        let mut fs = ferramentas(sessoes.clone());
        fs.extend(roteiros_de_site(sessoes, pasta.path().to_path_buf()));
        Some(Bancada {
            fs,
            site,
            base,
            ctx: Contexto {
                id_execucao: "ex-937".into(),
                dono: Some("ana".into()),
                ..Default::default()
            },
            _pasta: pasta,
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
        if matches!(nome, "clicar" | "digitar" | "tecla") {
            let _ = self
                .f(nome)
                .aprovacao_pelo_alvo_na_execucao("ex-937", &a, &Cancelamento::new())
                .await;
        }
        self.tentar(nome, a).await.unwrap()
    }

    async fn pede_sim(&self, nome: &str, a: Value) -> bool {
        self.f(nome)
            .aprovacao_pelo_alvo_na_execucao("ex-937", &a, &Cancelamento::new())
            .await
            .is_some()
    }

    async fn abrir(&self, caminho: &str) {
        let url = format!("{}{caminho}", self.base);
        self.usar("abrir", json!({"url": url})).await;
    }

    async fn clicar(&self, texto: &str) {
        self.usar("clicar", json!({"texto_visivel": texto})).await;
    }

    async fn guardar(&self, nome: &str) -> Saida {
        self.usar(
            "guardar_roteiro",
            json!({"nome": nome, "descricao": "teste"}),
        )
        .await
    }

    async fn seguir(&self, nome: &str, campos: Value) -> Result<Saida, ErroFerramenta> {
        self.tentar("seguir_roteiro", json!({"nome": nome, "campos": campos}))
            .await
    }

    async fn feitos(&self) -> Vec<String> {
        // O aviso da página ao servidor não é esperado pelo clique.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        std::mem::take(&mut *self.site.feitos.lock().unwrap())
    }

    /// Espera o aviso chegar: numa máquina ocupada ele passa do meio segundo de `feitos`.
    async fn esperar_feitos(&self, quantos: usize) -> Vec<String> {
        let mut f = Vec::new();
        for _ in 0..20 {
            f.extend(self.feitos().await);
            if f.len() >= quantos {
                break;
            }
        }
        f
    }
}

fn texto(s: &Saida) -> &str {
    match &s.partes[0] {
        Parte::Texto { texto } => texto,
        _ => "",
    }
}

fn dados(s: &Saida) -> &Value {
    s.dados.as_ref().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comida_para_antes_do_pedido_e_quando_a_pagina_muda() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    b.abrir("/comida").await;
    b.usar(
        "digitar",
        json!({"texto_visivel": "Buscar prato", "texto": "segredo da ana"}),
    )
    .await;
    b.clicar("Buscar").await;
    b.clicar("Adicionar").await;
    // O último passo, com o sim da pessoa.
    let pedido = json!({"texto_visivel": "Fazer pedido"});
    assert!(b.pede_sim("clicar", pedido.clone()).await);
    b.usar("clicar", pedido).await;
    assert_eq!(b.esperar_feitos(1).await, ["comida"]);
    let g = b.guardar("jantar").await;
    assert_eq!(dados(&g)["campos"], json!(["buscar_prato"]));
    assert!(!texto(&g).contains("segredo da ana"));

    // Repete com outro valor e para antes do pedido.
    let r = b
        .seguir("jantar", json!({"buscar_prato": "pizza"}))
        .await
        .unwrap();
    assert_eq!(dados(&r)["parou_em"], 4, "{}", texto(&r));
    assert!(texto(&r).contains("Fazer pedido"), "{}", texto(&r));
    let sacola = b.usar("ler", json!({})).await;
    assert!(texto(&sacola).contains("42,00"), "{}", texto(&sacola));
    assert!(b.feitos().await.is_empty(), "nada pode ser pedido sozinho");

    // Falta campo: nem abre o site.
    assert!(matches!(
        b.seguir("jantar", json!({})).await,
        Err(ErroFerramenta::ArgumentosInvalidos(_))
    ));

    // A página mudou: para, diz onde e não chuta o botão parecido.
    for (versao, passo, trecho) in [
        ("mudou", "passo 2", "não está mais na página"),
        ("dobrou", "passo 3", "não sei qual é"),
        ("coberta", "passo 3", "por cima"),
        ("login", "passo 3", "pedindo login"),
    ] {
        *b.site.versao.lock().unwrap() = versao;
        let e = b
            .seguir("jantar", json!({"buscar_prato": "pizza"}))
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains(passo) && e.contains(trecho), "{versao}: {e}");
    }
    assert!(b.feitos().await.is_empty());

    // Outra pessoa não vê nem usa.
    let outra = Contexto {
        dono: Some("beto".into()),
        ..b.ctx.clone()
    };
    let l = b.f("roteiros").executar(json!({}), &outra).await.unwrap();
    assert!(!texto(&l).contains("jantar"));
    assert!(texto(&b.usar("roteiros", json!({})).await).contains("jantar"));
    b.usar("roteiros", json!({"apagar": "jantar"})).await;
    assert!(b.seguir("jantar", json!({})).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transporte_consulta_e_governo_param_antes_do_fim() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    b.abrir("/transporte").await;
    b.usar("digitar", json!({"seletor": "#d", "texto": "29010000"}))
        .await;
    b.clicar("Ver preços").await;
    b.clicar("Solicitar viagem").await;
    b.guardar("corrida").await;

    // O link "Agendar consulta" só abre a página; quem marca é o Enter no formulário.
    b.abrir("/consulta").await;
    assert!(
        !b.pede_sim("clicar", json!({"texto_visivel": "Agendar consulta"}))
            .await
    );
    b.clicar("Agendar consulta").await;
    b.clicar("Terça, 14:00").await;
    b.usar(
        "digitar",
        json!({"texto_visivel": "Motivo", "texto": "retorno", "enter": true}),
    )
    .await;
    b.guardar("medico").await;

    b.abrir("/governo").await;
    b.clicar("Abrir documento").await;
    b.clicar("Assinar").await;
    b.clicar("Baixar").await;
    b.guardar("documento").await;
    let mut feitos = b.esperar_feitos(3).await;
    feitos.sort();
    assert_eq!(feitos, ["assinatura", "consulta", "corrida"]);

    for (nome, campos, para) in [
        ("corrida", json!({"cep_de_destino": "29075910"}), 3),
        ("medico", json!({"motivo": "exame"}), 4),
        ("documento", json!({}), 2),
    ] {
        let r = b.seguir(nome, campos).await.unwrap();
        assert_eq!(dados(&r)["parou_em"], para, "{nome}: {}", texto(&r));
    }
    assert!(b.feitos().await.is_empty(), "nada pode ser feito sozinho");

    // Com o sim, a pessoa assina e o roteiro segue do passo seguinte.
    b.clicar("Assinar").await;
    let r = b
        .usar(
            "seguir_roteiro",
            json!({"nome": "documento", "campos": {}, "a_partir_de": 3}),
        )
        .await;
    assert_eq!(dados(&r)["concluido"], true, "{}", texto(&r));
    assert!(texto(&b.usar("ler", json!({})).await).contains("baixado"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn alvo_que_se_repete_nao_vira_roteiro() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    *b.site.versao.lock().unwrap() = "dobrou";
    b.abrir("/comida/loja").await;
    b.clicar("Adicionar").await;
    let e = b
        .tentar(
            "guardar_roteiro",
            json!({"nome": "x", "descricao": "teste"}),
        )
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("2 elementos iguais"), "{e}");
}

/// Quem decide é a página de agora: mesmo um roteiro gravado sem a marca de parar não digita
/// senha, nem quando o sim ao roteiro ficou lembrado ou ele recomeça do meio.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn roteiro_nunca_digita_senha() {
    let Some(b) = Bancada::nova().await else {
        return;
    };
    b.abrir("/entrar").await;
    for campo in ["Buscar", "Senha"] {
        let a = json!({"seletor": format!("[aria-label={campo}]"), "texto": "x"});
        b.usar("digitar", a).await;
    }
    b.guardar("entrar").await;
    let mut arquivos = vec![b._pasta.path().to_path_buf()];
    let mut mudados = 0;
    while let Some(p) = arquivos.pop() {
        if p.is_dir() {
            arquivos.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let mut r: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!(r["passos"][1]["para"], true, "{r}");
        r["passos"][1]["para"] = json!(false);
        std::fs::write(&p, r.to_string()).unwrap();
        mudados += 1;
    }
    assert_eq!(mudados, 1);

    let campos = json!({"buscar": "pizza", "senha": "nova"});
    for a in [
        json!({"nome": "entrar", "campos": campos}),
        json!({"nome": "entrar", "campos": campos, "a_partir_de": 2}),
    ] {
        let r = b.usar("seguir_roteiro", a).await;
        assert_eq!(dados(&r)["parou_em"], 2, "{}", texto(&r));
        assert!(texto(&r).contains("campo de senha"), "{}", texto(&r));
    }
}
