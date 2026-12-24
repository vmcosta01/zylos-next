//! Aceite do gabarito (F81.1, tarefa 8): a miniatura do zylos-gabarito, montada com os
//! mesmos pesos do mini-Qwen4 sintético do loopy (MIT OR Apache-2.0), tem de bater com a
//! referência em CPU do loopy em cada camada, com diferença de no máximo 0,001.
//! O loopy só entra aqui, como dependência de teste (decisão do Victor em 24/12).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::needless_range_loop,
    reason = "teste de aceite: falhar alto é o comportamento certo"
)]
use loopy_gguf::{dequantize_row, GgufFile};
use zylos_gabarito::atencao::PesosAtencao;
use zylos_gabarito::especialistas::{CamadaMoe, Especialista};
use zylos_gabarito::fusao_ple::PesosPle;
use zylos_gabarito::gdn::{Layout, PesosGdn};
use zylos_gabarito::hiperconexoes::PesosHc;
use zylos_gabarito::indexador::PesosIndexador;

/// Tensor inteiro em f32 na ordem do GGUF (ne0 varia mais rápido): um tensor [ne0, ne1]
/// vira matriz de ne1 linhas × ne0 colunas, a ordem de `matvec(m, linhas, colunas, x)`.
fn f32_de(g: &GgufFile, nome: &str) -> Vec<f32> {
    let info = g
        .require_tensor(nome)
        .unwrap_or_else(|e| panic!("tensor {nome} ausente: {e}"));
    let ne0 = info.dims[0] as usize;
    let n = info.n_elements();
    let bytes = g.tensor_data(info);
    let linhas = n / ne0;
    let por_linha = bytes.len() / linhas;
    let mut saida = vec![0.0f32; n];
    for r in 0..linhas {
        dequantize_row(
            info.ggml_type,
            &bytes[r * por_linha..(r + 1) * por_linha],
            &mut saida[r * ne0..(r + 1) * ne0],
        )
        .unwrap_or_else(|e| panic!("falha ao expandir {nome}: {e}"));
    }
    saida
}

/// Dimensões [ne0, ne1, ne2, ne3].
fn dims(g: &GgufFile, nome: &str) -> [usize; 4] {
    let info = g
        .require_tensor(nome)
        .unwrap_or_else(|e| panic!("tensor {nome} ausente: {e}"));
    info.dims.map(|d| d as usize)
}

fn tem(g: &GgufFile, nome: &str) -> bool {
    g.tensor(nome).is_some()
}

/// Tamanhos lidos da config do GGUF.
struct Tam {
    dim: usize,
    hc: usize,
    posto_hc: usize,
    cabecas_q: usize,
    cabecas_kv: usize,
    dim_cabeca: usize,
    rope_dim: usize,
    theta: f32,
    eps: f32,
    hk: usize,
    hv: usize,
    dk: usize,
    dv: usize,
    especialistas: usize,
    top_k: usize,
    ff: usize,
    ff_comp: usize,
    idx_cabecas: usize,
    idx_dim: usize,
    idx_top_k: usize,
    kpool: usize,
    ple_dim: usize,
}

fn hc(g: &GgufFile, t: &Tam, prefixo: &str) -> PesosHc {
    let hc_dim = t.hc * t.dim;
    let norm = f32_de(g, &format!("{prefixo}_norm.weight"));
    assert_eq!(
        norm.len(),
        hc_dim,
        "{prefixo}_norm.weight: tamanho inesperado"
    );
    let mut down;
    if tem(g, &format!("{prefixo}_down_inject.weight")) {
        let d = dims(g, &format!("{prefixo}_down_inject.weight"));
        assert_eq!(d[0], hc_dim, "{prefixo}_down_inject.weight: ne0 inesperado");
        assert_eq!(
            d[1],
            t.posto_hc + t.hc,
            "{prefixo}_down_inject.weight: ne1 inesperado"
        );
        down = f32_de(g, &format!("{prefixo}_down_inject.weight"));
    } else {
        let d = dims(g, &format!("{prefixo}_down.weight"));
        assert_eq!(d[0], hc_dim, "{prefixo}_down.weight: ne0 inesperado");
        assert_eq!(d[1], t.posto_hc, "{prefixo}_down.weight: ne1 inesperado");
        down = f32_de(g, &format!("{prefixo}_down.weight"));
        if tem(g, &format!("{prefixo}_inject.weight")) {
            let d = dims(g, &format!("{prefixo}_inject.weight"));
            assert_eq!(d[0], hc_dim, "{prefixo}_inject.weight: ne0 inesperado");
            assert_eq!(d[1], t.hc, "{prefixo}_inject.weight: ne1 inesperado");
            down.extend_from_slice(&f32_de(g, &format!("{prefixo}_inject.weight")));
        } else {
            // A cabeça final não tem inject; o gabarito calcula o inject e ninguém o usa.
            down.resize((t.posto_hc + t.hc) * hc_dim, 0.0);
        }
    }
    assert_eq!(
        down.len(),
        (t.posto_hc + t.hc) * hc_dim,
        "{prefixo} down: tamanho inesperado"
    );
    let up = f32_de(g, &format!("{prefixo}_up.weight"));
    assert_eq!(
        up.len(),
        hc_dim * t.posto_hc,
        "{prefixo}_up.weight: tamanho inesperado"
    );
    PesosHc {
        norm,
        down,
        up,
        hc: t.hc,
        dim: t.dim,
        posto: t.posto_hc,
        eps: t.eps,
    }
}

