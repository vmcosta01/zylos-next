//! Rascunho rápido a partir do próprio texto repetido (prompt lookup / n-gramas).
//!
//! Sem modelo extra: procura o sufixo atual em ocorrências anteriores do
//! próprio texto e propõe a continuação que veio depois da mais recente.
//! A conferência é greedy: o modelo grande confirma token a token e o
//! primeiro desacordo vira o próximo token da geração.

use std::fmt;

/// Erros de configuração do rascunho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroRascunho {
    /// Configuração inválida (n-grama ou janela fora do esperado).
    Config(String),
}

impl fmt::Display for ErroRascunho {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroRascunho::Config(mensagem) => write!(f, "configuração inválida: {mensagem}"),
        }
    }
}

impl std::error::Error for ErroRascunho {}

/// Busca de n-gramas sobre o próprio texto para propor um rascunho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuscaNgrama {
    n_min: usize,
    n_max: usize,
    max_rascunho: usize,
}

impl BuscaNgrama {
    /// Cria uma busca com n-gramas entre `n_min` e `n_max` (inclusive) e
    /// rascunho de no máximo `max_rascunho` tokens.
    ///
    /// Recusa `n_min == 0`, `n_min > n_max` e `max_rascunho == 0`.
    pub fn nova(n_min: usize, n_max: usize, max_rascunho: usize) -> Result<Self, ErroRascunho> {
        if n_min == 0 {
            return Err(ErroRascunho::Config(
                "n_min deve ser maior que zero".to_string(),
            ));
        }
        if n_min > n_max {
            return Err(ErroRascunho::Config(format!(
                "n_min ({n_min}) maior que n_max ({n_max})"
            )));
        }
        if max_rascunho == 0 {
            return Err(ErroRascunho::Config(
                "max_rascunho deve ser maior que zero".to_string(),
            ));
        }
        Ok(Self {
            n_min,
            n_max,
            max_rascunho,
        })
    }

    /// Propõe um rascunho para `tokens` (o texto já gerado).
    ///
    /// Para `n` de `n_max` até `n_min`, procura os últimos `n` tokens como
    /// sufixo e a ocorrência anterior mais recente desse mesmo n-grama
    /// (que não seja o próprio sufixo). Devolve até `max_rascunho` tokens
    /// que vieram logo depois dela, sem passar do fim de `tokens`.
    /// O primeiro `n` que achar vence; nada achado devolve vazio.
    pub fn propor(&self, tokens: &[u32]) -> Vec<u32> {
        let mut n = self.n_max;
        loop {
            if let Some(rascunho) = self.propor_com_n(tokens, n) {
                return rascunho;
            }
            if n == self.n_min {
                break;
            }
            n -= 1;
        }
        Vec::new()
    }

    fn propor_com_n(&self, tokens: &[u32], n: usize) -> Option<Vec<u32>> {
        if tokens.len() < n {
            return None;
        }
        let sufixo = &tokens[tokens.len() - n..];
        // A ocorrência anterior mais recente: varre de trás para frente e
        // para na primeira posição que casa com o sufixo, excluindo o
        // próprio sufixo (posição tokens.len() - n).
        let limite = tokens.len() - n;
        let mut inicio = limite;
        while inicio > 0 {
            inicio -= 1;
            if tokens[inicio..inicio + n] == *sufixo {
                let depois = inicio + n;
                let disponivel = tokens.len() - depois;
                let quantidade = disponivel.min(self.max_rascunho);
                return Some(tokens[depois..depois + quantidade].to_vec());
            }
        }
        None
    }
}

/// Confere um rascunho contra os tokens que o modelo grande escolheria.
///
/// `conferidos[i]` é o token que o modelo grande escolheria na posição
/// `i` (logo `conferidos.len() == rascunho.len() + 1`). Devolve quantos
/// tokens do rascunho batem em sequência (o prefixo aceito).
///
/// A resposta final é `rascunho[..a] + conferidos[a]`, onde `a` é o
/// valor devolvido: os tokens aceitos do rascunho seguidos do token
/// conferido na primeira posição de desacordo (ou logo após o rascunho,
/// se tudo bateu). Isso é idêntico à geração sem rascunho, pois cada
/// posição é decidida pelo modelo grande e o rascunho só antecipa
/// candidatos que a conferência valida.
pub fn aceitar(rascunho: &[u32], conferidos: &[u32]) -> usize {
    let mut aceitos = 0;
    while aceitos < rascunho.len() && aceitos < conferidos.len() {
        if rascunho[aceitos] != conferidos[aceitos] {
            break;
        }
        aceitos += 1;
    }
    aceitos
}

