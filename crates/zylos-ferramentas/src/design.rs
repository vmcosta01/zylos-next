//! `design.conferir` (F25.1n): os sinais de "página feita por IA" e as falhas de
//! acessibilidade que o Hallmark (nutlope/hallmark, MIT) chama de piso, conferidos em Rust no
//! HTML e no CSS do espaço de trabalho, sem navegador.
//!
//! As regras vêm em três níveis, como no Hallmark:
//!
//! - **piso**: nunca vai para o ar (contraste, foco invisível, movimento sem
//!   `prefers-reduced-motion`, página sem `viewport`, imagem sem `alt`, campo sem rótulo).
//! - **reflexo**: o padrão em que o modelo cai (gradiente roxo-azul, rótulo em caixa alta
//!   espaçada, `transition: all`, formulário que não envia, largura `100vw`). Pode ser liberado
//!   com motivo, em `ignorar`.
//! - **acabamento**: detalhe de capricho; só avisa.
//!
//! O resultado traz `passou` (nenhum piso e nenhum reflexo sem motivo), então serve de gancho
//! `ao_concluir` com `bloquear` (F25.1h): o agente só termina a página quando ela passa.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

use crate::arquivos::{raiz, resolver};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Arquivos maiores que isto ficam de fora.
const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;
/// Arquivos por conferência.
const MAX_ARQUIVOS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Piso,
    Reflexo,
    Acabamento,
}

/// Um achado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achado {
    pub regra: &'static str,
    pub nivel: Nivel,
    pub arquivo: String,
    pub linha: usize,
    pub mensagem: String,
    /// Motivo dado para liberar (só reflexo e acabamento).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liberado: Option<String>,
}

/// As regras, com nível e o que fazer.
pub const REGRAS: &[(&str, Nivel, &str)] = &[
    (
        "contraste",
        Nivel::Piso,
        "texto com contraste menor que 4,5:1 contra o fundo da mesma regra",
    ),
    (
        "foco-invisivel",
        Nivel::Piso,
        "`outline: none` sem nenhuma regra `:focus-visible`",
    ),
    (
        "movimento-sem-reducao",
        Nivel::Piso,
        "animação ou transição sem `@media (prefers-reduced-motion)`",
    ),
    (
        "sem-viewport",
        Nivel::Piso,
        "página sem `<meta name=\"viewport\">` (quebra no celular)",
    ),
    ("imagem-sem-alt", Nivel::Piso, "`<img>` sem `alt`"),
    (
        "campo-sem-rotulo",
        Nivel::Piso,
        "campo sem `<label for>`, `aria-label` ou `aria-labelledby`",
    ),
    ("sem-idioma", Nivel::Piso, "`<html>` sem `lang`"),
    (
        "gradiente-roxo-azul",
        Nivel::Reflexo,
        "gradiente do roxo ao azul, a marca das páginas geradas",
    ),
    (
        "caixa-alta-espacada",
        Nivel::Reflexo,
        "rótulo em caixa alta com letras espaçadas (o \"eyebrow\")",
    ),
    ("transicao-em-tudo", Nivel::Reflexo, "`transition: all`"),
    (
        "formulario-sem-envio",
        Nivel::Reflexo,
        "`<form>` sem `action` (agradece sem enviar nada)",
    ),
    (
        "largura-100vw",
        Nivel::Reflexo,
        "`width: 100vw` (cria rolagem lateral com a barra de rolagem)",
    ),
    (
        "sem-tokens",
        Nivel::Acabamento,
        "cores soltas sem nenhuma variável CSS (`--cor`)",
    ),
];

fn nivel_de(regra: &str) -> Nivel {
    REGRAS
        .iter()
        .find(|(r, _, _)| *r == regra)
        .map(|(_, n, _)| *n)
        .unwrap_or(Nivel::Acabamento)
}

