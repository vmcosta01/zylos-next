//! Regras de sintaxe do repositório (48.4), no estilo do ast-grep mas em Rust: o arquivo
//! `.zylos/regras-sintaxe.toml` lista chamadas de método e macros que viram achado nos `.rs`
//! mudados do PR, fora de código de teste.

use crate::achados::{self, Achado, Gravidade};
use crate::revisao::{DecisaoRevisao, RegistroRevisao};
use serde::Deserialize;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

/// Caminho do arquivo de regras dentro do repositório.
pub const ARQUIVO: &str = ".zylos/regras-sintaxe.toml";

/// Fonte que aparece nos achados destas regras.
pub const FONTE: &str = "regras-sintaxe";

const TETO_EVIDENCIA: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoRegra {
    ChamadaMetodo,
    Macro,
}

/// Uma regra: o nome do método (ou da macro) que vira achado.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RegraSintaxe {
    pub id: String,
    pub tipo: TipoRegra,
    pub nome: String,
    pub mensagem: String,
    pub gravidade: Gravidade,
    #[serde(default = "globs_padrao")]
    pub globs: Vec<String>,
    #[serde(default = "sim")]
    pub ignorar_testes: bool,
}

fn globs_padrao() -> Vec<String> {
    vec!["**/*.rs".into()]
}

fn sim() -> bool {
    true
}

#[derive(Deserialize)]
struct ArquivoRegras {
    #[serde(default)]
    regra: Vec<RegraSintaxe>,
}

/// Lê o toml de regras; erro vira `Err` com o motivo.
pub fn ler_toml(texto: &str) -> Result<Vec<RegraSintaxe>, String> {
    toml::from_str::<ArquivoRegras>(texto)
        .map(|a| a.regra)
        .map_err(|e| e.to_string())
}

/// Achados das regras num arquivo. Arquivo que não faz parse não gera achado (não é erro do PR).
pub fn rodar(regras: &[RegraSintaxe], caminho: &str, codigo: &str) -> Vec<Achado> {
    let Ok(arquivo) = syn::parse_file(codigo) else {
        return Vec::new();
    };
    let caminho_de_teste = eh_caminho_de_teste(caminho);
    let mut achados = Vec::new();
    for regra in regras {
        if regra.ignorar_testes && caminho_de_teste {
            continue;
        }
        let mut busca = Busca {
            regra,
            dentro_de_teste: 0,
            linhas: Vec::new(),
        };
        busca.visit_file(&arquivo);
        for linha in busca.linhas {
            achados.push(achado(regra, caminho, codigo, linha));
        }
    }
    achados
}

/// [`rodar`] só nos `.rs` mudados que casam com os globs de alguma regra.
pub fn rodar_em(
    regras: &[RegraSintaxe],
    ler: &dyn Fn(&str) -> Option<String>,
    mudados: &[&str],
) -> Vec<Achado> {
    let mut achados = Vec::new();
    for caminho in mudados.iter().filter(|c| c.ends_with(".rs")) {
        let aplicaveis: Vec<RegraSintaxe> = regras
            .iter()
            .filter(|r| r.globs.iter().any(|g| crate::regras::casa(g, caminho)))
            .cloned()
            .collect();
        if aplicaveis.is_empty() {
            continue;
        }
        if let Some(codigo) = ler(caminho) {
            achados.extend(rodar(&aplicaveis, caminho, &codigo));
        }
    }
    achados
}

/// Junta os achados das regras aos da revisão; os que impedem aprovar bloqueiam a decisão.
pub fn juntar(decisao: &mut DecisaoRevisao, reg: &mut RegistroRevisao, achados: Vec<Achado>) {
    let achados = achados::sintetizar(&[(FONTE.to_string(), achados)]);
    let motivos: Vec<String> = achados
        .iter()
        .filter(|a| achados::impede(std::slice::from_ref(*a)))
        .map(|a| format!("regra de sintaxe: {}", achados::resumo(a)))
        .collect();
    reg.achados.extend(achados);
    if motivos.is_empty() {
        return;
    }
    reg.liberado = false;
    match decisao {
        DecisaoRevisao::Bloqueado { motivos: atuais } => atuais.extend(motivos),
        DecisaoRevisao::Liberado => *decisao = DecisaoRevisao::Bloqueado { motivos },
    }
}

