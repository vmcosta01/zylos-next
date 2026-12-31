//! Cache de especialistas em RAM (tarefa 4 da Fase 3, item 68.5): orçamento de
//! bytes, despejo do menos usado recentemente e contagem de acertos.

use std::collections::{BTreeMap, HashMap};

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
    // peça solta: os testes do cache conferem a conta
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

/// Um especialista guardado.
#[derive(Debug)]
struct Entrada<V> {
    valor: V,
    bytes: usize,
    ordem: u64,
}

/// Cache de especialistas em RAM com orçamento de bytes e despejo LRU.
///
/// Só guarda e conta; quem lê o especialista é o chamador, sem segurar o cache.
#[derive(Debug)]
pub struct CacheEspecialistas<V> {
    /// Orçamento máximo de bytes.
    orcamento: usize,
    /// Entradas guardadas, com a ordem de uso de cada uma.
    entradas: HashMap<Chave, Entrada<V>>,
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

impl<V: Clone> CacheEspecialistas<V> {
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

    /// Conta um pedido do especialista, para o perfil dos mais usados.
    pub fn contar_uso(&mut self, chave: Chave) {
        let usos = self.usos.entry(chave).or_insert(0);
        *usos = usos.saturating_add(1);
    }

    /// Entrega o especialista guardado e o marca como o mais recente. Conta
    /// um acerto; se não está no cache, não conta nada.
    pub fn pegar(&mut self, chave: Chave) -> Option<V> {
        let valor = self.entradas.get(&chave)?.valor.clone();
        self.estatisticas.acertos = self.estatisticas.acertos.saturating_add(1);
        self.marcar_recente(chave);
        Some(valor)
    }

    /// Conta uma falta: quem pediu teve de ler o especialista.
    pub fn contar_falta(&mut self) {
        self.estatisticas.faltas = self.estatisticas.faltas.saturating_add(1);
    }

    /// Guarda um especialista lido por adiantamento. Devolve `false` (e não
    /// muda nada) nos mesmos casos de [`Self::guardar`].
    pub fn guardar_adiantado(&mut self, chave: Chave, valor: V, bytes: usize) -> bool {
        let guardou = self.guardar(chave, valor, bytes);
        if guardou {
            self.estatisticas.adiantados = self.estatisticas.adiantados.saturating_add(1);
        }
        guardou
    }

    /// Guarda um especialista de `bytes` bytes, despejando os menos recentes
    /// até caber. Devolve `false` (e não muda nada) se a chave já está no
    /// cache ou se ele sozinho passa do orçamento.
    pub fn guardar(&mut self, chave: Chave, valor: V, bytes: usize) -> bool {
        if self.entradas.contains_key(&chave) || bytes > self.orcamento {
            return false;
        }
        self.despejar_ate_caber(bytes);
        let ordem = self.proxima_ordem();
        self.ordem.insert(ordem, chave);
        self.estatisticas.bytes_em_uso = self.estatisticas.bytes_em_uso.saturating_add(bytes);
        self.entradas.insert(
            chave,
            Entrada {
                valor,
                bytes,
                ordem,
            },
        );
        true
    }

    /// Troca o orçamento, despejando os menos recentes se o novo for menor.
    pub fn ajustar_orcamento(&mut self, orcamento_bytes: usize) {
        self.orcamento = orcamento_bytes;
        self.despejar_ate_caber(0);
    }

