//! Todo pacote tem documento operacional: `cargo xtask cobertura [--base]`.
//!
//! Por que existe: até 2026-12-15 os runbooks e POPs pararam no dia 06/12 enquanto o código
//! ganhou 15 pacotes novos, e nada avisava. Esta checagem falha quando uma subpasta de `crates/`
//! ou `apps/` com `Cargo.toml` não é citada por nenhum documento de `runbooks/`, `playbooks/`
//! ou `docs/soar/` (como `crates/<nome>`, `apps/<nome>` ou `` `<nome>` ``).
//!
//! Pacote que não precisa de documento vai em `docs/deriva/sem-runbook.txt` (`nome # motivo`,
//! motivo obrigatório). A lista é uma catraca: exceção de pacote que já tem documento ou que
//! não existe mais também falha, para a lista só encolher. `--base` regrava a lista.
//! Também roda como teste (`cargo test -p xtask`), que é o que a põe no CI.
//!
//! Pacote fora do mapa (`PROJECT_STRUCTURE.md`) só gera aviso: em dezembro de 2026 o mapa ficou
//! um mês parado e deixou de citar 61 pacotes, sem ninguém notar.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

const EXCECOES: &str = "docs/deriva/sem-runbook.txt";
pub(crate) const PASTAS_DOCS: [&str; 3] = ["runbooks", "playbooks", "docs/soar"];
const CABECALHO: &str =
    "# Pacotes sem documento operacional (cargo xtask cobertura; --base regrava).\n\
# Formato: nome-do-pacote # motivo (obrigatório). A lista é uma catraca: só encolhe.\n\
# Para tirar uma linha, escreva o runbook ou POP do pacote em runbooks/ ou playbooks/.\n";
const MAPA: &str = "PROJECT_STRUCTURE.md";
const PENDENTE: &str = "pendente: escrever runbook";

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Relatorio {
    /// Pacotes sem documento e fora da lista de exceções.
    pub sem_documento: Vec<String>,
    /// Exceções de pacote que já tem documento ou que não existe mais.
    pub excecao_vencida: Vec<String>,
    /// Linhas da lista sem ` # motivo`.
    pub linha_ruim: Vec<String>,
}

impl Relatorio {
    fn vazio(&self) -> bool {
        self.sem_documento.is_empty()
            && self.excecao_vencida.is_empty()
            && self.linha_ruim.is_empty()
    }

    fn texto(&self) -> String {
        let mut s = String::new();
        for (titulo, lista) in [
            ("Pacotes sem documento operacional", &self.sem_documento),
            ("Exceções vencidas (tire da lista)", &self.excecao_vencida),
            ("Linhas sem ` # motivo`", &self.linha_ruim),
        ] {
            if !lista.is_empty() {
                s.push_str(&format!("{titulo}:\n"));
                for x in lista {
                    s.push_str(&format!("  - {x}\n"));
                }
            }
        }
        s
    }
}

fn pacotes(raiz: &Path) -> Result<BTreeSet<String>> {
    let mut nomes = BTreeSet::new();
    for pai in ["crates", "apps"] {
        let Ok(entradas) = fs::read_dir(raiz.join(pai)) else {
            continue;
        };
        for e in entradas {
            let p = e.with_context(|| format!("lendo {pai}/"))?.path();
            if p.join("Cargo.toml").is_file() {
                if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                    nomes.insert(n.to_string());
                }
            }
        }
    }
    Ok(nomes)
}

fn arquivos(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(dir) else {
        return;
    };
    for e in entradas.flatten() {
        let p = e.path();
        if e.file_name() == "target" || e.file_name() == ".git" {
            continue;
        }
        if p.is_dir() {
            arquivos(&p, saida);
        } else {
            saida.push(p);
        }
    }
}

fn documentos(raiz: &Path) -> Vec<String> {
    let mut lista = Vec::new();
    for pasta in PASTAS_DOCS {
        arquivos(&raiz.join(pasta), &mut lista);
    }
    lista
        .iter()
        .filter_map(|p| fs::read(p).ok())
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .collect()
}

fn coberto(nome: &str, docs: &[String]) -> bool {
    let (c, a, q) = (
        format!("crates/{nome}"),
        format!("apps/{nome}"),
        format!("`{nome}`"),
    );
    docs.iter()
        .any(|d| d.contains(&c) || d.contains(&a) || d.contains(&q))
}

/// Exceções válidas (nome → motivo) e linhas sem motivo. Lista ausente = vazia.
fn excecoes(raiz: &Path) -> Result<(BTreeMap<String, String>, Vec<String>)> {
    let (mut validas, mut ruins) = (BTreeMap::new(), Vec::new());
    let caminho = raiz.join(EXCECOES);
    if !caminho.is_file() {
        return Ok((validas, ruins));
    }
    let texto = fs::read_to_string(&caminho).with_context(|| format!("lendo {EXCECOES}"))?;
    for linha in texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        match linha.split_once(" # ").map(|(n, m)| (n.trim(), m.trim())) {
            Some((n, m)) if !n.is_empty() && !m.is_empty() => {
                validas.insert(n.to_string(), m.to_string());
            }
            _ => ruins.push(linha.to_string()),
        }
    }
    Ok((validas, ruins))
}

