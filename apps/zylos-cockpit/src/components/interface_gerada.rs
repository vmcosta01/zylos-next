//! Interface gerada pelo agente (fase F11): tabelas, gráficos e formulários que o agente
//! pede e o cockpit desenha no chat.
//!
//! - `CUSTOM zylos.interface` traz `{tipo: "tabela" | "grafico", ...}`; o gráfico vem em
//!   Vega-Lite e [`svg_grafico`] desenha barras, linhas, área, pontos e pizza em SVG, sem
//!   biblioteca de fora.
//! - `zylos.pergunta` com `campos` vira formulário; [`valores_do_formulario`] confere e
//!   monta o JSON da resposta.
//!
//! As funções puras são testadas fora do navegador.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use leptos::prelude::*;
use serde_json::{json, Map, Value};

const CORES: [&str; 8] = [
    "#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f", "#edc948", "#b07aa1", "#9c755f",
];
const L: f64 = 560.0;
const A: f64 = 300.0;
const ME: f64 = 52.0;
const MD: f64 = 16.0;
const MT: f64 = 28.0;
const MB: f64 = 48.0;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn texto_de(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        outro => outro.to_string(),
    }
}

fn num(n: f64) -> String {
    if n.abs() >= 1000.0 || n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        format!("{n:.2}")
    }
}

/// Os valores de um eixo arredondados para 4 a 5 marcas.
fn marcas(min: f64, max: f64) -> Vec<f64> {
    let faixa = (max - min).max(1e-9);
    let bruto = faixa / 4.0;
    let mag = 10f64.powf(bruto.log10().floor());
    let passo = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * mag)
        .find(|p| *p >= bruto)
        .unwrap_or(mag * 10.0);
    let inicio = (min / passo).floor() * passo;
    let mut v = Vec::new();
    let mut x = inicio;
    // Até a primeira marca que cobre o máximo.
    loop {
        v.push(x);
        if x >= max - passo * 0.001 || v.len() >= 12 {
            break;
        }
        x += passo;
    }
    v
}

