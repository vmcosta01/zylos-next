//! Fatias de um arquivo de código que seguem a árvore sintática (F74.5): o corte dos documentos
//! usa para não partir uma função no meio.

use std::ops::Range;

use tree_sitter::{Language, Node, Parser, Tree};

use crate::Linguagem;

/// A árvore e o texto juntos, para descer nela sem ler o arquivo de novo.
pub struct Arvore<'a> {
    arvore: Tree,
    texto: &'a str,
}

/// O miolo de uma fatia grande demais.
pub struct Miolo<'a> {
    /// A linha de assinatura do dono (`impl X {`, `def f():`).
    pub assinatura: &'a str,
    /// Cabeçalho, itens e fecho; juntos são a fatia inteira.
    pub fatias: Vec<Range<usize>>,
}

impl<'a> Arvore<'a> {
    /// `None` quando a gramática falha ou metade do arquivo não é dela.
    pub fn ler(l: Linguagem, texto: &'a str) -> Option<Self> {
        let lingua: Language = match l {
            Linguagem::Rust => tree_sitter_rust::LANGUAGE.into(),
            Linguagem::Python => tree_sitter_python::LANGUAGE.into(),
            Linguagem::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Linguagem::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Linguagem::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Linguagem::Go => tree_sitter_go::LANGUAGE.into(),
            Linguagem::Java => tree_sitter_java::LANGUAGE.into(),
            Linguagem::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
            Linguagem::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
            Linguagem::Php => tree_sitter_php::LANGUAGE_PHP.into(),
        };
        let mut parser = Parser::new();
        parser.set_language(&lingua).ok()?;
        let arvore = parser.parse(texto, None)?;
        let raiz = arvore.root_node();
        let topo = filhos(raiz);
        let errados = topo.iter().filter(|n| n.has_error()).count();
        if raiz.is_error() || topo.is_empty() || errados * 2 > topo.len() {
            return None;
        }
        Some(Arvore { arvore, texto })
    }

    /// Uma fatia por item do arquivo; juntas são o texto inteiro.
    pub fn topo(&self) -> Vec<Range<usize>> {
        self.fatiar(&filhos(self.arvore.root_node()), &(0..self.texto.len()))
    }

    /// Abre a `faixa` (uma fatia de [`Arvore::topo`] ou de outro miolo). `None` quando não há o
    /// que abrir.
    pub fn dentro(&self, faixa: &Range<usize>) -> Option<Miolo<'a>> {
        let trecho = self.texto.get(faixa.clone())?;
        let ini = faixa.start + (trecho.len() - trecho.trim_start().len());
        let fim = ini + trecho.trim().len();
        let mut no = self
            .arvore
            .root_node()
            .descendant_for_byte_range(ini, fim)?;
        // Com comentário ou atributo colado na frente, o menor nó que cobre a faixa é o de fora.
        if no.start_byte() < ini || no.end_byte() > fim || filhos(no).iter().any(|n| cola(*n)) {
            no = maior(no, faixa)?;
        }
        let mut dono = no;
        for _ in 0..64 {
            let corpo = no.child_by_field_name("body");
            if let Some(corpo) = corpo {
                (dono, no) = (no, corpo);
            }
            let itens = filhos(no);
            let fatias = self.fatiar(&itens, faixa);
            // Fora de um corpo, só vale abrir uma lista espalhada por várias linhas.
            let linha = |n: &Node| n.start_position().row;
            let espalhada = itens.first().map(linha) != itens.last().map(linha);
            if fatias.len() > 1 && (corpo.is_some() || espalhada) {
                let linha = self.texto.get(dono.start_byte()..)?.lines().next()?;
                return Some(Miolo {
                    assinatura: linha.trim_end(),
                    fatias,
                });
            }
            no = maior(no, faixa)?;
        }
        None
    }

    /// Uma fatia começa na linha de cada nó, salvo o que vem colado: comentário e atributo ficam
    /// com o item seguinte; o que está na mesma linha fica com o anterior.
    fn fatiar(&self, nos: &[Node], faixa: &Range<usize>) -> Vec<Range<usize>> {
        let mut cortes = vec![faixa.start];
        let mut por = |p: usize| {
            if p > *cortes.last().unwrap_or(&0) && p < faixa.end {
                cortes.push(p);
            }
        };
        for (i, n) in nos.iter().enumerate() {
            let antes = i.checked_sub(1).and_then(|k| nos.get(k));
            let solto = antes.is_none_or(|a| {
                let na_linha =
                    a.end_position().row == n.start_position().row && a.end_position().column > 0;
                !na_linha && !cola(*a)
            });
            if solto {
                let ate = &self.texto[..n.start_byte()];
                por(ate.rfind('\n').map_or(0, |p| p + 1));
            }
        }
        if let Some(n) = nos.last() {
            let resto = &self.texto[n.end_byte()..];
            por(n.end_byte() + resto.find('\n').map_or(resto.len(), |p| p + 1));
        }
        cortes.push(faixa.end);
        cortes.windows(2).map(|p| p[0]..p[1]).collect()
    }
}

