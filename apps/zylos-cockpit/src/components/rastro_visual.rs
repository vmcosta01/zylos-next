//! Rastro visual de uma execução, no estilo do LangSmith (F23.9).
//!
//! Lê `GET /api/v1/execucoes/:id/rastro` (spans com as convenções GenAI do OpenTelemetry) e
//! desenha a cascata: uma faixa por span, com início e duração em escala, tokens e custo. Os
//! subagentes (execuções com `pai_id`) entram aninhados logo depois do passo que os criou.
//! Abrir um passo mostra os atributos e deixa "Bifurcar daqui". [`ComparacaoExecucoes`] põe
//! duas execuções lado a lado.
//!
//! [`faixas`], [`juntar_subagentes`], [`escala`] e [`comparar`] são puras e testadas fora do
//! navegador.

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use serde_json::Value;

/// Uma faixa da cascata.
#[derive(Debug, Clone, PartialEq)]
pub struct Faixa {
    /// 0 = a execução; 1 = passo dela; 2 = subagente; 3 = passo do subagente...
    pub nivel: usize,
    pub nome: String,
    /// `execucao`, `pensamento`, `ferramenta`, `aprovacao` ou `compactacao`.
    pub tipo: String,
    /// Milissegundos desde o começo da execução mostrada.
    pub inicio_ms: i64,
    pub duracao_ms: i64,
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub custo_usd: Option<f64>,
    pub erro: bool,
    /// O `passo` que `bifurcar` recebe (só nos passos da execução de cima).
    pub passo: Option<u32>,
    pub execucao_id: String,
    pub atributos: Value,
}

fn instante(v: &Value) -> Option<DateTime<Utc>> {
    v.as_str()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc))
}

/// As faixas de um rastro (`{"execucao_id", "spans": [...]}`), com tempo absoluto em ms.
fn faixas_absolutas(rastro: &Value, nivel_base: usize) -> Vec<(i64, Faixa)> {
    let id = rastro["execucao_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    rastro["spans"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let ini = instante(&s["inicio"])?;
            let fim = instante(&s["fim"]).unwrap_or(ini).max(ini);
            let a = &s["atributos"];
            let raiz = s["pai_id"].is_null();
            Some((
                ini.timestamp_millis(),
                Faixa {
                    nivel: nivel_base + usize::from(!raiz),
                    nome: s["nome"].as_str().unwrap_or_default().to_string(),
                    tipo: s["tipo"].as_str().unwrap_or_default().to_string(),
                    inicio_ms: 0,
                    duracao_ms: (fim - ini).num_milliseconds(),
                    tokens_entrada: a["gen_ai.usage.input_tokens"].as_u64().unwrap_or(0),
                    tokens_saida: a["gen_ai.usage.output_tokens"].as_u64().unwrap_or(0),
                    custo_usd: a["zylos.custo_usd"].as_f64(),
                    erro: s["erro"].as_bool().unwrap_or(false),
                    passo: if raiz {
                        None
                    } else {
                        a["zylos.passo"].as_u64().map(|p| p as u32)
                    },
                    execucao_id: id.clone(),
                    atributos: a.clone(),
                },
            ))
        })
        .collect()
}

/// As faixas de um rastro, com o tempo contado do começo do primeiro span.
pub fn faixas(rastro: &Value) -> Vec<Faixa> {
    juntar_subagentes(rastro, &[])
}

/// O rastro de cima com os rastros dos subagentes aninhados: cada subagente entra logo
/// depois do último passo que começou antes dele, um nível abaixo, e seus passos não
/// ganham `passo` (bifurcar é sempre na execução de cima).
pub fn juntar_subagentes(rastro: &Value, filhos: &[Value]) -> Vec<Faixa> {
    let mut v = faixas_absolutas(rastro, 0);
    let mut blocos: Vec<(i64, Vec<(i64, Faixa)>)> = filhos
        .iter()
        .map(|f| {
            let mut b = faixas_absolutas(f, 2);
            for (_, x) in &mut b {
                x.passo = None;
            }
            let ini = b.first().map(|(t, _)| *t).unwrap_or(i64::MAX);
            (ini, b)
        })
        .filter(|(_, b)| !b.is_empty())
        .collect();
    blocos.sort_by_key(|(t, _)| *t);
    for (ini, bloco) in blocos {
        // Depois do último passo (nível 1) que começou até o subagente começar.
        let pos = v
            .iter()
            .rposition(|(t, f)| f.nivel == 1 && *t <= ini)
            .map(|i| {
                // Pula subagentes já postos depois desse passo.
                let mut j = i + 1;
                while j < v.len() && v[j].1.nivel >= 2 {
                    j += 1;
                }
                j
            })
            .unwrap_or(v.len());
        v.splice(pos..pos, bloco);
    }
    let t0 = v.iter().map(|(t, _)| *t).min().unwrap_or(0);
    v.into_iter()
        .map(|(t, mut f)| {
            f.inicio_ms = t - t0;
            f
        })
        .collect()
}

