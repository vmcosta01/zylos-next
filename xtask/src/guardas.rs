//! `cargo xtask guardas [--rodar] [--so NOME] [--relatorio ARQ.md]`: mutação das guardas (F58.8).
//!
//! `guardas.toml` cataloga os pontos que bloqueiam ou elevam o risco de algo perigoso, cada um
//! com uma mutação que desliga a guarda. Sem `--rodar`, só confere o catálogo (cada trecho
//! `antes` existe uma vez só no arquivo; rápido, roda no CI de todo PR). Com `--rodar`, aplica
//! cada mutação, roda os testes do crate e classifica: pega (algum teste ficou vermelho), morta
//! (nenhum teste notou: a guarda não está protegida) ou inválida (a mutação não compila).
//! O arquivo original volta sempre, mesmo se o teste falhar no meio. Roda no CI noturno.
//! É a skill `mordida-protocol` virando checagem.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

const ARQUIVO: &str = "guardas.toml";

#[derive(Debug, Deserialize)]
struct Catalogo {
    guarda: Vec<Guarda>,
}

#[derive(Debug, Deserialize)]
struct Guarda {
    nome: String,
    arquivo: String,
    antes: String,
    depois: String,
    porque: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Veredito {
    Pega,
    Morta,
    Invalida,
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let rodar = crate::chave(&mut args, "--rodar");
    let so = crate::opcao(&mut args, "--so")?;
    let relatorio = crate::opcao(&mut args, "--relatorio")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let texto = fs::read_to_string(raiz.join(ARQUIVO)).with_context(|| format!("ler {ARQUIVO}"))?;
    let catalogo: Catalogo =
        toml::from_str(&texto).with_context(|| format!("analisar {ARQUIVO}"))?;
    let problemas = conferir(&raiz, &catalogo.guarda);
    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("- {p}");
        }
        bail!(
            "{} problema(s) no catálogo de guardas (F58.8)",
            problemas.len()
        );
    }
    let escolhidas: Vec<&Guarda> = catalogo
        .guarda
        .iter()
        .filter(|g| so.as_deref().is_none_or(|n| n == g.nome))
        .collect();
    if escolhidas.is_empty() {
        bail!("nenhuma guarda com esse nome");
    }
    if !rodar {
        println!("guardas: catálogo ok ({} guardas)", catalogo.guarda.len());
        return Ok(());
    }

    let mut crates: Vec<String> = escolhidas
        .iter()
        .map(|g| pacote(&g.arquivo))
        .collect::<Result<_>>()?;
    crates.sort();
    crates.dedup();
    for c in &crates {
        if testar(&raiz, c)? != Some(true) {
            bail!("os testes de {c} já falham sem mutação: conserte antes de medir as guardas");
        }
    }
    let mut resultados = Vec::new();
    for g in escolhidas {
        let v = mutar_e_testar(&raiz, g)?;
        println!("{:<10} {}", rotulo(v), g.nome);
        resultados.push((g, v));
    }
    let md = relatorio_md(&resultados);
    if let Some(r) = relatorio {
        fs::write(&r, &md).with_context(|| format!("gravar {r}"))?;
    }
    let ruins = resultados
        .iter()
        .filter(|(_, v)| *v != Veredito::Pega)
        .count();
    if ruins > 0 {
        eprint!("{md}");
        bail!("{ruins} guarda(s) morta(s) ou com mutação inválida");
    }
    println!(
        "guardas: todas as {} mutações foram pegas pelos testes",
        resultados.len()
    );
    Ok(())
}

fn rotulo(v: Veredito) -> &'static str {
    match v {
        Veredito::Pega => "pega",
        Veredito::Morta => "MORTA",
        Veredito::Invalida => "INVÁLIDA",
    }
}

/// Catálogo bem formado: nomes únicos, arquivo dentro de `crates/`, `antes` uma vez só.
fn conferir(raiz: &Path, guardas: &[Guarda]) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut nomes = std::collections::BTreeSet::new();
    for g in guardas {
        if !nomes.insert(g.nome.as_str()) {
            problemas.push(format!("`{}`: nome repetido", g.nome));
        }
        if g.antes == g.depois || g.porque.trim().is_empty() {
            problemas.push(format!(
                "`{}`: `depois` igual a `antes` ou sem `porque`",
                g.nome
            ));
        }
        if g.antes.contains('\n') {
            problemas.push(format!("`{}`: `antes` precisa ser uma linha só", g.nome));
        }
        if pacote(&g.arquivo).is_err() {
            problemas.push(format!(
                "`{}`: arquivo precisa estar em crates/<crate>/",
                g.nome
            ));
            continue;
        }
        match fs::read_to_string(raiz.join(&g.arquivo)) {
            Err(_) => problemas.push(format!("`{}`: `{}` não existe", g.nome, g.arquivo)),
            Ok(t) => match t.matches(g.antes.as_str()).count() {
                1 => {}
                0 => problemas.push(format!(
                    "`{}`: o trecho `antes` sumiu de {}{}",
                    g.nome,
                    g.arquivo,
                    if t.contains(g.depois.as_str()) {
                        " e a mutação está lá: uma rodada interrompida deixou o arquivo mutado \
                         (desfaça com git checkout)"
                    } else {
                        " (o código mudou: atualize o catálogo)"
                    }
                )),
                n => problemas.push(format!(
                    "`{}`: o trecho `antes` aparece {n} vezes em {}",
                    g.nome, g.arquivo
                )),
            },
        }
    }
    problemas
}

