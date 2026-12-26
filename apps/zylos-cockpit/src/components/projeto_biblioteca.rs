//! Biblioteca do projeto (31.10): todos os arquivos que as conversas entregaram, do mais novo ao
//! mais antigo, com a conversa de onde cada um veio, e as páginas publicadas.
//!
//! Vive no módulo `extras`, montada pela aba Projetos com a chave `biblioteca:<projeto>`.

use leptos::prelude::*;
use serde_json::Value;

use super::projetos_panel::{anexos_da_mensagem, data_no_fuso};
use crate::auth::url_encode;
use crate::gateway_http::{api_url, baixar, get_json};
use crate::ui_error::user_message;

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Os arquivos com `filtro` no caminho (sem diferenciar maiúsculas), do mais novo ao mais antigo;
/// empate pelo caminho.
pub fn arquivos_filtrados(arquivos: &[Value], filtro: &str) -> Vec<Value> {
    let filtro = filtro.trim().to_lowercase();
    let mut v: Vec<Value> = arquivos
        .iter()
        .filter(|a| txt(&a["caminho"]).to_lowercase().contains(&filtro))
        .cloned()
        .collect();
    v.sort_by(|a, b| {
        let chave = |x: &Value| (txt(&x["em"]), txt(&x["caminho"]));
        let ((em_a, caminho_a), (em_b, caminho_b)) = (chave(a), chave(b));
        em_b.cmp(&em_a).then(caminho_a.cmp(&caminho_b))
    });
    v
}

/// "512 B", "1,5 KB", "3,2 MB".
pub fn tamanho_legivel(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut valor = bytes as f64 / 1024.0;
    let mut unidade = "KB";
    for maior in ["MB", "GB"] {
        if valor < 1024.0 {
            break;
        }
        valor /= 1024.0;
        unidade = maior;
    }
    let mut texto = format!("{valor:.1} {unidade}");
    if !crate::i18n::ingles() {
        texto = texto.replace('.', ",");
    }
    texto
}

/// O que dizer dos arquivos que estão na pasta do projeto e não entram na lista.
pub fn aviso_de_recusados(n: u64) -> Option<String> {
    match n {
        0 => None,
        1 => Some(
            crate::t!(
                "1 arquivo da pasta não aparece por causa do nome. Renomeie sem sinais como : * ? e sem ponto ou espaço no fim.",
                "1 file in the folder is not shown because of its name. Rename it without signs like : * ? and without a dot or space at the end."
            )
            .to_string(),
        ),
        n => Some(crate::tf!(
            "{} arquivos da pasta não aparecem por causa do nome. Renomeie sem sinais como : * ? e sem ponto ou espaço no fim.",
            "{} files in the folder are not shown because of their names. Rename them without signs like : * ? and without a dot or space at the end.",
            n
        )),
    }
}

/// O que abrir em `projeto` para chegar à mensagem que trouxe o arquivo.
pub fn destino_da_origem(projeto: &str, origem: &Value) -> String {
    let numero = |campo: &str| {
        origem[campo]
            .as_u64()
            .map(|n| n.to_string())
            .unwrap_or_default()
    };
    format!("{projeto}/{}/{}", numero("conversa"), numero("mensagem"))
}

/// O nome da conversa de onde o arquivo veio.
fn rotulo_da_origem(origem: &Value) -> String {
    match (origem["titulo"].as_str(), origem["conversa"].as_u64()) {
        (Some(t), _) if !t.is_empty() => t.to_string(),
        (_, Some(n)) => crate::tf!("Conversa #{}", "Conversation #{}", n),
        _ => crate::t!("Chat do projeto", "Project chat").to_string(),
    }
}

