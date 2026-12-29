//! Começo de texto compartilhado entre conversas (pontos de parada do prefixo).
//!
//! Os agentes do zylos começam as conversas com o mesmo texto de instruções. Em vez de
//! reler esse começo a cada conversa, o motor guarda "pontos de parada": uma cópia do
//! estado inteiro da conversa (GDN, convolução, PLE, cache KV e índice do QSA) a cada
//! `passo` palavras lidas (64 por padrão). Uma conversa nova procura o ponto mais fundo
//! cujo texto é começo exato do seu, retoma dali e só lê o resto.
//!
//! Regras:
//! - um ponto só vale para o começo **exato** (as mesmas palavras, na mesma ordem),
//!   porque o estado do GDN depende de todo o texto anterior;
//! - sobra sempre pelo menos 1 palavra para ler, para a conversa ter os logits do fim;
//! - os pontos só entram em múltiplos de `passo` (o qwen4_fast usa 64, que casa com os
//!   blocos do QSA e do GDN);
//! - acima do teto de bytes, sai o ponto usado há mais tempo, nunca o que acabou de entrar.
//!
//! Ideia do `prefix_cache.cuh` do qwen4_fast (Apache-2.0) e da árvore de prefixos do
//! SGLang (Apache-2.0), escrita do zero.

use crate::passada::ErroPassada;
use crate::tronco::{self, EstadoMotor, ModeloMotor};

/// Um ponto de parada: o texto lido até ali e o estado da conversa naquele ponto.
struct Ponto {
    tokens: Vec<u32>,
    estado: EstadoMotor,
    bytes: usize,
    uso: u64,
}

/// Cache de pontos de parada do começo das conversas.
pub struct CachePrefixo {
    passo: usize,
    teto_bytes: usize,
    pontos: Vec<Ponto>,
    relogio: u64,
}

/// Quanto o estado ocupa na memória, em bytes (aproximado pelo tamanho dos vetores).
pub fn bytes_do_estado(e: &EstadoMotor) -> usize {
    let mut f32s = 0usize;
    for g in e.gdn.iter().flatten() {
        f32s += g.conv().len() + g.s().len();
    }
    for kv in e.kv.iter().flatten() {
        let (idx, _) = kv.indexador();
        f32s += kv.chaves().len() + kv.valores().len() + idx.chaves().len() + idx.blocos().len();
        // Posições do índice são usize.
        f32s += idx.posicoes().len() * (std::mem::size_of::<usize>() / 4);
    }
    for p in e.ple.iter().flatten() {
        f32s += p.historico.len();
    }
    f32s * 4
}

impl CachePrefixo {
    /// Cria um cache vazio que guarda pontos a cada `passo` palavras, até `teto_bytes`.
    ///
    /// `passo` zero é erro.
    pub fn novo(passo: usize, teto_bytes: usize) -> Result<Self, ErroPassada> {
        if passo == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        Ok(Self {
            passo,
            teto_bytes,
            pontos: Vec::new(),
            relogio: 0,
        })
    }

    /// Quantos pontos estão guardados.
    pub fn len(&self) -> usize {
        self.pontos.len()
    }

    /// `true` quando não há ponto guardado.
    pub fn is_empty(&self) -> bool {
        self.pontos.is_empty()
    }

    /// Bytes ocupados pelos pontos guardados.
    pub fn bytes(&self) -> usize {
        self.pontos.iter().map(|p| p.bytes).sum()
    }

    /// Apaga todos os pontos (por exemplo, ao trocar de modelo).
    pub fn limpar(&mut self) {
        self.pontos.clear();
    }

    fn tique(&mut self) -> u64 {
        self.relogio = self.relogio.saturating_add(1);
        self.relogio
    }

