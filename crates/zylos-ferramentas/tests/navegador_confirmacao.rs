//! F65.14: a página decide quando pedir confirmação. Campo de cartão ou senha, botão de pagar,
//! excluir ou publicar (português e inglês) e envio de formulário com esses campos pedem
//! aprovação, mesmo que `navegador.clicar` não seja uma ação arriscada. Pula sem Chrome.
#![cfg(feature = "navegador")]

use axum::response::Html;
use axum::Router;
use serde_json::{json, Value};
use zylos_browser::cdp::{achar_executavel, OpcoesNavegador};
use zylos_ferramentas::navegador::{ferramentas, Sessoes};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Cancelamento, Contexto};

const LOJA: &str = r##"<html><body>
<form id="f">
  <label for="nome">Nome</label><input id="nome">
  <label for="num">Número do cartão</label><input id="num">
  <input id="cvc" autocomplete="cc-csc">
  <button id="enviar">Continuar</button>
  <div id="seguir" onclick="void 0">Seguir</div>
</form>
<input id="cc-num" name="x">
<label>CVV do cartão <input id="implicito"></label>
<input id="otp" autocomplete="one-time-code">
<input id="venc" placeholder="MM/AA">
<button class="btn-delete" id="lixo"></button>
<button id="amz">Place your order</button>
<input id="busca" placeholder="Buscar produto">
<input id="pw" type="password">
<button id="pagar">Pagar agora</button>
<button id="pay">Pay now</button>
<a id="excluir" href="#">Excluir conta</a>
<button id="del" aria-label="Delete repository">🗑</button>
<button id="pub">Publicar</button>
<button id="post">Post</button>
<button id="ver">Ver detalhes</button>
<button id="filtro" type="button">Filtrar</button>
</body></html>"##;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pagina_de_teste_pede_confirmacao_pelo_campo() {
    let exe = std::env::var("ZYLOS_CHROME")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(achar_executavel);
    if exe.is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}/", l.local_addr().unwrap().port());
    tokio::spawn(async move {
        axum::serve(l, Router::new().fallback(|| async { Html(LOJA) }))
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
    let fs = ferramentas(s);
    let f = |n: &str| {
        fs.iter()
            .find(|f| f.perfil().nome == format!("navegador.{n}"))
            .unwrap()
            .clone()
    };
    let ctx = Contexto {
        id_execucao: "ex-6514".into(),
        ..Default::default()
    };
    f("abrir")
        .executar(json!({"url": end}), &ctx)
        .await
        .unwrap();
    let c = Cancelamento::new();
    let pede = |n: &'static str, a: Value| {
        let t = f(n);
        let c = c.clone();
        async move { t.aprovacao_pelo_alvo_na_execucao("ex-6514", &a, &c).await }
    };

    // Pedem confirmação.
    for (acao, a, trecho) in [
        (
            "digitar",
            json!({"seletor": "#num", "texto": "4111"}),
            "cartão",
        ),
        (
            "digitar",
            json!({"seletor": "#cvc", "texto": "123"}),
            "cartão",
        ),
        ("digitar", json!({"seletor": "#pw", "texto": "x"}), "senha"),
        ("clicar", json!({"seletor": "#pagar"}), "Pagar agora"),
        ("clicar", json!({"texto_visivel": "Pay now"}), "Pay now"),
        ("clicar", json!({"seletor": "#excluir"}), "Excluir conta"),
        ("clicar", json!({"seletor": "#del"}), "Delete repository"),
        ("clicar", json!({"seletor": "#pub"}), "Publicar"),
        ("clicar", json!({"seletor": "#post"}), "Post"),
        (
            "clicar",
            json!({"seletor": "#enviar"}),
            "formulário com campo de cartão",
        ),
        (
            "digitar",
            json!({"seletor": "#implicito", "texto": "1"}),
            "cartão",
        ),
        (
            "digitar",
            json!({"seletor": "#otp", "texto": "1"}),
            "verificação",
        ),
        (
            "digitar",
            json!({"seletor": "#venc", "texto": "1"}),
            "cartão",
        ),
        (
            "digitar",
            json!({"seletor": "#cc-num", "texto": "1"}),
            "cartão",
        ),
        ("clicar", json!({"seletor": "#lixo"}), "botão"),
        ("clicar", json!({"seletor": "#amz"}), "Place your order"),
        (
            "clicar",
            json!({"seletor": "#seguir"}),
            "formulário com campo de cartão",
        ),
    ] {
        let m = pede(acao, a.clone()).await;
        assert!(
            m.as_deref().is_some_and(|m| m.contains(trecho)),
            "{acao} {a}: {m:?}"
        );
    }
    // Enter dentro do formulário do cartão também.
    let nome = json!({"seletor": "#nome", "texto": "Ana"});
    assert_eq!(pede("digitar", nome.clone()).await, None);
    f("digitar").executar(nome, &ctx).await.unwrap();
    let m = pede("tecla", json!({"tecla": "Enter"})).await;
    assert!(m.is_some_and(|m| m.contains("formulário")));

    // Não pedem.
    for (acao, a) in [
        ("digitar", json!({"seletor": "#busca", "texto": "meia"})),
        ("clicar", json!({"seletor": "#ver"})),
        ("clicar", json!({"seletor": "#filtro"})),
        ("clicar", json!({"seletor": "#nao-existe"})),
    ] {
        assert_eq!(pede(acao, a.clone()).await, None, "{acao} {a}");
    }
    // F78.7: só o que vai em campo de senha, cartão ou código é escondido da execução gravada.
    for (seletor, secreto) in [
        ("#pw", true),
        ("#num", true),
        ("#otp", true),
        ("#busca", false),
    ] {
        let a = json!({"seletor": seletor, "texto": "segredo"});
        let v = f("digitar").valor_secreto("ex-6514", &a).await;
        assert_eq!(v.as_deref(), secreto.then_some("segredo"), "{seletor}");
    }
    assert_eq!(
        f("clicar")
            .valor_secreto("ex-6514", &json!({"seletor": "#pagar"}))
            .await,
        None
    );
    // Escondido, o valor não volta a ser digitado como se fosse a senha.
    let a = json!({"seletor": "#pw", "texto": zylos_ferramentas::VALOR_ESCONDIDO});
    assert!(f("digitar").executar(a, &ctx).await.is_err());
}
