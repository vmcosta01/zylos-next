//! SkinThemes — sistema de temas visuais com 5+ skins para o cockpit
//!
//! Inspirado em: OpenMausBot (theme switcher), Paperclip (design tokens).
//! Permite trocar entre temas pré-definidos que alteram cores, fontes e espaçamento
//! via CSS custom properties injetadas dinamicamente.
//!
//! ## Temas Disponíveis
//! - Default (dark azul/roxo)
//! - Ocean (azul profundo/teal)
//! - Forest (verde/esmeralda)
//! - Sunset (laranja/âmbar)
//! - Rose (rosa/fúcsia)
//! - Monochrome (cinza neutro)
//! - Cyberpunk (neon verde/preto)
//!
//! ## Related Documents
//! - Implementation Plan: [IMPLEMENTATION_PLAN_DETAILED.md](../../docs/IMPLEMENTATION_PLAN_DETAILED.md) §5.1 Task 4.2

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use serde::{Deserialize, Serialize};

/// Definição de um tema/skin
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkinTheme {
    pub id: String,
    pub name: String,
    pub description: String,
    pub preview_color: String,
    pub css_variables: Vec<(String, String)>,
}

/// Onde ficam as cores escolhidas (JSON de pares token e cor), para valer ao recarregar.
const CORES_SALVAS: &str = "zylos-skin-cores";
/// Onde fica o id do tema pronto escolhido.
const TEMA_SALVO: &str = "zylos-skin-theme";

/// Propriedade que diz ao navegador se a página é clara ou escura.
const ESQUEMA: &str = "color-scheme";

/// Tokens do `design-tokens.css` que cada cor de tema muda.
const TOKENS: [(&str, &[&str]); 8] = [
    ("background", &["--paper"]),
    ("card", &["--surface"]),
    ("foreground", &["--ink"]),
    ("muted-foreground", &["--ink-2", "--ink-3"]),
    ("accent", &["--signal"]),
    ("destructive", &["--err"]),
    ("success", &["--ok"]),
    ("border", &["--border"]),
];

/// Tokens que o tema não escolhe e saem das cores dele: `(depende de, token, valor)`. Sem isso a
/// lateral clara ficaria com o texto claro de um tema escuro.
const DERIVADOS: [(&str, &str, &str); 7] = [
    (
        "--paper",
        "--sunken",
        "color-mix(in oklch, var(--paper) 94%, var(--ink))",
    ),
    (
        "--paper",
        "--lateral",
        "color-mix(in oklch, var(--paper) 94%, var(--ink))",
    ),
    (
        "--paper",
        "--lateral-hover",
        "color-mix(in oklch, var(--paper) 88%, var(--ink))",
    ),
    (
        "--paper",
        "--lateral-ativo",
        "color-mix(in oklch, var(--paper) 84%, var(--ink))",
    ),
    (
        "--border",
        "--border-strong",
        "color-mix(in oklch, var(--border) 60%, var(--ink))",
    ),
    (
        "--signal",
        "--signal-bg",
        "color-mix(in oklch, var(--signal) 14%, var(--paper))",
    ),
    ("--signal", "--on-signal", "var(--paper)"),
];

/// Aceita apenas cores hex do tipo #rgb ou #rrggbb.
pub fn cor_valida(s: &str) -> bool {
    s.strip_prefix('#').is_some_and(|corpo| {
        matches!(corpo.len(), 3 | 6) && corpo.chars().all(|c| c.is_ascii_hexdigit())
    })
}

/// As cores do tema (nome e cor) nos tokens de verdade. Nome desconhecido ou cor inválida fica
/// de fora.
fn nos_tokens(cores: &[(String, String)]) -> Vec<(String, String)> {
    cores
        .iter()
        .filter(|(_, cor)| cor_valida(cor))
        .flat_map(|(nome, cor)| {
            let tokens = TOKENS.iter().find(|(n, _)| n == nome).map(|(_, t)| *t);
            tokens
                .unwrap_or_default()
                .iter()
                .map(move |token| (token.to_string(), cor.clone()))
        })
        .collect()
}

/// O que foi guardado, conferido de novo: o localStorage não é de confiança.
fn ler_salvas(json: &str) -> Vec<(String, String)> {
    let mut salvas: Vec<(String, String)> = serde_json::from_str(json).unwrap_or_default();
    salvas.retain(|(token, cor)| {
        cor_valida(cor) && TOKENS.iter().any(|(_, ts)| ts.contains(&token.as_str()))
    });
    salvas
}

