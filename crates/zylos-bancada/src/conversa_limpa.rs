//! Teste da conversa limpa (item 81.3 da F81): a mesma pergunta em duas conversas seguidas,
//! no mesmo processo e sem sorteio, tem de dar a mesma resposta; se não der, sobrou estado da
//! primeira conversa no motor (cache KV, estado recorrente, histórico de n-gramas).

use serde::Serialize;

/// Gerador de palavras que mantém estado entre chamadas.
///
/// A implementação deve zerar todo o estado da conversa anterior em
/// [`Gerador::nova_conversa`], para que a mesma pergunta gere sempre a
/// mesma resposta.
pub trait Gerador {
    /// Começa uma conversa nova, descartando todo o estado anterior.
    fn nova_conversa(&mut self);

    /// Gera até `max_palavras` palavras em resposta a `prompt`.
    fn responder(&mut self, prompt: &[u32], max_palavras: usize) -> Vec<u32>;
}

/// Resultado da conferência de limpeza entre duas conversas.
#[derive(Serialize, Debug, PartialEq)]
pub enum Resultado {
    /// As duas respostas foram idênticas.
    Limpa {
        /// Número de palavras da resposta (igual nas duas conversas).
        palavras: usize,
    },
    /// As respostas diferem a partir de `posicao`.
    Sobra {
        /// Primeiro índice em que as respostas diferem.
        posicao: usize,
        /// Palavra da primeira resposta nesse índice, se houver.
        primeira: Option<u32>,
        /// Palavra da segunda resposta nesse índice, se houver.
        segunda: Option<u32>,
    },
}

/// Compara as respostas de duas conversas seguidas com o mesmo `prompt`.
///
/// Chama `nova_conversa` e `responder` duas vezes e compara os resultados.
pub fn conferir<G: Gerador>(g: &mut G, prompt: &[u32], max_palavras: usize) -> Resultado {
    g.nova_conversa();
    let primeira = g.responder(prompt, max_palavras);
    g.nova_conversa();
    let segunda = g.responder(prompt, max_palavras);
    comparar(&primeira, &segunda)
}

/// Compara a resposta ao `prompt` antes e depois de uma conversa intrusa.
///
/// Faz três conversas: `prompt`, `intrusa` (descartada) e `prompt` de novo,
/// comparando a primeira com a terceira.
pub fn conferir_com_intrusa<G: Gerador>(
    g: &mut G,
    prompt: &[u32],
    intrusa: &[u32],
    max_palavras: usize,
) -> Resultado {
    g.nova_conversa();
    let primeira = g.responder(prompt, max_palavras);
    g.nova_conversa();
    let _ = g.responder(intrusa, max_palavras);
    g.nova_conversa();
    let terceira = g.responder(prompt, max_palavras);
    comparar(&primeira, &terceira)
}