/// Regulador que decide sozinho se o rascunho compensa.
///
/// Guarda as últimas `janela` tentativas e estima o ganho em tokens
/// por passo. Quando o ganho estimado cai a 1.0 ou menos, desliga o
/// rascunho e passa a sondar de tempos em tempos para reaprender.
#[derive(Debug, Clone, PartialEq)]
pub struct Regulador {
    janela: usize,
    custo_relativo: f32,
    tentativas: Vec<(usize, usize)>,
    chamadas_sondar: usize,
}

impl Regulador {
    /// Cria um regulador com janela de `janela` tentativas e `custo_relativo`
    /// (custo de conferir 1 token de rascunho em relação a 1 passo normal).
    ///
    /// Recusa `janela == 0` e `custo_relativo` fora do intervalo (0, 1].
    pub fn novo(janela: usize, custo_relativo: f32) -> Result<Self, ErroRascunho> {
        if janela == 0 {
            return Err(ErroRascunho::Config(
                "janela deve ser maior que zero".to_string(),
            ));
        }
        if !(custo_relativo > 0.0 && custo_relativo <= 1.0) {
            return Err(ErroRascunho::Config(format!(
                "custo_relativo ({custo_relativo}) fora do intervalo (0, 1]"
            )));
        }
        Ok(Self {
            janela,
            custo_relativo,
            tentativas: Vec::new(),
            chamadas_sondar: 0,
        })
    }

    /// Registra uma tentativa: `propostos` tokens propostos e `aceitos`
    /// deles conferidos. Guarda apenas as últimas `janela` tentativas.
    pub fn registrar(&mut self, propostos: usize, aceitos: usize) {
        self.tentativas.push((propostos, aceitos));
        if self.tentativas.len() > self.janela {
            self.tentativas.remove(0);
        }
    }

    /// Ganho estimado em tokens por passo:
    /// `(soma(aceitos) + tentativas) / (tentativas + custo_relativo × soma(propostos))`.
    /// Sem dados, devolve 1.0.
    pub fn ganho_estimado(&self) -> f32 {
        if self.tentativas.is_empty() {
            return 1.0;
        }
        let tentativas = self.tentativas.len() as f32;
        let soma_aceitos: usize = self.tentativas.iter().map(|(_, aceitos)| *aceitos).sum();
        let soma_propostos: usize = self
            .tentativas
            .iter()
            .map(|(propostos, _)| *propostos)
            .sum();
        (soma_aceitos as f32 + tentativas)
            / (tentativas + self.custo_relativo * soma_propostos as f32)
    }

    /// `true` enquanto houver menos de `janela / 2` tentativas (aprendendo)
    /// ou o ganho estimado for maior que 1.0.
    pub fn ligado(&self) -> bool {
        self.tentativas.len() < self.janela / 2 || self.ganho_estimado() > 1.0
    }

