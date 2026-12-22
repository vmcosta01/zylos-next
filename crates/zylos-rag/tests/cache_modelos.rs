//! F39.65: cache de modelos restaurado como esqueleto.

use std::fs;
use zylos_rag::cache_modelos::{conferir_para_ci, diagnosticar, limpar_esqueleto, EstadoCache};
use zylos_rag::embeddings_onnx::{especificacao_do_ambiente, pasta_modelos};

#[test]
fn diagnostico_e_limpeza_de_esqueleto() {
    let dir = tempfile::tempdir().expect("criar tempdir");
    let pasta = dir.path();

    // Semeia cache esqueleto: vazio, truncado, parcial e alheio
    fs::write(pasta.join("modelo.onnx"), b"").expect("escrever vazio");
    fs::write(pasta.join("tok.json"), b"12345").expect("escrever truncado");
    fs::write(pasta.join("x.onnx.parcial"), b"lixo").expect("escrever parcial");
    fs::write(pasta.join("leia-me.txt"), b"nao apagar").expect("escrever alheio");

    let arquivos = [("modelo.onnx", 10u64), ("tok.json", 20u64)];

    // Confere diagnóstico
    let estado = diagnosticar(pasta, &arquivos);
    match &estado {
        EstadoCache::Esqueleto {
            faltando,
            vazios,
            truncados,
        } => {
            assert!(faltando.is_empty());
            assert_eq!(vazios, &["modelo.onnx".to_string()]);
            assert_eq!(truncados.len(), 1);
            assert_eq!(truncados[0].0, "tok.json");
            assert_eq!(truncados[0].1, 5);
            assert_eq!(truncados[0].2, 20);
        }
        outro => panic!("esperado Esqueleto, obtido {:?}", outro),
    }

    // Conferência para CI deve falhar
    let erro = conferir_para_ci(pasta, &arquivos).unwrap_err();
    assert!(erro.contains("esqueleto"));
    assert!(erro.contains("vazios: modelo.onnx"));
    assert!(erro.contains("truncados: tok.json (5/20)"));

    // Limpa esqueleto
    let apagados = limpar_esqueleto(pasta, &arquivos).expect("limpar");
    assert!(apagados.contains(&"modelo.onnx".to_string()));
    assert!(apagados.contains(&"tok.json".to_string()));
    assert!(apagados.contains(&"x.onnx.parcial".to_string()));
    assert!(!apagados.contains(&"leia-me.txt".to_string()));

    // Alheio sobrevive
    assert!(pasta.join("leia-me.txt").exists());
    assert!(!pasta.join("modelo.onnx").exists());
    assert!(!pasta.join("tok.json").exists());
    assert!(!pasta.join("x.onnx.parcial").exists());

    // Escreve com tamanhos corretos
    fs::write(pasta.join("modelo.onnx"), vec![0u8; 10]).expect("escrever correto");
    fs::write(pasta.join("tok.json"), vec![0u8; 20]).expect("escrever correto");

    // Agora é completo
    let estado = diagnosticar(pasta, &arquivos);
    assert_eq!(estado, EstadoCache::Completo);
    assert!(conferir_para_ci(pasta, &arquivos).is_ok());
}

#[test]
fn cache_do_ci_completo() {
    if std::env::var("ZYLOS_CONFERIR_CACHE_MODELOS").as_deref() != Ok("1") {
        return;
    }

    let ler = |chave: &str| std::env::var(chave).ok();
    let espec = especificacao_do_ambiente(&ler);
    let pasta = pasta_modelos(&ler).join(espec.id);

    let arquivos = [
        (espec.onnx.nome, espec.onnx.bytes),
        (espec.tokenizador.nome, espec.tokenizador.bytes),
    ];

    if let Err(msg) = conferir_para_ci(&pasta, &arquivos) {
        panic!("{msg}");
    }
}
