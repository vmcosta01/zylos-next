//! Seletor do fluxo de trabalho no chat (F50.11), ao lado do seletor de modo.
//!
//! - Padrão: "Entender pelo texto". O gateway reconhece no pedido se é ideia, rascunho,
//!   revisão ou execução e o bot diz numa linha o que entendeu (`apps/zylos-gateway/src/fluxos.rs`).
//! - Escolher um fluxo força a escolha: a mensagem sai com `/ideia`, `/rascunho`, `/revisar`
//!   ou `/executar` na frente, como se a pessoa tivesse digitado a barra.
//! - Mensagem que já começa com `/` sai como está: o comando digitado vale mais.
//! - A escolha vale até a pessoa trocar e não fica guardada no navegador (cada conversa nova
//!   começa entendendo pelo texto).

use leptos::prelude::*;

/// Fluxos que dá para forçar: (comando, rótulo, explicação).
pub const FLUXOS: [(&str, &str, &str); 4] = [
    (
        "ideia",
        "Ideia",
        "Explora opções e perguntas, sem mudar nada",
    ),
    (
        "rascunho",
        "Rascunho",
        "Escreve um rascunho para você revisar antes de valer",
    ),
    (
        "revisar",
        "Revisar",
        "Aponta os problemas do mais grave ao menos grave, sem mudar nada",
    ),
    (
        "executar",
        "Executar",
        "Faz o que foi pedido e confere o resultado",
    ),
];

/// A mensagem que sai com o fluxo escolhido. Sem fluxo, fluxo desconhecido ou mensagem que já
/// começa com `/`, sai como está.
pub fn aplicar(fluxo: Option<&str>, texto: &str) -> String {
    match fluxo {
        Some(f)
            if FLUXOS.iter().any(|(c, _, _)| *c == f)
                && !texto.trim_start().starts_with('/')
                && !texto.trim().is_empty() =>
        {
            format!("/{f} {}", texto.trim_start())
        }
        _ => texto.to_string(),
    }
}

/// O fluxo escolhido no seletor (`None` = entender pelo texto).
#[derive(Clone, Copy)]
pub struct EscolhaFluxo {
    pub fluxo: RwSignal<Option<String>>,
}

impl EscolhaFluxo {
    pub fn nova() -> Self {
        EscolhaFluxo {
            fluxo: RwSignal::new(None),
        }
    }

    /// O fluxo deste momento, para a mensagem que está saindo.
    pub fn agora(self) -> Option<String> {
        self.fluxo.get_untracked()
    }
}

#[component]
pub fn SeletorFluxo(escolha: EscolhaFluxo) -> impl IntoView {
    let titulo = move || {
        escolha
            .fluxo
            .get()
            .and_then(|f| FLUXOS.iter().find(|(c, _, _)| *c == f))
            .map(|(_, _, d)| d.to_string())
            .unwrap_or_else(|| {
                "O zylos entende pelo texto se é ideia, rascunho, revisão ou execução".into()
            })
    };
    let opcoes = move || {
        let atual = escolha.fluxo.get();
        let mut v = vec![view! {
            <option value="" selected=atual.is_none()>{crate::t!("Entender pelo texto", "Understand from the text")}</option>
        }
        .into_any()];
        for (c, r, d) in FLUXOS {
            v.push(
                view! { <option value=c title=d selected=atual.as_deref() == Some(c)>{r}</option> }
                    .into_any(),
            );
        }
        v
    };
    view! {
        <div class="model-picker seletor-fluxo" role="group" aria-label={crate::t!("Fluxo de trabalho", "Work flow")}>
            <label class="model-picker-item" title=titulo>
                <i class="ph ph-signpost" aria-hidden="true"></i>
                <select
                    class="input input-sm"
                    aria-label={crate::t!("Fluxo de trabalho", "Work flow")}
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        escolha.fluxo.set((!v.is_empty()).then_some(v));
                    }
                >{opcoes}</select>
            </label>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplica_o_fluxo_escolhido() {
        assert_eq!(aplicar(None, "revise isto"), "revise isto");
        assert_eq!(aplicar(Some("revisar"), "  o plano"), "/revisar o plano");
        // O comando digitado vale mais que o seletor.
        assert_eq!(aplicar(Some("ideia"), "/plano faça X"), "/plano faça X");
        assert_eq!(aplicar(Some("inventado"), "x"), "x");
        assert_eq!(aplicar(Some("executar"), "  "), "  ");
    }
}
