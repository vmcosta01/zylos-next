//! Abre uma página pública com o navegador em modo furtivo (F69.3), num domínio que a pessoa
//! ligou: navegador novo por tentativa, sem perfil da pessoa, a página inteira por um proxy só.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex as Trinco, PoisonError};

use tokio::net::TcpStream;

use super::*;
use crate::furtivo::{
    agente, metadados_agente, tunel_por, versao_do_produto, ProxyFora, Rodizio, VERSAO_PADRAO,
};
use crate::renderizar::{desafio_anti_robo, ERRO_DESAFIO};
use crate::trava_navegador::{Saida as SaidaDeRede, TravaNavegador};

const TENTATIVAS: usize = 3;
/// Quanto esperar o desafio sair sozinho em cada tentativa.
const ESPERA_DESAFIO: Duration = Duration::from_secs(15);
const TEMPO_TOTAL: Duration = Duration::from_secs(80);

/// Versão do Chromium por executável, descoberta uma vez.
static VERSOES: LazyLock<Trinco<HashMap<Option<PathBuf>, u32>>> = LazyLock::new(Trinco::default);

async fn versao_do_navegador(opcoes: &OpcoesNavegador) -> u32 {
    let trancar = || VERSOES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(v) = trancar().get(&opcoes.executavel) {
        return *v;
    }
    let limpo = OpcoesNavegador {
        perfil: None,
        argumentos: Vec::new(),
        ..opcoes.clone()
    };
    let versao = async {
        let nav = Navegador::abrir(&limpo).await.ok()?;
        versao_do_produto(&nav.versao().await.ok()?)
    }
    .await;
    match versao {
        Some(v) => {
            trancar().insert(opcoes.executavel.clone(), v);
            v
        }
        None => VERSAO_PADRAO,
    }
}

/// Toda conexão da página sai por este proxy.
struct PorProxy {
    proxy: ProxyFora,
    falhou: AtomicBool,
}

#[async_trait]
impl SaidaDeRede for PorProxy {
    async fn ligar(&self, _: &str, destino: SocketAddr) -> std::io::Result<TcpStream> {
        tunel_por(&self.proxy, destino)
            .await
            .inspect_err(|_| self.falhou.store(true, Ordering::SeqCst))
    }
}