pub(crate) fn conferir(raiz: &Path) -> Result<Relatorio> {
    let pacotes = pacotes(raiz)?;
    let docs = documentos(raiz);
    let (exc, linha_ruim) = excecoes(raiz)?;
    Ok(Relatorio {
        sem_documento: pacotes
            .iter()
            .filter(|p| !exc.contains_key(*p) && !coberto(p, &docs))
            .cloned()
            .collect(),
        excecao_vencida: exc
            .keys()
            .filter(|n| !pacotes.contains(*n) || coberto(n, &docs))
            .cloned()
            .collect(),
        linha_ruim,
    })
}

fn regravar(raiz: &Path) -> Result<()> {
    let pacotes = pacotes(raiz)?;
    let docs = documentos(raiz);
    let (exc, _) = excecoes(raiz)?;
    let mut texto = CABECALHO.to_string();
    for p in pacotes.iter().filter(|p| !coberto(p, &docs)) {
        let motivo = exc.get(p).map(String::as_str).unwrap_or(PENDENTE);
        texto.push_str(&format!("{p} # {motivo}\n"));
    }
    fs::write(raiz.join(EXCECOES), texto).with_context(|| format!("gravando {EXCECOES}"))?;
    println!("{EXCECOES} regravado.");
    Ok(())
}

/// Os pacotes que o mapa do repositório não cita.
fn fora_do_mapa(raiz: &Path) -> Result<Vec<String>> {
    let mapa = fs::read_to_string(raiz.join(MAPA)).with_context(|| format!("lendo {MAPA}"))?;
    Ok(pacotes(raiz)?
        .into_iter()
        .filter(|p| !coberto(p, std::slice::from_ref(&mapa)))
        .collect())
}

pub(crate) fn rodar(args: Vec<String>) -> Result<()> {
    let raiz = crate::raiz();
    if args.iter().any(|a| a == "--base") {
        return regravar(&raiz);
    }
    let r = conferir(&raiz)?;
    if !r.vazio() {
        bail!(
            "{}\nEscreva o runbook ou POP do pacote (runbooks/ ou playbooks/) citando `crates/<nome>`; \
             se o pacote não precisa, ponha em {EXCECOES} com o motivo.",
            r.texto()
        );
    }
    println!("Todo pacote tem documento operacional.");
    for p in fora_do_mapa(&raiz)? {
        println!("::warning::{MAPA}: não cita o pacote `{p}`");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn pasta() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "xtask-cobertura-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn escrever(raiz: &Path, rel: &str, conteudo: &str) {
        let p = raiz.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, conteudo).unwrap();
    }

    #[test]
    fn cobertura_excecoes_e_catraca() {
        let r = pasta();
        for p in [
            "crates/por-caminho",
            "apps/por-crase",
            "crates/solto",
            "crates/isento",
            "crates/ja-coberto",
        ] {
            escrever(&r, &format!("{p}/Cargo.toml"), "[package]\n");
        }
        escrever(
            &r,
            "runbooks/a.md",
            "veja crates/por-caminho e crates/ja-coberto",
        );
        escrever(&r, "playbooks/b.md", "reinicie o `por-crase`");
        escrever(&r, EXCECOES, "# comentário\nisento # só biblioteca de teste\nja-coberto # velho\nsumiu # apagado\nsem-motivo\n");
        let rel = conferir(&r).unwrap();
        assert_eq!(rel.sem_documento, vec!["solto"]);
        assert_eq!(rel.excecao_vencida, vec!["ja-coberto", "sumiu"]);
        assert_eq!(rel.linha_ruim, vec!["sem-motivo"]);

        regravar(&r).unwrap();
        let novo = fs::read_to_string(r.join(EXCECOES)).unwrap();
        assert!(
            novo.ends_with("isento # só biblioteca de teste\nsolto # pendente: escrever runbook\n"),
            "{novo}"
        );
        assert!(conferir(&r).unwrap().vazio());
        let _ = fs::remove_dir_all(&r);
    }

    /// É este teste que põe a checagem no CI.
    #[test]
    fn pacote_fora_do_mapa_e_apontado() {
        let r = pasta();
        for p in ["crates/citado", "crates/novo"] {
            escrever(&r, &format!("{p}/Cargo.toml"), "");
        }
        escrever(&r, MAPA, "| `citado` | faz algo |");
        assert_eq!(fora_do_mapa(&r).unwrap(), ["novo"]);
        fs::remove_dir_all(&r).unwrap();
    }

    #[test]
    fn repositorio_todo_pacote_tem_documento() {
        let r = conferir(&crate::raiz()).unwrap();
        assert!(r.vazio(), "rode `cargo xtask cobertura`:\n{}", r.texto());
    }
}
