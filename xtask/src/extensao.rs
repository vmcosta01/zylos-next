//! `cargo xtask extensao`: monta a extensão do navegador (F87) e confere as regras dela.
//!
//! O JavaScript escrito à mão é exceção à regra "tudo em Rust" e tem teto de linhas; o manifesto
//! não pode pedir mais do que o combinado nem abrir porta para página ou outra extensão.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};

use crate::{opcao, raiz};

const MAX_LINHAS: usize = 150;
/// Linha maior que isto conta como mais de uma.
const LARGURA: usize = 120;
const PERMISSOES: &[&str] = &["sidePanel", "activeTab", "scripting", "nativeMessaging"];
/// Ler o login de um site: pedida no clique de copiar e devolvida logo depois (F32.14).
const PERMISSOES_OPCIONAIS: &[&str] = &["cookies"];
/// Só arquivo da própria extensão, sem falar com a internet.
const POLITICA: &str = "script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; \
     connect-src 'self'; img-src 'self'; default-src 'self'";
/// Chaves do manifesto; o que não está aqui não entra.
const CHAVES: &[&str] = &[
    "manifest_version",
    "minimum_chrome_version",
    "name",
    "version",
    "key",
    "permissions",
    "optional_permissions",
    "optional_host_permissions",
    "action",
    "side_panel",
    "background",
    "content_security_policy",
];
/// O que daria a uma página, a outra extensão ou à rede um caminho para dentro.
const FORA_DO_JS: &[&str] = &[
    "runtime.onMessage",
    "onMessageExternal",
    "onConnect",
    "eval(",
    "new Function",
    "innerHTML",
    "XMLHttpRequest",
    "WebSocket",
    "sendBeacon",
    "://",
];

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let saida = opcao(&mut args, "--saida")?
        .map_or_else(|| raiz().join("target/extensao/pasta"), PathBuf::from);
    if !args.is_empty() {
        bail!("argumento desconhecido: {}", args.join(" "));
    }
    let estatico = raiz().join("apps/zylos-extensao/estatico");
    conferir(&estatico)?;
    if let (Ok(saida), Ok(fonte)) = (saida.canonicalize(), estatico.canonicalize()) {
        ensure!(
            !fonte.starts_with(&saida) && !saida.starts_with(&fonte),
            "--saida não pode ficar junto dos arquivos de origem"
        );
    }
    // Pasta nova a cada vez: arquivo que sobra de uma versão velha mudaria o resumo dela.
    if saida.exists() {
        ensure!(
            saida.join("manifest.json").exists(),
            "{} existe e não é uma extensão montada",
            saida.display()
        );
        std::fs::remove_dir_all(&saida)?;
    }
    std::fs::create_dir_all(&saida)?;
    for arquivo in arquivos(&estatico)? {
        std::fs::copy(
            &arquivo,
            saida.join(arquivo.file_name().unwrap_or_default()),
        )?;
    }
    compilar("zylos-extensao", "web", "painel_wasm", &saida)?;
    compilar("zylos-extensao-leitor", "no-modules", "leitor", &saida)?;
    println!("extensão montada em {}", saida.display());
    Ok(())
}

/// Compila o crate para WASM e gera a ligação com o navegador.
fn compilar(crate_: &str, alvo: &str, nome: &str, saida: &Path) -> Result<()> {
    let build = raiz().join("target/extensao/build");
    let cargo = Command::new(env!("CARGO"))
        .current_dir(raiz())
        .args(["build", "--lib", "--locked", "--profile", "wasm-release"])
        .args([
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            crate_,
            "--target-dir",
        ])
        .arg(&build)
        .status()?;
    ensure!(cargo.success(), "{crate_} não compilou");
    let wasm = build
        .join("wasm32-unknown-unknown/wasm-release")
        .join(format!("{}.wasm", crate_.replace('-', "_")));
    let ligacao = Command::new("wasm-bindgen")
        .arg(&wasm)
        .args([
            "--no-typescript",
            "--target",
            alvo,
            "--out-name",
            nome,
            "--out-dir",
        ])
        .arg(saida)
        .status()
        .context("wasm-bindgen: instale a mesma versão do Cargo.lock (wasm-bindgen-cli)")?;
    ensure!(ligacao.success(), "wasm-bindgen falhou em {crate_}");
    Ok(())
}

fn conferir(estatico: &Path) -> Result<()> {
    let manifesto = std::fs::read_to_string(estatico.join("manifest.json"))?;
    conferir_manifesto(&serde_json::from_str(&manifesto)?)?;
    let mut linhas = 0;
    for arquivo in arquivos(estatico)? {
        if arquivo.extension().is_some_and(|e| e == "js" || e == "mjs") {
            let texto = std::fs::read_to_string(&arquivo)?;
            conferir_js(&texto).with_context(|| arquivo.display().to_string())?;
            linhas += linhas_a_mao(&texto);
        }
        if arquivo.extension().is_some_and(|e| e == "html") {
            let texto = std::fs::read_to_string(&arquivo)?.to_lowercase();
            // Script solto no HTML escaparia da conta e das regras acima.
            ensure!(
                texto.matches("<script").count() == texto.matches("\"></script>").count(),
                "{} tem JavaScript escrito dentro",
                arquivo.display()
            );
        }
    }
    ensure!(
        linhas <= MAX_LINHAS,
        "{linhas} linhas de JavaScript à mão; o teto é {MAX_LINHAS}: passe a decisão para Rust"
    );
    Ok(())
}

