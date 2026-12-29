//! Lê um arquivo em Rust e devolve as peças públicas e os nomes citados, fora dos testes.
//!
//! Não resolve tipos: na dúvida o nome conta como citado, para a trava não acusar à toa.

use std::collections::BTreeSet;

use anyhow::{anyhow, Result};
use proc_macro2::{Delimiter, Ident, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ImplItem, Item, Lit, Meta, MetaList, Token, UseTree, Visibility};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definicao {
    pub nome: String,
    /// O tipo do `impl`, quando a peça é método ou constante associada.
    pub dono: Option<String>,
    pub linha: usize,
    /// Texto de `// peça solta: motivo` escrito acima da peça.
    pub motivo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Referencia {
    pub nome: String,
    /// O que vem logo antes do nome no caminho: `B` em `A::B::nome`.
    pub qualificador: Option<String>,
}

#[derive(Debug, Default)]
pub struct Leitura {
    pub definicoes: Vec<Definicao>,
    pub referencias: BTreeSet<Referencia>,
    /// Nomes de `mod x;` que só existem em teste.
    pub modulos_de_teste: Vec<String>,
}

pub fn ler(texto: &str) -> Result<Leitura> {
    let mut leitor = Leitor {
        linhas: texto.lines().collect(),
        ..Leitor::default()
    };
    match syn::parse_file(texto) {
        Ok(arquivo) if so_de_teste(&arquivo.attrs) => {}
        Ok(arquivo) => leitor.visit_file(&arquivo),
        // Pedaço para `include!`: não define peça, mas os nomes citados contam.
        Err(_) => leitor.citar_tokens(texto.parse().map_err(|e| anyhow!("{e}"))?, false),
    }
    Ok(leitor.leitura)
}

fn membros(lista: &MetaList) -> Punctuated<Meta, Token![,]> {
    lista
        .parse_args_with(Punctuated::parse_terminated)
        .unwrap_or_default()
}

/// Condição de `cfg` que só é verdadeira em teste.
fn condicao_de_teste(meta: &Meta) -> bool {
    match meta {
        Meta::Path(p) => p.is_ident("test"),
        Meta::List(l) if l.path.is_ident("all") => membros(l).iter().any(condicao_de_teste),
        Meta::List(l) if l.path.is_ident("any") => {
            let membros = membros(l);
            membros.iter().any(condicao_de_teste)
                && membros
                    .iter()
                    .all(|m| condicao_de_teste(m) || recurso_de_teste(m))
        }
        _ => false,
    }
}

/// `feature = "test-util"` e parecidos.
fn recurso_de_teste(meta: &Meta) -> bool {
    let Meta::NameValue(nv) = meta else {
        return false;
    };
    let Expr::Lit(valor) = &nv.value else {
        return false;
    };
    nv.path.is_ident("feature") && matches!(&valor.lit, Lit::Str(s) if s.value().contains("test"))
}

fn ultimo_nome(caminho: &syn::Path) -> Option<String> {
    caminho.segments.last().map(|s| s.ident.unraw().to_string())
}

pub(crate) fn so_de_teste(atributos: &[Attribute]) -> bool {
    atributos.iter().any(|a| match &a.meta {
        Meta::List(l) if l.path.is_ident("cfg") => membros(l).iter().any(condicao_de_teste),
        meta => ultimo_nome(meta.path()).as_deref() == Some("test"),
    })
}

/// Peça chamada de fora do Rust (ou pelo compilador), que nunca aparece no código.
fn exportada(atributos: &[Attribute]) -> bool {
    const NOMES: [&str; 6] = [
        "no_mangle",
        "export_name",
        "wasm_bindgen",
        "proc_macro",
        "proc_macro_derive",
        "proc_macro_attribute",
    ];
    let bate = |nome: Option<String>| nome.is_some_and(|n| NOMES.contains(&n.as_str()));
    atributos.iter().any(|a| match &a.meta {
        Meta::List(l) if l.path.is_ident("unsafe") => {
            membros(l).iter().any(|m| bate(ultimo_nome(m.path())))
        }
        meta => bate(ultimo_nome(meta.path())),
    })
}

fn atributos_do_item(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::ExternCrate(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Item::Mod(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::TraitAlias(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

#[derive(Default)]
struct Leitor<'t> {
    linhas: Vec<&'t str>,
    leitura: Leitura,
    /// O que `Self` quer dizer aqui.
    tipo: Option<String>,
    /// Tipo do `impl` sem trait em que estamos.
    dono: Option<String>,
    /// Função cujo corpo está sendo lido, com o dono dela.
    funcao: Option<(String, Option<String>)>,
}

impl Leitor<'_> {
    fn definir(
        &mut self,
        visibilidade: &Visibility,
        atributos: &[Attribute],
        ident: &Ident,
        dono: Option<String>,
    ) {
        let nome = ident.unraw().to_string();
        if !matches!(visibilidade, Visibility::Public(_)) || exportada(atributos) || nome == "main"
        {
            return;
        }
        let linha = ident.span().start().line;
        self.leitura.definicoes.push(Definicao {
            motivo: self.motivo_acima(linha),
            nome,
            dono,
            linha,
        });
    }

    fn motivo_acima(&self, linha: usize) -> Option<String> {
        let acima = self.linhas.get(..linha.saturating_sub(1))?;
        acima
            .iter()
            .rev()
            .map(|l| l.trim())
            .take_while(|l| l.starts_with("#[") || l.starts_with("//") || *l == ")]")
            .find_map(|l| l.strip_prefix("// peça solta:"))
            .map(|m| m.trim().to_owned())
            .filter(|m| !m.is_empty())
    }

    /// Anota o nome citado, menos quando é a própria função se chamando.
    fn citar(&mut self, nome: String, qualificador: Option<String>) {
        let recursao = self
            .funcao
            .as_ref()
            .is_some_and(|(f, dono)| *f == nome && *dono == qualificador);
        if !recursao {
            self.leitura
                .referencias
                .insert(Referencia { nome, qualificador });
        }
    }

    /// `.nome()`: sem o tipo do receptor, vale para qualquer dono.
    fn citar_metodo(&mut self, nome: String, receptor_e_self: bool) {
        let recursao = receptor_e_self
            && self
                .funcao
                .as_ref()
                .is_some_and(|(f, dono)| *f == nome && dono.is_some());
        if !recursao {
            self.leitura.referencias.insert(Referencia {
                nome,
                qualificador: None,
            });
        }
    }

    fn resolver(&self, nome: String) -> Option<String> {
        if nome == "Self" {
            self.tipo.clone()
        } else {
            Some(nome)
        }
    }

    fn citar_caminho(&mut self, partes: impl IntoIterator<Item = String>) {
        let mut anterior = None;
        for nome in partes {
            self.citar(nome.clone(), anterior);
            anterior = self.resolver(nome);
        }
    }

    /// Nomes dentro de texto: `"modulo::funcao"` em atributo, `"{NOME}"` em macro.
    fn citar_texto(&mut self, texto: &str, em_atributo: bool) {
        let de_nome = |c: char| c.is_alphanumeric() || c == '_';
        if em_atributo {
            for pedaco in texto.split(|c| !de_nome(c) && c != ':') {
                let partes = pedaco.split("::").filter(|p| !p.is_empty());
                self.citar_caminho(partes.map(str::to_owned).collect::<Vec<_>>());
            }
            return;
        }
        for depois in texto.split('{').skip(1) {
            let nome: String = depois.chars().take_while(|c| de_nome(*c)).collect();
            if !nome.is_empty() {
                self.citar(nome, None);
            }
        }
    }

    fn citar_tokens(&mut self, tokens: TokenStream, em_atributo: bool) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        let sinal = |i: Option<usize>, c: char| {
            i.and_then(|i| tokens.get(i))
                .is_some_and(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == c))
        };
        let ident = |i: Option<usize>| match i.and_then(|i| tokens.get(i)) {
            Some(TokenTree::Ident(id)) => Some(id.unraw().to_string()),
            _ => None,
        };
        for (i, token) in tokens.iter().enumerate() {
            let antes = |n: usize| i.checked_sub(n);
            match token {
                TokenTree::Group(g) => self.citar_tokens(g.stream(), em_atributo),
                TokenTree::Literal(l) => {
                    if let Lit::Str(s) = Lit::new(l.clone()) {
                        self.citar_texto(&s.value(), em_atributo);
                    }
                }
                TokenTree::Punct(_) => {}
                TokenTree::Ident(id) => {
                    let nome = id.unraw().to_string();
                    let caminho_depois = sinal(Some(i + 1), ':') && sinal(Some(i + 2), ':');
                    if sinal(antes(1), ':') && sinal(antes(2), ':') {
                        let qualificador = ident(antes(3)).and_then(|q| self.resolver(q));
                        self.citar(nome, qualificador);
                    } else if sinal(antes(1), '.') && !sinal(antes(2), '.') {
                        // `.nome(...)` ou `.nome::<T>(...)`; sem isso é campo, não peça.
                        let chamada = matches!(tokens.get(i + 1), Some(TokenTree::Group(g))
                            if g.delimiter() == Delimiter::Parenthesis);
                        if chamada || caminho_depois {
                            let receptor_e_self =
                                ident(antes(2)).as_deref() == Some("self") && !sinal(antes(3), '.');
                            self.citar_metodo(nome, receptor_e_self);
                        }
                    } else {
                        let nome_de_campo = sinal(Some(i + 1), ':') && !caminho_depois;
                        let definicao = matches!(ident(antes(1)).as_deref(), Some("fn" | "const"));
                        if !nome_de_campo && !definicao {
                            self.citar(nome, None);
                        }
                    }
                }
            }
        }
    }

    /// `use a::b as c` esconderia o uso de `b`; o resto do `use` não é uso.
    fn citar_apelidos(&mut self, arvore: &UseTree, anterior: Option<String>) {
        match arvore {
            UseTree::Path(p) => self.citar_apelidos(&p.tree, Some(p.ident.unraw().to_string())),
            UseTree::Group(g) => {
                for item in &g.items {
                    self.citar_apelidos(item, anterior.clone());
                }
            }
            UseTree::Rename(r) => self.citar(r.ident.unraw().to_string(), anterior),
            UseTree::Name(_) | UseTree::Glob(_) => {}
        }
    }

    /// Roda `ler` sabendo que o corpo é o da função `nome`.
    fn no_corpo_de(&mut self, nome: &Ident, dono: Option<String>, ler: impl FnOnce(&mut Self)) {
        let anterior = self.funcao.replace((nome.unraw().to_string(), dono));
        ler(self);
        self.funcao = anterior;
    }
}

impl<'ast> Visit<'ast> for Leitor<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if so_de_teste(atributos_do_item(item)) {
            if let Item::Mod(m) = item {
                if m.content.is_none() {
                    let nome = m.ident.unraw().to_string();
                    self.leitura.modulos_de_teste.push(nome);
                }
            }
            return;
        }
        visit::visit_item(self, item);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.citar_apelidos(&item.tree, None);
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.definir(&item.vis, &item.attrs, &item.sig.ident, None);
        self.no_corpo_de(&item.sig.ident, None, |l| visit::visit_item_fn(l, item));
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.definir(&item.vis, &item.attrs, &item.ident, None);
        visit::visit_item_const(self, item);
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.definir(&item.vis, &item.attrs, &item.ident, None);
        visit::visit_item_static(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let tipo = match &*item.self_ty {
            syn::Type::Path(p) => ultimo_nome(&p.path),
            _ => None,
        };
        let dono = tipo.clone().filter(|_| item.trait_.is_none());
        let tipo = std::mem::replace(&mut self.tipo, tipo);
        let dono = std::mem::replace(&mut self.dono, dono);
        visit::visit_item_impl(self, item);
        self.tipo = tipo;
        self.dono = dono;
    }

    fn visit_impl_item(&mut self, item: &'ast ImplItem) {
        let atributos: &[Attribute] = match item {
            ImplItem::Const(i) => &i.attrs,
            ImplItem::Fn(i) => &i.attrs,
            ImplItem::Macro(i) => &i.attrs,
            ImplItem::Type(i) => &i.attrs,
            _ => &[],
        };
        if !so_de_teste(atributos) {
            visit::visit_impl_item(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        let ident = &item.sig.ident;
        self.definir(&item.vis, &item.attrs, ident, self.dono.clone());
        self.no_corpo_de(ident, self.tipo.clone(), |l| {
            visit::visit_impl_item_fn(l, item)
        });
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.definir(&item.vis, &item.attrs, &item.ident, self.dono.clone());
        visit::visit_impl_item_const(self, item);
    }

    fn visit_path(&mut self, caminho: &'ast syn::Path) {
        let partes: Vec<String> = caminho
            .segments
            .iter()
            .map(|s| s.ident.unraw().to_string())
            .collect();
        self.citar_caminho(partes);
        visit::visit_path(self, caminho);
    }

    fn visit_pat_ident(&mut self, padrao: &'ast syn::PatIdent) {
        // `LIMITE => ...` num `match` é constante; minúscula é variável nova.
        let nome = padrao.ident.unraw().to_string();
        if nome.starts_with(char::is_uppercase) {
            self.citar(nome, None);
        }
        visit::visit_pat_ident(self, padrao);
    }

    fn visit_expr_method_call(&mut self, chamada: &'ast syn::ExprMethodCall) {
        let receptor_e_self =
            matches!(&*chamada.receiver, Expr::Path(p) if p.path.is_ident("self"));
        self.citar_metodo(chamada.method.unraw().to_string(), receptor_e_self);
        visit::visit_expr_method_call(self, chamada);
    }

    fn visit_macro(&mut self, chamada: &'ast syn::Macro) {
        self.visit_path(&chamada.path);
        self.citar_tokens(chamada.tokens.clone(), false);
    }

    fn visit_attribute(&mut self, atributo: &'ast Attribute) {
        let nome = ultimo_nome(atributo.path());
        if matches!(nome.as_deref(), Some("doc" | "cfg" | "derive")) {
            return;
        }
        match &atributo.meta {
            Meta::Path(_) => {}
            Meta::List(l) => self.citar_tokens(l.tokens.clone(), true),
            Meta::NameValue(nv) => self.visit_expr(&nv.value),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn definidas(texto: &str) -> Vec<String> {
        let leitura = ler(texto).expect("ler");
        leitura
            .definicoes
            .into_iter()
            .map(|d| match d.dono {
                Some(dono) => format!("{dono}::{}", d.nome),
                None => d.nome,
            })
            .collect()
    }

    fn cita(texto: &str, qualificador: Option<&str>, nome: &str) -> bool {
        ler(texto).expect("ler").referencias.contains(&Referencia {
            nome: nome.to_owned(),
            qualificador: qualificador.map(str::to_owned),
        })
    }

    #[test]
    fn define_so_o_que_e_publico_de_verdade() {
        let texto = "pub fn f() {} pub const C: u8 = 1; pub static S: u8 = 1; pub(crate) fn g() {} fn main() {}
            struct T; impl T { pub fn m(&self) {} pub const K: u8 = 1; fn p() {} }
            impl Clone for T { fn clone(&self) -> T { T } }
            #[no_mangle] pub fn fora() {} #[unsafe(no_mangle)] pub fn fora2() {}
            mod x { pub fn dentro() {} }";
        assert_eq!(definidas(texto), ["f", "C", "S", "T::m", "T::K", "dentro"]);
    }

    #[test]
    fn teste_fica_fora_por_inteiro() {
        for cfg in [
            "test",
            "all(test, unix)",
            "any(test, feature = \"test-util\")",
        ] {
            let texto = format!("#[cfg({cfg})] mod t {{ pub fn f() {{ g(); }} }}");
            assert!(definidas(&texto).is_empty(), "{cfg}");
            assert!(!cita(&texto, None, "g"), "{cfg}");
        }
        for cfg in ["not(test)", "any(test, feature = \"x\")", "unix"] {
            assert_eq!(
                definidas(&format!("#[cfg({cfg})] pub fn f() {{}}")),
                ["f"],
                "{cfg}"
            );
        }
        assert!(!cita("#[tokio::test] async fn t() { g(); }", None, "g"));
        assert!(definidas("struct T; impl T { #[cfg(test)] pub fn m() {} }").is_empty());
        let leitura = ler("#[cfg(test)] mod provas; mod outro;").expect("ler");
        assert_eq!(leitura.modulos_de_teste, ["provas"]);
    }

    #[test]
    fn use_nao_e_uso_mas_apelido_e() {
        let texto = "pub use a::f; use a::{g, h as z};";
        assert!(!cita(texto, Some("a"), "f"));
        assert!(!cita(texto, Some("a"), "g"));
        assert!(cita(texto, Some("a"), "h"));
    }

    #[test]
    fn caminhos_metodos_e_campos() {
        let texto =
            "struct T; impl T { fn x(&self) { Self::f(); a::b::g(); outro.h(); self.campo; } }
            fn y(v: u8) { match v { LIMITE => {} minuscula => {} } }";
        assert!(cita(texto, Some("T"), "f"));
        assert!(cita(texto, Some("b"), "g"));
        assert!(cita(texto, None, "h"));
        assert!(cita(texto, None, "LIMITE"));
        assert!(!cita(texto, None, "campo"));
        assert!(!cita(texto, None, "minuscula"));
    }

    #[test]
    fn macros_e_atributos() {
        let texto = "fn x() { m!(a::f(), g, v.h(), v.campo, chave: 1, \"{TEXTO} {}\"); }
            #[derive(D)] struct S { #[serde(default = \"modulo::padrao\")] c: u8 }";
        assert!(cita(texto, Some("a"), "f"));
        assert!(cita(texto, None, "g"));
        assert!(cita(texto, None, "h"));
        assert!(cita(texto, None, "TEXTO"));
        assert!(cita(texto, Some("modulo"), "padrao"));
        assert!(!cita(texto, None, "campo"));
        assert!(!cita(texto, None, "chave"));
    }

    #[test]
    fn pedaco_para_include_so_cita() {
        assert!(cita("[(\"x\", a::f())]", Some("a"), "f"));
    }

    #[test]
    fn recursao_nao_conta() {
        assert!(!cita("pub fn f() { f(); }", None, "f"));
        assert!(!cita("impl T { pub fn f(&self) { self.f(); } }", None, "f"));
        assert!(!cita(
            "impl T { pub fn f() { Self::f(); } }",
            Some("T"),
            "f"
        ));
        assert!(cita(
            "impl T { pub fn f(&self) { self.x.f(); } }",
            None,
            "f"
        ));
        assert!(cita("impl T { pub fn f(&self) { f(); } }", None, "f"));
    }

    #[test]
    fn motivo_acima_da_peca() {
        let ler_motivo = |texto: &str| ler(texto).expect("ler").definicoes[0].motivo.clone();
        let com = "// peça solta: chamada pelo instalador\n/// Doc.\n#[inline]\npub fn f() {}";
        assert_eq!(ler_motivo(com).as_deref(), Some("chamada pelo instalador"));
        assert_eq!(ler_motivo("// peça solta:\npub fn f() {}"), None);
        assert_eq!(ler_motivo("// peça solta: x\n\npub fn f() {}"), None);
    }
}
