//! Cache de especialistas em RAM (tarefa 4 da Fase 3, item 68.5): orçamento de
//! bytes, despejo do menos usado recentemente e contagem de acertos.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Chave de um especialista: camada e índice do especialista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chave {
    /// Camada do modelo à qual o especialista pertence.
    pub camada: u16,
    /// Índice do especialista dentro da camada.
    pub especialista: u16,
}

/// Estatísticas de uso do cache.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Estatisticas {
    /// Número de pedidos atendidos a partir do cache.
    pub acertos: u64,
    /// Número de pedidos que exigiram carregamento.
    pub faltas: u64,
    /// Número de despejos de especialistas do cache.
    pub despejos: u64,
    /// Bytes atualmente ocupados pelos especialistas guardados.
    pub bytes_em_uso: usize,
    /// Especialistas guardados por adiantamento (lidos antes do pedido).
    pub adiantados: u64,
}

impl Estatisticas {
    /// Taxa de acerto entre 0.0 e 1.0; 0.0 quando não houve pedidos.
    pub fn taxa_de_acerto(&self) -> f64 {
        let total = self.acertos.saturating_add(self.faltas);
        if total == 0 {
            0.0
        } else {
            self.acertos as f64 / total as f64
        }
    }
}

/// Cache de especialistas em RAM com orçamento de bytes e despejo LRU.
#[derive(Debug)]
pub struct CacheEspecialistas {
    /// Orçamento máximo de bytes.
    orcamento: usize,
    /// Entradas guardadas, com a ordem de uso de cada uma.
    entradas: HashMap<Chave, (Arc<[u8]>, u64)>,
    /// Quantas vezes cada especialista foi pedido (acerto ou falta), para o
    /// perfil dos mais usados. Não conta adiantamentos.
    usos: HashMap<Chave, u64>,
    /// Índice da ordem de uso para despejo do menos recente.
    ordem: BTreeMap<u64, Chave>,
    /// Contador crescente de uso.
    proximo: u64,
    /// Estatísticas acumuladas.
    estatisticas: Estatisticas,
}

impl CacheEspecialistas {
    /// Cria um cache vazio com o orçamento de bytes dado.
    pub fn novo(orcamento_bytes: usize) -> Self {
        Self {
            orcamento: orcamento_bytes,
            entradas: HashMap::new(),
            usos: HashMap::new(),
            ordem: BTreeMap::new(),
            proximo: 1,
            estatisticas: Estatisticas::default(),
        }
    }

    /// Busca um especialista, carregando-o se necessário.
    ///
    /// Em acerto, marca a entrada como a mais recente. Em falta, chama
    /// `carregar`; se o pedaço for maior que o orçamento, devolve sem
    /// guardar. Caso contrário, despeja os menos recentes até caber e
    /// guarda. Se `carregar` falhar, nada muda além da falta contada.
    pub fn obter<E>(
        &mut self,
        chave: Chave,
        carregar: impl FnOnce() -> Result<Vec<u8>, E>,
    ) -> Result<Arc<[u8]>, E> {
        let usos = self.usos.entry(chave).or_insert(0);
        *usos = usos.saturating_add(1);
        if let Some((dados, _)) = self.entradas.get(&chave) {
            self.estatisticas.acertos = self.estatisticas.acertos.saturating_add(1);
            let dados = Arc::clone(dados);
            self.marcar_recente(chave);
            return Ok(dados);
        }

        self.estatisticas.faltas = self.estatisticas.faltas.saturating_add(1);
        let dados = carregar()?;
        Ok(self.inserir(chave, dados))
    }

    /// Guarda um especialista lido por adiantamento, sem contar acerto nem
    /// falta. Devolve `false` (e não muda nada) se a chave já está no cache
    /// ou se o pedaço é maior que o orçamento.
    pub fn guardar(&mut self, chave: Chave, dados: Vec<u8>) -> bool {
        if self.entradas.contains_key(&chave) || dados.len() > self.orcamento {
            return false;
        }
        self.inserir(chave, dados);
        self.estatisticas.adiantados = self.estatisticas.adiantados.saturating_add(1);
        true
    }