/// Fundo escuro pede controles do navegador (ícones de botão, rolagem) para o escuro.
fn fundo_escuro(cor: &str) -> bool {
    let corpo = cor.trim_start_matches('#');
    let largura = corpo.len() / 3;
    let canal = |i: usize| {
        let c = corpo.get(i * largura..(i + 1) * largura).unwrap_or("0");
        let v = u32::from_str_radix(c, 16).unwrap_or(0);
        if largura == 1 {
            v * 17
        } else {
            v
        }
    };
    canal(0) * 299 + canal(1) * 587 + canal(2) * 114 < 128_000
}

/// As cores do tema e o que sai delas.
fn com_derivados(cores: &[(String, String)]) -> Vec<(&str, &str)> {
    let derivados = DERIVADOS
        .iter()
        .filter(|(base, _, _)| cores.iter().any(|(token, _)| token == base))
        .map(|(_, token, valor)| (*token, *valor));
    let esquema = cores
        .iter()
        .find(|(token, _)| token == "--paper")
        .map(|(_, cor)| (ESQUEMA, if fundo_escuro(cor) { "dark" } else { "light" }));
    cores
        .iter()
        .map(|(token, cor)| (token.as_str(), cor.as_str()))
        .chain(derivados)
        .chain(esquema)
        .collect()
}

fn estilo_da_raiz() -> Option<web_sys::CssStyleDeclaration> {
    let raiz = web_sys::window()?.document()?.document_element()?;
    Some(raiz.dyn_into::<web_sys::HtmlElement>().ok()?.style())
}

fn armazenamento() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Troca as cores da tela pelas dadas, sem deixar nenhuma do tema anterior.
fn pintar(cores: &[(String, String)]) {
    let Some(estilo) = estilo_da_raiz() else {
        return;
    };
    let do_tema = TOKENS.iter().flat_map(|(_, ts)| ts.iter());
    for token in do_tema.chain(DERIVADOS.iter().map(|(_, token, _)| token)) {
        let _ = estilo.remove_property(token);
    }
    let _ = estilo.remove_property(ESQUEMA);
    for (token, valor) in com_derivados(cores) {
        let _ = estilo.set_property(token, valor);
    }
}

/// Volta às cores do cockpit (claro ou escuro) e esquece o tema escolhido.
pub fn voltar_ao_padrao() {
    pintar(&[]);
    if let Some(a) = armazenamento() {
        let _ = a.remove_item(CORES_SALVAS);
        let _ = a.remove_item(TEMA_SALVO);
    }
}

/// Na partida do cockpit: repõe as cores escolhidas antes.
pub fn reaplicar_salvo() {
    let salvo = armazenamento().and_then(|a| a.get_item(CORES_SALVAS).ok().flatten());
    if let Some(json) = salvo {
        pintar(&ler_salvas(&json));
    }
}

impl SkinTheme {
    /// Aplica as cores do tema e as guarda. Tema sem cores (o "default") volta ao padrão.
    pub fn apply(&self) {
        let cores = nos_tokens(&self.css_variables);
        if cores.is_empty() {
            voltar_ao_padrao();
            return;
        }
        pintar(&cores);
        if let (Some(a), Ok(json)) = (armazenamento(), serde_json::to_string(&cores)) {
            let _ = a.set_item(CORES_SALVAS, &json);
            let _ = a.set_item(TEMA_SALVO, &self.id);
        }
    }
}

