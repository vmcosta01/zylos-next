//! Formatos que o zylos não lê direto: os antigos do Office (F94.5; `.doc`, `.xls`, `.ppt` e
//! parentes) viram o formato novo, e os do Photoshop e do InDesign (F94.6), um Markdown. Quem
//! converte são as peças da storytold, dentro do sandbox.

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::photoshop_indesign as design;
use crate::plugins_wasm::{chamar_grande, Pacote};

static PLANILHA: Pacote = Pacote::grande(
    "planilha",
    include_bytes!("../../zylos-sandbox/tests/plugins/craft-planilha.wasm"),
);

/// Os formatos do Office que [`modernizar`] converte.
const ANTIGOS: [&str; 8] = ["doc", "dot", "rtf", "odt", "ppt", "xls", "xlsb", "ods"];

/// Um documento que `zylos_rag::formatos` sabe ler.
pub struct Moderno {
    pub nome: String,
    pub bytes: Vec<u8>,
    /// O que a conversão deixou de fora.
    pub avisos: Vec<String>,
}

/// Se [`modernizar`] converte essa extensão, em minúsculas.
pub fn converte(extensao: &str) -> bool {
    ANTIGOS.contains(&extensao) || design::EXTENSOES.contains(&extensao)
}

/// O documento de formato antigo sai convertido e com a extensão nova; qualquer outro passa como
/// veio.
pub async fn modernizar(
    nome: &str,
    bytes: Vec<u8>,
    cancelar: &CancellationToken,
) -> Result<Moderno, String> {
    let pronto = |nome: String, bytes| Moderno {
        nome,
        bytes,
        avisos: Vec::new(),
    };
    let extensao = Path::new(nome)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !converte(&extensao) {
        return Ok(pronto(nome.to_string(), bytes));
    }
    if design::EXTENSOES.contains(&extensao.as_str()) {
        let lido = design::ler(bytes, cancelar).await;
        let lido = lido.map_err(|e| motivo(&e.to_string()))?;
        return Ok(Moderno {
            nome: format!("{nome}.md"),
            bytes: lido.texto.into_bytes(),
            avisos: lido.avisos,
        });
    }
    // Muito sistema exporta uma página HTML com nome de .doc ou de .xls.
    if parece_html(&bytes) {
        return Ok(pronto(format!("{nome}.html"), bytes));
    }
    let arquivo = STANDARD.encode(&bytes);
    drop(bytes);
    let (peca, entrada, campo, nova) = match extensao.as_str() {
        "xls" | "xlsb" | "ods" => (
            &PLANILHA,
            json!({"arquivo_b64": arquivo}),
            "xlsx_b64",
            "xlsx",
        ),
        "ppt" => (
            &crate::apresentacao::PECA,
            json!({"arquivo_b64": arquivo, "pptx": true}),
            "pptx_b64",
            "pptx",
        ),
        _ => (
            &crate::word_pdf::PECA,
            json!({"fazer": "docx", "arquivo_b64": arquivo}),
            "docx_b64",
            "docx",
        ),
    };
    let r = chamar_grande(peca, &entrada, cancelar)
        .await
        .map_err(|e| motivo(&e.to_string()))?;
    let bytes = r[campo]
        .as_str()
        .and_then(|b| STANDARD.decode(b).ok())
        .ok_or_else(|| format!("a conversão do .{extensao} não devolveu o arquivo"))?;
    let avisos = match nova {
        "xlsx" => serde_json::from_value(r["avisos"].clone()).unwrap_or_default(),
        _ => Vec::new(),
    };
    Ok(Moderno {
        nome: format!("{nome}.{nova}"),
        bytes,
        avisos,
    })
}

/// As peças dizem o motivo em inglês, e às vezes falam do programa de onde vieram.
fn motivo(erro: &str) -> String {
    let casos = [
        (
            "SenhaError",
            "o arquivo tem senha: tire a senha e mande de novo",
        ),
        (
            "password",
            "o arquivo tem senha: tire a senha e mande de novo",
        ),
        (
            "(BIFF5)",
            "a planilha é do Excel 95 ou mais velha, que não sei abrir: salve como .xlsx",
        ),
        (
            "Word 6.0/95",
            "o documento é do Word 95 em alfabeto oriental, que não sei abrir: salve como .docx",
        ),
    ];
    let achado = casos.iter().find(|(parte, _)| erro.contains(parte));
    achado.map_or_else(
        || format!("o arquivo está estragado ou não é do tipo que o nome diz ({erro})"),
        |(_, texto)| texto.to_string(),
    )
}

fn parece_html(bytes: &[u8]) -> bool {
    let sem_marca = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let comeco = String::from_utf8_lossy(&sem_marca[..sem_marca.len().min(1024)]).to_lowercase();
    let comeco = comeco.trim_start();
    comeco.starts_with('<') && (comeco.contains("<html") || comeco.contains("<table"))
}

#[cfg(all(test, feature = "memoria"))]
mod testes {
    use super::*;

    async fn texto(nome: &str, bytes: &[u8]) -> Result<String, String> {
        let m = modernizar(nome, bytes.to_vec(), &CancellationToken::new()).await?;
        zylos_rag::formatos::ler(&m.nome, &m.bytes)
    }

    #[tokio::test]
    async fn cada_formato_antigo_vira_texto() {
        for (nome, bytes) in [
            ("a.doc", &include_bytes!("../tests/dados/antigos/a.doc")[..]),
            ("a.odt", include_bytes!("../tests/dados/antigos/a.odt")),
            ("a.xls", include_bytes!("../tests/dados/antigos/a.xls")),
            ("a.ods", include_bytes!("../tests/dados/antigos/a.ods")),
            ("a.rtf", br"{\rtf1\ansi Peti\'e7\'e3o do quadrimestre}"),
        ] {
            let t = texto(nome, bytes).await.unwrap();
            assert!(t.contains("Petição do quadrimestre"), "{nome}: {t}");
            if nome.ends_with('s') {
                assert!(t.contains("1234.56"), "{nome}: {t}");
            }
        }
        let ppt = include_bytes!("../tests/dados/antigos/poi.ppt");
        let t = texto("a.PPT", ppt).await.unwrap();
        assert!(t.contains("This is the title on page 2"), "{t}");
        let psd = include_bytes!("../tests/dados/design/texto.psd");
        assert!(texto("a.psd", psd).await.unwrap().contains("Line 1"));
    }

    #[tokio::test]
    async fn pagina_com_nome_de_planilha_e_texto_comum_passam_direto() {
        let pagina = b"\n<html><table><tr><td>Custas</td></tr></table></html>";
        assert!(texto("a.xls", pagina).await.unwrap().contains("Custas"));
        assert_eq!(texto("a.md", b"oi").await.unwrap(), "oi");
    }

    #[tokio::test]
    async fn estragado_diz_o_motivo() {
        for nome in ["a.doc", "a.xls", "a.ppt"] {
            let e = texto(nome, b"nada disso").await.unwrap_err();
            assert!(e.starts_with("o arquivo está estragado"), "{nome}: {e}");
        }
        assert!(motivo("SlidesError: a.ppt is password-protected").contains("tem senha"));
    }
}
