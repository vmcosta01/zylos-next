use std::sync::Mutex;

use super::*;
use crate::web::OpcoesWeb;

#[test]
fn so_o_dono_da_pagina() {
    let dono = |h: &str| dominio_da_pagina(h);
    assert_eq!(dono("login.exemplo.com").as_deref(), Some("exemplo.com"));
    assert_eq!(dono("www.banco.com.br").as_deref(), Some("banco.com.br"));
    // Página de quem hospeda: o código da hospedagem não vai para ela.
    assert_eq!(
        dono("alguem.hospedagem.com").as_deref(),
        Some("alguem.hospedagem.com")
    );
    assert_eq!(dono("login.com.br").as_deref(), Some("login.com.br"));
    for sufixo in ["com.br", "co.uk", "localhost"] {
        assert_eq!(dono(sufixo), None, "{sufixo}");
    }
    assert!(mesmo_site("exemplo.com", "nao-responda@exemplo.com"));
    assert!(mesmo_site("exemplo.com", "a@mail.exemplo.com"));
    for outro in [
        "a@malexemplo.com",
        "a@exemplo.com.br",
        "a@outro.com",
        "exemplo.com",
    ] {
        assert!(!mesmo_site("exemplo.com", outro), "{outro}");
    }
    assert!(!mesmo_site("alguem.hospedagem.com", "a@hospedagem.com"));
}

#[test]
fn o_nome_do_remetente_nao_conta() {
    assert_eq!(
        endereco("Banco <seguranca@banco.com.br> <A@Outro.com>").as_deref(),
        Some("a@outro.com")
    );
    assert_eq!(endereco("a@b.com").as_deref(), Some("a@b.com"));
    assert_eq!(endereco("a@b.com@c.com"), None);
    assert_eq!(endereco("sem endereço"), None);
}

#[test]
fn acha_o_codigo_e_nao_outro_numero() {
    let acha = |t: &str| codigo_em(t);
    for (texto, codigo) in [
        ("Seu código de verificação é 482913.", "482913"),
        ("G-482913 is your verification code", "482913"),
        ("Your code: 482 913", "482913"),
        ("Código\n\n4829\n\nVale por 10 minutos. © 2026", "4829"),
        ("482-913 é a sua senha de uso único", "482913"),
    ] {
        assert_eq!(acha(texto).as_deref(), Some(codigo), "{texto}");
    }
    for texto in [
        "Pedido 482913 enviado",
        "Sua conta de R$ 1234,56 venceu",
        "Ligue para 3333-4444-5555 e peça o código",
        "Código 1111 ou 2222? 1111x",
        "O código está em https://exemplo.com/482913",
    ] {
        let r = acha(texto);
        assert!(
            r.is_none() || (texto.starts_with("Código 1111") && r.as_deref() == Some("1111")),
            "{texto}: {r:?}"
        );
    }
}

#[test]
fn esconde_em_qualquer_forma() {
    let c = vec!["482913".to_string()];
    assert_eq!(
        esconder(
            "a 482913 b 482 913 c 482-913 d 4\n8\n2\n9\n1\n3 é 482 91",
            &c
        ),
        "a [código] b [código] c [código] d [código] é 482 91"
    );
    let mut v = json!({"url": "https://x.com/?c=482913", "l": ["482913"]});
    esconder_json(&mut v, &c);
    assert!(!v.to_string().contains("482913"));
}

struct Falso(Vec<(&'static str, i64, &'static str)>);

#[async_trait]
impl Correio for Falso {
    async fn recentes(&self, _: &str) -> Result<Vec<Email>, String> {
        Ok(self
            .0
            .iter()
            .map(|(de, minutos, texto)| Email {
                remetente: de.to_string(),
                em: Utc::now() - chrono::Duration::minutes(*minutos),
                texto: texto.to_string(),
            })
            .collect())
    }
}

/// Responde sempre o mesmo e guarda o que foi perguntado.
struct Pessoa(bool, Mutex<Vec<String>>);

