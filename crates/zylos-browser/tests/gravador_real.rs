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
    url_de(PAGINA)
}

fn url_de(pagina: &str) -> String {
    let c: String = pagina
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

/// F65.13: cinco páginas em que o seletor gravado não serve mais; cada passo acha o elemento
/// por outro caminho e só termina pela condição dele.
#[tokio::test]
async fn seletor_trocado_termina_pela_condicao() {
    use std::time::Duration;
    use zylos_browser::gravador::{reproduzir_aprendendo, Condicao};

    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let pasta = std::env::temp_dir().join(format!("zylos-f6513-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let pasta_txt = pasta.display().to_string();
    let clicar = |sel: &str, alts: &[&str], rotulo: &str, ate: Condicao| Passo::Clicar {
        seletor: sel.into(),
        rotulo: rotulo.into(),
        alternativos: alts.iter().map(|s| s.to_string()).collect(),
        ate: Some(ate),
    };
    let casos: Vec<(&str, Passo, Option<&str>)> = vec![
        // 1. O id mudou; o data-testid gravado como alternativo acha o botão.
        (
            r#"<button id="novo" data-testid="enviar" onclick="document.body.insertAdjacentHTML('beforeend','<p>Enviado</p>')">Enviar</button>"#,
            clicar(
                "#antigo",
                &["button[data-testid=\"enviar\"]"],
                "Enviar",
                Condicao::Texto {
                    texto: "Enviado".into(),
                },
            ),
            Some("button[data-testid=\"enviar\"]"),
        ),
        // 2. O seletor antigo agora pega um botão que não faz nada: a condição não vem e o
        //    alternativo assume.
        (
            r#"<button id="b">Enfeite</button><button name="pagar" onclick="document.title='pago'; document.body.insertAdjacentHTML('beforeend','<p>Pagamento feito</p>')">Pagar</button>"#,
            clicar(
                "#b",
                &["button[name=\"pagar\"]"],
                "Pagar",
                Condicao::Texto {
                    texto: "Pagamento feito".into(),
                },
            ),
            Some("button[name=\"pagar\"]"),
        ),
        // 3. Campo sem o id antigo: acha pelo name, termina com o valor no campo.
        (
            r#"<input name="cidade">"#,
            Passo::Digitar {
                seletor: "#cidade".into(),
                rotulo: "Cidade".into(),
                alternativos: vec!["input[name=\"cidade\"]".into()],
                ate: None,
                valor: Some("Recife".into()),
                segredo: None,
            },
            Some("input[name=\"cidade\"]"),
        ),
        // 4. Nenhum seletor serve; acha pelo rótulo e termina pelo endereço (servida por
        //    HTTP local: em `data:` o Chrome não muda o endereço).
        (
            "http",
            clicar(
                "#seguir",
                &["a.seguir"],
                "Continuar",
                Condicao::Endereco {
                    contem: "/pronto".into(),
                },
            ),
            None,
        ),
        // 5. Download: termina quando o arquivo aparece na pasta.
        (
            r#"<a id="baixar2" download="nota.txt" href="data:text/plain,ola">Baixar nota</a>"#,
            clicar(
                "#baixar",
                &["a#baixar2"],
                "Baixar nota",
                Condicao::Download {
                    pasta: pasta_txt.clone(),
                    extensao: "txt".into(),
                },
            ),
            Some("a#baixar2"),
        ),
    ];
    for (i, (corpo, passo, aprendido)) in casos.into_iter().enumerate() {
        let aba = nav.nova_aba().await.unwrap();
        if corpo == "http" {
            let url =
                servir_uma_pagina("<html><body><a href=\"/pronto\">Continuar</a></body></html>")
                    .await;
            let mut passos = vec![Passo::Abrir { url }, passo];
            reproduzir_aprendendo(&aba, &mut passos, &|_| None, Duration::from_secs(3))
                .await
                .unwrap_or_else(|e| panic!("página {}: {e}", i + 1));
            continue;
        }
        let html = format!("<html><body>{corpo}</body></html>");
        let c: String = html
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect();
        let mut passos = vec![
            Passo::Abrir {
                url: format!("data:text/html;charset=utf-8,{c}"),
            },
            passo,
        ];
        reproduzir_aprendendo(&aba, &mut passos, &|_| None, Duration::from_secs(3))
            .await
            .unwrap_or_else(|e| panic!("página {}: {e}", i + 1));
        if let Some(esperado) = aprendido {
            let (Passo::Clicar { seletor, .. } | Passo::Digitar { seletor, .. }) = &passos[1]
            else {
                panic!("{:?}", passos[1]);
            };
            assert_eq!(seletor, esperado, "página {}", i + 1);
        }
    }
    let _ = std::fs::remove_dir_all(&pasta);
}

/// Servidor HTTP mínimo em 127.0.0.1 que devolve `html` para qualquer caminho.
async fn servir_uma_pagina(html: &'static str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf).await;
            let r = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{html}",
                html.len()
            );
            let _ = s.write_all(r.as_bytes()).await;
        }
    });
    url
}

