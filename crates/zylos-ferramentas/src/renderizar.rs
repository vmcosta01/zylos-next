//! Abrir uma página no navegador quando o HTML puro não basta: usado pelo `web.ler` e pelo
//! rastreador (`zylos-rastreador`), que não dependem um do outro. Também diz quando uma página
//! precisa de JavaScript e quando o que veio é um desafio anti-robô.

use std::sync::Arc;

use async_trait::async_trait;

use crate::procedencia::Procedencia;
use crate::roteiro::Roteiro;
use crate::web::OpcoesWeb;

/// Abre uma página no navegador e devolve o HTML já desenhado.
#[async_trait]
pub trait Renderizador: Send + Sync {
    async fn renderizar(&self, url: &str) -> Result<String, String>;
    /// Procedência do que o navegador devolve.
    fn procedencia(&self) -> Procedencia {
        Procedencia::NavegadorLocal
    }
    /// Se o navegador é pago: só roda depois do caminho simples.
    fn pago(&self) -> bool {
        false
    }
    /// Abre com sessão (perfil ou cookies) e faz as ações antes de devolver o HTML.
    async fn renderizar_roteiro(&self, url: &str, r: &Roteiro) -> Result<String, String> {
        if r.vazio() {
            self.renderizar(url).await
        } else {
            Err("este navegador não faz ações nem abre sessões".into())
        }
    }
}

/// A página tem pouco texto e sinal de aplicação de página única (raiz de framework, aviso
/// `<noscript>` ou muitos scripts com o corpo quase vazio)? `palavras` = as do Markdown.
pub fn precisa_js(html: &str, palavras: usize) -> bool {
    if palavras >= 50 {
        return false;
    }
    let doc = dom_query::Document::from(html);
    let raiz_spa = doc
        .select("#root, #app, #__next, #__nuxt, [data-reactroot], [ng-app]")
        .exists();
    let sem_js = doc.select("noscript").exists();
    let muitos_scripts = doc.select("script[src]").length() >= 3;
    // O código dentro da página não é texto dela.
    doc.select("body script, body style, body noscript")
        .remove();
    let corpo = doc.select("body").text();
    raiz_spa || sem_js || (muitos_scripts && corpo.split_whitespace().count() < 50)
}

pub const ERRO_DESAFIO: &str = "página de desafio anti-robô: o site bloqueou a leitura automática";

/// Marcadores fortes: indicam desafio mesmo em página longa, se ela quase não tem texto.
const FORTES: [&str; 6] = [
    "cf-chl-",
    "challenge-platform",
    "_incapsula_resource",
    "px-captcha",
    "ddos-guard",
    "/cdn-cgi/challenge",
];

/// Marcadores fracos: só valem com status suspeito ou página curta.
const FRACOS: [&str; 6] = [
    "just a moment...",
    "checking your browser",
    "verify you are human",
    "attention required! | cloudflare",
    "enable javascript and cookies to continue",
    "captcha",
];

/// Detecta página de desafio anti-robô (Cloudflare, Incapsula etc.).
pub fn desafio_anti_robo(status: u16, html: &str) -> bool {
    let minusculo = html.to_lowercase();
    // Site comum atrás da Cloudflare também leva esses scripts: só é desafio sem conteúdo.
    if FORTES.iter().any(|m| minusculo.contains(m)) {
        let doc = dom_query::Document::from(html);
        doc.select("script, style, noscript").remove();
        return matches!(status, 403 | 429 | 503)
            || doc.select("body").text().split_whitespace().count() < 150;
    }
    if !FRACOS.iter().any(|m| minusculo.contains(m)) {
        return false;
    }
    matches!(status, 403 | 429 | 503) || html.len() < 20_000
}

/// O renderizador deste processo, com a rede presa às regras do `web.ler`. `None` quando o
/// zylos foi compilado sem navegador.
pub fn do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
    op: &OpcoesWeb,
) -> Option<Arc<dyn Renderizador>> {
    #[cfg(feature = "navegador")]
    return Some(pelo_navegador::compartilhado(ambiente, op));
    #[cfg(not(feature = "navegador"))]
    {
        let _ = (ambiente, op);
        None
    }
}

#[cfg(feature = "navegador")]
pub use pelo_navegador::PeloNavegador;

#[cfg(feature = "navegador")]
mod pelo_navegador {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::{LazyLock, Mutex, PoisonError, Weak};
    use std::time::Duration;

    use tokio::sync::Semaphore;

    use super::*;
    use crate::navegador::Sessoes;

    /// Páginas abertas ao mesmo tempo no processo inteiro (`ZYLOS_NAVEGADOR_PARALELO`).
    static VAGAS: LazyLock<Semaphore> = LazyLock::new(|| {
        let n = std::env::var("ZYLOS_NAVEGADOR_PARALELO")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(3usize);
        Semaphore::new(n.clamp(1, 16))
    });
    /// Navegador parado este tempo fecha, para devolver a memória.
    const OCIOSO: Duration = Duration::from_secs(120);

    #[derive(Default)]
    struct Uso {
        agora: AtomicUsize,
        vezes: AtomicU64,
    }

    /// O navegador próprio desenha a página, uma aba isolada por pedido.
    pub struct PeloNavegador {
        sessoes: Arc<Sessoes>,
        uso: Arc<Uso>,
    }

    /// Conta o uso e, ao sair, agenda o fechamento por ociosidade.
    struct EmUso(Weak<Sessoes>, Arc<Uso>);

