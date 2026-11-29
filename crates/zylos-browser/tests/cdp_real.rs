//! Navegador de verdade. Pula quando não há Chrome, Chromium ou Edge na máquina.

use zylos_browser::cdp::{achar_executavel, Navegador, OpcoesNavegador};

const PAGINA: &str = r#"<html><head><title>Teste</title></head><body>
<h1>Olá</h1>
<label for="nome">Nome</label><input id="nome">
<button onclick="document.title = 'Oi, ' + document.getElementById('nome').value">Enviar</button>
</body></html>"#;

#[tokio::test]
async fn navega_digita_clica_e_captura() {
    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    assert!(!nav.versao().await.unwrap().is_empty());
    let aba = nav.nova_aba().await.unwrap();
    let url = format!("data:text/html;charset=utf-8,{}", urlencoding(PAGINA));
    aba.navegar(&url).await.unwrap();
    assert_eq!(aba.titulo().await.unwrap(), "Teste");
    assert!(aba.html().await.unwrap().contains("<h1>Olá</h1>"));

    let campo = aba.localizar(None, Some("Nome")).await.unwrap();
    aba.digitar(&campo, "Ana", true).await.unwrap();
    let botao = aba.localizar(Some("button"), None).await.unwrap();
    assert!(botao.descricao.contains("Enviar"));
    aba.clicar(&botao).await.unwrap();
    assert_eq!(aba.titulo().await.unwrap(), "Oi, Ana");

    assert!(aba.localizar(Some("#nada"), None).await.is_err());
    assert!(aba.avaliar("throw new Error('x')").await.is_err());
    let png = aba.captura().await.unwrap();
    assert!(png.len() > 100);
    aba.fechar().await.unwrap();
}

fn urlencoding(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}