    /// Guarda o estado `e` depois de ler `tokens`, se `tokens.len()` for múltiplo do
    /// passo (e não zero). Devolve `true` se guardou.
    ///
    /// Um ponto com o mesmo texto é trocado pelo novo. Se o ponto sozinho passa do teto,
    /// não é guardado. Depois, sai o ponto usado há mais tempo até caber no teto.
    pub fn guardar(&mut self, tokens: &[u32], e: &EstadoMotor) -> bool {
        if tokens.is_empty() || !tokens.len().is_multiple_of(self.passo) {
            return false;
        }
        let bytes = bytes_do_estado(e) + tokens.len() * 4;
        if bytes > self.teto_bytes {
            return false;
        }
        let uso = self.tique();
        self.pontos.retain(|p| p.tokens != tokens);
        self.pontos.push(Ponto {
            tokens: tokens.to_vec(),
            estado: e.clone(),
            bytes,
            uso,
        });
        while self.bytes() > self.teto_bytes {
            // O mais antigo entre os outros: o recém-guardado (uso máximo) nunca sai.
            let Some((i, _)) = self
                .pontos
                .iter()
                .enumerate()
                .filter(|(_, p)| p.uso != uso)
                .min_by_key(|(_, p)| p.uso)
            else {
                break;
            };
            self.pontos.swap_remove(i);
        }
        true
    }

    /// Procura o ponto mais fundo cujo texto é começo exato de `novos`, deixando pelo
    /// menos 1 palavra para ler. Devolve quantas palavras ele cobre e uma cópia do estado.
    pub fn buscar(&mut self, novos: &[u32]) -> Option<(usize, EstadoMotor)> {
        let melhor = self
            .pontos
            .iter()
            .enumerate()
            .filter(|(_, p)| p.tokens.len() < novos.len() && novos.starts_with(&p.tokens))
            .max_by_key(|(_, p)| p.tokens.len())
            .map(|(i, _)| i)?;
        let uso = self.tique();
        let ponto = &mut self.pontos[melhor];
        ponto.uso = uso;
        Some((ponto.tokens.len(), ponto.estado.clone()))
    }
}

