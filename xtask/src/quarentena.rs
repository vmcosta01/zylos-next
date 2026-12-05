//! `cargo xtask quarentena` (F35.11): versão de dependência publicada há menos de 72 h não
//! entra no `Cargo.lock`.
//!
//! Uma versão nova de crate pode ser maliciosa (conta de autor roubada) e costuma ser
//! retirada do crates.io em poucas horas ou dias. Esperar 3 dias deixa a comunidade achar
//! antes. Só confere o que **mudou** em relação a um `Cargo.lock` de base (o do master no
//! CI), para não consultar centenas de crates a cada rodada.
//!
//! Exceção, com motivo obrigatório, em `quarentena.toml` na raiz:
//!
//! ```toml
//! [[excecao]]
//! crate = "nome"
//! versao = "1.2.3"
//! motivo = "correção de segurança que não pode esperar"
//! ```

use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;

use crate::{opcao, raiz};

/// Idade mínima de uma versão nova.
pub const HORAS_MINIMAS: i64 = 72;
const REGISTRO: &str = "registry+https://github.com/rust-lang/crates.io-index";

#[derive(Debug, Deserialize)]
struct Lock {
    #[serde(default)]
    package: Vec<Pacote>,
}

#[derive(Debug, Deserialize)]
struct Pacote {
    name: String,
    version: String,
    #[serde(default)]
    source: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct Excecoes {
    #[serde(default)]
    excecao: Vec<Excecao>,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct Excecao {
    #[serde(rename = "crate")]
    pub nome: String,
    pub versao: String,
    #[serde(default)]
    pub motivo: String,
}

/// Versões do crates.io que estão em `atual` e não estavam em `base`.
pub fn novas(atual: &str, base: &str) -> Result<Vec<(String, String)>> {
    let ler = |t: &str| -> Result<BTreeSet<(String, String)>> {
        let l: Lock = toml::from_str(t).context("Cargo.lock ilegível")?;
        Ok(l.package
            .into_iter()
            .filter(|p| p.source.as_deref() == Some(REGISTRO))
            .map(|p| (p.name, p.version))
            .collect())
    };
    let a = ler(atual)?;
    let b = ler(base)?;
    Ok(a.difference(&b).cloned().collect())
}

/// O que reprovou: versões novas demais sem exceção válida, e exceções sem motivo.
pub fn avaliar(
    publicadas: &[(String, String, DateTime<Utc>)],
    excecoes: &[Excecao],
    agora: DateTime<Utc>,
) -> Vec<String> {
    let mut erros = Vec::new();
    for e in excecoes {
        if e.motivo.trim().len() < 10 {
            erros.push(format!(
                "exceção de {} {} sem motivo (escreva por que não dá para esperar)",
                e.nome, e.versao
            ));
        }
    }
    for (nome, versao, quando) in publicadas {
        let idade = agora - *quando;
        if idade >= Duration::hours(HORAS_MINIMAS) {
            continue;
        }
        let liberada = excecoes
            .iter()
            .any(|e| &e.nome == nome && &e.versao == versao && e.motivo.trim().len() >= 10);
        if !liberada {
            erros.push(format!(
                "{nome} {versao} foi publicada há {} h (mínimo {HORAS_MINIMAS} h). Espere, fixe a versão anterior ou registre uma exceção com motivo em quarentena.toml",
                idade.num_hours()
            ));
        }
    }
    erros
}

async fn publicada_em(cli: &reqwest::Client, nome: &str, versao: &str) -> Result<DateTime<Utc>> {
    let url = format!("https://crates.io/api/v1/crates/{nome}/{versao}");
    let v: serde_json::Value = cli
        .get(&url)
        .send()
        .await
        .with_context(|| format!("consultando {nome} {versao}"))?
        .error_for_status()?
        .json()
        .await?;
    let t = v["version"]["created_at"]
        .as_str()
        .with_context(|| format!("{nome} {versao} sem data no crates.io"))?;
    Ok(DateTime::parse_from_rfc3339(t)?.with_timezone(&Utc))
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = opcao(&mut args, "--base")?
        .context("uso: cargo xtask quarentena --base <Cargo.lock antigo>")?;
    let atual = opcao(&mut args, "--lock")?
        .map(PathBuf::from)
        .unwrap_or_else(|| raiz().join("Cargo.lock"));
    let novas = novas(
        &std::fs::read_to_string(&atual).with_context(|| format!("lendo {}", atual.display()))?,
        &std::fs::read_to_string(&base).with_context(|| format!("lendo {base}"))?,
    )?;
    let excecoes: Excecoes = match std::fs::read_to_string(raiz().join("quarentena.toml")) {
        Ok(t) => toml::from_str(&t).context("quarentena.toml ilegível")?,
        Err(_) => Excecoes::default(),
    };
    if novas.is_empty() {
        println!("quarentena: nenhuma versão nova de dependência.");
        return Ok(());
    }
    println!(
        "quarentena: {} versão(ões) nova(s) para conferir.",
        novas.len()
    );
    let rt = tokio::runtime::Runtime::new()?;
    let publicadas = rt.block_on(async {
        // O crates.io pede um User-Agent e no máximo 1 pedido por segundo.
        let cli = reqwest::Client::builder()
            .user_agent("zylos-xtask-quarentena")
            .build()?;
        let mut v = Vec::new();
        for (i, (n, ver)) in novas.iter().enumerate() {
            if i > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
            }
            let quando = publicada_em(&cli, n, ver).await?;
            println!("  {n} {ver}: publicada em {quando}");
            v.push((n.clone(), ver.clone(), quando));
        }
        anyhow::Ok(v)
    })?;
    let erros = avaliar(&publicadas, &excecoes.excecao, Utc::now());
    if erros.is_empty() {
        println!("quarentena: tudo com mais de {HORAS_MINIMAS} h.");
        return Ok(());
    }
    for e in &erros {
        eprintln!("::error::{e}");
    }
    bail!("{} problema(s) de quarentena", erros.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    const BASE: &str = r#"
[[package]]
name = "serde"
version = "1.0.200"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "zylos-agente"
version = "1.0.0"
"#;

    const ATUAL: &str = r#"
[[package]]
name = "serde"
version = "1.0.201"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "novinho"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "do-git"
version = "0.1.0"
source = "git+https://example.com/x"

[[package]]
name = "zylos-agente"
version = "1.0.0"
"#;

    #[test]
    fn so_confere_versoes_novas_do_crates_io() {
        let n = novas(ATUAL, BASE).unwrap();
        assert_eq!(
            n,
            vec![
                ("novinho".to_string(), "0.1.0".to_string()),
                ("serde".to_string(), "1.0.201".to_string())
            ]
        );
    }

    fn agora() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-02T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn versao_com_menos_de_72_horas_reprova_e_excecao_precisa_de_motivo() {
        let p = vec![
            (
                "velho".into(),
                "1.0.0".into(),
                agora() - Duration::hours(100),
            ),
            ("novo".into(), "2.0.0".into(), agora() - Duration::hours(5)),
        ];
        let e = avaliar(&p, &[], agora());
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("novo 2.0.0"));
        // Exceção sem motivo não serve (e ainda gera erro próprio).
        let sem = Excecao {
            nome: "novo".into(),
            versao: "2.0.0".into(),
            motivo: "".into(),
        };
        assert_eq!(avaliar(&p, &[sem], agora()).len(), 2);
        // Com motivo, passa.
        let com = Excecao {
            nome: "novo".into(),
            versao: "2.0.0".into(),
            motivo: "correção de segurança CVE urgente".into(),
        };
        assert!(avaliar(&p, &[com], agora()).is_empty());
    }
}
