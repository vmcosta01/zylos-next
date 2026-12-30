//! Logins dos bots no navegador, nas Preferências (F32.14): a pessoa escolhe o bot e o site,
//! entra com a própria mão na janela que abre, e pode apagar quando quiser.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;

use super::chat_panel::{fetch_bots, BotEntry};
use crate::gateway_http::{delete_json_detalhado, get_json_detalhado, post_json_detalhado};

const LOGINS: &str = "/api/v1/navegador/logins";
/// Em vez da janela, espera a extensão mandar o login que a pessoa já tem no navegador dela.
const COPIA: &str = "/api/v1/navegador/logins/copia";

/// Com que frequência a tela confere se a pessoa já fechou a janela.
const CONFERIR_A_CADA: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Login {
    id: String,
    bot: String,
    site: String,
    criado_em: String,
    janela_aberta: bool,
    esperando_copia: bool,
}

#[derive(Clone, Copy)]
struct Tela {
    /// `None` enquanto a lista não chega.
    logins: RwSignal<Option<Vec<Login>>>,
    erro: RwSignal<Option<String>>,
    ocupada: RwSignal<bool>,
}

impl Tela {
    fn conferir(self) {
        spawn_local(async move {
            if let Ok(l) = get_json_detalhado(LOGINS).await {
                self.mostrar(l);
            }
        });
    }

    // A resposta pode chegar depois que a tela fechou: por isso os `try_`.
    fn mostrar(self, novos: Vec<Login>) {
        // Trocar só quando mudou: a tela não se redesenha debaixo do clique.
        let mudou = |l: &Option<Vec<Login>>| l.as_ref() != Some(&novos);
        if self.logins.try_with_untracked(mudou) == Some(true) {
            self.logins.try_set(Some(novos));
        }
    }

    /// `rota` diz como a pessoa quer dar o login: [`LOGINS`], pela janela, ou [`COPIA`].
    fn pedir(self, rota: &'static str, bot: String, site: String) {
        let corpo = json!({ "bot": bot, "site": site });
        self.mudar(async move { post_json_detalhado(rota, &corpo).await });
    }

    fn apagar(self, id: String) {
        let rota = format!("{LOGINS}/{id}");
        self.mudar(async move { delete_json_detalhado(&rota, &json!({})).await });
    }

    fn mudar(
        self,
        pedido: impl std::future::Future<Output = Result<Vec<Login>, String>> + 'static,
    ) {
        self.ocupada.set(true);
        self.erro.set(None);
        spawn_local(async move {
            match pedido.await {
                Ok(l) => self.mostrar(l),
                Err(e) => {
                    self.erro.try_set(Some(e));
                    self.conferir();
                }
            }
            self.ocupada.try_set(false);
        });
    }
}

