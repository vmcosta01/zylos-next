//! Lugar dos cartões do chat que pesam (perguntas dos servidores MCP, aprovação de
//! `.zylos/mcp.toml` e prévia do app). O app principal só pergunta ao gateway, a cada 5 s, se
//! há algo pendente; havendo, carrega o módulo extras e monta os cartões de verdade
//! (`chat-cartoes` em `src/bin/extras.rs`). Assim o módulo da abertura fica leve.

use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

/// As rotas consultadas e a lista de cada uma.
const FONTES: [(&str, &str); 3] = [
    ("/api/v1/mcp/perguntas", "perguntas"),
    ("/api/v1/mcp/projetos", "projetos"),
    ("/api/v1/previas", "previas"),
];

/// A resposta tem algum item na lista?
pub fn tem_itens(v: &Value, lista: &str) -> bool {
    v[lista].as_array().is_some_and(|l| !l.is_empty())
}

async fn algo_pendente() -> bool {
    for (rota, lista) in FONTES {
        if let Ok(v) = crate::gateway_http::get_json::<Value>(rota).await {
            if tem_itens(&v, lista) {
                return true;
            }
        }
    }
    false
}

#[component]
pub fn CartoesChat() -> impl IntoView {
    // Uma vez montado, fica: os cartões cuidam de sumir sozinhos quando não há nada.
    let montar = RwSignal::new(false);
    let conferir = move || {
        if montar.get_untracked() {
            return;
        }
        spawn_local(async move {
            if algo_pendente().await {
                montar.set(true);
            }
        });
    };
    conferir();
    super::vivo::repetir(std::time::Duration::from_secs(5), move || async move {
        conferir()
    });
    move || {
        montar
            .get()
            .then(|| view! { <super::extra_host::ExtraPorChave chave="chat-cartoes" /> })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn so_lista_com_itens_conta() {
        assert!(tem_itens(&json!({"previas": [{"chave": "a"}]}), "previas"));
        assert!(!tem_itens(&json!({"previas": []}), "previas"));
        assert!(!tem_itens(&json!({"erro": "x"}), "previas"));
    }
}
