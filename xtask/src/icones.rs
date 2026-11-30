//! `cargo xtask icones`: subconjunto da fonte Phosphor com os ícones do cockpit (substitui
//! `apps/zylos-cockpit/scripts/build-icons.py`, que usava fontTools).
//!
//! Lê a fonte inteira (`icones/phosphor-src/phosphor.woff2`, Phosphor Icons 2.1.1, MIT) e a
//! lista `icones/lista.txt`, e grava `fonts/phosphor.css` e `fonts/phosphor-subset.woff2`.
//! Tudo em Rust: WOFF2 é aberto com `woff2-patched`, o corte é do `fontcull` (porta do
//! hb-subset da HarfBuzz) e a compressão de volta para WOFF2 é do `ttf2woff2`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use fontcull_skrifa::MetadataProvider;

struct Caminhos {
    fonte: PathBuf,
    css_completo: PathBuf,
    lista: PathBuf,
    css: PathBuf,
    woff2: PathBuf,
}

fn caminhos() -> Caminhos {
    let ck = crate::raiz().join("apps").join("zylos-cockpit");
    let src = ck.join("icones").join("phosphor-src");
    Caminhos {
        fonte: src.join("phosphor.woff2"),
        css_completo: src.join("phosphor-full.css"),
        lista: ck.join("icones").join("lista.txt"),
        css: ck.join("fonts").join("phosphor.css"),
        woff2: ck.join("fonts").join("phosphor-subset.woff2"),
    }
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let conferir = crate::chave(&mut args, "--conferir");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let c = caminhos();
    let gerado = gerar(&c)?;
    if conferir {
        let css = std::fs::read_to_string(&c.css).unwrap_or_default();
        if css != gerado.css {
            bail!(
                "{} está desatualizado: rode `cargo xtask icones`",
                c.css.display()
            );
        }
        let atual = std::fs::read(&c.woff2).unwrap_or_default();
        let faltam = faltando_na_fonte(&atual, &gerado.codigos)?;
        if !faltam.is_empty() {
            bail!(
                "{} não tem os ícones {faltam:?}: rode `cargo xtask icones`",
                c.woff2.display()
            );
        }
        println!(
            "{} ícones, phosphor.css e phosphor-subset.woff2 em dia",
            gerado.codigos.len()
        );
        return Ok(());
    }
    std::fs::write(&c.css, &gerado.css).with_context(|| format!("gravar {}", c.css.display()))?;
    std::fs::write(&c.woff2, &gerado.woff2)
        .with_context(|| format!("gravar {}", c.woff2.display()))?;
    println!(
        "{} ícones, phosphor-subset.woff2 = {} bytes",
        gerado.codigos.len(),
        gerado.woff2.len()
    );
    Ok(())
}

struct Gerado {
    css: String,
    woff2: Vec<u8>,
    codigos: Vec<u32>,
}

fn gerar(c: &Caminhos) -> Result<Gerado> {
    let lista = ler_lista(&c.lista)?;
    let css_completo = std::fs::read_to_string(&c.css_completo)
        .with_context(|| format!("ler {}", c.css_completo.display()))?;
    let regras = regras_do_css(&css_completo);
    let faltam: Vec<_> = lista
        .iter()
        .filter(|n| !regras.contains_key(n.as_str()))
        .collect();
    if !faltam.is_empty() {
        bail!("ícones que não existem no Phosphor: {faltam:?}");
    }
    let codigos: Vec<u32> = lista.iter().map(|n| regras[n.as_str()]).collect();

    let fonte = std::fs::read(&c.fonte).with_context(|| format!("ler {}", c.fonte.display()))?;
    let woff2 = subconjunto(&fonte, &codigos)?;
    let faltam = faltando_na_fonte(&woff2, &codigos)?;
    if !faltam.is_empty() {
        bail!("o subconjunto saiu sem os códigos {faltam:x?}");
    }
    Ok(Gerado {
        css: css(&lista, &regras),
        woff2,
        codigos,
    })
}

/// Corta a fonte (WOFF2 ou TTF) nos códigos pedidos e devolve WOFF2.
pub fn subconjunto(fonte: &[u8], codigos: &[u32]) -> Result<Vec<u8>> {
    let ttf = ttf_de(fonte)?;
    let cortada = fontcull::subset_font_data_unicode(&ttf, codigos, &[])
        .map_err(|e| anyhow::anyhow!("subconjunto: {e:?}"))?;
    ttf2woff2::encode(&cortada, ttf2woff2::BrotliQuality::default())
        .map_err(|e| anyhow::anyhow!("WOFF2: {e:?}"))
}

fn ttf_de(fonte: &[u8]) -> Result<Vec<u8>> {
    if fonte.starts_with(b"wOF2") {
        woff2_patched::convert_woff2_to_ttf(&mut &fonte[..])
            .map_err(|e| anyhow::anyhow!("abrir WOFF2: {e:?}"))
    } else {
        Ok(fonte.to_vec())
    }
}