/// 288: o formulário com lista de opções repete, com a mesma escolha ou com outra.
#[tokio::test]
async fn lista_de_opcoes_grava_o_texto_e_repete() {
    use zylos_browser::gravador::{campos_da_rotina, trocar_valor};

    if achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let pagina = r#"<html><head><title>x</title></head><body>
<label>Estado <select name="uf" onchange="document.title = 'UF ' + this.value">
<option value="">Escolha</option><option value="32">Espírito Santo</option>
<option value="33">Rio de Janeiro</option></select></label></body></html>"#;
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await.unwrap();
    let aba = nav.nova_aba().await.unwrap();
    aba.navegar(&url_de(pagina)).await.unwrap();
    let g = Gravador::comecar(&aba, Segredos::novo()).await.unwrap();
    let uf = aba.localizar(Some("select"), None).await.unwrap();
    let e = aba.digitar(&uf, "Narnia", true).await.unwrap_err();
    assert!(e.to_string().contains("não tem essa opção"), "{e}");
    aba.digitar(&uf, "Espírito Santo", true).await.unwrap();
    assert_eq!(aba.titulo().await.unwrap(), "UF 32");
    let mut passos = g.parar().await;
    assert!(
        passos.iter().any(|p| matches!(
            p,
            Passo::Digitar { valor: Some(v), .. } if v == "Espírito Santo"
        )),
        "{passos:?}"
    );
    assert_eq!(campos_da_rotina(&passos), ["Estado"]);

    for (escolha, titulo) in [
        (None, "UF 32"),
        (Some("rio de janeiro"), "UF 33"),
        // Rotina gravada antes guardava o valor, e não o texto.
        (Some("32"), "UF 32"),
    ] {
        if let Some(escolha) = escolha {
            trocar_valor(&mut passos, "estado", escolha).unwrap();
        }
        let outra = nav.nova_aba().await.unwrap();
        reproduzir(&outra, &passos, &|_| None).await.unwrap();
        assert_eq!(outra.titulo().await.unwrap(), titulo, "{escolha:?}");
    }

    // A página que desfaz a escolha rende um aviso.
    let teimosa = pagina.replace("document.title = 'UF ' + this.value", "this.value = ''");
    let aba = nav.nova_aba().await.unwrap();
    for (pagina, avisa) in [(pagina, false), (teimosa.as_str(), true)] {
        aba.navegar(&url_de(pagina)).await.unwrap();
        let uf = aba.localizar(Some("select"), None).await.unwrap();
        let aviso = aba.digitar_conferindo(&uf, "Espírito Santo").await.unwrap();
        assert_eq!(aviso.is_some(), avisa, "{aviso:?}");
    }
}
