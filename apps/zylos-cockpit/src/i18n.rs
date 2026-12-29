//! Zylos Cockpit — i18n (pt-BR / en-US)
//!
//! Lazy-loaded translation bundles per DESIGN_SYSTEM.md and Master Plan Task 6.2.1.
//!
//! F23.8: dois jeitos de traduzir.
//! - Chaves (`t("health.status")`) para alguns textos fixos, com os dois pacotes abaixo (os
//!   nomes das abas ficam em `tabs::INFO`); o teste
//!   `chaves_do_codigo_existem_nos_dois` falha se o código usa uma chave sem tradução.
//! - Texto da tela com as duas línguas lado a lado: `t!("Salvar", "Save")` e
//!   `tf!("{n} casos", "{n} cases")` (o `format!` de cada língua). Esquecer o inglês não
//!   compila, e o teste `textos_da_tela_passam_pela_traducao` falha se um texto de `view!`
//!   ficar sem `t!`.
//!
//! O idioma fica no `localStorage` ([`CHAVE_IDIOMA`]); trocar recarrega a página, e os dois
//! módulos wasm (principal e `extras`) leem o mesmo valor ao abrir.

use leptos::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "todas as variantes de idioma fazem parte do contrato de tradução"
)]
pub enum Locale {
    PtBr,
    EnUs,
}

impl Locale {
    #[allow(
        dead_code,
        reason = "código do idioma para Accept-Language e testes, sem chamador hoje"
    )]
    pub fn code(&self) -> &'static str {
        match self {
            Locale::PtBr => "pt-BR",
            Locale::EnUs => "en-US",
        }
    }
}

/// Onde o idioma escolhido fica guardado (`pt-BR` ou `en-US`).
pub const CHAVE_IDIOMA: &str = "zylos-idioma";

thread_local! {
    static INGLES: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

impl Locale {
    pub fn de_codigo(c: &str) -> Self {
        if c.starts_with("en") {
            Locale::EnUs
        } else {
            Locale::PtBr
        }
    }

    /// O idioma guardado no navegador (pt-BR se não houver).
    pub fn salvo() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let guardado = web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .and_then(|s| s.get_item(CHAVE_IDIOMA).ok().flatten());
            if let Some(c) = guardado {
                return Locale::de_codigo(&c);
            }
        }
        Locale::PtBr
    }
}

/// Se a tela está em inglês (lido uma vez do navegador).
pub fn ingles() -> bool {
    INGLES.with(|c| match c.get() {
        Some(v) => v,
        None => {
            let v = Locale::salvo() == Locale::EnUs;
            c.set(Some(v));
            v
        }
    })
}

/// Fixa o idioma deste processo (testes e a troca antes do recarregamento).
pub fn definir_ingles(v: bool) {
    INGLES.with(|c| c.set(Some(v)));
}

/// Guarda o idioma e recarrega a página para todos os textos virem na língua nova.
pub fn trocar_idioma(locale: Locale) {
    definir_ingles(locale == Locale::EnUs);
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        if let Some(s) = w.local_storage().ok().flatten() {
            let _ = s.set_item(CHAVE_IDIOMA, locale.code());
        }
        let _ = w.location().reload();
    }
}

/// Texto da tela nas duas línguas: `t!("Salvar", "Save")`.
#[macro_export]
macro_rules! t {
    ($pt:literal, $en:literal) => {
        if $crate::i18n::ingles() {
            $en
        } else {
            $pt
        }
    };
}

/// `format!` nas duas línguas: `tf!("{n} casos", "{n} cases")`, com os mesmos argumentos.
#[macro_export]
macro_rules! tf {
    ($pt:literal, $en:literal $($resto:tt)*) => {
        if $crate::i18n::ingles() {
            format!($en $($resto)*)
        } else {
            format!($pt $($resto)*)
        }
    };
}

/// Translation key → localized string map
type Bundle = HashMap<&'static str, &'static str>;

fn pt_br_bundle() -> Bundle {
    let mut m = HashMap::new();
    m.insert("app.title", "Zylos Cockpit");
    m.insert("area.conversar", "Conversar");
    m.insert("area.agentes", "Agentes");
    m.insert("area.trabalho", "Trabalho");
    m.insert("area.conhecimento", "Conhecimento");
    m.insert("area.qualidade", "Qualidade");
    m.insert("area.governanca", "Governança");
    m.insert("area.sistema", "Sistema");
    m.insert("nav.modo_avancado", "Modo avançado");
    m.insert("health.status", "Status");
    m.insert("health.streams", "Streams Ativos");
    m.insert("health.version", "Versão");
    m.insert("error.connection", "Conexão perdida");
    m.insert("error.retry", "Tentar novamente");
    m.insert("empty.agents", "Nenhum agente configurado");
    m.insert("empty.cta", "Criar Primeiro Agente");
    m.insert("theme.dark", "Escuro");
    m.insert("theme.light", "Claro");
    m.insert("agent.status.idle", "Ocioso");
    m.insert("agent.status.running", "Executando");
    m.insert("agent.status.blocked", "Bloqueado");
    m
}

