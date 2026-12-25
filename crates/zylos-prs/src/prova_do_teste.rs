//! 85.7: prova de que o teste pega o defeito. Num conserto, a fila desfaz só o que não é teste,
//! exige que o teste novo falhe, refaz o conserto e exige que passe. Aqui fica a decisão; quem roda
//! o git e os testes é [`crate::git::GitLocal::provar_teste`].
//!
//! Ideia de `template/.factory/scripts/prove-test.sh`, de addyosmani/factory (MIT).

use std::collections::BTreeSet;
use std::ops::Range;

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::fila::ResultadoTeste;

/// Um arquivo mudado pelo PR, na base e no PR. `None` quando não existe naquele lado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mudado {
    pub caminho: String,
    pub antes: Option<Vec<u8>>,
    pub depois: Option<Vec<u8>>,
}

/// Como desfazer o conserto num arquivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Volta {
    /// Fica como no PR.
    Fica,
    /// Volta ao que era na base; some, se não existia.
    Base,
    /// Leva este texto: o código da base com os testes do PR.
    Misto(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prova {
    /// Os testes novos que falharam sem o conserto.
    Provado {
        testes: Vec<String>,
    },
    Recusado {
        motivo: String,
    },
    /// A verificação não chegou a uma resposta. Conta como configuração errada, não como aprovada.
    NaoRodou {
        motivo: String,
    },
}

/// Arquivo só de teste: pasta `tests/` ou `testes/` em qualquer nível, ou nome de teste.
pub fn e_de_teste(caminho: &str) -> bool {
    let (pastas, nome) = caminho.rsplit_once('/').unwrap_or(("", caminho));
    let raiz = nome.strip_suffix(".rs").unwrap_or_default();
    pastas.split('/').any(|p| matches!(p, "tests" | "testes"))
        || matches!(raiz, "tests" | "testes")
        || ["_test", "_tests", "_teste", "_testes"]
            .iter()
            .any(|fim| raiz.ends_with(fim))
}

/// Não muda o comportamento do programa: desfazer não diz nada sobre o conserto.
fn neutro(caminho: &str) -> bool {
    e_de_teste(caminho)
        || caminho.starts_with(".zylos/")
        || caminho.starts_with("docs/")
        || caminho.ends_with(".md")
}

fn e_do_cargo(caminho: &str) -> bool {
    let nome = caminho.rsplit('/').next().unwrap_or(caminho);
    matches!(nome, "Cargo.toml" | "Cargo.lock")
}

/// O que fazer com cada arquivo para desfazer só o conserto, na mesma ordem.
///
/// Os arquivos do Cargo ficam, porque o teste novo pode precisar de uma dependência nova; voltam
/// só quando o conserto era neles.
pub fn voltas(mudados: &[Mudado]) -> Vec<Volta> {
    let ha_codigo = mudados
        .iter()
        .any(|m| !neutro(&m.caminho) && !e_do_cargo(&m.caminho));
    mudados
        .iter()
        .map(|m| {
            if neutro(&m.caminho) || (ha_codigo && e_do_cargo(&m.caminho)) {
                return Volta::Fica;
            }
            misturar(m).map_or(Volta::Base, Volta::Misto)
        })
        .collect()
}

/// O código da base com os itens de teste do PR no fim. `None` quando o arquivo não é Rust dos
/// dois lados ou não traz teste embutido.
fn misturar(m: &Mudado) -> Option<String> {
    if !m.caminho.ends_with(".rs") {
        return None;
    }
    let antes = Fonte::ler(m.antes.as_deref()?)?;
    let depois = Fonte::ler(m.depois.as_deref()?)?;
    let novos = depois.itens_de_teste();
    if novos.is_empty() {
        return None;
    }
    let mut texto = String::new();
    let mut feito = 0;
    for item in antes.itens_de_teste() {
        texto.push_str(&antes.texto[feito..item.start]);
        feito = item.end;
    }
    texto.push_str(&antes.texto[feito..]);
    for item in novos {
        texto.push('\n');
        texto.push_str(&depois.texto[item]);
        texto.push('\n');
    }
    Some(texto)
}

/// Um arquivo Rust, com o texto e a árvore.
struct Fonte<'a> {
    texto: &'a str,
    arvore: syn::File,
}

impl<'a> Fonte<'a> {
    fn ler(bytes: &'a [u8]) -> Option<Self> {
        let texto = std::str::from_utf8(bytes).ok()?;
        // O syn tira o BOM antes de contar as posições, que sairiam deslocadas.
        let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
        let arvore = syn::parse_file(texto).ok()?;
        arvore.shebang.is_none().then_some(Self { texto, arvore })
    }

    /// Onde estão os itens de topo que só existem para teste, na ordem do arquivo.
    fn itens_de_teste(&self) -> Vec<Range<usize>> {
        self.arvore
            .items
            .iter()
            .filter(|i| {
                atributos(i)
                    .iter()
                    .any(|a| so_para_teste(a) || marca_teste(a))
            })
            .map(|i| i.span().byte_range())
            .collect()
    }

