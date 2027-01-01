//! Documentação navegável: `cargo xtask links` (links quebrados) e `cargo xtask indice`
//! (gera `docs/INDICE.md`).
//!
//! A checagem de links também roda como teste (`cargo test -p xtask`), então o CI que já roda
//! `cargo test --workspace` falha quando um link relativo de um `.md` aponta para um arquivo
//! que não existe. Links externos (`http`, `mailto`) e âncoras puras (`#seção`) ficam de fora:
//! o primeiro depende de rede e a segunda do renderizador.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

const INDICE: &str = "docs/INDICE.md";

// O catálogo (pastas ignoradas, seções, título) mora no `zylos-documentos`, que também é usado
// pelo gateway e pelo auditor de deriva (F33 trilha C).
pub(crate) use zylos_documentos::catalogo::{arquivos_md, secao, titulo, SECOES};
pub(crate) use zylos_documentos::links::quebrados;
use zylos_documentos::links::{decodificar, destinos, externo};

pub fn rodar_links(_args: Vec<String>) -> Result<()> {
    let raiz = crate::raiz();
    let mut problemas: Vec<String> = quebrados(&raiz)
        .iter()
        .map(|x| format!("{} -> {}: o arquivo não existe", x.arquivo, x.destino))
        .collect();
    problemas.extend(soltos(&operacionais(&raiz)));
    problemas.extend(pacotes_sem_readme(&raiz));
    if problemas.is_empty() {
        println!(
            "links ok: {} arquivos .md sem link quebrado, documentos de operação ligados nos dois \
             sentidos e README em todos os pacotes",
            arquivos_md(&raiz).len()
        );
        return Ok(());
    }
    for p in &problemas {
        eprintln!("{p}");
    }
    bail!("{} problema(s) de link", problemas.len())
}

/// Os runbooks, playbooks, POPs, POTs e documentos do SOAR, com os links de cada um para os
/// outros. Os `README.md` são índices das pastas e ficam de fora.
fn operacionais(raiz: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let docs: BTreeSet<String> = arquivos_md(raiz)
        .into_iter()
        .filter(|r| {
            ["runbooks/", "playbooks/", "docs/soar/"]
                .iter()
                .any(|p| r.starts_with(p))
                && !r.ends_with("README.md")
        })
        .collect();
    docs.iter()
        .map(|rel| {
            let md = std::fs::read_to_string(raiz.join(rel)).unwrap_or_default();
            let links = destinos(&md)
                .iter()
                .filter(|d| !externo(d))
                .filter_map(|d| alvo(rel, d))
                .filter(|a| a != rel && docs.contains(a))
                .collect();
            (rel.clone(), links)
        })
        .collect()
}

/// O caminho, a partir da raiz, do link `destino` escrito no documento `de`.
fn alvo(de: &str, destino: &str) -> Option<String> {
    let destino = decodificar(destino.split('#').next()?);
    let mut partes: Vec<&str> = de.split('/').collect();
    partes.pop();
    for p in destino.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                partes.pop()?;
            }
            _ => partes.push(p),
        }
    }
    Some(partes.join("/"))
}

/// Documento de operação sem ligação com nenhum outro, ou link sem o de volta: quem chega por
/// um lado não acha o outro.
fn soltos(docs: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let mut v = Vec::new();
    for (de, links) in docs {
        if links.is_empty() {
            v.push(format!(
                "{de}: não aponta para nenhum outro documento de operação; ponha uma seção \"Ver também\""
            ));
        }
        for para in links.iter().filter(|p| !docs[*p].contains(de)) {
            v.push(format!("{para}: falta o link de volta para {de}"));
        }
    }
    v
}

fn pacotes_sem_readme(raiz: &Path) -> Vec<String> {
    let mut v: Vec<String> = ["crates", "apps"]
        .iter()
        .filter_map(|p| std::fs::read_dir(raiz.join(p)).ok())
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("Cargo.toml").is_file() && !p.join("README.md").is_file())
        .filter_map(|p| Some(p.strip_prefix(raiz).ok()?.display().to_string()))
        .map(|p| {
            format!("{p}: o pacote não tem README.md (o que é, o que tem dentro, como testar)")
        })
        .collect();
    v.sort();
    v
}

