//! PainelConectores — ligar um serviço pronto do catálogo (85.11)
//!
//! Consome o gateway:
//! - `GET    /api/v1/conectores` — catálogo, estado e quantas ações leem, escrevem e apagam
//! - `POST   /api/v1/conectores/{id}` — conectar; devolve o login a fazer, se houver
//! - `DELETE /api/v1/conectores/{id}` — desconectar e esquecer o login

use std::collections::HashMap;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::gateway_http::{delete_json_detalhado, get_json_detalhado, post_json_detalhado};

const BASE: &str = "/api/v1/conectores";
const AREAS: [&str; 4] = ["trabalho", "vida_pessoal", "programacao", "imagem_video"];
/// De quanto em quanto tempo a tela confere se o login terminou.
const ESPERA_LOGIN_MS: u32 = 3_000;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Acoes {
    pub le: usize,
    pub escreve: usize,
    pub apaga: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Conector {
    pub id: String,
    pub nome: String,
    pub area: String,
    pub para_que: String,
    pub para_que_en: String,
    pub custo: String,
    pub custo_en: String,
    pub estado: String,
    pub falha: Option<String>,
    pub acoes: Acoes,
}

#[derive(Clone, Debug, Deserialize)]
struct Lista {
    conectores: Vec<Conector>,
}

#[derive(Clone, Debug, Deserialize)]
struct Convite {
    url: String,
    codigo: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Resposta {
    login: Option<Convite>,
}

fn texto_estado(estado: &str) -> &'static str {
    match estado {
        "ligado" => crate::t!("Conectado", "Connected"),
        "entrando" => crate::t!("Esperando o seu login", "Waiting for your login"),
        "falha" => crate::t!("Não conectou", "Did not connect"),
        _ => crate::t!("Desligado", "Off"),
    }
}

fn nome_area(area: &str) -> &'static str {
    match area {
        "trabalho" => crate::t!("Trabalho", "Work"),
        "vida_pessoal" => crate::t!("Vida pessoal", "Personal life"),
        "programacao" => crate::t!("Programação", "Programming"),
        _ => crate::t!("Imagens e vídeos", "Images and videos"),
    }
}

/// O endereço de login vem do serviço: só abre `https`, ou o próprio computador.
fn link_seguro(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://127.0.0.1:")
}

