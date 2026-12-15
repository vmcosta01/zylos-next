//! Ritmo por provedor (F61.7).
//!
//! A ficha do provedor pode dizer quantos pedidos (`pedidos_por_minuto`) e quantos tokens
//! (`tokens_por_minuto`) ele aceita por minuto. Antes de cada pedido o zylos reserva um lugar
//! na janela de 60 s do provedor e recebe quanto esperar: zero quando cabe, senão o tempo até
//! os pedidos mais velhos saírem da janela. Assim o pedido espera do lado de cá em vez de
//! levar 429 e entrar no castigo do rodízio de chaves (56.9).
//!
//! A conta é por nome de provedor e vive só na memória do processo.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Tamanho da janela.
pub const JANELA: Duration = Duration::from_secs(60);

/// Os limites de um provedor; `None` = sem limite daquele tipo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limites {
    pub pedidos_por_minuto: Option<u32>,
    pub tokens_por_minuto: Option<u32>,
}

impl Limites {
    pub fn vazio(&self) -> bool {
        self.pedidos_por_minuto.is_none() && self.tokens_por_minuto.is_none()
    }
}

/// As janelas de todos os provedores: `(quando sai, tokens)` de cada pedido, em ordem.
#[derive(Default)]
pub struct Ritmo {
    janelas: Mutex<HashMap<String, VecDeque<(Instant, u32)>>>,
}

static GLOBAL: OnceLock<Ritmo> = OnceLock::new();

/// Instância única do processo.
pub fn global() -> &'static Ritmo {
    GLOBAL.get_or_init(Ritmo::default)
}

impl Ritmo {
    /// Reserva lugar para um pedido de `tokens` e devolve quanto esperar antes de mandá-lo.
    /// Um pedido maior que o limite de tokens sozinho sai com a janela vazia (não trava).
    pub fn reservar(&self, provedor: &str, l: Limites, tokens: u32, agora: Instant) -> Duration {
        if l.vazio() {
            return Duration::ZERO;
        }
        let mut janelas = self.janelas.lock().unwrap_or_else(|e| e.into_inner());
        let fila = janelas.entry(provedor.to_string()).or_default();
        while fila.front().is_some_and(|(t, _)| *t + JANELA <= agora) {
            fila.pop_front();
        }
        let tokens = l.tokens_por_minuto.map_or(tokens, |max| tokens.min(max));
        // Nunca antes do último reservado: a fila fica em ordem.
        let mut quando = fila.back().map_or(agora, |(t, _)| (*t).max(agora));
        loop {
            let dentro: Vec<(Instant, u32)> = fila
                .iter()
                .copied()
                .filter(|(t, _)| *t + JANELA > quando)
                .collect();
            let mut depois = quando;
            if let Some(max) = l.pedidos_por_minuto.filter(|m| *m > 0) {
                let max = max as usize;
                if dentro.len() >= max {
                    depois = depois.max(dentro[dentro.len() - max].0 + JANELA);
                }
            }
            if let Some(max) = l.tokens_por_minuto {
                let mut soma: u64 = dentro.iter().map(|(_, k)| u64::from(*k)).sum();
                for (t, k) in &dentro {
                    if soma + u64::from(tokens) <= u64::from(max) {
                        break;
                    }
                    soma -= u64::from(*k);
                    depois = depois.max(*t + JANELA);
                }
            }
            if depois == quando {
                break;
            }
            quando = depois;
        }
        fila.push_back((quando, tokens));
        quando.saturating_duration_since(agora)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn sem_limite_nao_espera() {
        let r = Ritmo::default();
        let t = Instant::now();
        for _ in 0..100 {
            assert_eq!(
                r.reservar("p", Limites::default(), 10_000, t),
                Duration::ZERO
            );
        }
    }

    #[test]
    fn pedidos_por_minuto_esperam_o_mais_velho_sair() {
        let r = Ritmo::default();
        let l = Limites {
            pedidos_por_minuto: Some(2),
            tokens_por_minuto: None,
        };
        let t = Instant::now();
        assert_eq!(r.reservar("p", l, 1, t), Duration::ZERO);
        assert_eq!(r.reservar("p", l, 1, t + 10 * S), Duration::ZERO);
        // O 3º espera o 1º sair (aos 60 s); o 4º, o 2º (aos 70 s).
        assert_eq!(r.reservar("p", l, 1, t + 20 * S), 40 * S);
        assert_eq!(r.reservar("p", l, 1, t + 20 * S), 50 * S);
        // Outro provedor tem a própria janela.
        assert_eq!(r.reservar("q", l, 1, t + 20 * S), Duration::ZERO);
        // Depois da janela, volta a sair na hora.
        assert_eq!(r.reservar("p", l, 1, t + 200 * S), Duration::ZERO);
    }

    #[test]
    fn tokens_por_minuto_somam_e_pedido_grande_nao_trava() {
        let r = Ritmo::default();
        let l = Limites {
            pedidos_por_minuto: None,
            tokens_por_minuto: Some(1_000),
        };
        let t = Instant::now();
        assert_eq!(r.reservar("p", l, 600, t), Duration::ZERO);
        assert_eq!(r.reservar("p", l, 300, t + 5 * S), Duration::ZERO);
        // 600 + 300 + 200 > 1000: espera o de 600 sair.
        assert_eq!(r.reservar("p", l, 200, t + 10 * S), 50 * S);
        // Maior que o limite sozinho: sai quando a janela esvazia, sem travar para sempre.
        let e = r.reservar("p", l, 5_000, t + 10 * S);
        assert_eq!(e, 110 * S, "{e:?}");
    }

    #[test]
    fn ficha_do_provedor_diz_os_limites() {
        let txt = "[[provedor]]\nnome = \"lento\"\nlingua = \"openai_chat\"\nendereco = \"https://api.exemplo.com/v1\"\nnome_chave = \"LENTO_KEY\"\npedidos_por_minuto = 20\ntokens_por_minuto = 40000\n";
        let c = crate::provedores::Catalogo::carregar(Some(txt)).unwrap();
        let l = c.achar("lento").unwrap().limites();
        assert_eq!(l.pedidos_por_minuto, Some(20));
        assert_eq!(l.tokens_por_minuto, Some(40_000));
        assert!(c.achar("ollama").is_none_or(|p| p.limites().vazio()));
        let zero = txt.replace("= 20", "= 0");
        let e = crate::provedores::Catalogo::carregar(Some(&zero)).unwrap_err();
        assert!(e.contains("maiores que zero"), "{e}");
    }
}