/// `crates/<nome>/...` → `<nome>` (no zylos a pasta tem o nome do pacote).
fn pacote(arquivo: &str) -> Result<String> {
    let mut partes = arquivo.split('/');
    match (partes.next(), partes.next(), partes.next()) {
        (Some("crates"), Some(c), Some(_)) if !c.is_empty() && c != ".." => Ok(c.to_string()),
        _ => bail!("{arquivo} não está em crates/<crate>/"),
    }
}

/// `Some(true)` = testes verdes, `Some(false)` = algum vermelho, `None` = não compilou.
fn testar(raiz: &Path, pacote: &str) -> Result<Option<bool>> {
    let saida = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["test", "-q", "-p", pacote])
        .current_dir(raiz)
        .output()
        .with_context(|| format!("rodar cargo test -p {pacote}"))?;
    if saida.status.success() {
        return Ok(Some(true));
    }
    let erro = String::from_utf8_lossy(&saida.stderr);
    Ok(if erro.contains("could not compile") {
        None
    } else {
        Some(false)
    })
}

/// Devolve o conteúdo original ao arquivo quando sai de escopo (inclusive em erro).
struct Restaurar {
    caminho: PathBuf,
    original: String,
}

impl Drop for Restaurar {
    fn drop(&mut self) {
        if let Err(e) = fs::write(&self.caminho, &self.original) {
            eprintln!(
                "ATENÇÃO: não deu para restaurar {}: {e}",
                self.caminho.display()
            );
        }
    }
}

fn mutar_e_testar(raiz: &Path, g: &Guarda) -> Result<Veredito> {
    let caminho = raiz.join(&g.arquivo);
    let original = fs::read_to_string(&caminho)?;
    let mutado = original.replacen(&g.antes, &g.depois, 1);
    let _volta = Restaurar {
        caminho: caminho.clone(),
        original,
    };
    fs::write(&caminho, mutado)?;
    Ok(match testar(raiz, &pacote(&g.arquivo)?)? {
        Some(false) => Veredito::Pega,
        Some(true) => Veredito::Morta,
        None => Veredito::Invalida,
    })
}

fn relatorio_md(resultados: &[(&Guarda, Veredito)]) -> String {
    let pegas = resultados
        .iter()
        .filter(|(_, v)| *v == Veredito::Pega)
        .count();
    let mut md = format!(
        "## Mutação das guardas (F58.8)\n\n{pegas} de {} mutações pegas pelos testes.\n\n",
        resultados.len()
    );
    let ruins: Vec<_> = resultados
        .iter()
        .filter(|(_, v)| *v != Veredito::Pega)
        .collect();
    if !ruins.is_empty() {
        md.push_str("| Guarda | Situação | O que fica desprotegido |\n|---|---|---|\n");
        for (g, v) in ruins {
            let porque = g.porque.replace('|', "\\|");
            let _ = writeln!(md, "| `{}` | {} | {porque} |", g.nome, rotulo(*v));
        }
    }
    md
}

#[cfg(test)]
mod testes {
    use super::*;

    fn g(nome: &str, arquivo: &str, antes: &str) -> Guarda {
        Guarda {
            nome: nome.into(),
            arquivo: arquivo.into(),
            antes: antes.into(),
            depois: "false".into(),
            porque: "x".into(),
        }
    }

    #[test]
    fn catalogo_confere_trecho_unico_e_nomes() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("crates/c/src")).unwrap();
        fs::write(
            d.path().join("crates/c/src/lib.rs"),
            "if a {}\nif b {}\nif b {}\n",
        )
        .unwrap();
        let p = conferir(
            d.path(),
            &[
                g("um", "crates/c/src/lib.rs", "if a {"),
                g("um", "crates/c/src/lib.rs", "if b {"),
                g("tres", "crates/c/src/lib.rs", "if z {"),
                g("quatro", "src/x.rs", "if a {"),
            ],
        );
        assert_eq!(p.len(), 4, "{p:?}");
        assert!(p[0].contains("repetido"));
        assert!(p[1].contains("2 vezes"));
        assert!(p[2].contains("sumiu"));
        assert!(p[3].contains("crates/<crate>"));
    }

    #[test]
    fn restaurar_devolve_o_arquivo_mesmo_com_erro() {
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("a.rs");
        fs::write(&c, "original").unwrap();
        let r: Result<()> = (|| {
            let _v = Restaurar {
                caminho: c.clone(),
                original: "original".into(),
            };
            fs::write(&c, "mutado")?;
            bail!("falhou no meio")
        })();
        assert!(r.is_err());
        assert_eq!(fs::read_to_string(&c).unwrap(), "original");
    }

    #[test]
    fn relatorio_lista_so_as_que_nao_foram_pegas() {
        let a = g("a", "crates/c/src/lib.rs", "x");
        let b = g("b", "crates/c/src/lib.rs", "y");
        let md = relatorio_md(&[(&a, Veredito::Pega), (&b, Veredito::Morta)]);
        assert!(md.contains("1 de 2"));
        assert!(md.contains("| `b` | MORTA |"));
        assert!(!md.contains("| `a` |"));
    }

    #[test]
    fn catalogo_do_repositorio_esta_em_dia() {
        let raiz = crate::raiz();
        let texto = fs::read_to_string(raiz.join(ARQUIVO)).unwrap();
        let c: Catalogo = toml::from_str(&texto).unwrap();
        assert!(c.guarda.len() >= 20);
        assert_eq!(conferir(&raiz, &c.guarda), Vec::<String>::new());
    }
}