fn eh_caminho_de_teste(caminho: &str) -> bool {
    caminho.starts_with("tests/")
        || caminho.contains("/tests/")
        || caminho.ends_with("_test.rs")
        || caminho.ends_with("tests.rs")
}

fn achado(regra: &RegraSintaxe, caminho: &str, codigo: &str, linha: usize) -> Achado {
    let evidencia: String = codigo
        .lines()
        .nth(linha.saturating_sub(1))
        .unwrap_or("")
        .trim()
        .chars()
        .take(TETO_EVIDENCIA)
        .collect();
    Achado {
        gravidade: regra.gravidade,
        arquivo: Some(caminho.to_string()),
        linha: u32::try_from(linha).ok(),
        evidencia,
        texto: format!("[{}] {}", regra.id, regra.mensagem),
        fontes: vec![FONTE.to_string()],
        rebaixado: false,
        recusa: None,
    }
}

/// Visitante que anota a linha de cada ocorrência da regra fora de código de teste.
struct Busca<'a> {
    regra: &'a RegraSintaxe,
    /// Profundidade dentro de itens de teste; > 0 = ignorar.
    dentro_de_teste: usize,
    linhas: Vec<usize>,
}

impl Busca<'_> {
    fn anotar(&mut self, tipo: TipoRegra, nome: &str, span: proc_macro2::Span) {
        if tipo == self.regra.tipo && nome == self.regra.nome && self.dentro_de_teste == 0 {
            self.linhas.push(span.start().line);
        }
    }

    fn macro_(&mut self, m: &syn::Macro) {
        if let Some(ultimo) = m.path.segments.last() {
            self.anotar(
                TipoRegra::Macro,
                &ultimo.ident.to_string(),
                ultimo.ident.span(),
            );
        }
    }

    /// Roda `f` contando `attrs` como item de teste quando tiver `#[cfg(test)]` ou `#[test]`.
    fn em_item(&mut self, attrs: &[syn::Attribute], f: impl FnOnce(&mut Self)) {
        let teste = self.regra.ignorar_testes && attrs.iter().any(eh_atributo_de_teste);
        self.dentro_de_teste += usize::from(teste);
        f(self);
        self.dentro_de_teste -= usize::from(teste);
    }
}

/// `#[test]`, `#[tokio::test]` (qualquer caminho que termina em `test`), `#[cfg(test)]` ou
/// `#[cfg(all(test, ...))]`.
fn eh_atributo_de_teste(a: &syn::Attribute) -> bool {
    let caminho = a.path();
    if caminho.segments.last().is_some_and(|s| s.ident == "test") {
        return true;
    }
    if !caminho.is_ident("cfg") {
        return false;
    }
    a.parse_args::<syn::Meta>().is_ok_and(|m| exige_teste(&m))
}

/// A condição do `cfg` só vale compilando os testes: `test` ou um `all(...)` que o contém.
fn exige_teste(condicao: &syn::Meta) -> bool {
    match condicao {
        syn::Meta::Path(p) => p.is_ident("test"),
        syn::Meta::List(l) if l.path.is_ident("all") => l
            .parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
            .is_ok_and(|partes| partes.iter().any(exige_teste)),
        _ => false,
    }
}

