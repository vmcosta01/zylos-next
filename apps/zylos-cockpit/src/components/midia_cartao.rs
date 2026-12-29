use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::gateway_http::{get_json_detalhado, put_json_detalhado};

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct EstadoMidia {
    pub chave: bool,
    pub gasto_usd: f64,
    pub sem_preco: i64,
    pub teto_usd: f64,
}

/// Formata um valor em dólares com duas casas, usando vírgula em português.
fn dolar(v: f64) -> String {
    let texto = format!("{v:.2}");
    if crate::i18n::ingles() {
        texto
    } else {
        texto.replace('.', ",")
    }
}

/// Lê o que a pessoa digitou no campo de limite: aceita vírgula ou ponto,
/// ignora espaços nas pontas e recusa vazio, texto, negativo e não finito.
fn ler_dolar(t: &str) -> Option<f64> {
    let limpo = t.trim().replace(',', ".");
    if limpo.is_empty() {
        return None;
    }
    let valor: f64 = limpo.parse().ok()?;
    if valor.is_finite() && valor >= 0.0 {
        Some(valor)
    } else {
        None
    }
}

#[component]
pub fn CartaoMidia() -> impl IntoView {
    let (estado, set_estado) = signal(Option::<EstadoMidia>::None);
    let (erro, set_erro) = signal(Option::<String>::None);
    let (aviso, set_aviso) = signal(Option::<String>::None);
    let (texto_teto, set_texto_teto) = signal(String::new());

    let carregar = move || {
        spawn_local(async move {
            match get_json_detalhado::<EstadoMidia>("/api/v1/midia").await {
                Ok(e) => {
                    set_texto_teto.set(dolar(e.teto_usd));
                    set_estado.set(Some(e));
                }
                Err(e) => set_erro.set(Some(e)),
            }
        });
    };
    carregar();

    let enviar = move |ev: SubmitEvent| {
        ev.prevent_default();
        set_erro.set(None);
        set_aviso.set(None);
        let Some(valor) = ler_dolar(&texto_teto.get()) else {
            set_erro.set(Some(
                crate::t!(
                    "Digite um valor válido, por exemplo 1,00.",
                    "Enter a valid amount, for example 1.00"
                )
                .to_string(),
            ));
            return;
        };
        spawn_local(async move {
            let corpo = serde_json::json!({ "teto_usd": valor });
            match put_json_detalhado::<_, EstadoMidia>("/api/v1/midia", &corpo).await {
                Ok(e) => {
                    set_texto_teto.set(dolar(e.teto_usd));
                    set_estado.set(Some(e));
                    set_aviso.set(Some(
                        crate::t!("Limite guardado.", "Limit saved.").to_string(),
                    ));
                }
                Err(e) => set_erro.set(Some(e)),
            }
        });
    };

    view! {
        <section class="conector-cartao">
            <h3>{crate::t!("Criar imagem, vídeo, voz e música", "Create images, videos, voice and music")}</h3>
            <p class="panel-subtitle">
                {crate::t!(
                    "Os bots usam o serviço fal.ai. Cada criação mostra o preço e espera o sim da pessoa. O limite por dia vale para todos os bots juntos.",
                    "Bots use the fal.ai service. Each creation shows the price and waits for the person's yes. The daily limit applies to all bots together."
                )}
            </p>
            {move || estado.get().map(|e| {
                let sem_chave = view! {
                    <p class="error-banner">
                        {crate::t!(
                            "Crie a conta em fal.ai (serviço pago) e guarde a chave com o nome FAL_KEY em Preferências → Cofre.",
                            "Create an account at fal.ai (paid service) and save the key named FAL_KEY in Preferences → Vault."
                        )}
                    </p>
                };
                let sem_preco = if e.sem_preco > 0 {
                    Some(view! {
                        <p class="muted">
                            {crate::tf!(
                                "Mais {n} criações sem preço conhecido, que não entram na conta.",
                                "Plus {n} creations with no known price, which are not counted.",
                                n = e.sem_preco
                            )}
                        </p>
                    })
                } else {
                    None
                };
                view! {
                    <>
                        {if !e.chave { Some(sem_chave) } else { None }}
                        <p>
                            {crate::tf!(
                                "Hoje: US$ {gasto} de US$ {teto}",
                                "Today: US$ {gasto} of US$ {teto}",
                                gasto = dolar(e.gasto_usd),
                                teto = dolar(e.teto_usd)
                            )}
                        </p>
                        {sem_preco}
                    </>
                }
            })}
            <form on:submit=enviar>
                <label>
                    {crate::t!("Limite por dia, em dólares", "Daily limit, in dollars")}
                    <input
                        class="input"
                        type="text"
                        inputmode="decimal"
                        prop:value=texto_teto
                        on:input=move |ev| set_texto_teto.set(event_target_value(&ev))
                    />
                </label>
                <button type="submit" class="btn btn-sm btn-primary">
                    {crate::t!("Guardar", "Save")}
                </button>
            </form>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || aviso.get().map(|a| view! { <p role="status">{a}</p> })}
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ler_dolar_aceita_variantes() {
        assert_eq!(ler_dolar("0,50"), Some(0.5));
        assert_eq!(ler_dolar("0.50"), Some(0.5));
        assert_eq!(ler_dolar(" 2 "), Some(2.0));
    }

    #[test]
    fn ler_dolar_recusa_invalidos() {
        assert_eq!(ler_dolar(""), None);
        assert_eq!(ler_dolar("abc"), None);
        assert_eq!(ler_dolar("-1"), None);
        assert_eq!(ler_dolar("NaN"), None);
        assert_eq!(ler_dolar("inf"), None);
    }
}