/// Desenha o Vega-Lite (só `data.values` embutido) como SVG.
pub fn svg_grafico(spec: &Value) -> Result<String, String> {
    let linhas = spec["data"]["values"]
        .as_array()
        .ok_or("gráfico sem dados embutidos")?;
    let marca = spec["mark"]["type"]
        .as_str()
        .or_else(|| spec["mark"].as_str())
        .ok_or("gráfico sem marca")?;
    let enc = &spec["encoding"];
    let titulo = spec["title"].as_str().unwrap_or_default();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {L} {A}\" class=\"grafico-svg\" role=\"img\" aria-label=\"{}\">",
        esc(if titulo.is_empty() { "gráfico" } else { titulo })
    );
    if !titulo.is_empty() {
        s.push_str(&format!(
            "<text x=\"{}\" y=\"18\" text-anchor=\"middle\" class=\"g-titulo\">{}</text>",
            L / 2.0,
            esc(titulo)
        ));
    }
    if marca == "arc" {
        let campo_v = enc["theta"]["field"].as_str().ok_or("pizza sem theta")?;
        let campo_c = enc["color"]["field"].as_str().ok_or("pizza sem cor")?;
        let mut somas: Vec<(String, f64)> = Vec::new();
        for l in linhas {
            let k = texto_de(&l[campo_c]);
            let v = l[campo_v].as_f64().unwrap_or(0.0).max(0.0);
            match somas.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += v,
                None => somas.push((k, v)),
            }
        }
        let total: f64 = somas.iter().map(|x| x.1).sum();
        if total <= 0.0 {
            return Err(crate::t!(
                "pizza sem valores positivos",
                "pie chart without positive values"
            )
            .into());
        }
        let (cx, cy, r) = (180.0, A / 2.0 + 8.0, 110.0);
        let mut ang = -std::f64::consts::FRAC_PI_2;
        for (i, (k, v)) in somas.iter().enumerate() {
            let fatia = v / total * std::f64::consts::TAU;
            let cor = CORES[i % CORES.len()];
            if somas.len() == 1 {
                s.push_str(&format!(
                    "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{cor}\"/>"
                ));
            } else {
                let (x1, y1) = (cx + r * ang.cos(), cy + r * ang.sin());
                let fim = ang + fatia;
                let (x2, y2) = (cx + r * fim.cos(), cy + r * fim.sin());
                let grande = i32::from(fatia > std::f64::consts::PI);
                s.push_str(&format!(
                    "<path d=\"M{cx},{cy} L{x1:.2},{y1:.2} A{r},{r} 0 {grande} 1 {x2:.2},{y2:.2} Z\" fill=\"{cor}\"><title>{}: {}</title></path>",
                    esc(k),
                    num(*v)
                ));
            }
            ang += fatia;
            let ly = 50.0 + i as f64 * 20.0;
            s.push_str(&format!(
                "<rect x=\"330\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{cor}\"/><text x=\"348\" y=\"{}\" class=\"g-legenda\">{} ({:.0}%)</text>",
                ly - 10.0,
                ly,
                esc(k),
                v / total * 100.0
            ));
        }
        s.push_str("</svg>");
        return Ok(s);
    }

    let cx = enc["x"]["field"].as_str().ok_or("gráfico sem x")?;
    let cy = enc["y"]["field"].as_str().ok_or("gráfico sem y")?;
    let tx = enc["x"]["type"].as_str().unwrap_or("nominal");
    let cor = enc["color"]["field"].as_str();
    // Séries: (nome, pontos (chave x, valor y)).
    let mut series: Vec<(String, Vec<(Value, f64)>)> = Vec::new();
    for l in linhas {
        let Some(y) = l[cy].as_f64() else { continue };
        let nome = cor.map(|c| texto_de(&l[c])).unwrap_or_default();
        let ponto = (l[cx].clone(), y);
        match series.iter_mut().find(|x| x.0 == nome) {
            Some(x) => x.1.push(ponto),
            None => series.push((nome, vec![ponto])),
        }
    }
    if series.is_empty() {
        return Err(crate::t!("nenhum valor numérico em y", "no numeric value in y").into());
    }
    let quantitativo = tx == "quantitative" && marca != "bar";
    // Categorias de x (na ordem em que aparecem; datas ISO ordenadas).
    let mut cats: Vec<String> = Vec::new();
    for (_, ps) in &series {
        for (x, _) in ps {
            let k = texto_de(x);
            if !cats.contains(&k) {
                cats.push(k);
            }
        }
    }
    if tx == "temporal" {
        cats.sort();
    }
    // Barras somam o y de cada categoria (por série).
    if marca == "bar" {
        for (_, ps) in series.iter_mut() {
            let mut somas: BTreeMap<String, f64> = BTreeMap::new();
            for (x, y) in ps.iter() {
                *somas.entry(texto_de(x)).or_default() += y;
            }
            *ps = somas.into_iter().map(|(k, v)| (json!(k), v)).collect();
        }
    }
    let ys: Vec<f64> = series
        .iter()
        .flat_map(|s| s.1.iter().map(|p| p.1))
        .collect();
    let mut ymin = ys.iter().cloned().fold(f64::INFINITY, f64::min);
    let mut ymax = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if marca == "bar" || marca == "area" {
        ymin = ymin.min(0.0);
        ymax = ymax.max(0.0);
    }
    let ms = marcas(ymin, ymax);
    let (y0, y1) = (
        ms.first().copied().unwrap_or(ymin),
        ms.last().copied().unwrap_or(ymax).max(ymax),
    );
    let (largura, altura) = (L - ME - MD, A - MT - MB);
    let py = |v: f64| MT + altura - (v - y0) / (y1 - y0).max(1e-9) * altura;
    let xs: Vec<f64> = if quantitativo {
        series
            .iter()
            .flat_map(|s| s.1.iter().filter_map(|p| p.0.as_f64()))
            .collect()
    } else {
        Vec::new()
    };
    let (xmin, xmax) = (
        xs.iter().cloned().fold(f64::INFINITY, f64::min),
        xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
    );
    let banda = largura / cats.len().max(1) as f64;
    let px = |x: &Value| -> f64 {
        if quantitativo {
            ME + (x.as_f64().unwrap_or(xmin) - xmin) / (xmax - xmin).max(1e-9) * largura
        } else {
            let i = cats.iter().position(|c| *c == texto_de(x)).unwrap_or(0);
            ME + banda * (i as f64 + 0.5)
        }
    };
    // Grade e eixo y.
    for m in &ms {
        let y = py(*m);
        s.push_str(&format!(
            "<line x1=\"{ME}\" x2=\"{}\" y1=\"{y:.1}\" y2=\"{y:.1}\" class=\"g-grade\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" class=\"g-eixo\">{}</text>",
            L - MD,
            ME - 6.0,
            y + 4.0,
            num(*m)
        ));
    }
    // Rótulos de x (no máximo 12).
    if quantitativo {
        for m in marcas(xmin, xmax) {
            if m < xmin - 1e-9 {
                continue;
            }
            let x = px(&json!(m));
            if x > L - MD + 1.0 {
                break;
            }
            s.push_str(&format!(
                "<text x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\" class=\"g-eixo\">{}</text>",
                A - MB + 18.0,
                num(m)
            ));
        }
    } else {
        let pulo = cats.len().div_ceil(12).max(1);
        for (i, c) in cats.iter().enumerate().step_by(pulo) {
            let rot: String = c.chars().take(12).collect();
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\" class=\"g-eixo\">{}</text>",
                ME + banda * (i as f64 + 0.5),
                A - MB + 18.0,
                esc(&rot)
            ));
        }
    }
    let n_series = series.len();
    for (si, (nome, ps)) in series.iter().enumerate() {
        let corh = CORES[si % CORES.len()];
        match marca {
            "bar" => {
                let w = banda * 0.8 / n_series as f64;
                for (x, y) in ps {
                    let base = px(x) - banda * 0.4 + w * si as f64;
                    let (ya, yb) = (py(*y), py(0f64.max(y0)));
                    let (topo, alt) = if ya < yb {
                        (ya, yb - ya)
                    } else {
                        (yb, ya - yb)
                    };
                    s.push_str(&format!(
                        "<rect x=\"{base:.1}\" y=\"{topo:.1}\" width=\"{:.1}\" height=\"{alt:.1}\" fill=\"{corh}\"><title>{}{}: {}</title></rect>",
                        w.max(1.0),
                        if nome.is_empty() { String::new() } else { format!("{} · ", esc(nome)) },
                        esc(&texto_de(x)),
                        num(*y)
                    ));
                }
            }
            _ => {
                let mut pts: Vec<(f64, f64, String)> = ps
                    .iter()
                    .map(|(x, y)| (px(x), py(*y), format!("{}: {}", esc(&texto_de(x)), num(*y))))
                    .collect();
                if marca != "point" {
                    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
                }
                if marca == "line" || marca == "area" {
                    let d: Vec<String> = pts
                        .iter()
                        .enumerate()
                        .map(|(i, (x, y, _))| {
                            format!("{}{x:.1},{y:.1}", if i == 0 { "M" } else { "L" })
                        })
                        .collect();
                    if marca == "area" {
                        if let (Some(p), Some(u)) = (pts.first(), pts.last()) {
                            let base = py(0f64.max(y0));
                            s.push_str(&format!(
                                "<path d=\"{} L{:.1},{base:.1} L{:.1},{base:.1} Z\" fill=\"{corh}\" fill-opacity=\"0.3\"/>",
                                d.join(" "),
                                u.0,
                                p.0
                            ));
                        }
                    }
                    s.push_str(&format!(
                        "<path d=\"{}\" fill=\"none\" stroke=\"{corh}\" stroke-width=\"2\"/>",
                        d.join(" ")
                    ));
                }
                for (x, y, t) in &pts {
                    s.push_str(&format!(
                        "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{}\" fill=\"{corh}\"><title>{t}</title></circle>",
                        if marca == "point" { 4 } else { 3 }
                    ));
                }
            }
        }
        if cor.is_some() {
            let lx = ME + si as f64 * 110.0;
            s.push_str(&format!(
                "<rect x=\"{lx}\" y=\"{}\" width=\"10\" height=\"10\" fill=\"{corh}\"/><text x=\"{}\" y=\"{}\" class=\"g-legenda\">{}</text>",
                A - 18.0,
                lx + 14.0,
                A - 9.0,
                esc(&nome.chars().take(14).collect::<String>())
            ));
        }
    }
    s.push_str("</svg>");
    Ok(s)
}

