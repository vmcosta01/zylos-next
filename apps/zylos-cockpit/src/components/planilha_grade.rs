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
pub const LINHAS_JANELA: i32 = 160;
/// Quantas colunas a grade mostra (A..Z).
pub const COLUNAS: i32 = 26;
/// Largura de cada coluna da grade, em pixels (igual ao CSS `.planilha-cel`).
pub const LARGURA_COLUNA: i32 = 96;
/// Altura da área rolável, em pixels.
const ALTURA_AREA: f64 = 480.0;
/// Linhas a mais buscadas acima da primeira visível, para a rolagem não piscar
/// (o resto da janela fica abaixo, onde a rolagem costuma ir).
const MARGEM: i32 = 40;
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

/// Se é hora de buscar outra janela: a rolagem chegou a menos de uma tela da borda da
/// janela carregada em `inicio`. Busca antes de faltar linha, para não aparecer vazio.
pub fn precisa_buscar(inicio: i32, visivel: i32) -> bool {
    let cabem = (ALTURA_AREA / ALTURA_LINHA).ceil() as i32;
    (inicio > 1 && visivel < inicio + cabem) || visivel + 2 * cabem > inicio + LINHAS_JANELA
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

type Linhas = Vec<Vec<Cel>>;

fn ler_linha(l: &Value) -> Vec<Cel> {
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
}

/// Lê `{"celulas": [[...], ...]}` (a janela ou as linhas fixas).
fn ler_grade(g: &Value) -> Vec<Vec<Cel>> {
    g["celulas"]
        .as_array()
        .map(|ls| ls.iter().map(ler_linha).collect())
        .unwrap_or_default()
}

/// Escolhas de congelar painéis na tela: (rótulo pt, rótulo en, linhas, colunas).
pub const CONGELAR: [(&str, &str, i32, i32); 6] = [
    ("Nada congelado", "Nothing frozen", 0, 0),
    ("1ª linha", "Top row", 1, 0),
    ("2 primeiras linhas", "Top 2 rows", 2, 0),
    ("1ª coluna", "First column", 0, 1),
    ("1ª linha e 1ª coluna", "Top row and first column", 1, 1),
    ("2 linhas e 1ª coluna", "Top 2 rows and first column", 2, 1),
];

/// A grade depois de congelar `novas` linhas, só com o que a tela já tem: (primeira linha da
/// janela, janela, linhas do topo). `None` quando falta alguma linha do topo (grade rolada).
/// Gravar o arquivo de uma planilha grande leva segundos; a tela não espera por isso.
fn recongelar(
    inicio: i32,
    grade: &[Vec<Cel>],
    fixas: &[Vec<Cel>],
    novas: i32,
) -> Option<(i32, Linhas, Linhas)> {
    let antigas = fixas.len() as i32;
    // A janela logo abaixo do topo congelado: com ele na frente, ela começa na linha 1.
    let (inicio, grade) = if inicio > 1 && inicio <= antigas + 1 {
        let antes = &fixas[..(inicio - 1) as usize];
        (1, [antes, grade].concat())
    } else {
        (inicio, grade.to_vec())
    };
    let topo = (1..=novas)
        .map(|r| {
            let linha = if r <= antigas {
                fixas.get((r - 1) as usize)
            } else {
                usize::try_from(r - inicio).ok().and_then(|k| grade.get(k))
            };
            linha.cloned()
        })
        .collect::<Option<Vec<_>>>()?;
    Some((inicio, grade, topo))
}

/// Estilo que prende a coluna `c` à esquerda quando ela está entre as `congeladas`
/// (logo depois da coluna dos números, que tem 48 px; cada coluna tem 96 px).
pub fn estilo_fixa(c: i32, congeladas: i32) -> Option<String> {
    (c >= 1 && c <= congeladas).then(|| {
        format!(
            "position:sticky;left:{}px;z-index:1",
            48 + (c - 1) * LARGURA_COLUNA
        )
    })
}

/// Onde fica a caixa da célula escolhida no corpo da grade. Some quando a célula está
/// numa linha ou coluna congelada: essas células mostram a seleção nelas mesmas.
pub fn caixa_da_selecao(r: i32, c: i32, linhas_congeladas: i32, colunas_congeladas: i32) -> String {
    if r <= linhas_congeladas || c <= colunas_congeladas {
        "display:none".to_string()
    } else {
        format!(
            "top:{}px;left:{}px",
            f64::from(r - 1 - linhas_congeladas) * ALTURA_LINHA,
            48 + (c - 1) * LARGURA_COLUNA
        )
    }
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
    // O que o corpo da grade desenha: (primeira linha, linha depois da última, versão).
    // Muda uma vez por resposta, depois de `inicio` e `grade` já estarem certos. A versão
    // sobe nas recargas (abrir, aba, gravar, congelar): aí todas as linhas são refeitas;
    // na rolagem ela fica igual e as linhas que continuam na tela são reaproveitadas.
    let desenho = RwSignal::new((1i32, 1i32, 0u64));
    let barra = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let graf_intervalo = RwSignal::new(String::new());
    let graf_tipo = RwSignal::new("barras".to_string());
    let graf_svg = RwSignal::new(None::<String>);
    let congeladas = RwSignal::new((0i32, 0i32));
    let fixas = RwSignal::new(Vec::<Vec<Cel>>::new());
    let filtro_coluna = RwSignal::new(1i32);
    let filtro_texto = RwSignal::new(String::new());
    // Linhas achadas pelo filtro: (número real da linha, células). None = sem filtro.
    let filtradas = RwSignal::new(None::<(Vec<(i32, Vec<Cel>)>, bool)>);
    let pedido_filtro = StoredValue::new(0u64);
    // Conta os pedidos: só a resposta do último pedido vale.
    let pedido = StoredValue::new(0u64);
    // Rolagem: um pedido por vez. Enquanto um está a caminho, guarda só a última posição
    // pedida e busca essa quando ele chegar. Assim a tela vai se enchendo durante a
    // rolagem, em vez de cada novo pedido jogar fora o anterior.
    let em_voo = StoredValue::new(false);
    let pendente = StoredValue::new(None::<i32>);
    let pedido_graf = StoredValue::new(0u64);

    // `rolagem`: pedido vindo da rolagem (espera o anterior); os outros (abrir, trocar de
    // aba, depois de gravar) valem na hora e descartam o que estiver a caminho.
    let buscar = move |linha: i32, rolagem: bool| {
        if rolagem && em_voo.get_value() {
            pendente.set_value(Some(linha));
            return;
        }
        pendente.set_value(None);
        em_voo.set_value(true);
        let mut n = pedido.get_value() + 1;
        pedido.set_value(n);
        let mut linha = linha;
        let mut recarga = !rolagem;
        wasm_bindgen_futures::spawn_local(async move {
            loop {
                let mut url = format!(
                    "{}/janela?linha={linha}&linhas={LINHAS_JANELA}&coluna=1&colunas={COLUNAS}",
                    base.get_value()
                );
                if let Some(a) = aba.get_untracked() {
                    url.push_str(&format!("&aba={}", enc(&a)));
                }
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
                        grade.set(ler_grade(&v["grade"]));
                        let cong = &v["congeladas"];
                        congeladas.set((
                            cong[0].as_i64().unwrap_or(0) as i32,
                            cong[1].as_i64().unwrap_or(0) as i32,
                        ));
                        fixas.set(ler_grade(&v["fixas"]));
                        let l = congeladas.get_untracked().0;
                        let n_lidas = grade.with_untracked(Vec::len) as i32;
                        let tot = total.get_untracked();
                        let versao = desenho.get_untracked().2 + u64::from(recarga);
                        desenho.set((
                            linha.max(l + 1),
                            linha + n_lidas.max(LINHAS_JANELA).min(tot - linha + 1),
                            versao,
                        ));
                        // Na primeira leitura, a barra mostra a célula já escolhida (A1), em vez
                        // do texto de exemplo da caixa vazia.
                        if n == 1 {
                            let (r, c) = sel.get_untracked();
                            let cel = grade.with_untracked(|g| {
                                g.get((r - linha).max(0) as usize)
                                    .and_then(|l| l.get((c - 1) as usize))
                                    .cloned()
                                    .unwrap_or_default()
                            });
                            barra.set(cel.formula.unwrap_or(cel.valor));
                        }
                        falha.set(None);
                    }
                    Err(e) => falha.set(Some(e)),
                }
                match pendente.try_update_value(Option::take).flatten() {
                    Some(l) if l != linha => {
                        linha = l;
                        recarga = false;
                        n = pedido.get_value() + 1;
                        pedido.set_value(n);
                    }
                    _ => {
                        em_voo.set_value(false);
                        break;
                    }
                }
            }
        });
    };
    let carregar = move |linha: i32| buscar(linha, false);
    carregar(1);

    // O conteúdo da célula (r, c) que a tela já tem: nas linhas congeladas ele está em
    // `fixas`, no corpo em `grade` e, fora da janela, pode estar na lista do filtro.
    // Sem isso, escolher uma célula congelada com a grade rolada deixava a barra vazia.
    let celula = move |r: i32, c: i32| -> Cel {
        let col = (c - 1) as usize;
        let pegar = |cs: &Vec<Cel>| cs.get(col).cloned();
        if r <= congeladas.get_untracked().0 {
            return fixas
                .with_untracked(|f| f.get((r - 1) as usize).and_then(pegar))
                .unwrap_or_default();
        }
        let i = inicio.get_untracked();
        grade
            .with_untracked(|g| {
                usize::try_from(r - i)
                    .ok()
                    .and_then(|k| g.get(k))
                    .and_then(pegar)
            })
            .or_else(|| {
                filtradas.with_untracked(|f| {
                    f.as_ref()
                        .and_then(|(ls, _)| ls.iter().find(|(n, _)| *n == r))
                        .and_then(|(_, cs)| pegar(cs))
                })
            })
            .unwrap_or_default()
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

    let area = NodeRef::<leptos::html::Div>::new();
    super::rolagem_chat::ouvir_rolagem(area, move |ev| {
        use wasm_bindgen::JsCast;
        let Some(el) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let topo = f64::from(el.scroll_top());
        let fixas_n = congeladas.get_untracked().0;
        let visivel = (topo / ALTURA_LINHA).floor() as i32 + 1 + fixas_n;
        if precisa_buscar(inicio.get_untracked(), visivel) {
            buscar(primeira_da_janela(topo) + fixas_n, true);
        }
    });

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

    let filtrar = move |_: ()| {
        let texto = filtro_texto.get_untracked();
        if texto.trim().is_empty() {
            filtradas.set(None);
            return;
        }
        let mut url = format!(
            "{}/filtro?coluna={}&texto={}&colunas={COLUNAS}",
            base.get_value(),
            filtro_coluna.get_untracked(),
            enc(texto.trim())
        );
        if let Some(a) = aba.get_untracked() {
            url.push_str(&format!("&aba={}", enc(&a)));
        }
        let n = pedido_filtro.get_value() + 1;
        pedido_filtro.set_value(n);
        wasm_bindgen_futures::spawn_local(async move {
            let r = crate::gateway_http::get_json::<Value>(&url).await;
            if pedido_filtro.get_value() != n {
                return;
            }
            match r {
                Ok(v) => {
                    let linhas = v["linhas"]
                        .as_array()
                        .map(|ls| {
                            ls.iter()
                                .map(|l| {
                                    (
                                        l["linha"].as_i64().unwrap_or(0) as i32,
                                        ler_linha(&l["celulas"]),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    filtradas.set(Some((linhas, v["cortado"].as_bool().unwrap_or(false))));
                    falha.set(None);
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    let limpar_filtro = move |_| {
        pedido_filtro.set_value(pedido_filtro.get_value() + 1);
        filtro_texto.set(String::new());
        filtradas.set(None);
    };

    let congelar = move |ev: leptos::ev::Event| {
        let i: usize = event_target_value(&ev).parse().unwrap_or(0);
        let (_, _, linhas, colunas) = CONGELAR[i.min(CONGELAR.len() - 1)];
        let url = format!("{}/congelar", base.get_value());
        let mut corpo = json!({"linhas": linhas, "colunas": colunas});
        if let Some(a) = aba.get_untracked() {
            corpo["aba"] = json!(a);
        }
        wasm_bindgen_futures::spawn_local(async move {
            let ja = |topo: &[Vec<Cel>]| {
                grade.with_untracked(|g| recongelar(inicio.get_untracked(), g, topo, linhas))
            };
            let mut nova = ja(&fixas.get_untracked());
            if nova.is_none() {
                // Grade rolada: lê só as linhas do topo, que é rápido, antes de gravar.
                let mut url = format!(
                    "{}/janela?linha=1&linhas={linhas}&coluna=1&colunas={COLUNAS}",
                    base.get_value()
                );
                if let Some(a) = aba.get_untracked() {
                    url.push_str(&format!("&aba={}", enc(&a)));
                }
                if let Ok(v) = crate::gateway_http::get_json::<Value>(&url).await {
                    nova = ja(&ler_grade(&v["grade"]));
                }
            }
            let antes = (
                inicio.get_untracked(),
                grade.get_untracked(),
                congeladas.get_untracked(),
                fixas.get_untracked(),
                desenho.get_untracked(),
            );
            if let Some((de, g, topo)) = nova {
                // Uma resposta que ainda está a caminho traria o congelamento antigo.
                pedido.set_value(pedido.get_value() + 1);
                em_voo.set_value(false);
                let ate = antes.4 .1.max(de + g.len() as i32);
                inicio.set(de);
                grade.set(g);
                congeladas.set((linhas, colunas));
                fixas.set(topo);
                desenho.set((de.max(linhas + 1), ate, antes.4 .2 + 1));
            }
            let meu = pedido.get_value();
            match crate::gateway_http::post_json::<_, Value>(&url, &corpo).await {
                Ok(_) => {
                    // Rolada, a janela conta as linhas congeladas antigas: tira para não faltar
                    // linha em cima.
                    carregar((inicio.get_untracked() - antes.2 .0).max(1));
                    // O filtro aberto pula o novo cabeçalho: refaz a busca.
                    if filtradas.get_untracked().is_some() {
                        filtrar(());
                    }
                }
                Err(e) => {
                    // Só volta ao que era se nada mudou na tela desde então (rolagem, outra
                    // escolha): o que veio depois vale mais.
                    if pedido.get_value() == meu {
                        let versao = desenho.get_untracked().2 + 1;
                        inicio.set(antes.0);
                        grade.set(antes.1);
                        congeladas.set(antes.2);
                        fixas.set(antes.3);
                        desenho.set((antes.4 .0, antes.4 .1, versao));
                    }
                    falha.set(Some(e));
                }
            }
        });
    };

    // Uma célula da grade; as colunas congeladas ficam presas à esquerda. Para desenhar
    // rápido, a célula comum não acompanha nada: a seleção dela é a caixa única
    // (`planilha-sel-caixa`) por cima da grade. Só as células presas (linhas e colunas
    // congeladas, `acompanha`) e as da lista do filtro acompanham a seleção, porque a
    // caixa não fica presa junto com elas.
    let span_celula = move |r: i32, c: i32, cel: Cel, presa_c: i32, acompanha: bool| {
        let fixa = estilo_fixa(c, presa_c);
        let presa = fixa.is_some();
        let titulo = cel.formula.clone().unwrap_or_default();
        if acompanha || presa {
            view! {
                <span class="planilha-cel" class:planilha-sel=move || sel.get() == (r, c)
                    class:planilha-presa=presa
                    style=fixa.unwrap_or_default()
                    title=titulo
                    on:click=move |_| escolher(r, c)>
                    {cel.valor}
                </span>
            }
            .into_any()
        } else {
            view! {
                <span class="planilha-cel" title=titulo on:click=move |_| escolher(r, c)>
                    {cel.valor}
                </span>
            }
            .into_any()
        }
    };

    let linha_da_grade = move |r: i32| {
        // As linhas congeladas ficam no topo fixo; o corpo começa logo depois delas.
        let (l, presa_c) = congeladas.get_untracked();
        let topo = format!(
            "top:{}px;height:{}px",
            f64::from(r - 1 - l) * ALTURA_LINHA,
            ALTURA_LINHA
        );
        let i = inicio.get_untracked();
        let cels: Vec<Cel> = grade.with_untracked(|g| {
            let linha = usize::try_from(r - i).ok().and_then(|k| g.get(k));
            (1..=COLUNAS)
                .map(|c| {
                    linha
                        .and_then(|cs| cs.get((c - 1) as usize))
                        .cloned()
                        .unwrap_or_default()
                })
                .collect()
        });
        view! {
            <div class="planilha-linha" style=topo>
                <span class="planilha-num">{r}</span>
                {cels.into_iter().enumerate().map(|(j, cel)| span_celula(r, j as i32 + 1, cel, presa_c, false)).collect_view()}
            </div>
        }
    };

    view! {
        <div class="planilha">
            <div class="timeline-row planilha-barra">
                <select class="input" aria-label={crate::t!("Aba", "Sheet")}
                    on:change=move |ev| {
                        aba.set(Some(event_target_value(&ev)));
                        pedido_filtro.set_value(pedido_filtro.get_value() + 1);
                        filtradas.set(None);
                        carregar(1);
                    }>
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
                <select class="input" aria-label={crate::t!("Congelar painéis", "Freeze panes")}
                    on:change=congelar>
                    {move || {
                        let atual = congeladas.get();
                        CONGELAR.iter().enumerate().map(|(i, (pt, en, l, c))| {
                            let marcada = (*l, *c) == atual;
                            view! { <option value=i.to_string() selected=marcada>{if crate::i18n::ingles() { *en } else { *pt }}</option> }
                        }).collect_view()
                    }}
                </select>
                <button class="btn btn-sm" on:click=desfazer>{crate::t!("Desfazer", "Undo")}</button>
                <button class="btn btn-sm" on:click=baixar>{crate::t!("Baixar .xlsx", "Download .xlsx")}</button>
            </div>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            <div class="timeline-row planilha-filtro">
                <select class="input" aria-label={crate::t!("Coluna do filtro", "Filter column")}
                    on:change=move |ev| filtro_coluna.set(event_target_value(&ev).parse().unwrap_or(1))>
                    {(1..=COLUNAS).map(|c| view! { <option value=c.to_string()>{letras(c)}</option> }).collect_view()}
                </select>
                <input class="input" aria-label={crate::t!("Texto do filtro", "Filter text")}
                    placeholder={crate::t!("contém…", "contains…")}
                    prop:value=move || filtro_texto.get()
                    on:input=move |ev| filtro_texto.set(event_target_value(&ev))
                    on:keydown=move |ev| if ev.key() == "Enter" { filtrar(()); } />
                <button class="btn btn-sm" on:click=move |_| filtrar(())>{crate::t!("Filtrar", "Filter")}</button>
                <button class="btn btn-sm" on:click=limpar_filtro>{crate::t!("Limpar", "Clear")}</button>
            </div>
            {move || filtradas.get().map(|(linhas, cortado)| view! {
                <div class="planilha-filtradas">
                    <p class="text-secondary">{if linhas.is_empty() {
                        crate::t!("Nenhuma linha achada.", "No rows found.").to_string()
                    } else if cortado {
                        crate::tf!("Mostrando as primeiras {} linhas achadas.", "Showing the first {} rows found.", linhas.len())
                    } else {
                        crate::tf!("{} linha(s) achada(s).", "{} row(s) found.", linhas.len())
                    }}</p>
                    {linhas.into_iter().map(|(r, cels)| view! {
                        <div class="planilha-cabecalho planilha-achada">
                            <span class="planilha-num">{r}</span>
                            {cels.into_iter().enumerate().map(|(i, cel)| span_celula(r, i as i32 + 1, cel, congeladas.get_untracked().1, true)).collect_view()}
                        </div>
                    }).collect_view()}
                </div>
            })}
            <div node_ref=area class="planilha-area" tabindex="0"
                style=format!("height:{ALTURA_AREA}px;overflow:auto;position:relative")
                on:paste=colou
                aria-label={crate::t!("Grade da planilha (cole aqui um bloco copiado)", "Spreadsheet grid (paste a copied block here)")}>
                <div class="planilha-cabecalho" style="position:sticky;top:0;z-index:3">
                    <span class="planilha-num"></span>
                    {(1..=COLUNAS).map(|c| view! {
                        <span class="planilha-cel" class:planilha-presa=move || c <= congeladas.get().1 style=move || estilo_fixa(c, congeladas.get().1).unwrap_or_default()>{letras(c)}</span>
                    }).collect_view()}
                </div>
                {move || fixas.get().into_iter().enumerate().map(|(i, cels)| {
                    let r = i as i32 + 1;
                    view! {
                        <div class="planilha-cabecalho planilha-fixa"
                            style=format!("position:sticky;top:{}px;z-index:2", f64::from(r) * ALTURA_LINHA)>
                            <span class="planilha-num">{r}</span>
                            {cels.into_iter().enumerate().map(|(j, cel)| span_celula(r, j as i32 + 1, cel, congeladas.get_untracked().1, true)).collect_view()}
                        </div>
                    }
                }).collect_view()}
                <div style=move || format!("position:relative;height:{}px", f64::from(total.get() - congeladas.get().0) * ALTURA_LINHA)>
                    <For
                        each=move || {
                            let (de, ate, versao) = desenho.get();
                            (de..ate).map(move |r| (r, versao))
                        }
                        key=|par| *par
                        children=move |(r, _)| linha_da_grade(r)
                    />
                    <div class="planilha-sel-caixa" style=move || {
                        let (r, c) = sel.get();
                        let (l, lc) = congeladas.get();
                        caixa_da_selecao(r, c, l, lc)
                    }></div>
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

    fn linhas(de: i32, ate: i32) -> Vec<Vec<Cel>> {
        (de..=ate)
            .map(|r| {
                vec![Cel {
                    valor: format!("L{r}"),
                    formula: None,
                }]
            })
            .collect()
    }

    fn valores(ls: &[Vec<Cel>]) -> Vec<&str> {
        ls.iter().map(|l| l[0].valor.as_str()).collect()
    }

    #[test]
    fn congelar_mostra_as_linhas_sem_esperar_a_gravacao() {
        // No topo, a linha 1 já está na tela.
        let (de, g, topo) = recongelar(1, &linhas(1, 5), &[], 1).expect("linha 1 na tela");
        assert_eq!((de, g.len()), (1, 5));
        assert_eq!(valores(&topo), ["L1"]);

        // A janela começava depois da linha congelada: soltar traz a linha 1 de volta.
        let (de, g, topo) = recongelar(2, &linhas(2, 5), &linhas(1, 1), 0).expect("solta");
        assert_eq!(de, 1);
        assert_eq!(valores(&g), ["L1", "L2", "L3", "L4", "L5"]);
        assert!(topo.is_empty());

        // De 1 para 2 linhas, sem reler.
        let (_, _, topo) = recongelar(2, &linhas(2, 5), &linhas(1, 1), 2).expect("mais uma");
        assert_eq!(valores(&topo), ["L1", "L2"]);

        // Rolada, a linha 1 não está na tela: precisa ler; com ela lida, a janela fica igual.
        assert!(recongelar(40, &linhas(40, 45), &[], 1).is_none());
        let (de, g, topo) = recongelar(40, &linhas(40, 45), &linhas(1, 1), 1).expect("lida");
        assert_eq!((de, g.len()), (40, 6));
        assert_eq!(valores(&topo), ["L1"]);
    }

    #[test]
    fn coluna_congelada_fica_presa_a_esquerda() {
        assert_eq!(estilo_fixa(1, 0), None);
        assert_eq!(
            estilo_fixa(1, 1).as_deref(),
            Some("position:sticky;left:48px;z-index:1")
        );
        assert_eq!(
            estilo_fixa(2, 2).as_deref(),
            Some("position:sticky;left:144px;z-index:1")
        );
        assert_eq!(estilo_fixa(3, 2), None);
        assert!(CONGELAR
            .iter()
            .all(|(_, _, l, c)| (0..=10).contains(l) && (0..=10).contains(c)));
    }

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
        // Rolou até a linha 1001: busca a partir da 961.
        assert_eq!(primeira_da_janela(1000.0 * ALTURA_LINHA), 961);
        assert!(!precisa_buscar(1, 1));
        // Busca a próxima janela quando falta menos de uma tela (20 linhas) para a borda.
        assert!(!precisa_buscar(1, 121));
        assert!(precisa_buscar(1, 122));
        assert!(precisa_buscar(961, 970));
        // Logo depois de buscar a partir da posição 1001, não busca de novo.
        assert!(!precisa_buscar(961, 1001));
    }

    #[test]
    fn caixa_da_selecao_no_corpo() {
        assert_eq!(caixa_da_selecao(1, 1, 0, 0), "top:0px;left:48px");
        assert_eq!(caixa_da_selecao(3, 2, 1, 0), "top:24px;left:144px");
        assert_eq!(caixa_da_selecao(1, 5, 1, 0), "display:none");
        assert_eq!(caixa_da_selecao(9, 1, 1, 1), "display:none");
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
