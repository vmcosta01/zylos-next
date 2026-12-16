//! Planilhas do projeto na tela (F47.11, parte 2).
//!
//! A seção "Planilhas" do projeto lista as planilhas da biblioteca, cria uma nova e abre a
//! grade. A grade pede ao gateway só a janela de linhas que está à vista (rolagem virtual:
//! uma planilha de 100 mil linhas não vira 100 mil elementos na página), mostra a fórmula da
//! célula escolhida numa barra, grava com Enter, aceita colar um bloco copiado do Excel ou do
//! Google Planilhas (texto separado por tabulação), desfaz, baixa o `.xlsx` e desenha um
//! gráfico de um intervalo. O gráfico vem do gateway como SVG sem script e é mostrado numa
//! `<img>` com `data:` URL, onde o navegador nunca executa nada.
//!
//! As funções puras ([`letras`], [`endereco`], [`linhas_totais`], [`primeira_da_janela`],
//! [`precisa_buscar`], [`ler_tsv`], [`celulas_coladas`]) são testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Altura de cada linha da grade, em pixels.
pub const ALTURA_LINHA: f64 = 24.0;
/// Quantas linhas cada pedido ao gateway traz.
pub const LINHAS_JANELA: i32 = 80;
/// Quantas colunas a grade mostra (A..Z).
pub const COLUNAS: i32 = 26;
/// Altura da área rolável, em pixels.
const ALTURA_AREA: f64 = 480.0;
/// Linhas a mais buscadas acima da primeira visível, para a rolagem não piscar.
const MARGEM: i32 = 10;
/// Máximo de células gravadas de uma vez (o gateway recusa acima disso).
pub const MAX_COLADAS: usize = 5000;

