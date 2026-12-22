//! F45.10: impacto de mudar um documento. Cada `.md` diz no frontmatter o que consome e o que
//! produz (`consumes`, `produces`); um `CONTEXT.md` diz o mesmo nas seções `## Entradas` e
//! `## Saídas`; link markdown também é consumo. Quem fica de fora do projeto e lê os arquivos
//! está em `.zylos/consumidores.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

const CONSUMIDORES: &str = ".zylos/consumidores.toml";
const MAX_NIVEIS: usize = 5;
const PASTAS_IGNORADAS: [&str; 4] = [".git", "target", "node_modules", ".zylos"];

/// Quem é afetado por mexer no alvo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Impacto {
    /// Arquivos que consomem o alvo.
    pub diretos: Vec<String>,
    /// Arquivos que consomem o que os diretos (e os seguintes) produzem, até 5 níveis.
    pub indiretos: Vec<String>,
    /// Consumidores de fora do projeto (`.zylos/consumidores.toml`).
    pub de_fora: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct ArquivoConsumidores {
    #[serde(default)]
    consumidor: Vec<Consumidor>,
}

#[derive(Debug, Deserialize)]
struct Consumidor {
    nome: String,
    #[serde(default)]
    le: Vec<String>,
}

#[derive(Debug, Default)]
struct Documento {
    consome: BTreeSet<String>,
    produz: BTreeSet<String>,
}

/// Junta `rel` à pasta do arquivo e resolve `.` e `..` no texto, com `/`.
fn resolver(pasta: &str, rel: &str) -> String {
    let rel = rel.trim().trim_matches('`').replace('\\', "/");
    let base = if rel.starts_with('/') {
        String::new()
    } else {
        pasta.to_string()
    };
    let mut partes: Vec<&str> = Vec::new();
    for parte in base.split('/').chain(rel.split('/')) {
        match parte {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            outra => partes.push(outra),
        }
    }
    partes.join("/")
}

/// Os itens de uma chave do frontmatter: `chave: [a, b]` ou `chave:` seguido de `- item`.
fn lista_do_frontmatter(frontmatter: &[&str], chave: &str) -> Vec<String> {
    let mut itens = Vec::new();
    let mut no_bloco = false;
    for linha in frontmatter {
        if let Some(valor) = linha.strip_prefix(&format!("{chave}:")) {
            let valor = valor.trim();
            no_bloco = valor.is_empty();
            let dentro = valor.trim_start_matches('[').trim_end_matches(']');
            itens.extend(
                dentro
                    .split(',')
                    .map(|i| i.trim().trim_matches(['"', '\'']).to_string())
                    .filter(|i| !i.is_empty()),
            );
            continue;
        }
        match linha.trim_start().strip_prefix("- ") {
            Some(item) if no_bloco => itens.push(item.trim().trim_matches(['"', '\'']).to_string()),
            _ => no_bloco = false,
        }
    }
    itens
}

/// Os itens `- caminho` da seção `## <titulo>` (sem maiúsculas; "saídas" ou "saidas").
fn lista_da_secao(md: &str, titulos: &[&str]) -> Vec<String> {
    let mut na_secao = false;
    let mut itens = Vec::new();
    for linha in md.lines() {
        if linha.starts_with('#') {
            let titulo = linha.strip_prefix("## ").map(|t| t.trim().to_lowercase());
            na_secao = titulo.is_some_and(|t| titulos.contains(&t.as_str()));
            continue;
        }
        if let (true, Some(item)) = (na_secao, linha.trim().strip_prefix("- ")) {
            itens.push(item.to_string());
        }
    }
    itens
}

/// Destinos relativos dos links `[texto](destino)`.
fn links(md: &str) -> Vec<String> {
    let mut v = Vec::new();
    for pedaco in md.split("](").skip(1) {
        let Some(fim) = pedaco.find(')') else {
            continue;
        };
        let destino = pedaco[..fim].split(['#', ' ']).next().unwrap_or("");
        let externo = destino.contains("://") || destino.starts_with("mailto:");
        if !destino.is_empty() && !externo {
            v.push(destino.to_string());
        }
    }
    v
}

fn ler_documento(rel: &str, md: &str) -> Documento {
    let pasta = rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
    let frontmatter: Vec<&str> = match md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))
    {
        Some(resto) => resto.lines().take_while(|l| l.trim() != "---").collect(),
        None => Vec::new(),
    };
    let mut consome = lista_do_frontmatter(&frontmatter, "consumes");
    let mut produz = lista_do_frontmatter(&frontmatter, "produces");
    if rel == "CONTEXT.md" || rel.ends_with("/CONTEXT.md") {
        consome.extend(lista_da_secao(md, &["entradas"]));
        produz.extend(lista_da_secao(md, &["saídas", "saidas"]));
    }
    consome.extend(links(md));
    Documento {
        consome: consome.iter().map(|c| resolver(pasta, c)).collect(),
        produz: produz.iter().map(|p| resolver(pasta, p)).collect(),
    }
}

fn andar(raiz: &Path, pasta: &Path, docs: &mut BTreeMap<String, Documento>) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let nome = entrada.file_name().to_string_lossy().into_owned();
        if caminho.is_dir() {
            if !PASTAS_IGNORADAS.contains(&nome.as_str()) {
                andar(raiz, &caminho, docs);
            }
            continue;
        }
        if !nome.ends_with(".md") {
            continue;
        }
        let rel = caminho
            .strip_prefix(raiz)
            .unwrap_or(&caminho)
            .to_string_lossy()
            .replace('\\', "/");
        if let Ok(md) = std::fs::read_to_string(&caminho) {
            docs.insert(rel.clone(), ler_documento(&rel, &md));
        }
    }
}