#[component]
pub fn BibliotecaDoProjeto(projeto: String) -> impl IntoView {
    let projeto = StoredValue::new(projeto);
    let base = move || format!("/api/v1/projetos/{}", url_encode(&projeto.get_value()));
    let arquivos = RwSignal::new(None::<Vec<Value>>);
    let recusados = RwSignal::new(0_u64);
    let paginas = RwSignal::new(Vec::<Value>::new());
    let deslocamento = RwSignal::new(0_i64);
    let filtro = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);

    let carregar = move || {
        falha.set(None);
        // Lido já: se a pessoa trocar de aba no meio do pedido, `projeto` não existe mais.
        let base = base();
        wasm_bindgen_futures::spawn_local(async move {
            match get_json::<Value>(&format!("{base}/biblioteca")).await {
                Ok(v) => {
                    deslocamento.set(v["deslocamento_min"].as_i64().unwrap_or(0));
                    recusados.set(v["recusados"].as_u64().unwrap_or(0));
                    arquivos.set(Some(v["arquivos"].as_array().cloned().unwrap_or_default()));
                }
                Err(e) => falha.set(Some(user_message(&e))),
            }
            match get_json::<Value>(&format!("{base}/artefatos")).await {
                Ok(v) => paginas.set(v["artefatos"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(user_message(&e))),
            }
        });
    };
    carregar();

    let baixar_arquivo = move |caminho: String| {
        // O mesmo endereço do anexo no chat.
        let mensagem = serde_json::json!({ "anexos": [caminho] });
        let Some((nome, rota)) = anexos_da_mensagem(&mensagem, &base()).pop() else {
            return;
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let erro = |status, _: &str| user_message(&format!("HTTP {status}"));
            let r = match api_url(&rota) {
                Ok(url) => baixar(&url, &nome, "", erro).await,
                Err(e) => Err(user_message(&e)),
            };
            falha.set(r.err());
        });
    };

    let linha = move |a: Value| {
        let caminho = txt(&a["caminho"]);
        let (pasta, nome) = match caminho.rsplit_once('/') {
            Some((p, n)) => (format!("{p}/"), n.to_string()),
            None => (String::new(), caminho.clone()),
        };
        let origem = (!a["origem"].is_null()).then(|| {
            let destino = destino_da_origem(&projeto.get_value(), &a["origem"]);
            view! {
                <button class="btn btn-link"
                    on:click=move |_| crate::nativo::pedir_abertura("projeto", &destino)>
                    {rotulo_da_origem(&a["origem"])}
                </button>
            }
        });
        view! {
            <tr>
                <td>
                    <span class="muted">{pasta}</span>
                    <button class="btn btn-link" title={crate::t!("Baixar", "Download")}
                        on:click=move |_| baixar_arquivo(caminho.clone())>{nome}</button>
                </td>
                <td>{tamanho_legivel(a["tamanho"].as_u64().unwrap_or(0))}</td>
                <td>{data_no_fuso(a["em"].as_str().unwrap_or_default(), deslocamento.get())}</td>
                <td>{origem}</td>
            </tr>
        }
    };

    let tabela =
        move || {
            let Some(todos) = arquivos.get() else {
                return falha.get().is_none().then(|| {
                    view! { <p class="muted">{crate::t!("Carregando…", "Loading…")}</p> }.into_any()
                });
            };
            if todos.is_empty() {
                return Some(
                    view! {
                        <p class="muted">{crate::t!(
                            "Nenhum arquivo ainda. O que as conversas entregarem aparece aqui.",
                            "No files yet. What the conversations deliver shows up here."
                        )}</p>
                    }
                    .into_any(),
                );
            }
            let vistos = arquivos_filtrados(&todos, &filtro.get());
            Some(view! {
            <p class="muted" role="status">
                {crate::tf!("{} de {} arquivos", "{} of {} files", vistos.len(), todos.len())}
            </p>
            <table class="projeto-tabela">
                <thead><tr>
                    <th>{crate::t!("Arquivo", "File")}</th>
                    <th>{crate::t!("Tamanho", "Size")}</th>
                    <th>{crate::t!("Data", "Date")}</th>
                    <th>{crate::t!("De onde veio", "Where it came from")}</th>
                </tr></thead>
                <tbody>{vistos.into_iter().map(linha).collect_view()}</tbody>
            </table>
        }.into_any())
        };

    let lista_de_paginas = move || {
        let v = paginas.get();
        (!v.is_empty()).then(|| {
            view! {
                <h3>{crate::t!("Páginas publicadas", "Published pages")}</h3>
                <ul>
                    {v.into_iter().map(|p| {
                        let rota = format!("{}/artefatos/{}", base(), url_encode(&txt(&p["slug"])));
                        let href = api_url(&rota).unwrap_or(rota);
                        view! { <li><a href=href target="_blank" rel="noopener">{txt(&p["titulo"])}</a></li> }
                    }).collect_view()}
                </ul>
            }
        })
    };

    view! {
        <section aria-label={crate::t!("Biblioteca", "Library")}>
            <div class="timeline-row">
                <input class="input" type="search" aria-label={crate::t!("Filtrar por nome", "Filter by name")}
                    placeholder={crate::t!("Filtrar por nome", "Filter by name")}
                    prop:value=move || filtro.get()
                    on:input=move |ev| filtro.set(event_target_value(&ev)) />
                <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
            </div>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            {tabela}
            {move || aviso_de_recusados(recusados.get()).map(|a| view! { <p class="muted" role="status">{a}</p> })}
            {lista_de_paginas}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn aviso_de_recusados_singular_e_plural() {
        assert_eq!(aviso_de_recusados(0), None);
        assert_eq!(
            aviso_de_recusados(1),
            Some("1 arquivo da pasta não aparece por causa do nome. Renomeie sem sinais como : * ? e sem ponto ou espaço no fim.".to_string())
        );
        assert_eq!(
            aviso_de_recusados(3),
            Some("3 arquivos da pasta não aparecem por causa do nome. Renomeie sem sinais como : * ? e sem ponto ou espaço no fim.".to_string())
        );
    }

    #[test]
    fn tamanhos() {
        assert_eq!(tamanho_legivel(1023), "1023 B");
        assert_eq!(tamanho_legivel(1536), "1,5 KB");
        assert_eq!(tamanho_legivel(3_400_000), "3,2 MB");
        assert_eq!(tamanho_legivel(5 << 40), "5120,0 GB");
    }

    #[test]
    fn mais_novo_primeiro_e_filtro_no_caminho() {
        let arquivos = [
            json!({"caminho": "relatorios/inicio.md", "em": "2026-12-25T11:00:00Z"}),
            json!({"caminho": "relatorios/fim.md", "em": "2026-12-25T11:00:00Z"}),
            json!({"caminho": "notas.md", "em": "2026-12-26T09:00:00Z"}),
        ];
        let caminhos = |filtro| {
            arquivos_filtrados(&arquivos, filtro)
                .iter()
                .map(|a| txt(&a["caminho"]))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            caminhos(""),
            ["notas.md", "relatorios/fim.md", "relatorios/inicio.md"]
        );
        assert_eq!(
            caminhos(" RELAT"),
            ["relatorios/fim.md", "relatorios/inicio.md"]
        );
    }

    #[test]
    fn destino_da_mensagem_de_origem() {
        assert_eq!(
            destino_da_origem("site", &json!({"mensagem": 9, "conversa": 7})),
            "site/7/9"
        );
        assert_eq!(
            destino_da_origem("site", &json!({"mensagem": 9, "conversa": null})),
            "site//9"
        );
    }
}
