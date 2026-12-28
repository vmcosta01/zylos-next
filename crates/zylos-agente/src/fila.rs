//! Fila de orientações (F39.12): a mensagem que a pessoa manda com a execução rodando nunca
//! se perde. Ela entra numa fila por execução, pode ser cancelada antes de chegar ao modelo e
//! entra na conversa na ordem em que chegou: uma por passo (`UmPorVez`, o padrão) ou todas de
//! uma vez (`Todos`). Com um [`DepositoFila`], também sobrevive a uma queda (34.10).

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

/// Como as orientações da fila entram na conversa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoFila {
    /// Todas as que esperam, no mesmo passo.
    Todos,
    /// A mais antiga, uma por passo.
    #[default]
    UmPorVez,
}

/// Uma orientação que ainda não entrou na conversa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemFila {
    /// Número para cancelar (único no processo, crescente).
    pub id: u64,
    pub texto: String,
    pub criada_em: chrono::DateTime<chrono::Utc>,
    /// A linha dela no disco; ao contrário do `id`, não muda quando o zylos reinicia.
    #[serde(skip)]
    pub chave: String,
}

/// Onde as orientações esperam em disco (34.10). A que entra na conversa sai de lá junto com
/// a gravação da execução ([`crate::duravel::Banco::salvar`]): uma queda no meio não perde
/// nem repete.
pub trait DepositoFila: Send + Sync {
    fn guardar(&self, execucao: &str, item: &ItemFila) -> Result<(), String>;
    /// Tira uma cancelada.
    fn apagar(&self, chave: &str) -> Result<(), String>;
}

/// As filas de orientação de todas as execuções de um agente.
#[derive(Default)]
pub struct FilaOrientacoes {
    deposito: Option<Arc<dyn DepositoFila>>,
    proximo: AtomicU64,
    itens: Mutex<HashMap<String, VecDeque<ItemFila>>>,
}

impl FilaOrientacoes {
    fn mapa(&self) -> std::sync::MutexGuard<'_, HashMap<String, VecDeque<ItemFila>>> {
        self.itens.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn com_deposito(mut self, d: Arc<dyn DepositoFila>) -> Self {
        self.deposito = Some(d);
        self
    }

    /// Põe uma orientação no fim da fila da execução. `None` = texto vazio.
    pub fn empurrar(&self, execucao: &str, texto: &str) -> Option<u64> {
        let texto = texto.trim();
        if texto.is_empty() {
            return None;
        }
        let item = ItemFila {
            id: self.proximo_id(),
            texto: texto.to_string(),
            criada_em: chrono::Utc::now(),
            chave: uuid::Uuid::new_v4().to_string(),
        };
        let id = item.id;
        // Antes da memória: quem a tira da fila já encontra a linha para apagar.
        if let Some(Err(erro)) = self.deposito.as_ref().map(|d| d.guardar(execucao, &item)) {
            tracing::warn!(%erro, execucao, "orientação só na memória: não foi para o disco");
        }
        self.por(execucao, item);
        Some(id)
    }

