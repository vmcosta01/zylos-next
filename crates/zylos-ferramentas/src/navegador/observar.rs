//! Olhar uma página trabalhando (F34.6): abre numa aba isolada, faz as ações e devolve o que ela
//! mostrou e o que pediu à rede; e faz um pedido de dentro da página, com os cookies da visita.

use zylos_browser::conector::Troca;
use zylos_browser::rede::CapturaRede;

use super::*;

const MAX_CORPO: usize = 5 * 1024 * 1024;

/// O que a página mostrou e o que ela pediu à rede.
#[derive(Debug, Clone, Default)]
pub struct Observacao {
    pub url_final: String,
    pub html: String,
    /// Só XHR e fetch.
    pub trocas: Vec<Troca>,
    /// Formulários enviados com POST.
    pub envios: Vec<Troca>,
}

#[derive(Debug, Clone)]
pub struct PedidoNaPagina {
    pub metodo: String,
    pub url: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Option<String>,
}

/// O elemento de uma ação, achado como em `Aba::localizar`.
const ACHAR_JS: &str = r#"(sel, texto) => {
  if (sel) return document.querySelector(sel);
  const alvo = texto.trim().toLowerCase();
  const els = [...document.querySelectorAll('a,button,input,textarea,select,label,[role=button],[role=link],summary,[onclick]')];
  const t = (e) => (e.innerText || e.value || e.getAttribute('aria-label') || e.placeholder || '').trim().toLowerCase();
  const el = els.find((e) => t(e) === alvo) || els.find((e) => t(e).includes(alvo));
  return el && el.tagName === 'LABEL' && el.control ? el.control : el;
}"#;

const PEDIR_JS: &str = r#"async (p, max) => {
  const r = await fetch(p.url, { method: p.metodo, headers: p.cabecalhos, body: p.corpo ?? undefined,
    credentials: 'include', redirect: 'follow', signal: AbortSignal.timeout(20000) });
  const corpo = await r.text();
  if (corpo.length > max) throw new Error('resposta grande demais');
  return { status: r.status, corpo };
}"#;

/// O navegador não deixa a página mexer nestes.
fn proibido(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    n.starts_with("sec-")
        || n.starts_with(':')
        || matches!(
            n.as_str(),
            "cookie"
                | "host"
                | "origin"
                | "referer"
                | "user-agent"
                | "content-length"
                | "connection"
                | "accept-encoding"
        )
}

impl Sessoes {
    /// Abre `url` numa aba isolada, faz as ações e devolve o que aconteceu. Recusa JavaScript
    /// livre e toda ação de risco (pagar, apagar, senha): ninguém está olhando para aprovar.
    pub async fn observar(
        &self,
        url: &str,
        acoes: &[AcaoPagina],
    ) -> Result<Observacao, ErroFerramenta> {
        if acoes.iter().any(|a| matches!(a, AcaoPagina::Js { .. })) {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "a ação js não é aceita aqui".into(),
            ));
        }
        let u = self.checar_url(url).await?;
        let aba = self.aba_isolada().await?;
        let resultado = async {
            let captura = CapturaRede::comecar(&aba).await.map_err(falha)?;
            aba.navegar(u.as_str()).await.map_err(falha)?;
            self.conferir_final(&aba).await?;
            assentar(&aba).await;
            for acao in acoes {
                agir_sem_risco(&aba, acao).await?;
            }
            if !acoes.is_empty() {
                assentar(&aba).await;
            }
            Ok(Observacao {
                url_final: self.conferir_final(&aba).await?,
                html: aba.html().await.map_err(falha)?,
                envios: captura.envios(),
                trocas: captura.parar(&aba).await,
            })
        }
        .await;
        let _ = aba.fechar().await;
        resultado
    }

    /// Abre `pagina` numa aba isolada e faz o pedido de dentro dela, com os cookies que o
    /// próprio site deu à visita. Devolve `(status, corpo)`.
    pub async fn pedir_na_pagina(
        &self,
        pagina: &str,
        p: &PedidoNaPagina,
    ) -> Result<(u16, String), ErroFerramenta> {
        let pagina = self.checar_url(pagina).await?;
        let alvo = self.checar_url(&p.url).await?;
        let cabecalhos: serde_json::Map<String, Value> = p
            .cabecalhos
            .iter()
            .filter(|(n, _)| !proibido(n))
            .map(|(n, v)| (n.clone(), json!(v)))
            .collect();
        let pedido = json!({"url": alvo.as_str(), "metodo": p.metodo, "cabecalhos": cabecalhos,
            "corpo": p.corpo});
        let aba = self.aba_isolada().await?;
        let resultado = async {
            aba.navegar(pagina.as_str()).await.map_err(falha)?;
            self.conferir_final(&aba).await?;
            let v = aba
                .avaliar(&format!("({PEDIR_JS})({pedido}, {MAX_CORPO})"))
                .await
                .map_err(falha)?;
            let (Some(status), Some(corpo)) = (v["status"].as_u64(), v["corpo"].as_str()) else {
                return Err(ErroFerramenta::falhou("a página não devolveu a resposta"));
            };
            Ok((status as u16, corpo.to_string()))
        }
        .await;
        let _ = aba.fechar().await;
        resultado
    }
}

