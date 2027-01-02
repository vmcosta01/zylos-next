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

/// 104.3: o que dividir o trabalho entre ajudantes poupou e custou, e o aviso quando não valeu.
/// `None` sem ajudantes.
pub fn divisao(v: &Value) -> Option<(String, Option<&'static str>)> {
    let d = &v["divisao"];
    let n = d["ajudantes"].as_u64()?;
    let terminaram = d["terminaram"].as_u64().unwrap_or(0);
    let s = d["segundos_poupados"].as_f64().unwrap_or(0.0).round() as i64;
    let tempo = if s >= 0 {
        crate::tf!("poupou {s} s", "saved {s} s")
    } else {
        crate::tf!("demorou {} s a mais", "took {} s longer", -s)
    };
    let (criticos, passos) = (&d["passos_criticos"], &d["passos"]);
    let custo = match d["custo_ajudantes_usd"].as_f64() {
        Some(c) => format!("US$ {c:.4}"),
        None => crate::tf!("{} tokens", "{} tokens", d["tokens_ajudantes"]),
    };
    let texto = crate::tf!(
        "Ajudantes: {terminaram} de {n} terminaram. Dividir {tempo} e custou {custo}. Foram {passos} passos; o caminho mais longo teve {criticos}.",
        "Helpers: {terminaram} of {n} finished. Splitting {tempo} and cost {custo}. There were {passos} steps; the longest path had {criticos}."
    );
    let aviso = match d["aviso"].as_str() {
        Some("nao_terminaram") => Some(crate::t!(
            "Dividir não valeu: metade dos ajudantes, ou mais, não terminou.",
            "Splitting was not worth it: half of the helpers or more did not finish."
        )),
        Some("pouco_tempo") => Some(crate::t!(
            "Dividir não valeu: pedir e juntar as respostas levou quase todo o tempo poupado, ou mais.",
            "Splitting was not worth it: asking and merging the answers took nearly all the time saved, or more."
        )),
        _ => None,
    };
    Some((texto, aviso))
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
            {move || dados.get().and_then(Result::ok).as_ref().and_then(divisao).map(|(texto, aviso)| view! {
                <p class="divisao">{texto}</p>
                {aviso.map(|a| view! { <p role="status">{format!("⚠ {a}")}</p> })}
            })}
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
    fn divisao_mostra_tempo_custo_e_aviso() {
        let v = json!({"divisao": {
            "ajudantes": 3, "terminaram": 2, "passos": 20, "passos_criticos": 9,
            "segundos_poupados": 110.4, "custo_ajudantes_usd": 0.03, "tokens_ajudantes": 300,
            "aviso": null
        }});
        let (texto, aviso) = divisao(&v).unwrap();
        for trecho in [
            "2 de 3",
            "poupou 110 s",
            "US$ 0.0300",
            "20 passos",
            "teve 9",
        ] {
            assert!(texto.contains(trecho), "{trecho}: {texto}");
        }
        assert_eq!(aviso, None);

        let v = json!({"divisao": {
            "ajudantes": 2, "terminaram": 2, "passos": 4, "passos_criticos": 3,
            "segundos_poupados": -15.0, "custo_ajudantes_usd": null, "tokens_ajudantes": 300,
            "aviso": "pouco_tempo"
        }});
        let (texto, aviso) = divisao(&v).unwrap();
        assert!(
            texto.contains("demorou 15 s a mais") && texto.contains("300 tokens"),
            "{texto}"
        );
        assert!(aviso.unwrap().contains("não valeu"));
        assert_eq!(divisao(&json!({"divisao": null})), None);
    }

    #[test]
    fn tamanhos_legiveis() {
        assert_eq!(bytes(850), "850 B");
        assert_eq!(bytes(12_595), "12,3 KB");
        assert_eq!(bytes(4_299_161), "4,1 MB");
    }
}