/// Retorna todos os temas disponíveis
pub fn available_themes() -> Vec<SkinTheme> {
    vec![
        SkinTheme {
            id: "default".into(),
            name: "Default".into(),
            description: crate::t!(
                "As cores do cockpit, no claro e no escuro",
                "The cockpit's own colors, light and dark"
            )
            .into(),
            preview_color: "#C2410C".into(),
            css_variables: vec![],
        },
        SkinTheme {
            id: "ocean".into(),
            name: "Ocean".into(),
            description: crate::t!(
                "Azul profundo com acentos teal",
                "Deep blue with teal accents"
            )
            .into(),
            preview_color: "#0EA5E9".into(),
            css_variables: vec![
                ("foreground".into(), "#E0F2FE".into()),
                ("background".into(), "#0C1929".into()),
                ("card".into(), "#162032".into()),
                ("accent".into(), "#0EA5E9".into()),
                ("muted-foreground".into(), "#7DD3FC".into()),
                ("border".into(), "#1E3A5F".into()),
                ("destructive".into(), "#F43F5E".into()),
                ("success".into(), "#14B8A6".into()),
            ],
        },
        SkinTheme {
            id: "forest".into(),
            name: "Forest".into(),
            description: crate::t!(
                "Verde esmeralda com tons naturais",
                "Emerald green with natural tones"
            )
            .into(),
            preview_color: "#10B981".into(),
            css_variables: vec![
                ("foreground".into(), "#ECFDF5".into()),
                ("background".into(), "#052E16".into()),
                ("card".into(), "#064E3B".into()),
                ("accent".into(), "#10B981".into()),
                ("muted-foreground".into(), "#6EE7B7".into()),
                ("border".into(), "#065F46".into()),
                ("destructive".into(), "#DC2626".into()),
                ("success".into(), "#22C55E".into()),
            ],
        },
        SkinTheme {
            id: "sunset".into(),
            name: "Sunset".into(),
            description: crate::t!(
                "Laranja quente com acentos âmbar",
                "Warm orange with amber accents"
            )
            .into(),
            preview_color: "#F59E0B".into(),
            css_variables: vec![
                ("foreground".into(), "#FFF7ED".into()),
                ("background".into(), "#1C0F00".into()),
                ("card".into(), "#2D1B00".into()),
                ("accent".into(), "#F59E0B".into()),
                ("muted-foreground".into(), "#FCD34D".into()),
                ("border".into(), "#451A03".into()),
                ("destructive".into(), "#EF4444".into()),
                ("success".into(), "#84CC16".into()),
            ],
        },
        SkinTheme {
            id: "rose".into(),
            name: "Rose".into(),
            description: crate::t!(
                "Rosa fúcsia com toques suaves",
                "Fuchsia pink with soft touches"
            )
            .into(),
            preview_color: "#EC4899".into(),
            css_variables: vec![
                ("foreground".into(), "#FDF2F8".into()),
                ("background".into(), "#1A0011".into()),
                ("card".into(), "#2D0020".into()),
                ("accent".into(), "#EC4899".into()),
                ("muted-foreground".into(), "#F9A8D4".into()),
                ("border".into(), "#4A0033".into()),
                ("destructive".into(), "#F43F5E".into()),
                ("success".into(), "#10B981".into()),
            ],
        },
        SkinTheme {
            id: "monochrome".into(),
            name: "Monochrome".into(),
            description: crate::t!("Cinza neutro minimalista", "Neutral minimalist gray").into(),
            preview_color: "#A3A3A3".into(),
            css_variables: vec![
                ("foreground".into(), "#F5F5F5".into()),
                ("background".into(), "#171717".into()),
                ("card".into(), "#262626".into()),
                ("accent".into(), "#A3A3A3".into()),
                ("muted-foreground".into(), "#737373".into()),
                ("border".into(), "#404040".into()),
                ("destructive".into(), "#DC2626".into()),
                ("success".into(), "#65A30D".into()),
            ],
        },
        SkinTheme {
            id: "cyberpunk".into(),
            name: "Cyberpunk".into(),
            description: crate::t!(
                "Neon verde sobre preto intenso",
                "Green neon over deep black"
            )
            .into(),
            preview_color: "#00FF41".into(),
            css_variables: vec![
                ("foreground".into(), "#00FF41".into()),
                ("background".into(), "#000000".into()),
                ("card".into(), "#0A0A0A".into()),
                ("accent".into(), "#00FF41".into()),
                ("muted-foreground".into(), "#008F11".into()),
                ("border".into(), "#003B00".into()),
                ("destructive".into(), "#FF0040".into()),
                ("success".into(), "#00FF41".into()),
            ],
        },
    ]
}

