Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Revise SÓ esta tarefa, em duas partes:
1. CUMPRE O PEDIDO? Compare item por item com a especificação abaixo. Liste o que falta ou foi feito diferente.
2. QUALIDADE: bugs reais, casos de borda, segurança (nunca apagar fora da pasta), testes frágeis, clippy.
Responda em português, no formato: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois uma lista numerada de problemas, cada um com arquivo, trecho e correção sugerida (código curto). Não reescreva os arquivos inteiros. Sem elogios. No máximo 60 linhas.

=== ESPECIFICAÇÃO DA TAREFA ===
TAREFA:
Item F39.65 (inspirado no cognee-rs): menos falha intermitente na instalação do RAG local (ONNX). O cache do CI (actions/cache) às vezes restaura a pasta dos modelos como "esqueleto": pastas e arquivos existem, mas vazios ou truncados; aí o build/teste falha de forma intermitente.

Contexto do código atual em `crates/zylos-rag/src/embeddings_onnx.rs`: existe `pub struct ArquivoModelo { pub nome: &'static str, pub remoto, pub sha256, pub bytes: u64 }` (cada arquivo do modelo) e `pub struct Especificacao { pub id: &'static str, pub onnx: ArquivoModelo, pub tokenizador: ArquivoModelo, .. }`, constantes `E5_LARGE`, `E5_SMALL`, `pub fn especificacao_do_ambiente(ambiente: &dyn Fn(&str)->Option<String>) -> Especificacao`, `pub fn pasta_modelos(ambiente: &dyn Fn(&str)->Option<String>) -> PathBuf`. O reranker jina fica em outro módulo; trate a lista de arquivos de forma genérica: `&[(&str /*nome*/, u64 /*bytes*/)]`.
Escreva `crates/zylos-rag/src/cache_modelos.rs` (eu adiciono `pub mod cache_modelos;` ao lib.rs):
- `pub enum EstadoCache { Ausente /*pasta não existe ou vazia*/, Esqueleto { faltando: Vec<String>, vazios: Vec<String>, truncados: Vec<(String, u64, u64)> }, Completo }`.
- `pub fn diagnosticar(pasta: &Path, arquivos: &[(&str, u64)]) -> EstadoCache` (só metadados, não lê o conteúdo). Arquivo com tamanho maior que o esperado também é truncado/errado.
- `pub fn limpar_esqueleto(pasta: &Path, arquivos: &[(&str, u64)]) -> std::io::Result<Vec<String>>`: apaga só os arquivos listados que estão vazios ou com tamanho errado, e arquivos temporários de download que sobraram (`*.parcial`, `*.tmp`, `*.part`) na pasta; nunca apaga nada fora da pasta nem arquivos não listados; devolve os apagados. Assim o download seguinte recomeça limpo em vez de falhar.
- `pub fn conferir_para_ci(pasta: &Path, arquivos: &[(&str, u64)]) -> Result<(), String>`: Ok se Completo; Err com mensagem clara listando o que falta se Ausente ou Esqueleto ("cache de modelos restaurado como esqueleto: ...; apague a chave do cache ou rode o download").
Escreva também o teste de integração `crates/zylos-rag/tests/cache_modelos.rs`: semeia em tempfile um cache esqueleto (pasta + arquivo vazio + arquivo truncado + `x.onnx.parcial` + um arquivo alheio `leia-me.txt`) com tamanhos esperados pequenos (ex.: 10 e 20 bytes), confere que diagnosticar dá Esqueleto com as listas certas, que conferir_para_ci falha, que limpar_esqueleto apaga só o vazio, o truncado e o .parcial (leia-me.txt fica), e que depois de escrever os arquivos com o tamanho certo vira Completo. Mais um teste `#[test] fn cache_do_ci_completo()` que só roda de verdade se a variável `ZYLOS_CONFERIR_CACHE_MODELOS=1` estiver definida (senão retorna cedo): usa `especificacao_do_ambiente` e `pasta_modelos` com `std::env::var` e chama `conferir_para_ci` com o onnx e o tokenizador, falhando com a mensagem.

=== crates/zylos-rag/src/cache_modelos.rs ===
//! Cache dos modelos do RAG local (F39.65).
//!
//! O cache do CI às vezes volta como "esqueleto": a pasta e os nomes existem, mas os
//! arquivos estão vazios ou truncados, e o carregamento falha de forma intermitente.
//! Aqui só se olham os tamanhos (o SHA-256 é conferido ao carregar).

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
    let vazia = fs::read_dir(pasta)
        .map(|mut d| d.next().is_none())
        .unwrap_or(true);
    if vazia {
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
                    truncados.push(((*nome).to_string(), tamanho, *esperado));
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
            if meta.is_file() && tamanho != *esperado {
                fs::remove_file(&caminho)?;
                apagados.push((*nome).to_string());
            }
        }
    }

    let Ok(entradas) = fs::read_dir(pasta) else {
        return Ok(apagados);
    };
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

=== crates/zylos-rag/tests/cache_modelos.rs ===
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

=== diff em embeddings_onnx.rs (garantir_arquivos) e no CI ===
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index e88d92e..80e3f97 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -81,6 +81,13 @@ jobs:
           path: .modelos
           key: modelos-e5-large-0a8d65db-jina-v2-c5220cf8
       - run: cargo run --release -p zylos-rag --example baixar_modelo
+      # F39.65: o cache às vezes volta como esqueleto (arquivos vazios ou truncados). O
+      # download acima apaga o esqueleto e baixa de novo; aqui o job falha se a pasta
+      # ainda não estiver completa, antes de salvar um cache ruim para os próximos.
+      - name: Cache de modelos completo
+        env:
+          ZYLOS_CONFERIR_CACHE_MODELOS: "1"
+        run: cargo test --release -p zylos-rag --test cache_modelos
       # A velocidade do runner varia muito (o mesmo passo levou 19 min e mais de 70 min):
       # o processador fica registrado para comparar.
       - name: Processador do runner
diff --git a/crates/zylos-rag/src/embeddings_onnx.rs b/crates/zylos-rag/src/embeddings_onnx.rs
index 5a88918..0b18d5f 100644
--- a/crates/zylos-rag/src/embeddings_onnx.rs
+++ b/crates/zylos-rag/src/embeddings_onnx.rs
@@ -210,6 +210,18 @@ pub(crate) async fn garantir_arquivos(
         .connect_timeout(std::time::Duration::from_secs(30))
         .build()
         .map_err(|e| e.to_string())?;
+    if pode_baixar {
+        // F39.65: arquivo vazio ou truncado (cache restaurado como esqueleto, download
+        // interrompido) é apagado antes, para o download recomeçar limpo.
+        let lista: Vec<(&str, u64)> = arquivos.iter().map(|a| (a.nome, a.bytes)).collect();
+        match crate::cache_modelos::limpar_esqueleto(pasta, &lista) {
+            Ok(apagados) if !apagados.is_empty() => {
+                tracing::warn!(?apagados, pasta = %pasta.display(), "cache de modelos incompleto; baixando de novo");
+            }
+            Ok(_) => {}
+            Err(e) => tracing::warn!(erro = %e, "não consegui limpar o cache de modelos"),
+        }
+    }
     for a in arquivos.iter().copied() {
         let destino = pasta.join(a.nome);
         if destino.exists() {
