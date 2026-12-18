//! Crate `zylos-terminais`: terminais vivos (PTY) para agentes de terceiros.
//!
//! Um agente de CLI roda num PTY aberto pelo serviço, não na janela: fechar a
//! janela não mata o processo, e o painel consegue mostrar "esperando você"
//! quando o agente para numa pergunta. O `Gerente` é o dono dos terminais
//! vivos; o estado de cada um sai de um `Manifesto` de padrões.

pub mod estado;
mod saida;
pub mod terminal;

pub use estado::{embutidos, escolher, ler_pasta, sem_ansi, Detector, Estado, Manifesto};
pub use saida::Saida;
pub use terminal::{Info, Pedido, Terminal};

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Máximo de terminais vivos do serviço quando ninguém define outro.
const LIMITE_PADRAO: usize = 16;

/// O dono dos terminais vivos: abre, lista, pega e fecha.
pub struct Gerente {
    /// Terminais vivos, chaveados pelo id.
    terminais: Mutex<HashMap<String, Arc<Terminal>>>,
    /// Ids na ordem de criação (`HashMap` não guarda ordem).
    ordem: Mutex<Vec<String>>,
    /// Manifestos vindos de TOML; têm prioridade sobre os embutidos.
    extras: Vec<Manifesto>,
    /// Máximo de terminais vivos ao mesmo tempo.
    limite: usize,
    /// Contador dos ids "t-<n>": cresce e nunca repete.
    seq: AtomicU64,
}

impl Gerente {
    /// Gerente com os manifestos extras e o limite padrão de 16 terminais.
    pub fn novo(extras: Vec<Manifesto>) -> Self {
        Self::com_limite(extras, LIMITE_PADRAO)
    }

    /// Gerente com limite próprio de terminais vivos (mínimo 1).
    pub fn com_limite(extras: Vec<Manifesto>, limite: usize) -> Self {
        Gerente {
            terminais: Mutex::new(HashMap::new()),
            ordem: Mutex::new(Vec::new()),

            extras,
            limite: limite.max(1),
            seq: AtomicU64::new(0),
        }
    }

    /// Trava o mapa dos terminais.
    fn mapa(&self) -> MutexGuard<'_, HashMap<String, Arc<Terminal>>> {
        self.terminais.lock().expect("mapa de terminais travado")
    }

    /// Abre um terminal com id"t-<n>" crescente; passou do limite → Err.
    pub fn abrir(&self, p: Pedido) -> Result<Info, String> {
        if self.mapa().len() >= self.limite {
            return Err("limite de terminais".to_string());
        }
        let manifesto = escolher(&p.programa, &self.extras);
        let n = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let t = Terminal::abrir(format!("t-{n}"), p, manifesto)?;
        let info = t.info();
        self.mapa().insert(info.id.clone(), Arc::new(t));
        self.ordem
            .lock()
            .expect("ordem travada")
            .push(info.id.clone());
        Ok(info)
    }

    /// Info de todos os terminais, na ordem de criação.
    pub fn listar(&self) -> Vec<Info> {
        let mapa = self.mapa();
        let ids = self.ordem.lock().expect("ordem travada");
        ids.iter()
            .filter_map(|id| mapa.get(id).map(|t| t.info()))
            .collect()
    }

    /// O terminal com esse id, se ainda está vivo.
    pub fn pegar(&self, id: &str) -> Option<Arc<Terminal>> {
        self.mapa().get(id).cloned()
    }

    /// Mata o terminal e o tira do mapa.
    pub fn fechar(&self, id: &str) -> Result<(), String> {
        let t = self
            .mapa()
            .remove(id)
            .ok_or_else(|| format!("sem terminal {id}"))?;
        t.matar()?;
        self.ordem
            .lock()
            .expect("ordem travada")
            .retain(|i| i != id);
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;

    /// Um PTY simples que dorme 5 s (só existe em unix).
    fn pedido() -> Pedido {
        Pedido {
            programa: "sh".into(),
            args: vec!["-c".into(), "sleep 5".into()],
            pasta: PathBuf::from("/"),
            env: vec![],
            linhas: 24,
            colunas: 80,
        }
    }

    #[cfg(unix)]
    #[test]
    fn abrir_listar_fechar() {
        let g = Gerente::novo(vec![]);
        let info = g.abrir(pedido()).expect("abrir");
        assert_eq!(info.id, "t-1");
        assert_eq!(info.programa, "sh");
        assert_eq!(info.manifesto, "generico");
        assert_eq!(g.listar().len(), 1);
        assert!(g.pegar("t-1").is_some());
        g.fechar("t-1").expect("fechar");
        assert!(g.pegar("t-1").is_none());
        assert!(g.listar().is_empty());
        assert!(g.fechar("t-1").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn ids_crescem_e_limite() {
        let g = Gerente::com_limite(vec![], 2);
        assert_eq!(g.abrir(pedido()).expect("primeiro").id, "t-1");
        assert_eq!(g.abrir(pedido()).expect("segundo").id, "t-2");
        let erro = g.abrir(pedido()).expect_err("terceiro passa do limite");
        assert!(erro.contains("limite"), "mensagem: {erro}");
        assert_eq!(g.listar().len(), 2);
        for id in ["t-1", "t-2"] {
            g.fechar(id).expect("fechar");
        }
    }
}
