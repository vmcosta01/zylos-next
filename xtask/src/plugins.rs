//! `cargo xtask plugins [--conferir]`: compila os plugins de skill de exemplo
//! (`crates/zylos-sandbox/plugins/*`) e grava o componente em
//! `crates/zylos-sandbox/tests/plugins/<nome>.wasm`. Também compila os mods de exemplo (F41,
//! `crates/zylos-mods/exemplos/*`) para `crates/zylos-mods/tests/mods/<nome>.wasm`.
//!
//! O plugin é compilado para `wasm32-unknown-unknown` e vira componente aqui, com o
//! `wit-component`. Assim ele não importa nada de WASI (nem `wasi:cli/exit`): o único mundo que
//! enxerga é o `zylos:skill/host`, e não depende da versão de WASI do toolchain.

use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::{chave, raiz};

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let conferir = chave(&mut args, "--conferir");
    let so = valor(&mut args, "--so")?;
    let saida = valor(&mut args, "--saida")?;
    let mut desatualizados = Vec::new();
    for (base, destino, prefixo) in [
        (
            "crates/zylos-sandbox/plugins",
            "crates/zylos-sandbox/tests/plugins",
            "zylos_plugin_",
        ),
        (
            "crates/zylos-mods/exemplos",
            "crates/zylos-mods/tests/mods",
            "zylos_mod_",
        ),
    ] {
        compilar_pasta(
            base,
            destino,
            prefixo,
            conferir,
            so.as_deref(),
            saida.as_deref(),
            &mut desatualizados,
        )?;
    }
    if !desatualizados.is_empty() {
        bail!(
            "plugins desatualizados (rode `cargo xtask plugins`): {}",
            desatualizados.join(", ")
        );
    }
    Ok(())
}

/// Tira `--nome valor` de `args` e devolve o valor.
fn valor(args: &mut Vec<String>, nome: &str) -> Result<Option<String>> {
    let Some(i) = args.iter().position(|a| a == nome) else {
        return Ok(None);
    };
    if i + 1 >= args.len() {
        bail!("{nome} precisa de um valor");
    }
    Ok(args.drain(i..i + 2).nth(1))
}

fn compilar_pasta(
    base: &str,
    destino: &str,
    prefixo: &str,
    conferir: bool,
    so: Option<&str>,
    saida: Option<&str>,
    desatualizados: &mut Vec<String>,
) -> Result<()> {
    let base = raiz().join(base);
    let destino = match saida {
        Some(s) => std::path::PathBuf::from(s),
        None => raiz().join(destino),
    };
    std::fs::create_dir_all(&destino)?;
    let alvo_build = raiz().join("target/plugins");
    let mut pastas: Vec<_> = std::fs::read_dir(&base)
        .with_context(|| format!("lendo {}", base.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("Cargo.toml").exists())
        .collect();
    pastas.sort_by_key(|e| e.file_name());
    for p in pastas {
        let nome = p.file_name().to_string_lossy().to_string();
        if so.is_some_and(|so| so != nome) {
            continue;
        }
        let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .args([
                "build",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "--manifest-path",
            ])
            .arg(p.path().join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", &alvo_build)
            // Para valer o `.cargo/config.toml` de cada plugin.
            .current_dir(p.path())
            .status()
            .context("rodando cargo build do plugin")?;
        if !status.success() {
            bail!("o plugin {nome} não compilou (precisa de `rustup target add wasm32-unknown-unknown`)");
        }
        let modulo_nome = format!("{prefixo}{}.wasm", nome.replace('-', "_"));
        let modulo = std::fs::read(
            alvo_build
                .join("wasm32-unknown-unknown/release")
                .join(&modulo_nome),
        )
        .with_context(|| format!("lendo {modulo_nome}"))?;
        let componente = wit_component::ComponentEncoder::default()
            .module(&modulo)?
            .validate(true)
            .encode()
            .context("transformando o módulo em componente")?;
        let saida = destino.join(format!("{nome}.wasm"));
        if conferir {
            if std::fs::read(&saida).ok().as_deref() != Some(componente.as_slice()) {
                desatualizados.push(nome);
            }
        } else {
            std::fs::write(&saida, &componente)?;
            println!("{} ({} KB)", saida.display(), componente.len() / 1024);
        }
    }
    Ok(())
}