fn en_us_bundle() -> Bundle {
    let mut m = HashMap::new();
    m.insert("app.title", "Zylos Cockpit");
    m.insert("area.conversar", "Talk");
    m.insert("area.agentes", "Agents");
    m.insert("area.trabalho", "Work");
    m.insert("area.conhecimento", "Knowledge");
    m.insert("area.qualidade", "Quality");
    m.insert("area.governanca", "Governance");
    m.insert("area.sistema", "System");
    m.insert("nav.modo_avancado", "Advanced mode");
    m.insert("health.status", "Status");
    m.insert("health.streams", "Active Streams");
    m.insert("health.version", "Version");
    m.insert("error.connection", "Connection lost");
    m.insert("error.retry", "Retry");
    m.insert("empty.agents", "No agents configured");
    m.insert("empty.cta", "Create First Agent");
    m.insert("theme.dark", "Dark");
    m.insert("theme.light", "Light");
    m.insert("agent.status.idle", "Idle");
    m.insert("agent.status.running", "Running");
    m.insert("agent.status.blocked", "Blocked");
    m
}

/// Global i18n context
#[derive(Clone, Copy)]
pub struct I18n {
    locale: RwSignal<Locale>,
}

impl I18n {
    pub fn new(locale: Locale) -> Self {
        Self {
            locale: RwSignal::new(locale),
        }
    }

    #[allow(
        dead_code,
        reason = "leitura do idioma usada pelos testes e pelo provedor"
    )]
    pub fn locale(&self) -> RwSignal<Locale> {
        self.locale
    }

    pub fn t(&self, key: &'static str) -> String {
        let locale = self.locale.get();
        let bundle = match locale {
            Locale::PtBr => pt_br_bundle(),
            Locale::EnUs => en_us_bundle(),
        };
        bundle.get(key).copied().unwrap_or(key).to_string()
    }

    /// Troca o idioma: guarda no navegador e recarrega a página.
    pub fn set_locale(&self, locale: Locale) {
        self.locale.set(locale);
        trocar_idioma(locale);
    }
}

/// Provide i18n context to component tree
pub fn provide_i18n(locale: Locale) -> I18n {
    let i18n = I18n::new(locale);
    provide_context(i18n);
    i18n
}

