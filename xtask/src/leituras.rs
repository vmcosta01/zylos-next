//! `leituras`: ambiente e pasta pessoal só são lidos nos pontos oficiais (75.14).

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{bail, Context, Result};

const LISTA: &str = ".github/leituras.txt";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tipo {
    Ambiente,
    Pasta,
}

impl Tipo {
    fn nome(self) -> &'static str {
        match self {
            Tipo::Ambiente => "ambiente",
            Tipo::Pasta => "pasta",
        }
    }
}

/// Tipos de leitura presentes no texto, fora de comentários de linha e de
/// módulos de teste (`#[cfg(test)]` seguido de `mod`).
pub fn leituras(texto: &str) -> BTreeSet<Tipo> {
    let mut achados = BTreeSet::new();
    let mut em_teste = false;
    let mut linhas = texto.lines().peekable();
    while let Some(linha) = linhas.next() {
        if em_teste {
            em_teste = linha != "}";
            continue;
        }
        if linha.starts_with("#[cfg(test)]") {
            em_teste = linhas
                .peek()
                .is_some_and(|l| l.starts_with("mod ") && l.trim_end().ends_with('{'));
            continue;
        }
        let codigo = match linha.find("//") {
            Some(i) => &linha[..i],
            None => linha,
        };
        if codigo.contains("env::var(")
            || codigo.contains("env::var_os(")
            || codigo.contains("env::vars(")
            || codigo.contains("env::vars_os(")
        {
            achados.insert(Tipo::Ambiente);
        }
        if codigo.contains("\"HOME\"")
            || codigo.contains("\"USERPROFILE\"")
            || codigo.contains("home_dir(")
        {
            achados.insert(Tipo::Pasta);
        }
    }
    achados
}

/// Compara as leituras achadas com a lista de exceções. Devolve os
/// problemas, um por linha, prontos para imprimir.
pub fn conferir(
    achadas: &BTreeSet<(String, Tipo)>,
    lista: &BTreeSet<(String, Tipo)>,
) -> Vec<String> {
    let mut problemas = Vec::new();
    for (caminho, tipo) in achadas {
        if !lista.contains(&(caminho.clone(), *tipo)) {
            problemas.push(format!(
                "{} lê {} fora do ponto oficial: leia por `zylos_pensar::casa_zylos` ou receba o ambiente por parâmetro",
                caminho,
                tipo.nome()
            ));
        }
    }
    for (caminho, tipo) in lista {
        if !achadas.contains(&(caminho.clone(), *tipo)) {
            problemas.push(format!(
                "exceção obsoleta em {LISTA}: {caminho} ({}) não lê mais",
                tipo.nome()
            ));
        }
    }
    problemas
}

fn eh_ponto_oficial(caminho: &str) -> bool {
    caminho == "crates/zylos-pensar/src/lib.rs" || caminho == "apps/zylos-gateway/src/bots_api.rs"
}

fn eh_ignorado(caminho: &str) -> bool {
    caminho.contains("/tests/")
        || caminho.contains("/examples/")
        || caminho.contains("/benches/")
        || caminho.starts_with("tests/")
        || caminho.starts_with("examples/")
        || caminho.starts_with("benches/")
        || caminho.starts_with("arquivo/")
        || caminho.starts_with("xtask/")
}

fn ler_lista(raiz: &Path) -> Result<BTreeSet<(String, Tipo)>> {
    let texto =
        std::fs::read_to_string(raiz.join(LISTA)).with_context(|| format!("ler {LISTA}"))?;
    let mut lista = BTreeSet::new();
    for (n, linha) in (1..).zip(texto.lines()) {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mut partes = linha.split_whitespace();
        let tipo = match partes.next() {
            Some("ambiente") => Tipo::Ambiente,
            Some("pasta") => Tipo::Pasta,
            _ => bail!("{LISTA}:{n}: linha malformada: {linha}"),
        };
        let Some(caminho) = partes.next() else {
            bail!("{LISTA}:{n}: linha malformada: {linha}");
        };
        if partes.next().is_some() {
            bail!("{LISTA}:{n}: linha malformada: {linha}");
        }
        if !lista.insert((caminho.to_string(), tipo)) {
            bail!("{LISTA}:{n}: linha repetida: {linha}");
        }
    }
    Ok(lista)
}