    /// Despeja os menos recentes até sobrarem `bytes` no orçamento.
    fn despejar_ate_caber(&mut self, bytes: usize) {
        while self.estatisticas.bytes_em_uso.saturating_add(bytes) > self.orcamento {
            let Some((_, despejada)) = self.ordem.pop_first() else {
                break;
            };
            if let Some(saiu) = self.entradas.remove(&despejada) {
                self.estatisticas.bytes_em_uso =
                    self.estatisticas.bytes_em_uso.saturating_sub(saiu.bytes);
                self.estatisticas.despejos = self.estatisticas.despejos.saturating_add(1);
            }
        }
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

    // peça solta: os testes do cache conferem o orçamento de memória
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
                if let Some(entrada) = self.entradas.get_mut(&chave) {
                    entrada.ordem = nova;
                }
            }
        }
        let ordem = self.proximo;
        self.proximo = self.proximo.saturating_add(1);
        ordem
    }

    /// Marca a entrada como a mais recentemente usada.
    fn marcar_recente(&mut self, chave: Chave) {
        if let Some(entrada) = self.entradas.get(&chave) {
            self.ordem.remove(&entrada.ordem);
            let ordem = self.proxima_ordem();
            self.ordem.insert(ordem, chave);
            if let Some(entrada) = self.entradas.get_mut(&chave) {
                entrada.ordem = ordem;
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

    /// Pede como o motor pede: conta o uso e, se não está guardado, a falta.
    fn pedir(cache: &mut CacheEspecialistas<u8>, chave: Chave, valor: u8, bytes: usize) -> u8 {
        cache.contar_uso(chave);
        if let Some(guardado) = cache.pegar(chave) {
            return guardado;
        }
        cache.contar_falta();
        cache.guardar(chave, valor, bytes);
        valor
    }

    #[test]
    fn acerto_e_falta_contados() {
        let mut cache = CacheEspecialistas::novo(1024);
        let a = chave(0, 1);
        assert_eq!(pedir(&mut cache, a, 1, 10), 1);
        assert_eq!(pedir(&mut cache, a, 2, 10), 1);
        let stats = cache.estatisticas();
        assert_eq!(
            (stats.acertos, stats.faltas, stats.bytes_em_uso),
            (1, 1, 10)
        );
        assert_eq!(stats.taxa_de_acerto(), 0.5);
        assert_eq!(cache.usos(), vec![(a, 2)]);
    }

    #[test]
    fn despejo_do_menos_recente() {
        let mut cache = CacheEspecialistas::novo(20);
        let (a, b, c) = (chave(0, 1), chave(0, 2), chave(0, 3));
        for quem in [a, b, a, c] {
            pedir(&mut cache, quem, 1, 10);
        }
        assert!(cache.contem(a) && !cache.contem(b) && cache.contem(c));
        assert_eq!(cache.estatisticas().bytes_em_uso, 20);
        assert_eq!(cache.estatisticas().despejos, 1);
    }

    #[test]
    fn orcamento_menor_despeja_na_hora_e_maior_volta_a_caber() {
        let mut cache = CacheEspecialistas::novo(30);
        let (a, b, c) = (chave(0, 1), chave(0, 2), chave(0, 3));
        for quem in [a, b, c, a] {
            pedir(&mut cache, quem, 1, 10);
        }
        cache.ajustar_orcamento(15);
        assert!(cache.contem(a) && !cache.contem(b) && !cache.contem(c));
        assert_eq!(cache.estatisticas().bytes_em_uso, 10);
        cache.ajustar_orcamento(20);
        assert!(cache.guardar(b, 1, 10));
        assert!(cache.contem(a));
    }

    #[test]
    fn maior_que_o_orcamento_ou_repetido_nao_muda_nada() {
        let mut cache = CacheEspecialistas::novo(10);
        let (a, b) = (chave(0, 1), chave(0, 2));
        assert!(cache.guardar(a, 1, 5));
        let antes = cache.estatisticas();
        assert!(!cache.guardar(b, 2, 11));
        assert!(!cache.guardar_adiantado(a, 3, 5));
        assert_eq!(cache.estatisticas(), antes);
        assert_eq!(cache.pegar(a), Some(1));
        assert_eq!(cache.pegar(b), None);
        assert!(cache.guardar_adiantado(b, 2, 5));
        assert_eq!(cache.estatisticas().adiantados, 1);
    }

    #[test]
    fn contador_no_fim_renumera_sem_perder_a_ordem() {
        let mut cache = CacheEspecialistas::novo(20);
        let (a, b, c) = (chave(0, 1), chave(0, 2), chave(0, 3));
        cache.guardar(a, 1, 10);
        cache.proximo = u64::MAX;
        cache.guardar(b, 2, 10);
        cache.guardar(c, 3, 10);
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
            pedir(&mut cache, chave(camada, especialista), 0, tamanho);
            let stats = cache.estatisticas();
            assert!(stats.bytes_em_uso <= 8000);
            let soma: usize = cache.entradas.values().map(|e| e.bytes).sum();
            assert_eq!(soma, stats.bytes_em_uso);
            assert_eq!(cache.entradas.len(), cache.ordem.len());
            assert!(cache
                .ordem
                .iter()
                .all(|(o, c)| cache.entradas[c].ordem == *o));
        }
        let stats = cache.estatisticas();
        assert_eq!(stats.acertos + stats.faltas, 10_000);
        assert!(stats.acertos > 0 && stats.despejos > 0);
    }
}
