//! Uma busca por vez para o mesmo pedido (F62.7).
//!
//! Pedidos iguais que chegam juntos (a mesma página, o mesmo documento) esperam a busca que
//! já está em andamento em vez de abrir outra. Quando a busca termina, a chave sai da tabela:
//! o próximo pedido busca de novo, então resultado velho nunca é servido. Se quem buscava foi
//! cancelado no meio, quem esperava tenta de novo (um deles vira o novo buscador).

use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tokio::sync::watch;

type Entrada<V> = (u64, watch::Receiver<Option<V>>);

/// Tabela de buscas em andamento, por chave.
pub struct EmVoo<K, V> {
    em_andamento: Mutex<HashMap<K, Entrada<V>>>,
    geracao: AtomicU64,
}

impl<K, V> Default for EmVoo<K, V> {
    fn default() -> Self {
        EmVoo {
            em_andamento: Mutex::new(HashMap::new()),
            geracao: AtomicU64::new(0),
        }
    }
}

impl<K: Hash + Eq + Clone, V: Clone> EmVoo<K, V> {
    /// Devolve o resultado de `buscar` para `chave`, juntando-se a uma busca igual que já
    /// esteja em andamento.
    pub async fn obter<F, Fut>(&self, chave: K, buscar: F) -> V
    where
        F: Fn() -> Fut,
        Fut: Future<Output = V>,
    {
        loop {
            let (geracao, mut rx) = match self.entrar(&chave) {
                Papel::Buscador(geracao, tx) => {
                    let _saida = Saida {
                        tabela: self,
                        chave: &chave,
                        geracao,
                    };
                    let v = buscar().await;
                    let _ = tx.send(Some(v.clone()));
                    return v;
                }
                Papel::Espera(geracao, rx) => (geracao, rx),
            };
            let pronto = rx.wait_for(Option::is_some).await.map(|v| v.clone());
            match pronto {
                Ok(Some(v)) => return v,
                // O buscador foi cancelado sem resultado: tira a entrada morta e tenta de novo.
                _ => self.remover(&chave, geracao),
            }
        }
    }

    fn entrar(&self, chave: &K) -> Papel<V> {
        let mut tabela = self.em_andamento.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((geracao, rx)) = tabela.get(chave) {
            return Papel::Espera(*geracao, rx.clone());
        }
        let geracao = self.geracao.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = watch::channel(None);
        tabela.insert(chave.clone(), (geracao, rx));
        Papel::Buscador(geracao, tx)
    }

    /// Tira a entrada só se ainda for a mesma busca (outra pode já ter começado).
    fn remover(&self, chave: &K, geracao: u64) {
        let mut tabela = self.em_andamento.lock().unwrap_or_else(|e| e.into_inner());
        if tabela.get(chave).is_some_and(|(g, _)| *g == geracao) {
            tabela.remove(chave);
        }
    }
}

enum Papel<V> {
    Buscador(u64, watch::Sender<Option<V>>),
    Espera(u64, watch::Receiver<Option<V>>),
}

/// Tira a busca da tabela quando o buscador termina ou é cancelado.
struct Saida<'a, K: Hash + Eq + Clone, V: Clone> {
    tabela: &'a EmVoo<K, V>,
    chave: &'a K,
    geracao: u64,
}

impl<K: Hash + Eq + Clone, V: Clone> Drop for Saida<'_, K, V> {
    fn drop(&mut self) {
        self.tabela.remover(self.chave, self.geracao);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    use std::time::Duration;

    async fn devagar(chamadas: &AtomicUsize, valor: u32) -> u32 {
        chamadas.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(50)).await;
        valor
    }

    #[tokio::test]
    async fn pedidos_iguais_juntos_fazem_uma_busca_so() {
        let tabela = Arc::new(EmVoo::<String, u32>::default());
        let chamadas = Arc::new(AtomicUsize::new(0));
        let mut tarefas = Vec::new();
        for _ in 0..10 {
            let (tabela, chamadas) = (tabela.clone(), chamadas.clone());
            tarefas.push(tokio::spawn(async move {
                tabela.obter("a".into(), || devagar(&chamadas, 7)).await
            }));
        }
        for t in tarefas {
            assert_eq!(t.await.unwrap(), 7);
        }
        assert_eq!(chamadas.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn chaves_diferentes_buscam_cada_uma() {
        let tabela = EmVoo::<&str, u32>::default();
        let chamadas = AtomicUsize::new(0);
        let (a, b) = tokio::join!(
            tabela.obter("a", || devagar(&chamadas, 1)),
            tabela.obter("b", || devagar(&chamadas, 2)),
        );
        assert_eq!((a, b), (1, 2));
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn depois_de_terminar_busca_de_novo() {
        let tabela = EmVoo::<&str, u32>::default();
        let chamadas = AtomicUsize::new(0);
        assert_eq!(tabela.obter("a", || devagar(&chamadas, 1)).await, 1);
        assert_eq!(tabela.obter("a", || devagar(&chamadas, 2)).await, 2);
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn buscador_cancelado_passa_a_vez_para_quem_espera() {
        let tabela = Arc::new(EmVoo::<&'static str, u32>::default());
        let chamadas = Arc::new(AtomicUsize::new(0));
        let lider = {
            let (tabela, chamadas) = (tabela.clone(), chamadas.clone());
            tokio::spawn(async move { tabela.obter("a", || devagar(&chamadas, 1)).await })
        };
        tokio::time::sleep(Duration::from_millis(10)).await;
        let seguidor = {
            let (tabela, chamadas) = (tabela.clone(), chamadas.clone());
            tokio::spawn(async move { tabela.obter("a", || devagar(&chamadas, 2)).await })
        };
        tokio::time::sleep(Duration::from_millis(10)).await;
        lider.abort();
        assert_eq!(seguidor.await.unwrap(), 2);
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
        assert!(tabela.em_andamento.lock().unwrap().is_empty());
    }
}