/// Caminho de `docs/` até o arquivo, com `%20` no lugar de espaço.
fn link_a_partir_de_docs(rel: &str) -> String {
    let c = match rel.strip_prefix("docs/") {
        Some(r) => r.to_string(),
        None => format!("../{rel}"),
    };
    c.replace(' ', "%20")
}

/// O conteúdo de `docs/INDICE.md`.
pub(crate) fn gerar_indice(raiz: &Path) -> String {
    let mut grupos: BTreeMap<usize, Vec<(String, String)>> = BTreeMap::new();
    for rel in arquivos_md(raiz) {
        if rel == INDICE {
            continue;
        }
        let md = std::fs::read_to_string(raiz.join(&rel)).unwrap_or_default();
        grupos
            .entry(secao(&rel))
            .or_default()
            .push((rel.clone(), titulo(&md, &rel)));
    }
    let total: usize = grupos.values().map(Vec::len).sum();
    let mut s = String::new();
    s.push_str("# Índice da documentação do zylos-next\n\n");
    s.push_str(
        "Gerado por `cargo xtask indice` a partir de todos os `.md` do repositório. Não edite à \
         mão: rode o comando de novo depois de criar, mover ou renomear um documento. A checagem \
         de links (`cargo xtask links`, também rodada por `cargo test -p xtask` no CI) falha \
         quando um link relativo aponta para um arquivo que não existe.\n\n",
    );
    s.push_str(&format!(
        "{total} documentos. Por onde começar: [README](../README.md), [PRD](../PRD.md), \
         [Arquitetura](../ARCHITECTURE.md), [Plano em vigor](PLANO-100.md), \
         [Trackrecord](TRACKRECORD.md) e o [manifesto](CONCEITOS-DESENVOLVIMENTO-IA.md).\n\n"
    ));
    s.push_str(&familias(raiz));
    s.push_str("## Seções\n\n");
    for (i, itens) in &grupos {
        let (nome, _) = SECOES[*i];
        s.push_str(&format!(
            "- [{nome}](#{}) ({})\n",
            ancora(nome),
            itens.len()
        ));
    }
    for (i, itens) in &grupos {
        let (nome, desc) = SECOES[*i];
        s.push_str(&format!("\n## {nome}\n\n{desc}\n\n"));
        for (rel, t) in itens {
            s.push_str(&format!(
                "- [{t}]({}) · `{rel}`\n",
                link_a_partir_de_docs(rel)
            ));
        }
    }
    s
}