fn re(s: &'static OnceLock<Regex>, p: &str) -> &'static Regex {
    s.get_or_init(|| Regex::new(p).expect("regex válida"))
}

pub(crate) fn linha_de(texto: &str, pos: usize) -> usize {
    texto[..pos.min(texto.len())].matches('\n').count() + 1
}

/// Cor hex (#rgb ou #rrggbb) em RGB.
fn hex(c: &str) -> Option<(f64, f64, f64)> {
    let h = c.trim().trim_start_matches('#');
    let (r, g, b) = match h.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1].repeat(2), 16).ok();
            (d(0)?, d(1)?, d(2)?)
        }
        6 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
            (d(0)?, d(2)?, d(4)?)
        }
        _ => return None,
    };
    Some((f64::from(r), f64::from(g), f64::from(b)))
}

fn luminancia((r, g, b): (f64, f64, f64)) -> f64 {
    let c = |v: f64| {
        let v = v / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
}

/// Contraste WCAG entre duas cores.
pub fn contraste(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    let (la, lb) = (luminancia(a), luminancia(b));
    let (claro, escuro) = if la > lb { (la, lb) } else { (lb, la) };
    (claro + 0.05) / (escuro + 0.05)
}

/// Contraste entre duas cores em hex; `None` se alguma não for `#rgb` nem `#rrggbb`.
pub fn contraste_hex(a: &str, b: &str) -> Option<f64> {
    Some(contraste(hex(a)?, hex(b)?))
}

/// Matiz (0..360) de uma cor, para achar roxo e azul.
fn matiz((r, g, b): (f64, f64, f64)) -> Option<f64> {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d < 30.0 {
        return None; // cinza
    }
    let h = if mx == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    Some(if h < 0.0 { h + 360.0 } else { h })
}

fn roxo_ou_azul(cor: &str) -> Option<&'static str> {
    let c = cor.trim().to_lowercase();
    for (nome, tipo) in [
        ("purple", "roxo"),
        ("violet", "roxo"),
        ("indigo", "azul"),
        ("blue", "azul"),
        ("fuchsia", "roxo"),
    ] {
        if c.starts_with(nome) {
            return Some(tipo);
        }
    }
    let h = matiz(hex(&c)?)?;
    if (255.0..=320.0).contains(&h) {
        Some("roxo")
    } else if (200.0..255.0).contains(&h) {
        Some("azul")
    } else {
        None
    }
}

/// Os blocos `seletor { corpo }` do CSS (sem aninhamento além de um `@media`).
fn regras_css(css: &str) -> Vec<(usize, String, String)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(&R, r"([^{}]+)\{([^{}]*)\}");
    r.captures_iter(css)
        .map(|c| {
            let m = c.get(1).expect("tem");
            let recuo = m.as_str().len() - m.as_str().trim_start().len();
            (m.start() + recuo, c[1].trim().to_string(), c[2].to_string())
        })
        .collect()
}

fn propriedade<'a>(corpo: &'a str, nome: &str) -> Option<&'a str> {
    corpo.split(';').find_map(|d| {
        let (k, v) = d.split_once(':')?;
        (k.trim().eq_ignore_ascii_case(nome)).then(|| v.trim())
    })
}

/// O CSS de um HTML (os `<style>`) ou o próprio arquivo, com a posição de início.
pub(crate) fn css_de(arquivo: &str, texto: &str) -> Vec<(usize, String)> {
    if arquivo.ends_with(".css") {
        return vec![(0, texto.to_string())];
    }
    static S: OnceLock<Regex> = OnceLock::new();
    let s = re(&S, r"(?is)<style[^>]*>(.*?)</style>");
    s.captures_iter(texto)
        .map(|c| {
            let m = c.get(1).expect("tem");
            (m.start(), m.as_str().to_string())
        })
        .collect()
}