    /// Nome e texto, sem os espaços, de cada função de teste que roda.
    fn testes(&self) -> BTreeSet<(String, String)> {
        struct Coletor<'t> {
            texto: &'t str,
            achados: BTreeSet<(String, String)>,
        }
        impl<'ast> Visit<'ast> for Coletor<'_> {
            fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
                let ignorado = f.attrs.iter().any(|a| a.path().is_ident("ignore"));
                if !ignorado && f.attrs.iter().any(marca_teste) {
                    let mut corpo = self.texto[f.span().byte_range()].to_string();
                    corpo.retain(|c| !c.is_whitespace());
                    self.achados.insert((f.sig.ident.to_string(), corpo));
                }
            }
        }
        let mut coletor = Coletor {
            texto: self.texto,
            achados: BTreeSet::new(),
        };
        coletor.visit_file(&self.arvore);
        coletor.achados
    }
}

fn atributos(item: &syn::Item) -> &[syn::Attribute] {
    use syn::Item::*;
    match item {
        Const(i) => &i.attrs,
        Enum(i) => &i.attrs,
        ExternCrate(i) => &i.attrs,
        Fn(i) => &i.attrs,
        Impl(i) => &i.attrs,
        Macro(i) => &i.attrs,
        Mod(i) => &i.attrs,
        Static(i) => &i.attrs,
        Struct(i) => &i.attrs,
        Trait(i) => &i.attrs,
        Type(i) => &i.attrs,
        Use(i) => &i.attrs,
        _ => &[],
    }
}

/// `#[test]`, `#[tokio::test]` e parentes.
fn marca_teste(a: &syn::Attribute) -> bool {
    a.path().segments.last().is_some_and(|s| s.ident == "test")
}

/// `#[cfg(test)]` ou `#[cfg(all(test, ...))]`. `not(test)` e `any(test, ...)` também valem fora do
/// teste.
fn so_para_teste(a: &syn::Attribute) -> bool {
    use syn::{punctuated::Punctuated, Meta, Token};
    fn exige_teste(m: &Meta) -> bool {
        match m {
            Meta::List(l) if l.path.is_ident("all") => l
                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                .is_ok_and(|v| v.iter().any(exige_teste)),
            _ => m.path().is_ident("test"),
        }
    }
    a.path().is_ident("cfg") && a.parse_args::<Meta>().is_ok_and(|m| exige_teste(&m))
}

/// Nomes das funções de teste novas ou mudadas no PR, sem o caminho do módulo.
pub fn testes_novos(mudados: &[Mudado]) -> Vec<String> {
    let testes = |lado: &Option<Vec<u8>>| {
        lado.as_deref()
            .and_then(Fonte::ler)
            .map(|f| f.testes())
            .unwrap_or_default()
    };
    let mut novos = BTreeSet::new();
    for m in mudados.iter().filter(|m| m.caminho.ends_with(".rs")) {
        let antes = testes(&m.antes);
        let depois = testes(&m.depois);
        novos.extend(depois.difference(&antes).map(|(nome, _)| nome.clone()));
    }
    novos.into_iter().collect()
}

