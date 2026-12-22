//! Painel de atalhos (Ctrl+/ ou `/atalhos` no chat): todos os atalhos de teclado e os
//! comandos com barra num lugar só. Ideia trazida do Hermes Agent.

use leptos::prelude::*;

/// "Ctrl" ou "⌘" conforme o sistema.
pub(crate) fn modificador() -> &'static str {
    let mac = web_sys::window()
        .and_then(|w| w.navigator().platform().ok())
        .map(|p| p.to_lowercase().starts_with("mac"))
        .unwrap_or(false);
    if mac {
        "⌘"
    } else {
        "Ctrl"
    }
}

#[component]
pub fn PainelAtalhos(open: RwSignal<bool>) -> impl IntoView {
    let _esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if open.get_untracked() && ev.key() == "Escape" {
            open.set(false);
        }
    });
    let m = modificador();
    // O que vale fora dos campos de texto (F62.5), já com os atalhos da pessoa por cima.
    let teclas = move || {
        use crate::atalhos::{de_fabrica, efetivos, pilha, salvos};
        use crate::tabs::Shortcut;
        let desktop = crate::nativo::no_desktop();
        let mut v: Vec<(String, &'static str)> = Vec::new();
        let mut telas = false;
        for (tecla, acao) in efetivos(pilha(false), &salvos(), &de_fabrica()) {
            let d = match acao {
                Shortcut::OpenPalette => crate::t!("Buscar qualquer tela", "Find any screen"),
                Shortcut::Atalhos => crate::t!("Este painel", "This panel"),
                Shortcut::Aprovacoes => crate::t!("Aprovações", "Approvals"),
                Shortcut::Preferencias => crate::t!("Preferências", "Preferences"),
                Shortcut::NovaConversa if desktop => {
                    crate::t!("Nova conversa", "New conversation")
                }
                Shortcut::Recarregar if desktop => {
                    crate::t!("Recarregar a tela", "Reload the screen")
                }
                Shortcut::NovaConversa | Shortcut::Recarregar => continue,
                // As nove telas viram uma linha só.
                Shortcut::SwitchTab(_) => {
                    if !telas {
                        telas = true;
                        v.push((
                            format!("{m}+1…9"),
                            crate::t!("Ir para a tela N", "Go to screen N"),
                        ));
                    }
                    continue;
                }
            };
            v.push((tecla.texto(m), d));
        }
        v.extend([
            (
                "Enter".to_string(),
                crate::t!("Enviar a mensagem", "Send the message"),
            ),
            (
                "Shift+Enter".to_string(),
                crate::t!("Quebrar a linha", "New line"),
            ),
            (
                "Esc".to_string(),
                crate::t!("Fechar janelas e listas", "Close dialogs and lists"),
            ),
        ]);
        v
    };
    view! {
        <Show when=move || open.get()>
            <div class="cmd-palette-backdrop atalhos-fundo" on:click=move |_| open.set(false)>
                <div class="cmd-palette-overlay atalhos-painel" role="dialog" aria-modal="true"
                    aria-label={crate::t!("Atalhos e comandos", "Shortcuts and commands")}
                    on:click=|ev| ev.stop_propagation()>
                    <header class="atalhos-cabeca">
                        <h2>{crate::t!("Atalhos e comandos", "Shortcuts and commands")}</h2>
                        <button class="lat-icone" type="button" aria-label={crate::t!("Fechar", "Close")}
                            on:click=move |_| open.set(false)>
                            <i class="ph ph-x" aria-hidden="true"></i>
                        </button>
                    </header>
                    <div class="atalhos-colunas">
                        <section>
                            <h3>{crate::t!("Teclado", "Keyboard")}</h3>
                            <dl class="atalhos-lista">
                                {teclas().into_iter().map(|(k, d)| view! {
                                    <div><dt><kbd>{k}</kbd></dt><dd>{d}</dd></div>
                                }).collect_view()}
                            </dl>
                        </section>
                        <section>
                            <h3>{crate::t!("Comandos no chat", "Chat commands")}</h3>
                            <dl class="atalhos-lista">
                                {crate::comandos::COMANDOS.iter().map(|c| view! {
                                    <div><dt><code>{format!("/{}", c.nome)}</code></dt><dd>{c.descricao(crate::i18n::ingles())}</dd></div>
                                }).collect_view()}
                            </dl>
                        </section>
                    </div>
                </div>
            </div>
        </Show>
    }
}