#[component]
pub fn LoginsDosBots() -> impl IntoView {
    let tela = Tela {
        logins: RwSignal::new(None),
        erro: RwSignal::new(None),
        ocupada: RwSignal::new(false),
    };
    let bots = RwSignal::new(Vec::<BotEntry>::new());
    spawn_local(async move {
        match fetch_bots().await {
            Ok(lista) => {
                bots.try_set(lista);
            }
            Err(e) => {
                let erro = crate::ui_error::report("bots", &e);
                tela.erro.try_set(Some(erro));
            }
        }
    });
    spawn_local(async move {
        match get_json_detalhado(LOGINS).await {
            Ok(l) => tela.mostrar(l),
            Err(e) => {
                tela.erro.try_set(Some(e));
            }
        }
    });
    if let Ok(relogio) = set_interval_with_handle(move || tela.conferir(), CONFERIR_A_CADA) {
        on_cleanup(move || relogio.clear());
    }

    let bot = NodeRef::<leptos::html::Select>::new();
    let site = NodeRef::<leptos::html::Input>::new();
    let pedir = move |rota: &'static str| {
        let campos = bot.get_untracked().zip(site.get_untracked());
        if let Some((bot, site)) = campos.map(|(b, s)| (b.value(), s.value())) {
            if !bot.is_empty() && !site.trim().is_empty() {
                tela.pedir(rota, bot, site.trim().to_string());
            }
        }
    };
    view! {
        <p>{crate::t!(
            "Dê a um bot o login de um site. Abre uma janela do Chrome só dele: entre no site com a sua senha e feche a janela. O zylos não vê a senha, só este bot usa o login, e só neste site.",
            "Give a bot your login to a site. A Chrome window of its own opens: sign in with your password and close the window. zylos does not see the password, only this bot uses the login, and only on this site."
        )}</p>
        <p>{crate::t!(
            "Se você já entrou no site no seu Chrome ou Edge, pode copiar esse login: peça aqui e aperte “Copiar login” no painel da extensão do zylos.",
            "If you are already signed in to the site in your Chrome or Edge, you can copy that login: ask for it here and press “Copiar login” in the zylos extension panel."
        )}</p>
        <form on:submit=move |ev| { ev.prevent_default(); pedir(LOGINS) } style="display:flex;gap:8px;flex-wrap:wrap">
            <select class="input" style="max-width:200px" node_ref=bot data-teste="login-bot" aria-label=crate::t!("Bot", "Bot")>
                {move || bots.get().into_iter().map(|b| view! {
                    <option value=b.name>{b.display_name}</option>
                }).collect_view()}
            </select>
            <input class="input" node_ref=site placeholder="exemplo.com.br" data-teste="login-site"
                aria-label=crate::t!("Site", "Site") />
            <button class="btn btn-sm" type="submit" data-teste="login-abrir" disabled=move || tela.ocupada.get()>
                {crate::t!("Abrir a janela", "Open the window")}
            </button>
            <button class="btn btn-sm" type="button" data-teste="login-copiar" disabled=move || tela.ocupada.get()
                on:click=move |_| pedir(COPIA)>
                {crate::t!("Copiar do meu navegador", "Copy from my browser")}
            </button>
        </form>
        {move || tela.erro.get().map(|e| view! { <p role="alert" style="margin:0">{e}</p> })}
        {move || tela.logins.get().map(|l| lista(tela, l))}
        <p style="color:var(--ink-2);margin:0">{crate::t!(
            "Com o login, o bot lê páginas e abre links sozinho; para clicar em botão, digitar ou apertar Enter, pede o seu sim. Bancos, cofres de senha e sites da Justiça não entram aqui.",
            "With the login, the bot reads pages and opens links on its own; to click a button, type or press Enter, it asks you first. Banks, password managers and Brazilian court sites are not allowed here."
        )}</p>
    }
}

fn lista(tela: Tela, logins: Vec<Login>) -> impl IntoView {
    let linha = move |l: Login| {
        let (id, bot, site) = (
            l.id,
            StoredValue::new(l.bot.clone()),
            StoredValue::new(l.site.clone()),
        );
        let pedir = move |rota| tela.pedir(rota, bot.get_value(), site.get_value());
        let dia: String = l.criado_em.chars().take(10).collect();
        let botoes = if l.janela_aberta {
            view! { <span role="status">{crate::t!(
                "janela aberta: entre no site e feche a janela",
                "window open: sign in and close the window"
            )}</span> }
            .into_any()
        } else {
            let espera = l.esperando_copia.then(|| view! {
                <span role="status" data-teste="login-esperando">{crate::t!(
                    "esperando a cópia: aperte “Copiar login” no painel da extensão (vale por 10 minutos)",
                    "waiting for the copy: press “Copiar login” in the extension panel (valid for 10 minutes)"
                )}</span> " "
            });
            view! {
                {espera}
                <button class="btn btn-sm" disabled=move || tela.ocupada.get()
                    on:click=move |_| pedir(LOGINS)>
                    {crate::t!("Entrar de novo", "Sign in again")}
                </button> " "
                <button class="btn btn-sm" disabled=move || tela.ocupada.get()
                    on:click=move |_| pedir(COPIA)>
                    {crate::t!("Copiar de novo", "Copy again")}
                </button> " "
                <button class="btn btn-sm" data-teste="login-apagar" disabled=move || tela.ocupada.get()
                    on:click=move |_| tela.apagar(id.clone())>
                    {crate::t!("Apagar", "Delete")}
                </button>
            }
            .into_any()
        };
        view! {
            <li data-teste="login">
                <strong>{l.site}</strong> " · " {l.bot} " · " {dia} " "
                {botoes}
            </li>
        }
    };
    if logins.is_empty() {
        return view! { <p style="margin:0">{crate::t!("Nenhum bot tem login ainda.", "No bot has a login yet.")}</p> }.into_any();
    }
    view! { <ul>{logins.into_iter().map(linha).collect_view()}</ul> }.into_any()
}