/// `None` = o desafio não saiu.
async fn tentar(
    opcoes: &OpcoesNavegador,
    web: &OpcoesWeb,
    saida: Option<Arc<PorProxy>>,
    u: &Url,
    espera: Duration,
) -> Result<Option<String>, ErroFerramenta> {
    let versao = versao_do_navegador(opcoes).await;
    // A trava vale com ou sem proxy: é ela que recusa endereço interno.
    let trava = TravaNavegador::iniciar(web.clone(), saida.map(|s| s as Arc<dyn SaidaDeRede>))
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("trava de rede: {e}")))?;
    let mut argumentos = trava.argumentos();
    argumentos.extend([
        "--disable-blink-features=AutomationControlled".to_string(),
        "--lang=pt-BR".to_string(),
        format!("--user-agent={}", agente(versao)),
    ]);
    let nav = Navegador::abrir(&OpcoesNavegador {
        perfil: None,
        argumentos,
        ..opcoes.clone()
    })
    .await
    .map_err(falha)?;
    let aba = nav.nova_aba_isolada().await.map_err(falha)?;
    let lido = async {
        aba.comando(
            "Emulation.setUserAgentOverride",
            json!({
                "userAgent": agente(versao),
                "acceptLanguage": "pt-BR,pt;q=0.9,en;q=0.8",
                "platform": match std::env::consts::OS {
                    "windows" => "Win32",
                    "macos" => "MacIntel",
                    _ => "Linux x86_64",
                },
                "userAgentMetadata": metadados_agente(versao),
            }),
        )
        .await
        .map_err(falha)?;
        aba.navegar(u.as_str()).await.map_err(falha)?;
        let inicio = Instant::now();
        let mut esperou = false;
        loop {
            // O desafio pode levar a outra página: confere a URL a cada olhada.
            let atual = aba.url().await.map_err(falha)?;
            conferir(&atual, web).await?;
            let html = aba.html().await.map_err(falha)?;
            if !desafio_anti_robo(200, &html) {
                if !esperou {
                    return Ok(Some(html));
                }
                // A página de verdade acabou de entrar: dá tempo de ela se montar.
                tokio::time::sleep(Duration::from_millis(500)).await;
                conferir(&aba.url().await.map_err(falha)?, web).await?;
                return aba.html().await.map(Some).map_err(falha);
            }
            if inicio.elapsed() >= espera {
                return Ok(None);
            }
            esperou = true;
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    .await;
    let _ = aba.fechar().await;
    lido
}

/// Página de erro do próprio navegador e endereço interno não são conteúdo do site.
async fn conferir(atual: &str, web: &OpcoesWeb) -> Result<(), ErroFerramenta> {
    let u = Url::parse(atual)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .ok_or_else(|| ErroFerramenta::falhou("o navegador não abriu a página"))?;
    resolver_seguro(&u, web).await.map(|_| ())
}

pub(super) async fn html_furtivo(
    opcoes: &OpcoesNavegador,
    web: &OpcoesWeb,
    rodizio: &Rodizio,
    u: &Url,
) -> Result<String, ErroFerramenta> {
    tokio::time::timeout(
        TEMPO_TOTAL,
        com_espera(opcoes, web, rodizio, u, ESPERA_DESAFIO),
    )
    .await
    .map_err(|_| ErroFerramenta::falhou("o modo furtivo passou do tempo"))?
}

async fn com_espera(
    opcoes: &OpcoesNavegador,
    web: &OpcoesWeb,
    rodizio: &Rodizio,
    u: &Url,
    espera: Duration,
) -> Result<String, ErroFerramenta> {
    let mut ultimo =
        ErroFerramenta::falhou(format!("{ERRO_DESAFIO}; o modo furtivo tentou 3 vezes"));
    for _ in 0..TENTATIVAS {
        let saida = rodizio.escolher(Instant::now()).map(|p| {
            Arc::new(PorProxy {
                proxy: p.clone(),
                falhou: AtomicBool::new(false),
            })
        });
        let lido = tentar(opcoes, web, saida.clone(), u, espera).await;
        let culpa_do_proxy = saida
            .as_ref()
            .is_some_and(|s| s.falhou.load(Ordering::SeqCst));
        if let Some(s) = &saida {
            match &lido {
                Ok(Some(_)) => rodizio.anotar(&s.proxy.nome, true, Instant::now()),
                Err(_) if culpa_do_proxy => rodizio.anotar(&s.proxy.nome, false, Instant::now()),
                _ => {}
            }
        }
        match lido {
            Ok(Some(html)) => return Ok(html),
            Ok(None) => {}
            Err(e) if culpa_do_proxy && !matches!(e, ErroFerramenta::Negada(_)) => ultimo = e,
            Err(e) => return Err(e),
        }
    }
    Err(ultimo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    async fn servidor(html: &'static str) -> (Url, Arc<AtomicUsize>) {
        let visitas = Arc::new(AtomicUsize::new(0));
        let conta = visitas.clone();
        let app = axum::Router::new().route(
            "/",
            axum::routing::get(move || {
                conta.fetch_add(1, Ordering::SeqCst);
                async move { axum::response::Html(html) }
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let u = Url::parse(&format!("http://{}/", l.local_addr().unwrap())).unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (u, visitas)
    }

    /// `None` sem Chrome na máquina.
    async fn ler(u: &Url, permitir_privados: bool) -> Option<Result<String, ErroFerramenta>> {
        let executavel = std::env::var_os("ZYLOS_CHROME")
            .map(PathBuf::from)
            .or_else(zylos_browser::cdp::achar_executavel);
        if executavel.is_none() {
            eprintln!("sem Chrome: teste pulado");
            return None;
        }
        let opcoes = OpcoesNavegador {
            executavel,
            ..Default::default()
        };
        let web = OpcoesWeb {
            permitir_privados,
            ..Default::default()
        };
        let espera = Duration::from_secs(4);
        Some(com_espera(&opcoes, &web, &Rodizio::novo(Vec::new()), u, espera).await)
    }

    #[tokio::test]
    async fn parece_um_navegador_comum() {
        let (u, _) = servidor(
            "<body><p id=a></p><script>document.getElementById('a').textContent = \
             'webdriver=' + navigator.webdriver + ' ua=' + navigator.userAgent</script></body>",
        )
        .await;
        let Some(r) = ler(&u, true).await else { return };
        let html = r.unwrap();
        assert!(html.contains("webdriver=false"), "{html}");
        assert!(
            html.contains("Chrome/") && !html.contains("Headless"),
            "{html}"
        );
    }

    #[tokio::test]
    async fn espera_o_desafio_sair_sozinho() {
        let (u, visitas) = servidor(
            "<body><p id=a>Just a moment...</p><script>setTimeout(() => \
             document.getElementById('a').textContent = 'conteúdo final', 1500)</script></body>",
        )
        .await;
        let Some(r) = ler(&u, true).await else { return };
        // O texto do desafio não pode estar no próprio script do teste.
        assert!(r.unwrap().contains(">conteúdo final<"));
        assert_eq!(visitas.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn desafio_que_nao_sai_da_erro_depois_de_tres() {
        let (u, visitas) = servidor("<body>Just a moment...</body>").await;
        let Some(r) = ler(&u, true).await else { return };
        assert!(r.unwrap_err().to_string().contains("tentou 3 vezes"));
        assert_eq!(visitas.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn endereco_interno_nao_e_alcancado() {
        let (u, visitas) = servidor("<body>segredo</body>").await;
        let Some(r) = ler(&u, false).await else {
            return;
        };
        assert!(r.is_err());
        assert_eq!(visitas.load(Ordering::SeqCst), 0);
    }
}
