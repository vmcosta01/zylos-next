//! As ferramentas dos bots de ponta a ponta, com um contrato fictício em Word.

use std::path::Path;

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, ErroFerramenta};
use zylos_minutas::ferramentas::{todas, Opcoes};

const MARCADO: &[u8] = include_bytes!("../../zylos-word/tests/dados/contrato-marcado.docx");

async fn chamar(pasta: &Path, nome: &str, argumentos: Value) -> Result<String, ErroFerramenta> {
    let opcoes = Opcoes {
        acervo: None,
        autor: "Dra. Fictícia".into(),
    };
    let ferramenta = todas(opcoes)
        .into_iter()
        .find(|f| f.perfil().nome == nome)
        .expect("ferramenta registrada");
    let ctx = Contexto {
        pasta_trabalho: Some(pasta.to_path_buf()),
        ..Contexto::default()
    };
    ferramenta.executar(argumentos, &ctx).await.map(|s| {
        serde_json::to_value(&s.partes).unwrap()[0]["texto"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    })
}

#[tokio::test]
async fn le_marca_e_compara_sem_tocar_no_original() {
    let pasta = tempfile::tempdir().unwrap();
    std::fs::write(pasta.path().join("contrato.docx"), MARCADO).unwrap();

    let lido = chamar(
        pasta.path(),
        "contrato.ler",
        json!({"arquivo": "contrato.docx"}),
    )
    .await
    .unwrap();
    assert!(lido.contains("20%"), "{lido}");
    assert!(lido.contains("Ninguém disse o lado"), "{lido}");

    let pontos = json!([
        {
            "clausula": "2.2",
            "trecho": "pelo índice que a contratada escolher",
            "risco": "alto",
            "problema": "A contratada escolhe sozinha o índice.",
            "acao": "trocar",
            "sugestao": "pelo IPCA"
        },
        {
            "clausula": "4.1",
            "trecho": "O foro é o da comarca de Cidade Exemplo.",
            "risco": "baixo",
            "problema": "Falta o prazo de resposta.",
            "acao": "incluir",
            "sugestao": "As partes respondem aos avisos em cinco dias."
        },
        {
            "clausula": "9",
            "trecho": "não está no contrato",
            "risco": "baixo",
            "problema": "Some.",
            "acao": "trocar",
            "sugestao": "x"
        }
    ]);
    let sem_lado = json!({"arquivo": "contrato.docx", "pontos": pontos});
    let erro = chamar(pasta.path(), "contrato.marcar", sem_lado).await;
    assert!(matches!(erro, Err(ErroFerramenta::ArgumentosInvalidos(m)) if m.contains("lado")));

    let feito = chamar(
        pasta.path(),
        "contrato.marcar",
        json!({
            "arquivo": "contrato.docx",
            "lado": "a contratada",
            "clausulas": [{"clausula": "1.1", "efeito": "neutra", "nota": "Só descreve o serviço."}],
            "pontos": pontos
        }),
    )
    .await
    .unwrap();
    assert!(feito.contains("Faltou o parecer das cláusulas"), "{feito}");
    assert!(feito.contains("- 1.1: neutra. Só descreve"), "{feito}");
    assert!(feito.contains("não achei o trecho no contrato"), "{feito}");
    assert_eq!(
        std::fs::read(pasta.path().join("contrato.docx")).unwrap(),
        MARCADO
    );

    let marcado = chamar(
        pasta.path(),
        "contrato.ler",
        json!({"arquivo": "contrato-marcado.docx"}),
    )
    .await
    .unwrap();
    assert!(marcado.contains("Dra. Fictícia"), "{marcado}");

    let diferenca = chamar(
        pasta.path(),
        "contrato.comparar",
        json!({"antes": "contrato.docx", "depois": "contrato-limpo.docx"}),
    )
    .await
    .unwrap();
    assert!(diferenca.contains("IPCA"), "{diferenca}");
    assert!(diferenca.contains("cinco dias"), "{diferenca}");
    assert!(!diferenca.contains("muda de número"), "{diferenca}");
}

#[tokio::test]
async fn a_minuta_sai_em_word_com_as_lacunas() {
    let pasta = tempfile::tempdir().unwrap();
    let argumentos = json!({
        "proposta": "Preço: R$ 900,00 por mês.",
        "campos": [
            {"id": "preco", "valor": "R$ 900,00 por mês", "trecho": "R$ 900,00 por mês"},
            {"id": "foro", "valor": "Vitória/ES", "trecho": "foro de Vitória/ES"}
        ]
    });
    let feito = chamar(pasta.path(), "contrato.montar", argumentos)
        .await
        .unwrap();
    assert!(feito.contains("cidade do foro"), "{feito}");
    let lido = chamar(
        pasta.path(),
        "contrato.ler",
        json!({"arquivo": "minuta.docx"}),
    )
    .await
    .unwrap();
    assert!(lido.contains("Preço: R$ 900,00 por mês."), "{lido}");
    assert!(lido.contains("[FALTA: cidade do foro]"), "{lido}");
}

#[tokio::test]
async fn so_abre_docx_do_espaco_de_trabalho() {
    let pasta = tempfile::tempdir().unwrap();
    for nome in ["contrato.pdf", "../fora.docx", "contrato"] {
        let erro = chamar(pasta.path(), "contrato.ler", json!({"arquivo": nome})).await;
        assert!(erro.is_err(), "{nome}");
    }
}
