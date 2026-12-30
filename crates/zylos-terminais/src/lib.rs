//! Crate `zylos-terminais`: terminais vivos (PTY) para agentes de terceiros.
//!
//! Um agente de CLI roda num PTY aberto pelo serviço, não na janela: fechar a
//! janela não mata o processo, e o painel consegue mostrar "esperando você"
//! quando o agente para numa pergunta. O `Gerente` é o dono dos terminais
//! vivos; o estado de cada um sai de um `Manifesto` de padrões.

pub mod comando;
pub mod estado;
mod firme;
pub mod marcas;
mod saida;
mod tela;
pub mod terminal;

pub use estado::{embutidos, escolher, ler_pasta, sem_ansi, Detector, Estado, Manifesto};
pub use saida::Saida;
pub use terminal::{Info, Pedido, Resultado, Terminal};

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Máximo de terminais vivos do serviço quando ninguém define outro.
const LIMITE_PADRAO: usize = 16;

/// Mensagem de erro quando o limite de terminais vivos é atingido.
pub const LIMITE_DE_TERMINAIS: &str = "limite de terminais";

/// O dono dos terminais vivos: abre, lista, pega e fecha.
pub struct Gerente {
    /// Terminais vivos na ordem de criação (uma trava só: limite e ordem não se separam).
    terminais: Mutex<Vec<(String, Arc<Terminal>)>>,
    /// Manifestos vindos de TOML; têm prioridade sobre os embutidos.
    extras: Vec<Manifesto>,
    /// Máximo de terminais vivos ao mesmo tempo.
    limite: usize,
    /// Contador dos ids `t-<n>`: cresce e nunca repete.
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
            terminais: Mutex::new(Vec::new()),
            extras,
            limite: limite.max(1),
            seq: AtomicU64::new(0),
        }
    }

    /// Trava a lista; uma trava envenenada continua usável (um pânico não derruba o serviço).
    fn lista(&self) -> MutexGuard<'_, Vec<(String, Arc<Terminal>)>> {
        self.terminais.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Abre um terminal com id `t-<n>` crescente; passou do limite → Err.
    /// A trava fica tomada durante a abertura para dois pedidos juntos não passarem do limite.
    pub fn abrir(&self, p: Pedido) -> Result<Info, String> {
        let mut lista = self.lista();
        if lista.len() >= self.limite {
            return Err(LIMITE_DE_TERMINAIS.to_string());
        }
        let manifesto = escolher(&p.programa, &self.extras);
        let n = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let t = Terminal::abrir(format!("t-{n}"), p, manifesto)?;
        let info = t.info();
        lista.push((info.id.clone(), Arc::new(t)));
        Ok(info)
    }

    /// Info de todos os terminais, na ordem de criação.
    pub fn listar(&self) -> Vec<Info> {
        self.lista().iter().map(|(_, t)| t.info()).collect()
    }

    /// Marca o fim do terminal como visto; sem terminal ou sem fim, Err.
    pub fn marcar_visto(&self, id: &str) -> Result<(), String> {
        let t = self.pegar(id).ok_or_else(|| format!("sem terminal {id}"))?;
        t.marcar_visto()
    }

    /// O terminal com esse id, se ainda está vivo.
    pub fn pegar(&self, id: &str) -> Option<Arc<Terminal>> {
        self.lista()
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, t)| Arc::clone(t))
    }

    /// Tira o terminal da lista e mata o programa (se matar falhar, o `Drop` tenta de novo).
    pub fn fechar(&self, id: &str) -> Result<(), String> {
        let t = {
            let mut lista = self.lista();
            let pos = lista
                .iter()
                .position(|(i, _)| i == id)
                .ok_or_else(|| format!("sem terminal {id}"))?;
            lista.remove(pos).1
        };
        t.matar()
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