/// O que vai no lugar da resposta quando a pessoa deixa o campo por conta do bot (o mesmo texto
/// de `zylos_ferramentas::embutidas::DECIDA`).
const DECIDA: &str = "decida por mim";

/// O que o bot escolheria neste campo.
fn recomendada(campo: &Value) -> Option<&str> {
    campo["recomendada"]
        .as_str()
        .filter(|r| !r.trim().is_empty())
}

/// Formulário do bot: aceita "decida por mim" e outra resposta. O de um servidor MCP não traz
/// recomendada e só conhece as opções dele.
fn do_bot(campos: &[Value]) -> bool {
    campos.iter().any(|c| recomendada(c).is_some())
}

/// Confere as entradas do formulário e monta a resposta `{nome: valor}`.
pub fn valores_do_formulario(
    campos: &[Value],
    entradas: &BTreeMap<String, String>,
) -> Result<Value, String> {
    let mut m = Map::new();
    let mut faltam = Vec::new();
    let livre = do_bot(campos);
    for c in campos {
        let nome = c["nome"].as_str().unwrap_or_default();
        let rotulo = c["rotulo"].as_str().unwrap_or(nome);
        let tipo = c["tipo"].as_str().unwrap_or("texto");
        let bruto = entradas.get(nome).map(|s| s.trim()).unwrap_or("");
        let v = match tipo {
            _ if bruto == DECIDA || (bruto.is_empty() && recomendada(c).is_some()) => {
                json!(DECIDA)
            }
            "booleano" => json!(bruto == "true" || bruto == "sim"),
            _ if bruto.is_empty() => {
                if c["obrigatorio"].as_bool().unwrap_or(false) {
                    faltam.push(rotulo.to_string());
                }
                Value::Null
            }
            "numero" => match bruto.replace(',', ".").parse::<f64>() {
                Ok(n) if n.is_finite() => {
                    if n.fract() == 0.0 && n.abs() < 1e15 {
                        json!(n as i64)
                    } else {
                        json!(n)
                    }
                }
                _ => {
                    return Err(crate::tf!(
                        "{rotulo}: precisa ser um número",
                        "{rotulo}: must be a number"
                    ))
                }
            },
            "escolha" => {
                let ok = livre
                    || c["opcoes"]
                        .as_array()
                        .is_none_or(|o| o.iter().any(|x| x.as_str() == Some(bruto)));
                if !ok {
                    return Err(crate::tf!(
                        "{rotulo}: escolha uma das opções",
                        "{rotulo}: choose one of the options"
                    ));
                }
                json!(bruto)
            }
            _ => json!(bruto),
        };
        m.insert(nome.to_string(), v);
    }
    if !faltam.is_empty() {
        return Err(crate::tf!("Preencha: {}", "Fill in: {}", faltam.join(", ")));
    }
    Ok(Value::Object(m))
}