#[component]
pub fn PainelConectores() -> impl IntoView {
    let itens = RwSignal::new(Vec::<Conector>::new());
    let convites = RwSignal::new(HashMap::<String, Convite>::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(None::<String>);
    let confirmando = RwSignal::new(None::<String>);
    let conferindo = RwSignal::new(false);

    // Lê a lista e, enquanto houver login em andamento, volta a ler; um laço só por vez.
    let recarregar = move || {
        spawn_local(async move {
            loop {
                match get_json_detalhado::<Lista>(BASE).await {
                    Ok(l) => itens.set(l.conectores),
                    Err(e) => {
                        erro.set(Some(e));
                        break;
                    }
                }
                // Quem trocou de aba no meio da leitura já não tem lista: para sem quebrar a tela.
                let Some(lista) = itens.try_get_untracked() else {
                    return;
                };
                let entrando =
                    |id: &str| lista.iter().any(|c| c.id == id && c.estado == "entrando");
                convites.update(|m| m.retain(|id, _| entrando(id)));
                let espera = lista.iter().any(|c| c.estado == "entrando");
                if !espera || conferindo.try_get_untracked().unwrap_or(true) {
                    return;
                }
                conferindo.set(true);
                gloo_timers::future::TimeoutFuture::new(ESPERA_LOGIN_MS).await;
                conferindo.set(false);
            }
        });
    };
    Effect::new(move |_| recarregar());

    let conectar = move |id: String| {
        ocupado.set(Some(id.clone()));
        erro.set(None);
        spawn_local(async move {
            let r: Result<Resposta, String> =
                post_json_detalhado(&format!("{BASE}/{id}"), &json!({})).await;
            match r {
                Ok(Resposta { login: Some(c) }) => convites.update(|m| {
                    m.insert(id, c);
                }),
                Ok(_) => {}
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(None);
            recarregar();
        });
    };

    let desconectar = move |id: String| {
        confirmando.set(None);
        ocupado.set(Some(id.clone()));
        erro.set(None);
        spawn_local(async move {
            let r: Result<Value, String> =
                delete_json_detalhado(&format!("{BASE}/{id}"), &json!({})).await;
            if let Err(e) = r {
                erro.set(Some(e));
            }
            ocupado.set(None);
            recarregar();
        });
    };

    let login = move |id: &str| {
        convites.get().get(id).cloned().map(|c| {
            view! {
                <ol class="conector-login">
                    <li>
                        {link_seguro(&c.url).then(|| view! {
                            <a class="btn btn-sm" href=c.url.clone() target="_blank" rel="noopener noreferrer">
                                {crate::t!("Abra a página de login", "Open the login page")}
                            </a>
                        })}
                        " "
                        {crate::t!(
                            "neste mesmo computador em que o zylos está rodando.",
                            "on the same computer where zylos is running."
                        )}
                    </li>
                    <li>
                        {crate::t!("Quando a página pedir, digite o código ", "When the page asks, type the code ")}
                        <code>{c.codigo}</code>
                    </li>
                </ol>
            }
        })
    };

    let botoes = move |c: &Conector| {
        let parado = {
            let id = c.id.clone();
            move || ocupado.get().as_deref() == Some(id.as_str())
        };
        let ligar = matches!(c.estado.as_str(), "desligado" | "falha").then(|| {
            let id = c.id.clone();
            view! {
                <button class="btn btn-sm" disabled=parado.clone() on:click=move |_| conectar(id.clone())>
                    {crate::t!("Conectar", "Connect")}
                </button>
            }
        });
        let desligar = (c.estado != "desligado").then(|| {
            let id = c.id.clone();
            let pede_sim = confirmando.get().as_deref() == Some(id.as_str());
            let texto = if pede_sim {
                crate::t!("Confirmar: desconectar", "Confirm: disconnect")
            } else {
                crate::t!("Desconectar", "Disconnect")
            };
            let clicar = move |_| {
                if pede_sim {
                    desconectar(id.clone());
                } else {
                    confirmando.set(Some(id.clone()));
                }
            };
            view! { <button class="btn btn-sm" disabled=parado on:click=clicar>{texto}</button> }
        });
        view! { <div class="conector-botoes">{ligar}" "{desligar}</div> }
    };

    let cartao = move |c: Conector| {
        let Acoes { le, escreve, apaga } = c.acoes;
        let contagem = (c.estado == "ligado").then(|| {
            crate::tf!(
                "Ações: {le} só leem, {escreve} escrevem, {apaga} apagam ou não têm volta.",
                "Actions: {le} only read, {escreve} write, {apaga} delete or cannot be undone."
            )
        });
        let ingles = crate::i18n::ingles();
        view! {
            <article class="conector-cartao">
                <h4>{c.nome.clone()}</h4>
                <p>{if ingles { c.para_que_en.clone() } else { c.para_que.clone() }}</p>
                <p class="panel-subtitle">{if ingles { c.custo_en.clone() } else { c.custo.clone() }}</p>
                <p><strong>{texto_estado(&c.estado)}</strong></p>
                {c.falha.clone().map(|f| view! { <p class="error-banner" role="alert">{f}</p> })}
                {contagem.map(|t| view! { <p>{t}</p> })}
                {login(&c.id)}
                {botoes(&c)}
            </article>
        }
    };

    let area = move |a: &'static str| {
        let cartoes: Vec<_> = itens
            .get()
            .into_iter()
            .filter(|c| c.area == a)
            .map(cartao)
            .collect();
        (!cartoes.is_empty()).then(|| {
            view! {
                <h3 class="secao-titulo">{nome_area(a)}</h3>
                <div class="conector-grade">{cartoes}</div>
            }
        })
    };

    view! {
        <section class="openapi-panel conectores-painel">
            <h2>{"\u{1f50c} "}{crate::t!("Conectores", "Connectors")}</h2>
            <p class="panel-subtitle">
                {crate::t!(
                    "Conecte um serviço e os bots passam a usá-lo. Ação que apaga sempre pede o seu sim.",
                    "Connect a service and the bots can use it. Actions that delete always ask for your OK."
                )}
            </p>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            <super::midia_cartao::CartaoMidia />
            {move || AREAS.map(area).into_iter().collect_view()}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::link_seguro;

    #[test]
    fn so_abre_login_por_https_ou_no_proprio_computador() {
        assert!(link_seguro("https://exemplo.com/login"));
        assert!(link_seguro("http://127.0.0.1:8080/login"));
        for ruim in [
            "http://exemplo.com",
            "http://127.0.0.1.exemplo.com",
            "javascript:alert(1)",
        ] {
            assert!(!link_seguro(ruim), "{ruim}");
        }
    }
}
