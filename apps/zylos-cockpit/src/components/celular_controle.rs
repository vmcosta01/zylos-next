//! Aba Celular dentro do app do celular (29.F1, 29.F3): o que falta para os bots usarem
//! este aparelho, parar e retomar, o teclado do zylos, os apps proibidos e desparear.

use std::time::Duration;

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::nativo::invocar;

/// Resposta de `controle_estado` e dos comandos que mudam o controle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EstadoControle {
    /// Permitido por este PC para este aparelho.
    pub no_pc: bool,
    pub ligado: bool,
    pub parado: bool,
    /// Serviço de acessibilidade ligado no Android.
    pub servico: bool,
    /// `atual`, `ligado` ou `desligado`.
    pub teclado: String,
    #[serde(default)]
    pub nome_pc: String,
    #[serde(default)]
    pub proibidos: Vec<Proibido>,
    /// "desligado", "pronto" ou "em_uso": o acesso pela internet (32.12).
    #[serde(default)]
    pub fora: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Proibido {
    pub pacote: String,
    /// Bancos, senhas e o próprio zylos: ninguém libera pela tela.
    #[serde(default)]
    pub fixo: bool,
}

/// Uma frase só com a situação do controle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Situacao {
    Desligado,
    Parado,
    Falta,
    Pronto,
}

/// Frase do acesso fora de casa, quando o PC já tem o túnel pronto ou em uso.
pub fn frase_fora(estado: &str) -> Option<&'static str> {
    match estado {
        "pronto" => Some(crate::t!(
            "Pronto para usar fora de casa.",
            "Ready to use away from home."
        )),
        "em_uso" => Some(crate::t!(
            "Ligado ao PC pela internet.",
            "Connected to the PC over the internet."
        )),
        _ => None,
    }
}

impl EstadoControle {
    pub fn situacao(&self) -> Situacao {
        if self.parado {
            Situacao::Parado
        } else if !self.ligado {
            Situacao::Desligado
        } else if self.no_pc && self.servico {
            Situacao::Pronto
        } else {
            Situacao::Falta
        }
    }
}

