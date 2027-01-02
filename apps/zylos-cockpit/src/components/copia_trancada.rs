//! F110.1 e F110.2, no cartão da cópia de segurança (Preferências): trancar as cópias com um
//! código de recuperação e avisar quando uma cópia saiu com defeito.
//!
//! O código aparece uma vez só. A tranca só liga depois que a pessoa digita de volta a última
//! parte dele, para ninguém ficar com cópias trancadas e sem o código.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

/// O que `GET /api/v1/ajustes` conta das cópias.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Situacao {
    /// A data da última cópia reprovada, se ela é mais nova que a última boa (RFC 3339).
    #[serde(default)]
    pub copia_com_defeito: Option<String>,
    #[serde(default)]
    pub copia_trancada: bool,
    /// A chave das cópias existe e não pôde ser lida.
    #[serde(default)]
    pub copia_erro: Option<String>,
}

#[derive(Deserialize)]
struct Novo {
    codigo: String,
}

/// A última parte do código, que a pessoa digita de volta. Maiúscula e espaço não contam.
fn confere(codigo: &str, digitado: &str) -> bool {
    let fim = codigo.rsplit('-').next().unwrap_or_default();
    !fim.is_empty() && digitado.trim().eq_ignore_ascii_case(fim)
}

#[component]
pub fn CopiaTrancada(situacao: RwSignal<Situacao>) -> impl IntoView {
    let codigo = RwSignal::new(None::<String>);
    let digitado = RwSignal::new(String::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);

    // Fechar a tela no meio do pedido derruba os sinais: depois do `await`, só `try_`.
    let gerar = move |_| {
        ocupado.set(true);
        erro.set(None);
        digitado.set(String::new());
        leptos::task::spawn_local(async move {
            let r = crate::gateway_http::post_json_detalhado::<_, Novo>(
                "/api/v1/sistema/copia/codigo",
                &json!({}),
            )
            .await;
            match r {
                Ok(n) => {
                    codigo.try_set(Some(n.codigo));
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };
    let trancar = move |_| {
        let Some(c) = codigo.get_untracked() else {
            return;
        };
        ocupado.set(true);
        erro.set(None);
        leptos::task::spawn_local(async move {
            let r = crate::gateway_http::post_json_detalhado::<_, Value>(
                "/api/v1/sistema/copia/trancar",
                &json!({ "codigo": c }),
            )
            .await;
            match r {
                Ok(_) => {
                    codigo.try_set(None);
                    situacao.try_update(|s| s.copia_trancada = true);
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        {move || situacao.get().copia_com_defeito.map(|d| view! {
            <p class="error-banner" role="alert" data-teste="copia-com-defeito">{crate::tf!(
                "A cópia de {} saiu com defeito e não vale. As cópias boas anteriores continuam guardadas, e o zylos vai tentar de novo.",
                "The backup from {} came out damaged and does not count. Earlier good backups are kept, and zylos will try again.",
                super::ajustes_automaticos::data_local(&d)
            )}</p>
        })}
        {move || situacao.get().copia_erro.map(|e| view! {
            <p class="error-banner" role="alert" data-teste="copia-erro">{crate::tf!(
                "Não consigo ler a chave das cópias, e por isso nenhuma cópia nova é feita: {}",
                "The backup key cannot be read, so no new backup is made: {}",
                e
            )}</p>
        })}
        {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
        {move || match codigo.get() {
            Some(c) => {
                let (c1, c2) = (c.clone(), c.clone());
                view! {
                    <div data-teste="copia-codigo-passo" style="display:flex;flex-direction:column;gap:8px">
                        <p>{crate::t!(
                            "Anote este código num papel ou guarde fora deste computador. Ele aparece só agora. Sem ele, as cópias trancadas não abrem em outro computador, e ninguém consegue recuperar.",
                            "Write this code down on paper or keep it away from this computer. It is shown only now. Without it, locked backups do not open on another computer, and nobody can recover them."
                        )}</p>
                        <p style="font-family:monospace;font-size:1.2em;user-select:all" data-teste="copia-codigo">{c}</p>
                        <label>
                            {crate::t!("Digite os 5 últimos caracteres do código", "Type the last 5 characters of the code")}
                            <input class="input" type="text" autocomplete="off" data-teste="copia-codigo-confere"
                                prop:value=move || digitado.get()
                                on:input=move |ev| digitado.set(event_target_value(&ev)) />
                        </label>
                        <div style="display:flex;gap:8px">
                            <button class="btn" data-teste="copia-trancar"
                                disabled=move || ocupado.get() || !digitado.with(|d| confere(&c1, d))
                                on:click=trancar>
                                {crate::t!("Já guardei, trancar as cópias", "I saved it, lock the backups")}
                            </button>
                            <button class="btn" data-teste="copia-desistir"
                                disabled=move || ocupado.get()
                                on:click=move |_| codigo.set(None)>
                                {crate::t!("Desistir", "Cancel")}
                            </button>
                        </div>
                        {move || digitado.with(|d| d.trim().len() >= 5 && !confere(&c2, d)).then(|| view! {
                            <p class="muted" data-teste="copia-nao-confere">{crate::t!(
                                "Não é igual ao fim do código.",
                                "This does not match the end of the code."
                            )}</p>
                        })}
                    </div>
                }.into_any()
            }
            None => {
                let trancada = situacao.with(|s| s.copia_trancada);
                view! {
                    <p class="muted" data-teste="copia-tranca">{if trancada {
                        crate::t!(
                            "As cópias estão trancadas: em outro computador, só abrem com o seu código. Um código novo vale para as próximas cópias; as antigas continuam com o anterior.",
                            "Backups are locked: on another computer, they only open with your code. A new code applies to the next backups; old ones keep the previous code."
                        )
                    } else {
                        crate::t!(
                            "As cópias estão abertas: quem pegar o arquivo lê as suas conversas e as suas senhas.",
                            "Backups are open: anyone who gets the file can read your conversations and passwords."
                        )
                    }}</p>
                    <button class="btn" data-teste="copia-gerar-codigo"
                        disabled=move || ocupado.get() || situacao.with(|s| s.copia_erro.is_some())
                        on:click=gerar>
                        {if trancada {
                            crate::t!("Trocar o código", "Change the code")
                        } else {
                            crate::t!("Trancar as cópias com um código", "Lock the backups with a code")
                        }}
                    </button>
                }.into_any()
            }
        }}
    }
}

#[cfg(test)]
mod testes {
    use super::confere;

    #[test]
    fn so_o_fim_certo_do_codigo_libera() {
        let c = "AAAAA-BBBBB-CCCCC-DDDDD-E7FGH";
        assert!(confere(c, "E7FGH") && confere(c, " e7fgh "));
        assert!(!confere(c, "") && !confere(c, "DDDDD") && !confere("", ""));
    }
}