fn filhos<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    n.named_children(&mut n.walk()).collect()
}

/// Fica com o item que vem depois.
fn cola(n: Node) -> bool {
    let k = n.kind();
    k.contains("comment") || matches!(k, "attribute_item" | "decorator")
}

fn maior<'t>(n: Node<'t>, faixa: &Range<usize>) -> Option<Node<'t>> {
    let cabe = |n: &Node| n.start_byte() >= faixa.start && n.end_byte() <= faixa.end;
    let nos = filhos(n).into_iter().filter(cabe);
    nos.max_by_key(|n| n.end_byte() - n.start_byte())
}

#[cfg(test)]
mod testes {
    use super::*;

    const RUST: &str = "use a::b;\n\n/// Conta coisas: ação.\n#[derive(Debug)]\nstruct A;\n\nimpl A {\n    // primeiro\n    fn um(&self) -> u8 { // nota\n        let x = 1;\n        x\n    }\n\n    fn dois() {}\n}\n// fim\n";

    #[test]
    fn topo_cola_comentario_e_atributo() {
        let a = Arvore::ler(Linguagem::Rust, RUST).unwrap();
        let ts: Vec<&str> = a.topo().into_iter().map(|r| &RUST[r]).collect();
        assert_eq!(ts.concat(), RUST);
        assert_eq!(ts.len(), 4);
        assert!(ts[1].starts_with("/// Conta") && ts[1].contains("struct A;"));
    }

    #[test]
    fn dentro_abre_impl_e_depois_a_funcao() {
        let a = Arvore::ler(Linguagem::Rust, RUST).unwrap();
        let imp = a.topo()[2].clone();
        let m = a.dentro(&imp).unwrap();
        assert_eq!(m.assinatura, "impl A {");
        let ts: Vec<&str> = m.fatias.iter().map(|r| &RUST[r.clone()]).collect();
        assert_eq!(ts.concat(), RUST[imp]);
        assert_eq!(ts[0], "impl A {\n");
        assert!(ts[1].starts_with("    // primeiro\n    fn um"));
        assert!(ts[2].contains("fn dois") && ts[3].starts_with('}'));
        let f = a.dentro(&m.fatias[1]).unwrap();
        assert_eq!(f.assinatura, "fn um(&self) -> u8 { // nota");
        // Uma linha só: não há o que abrir.
        assert!(a.dentro(&m.fatias[2]).is_none());
    }

    #[test]
    fn python_com_decorador() {
        let t = "import x\n\n@app.get(\"/\")\nclass Foo:\n    \"\"\"Doc.\"\"\"\n    def um(self):\n        return 1\n\n    @prop\n    def dois(self):\n        return 2\n";
        let a = Arvore::ler(Linguagem::Python, t).unwrap();
        let topo = a.topo();
        assert_eq!(topo.len(), 2);
        let m = a.dentro(&topo[1]).unwrap();
        assert_eq!(m.assinatura, "class Foo:");
        let ts: Vec<&str> = m.fatias.iter().map(|r| &t[r.clone()]).collect();
        assert_eq!(ts.concat(), t[topo[1].clone()]);
        assert!(ts.iter().any(|x| x.starts_with("    @prop\n    def dois")));
    }

    #[test]
    fn texto_que_nao_e_codigo() {
        assert!(Arvore::ler(Linguagem::Rust, "isto não é (código }{ nenhum").is_none());
        assert!(Arvore::ler(Linguagem::Go, "").is_none());
    }
}