/// Encontra a primeira divergência entre duas respostas.
fn comparar(primeira: &[u32], segunda: &[u32]) -> Resultado {
    let limite = primeira.len().min(segunda.len());
    for posicao in 0..limite {
        if primeira[posicao] != segunda[posicao] {
            return Resultado::Sobra {
                posicao,
                primeira: Some(primeira[posicao]),
                segunda: Some(segunda[posicao]),
            };
        }
    }
    if primeira.len() != segunda.len() {
        let posicao = limite;
        return Resultado::Sobra {
            posicao,
            primeira: primeira.get(posicao).copied(),
            segunda: segunda.get(posicao).copied(),
        };
    }
    Resultado::Limpa {
        palavras: primeira.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gerador de brinquedo determinístico e limpo.
    ///
    /// A próxima palavra é `(soma de tudo que já viu na conversa + memória) % 97`,
    /// onde `memória` é zerada em `nova_conversa`.
    struct Brinquedo {
        memoria: u32,
    }

    impl Brinquedo {
        fn novo() -> Self {
            Self { memoria: 0 }
        }
    }

    impl Gerador for Brinquedo {
        fn nova_conversa(&mut self) {
            self.memoria = 0;
        }

        fn responder(&mut self, prompt: &[u32], max_palavras: usize) -> Vec<u32> {
            let mut soma: u64 = prompt.iter().map(|&p| u64::from(p)).sum();
            let mut resposta = Vec::with_capacity(max_palavras);
            for _ in 0..max_palavras {
                let palavra = ((soma + u64::from(self.memoria)) % 97) as u32;
                soma += u64::from(palavra);
                self.memoria = self.memoria.wrapping_add(1);
                resposta.push(palavra);
            }
            resposta
        }
    }

    /// Variante vazada: não zera a memória em `nova_conversa`.
    struct BrinquedoVazado {
        memoria: u32,
    }

    impl BrinquedoVazado {
        fn novo() -> Self {
            Self { memoria: 0 }
        }
    }

    impl Gerador for BrinquedoVazado {
        fn nova_conversa(&mut self) {
            // Não zera a memória: a sobra da conversa anterior vaza.
        }

        fn responder(&mut self, prompt: &[u32], max_palavras: usize) -> Vec<u32> {
            let mut soma: u64 = prompt.iter().map(|&p| u64::from(p)).sum();
            let mut resposta = Vec::with_capacity(max_palavras);
            for _ in 0..max_palavras {
                let palavra = ((soma + u64::from(self.memoria)) % 97) as u32;
                soma += u64::from(palavra);
                self.memoria = self.memoria.wrapping_add(1);
                resposta.push(palavra);
            }
            resposta
        }
    }

    /// Gerador que devolve respostas de tamanhos diferentes a cada conversa.
    struct GeradorDeTamanhosDiferentes {
        chamadas: usize,
    }

    impl Gerador for GeradorDeTamanhosDiferentes {
        fn nova_conversa(&mut self) {}

        fn responder(&mut self, _prompt: &[u32], max_palavras: usize) -> Vec<u32> {
            self.chamadas += 1;
            let tamanho = if self.chamadas % 2 == 1 {
                max_palavras
            } else {
                max_palavras.saturating_sub(1)
            };
            (0..tamanho).map(|i| i as u32).collect()
        }
    }

    #[test]
    fn limpo_conferir_devolve_limpa() {
        let mut g = Brinquedo::novo();
        let resultado = conferir(&mut g, &[1, 2, 3], 5);
        assert_eq!(resultado, Resultado::Limpa { palavras: 5 });
    }

    #[test]
    fn limpo_conferir_com_intrusa_devolve_limpa() {
        let mut g = Brinquedo::novo();
        let resultado = conferir_com_intrusa(&mut g, &[1, 2, 3], &[9, 9, 9], 5);
        assert_eq!(resultado, Resultado::Limpa { palavras: 5 });
    }

    #[test]
    fn vazado_conferir_devolve_sobra_na_posicao_zero() {
        let mut g = BrinquedoVazado::novo();
        let resultado = conferir(&mut g, &[1, 2, 3], 5);
        match resultado {
            Resultado::Sobra {
                posicao,
                primeira,
                segunda,
            } => {
                assert_eq!(posicao, 0);
                assert!(primeira.is_some());
                assert!(segunda.is_some());
                assert_ne!(primeira, segunda);
            }
            Resultado::Limpa { .. } => panic!("esperava Sobra, veio Limpa"),
        }
    }

    #[test]
    fn vazado_conferir_com_intrusa_devolve_sobra() {
        let mut g = BrinquedoVazado::novo();
        let resultado = conferir_com_intrusa(&mut g, &[1, 2, 3], &[9, 9, 9], 5);
        assert!(matches!(resultado, Resultado::Sobra { .. }));
    }

    #[test]
    fn tamanhos_diferentes_devolve_sobra_com_none_no_lado_curto() {
        let mut g = GeradorDeTamanhosDiferentes { chamadas: 0 };
        let resultado = conferir(&mut g, &[1, 2, 3], 5);
        match resultado {
            Resultado::Sobra {
                posicao,
                primeira,
                segunda,
            } => {
                assert_eq!(posicao, 4);
                assert_eq!(primeira, Some(4));
                assert_eq!(segunda, None);
            }
            Resultado::Limpa { .. } => panic!("esperava Sobra, veio Limpa"),
        }
    }

    #[test]
    fn max_palavras_zero_e_limpa() {
        let mut g = Brinquedo::novo();
        assert_eq!(
            conferir(&mut g, &[1, 2, 3], 0),
            Resultado::Limpa { palavras: 0 }
        );
    }
}