fn moe(g: &GgufFile, t: &Tam, camada: usize) -> CamadaMoe {
    let p = format!("blk.{camada}");
    let roteador = f32_de(g, &format!("{p}.ffn_gate_inp.weight"));
    assert_eq!(
        roteador.len(),
        t.especialistas * t.dim,
        "roteador: tamanho inesperado"
    );
    let mut especialistas = Vec::with_capacity(t.especialistas);
    if tem(g, &format!("{p}.ffn_gate_up_exps.weight")) {
        let d = dims(g, &format!("{p}.ffn_gate_up_exps.weight"));
        assert_eq!(d[0], t.dim, "ffn_gate_up_exps.weight: ne0 inesperado");
        assert_eq!(d[1], 2 * t.ff, "ffn_gate_up_exps.weight: ne1 inesperado");
        assert_eq!(
            d[2], t.especialistas,
            "ffn_gate_up_exps.weight: ne2 inesperado"
        );
        let fundido = f32_de(g, &format!("{p}.ffn_gate_up_exps.weight"));
        let baixo_todos = f32_de(g, &format!("{p}.ffn_down_exps.weight"));
        let d = dims(g, &format!("{p}.ffn_down_exps.weight"));
        assert_eq!(d[0], t.ff, "ffn_down_exps.weight: ne0 inesperado");
        assert_eq!(d[1], t.dim, "ffn_down_exps.weight: ne1 inesperado");
        assert_eq!(
            d[2], t.especialistas,
            "ffn_down_exps.weight: ne2 inesperado"
        );
        for e in 0..t.especialistas {
            let base = e * (2 * t.ff) * t.dim;
            let porta = fundido[base..base + t.ff * t.dim].to_vec();
            let cima = fundido[base + t.ff * t.dim..base + 2 * t.ff * t.dim].to_vec();
            let baixo = baixo_todos[e * t.ff * t.dim..(e + 1) * t.ff * t.dim].to_vec();
            especialistas.push(Especialista {
                porta,
                cima,
                baixo,
                interno: t.ff,
            });
        }
    } else {
        let portas = f32_de(g, &format!("{p}.ffn_gate_exps.weight"));
        let cimas = f32_de(g, &format!("{p}.ffn_up_exps.weight"));
        let baixos = f32_de(g, &format!("{p}.ffn_down_exps.weight"));
        for nome in ["ffn_gate_exps.weight", "ffn_up_exps.weight"] {
            let d = dims(g, &format!("{p}.{nome}"));
            assert_eq!(d[0], t.dim, "{nome}: ne0 inesperado");
            assert_eq!(d[1], t.ff, "{nome}: ne1 inesperado");
            assert_eq!(d[2], t.especialistas, "{nome}: ne2 inesperado");
        }
        let d = dims(g, &format!("{p}.ffn_down_exps.weight"));
        assert_eq!(d[0], t.ff, "ffn_down_exps.weight: ne0 inesperado");
        assert_eq!(d[1], t.dim, "ffn_down_exps.weight: ne1 inesperado");
        assert_eq!(
            d[2], t.especialistas,
            "ffn_down_exps.weight: ne2 inesperado"
        );
        for e in 0..t.especialistas {
            especialistas.push(Especialista {
                porta: portas[e * t.ff * t.dim..(e + 1) * t.ff * t.dim].to_vec(),
                cima: cimas[e * t.ff * t.dim..(e + 1) * t.ff * t.dim].to_vec(),
                baixo: baixos[e * t.ff * t.dim..(e + 1) * t.ff * t.dim].to_vec(),
                interno: t.ff,
            });
        }
    }
    let portao_compartilhado = f32_de(g, &format!("{p}.ffn_gate_inp_shexp.weight"));
    assert_eq!(
        portao_compartilhado.len(),
        t.dim,
        "ffn_gate_inp_shexp.weight: tamanho inesperado"
    );
    let compartilhado = Especialista {
        porta: f32_de(g, &format!("{p}.ffn_gate_shexp.weight")),
        cima: f32_de(g, &format!("{p}.ffn_up_shexp.weight")),
        baixo: f32_de(g, &format!("{p}.ffn_down_shexp.weight")),
        interno: t.ff_comp,
    };
    assert_eq!(
        compartilhado.porta.len(),
        t.ff_comp * t.dim,
        "ffn_gate_shexp.weight: tamanho inesperado"
    );
    assert_eq!(
        compartilhado.cima.len(),
        t.ff_comp * t.dim,
        "ffn_up_shexp.weight: tamanho inesperado"
    );
    assert_eq!(
        compartilhado.baixo.len(),
        t.dim * t.ff_comp,
        "ffn_down_shexp.weight: tamanho inesperado"
    );
    CamadaMoe {
        dim: t.dim,
        roteador,
        especialistas,
        k: t.top_k,
        compartilhado,
        portao_compartilhado,
    }
}

