//! `cargo xtask deriva`: auditor de deriva entre documento e código (F33, 33.16).
//!
//! Sem argumento, confere a catraca: falha se aparecer erro de deriva que não está na linha de
//! base `docs/deriva/base.txt` (documento novo ou editado que cita arquivo, pacote, binário,
//! comando do xtask ou referência que não existe). A mesma conferência roda como teste
//! (`cargo test -p xtask`), então o CI pega deriva nova. `--base` regrava a linha de base (rode
//! depois de corrigir documentos: a lista só diminui). `--relatorio ARQ` grava o relatório em
//! markdown e `--json ARQ` em JSON (o noturno anexa os dois).

use std::collections::BTreeSet;

use anyhow::{bail, Context, Result};
use zylos_documentos::{deriva, Indice};

pub(crate) const BASE: &str = "docs/deriva/base.txt";

pub(crate) fn relatorio(raiz: &std::path::Path) -> deriva::Relatorio {
    deriva::auditar(raiz, &Indice::montar(raiz))
}

pub(crate) fn base(raiz: &std::path::Path) -> BTreeSet<String> {
    std::fs::read_to_string(raiz.join(BASE))
        .map(|t| deriva::ler_linha_de_base(&t))
        .unwrap_or_default()
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let regravar = crate::chave(&mut args, "--base");
    let md = crate::opcao(&mut args, "--relatorio")?;
    let json = crate::opcao(&mut args, "--json")?;
    let raiz = crate::raiz();
    let r = relatorio(&raiz);
    println!(
        "{} documentos auditados: {} erros e {} avisos de deriva",
        r.documentos_auditados,
        r.erros(),
        r.avisos()
    );
    for (t, n) in r.por_tipo() {
        println!("  {}: {n}", t.nome());
    }
    if let Some(p) = md {
        std::fs::write(&p, r.markdown()).with_context(|| format!("gravar {p}"))?;
        println!("relatório em {p}");
    }
    if let Some(p) = json {
        std::fs::write(&p, serde_json::to_string_pretty(&r)?)
            .with_context(|| format!("gravar {p}"))?;
        println!("JSON em {p}");
    }
    if regravar {
        let p = raiz.join(BASE);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&p, r.linha_de_base()).with_context(|| format!("gravar {BASE}"))?;
        println!("{BASE} regravada");
        return Ok(());
    }
    let novos = r.novos_erros(&base(&raiz));
    if !novos.is_empty() {
        for a in &novos {
            eprintln!(
                "{}:{}: {} `{}`: {}",
                a.documento,
                a.linha,
                a.tipo.nome(),
                a.referencia,
                a.detalhe
            );
        }
        bail!(
            "{} erro(s) de deriva novos: corrija o documento (ou o código) ou, se for de propósito, rode `cargo xtask deriva --base`",
            novos.len()
        );
    }
    println!("catraca ok: nenhuma deriva nova");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// A catraca no CI: documento novo ou editado não pode citar o que não existe.
    #[test]
    fn repositorio_sem_deriva_nova() {
        let raiz = crate::raiz();
        let r = relatorio(&raiz);
        assert!(
            r.documentos_auditados > 100,
            "auditou {}",
            r.documentos_auditados
        );
        let b = base(&raiz);
        let novos: Vec<String> = r
            .novos_erros(&b)
            .iter()
            .map(|a| {
                format!(
                    "{}:{}: {} `{}`",
                    a.documento,
                    a.linha,
                    a.tipo.nome(),
                    a.referencia
                )
            })
            .collect();
        assert!(
            novos.is_empty(),
            "deriva nova (corrija ou rode `cargo xtask deriva --base`):\n{}",
            novos.join("\n")
        );
    }
}
