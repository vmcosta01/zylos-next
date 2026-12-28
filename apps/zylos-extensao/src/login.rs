//! Copiar para um bot o login que a pessoa já tem num site (F32.14).
//!
//! Só aparece o que ela pediu no aplicativo, e o clique aqui é o segundo sim. A permissão de ler
//! cookies vale só durante a leitura, e o valor deles vai direto ao zylos, sem passar pela tela nem
//! pelo modelo.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::json;
use zylos_extensao_nucleo::cookies::do_site;
use zylos_extensao_nucleo::sites::Site;

use crate::navegador::{cookies, largar_cookies, pedir_cookies};
use crate::tela::{campo, Tela};

const ROTA: &str = "/api/v1/extensao/logins";

/// Com que frequência o painel procura um pedido novo feito no aplicativo.
const CONFERIR_A_CADA: Duration = Duration::from_secs(5);

/// Uma cópia que a pessoa pediu no aplicativo.
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Copia {
    id: String,
    bot: String,
    site: String,
}

#[component]
pub fn CopiarLogin(tela: Tela) -> impl IntoView {
    let copias = RwSignal::new(Vec::<Copia>::new());
    let ocupado = RwSignal::new(false);
    let conferir = move || {
        spawn_local(async move {
            // Zylos sem esta parte não tem a rota.
            let resposta = tela.buscar(ROTA).await;
            if let Ok(novas) = resposta.and_then(|r| campo::<Vec<Copia>>(r, "copias")) {
                if copias.try_with_untracked(|c| *c != novas) == Some(true) {
                    copias.try_set(novas);
                }
            }
        });
    };
    // Um painel fechado no meio da cópia deixaria a permissão para trás.
    spawn_local(async { largar_cookies(None).await.unwrap_or_default() });
    conferir();
    if let Ok(relogio) = set_interval_with_handle(conferir, CONFERIR_A_CADA) {
        on_cleanup(move || relogio.clear());
    }

    let copiar_uma = move |copia: Copia| {
        let site = Site {
            host: copia.site.clone(),
            com_subdominios: true,
        };
        // O navegador só pergunta se o pedido sai direto do clique.
        let acesso = pedir_cookies(&site);
        ocupado.set(true);
        spawn_local(async move {
            let lidos = async {
                if !acesso.await? {
                    return Err("O navegador não deu o acesso.".to_string());
                }
                let agora = js_sys::Date::now() / 1000.0;
                do_site(&copia.site, cookies(&copia.site).await?, agora)
            };
            let lidos = lidos.await;
            // Devolve antes de enviar. O acesso ao site só fica se ela o liberou para leitura.
            let ja_era = tela.sites.with_untracked(|sites| sites.contains(&site));
            let largou = largar_cookies((!ja_era).then_some(&site)).await;
            let feito = async {
                let corpo = json!({ "id": copia.id, "cookies": lidos? });
                tela.postar(ROTA, corpo).await
            };
            let mut frase = match feito.await {
                Ok(_) => format!("Login de {} copiado para o bot {}.", copia.site, copia.bot),
                Err(erro) => erro,
            };
            if largou.is_err() {
                frase.push_str(
                    " O navegador não tirou da extensão o acesso aos logins: tire nas \
                     configurações dela.",
                );
            }
            tela.avisar(frase);
            ocupado.try_set(false);
            conferir();
        });
    };
    let linha = move |copia: Copia| {
        let frase = format!(
            "O bot {} vai usar o seu login de {}.",
            copia.bot, copia.site
        );
        view! {
            <li>
                <span>{frase}</span>
                <button disabled=move || ocupado.get() on:click=move |_| copiar_uma(copia.clone())>
                    "Copiar login"
                </button>
            </li>
        }
    };
    view! {
        <Show when=move || !copias.with(Vec::is_empty)>
            <section aria-label="Copiar login">
                <p>"Você pediu no zylos a cópia de um login. Só os logins deste site são lidos."</p>
                <ul>{move || copias.get().into_iter().map(linha).collect_view()}</ul>
            </section>
        </Show>
    }
}
