//! `cargo xtask casos --desde <ref>` (F57.16): os casos ao vivo (`examples/NN_*.rs`) tocados
//! pelo diff, para o noturno e o portão do laço rodarem só esses.
//!
//! O que cada caso cobre sai do próprio código: os crates `zylos_*` que ele usa, mais tudo de
//! que esses crates dependem dentro do workspace (via `cargo metadata`), mais linhas
//! `//! cobre: caminho/a, caminho/b` no topo do exemplo. Mudança em arquivo global
//! (`Cargo.lock`, `Cargo.toml` da raiz, `rust-toolchain*`, `examples/Cargo.toml`,
//! `examples/src/`) roda todos; diff vazio não roda nenhum.
//!
//! [`normalizar`] troca data, hora, PID, caminho e id por marcas (`<sid:1>` pela ordem de
//! aparição), para uma saída fixa só mudar quando o comportamento muda. A trava de revisão
//! das saídas fixas é a do `goldens.lock` (mudar exige regravar o lock, que entra no diff).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use anyhow::{bail, Context, Result};
use regex::Regex;

const GLOBAIS: [&str; 5] = [
    "Cargo.lock",
    "Cargo.toml",
    "examples/Cargo.toml",
    "examples/src/",
    "rust-toolchain",
];

/// Um caso: nome e os prefixos de caminho que ele cobre.
#[derive(Debug, Clone, PartialEq)]
pub struct Caso {
    pub nome: String,
    pub arquivo: String,
    pub cobre: BTreeSet<String>,
}

/// Os casos tocados por `mudados` (caminhos relativos à raiz, com `/`).
pub fn escolher(casos: &[Caso], mudados: &[String]) -> Vec<String> {
    let global = mudados.iter().any(|m| {
        GLOBAIS.iter().any(|g| {
            m == g
                || (g.ends_with('/') && m.starts_with(g))
                || (*g == "rust-toolchain" && m.starts_with(g))
        })
    });
    casos
        .iter()
        .filter(|c| {
            global
                || mudados
                    .iter()
                    .any(|m| *m == c.arquivo || c.cobre.iter().any(|p| m.starts_with(p.as_str())))
        })
        .map(|c| c.nome.clone())
        .collect()
}

static USO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(zylos_[a-z0-9_]+)").expect("regex fixa"));

/// Os crates `zylos-*` citados no código do exemplo e as linhas `//! cobre:`.
pub fn citados(codigo: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let crates = USO
        .captures_iter(codigo)
        .map(|c| c[1].replace('_', "-"))
        .collect();
    let extras = codigo
        .lines()
        .filter_map(|l| l.trim().strip_prefix("//! cobre:"))
        .flat_map(|l| l.split(','))
        .map(|p| p.trim().trim_matches('`').to_string())
        .filter(|p| !p.is_empty())
        .collect();
    (crates, extras)
}

/// Fecho das dependências internas: `inicio` mais tudo de que dependem (nomes de pacote).
pub fn fecho(grafo: &BTreeMap<String, Vec<String>>, inicio: &BTreeSet<String>) -> BTreeSet<String> {
    let mut vistos = BTreeSet::new();
    let mut pilha: Vec<String> = inicio
        .iter()
        .filter(|c| grafo.contains_key(*c))
        .cloned()
        .collect();
    while let Some(c) = pilha.pop() {
        if vistos.insert(c.clone()) {
            // Só o que é do workspace (está no grafo); dependências de fora não têm pasta aqui.
            pilha.extend(
                grafo
                    .get(&c)
                    .into_iter()
                    .flatten()
                    .filter(|d| grafo.contains_key(*d))
                    .cloned(),
            );
        }
    }
    vistos
}

static MARCAS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("sid", r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b"),
        ("data", r"\b\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?)?\b"),
        ("data", r"\b\d{2}/\d{2}/\d{4}\b"),
        ("hora", r"\b\d{2}:\d{2}:\d{2}(?:\.\d+)?\b"),
        ("pid", r"(?i)\bpid[ =:]+\d+"),
        ("caminho", r#"(?:[A-Za-z]:\\|/(?:home|Users|tmp|var|private)/)[^\s"'<>|]*"#),
        ("sid", r"\b[0-9a-f]{16,}\b"),
    ]
    .into_iter()
    .map(|(n, r)| (n, Regex::new(r).expect("regex fixa")))
    .collect()
});