/// Faz a ação se a página não pedir confirmação, olhando antes de cada clique e agindo no mesmo
/// elemento que olhou. Elemento que ainda não apareceu é esperado; sem ele, nada é feito.
async fn agir_sem_risco(aba: &Aba, acao: &AcaoPagina) -> Result<(), ErroFerramenta> {
    let (alvo, modo) = match acao {
        AcaoPagina::Clicar {
            seletor,
            texto_visivel,
            ..
        } => (achar(seletor, texto_visivel), "clicar"),
        AcaoPagina::Digitar {
            seletor,
            texto_visivel,
            ..
        } => (achar(seletor, texto_visivel), "digitar"),
        AcaoPagina::Tecla { tecla } if tecla == "Enter" => {
            ("document.activeElement".to_string(), "enter")
        }
        _ => return fazer_acoes(aba, std::slice::from_ref(acao)).await,
    };
    let js = format!(
        "((el) => el && el.getClientRects().length ? ({})(el, '{modo}') : null)({alvo})",
        guarda_js(false)
    );
    match acao {
        AcaoPagina::Clicar {
            vezes,
            espera_ms,
            opcional,
            ..
        } => {
            for k in 0..(*vezes).clamp(1, 100) {
                let pode_faltar = k > 0 || *opcional;
                let Some(el) = olhar_sem_risco(aba, &js, !pode_faltar).await? else {
                    if pode_faltar {
                        break;
                    }
                    return Err(sem_elemento());
                };
                aba.clicar(&el).await.map_err(falha)?;
                tokio::time::sleep(Duration::from_millis((*espera_ms).min(10_000))).await;
            }
        }
        AcaoPagina::Digitar { texto, .. } => {
            let el = olhar_sem_risco(aba, &js, true)
                .await?
                .ok_or_else(sem_elemento)?;
            if let Some(aviso) = aba.digitar_conferindo(&el, texto).await.map_err(falha)? {
                tracing::warn!("observar (digitar): {aviso}");
            }
        }
        _ => {
            olhar_sem_risco(aba, &js, true)
                .await?
                .ok_or_else(sem_elemento)?;
            aba.tecla("Enter").await.map_err(falha)?;
        }
    }
    Ok(())
}

fn sem_elemento() -> ErroFerramenta {
    ErroFerramenta::falhou("não achei na página o elemento da ação")
}

