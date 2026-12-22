//! Onde os checkpoints ficam: na memória (testes, rodadas curtas) ou numa pasta, uma linha
//! JSON por checkpoint em `<pasta>/<thread>.jsonl` (sobrevive a reinício).

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::Checkpoint;

pub trait Guardiao: Send + Sync {
    fn guardar(&self, c: &Checkpoint) -> Result<(), String>;
    /// Os checkpoints da thread na ordem em que foram criados.
    fn listar(&self, thread: &str) -> Vec<Checkpoint>;
    fn obter(&self, thread: &str, id: &str) -> Option<Checkpoint> {
        self.listar(thread).into_iter().find(|c| c.id == id)
    }
    /// As threads que existem.
    fn threads(&self) -> Vec<String>;
}

#[derive(Default)]
pub struct GuardiaoNaMemoria(Mutex<HashMap<String, Vec<Checkpoint>>>);

impl Guardiao for GuardiaoNaMemoria {
    fn guardar(&self, c: &Checkpoint) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(c.thread.clone())
            .or_default()
            .push(c.clone());
        Ok(())
    }
    fn listar(&self, thread: &str) -> Vec<Checkpoint> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(thread)
            .cloned()
            .unwrap_or_default()
    }
    fn threads(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .keys()
            .cloned()
            .collect();
        v.sort();
        v
    }
}

/// Uma pasta com um `.jsonl` por thread. O nome da thread vira nome de arquivo com `/` e
/// caracteres estranhos trocados, então threads de subgrafo (`pai/no`) ficam ao lado.
pub struct GuardiaoEmPasta {
    pasta: PathBuf,
    trava: Mutex<()>,
}

impl GuardiaoEmPasta {
    pub fn novo(pasta: impl Into<PathBuf>) -> Result<Self, String> {
        let pasta = pasta.into();
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        Ok(GuardiaoEmPasta {
            pasta,
            trava: Mutex::new(()),
        })
    }

    fn arquivo(&self, thread: &str) -> PathBuf {
        let nome: String = thread
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                    c
                } else {
                    '~'
                }
            })
            .collect();
        self.pasta.join(format!("{nome}.jsonl"))
    }
}

impl Guardiao for GuardiaoEmPasta {
    fn guardar(&self, c: &Checkpoint) -> Result<(), String> {
        let _t = self.trava.lock().unwrap_or_else(|e| e.into_inner());
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.arquivo(&c.thread))
            .map_err(|e| e.to_string())?;
        let mut linha = serde_json::to_string(c).map_err(|e| e.to_string())?;
        linha.push('\n');
        f.write_all(linha.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_data().map_err(|e| e.to_string())
    }

    fn listar(&self, thread: &str) -> Vec<Checkpoint> {
        std::fs::read_to_string(self.arquivo(thread))
            .unwrap_or_default()
            .lines()
            // Uma linha cortada por queda no meio da escrita é ignorada.
            .filter_map(|l| serde_json::from_str::<Checkpoint>(l).ok())
            .filter(|c| c.thread == thread)
            .collect()
    }

    fn threads(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&self.pasta)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.extension()? != "jsonl" {
                    return None;
                }
                let l = std::fs::read_to_string(&p).ok()?;
                let primeira = l
                    .lines()
                    .find_map(|x| serde_json::from_str::<Checkpoint>(x).ok())?;
                Some(primeira.thread)
            })
            .collect();
        v.sort();
        v
    }
}