/// Posição e largura de cada faixa, em % da execução inteira (largura mínima de 0,5%).
pub fn escala(faixas: &[Faixa]) -> Vec<(f64, f64)> {
    let total = faixas
        .iter()
        .map(|f| f.inicio_ms + f.duracao_ms)
        .max()
        .unwrap_or(0)
        .max(1) as f64;
    faixas
        .iter()
        .map(|f| {
            let esq = (f.inicio_ms as f64 / total * 100.0).clamp(0.0, 100.0);
            let larg = (f.duracao_ms as f64 / total * 100.0).clamp(0.5, 100.0 - esq.min(99.5));
            (esq, larg)
        })
        .collect()
}

/// Duração legível (`850 ms`, `2,4 s`, `1 min 05 s`).
pub fn duracao(ms: i64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1000.0).replace('.', ",")
    } else {
        format!("{} min {:02} s", ms / 60_000, (ms % 60_000) / 1000)
    }
}

/// Uma linha da comparação: métrica, valor de A, valor de B e a diferença B − A.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparacao {
    pub metrica: &'static str,
    pub a: String,
    pub b: String,
    pub diferenca: String,
}

fn numeros(e: &Value) -> [f64; 6] {
    let g = &e["gasto"];
    let dur = match (instante(&e["criada_em"]), instante(&e["atualizada_em"])) {
        (Some(a), Some(b)) => (b - a).num_milliseconds().max(0) as f64,
        _ => 0.0,
    };
    [
        dur,
        e["passos"].as_array().map(|p| p.len()).unwrap_or(0) as f64,
        g["chamadas_ferramenta"].as_f64().unwrap_or(0.0),
        g["tokens_entrada"].as_f64().unwrap_or(0.0),
        g["tokens_saida"].as_f64().unwrap_or(0.0),
        g["custo_usd"].as_f64().unwrap_or(0.0),
    ]
}

/// Compara duas execuções (o corpo de `GET /execucoes/:id`).
pub fn comparar(a: &Value, b: &Value) -> Vec<Comparacao> {
    let (na, nb) = (numeros(a), numeros(b));
    let rotulos = [
        "Duração",
        "Passos",
        "Ferramentas",
        "Tokens de entrada",
        "Tokens de saída",
        "Custo",
    ];
    let mostrar = |i: usize, x: f64| match i {
        0 => duracao(x as i64),
        5 => format!("US$ {x:.4}"),
        _ => format!("{}", x as i64),
    };
    let mut v: Vec<Comparacao> = (0..6)
        .map(|i| {
            let d = nb[i] - na[i];
            let sinal = if d > 0.0 {
                "+"
            } else if d < 0.0 {
                "−"
            } else {
                ""
            };
            Comparacao {
                metrica: rotulos[i],
                a: mostrar(i, na[i]),
                b: mostrar(i, nb[i]),
                diferenca: if d == 0.0 {
                    "igual".into()
                } else {
                    format!("{sinal}{}", mostrar(i, d.abs()))
                },
            }
        })
        .collect();
    let estado = |e: &Value| e["estado"].as_str().unwrap_or_default().to_string();
    v.push(Comparacao {
        metrica: "Estado",
        a: estado(a),
        b: estado(b),
        diferenca: if estado(a) == estado(b) {
            "igual".into()
        } else {
            "diferente".into()
        },
    });
    v
}

fn enc(s: &str) -> String {
    crate::auth::url_encode(s)
}

/// Busca o rastro de `id` e o dos subagentes listados em `filhos`.
async fn buscar(id: String, filhos: Vec<String>) -> Result<Vec<Faixa>, String> {
    let raiz =
        crate::gateway_http::get_json::<Value>(&format!("/api/v1/execucoes/{}/rastro", enc(&id)))
            .await?;
    let mut rastros = Vec::new();
    for f in filhos {
        if let Ok(r) =
            crate::gateway_http::get_json::<Value>(&format!("/api/v1/execucoes/{}/rastro", enc(&f)))
                .await
        {
            rastros.push(r);
        }
    }
    Ok(juntar_subagentes(&raiz, &rastros))
}

