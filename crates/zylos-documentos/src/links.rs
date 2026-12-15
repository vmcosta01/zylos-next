//! Links relativos quebrados em markdown (F45.5): o `cargo xtask links` do repositório e o
//! `zylos-cli documentos links` de qualquer pasta (projeto ICM) usam a mesma checagem.

use std::path::Path;

use crate::catalogo::arquivos_md;

/// Tira blocos de código (``` e ~~~) e código inline: link dentro de exemplo não é link.
pub fn sem_codigo(md: &str) -> String {
    let mut saida = String::with_capacity(md.len());
    // Cerca aberta: o caractere e o tamanho. Fecha com uma linha só da mesma cerca, de
    // tamanho igual ou maior (CommonMark), então ```` aceita ``` dentro.
    let mut cerca: Option<(char, usize)> = None;
    for linha in md.lines() {
        let t = linha.trim_start();
        let corrida = |c: char| t.chars().take_while(|&x| x == c).count();
        if let Some((c, n)) = cerca {
            if corrida(c) >= n && t.trim_start_matches(c).trim().is_empty() {
                cerca = None;
            }
            saida.push('\n');
            continue;
        }
        if let Some(c) = ['`', '~'].into_iter().find(|&c| corrida(c) >= 3) {
            cerca = Some((c, corrida(c)));
            saida.push('\n');
            continue;
        }
        let mut dentro = false;
        for ch in linha.chars() {
            if ch == '`' {
                dentro = !dentro;
            } else if !dentro {
                saida.push(ch);
            }
        }
        saida.push('\n');
    }
    saida
}

/// Destinos dos links `[texto](destino)` e `[ref]: destino` de um markdown.
pub fn destinos(md: &str) -> Vec<String> {
    let texto = sem_codigo(md);
    let mut v = Vec::new();
    let b = texto.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b']' && b[i + 1] == b'(' {
            let ini = i + 2;
            let mut fim = ini;
            let mut nivel = 0usize;
            while fim < b.len() && b[fim] != b'\n' {
                match b[fim] {
                    b'(' => nivel += 1,
                    b')' if nivel == 0 => break,
                    b')' => nivel -= 1,
                    _ => {}
                }
                fim += 1;
            }
            if fim < b.len() && b[fim] == b')' {
                let bruto = texto[ini..fim].trim();
                // `[x](destino "título")`
                let dest = bruto.split_whitespace().next().unwrap_or("");
                let dest = dest.trim_start_matches('<').trim_end_matches('>');
                if !dest.is_empty() {
                    v.push(dest.to_string());
                }
            }
            i = fim.max(i + 1);
            continue;
        }
        i += 1;
    }
    for linha in texto.lines() {
        let t = linha.trim_start();
        if let Some(resto) = t.strip_prefix('[') {
            if let Some((rotulo, depois)) = resto.split_once("]:") {
                if !rotulo.is_empty() && !rotulo.starts_with('^') {
                    if let Some(d) = depois.split_whitespace().next() {
                        v.push(d.trim_start_matches('<').trim_end_matches('>').to_string());
                    }
                }
            }
        }
    }
    v
}

pub fn externo(d: &str) -> bool {
    let d = d.to_ascii_lowercase();
    d.starts_with('#')
        || d.contains("://")
        || d.starts_with("mailto:")
        || d.starts_with("tel:")
        || d.starts_with("data:")
}

/// Decodifica `%XX` (espaços e acentos em nomes de arquivo).
pub fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Um link relativo que não leva a lugar nenhum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quebrado {
    pub arquivo: String,
    pub destino: String,
}

/// Links relativos quebrados em todos os `.md` do repositório.
pub fn quebrados(raiz: &Path) -> Vec<Quebrado> {
    let mut v = Vec::new();
    for rel in arquivos_md(raiz) {
        let caminho = raiz.join(&rel);
        let Ok(md) = std::fs::read_to_string(&caminho) else {
            continue;
        };
        let pasta = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
        for d in destinos(&md) {
            if externo(&d) {
                continue;
            }
            let sem_ancora = d.split(['#', '?']).next().unwrap_or("");
            if sem_ancora.is_empty() {
                continue;
            }
            let alvo = decodificar(sem_ancora);
            let alvo = if let Some(abs) = alvo.strip_prefix('/') {
                raiz.join(abs)
            } else {
                pasta.join(alvo)
            };
            if !alvo.exists() {
                v.push(Quebrado {
                    arquivo: rel.clone(),
                    destino: d,
                });
            }
        }
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_links_inline_e_de_referencia() {
        let md = "Veja [a](PRD.md) e [b](docs/x.md#sec \"t\").\n\n[ref]: ../y.md\n";
        assert_eq!(destinos(md), vec!["PRD.md", "docs/x.md#sec", "../y.md"]);
    }

    #[test]
    fn ignora_codigo() {
        let md = "```\n[a](nao.md)\n```\nTexto `[b](nem.md)` e [c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn cerca_com_linguagem_e_cerca_longa() {
        let md = "```rust\n[a](nao.md)\n```\n````md\n```\n[b](nem.md)\n```\n````\n[c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn parenteses_no_destino() {
        assert_eq!(destinos("[a](x_(1).md)"), vec!["x_(1).md"]);
    }

    #[test]
    fn externos_ficam_de_fora() {
        assert!(externo("https://x.y"));
        assert!(externo("#sec"));
        assert!(externo("mailto:a@b"));
        assert!(!externo("docs/a.md"));
    }

    #[test]
    fn detecta_link_quebrado() {
        let d = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            d.path().join("a.md"),
            "[ok](b.md) [ruim](nada.md) [x](b.md#s)",
        )
        .expect("a");
        std::fs::write(d.path().join("b.md"), "# B").expect("b");
        let q = quebrados(d.path());
        assert_eq!(
            q,
            vec![Quebrado {
                arquivo: "a.md".into(),
                destino: "nada.md".into()
            }]
        );
    }
}