fn gdn(g: &GgufFile, t: &Tam, camada: usize) -> PesosGdn {
    let canais = 2 * t.hk * t.dk + t.hv * t.dv;
    let (w_qkv, w_z) = if tem(g, &format!("blk.{camada}.attn_qkv_gate.weight")) {
        let w = f32_de(g, &format!("blk.{camada}.attn_qkv_gate.weight"));
        assert_eq!(
            w.len(),
            (canais + t.hv * t.dv) * t.dim,
            "attn_qkv_gate: tamanho inesperado"
        );
        (w[..canais * t.dim].to_vec(), w[canais * t.dim..].to_vec())
    } else {
        let qkv = f32_de(g, &format!("blk.{camada}.attn_qkv.weight"));
        assert_eq!(qkv.len(), canais * t.dim, "attn_qkv: tamanho inesperado");
        let z = f32_de(g, &format!("blk.{camada}.attn_gate.weight"));
        assert_eq!(
            z.len(),
            t.hv * t.dv * t.dim,
            "attn_gate: tamanho inesperado"
        );
        (qkv, z)
    };
    let (w_a, w_b) = if tem(g, &format!("blk.{camada}.ssm_beta_alpha.weight")) {
        let w = f32_de(g, &format!("blk.{camada}.ssm_beta_alpha.weight"));
        assert_eq!(
            w.len(),
            2 * t.hv * t.dim,
            "ssm_beta_alpha: tamanho inesperado"
        );
        // Ordem do loopy: beta nas primeiras hv linhas, alpha nas seguintes.
        (w[t.hv * t.dim..].to_vec(), w[..t.hv * t.dim].to_vec())
    } else {
        let a = f32_de(g, &format!("blk.{camada}.ssm_alpha.weight"));
        assert_eq!(a.len(), t.hv * t.dim, "ssm_alpha: tamanho inesperado");
        let b = f32_de(g, &format!("blk.{camada}.ssm_beta.weight"));
        assert_eq!(b.len(), t.hv * t.dim, "ssm_beta: tamanho inesperado");
        (a, b)
    };
    let conv = f32_de(g, &format!("blk.{camada}.ssm_conv1d.weight"));
    assert_eq!(conv.len(), 4 * canais, "ssm_conv1d: tamanho inesperado");
    let ssm_a = f32_de(g, &format!("blk.{camada}.ssm_a"));
    assert_eq!(ssm_a.len(), t.hv, "ssm_a: tamanho inesperado");
    let a_log: Vec<f32> = ssm_a.iter().map(|&v| (-v).ln()).collect();
    let dt_bias = f32_de(g, &format!("blk.{camada}.ssm_dt.bias"));
    assert_eq!(dt_bias.len(), t.hv, "ssm_dt.bias: tamanho inesperado");
    let w_norm = f32_de(g, &format!("blk.{camada}.ssm_norm.weight"));
    assert_eq!(w_norm.len(), t.dv, "ssm_norm: tamanho inesperado");
    let w_out = f32_de(g, &format!("blk.{camada}.ssm_out.weight"));
    assert_eq!(
        w_out.len(),
        t.hv * t.dv * t.dim,
        "ssm_out: tamanho inesperado"
    );
    PesosGdn {
        dim: t.dim,
        hk: t.hk,
        hv: t.hv,
        dk: t.dk,
        dv: t.dv,
        layout: Layout::Gguf,
        w_qkv,
        w_z,
        w_a,
        w_b,
        conv,
        a_log,
        dt_bias,
        w_norm,
        w_out,
        eps: t.eps,
    }
}
fn atencao(g: &GgufFile, t: &Tam, camada: usize) -> (PesosAtencao, Option<PesosIndexador>) {
    let w_q = f32_de(g, &format!("blk.{camada}.attn_q.weight"));
    assert_eq!(
        w_q.len(),
        t.cabecas_q * 2 * t.dim_cabeca * t.dim,
        "attn_q: tamanho inesperado"
    );
    let w_k = f32_de(g, &format!("blk.{camada}.attn_k.weight"));
    assert_eq!(
        w_k.len(),
        t.cabecas_kv * t.dim_cabeca * t.dim,
        "attn_k: tamanho inesperado"
    );
    let w_v = f32_de(g, &format!("blk.{camada}.attn_v.weight"));
    assert_eq!(
        w_v.len(),
        t.cabecas_kv * t.dim_cabeca * t.dim,
        "attn_v: tamanho inesperado"
    );
    let w_o = f32_de(g, &format!("blk.{camada}.attn_output.weight"));
    assert_eq!(
        w_o.len(),
        t.cabecas_q * t.dim_cabeca * t.dim,
        "attn_output: tamanho inesperado"
    );
    let w_q_norm = f32_de(g, &format!("blk.{camada}.attn_q_norm.weight"));
    assert_eq!(
        w_q_norm.len(),
        t.dim_cabeca,
        "attn_q_norm: tamanho inesperado"
    );
    let w_k_norm = f32_de(g, &format!("blk.{camada}.attn_k_norm.weight"));
    assert_eq!(
        w_k_norm.len(),
        t.dim_cabeca,
        "attn_k_norm: tamanho inesperado"
    );
    let p = PesosAtencao {
        dim: t.dim,
        cabecas_q: t.cabecas_q,
        cabecas_kv: t.cabecas_kv,
        dim_cabeca: t.dim_cabeca,
        dim_saida: t.dim_cabeca,
        fracao_rope: t.rope_dim as f32 / t.dim_cabeca as f32,
        theta: t.theta,
        eps: t.eps,
        w_q,
        w_k,
        w_v,
        w_o,
        w_q_norm,
        w_k_norm,
    };
    let idx = if tem(g, &format!("blk.{camada}.indexer.q_proj.weight")) {
        let q_proj = f32_de(g, &format!("blk.{camada}.indexer.q_proj.weight"));
        assert_eq!(
            q_proj.len(),
            t.idx_cabecas * t.idx_dim * t.dim,
            "indexer.q_proj: tamanho inesperado"
        );
        let k_proj = f32_de(g, &format!("blk.{camada}.indexer.k_proj.weight"));
        assert_eq!(
            k_proj.len(),
            t.idx_dim * t.dim,
            "indexer.k_proj: tamanho inesperado"
        );
        let q_norm = f32_de(g, &format!("blk.{camada}.indexer.q_norm.weight"));
        assert_eq!(
            q_norm.len(),
            t.idx_dim,
            "indexer.q_norm: tamanho inesperado"
        );
        let k_norm = f32_de(g, &format!("blk.{camada}.indexer.k_norm.weight"));
        assert_eq!(
            k_norm.len(),
            t.idx_dim,
            "indexer.k_norm: tamanho inesperado"
        );
        Some(PesosIndexador {
            dim: t.dim,
            cabecas: t.idx_cabecas,
            dim_cabeca: t.idx_dim,
            q_proj,
            k_proj,
            q_norm,
            k_norm,
            eps: t.eps,
            top_k: t.idx_top_k,
            kpool: t.kpool,
            theta: t.theta,
            fracao_rope: t.rope_dim as f32 / t.idx_dim as f32,
        })
    } else {
        None
    };
    (p, idx)
}
fn ple(g: &GgufFile, t: &Tam, camada: usize) -> PesosPle {
    let ple_key = f32_de(g, &format!("blk.{camada}.ple_key.weight"));
    assert_eq!(
        ple_key.len(),
        t.ple_dim * t.hc * t.dim,
        "ple_key: tamanho inesperado"
    );
    let ple_value = f32_de(g, &format!("blk.{camada}.ple_value.weight"));
    assert_eq!(
        ple_value.len(),
        t.ple_dim * t.dim,
        "ple_value: tamanho inesperado"
    );
    let norm_key = f32_de(g, &format!("blk.{camada}.ple_norm_key.weight"));
    assert_eq!(
        norm_key.len(),
        t.hc * t.dim,
        "ple_norm_key: tamanho inesperado"
    );
    let norm_query = f32_de(g, &format!("blk.{camada}.ple_norm_query.weight"));
    assert_eq!(
        norm_query.len(),
        t.hc * t.dim,
        "ple_norm_query: tamanho inesperado"
    );
    let norm_conv = f32_de(g, &format!("blk.{camada}.ple_norm_conv.weight"));
    assert_eq!(
        norm_conv.len(),
        t.hc * t.dim,
        "ple_norm_conv: tamanho inesperado"
    );
    let conv1d = f32_de(g, &format!("blk.{camada}.ple_conv1d.weight"));
    assert_eq!(
        conv1d.len(),
        4 * t.hc * t.dim,
        "ple_conv1d: tamanho inesperado"
    );
    PesosPle {
        ple_key,
        ple_value,
        norm_key,
        norm_query,
        norm_conv,
        conv1d,
        dim: t.dim,
        hc: t.hc,
        dim_chave: t.ple_dim,
        eps: t.eps,
    }
}