/// Access i18n from any component
pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pt_br_translations() {
        let bundle = pt_br_bundle();
        assert_eq!(bundle.get("error.retry"), Some(&"Tentar novamente"));
    }

    #[test]
    fn test_en_us_translations() {
        let bundle = en_us_bundle();
        assert_eq!(bundle.get("error.retry"), Some(&"Retry"));
    }

    #[test]
    fn test_locale_codes() {
        assert_eq!(Locale::PtBr.code(), "pt-BR");
        assert_eq!(Locale::EnUs.code(), "en-US");
    }

    #[test]
    fn test_all_keys_present_in_both_bundles() {
        let pt = pt_br_bundle();
        let en = en_us_bundle();
        for key in pt.keys() {
            assert!(en.contains_key(key), "Missing key {} in en-US bundle", key);
        }
        for key in en.keys() {
            assert!(pt.contains_key(key), "Missing key {} in pt-BR bundle", key);
        }
    }

    /// Extrai as chaves literais usadas em `.t("...")` num fonte.
    fn keys_in_source(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = src;
        while let Some(pos) = rest.find(".t(\"") {
            rest = &rest[pos + 4..];
            if let Some(end) = rest.find('"') {
                out.push(rest[..end].to_string());
                rest = &rest[end..];
            }
        }
        out
    }

    /// Todos os `.rs` do cockpit (menos este), lidos do disco.
    fn fontes() -> Vec<(String, String)> {
        fn andar(p: &std::path::Path, v: &mut Vec<(String, String)>) {
            for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
                let c = e.path();
                if c.is_dir() {
                    andar(&c, v);
                } else if c.extension().is_some_and(|x| x == "rs") && !c.ends_with("i18n.rs") {
                    if let Ok(t) = std::fs::read_to_string(&c) {
                        v.push((c.display().to_string(), t));
                    }
                }
            }
        }
        let mut v = Vec::new();
        andar(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut v,
        );
        assert!(v.len() > 50, "achei só {} arquivos", v.len());
        v
    }

    #[test]
    fn chaves_do_codigo_existem_nos_dois() {
        let pt = pt_br_bundle();
        let en = en_us_bundle();
        let mut n = 0;
        for (arquivo, src) in fontes() {
            for key in keys_in_source(&src) {
                n += 1;
                assert!(
                    pt.contains_key(key.as_str()),
                    "{arquivo}: pt-BR sem tradução para {key}"
                );
                assert!(
                    en.contains_key(key.as_str()),
                    "{arquivo}: en-US sem tradução para {key}"
                );
            }
        }
        assert!(n > 0, "nenhuma chave encontrada — o extrator quebrou?");
    }

    #[test]
    fn areas_existem_nos_dois() {
        let (pt, en) = (pt_br_bundle(), en_us_bundle());
        for area in crate::tabs::Area::ALL {
            let chave = area.i18n_key();
            assert!(pt.contains_key(chave), "pt-BR sem tradução para {chave}");
            assert!(en.contains_key(chave), "en-US sem tradução para {chave}");
        }
    }

    /// O teste de cima só enxerga chaves literais. Uma chave calculada que saísse do
    /// dicionário apareceria crua na tela (a barra lateral mostrou `tab.chat`), então só
    /// passa a das áreas, conferida em `areas_existem_nos_dois`.
    #[test]
    fn chave_calculada_so_a_das_areas() {
        let mut n = 0;
        for (arquivo, src) in fontes() {
            for (pos, inicio) in src.match_indices("i18n.t(") {
                let arg = src[pos + inicio.len()..].trim_start();
                if arg.starts_with('"') {
                    continue;
                }
                n += 1;
                assert!(
                    arg.starts_with("group.i18n_key())"),
                    "{arquivo}: chave calculada em i18n.t({}…: use t!(\"pt\", \"en\") ou Tab::nome()",
                    arg.chars().take(30).collect::<String>()
                );
            }
        }
        assert!(
            n > 0,
            "nenhuma chave calculada encontrada — o extrator quebrou?"
        );
    }

    /// Fim de um literal comum que começa em `b[i] == '"'`.
    fn fim_literal(b: &[u8], i: usize) -> usize {
        let mut j = i + 1;
        while j < b.len() {
            match b[j] {
                b'\\' => j += 2,
                b'"' => return j + 1,
                _ => j += 1,
            }
        }
        b.len()
    }

    /// Fim de um literal cru (`r"…"`, `r#"…"#`) que começa em `i`, se for um.
    fn fim_cru(b: &[u8], i: usize) -> Option<usize> {
        if b[i] != b'r' || (i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) {
            return None;
        }
        let mut j = i + 1;
        while j < b.len() && b[j] == b'#' {
            j += 1;
        }
        if j >= b.len() || b[j] != b'"' {
            return None;
        }
        let hashes = j - i - 1;
        let mut k = j + 1;
        while k < b.len() {
            if b[k] == b'"' && b[k + 1..].iter().take(hashes).all(|c| *c == b'#') {
                return Some(k + 1 + hashes);
            }
            k += 1;
        }
        Some(b.len())
    }

    /// Textos de `view!` que aparecem na tela sem passar por `t!`: nó de texto entre tags
    /// (`>"Salvar"<`) ou atributo lido por pessoas (`placeholder`, `title`, `aria-label`,
    /// `alt`) com literal.
    fn textos_soltos(src: &str) -> Vec<String> {
        let b = src.as_bytes();
        let mut achados = Vec::new();
        let mut i = 0;
        while let Some(p) = src[i..].find("view!") {
            let ini = i + p;
            let Some(abre) = src[ini..].find('{').map(|x| ini + x) else {
                break;
            };
            let mut nivel = 0i32;
            let mut j = abre;
            while j < b.len() {
                if let Some(k) = fim_cru(b, j) {
                    j = k;
                    continue;
                }
                match b[j] {
                    b'/' if b.get(j + 1) == Some(&b'/') => {
                        j = src[j..].find('\n').map_or(b.len(), |x| j + x);
                        continue;
                    }
                    b'\'' if b.get(j + 2) == Some(&b'\'') => {
                        j += 3;
                        continue;
                    }
                    b'{' => nivel += 1,
                    b'}' => {
                        nivel -= 1;
                        if nivel == 0 {
                            break;
                        }
                    }
                    b'"' => {
                        let e = fim_literal(b, j);
                        let lit = &src[j + 1..e - 1];
                        let antes = src[..j].trim_end();
                        let depois = src[e..].trim_start();
                        let atributo = ["placeholder=", "title=", "aria-label=", "alt=", "titulo="]
                            .iter()
                            .any(|a| antes.ends_with(a));
                        let no_de_texto = antes.ends_with('>') && depois.starts_with('<');
                        // `{caixa("Falhas", ..)}`: rótulo entregue a uma função da tela. Começo
                        // minúsculo é chave de dado (`{campo("itens")}`), não rótulo.
                        let rotulo = lit.starts_with(char::is_uppercase)
                            && antes.strip_suffix('(').is_some_and(|a| {
                                let nome =
                                    a.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');
                                nome.len() < a.len() && nome.ends_with('{')
                            });
                        // `\u{...}` (emoji escrito como escape) não conta como letra.
                        let sem_escape = lit
                            .split("\\u{")
                            .enumerate()
                            .map(|(i, p)| {
                                if i == 0 {
                                    p
                                } else {
                                    p.split_once('}').map_or("", |x| x.1)
                                }
                            })
                            .collect::<String>();
                        let letras = sem_escape.chars().filter(|c| c.is_alphabetic()).count();
                        if (atributo || no_de_texto || rotulo) && letras >= 2 && !lit.contains('\n')
                        {
                            achados.push(lit.to_string());
                        }
                        j = e;
                        continue;
                    }
                    _ => {}
                }
                j += 1;
            }
            i = j.max(ini + 5);
        }
        achados
    }

    /// Iguais nas duas línguas: nomes próprios, siglas, exemplos e nomes de variáveis.
    const IGUAIS: &[&str] = &[
        "exemplo.com.br",
        "Zylos",
        "com.exemplo.app",
        "https://exemplo.com/openapi.json",
        "X-API-Key",
        "LOJA_KEY",
        "beta",
        ".env",
        "SKILL.md",
        "ffmpeg",
        "skill.py",
        "skill.py util.py",
        "=SUM(A1:A10)",
        "PRs",
        "Playbooks",
        "https://github.com/…",
        "A1:C10",
        "Alice",
        "BRAVE_API_KEY",
        "COMPOSIO_API_KEY",
        "github",
        "CSV",
        "ESC",
        "English",
        "Esc",
        "HERMES_HOME",
        "JSON",
        "NOME_DA_CHAVE",
        "OPENAI_API_KEY",
        "PDF",
        "Português (Brasil)",
        "SPACES",
        "Skill",
        "Status",
        "TOML",
        "ZYLOS_SEARXNG_URL",
        "Zylos Cockpit",
        "cache",
        "empresa.toml",
        "http://127.0.0.1:8888",
        "https://site.com/docs",
        "json",
        "manual.md",
        "provedor = \\\"padrao\\\"",
        "search.formats",
        "tenant-default",
        "user-001",
        "~/.hermes",
    ];

    #[test]
    fn textos_da_tela_passam_pela_traducao() {
        let mut faltam = Vec::new();
        for (arquivo, src) in fontes() {
            for lit in textos_soltos(&src) {
                if !IGUAIS.contains(&lit.as_str()) {
                    faltam.push(format!("{arquivo}: {lit:?}"));
                }
            }
        }
        assert!(
            faltam.is_empty(),
            "texto de tela sem t!(\"pt\", \"en\") (ou ponha em IGUAIS se for igual nas duas):\n{}",
            faltam.join("\n")
        );
    }

    #[test]
    fn detector_acha_texto_solto() {
        let src = r#"view! { <p title="Dica">"Olá mundo"</p> <b>{t!("A", "B")}</b> <i class="x">"·"</i> }"#;
        assert_eq!(textos_soltos(src), vec!["Dica", "Olá mundo"]);
        let src = r#"view! { <Secao titulo="Sobre">{caixa("Falhas", "falhas")}{caixa(t!("A", "B"), "a")}</Secao> }"#;
        assert_eq!(textos_soltos(src), vec!["Sobre", "Falhas"]);
    }

    #[test]
    fn macros_escolhem_a_lingua() {
        definir_ingles(false);
        let n = 3;
        assert_eq!(crate::t!("Salvar", "Save"), "Salvar");
        assert_eq!(crate::tf!("{n} casos", "{n} cases"), "3 casos");
        definir_ingles(true);
        assert_eq!(crate::t!("Salvar", "Save"), "Save");
        assert_eq!(crate::tf!("{} casos", "{} cases", n), "3 cases");
        definir_ingles(false);
    }
}
