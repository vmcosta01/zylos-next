### ARQUIVO: crates/zylos-rag/src/cache_modelos.rs
```rust
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum EstadoCache {
    Ausente,
    Esqueleto {
        faltando: Vec<String>,
        vazios: Vec<String>,
        truncados: Vec<(String, u64, u64)>,
    },
    Completo,
}

pub fn diagnosticar(pasta: &Path, arquivos: &[(&str, u64)]) -> EstadoCache {
    if !pasta.exists() {
        return EstadoCache::Ausente;
    }

    let mut faltando = Vec::new();
    let mut vazios = Vec::new();
    let mut truncados = Vec::new();

    for (nome, esperado) in arquivos {
        let caminho = pasta.join(nome);
        match fs::metadata(&caminho) {
            Ok(meta) => {
                let tamanho = meta.len();
                if tamanho == 0 {
                    vazios.push((*nome).to_string());
                } else if tamanho != *esperado {
                    truncados.push((*nome).to_string(), tamanho, *esperado);
                }
            }
            Err(_) => {
                faltando.push((*nome).to_string());
            }
        }
    }

    if faltando.is_empty() && vazios.is_empty() && truncados.is_empty() {
        EstadoCache::Completo
    } else {
        EstadoCache::Esqueleto {
            faltando,
            vazios,
            truncados,
        }
    }
}

pub fn limpar_esqueleto(pasta: &Path, arquivos: &[(&str, u64)]) -> std::io::Result<Vec<String>> {
    let mut apagados = Vec::new();

    for (nome, esperado) in arquivos {
        let caminho = pasta.join(nome);
        if let Ok(meta) = fs::metadata(&caminho) {
            let tamanho = meta.len();
            if tamanho == 0 || tamanho != *esperado {
                fs::remove_file(&caminho)?;
                apagados.push((*nome).to_string());
            }
        }
    }

    let entradas = fs::read_dir(pasta)?;
    for entrada in entradas {
        let entrada = entrada?;
        let caminho = entrada.path();
        if caminho.is_file() {
            if let Some(ext) = caminho.extension().and_then(|e| e.to_str()) {
                if ext == "parcial" || ext == "tmp" || ext == "part" {
                    if let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) {
                        fs::remove_file(&caminho)?;
                        apagados.push(nome.to_string());
                    }
                }
            }
        }
    }

    Ok(apagados)
}

pub fn conferir_para_ci(pasta: &Path, arquivos: &[(&str, u64)]) -> Result<(), String> {
    match diagnosticar(pasta, arquivos) {
        EstadoCache::Completo => Ok(()),
        EstadoCache::Ausente => Err(format!(
            "cache de modelos ausente em {}; apague a chave do cache ou rode o download",
            pasta.display()
        )),
        EstadoCache::Esqueleto {
            faltando,
            vazios,
            truncados,
        } => {
            let mut detalhes = Vec::new();
            if !faltando.is_empty() {
                detalhes.push(format!("faltando: {}", faltando.join(", ")));
            }
            if !vazios.is_empty() {
                detalhes.push(format!("vazios: {}", vazios.join(", ")));
            }
            if !truncados.is_empty() {
                let desc: Vec<String> = truncados
                    .iter()
                    .map(|(n, atual, esp)| format!("{n} ({atual}/{esp})"))
                    .collect();
                detalhes.push(format!("truncados: {}", desc.join(", ")));
            }
            Err(format!(
                "cache de modelos restaurado como esqueleto: {}; apague a chave do cache ou rode o download",
                detalhes.join("; ")
            ))
        }
    }
}
### ARQUIVO: crates/zylos-rag/tests/cache_modelos.rs
```rust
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
    let pasta = pasta_modelos(&ler);

    let arquivos = [
        (espec.onnx.nome, espec.onnx.bytes),
        (espec.tokenizador.nome, espec.tokenizador.bytes),
    ];

    if let Err(msg) = conferir_para_ci(&pasta, &arquivos) {
        panic!("{msg}");
    }
}
```

Notas:
- `EstadoCache` deriva `PartialEq` para facilitar asserções diretas nos testes.
- A limpeza ignora subdiretórios ao buscar temporários (`*.parcial`, `*.tmp`, `*.part`).
- O teste de integração real só executa se `ZYLOS_CONFERIR_CACHE_MODELOS=1` estiver definido.
- Assume-se que `ArquivoModelo` expõe os campos `nome` e `bytes` publicamente.