//! Aceite do carregador do motor contra o mini-Qwen4 sintético do loopy (mesmos
//! nomes e formatos de tensor do GGUF real). O loopy só entra nos testes
//! (decisão do Victor em 24/12).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "teste de aceite: falhar alto é o comportamento certo"
)]
use std::io::Cursor;
use std::sync::Arc;

use loopy_core::{set_ref_compute, CpuQwen4Model, CpuQwen4State};
use loopy_gguf::{build_mini_qwen4_gguf, GgufFile, MiniQwen4Spec};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::especular::{passo_mtp, EstadoMtpMotor};
use zylos_motor::montagem::{montar, montar_mtp, montar_no_disco};
use zylos_motor::perfil::Perfil;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tronco::{passo, EstadoMotor};

#[test]
fn configuracao_lida_bate_com_a_do_loopy() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let gguf = Arc::new(GgufFile::from_bytes(bytes.clone()).unwrap());
    let r = CpuQwen4Model::from_gguf(gguf).unwrap();
    let c = r.config();
    let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let n = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    assert_eq!(n.dim, c.hidden_size);
    assert_eq!(n.hc, c.hc_count);
    assert_eq!(n.posto_hc, c.hc_low_rank);
    assert_eq!(n.vocab, c.vocab_size);
    assert_eq!(n.camadas, c.n_trunk_layers);
    assert_eq!(
        (n.cabecas_q, n.cabecas_kv, n.dim_cabeca),
        (c.n_heads, c.n_kv_heads, c.head_dim)
    );
    assert_eq!(n.rope_dim, c.rope_dim);
    assert_eq!(n.theta, c.rope_theta);
    assert_eq!(n.eps, c.rms_norm_eps);
    assert_eq!(
        (n.hk, n.hv, n.dk),
        (c.ssm_group_count, c.ssm_time_step_rank, c.ssm_state_size)
    );
    assert_eq!((n.especialistas, n.top_k), (c.n_experts, c.n_experts_used));
    assert_eq!((n.ff, n.ff_comp), (c.expert_ff, c.shared_expert_ff));
    assert_eq!(
        (n.idx_cabecas, n.idx_dim, n.idx_top_k),
        (c.indexer_n_heads, c.indexer_head_dim, c.indexer_top_k)
    );
    assert_eq!(n.compress, c.compress_ratios);
    assert_eq!(n.ple_camadas, c.ple_layers);
    assert_eq!(n.ple_dim, c.ple_dim());
}

#[test]
fn mini_qwen4_aberto_pelo_carregador_bate_com_o_loopy() {
    set_ref_compute(1, false);
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let gguf = Arc::new(GgufFile::from_bytes(bytes.clone()).unwrap());
    let referencia = CpuQwen4Model::from_gguf(gguf.clone()).unwrap();

    let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    assert_eq!(config.camadas, referencia.config().n_trunk_layers);
    assert_eq!(config.vocab, referencia.config().vocab_size);
    let modelo = montar(&mut leitor, &config).unwrap();
    let mut estado = EstadoMotor::novo(&modelo);
    let mut estado_ref = CpuQwen4State::new(referencia.config());

    let tokens: Vec<u32> = (0..24).map(|i| ((i * 37 + 11) % 250) as u32).collect();
    let ple_dim = referencia.config().ple_dim();
    let mut ple = vec![0.0f32; ple_dim];
    let mut maior = 0.0f32;
    for (pos, &tok) in tokens.iter().enumerate() {
        let esperado = referencia
            .forward_tokens(&[tok], pos, &mut estado_ref)
            .unwrap()
            .into_iter()
            .next()
            .unwrap()
            .logits;
        ple.iter_mut().for_each(|v| *v = 0.0);
        referencia
            .ple_hasher()
            .expect("o mini-Qwen4 tem PLE")
            .gather_ple_rows_f32(referencia.gguf(), &tokens[..=pos], pos, 1, &mut ple)
            .unwrap();
        let saida = passo(&modelo, &mut estado, tok as usize, pos, Some(&ple)).unwrap();
        assert_eq!(saida.logits.len(), esperado.len());
        for (a, b) in saida.logits.iter().zip(&esperado) {
            maior = maior.max((a - b).abs());
        }
        assert!(maior <= 1e-3, "token {pos}: logits divergem ({maior})");
    }
    eprintln!("maior diferença: {maior}");
}