/// Glob simples: `*` não passa de `/`, `**` passa.
fn casa_glob(padrao: &str, caminho: &str) -> bool {
    fn casa(p: &[u8], c: &[u8]) -> bool {
        match p {
            [] => c.is_empty(),
            [b'*', b'*', resto @ ..] => {
                let resto = resto.strip_prefix(b"/").unwrap_or(resto);
                (0..=c.len()).any(|i| casa(resto, &c[i..]))
            }
            [b'*', resto @ ..] => (0..=c.len())
                .take_while(|&i| i == 0 || c[i - 1] != b'/')
                .any(|i| casa(resto, &c[i..])),
            [x, resto @ ..] => c.first() == Some(x) && casa(resto, &c[1..]),
        }
    }
    casa(padrao.as_bytes(), caminho.as_bytes())
}

fn consumidores_de_fora(raiz: &Path) -> Vec<Consumidor> {
    std::fs::read_to_string(raiz.join(CONSUMIDORES))
        .ok()
        .and_then(|t| toml::from_str::<ArquivoConsumidores>(&t).ok())
        .unwrap_or_default()
        .consumidor
}

/// Quem é afetado se `alvo` (relativo à raiz, com `/`) mudar.
pub fn impacto(raiz: &Path, alvo: &str) -> Impacto {
    let alvo = resolver("", alvo);
    let mut docs = BTreeMap::new();
    andar(raiz, raiz, &mut docs);
    let consumidores_de = |arquivo: &str| -> Vec<String> {
        docs.iter()
            .filter(|(nome, d)| nome.as_str() != arquivo && d.consome.contains(arquivo))
            .map(|(nome, _)| nome.clone())
            .collect()
    };

    let diretos = consumidores_de(&alvo);
    let mut vistos: BTreeSet<String> = diretos.iter().cloned().collect();
    vistos.insert(alvo.clone());
    let mut produzidos: BTreeSet<String> = BTreeSet::new();
    let mut indiretos = Vec::new();
    let mut nivel = diretos.clone();
    for _ in 0..MAX_NIVEIS {
        let mut proximo = Vec::new();
        for consumidor in &nivel {
            let Some(d) = docs.get(consumidor) else {
                continue;
            };
            for saida in &d.produz {
                produzidos.insert(saida.clone());
                for c in consumidores_de(saida) {
                    if vistos.insert(c.clone()) {
                        indiretos.push(c.clone());
                        proximo.push(c);
                    }
                }
            }
        }
        if proximo.is_empty() {
            break;
        }
        nivel = proximo;
    }

    let de_fora = consumidores_de_fora(raiz)
        .into_iter()
        .filter(|c| {
            c.le.iter().any(|padrao| {
                casa_glob(padrao, &alvo) || produzidos.iter().any(|p| casa_glob(padrao, p))
            })
        })
        .map(|c| c.nome)
        .collect();
    Impacto {
        diretos,
        indiretos,
        de_fora,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(raiz: &Path, rel: &str, texto: &str) -> std::io::Result<()> {
        let p = raiz.join(rel);
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai)?;
        }
        std::fs::write(p, texto)
    }

    #[test]
    fn cadeia_link_e_consumidor_de_fora() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        escrever(r, "a.md", "# A\n")?;
        escrever(
            r,
            "etapas/01/CONTEXT.md",
            "## Entradas\n- ../../a.md\n\n## Saídas\n- output/notas.md\n",
        )?;
        escrever(
            r,
            "relatorios/mensal.md",
            "---\nconsumes: [../etapas/01/output/notas.md]\nproduces:\n  - final.md\n---\n# Mensal\n",
        )?;
        escrever(r, "leia.md", "Veja [o A](a.md).\n")?;
        escrever(
            r,
            ".zylos/consumidores.toml",
            "[[consumidor]]\nnome = \"Planilha do financeiro\"\nle = [\"relatorios/*.md\", \"etapas/**/notas.md\"]\n\n[[consumidor]]\nnome = \"Ninguém\"\nle = [\"outros/*.md\"]\n",
        )?;
        assert_eq!(
            impacto(r, "a.md"),
            Impacto {
                diretos: vec!["etapas/01/CONTEXT.md".into(), "leia.md".into()],
                indiretos: vec!["relatorios/mensal.md".into()],
                de_fora: vec!["Planilha do financeiro".into()],
            }
        );
        Ok(())
    }

    #[test]
    fn laco_entre_dois_arquivos_nao_trava() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        escrever(r, "a.md", "---\nconsumes: [b.md]\nproduces: [b.md]\n---\n")?;
        escrever(r, "b.md", "---\nconsumes: [a.md]\nproduces: [a.md]\n---\n")?;
        assert_eq!(
            impacto(r, "a.md"),
            Impacto {
                diretos: vec!["b.md".into()],
                indiretos: vec![],
                de_fora: vec![],
            }
        );
        Ok(())
    }

    #[test]
    fn glob_simples() {
        assert!(casa_glob("relatorios/*.md", "relatorios/x.md"));
        assert!(!casa_glob("relatorios/*.md", "relatorios/sub/x.md"));
        assert!(casa_glob("etapas/**/notas.md", "etapas/01/output/notas.md"));
    }
}
