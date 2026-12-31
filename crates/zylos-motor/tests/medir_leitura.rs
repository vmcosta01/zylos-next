//! Medidas de velocidade da leitura longa, com um modelo sintético que tem as larguras do
//! Qwen4-35B-A3B em 4 camadas (3 GDN e 1 atenção com QSA) e pesos ao acaso.
//!
//! Rode com:
//! `cargo test --release -p zylos-motor --test medir_leitura -- --ignored --nocapture --test-threads=1`
//!
//! Os números servem para comparar jeitos de ler na mesma máquina. Não são a velocidade
//! do modelo real, que tem 40 camadas, outros formatos de peso e não cabe na memória.

use std::ops::Range;
use std::time::Instant;

use zylos_motor::atencao::PesosAtencaoMotor;
use zylos_motor::conversas::ArmazemConversas;
use zylos_motor::foto::ChaveFoto;
use zylos_motor::gdn::{LayoutGdn, PesosGdnMotor};
use zylos_motor::hiperconexoes::PesosHcMotor;
use zylos_motor::indexador::PesosIndexadorMotor;
use zylos_motor::leitura::{escrever, ler, Opcoes};
use zylos_motor::linear::Linear;
use zylos_motor::moe::{CamadaMoeQ4k, EspecialistaQ4k};
use zylos_motor::passada::ErroPassada;
use zylos_motor::prefixo::{bytes_dos_estados, ler_com_prefixo, CachePrefixo};
use zylos_motor::tronco::{passo, CamadaMotor, EstadoMotor, MisturaMotor, ModeloMotor};

const DIM: usize = 2048;
const HC: usize = 4;
const POSTO: usize = 256;
const VOCAB: usize = 1024;

struct Acaso(u64);

impl Acaso {
    fn vetor(&mut self, n: usize, escala: f32) -> Vec<f32> {
        (0..n)
            .map(|_| {
                self.0 = self
                    .0
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((self.0 >> 40) as f32 / (1u64 << 23) as f32 - 1.0) * escala
            })
            .collect()
    }

    fn matriz(&mut self, linhas: usize, colunas: usize) -> Linear {
        let pesos = self.vetor(linhas * colunas, 1.0 / (colunas as f32).sqrt());
        Linear::quantizando(&pesos, linhas, colunas).unwrap()
    }
}

fn hc(acaso: &mut Acaso) -> PesosHcMotor {
    PesosHcMotor {
        norm: vec![1.0; HC * DIM],
        down: acaso.matriz(POSTO + HC, HC * DIM),
        up: acaso.matriz(HC * DIM, POSTO),
        hc: HC,
        dim: DIM,
        posto: POSTO,
        eps: 1e-6,
    }
}

fn gdn(acaso: &mut Acaso) -> MisturaMotor {
    let (hk, hv, dk, dv) = (16, 32, 128, 128);
    let canais = 2 * hk * dk + hv * dv;
    MisturaMotor::Gdn(PesosGdnMotor {
        dim: DIM,
        hk,
        hv,
        dk,
        dv,
        layout: LayoutGdn::Gguf,
        w_qkv: acaso.matriz(canais, DIM),
        w_z: acaso.matriz(hv * dv, DIM),
        w_a: Linear::f32(&acaso.vetor(hv * DIM, 0.02), hv, DIM).unwrap(),
        w_b: Linear::f32(&acaso.vetor(hv * DIM, 0.02), hv, DIM).unwrap(),
        conv: acaso.vetor(canais * 4, 0.5),
        a_log: vec![0.0; hv],
        dt_bias: vec![0.0; hv],
        w_norm: vec![1.0; dv],
        w_out: acaso.matriz(DIM, hv * dv),
        eps: 1e-6,
    })
}