#[test]
fn especialistas_lidos_do_disco_dao_os_mesmos_logits_da_memoria() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let caminho =
        std::env::temp_dir().join(format!("mini-qwen4-disco-{}.gguf", std::process::id()));
    std::fs::write(&caminho, &bytes).unwrap();

    let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    let na_memoria = montar(&mut leitor, &config).unwrap();

    // Orçamento pequeno de propósito: força faltas e despejos no cache.
    let arquivo = ArquivoEspecialistas::abrir(&caminho, 4 << 20).unwrap();
    let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let no_disco = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo)).unwrap();
    // A miniatura tem output.weight próprio: a tabela de embeddings fica no arquivo.
    assert!(
        no_disco.embed_no_arquivo.is_some() && no_disco.embed.linhas() == 0,
        "token_embd devia ficar no arquivo"
    );

    let mut e1 = EstadoMotor::novo(&na_memoria);
    let mut e2 = EstadoMotor::novo(&no_disco);
    let ple = vec![0.25f32; config.ple_dim];
    for pos in 0..24 {
        let tok = (pos * 37 + 11) % 250;
        let a = passo(&na_memoria, &mut e1, tok, pos, Some(&ple)).unwrap();
        let b = passo(&no_disco, &mut e2, tok, pos, Some(&ple)).unwrap();
        assert_eq!(a.logits, b.logits, "token {pos}: disco difere da memória");
    }
    arquivo.aguardar_adiantamentos();
    let stats = arquivo.estatisticas();
    eprintln!("cache: {stats:?}");
    // Quando a leitura adiantada chega sempre a tempo, não há falta: os
    // especialistas vieram do disco pelo adiantamento.
    assert!(
        stats.faltas + stats.adiantados > 0,
        "nenhum especialista foi lido do disco: {stats:?}"
    );
    // A passada adivinha os especialistas da camada seguinte e os lê antes.
    assert!(stats.adiantados > 0, "nada foi adiantado: {stats:?}");
    assert!(
        stats.acertos > 0 && stats.despejos > 0,
        "o cache não foi exercitado: {stats:?}"
    );
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn perfil_salvo_aquece_o_cache_da_sessao_seguinte() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let pid = std::process::id();
    let caminho = std::env::temp_dir().join(format!("mini-qwen4-perfil-{pid}.gguf"));
    let caminho_perfil = std::env::temp_dir().join(format!("mini-qwen4-perfil-{pid}.txt"));
    std::fs::write(&caminho, &bytes).unwrap();
    let config =
        ConfigQwen4::do_gguf(Leitor::novo(Cursor::new(bytes.clone())).unwrap().gguf()).unwrap();
    let ple = vec![0.25f32; config.ple_dim];
    // Orçamento que cabe tudo: o que muda entre as sessões é só o perfil.
    let sessao = |perfil: Option<&Perfil>| {
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 64 << 20).unwrap();
        let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
        let m = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo)).unwrap();
        if let Some(p) = perfil {
            p.aquecer(&m, 256);
        }
        let mut e = EstadoMotor::novo(&m);
        let mut logits = Vec::new();
        for pos in 0..12 {
            let tok = (pos * 37 + 11) % 250;
            logits.push(passo(&m, &mut e, tok, pos, Some(&ple)).unwrap().logits);
        }
        arquivo.aguardar_adiantamentos();
        (logits, arquivo.estatisticas(), arquivo.usos())
    };
    let (primeira, stats1, usos) = sessao(None);
    assert!(stats1.faltas + stats1.acertos > 0 && !usos.is_empty());
    Perfil::das_contagens(&usos)
        .salvar(&caminho_perfil)
        .unwrap();
    let perfil = Perfil::carregar(&caminho_perfil).unwrap();
    assert!(!perfil.is_empty());
    let (segunda, stats2, _) = sessao(Some(&perfil));
    eprintln!("sem perfil: {stats1:?}\ncom perfil: {stats2:?}");
    assert_eq!(primeira, segunda, "o perfil mudou a resposta");
    // Todo especialista pedido na primeira sessão já estava no cache.
    assert_eq!(stats2.faltas, 0, "{stats2:?}");
    assert!(stats2.adiantados > 0);
    let _ = std::fs::remove_file(&caminho);
    let _ = std::fs::remove_file(&caminho_perfil);
}

