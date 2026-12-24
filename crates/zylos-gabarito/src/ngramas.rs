//! Hash de n-gramas da tabela Engram/PLE do Qwen4 (F81.1, tarefa 6a), conforme a
//! especificação do loopy (MIT/Apache): contexto de até 3 tokens cortado no EOS,
//! mistura por multiplicação e XOR em u64 com wrapping, 8 linhas para 2-gramas e
//! 8 para 3-gramas.

/// Como reduzir o hash ao tamanho de cada cabeça. Ponto em aberto: a especificação do
/// loopy fala em `%` sem sinal, mas o qvac-grid converte para i64 e usa resto com sinal.
/// O padrão é com sinal; a comparação com o arquivo real decide. Cuidado: com sinal e
/// bit alto 1, o resto é negativo e a linha cai na faixa da cabeça anterior (ou abaixo de
/// zero na cabeça 0). Se a referência oficial for em PyTorch, o `%` de lá arredonda para
/// baixo e nunca dá negativo, o que seria um terceiro modo; a auditoria de 24/12 lembrou
/// disso. O código de referência do loopy (`qwen4_config.rs`) usa o modo sem sinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Modulo {
    #[default]
    ComSinal,
    SemSinal,
}

/// Parâmetros do hash: multiplicadores, token EOS, tamanho e deslocamento de cada uma das
/// 16 cabeças na tabela, e o modo do resto.
pub struct HashNgramas {
    pub multiplicadores: [u64; 3],
    pub eos: i64,
    pub tamanhos: [u64; 16],
    pub offsets: [i64; 16],
    pub modulo: Modulo,
}

impl HashNgramas {
    pub fn qwen4(tamanhos: [u64; 16], offsets: [i64; 16]) -> Self {
        assert!(tamanhos.iter().all(|&t| t > 0), "tamanho de cabeça zero");
        Self {
            multiplicadores: [23703573157769, 20109073645365, 8052911324071],
            eos: 248044,
            tamanhos,
            offsets,
            modulo: Modulo::ComSinal,
        }
    }

    /// Os 3 tokens do contexto da posição `p`: o atual e os dois anteriores, trocados por
    /// EOS a partir do primeiro EOS ou do começo da sequência.
    pub fn contexto(&self, tokens: &[i64], p: usize) -> [i64; 3] {
        let mut ctx = [self.eos; 3];
        ctx[0] = tokens[p];
        let mut cut = false;
        for s in 1..=2 {
            let prev = if p >= s { tokens[p - s] } else { -1 };
            cut = cut || prev < 0 || prev == self.eos;
            ctx[s] = if cut { self.eos } else { prev };
        }
        ctx
    }

    /// As 16 linhas da tabela para a posição `p`.
    pub fn linhas(&self, tokens: &[i64], p: usize) -> [i64; 16] {
        let ctx = self.contexto(tokens, p);
        let mixed_2 = (ctx[0] as u64).wrapping_mul(self.multiplicadores[0])
            ^ (ctx[1] as u64).wrapping_mul(self.multiplicadores[1]);
        let mixed_3 = mixed_2 ^ (ctx[2] as u64).wrapping_mul(self.multiplicadores[2]);
        let mut rows = [0i64; 16];
        for g in 0..8 {
            rows[g] = self.mapa(mixed_2, g);
            rows[8 + g] = self.mapa(mixed_3, 8 + g);
        }
        rows
    }

    fn mapa(&self, mixed: u64, g: usize) -> i64 {
        match self.modulo {
            Modulo::SemSinal => (mixed % self.tamanhos[g]) as i64 + self.offsets[g],
            Modulo::ComSinal => (mixed as i64 % self.tamanhos[g] as i64) + self.offsets[g],
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn h() -> HashNgramas {
        HashNgramas::qwen4([100; 16], [0; 16])
    }

    #[test]
    fn eos_no_meio_corta() {
        let t = [10, 20, 248044, 30, 40];
        assert_eq!(h().contexto(&t, 4), [40, 30, 248044]);
    }

    #[test]
    fn eos_na_propria_posicao_nao_corta() {
        let t = [10, 20, 248044];
        assert_eq!(h().contexto(&t, 2), [248044, 20, 10]);
    }

    #[test]
    fn p_zero_e_um_usam_eos() {
        let t = [7, 8];
        assert_eq!(h().contexto(&t, 0), [7, 248044, 248044]);
        assert_eq!(h().contexto(&t, 1), [8, 7, 248044]);
    }

    #[test]
    fn conta_a_mao_mixed() {
        let mut h = h();
        h.tamanhos = [1000; 16];
        h.modulo = Modulo::SemSinal;
        let t = [1, 2, 3];
        let ctx = h.contexto(&t, 2);
        assert_eq!(ctx, [3, 2, 1]);
        let m2 = (3u64.wrapping_mul(23703573157769)) ^ (2u64.wrapping_mul(20109073645365));
        let m3 = m2 ^ (1u64.wrapping_mul(8052911324071));
        let rows = h.linhas(&t, 2);
        assert_eq!(rows[0], (m2 % 1000) as i64);
        assert_eq!(rows[8], (m3 % 1000) as i64);
    }

    #[test]
    fn sinal_so_importa_com_bit_alto() {
        let mut com = h();
        com.tamanhos = [7; 16];
        let mut sem = h();
        sem.tamanhos = [7; 16];
        sem.modulo = Modulo::SemSinal;
        // Bit alto 0: os dois modos coincidem.
        let baixo = 123_456_789u64;
        assert_eq!(com.mapa(baixo, 0), sem.mapa(baixo, 0));
        // Bit alto 1: no modo com sinal o resto fica negativo, como em C.
        let alto = u64::MAX - 5; // como i64 vale -6
        assert_eq!(com.mapa(alto, 0), -6); // -6 % 7 em i64
        assert_eq!(sem.mapa(alto, 0), (alto % 7) as i64);
        assert_ne!(com.mapa(alto, 0), sem.mapa(alto, 0));
    }
}