fn atencao(acaso: &mut Acaso) -> MisturaMotor {
    let (cabecas_q, cabecas_kv, hd) = (16, 2, 256);
    let indexador = PesosIndexadorMotor {
        dim: DIM,
        cabecas: 4,
        dim_cabeca: 128,
        q_proj: acaso.matriz(4 * 128, DIM),
        k_proj: acaso.matriz(128, DIM),
        q_norm: vec![1.0; 128],
        k_norm: vec![1.0; 128],
        eps: 1e-6,
        top_k: 2048,
        kpool: 4,
        theta: 1e7,
        fracao_rope: 0.25,
    };
    MisturaMotor::Atencao(PesosAtencaoMotor {
        dim: DIM,
        cabecas_q,
        cabecas_kv,
        dim_cabeca: hd,
        dim_saida: hd,
        fracao_rope: 0.25,
        theta: 1e7,
        eps: 1e-6,
        w_q: acaso.matriz(cabecas_q * 2 * hd, DIM),
        w_k: acaso.matriz(cabecas_kv * hd, DIM),
        w_v: acaso.matriz(cabecas_kv * hd, DIM),
        w_o: acaso.matriz(DIM, cabecas_q * hd),
        w_q_norm: vec![1.0; hd],
        w_k_norm: vec![1.0; hd],
        indexador: Some(indexador),
    })
}

/// 256 especialistas, 8 por palavra. Os pesos de 4 deles se repetem em cópias separadas,
/// para o acesso à memória ser o de 256 sem quantizar 256.
fn moe(acaso: &mut Acaso) -> CamadaMoeQ4k {
    let mut especialista = || {
        EspecialistaQ4k::de_lineares(
            acaso.matriz(512, DIM),
            acaso.matriz(512, DIM),
            acaso.matriz(DIM, 512),
        )
        .unwrap()
    };
    let moldes: Vec<_> = (0..4).map(|_| especialista()).collect();
    let compartilhado = especialista();
    let especialistas = (0..256).map(|i| moldes[i % 4].clone()).collect();
    let roteador = acaso.vetor(256 * DIM, 0.05);
    let portao = acaso.vetor(DIM, 0.02);
    CamadaMoeQ4k::nova(roteador, especialistas, 8, compartilhado, portao, DIM).unwrap()
}

fn modelo() -> ModeloMotor {
    let mut acaso = Acaso(7);
    let camadas = (0..4)
        .map(|i| CamadaMotor {
            ple: None,
            hc_atencao: hc(&mut acaso),
            mistura: if i == 3 {
                atencao(&mut acaso)
            } else {
                gdn(&mut acaso)
            },
            hc_ffn: hc(&mut acaso),
            moe: moe(&mut acaso),
        })
        .collect();
    ModeloMotor {
        embed_no_arquivo: None,
        dim: DIM,
        hc: HC,
        vocab: VOCAB,
        embed: Linear::f32(&acaso.vetor(VOCAB * DIM, 1.0), VOCAB, DIM).unwrap(),
        camadas,
        hc_saida: hc(&mut acaso),
        lm_head: acaso.matriz(VOCAB, DIM),
    }
}