impl<'ast> Visit<'ast> for Busca<'_> {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        self.em_item(&i.attrs, |s| visit::visit_item_mod(s, i));
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        self.em_item(&i.attrs, |s| visit::visit_item_fn(s, i));
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.em_item(&i.attrs, |s| visit::visit_item_impl(s, i));
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        self.em_item(&i.attrs, |s| visit::visit_impl_item_fn(s, i));
    }

    fn visit_expr_method_call(&mut self, i: &'ast syn::ExprMethodCall) {
        self.anotar(
            TipoRegra::ChamadaMetodo,
            &i.method.to_string(),
            i.method.span(),
        );
        visit::visit_expr_method_call(self, i);
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.macro_(m);
        visit::visit_macro(self, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGRAS: &str = r#"
[[regra]]
id = "unwrap-fora-de-teste"
tipo = "chamada_metodo"
nome = "unwrap"
mensagem = "unwrap() fora de teste derruba o processo; trate o erro."
gravidade = "maior"
globs = ["crates/**/*.rs"]

[[regra]]
id = "sem-dbg"
tipo = "macro"
nome = "dbg"
mensagem = "dbg! esquecido."
gravidade = "detalhe"
"#;

    fn regras() -> Vec<RegraSintaxe> {
        ler_toml(REGRAS).expect("regras")
    }

    #[test]
    fn unwrap_em_funcao_normal_e_achado_na_linha_certa() {
        let codigo = "fn a() {\n    let x = Some(1);\n    x.unwrap();\n}\n";
        let v = rodar(&regras(), "crates/a/src/lib.rs", codigo);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].linha, Some(3));
        assert_eq!(v[0].evidencia, "x.unwrap();");
        assert_eq!(
            v[0].texto,
            "[unwrap-fora-de-teste] unwrap() fora de teste derruba o processo; trate o erro."
        );
        assert_eq!(v[0].gravidade, Gravidade::Maior);
        assert_eq!(v[0].fontes, vec!["regras-sintaxe"]);
    }

    #[test]
    fn unwrap_em_codigo_de_teste_e_ignorado() {
        let codigo = "#[cfg(test)]\nmod t {\n    fn a() { Some(1).unwrap(); }\n}\n\
                      #[test]\nfn b() { Some(1).unwrap(); }\n\
                      #[tokio::test]\nasync fn c() { Some(1).unwrap(); }\n";
        assert!(rodar(&regras(), "crates/a/src/lib.rs", codigo).is_empty());
        let todos = "#[cfg(all(test, unix))]\nmod t { fn a() { Some(1).unwrap(); } }";
        assert!(rodar(&regras(), "crates/a/src/lib.rs", todos).is_empty());
        for fora in ["not(test)", "any(test, unix)", "all(unix, not(test))"] {
            let codigo = format!("#[cfg({fora})]\nmod t {{ fn a() {{ Some(1).unwrap(); }} }}");
            assert_eq!(
                rodar(&regras(), "crates/a/src/lib.rs", &codigo).len(),
                1,
                "{fora}"
            );
        }
        let normal = "fn a() { Some(1).unwrap(); }";
        assert!(rodar(&regras(), "crates/a/tests/x.rs", normal).is_empty());
        assert!(rodar(&regras(), "tests/x.rs", normal).is_empty());
    }

    #[test]
    fn macro_dbg_e_achada() {
        let v = rodar(&regras(), "src/a.rs", "fn a(x: u8) { dbg!(x); }");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].texto, "[sem-dbg] dbg! esquecido.");
    }

    #[test]
    fn arquivo_invalido_nao_gera_achado() {
        assert!(rodar(&regras(), "src/a.rs", "fn a( {").is_empty());
    }

    #[test]
    fn rodar_em_respeita_globs_e_extensao() {
        let ler = |_: &str| Some("fn a() { Some(1).unwrap(); }".to_string());
        assert!(rodar_em(&regras(), &ler, &["apps/x/src/a.rs", "crates/a/README.md"]).is_empty());
        assert_eq!(rodar_em(&regras(), &ler, &["crates/a/src/a.rs"]).len(), 1);
    }

    #[test]
    fn achado_que_impede_bloqueia_a_decisao_liberada() {
        let codigo = "fn a() { Some(1).unwrap(); }";
        let achados = rodar(&regras(), "crates/a/src/a.rs", codigo);
        let mut decisao = DecisaoRevisao::Liberado;
        let mut reg: RegistroRevisao = serde_json::from_value(serde_json::json!({
            "numero": 1, "sha": "s", "liberado": true, "divergencia": null, "quando": "t",
            "autor": {"papel": "autor", "modelo": "a", "veredito": {"veredito": "aprova"}},
            "auditor": {"papel": "auditor", "modelo": "b", "veredito": {"veredito": "aprova"}}
        }))
        .expect("registro");
        juntar(&mut decisao, &mut reg, achados);
        assert!(
            matches!(decisao, DecisaoRevisao::Bloqueado { .. }),
            "{decisao:?}"
        );
        assert!(!reg.liberado);
        assert_eq!(reg.achados.len(), 1);
    }

    #[test]
    fn padroes_do_toml() {
        let r = ler_toml(
            "[[regra]]\nid = \"x\"\ntipo = \"macro\"\nnome = \"todo\"\nmensagem = \"m\"\ngravidade = \"bloqueador\"\n",
        )
        .expect("toml");
        assert_eq!(r[0].globs, vec!["**/*.rs"]);
        assert!(r[0].ignorar_testes);
        assert!(ler_toml("[[regra]]\nid = 1").is_err());
    }
}