    /// Quando desligado, devolve `true` uma vez a cada `janela` chamadas
    /// (para reaprender se o texto mudou). Quando ligado, devolve
    /// `false` e não conta a chamada.
    pub fn sondar(&mut self) -> bool {
        if self.ligado() {
            return false;
        }
        self.chamadas_sondar += 1;
        self.chamadas_sondar.is_multiple_of(self.janela)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn config_invalida() {
        assert!(BuscaNgrama::nova(0, 3, 4).is_err());
        assert!(BuscaNgrama::nova(4, 3, 4).is_err());
        assert!(BuscaNgrama::nova(1, 3, 0).is_err());
        assert!(BuscaNgrama::nova(1, 3, 4).is_ok());
        assert!(Regulador::novo(0, 0.15).is_err());
        assert!(Regulador::novo(10, 0.0).is_err());
        assert!(Regulador::novo(10, 1.01).is_err());
        assert!(Regulador::novo(10, -0.5).is_err());
        assert!(Regulador::novo(10, 1.0).is_ok());
        assert!(Regulador::novo(10, 0.15).is_ok());
    }

    #[test]
    fn propor_acha_continuacao_mais_recente() {
        let busca = BuscaNgrama::nova(1, 3, 8).unwrap();
        let tokens = [1, 2, 3, 9, 1, 2, 3, 7, 5, 1, 2, 3];
        // O n-grama [1, 2, 3] aparece em 0 e em 4; a mais recente é a de
        // posição 4, seguida de [7, 5] (e depois o próprio sufixo).
        assert_eq!(busca.propor(&tokens), vec![7, 5, 1, 2, 3]);
    }

    #[test]
    fn propor_prefere_n_maior() {
        let busca = BuscaNgrama::nova(1, 3, 8).unwrap();
        // [2, 3] (n=2) tem continuação [9] na posição 1, mas [1, 2, 3]
        // (n=3) tem continuação [7] na posição 4: o n maior vence.
        let tokens = [1, 2, 3, 9, 1, 2, 3, 7, 1, 2, 3];
        assert_eq!(busca.propor(&tokens), vec![7, 1, 2, 3]);
    }

    #[test]
    fn propor_nada_repetido_vazio() {
        let busca = BuscaNgrama::nova(1, 3, 8).unwrap();
        assert!(busca.propor(&[1, 2, 3, 4, 5]).is_empty());
        assert!(busca.propor(&[]).is_empty());
        assert!(busca.propor(&[7]).is_empty());
    }

    #[test]
    fn propor_respeita_max_rascunho_e_fim() {
        let busca = BuscaNgrama::nova(1, 3, 2).unwrap();
        let tokens = [1, 2, 3, 9, 1, 2, 3, 7, 5, 1, 2, 3];
        assert_eq!(busca.propor(&tokens), vec![7, 5]);
        // Ocorrência anterior encostada no sufixo: só há o que vem depois.
        let busca = BuscaNgrama::nova(1, 3, 8).unwrap();
        assert_eq!(busca.propor(&[1, 2, 3, 1, 2, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn aceitar_tudo_certo() {
        assert_eq!(aceitar(&[1, 2, 3], &[1, 2, 3, 4]), 3);
        assert_eq!(aceitar(&[], &[9]), 0);
    }

    #[test]
    fn aceitar_primeiro_errado() {
        assert_eq!(aceitar(&[1, 2, 3], &[9, 2, 3, 4]), 0);
    }

    #[test]
    fn aceitar_metade() {
        assert_eq!(aceitar(&[1, 2, 3, 4], &[1, 2, 9, 4, 5]), 2);
    }

    #[test]
    fn propriedade_aceitar_com_lcg() {
        // LCG determinístico (sem rand): estado de 64 bits.
        let mut estado: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut proximo = move || {
            estado = estado
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (estado >> 33) as u32
        };
        for _ in 0..200 {
            let tamanho = (proximo() % 8 + 1) as usize;
            let rascunho: Vec<u32> = (0..tamanho).map(|_| proximo() % 4).collect();
            let mut conferidos: Vec<u32> = (0..=tamanho).map(|_| proximo() % 4).collect();
            // Garante que o prefixo aceito seja determinístico: copia o
            // rascunho até um ponto de corte e diverge depois.
            let corte = (proximo() % (tamanho as u32 + 1)) as usize;
            conferidos[..corte].copy_from_slice(&rascunho[..corte]);
            if corte < tamanho {
                conferidos[corte] = (rascunho[corte] + 1) % 4;
            }
            let a = aceitar(&rascunho, &conferidos);
            assert_eq!(a, corte);
            let mut resposta: Vec<u32> = rascunho[..a].to_vec();
            resposta.push(conferidos[a]);
            assert_eq!(resposta, conferidos[..=a]);
        }
    }

    #[test]
    fn regulador_liga_com_aceitacao_alta() {
        let mut regulador = Regulador::novo(10, 0.15).unwrap();
        assert!(regulador.ligado());
        assert_eq!(regulador.ganho_estimado(), 1.0);
        for _ in 0..10 {
            regulador.registrar(4, 4);
        }
        assert!(regulador.ligado());
        assert!(regulador.ganho_estimado() > 1.0);
    }

    #[test]
    fn regulador_desliga_com_aceitacao_zero() {
        let mut regulador = Regulador::novo(10, 0.15).unwrap();
        for _ in 0..4 {
            regulador.registrar(4, 0);
        }
        // Ainda aprendendo: menos de janela/2 tentativas.
        assert!(regulador.ligado());
        regulador.registrar(4, 0);
        assert!(!regulador.ligado());
        assert!(regulador.ganho_estimado() <= 1.0);
    }

    #[test]
    fn sondar_volta_true_uma_vez_a_cada_janela() {
        let mut regulador = Regulador::novo(4, 0.15).unwrap();
        for _ in 0..4 {
            regulador.registrar(4, 0);
        }
        assert!(!regulador.ligado());
        let mut verdadeiros = 0;
        for _ in 0..12 {
            if regulador.sondar() {
                verdadeiros += 1;
            }
        }
        assert_eq!(verdadeiros, 3);
    }

    #[test]
    fn sondar_nao_dispara_quando_ligado() {
        let mut regulador = Regulador::novo(4, 0.15).unwrap();
        for _ in 0..8 {
            assert!(!regulador.sondar());
        }
    }
}
