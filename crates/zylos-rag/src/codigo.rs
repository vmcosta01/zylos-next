//! Código cortado por função e classe (F74.5), com o tree-sitter do `zylos-grafo-codigo`.

use std::ops::Range;

use zylos_grafo_codigo::partes::Arvore;
use zylos_grafo_codigo::Linguagem;

use crate::regras::{partir_linhas, Medir};

/// Até onde descer (classe, método, laço…); mais fundo que isso, corta por linhas.
const NIVEIS: usize = 8;

/// A linguagem pelo nome do arquivo (`a/b.rs`) ou da cerca (`rust`, `py`).
pub fn linguagem(nome: &str) -> Option<Linguagem> {
    let nome = nome.to_lowercase();
    let ext = nome.rsplit('.').next().unwrap_or_default();
    Linguagem::da_extensao(match ext {
        "rust" => "rs",
        "python" => "py",
        "typescript" => "ts",
        "javascript" => "js",
        "golang" => "go",
        "csharp" | "c#" => "cs",
        "kotlin" => "kt",
        e => e,
    })
}

/// Corta a fonte em pedaços de até `max`. O pedaço que sai do meio de uma classe ou função
/// começa com a assinatura dela. `None` = não parece código desta linguagem.
pub fn partir_fonte(l: Linguagem, texto: &str, max: usize, medir: Medir) -> Option<Vec<String>> {
    let arvore = Arvore::ler(l, texto)?;
    let mut p = Partidor {
        reticencias: if l == Linguagem::Python {
            "# …"
        } else {
            "// …"
        },
        arvore,
        texto,
        max,
        medir,
        out: Vec::new(),
    };
    p.juntar(p.arvore.topo(), "", 0);
    // Uma chave de fecho sozinha não ajuda ninguém a achar nada.
    p.out.retain(|t| t.contains(char::is_alphanumeric));
    Some(p.out)
}

struct Partidor<'a> {
    arvore: Arvore<'a>,
    texto: &'a str,
    max: usize,
    medir: Medir<'a>,
    reticencias: &'static str,
    out: Vec<String>,
}

impl Partidor<'_> {
    /// Junta fatias vizinhas até `max`; a que não cabe sozinha é aberta. `topo` = a assinatura
    /// do dono, que entra nos grupos que não começam nele.
    fn juntar(&mut self, fatias: Vec<Range<usize>>, topo: &str, nivel: usize) {
        let espaco = self.max.saturating_sub((self.medir)(topo));
        let mut grupo: Option<Range<usize>> = None;
        let mut soma = 0;
        for (i, f) in fatias.into_iter().enumerate() {
            let medida = (self.medir)(&self.texto[f.clone()]);
            // O primeiro grupo já traz a assinatura no próprio texto.
            let topo_dele = if i == 0 { "" } else { topo };
            if medida > espaco {
                if let Some(g) = grupo.take() {
                    self.fechar(g, topo);
                }
                soma = 0;
                self.abrir(f, topo_dele, nivel);
                continue;
            }
            match &mut grupo {
                Some(g) if soma + medida <= espaco => {
                    g.end = f.end;
                    soma += medida;
                }
                _ => {
                    if let Some(g) = grupo.replace(f) {
                        self.fechar(g, topo);
                    }
                    soma = medida;
                }
            }
        }
        if let Some(g) = grupo {
            self.fechar(g, topo);
        }
    }

    fn fechar(&mut self, g: Range<usize>, topo: &str) {
        let t = &self.texto[g];
        let dono = topo.lines().rev().nth(1).unwrap_or_default().trim();
        let topo = if !dono.is_empty() && t.contains(dono) {
            ""
        } else {
            topo
        };
        self.por_linhas(t, topo);
    }

    fn abrir(&mut self, f: Range<usize>, topo: &str, nivel: usize) {
        let miolo = (nivel < NIVEIS).then(|| self.arvore.dentro(&f)).flatten();
        let Some(m) = miolo else {
            return self.por_linhas(&self.texto[f], topo);
        };
        let max = self.max / 4;
        let linhas = partir_linhas(m.assinatura, max, self.medir);
        let assinatura = linhas.first().map_or("", |l| l.trim_end());
        // Guarda também o dono do dono (a classe do método), se for curto.
        let de_fora = topo.trim_end().trim_end_matches(self.reticencias);
        let mut novo = format!("{de_fora}{assinatura}\n{}\n", self.reticencias);
        if (self.medir)(&novo) > self.max / 3 {
            novo = format!("{assinatura}\n{}\n", self.reticencias);
        }
        self.juntar(m.fatias, &novo, nivel + 1);
    }

    fn por_linhas(&mut self, t: &str, topo: &str) {
        if (self.medir)(&format!("{topo}{t}")) <= self.max {
            self.out.push(format!("{topo}{t}"));
            return;
        }
        let espaco = self.max.saturating_sub((self.medir)(topo) + 2).max(1);
        for p in partir_linhas(t, espaco, self.medir) {
            self.out.push(format!("{topo}{p}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn medir(t: &str) -> usize {
        t.chars().count()
    }

    fn confere(l: Linguagem, t: &str, max: usize) -> Vec<String> {
        let ps = partir_fonte(l, t, max, &medir).unwrap();
        for p in &ps {
            assert!(medir(p) <= max, "{} > {max}:\n{p}", medir(p));
        }
        for linha in t.lines().filter(|l| l.contains(char::is_alphanumeric)) {
            assert!(ps.iter().any(|p| p.contains(linha)), "sumiu: {linha}");
        }
        ps
    }

    #[test]
    fn funcao_inteira_e_assinatura_do_impl() {
        let fs: Vec<String> = (0..12)
            .map(|i| format!("    /// Ação {i}.\n    fn f{i}(&self) -> usize {{\n        let x = {i};\n        x + 1\n    }}\n"))
            .collect();
        let t = format!("use a::b;\n\nimpl Coisa {{\n{}}}\n", fs.join("\n"));
        let ps = confere(Linguagem::Rust, &t, 260);
        assert!(ps.len() > 3);
        assert!(fs
            .iter()
            .all(|f| ps.iter().any(|p| p.contains(f.trim_end()))));
        assert!(ps
            .iter()
            .filter(|p| p.contains("fn f"))
            .all(|p| p.contains("impl Coisa {")));
        assert!(ps[2].starts_with("impl Coisa {\n// …\n"), "{}", ps[2]);
    }

    #[test]
    fn metodo_gigante_leva_classe_e_metodo() {
        let corpo: String = (0..40).map(|i| format!("        soma += {i}\n")).collect();
        let t = format!("class Conta:\n    def tudo(self):\n{corpo}        return soma\n");
        let ps = confere(Linguagem::Python, &t, 200);
        let ultimo = ps.last().unwrap();
        assert!(
            ultimo.starts_with("class Conta:\ndef tudo(self):\n# …\n"),
            "{ultimo}"
        );
    }

    #[test]
    fn linha_enorme_e_nao_codigo() {
        let t = format!(
            "const A: &str = \"{}\";\nfn b() {{}}\n",
            "palavra ".repeat(80)
        );
        let ps = partir_fonte(Linguagem::Rust, &t, 100, &medir).unwrap();
        assert!(ps.iter().all(|p| medir(p) <= 100));
        assert!(
            partir_fonte(Linguagem::Rust, "isto não é (código }{ nenhum", 100, &medir).is_none()
        );
        assert_eq!(linguagem("src/A.RS"), Some(Linguagem::Rust));
        assert_eq!(linguagem("python"), Some(Linguagem::Python));
        assert_eq!(linguagem("texto"), None);
    }
}
