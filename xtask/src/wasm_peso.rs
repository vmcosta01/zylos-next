//! `cargo xtask wasm-peso <arquivo.wasm>`: quanto cada crate pesa no `.wasm` (substitui
//! `scripts/wasm-size.mjs`).
//!
//! Soma o corpo de cada função (seção Code) e agrupa pelo crate dono, que sai do nome da
//! função na seção `name` (símbolos Rust v0 ou legados, desmontados com `rustc-demangle`).
//! Só lê o arquivo.

use std::collections::HashMap;

use anyhow::{bail, Context, Result};
use wasmparser::{KnownCustom, Name, Parser, Payload};

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let top = crate::opcao(&mut args, "--top")?
        .map(|t| t.parse::<usize>())
        .transpose()
        .context("--top precisa de um número")?
        .unwrap_or(25);
    let [arq] = args.as_slice() else {
        bail!("uso: cargo xtask wasm-peso <arquivo.wasm> [--top N]");
    };
    let bytes = std::fs::read(arq).with_context(|| format!("ler {arq}"))?;
    let r = medir(&bytes)?;
    let secoes: Vec<String> = r.secoes.iter().map(|(n, b)| format!("{n}:{b}")).collect();
    println!(
        "total {} bytes; seções (nome:bytes): {}",
        bytes.len(),
        secoes.join(" ")
    );
    println!("funções com corpo: {} | com nome: {}", r.corpos, r.com_nome);
    println!("código total: {}", r.codigo_total);
    for g in r.grupos.iter().take(top) {
        let pct = if r.codigo_total == 0 {
            0.0
        } else {
            100.0 * g.bytes as f64 / r.codigo_total as f64
        };
        println!("{:>8} {:>5.1}% {:>5} {}", g.bytes, pct, g.funcoes, g.crate_);
    }
    Ok(())
}

#[derive(Debug)]
pub struct Grupo {
    pub crate_: String,
    pub bytes: u64,
    pub funcoes: u64,
}

#[derive(Debug)]
pub struct Relatorio {
    /// Tamanho de cada seção, na ordem do arquivo (seções repetidas somadas).
    pub secoes: Vec<(String, u64)>,
    pub corpos: usize,
    pub com_nome: usize,
    pub codigo_total: u64,
    /// Do mais pesado para o mais leve.
    pub grupos: Vec<Grupo>,
}