/// `com`: rodada com o conserto. `sem`: rodada sem ele. `novos`: saída de [`testes_novos`].
pub fn julgar(com: &ResultadoTeste, sem: &ResultadoTeste, novos: &[String]) -> Prova {
    let recusado = |motivo: String| Prova::Recusado { motivo };
    let nao_rodou = |motivo: String| Prova::NaoRodou { motivo };
    if novos.is_empty() {
        return recusado("o conserto não traz teste novo nem mudado".into());
    }
    match com {
        ResultadoTeste::Verde => {}
        ResultadoTeste::Falharam { testes, .. } => {
            return recusado(format!(
                "o teste falha mesmo com o conserto: {}",
                testes.join(", ")
            ))
        }
        ResultadoTeste::Vermelho { motivo } => {
            return nao_rodou(format!("com o conserto, os testes não rodaram: {motivo}"))
        }
        ResultadoTeste::Conflito { .. } => return nao_rodou("o PR está em conflito".into()),
    }
    match sem {
        ResultadoTeste::Verde => recusado(format!(
            "os testes novos passam mesmo sem o conserto, então não pegam o defeito: {}",
            novos.join(", ")
        )),
        ResultadoTeste::Vermelho { motivo } => nao_rodou(format!(
            "sem o conserto, os testes não chegaram a rodar; o teste precisa compilar contra o \
             código de antes: {motivo}"
        )),
        ResultadoTeste::Conflito { .. } => nao_rodou("o PR está em conflito".into()),
        ResultadoTeste::Falharam { testes, .. } => {
            let e_novo = |t: &&String| novos.iter().any(|n| t.rsplit("::").next() == Some(n));
            let provados: Vec<String> = testes.iter().filter(e_novo).cloned().collect();
            if provados.is_empty() {
                return recusado(format!(
                    "sem o conserto só falharam testes que não são novos: {}",
                    testes.join(", ")
                ));
            }
            Prova::Provado { testes: provados }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mudado(caminho: &str, antes: Option<&str>, depois: Option<&str>) -> Mudado {
        let bytes = |t: &str| t.as_bytes().to_vec();
        Mudado {
            caminho: caminho.into(),
            antes: antes.map(bytes),
            depois: depois.map(bytes),
        }
    }

    #[test]
    fn arquivo_de_teste_pela_pasta_ou_pelo_nome() {
        for c in [
            "tests/a.rs",
            "crates/x/testes/dados.json",
            "src/tests.rs",
            "src/a_test.rs",
            "a_testes.rs",
        ] {
            assert!(e_de_teste(c), "{c}");
        }
        for c in [
            "contests/a.rs",
            "src/test.rs",
            "src/testes2.rs",
            "tests.txt",
            "src/lib.rs",
        ] {
            assert!(!e_de_teste(c), "{c}");
        }
    }

    #[test]
    fn teste_embutido_novo_roda_contra_o_codigo_de_antes() {
        let antes = "//! Ação.\n/* é */ pub fn soma(a: i32, b: i32) -> i32 { a - b }\n\
                     #[cfg(test)]\nmod t { fn velho() {} }\n// fim\n";
        let depois = "//! Ação.\n/* é */ pub fn soma(a: i32, b: i32) -> i32 { a + b }\n\
                      /* ã */ #[cfg(test)]\nmod t { fn novo() {} }\n\
                      #[cfg(not(test))]\nfn so_fora() {}\n";
        let volta = voltas(&[mudado("src/soma.rs", Some(antes), Some(depois))]);
        let misto = "//! Ação.\n/* é */ pub fn soma(a: i32, b: i32) -> i32 { a - b }\n\n// fim\n\
                     \n#[cfg(test)]\nmod t { fn novo() {} }\n";
        assert_eq!(volta, [Volta::Misto(misto.into())]);
    }

    #[test]
    fn o_que_nao_e_conserto_fica_e_o_resto_volta() {
        let cargo = || mudado("Cargo.toml", Some("a"), Some("b"));
        let juntos = [
            mudado("docs/guia.txt", Some("a"), Some("b")),
            mudado(".zylos/r.json", None, Some("b")),
            mudado("tests/a.rs", None, Some("b")),
            cargo(),
            mudado("src/novo.rs", None, Some("#[test]\nfn t() {}")),
            mudado("src/lib.rs", Some("fn a() {}"), Some("fn b() {}")),
        ];
        use Volta::{Base, Fica};
        assert_eq!(voltas(&juntos), [Fica, Fica, Fica, Fica, Base, Base]);
        // Sozinho, o conserto era no Cargo.toml.
        assert_eq!(voltas(&[cargo()]), [Base]);
    }

    #[test]
    fn so_conta_teste_que_mudou_e_que_roda() {
        let antes = "#[test]\nfn igual() { a(1); }\n#[test]\nfn mudou() { a(1); }\n";
        let depois = "mod m {\n    #[test]\n    fn igual() {\n        a(1);\n    }\n}\n\
                      #[test]\nfn mudou() { a(2); }\n#[test]\n#[ignore]\nfn pulado() {}\n\
                      #[tokio::test]\nasync fn novo() {}\nfn ajuda() {}\n";
        let novos = testes_novos(&[
            mudado("src/a.rs", Some(antes), Some(depois)),
            mudado("tests/a.txt", None, Some("#[test]\nfn texto() {}")),
        ]);
        assert_eq!(novos, ["mudou", "novo"]);
    }

    #[test]
    fn julga_cada_desfecho() {
        let verde = ResultadoTeste::Verde;
        let nao_compilou = ResultadoTeste::Vermelho {
            motivo: "não compilou".into(),
        };
        let falhou = |teste: &str| ResultadoTeste::Falharam {
            motivo: "saiu com 101".into(),
            testes: vec![teste.into()],
        };
        let novos = ["pega".to_string()];
        let recusado = |com: &ResultadoTeste, sem: &ResultadoTeste, novos: &[String]| {
            matches!(julgar(com, sem, novos), Prova::Recusado { .. })
        };
        let nao_rodou = |com: &ResultadoTeste, sem: &ResultadoTeste| matches!(julgar(com, sem, &novos), Prova::NaoRodou { motivo } if motivo.contains("não compilou"));
        assert_eq!(
            julgar(&verde, &falhou("m::pega"), &novos),
            Prova::Provado {
                testes: vec!["m::pega".into()]
            }
        );
        assert!(recusado(&verde, &verde, &novos), "passa sem o conserto");
        assert!(
            recusado(&verde, &falhou("m::outro"), &novos),
            "falhou outro"
        );
        assert!(
            recusado(&falhou("m::pega"), &verde, &novos),
            "falha com ele"
        );
        assert!(recusado(&verde, &falhou("m::pega"), &[]), "sem teste novo");
        assert!(nao_rodou(&nao_compilou, &verde));
        assert!(nao_rodou(&verde, &nao_compilou));
    }
}