/// `texto` com valores que mudam a cada rodada trocados por marcas numeradas pela ordem em
/// que aparecem: o mesmo valor ganha sempre a mesma marca (`<sid:1>` … `<sid:1>`).
pub fn normalizar(texto: &str) -> String {
    let mut vistos: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut por_tipo: BTreeMap<&str, usize> = BTreeMap::new();
    let mut t = texto.to_string();
    for (tipo, re) in MARCAS.iter() {
        t = re
            .replace_all(&t, |c: &regex::Captures| {
                let valor = c[0].to_string();
                let chave = (tipo.to_string(), valor);
                let n = match vistos.get(&chave) {
                    Some(n) => *n,
                    None => {
                        let n = por_tipo.entry(tipo).or_insert(0);
                        *n += 1;
                        vistos.insert(chave, *n);
                        *n
                    }
                };
                format!("<{tipo}:{n}>")
            })
            .into_owned();
    }
    t
}

fn casos_do_repo(raiz: &Path) -> Result<Vec<Caso>> {
    let meta = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(raiz)
        .output()
        .context("rodando cargo metadata")?;
    if !meta.status.success() {
        bail!(
            "cargo metadata falhou: {}",
            String::from_utf8_lossy(&meta.stderr)
        );
    }
    let v: serde_json::Value = serde_json::from_slice(&meta.stdout)?;
    let mut grafo = BTreeMap::new();
    let mut pasta = BTreeMap::new();
    let raiz_txt = raiz.to_string_lossy().replace('\\', "/");
    for p in v["packages"].as_array().into_iter().flatten() {
        let nome = p["name"].as_str().unwrap_or_default().to_string();
        let deps = p["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["kind"].is_null())
            .filter_map(|d| d["name"].as_str().map(str::to_string))
            .collect::<Vec<_>>();
        let manifesto = p["manifest_path"]
            .as_str()
            .unwrap_or_default()
            .replace('\\', "/");
        let dir = manifesto
            .strip_prefix(&format!("{raiz_txt}/"))
            .and_then(|m| m.strip_suffix("Cargo.toml"))
            .unwrap_or_default()
            .to_string();
        pasta.insert(nome.clone(), dir);
        grafo.insert(nome, deps);
    }
    let manifesto: toml::Value = toml::from_str(
        &std::fs::read_to_string(raiz.join("examples/Cargo.toml"))
            .context("lendo examples/Cargo.toml")?,
    )?;
    let mut casos = Vec::new();
    for e in manifesto
        .get("example")
        .and_then(|e| e.as_array())
        .into_iter()
        .flatten()
    {
        let (Some(nome), Some(caminho)) = (
            e.get("name").and_then(|n| n.as_str()),
            e.get("path").and_then(|p| p.as_str()),
        ) else {
            continue;
        };
        if !nome.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            continue;
        }
        let arquivo = format!("examples/{}", caminho.trim_start_matches("./"));
        let codigo = std::fs::read_to_string(raiz.join(&arquivo)).unwrap_or_default();
        let (crates, extras) = citados(&codigo);
        let mut cobre: BTreeSet<String> = fecho(&grafo, &crates)
            .into_iter()
            .filter_map(|c| pasta.get(&c).filter(|d| !d.is_empty()).cloned())
            .collect();
        cobre.extend(extras);
        casos.push(Caso {
            nome: nome.to_string(),
            arquivo,
            cobre,
        });
    }
    Ok(casos)
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    if let Some(arquivo) = crate::opcao(&mut args, "--normalizar")? {
        let texto =
            std::fs::read_to_string(&arquivo).with_context(|| format!("lendo {arquivo}"))?;
        print!("{}", normalizar(&texto));
        return Ok(());
    }
    let desde = crate::opcao(&mut args, "--desde")?.unwrap_or_else(|| "origin/master".into());
    let json = crate::chave(&mut args, "--json");
    let raiz = crate::raiz();
    let diff = Command::new("git")
        .args(["diff", "--name-only", &format!("{desde}...HEAD")])
        .current_dir(&raiz)
        .output()
        .context("rodando git diff")?;
    if !diff.status.success() {
        bail!(
            "git diff {desde}...HEAD falhou: {}",
            String::from_utf8_lossy(&diff.stderr)
        );
    }
    let mudados: Vec<String> = String::from_utf8_lossy(&diff.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    let casos = casos_do_repo(&raiz)?;
    let escolhidos = escolher(&casos, &mudados);
    if json {
        println!(
            "{}",
            serde_json::json!({"desde": desde, "mudados": mudados.len(), "casos": escolhidos})
        );
    } else {
        for c in &escolhidos {
            println!("{c}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caso(nome: &str, cobre: &[&str]) -> Caso {
        Caso {
            nome: nome.into(),
            arquivo: format!("examples/{nome}.rs"),
            cobre: cobre.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn diff_que_so_toca_um_crate_roda_so_os_casos_dele() {
        let casos = [
            caso("01_a", &["crates/zylos-agente/", "crates/zylos-pensar/"]),
            caso("02_b", &["crates/zylos-browser/"]),
            caso("03_c", &["crates/zylos-pensar/"]),
        ];
        let m = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            escolher(&casos, &m(&["crates/zylos-browser/src/rede.rs"])),
            ["02_b"]
        );
        assert_eq!(
            escolher(&casos, &m(&["crates/zylos-pensar/src/lib.rs"])),
            ["01_a", "03_c"]
        );
        assert_eq!(escolher(&casos, &m(&["examples/03_c.rs"])), ["03_c"]);
        assert!(escolher(&casos, &m(&["docs/x.md"])).is_empty());
        assert!(escolher(&casos, &m(&[])).is_empty());
        assert_eq!(escolher(&casos, &m(&["Cargo.lock"])).len(), 3);
        // Prefixo de nome parecido não conta.
        assert!(escolher(&casos, &m(&["crates/zylos-pensar-extra/src/x.rs"])).is_empty());
    }

    #[test]
    fn cobre_vem_do_codigo_e_do_fecho_das_dependencias() {
        let (crates, extras) = citados("//! cobre: docs/benchmarks/x/, apps/zylos-cli/\nuse zylos_agente::X;\nzylos_ferramentas::Y;");
        assert_eq!(
            crates,
            BTreeSet::from(["zylos-agente".into(), "zylos-ferramentas".into()])
        );
        assert_eq!(
            extras,
            BTreeSet::from(["docs/benchmarks/x/".into(), "apps/zylos-cli/".into()])
        );
        let grafo = BTreeMap::from([
            (
                "zylos-agente".to_string(),
                vec!["zylos-pensar".to_string(), "serde".to_string()],
            ),
            ("zylos-pensar".to_string(), vec!["zylos-egress".to_string()]),
            ("zylos-egress".to_string(), vec![]),
            ("zylos-browser".to_string(), vec![]),
        ]);
        let f = fecho(&grafo, &BTreeSet::from(["zylos-agente".to_string()]));
        assert_eq!(
            f,
            BTreeSet::from([
                "zylos-agente".into(),
                "zylos-pensar".into(),
                "zylos-egress".into()
            ])
        );
    }

    #[test]
    fn saida_fixa_troca_valores_variaveis_por_marcas_em_ordem() {
        let a = "execução 3f2b1c9e-1111-4222-8333-444455556666 começou 2026-12-13T02:10:00Z pid 4242 em /home/ana/x.db; de novo 3f2b1c9e-1111-4222-8333-444455556666 e 9a9a9a9a-1111-4222-8333-444455556666 às 02:10:05";
        let b = "execução 0000aaaa-1111-4222-8333-444455556666 começou 2025-01-01T00:00:00Z pid 7 em /home/bruno/x.db; de novo 0000aaaa-1111-4222-8333-444455556666 e 12345678-1111-4222-8333-444455556666 às 23:59:59";
        assert_eq!(normalizar(a), normalizar(b));
        let n = normalizar(a);
        assert!(
            n.contains("<sid:1> começou <data:1> <pid:1> em <caminho:1>"),
            "{n}"
        );
        assert!(n.contains("de novo <sid:1> e <sid:2> às <hora:1>"), "{n}");
    }
}
