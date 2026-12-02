//! Pergunta rápida do desktop (F19.B6).
//!
//! Janela pequena, sem borda, aberta pelo atalho global (padrão `Ctrl+Shift+Espaço`) ou pela
//! bandeja. O cockpit a monta quando a página abre com `?rapida` na URL. Escolhe o bot (o último
//! usado fica guardado), digita, Enter manda; a resposta chega ao vivo ali mesmo, com aprovação
//! e pergunta do agente no mesmo painel do chat. "Abrir no Zylos" leva a execução para a janela
//! principal; `Esc` esconde a janela. Arquivos soltos na janela vão como anexos (F19.B7).

use leptos::prelude::*;

use super::chat_panel::BotEntry;
use super::execucao_ao_vivo::{AoVivo, PainelAoVivo};

/// Chave do `localStorage` com o último bot usado aqui.
const CHAVE_BOT: &str = "zylos.rapida.bot";

/// `true` quando esta página é a janela de pergunta rápida do desktop (`?rapida` na URL).
/// No navegador o `?rapida` é ignorado e o cockpit abre normal.
pub fn na_rapida() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        crate::nativo::no_desktop()
            && web_sys::window()
                .and_then(|w| w.location().search().ok())
                .is_some_and(|s| tem_rapida(&s))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// `?rapida`, `?rapida=1`, `?x=1&rapida`… sim; `?rapidao` não.
pub fn tem_rapida(busca: &str) -> bool {
    busca
        .trim_start_matches('?')
        .split('&')
        .any(|p| p == "rapida" || p.starts_with("rapida="))
}

/// Bot que já vem escolhido: o último usado se ainda existe, senão o primeiro da lista.
pub fn bot_inicial(lista: &[BotEntry], ultimo: Option<&str>) -> Option<String> {
    ultimo
        .filter(|u| lista.iter().any(|b| b.name == *u))
        .map(str::to_string)
        .or_else(|| lista.first().map(|b| b.name.clone()))
}

/// O que uma tecla faz no campo da pergunta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tecla {
    Enviar,
    Esconder,
    Nada,
}

/// Enter manda (Shift+Enter quebra a linha), Esc esconde.
pub fn tecla(chave: &str, shift: bool) -> Tecla {
    match chave {
        "Enter" if !shift => Tecla::Enviar,
        "Escape" => Tecla::Esconder,
        _ => Tecla::Nada,
    }
}

fn ler_ultimo() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()?
            .local_storage()
            .ok()??
            .get_item(CHAVE_BOT)
            .ok()?
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = CHAVE_BOT;
        None
    }
}

fn guardar_ultimo(_bot: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(CHAVE_BOT, _bot);
    }
}

fn esconder() {
    leptos::task::spawn_local(async {
        let _: Result<(), String> =
            crate::nativo::invocar("esconder_rapida", serde_json::json!({})).await;
    });
}

fn focar_campo() {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("rapida-campo"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = el.focus();
        }
    }
}

