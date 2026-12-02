//! F35.9 com navegador de verdade: a pessoa faz o login uma vez, vira skill sem a senha, e a
//! skill repete o login sozinha numa aba nova. Pula quando não há Chrome/Chromium/Edge.

use zylos_browser::cdp::{achar_executavel, Navegador, OpcoesNavegador};
use zylos_browser::gravador::{escrever_skill, ler_passos, reproduzir, Gravador, Passo};
use zylos_egress::varredura::Segredos;

const PAGINA: &str = r#"<html><head><title>Entrar</title></head><body>
<label for="usuario">Usuário</label><input id="usuario">
<label for="senha">Senha</label><input id="senha" type="password">
<button id="entrar" onclick="document.title = (document.getElementById('senha').value === '9-oterces-ixacaba'.split('').reverse().join('') ? 'Bem-vindo, ' : 'Errou, ') + document.getElementById('usuario').value">Entrar</button>
</body></html>"#;

fn url() -> String {
    let c: String = PAGINA
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    format!("data:text/html;charset=utf-8,{c}")
}

#[tokio::test]
async fn grava_o_login_sem_a_senha_e_repete_sozinho() {
    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let aba = nav.nova_aba().await.unwrap();
    aba.navegar(&url()).await.unwrap();

    // A pessoa demonstra (aqui, simulada com mouse e teclado de verdade pelo CDP).
    let g = Gravador::comecar(&aba, Segredos::novo()).await.unwrap();
    let u = aba.localizar(Some("#usuario"), None).await.unwrap();
    aba.digitar(&u, "ana", true).await.unwrap();
    let s = aba.localizar(Some("#senha"), None).await.unwrap();
    aba.digitar(&s, "abacaxi-secreto-9", true).await.unwrap();
    let b = aba.localizar(Some("#entrar"), None).await.unwrap();
    aba.clicar(&b).await.unwrap();
    assert_eq!(aba.titulo().await.unwrap(), "Bem-vindo, ana");
    let passos = g.parar().await;

    assert!(
        matches!(passos.first(), Some(Passo::Abrir { .. })),
        "{passos:?}"
    );
    assert!(passos
        .iter()
        .any(|p| matches!(p, Passo::Digitar { valor: Some(v), .. } if v == "ana")));
    assert!(passos.iter().any(|p| matches!(
        p,
        Passo::Digitar {
            segredo: Some(_),
            valor: None,
            ..
        }
    )));
    assert!(
        matches!(passos.last(), Some(Passo::Clicar { .. })),
        "{passos:?}"
    );

    // A skill não guarda a senha.
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().join("entrar-no-site");
    escrever_skill(&pasta, "entrar-no-site", "Entra no site de teste", &passos).unwrap();
    for arq in ["SKILL.md", "passos.json"] {
        let t = std::fs::read_to_string(pasta.join(arq)).unwrap();
        assert!(!t.contains("abacaxi"), "{arq} guardou a senha");
    }

    // Repete sozinha numa aba nova, com a senha vinda do "cofre".
    let lidos = ler_passos(&pasta).unwrap();
    assert_eq!(lidos, passos);
    let outra = nav.nova_aba().await.unwrap();
    reproduzir(&outra, &lidos, &|nome| {
        (nome == "senha").then(|| "abacaxi-secreto-9".to_string())
    })
    .await
    .unwrap();
    assert_eq!(outra.titulo().await.unwrap(), "Bem-vindo, ana");
    // Sem o segredo, para e diz qual falta.
    let terceira = nav.nova_aba().await.unwrap();
    let e = reproduzir(&terceira, &lidos, &|_| None).await.unwrap_err();
    assert!(e.to_string().contains("senha"), "{e}");
}