/// Uma tabela ou um gráfico vindo do agente.
#[component]
pub fn ComponenteGerado(componente: Value) -> impl IntoView {
    match componente["tipo"].as_str().unwrap_or_default() {
        "grafico" => match svg_grafico(&componente["vega_lite"]) {
            Ok(svg) => view! { <div class="gen-ui gen-grafico" inner_html=svg></div> }.into_any(),
            Err(e) => {
                view! { <p class="muted">{crate::tf!("Gráfico que não deu para desenhar: {e}", "Chart that could not be drawn: {e}")}</p> }
                    .into_any()
            }
        },
        "tabela" => {
            let titulo = componente["titulo"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let colunas: Vec<String> = componente["colunas"]
                .as_array()
                .into_iter()
                .flatten()
                .map(texto_de)
                .collect();
            let linhas = componente["linhas"].as_array().cloned().unwrap_or_default();
            let mais = linhas.len().saturating_sub(200);
            view! {
                <div class="gen-ui gen-tabela">
                    {(!titulo.is_empty()).then(|| view! { <strong>{titulo}</strong> })}
                    <table class="data-table">
                        <thead><tr>{colunas.into_iter().map(|c| view! { <th>{c}</th> }).collect_view()}</tr></thead>
                        <tbody>
                            {linhas.into_iter().take(200).map(|l| view! {
                                <tr>{l.as_array().cloned().unwrap_or_default().into_iter().map(|c| view! { <td>{texto_de(&c)}</td> }).collect_view()}</tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                    {(mais > 0).then(|| view! { <p class="muted">{crate::tf!("e mais {mais} linhas", "and {mais} more lines")}</p> })}
                </div>
            }
            .into_any()
        }
        _ => ().into_any(),
    }
}

/// O formulário de `humano.perguntar` com `campos`. `ao_enviar` recebe o JSON da resposta.
#[component]
pub fn FormularioGerado(campos: Vec<Value>, ao_enviar: Callback<String>) -> impl IntoView {
    let entradas = RwSignal::new(BTreeMap::<String, String>::new());
    let erro = RwSignal::new(None::<String>);
    let campos2 = campos.clone();
    let livre = do_bot(&campos);
    static FORMULARIOS: AtomicUsize = AtomicUsize::new(0);
    let base = FORMULARIOS.fetch_add(1, Ordering::Relaxed);
    // Campo com recomendada em branco já vai como "decida por mim": os dois botões enviam igual.
    let enviar = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        match valores_do_formulario(&campos2, &entradas.get_untracked()) {
            Ok(v) => {
                erro.set(None);
                ao_enviar.run(v.to_string());
            }
            Err(e) => erro.set(Some(e)),
        }
    };
    let linhas = campos
        .into_iter()
        .map(|c| {
            let nome = c["nome"].as_str().unwrap_or_default().to_string();
            let rotulo = c["rotulo"].as_str().unwrap_or(&nome).to_string();
            let obrig = c["obrigatorio"].as_bool().unwrap_or(false);
            let n1 = nome.clone();
            let definir = move |v: String| entradas.update(|m| {
                m.insert(n1.clone(), v);
            });
            let sugerida = recomendada(&c).map(str::to_string);
            let ajuda = c["ajuda"].as_str().map(|a| view! { <small class="muted">{a.to_string()}</small> });
            let opcoes: Vec<String> = c["opcoes"].as_array().into_iter().flatten().map(texto_de).collect();
            if livre && !opcoes.is_empty() {
                return view! {
                    <fieldset class="gen-campo gen-pergunta">
                        <legend>{rotulo}{obrig.then_some(" *")}</legend>
                        {ajuda}
                        <OpcoesDaPergunta grupo=format!("pergunta-{base}-{nome}") opcoes sugerida definir=Callback::new(definir) />
                    </fieldset>
                }
                .into_any();
            }
            let campo = match c["tipo"].as_str().unwrap_or("texto") {
                "escolha" => {
                    view! {
                        <select class="input" aria-label=rotulo.clone() on:change=move |ev| definir(event_target_value(&ev))>
                            <option value="">"—"</option>
                            {opcoes.into_iter().map(|t| { let rotulo = t.clone(); view! { <option value=t>{rotulo}</option> } }).collect_view()}
                        </select>
                    }
                    .into_any()
                }
                "booleano" => view! {
                    <input type="checkbox" aria-label=rotulo.clone() on:change=move |ev| definir(event_target_checked(&ev).to_string()) />
                }
                .into_any(),
                "longo" => view! {
                    <textarea class="input" rows="3" aria-label=rotulo.clone() on:input=move |ev| definir(event_target_value(&ev)) />
                }
                .into_any(),
                t => {
                    let tipo = match t {
                        "numero" => "number",
                        "data" => "date",
                        _ => "text",
                    };
                    view! {
                        <input class="input" type=tipo aria-label=rotulo.clone() on:input=move |ev| definir(event_target_value(&ev)) />
                    }
                    .into_any()
                }
            };
            view! {
                <label class="gen-campo">
                    <span>{rotulo.clone()}{obrig.then_some(" *")}</span>
                    {ajuda}
                    {campo}
                    {sugerida.map(|s| view! {
                        <small class="muted">{crate::tf!("Sugestão: {s}. Em branco, o bot usa esta.", "Suggestion: {s}. Left blank, the bot uses it.")}</small>
                    })}
                </label>
            }
            .into_any()
        })
        .collect_view();
    view! {
        <form class="gen-ui gen-formulario" on:submit=enviar>
            {linhas}
            {move || erro.get().map(|e| view! { <p class="error-banner" role="status">{e}</p> })}
            {livre.then(|| view! {
                <p class="muted">{crate::t!("O que ficar em branco, o bot decide e conta no plano.", "Whatever you leave blank, the bot decides and says so in the plan.")}</p>
            })}
            <div class="approval-actions">
                <button class="btn btn-primary" type="submit">{crate::t!("Enviar", "Send")}</button>
            </div>
        </form>
    }
}

/// As opções de uma pergunta do bot, com as duas saídas de sempre: outra resposta e decida por mim.
#[component]
fn OpcoesDaPergunta(
    grupo: String,
    opcoes: Vec<String>,
    sugerida: Option<String>,
    definir: Callback<String>,
) -> impl IntoView {
    let outra = RwSignal::new(false);
    let linha = move |rotulo: String, escolher: Callback<()>| {
        view! {
            <label class="gen-opcao">
                <input type="radio" name=grupo.clone() on:change=move |_| escolher.run(()) />
                <span>{rotulo}</span>
            </label>
        }
    };
    let fixas = opcoes
        .into_iter()
        .map(|t| {
            let rotulo = if sugerida.as_deref() == Some(t.as_str()) {
                crate::tf!("{t} (recomendada)", "{t} (recommended)")
            } else {
                t.clone()
            };
            linha(
                rotulo,
                Callback::new(move |()| {
                    outra.set(false);
                    definir.run(t.clone());
                }),
            )
        })
        .collect_view();
    let livre = linha(
        crate::t!("Outra resposta", "Something else").to_string(),
        Callback::new(move |()| {
            outra.set(true);
            definir.run(String::new());
        }),
    );
    let decida = linha(
        crate::t!("Decida por mim", "You decide").to_string(),
        Callback::new(move |()| {
            outra.set(false);
            definir.run(DECIDA.to_string());
        }),
    );
    view! {
        {fixas}
        {livre}
        {move || outra.get().then(|| view! {
            <input class="input" type="text" aria-label=crate::t!("Sua resposta", "Your answer")
                on:input=move |ev| definir.run(event_target_value(&ev)) />
        })}
        {decida}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desenha_barras_linhas_e_pizza() {
        let dados = json!([{"m": "jan", "v": 3}, {"m": "fev", "v": 7}, {"m": "jan", "v": 1}]);
        let barra = json!({"data": {"values": dados}, "mark": {"type": "bar"}, "title": "A <b>",
            "encoding": {"x": {"field": "m", "type": "nominal"}, "y": {"field": "v", "type": "quantitative"}}});
        let s = svg_grafico(&barra).unwrap();
        assert_eq!(s.matches("<rect").count(), 2, "jan soma 3+1");
        assert!(s.contains("jan: 4"));
        assert!(s.contains("A &lt;b&gt;"));
        let linha = json!({"data": {"values": [{"x": 1, "y": 2, "s": "a"}, {"x": 3, "y": 1, "s": "a"}, {"x": 2, "y": 5, "s": "b"}]},
            "mark": "line", "encoding": {"x": {"field": "x", "type": "quantitative"}, "y": {"field": "y", "type": "quantitative"}, "color": {"field": "s"}}});
        let s = svg_grafico(&linha).unwrap();
        assert_eq!(s.matches("<path").count(), 2);
        assert_eq!(s.matches("<circle").count(), 3);
        let pizza = json!({"data": {"values": dados}, "mark": {"type": "arc"},
            "encoding": {"theta": {"field": "v"}, "color": {"field": "m"}}});
        let s = svg_grafico(&pizza).unwrap();
        assert_eq!(s.matches("<path").count(), 2);
        assert!(s.contains("(36%)"), "{s}");
        assert!(svg_grafico(&json!({"mark": "bar"})).is_err());
    }

    #[test]
    fn marcas_redondas() {
        assert_eq!(marcas(0.0, 10.0), vec![0.0, 5.0, 10.0]);
        assert_eq!(marcas(0.0, 7.0), vec![0.0, 2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn pergunta_do_bot_aceita_decida_por_mim_e_outra_resposta() {
        let cor = json!({"nome": "cor", "tipo": "escolha", "opcoes": ["azul", "verde"], "recomendada": "azul"});
        let nome = json!({"nome": "nome", "rotulo": "Nome", "obrigatorio": true});
        let entradas = |v: &[(&str, &str)]| -> BTreeMap<String, String> {
            v.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        let campos = [cor, nome];
        let v = valores_do_formulario(&campos, &entradas(&[("nome", "Ana")])).unwrap();
        assert_eq!(v, json!({"cor": DECIDA, "nome": "Ana"}));
        let v = valores_do_formulario(&campos, &entradas(&[("nome", DECIDA), ("cor", "roxo")]));
        assert_eq!(v.unwrap(), json!({"cor": "roxo", "nome": DECIDA}));
        assert!(valores_do_formulario(&campos, &entradas(&[("cor", "azul")])).is_err());
        let do_mcp = [json!({"nome": "cor", "tipo": "escolha", "opcoes": ["azul"]})];
        assert!(valores_do_formulario(&do_mcp, &entradas(&[("cor", "roxo")])).is_err());
    }

    #[test]
    fn formulario_confere_e_converte() {
        let campos = vec![
            json!({"nome": "nome", "rotulo": "Nome", "obrigatorio": true}),
            json!({"nome": "idade", "tipo": "numero"}),
            json!({"nome": "plano", "tipo": "escolha", "opcoes": ["basico", "pro"]}),
            json!({"nome": "aceita", "tipo": "booleano"}),
        ];
        let mut e = BTreeMap::new();
        assert_eq!(
            valores_do_formulario(&campos, &e).unwrap_err(),
            "Preencha: Nome"
        );
        e.insert("nome".into(), " Ana ".into());
        e.insert("idade".into(), "3,5".into());
        e.insert("plano".into(), "pro".into());
        e.insert("aceita".into(), "true".into());
        let v = valores_do_formulario(&campos, &e).unwrap();
        assert_eq!(
            v,
            json!({"nome": "Ana", "idade": 3.5, "plano": "pro", "aceita": true})
        );
        e.insert("idade".into(), "x".into());
        assert!(valores_do_formulario(&campos, &e)
            .unwrap_err()
            .contains("número"));
        e.insert("idade".into(), "4".into());
        e.insert("plano".into(), "ouro".into());
        assert!(valores_do_formulario(&campos, &e)
            .unwrap_err()
            .contains("opções"));
    }
}