    /// Insere uma chave ausente, despejando os menos recentes até caber. Se
    /// o pedaço é maior que o orçamento, devolve-o sem guardar.
    fn inserir(&mut self, chave: Chave, dados: Vec<u8>) -> Arc<[u8]> {
        let tamanho = dados.len();
        if tamanho > self.orcamento {
            return Arc::from(dados.into_boxed_slice());
        }

        while self.estatisticas.bytes_em_uso.saturating_add(tamanho) > self.orcamento {
            let Some((_, despejada)) = self.ordem.pop_first() else {
                break;
            };
            if let Some((dados_despejados, _)) = self.entradas.remove(&despejada) {
                self.estatisticas.bytes_em_uso = self
                    .estatisticas
                    .bytes_em_uso
                    .saturating_sub(dados_despejados.len());
                self.estatisticas.despejos = self.estatisticas.despejos.saturating_add(1);
            }
        }

        let ordem = self.proxima_ordem();
        self.ordem.insert(ordem, chave);
        self.estatisticas.bytes_em_uso = self.estatisticas.bytes_em_uso.saturating_add(tamanho);
        let arco: Arc<[u8]> = Arc::from(dados.into_boxed_slice());
        self.entradas.insert(chave, (Arc::clone(&arco), ordem));
        arco
    }

    /// Devolve as estatísticas atuais do cache.
    pub fn estatisticas(&self) -> Estatisticas {
        self.estatisticas
    }

    /// Quantas vezes cada especialista foi pedido desde a criação do cache,
    /// em ordem de chave.
    pub fn usos(&self) -> Vec<(Chave, u64)> {
        let mut todos: Vec<(Chave, u64)> = self.usos.iter().map(|(&c, &n)| (c, n)).collect();
        todos.sort_by_key(|&(c, _)| (c.camada, c.especialista));
        todos
    }

    /// Indica se a chave está no cache, sem alterar a ordem de uso.
    pub fn contem(&self, chave: Chave) -> bool {
        self.entradas.contains_key(&chave)
    }

    /// Remove todas as entradas, zerando `bytes_em_uso` e mantendo os
    /// contadores de acertos, faltas e despejos.
    pub fn esvaziar(&mut self) {
        self.entradas.clear();
        self.ordem.clear();
        self.proximo = 1;
        self.estatisticas.bytes_em_uso = 0;
    }

    /// Devolve o próximo número de ordem de uso. Se o contador chegasse ao
    /// fim do `u64`, renumera as entradas de 1 em diante, mantendo a ordem,
    /// para que dois usos nunca recebam o mesmo número.
    fn proxima_ordem(&mut self) -> u64 {
        if self.proximo == u64::MAX {
            let antigas = std::mem::take(&mut self.ordem);
            self.proximo = 1;
            for chave in antigas.into_values() {
                let nova = self.proximo;
                self.proximo = self.proximo.saturating_add(1);
                self.ordem.insert(nova, chave);
                if let Some((_, ordem)) = self.entradas.get_mut(&chave) {
                    *ordem = nova;
                }
            }
        }
        let ordem = self.proximo;
        self.proximo = self.proximo.saturating_add(1);
        ordem
    }

