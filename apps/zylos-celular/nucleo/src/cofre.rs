use std::collections::HashMap;
use std::sync::Mutex;

use crate::ErroNucleo;

/// Nomes de entrada no cofre. Constantes para não digitar errado em dois lugares.
pub const VINCULO: &str = "vinculo";
pub const PIN: &str = "pin";
pub const AJUSTES: &str = "ajustes";

pub trait Cofre: Send + Sync {
    fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo>;
    fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo>;
    fn apagar(&self, nome: &str) -> Result<(), ErroNucleo>;
}

/// Cofre em memória: testes e desenvolvimento. Debug não mostra os valores.
#[derive(Default)]
pub struct CofreMemoria {
    entradas: Mutex<HashMap<String, String>>,
}

impl std::fmt::Debug for CofreMemoria {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CofreMemoria")
            .field(
                "entradas",
                &self.entradas.lock().map(|m| m.len()).unwrap_or(0),
            )
            .finish()
    }
}

impl Cofre for CofreMemoria {
    fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo> {
        let mut m = self
            .entradas
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        m.insert(nome.to_string(), valor.to_string());
        Ok(())
    }

    fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo> {
        let m = self
            .entradas
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        Ok(m.get(nome).cloned())
    }

    fn apagar(&self, nome: &str) -> Result<(), ErroNucleo> {
        let mut m = self
            .entradas
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        m.remove(nome);
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guardar_ler_apagar() {
        let c = CofreMemoria::default();
        assert_eq!(c.ler("x").unwrap(), None);
        c.guardar("x", "segredo").unwrap();
        assert_eq!(c.ler("x").unwrap().as_deref(), Some("segredo"));
        c.apagar("x").unwrap();
        assert_eq!(c.ler("x").unwrap(), None);
    }

    #[test]
    fn debug_nao_vaza_valor() {
        let c = CofreMemoria::default();
        c.guardar(PIN, "123456").unwrap();
        assert!(!format!("{c:?}").contains("123456"));
    }
}