/// A cascata de spans de uma execução. `bifurcar` recebe o número do passo.
#[component]
pub fn RastroVisual(
    execucao_id: String,
    /// Ids das execuções filhas (subagentes) desta.
    filhos: Vec<String>,
    #[prop(optional)] bifurcar: Option<Callback<u32>>,
) -> impl IntoView {
    let dados = RwSignal::new(None::<Result<Vec<Faixa>, String>>);
    let aberta = RwSignal::new(None::<usize>);
    wasm_bindgen_futures::spawn_local(async move {
        dados.set(Some(buscar(execucao_id, filhos).await));
    });
    view! {
        <div class="rastro">
            {move || match dados.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo o rastro...", "Reading the trace...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(f)) if f.is_empty() => view! { <p class="muted">{crate::t!("Sem spans.", "No spans.")}</p> }.into_any(),
                Some(Ok(f)) => {
                    let pos = escala(&f);
                    let total = f.iter().map(|x| x.inicio_ms + x.duracao_ms).max().unwrap_or(0);
                    let detalhe = f.clone();
                    view! {
                        <p class="muted">{crate::tf!("{} spans em {}", "{} spans in {}", f.len(), duracao(total))}</p>
                        <ul class="rastro-cascata" role="tree" aria-label={crate::t!("Spans da execução", "Run spans")}>
                            {f.into_iter().zip(pos).enumerate().map(|(i, (x, (esq, larg)))| {
                                let tokens = if x.tokens_entrada + x.tokens_saida > 0 {
                                    format!(" · {} → {} tokens", x.tokens_entrada, x.tokens_saida)
                                } else { String::new() };
                                let custo = x.custo_usd.map(|c| crate::tf!(" · US$ {c:.4}", " · US$ {c:.4}")).unwrap_or_default();
                                view! {
                                    <li role="treeitem" attr:aria-level=(x.nivel + 1).to_string()
                                        class:aberta=move || aberta.get() == Some(i)>
                                        <button class=format!("rastro-linha rastro-{}{}", x.tipo, if x.erro { " rastro-erro" } else { "" })
                                            on:click=move |_| aberta.update(|a| *a = if *a == Some(i) { None } else { Some(i) })>
                                            <span class="rastro-nome" style=format!("padding-left: {}rem", x.nivel as f32 * 1.0)>
                                                {x.nome.clone()}
                                            </span>
                                            <span class="rastro-trilho" aria-hidden="true">
                                                <span class="rastro-barra" style=format!("left: {esq:.2}%; width: {larg:.2}%")></span>
                                            </span>
                                            <span class="rastro-numeros">{format!("{}{tokens}{custo}", duracao(x.duracao_ms))}</span>
                                        </button>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                        {move || aberta.get().and_then(|i| detalhe.get(i).cloned()).map(|x| {
                            let passo = x.passo;
                            view! {
                                <div class="rastro-detalhe">
                                    <h4>{x.nome.clone()}</h4>
                                    <p class="muted">{crate::tf!("começou em +{} · durou {}", "started at +{} · lasted {}", duracao(x.inicio_ms), duracao(x.duracao_ms))}</p>
                                    <pre class="tool-args">{serde_json::to_string_pretty(&x.atributos).unwrap_or_default()}</pre>
                                    {passo.zip(bifurcar).map(|(p, b)| view! {
                                        <button class="btn btn-sm btn-primary" on:click=move |_| b.run(p)>
                                            {crate::tf!("Bifurcar daqui (passo {p})", "Fork from here (step {p})")}
                                        </button>
                                    })}
                                </div>
                            }
                        })}
                    }.into_any()
                }
            }}
        </div>
    }
}

/// Duas execuções lado a lado: os números e as duas cascatas.
#[component]
pub fn ComparacaoExecucoes(a: String, b: String) -> impl IntoView {
    let linhas = RwSignal::new(None::<Result<Vec<Comparacao>, String>>);
    let (a2, b2) = (a.clone(), b.clone());
    wasm_bindgen_futures::spawn_local(async move {
        let ler = |id: String| async move {
            crate::gateway_http::get_json::<Value>(&format!("/api/v1/execucoes/{}", enc(&id))).await
        };
        let r = match (ler(a2).await, ler(b2).await) {
            (Ok(x), Ok(y)) => Ok(comparar(&x, &y)),
            (Err(e), _) | (_, Err(e)) => Err(e),
        };
        linhas.set(Some(r));
    });
    view! {
        <div class="rastro-comparacao">
            {move || match linhas.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Comparando...", "Comparing...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(l)) => view! {
                    <table class="tabela-comparacao">
                        <thead><tr><th scope="col">{crate::t!("Métrica", "Metric")}</th><th scope="col">"A"</th><th scope="col">"B"</th><th scope="col">{crate::t!("B − A", "B − A")}</th></tr></thead>
                        <tbody>
                            {l.into_iter().map(|c| view! {
                                <tr><th scope="row">{c.metrica}</th><td>{c.a}</td><td>{c.b}</td><td>{c.diferenca}</td></tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                }.into_any(),
            }}
            <div class="rastro-lado-a-lado">
                <section aria-label={crate::t!("Execução A", "Run A")}><h4>"A"</h4><RastroVisual execucao_id=a filhos=Vec::new() /></section>
                <section aria-label={crate::t!("Execução B", "Run B")}><h4>"B"</h4><RastroVisual execucao_id=b filhos=Vec::new() /></section>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rastro(id: &str, base_s: u32, passos: &[(u32, u32, &str)]) -> Value {
        let t = |s: u32| format!("2026-12-01T10:00:{s:02}Z");
        let mut spans = vec![json!({
            "pai_id": null, "nome": format!("invoke_agent {id}"), "tipo": "execucao",
            "inicio": t(base_s), "fim": t(base_s + 9), "erro": false,
            "atributos": {"gen_ai.usage.input_tokens": 100, "gen_ai.usage.output_tokens": 20, "zylos.custo_usd": 0.01}
        })];
        for (i, (ini, fim, tipo)) in passos.iter().enumerate() {
            spans.push(json!({
                "pai_id": "r", "nome": format!("{tipo} {i}"), "tipo": tipo,
                "inicio": t(*ini), "fim": t(*fim), "erro": false,
                "atributos": {"zylos.passo": i + 1, "gen_ai.usage.input_tokens": 10}
            }));
        }
        json!({"execucao_id": id, "spans": spans})
    }

    #[test]
    fn faixas_em_tempo_relativo() {
        let f = faixas(&rastro(
            "a",
            0,
            &[(0, 2, "pensamento"), (2, 5, "ferramenta")],
        ));
        assert_eq!(f.len(), 3);
        assert_eq!((f[0].nivel, f[0].passo, f[0].duracao_ms), (0, None, 9000));
        assert_eq!((f[1].nivel, f[1].passo), (1, Some(1)));
        assert_eq!((f[2].inicio_ms, f[2].duracao_ms), (2000, 3000));
        assert_eq!(f[0].tokens_entrada, 100);
        assert_eq!(f[0].custo_usd, Some(0.01));
        assert!(faixas(&json!({})).is_empty());
    }

    #[test]
    fn subagente_entra_depois_do_passo_que_o_criou() {
        let pai = rastro(
            "pai",
            0,
            &[
                (0, 1, "pensamento"),
                (1, 6, "ferramenta"),
                (6, 7, "pensamento"),
            ],
        );
        let filho = rastro("filho", 2, &[(2, 3, "pensamento")]);
        let f = juntar_subagentes(&pai, &[filho]);
        let ordem: Vec<(usize, &str, Option<u32>)> = f
            .iter()
            .map(|x| (x.nivel, x.execucao_id.as_str(), x.passo))
            .collect();
        assert_eq!(
            ordem,
            vec![
                (0, "pai", None),
                (1, "pai", Some(1)),
                (1, "pai", Some(2)),
                (2, "filho", None),
                (3, "filho", None),
                (1, "pai", Some(3)),
            ]
        );
        assert_eq!(f[3].inicio_ms, 2000);
    }

    #[test]
    fn escala_cabe_em_cem_por_cento() {
        let f = faixas(&rastro(
            "a",
            0,
            &[(0, 0, "pensamento"), (4, 9, "ferramenta")],
        ));
        let e = escala(&f);
        assert_eq!(e[0], (0.0, 100.0));
        assert_eq!(e[1].1, 0.5, "passo instantâneo ainda aparece");
        assert!((e[2].0 - 44.44).abs() < 0.01);
        for (esq, larg) in e {
            assert!(esq + larg <= 100.0 + 1e-9);
        }
    }

    #[test]
    fn duracoes_legiveis() {
        assert_eq!(duracao(850), "850 ms");
        assert_eq!(duracao(2400), "2,4 s");
        assert_eq!(duracao(65_000), "1 min 05 s");
    }

    #[test]
    fn compara_duas_execucoes() {
        let a = json!({"estado": "concluida", "criada_em": "2026-12-01T10:00:00Z", "atualizada_em": "2026-12-01T10:00:02Z",
            "passos": [{}, {}], "gasto": {"chamadas_ferramenta": 1, "tokens_entrada": 100, "tokens_saida": 10, "custo_usd": 0.01}});
        let b = json!({"estado": "falhou", "criada_em": "2026-12-01T10:00:00Z", "atualizada_em": "2026-12-01T10:00:01Z",
            "passos": [{}, {}], "gasto": {"chamadas_ferramenta": 3, "tokens_entrada": 150, "tokens_saida": 10, "custo_usd": 0.015}});
        let c = comparar(&a, &b);
        let achar = |m: &str| c.iter().find(|x| x.metrica == m).unwrap().clone();
        assert_eq!(achar("Duração").diferenca, "−1,0 s");
        assert_eq!(achar("Passos").diferenca, "igual");
        assert_eq!(achar("Ferramentas").diferenca, "+2");
        assert_eq!(achar("Tokens de entrada").b, "150");
        assert_eq!(achar("Custo").diferenca, "+US$ 0.0050");
        assert_eq!(achar("Estado").diferenca, "diferente");
    }
}