fn texto(n: usize, semente: usize) -> Vec<usize> {
    (0..n).map(|i| (i * 37 + i / 7 + semente) % VOCAB).collect()
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
#[ignore = "medida de velocidade; rode à mão em release"]
fn palavra_a_palavra_contra_blocos() {
    let m = modelo();
    let tokens = texto(256, 0);
    let sem_ple = vec![None; tokens.len()];

    let mut e = EstadoMotor::novo(&m);
    let inicio = Instant::now();
    let mut esperado = Vec::new();
    for (posicao, &t) in tokens.iter().enumerate() {
        esperado = passo(&m, &mut e, t, posicao, None).unwrap().logits;
    }
    let base = tokens.len() as f64 / inicio.elapsed().as_secs_f64();
    // A marca muda se qualquer bit dos logits mudar: compare entre versões do motor.
    let marca = bits(&esperado)
        .iter()
        .fold(0u32, |m, b| m.rotate_left(5) ^ b);
    println!("palavra a palavra: {base:.1} palavras/s (marca {marca:08x})");

    for tarefas in [1, 2, 4] {
        for bloco in [32, 64, 256] {
            let mut e = EstadoMotor::novo(&m);
            let inicio = Instant::now();
            let fim = ler(&m, &mut e, &tokens, 0, &sem_ple, Opcoes { bloco, tarefas }).unwrap();
            let ritmo = tokens.len() as f64 / inicio.elapsed().as_secs_f64();
            println!(
                "bloco {bloco}, {tarefas} tarefa(s): {ritmo:.1} palavras/s ({:.2}x)",
                ritmo / base
            );
            assert_eq!(bits(&fim.logits), bits(&esperado));
        }
    }
}

/// Escrita: uma palavra por vez, depois de 64 palavras lidas. Mediana de 5 rodadas.
#[test]
#[ignore = "medida de velocidade; rode à mão em release"]
fn escrever_com_varios_nucleos() {
    let m = modelo();
    let tokens = texto(64 + 48, 0);
    let sem_ple = vec![None; tokens.len()];
    let mut lido = EstadoMotor::novo(&m);
    ler(
        &m,
        &mut lido,
        &tokens[..64],
        0,
        &sem_ple[..64],
        Opcoes::default(),
    )
    .unwrap();
    let mediana = |f: &dyn Fn(&mut EstadoMotor)| {
        let mut ms: Vec<f64> = (0..5)
            .map(|_| {
                let mut e = lido.clone();
                let inicio = Instant::now();
                f(&mut e);
                inicio.elapsed().as_secs_f64() * 1000.0 / 48.0
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        ms[2]
    };
    let base = mediana(&|e| {
        for (i, &t) in tokens[64..].iter().enumerate() {
            passo(&m, e, t, 64 + i, None).unwrap();
        }
    });
    println!("passo: {base:.2} ms por palavra");
    for tarefas in [1, 2, 3, 4] {
        let ms = mediana(&|e| {
            for (i, &t) in tokens[64..].iter().enumerate() {
                escrever(&m, e, t, 64 + i, None, tarefas).unwrap();
            }
        });
        println!(
            "{tarefas} tarefa(s): {ms:.2} ms por palavra ({:.2}x)",
            base / ms
        );
    }
}

/// Agentes com as mesmas instruções (1.024 palavras) e uma pergunta própria (160).
#[test]
#[ignore = "medida de velocidade; rode à mão em release"]
fn varios_agentes_com_as_mesmas_instrucoes() {
    const AGENTES: usize = 6;
    let m = modelo();
    let molde = EstadoMotor::novo(&m);
    let opcoes = Opcoes::default();
    let mut cache = CachePrefixo::novo(64, 4096, usize::MAX).unwrap();
    let pasta = std::env::temp_dir().join(format!("zylos-medir-{}", std::process::id()));
    let armazem = ArmazemConversas::abrir(&pasta, u64::MAX, u64::MAX).unwrap();
    let instrucoes = texto(1024, 0);
    let mut estados = Vec::new();
    for agente in 0..AGENTES {
        let prompt: Vec<u32> = instrucoes
            .iter()
            .chain(&texto(160, 100 + agente))
            .map(|&t| t as u32)
            .collect();
        let sem_ple = |trecho: Range<usize>| Ok::<_, ErroPassada>(vec![None; trecho.len()]);
        let inicio = Instant::now();
        let (e, _, do_cache) =
            ler_com_prefixo(&m, &molde, &mut cache, "dono", &prompt, sem_ple, opcoes).unwrap();
        let leitura = inicio.elapsed();
        let chave = ChaveFoto {
            dono: "dono".to_string(),
            conversa: format!("agente-{agente}"),
            modelo: "sintetico".into(),
            contexto: 4096,
            formato: "f32".into(),
            modelo_conversa: "nenhum".into(),
        };
        let inicio = Instant::now();
        let gravados = armazem.guardar(&chave, &prompt, &e, u64::MAX).unwrap();
        let gravar = inicio.elapsed();
        let inicio = Instant::now();
        assert!(armazem.ultima(&chave, &molde).unwrap().is_some());
        println!(
            "agente {agente}: {do_cache} palavras do cache, leitura {leitura:.2?}; \
             SSD: {:.1} MB gravados em {gravar:.2?}, volta em {:.2?}",
            gravados as f64 / 1e6,
            inicio.elapsed()
        );
        estados.push(e);
    }
    let sozinhos: usize = estados.iter().map(|e| bytes_dos_estados([e])).sum();
    println!(
        "memória dos {AGENTES} estados: {:.1} MB dividindo páginas, {:.1} MB sem dividir",
        bytes_dos_estados(&estados) as f64 / 1e6,
        sozinhos as f64 / 1e6
    );
    drop(armazem);
    std::fs::remove_dir_all(pasta).unwrap();
}