    impl Drop for EmUso {
        fn drop(&mut self) {
            self.1.agora.fetch_sub(1, Ordering::SeqCst);
            let vez = self.1.vezes.fetch_add(1, Ordering::SeqCst) + 1;
            let (sessoes, uso) = (self.0.clone(), self.1.clone());
            if let Ok(rt) = tokio::runtime::Handle::try_current() {
                rt.spawn(async move {
                    tokio::time::sleep(OCIOSO).await;
                    if let Some(s) = sessoes.upgrade() {
                        s.fechar_navegador_se(|| {
                            uso.agora.load(Ordering::SeqCst) == 0
                                && uso.vezes.load(Ordering::SeqCst) == vez
                        })
                        .await;
                    }
                });
            }
        }
    }

    impl PeloNavegador {
        pub fn novo(sessoes: Arc<Sessoes>) -> Self {
            PeloNavegador {
                sessoes,
                uso: Default::default(),
            }
        }
    }

    #[async_trait]
    impl Renderizador for PeloNavegador {
        async fn renderizar(&self, url: &str) -> Result<String, String> {
            self.renderizar_roteiro(url, &Roteiro::default()).await
        }

        async fn renderizar_roteiro(&self, url: &str, r: &Roteiro) -> Result<String, String> {
            let _vaga = VAGAS.acquire().await.map_err(|e| e.to_string())?;
            self.uso.agora.fetch_add(1, Ordering::SeqCst);
            let em_uso = EmUso(Arc::downgrade(&self.sessoes), self.uso.clone());
            let (sessoes, url, r) = (self.sessoes.clone(), url.to_string(), r.clone());
            // Numa tarefa própria: quem pediu pode desistir (tempo-limite), e a aba ainda
            // precisa ser fechada.
            tokio::spawn(async move {
                let _em_uso = em_uso;
                sessoes.html_com_roteiro(&url, &r).await
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())
        }
    }

    type Chave = (bool, Option<String>);

    /// Um navegador só para `web.ler` e `web.rastrear`, sem o perfil da pessoa. Guarda uma
    /// referência fraca: o navegador fecha junto com o último que o usa.
    pub(super) fn compartilhado(
        ambiente: &dyn Fn(&str) -> Option<String>,
        op: &OpcoesWeb,
    ) -> Arc<dyn Renderizador> {
        static ABERTOS: LazyLock<Mutex<HashMap<Chave, Weak<PeloNavegador>>>> =
            LazyLock::new(Default::default);
        let chave = (op.permitir_privados, ambiente("ZYLOS_CHROME"));
        let mut m = ABERTOS.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(r) = m.get(&chave).and_then(Weak::upgrade) {
            return r;
        }
        let sem_perfil = |n: &str| {
            (n != "ZYLOS_NAVEGADOR_PERFIL")
                .then(|| ambiente(n))
                .flatten()
        };
        let r = Arc::new(PeloNavegador::novo(Sessoes::travadas_do_ambiente(
            &sem_perfil,
            op.clone(),
        )));
        m.insert(chave, Arc::downgrade(&r));
        r
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desafio_com_marcadores_da_verdadeiro() {
        let curta = "<html><head><title>Just a moment...</title></head><body>…</body></html>";
        assert!(desafio_anti_robo(503, curta));
        let forte = "<div data-ray=\"cf-chl-abc123\">consulte /cdn-cgi/challenge</div>";
        assert!(desafio_anti_robo(200, forte));
    }

    #[test]
    fn pagina_normal_grande_e_produto_limpo_dao_falso() {
        let html = format!("{}captcha{}", "a".repeat(15_000), "a".repeat(15_000));
        assert!(!desafio_anti_robo(200, &html));
        let produto = "<html><body><h1>Caneta</h1><p>R$ 3,50</p></body></html>";
        assert!(!desafio_anti_robo(200, produto));
    }

    #[test]
    fn so_pagina_vazia_de_aplicacao_precisa_de_js() {
        let spa =
            "<html><body><div id=\"root\"></div><script src=\"/a.js\"></script></body></html>";
        assert!(precisa_js(spa, 0));
        assert!(!precisa_js(spa, 80));
        assert!(!precisa_js("<html><body><p>curta</p></body></html>", 1));
        let codigo = format!(
            "<body><p>curta</p>{}<script>{}</script></body>",
            "<script src='a.js'></script>".repeat(3),
            "var a = 1; ".repeat(50)
        );
        assert!(precisa_js(&codigo, 1));
    }

    /// Muito site só busca os dados depois do `load`.
    #[cfg(feature = "navegador")]
    #[tokio::test]
    async fn espera_os_dados_que_chegam_depois() {
        let Some(chrome) = std::env::var("ZYLOS_CHROME").ok().or_else(|| {
            Some(
                zylos_browser::cdp::achar_executavel()?
                    .display()
                    .to_string(),
            )
        }) else {
            eprintln!("sem Chrome: teste pulado");
            return;
        };
        let _um = crate::navegador::UM_CHROME.lock().await;
        const PAGINA: &str = "<html><body><div id=root></div><script>\
            setTimeout(() => fetch('/dados').then(r => r.text()).then(t => \
            setTimeout(() => { root.innerHTML = '<p>' + t + '</p>' }, 700)), 900)</script>";
        let app = axum::Router::new()
            .route(
                "/",
                axum::routing::get(|| async { axum::response::Html(PAGINA) }),
            )
            .route(
                "/dados",
                axum::routing::get(|| async { "chegou depois ".repeat(40) }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}/", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let op = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let r = do_ambiente(&|n| (n == "ZYLOS_CHROME").then(|| chrome.clone()), &op).unwrap();
        let html = r.renderizar(&end).await.unwrap();
        assert!(html.contains("chegou depois"), "{html}");
    }
}