use std::sync::Arc;

use loopy_core::{qwen4_config::Qwen4Config, set_ref_compute, CpuQwen4Model, CpuQwen4State};
use loopy_gguf::{build_mini_qwen4_gguf, MiniQwen4Spec};
use zylos_gabarito::miniatura::{self, Camada, ConfigMini, Estado, Mistura, Modelo};

fn tam(c: &Qwen4Config, camada_qsa: usize) -> Tam {
    Tam {
        dim: c.hidden_size,
        hc: c.hc_count,
        posto_hc: c.hc_low_rank,
        cabecas_q: c.n_heads,
        cabecas_kv: c.n_kv_heads,
        dim_cabeca: c.head_dim,
        rope_dim: c.rope_dim,
        theta: c.rope_theta,
        eps: c.rms_norm_eps,
        hk: c.ssm_group_count,
        hv: c.ssm_time_step_rank,
        dk: c.ssm_state_size,
        dv: c.ssm_state_size,
        especialistas: c.n_experts,
        top_k: c.n_experts_used,
        ff: c.expert_ff,
        ff_comp: c.shared_expert_ff,
        idx_cabecas: c.indexer_n_heads,
        idx_dim: c.indexer_head_dim,
        idx_top_k: c.indexer_top_k,
        kpool: c.compress_ratios[camada_qsa],
        ple_dim: c.ple_dim(),
    }
}

