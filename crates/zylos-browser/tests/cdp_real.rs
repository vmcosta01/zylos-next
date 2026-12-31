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

/// F78.7: a página embaralha só a primeira digitação; outra sempre perde letra; a terceira é um
/// CPF que o site formata.
const PAGINA_TEIMOSA: &str = r#"<html><body>
<input id="uma" type="password" oninput="if (!window.ja && this.value) { window.ja = 1; this.value = 'terces'; }">
<input id="sempre" oninput="this.value = this.value.slice(0, 4)">
<input id="cpf" oninput="this.value = this.value.replace(/^(\d{3})(\d{3})(\d{3})(\d{2})$/, '$1.$2.$3-$4')">
</body></html>"#;

#[tokio::test]
async fn rele_o_campo_e_redigita_uma_vez() {
    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let aba = nav.nova_aba().await.unwrap();
    let url = format!(
        "data:text/html;charset=utf-8,{}",
        urlencoding(PAGINA_TEIMOSA)
    );
    aba.navegar(&url).await.unwrap();
    let mut avisos = Vec::new();
    for (campo, texto) in [
        ("#uma", "secret"),
        ("#sempre", "abcdef"),
        ("#cpf", "52998224725"),
    ] {
        let el = aba.localizar(Some(campo), None).await.unwrap();
        avisos.push(aba.digitar_conferindo(&el, texto).await.unwrap().unwrap());
    }
    assert!(avisos[0].contains("agora conferem"), "{}", avisos[0]);
    assert!(avisos[1].starts_with("ATENÇÃO"), "{}", avisos[1]);
    assert!(avisos[2].contains("formatou"), "{}", avisos[2]);
    let senha = aba.avaliar("document.getElementById('uma').value").await;
    assert_eq!(senha.unwrap(), "secret");
    aba.fechar().await.unwrap();
}

const PAGINA_CAMPOS: &str = r##"<html><body>
<a id="link" href="#x">Search</a>
<input id="fixo" value="1" readonly>
<input id="texto">
<textarea id="area"></textarea>
<div id="editavel" contenteditable="true">&nbsp;</div>
</body></html>"##;

/// Aceite de 23/12 (F78.7): digitar num link dizia "Digitei 32 caracteres em a Search".
#[tokio::test]
async fn digitar_fora_de_campo_da_erro() {
    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let aba = nav.nova_aba().await.unwrap();
    let url = format!(
        "data:text/html;charset=utf-8,{}",
        urlencoding(PAGINA_CAMPOS)
    );
    aba.navegar(&url).await.unwrap();
    for alvo in ["#link", "#fixo"] {
        let el = aba.localizar(Some(alvo), None).await.unwrap();
        let erro = aba.digitar_conferindo(&el, "Ana").await.unwrap_err();
        assert!(
            erro.to_string().contains("não é um campo"),
            "{alvo}: {erro}"
        );
    }
    for (alvo, ler) in [
        ("#texto", "value"),
        ("#area", "value"),
        ("#editavel", "textContent"),
    ] {
        let el = aba.localizar(Some(alvo), None).await.unwrap();
        aba.digitar_conferindo(&el, "Ana").await.unwrap();
        let js = format!("document.querySelector('{alvo}').{ler}.trim()");
        assert_eq!(aba.avaliar(&js).await.unwrap(), "Ana", "{alvo}");
    }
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