    fn proximo_id(&self) -> u64 {
        self.proximo.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn por(&self, execucao: &str, item: ItemFila) {
        self.mapa()
            .entry(execucao.to_string())
            .or_default()
            .push_back(item);
    }

    /// Devolve à fila as que estavam no disco quando o zylos caiu, na ordem.
    pub fn repor(&self, execucao: &str, itens: Vec<ItemFila>) {
        for item in itens {
            let id = self.proximo_id();
            self.por(execucao, ItemFila { id, ..item });
        }
    }

    /// Tira da fila o que entra agora na conversa, na ordem de chegada.
    pub fn retirar(&self, execucao: &str, modo: ModoFila) -> Vec<ItemFila> {
        let mut mapa = self.mapa();
        let Some(fila) = mapa.get_mut(execucao) else {
            return Vec::new();
        };
        let saem = match modo {
            ModoFila::UmPorVez => fila.pop_front().into_iter().collect(),
            ModoFila::Todos => fila.drain(..).collect(),
        };
        if fila.is_empty() {
            mapa.remove(execucao);
        }
        saem
    }

    /// O que ainda espera, na ordem.
    pub fn pendentes(&self, execucao: &str) -> Vec<ItemFila> {
        self.mapa()
            .get(execucao)
            .map(|f| f.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn tem(&self, execucao: &str) -> bool {
        self.mapa().get(execucao).is_some_and(|f| !f.is_empty())
    }

    /// Cancela as que casam com `pred`. Devolve quantas saíram.
    pub fn remover_onde(&self, execucao: &str, pred: impl Fn(&ItemFila) -> bool) -> usize {
        let mut mapa = self.mapa();
        let Some(fila) = mapa.get_mut(execucao) else {
            return 0;
        };
        let (saem, ficam): (VecDeque<_>, VecDeque<_>) = fila.drain(..).partition(|i| pred(i));
        if ficam.is_empty() {
            mapa.remove(execucao);
        } else {
            *fila = ficam;
        }
        drop(mapa);
        if let Some(d) = &self.deposito {
            for i in &saem {
                if let Err(erro) = d.apagar(&i.chave) {
                    tracing::warn!(%erro, execucao, "orientação cancelada continua no disco");
                }
            }
        }
        saem.len()
    }

    /// Cancela uma orientação pelo número. `false` = já entrou ou não existe.
    pub fn cancelar(&self, execucao: &str, id: u64) -> bool {
        self.remover_onde(execucao, |i| i.id == id) > 0
    }

    /// Esquece a fila da execução (ela terminou).
    pub fn descartar(&self, execucao: &str) {
        self.mapa().remove(execucao);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn textos(v: &[ItemFila]) -> Vec<&str> {
        v.iter().map(|i| i.texto.as_str()).collect()
    }

    fn com_tres() -> (FilaOrientacoes, [u64; 3]) {
        let f = FilaOrientacoes::default();
        let ids = ["a", "b", "c"].map(|t| f.empurrar("e1", t).unwrap());
        (f, ids)
    }

    #[test]
    fn um_por_vez_sai_em_ordem() {
        let (f, _) = com_tres();
        for t in ["a", "b", "c"] {
            assert_eq!(textos(&f.retirar("e1", ModoFila::UmPorVez)), [t]);
        }
        assert!(f.retirar("e1", ModoFila::UmPorVez).is_empty());
        assert!(!f.tem("e1"));
    }

    #[test]
    fn todos_sai_de_uma_vez() {
        let (f, _) = com_tres();
        assert_eq!(textos(&f.retirar("e1", ModoFila::Todos)), ["a", "b", "c"]);
        assert!(f.retirar("e1", ModoFila::Todos).is_empty());
    }

    #[test]
    fn cancelar_a_do_meio() {
        let (f, [_, b, _]) = com_tres();
        assert_eq!(f.remover_onde("e1", |i| i.id == b), 1);
        assert_eq!(textos(&f.pendentes("e1")), ["a", "c"]);
        assert!(!f.cancelar("e1", b), "já cancelada");
        assert!(!f.cancelar("e1", 9999));
        assert_eq!(textos(&f.retirar("e1", ModoFila::Todos)), ["a", "c"]);
    }

    #[test]
    fn vazia_nao_entra_e_execucoes_nao_se_misturam() {
        let f = FilaOrientacoes::default();
        assert_eq!(f.empurrar("e1", "   "), None);
        let a = f.empurrar("e1", "a").unwrap();
        let b = f.empurrar("e2", "b").unwrap();
        assert!(b > a);
        assert!(!f.cancelar("e2", a), "a orientação é de outra execução");
        assert_eq!(textos(&f.retirar("e2", ModoFila::Todos)), ["b"]);
        f.descartar("e1");
        assert!(!f.tem("e1"));
    }
}
