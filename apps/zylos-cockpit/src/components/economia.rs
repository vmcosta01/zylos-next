//! Economia por ferramenta de uma execução (44.7): os bytes que cada ferramenta e subagente
//! produziu, os que foram ao modelo e a diferença em tokens e US$ por envio.
//!
//! Lê `GET /api/v1/execucoes/:id/economia`. [`ler`] e [`bytes`] são puras e testadas fora do
//! navegador.

use leptos::prelude::*;
use serde_json::Value;

/// Uma linha da tabela (uma ferramenta, um subagente ou o total).
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub chave: String,
    pub chamadas: u64,
    pub produzidos: u64,
    pub enviados: u64,
    pub tokens: i64,
    pub usd: Option<f64>,
}

fn linha(l: &Value) -> Linha {
    Linha {
        chave: l["chave"].as_str().unwrap_or_default().to_string(),
        chamadas: l["chamadas"].as_u64().unwrap_or(0),
        produzidos: l["produzidos"].as_u64().unwrap_or(0),
        enviados: l["enviados"].as_u64().unwrap_or(0),
        tokens: l["diferenca_tokens"].as_i64().unwrap_or(0),
        usd: l["diferenca_usd"].as_f64(),
    }
}

/// As linhas e o total; sem total (ou total sem chamadas), `None`.
pub fn ler(v: &Value) -> (Vec<Linha>, Option<Linha>) {
    let linhas = v["linhas"]
        .as_array()
        .into_iter()
        .flatten()
        .map(linha)
        .collect();
    let total = Some(linha(&v["total"])).filter(|t| t.chamadas > 0);
    (linhas, total)
}

/// Tamanho legível: "850 B", "12,3 KB", "4,1 MB".
pub fn bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    let x = n as f64;
    let texto = if x < KB {
        format!("{n} B")
    } else if x < KB * KB {
        format!("{:.1} KB", x / KB)
    } else {
        format!("{:.1} MB", x / (KB * KB))
    };
    texto.replace('.', ",")
}

fn usd(u: Option<f64>) -> String {
    u.map_or("—".to_string(), |v| format!("{v:.4}"))
}

fn celulas(l: Linha) -> impl IntoView {
    view! {
        <td>{l.chave}</td>
        <td>{l.chamadas}</td>
        <td>{bytes(l.produzidos)}</td>
        <td>{bytes(l.enviados)}</td>
        <td>{l.tokens}</td>
        <td>{usd(l.usd)}</td>
    }
}

/// A tabela de economia da execução `execucao_id`.
#[component]
pub fn Economia(execucao_id: String) -> impl IntoView {
    let dados = RwSignal::new(None::<Result<Value, String>>);
    wasm_bindgen_futures::spawn_local(async move {
        let url = format!(
            "/api/v1/execucoes/{}/economia",
            crate::auth::url_encode(&execucao_id)
        );
        dados.set(Some(crate::gateway_http::get_json::<Value>(&url).await));
    });
    view! {
        <section class="economia">
            <h4>{crate::t!("Economia por ferramenta", "Savings per tool")}</h4>
            {move || match dados.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(v)) => match ler(&v) {
                    (_, None) => view! {
                        <p class="muted">{crate::t!("Nenhuma chamada com contagem de bytes.", "No call with byte counts.")}</p>
                    }.into_any(),
                    (linhas, Some(total)) => view! {
                        <table class="tabela-comparacao">
                            <thead><tr>
                                <th scope="col">{crate::t!("Ferramenta", "Tool")}</th>
                                <th scope="col">{crate::t!("Chamadas", "Calls")}</th>
                                <th scope="col">{crate::t!("Produzidos", "Produced")}</th>
                                <th scope="col">{crate::t!("Enviados", "Sent")}</th>
                                <th scope="col">{crate::t!("Tokens poupados", "Tokens saved")}</th>
                                <th scope="col">{crate::t!("US$ poupados", "US$ saved")}</th>
                            </tr></thead>
                            <tbody>
                                {linhas.into_iter().map(|l| view! { <tr>{celulas(l)}</tr> }).collect_view()}
                            </tbody>
                            <tfoot><tr>{celulas(total)}</tr></tfoot>
                        </table>
                    }.into_any(),
                },
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_linhas_e_total() {
        let v = json!({
            "linhas": [
                {"chave": "arquivos.ler", "chamadas": 2, "produzidos": 41000, "enviados": 3000, "diferenca_tokens": 9500, "diferenca_usd": null},
                {"chave": "web.ler", "chamadas": 1, "produzidos": 100, "enviados": 500, "diferenca_tokens": -100, "diferenca_usd": 0.0015}
            ],
            "total": {"chave": "total", "chamadas": 3, "produzidos": 41100, "enviados": 3500, "diferenca_tokens": 9400, "diferenca_usd": 0.0015}
        });
        let (linhas, total) = ler(&v);
        assert_eq!(
            linhas[0],
            Linha {
                chave: "arquivos.ler".into(),
                chamadas: 2,
                produzidos: 41000,
                enviados: 3000,
                tokens: 9500,
                usd: None
            }
        );
        assert_eq!((linhas[1].tokens, linhas[1].usd), (-100, Some(0.0015)));
        assert_eq!(total.map(|t| (t.chamadas, t.tokens)), Some((3, 9400)));
        assert_eq!(ler(&json!({})), (vec![], None));
    }

    #[test]
    fn tamanhos_legiveis() {
        assert_eq!(bytes(850), "850 B");
        assert_eq!(bytes(12_595), "12,3 KB");
        assert_eq!(bytes(4_299_161), "4,1 MB");
    }
}
