#![allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]

use zylos_bancada::alarme::{comparar, Execucao, Limites, Passo, Veredito};
use zylos_bancada::conversa_limpa::{conferir, conferir_com_intrusa, Gerador, Resultado};
use zylos_gabarito::miniatura::{passo, ConfigMini, Estado, Modelo};

// Gera o embedding PLE de forma determinística a partir do token.
fn ple_emb(token: usize, dim_chave: usize) -> Vec<f32> {
    (0..dim_chave)
        .map(|i| (((token * 31 + i * 7) % 13) as f32 - 6.0) * 0.05)
        .collect()
}

// Executa um passo do modelo, fornecendo o embedding PLE quando a camada
// PLE exige (camada 1 da miniatura).
fn passo_com_ple(m: &Modelo, e: &mut Estado, token: usize, posicao: usize) -> Vec<f32> {
    let ple = m
        .camadas
        .iter()
        .find_map(|c| c.ple.as_ref())
        .map(|p| ple_emb(token, p.dim_chave));
    let saida = passo(m, e, token, posicao, ple.as_deref());
    saida.logits
}

// Argmax com empate resolvido para o menor índice.
fn argmax(logits: &[f32]) -> usize {
    let mut melhor = 0usize;
    for (i, &v) in logits.iter().enumerate().skip(1) {
        if v > logits[melhor] {
            melhor = i;
        }
    }
    melhor
}

// Os 32 maiores logits (vocab é 32, então todos), em ordem decrescente.
fn top_32(logits: &[f32]) -> Vec<(u32, f32)> {
    let mut ordenado: Vec<(u32, f32)> = logits
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as u32, v))
        .collect();
    ordenado.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ordenado
}

struct Mini {
    m: Modelo,
    e: Estado,
    pos: usize,
    zerar: bool,
}

impl Gerador for Mini {
    fn nova_conversa(&mut self) {
        if self.zerar {
            self.e = Estado::novo(&self.m);
        }
        self.pos = 0;
    }

    fn responder(&mut self, prompt: &[u32], n: usize) -> Vec<u32> {
        // Lê o prompt; os logits do último token já dão a primeira palavra.
        let mut logits = Vec::new();
        for &token in prompt {
            logits = passo_com_ple(&self.m, &mut self.e, token as usize, self.pos);
            self.pos += 1;
        }
        let mut gerados = Vec::with_capacity(n);
        for i in 0..n {
            let escolhido = argmax(&logits);
            gerados.push(escolhido as u32);
            if i + 1 < n {
                logits = passo_com_ple(&self.m, &mut self.e, escolhido, self.pos);
                self.pos += 1;
            }
        }
        gerados
    }
}

fn executar(m: &Modelo, prompt: &[usize], n: usize) -> Execucao {
    let mut e = Estado::novo(m);
    let mut logits = Vec::new();
    for (pos, &token) in prompt.iter().enumerate() {
        logits = passo_com_ple(m, &mut e, token, pos);
    }
    let mut passos = Vec::with_capacity(n);
    for i in 0..n {
        let escolhido = argmax(&logits);
        passos.push(Passo {
            escolhido: escolhido as u32,
            top: top_32(&logits),
        });
        if i + 1 < n {
            logits = passo_com_ple(m, &mut e, escolhido, prompt.len() + i);
        }
    }
    Execucao {
        passos,
        palavras_por_segundo: 100.0,
        memoria_pico_bytes: 1_000_000,
    }
}

// Quantiza um vetor para 4 níveis {−1.5, −0.5, 0.5, 1.5} escala,
// com escala = max|v| / 1.5.
fn quantizar_2_bits(v: &mut [f32]) {
    let max_abs = v.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
    if max_abs == 0.0 {
        return;
    }
    let escala = max_abs / 1.5;
    for x in v.iter_mut() {
        let nivel = (*x / escala).round().clamp(-1.5, 1.5);
        *x = nivel * escala;
    }
}

fn comprimir_2_bits(m: &mut Modelo) {
    for camada in m.camadas.iter_mut() {
        for especialista in camada.moe.especialistas.iter_mut() {
            quantizar_2_bits(&mut especialista.porta);
            quantizar_2_bits(&mut especialista.cima);
            quantizar_2_bits(&mut especialista.baixo);
        }
    }
    // lm_head: linha por linha (dim valores por linha).
    let dim = m.config.dim;
    for linha in m.lm_head.chunks_mut(dim) {
        quantizar_2_bits(linha);
    }
}

fn modelo_base() -> Modelo {
    Modelo::aleatorio(&ConfigMini::pequena(), 7)
}

#[test]
fn mesma_versao_passa_sem_aviso() {
    let m = modelo_base();
    let antes = executar(&m, &[1, 2, 3, 4], 16);
    let depois = executar(&m, &[1, 2, 3, 4], 16);
    assert!(matches!(
        comparar(&antes, &depois, &Limites::default()).veredito,
        Veredito::Passou
    ));
}

#[test]
fn compressao_exagerada_e_reprovada() {
    let mut antes = modelo_base();
    let antes_exec = executar(&antes, &[1, 2, 3, 4], 16);
    comprimir_2_bits(&mut antes);
    let depois_exec = executar(&antes, &[1, 2, 3, 4], 16);
    match comparar(&antes_exec, &depois_exec, &Limites::default()).veredito {
        Veredito::Reprovado(motivos) => {
            for motivo in &motivos {
                eprintln!("{motivo}");
            }
            assert!(!motivos.is_empty());
        }
        outro => panic!("esperava Reprovado, veio {outro:?}"),
    }
}

#[test]
fn conversa_limpa_passa() {
    let m = modelo_base();
    let mut mini = Mini {
        m,
        e: Estado::novo(&modelo_base()),
        pos: 0,
        zerar: true,
    };
    assert!(matches!(
        conferir(&mut mini, &[1, 2, 3], 12),
        Resultado::Limpa { .. }
    ));
    assert!(matches!(
        conferir_com_intrusa(&mut mini, &[1, 2, 3], &[5, 6, 7], 12),
        Resultado::Limpa { .. }
    ));
}

#[test]
fn sobra_entre_conversas_e_reprovada() {
    let m = modelo_base();
    let mut mini = Mini {
        m,
        e: Estado::novo(&modelo_base()),
        pos: 0,
        zerar: false,
    };
    assert!(matches!(
        conferir_com_intrusa(&mut mini, &[1, 2, 3], &[5, 6, 7], 12),
        Resultado::Sobra { .. }
    ));
}

#[test]
fn velocidade_e_memoria() {
    let m = modelo_base();
    let antes = executar(&m, &[1, 2, 3, 4], 16);

    let mut depois_velocidade = executar(&m, &[1, 2, 3, 4], 16);
    depois_velocidade.palavras_por_segundo = 90.0;
    let mut depois_memoria = executar(&m, &[1, 2, 3, 4], 16);
    depois_memoria.memoria_pico_bytes += 300 * 1024 * 1024;
    assert!(matches!(
        comparar(&antes, &depois_velocidade, &Limites::default()).veredito,
        Veredito::Reprovado(_)
    ));
    assert!(matches!(
        comparar(&antes, &depois_memoria, &Limites::default()).veredito,
        Veredito::Reprovado(_)
    ));
}
