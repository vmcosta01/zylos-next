//! Roteiro no navegador de verdade (F25.1a): rolagem infinita, "carregar mais", cookies numa
//! aba isolada e login num perfil persistente. Pula quando não há Chrome, Chromium ou Edge.
#![cfg(feature = "navegador")]

use axum::http::{HeaderMap, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::Router;
use zylos_browser::cdp::{achar_executavel, OpcoesNavegador};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::roteiro::{AcaoPagina, CookieSimples, Roteiro};
use zylos_ferramentas::web::OpcoesWeb;

const LISTA: &str = r#"<html><body style="margin:0"><ul id="l"></ul><button class="mais">mais</button>
<script>
let n = 0;
function add(k) { for (let i = 0; i < k; i++) { const li = document.createElement('li');
  li.className = 'item'; li.style.height = '200px'; li.textContent = 'item ' + (++n);
  document.getElementById('l').appendChild(li); } }
add(5);
// Rolagem infinita: até 20 itens; cada rolagem ao fim traz mais 5.
window.addEventListener('scroll', () => {
  if (n < 20 && window.innerHeight + window.scrollY >= document.body.scrollHeight - 10) add(5);
});
// "Carregar mais": 3 cliques de 2 itens; depois o botão some.
let cliques = 0;
document.querySelector('.mais').onclick = () => { add(2); if (++cliques >= 3) document.querySelector('.mais').remove(); };
</script></body></html>"#;

const LOGIN: &str = r#"<html><body><input id="usuario"><input id="senha" type="password">
<button id="entrar" onclick="if (document.getElementById('usuario').value === 'ana' && document.getElementById('senha').value === 's3nha') { document.cookie = 'sessao=abc; path=/; max-age=3600'; location.href = '/conta'; }">Entrar</button>
</body></html>"#;

async fn servir(uri: Uri, h: HeaderMap) -> Response {
    let logado = h
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| c.contains("sessao=abc"));
    match uri.path() {
        "/lista" => Html(LISTA).into_response(),
        "/login" => Html(LOGIN).into_response(),
        "/conta" if logado => {
            Html("<html><body><h1 id=\"saudacao\">Olá, Ana</h1></body></html>").into_response()
        }
        "/conta" => Html("<html><body><h1>Entrar</h1></body></html>").into_response(),
        _ => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rola_clica_isola_cookies_e_loga_no_perfil() {
    let exe = std::env::var("ZYLOS_CHROME")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(achar_executavel);
    if exe.is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move {
        axum::serve(l, Router::new().fallback(servir))
            .await
            .unwrap()
    });
    let s = Sessoes::nova(
        OpcoesNavegador {
            executavel: exe,
            ..Default::default()
        },
        OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        },
    );

    // Rolagem infinita e "carregar mais".
    let r = Roteiro {
        acoes: vec![
            AcaoPagina::Rolar {
                vezes: 8,
                espera_ms: 150,
            },
            AcaoPagina::Clicar {
                seletor: "button.mais".into(),
                texto_visivel: None,
                vezes: 10,
                espera_ms: 100,
                opcional: false,
            },
        ],
        ..Default::default()
    };
    let html = s
        .html_com_roteiro(&format!("{end}/lista"), &r)
        .await
        .unwrap();
    assert_eq!(
        html.matches("class=\"item\"").count(),
        26,
        "20 da rolagem + 6 dos cliques"
    );

    // Ação obrigatória que falha para tudo.
    let r = Roteiro {
        acoes: vec![AcaoPagina::Clicar {
            seletor: "#nao-existe".into(),
            texto_visivel: None,
            vezes: 1,
            espera_ms: 10,
            opcional: false,
        }],
        ..Default::default()
    };
    let e = s
        .html_com_roteiro(&format!("{end}/lista"), &r)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("ação 1"), "{e}");

    // Cookies numa aba isolada não vazam para a próxima.
    let com = Roteiro {
        cookies: vec![CookieSimples {
            nome: "sessao".into(),
            valor: "abc".into(),
            dominio: None,
            caminho: "/".into(),
        }],
        ..Default::default()
    };
    let conta = format!("{end}/conta");
    assert!(s
        .html_com_roteiro(&conta, &com)
        .await
        .unwrap()
        .contains("Olá, Ana"));
    assert!(!s
        .html_com_roteiro(
            &conta,
            &Roteiro {
                acoes: vec![AcaoPagina::Esperar {
                    seletor: None,
                    ms: Some(10)
                }],
                ..Default::default()
            }
        )
        .await
        .unwrap()
        .contains("Olá"));

    // Login num perfil: senha errada não confirma; a certa guarda a sessão no perfil.
    let d = tempfile::tempdir().unwrap();
    let perfil = d.path().join("loja");
    let passos = |senha: &str| {
        vec![
            AcaoPagina::Digitar {
                seletor: "#usuario".into(),
                texto_visivel: None,
                texto: "ana".into(),
            },
            AcaoPagina::Digitar {
                seletor: "#senha".into(),
                texto_visivel: None,
                texto: senha.into(),
            },
            AcaoPagina::Clicar {
                seletor: "#entrar".into(),
                texto_visivel: None,
                vezes: 1,
                espera_ms: 500,
                opcional: false,
            },
        ]
    };
    let login = format!("{end}/login");
    let e = s
        .entrar(&perfil, &login, &passos("errada"), Some("#saudacao"))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("não se confirmou"), "{e}");
    let (final_, cookies) = s
        .entrar(&perfil, &login, &passos("s3nha"), Some("#saudacao"))
        .await
        .unwrap();
    assert!(final_.ends_with("/conta"), "{final_}");
    assert!(cookies
        .iter()
        .any(|c| c.nome == "sessao" && c.valor == "abc"));
    let r = Roteiro {
        perfil: Some(perfil.clone()),
        ..Default::default()
    };
    assert!(s
        .html_com_roteiro(&conta, &r)
        .await
        .unwrap()
        .contains("Olá, Ana"));
    assert!(s
        .cookies_do_perfil(&perfil)
        .await
        .unwrap()
        .iter()
        .any(|c| c.nome == "sessao"));
    s.fechar_perfil(&perfil).await;
}