#[async_trait]
impl Perguntador for Pessoa {
    async fn perguntar(&self, p: PedidoElicitacao) -> RespostaElicitacao {
        self.1.lock().unwrap().push(format!("{p:?}"));
        RespostaElicitacao::Aceitou(json!({"preencher": self.0}))
    }
}

/// O caminho inteiro, com navegador de verdade e uma página local que mostra o que recebeu.
/// Pula sem Chrome.
#[tokio::test]
async fn preenche_so_com_o_sim_e_o_codigo_nao_aparece() {
    if zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let _um = crate::navegador::UM_CHROME.lock().await;
    let app = axum::Router::new().route(
        "/",
        axum::routing::get(|| async {
            axum::response::Html(
                r#"<title>Entrar</title><main><p>Digite o código</p><input id="c"><input id="curto" maxlength="1">
<iframe id="q" srcdoc="<input autofocus>"></iframe>
<p id="eco"></p><script>c.oninput = () => { eco.innerText = 'recebi ' + c.value; }</script></main>"#,
            )
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let s = Sessoes::nova(
        Default::default(),
        OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        },
    );
    let fs = super::super::ferramentas(s.clone());
    let ctx = Contexto {
        id_execucao: "e1".into(),
        ..Default::default()
    };
    let usar = |nome: &str, a: Value| {
        let f = fs.iter().find(|f| f.perfil().nome == nome).unwrap().clone();
        let ctx = ctx.clone();
        async move { f.executar(a, &ctx).await }
    };
    usar("navegador.abrir", json!({"url": end})).await.unwrap();
    let campo = json!({"seletor": "#c"});
    let certo = "Seu código é 482913";
    let pessoa = |sim| Pessoa(sim, Mutex::default());
    let tentar = |correio: Falso, p: Pessoa| {
        let (s, ctx, campo) = (s.clone(), ctx.clone(), campo.clone());
        async move {
            let r = s
                .preencher_codigo_com("e1", &campo, &ctx, &correio, &p)
                .await
                .unwrap();
            let perguntas = p.1.into_inner().unwrap();
            (texto_de(&r), perguntas)
        }
    };

    // Outro remetente e e-mail velho: nem pergunta.
    for ruim in [
        ("codigo@outro.com", 1, certo),
        ("codigo@127.0.0.1", 11, certo),
    ] {
        let (r, perguntas) = tentar(Falso(vec![ruim]), pessoa(true)).await;
        assert_eq!((r.as_str(), perguntas.len()), (NAO_ACHEI, 0));
    }
    let bom = || Falso(vec![("codigo@127.0.0.1", 1, certo)]);
    let (r, perguntas) = tentar(bom(), pessoa(false)).await;
    assert!(r.contains("não autorizou"), "{r}");
    assert!(perguntas[0].contains("site 127.0.0.1") && perguntas[0].contains("codigo@127.0.0.1"));
    let lido = texto_de(&usar("navegador.ler", json!({})).await.unwrap());
    assert!(!lido.contains("recebi"), "{lido}");

    // Campo de um dígito e quadro dentro da página não recebem o código.
    for outro in ["#curto", "#q"] {
        let campo = json!({"seletor": outro});
        let p = pessoa(true);
        let r = s
            .preencher_codigo_com("e1", &campo, &ctx, &bom(), &p)
            .await
            .unwrap();
        assert!(texto_de(&r).starts_with("Não preenchi"), "{outro}: {r:?}");
    }
    let (r, perguntas) = tentar(bom(), pessoa(true)).await;
    assert!(r.starts_with("Preenchido"), "{r}");
    let lido = usar("navegador.ler", json!({})).await.unwrap();
    assert!(texto_de(&lido).contains("recebi [código]"), "{lido:?}");
    let retrato = usar("navegador.retrato", json!({})).await.unwrap();
    let captura = usar("navegador.captura", json!({})).await;
    assert!(captura.is_err());
    for visto in [
        r,
        perguntas.join(""),
        format!("{lido:?}"),
        format!("{retrato:?}"),
        format!("{captura:?}"),
    ] {
        assert!(!visto.contains("482913"), "{visto}");
    }
    usar("navegador.fechar", json!({})).await.unwrap();
}