/// Lê `prompt` numa conversa nova usando o cache: retoma do ponto mais fundo que serve,
/// lê o resto palavra a palavra e guarda pontos novos a cada `passo` palavras.
///
/// Devolve o estado depois do prompt, os logits da última palavra e quantas palavras
/// vieram do cache. `molde` é um estado zerado do modelo (usado quando nenhum ponto
/// serve). O resultado é idêntico, bit a bit, ao de ler o prompt inteiro do zero.
pub fn ler_com_prefixo(
    m: &ModeloMotor,
    molde: &EstadoMotor,
    cache: &mut CachePrefixo,
    prompt: &[u32],
    ple: Option<&[f32]>,
) -> Result<(EstadoMotor, Vec<f32>, usize), ErroPassada> {
    if prompt.is_empty() {
        return Err(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        });
    }
    let (inicio, mut e) = cache.buscar(prompt).unwrap_or_else(|| (0, molde.clone()));
    let mut logits = Vec::new();
    for (pos, &t) in prompt.iter().enumerate().skip(inicio) {
        logits = tronco::passo(m, &mut e, t as usize, pos, ple)?.logits;
        cache.guardar(&prompt[..=pos], &e);
    }
    Ok((e, logits, inicio))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tronco::passo;
    use crate::tronco::testes::{com_qsa, do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    fn modelo() -> ModeloMotor {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let mut m = do_gabarito(&g);
        com_qsa(&mut m);
        m
    }

    /// Lê o prompt do zero e devolve os logits do fim e o estado.
    fn do_zero(m: &ModeloMotor, prompt: &[u32], ple: &[f32]) -> (EstadoMotor, Vec<f32>) {
        let mut e = EstadoMotor::novo(m);
        let mut logits = Vec::new();
        for (pos, &t) in prompt.iter().enumerate() {
            logits = passo(m, &mut e, t as usize, pos, Some(ple))
                .expect("passo")
                .logits;
        }
        (e, logits)
    }

    #[test]
    fn conversa_com_o_mesmo_comeco_retoma_e_da_o_mesmo_resultado() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let molde = EstadoMotor::novo(&m);
        let mut cache = CachePrefixo::novo(4, usize::MAX).expect("cache");
        let instrucoes: Vec<u32> = (0..10).map(|i| (i * 5 + 1) % 60).collect();
        let mut a = instrucoes.clone();
        a.extend([40, 2, 9]);
        let mut b = instrucoes.clone();
        b.extend([33, 12]);
        let (_, la, veio_a) = ler_com_prefixo(&m, &molde, &mut cache, &a, Some(&ple)).expect("a");
        assert_eq!(veio_a, 0);
        // Pontos em 4, 8 e 12 palavras.
        assert_eq!(cache.len(), 3);
        let (mut eb, lb, veio_b) =
            ler_com_prefixo(&m, &molde, &mut cache, &b, Some(&ple)).expect("b");
        // As 10 palavras de instrução cobrem os pontos de 4 e 8; o de 12 já tem texto de a.
        assert_eq!(veio_b, 8);
        let (_, ref_a) = do_zero(&m, &a, &ple);
        let (mut ref_eb, ref_b) = do_zero(&m, &b, &ple);
        assert_eq!(bits(&la), bits(&ref_a));
        assert_eq!(bits(&lb), bits(&ref_b));
        // E a conversa continua igual depois de retomada.
        for j in 0..3 {
            let pos = b.len() + j;
            let x = passo(&m, &mut eb, 7 + j, pos, Some(&ple)).expect("passo");
            let y = passo(&m, &mut ref_eb, 7 + j, pos, Some(&ple)).expect("passo");
            assert_eq!(bits(&x.logits), bits(&y.logits));
        }
    }

    #[test]
    fn comeco_diferente_nao_reaproveita_e_sobra_uma_palavra() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let molde = EstadoMotor::novo(&m);
        let mut cache = CachePrefixo::novo(4, usize::MAX).expect("cache");
        let a: Vec<u32> = vec![1, 2, 3, 4, 5, 6, 7, 8];
        ler_com_prefixo(&m, &molde, &mut cache, &a, Some(&ple)).expect("a");
        // Mesma primeira palavra trocada: nada serve.
        let mut b = a.clone();
        b[0] = 9;
        assert!(cache.buscar(&b).is_none());
        // O texto idêntico ao ponto de 8 não pode usar o ponto de 8 (sobra 1 para ler).
        let (cobre, _) = cache.buscar(&a).expect("ponto de 4");
        assert_eq!(cobre, 4);
        // Palavras que não são múltiplo do passo não guardam.
        assert!(!cache.guardar(&a[..3], &molde));
        assert!(!cache.guardar(&[], &molde));
        assert!(CachePrefixo::novo(0, 10).is_err());
        assert!(ler_com_prefixo(&m, &molde, &mut cache, &[], Some(&ple)).is_err());
    }

    #[test]
    fn teto_tira_o_usado_ha_mais_tempo_e_nunca_o_novo() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let (e4, _) = do_zero(&m, &[1, 2, 3, 4], &ple);
        let tamanho = bytes_do_estado(&e4) + 16;
        // Cabem 2 pontos de 4 palavras.
        let mut cache = CachePrefixo::novo(4, 2 * tamanho + tamanho / 2).expect("cache");
        assert!(cache.guardar(&[1, 2, 3, 4], &e4));
        assert!(cache.guardar(&[5, 6, 7, 8], &e4));
        // Usar o primeiro faz o segundo virar o mais antigo.
        assert!(cache.buscar(&[1, 2, 3, 4, 9]).is_some());
        assert!(cache.guardar(&[9, 9, 9, 9], &e4));
        assert_eq!(cache.len(), 2);
        assert!(cache.buscar(&[5, 6, 7, 8, 1]).is_none());
        assert!(cache.buscar(&[1, 2, 3, 4, 1]).is_some());
        assert!(cache.buscar(&[9, 9, 9, 9, 1]).is_some());
        assert!(cache.bytes() <= 2 * tamanho + tamanho / 2);
        // Um ponto que sozinho passa do teto não entra.
        let mut pequeno = CachePrefixo::novo(4, tamanho - 1).expect("cache");
        assert!(!pequeno.guardar(&[1, 2, 3, 4], &e4));
        assert!(pequeno.is_empty());
        // O mesmo texto guardado de novo troca o ponto, não duplica.
        assert!(cache.guardar(&[9, 9, 9, 9], &e4));
        assert_eq!(cache.len(), 2);
        cache.limpar();
        assert!(cache.is_empty());
    }
}