fn varrer(raiz: &Path) -> Result<BTreeSet<(String, Tipo)>> {
    let saida = std::process::Command::new("git")
        .args(["ls-files", "-z", "--", "*.rs"])
        .current_dir(raiz)
        .output()
        .context("rodar git ls-files")?;
    if !saida.status.success() {
        bail!(
            "git ls-files falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mut achadas = BTreeSet::new();
    for caminho in String::from_utf8_lossy(&saida.stdout).split('\0') {
        if caminho.is_empty() || eh_ignorado(caminho) || eh_ponto_oficial(caminho) {
            continue;
        }
        let texto = std::fs::read_to_string(raiz.join(caminho))
            .with_context(|| format!("ler {caminho}"))?;
        for tipo in leituras(&texto) {
            achadas.insert((caminho.to_string(), tipo));
        }
    }
    Ok(achadas)
}

fn gravar(raiz: &Path, achadas: &BTreeSet<(String, Tipo)>) -> Result<()> {
    let mut texto = String::from(
        "# Exceções de leituras de ambiente e pasta pessoal (75.14).\n\
        # Uma por linha: tipo caminho. Os pontos oficiais (crates/zylos-pensar/src/lib.rs\n\
        # e apps/zylos-gateway/src/bots_api.rs) ficam livres. Regenerar com `cargo xtask leituras --gravar`.\n",
    );
    for (caminho, tipo) in achadas {
        texto.push_str(&format!("{} {}\n", tipo.nome(), caminho));
    }
    std::fs::write(raiz.join(LISTA), texto).with_context(|| format!("gravar {LISTA}"))?;
    Ok(())
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let gravar_lista = crate::chave(&mut args, "--gravar");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let achadas = varrer(&raiz)?;
    if gravar_lista {
        gravar(&raiz, &achadas)?;
        println!(
            "leituras: {LISTA} gravado com {} exceção(ões)",
            achadas.len()
        );
        return Ok(());
    }
    let lista = ler_lista(&raiz)?;
    let problemas = conferir(&achadas, &lista);
    if problemas.is_empty() {
        println!("leituras: ok ({} exceção(ões))", lista.len());
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!("leituras: {} problema(s) em {LISTA}", problemas.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comentario_e_modulo_de_teste_nao_contam() {
        let texto = "// env::var(\"X\")\nfn f() {}\n#[cfg(test)]\nmod testes {\n fn t() { let _ = env::var(\"X\"); }\n}\n";
        assert!(leituras(texto).is_empty());
    }

    #[test]
    fn env_e_option_env_nao_contam() {
        let texto = "const X: &str = env!(\"X\");\nconst Y: Option<&str> = option_env!(\"Y\");\n";
        assert!(leituras(texto).is_empty());
    }

    #[test]
    fn acha_ambiente_e_pasta() {
        let texto = "let _ = env::var(\"X\");\nlet _ = std::env::home_dir();\n";
        let achados = leituras(texto);
        assert!(achados.contains(&Tipo::Ambiente));
        assert!(achados.contains(&Tipo::Pasta));
    }

    #[test]
    fn excecao_obsoleta_e_acusada() {
        let achadas: BTreeSet<(String, Tipo)> = BTreeSet::new();
        let mut lista = BTreeSet::new();
        lista.insert(("crates/x/src/lib.rs".to_string(), Tipo::Ambiente));
        let problemas = conferir(&achadas, &lista);
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("obsoleta"));
    }

    #[test]
    fn arvore_em_dia() {
        let raiz = crate::raiz();
        let achadas = varrer(&raiz).expect("varrer a árvore");
        let lista = ler_lista(&raiz).expect("ler a lista");
        let problemas = conferir(&achadas, &lista);
        assert!(problemas.is_empty(), "problemas: {problemas:?}");
    }
}
