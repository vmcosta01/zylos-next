//! `cargo xtask rodaram --log ARQ [--minimos docs/testes-minimos.toml] [--sobras PASTA]`.
//!
//! Um teste verde tem de significar que o teste rodou: confere o log de `cargo test`
//! contra os mínimos declarados e, se pedida, a pasta temporária da rodada.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::Deserialize;

/// Mínimos declarados em `docs/testes-minimos.toml`.
#[derive(Debug, Deserialize)]
pub struct Minimos {
    /// Quantas sobras no máximo a pasta temporária pode ter.
    pub max_sobras: usize,
    /// Suítes esperadas, na ordem do arquivo.
    pub suite: Vec<Suite>,
}

/// Uma suíte esperada: o nome do binário sem o hash e o mínimo de testes.
#[derive(Debug, Deserialize)]
pub struct Suite {
    /// Texto que aparece na linha `Running ...` (binário sem o hash).
    pub nome: String,
    /// Quantos testes precisam ter passado.
    pub minimo: usize,
    /// Nomes que precisam aparecer como `test NOME ... ok` (opcional).
    #[serde(default)]
    pub obrigatorios: Vec<String>,
}

/// O que o log diz de uma suíte: quantos passaram e quais nomes passaram.
#[derive(Default)]
struct Contagem {
    passaram: usize,
    ok: BTreeSet<String>,
}

/// Lê e valida `docs/testes-minimos.toml`.
///
/// Lista mal formada, suíte repetida ou `minimo = 0` é erro.
pub fn ler_minimos(caminho: &Path) -> Result<Minimos> {
    let texto =
        fs::read_to_string(caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    let minimos: Minimos =
        toml::from_str(&texto).with_context(|| format!("lendo {}", caminho.display()))?;
    let mut vistos = BTreeSet::new();
    for suite in &minimos.suite {
        if suite.minimo == 0 {
            bail!("suíte {}: minimo = 0", suite.nome);
        }
        if !vistos.insert(suite.nome.clone()) {
            bail!("suíte repetida: {}", suite.nome);
        }
    }
    Ok(minimos)
}

/// Confere o `log` contra os `minimos` e devolve uma mensagem por problema.
///
/// Sem problemas, devolve um `Vec` vazio. Uma suíte que aparece mais de uma
/// vez no log tem os testes somados.
pub fn conferir(log: &str, minimos: &Minimos) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut contagens: BTreeMap<String, Contagem> = BTreeMap::new();
    let mut viu_resultado = false;
    let mut atual: Option<String> = None;

    for linha in log.lines() {
        let linha = limpar(linha);
        if let Some(nome) = nome_da_suite(&linha) {
            atual = Some(nome);
            contagens
                .entry(atual.clone().unwrap_or_default())
                .or_default();
            continue;
        }
        if linha.starts_with("Doc-tests ") {
            atual = None;
            continue;
        }
        if let Some(n) = passaram(&linha) {
            viu_resultado = true;
            if let Some(atual) = &atual {
                contagens.entry(atual.clone()).or_default().passaram += n;
            }
            continue;
        }
        if let Some((nome, status)) = linha_test(&linha) {
            if status == "ok" {
                if let Some(atual) = &atual {
                    let entrada = contagens.entry(atual.clone()).or_default();
                    entrada.ok.insert(nome);
                }
            }
        }
    }

    if !viu_resultado {
        problemas.push("log sem nenhuma linha `test result`".to_string());
    }

    for suite in &minimos.suite {
        let Some(contagem) = contagens.get(&suite.nome) else {
            problemas.push(format!("suíte {}: não aparece no log", suite.nome));
            continue;
        };
        if contagem.passaram < suite.minimo {
            problemas.push(format!(
                "suíte {}: passaram {} de {} no mínimo",
                suite.nome, contagem.passaram, suite.minimo
            ));
        }
        for obrigatorio in &suite.obrigatorios {
            if !contagem.ok.contains(obrigatorio) {
                problemas.push(format!(
                    "suíte {}: obrigatório {} não aparece como ok",
                    suite.nome, obrigatorio
                ));
            }
        }
    }

    problemas
}