/// A janela de pergunta rápida inteira.
#[component]
pub fn PerguntaRapida() -> impl IntoView {
    let bots = RwSignal::new(Vec::<BotEntry>::new());
    let bot = RwSignal::new(None::<String>);
    let texto = RwSignal::new(String::new());
    let enviada = RwSignal::new(None::<String>);
    let ao_vivo = RwSignal::new(None::<AoVivo>);
    let resposta = RwSignal::new(None::<String>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let anexos = super::anexos::Anexos::novo();
    crate::nativo::tirar_splash();

    leptos::task::spawn_local(async move {
        match super::chat_panel::fetch_bots().await {
            Ok(l) => {
                bot.set(bot_inicial(&l, ler_ultimo().as_deref()));
                bots.set(l);
            }
            Err(e) => erro.set(Some(crate::tf!(
                "não deu para ler os bots: {e}",
                "could not read the bots: {e}"
            ))),
        }
        focar_campo();
    });

    // A janela volta a aparecer pelo atalho: o foco vai direto para o campo.
    let _foco = window_event_listener(leptos::ev::focus, move |_| focar_campo());
    let _esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            ev.prevent_default();
            esconder();
        }
    });

    let enviar = move || {
        let pergunta = texto.get_untracked().trim().to_string();
        let Some(nome) = bot.get_untracked() else {
            erro.set(Some(crate::t!("escolha um bot", "choose a bot").into()));
            return;
        };
        if pergunta.is_empty() || ocupado.get_untracked() || anexos.ocupado_agora() {
            return;
        }
        let lista_anexos = anexos.tirar();
        guardar_ultimo(&nome);
        ocupado.set(true);
        erro.set(None);
        resposta.set(None);
        ao_vivo.set(None);
        enviada.set(Some(
            match super::anexos::linha_na_conversa(&lista_anexos) {
                Some(l) => format!("{pergunta}\n\n{l}"),
                None => pergunta.clone(),
            },
        ));
        texto.set(String::new());
        leptos::task::spawn_local(async move {
            match super::chat_panel::start_run(&nome, &pergunta, &lista_anexos).await {
                Ok(Some(id)) => {
                    ao_vivo.set(Some(AoVivo::novo(id)));
                    let r = super::execucao_ao_vivo::acompanhar(ao_vivo, move |_fim| {
                        ocupado.set(false);
                    });
                    if let Err(e) = r {
                        erro.set(Some(e));
                        ocupado.set(false);
                    }
                }
                Ok(None) if !lista_anexos.is_empty() => {
                    erro.set(Some(
                        crate::t!(
                            "este gateway não aceita anexos; atualize o Zylos",
                            "this gateway does not accept attachments; update Zylos"
                        )
                        .into(),
                    ));
                    ocupado.set(false);
                }
                // Gateway sem `executar`: pergunta simples, sem streaming.
                Ok(None) => {
                    match super::chat_panel::send_question(&nome, &pergunta).await {
                        Ok(t) => resposta.set(Some(t)),
                        Err(e) => erro.set(Some(e)),
                    }
                    ocupado.set(false);
                }
                Err(e) => {
                    erro.set(Some(e));
                    ocupado.set(false);
                }
            }
        });
    };

    let abrir_no_zylos = move |_| {
        let (destino, id) = match ao_vivo.get_untracked() {
            Some(a) => ("execucao", a.execucao_id),
            None => ("chat", bot.get_untracked().unwrap_or_default()),
        };
        leptos::task::spawn_local(async move {
            let _: Result<(), String> = crate::nativo::invocar(
                "abrir_no_principal",
                serde_json::json!({ "destino": destino, "id": id }),
            )
            .await;
        });
    };

    let opcoes = move || {
        bots.get()
            .into_iter()
            .map(|b| {
                let n = b.name.clone();
                let sel = move || bot.get().as_deref() == Some(n.as_str());
                view! { <option value=b.name.clone() selected=sel>{b.display_name}</option> }
            })
            .collect_view()
    };

    view! {
        <main class="pergunta-rapida" data-teste="rapida"
            on:dragenter=move |ev| anexos.arrastando(&ev)
            on:dragover=move |ev| anexos.arrastando(&ev)
            on:dragleave=move |ev| { if ev.related_target().is_none() { anexos.saiu() } }
            on:drop=move |ev| anexos.soltou(&ev)
            style="position:relative;height:100vh;display:flex;flex-direction:column;gap:10px;padding:14px;box-sizing:border-box;background:var(--paper);color:var(--ink);font-family:'Geist',system-ui,sans-serif;border:1px solid var(--border);overflow:hidden">
            <div data-tauri-drag-region style="display:flex;align-items:center;gap:8px;cursor:move">
                <i class="ph ph-lightning" aria-hidden="true"></i>
                <strong data-tauri-drag-region style="flex:1">{crate::t!("Pergunta rápida", "Quick question")}</strong>
                <select class="input" aria-label={crate::t!("Bot", "Bot")} data-teste="bot" style="max-width:220px"
                    on:change=move |ev| bot.set(Some(event_target_value(&ev)))>
                    {opcoes}
                </select>
                <button class="btn btn-sm" title={crate::t!("Esconder (Esc)", "Hide (Esc)")} aria-label={crate::t!("Esconder", "Hide")} on:click=move |_| esconder()>
                    <i class="ph ph-x" aria-hidden="true"></i>
                </button>
            </div>
            <super::anexos::SoltarAqui estado=anexos />
            <super::anexos::ListaAnexos estado=anexos />
            <textarea id="rapida-campo" class="input chat-textarea" rows="2" data-teste="campo"
                placeholder={crate::t!("Pergunte algo e aperte Enter", "Ask something and press Enter")}
                prop:value=move || texto.get()
                on:input=move |ev| texto.set(event_target_value(&ev))
                on:keydown=move |ev| match tecla(&ev.key(), ev.shift_key()) {
                    Tecla::Enviar => { ev.prevent_default(); enviar(); }
                    Tecla::Esconder | Tecla::Nada => {}
                }
                style="resize:none"></textarea>
            <section aria-live="polite" data-teste="resposta" style="flex:1;overflow:auto;display:flex;flex-direction:column;gap:8px">
                {move || enviada.get().map(|p| view! { <div class="message user"><div class="message-bubble">{p}</div></div> })}
                <PainelAoVivo estado=ao_vivo />
                {move || ao_vivo.with(|a| a.as_ref().filter(|a| a.fim.is_some() && a.texto.is_empty()).map(|a| a.texto_final())).map(|t| view! {
                    <div class="message agent" data-teste="final"><div class="message-bubble">{t}</div></div>
                })}
                {move || resposta.get().map(|t| view! { <div class="message agent" data-teste="final"><div class="message-bubble">{t}</div></div> })}
                {move || erro.get().map(|e| view! { <p class="error-banner" role="status">{e}</p> })}
            </section>
            <div style="display:flex;justify-content:space-between;align-items:center;font-size:12px;color:var(--ink-2)">
                <span>{crate::t!("Enter manda · Shift+Enter quebra a linha · Esc esconde", "Enter sends · Shift+Enter breaks the line · Esc hides")}</span>
                <button class="btn btn-sm" data-teste="abrir" on:click=abrir_no_zylos
                    disabled=move || enviada.get().is_none()>
                    {crate::t!("Abrir no Zylos", "Open in Zylos")}
                </button>
            </div>
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(n: &str) -> BotEntry {
        BotEntry {
            name: n.into(),
            display_name: n.into(),
            provider: "p".into(),
            working: false,
        }
    }

    #[test]
    fn reconhece_a_janela_rapida() {
        assert!(tem_rapida("?rapida=1"));
        assert!(tem_rapida("?rapida"));
        assert!(tem_rapida("?x=2&rapida=1"));
        assert!(!tem_rapida(""));
        assert!(!tem_rapida("?rapidao=1"));
        assert!(!tem_rapida("?x=rapida"));
    }

    #[test]
    fn bot_inicial_prefere_o_ultimo_que_ainda_existe() {
        let l = [b("a"), b("calc")];
        assert_eq!(bot_inicial(&l, Some("calc")).as_deref(), Some("calc"));
        assert_eq!(bot_inicial(&l, Some("sumiu")).as_deref(), Some("a"));
        assert_eq!(bot_inicial(&l, None).as_deref(), Some("a"));
        assert_eq!(bot_inicial(&[], Some("calc")), None);
    }

    #[test]
    fn teclas_do_campo() {
        assert_eq!(tecla("Enter", false), Tecla::Enviar);
        assert_eq!(tecla("Enter", true), Tecla::Nada);
        assert_eq!(tecla("Escape", false), Tecla::Esconder);
        assert_eq!(tecla("a", false), Tecla::Nada);
    }
}