#[component]
pub fn SkinThemesPanel() -> impl IntoView {
    let themes = available_themes();
    let active_theme_id = RwSignal::new("default".to_string());

    // Carregar tema salvo do localStorage ao montar
    Effect::new(move |_| {
        if let Some(salvo) = armazenamento().and_then(|a| a.get_item(TEMA_SALVO).ok().flatten()) {
            active_theme_id.set(salvo);
        }
    });

    let apply_theme = move |theme: &SkinTheme| {
        theme.apply();
        active_theme_id.set(theme.id.clone());
    };

    view! {
    <div class="skin-themes-panel">
    <div class="skin-themes-header">
    <h3 class="skin-themes-title"><i class="ph ph-palette" aria-hidden="true"></i>{crate::t!(" Temas Visuais", " Visual themes")}</h3>
    <span class="skin-themes-subtitle">{crate::t!("Escolha um tema para personalizar o cockpit", "Choose a theme to customize the cockpit")}</span>
    </div>

    <div class="skin-themes-grid">
    <For
    each=move || themes.clone()
    key=|t| t.id.clone()
    children=move |theme| {
    let tid = theme.id.clone();
    let tname = theme.name.clone();
    let tdesc = theme.description.clone();
    let tcolor = theme.preview_color.clone();
    let active_id = active_theme_id;
    let is_active = move || active_id.get() == tid;

    let card_css = if is_active() {
    "skin-card skin-card-active".to_string()
    } else {
    "skin-card".to_string()
    };

    let theme_clone = theme.clone();

    view! {
    <div
    class=card_css
    on:click=move |_| apply_theme(&theme_clone)
    >
    <div class="skin-preview" style=format!("background-color: {}", tcolor)></div>
    <div class="skin-info">
    <span class="skin-name">{tname.clone()}</span>
    <span class="skin-desc">{tdesc.clone()}</span>
    </div>
    {move || {
    if is_active() {
    view! { <span class="skin-active-badge"><i class="ph ph-check" aria-hidden="true"></i>{crate::t!(" Ativo", " Active")}</span> }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }
    }}
    </div>
    }
    }
    />
    </div>
    </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_available_themes_count() {
        let themes = available_themes();
        assert!(themes.len() >= 5, "Must have at least 5 themes");
        assert_eq!(themes.len(), 7, "Currently 7 themes defined");
    }

    #[test]
    fn test_all_themes_have_unique_ids() {
        let themes = available_themes();
        let ids: Vec<&str> = themes.iter().map(|t| t.id.as_str()).collect();
        let unique: std::collections::HashSet<&str> = ids.iter().copied().collect();
        assert_eq!(ids.len(), unique.len(), "All theme IDs must be unique");
    }

    #[test]
    fn test_all_themes_have_required_variables() {
        let required_vars = [
            "foreground",
            "background",
            "card",
            "accent",
            "muted-foreground",
            "border",
        ];
        // O "default" não traz cores: ele volta às do cockpit.
        for theme in available_themes().iter().filter(|t| t.id != "default") {
            for var in &required_vars {
                assert!(
                    theme.css_variables.iter().any(|(k, _)| k == *var),
                    "Theme '{}' missing required CSS variable '{}'",
                    theme.id,
                    var
                );
            }
        }
    }

    #[test]
    fn test_all_themes_have_preview_color() {
        for theme in available_themes() {
            assert!(
                theme.preview_color.starts_with('#'),
                "Theme '{}' preview_color must be hex",
                theme.id
            );
            assert!(
                theme.preview_color.len() == 7 || theme.preview_color.len() == 4,
                "Theme '{}' preview_color must be valid hex (#RGB or #RRGGBB)",
                theme.id
            );
        }
    }

    #[test]
    fn test_theme_serialization() {
        let theme = available_themes()[1].clone();
        let json = serde_json::to_string(&theme).unwrap();
        assert!(json.contains("ocean"));
        assert!(json.contains("foreground"));
    }

    #[test]
    fn fundo_do_tema_diz_se_a_pagina_e_clara_ou_escura() {
        for (cor, esquema) in [
            ("#0c1929", "dark"),
            ("#000", "dark"),
            ("#ffffff", "light"),
            ("#eee", "light"),
        ] {
            let cores = pares(&[("--paper", cor)]);
            let aplicado = com_derivados(&cores);
            assert!(
                aplicado.contains(&(ESQUEMA, esquema)),
                "{cor}: {aplicado:?}"
            );
        }
        let sem_fundo = pares(&[("--ink", "#fff")]);
        assert!(com_derivados(&sem_fundo).iter().all(|(n, _)| *n != ESQUEMA));
    }

    fn pares(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    /// Aceite de 23/12 (41.12): "Tema aplicado." sem nenhuma cor mudar. Todo token pintado tem
    /// de existir no design-tokens.css.
    #[test]
    fn tema_pinta_tokens_que_o_cockpit_usa() {
        let css = include_str!("../../styles/design-tokens.css");
        for tema in available_themes().iter().filter(|t| t.id != "default") {
            let cores = nos_tokens(&tema.css_variables);
            assert_eq!(cores.len(), 9, "{}", tema.id);
            for (token, _) in com_derivados(&cores) {
                assert!(css.contains(&format!("{token}:")), "{token}");
            }
        }
        assert_eq!(
            nos_tokens(&pares(&[
                ("card", "#111"),
                ("card", "url(x)"),
                ("fonte", "#222")
            ])),
            pares(&[("--surface", "#111")])
        );
    }

    #[test]
    fn so_cor_de_token_conhecido_volta_do_armazenamento() {
        let json = r##"[["--paper","#000"],["--ink","red"],["--font","#fff"]]"##;
        assert_eq!(ler_salvas(json), pares(&[("--paper", "#000")]));
        assert!(ler_salvas("quebrado").is_empty());
    }
}