fn montar(g: &GgufFile, c: &Qwen4Config) -> Modelo {
    let t = tam(c, 0);
    let config = ConfigMini {
        dim: c.hidden_size,
        hc: c.hc_count,
        posto_hc: c.hc_low_rank,
        vocab: c.vocab_size,
        camadas: c.n_trunk_layers,
        camada_ple: c.ple_layers.first().copied(),
        dim_ple: c.ple_dim(),
        especialistas: c.n_experts,
        top_k: c.n_experts_used,
        interno: c.expert_ff,
    };
    let mut camadas = Vec::with_capacity(c.n_trunk_layers);
    for i in 0..c.n_trunk_layers {
        let ti = tam(c, i);
        let ple = if c.ple_layers.contains(&i) {
            Some(ple(g, &ti, i))
        } else {
            None
        };
        let hc_atencao = hc(g, &ti, &format!("blk.{i}.hc_attn"));
        let mistura = if tem(g, &format!("blk.{i}.attn_q.weight")) {
            let (p, idx) = atencao(g, &ti, i);
            Mistura::Atencao(p, idx)
        } else {
            Mistura::Gdn(gdn(g, &ti, i))
        };
        let hc_ffn = hc(g, &ti, &format!("blk.{i}.hc_ffn"));
        let moe = moe(g, &ti, i);
        camadas.push(Camada {
            ple,
            hc_atencao,
            mistura,
            hc_ffn,
            moe,
        });
    }
    let embed = f32_de(g, "token_embd.weight");
    let lm_head = if tem(g, "output.weight") {
        f32_de(g, "output.weight")
    } else {
        embed.clone()
    };
    let hc_saida = hc(g, &t, "output_hc");
    Modelo {
        config,
        embed,
        camadas,
        hc_saida,
        lm_head,
    }
}