/// Tira as cores ANSI de uma linha.
fn limpar(linha: &str) -> String {
    static COR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\x1b\[[0-9;]*m").expect("expressão fixa"));
    COR.replace_all(linha, "").trim_start().to_string()
}

/// Quantos passaram em `test result: ok. 12 passed; 0 failed; ...`.
fn passaram(linha: &str) -> Option<usize> {
    let resto = linha.strip_prefix("test result: ")?;
    let antes = resto.split(" passed").next()?;
    antes.rsplit(' ').next()?.parse().ok()
}

/// Se a linha é `Running ...`, devolve o nome do binário sem o hash.
///
/// A forma é `Running tests/telas.rs (target/debug/deps/telas-0123...)` ou
/// `Running unittests src/lib.rs (target/debug/deps/zylos_prs-0123...)`.
/// O nome é o último segmento do caminho entre parênteses, sem o `-hash`.
fn nome_da_suite(linha: &str) -> Option<String> {
    let resto = linha.trim_start().strip_prefix("Running ")?;
    let inicio = resto.find('(')?;
    let fim = resto[inicio..].find(')')?;
    let caminho = &resto[inicio + 1..inicio + fim];
    let base = caminho.rsplit('/').next()?;
    let (nome, _) = base.rsplit_once('-')?;
    if nome.is_empty() {
        return None;
    }
    Some(nome.to_string())
}

/// Se a linha é `test NOME ... STATUS`, devolve `(NOME, STATUS)`.
fn linha_test(linha: &str) -> Option<(String, String)> {
    let resto = linha.trim_start().strip_prefix("test ")?;
    let (nome, status) = resto.rsplit_once(" ... ")?;
    if nome.is_empty() || status.is_empty() {
        return None;
    }
    Some((nome.to_string(), status.trim().to_string()))
}

/// Conta o que ficou no primeiro nível de `pasta` e falha se passar de
/// `max_sobras`, mostrando até 20 nomes.
fn conferir_sobras(pasta: &Path, max_sobras: usize) -> Result<()> {
    let mut entradas = Vec::new();
    for entrada in
        fs::read_dir(pasta).with_context(|| format!("pasta de sobras {}", pasta.display()))?
    {
        entradas.push(entrada?.file_name().to_string_lossy().into_owned());
    }
    println!("{} sobras em {}", entradas.len(), pasta.display());
    if entradas.len() > max_sobras {
        entradas.sort();
        let mostrados: Vec<String> = entradas.iter().take(20).cloned().collect();
        bail!(
            "pasta {} tem {} sobras (máximo {}): {}",
            pasta.display(),
            entradas.len(),
            max_sobras,
            mostrados.join(", ")
        );
    }
    Ok(())
}

/// `cargo xtask rodaram --log ARQ [--minimos docs/testes-minimos.toml] [--sobras PASTA]`.
pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let log = crate::opcao(&mut args, "--log")?.context("--log é obrigatório")?;
    let minimos = crate::opcao(&mut args, "--minimos")?
        .unwrap_or_else(|| "docs/testes-minimos.toml".to_string());
    let sobras = crate::opcao(&mut args, "--sobras")?;
    if !args.is_empty() {
        bail!("argumentos inesperados: {}", args.join(" "));
    }

    let texto = fs::read_to_string(&log).with_context(|| format!("lendo {}", log))?;
    let minimos = ler_minimos(Path::new(&minimos))?;
    let problemas = conferir(&texto, &minimos);
    if !problemas.is_empty() {
        for problema in &problemas {
            eprintln!("{problema}");
        }
        bail!("{} problema(s) no log de testes", problemas.len());
    }
    if let Some(pasta) = sobras {
        conferir_sobras(Path::new(&pasta), minimos.max_sobras)?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn minimos_simples() -> Minimos {
        Minimos {
            max_sobras: 2,
            suite: vec![
                Suite {
                    nome: "telas".to_string(),
                    minimo: 2,
                    obrigatorios: vec!["telas::abre".to_string()],
                },
                Suite {
                    nome: "zylos_prs".to_string(),
                    minimo: 1,
                    obrigatorios: vec![],
                },
            ],
        }
    }

    fn log_valido() -> String {
        concat!(
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::abre ... ok\n",
            "test telas::fecha ... ok\n",
            "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
            "     Running unittests src/lib.rs (target/debug/deps/zylos_prs-0123456789abcdef)\n",
            "test zylos_prs::um ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
        )
        .to_string()
    }

    #[test]
    fn log_valido_sem_problemas() {
        assert!(conferir(&log_valido(), &minimos_simples()).is_empty());
    }

    #[test]
    fn log_com_cores() {
        let log = concat!(
            "    Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "\x1b[32mtest telas::abre ... ok\x1b[0m\n",
            "test telas::fecha ... ok\n",
            "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
            "    Running unittests src/lib.rs (target/debug/deps/zylos_prs-0123456789abcdef)\n",
            "test zylos_prs::um ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
        );
        assert!(conferir(log, &minimos_simples()).is_empty());
    }

    #[test]
    fn suite_ausente_e_minimo_nao_atingido() {
        let log = concat!(
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::abre ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
        );
        let problemas = conferir(log, &minimos_simples());
        assert!(problemas
            .iter()
            .any(|p| p.contains("telas") && p.contains("mínimo")));
        assert!(problemas
            .iter()
            .any(|p| p.contains("zylos_prs") && p.contains("não aparece")));
    }

    #[test]
    fn obrigatorio_ignored_nao_conta() {
        let log = concat!(
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::abre ... ignored\n",
            "test telas::fecha ... ok\n",
            "test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
            "     Running unittests src/lib.rs (target/debug/deps/zylos_prs-0123456789abcdef)\n",
            "test zylos_prs::um ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
        );
        let problemas = conferir(log, &minimos_simples());
        assert!(problemas
            .iter()
            .any(|p| p.contains("telas::abre") && p.contains("obrigatório")));
    }

    #[test]
    fn log_cortado_sem_result_falha() {
        let log = concat!(
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::abre ... ok\n",
        );
        let problemas = conferir(log, &minimos_simples());
        assert!(problemas.iter().any(|p| p.contains("test result")));
    }

    #[test]
    fn suite_repetida_soma_testes() {
        let log = concat!(
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::abre ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
            "     Running tests/telas.rs (target/debug/deps/telas-0123456789abcdef)\n",
            "test telas::fecha ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
            "     Running unittests src/lib.rs (target/debug/deps/zylos_prs-0123456789abcdef)\n",
            "test zylos_prs::um ... ok\n",
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n",
        );
        assert!(conferir(log, &minimos_simples()).is_empty());
    }

    #[test]
    fn sobras_acima_do_maximo_falha() {
        let pasta = tempfile::tempdir().unwrap();
        for nome in ["a", "b", "c"] {
            fs::write(pasta.path().join(nome), "").unwrap();
        }
        let erro = conferir_sobras(pasta.path(), 2).unwrap_err();
        assert!(format!("{erro}").contains("3 sobras"));
    }
}