fn conferir_manifesto(manifesto: &Value) -> Result<()> {
    let campos = manifesto.as_object().context("manifesto não é objeto")?;
    for chave in campos.keys() {
        ensure!(CHAVES.contains(&chave.as_str()), "manifesto com `{chave}`");
    }
    ensure!(
        manifesto["permissions"] == json!(PERMISSOES),
        "permissões fora do combinado: {}",
        manifesto["permissions"]
    );
    ensure!(
        manifesto["optional_permissions"] == json!(PERMISSOES_OPCIONAIS),
        "permissões opcionais fora do combinado: {}",
        manifesto["optional_permissions"]
    );
    ensure!(
        manifesto["optional_host_permissions"] == json!(["https://*/*", "http://*/*"]),
        "sites opcionais fora do combinado: {}",
        manifesto["optional_host_permissions"]
    );
    ensure!(
        manifesto["content_security_policy"] == json!({ "extension_pages": POLITICA }),
        "política de conteúdo fora do combinado"
    );
    Ok(())
}

fn conferir_js(texto: &str) -> Result<()> {
    for proibido in FORA_DO_JS {
        ensure!(!texto.contains(proibido), "usa `{proibido}`");
    }
    Ok(())
}

/// Linhas com conteúdo, comentário incluído.
fn linhas_a_mao(texto: &str) -> usize {
    let cheias = texto.lines().filter(|l| !l.trim().is_empty());
    cheias.map(|l| l.chars().count().div_ceil(LARGURA)).sum()
}

fn arquivos(pasta: &Path) -> Result<Vec<PathBuf>> {
    let itens = std::fs::read_dir(pasta).with_context(|| pasta.display().to_string())?;
    itens.map(|i| Ok(i?.path())).collect()
}

#[cfg(test)]
mod testes {
    use base64::Engine;
    use sha2::{Digest, Sha256};
    use zylos_extensao_nucleo::identidade::ID_DA_EXTENSAO;

    use super::*;

    fn estatico() -> PathBuf {
        raiz().join("apps/zylos-extensao/estatico")
    }

    fn manifesto() -> Value {
        serde_json::from_slice(&std::fs::read(estatico().join("manifest.json")).unwrap()).unwrap()
    }

    #[test]
    fn a_extensao_do_repositorio_segue_as_regras() {
        conferir(&estatico()).unwrap();
    }

    #[test]
    fn a_chave_do_manifesto_da_o_id_que_a_ponte_aceita() {
        let chave = base64::engine::general_purpose::STANDARD
            .decode(manifesto()["key"].as_str().unwrap())
            .unwrap();
        let id: String = Sha256::digest(chave)[..16]
            .iter()
            .flat_map(|b| [b >> 4, b & 15])
            .map(|n| char::from(b'a' + n))
            .collect();
        assert_eq!(id, ID_DA_EXTENSAO);
    }

    #[test]
    fn manifesto_que_abre_mais_do_que_o_combinado_reprova() {
        let mudancas = [
            (
                "permissions",
                json!([
                    "sidePanel",
                    "activeTab",
                    "scripting",
                    "nativeMessaging",
                    "tabs"
                ]),
            ),
            ("host_permissions", json!(["https://*/*"])),
            (
                "externally_connectable",
                json!({"matches": ["https://exemplo.test/*"]}),
            ),
            ("web_accessible_resources", json!([])),
            ("content_scripts", json!([])),
            ("optional_permissions", json!(["cookies", "debugger"])),
            ("optional_host_permissions", json!(["<all_urls>"])),
            (
                "content_security_policy",
                json!({"extension_pages": format!("{POLITICA} 'unsafe-inline'")}),
            ),
            (
                "content_security_policy",
                json!({"extension_pages": "script-src 'self'; connect-src https://exemplo.test"}),
            ),
        ];
        for (chave, valor) in mudancas {
            let mut mudado = manifesto();
            mudado[chave] = valor;
            assert!(conferir_manifesto(&mudado).is_err(), "{chave}");
        }
    }

    #[test]
    fn js_que_abre_porta_ou_passa_do_teto_reprova() {
        for ruim in [
            "chrome.runtime.onMessage.addListener(f)",
            "chrome.runtime.onConnectExternal.addListener(f)",
            "fetch('https://exemplo.test')",
            "lugar.innerHTML = texto",
        ] {
            assert!(conferir_js(ruim).is_err(), "{ruim}");
        }
        assert_eq!(linhas_a_mao("a();\n\n  // nota\n"), 2);
        assert_eq!(linhas_a_mao(&"x".repeat(241)), 3);
    }
}