/// Nome de pacote do Android: `com.exemplo.app`.
pub fn pacote_valido(pacote: &str) -> bool {
    pacote.contains('.')
        && pacote.split('.').all(|p| {
            p.starts_with(|c: char| c.is_ascii_alphabetic())
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

fn pagina_visivel() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_none_or(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
}

#[component]
pub fn CelularControle() -> impl IntoView {
    let estado = RwSignal::new(None::<EstadoControle>);
    let erro = RwSignal::new(None::<String>);
    // Muda ao começar e ao terminar cada comando: leitura feita no meio não vale mais.
    let geracao = RwSignal::new(0_u32);

    let ler = move || async move {
        let antes = geracao.get_untracked();
        let lido = invocar::<EstadoControle>("controle_estado", json!({})).await;
        if geracao.try_get_untracked() != Some(antes) {
            return;
        }
        match lido {
            Ok(e) => {
                if estado.get_untracked().as_ref() != Some(&e) {
                    estado.set(Some(e));
                }
            }
            // Com um estado já na tela, uma leitura que falha não vira aviso: a próxima vem logo.
            Err(e) if estado.with_untracked(Option::is_none) => erro.set(Some(e)),
            Err(_) => {}
        }
    };
    leptos::task::spawn_local(async move {
        while !estado.is_disposed() {
            if pagina_visivel() {
                ler().await;
            }
            gloo_timers::future::sleep(Duration::from_secs(3)).await;
        }
    });

    let mudar = Callback::new(move |(comando, args): (&'static str, serde_json::Value)| {
        geracao.update(|g| *g += 1);
        let minha = geracao.get_untracked();
        erro.set(None);
        leptos::task::spawn_local(async move {
            let r = invocar::<EstadoControle>(comando, args).await;
            // Outro comando veio depois (um Parar, por exemplo): vale a resposta dele.
            if geracao.try_get_untracked() != Some(minha) {
                return;
            }
            geracao.set(minha + 1);
            match r {
                Ok(e) => estado.set(Some(e)),
                Err(e) => erro.set(Some(e)),
            }
        });
    });
    // Comandos que não devolvem estado (abrir os ajustes, desparear).
    let pedir = Callback::new(move |(comando, args): (&'static str, serde_json::Value)| {
        erro.set(None);
        leptos::task::spawn_local(async move {
            if let Err(e) = invocar::<serde_json::Value>(comando, args).await {
                erro.try_set(Some(e));
            }
        });
    });

    view! {
        <section class="cel-controle">
            {move || erro.get().map(|e| view! { <p class="cel-erro" role="alert">{e}</p> })}
            {move || match estado.get() {
                Some(e) => view! { <Controle e mudar pedir /> }.into_any(),
                None if erro.get().is_some() => view! {
                    <button class="btn btn-primary" on:click=move |_| {
                        erro.set(None);
                        leptos::task::spawn_local(ler());
                    }>
                        {crate::t!("Tentar de novo", "Try again")}
                    </button>
                }.into_any(),
                None => view! {
                    <p role="status">{crate::t!("Carregando…", "Loading…")}</p>
                }.into_any(),
            }}
            <Proibir mudar />
            <Desparear pedir />
        </section>
    }
}

type Comando = Callback<(&'static str, serde_json::Value)>;

#[component]
fn Controle(e: EstadoControle, mudar: Comando, pedir: Comando) -> impl IntoView {
    let situacao = e.situacao();
    let frase = match situacao {
        Situacao::Desligado => crate::t!(
            "Os bots não usam este celular.",
            "Bots don't use this phone."
        ),
        Situacao::Parado => crate::t!(
            "Parado. Nenhum bot toca neste celular até você retomar.",
            "Stopped. No bot touches this phone until you resume."
        ),
        Situacao::Falta => crate::t!(
            "Ligado, mas ainda falta o que está marcado abaixo.",
            "On, but the items marked below are still missing."
        ),
        Situacao::Pronto => crate::t!(
            "Os bots permitidos podem usar este celular.",
            "Allowed bots can use this phone."
        ),
    };
    let ligar = move |sim: bool| mudar.run(("controle_ligar", json!({ "ligar": sim })));
    let ajustes = move |qual: &'static str| pedir.run(("abrir_ajustes", json!({ "qual": qual })));

    let nome_pc = if e.nome_pc.is_empty() {
        "PC".to_string()
    } else {
        e.nome_pc.clone()
    };
    let teclado = match e.teclado.as_str() {
        "atual" => crate::t!("em uso", "in use"),
        "ligado" => crate::t!("ligado, mas não é o atual", "on, but not the current one"),
        _ => crate::t!("desligado", "off"),
    };

    view! {
        <p class="cel-situacao" role="status">{frase}</p>
        {frase_fora(&e.fora).map(|f| view! { <p role="status">{f}</p> })}
        {match situacao {
            Situacao::Parado => view! {
                <button class="btn btn-primary cel-grande" on:click=move |_| ligar(true)>
                    {crate::t!("Retomar", "Resume")}
                </button>
            }.into_any(),
            Situacao::Desligado => view! {
                <button class="btn btn-primary cel-grande" on:click=move |_| ligar(true)>
                    {crate::t!("Ligar o controle", "Turn control on")}
                </button>
            }.into_any(),
            Situacao::Falta | Situacao::Pronto => view! {
                <button class="btn cel-grande cel-parar"
                    on:click=move |_| mudar.run(("controle_parar", json!({})))>
                    {crate::t!("Parar", "Stop")}
                </button>
            }.into_any(),
        }}
        <ul class="cel-lista">
            <li>
                <Marca certo=e.no_pc />
                <span>{crate::tf!("Permitido no {}", "Allowed on {}", nome_pc)}</span>
                {(!e.no_pc).then(|| view! {
                    <small>{crate::t!(
                        "No app do PC, abra Celular e ligue \"Bots podem usar este celular\".",
                        "In the PC app, open Phone and turn on \"Bots can use this phone\"."
                    )}</small>
                })}
            </li>
            <li>
                <Marca certo=e.ligado />
                <span>{crate::t!("Ligado neste celular", "On in this phone")}</span>
                {e.ligado.then(|| view! {
                    <button class="btn" on:click=move |_| ligar(false)>
                        {crate::t!("Desligar", "Turn off")}
                    </button>
                })}
            </li>
            <li>
                <Marca certo=e.servico />
                <span>{crate::t!("Serviço do Android ligado", "Android service on")}</span>
                {(!e.servico).then(|| view! {
                    <button class="btn" on:click=move |_| ajustes("acessibilidade")>
                        {crate::t!("Abrir os ajustes", "Open settings")}
                    </button>
                })}
            </li>
            <li>
                <Marca certo=e.teclado == "atual" />
                <span>{crate::t!("Teclado do zylos", "zylos keyboard")}": "{teclado}</span>
                {(e.teclado != "atual").then(|| view! {
                    <button class="btn" on:click=move |_| ajustes("teclado")>
                        {crate::t!("Escolher o teclado", "Choose keyboard")}
                    </button>
                })}
            </li>
        </ul>
        <h3>{crate::t!("Apps em que os bots não tocam", "Apps bots don't touch")}</h3>
        <ul class="cel-lista">
            {e.proibidos.into_iter().map(|p| {
                let pacote = p.pacote.clone();
                view! {
                    <li>
                        <span>{p.pacote}</span>
                        {if p.fixo {
                            view! { <small>{crate::t!("sempre proibido", "always blocked")}</small> }.into_any()
                        } else {
                            view! {
                                <button class="btn" on:click=move |_| mudar.run((
                                    "proibidos_mudar",
                                    json!({ "pacote": pacote, "proibir": false }),
                                ))>{crate::t!("Permitir", "Allow")}</button>
                            }.into_any()
                        }}
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

/// O estado em texto para quem não vê a marca.
#[component]
fn Marca(certo: bool) -> impl IntoView {
    let texto = if certo {
        crate::t!("Sim", "Yes")
    } else {
        crate::t!("Não", "No")
    };
    view! { <strong class="cel-marca" class:cel-certo=certo>{texto}</strong> }
}

/// Fora de [`Controle`], que é refeito a cada leitura: o texto digitado não pode sumir.
#[component]
fn Proibir(mudar: Comando) -> impl IntoView {
    let pacote = RwSignal::new(String::new());
    let enviar = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let p = pacote.get_untracked().trim().to_string();
        if pacote_valido(&p) {
            pacote.set(String::new());
            mudar.run(("proibidos_mudar", json!({ "pacote": p, "proibir": true })));
        }
    };
    view! {
        <form class="cel-form" on:submit=enviar>
            <label class="cel-campo">
                {crate::t!("Proibir outro app (nome do pacote)", "Block another app (package name)")}
                <input autocomplete="off" autocapitalize="none" placeholder="com.exemplo.app"
                    prop:value=pacote on:input=move |ev| pacote.set(event_target_value(&ev)) />
            </label>
            <button class="btn" type="submit" disabled=move || !pacote_valido(pacote.get().trim())>
                {crate::t!("Proibir", "Block")}
            </button>
        </form>
    }
}

#[component]
fn Desparear(pedir: Comando) -> impl IntoView {
    let perguntando = RwSignal::new(false);
    view! {
        <div class="cel-desparear">
            <Show when=move || perguntando.get() fallback=move || view! {
                <button class="btn" on:click=move |_| perguntando.set(true)>
                    {crate::t!("Desparear do PC", "Unpair from the PC")}
                </button>
            }>
                <p>{crate::t!(
                    "Este celular perde o acesso ao PC e o PIN é apagado.",
                    "This phone loses access to the PC and the PIN is erased."
                )}</p>
                <button class="btn cel-parar" on:click=move |_| {
                    perguntando.set(false);
                    pedir.run(("desparear", json!({})));
                }>{crate::t!("Desparear mesmo", "Unpair now")}</button>
                <button class="btn" on:click=move |_| perguntando.set(false)>
                    {crate::t!("Cancelar", "Cancel")}
                </button>
            </Show>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estado(json: serde_json::Value) -> EstadoControle {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn situacao_segue_as_travas() {
        let mut e = estado(json!({
            "no_pc": true, "ligado": true, "parado": false, "servico": true, "teclado": "atual"
        }));
        assert!(e.proibidos.is_empty());
        assert_eq!(e.situacao(), Situacao::Pronto);
        e.servico = false;
        assert_eq!(e.situacao(), Situacao::Falta);
        e.servico = true;
        e.no_pc = false;
        assert_eq!(e.situacao(), Situacao::Falta);
        e.ligado = false;
        assert_eq!(e.situacao(), Situacao::Desligado);
        e.parado = true;
        assert_eq!(e.situacao(), Situacao::Parado);
    }

    #[test]
    fn frase_fora_so_para_pronto_e_em_uso() {
        assert_eq!(frase_fora("pronto"), Some("Pronto para usar fora de casa."));
        assert_eq!(frase_fora("em_uso"), Some("Ligado ao PC pela internet."));
        assert_eq!(frase_fora("desligado"), None);
        assert_eq!(frase_fora(""), None);
        // Estado antigo (sem o campo) continua lendo, desligado.
        let e = estado(json!({
            "no_pc": true, "ligado": true, "parado": false, "servico": true, "teclado": "atual"
        }));
        assert_eq!(e.fora, "");
        assert_eq!(frase_fora(&e.fora), None);
    }

    #[test]
    fn pacote_tem_a_forma_do_android() {
        assert!(pacote_valido("com.exemplo.app_2"));
        for ruim in ["", " ", "banco", "com..app", "com.2x", "com.a b", ".com"] {
            assert!(!pacote_valido(ruim), "{ruim}");
        }
    }
}