/// Códigos que a fonte não mapeia para um glifo.
fn faltando_na_fonte(fonte: &[u8], codigos: &[u32]) -> Result<Vec<u32>> {
    if fonte.is_empty() {
        return Ok(codigos.to_vec());
    }
    let ttf = ttf_de(fonte)?;
    let f = fontcull_skrifa::FontRef::new(&ttf).map_err(|e| anyhow::anyhow!("fonte: {e:?}"))?;
    let mapa = f.charmap();
    Ok(codigos
        .iter()
        .copied()
        .filter(|c| mapa.map(*c).is_none_or(|g| g.to_u32() == 0))
        .collect())
}

fn ler_lista(p: &Path) -> Result<Vec<String>> {
    let t = std::fs::read_to_string(p).with_context(|| format!("ler {}", p.display()))?;
    let mut vistos = std::collections::HashSet::new();
    Ok(t.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .flat_map(str::split_whitespace)
        .filter(|n| vistos.insert(n.to_string()))
        .map(str::to_string)
        .collect())
}

/// `.ph.ph-NOME:before { content: "\eXXX"; }` vira NOME -> 0xEXXX.
fn regras_do_css(css: &str) -> BTreeMap<&str, u32> {
    let mut m = BTreeMap::new();
    let mut resto = css;
    while let Some(i) = resto.find(".ph.ph-") {
        resto = &resto[i + 7..];
        let Some(fim_nome) = resto.find(':') else {
            break;
        };
        let nome = &resto[..fim_nome];
        let Some(bloco_fim) = resto.find('}') else {
            break;
        };
        let bloco = &resto[fim_nome..bloco_fim];
        if !nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            continue;
        }
        if let Some(hex) = bloco
            .split("content:")
            .nth(1)
            .and_then(|s| s.trim().strip_prefix("\"\\"))
            .and_then(|s| s.split('"').next())
        {
            if let Ok(c) = u32::from_str_radix(hex, 16) {
                m.insert(nome, c);
            }
        }
    }
    m
}

fn css(lista: &[String], regras: &BTreeMap<&str, u32>) -> String {
    let mut s = String::from(
        "/* Gerado por `cargo xtask icones` (Phosphor Icons, MIT). Não editar à mão. */\n\
@font-face {\n  font-family: \"Phosphor\";\n  src: url(\"/fonts/phosphor-subset.woff2\") format(\"woff2\");\n  \
font-weight: normal;\n  font-style: normal;\n  font-display: swap;\n}\n\
.ph {\n  font-family: \"Phosphor\" !important;\n  font-style: normal;\n  font-weight: normal;\n  \
line-height: 1;\n  text-transform: none;\n  letter-spacing: 0;\n  display: inline-block;\n  \
-webkit-font-smoothing: antialiased;\n}\n",
    );
    for n in lista {
        s.push_str(&format!(
            ".ph-{n}::before {{ content: \"\\{:x}\"; }}\n",
            regras[n.as_str()]
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_regras_do_css() {
        let r = regras_do_css(
            ".ph.ph-robot:before {\n  content: \"\\e762\";\n}\n.ph.ph-x:before { content: \"\\e4f6\"; }",
        );
        assert_eq!(r.get("robot"), Some(&0xe762));
        assert_eq!(r.get("x"), Some(&0xe4f6));
    }

    /// Os arquivos servidos em `fonts/` batem com a lista e com a fonte de origem.
    #[test]
    fn fonts_do_cockpit_em_dia() {
        let c = caminhos();
        let g = gerar(&c).unwrap();
        let css = std::fs::read_to_string(&c.css).unwrap();
        assert_eq!(
            css, g.css,
            "phosphor.css desatualizado: rode `cargo xtask icones`"
        );
        let servida = std::fs::read(&c.woff2).unwrap();
        assert!(faltando_na_fonte(&servida, &g.codigos).unwrap().is_empty());
        assert!(
            servida.len() < 20_000,
            "subconjunto grande: {}",
            servida.len()
        );
    }

    /// Todo `ph-NOME` escrito no código do cockpit está na lista.
    #[test]
    fn icones_do_codigo_estao_na_lista() {
        let c = caminhos();
        let lista = ler_lista(&c.lista).unwrap();
        let ck = crate::raiz().join("apps").join("zylos-cockpit");
        let mut arquivos = vec![ck.join("index.html")];
        juntar_rs(&ck.join("src"), &mut arquivos);
        let mut faltam = Vec::new();
        for a in arquivos {
            let t = std::fs::read_to_string(&a).unwrap_or_default();
            for (i, _) in t.match_indices("ph ph-") {
                let nome: String = t[i + 6..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                    .collect();
                if !nome.is_empty() && !lista.contains(&nome) {
                    faltam.push(format!("{nome} ({})", a.display()));
                }
            }
        }
        assert!(faltam.is_empty(), "ícones fora de lista.txt: {faltam:?}");
    }

    fn juntar_rs(p: &Path, saida: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(p).unwrap().flatten() {
            let q = e.path();
            if q.is_dir() {
                juntar_rs(&q, saida);
            } else if q.extension().is_some_and(|x| x == "rs") {
                saida.push(q);
            }
        }
    }
}
