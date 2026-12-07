//! Seção "Mods" das preferências do cockpit: painéis, temas e estilos
//! fornecidos por mods. Nada de HTML vindo de fora: cada bloco é desenhado
//! por um componente nosso.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::gateway_http::{get_json_detalhado, post_json_detalhado};

// ---------- Tipos das rotas do gateway ----------

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct TelaMod {
    titulo: String,
    blocos: Vec<Value>,
}

impl Default for TelaMod {
    fn default() -> Self {
        Self {
            titulo: String::new(),
            blocos: Vec::new(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct TelaDeMod {
    mod_nome: String,
    lugar: String,
    tela: TelaMod,
}

impl Default for TelaDeMod {
    fn default() -> Self {
        Self {
            mod_nome: String::new(),
            lugar: String::new(),
            tela: TelaMod::default(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct RespostaTelas {
    telas: Vec<TelaDeMod>,
}

impl Default for RespostaTelas {
    fn default() -> Self {
        Self { telas: Vec::new() }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct RespostaTemas {
    temas: Vec<TemaDeMod>,
}

impl Default for RespostaTemas {
    fn default() -> Self {
        Self { temas: Vec::new() }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct TemaDeMod {
    mod_nome: String,
    arquivo: String,
    tema: TemaConteudo,
}

impl Default for TemaDeMod {
    fn default() -> Self {
        Self {
            mod_nome: String::new(),
            arquivo: String::new(),
            tema: TemaConteudo::default(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct TemaConteudo {
    nome: String,
    cores: std::collections::HashMap<String, String>,
}

impl Default for TemaConteudo {
    fn default() -> Self {
        Self {
            nome: String::new(),
            cores: std::collections::HashMap::new(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct RespostaEstilos {
    estilos: Vec<EstiloDeMod>,
}

impl Default for RespostaEstilos {
    fn default() -> Self {
        Self {
            estilos: Vec::new(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct EstiloDeMod {
    mod_nome: String,
    arquivo: String,
    estilo: EstiloConteudo,
}

impl Default for EstiloDeMod {
    fn default() -> Self {
        Self {
            mod_nome: String::new(),
            arquivo: String::new(),
            estilo: EstiloConteudo::default(),
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct EstiloConteudo {
    nome: String,
    descricao: String,
    instrucoes: String,
    tokens_por_turno: u32,
}

impl Default for EstiloConteudo {
    fn default() -> Self {
        Self {
            nome: String::new(),
            descricao: String::new(),
            instrucoes: String::new(),
            tokens_por_turno: 0,
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct RespostaAcao {
    tela: TelaMod,
}

impl Default for RespostaAcao {
    fn default() -> Self {
        Self {
            tela: TelaMod::default(),
        }
    }
}

#[derive(serde::Serialize)]
struct CorpoNome {
    nome: String,
}

#[derive(serde::Serialize)]
struct CorpoAcaoTela {
    mod_: String,
    lugar: String,
    acao: String,
}

// ---------- Bloco: enum com tag "tipo" ----------

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Bloco {
    Texto {
        texto: String,
        #[serde(default)]
        destaque: bool,
    },
    Lista {
        #[serde(default)]
        itens: Vec<String>,
    },
    Tabela {
        #[serde(default)]
        colunas: Vec<String>,
        #[serde(default)]
        linhas: Vec<Vec<String>>,
    },
    Progresso {
        rotulo: String,
        #[serde(default)]
        valor: f64,
        #[serde(default)]
        maximo: f64,
    },
    Grafico {
        rotulo: String,
        #[serde(default)]
        pontos: Vec<f64>,
    },
    Botoes {
        #[serde(default)]
        botoes: Vec<BotaoBloco>,
    },
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
struct BotaoBloco {
    rotulo: String,
    acao: String,
}

impl Default for BotaoBloco {
    fn default() -> Self {
        Self {
            rotulo: String::new(),
            acao: String::new(),
        }
    }
}

fn converter_bloco(v: &Value) -> Option<Bloco> {
    match serde_json::from_value::<Bloco>(v.clone()) {
        Ok(b) => Some(b),
        Err(_) => None,
    }
}

// ---------- Funções puras testáveis ----------

/// Converte a chave de cor de um tema no nome da variável CSS do cockpit.
fn var_css(chave: &str) -> Option<&'static str> {
    match chave {
        "fundo" => Some("--background"),
        "superficie" => Some("--card"),
        "texto" => Some("--foreground"),
        "texto_suave" => Some("--muted-foreground"),
        "destaque" => Some("--accent"),
        "perigo" => Some("--destructive"),
        "sucesso" => Some("--success"),
        "borda" => Some("--border"),
        _ => None,
    }
}

/// Aceita apenas cores hex do tipo #rgb ou #rrggbb.
fn cor_valida(s: &str) -> bool {
    let corpo = match s.strip_prefix('#') {
        Some(c) => c,
        None => return false,
    };
    if corpo.len() != 3 && corpo.len() != 6 {
        return false;
    }
    corpo.chars().all(|c| c.is_ascii_hexdigit())
}

/// Monta o atributo `points` de uma polyline SVG 240x60 a partir dos pontos.
/// Vazio = "". Um ponto = linha reta no meio da altura. Normaliza min/max.
fn pontos_svg(pontos: &[f64], largura: f64, altura: f64) -> String {
    if pontos.is_empty() {
        return String::new();
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for &p in pontos {
        if p < min {
            min = p;
        }
        if p > max {
            max = p;
        }
    }
    let n = pontos.len();
    let escala_y = |v: f64| -> f64 {
        if (max - min).abs() < f64::EPSILON {
            altura / 2.0
        } else {
            let rel = (v - min) / (max - min);
            // y cresce para baixo no SVG; valor alto fica no topo
            (1.0 - rel) * (altura - 2.0) + 1.0
        }
    };
    let passo_x = if n == 1 {
        0.0
    } else {
        largura / (n as f64 - 1.0)
    };
    let mut partes: Vec<String> = Vec::with_capacity(n);
    for (i, &p) in pontos.iter().enumerate() {
        let x = if n == 1 { largura / 2.0 } else { passo_x * i as f64 };
        partes.push(format!("{:.2},{:.2}", x, escala_y(p)));
    }
    partes.join(" ")
}

// ---------- Componente 1: TelasMods ----------

#[component]
pub fn TelasMods() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<RespostaTelas, String>>);
    let mensagem = RwSignal::new(None::<String>);
    // telas substituídas por ação de botão, por mod
    let telas_atuais: RwSignal<std::collections::HashMap<String, TelaMod>> =
        RwSignal::new(std::collections::HashMap::new());

    let carregar = move || {
        mensagem.set(None);
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<RespostaTelas>("/api/v1/mods/telas?lugar=painel").await {
                Ok(r) => {
                    let mut mapa = std::collections::HashMap::new();
                    for t in &r.telas {
                        mapa.insert(t.mod_nome.clone(), t.tela.clone());
                    }
                    telas_atuais.set(mapa);
                    estado.set(Some(Ok(r)));
                }
                Err(e) => {
                    if e.contains("403") {
                        estado.set(Some(Err(crate::t!(
                            "Sem permissão para ver os painéis dos mods (403).",
                            "No permission to view mod panels (403)."
                        )
                        .to_string())));
                    } else {
                        estado.set(Some(Err(e)));
                    }
                }
            }
        });
    };
    carregar();

    let rodar_acao = move |mod_nome: String, lugar: String, acao: String| {
        mensagem.set(None);
        leptos::task::spawn_local(async move {
            let corpo = CorpoAcaoTela {
                mod_: mod_nome.clone(),
                lugar,
                acao,
            };
            match post_json_detalhado::<CorpoAcaoTela, RespostaAcao>(
                "/api/v1/mods/telas/acao",
                &corpo,
            )
            .await
            {
                Ok(r) => {
                    telas_atuais.update(|m| {
                        m.insert(mod_nome, r.tela);
                    });
                }
                Err(e) => {
                    if e.contains("403") {
                        mensagem.set(Some(crate::t!(
                            "Sem permissão para essa ação (403).",
                            "No permission for that action (403)."
                        )
                        .to_string()));
                    } else {
                        mensagem.set(Some(e));
                    }
                }
            }
        });
    };

    view! {
        <div data-teste="mods-telas" style="display:flex;flex-direction:column;gap:10px">
            <div style="display:flex;align-items:center;gap:10px">
                <h3 style="margin:0">{crate::t!("Painéis dos mods", "Mod panels")}</h3>
                <button class="secondary" on:click=move |_| carregar()>
                    {crate::t!("Recarregar", "Reload")}
                </button>
            </div>
            {move || match mensagem.get() {
                Some(m) => view! { <p class="error-banner">{m}</p> }.into_any(),
                None => view! { <span></span> }.into_any(),
            }}
            {move || match estado.get() {
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    if r.telas.is_empty() {
                        view! {
                            <p class="badge warn">
                                {crate::t!("Nenhum mod fornece painéis.", "No mod provides panels.")}
                            </p>
                        }.into_any()
                    } else {
                        let ordem: Vec<(String, String)> = r
                            .telas
                            .iter()
                            .map(|t| (t.mod_nome.clone(), t.tela.titulo.clone()))
                            .collect();
                        let cartoes: Vec<leptos::prelude::AnyView> = ordem
                            .into_iter()
                            .map(|(mod_nome, titulo)| {
                                let mod_para_bloco = mod_nome.clone();
                                let mod_para_titulo = mod_nome.clone();
                                let lugar_fixo = "painel".to_string();
                                let acao_handler = move |acao: String| {
                                    rodar_acao(mod_para_bloco.clone(), lugar_fixo.clone(), acao)
                                };
                                let chave = mod_nome.clone();
                                view! {
                                    <div class="card" data-teste="mods-telas-cartao" style="display:flex;flex-direction:column;gap:8px">
                                        <div style="display:flex;align-items:center;gap:8px">
                                            <h4 style="margin:0">{titulo}</h4>
                                            <span class="badge ok">{mod_para_titulo.clone()}</span>
                                        </div>
                                        {move || match telas_atuais.get().get(&chave).cloned() {
                                            None => view! { <p>{crate::t!("Sem tela.", "No screen.")}</p> }.into_any(),
                                            Some(tela) => {
                                                let blocos_desenhados: Vec<leptos::prelude::AnyView> = tela
                                                    .blocos
                                                    .iter()
                                                    .filter_map(|v| converter_bloco(v))
                                                    .map(|b| bloco(b, acao_handler.clone()))
                                                    .collect();
                                                view! {
                                                    <div style="display:flex;flex-direction:column;gap:8px">
                                                        {blocos_desenhados}
                                                    </div>
                                                }.into_any()
                                            }
                                        }}
                                    </div>
                                }.into_any()
                            })
                            .collect();
                        view! {
                            <div style="display:flex;flex-direction:column;gap:10px">
                                {cartoes}
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

/// Desenha um bloco de tela como componente nosso (nunca HTML do mod).
fn bloco(b: Bloco, acao_handler: impl Fn(String) + 'static + Clone) -> leptos::prelude::AnyView {
    match b {
        Bloco::Texto { texto, destaque } => {
            if destaque {
                view! { <p style="font-weight:600"><strong>{texto}</strong></p> }.into_any()
            } else {
                view! { <p>{texto}</p> }.into_any()
            }
        }
        Bloco::Lista { itens } => {
            let li: Vec<leptos::prelude::AnyView> = itens
                .into_iter()
                .map(|i| view! { <li>{i}</li> }.into_any())
                .collect();
            view! { <ul>{li}</ul> }.into_any()
        }
        Bloco::Tabela { colunas, linhas } => {
            let th: Vec<leptos::prelude::AnyView> = colunas
                .into_iter()
                .map(|c| view! { <th>{c}</th> }.into_any())
                .collect();
            let tr: Vec<leptos::prelude::AnyView> = linhas
                .into_iter()
                .map(|linha| {
                    let td: Vec<leptos::prelude::AnyView> = linha
                        .into_iter()
                        .map(|c| view! { <td>{c}</td> }.into_any())
                        .collect();
                    view! { <tr>{td}</tr> }.into_any()
                })
                .collect();
            view! {
                <table style="border-collapse:collapse">
                    <thead><tr>{th}</tr></thead>
                    <tbody>{tr}</tbody>
                </table>
            }
            .into_any()
        }
        Bloco::Progresso { rotulo, valor, maximo } => {
            let max = if maximo > 0.0 { maximo } else { 1.0 };
            let val = if valor.is_finite() && valor >= 0.0 && valor <= max { valor } else { max };
            view! {
                <div style="display:flex;align-items:center;gap:8px">
                    <span>{rotulo}</span>
                    <progress value={format!("{}", val)} max={format!("{}", max)} />
                    <span>
                        {format!("{} / {}", val, max)}
                    </span>
                </div>
            }
            .into_any()
        }
        Bloco::Grafico { rotulo, pontos } => {
            let pts = pontos_svg(&pontos, 240.0, 60.0);
            view! {
                <div style="display:flex;flex-direction:column;gap:4px">
                    <span>{rotulo}</span>
                    <svg width="240" height="60" data-teste="mods-telas-grafico">
                        <polyline
                            points={pts}
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                        />
                    </svg>
                </div>
            }
            .into_any()
        }
        Bloco::Botoes { botoes } => {
            let alvo = acao_handler;
            let btns: Vec<leptos::prelude::AnyView> = botoes
                .into_iter()
                .filter(|b| !b.acao.is_empty())
                .map(|b| {
                    let handler = alvo.clone();
                    let acao = b.acao.clone();
                    view! {
                        <button
                            class="secondary"
                            data-teste="mods-telas-botao"
                            on:click=move |_| handler(acao.clone())
                        >
                            {b.rotulo}
                        </button>
                    }
                    .into_any()
                })
                .collect();
            view! { <div style="display:flex;flex-wrap:wrap;gap:8px">{btns}</div> }.into_any()
        }
    }
}

// ---------- Componente 2: TemasMods ----------

#[component]
pub fn TemasMods() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<RespostaTemas, String>>);
    let mensagem = RwSignal::new(None::<String>);
    let sucesso = RwSignal::new(None::<String>);

    let carregar = move || {
        mensagem.set(None);
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<RespostaTemas>("/api/v1/mods/temas").await {
                Ok(r) => estado.set(Some(Ok(r))),
                Err(e) => {
                    if e.contains("403") {
                        estado.set(Some(Err(crate::t!(
                            "Sem permissão para ver os temas dos mods (403).",
                            "No permission to view mod themes (403)."
                        )
                        .to_string())));
                    } else {
                        estado.set(Some(Err(e)));
                    }
                }
            }
        });
    };
    carregar();

    let aplicar = move |mod_nome: String, arquivo: String, cores: std::collections::HashMap<String, String>| {
        mensagem.set(None);
        sucesso.set(None);
        // Monta o mapa de variáveis do SkinTheme, validando cada cor de novo no cliente.
        let mut vars: Vec<(String, String)> = Vec::new();
        for (chave, valor) in &cores {
            if let Some(variavel) = var_css(chave) {
                if cor_valida(valor) {
                    vars.push((variavel.to_string(), valor.clone()));
                }
            }
        }
        if vars.is_empty() {
            mensagem.set(Some(crate::t!(
                "Nenhuma cor do tema é válida; tema não aplicado.",
                "No theme color is valid; theme not applied."
            )
            .to_string()));
            return;
        }
        let tema = crate::components::skin_themes::SkinTheme {
            id: format!("mod:{}:{}", mod_nome, arquivo),
            name: cores.get("nome").cloned().unwrap_or_default(),
            description: String::new(),
            preview_color: vars
                .iter()
                .find(|(v, _)| v == "--accent")
                .map(|(_, c)| c.clone())
                .unwrap_or_else(|| "#888888".to_string()),
            css_variables: vars,
        };
        tema.apply();
        sucesso.set(Some(crate::t!("Tema aplicado.", "Theme applied.").to_string()));
    };

    view! {
        <div data-teste="mods-temas" style="display:flex;flex-direction:column;gap:10px">
            <div style="display:flex;align-items:center;gap:10px">
                <h3 style="margin:0">{crate::t!("Temas", "Themes")}</h3>
                <button class="secondary" on:click=move |_| carregar()>
                    {crate::t!("Recarregar", "Reload")}
                </button>
            </div>
            {move || match mensagem.get() {
                Some(m) => view! { <p class="error-banner">{m}</p> }.into_any(),
                None => view! { <span></span> }.into_any(),
            }}
            {move || match sucesso.get() {
                Some(m) => view! { <p class="success-banner">{m}</p> }.into_any(),
                None => view! { <span></span> }.into_any(),
            }}
            {move || match estado.get() {
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    if r.temas.is_empty() {
                        view! {
                            <p class="badge warn">
                                {crate::t!("Nenhum mod fornece temas.", "No mod provides themes.")}
                            </p>
                        }.into_any()
                    } else {
                        let temas: Vec<TemaDeMod> = r.temas.clone();
                        let cartoes: Vec<leptos::prelude::AnyView> = temas
                            .into_iter()
                            .map(|t| {
                                let mod_nome = t.mod_nome.clone();
                                let arquivo = t.arquivo.clone();
                                let nome_tema = t.tema.nome.clone();
                                let cores = t.tema.cores.clone();
                                let amostras: Vec<leptos::prelude::AnyView> = cores
                                    .iter()
                                    .filter(|(_, v)| cor_valida(v))
                                    .map(|(chave, v)| {
                                        let fundo = v.clone();
                                        let rotulo = chave.clone();
                                        view! {
                                            <span
                                                class="badge"
                                                data-teste="mods-temas-cor"
                                                style=format!(
                                                    "background:{};color:#fff;width:26px;height:26px;display:inline-flex;align-items:center;justify-content:center",
                                                    fundo
                                                )
                                                title={rotulo}
                                            >{" "}</span>
                                        }.into_any()
                                    })
                                    .collect();
                                let mod_clicado = mod_nome.clone();
                                let arquivo_clicado = arquivo.clone();
                                let cores_clicadas = cores.clone();
                                view! {
                                    <div class="card" data-teste="mods-temas-cartao" style="display:flex;flex-direction:column;gap:8px">
                                        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                            <h4 style="margin:0">{nome_tema}</h4>
                                            <span class="badge ok">{mod_nome.clone()}</span>
                                        </div>
                                        <div style="display:flex;gap:6px;align-items:center">{amostras}</div>
                                        <div>
                                            <button
                                                data-teste="mods-temas-aplicar"
                                                on:click=move |_| aplicar(
                                                    mod_clicado.clone(),
                                                    arquivo_clicado.clone(),
                                                    cores_clicadas.clone(),
                                                )
                                            >
                                                {crate::t!("Aplicar", "Apply")}
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            })
                            .collect();
                        view! {
                            <div style="display:flex;flex-direction:column;gap:10px">
                                {cartoes}
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

// ---------- Componente 3: EstilosMods ----------

#[component]
pub fn EstilosMods() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<RespostaEstilos, String>>);
    let mensagem = RwSignal::new(None::<String>);

    let carregar = move || {
        mensagem.set(None);
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<RespostaEstilos>("/api/v1/mods/estilos").await {
                Ok(r) => estado.set(Some(Ok(r))),
                Err(e) => {
                    if e.contains("403") {
                        estado.set(Some(Err(crate::t!(
                            "Sem permissão para ver os estilos dos mods (403).",
                            "No permission to view mod styles (403)."
                        )
                        .to_string())));
                    } else {
                        estado.set(Some(Err(e)));
                    }
                }
            }
        });
    };
    carregar();

    view! {
        <div data-teste="mods-estilos" style="display:flex;flex-direction:column;gap:10px">
            <div style="display:flex;align-items:center;gap:10px">
                <h3 style="margin:0">{crate::t!("Estilos de resposta", "Response styles")}</h3>
                <button class="secondary" on:click=move |_| carregar()>
                    {crate::t!("Recarregar", "Reload")}
                </button>
            </div>
            {move || match mensagem.get() {
                Some(m) => view! { <p class="error-banner">{m}</p> }.into_any(),
                None => view! { <span></span> }.into_any(),
            }}
            {move || match estado.get() {
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    if r.estilos.is_empty() {
                        view! {
                            <p class="badge warn">
                                {crate::t!("Nenhum mod fornece estilos.", "No mod provides styles.")}
                            </p>
                        }.into_any()
                    } else {
                        let estilos: Vec<EstiloDeMod> = r.estilos.clone();
                        let cartoes: Vec<leptos::prelude::AnyView> = estilos
                            .into_iter()
                            .map(|e| {
                                view! {
                                    <div class="card" data-teste="mods-estilos-cartao" style="display:flex;flex-direction:column;gap:8px">
                                        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                            <h4 style="margin:0">{e.estilo.nome.clone()}</h4>
                                            <span class="badge ok">{e.mod_nome.clone()}</span>
                                            <span class="badge warn">
                                                {crate::tf!(
                                                    "custa cerca de {} tokens por turno",
                                                    "costs about {} tokens per turn",
                                                    e.estilo.tokens_por_turno
                                                )}
                                            </span>
                                        </div>
                                        <p>{e.estilo.descricao.clone()}</p>
                                        <details>
                                            <summary>{crate::t!("Instruções", "Instructions")}</summary>
                                            <p>{e.estilo.instrucoes.clone()}</p>
                                        </details>
                                    </div>
                                }.into_any()
                            })
                            .collect();
                        view! {
                            <div style="display:flex;flex-direction:column;gap:10px">
                                {cartoes}
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}

// ---------- Testes (rodam nativo, sem navegador) ----------

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pontos_svg_vazio() {
        assert_eq!(pontos_svg(&[], 240.0, 60.0), "");
    }

    #[test]
    fn pontos_svg_um_ponto_eh_reta_no_meio() {
        let s = pontos_svg(&[5.0], 240.0, 60.0);
        // um ponto só: linha reta, x centralizado, y no meio da altura
        assert_eq!(s, "120.00,30.00");
    }

    #[test]
    fn pontos_svg_varios_normalizados() {
        let s = pontos_svg(&[0.0, 10.0], 240.0, 60.0);
        let partes: Vec<&str> = s.split(' ').collect();
        assert_eq!(partes.len(), 2);
        // primeiro ponto no topo (valor maximo -> y proximo de 1), ultimo embaixo
        let primeira: Vec<&str> = partes[0].split(',').collect();
        let segunda: Vec<&str> = partes[1].split(',').collect();
        assert_eq!(primeira[0], "0.00");
        assert_eq!(segunda[0], "240.00");
        let y0: f64 = primeira[1].parse().unwrap_or(0.0);
        let y1: f64 = segunda[1].parse().unwrap_or(0.0);
        assert!((y0 - 1.0).abs() < 0.01, "y0 = {}", y0);
        assert!((y1 - 59.0).abs() < 0.01, "y1 = {}", y1);
    }

    #[test]
    fn cores_validas() {
        assert!(cor_valida("#abc"));
        assert!(cor_valida("#aabbcc"));
        assert!(cor_valida("#ABC"));
        assert!(!cor_valida("red"));
        assert!(!cor_valida("#12345"));
        assert!(!cor_valida("#abc;x"));
        assert!(!cor_valida(""));
    }

    #[test]
    fn mapa_variaveis_css() {
        assert_eq!(var_css("fundo"), Some("--background"));
        assert_eq!(var_css("superficie"), Some("--card"));
        assert_eq!(var_css("texto"), Some("--foreground"));
        assert_eq!(var_css("texto_suave"), Some("--muted-foreground"));
        assert_eq!(var_css("destaque"), Some("--accent"));
        assert_eq!(var_css("perigo"), Some("--destructive"));
        assert_eq!(var_css("sucesso"), Some("--success"));
        assert_eq!(var_css("borda"), Some("--border"));
        assert_eq!(var_css("desconhecida"), None);
    }
}
