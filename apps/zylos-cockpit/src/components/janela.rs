//! Janela por cima da tela, com o `<dialog>` do navegador (F85.12): ele prende o foco, deixa o
//! resto da página parado, fecha no Esc e devolve o foco ao botão de origem.

use leptos::html::Dialog;
use leptos::prelude::*;

#[component]
pub fn Janela(
    /// Quem usa manda no sinal. A janela fica sempre na página, fechada: tirar da página uma
    /// janela aberta perde o foco.
    #[prop(into)]
    aberta: Signal<bool>,
    /// Chamado no Esc e no clique fora; quem usa põe `aberta` em falso.
    #[prop(into)]
    ao_fechar: Callback<()>,
    /// Nome lido pelo leitor de tela.
    rotulo: &'static str,
    #[prop(optional)] classe: &'static str,
    /// `alertdialog` quando pede uma decisão.
    #[prop(default = "dialog")]
    papel: &'static str,
    #[prop(default = true)] clique_fora: bool,
    #[prop(optional)] teste: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let no = NodeRef::<Dialog>::new();
    let conteudo = StoredValue::new(children);
    // O navegador avisa depois: quem usa a janela já pode ter saído da página.
    let na_tela = move || aberta.try_get_untracked() == Some(true);
    Effect::new(move |_| {
        let Some(janela) = no.get() else { return };
        if !aberta.get() {
            janela.close();
            return;
        }
        // No quadro seguinte o conteúdo já existe, e o navegador acha o que focar.
        request_animation_frame(move || {
            if na_tela() && !janela.open() {
                // Falha só com a janela fora da página.
                let _ = janela.show_modal();
            }
        });
    });
    // O fundo é do próprio `<dialog>`: clique nele tem a janela como alvo; no conteúdo, não.
    let no_fundo = move |ev: leptos::ev::MouseEvent| {
        let alvo = ev.target();
        let janela = no.get_untracked();
        clique_fora
            && alvo.is_some_and(|a| {
                janela.is_some_and(|j| AsRef::<web_sys::EventTarget>::as_ref(&*j) == &a)
            })
    };
    view! {
        <dialog
            node_ref=no
            class=format!("janela {classe}")
            role=papel
            aria-label=rotulo
            on:cancel=move |ev: web_sys::Event| {
                ev.prevent_default();
                ao_fechar.run(());
            }
            on:close=move |_: web_sys::Event| {
                if na_tela() {
                    ao_fechar.run(());
                }
            }
            on:mousedown=move |ev| {
                if no_fundo(ev) {
                    ao_fechar.run(());
                }
            }
        >
            <Show when=move || aberta.get()>
                <div class="janela-corpo" data-teste=teste>{conteudo.with_value(|c| c())}</div>
            </Show>
        </dialog>
    }
}
