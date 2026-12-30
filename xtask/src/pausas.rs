//! Pausa de tempo fixo nos testes do app de mesa só com motivo escrito (F39.81).

use syn::visit::{self, Visit};

/// Linhas com `sleep(` fora de laço e sem comentário na própria linha ou na de cima.
fn pausas_sem_motivo(texto: &str) -> syn::Result<Vec<usize>> {
    let mut v = Pausas::default();
    v.visit_file(&syn::parse_file(texto)?);
    let linhas: Vec<&str> = texto.lines().collect();
    let com_motivo = |n: usize| {
        linhas[n - 1].contains("// ") || n > 1 && linhas[n - 2].trim_start().starts_with("// ")
    };
    v.achadas.retain(|n| !com_motivo(*n));
    Ok(v.achadas)
}

#[derive(Default)]
struct Pausas {
    lacos: usize,
    achadas: Vec<usize>,
}

impl Pausas {
    fn no_laco(&mut self, visitar: impl FnOnce(&mut Self)) {
        self.lacos += 1;
        visitar(self);
        self.lacos -= 1;
    }
}

impl<'a> Visit<'a> for Pausas {
    fn visit_expr_loop(&mut self, e: &'a syn::ExprLoop) {
        self.no_laco(|s| visit::visit_expr_loop(s, e));
    }
    fn visit_expr_while(&mut self, e: &'a syn::ExprWhile) {
        self.no_laco(|s| visit::visit_expr_while(s, e));
    }
    fn visit_expr_for_loop(&mut self, e: &'a syn::ExprForLoop) {
        self.no_laco(|s| visit::visit_expr_for_loop(s, e));
    }
    fn visit_expr_call(&mut self, e: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            if let Some(nome) = p.path.segments.last().filter(|n| n.ident == "sleep") {
                if self.lacos == 0 {
                    self.achadas.push(nome.ident.span().start().line);
                }
            }
        }
        visit::visit_expr_call(self, e);
    }
}

#[test]
fn toda_pausa_fora_de_laco_tem_motivo() {
    let pasta = crate::raiz().join("apps/zylos-desktop/e2e/src");
    let mut faltam = Vec::new();
    let mut lidos = 0;
    for entrada in std::fs::read_dir(&pasta).unwrap() {
        let caminho = entrada.unwrap().path();
        assert!(!caminho.is_dir(), "pasta nova: leia também {caminho:?}");
        if caminho.extension().is_some_and(|x| x == "rs") {
            lidos += 1;
            let texto = std::fs::read_to_string(&caminho).unwrap();
            for linha in pausas_sem_motivo(&texto).unwrap() {
                faltam.push(format!("{}:{linha}", caminho.display()));
            }
        }
    }
    assert!(lidos > 0, "nenhum .rs em {pasta:?}");
    assert!(
        faltam.is_empty(),
        "espere a confirmação do sistema num laço, ou escreva o motivo da pausa num comentário: {faltam:#?}"
    );
}

#[test]
fn pausa_sem_motivo_e_achada() {
    for (corpo, linhas) in [
        ("sleep(d);", vec![2]),
        ("tokio::time::sleep(d).await;", vec![2]),
        ("sleep(d); // o Windows avisa depois", vec![]),
        ("// o Windows avisa depois\nsleep(d);", vec![]),
        ("// outra coisa\nabre();\nsleep(d);", vec![4]),
        ("loop { sleep(d); }", vec![]),
        ("while x { if y { sleep(d); } }", vec![]),
        ("for _ in 0..3 { sleep(d); }\nsleep(d);", vec![3]),
        ("let t = \"loop { // \";\nsleep(d);", vec![3]),
    ] {
        let texto = format!("async fn f() {{\n{corpo}\n}}");
        assert_eq!(pausas_sem_motivo(&texto).unwrap(), linhas, "{corpo}");
    }
}
