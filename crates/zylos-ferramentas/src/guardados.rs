//! O que a pessoa manda guardar com um nome (sites aprendidos, roteiros de site).

use std::marker::PhantomData;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::Contexto;

/// De quem é o que se guarda.
pub fn dono_do_contexto(ctx: &Contexto) -> String {
    dono_de(ctx.tenant.as_deref(), ctx.dono.as_deref())
}

/// A mesma chave de dono, para quem não está numa execução (as telas).
pub fn dono_de(tenant: Option<&str>, dono: Option<&str>) -> String {
    serde_json::json!([tenant, dono]).to_string()
}

/// Um arquivo JSON por nome, numa pasta por pessoa.
pub struct Guardados<T> {
    pasta: PathBuf,
    tipo: PhantomData<fn() -> T>,
}

impl<T: Serialize + DeserializeOwned> Guardados<T> {
    pub fn nova(pasta: PathBuf) -> Self {
        Self {
            pasta,
            tipo: PhantomData,
        }
    }

    fn pasta_do_dono(&self, dono: &str) -> PathBuf {
        let h = Sha256::digest(dono.as_bytes());
        let hex: String = h.iter().take(16).map(|b| format!("{b:02x}")).collect();
        self.pasta.join(hex)
    }

    fn arquivo(&self, dono: &str, nome: &str) -> Result<PathBuf, String> {
        let valido = (1..=60).contains(&nome.len())
            && nome
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'));
        if !valido {
            return Err("o nome só aceita letras minúsculas sem acento, números, _ e -".into());
        }
        Ok(self.pasta_do_dono(dono).join(format!("{nome}.json")))
    }

    pub fn gravar(&self, dono: &str, nome: &str, a: &T) -> Result<(), String> {
        let destino = self.arquivo(dono, nome)?;
        let texto = serde_json::to_vec_pretty(a).map_err(|e| e.to_string())?;
        // Grava ao lado e troca: quem lê no meio vê a versão antiga inteira.
        let quem = (std::process::id(), std::thread::current().id());
        let novo = destino.with_extension(format!("{quem:?}.novo"));
        std::fs::create_dir_all(self.pasta_do_dono(dono))
            .and_then(|()| std::fs::write(&novo, texto))
            .and_then(|()| std::fs::rename(&novo, &destino))
            .map_err(|e| format!("não consegui guardar: {e}"))
    }

    pub fn ler(&self, dono: &str, nome: &str) -> Option<T> {
        let texto = std::fs::read(self.arquivo(dono, nome).ok()?).ok()?;
        serde_json::from_slice(&texto).ok()
    }

    pub fn listar(&self, dono: &str) -> Vec<(String, T)> {
        let mut v: Vec<(String, T)> = std::fs::read_dir(self.pasta_do_dono(dono))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let nome = e.file_name().to_str()?.strip_suffix(".json")?.to_string();
                let a = self.ler(dono, &nome)?;
                Some((nome, a))
            })
            .collect();
        v.sort_by(|x, y| x.0.cmp(&y.0));
        v
    }

    pub fn apagar(&self, dono: &str, nome: &str) -> Result<bool, String> {
        match std::fs::remove_file(self.arquivo(dono, nome)?) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("não consegui apagar: {e}")),
        }
    }
}
