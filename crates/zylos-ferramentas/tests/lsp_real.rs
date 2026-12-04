//! 37.18 com um servidor de verdade: só roda se o `rust-analyzer` estiver no PATH.

use std::time::Duration;

use serde_json::json;
use zylos_ferramentas::lsp::{self, Severidade};
use zylos_ferramentas::Contexto;

fn tem_rust_analyzer() -> bool {
    std::process::Command::new("rust-analyzer")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn projeto() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname = \"exemplo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::create_dir_all(d.path().join("src")).unwrap();
    std::fs::write(
        d.path().join("src/main.rs"),
        "fn soma(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn main() {\n    let x: i32 = \"texto\";\n    println!(\"{}\", soma(x, 2));\n}\n",
    )
    .unwrap();
    d
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rust_analyzer_ve_erro_de_tipo_e_acha_definicao() {
    if !tem_rust_analyzer() {
        eprintln!("rust-analyzer ausente; teste pulado");
        return;
    }
    let d = projeto();
    let raiz = d.path().canonicalize().unwrap();
    let ctx = Contexto {
        pasta_trabalho: Some(raiz.clone()),
        ..Default::default()
    };
    let todas = lsp::todas();
    let ferramenta = |nome: &str| {
        todas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .unwrap()
            .clone()
    };

    // Diagnósticos: o `let x: i32 = "texto"` é erro de tipo.
    let saida = ferramenta("codigo.diagnosticos")
        .executar(json!({"caminho": "src/main.rs", "espera_s": 120}), &ctx)
        .await
        .unwrap();
    let texto = format!("{:?}", saida.partes);
    assert!(texto.contains("src/main.rs:6:"), "{texto}");
    assert!(texto.contains("erro"), "{texto}");

    // Definição: `soma` na linha 7 aponta para a linha 1.
    let saida = ferramenta("codigo.definicao")
        .executar(
            json!({"caminho": "src/main.rs", "linha": 7, "coluna": 21}),
            &ctx,
        )
        .await
        .unwrap();
    let texto = format!("{:?}", saida.partes);
    assert!(texto.contains("src/main.rs:1:4"), "{texto}");

    // Referências de `soma`: a declaração e o uso.
    let saida = ferramenta("codigo.referencias")
        .executar(
            json!({"caminho": "src/main.rs", "linha": 1, "coluna": 4}),
            &ctx,
        )
        .await
        .unwrap();
    let texto = format!("{:?}", saida.partes);
    assert!(
        texto.contains("src/main.rs:1:4") && texto.contains("src/main.rs:7:"),
        "{texto}"
    );

    // Depois de "editar" e corrigir, a nota pós-edição some.
    let main = raiz.join("src/main.rs");
    let nota = lsp::nota_pos_edicao(&raiz, std::slice::from_ref(&main)).await;
    assert!(
        nota.as_deref().unwrap_or("").contains("main.rs:6"),
        "{nota:?}"
    );
    std::fs::write(
        &main,
        "fn soma(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn main() {\n    let x: i32 = 1;\n    println!(\"{}\", soma(x, 2));\n}\n",
    )
    .unwrap();
    let nota = lsp::nota_pos_edicao(&raiz, std::slice::from_ref(&main)).await;
    assert!(nota.is_none(), "{nota:?}");

    // A ferramenta de gravar junta os erros na resposta para o agente.
    let escrever = zylos_ferramentas::arquivos::todas()
        .into_iter()
        .find(|f| f.perfil().nome == "arquivos.escrever")
        .unwrap();
    let saida = escrever
        .executar(
            json!({"caminho": "src/main.rs", "conteudo": "fn main() {\n    let y: u8 = \"x\";\n}\n"}),
            &ctx,
        )
        .await
        .unwrap();
    let texto = format!("{:?}", saida.partes);
    assert!(
        texto.contains("Erros que o servidor de linguagem viu") && texto.contains("main.rs:2:"),
        "{texto}"
    );
    let _ = (Severidade::Erro, Duration::from_secs(0));
}