/// Resumo das 5 famílias do manifesto e dos obrigatórios da camada 5 (F33, 33.14).
fn familias(raiz: &Path) -> String {
    use zylos_documentos::indice::nome_do_tipo;
    let ind = zylos_documentos::Indice::montar(raiz);
    let mut s = String::from(
        "## Famílias do manifesto\n\n\
         Os documentos do [manifesto](CONCEITOS-DESENVOLVIMENTO-IA.md) em 5 famílias (crate \
         `zylos-documentos`, também em `GET /api/v1/manifesto/documentos`). Operacionais e memória do projeto \
         o zylos corrige sozinho depois do portão; contratos, plano e prova e o manifesto só com \
         aprovação. Os runbooks YAML do SOAR e os playbooks SOAR em JSON entram nas contas.\n\n\
         | Família | Documentos | Tipos |\n|---|---|---|\n",
    );
    for f in ind.resumo() {
        let tipos: Vec<String> = f
            .por_tipo
            .iter()
            .map(|(t, n)| format!("{} {n}", nome_do_tipo(*t)))
            .collect();
        s.push_str(&format!(
            "| {} | {} | {} |\n",
            f.nome,
            f.total,
            tipos.join(", ")
        ));
    }
    s.push_str(&format!(
        "| Referência (fora das famílias) | {} | guias, README de pacote, pesquisa, histórico |\n\n",
        ind.fora_das_familias()
    ));
    let falta = ind.obrigatorios_faltando();
    if falta.is_empty() {
        s.push_str("Obrigatórios da camada 5: todos presentes.\n\n");
    } else {
        s.push_str(&format!(
            "Obrigatórios da camada 5 que faltam: {}.\n\n",
            falta
                .iter()
                .map(|f| format!("`{f}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    s
}

/// Âncora no estilo do GitHub: minúsculas, sem pontuação, espaços viram hífen.
fn ancora(titulo: &str) -> String {
    titulo
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                Some(c)
            } else if c == ' ' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

pub fn rodar_indice(mut args: Vec<String>) -> Result<()> {
    let conferir = crate::chave(&mut args, "--conferir");
    let raiz = crate::raiz();
    let novo = gerar_indice(&raiz);
    let caminho: PathBuf = raiz.join(INDICE);
    if conferir {
        let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
        if atual.replace("\r\n", "\n") != novo {
            bail!("{INDICE} está desatualizado: rode `cargo xtask indice`");
        }
        println!("{INDICE} em dia");
        return Ok(());
    }
    std::fs::write(&caminho, &novo).with_context(|| format!("gravar {INDICE}"))?;
    println!("{INDICE} gravado");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_documento_tem_secao_e_titulo() {
        assert_eq!(secao("PRD.md"), 1);
        assert_eq!(secao("runbooks/x.md"), 7);
        assert_eq!(secao("playbooks/pop-y.md"), 9);
        assert_eq!(secao("docs/canais.md"), 11);
        assert_eq!(secao("skills/prd-author/SKILL.md"), 12);
        assert_eq!(titulo("```\n# não\n```\n# Sim\n", "a.md"), "Sim");
        assert_eq!(secao("runbooks/pot-x.md"), 9);
        assert_eq!(ancora("Operação: POPs e POTs"), "operação-pops-e-pots");
    }

    #[test]
    fn documento_solto_e_link_sem_volta_acusam() {
        let docs = |v: &[(&str, &[&str])]| {
            v.iter()
                .map(|(d, l)| (d.to_string(), l.iter().map(|x| x.to_string()).collect()))
                .collect()
        };
        assert!(soltos(&docs(&[("a.md", &["b.md"]), ("b.md", &["a.md"])])).is_empty());
        let v = soltos(&docs(&[("a.md", &["b.md"]), ("b.md", &[])]));
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v[0].starts_with("b.md: falta o link de volta para a.md"));
        assert!(v[1].starts_with("b.md: não aponta"));
    }

    #[test]
    fn alvo_do_link_sai_da_pasta_do_documento() {
        let a = |de, para| alvo(de, para).unwrap_or_default();
        assert_eq!(
            a("docs/soar/x.md", "../../runbooks/y.md#z"),
            "runbooks/y.md"
        );
        assert_eq!(a("runbooks/x.md", "./y%20z.md"), "runbooks/y z.md");
    }

    #[test]
    fn repositorio_com_documentos_ligados_e_readme_em_todo_pacote() {
        let raiz = crate::raiz();
        let mut v = soltos(&operacionais(&raiz));
        v.extend(pacotes_sem_readme(&raiz));
        assert!(v.is_empty(), "rode `cargo xtask links`:\n{}", v.join("\n"));
    }

    /// O repositório inteiro, sem link relativo quebrado. É este teste que põe a checagem no CI.
    #[test]
    fn repositorio_sem_links_quebrados() {
        let q = quebrados(&crate::raiz());
        let lista: Vec<String> = q
            .iter()
            .map(|x| format!("{} -> {}", x.arquivo, x.destino))
            .collect();
        assert!(
            lista.is_empty(),
            "links quebrados (conserte ou rode `cargo xtask links`):\n{}",
            lista.join("\n")
        );
    }
}