/// Por token: taps (fluxos depois de cada combinação + cur final), logits e embedding PLE.
type SaidaLoopy = (Vec<Vec<Vec<f32>>>, Vec<Vec<f32>>, Vec<Vec<f32>>);

fn rodar_loopy(m: &CpuQwen4Model, tokens: &[u32]) -> SaidaLoopy {
    let mut state = CpuQwen4State::new(m.config());
    let mut taps = Vec::with_capacity(tokens.len());
    let mut logits = Vec::with_capacity(tokens.len());
    let mut ple_emb = Vec::with_capacity(tokens.len());
    let mut buf = Vec::new();
    for (pos, &tok) in tokens.iter().enumerate() {
        state.taps = Some(Vec::new());
        let out = m.forward_tokens(&[tok], pos, &mut state).unwrap();
        let t = state.taps.take().unwrap_or_default();
        taps.push(t);
        logits.push(out.into_iter().next().expect("uma saída por token").logits);
        let historico: Vec<u32> = tokens[..=pos].to_vec();
        let ple_dim = m.config().ple_dim();
        buf.clear();
        buf.resize(ple_dim, 0.0);
        m.ple_hasher()
            .expect("o mini-Qwen4 tem PLE")
            .gather_ple_rows_f32(m.gguf(), &historico, pos, 1, &mut buf)
            .unwrap();
        ple_emb.push(buf.clone());
    }
    (taps, logits, ple_emb)
}

#[test]
fn miniatura_bate_com_loopy() {
    set_ref_compute(1, false);
    let gguf =
        Arc::new(GgufFile::from_bytes(build_mini_qwen4_gguf(&MiniQwen4Spec::default())).unwrap());
    let m = CpuQwen4Model::from_gguf(gguf.clone()).unwrap();
    let tokens: Vec<u32> = (0..24).map(|i| ((i * 37 + 11) % 250) as u32).collect();
    let (taps, logits, ple_emb) = rodar_loopy(&m, &tokens);
    let modelo = montar(&gguf, m.config());
    let mut estado = Estado::novo(&modelo);
    let mut maior = 0.0f32;
    for (pos, &tok) in tokens.iter().enumerate() {
        let saida = miniatura::passo(&modelo, &mut estado, tok as usize, pos, Some(&ple_emb[pos]));
        if let Some((marca, dif)) = miniatura::primeira_divergencia(&saida.marcas, &taps[pos], 1e-3)
        {
            panic!(
                "token {pos}: divergência na marca {marca} ({}) dif={dif}",
                miniatura::camada_da_marca(marca, modelo.config.camadas)
            );
        }
        for (a, b) in saida.logits.iter().zip(logits[pos].iter()) {
            maior = maior.max((a - b).abs());
        }
        assert!(
            saida
                .logits
                .iter()
                .zip(logits[pos].iter())
                .all(|(a, b)| (a - b).abs() <= 1e-3),
            "token {pos}: logits divergem"
        );
    }
    eprintln!("maior diferença geral: {maior}");
}

#[test]
fn erro_plantado_aparece_na_camada_certa() {
    set_ref_compute(1, false);
    let gguf =
        Arc::new(GgufFile::from_bytes(build_mini_qwen4_gguf(&MiniQwen4Spec::default())).unwrap());
    let m = CpuQwen4Model::from_gguf(gguf.clone()).unwrap();
    let tokens: Vec<u32> = (0..6).map(|i| ((i * 37 + 11) % 250) as u32).collect();
    let (taps, _logits, ple_emb) = rodar_loopy(&m, &tokens);
    let mut modelo = montar(&gguf, m.config());
    modelo.camadas[2].moe.roteador[0] += 0.5;
    let mut estado = Estado::novo(&modelo);
    let mut achou = false;
    for (pos, &tok) in tokens.iter().enumerate() {
        let saida = miniatura::passo(&modelo, &mut estado, tok as usize, pos, Some(&ple_emb[pos]));
        if let Some((marca, _dif)) =
            miniatura::primeira_divergencia(&saida.marcas, &taps[pos], 1e-3)
        {
            assert_eq!(marca, 5, "token {pos}: marca esperada 5, veio {marca}");
            achou = true;
            break;
        }
    }
    assert!(achou, "nenhuma divergência encontrada");
}
