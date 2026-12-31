//! Terminais ao vivo (32.13 lote 2): os programas de linha de comando (claude, codex...) que o
//! serviço de fundo abriu, com o estado de cada um e um selo "esperando você".
//!
//! Lê `GET /api/v1/terminais` e fecha com `DELETE /api/v1/terminais/:id`. [`ler`],
//! [`esperando`] e [`rotulo`] são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

/// Um terminal da lista.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub id: String,
    pub programa: String,
    pub pasta: String,
    pub estado: String,
    pub codigo_saida: Option<i64>,
    pub visto: bool,
}

fn prioridade(estado: &str, visto: bool) -> usize {
    match estado {
        "esperando_voce" => 0,
        "trabalhando" => 1,
        "ocioso" => 2,
        "terminou" if !visto => 3,
        "terminou" => 5,
        _ => 4,
    }
}

fn texto(item: &Value, campo: &str) -> String {
    item[campo].as_str().unwrap_or_default().to_string()
}

/// Os terminais da resposta, quem espera por você primeiro; itens sem id ficam de fora.
pub fn ler(v: &Value) -> Vec<Linha> {
    let mut linhas: Vec<Linha> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(Linha {
                id: item["id"].as_str()?.to_string(),
                programa: texto(item, "programa"),
                pasta: texto(item, "pasta"),
                estado: texto(item, "estado"),
                codigo_saida: item["codigo_saida"].as_i64(),
                visto: item["visto"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    linhas.sort_by(|a, b| {
        prioridade(&a.estado, a.visto)
            .cmp(&prioridade(&b.estado, b.visto))
            .then_with(|| a.id.cmp(&b.id))
    });
    linhas
}

/// Quantos terminais esperam uma resposta sua.
pub fn esperando(linhas: &[Linha]) -> usize {
    linhas
        .iter()
        .filter(|l| l.estado == "esperando_voce")
        .count()
}

/// O estado em palavras.
pub fn rotulo(estado: &str) -> &'static str {
    match estado {
        "esperando_voce" => crate::t!("Esperando você", "Waiting for you"),
        "trabalhando" => crate::t!("Trabalhando", "Working"),
        "ocioso" => crate::t!("Parado", "Idle"),
        "terminou" => crate::t!("Terminou", "Finished"),
        _ => "?",
    }
}

/// A lista de terminais ao vivo, com o selo de quantos esperam por você.
#[component]
pub fn Terminais() -> impl IntoView {
    let dados = RwSignal::new(None::<Result<Vec<Linha>, String>>);
    let carregar = move || {
        spawn_local(async move {
            let r = crate::gateway_http::get_json::<Value>("/api/v1/terminais").await;
            dados.set(Some(
                r.map(|v| ler(&v))
                    .map_err(|e| crate::ui_error::report("terminais", &e)),
            ));
        });
    };
    carregar();
    let fechar = move |id: String| {
        spawn_local(async move {
            let url = format!("/api/v1/terminais/{}", crate::auth::url_encode(&id));
            if crate::gateway_http::delete_http::<Value>(&url)
                .await
                .is_ok()
            {
                carregar();
            }
        });
    };
    let marcar_visto = move |id: String| {
        spawn_local(async move {
            let url = format!("/api/v1/terminais/{}/visto", crate::auth::url_encode(&id));
            if crate::gateway_http::post_json_http::<_, Value>(&url, &Value::Null)
                .await
                .is_ok()
            {
                carregar();
            }
        });
    };
    view! {
        <section class="terminais">
            <h4>{crate::t!("Terminais ao vivo", "Live terminals")}</h4>
            <button type="button" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
            {move || match dados.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(linhas)) if linhas.is_empty() => view! {
                    <p class="muted">{crate::t!("Nenhum terminal aberto.", "No terminal open.")}</p>
                }.into_any(),
                Some(Ok(linhas)) => {
                    let n = esperando(&linhas);
                    view! {
                        {(n > 0).then(|| view! {
                            <span class="selo-esperando" role="status">
                                {format!("{n} {}", crate::t!("esperando você", "waiting for you"))}
                            </span>
                        })}
                        <table class="tabela-comparacao">
                            <thead><tr>
                                <th scope="col">{crate::t!("Programa", "Program")}</th>
                                <th scope="col">{crate::t!("Pasta", "Folder")}</th>
                                <th scope="col">{crate::t!("Estado", "State")}</th>
                                <th scope="col">{crate::t!("Ação", "Action")}</th>
                            </tr></thead>
                            <tbody>
                                {linhas.into_iter().map(|l| {
                                    let classe = if l.estado == "esperando_voce" { "linha-esperando" } else { "" };
                                    let terminou = l.estado == "terminou";
                                    let id = l.id.clone();
                                    let id_visto = l.id.clone();
                                    view! {
                                        <tr class=classe>
                                            <td>{l.programa}</td>
                                            <td>{l.pasta}</td>
                                            <td>{rotulo(&l.estado)}</td>
                                            <td>
                                                <button type="button" disabled=terminou on:click=move |_| fechar(id.clone())>
                                                    {crate::t!("Fechar", "Close")}
                                                </button>
                                                {(terminou && !l.visto).then(|| view! {
                                                    <button type="button" on:click=move |_| marcar_visto(id_visto.clone())>
                                                        {crate::t!("Já vi", "Seen it")}
                                                    </button>
                                                })}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn linha(id: &str, estado: &str) -> Linha {
        Linha {
            id: id.into(),
            programa: "claude".into(),
            pasta: "/p".into(),
            estado: estado.into(),
            codigo_saida: None,
            visto: false,
        }
    }

    #[test]
    fn ler_ordena_por_estado_e_id() {
        let v = json!([
            {"id": "t-2", "programa": "B", "pasta": "/b", "estado": "trabalhando"},
            {"id": "t-1", "programa": "A", "pasta": "/a", "estado": "esperando_voce"},
            {"id": "t-3", "programa": "C", "pasta": "/c", "estado": "terminou", "codigo_saida": 0},
            {"id": "t-4", "programa": "D", "pasta": "/d", "estado": "ocioso"},
            {"id": "t-5", "programa": "E", "pasta": "/e", "estado": "novo"},
            {"id": "t-0", "programa": "F", "pasta": "/f", "estado": "trabalhando"}
        ]);
        let linhas = ler(&v);
        let ids: Vec<&str> = linhas.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["t-1", "t-0", "t-2", "t-4", "t-3", "t-5"]);
        assert_eq!(linhas[4].codigo_saida, Some(0));
        assert_eq!(linhas[0].programa, "A");
    }

    #[test]
    fn terminou_visto_fica_por_ultimo() {
        let v = json!([
            {"id": "t-1", "programa": "A", "pasta": "/a", "estado": "terminou", "visto": true},
            {"id": "t-2", "programa": "B", "pasta": "/b", "estado": "terminou", "visto": false},
            {"id": "t-3", "programa": "C", "pasta": "/c", "estado": "ocioso"}
        ]);
        let linhas = ler(&v);
        let ids: Vec<&str> = linhas.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["t-3", "t-2", "t-1"]);
    }

    #[test]
    fn ler_ignora_item_sem_id_e_nao_array() {
        let v =
            json!([{"programa": "X", "estado": "trabalhando"}, {"id": "t-1", "estado": "ocioso"}]);
        let linhas = ler(&v);
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].pasta, "");
        assert!(ler(&json!({"id": "t-1"})).is_empty());
        assert!(ler(&Value::Null).is_empty());
    }

    #[test]
    fn conta_quem_espera() {
        let l = [
            linha("t-1", "esperando_voce"),
            linha("t-2", "trabalhando"),
            linha("t-3", "esperando_voce"),
        ];
        assert_eq!(esperando(&l), 2);
        assert_eq!(esperando(&[]), 0);
    }

    #[test]
    fn rotulos() {
        assert_eq!(rotulo("esperando_voce"), "Esperando você");
        assert_eq!(rotulo("ocioso"), "Parado");
        assert_eq!(rotulo("outro"), "?");
    }
}