/// O elemento da ação, recusado se a página pede confirmação nele. `None` = não está na página,
/// depois de esperar até 10 s quando `esperar`.
async fn olhar_sem_risco(
    aba: &Aba,
    js: &str,
    esperar: bool,
) -> Result<Option<zylos_browser::cdp::Elemento>, ErroFerramenta> {
    let inicio = Instant::now();
    loop {
        // No meio de uma troca de página não há quem responda: tenta de novo.
        let v = aba.avaliar(js).await.unwrap_or_default();
        if let Some(riscos) = v["riscos"].as_array() {
            if let Some(motivo) = riscos.iter().find_map(Value::as_str) {
                return Err(ErroFerramenta::Negada(format!(
                    "não repito ação de risco sozinho: {motivo}"
                )));
            }
            return Ok(Some(zylos_browser::cdp::Elemento {
                x: v["x"].as_f64().unwrap_or_default(),
                y: v["y"].as_f64().unwrap_or_default(),
                descricao: String::new(),
            }));
        }
        if !esperar || inicio.elapsed() >= Duration::from_secs(10) {
            return Ok(None);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

fn achar(seletor: &str, texto_visivel: &Option<String>) -> String {
    let (sel, texto) = crate::roteiro::alvo(seletor, texto_visivel);
    format!(
        "({ACHAR_JS})({}, {})",
        json!(sel),
        json!(texto.unwrap_or_default())
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn tem_chrome() -> bool {
        zylos_browser::cdp::achar_executavel().is_some()
    }

    async fn servidor(rotas: axum::Router) -> (String, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let endereco = listener.local_addr().expect("endereco");
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, rotas).await;
        });
        (format!("http://{endereco}"), handle)
    }

    fn sessoes() -> Arc<Sessoes> {
        Sessoes::nova(
            Default::default(),
            OpcoesWeb {
                permitir_privados: true,
                ..Default::default()
            },
        )
    }

    #[tokio::test]
    async fn observar_busca_registra_troca() {
        if !tem_chrome() {
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        let app = axum::Router::new()
            .route(
                "/",
                axum::routing::get(|| async {
                    axum::response::Html(
                        r#"<html><body><input id="q"><button id="btn">Buscar</button><script>
                        document.getElementById('btn').addEventListener('click', async () => {
                          const q = document.getElementById('q').value;
                          const r = await fetch('/api/busca?q=' + encodeURIComponent(q));
                          document.body.dataset.resposta = await r.text();
                        });
                        </script></body></html>"#
                            .to_string(),
                    )
                }),
            )
            .route(
                "/api/busca",
                axum::routing::get(|axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>| async move {
                    axum::Json(serde_json::json!({ "q": q.get("q").cloned().unwrap_or_default(), "ok": true }))
                }),
            );
        let (base, handle) = servidor(app).await;
        let s = sessoes();
        let obs = s
            .observar(
                &format!("{base}/"),
                &[
                    AcaoPagina::Digitar {
                        seletor: "#q".to_string(),
                        texto_visivel: None,
                        texto: "rust".to_string(),
                    },
                    AcaoPagina::Clicar {
                        seletor: "#btn".to_string(),
                        texto_visivel: None,
                        vezes: 1,
                        espera_ms: 0,
                        opcional: false,
                    },
                ],
            )
            .await
            .expect("observar");
        assert!(obs
            .trocas
            .iter()
            .any(|t| t.url.contains("/api/busca?q=rust")
                && t.resposta.as_deref().unwrap_or("").contains("rust")));
        s.fechar_navegador_se(|| true).await;
        handle.abort();
    }

    #[tokio::test]
    async fn observar_botao_pagar_e_negada() {
        if !tem_chrome() {
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        let contador = Arc::new(AtomicUsize::new(0));
        let contador_rota = Arc::clone(&contador);
        let app = axum::Router::new()
            .route(
                "/pago",
                axum::routing::get(move || async move {
                    contador_rota.fetch_add(1, Ordering::SeqCst);
                    "ok"
                }),
            )
            .route(
                "/",
                axum::routing::get(|| async {
                    axum::response::Html(
                        r#"<html><body><button id="pagar">Ver mais</button><script>
                            // O primeiro clique só mostra o preço; o segundo pagaria.
                            document.getElementById('pagar').addEventListener('click', (e) => {
                              if (e.target.textContent === 'Pagar') fetch('/pago');
                              e.target.textContent = 'Pagar';
                            });
                            </script></body></html>"#
                            .to_string(),
                    )
                }),
            );
        let (base, handle) = servidor(app).await;
        let s = sessoes();
        let resultado = s
            .observar(
                &format!("{base}/"),
                &[AcaoPagina::Clicar {
                    seletor: "#pagar".to_string(),
                    texto_visivel: None,
                    vezes: 3,
                    espera_ms: 0,
                    opcional: false,
                }],
            )
            .await;
        assert!(matches!(resultado, Err(ErroFerramenta::Negada(_))));
        assert_eq!(contador.load(Ordering::SeqCst), 0);
        s.fechar_navegador_se(|| true).await;
        handle.abort();
    }

    #[tokio::test]
    async fn pedir_na_pagina_usa_cookie_da_visita() {
        if !tem_chrome() {
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        let app = axum::Router::new()
            .route(
                "/",
                axum::routing::get(|| async {
                    (
                        [(axum::http::header::SET_COOKIE, "sessao=abc; Path=/")],
                        axum::response::Html("<html><body>pagina</body></html>"),
                    )
                }),
            )
            .route(
                "/api/dados",
                axum::routing::get(|headers: axum::http::HeaderMap| async move {
                    let tem = headers
                        .get(axum::http::header::COOKIE)
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|c| c.contains("sessao=abc"));
                    if tem {
                        (axum::http::StatusCode::OK, "dados secretos")
                    } else {
                        (axum::http::StatusCode::FORBIDDEN, "sem cookie")
                    }
                }),
            );
        let (base, handle) = servidor(app).await;
        let s = sessoes();
        let (status, corpo) = s
            .pedir_na_pagina(
                &format!("{base}/"),
                &PedidoNaPagina {
                    metodo: "GET".to_string(),
                    url: format!("{base}/api/dados"),
                    cabecalhos: vec![],
                    corpo: None,
                },
            )
            .await
            .expect("pedir_na_pagina");
        assert_eq!(status, 200);
        assert_eq!(corpo, "dados secretos");
        s.fechar_navegador_se(|| true).await;
        handle.abort();
    }

    #[tokio::test]
    async fn observar_recusa_js_sem_navegador() {
        let s = sessoes();
        let resultado = s
            .observar(
                "http://127.0.0.1:1/",
                &[AcaoPagina::Js {
                    codigo: "1+1".to_string(),
                }],
            )
            .await;
        assert!(matches!(
            resultado,
            Err(ErroFerramenta::ArgumentosInvalidos(_))
        ));
    }
}
