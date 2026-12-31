//! F49.20: escolher a forma e a cor do robô de cada bot, e a voz dele (F49.21).
//!
//! Fica nas Preferências e grava na hora (`PUT /api/v1/bots/:nome/robo`); a barra lateral e a
//! conversa trocam o desenho em seguida.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use zylos_contrato::robo::{Robo, CORES, FORMAS};

use super::chat_panel::{fetch_bots, BotEntry};
use super::robo::{avisar_troca, DesenhoDoRobo};
use super::voz_do_bot::VozDoBot;

/// Lista dos bots e, embaixo, as formas e as cores para o escolhido.
#[component]
pub fn RobosDosBots() -> impl IntoView {
    // `None` enquanto a lista não chega.
    let bots = RwSignal::new(None::<Result<Vec<BotEntry>, String>>);
    let escolhido = RwSignal::new(0_usize);
    let gravando = RwSignal::new(false);
    let erro = RwSignal::new(None::<String>);

    let carregar = move || {
        bots.set(None);
        spawn_local(async move {
            let lista = fetch_bots().await;
            let _ = bots.try_set(Some(
                lista.map_err(|e| crate::ui_error::report("robôs", &e)),
            ));
        });
    };
    carregar();

    let gravar = move |nome: String, robo: Option<Robo>| {
        gravando.set(true);
        erro.set(None);
        spawn_local(async move {
            let url = format!("/api/v1/bots/{}/robo", crate::auth::url_encode(&nome));
            let corpo = json!({
                "forma": robo.map(|r| r.forma().id),
                "cor": robo.map(|r| r.cor().id),
            });
            match crate::gateway_http::put_json_detalhado::<Value, Value>(&url, &corpo).await {
                // Relê a lista: voltar ao automático pode mexer no robô de outro bot.
                Ok(_) => {
                    avisar_troca();
                    match fetch_bots().await {
                        Ok(lista) => {
                            let _ = bots.try_set(Some(Ok(lista)));
                        }
                        Err(e) => {
                            let _ = erro.try_set(Some(crate::ui_error::report("robôs", &e)));
                        }
                    }
                }
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
            let _ = gravando.try_set(false);
        });
    };

    let editor = move |lista: Vec<BotEntry>| {
        let atual = escolhido.get().min(lista.len() - 1);
        let bot = lista[atual].clone();
        let (forma, cor) = (bot.robo.forma().id, bot.robo.cor().id);
        // Um botão que troca o robô do bot escolhido por `robo`.
        let opcao = |classe, rotulo, robo: Option<Robo>, marcado: bool, dentro: AnyView| {
            let nome = bot.name.clone();
            view! {
                <button
                    type="button"
                    class=classe
                    title=rotulo
                    aria-label=rotulo
                    aria-pressed=marcado.to_string()
                    disabled=move || gravando.get()
                    on:click=move |_| gravar(nome.clone(), robo)
                >{dentro}</button>
            }
        };
        let ingles = crate::i18n::ingles();
        // Guarda a voz nova na lista sem redesenhar o editor.
        let trocou_voz = Callback::new(move |voz: String| {
            bots.update_untracked(|l| {
                if let Some(b) = l.iter_mut().flatten().flatten().nth(atual) {
                    b.voz = voz;
                }
            });
        });
        view! {
            <div class="robos-fila" role="group" aria-label=crate::t!("Bots", "Bots")>
                {lista.iter().enumerate().map(|(i, b)| view! {
                    <button type="button" class="robos-bot" aria-pressed=(i == atual).to_string()
                        on:click=move |_| escolhido.set(i)>
                        <DesenhoDoRobo robo=b.robo tamanho=40 />
                        <span>{b.display_name.clone()}</span>
                    </button>
                }).collect_view()}
            </div>
            <div class="robos-fila" role="group" aria-label=crate::t!("Forma", "Shape")>
                {FORMAS.iter().map(|f| {
                    let robo = Robo::novo(f.id, cor);
                    let desenho = robo.map(|r| view! { <DesenhoDoRobo robo=r tamanho=40 /> }).into_any();
                    opcao("robos-forma", if ingles { f.nome_en } else { f.nome }, robo, f.id == forma, desenho)
                }).collect_view()}
            </div>
            <div class="robos-fila" role="group" aria-label=crate::t!("Cor", "Color")>
                {CORES.iter().map(|c| {
                    let bola = view! { <span style:background=c.hex></span> }.into_any();
                    opcao("robos-cor", if ingles { c.nome_en } else { c.nome }, Robo::novo(forma, c.id), c.id == cor, bola)
                }).collect_view()}
            </div>
            <button type="button" class="btn btn-sm" disabled=move || gravando.get()
                on:click={let nome = bot.name.clone(); move |_| gravar(nome.clone(), None)}>
                {crate::t!("Voltar ao robô automático", "Back to the automatic robot")}
            </button>
            <VozDoBot nome=bot.name.clone() mostrado=bot.display_name.clone() voz=bot.voz.clone() trocou=trocou_voz />
        }
    };

    view! {
        <div class="robos-painel" data-teste="robos-dos-bots">
            <p>{crate::t!(
                "Cada bot já tem o seu robô. Escolha um bot e troque a forma, a cor e a voz dele.",
                "Each bot already has its robot. Pick a bot and change its shape, color and voice."
            )}</p>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || match bots.get() {
                None => view! { <p role="status">{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! {
                    <p class="error-banner" role="alert">{e}</p>
                    <button type="button" class="btn btn-sm" on:click=move |_| carregar()>
                        {crate::t!("Tentar novamente", "Try again")}
                    </button>
                }.into_any(),
                Some(Ok(lista)) if lista.is_empty() => {
                    view! { <p>{crate::t!("Nenhum bot ainda.", "No bots yet.")}</p> }.into_any()
                }
                Some(Ok(lista)) => editor(lista).into_any(),
            }}
        </div>
    }
}