pub fn medir(bytes: &[u8]) -> Result<Relatorio> {
    let mut secoes: Vec<(String, u64)> = Vec::new();
    let mut soma = |nome: String, tam: usize| match secoes.iter_mut().find(|(n, _)| *n == nome) {
        Some((_, b)) => *b += tam as u64,
        None => secoes.push((nome, tam as u64)),
    };
    let mut importadas = 0u32;
    let mut corpos: Vec<u64> = Vec::new();
    let mut nomes: HashMap<u32, String> = HashMap::new();

    for p in Parser::new(0).parse_all(bytes) {
        let p = p.context("wasm inválido")?;
        if let Some((id, faixa)) = p.as_section() {
            let nome = match &p {
                Payload::CustomSection(c) => format!("custom:{}", c.name()),
                _ => nome_secao(id).to_string(),
            };
            soma(nome, faixa.len());
        }
        match p {
            Payload::ImportSection(s) => {
                for imp in s {
                    if matches!(imp?.ty, wasmparser::TypeRef::Func(_)) {
                        importadas += 1;
                    }
                }
            }
            Payload::CodeSectionEntry(corpo) => {
                corpos.push(corpo.range().len() as u64);
            }
            Payload::CustomSection(c) => {
                if let KnownCustom::Name(leitor) = c.as_known() {
                    for sub in leitor {
                        let Ok(Name::Function(mapa)) = sub else {
                            continue;
                        };
                        for n in mapa.into_iter().flatten() {
                            nomes.insert(n.index, n.name.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let mut grupos: HashMap<String, (u64, u64)> = HashMap::new();
    let mut com_nome = 0;
    for (i, tam) in corpos.iter().enumerate() {
        let nome = nomes.get(&(importadas + i as u32));
        com_nome += usize::from(nome.is_some());
        let g = grupos
            .entry(crate_dono(nome.map(String::as_str)))
            .or_default();
        g.0 += tam;
        g.1 += 1;
    }
    let mut grupos: Vec<Grupo> = grupos
        .into_iter()
        .map(|(crate_, (bytes, funcoes))| Grupo {
            crate_,
            bytes,
            funcoes,
        })
        .collect();
    grupos.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.crate_.cmp(&b.crate_)));
    Ok(Relatorio {
        secoes,
        corpos: corpos.len(),
        com_nome,
        codigo_total: corpos.iter().sum(),
        grupos,
    })
}

fn nome_secao(id: u8) -> &'static str {
    match id {
        1 => "type",
        2 => "import",
        3 => "function",
        4 => "table",
        5 => "memory",
        6 => "global",
        7 => "export",
        8 => "start",
        9 => "element",
        10 => "code",
        11 => "data",
        12 => "datacount",
        13 => "tag",
        _ => "outra",
    }
}

/// Crate dono de uma função pelo nome: o primeiro segmento do caminho desmontado.
/// `<T as serde::Serialize>::f` conta para quem implementa (`T`), como o script antigo.
pub fn crate_dono(nome: Option<&str>) -> String {
    let Some(nome) = nome else {
        return "(sem nome)".into();
    };
    let desmontado = format!("{:#}", rustc_demangle::demangle(nome));
    let s = desmontado.trim_start_matches(['<', '&', '*', '(', '[', ' ']);
    let s = s.strip_prefix("mut ").unwrap_or(s);
    let s = s.strip_prefix("dyn ").unwrap_or(s);
    let fim = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$' || c == '.'))
        .unwrap_or(s.len());
    let seg = &s[..fim];
    if !seg.is_empty() && s[fim..].starts_with("::") {
        return seg.to_string();
    }
    // `<impl str>::f` e afins: o primeiro `C<hash>_<len><crate>` do símbolo v0 é o dono.
    if let Some(c) = nome.strip_prefix("_R").and_then(crate_v0) {
        return c;
    }
    // Nome sem caminho (função do C, do wasm-bindgen ou da libc).
    nome.chars().take(24).collect()
}

fn crate_v0(s: &str) -> Option<String> {
    let b = s.as_bytes();
    for i in 0..b.len() {
        if b[i] != b'C' {
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && b[j].is_ascii_alphanumeric() {
            j += 1;
        }
        if j >= b.len() || b[j] != b'_' {
            continue;
        }
        let k = j + 1;
        let mut m = k;
        while m < b.len() && b[m].is_ascii_digit() {
            m += 1;
        }
        let Ok(n) = s[k..m].parse::<usize>() else {
            continue;
        };
        if let Some(nome) = s.get(m..m + n) {
            if nome.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
                return Some(nome.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_pelo_nome() {
        assert_eq!(
            crate_dono(Some("_ZN4core3fmt5write17h0123456789abcdefE")),
            "core"
        );
        assert_eq!(
            crate_dono(Some("_RNvNtCs9M3CYKOsYCF_10leptos_dom1m6render")),
            "leptos_dom"
        );
        assert_eq!(
            crate_dono(Some("<zylos_cockpit::App as leptos::IntoView>::into_view")),
            "zylos_cockpit"
        );
        assert_eq!(
            crate_dono(Some("_RNvMs3_NtCsjGPLWqvjYkG_5alloc3stre12to_uppercase")),
            "alloc"
        );
        assert_eq!(crate_dono(Some("memcpy")), "memcpy");
        assert_eq!(crate_dono(None), "(sem nome)");
    }

    /// Um módulo mínimo escrito à mão: 1 import de função, 2 corpos, seção `name`.
    #[test]
    fn mede_modulo_pequeno() {
        let mut w = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
        let secao = |w: &mut Vec<u8>, id: u8, corpo: &[u8]| {
            w.push(id);
            w.push(corpo.len() as u8);
            w.extend_from_slice(corpo);
        };
        secao(&mut w, 1, &[0x01, 0x60, 0x00, 0x00]); // tipo () -> ()
        secao(&mut w, 2, &[0x01, 0x01, b'm', 0x01, b'f', 0x00, 0x00]); // import m.f
        secao(&mut w, 3, &[0x02, 0x00, 0x00]); // 2 funções
                                               // corpos: (0 locais, nop, end) e (0 locais, nop, nop, end)
        secao(
            &mut w,
            10,
            &[0x02, 0x03, 0x00, 0x01, 0x0b, 0x04, 0x00, 0x01, 0x01, 0x0b],
        );
        let mut nome = vec![0x04, b'n', b'a', b'm', b'e', 0x01];
        let a = b"_ZN5alpha1f17h0000000000000000E";
        let b = b"_ZN4beta1g17h0000000000000000E";
        let mut mapa = vec![0x02, 0x01, a.len() as u8];
        mapa.extend_from_slice(a);
        mapa.extend_from_slice(&[0x02, b.len() as u8]);
        mapa.extend_from_slice(b);
        nome.push(mapa.len() as u8);
        nome.extend_from_slice(&mapa);
        secao(&mut w, 0, &nome);

        let r = medir(&w).unwrap();
        assert_eq!(r.corpos, 2);
        assert_eq!(r.com_nome, 2);
        assert_eq!(r.codigo_total, 3 + 4);
        assert_eq!(r.grupos[0].crate_, "beta");
        assert_eq!(r.grupos[0].bytes, 4);
        assert_eq!(r.grupos[1].crate_, "alpha");
        assert!(r.secoes.iter().any(|(n, _)| n == "custom:name"));
    }
}
