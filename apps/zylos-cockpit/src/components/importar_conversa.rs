//! Importar uma conversa exportada (aba Threads): sessão solta ou conversa de projeto.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::gateway_http::{get_json_detalhado, post_json_detalhado};

/// Tamanho máximo do arquivo, antes de ler o conteúdo.
const TAMANHO_MAXIMO: f64 = 10.0 * 1024.0 * 1024.0;

/// Formato do arquivo de sessão (mesmo valor de `FORMATO_SESSAO` no gateway).
const FORMATO_SESSAO: &str = "zylos-sessao-v1";

/// O que o arquivo traz, pelo campo `formato`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tipo {
    /// Sessão solta: vai para `POST /api/v1/threads/importar`.
    Sessao,
    /// Conversa de projeto: vai para `POST /api/v1/projetos/<nome>/conversas/importar`.
    ConversaProjeto,
}

/// Diz o tipo pelo que o arquivo traz: a sessão tem `formato`; a conversa de projeto
/// (`ConversaExportada`) tem `versao`, `tarefa` e `mensagens`. `None` quando não é nenhum.
pub fn tipo_do_arquivo(arquivo: &Value) -> Option<Tipo> {
    if arquivo.get("formato").and_then(Value::as_str) == Some(FORMATO_SESSAO) {
        return Some(Tipo::Sessao);
    }
    ["versao", "tarefa", "mensagens"]
        .iter()
        .all(|c| arquivo.get(c).is_some())
        .then_some(Tipo::ConversaProjeto)
}

/// Um projeto da lista de `GET /api/v1/projetos`.
#[derive(Debug, Clone, Deserialize)]
struct Projeto {
    nome: String,
}

/// Resposta de `GET /api/v1/projetos`.
#[derive(Debug, Clone, Deserialize)]
struct ListaProjetos {
    #[serde(default)]
    projetos: Vec<Projeto>,
}

/// Tela de importar uma conversa de um arquivo `.json`.
#[component]
pub fn ImportarConversa(ao_importar: Callback<()>) -> impl IntoView {
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let projetos = RwSignal::new(Vec::<String>::new());
    let projeto = RwSignal::new(String::new());
    let aguardando_projeto = RwSignal::new(false);
    let arquivo = RwSignal::new(None::<Value>);

    let escolher = move |ev: leptos::ev::Event| {
        let Some(arquivo_dom) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            .and_then(|i| i.files())
            .and_then(|f| f.get(0))
        else {
            return;
        };
        if arquivo_dom.size() > TAMANHO_MAXIMO {
            erro.try_set(Some(
                crate::t!("O arquivo passa de 10 MB.", "The file is over 10 MB.").to_string(),
            ));
            return;
        }
        ocupado.try_set(true);
        erro.try_set(None);
        leptos::task::spawn_local(async move {
            let texto = match JsFuture::from(arquivo_dom.text()).await {
                Ok(v) => v.as_string().unwrap_or_default(),
                Err(_) => {
                    erro.try_set(Some(
                        crate::t!("Não consegui ler o arquivo.", "Could not read the file.")
                            .to_string(),
                    ));
                    ocupado.try_set(false);
                    return;
                }
            };
            let valor: Value = match serde_json::from_str(&texto) {
                Ok(v) => v,
                Err(_) => {
                    erro.try_set(Some(
                        crate::t!(
                            "O arquivo não é um JSON válido.",
                            "The file is not valid JSON."
                        )
                        .to_string(),
                    ));
                    ocupado.try_set(false);
                    return;
                }
            };
            match tipo_do_arquivo(&valor) {
                Some(Tipo::Sessao) => {
                    if let Err(e) =
                        post_json_detalhado::<_, Value>("/api/v1/threads/importar", &valor).await
                    {
                        erro.try_set(Some(e));
                    } else {
                        arquivo.try_set(None);
                        ao_importar.run(());
                    }
                }
                Some(Tipo::ConversaProjeto) => {
                    arquivo.try_set(Some(valor));
                    match get_json_detalhado::<ListaProjetos>("/api/v1/projetos").await {
                        Ok(lista) => {
                            let nomes: Vec<String> =
                                lista.projetos.into_iter().map(|p| p.nome).collect();
                            projetos.try_set(nomes);
                            aguardando_projeto.try_set(true);
                        }
                        Err(e) => {
                            erro.try_set(Some(e));
                        }
                    }
                }
                None => {
                    erro.try_set(Some(
                        crate::t!(
                            "Este arquivo não é uma conversa exportada.",
                            "This file is not an exported conversation."
                        )
                        .to_string(),
                    ));
                }
            }
            ocupado.try_set(false);
        });
    };

    let importar_projeto = move |_| {
        let Some(valor) = arquivo.get_untracked() else {
            return;
        };
        let nome = projeto.get_untracked();
        if nome.is_empty() {
            erro.try_set(Some(
                crate::t!("Escolha o projeto.", "Choose the project.").to_string(),
            ));
            return;
        }
        ocupado.try_set(true);
        erro.try_set(None);
        let caminho = format!(
            "/api/v1/projetos/{}/conversas/importar",
            crate::auth::url_encode(&nome)
        );
        leptos::task::spawn_local(async move {
            match post_json_detalhado::<_, Value>(&caminho, &valor).await {
                Ok(_) => {
                    arquivo.try_set(None);
                    aguardando_projeto.try_set(false);
                    projeto.try_set(String::new());
                    ao_importar.run(());
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        <section class="pref-secao pref-corpo" data-teste="importar-conversa">
            <h3>{crate::t!("Importar conversa", "Import conversation")}</h3>
            <p class="muted">{crate::t!(
                "Traga uma conversa guardada em um arquivo. Escolha o arquivo e a conversa entra na lista.",
                "Bring a conversation saved in a file. Choose the file and the conversation joins the list."
            )}</p>
            <label>{crate::t!("Arquivo da conversa", "Conversation file")}
                <input class="input" type="file" accept=".json,application/json" data-teste="arquivo" on:change=escolher disabled=move || ocupado.get() />
            </label>
            {move || aguardando_projeto.get().then(|| view! {
                <label>{crate::t!("Projeto", "Project")}
                    <select class="input" data-teste="projeto" prop:value=move || projeto.get() on:change=move |ev| projeto.set(event_target_value(&ev))>
                        <option value="">{crate::t!("Escolha o projeto", "Choose the project")}</option>
                        {move || projetos.get().into_iter().map(|nome| {
                            let valor = nome.clone();
                            view! { <option value=valor>{nome}</option> }
                        }).collect_view()}
                    </select>
                </label>
                <button class="btn btn-sm" data-teste="importar-projeto" disabled=move || ocupado.get() on:click=importar_projeto>
                    {crate::t!("Importar", "Import")}
                </button>
            })}
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn sessao_e_conversa_de_projeto() {
        assert_eq!(
            tipo_do_arquivo(&json!({"formato": "zylos-sessao-v1"})),
            Some(Tipo::Sessao)
        );
        assert_eq!(
            tipo_do_arquivo(
                &json!({"versao": 1, "projeto": "site", "tarefa": {}, "mensagens": []})
            ),
            Some(Tipo::ConversaProjeto)
        );
    }

    #[test]
    fn outro_json_nao_e_conversa() {
        assert_eq!(tipo_do_arquivo(&json!({})), None);
        assert_eq!(tipo_do_arquivo(&json!({"formato": "outro"})), None);
        assert_eq!(tipo_do_arquivo(&json!([1, 2])), None);
    }
}
