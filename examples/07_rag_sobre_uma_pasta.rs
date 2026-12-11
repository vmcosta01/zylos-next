//! 07 — RAG sobre uma pasta: indexa os arquivos e o agente responde citando o documento.
//!
//! `cargo run -p zylos-exemplos --example 07_rag_sobre_uma_pasta [pasta]`
//! Sem pasta, cria uma pequena de exemplo.

use std::sync::Arc;

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;

#[tokio::main]
async fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let pasta = match std::env::args().nth(1) {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let p = tmp.path().join("manual");
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(
                p.join("garantia.md"),
                "# Garantia\n\nTodo aparelho tem garantia de 18 meses a partir da compra.",
            )
            .unwrap();
            std::fs::write(
                p.join("entrega.md"),
                "# Entrega\n\nAs entregas para capitais levam até 3 dias úteis.",
            )
            .unwrap();
            p
        }
    };

    // Índice local (SQLite). `do_ambiente` escolhe o motor de embeddings configurado.
    let indice = Arc::new(
        zylos_rag::Indice::abrir(
            &tmp.path().join("indice.db"),
            zylos_rag::do_ambiente(&|n| std::env::var(n).ok()),
        )
        .unwrap(),
    );
    for arquivo in std::fs::read_dir(&pasta).unwrap().flatten() {
        let caminho = arquivo.path();
        if let Ok(texto) = std::fs::read_to_string(&caminho) {
            let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
            indice
                .adicionar("manual", &nome, &caminho.to_string_lossy(), &texto)
                .await
                .unwrap();
            println!("indexado: {nome}");
        }
    }

    let mut registro = Registro::novo();
    for f in zylos_ferramentas::documentos::ferramentas(indice) {
        registro.registrar_arc(f).unwrap();
    }
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "documentos.buscar".into(),
            argumentos: json!({"consulta": "quanto tempo de garantia", "colecao": "manual"}),
        },
        Some(r) => Volta::Texto(format!("Segundo os documentos: {r}")),
    });
    let agente = agente(roteiro, registro);
    let e = agente
        .executar(
            PedidoExecucao {
                bot: "suporte".into(),
                sistema: "Responda só com o que está nos documentos.".into(),
                tarefa: "Quanto tempo de garantia tem o aparelho?".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() && std::env::args().nth(1).is_none() {
        let r = e.resposta.unwrap();
        assert!(r.contains("18 meses") && r.contains("garantia.md"), "{r}");
    }
}