fn atributo(tag: &str, nome: &str) -> Option<String> {
    let p = format!(r#"(?i)\b{nome}\s*=\s*("([^"]*)"|'([^']*)'|([^\s>]+))"#);
    let r = Regex::new(&p).ok()?;
    let c = r.captures(tag)?;
    Some(
        c.get(2)
            .or(c.get(3))
            .or(c.get(4))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default(),
    )
}

/// Confere um arquivo. `todo_css` = o CSS de todos os arquivos (uma regra `:focus-visible` ou
/// `prefers-reduced-motion` em outro arquivo vale).
pub fn conferir_arquivo(arquivo: &str, texto: &str, todo_css: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    let mut achar = |regra: &'static str, pos: usize, mensagem: String| {
        v.push(Achado {
            regra,
            nivel: nivel_de(regra),
            arquivo: arquivo.to_string(),
            linha: linha_de(texto, pos),
            mensagem,
            liberado: None,
        });
    };
    let baixo = todo_css.to_lowercase();
    let tem_foco_visivel = baixo.contains(":focus-visible");
    let tem_reducao = baixo.contains("prefers-reduced-motion");
    let mut viu_var = false;
    let mut viu_cor_solta = None;
    for (base, css) in css_de(arquivo, texto) {
        for (pos, seletor, corpo) in regras_css(&css) {
            let at = base + pos;
            let corpo_b = corpo.to_lowercase();
            if corpo_b.contains("var(--") || seletor.contains(":root") && corpo_b.contains("--") {
                viu_var = true;
            }
            if let Some(t) = propriedade(&corpo_b, "transition") {
                if t.split(',').any(|p| p.trim().starts_with("all")) {
                    achar(
                        "transicao-em-tudo",
                        at,
                        format!("`{seletor}` usa `transition: {t}`; liste as propriedades"),
                    );
                }
            }
            if let Some(o) = propriedade(&corpo_b, "outline") {
                if (o == "none" || o == "0") && !tem_foco_visivel {
                    achar("foco-invisivel", at, format!("`{seletor}` tira o contorno e nenhuma regra `:focus-visible` põe outro"));
                }
            }
            let anima = propriedade(&corpo_b, "animation").is_some_and(|a| a != "none")
                || propriedade(&corpo_b, "transition").is_some_and(|a| a != "none");
            if anima && !tem_reducao {
                achar(
                    "movimento-sem-reducao",
                    at,
                    format!("`{seletor}` anima e não há `@media (prefers-reduced-motion: reduce)`"),
                );
            }
            if propriedade(&corpo_b, "text-transform") == Some("uppercase") {
                if let Some(ls) = propriedade(&corpo_b, "letter-spacing") {
                    let em = ls
                        .trim_end_matches("em")
                        .trim_end_matches("rem")
                        .parse::<f64>()
                        .unwrap_or(0.0);
                    let px = ls
                        .strip_suffix("px")
                        .and_then(|x| x.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    if em >= 0.08 || px >= 1.5 {
                        achar(
                            "caixa-alta-espacada",
                            at,
                            format!("`{seletor}`: caixa alta com `letter-spacing: {ls}`"),
                        );
                    }
                }
            }
            if propriedade(&corpo_b, "width").is_some_and(|w| w.starts_with("100vw")) {
                achar(
                    "largura-100vw",
                    at,
                    format!("`{seletor}` tem `width: 100vw`; use 100%"),
                );
            }
            for prop in ["background", "background-image"] {
                if let Some(bg) = propriedade(&corpo_b, prop) {
                    if bg.contains("gradient(") {
                        static C: OnceLock<Regex> = OnceLock::new();
                        let c = re(
                            &C,
                            r"#[0-9a-f]{3,6}\b|\b(?:purple|violet|indigo|blue|fuchsia)\w*",
                        );
                        let tipos: Vec<&str> = c
                            .find_iter(bg)
                            .filter_map(|m| roxo_ou_azul(m.as_str()))
                            .collect();
                        if tipos.contains(&"roxo") && tipos.contains(&"azul") {
                            achar(
                                "gradiente-roxo-azul",
                                at,
                                format!("`{seletor}`: gradiente do roxo ao azul"),
                            );
                        }
                    }
                }
            }
            let cor = propriedade(&corpo_b, "color").and_then(hex);
            let fundo = propriedade(&corpo_b, "background-color")
                .or_else(|| propriedade(&corpo_b, "background").filter(|b| b.starts_with('#')))
                .and_then(hex);
            if propriedade(&corpo_b, "color").is_some_and(|c| c.starts_with('#'))
                && !corpo_b.contains("var(")
            {
                viu_cor_solta.get_or_insert(at);
            }
            if let (Some(c), Some(f)) = (cor, fundo) {
                let k = contraste(c, f);
                if k < 4.5 {
                    achar(
                        "contraste",
                        at,
                        format!("`{seletor}`: contraste {k:.2}:1 (mínimo 4,5:1)"),
                    );
                }
            }
        }
    }
    if let Some(at) = viu_cor_solta.filter(|_| !viu_var) {
        achar(
            "sem-tokens",
            at,
            "cores escritas direto, sem variáveis CSS para o tema".into(),
        );
    }
    if arquivo.ends_with(".html") || arquivo.ends_with(".htm") {
        let baixo = texto.to_lowercase();
        if baixo.contains("<html") {
            static H: OnceLock<Regex> = OnceLock::new();
            if let Some(m) = re(&H, r"(?i)<html\b[^>]*>").find(texto) {
                if atributo(m.as_str(), "lang")
                    .filter(|l| !l.trim().is_empty())
                    .is_none()
                {
                    achar("sem-idioma", m.start(), "`<html>` sem `lang`".into());
                }
            }
            if !baixo.contains("name=\"viewport\"")
                && !baixo.contains("name='viewport'")
                && !baixo.contains("name=viewport")
            {
                achar("sem-viewport", 0, "falta `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">`".into());
            }
        }
        static I: OnceLock<Regex> = OnceLock::new();
        for m in re(&I, r"(?i)<img\b[^>]*>").find_iter(texto) {
            if atributo(m.as_str(), "alt").is_none() {
                achar(
                    "imagem-sem-alt",
                    m.start(),
                    format!(
                        "`{}` sem `alt` (use `alt=\"\"` se for enfeite)",
                        m.as_str().chars().take(60).collect::<String>()
                    ),
                );
            }
        }
        static L: OnceLock<Regex> = OnceLock::new();
        let rotulados: Vec<String> = re(&L, r#"(?i)<label\b[^>]*\bfor\s*=\s*["']?([^"'\s>]+)"#)
            .captures_iter(texto)
            .map(|c| c[1].to_string())
            .collect();
        static C: OnceLock<Regex> = OnceLock::new();
        for m in re(&C, r"(?i)<(input|select|textarea)\b[^>]*>").find_iter(texto) {
            let tag = m.as_str();
            let tipo = atributo(tag, "type").unwrap_or_default().to_lowercase();
            if matches!(
                tipo.as_str(),
                "hidden" | "submit" | "button" | "reset" | "image"
            ) {
                continue;
            }
            let id = atributo(tag, "id");
            let ok = atributo(tag, "aria-label").is_some_and(|a| !a.trim().is_empty())
                || atributo(tag, "aria-labelledby").is_some()
                || id.as_ref().is_some_and(|i| rotulados.contains(i))
                || dentro_de_label(texto, m.start());
            if !ok {
                achar(
                    "campo-sem-rotulo",
                    m.start(),
                    format!("`{}` sem rótulo", tag.chars().take(60).collect::<String>()),
                );
            }
        }
        static F: OnceLock<Regex> = OnceLock::new();
        for m in re(&F, r"(?i)<form\b[^>]*>").find_iter(texto) {
            let tag = m.as_str();
            if atributo(tag, "action")
                .filter(|a| !a.trim().is_empty() && a.trim() != "#")
                .is_none()
                && atributo(tag, "onsubmit").is_none()
                && atributo(tag, "hx-post").is_none()
            {
                achar(
                    "formulario-sem-envio",
                    m.start(),
                    "`<form>` sem `action`: o envio não vai a lugar nenhum".into(),
                );
            }
        }
    }
    v
}

/// O campo está dentro de um `<label>` aberto (sem `</label>` entre os dois).
fn dentro_de_label(texto: &str, pos: usize) -> bool {
    let antes = texto[..pos].to_lowercase();
    match (antes.rfind("<label"), antes.rfind("</label")) {
        (Some(a), Some(f)) => a > f,
        (Some(_), None) => true,
        _ => false,
    }
}

/// Resultado de uma conferência.
#[derive(Debug, Clone, Serialize)]
pub struct Resultado {
    pub passou: bool,
    pub arquivos: usize,
    pub achados: Vec<Achado>,
}

impl Resultado {
    pub fn texto(&self) -> String {
        let contar = |n: Nivel| {
            self.achados
                .iter()
                .filter(|a| a.nivel == n && a.liberado.is_none())
                .count()
        };
        let mut s = format!(
            "{} · {} arquivo(s) · piso {}, reflexo {}, acabamento {}\n",
            if self.passou { "PASSOU" } else { "FALHOU" },
            self.arquivos,
            contar(Nivel::Piso),
            contar(Nivel::Reflexo),
            contar(Nivel::Acabamento)
        );
        for a in &self.achados {
            let n = match a.nivel {
                Nivel::Piso => "piso",
                Nivel::Reflexo => "reflexo",
                Nivel::Acabamento => "acabamento",
            };
            s.push_str(&format!(
                "- [{n}] {}:{} {}: {}{}\n",
                a.arquivo,
                a.linha,
                a.regra,
                a.mensagem,
                a.liberado
                    .as_ref()
                    .map(|m| format!(" (liberado: {m})"))
                    .unwrap_or_default()
            ));
        }
        s
    }
}

/// Confere vários arquivos `(nome, texto)`. `ignorar` = regra → motivo; piso não se libera.
pub fn conferir(arquivos: &[(String, String)], ignorar: &[(String, String)]) -> Resultado {
    let todo_css: String = arquivos
        .iter()
        .flat_map(|(n, t)| css_de(n, t).into_iter().map(|(_, c)| c))
        .collect::<Vec<_>>()
        .join("\n");
    let mut achados: Vec<Achado> = arquivos
        .iter()
        .flat_map(|(n, t)| conferir_arquivo(n, t, &todo_css))
        .collect();
    for a in &mut achados {
        if a.nivel == Nivel::Piso {
            continue;
        }
        if let Some((_, m)) = ignorar.iter().find(|(r, _)| r == a.regra) {
            a.liberado = Some(m.clone());
        }
    }
    let passou = !achados
        .iter()
        .any(|a| a.liberado.is_none() && a.nivel != Nivel::Acabamento);
    Resultado {
        passou,
        arquivos: arquivos.len(),
        achados,
    }
}

fn coletar(p: &Path, base: &Path, out: &mut Vec<(String, String)>) {
    if out.len() >= MAX_ARQUIVOS {
        return;
    }
    if p.is_dir() {
        let mut filhos: Vec<PathBuf> = std::fs::read_dir(p)
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        filhos.sort();
        for f in filhos {
            let nome = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if nome.starts_with('.') || matches!(nome, "node_modules" | "target" | "dist" | "build")
            {
                continue;
            }
            coletar(&f, base, out);
        }
        return;
    }
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
    if !matches!(ext, "html" | "htm" | "css") {
        return;
    }
    if p.metadata().map(|m| m.len() > MAX_ARQUIVO).unwrap_or(true) {
        return;
    }
    if let Ok(t) = std::fs::read_to_string(p) {
        let rel = p
            .strip_prefix(base)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/");
        out.push((rel, t));
    }
}

struct Conferir {
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Conferir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let r = raiz(ctx)?;
        let caminho = a["caminho"].as_str().unwrap_or(".");
        let alvo = resolver(&r, caminho)?;
        if !alvo.exists() {
            return Err(ErroFerramenta::falhou(format!("{caminho} não existe")));
        }
        let ignorar: Vec<(String, String)> = a["ignorar"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                let regra = i["regra"].as_str()?.to_string();
                let motivo = i["motivo"].as_str()?.trim().to_string();
                (!motivo.is_empty()).then_some((regra, motivo))
            })
            .collect();
        let mut arquivos = Vec::new();
        coletar(&alvo, &r, &mut arquivos);
        if arquivos.is_empty() {
            return Err(ErroFerramenta::falhou(format!(
                "nenhum .html ou .css em {caminho}"
            )));
        }
        let res = conferir(&arquivos, &ignorar);
        Ok(Saida::texto(res.texto()).com_dados(json!(res)))
    }
}

