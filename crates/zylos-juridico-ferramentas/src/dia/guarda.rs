//! Os arquivos do painel do dia e a trava que os protege. Toda mudança passa por [`mudar`], que
//! lê e grava sob a mesma trava: quem lê solto e grava depois apaga a ação de quem gravou no meio.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};

use super::{Acontecimento, FontesGuardadas, ProcessoGuardado, Registro};
use crate::pje::estado::{criar_pasta, gravar_json, ler_json};

/// Item concluído, ou visto e sem prazo conferido, sai do arquivo depois disto.
const DIAS_GUARDADOS: i64 = 180;

#[derive(Debug, Default)]
pub(super) struct Dados {
    pub registros: Vec<Registro>,
    /// Pelo número formatado, o mesmo texto que os registros usam.
    pub processos: BTreeMap<String, ProcessoGuardado>,
    pub fontes: FontesGuardadas,
}

/// Solta ao cair o arquivo devolvido.
pub(crate) fn trancar(pasta: &Path) -> Result<File> {
    criar_pasta(pasta)?;
    let trava = abrir_trava(&pasta.join("registros.lock"))?;
    trava.lock().context("trancando registros.lock")?;
    Ok(trava)
}

pub(super) fn abrir_trava(caminho: &Path) -> Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(caminho)
        .with_context(|| format!("abrindo {}", caminho.display()))
}

fn ler_arquivos(pasta: &Path) -> Result<Dados> {
    Ok(Dados {
        registros: ler_json(&pasta.join("registros.json"))?.unwrap_or_default(),
        processos: ler_json(&pasta.join("processos.json"))?.unwrap_or_default(),
        fontes: ler_json(&pasta.join("fontes.json"))?.unwrap_or_default(),
    })
}

pub(super) fn ler(pasta: &Path) -> Result<Dados> {
    let _trava = trancar(pasta)?;
    ler_arquivos(pasta)
}

/// Se `f` falhar, nada é gravado. As fontes vão por último: a hora da consulta boa só vale
/// depois que o que ela trouxe está no disco.
pub(super) fn mudar<T>(pasta: &Path, f: impl FnOnce(&mut Dados) -> Result<T>) -> Result<T> {
    let _trava = trancar(pasta)?;
    let mut dados = ler_arquivos(pasta)?;
    let resultado = f(&mut dados)?;
    let hoje = chrono::Local::now().date_naive();
    dados.registros.retain(|r| {
        let resolvido = r.concluido_em.is_some() || (r.visto && r.conferido.is_none());
        !resolvido || (hoje - r.data).num_days() <= DIAS_GUARDADOS
    });
    gravar_json(&pasta.join("registros.json"), &dados.registros)?;
    gravar_json(&pasta.join("processos.json"), &dados.processos)?;
    gravar_json(&pasta.join("fontes.json"), &dados.fontes)?;
    Ok(resultado)
}

pub(super) fn anotar(pasta: &Path, linha: &Acontecimento) -> Result<()> {
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(pasta.join("acoes.log.jsonl"))
        .context("abrindo acoes.log.jsonl")?;
    writeln!(log, "{}", serde_json::to_string(linha)?)?;
    log.sync_all()?;
    Ok(())
}