    /// Marca a entrada como a mais recentemente usada.
    fn marcar_recente(&mut self, chave: Chave) {
        if let Some((_, ordem_antiga)) = self.entradas.get(&chave) {
            let ordem_antiga = *ordem_antiga;
            self.ordem.remove(&ordem_antiga);
            let ordem = self.proxima_ordem();
            self.ordem.insert(ordem, chave);
            if let Some((_, ordem_nova)) = self.entradas.get_mut(&chave) {
                *ordem_nova = ordem;
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn chave(camada: u16, especialista: u16) -> Chave {
        Chave {
            camada,
            especialista,
        }
    }

    #[test]
    fn acerto_e_falta_contados() {
        let mut cache = CacheEspecialistas::novo(1024);
        let a = chave(0, 1);
        let _ = cache.obter(a, || Ok::<_, ()>(vec![1u8; 10])).unwrap();
        let _ = cache.obter(a, || Ok::<_, ()>(vec![2u8; 10])).unwrap();
        let stats = cache.estatisticas();
        assert_eq!(stats.acertos, 1);
        assert_eq!(stats.faltas, 1);
        assert_eq!(stats.bytes_em_uso, 10);
        assert!((0.0..=1.0).contains(&stats.taxa_de_acerto()));
    }

    #[test]
    fn despejo_do_menos_recente() {
        let mut cache = CacheEspecialistas::novo(20);
        let a = chave(0, 1);
        let b = chave(0, 2);
        let c = chave(0, 3);
        let _ = cache.obter(a, || Ok::<_, ()>(vec![1u8; 10])).unwrap();
        let _ = cache.obter(b, || Ok::<_, ()>(vec![2u8; 10])).unwrap();
        let _ = cache.obter(a, || Ok::<_, ()>(vec![3u8; 10])).unwrap();
        let _ = cache.obter(c, || Ok::<_, ()>(vec![4u8; 10])).unwrap();
        assert!(cache.contem(a));
        assert!(!cache.contem(b));
        assert!(cache.contem(c));
        assert_eq!(cache.estatisticas().bytes_em_uso, 20);
        assert_eq!(cache.estatisticas().despejos, 1);
    }

    #[test]
    fn pedaco_maior_que_orcamento_nao_e_guardado() {
        let mut cache = CacheEspecialistas::novo(10);
        let a = chave(0, 1);
        let _ = cache.obter(a, || Ok::<_, ()>(vec![1u8; 5])).unwrap();
        let b = chave(0, 2);
        let dados = cache.obter(b, || Ok::<_, ()>(vec![2u8; 11])).unwrap();
        assert_eq!(dados.len(), 11);
        assert!(!cache.contem(b));
        assert!(cache.contem(a));
        assert_eq!(cache.estatisticas().despejos, 0);
        assert_eq!(cache.estatisticas().bytes_em_uso, 5);
    }

    #[test]
    fn erro_do_carregador_nao_altera_cache() {
        let mut cache = CacheEspecialistas::novo(30);
        let a = chave(0, 1);
        let _ = cache.obter(a, || Ok::<_, ()>(vec![1u8; 10])).unwrap();
        let antes = cache.estatisticas();
        let b = chave(0, 2);
        let resultado: Result<Arc<[u8]>, &str> = cache.obter(b, || Err("falhou"));
        assert_eq!(resultado.unwrap_err(), "falhou");
        assert!(!cache.contem(b));
        assert!(cache.contem(a));
        let depois = cache.estatisticas();
        assert_eq!(depois.acertos, antes.acertos);
        assert_eq!(depois.faltas, antes.faltas + 1);
        assert_eq!(depois.despejos, antes.despejos);
        assert_eq!(depois.bytes_em_uso, antes.bytes_em_uso);
    }

    #[test]
    fn contador_no_fim_renumera_sem_perder_a_ordem() {
        let mut cache = CacheEspecialistas::novo(20);
        let (a, b, c) = (chave(0, 1), chave(0, 2), chave(0, 3));
        let _ = cache.obter(a, || Ok::<_, ()>(vec![1u8; 10])).unwrap();
        cache.proximo = u64::MAX;
        let _ = cache.obter(b, || Ok::<_, ()>(vec![2u8; 10])).unwrap();
        let _ = cache.obter(c, || Ok::<_, ()>(vec![3u8; 10])).unwrap();
        assert!(!cache.contem(a));
        assert!(cache.contem(b) && cache.contem(c));
        assert_eq!(cache.entradas.len(), cache.ordem.len());
        assert_eq!(cache.estatisticas().bytes_em_uso, 20);
    }

    #[test]
    fn orcamento_nunca_estoura() {
        let mut cache = CacheEspecialistas::novo(8000);
        let mut estado: u64 = 0x9E3779B97F4A7C15;
        let mut xorshift = move || {
            estado ^= estado << 13;
            estado ^= estado >> 7;
            estado ^= estado << 17;
            estado
        };
        for _ in 0..10_000u64 {
            let camada = (xorshift() % 8) as u16;
            let especialista = (xorshift() % 8) as u16;
            let tamanho = 1 + (usize::from(camada) * 8 + usize::from(especialista)) * 15;
            let _ = cache
                .obter(chave(camada, especialista), move || {
                    Ok::<_, ()>(vec![0u8; tamanho])
                })
                .unwrap();
            let stats = cache.estatisticas();
            assert!(stats.bytes_em_uso <= 8000);
            let soma: usize = cache.entradas.values().map(|(d, _)| d.len()).sum();
            assert_eq!(soma, stats.bytes_em_uso);
            assert_eq!(cache.entradas.len(), cache.ordem.len());
            assert!(cache.ordem.values().all(|c| cache.entradas.contains_key(c)));
            assert!(cache.ordem.iter().all(|(o, c)| cache.entradas[c].1 == *o));
            assert!((0.0..=1.0).contains(&stats.taxa_de_acerto()));
        }
        let stats = cache.estatisticas();
        assert_eq!(stats.acertos + stats.faltas, 10_000);
        assert!(stats.acertos > 0 && stats.despejos > 0);
    }
}
