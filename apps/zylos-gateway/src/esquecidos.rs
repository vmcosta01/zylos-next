//! F110.3: o que foi esquecido continua esquecido depois de restaurar uma cópia antiga.
//!
//! Cada pedido de esquecer fica em `<dados>/esquecidos.livro`, cifrado com a chave das cópias
//! ([`crate::backup_chave`]): o nome não aparece no disco, e o arquivo sozinho não o conta.
//! Restaurar junta a lista daqui com a da cópia e deixa `<dados>/esquecer.pendente`, só com uma
//! data; na partida seguinte, antes de atender, o gateway aplica de novo os pedidos feitos
//! depois dela.
//!
//! Num computador novo só há a lista que veio na cópia: um pedido feito depois dela, no
//! computador perdido, não é conhecido.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use zylos_vault::copia::Chave;

use crate::backup_chave::Guardada;
use crate::identidade::Identidade;

const LIVRO: &str = "esquecidos.livro";
const PENDENTE: &str = "esquecer.pendente";
/// O pedido feito enquanto a cópia era gravada pode não ter entrado nela.
const FOLGA: Duration = Duration::hours(1);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pedido {
    pub em: DateTime<Utc>,
    pub quem: Identidade,
    pub nomes: Vec<String>,
    pub manter: HashSet<String>,
}

static ANOTANDO: Mutex<()> = Mutex::new(());

fn ler(pasta: &Path, chave: &Chave) -> Result<Vec<Pedido>, String> {
    let b = match std::fs::read(pasta.join(LIVRO)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{LIVRO}: {e}")),
    };
    let claro = chave.decifrar(&b).map_err(|e| format!("{LIVRO}: {e}"))?;
    serde_json::from_slice(&claro).map_err(|e| format!("{LIVRO}: {e}"))
}

fn gravar(pasta: &Path, chave: &Chave, pedidos: &[Pedido]) -> Result<(), String> {
    let claro = serde_json::to_vec(pedidos).map_err(|e| e.to_string())?;
    let cifrado = chave.cifrar(&claro).map_err(|e| e.to_string())?;
    let trocar = || -> std::io::Result<()> {
        let mut t = tempfile::NamedTempFile::new_in(pasta)?;
        std::io::Write::write_all(&mut t, &cifrado)?;
        t.as_file().sync_all()?;
        t.persist(pasta.join(LIVRO))?;
        Ok(())
    };
    trocar().map_err(|e| format!("{LIVRO}: {e}"))
}

/// Guarda o pedido. Vem antes de esquecer: o que falha no meio também vale na restauração.
pub fn anotar(pasta: &Path, pedido: Pedido) -> Result<(), String> {
    let _vez = ANOTANDO.lock().unwrap_or_else(PoisonError::into_inner);
    let chave = Guardada::ler_ou_criar(pasta)?.chave;
    let mut pedidos = ler(pasta, &chave)?;
    pedidos.push(pedido);
    gravar(pasta, &chave, &pedidos)
}

/// Junta em `nova` (a pasta que vai tomar o lugar de `pasta`) as duas listas, e marca o que
/// reaplicar. `da_copia`: a chave que abriu a cópia, se ela estava trancada. Devolve um aviso se
/// a lista que veio na cópia não pôde ser lida.
pub fn ao_restaurar(
    pasta: &Path,
    nova: &Path,
    da_copia: Option<&Chave>,
    copia_de: &str,
) -> Result<Option<String>, String> {
    let Some(fica) = Guardada::ler(nova)?.map(|g| g.chave) else {
        // Sem chave nenhuma, a lista da cópia, se veio, não abre.
        return Ok(descartar(nova));
    };
    let da_copia = da_copia.unwrap_or(&fica);
    let (mut pedidos, aviso) = match ler(nova, da_copia).or_else(|_| ler(nova, &fica)) {
        Ok(p) => (p, None),
        Err(_) => (Vec::new(), descartar(nova)),
    };
    for p in ler(pasta, &fica)? {
        if !pedidos.contains(&p) {
            pedidos.push(p);
        }
    }
    let _ = std::fs::remove_file(nova.join(PENDENTE));
    if pedidos.is_empty() {
        return Ok(aviso);
    }
    gravar(nova, &fica, &pedidos)?;
    let desde = DateTime::parse_from_rfc3339(copia_de)
        .map_err(|e| format!("data da cópia: {e}"))?
        .to_utc()
        - FOLGA;
    // Restaurar duas vezes antes de abrir o zylos: vale a data mais antiga das duas.
    let desde = pendente_desde(pasta)?.map_or(desde, |d| d.min(desde));
    if pedidos.iter().any(|p| p.em > desde) {
        std::fs::write(nova.join(PENDENTE), desde.to_rfc3339()).map_err(|e| e.to_string())?;
    }
    Ok(aviso)
}

fn descartar(nova: &Path) -> Option<String> {
    std::fs::remove_file(nova.join(LIVRO)).ok()?;
    Some(
        "a lista do que você mandou esquecer não abre neste computador: se algum nome esquecido \
         voltou, esqueça de novo"
            .into(),
    )
}

fn pendente_desde(pasta: &Path) -> Result<Option<DateTime<Utc>>, String> {
    match std::fs::read_to_string(pasta.join(PENDENTE)) {
        Ok(t) => DateTime::parse_from_rfc3339(t.trim())
            .map(|d| Some(d.to_utc()))
            .map_err(|e| format!("{PENDENTE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{PENDENTE}: {e}")),
    }
}

pub fn ha_pendente(pasta: &Path) -> bool {
    pasta.join(PENDENTE).exists()
}

/// Os pedidos a aplicar de novo depois de uma restauração.
pub fn pendentes(pasta: &Path) -> Result<Vec<Pedido>, String> {
    let Some(desde) = pendente_desde(pasta)? else {
        return Ok(Vec::new());
    };
    let chave = Guardada::ler(pasta)?
        .ok_or("falta a chave que abre a lista do que foi esquecido")?
        .chave;
    let mut pedidos = ler(pasta, &chave)?;
    pedidos.retain(|p| p.em > desde);
    Ok(pedidos)
}

pub fn concluir(pasta: &Path) -> Result<(), String> {
    std::fs::remove_file(pasta.join(PENDENTE)).map_err(|e| format!("{PENDENTE}: {e}"))
}
