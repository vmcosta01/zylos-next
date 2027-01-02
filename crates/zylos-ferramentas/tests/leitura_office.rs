//! 33.17: as leituras de Word, PowerPoint e Excel, chamadas pelo catálogo que os bots usam,
//! devolvem o mesmo que as gravações das skills originais do Hermes.
#![cfg(feature = "codigo")]

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Registro, Saida};

const FORMATOS: [(&str, &str); 3] = [
    ("documentos.ler_word", "docx"),
    ("documentos.ler_powerpoint", "pptx"),
    ("documentos.ler_excel", "xlsx"),
];

fn catalogo(casa: &Path) -> Registro {
    let casa = casa.to_string_lossy().into_owned();
    Registro::padrao_do_ambiente(&move |n: &str| (n == "HOME").then(|| casa.clone()))
}

fn gravacao(extensao: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zylos-assimilator/tests/fixtures")
        .join(format!("hermes_{extensao}_read"))
}

async fn chamar(
    catalogo: &Registro,
    raiz: &Path,
    nome: &str,
    argumentos: Value,
) -> Result<Saida, ErroFerramenta> {
    let ctx = Contexto {
        pasta_trabalho: Some(raiz.to_path_buf()),
        ..Default::default()
    };
    catalogo.chamar(nome, argumentos, &ctx).await
}

#[tokio::test]
async fn o_catalogo_devolve_o_mesmo_que_as_gravacoes_do_original() {
    let raiz = tempfile::tempdir().unwrap();
    let catalogo = catalogo(raiz.path());
    for (nome, extensao) in FORMATOS {
        let perfil = catalogo.perfil(nome).unwrap();
        assert_eq!(perfil.efeito, Efeito::Leitura);
        // 106.1: o que outra pessoa escreveu no arquivo passa pela cerca.
        assert!(perfil.capacidades.conteudo_externo, "{nome}");
        let texto =
            std::fs::read_to_string(gravacao(extensao).join("gravacao/recording.json")).unwrap();
        let gravado: Value = serde_json::from_str(&texto).unwrap();
        let mut conferidos = 0;
        for caso in gravado["cases"].as_array().unwrap() {
            let mut argumentos = caso["entrada"].clone();
            let campos = argumentos.as_object_mut().unwrap();
            // O catálogo sempre manda bytes em base64 e completa o modo que falta.
            let bytes = campos
                .remove("arquivo_b64")
                .and_then(|b| STANDARD.decode(b.as_str()?).ok());
            let (Some(bytes), true) = (bytes, campos.contains_key("modo")) else {
                continue;
            };
            let arquivo = format!("arquivo.{extensao}");
            std::fs::write(raiz.path().join(&arquivo), bytes).unwrap();
            campos.insert("caminho".into(), arquivo.into());

            let saida = chamar(&catalogo, raiz.path(), nome, argumentos.clone()).await;
            match caso["resultado"]["tipo"].as_str().unwrap() {
                "ok" => assert_eq!(
                    saida.unwrap().dados.as_ref(),
                    Some(&caso["resultado"]["valor"]["resultado"]),
                    "{nome} {argumentos}"
                ),
                _ => assert!(saida.is_err(), "{nome} {argumentos}"),
            }
            conferidos += 1;
        }
        assert!(conferidos >= 12, "{nome}: só {conferidos} casos");
    }
}

#[tokio::test]
async fn o_que_nao_foi_portado_devolve_erro_claro() {
    let raiz = tempfile::tempdir().unwrap();
    let catalogo = catalogo(raiz.path());
    std::fs::copy(
        gravacao("docx").join("documentos/relatorio.docx"),
        raiz.path().join("a.docx"),
    )
    .unwrap();
    for (nome, argumentos, esperado) in [
        (
            "documentos.ler_word",
            json!({"caminho": "a.docx", "modo": "imagens"}),
            "o modo `imagens` não foi portado do original",
        ),
        (
            "documentos.ler_word",
            json!({"caminho": "a.docx", "modo": "revisoes"}),
            "o modo `revisoes` não foi portado do original",
        ),
        (
            "documentos.ler_powerpoint",
            json!({"caminho": "a.pptx", "modo": "imagens"}),
            "o modo `imagens` não foi portado do original",
        ),
        (
            "documentos.ler_excel",
            json!({"caminho": "a.xlsx", "modo": "graficos"}),
            "o modo `graficos` não existe. Modos de documentos.ler_excel: folhas, json",
        ),
        (
            "documentos.ler_excel",
            json!({"caminho": "a.docx"}),
            "só lê .xlsx e .xls, .xlsb, .ods, e `a.docx` não é; para outro formato, use documentos.abrir",
        ),
        (
            "documentos.ler_word",
            json!({"caminho": "falta.docx"}),
            "não foi possível ler `falta.docx`",
        ),
    ] {
        let erro = chamar(&catalogo, raiz.path(), nome, argumentos)
            .await
            .unwrap_err()
            .to_string();
        assert!(erro.contains(esperado), "{erro}");
    }
}

/// Pedido de ler_excel com um .xls, que o bot faz antes de pensar em documentos.abrir.
#[tokio::test]
async fn formato_antigo_e_convertido_antes_da_leitura() {
    let casa = tempfile::tempdir().unwrap();
    let raiz = tempfile::tempdir().unwrap();
    let catalogo = catalogo(casa.path());
    let dados = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/dados/antigos");
    for (ferramenta, nome, argumentos, esperado) in [
        (
            "documentos.ler_word",
            "a.doc",
            json!({}),
            "Petição do quadrimestre",
        ),
        (
            "documentos.ler_word",
            "a.odt",
            json!({}),
            "Petição do quadrimestre",
        ),
        (
            "documentos.ler_powerpoint",
            "poi.ppt",
            json!({}),
            "This is the title on page 2",
        ),
        (
            "documentos.ler_excel",
            "a.xls",
            json!({"modo": "csv"}),
            "1234.56",
        ),
        (
            "documentos.ler_excel",
            "a.ods",
            json!({"modo": "csv"}),
            "1234.56",
        ),
    ] {
        std::fs::copy(dados.join(nome), raiz.path().join(nome)).unwrap();
        let mut argumentos = argumentos;
        argumentos["caminho"] = nome.into();
        let saida = chamar(&catalogo, raiz.path(), ferramenta, argumentos)
            .await
            .unwrap();
        let texto = format!("{:?}", saida.partes);
        assert!(texto.contains(esperado), "{nome}: {texto}");
    }
    std::fs::write(raiz.path().join("site.xls"), "<html><table></table></html>").unwrap();
    let erro = chamar(
        &catalogo,
        raiz.path(),
        "documentos.ler_excel",
        json!({"caminho": "site.xls"}),
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(erro.contains("use documentos.abrir"), "{erro}");
}