#[test]
fn camada_de_rascunho_aberta_pelo_carregador_bate_com_o_loopy() {
    set_ref_compute(1, false);
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let gguf = Arc::new(GgufFile::from_bytes(bytes.clone()).unwrap());
    let referencia = CpuQwen4Model::from_gguf(gguf).unwrap();
    assert!(referencia.has_mtp());

    let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    let modelo = montar(&mut leitor, &config).unwrap();
    let mtp = montar_mtp(&mut leitor, &config, None)
        .unwrap()
        .expect("tem MTP");
    let mut estado = EstadoMotor::novo(&modelo);
    let mut estado_mtp = EstadoMtpMotor::novo(&mtp);
    let mut estado_ref = CpuQwen4State::new(referencia.config());

    let tokens: Vec<u32> = (0..12).map(|i| ((i * 53 + 7) % 250) as u32).collect();
    let mut ple = vec![0.0f32; referencia.config().ple_dim()];
    let mut maior = 0.0f32;
    for pos in 0..tokens.len() - 1 {
        let tok = tokens[pos];
        referencia
            .forward_tokens(&[tok], pos, &mut estado_ref)
            .unwrap();
        ple.iter_mut().for_each(|v| *v = 0.0);
        referencia
            .ple_hasher()
            .unwrap()
            .gather_ple_rows_f32(referencia.gguf(), &tokens[..=pos], pos, 1, &mut ple)
            .unwrap();
        let saida = passo(&modelo, &mut estado, tok as usize, pos, Some(&ple)).unwrap();
        let proximo = tokens[pos + 1];
        let esperado = referencia
            .forward_mtp_step(proximo, pos + 1, &saida.h_nextn, &mut estado_ref)
            .unwrap()
            .logits;
        let nosso = passo_mtp(
            &modelo,
            &mtp,
            &mut estado_mtp,
            proximo as usize,
            &saida.h_nextn,
            pos + 1,
            true,
        )
        .unwrap();
        let logits = nosso.logits.expect("pedimos os logits");
        assert_eq!(logits.len(), esperado.len());
        for (a, b) in logits.iter().zip(&esperado) {
            maior = maior.max((a - b).abs());
        }
        assert!(
            maior <= 1e-3,
            "rascunho na posição {pos}: logits divergem ({maior})"
        );
    }
    eprintln!("rascunho, maior diferença: {maior}");
}

#[test]
fn tabela_ple_lida_do_disco_bate_com_o_loopy() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let caminho = std::env::temp_dir().join(format!("mini-qwen4-ple-{}.gguf", std::process::id()));
    std::fs::write(&caminho, &bytes).unwrap();
    let gguf = Arc::new(GgufFile::from_bytes(bytes.clone()).unwrap());
    let referencia = CpuQwen4Model::from_gguf(gguf).unwrap();
    let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let tabela = TabelaPle::abrir(leitor.gguf(), &caminho).unwrap();
    assert_eq!(tabela.dim(), referencia.config().ple_dim());

    // Inclui o EOS do PLE no meio, para exercitar o corte do contexto.
    let eos = referencia.ple_hasher().unwrap().eos_token_id;
    let mut tokens: Vec<u32> = (0..24).map(|i| ((i * 37 + 11) % 250) as u32).collect();
    tokens[9] = eos;
    let mut nosso = vec![0.0f32; tabela.dim()];
    let mut deles = vec![0.0f32; tabela.dim()];
    for pos in 0..tokens.len() {
        tabela.juntar(&tokens, pos, &mut nosso).unwrap();
        referencia
            .ple_hasher()
            .unwrap()
            .gather_ple_rows_f32(referencia.gguf(), &tokens, pos, 1, &mut deles)
            .unwrap();
        assert!(
            nosso
                .iter()
                .zip(&deles)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "posição {pos}: tabela difere do loopy"
        );
    }
    let _ = std::fs::remove_file(&caminho);
}
