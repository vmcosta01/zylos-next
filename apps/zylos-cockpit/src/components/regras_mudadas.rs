use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Regras do bot que ficaram mais soltas, trazidas na recusa 422 do envio.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct RegrasMudadas {
    pub bot: String,
    pub projeto: Option<String>,
    pub mudancas: Vec<String>,
    pub hash: String,
}

/// Lê as regras mudadas do corpo JSON da recusa; `None` se não houver.
pub fn ler(corpo: &str) -> Option<RegrasMudadas> {
    serde_json::from_str::<serde_json::Value>(corpo)
        .ok()
        .and_then(|v| v.get("regras_mudadas").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
}

/// Corpo do pedido de aceite.
#[derive(Serialize)]
struct PedirAceite<'a> {
    bot: &'a str,
    projeto: Option<&'a str>,
    hash: &'a str,
}

/// Resposta do aceite.
#[derive(Deserialize)]
struct RespAceite {
    aceito: bool,
}

/// Botão de dois cliques: o primeiro arma por 8 s, o segundo aceita.
#[component]
pub fn BotaoAceitarRegras(
    regras: RegrasMudadas,
    aceitou: Callback<()>,
    falhou: Callback<String>,
) -> impl IntoView {
    let armado = RwSignal::new(false);
    let enviando = RwSignal::new(false);
    let regras = StoredValue::new(regras);
    let on_click = move |_| {
        if enviando.get_untracked() {
            return;
        }
        if !armado.get_untracked() {
            armado.set(true);
            gloo_timers::callback::Timeout::new(8_000, move || {
                armado.try_set(false);
            })
            .forget();
            return;
        }
        armado.set(false);
        enviando.set(true);
        let regras = regras.get_value();
        leptos::task::spawn_local(async move {
            let resultado =
                crate::gateway_http::post_json_detalhado::<PedirAceite<'_>, RespAceite>(
                    "/api/v1/ganchos/regras/aceitar",
                    &PedirAceite {
                        bot: &regras.bot,
                        projeto: regras.projeto.as_deref(),
                        hash: &regras.hash,
                    },
                )
                .await;
            enviando.try_set(false);
            match resultado {
                Ok(r) if r.aceito => aceitou.run(()),
                Ok(_) => falhou.run(
                    crate::t!(
                        "o gateway não confirmou o aceite",
                        "the gateway did not confirm the acceptance"
                    )
                    .to_string(),
                ),
                Err(e) => falhou.run(e),
            }
        });
    };
    view! {
        <button
            class="chat2-link"
            data-teste="aceitar-regras"
            disabled=move || enviando.get()
            on:click=on_click
        >
            {move || if armado.get() {
                crate::t!("Confirmar: fui eu que mudei", "Confirm: I made this change")
            } else {
                crate::t!("Aceitar a mudança", "Accept the change")
            }}
        </button>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ler_regras_mudadas() {
        let casos: &[(&str, Option<RegrasMudadas>)] = &[
            (
                r#"{"detail":"regras mais soltas","regras_mudadas":{"bot":"bot1","projeto":"proj","mudancas":["regra a"],"hash":"h1"}}"#,
                Some(RegrasMudadas {
                    bot: "bot1".to_string(),
                    projeto: Some("proj".to_string()),
                    mudancas: vec!["regra a".to_string()],
                    hash: "h1".to_string(),
                }),
            ),
            (
                r#"{"detail":"regras mais soltas","regras_mudadas":{"bot":"bot1","projeto":null,"mudancas":[],"hash":"h2"}}"#,
                Some(RegrasMudadas {
                    bot: "bot1".to_string(),
                    projeto: None,
                    mudancas: Vec::new(),
                    hash: "h2".to_string(),
                }),
            ),
            (r#"{"detail":"outro"}"#, None),
            (r#"{"regras_mudadas":{"bot":"bot1"}}"#, None),
            ("não é json", None),
        ];
        for (corpo, esperado) in casos {
            assert_eq!(ler(corpo), *esperado, "corpo: {corpo}");
        }
    }
}