/// Letras da coluna: 1 → "A", 27 → "AA".
pub fn letras(mut c: i32) -> String {
    let mut s = Vec::new();
    while c > 0 {
        let r = ((c - 1) % 26) as u8;
        s.push(b'A' + r);
        c = (c - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// Endereço da célula, como "B7".
pub fn endereco(linha: i32, coluna: i32) -> String {
    format!("{}{linha}", letras(coluna))
}

/// Quantas linhas a grade deixa rolar: o usado mais 50, nunca menos de 100.
pub fn linhas_totais(usado: i32) -> i32 {
    (usado + 50).clamp(100, 1_048_576)
}

/// Primeira linha a buscar para a rolagem `topo` (em pixels), já com a margem.
pub fn primeira_da_janela(topo: f64) -> i32 {
    let visivel = (topo.max(0.0) / ALTURA_LINHA).floor() as i32 + 1;
    (visivel - MARGEM).max(1)
}

/// Se as linhas visíveis a partir de `visivel` caem fora da janela carregada em `inicio`.
pub fn precisa_buscar(inicio: i32, visivel: i32) -> bool {
    let cabem = (ALTURA_AREA / ALTURA_LINHA).ceil() as i32;
    visivel < inicio || visivel + cabem > inicio + LINHAS_JANELA
}

/// Lê o texto colado do Excel/Google Planilhas: linhas por quebra de linha, células por
/// tabulação; uma célula entre aspas pode ter tabulação, quebra de linha e `""` dentro.
pub fn ler_tsv(texto: &str) -> Vec<Vec<String>> {
    let mut linhas = Vec::new();
    let mut linha = Vec::new();
    let mut cel = String::new();
    let mut aspas = false;
    let mut inicio_da_celula = true;
    let mut cs = texto.chars().peekable();
    while let Some(ch) = cs.next() {
        if aspas {
            if ch == '"' {
                if cs.peek() == Some(&'"') {
                    cs.next();
                    cel.push('"');
                } else {
                    aspas = false;
                }
            } else {
                cel.push(ch);
            }
            continue;
        }
        match ch {
            '"' if inicio_da_celula => {
                aspas = true;
                inicio_da_celula = false;
            }
            '\t' => {
                linha.push(std::mem::take(&mut cel));
                inicio_da_celula = true;
            }
            '\r' => {}
            '\n' => {
                linha.push(std::mem::take(&mut cel));
                linhas.push(std::mem::take(&mut linha));
                inicio_da_celula = true;
            }
            _ => {
                cel.push(ch);
                inicio_da_celula = false;
            }
        }
    }
    if !cel.is_empty() || !linha.is_empty() {
        linha.push(cel);
        linhas.push(linha);
    }
    linhas
}

/// As células a gravar para um bloco colado começando em (`linha`, `coluna`). Para em
/// [`MAX_COLADAS`] e não passa da coluna XFD nem da linha 1.048.576.
pub fn celulas_coladas(linha: i32, coluna: i32, texto: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (i, l) in ler_tsv(texto).into_iter().enumerate() {
        let r = linha + i as i32;
        if r > 1_048_576 {
            break;
        }
        for (j, valor) in l.into_iter().enumerate() {
            let c = coluna + j as i32;
            if c > 16_384 {
                break;
            }
            if v.len() == MAX_COLADAS {
                return v;
            }
            v.push((endereco(r, c), valor));
        }
    }
    v
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn enc(t: &str) -> String {
    crate::auth::url_encode(t)
}

/// Uma célula como chega do gateway: valor formatado e fórmula, se houver.
#[derive(Clone, Default, PartialEq)]
struct Cel {
    valor: String,
    formula: Option<String>,
}

fn ler_grade(v: &Value) -> Vec<Vec<Cel>> {
    v["grade"]["celulas"]
        .as_array()
        .map(|ls| {
            ls.iter()
                .map(|l| {
                    l.as_array()
                        .map(|cs| {
                            cs.iter()
                                .map(|c| Cel {
                                    valor: txt(&c["valor"]),
                                    formula: c["formula"].as_str().map(str::to_string),
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Seção "Planilhas" do projeto: lista, cria e abre.
#[component]
pub fn PlanilhasDoProjeto(projeto: String) -> impl IntoView {
    let base = format!("/api/v1/projetos/{}/planilhas", enc(&projeto));
    let lista = RwSignal::new(Vec::<String>::new());
    let aberta = RwSignal::new(None::<String>);
    let nova = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);

    let recarregar = {
        let base = base.clone();
        move || {
            let base = base.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match crate::gateway_http::get_json::<Value>(&base).await {
                    Ok(v) => lista.set(
                        v["planilhas"]
                            .as_array()
                            .map(|a| a.iter().map(txt).collect())
                            .unwrap_or_default(),
                    ),
                    Err(e) => falha.set(Some(e)),
                }
            });
        }
    };
    recarregar();

    let criar = {
        let base = base.clone();
        move || {
            let nome = nova.get_untracked().trim().to_string();
            if nome.is_empty() {
                return;
            }
            let base = base.clone();
            let recarregar = recarregar.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match crate::gateway_http::post_json::<_, Value>(&base, &json!({"nome": nome}))
                    .await
                {
                    Ok(v) => {
                        nova.set(String::new());
                        falha.set(None);
                        aberta.set(Some(txt(&v["nome"])));
                        recarregar();
                    }
                    Err(e) => falha.set(Some(e)),
                }
            });
        }
    };
    let criar2 = criar.clone();
    let projeto2 = projeto.clone();

    view! {
        <details class="projeto-planilhas">
            <summary>{crate::t!("Planilhas", "Spreadsheets")}</summary>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            <div class="timeline-row">
                <input class="input" maxlength="64" aria-label={crate::t!("Nome da nova planilha", "New spreadsheet name")}
                    placeholder={crate::t!("nome da planilha", "spreadsheet name")}
                    prop:value=move || nova.get()
                    on:input=move |ev| nova.set(event_target_value(&ev))
                    on:keydown=move |ev| if ev.key() == "Enter" { criar2() } />
                <button class="btn btn-sm" prop:disabled=move || nova.get().trim().is_empty()
                    on:click=move |_| criar()>
                    {crate::t!("Nova planilha", "New spreadsheet")}
                </button>
            </div>
            <ul class="projeto-planilhas-lista">
                {move || lista.get().into_iter().map(|n| {
                    let n2 = n.clone();
                    view! {
                        <li>
                            <button class="btn btn-sm" aria-pressed=move || (aberta.get().as_deref() == Some(n2.as_str())).to_string()
                                on:click={let n = n.clone(); move |_| aberta.set(Some(n.clone()))}>
                                {n.clone()}
                            </button>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {move || aberta.get().map(|p| view! { <PlanilhaGrade projeto=projeto2.clone() planilha=p /> })}
        </details>
    }
}

/// A grade de uma planilha, com rolagem virtual, barra de fórmula, colar, desfazer,
/// baixar e gráfico.
#[component]
pub fn PlanilhaGrade(projeto: String, planilha: String) -> impl IntoView {
    let base = StoredValue::new(format!(
        "/api/v1/projetos/{}/planilhas/{}",
        enc(&projeto),
        enc(&planilha)
    ));
    let abas = RwSignal::new(Vec::<String>::new());
    let aba = RwSignal::new(None::<String>);
    let inicio = RwSignal::new(1i32);
    let grade = RwSignal::new(Vec::<Vec<Cel>>::new());
    let total = RwSignal::new(linhas_totais(0));
    let sel = RwSignal::new((1i32, 1i32));
    let barra = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let graf_intervalo = RwSignal::new(String::new());
    let graf_tipo = RwSignal::new("barras".to_string());
    let graf_svg = RwSignal::new(None::<String>);
    // Conta os pedidos: só a resposta do último pedido vale (rolagem rápida).
    let pedido = StoredValue::new(0u64);
    let pedido_graf = StoredValue::new(0u64);

    let carregar = move |linha: i32| {
        let n = pedido.get_value() + 1;
        pedido.set_value(n);
        let mut url = format!(
            "{}/janela?linha={linha}&linhas={LINHAS_JANELA}&coluna=1&colunas={COLUNAS}",
            base.get_value()
        );
        if let Some(a) = aba.get_untracked() {
            url.push_str(&format!("&aba={}", enc(&a)));
        }
        wasm_bindgen_futures::spawn_local(async move {
            let r = crate::gateway_http::get_json::<Value>(&url).await;
            if pedido.get_value() != n {
                return;
            }
            match r {
                Ok(v) => {
                    abas.set(
                        v["abas"]
                            .as_array()
                            .map(|a| a.iter().map(txt).collect())
                            .unwrap_or_default(),
                    );
                    if aba.get_untracked().is_none() {
                        aba.set(Some(txt(&v["aba"])));
                    }
                    let usado = v["usado"][0].as_i64().unwrap_or(0) as i32;
                    total.set(linhas_totais(usado));
                    inicio.set(linha);
                    grade.set(ler_grade(&v));
                    falha.set(None);
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    carregar(1);

    let celula = move |r: i32, c: i32| -> Cel {
        let i = inicio.get();
        grade.with(|g| {
            g.get((r - i).max(0) as usize)
                .filter(|_| r >= i)
                .and_then(|l| l.get((c - 1) as usize))
                .cloned()
                .unwrap_or_default()
        })
    };

    let gravar = move |cels: Vec<(String, String)>| {
        if cels.is_empty() || ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        let url = format!("{}/celulas", base.get_value());
        let corpo = json!({"celulas": cels.iter().map(|(c, v)| json!({"celula": c, "valor": v})).collect::<Vec<_>>()});
        wasm_bindgen_futures::spawn_local(async move {
            let r = crate::gateway_http::post_json::<_, Value>(&url, &corpo).await;
            ocupado.set(false);
            match r {
                Ok(_) => carregar(inicio.get_untracked()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let escolher = move |r: i32, c: i32| {
        sel.set((r, c));
        let cel = celula(r, c);
        barra.set(cel.formula.unwrap_or(cel.valor));
    };

    let rolou = move |ev: leptos::ev::Event| {
        use wasm_bindgen::JsCast;
        let Some(el) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let topo = f64::from(el.scroll_top());
        let visivel = (topo / ALTURA_LINHA).floor() as i32 + 1;
        if precisa_buscar(inicio.get_untracked(), visivel) {
            carregar(primeira_da_janela(topo));
        }
    };

    let colou = move |ev: leptos::ev::Event| {
        use wasm_bindgen::JsCast;
        let Ok(ev) = ev.dyn_into::<web_sys::ClipboardEvent>() else {
            return;
        };
        let Some(texto) = ev
            .clipboard_data()
            .and_then(|d| d.get_data("text/plain").ok())
        else {
            return;
        };
        ev.prevent_default();
        let (r, c) = sel.get_untracked();
        let cels = celulas_coladas(r, c, &texto);
        if cels.len() == MAX_COLADAS {
            falha.set(Some(crate::tf!(
                "Só as primeiras {} células coladas foram gravadas.",
                "Only the first {} pasted cells were saved.",
                MAX_COLADAS
            )));
        }
        gravar(cels);
    };

    let desfazer = move |_| {
        let url = format!("{}/desfazer", base.get_value());
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<_, Value>(&url, &json!({})).await {
                Ok(v) if v["desfeito"].as_bool() == Some(false) => falha.set(Some(
                    crate::t!("Não há nada para desfazer.", "Nothing to undo.").to_string(),
                )),
                Ok(_) => carregar(inicio.get_untracked()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let nome_xlsx = format!("{planilha}.xlsx");
    let baixar = move |_| {
        let caminho = format!("{}/xlsx", base.get_value());
        let nome = nome_xlsx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let url = match crate::gateway_http::api_url(&caminho) {
                Ok(u) => u,
                Err(e) => return falha.set(Some(e)),
            };
            let erro: fn(u16, &str) -> String = |s, a| format!("{a}: HTTP {s}");
            if let Err(e) = crate::gateway_http::baixar(&url, &nome, "baixar", erro).await {
                falha.set(Some(e));
            }
        });
    };

    let desenhar = move |_| {
        let intervalo = graf_intervalo.get_untracked();
        if intervalo.trim().is_empty() {
            return;
        }
        let url = format!(
            "{}/grafico?intervalo={}&tipo={}",
            base.get_value(),
            enc(intervalo.trim()),
            enc(&graf_tipo.get_untracked())
        );
        let n = pedido_graf.get_value() + 1;
        pedido_graf.set_value(n);
        wasm_bindgen_futures::spawn_local(async move {
            let r = crate::gateway_http::get_text(&url).await;
            if pedido_graf.get_value() != n {
                return;
            }
            match r {
                Ok(svg) => {
                    graf_svg.set(Some(format!(
                        "data:image/svg+xml;charset=utf-8,{}",
                        String::from(js_sys::encode_uri_component(&svg))
                    )));
                    falha.set(None);
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let linha_da_grade = move |r: i32| {
        let topo = format!(
            "top:{}px;height:{}px",
            f64::from(r - 1) * ALTURA_LINHA,
            ALTURA_LINHA
        );
        view! {
            <div class="planilha-linha" style=topo>
                <span class="planilha-num">{r}</span>
                {(1..=COLUNAS).map(|c| {
                    let cel = celula(r, c);
                    let escolhida = move || sel.get() == (r, c);
                    view! {
                        <span class="planilha-cel" class:planilha-sel=escolhida
                            title=cel.formula.clone().unwrap_or_default()
                            on:click=move |_| escolher(r, c)>
                            {cel.valor}
                        </span>
                    }
                }).collect_view()}
            </div>
        }
    };

    view! {
        <div class="planilha">
            <div class="timeline-row planilha-barra">
                <select class="input" aria-label={crate::t!("Aba", "Sheet")}
                    on:change=move |ev| { aba.set(Some(event_target_value(&ev))); carregar(1); }>
                    {move || abas.get().into_iter().map(|a| {
                        let marcada = aba.get_untracked().as_deref() == Some(a.as_str());
                        view! { <option value=a.clone() selected=marcada>{a.clone()}</option> }
                    }).collect_view()}
                </select>
                <strong class="planilha-endereco">{move || { let (r, c) = sel.get(); endereco(r, c) }}</strong>
                <input class="input planilha-formula" aria-label={crate::t!("Valor ou fórmula", "Value or formula")}
                    placeholder="=SUM(A1:A10)"
                    prop:value=move || barra.get()
                    on:input=move |ev| barra.set(event_target_value(&ev))
                    on:keydown=move |ev| if ev.key() == "Enter" {
                        let (r, c) = sel.get_untracked();
                        gravar(vec![(endereco(r, c), barra.get_untracked())]);
                    } />
                <button class="btn btn-sm" on:click=desfazer>{crate::t!("Desfazer", "Undo")}</button>
                <button class="btn btn-sm" on:click=baixar>{crate::t!("Baixar .xlsx", "Download .xlsx")}</button>
            </div>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            <div class="planilha-area" tabindex="0"
                style=format!("height:{ALTURA_AREA}px;overflow:auto;position:relative")
                on:scroll=rolou on:paste=colou
                aria-label={crate::t!("Grade da planilha (cole aqui um bloco copiado)", "Spreadsheet grid (paste a copied block here)")}>
                <div class="planilha-cabecalho" style="position:sticky;top:0;z-index:1">
                    <span class="planilha-num"></span>
                    {(1..=COLUNAS).map(|c| view! { <span class="planilha-cel">{letras(c)}</span> }).collect_view()}
                </div>
                <div style=move || format!("position:relative;height:{}px", f64::from(total.get()) * ALTURA_LINHA)>
                    {move || {
                        let i = inicio.get();
                        let n = grade.with(Vec::len) as i32;
                        (i..i + n.max(LINHAS_JANELA).min(total.get() - i + 1)).map(linha_da_grade).collect_view()
                    }}
                </div>
            </div>
            <div class="timeline-row planilha-grafico">
                <input class="input" aria-label={crate::t!("Intervalo do gráfico", "Chart range")}
                    placeholder="A1:C10"
                    prop:value=move || graf_intervalo.get()
                    on:input=move |ev| graf_intervalo.set(event_target_value(&ev)) />
                <select class="input" aria-label={crate::t!("Tipo de gráfico", "Chart type")}
                    on:change=move |ev| graf_tipo.set(event_target_value(&ev))>
                    <option value="barras">{crate::t!("Barras", "Bars")}</option>
                    <option value="linhas">{crate::t!("Linhas", "Lines")}</option>
                    <option value="pizza">{crate::t!("Pizza", "Pie")}</option>
                    <option value="dispersao">{crate::t!("Dispersão", "Scatter")}</option>
                </select>
                <button class="btn btn-sm" on:click=desenhar>{crate::t!("Gráfico", "Chart")}</button>
            </div>
            {move || graf_svg.get().map(|src| view! {
                <img class="planilha-svg" src=src alt={crate::t!("Gráfico do intervalo", "Chart of the range")} />
            })}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn letras_e_enderecos() {
        assert_eq!(letras(1), "A");
        assert_eq!(letras(26), "Z");
        assert_eq!(letras(27), "AA");
        assert_eq!(letras(16_384), "XFD");
        assert_eq!(endereco(7, 2), "B7");
    }

    #[test]
    fn janela_da_rolagem() {
        assert_eq!(linhas_totais(0), 100);
        assert_eq!(linhas_totais(100_000), 100_050);
        assert_eq!(primeira_da_janela(0.0), 1);
        // Rolou até a linha 1001: busca a partir da 991.
        assert_eq!(primeira_da_janela(1000.0 * ALTURA_LINHA), 991);
        assert!(!precisa_buscar(1, 1));
        assert!(precisa_buscar(1, 70));
        assert!(precisa_buscar(991, 980));
        assert!(!precisa_buscar(991, 1001));
    }

    #[test]
    fn tsv_do_excel() {
        assert_eq!(
            ler_tsv("a\tb\r\nc\td\r\n"),
            vec![vec!["a", "b"], vec!["c", "d"]]
        );
        assert_eq!(
            ler_tsv("\"x\ty\"\t\"linha\nnova\"\t\"diz \"\"oi\"\"\""),
            vec![vec!["x\ty", "linha\nnova", "diz \"oi\""]]
        );
        assert_eq!(ler_tsv("a\t\tb"), vec![vec!["a", "", "b"]]);
        assert!(ler_tsv("").is_empty());
        // Aspas no meio da célula são texto comum.
        assert_eq!(ler_tsv("5\" tela"), vec![vec!["5\" tela"]]);
    }

    #[test]
    fn colar_a_partir_da_selecao() {
        let v = celulas_coladas(3, 2, "1\t2\n3\t=A1*2");
        assert_eq!(
            v,
            vec![
                ("B3".into(), "1".into()),
                ("C3".into(), "2".into()),
                ("B4".into(), "3".into()),
                ("C4".into(), "=A1*2".into())
            ]
        );
        let grande = "x\t".repeat(100).trim_end().to_string() + "\n";
        assert_eq!(
            celulas_coladas(1, 1, &grande.repeat(100)).len(),
            MAX_COLADAS
        );
        assert_eq!(celulas_coladas(1, 16_384, "a\tb").len(), 1);
    }
}