/// `design.conferir`.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    let regras: Vec<&str> = REGRAS.iter().map(|(r, _, _)| *r).collect();
    vec![Arc::new(Conferir {
        perfil: Perfil::novo(
            "design.conferir",
            "Confere páginas HTML/CSS do espaço contra o piso de design e acessibilidade (contraste, foco, movimento, viewport, alt, rótulos) e os vícios de página gerada por IA (gradiente roxo-azul, caixa alta espaçada, transition: all, formulário que não envia). Devolve `passou` e os achados com arquivo e linha.",
            json!({"type": "object", "properties": {
                "caminho": {"type": "string", "maxLength": 500, "description": "arquivo ou pasta (padrão: o espaço todo)"},
                "ignorar": {"type": "array", "maxItems": 20, "items": {"type": "object", "properties": {
                    "regra": {"type": "string", "enum": regras},
                    "motivo": {"type": "string", "minLength": 3, "maxLength": 300}
                }, "required": ["regra", "motivo"], "additionalProperties": false},
                "description": "libera regras de reflexo ou acabamento com motivo; piso não se libera"}
            }, "additionalProperties": false}),
            Efeito::Leitura,
        ),
    })]
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUIM: &str = r#"<!doctype html><html><head><style>
.hero { background: linear-gradient(135deg, #7c3aed, #3b82f6); color: #ffffff; }
.eyebrow { text-transform: uppercase; letter-spacing: 0.2em; color: #999; background-color: #aaa; }
a, button { transition: all .3s; outline: none; }
.full { width: 100vw; }
</style></head><body>
<img src="x.png">
<form><input type="email" placeholder="E-mail"><button>Assinar</button></form>
</body></html>"#;

    const BOM: &str = r#"<!doctype html><html lang="pt-BR"><head>
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root { --texto: #1d1d1f; --fundo: #fafaf7; }
body { color: var(--texto); background: var(--fundo); }
.cta { color: #ffffff; background-color: #0b5d3b; transition: background-color .2s; }
.cta:focus-visible { outline: 2px solid #0b5d3b; outline-offset: 2px; }
@media (prefers-reduced-motion: reduce) { .cta { transition: none; } }
</style></head><body>
<img src="foto.jpg" alt="A estufa ao amanhecer">
<form action="/assinar" method="post"><label for="email">E-mail</label><input id="email" type="email">
<label>Nome <input name="nome"></label><input type="hidden" name="t" value="1"><button>Assinar</button></form>
</body></html>"#;

    fn regras(r: &Resultado) -> Vec<&'static str> {
        let mut v: Vec<&str> = r.achados.iter().map(|a| a.regra).collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn pagina_cheia_de_vicios_falha_em_cada_regra() {
        let r = conferir(&[("index.html".into(), RUIM.into())], &[]);
        assert!(!r.passou);
        assert_eq!(
            regras(&r),
            vec![
                "caixa-alta-espacada",
                "campo-sem-rotulo",
                "contraste",
                "foco-invisivel",
                "formulario-sem-envio",
                "gradiente-roxo-azul",
                "imagem-sem-alt",
                "largura-100vw",
                "movimento-sem-reducao",
                "sem-idioma",
                "sem-tokens",
                "sem-viewport",
                "transicao-em-tudo",
            ],
            "{}",
            r.texto()
        );
        let g = r
            .achados
            .iter()
            .find(|a| a.regra == "gradiente-roxo-azul")
            .unwrap();
        assert_eq!((g.linha, g.nivel), (2, Nivel::Reflexo));
        let c = r.achados.iter().find(|a| a.regra == "contraste").unwrap();
        assert!(c.mensagem.contains(".eyebrow"), "{}", c.mensagem);
    }

    #[test]
    fn pagina_cuidada_passa_e_reflexo_se_libera_com_motivo() {
        let r = conferir(&[("index.html".into(), BOM.into())], &[]);
        assert!(r.passou, "{}", r.texto());
        assert!(r.achados.is_empty(), "{}", r.texto());
        // Só o gradiente e o 100vw sobram depois de corrigir o piso; com motivo, passa.
        let quase = RUIM.replace("<html>", "<html lang=\"pt\">").replace(
            "<head>",
            "<head><meta name=\"viewport\" content=\"width=device-width\">",
        );
        let corrigida = quase
            .replace("color: #999; background-color: #aaa;", "")
            .replace("text-transform: uppercase; letter-spacing: 0.2em;", "")
            .replace("transition: all .3s; outline: none;", "")
            .replace("<img src=\"x.png\">", "<img src=\"x.png\" alt=\"\">")
            .replace("<form>", "<form action=\"/a\">")
            .replace(
                "<input type=\"email\"",
                "<input aria-label=\"E-mail\" type=\"email\"",
            );
        let r = conferir(&[("p.html".into(), corrigida.clone())], &[]);
        assert!(!r.passou);
        assert_eq!(
            regras(&r),
            vec!["gradiente-roxo-azul", "largura-100vw", "sem-tokens"],
            "{}",
            r.texto()
        );
        let ign = vec![
            (
                "gradiente-roxo-azul".to_string(),
                "é a cor da marca do cliente".to_string(),
            ),
            (
                "largura-100vw".to_string(),
                "faixa de ponta a ponta, sem barra".to_string(),
            ),
            ("contraste".to_string(), "piso não se libera".to_string()),
        ];
        let r = conferir(&[("p.html".into(), corrigida)], &ign);
        assert!(r.passou, "{}", r.texto());
        // Piso não se libera.
        let r = conferir(&[("index.html".into(), RUIM.into())], &ign);
        assert!(r
            .achados
            .iter()
            .any(|a| a.regra == "contraste" && a.liberado.is_none()));
    }

    #[test]
    fn foco_e_reducao_em_outro_arquivo_valem() {
        let css = ".b { transition: color .2s; outline: none; }".to_string();
        let r = conferir(&[("a.css".into(), css.clone())], &[]);
        assert_eq!(regras(&r), vec!["foco-invisivel", "movimento-sem-reducao"]);
        let outro = ".b:focus-visible { outline: 2px solid; } @media (prefers-reduced-motion: reduce) { .b { transition: none; } }".to_string();
        let r = conferir(&[("a.css".into(), css), ("b.css".into(), outro)], &[]);
        assert!(r.passou, "{}", r.texto());
    }

    #[test]
    fn contraste_wcag() {
        let k = contraste((0.0, 0.0, 0.0), (255.0, 255.0, 255.0));
        assert!((k - 21.0).abs() < 1e-9);
        assert!((contraste(hex("#777").unwrap(), hex("#fff").unwrap()) - 4.48).abs() < 0.01);
        assert_eq!(roxo_ou_azul("#7c3aed"), Some("roxo"));
        assert_eq!(roxo_ou_azul("#3b82f6"), Some("azul"));
        assert_eq!(roxo_ou_azul("#0b5d3b"), None);
        assert_eq!(roxo_ou_azul("#888"), None);
    }
}
