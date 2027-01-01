//! `documentos.word_para_pdf` (F94.2): PDF de um documento de texto, sem o Word instalado.
//!
//! Quem pagina e escreve o PDF é uma peça do WordCraft (da storytold), dentro do sandbox. Ela
//! não vê as fontes do computador: diz quais o documento pede, e aqui elas são lidas do disco.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::plugins_wasm::{chamar_grande, Pacote};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub(crate) static PECA: Pacote = Pacote::grande(
    "word",
    include_bytes!("../../zylos-sandbox/tests/plugins/craft-word.wasm"),
);
const MAX_ARQUIVO: u64 = 100 * 1024 * 1024;
/// Mais que isto em fontes é um documento feito para gastar memória.
const MAX_FONTES: usize = 200 * 1024 * 1024;

/// Fontes livres com as mesmas medidas das do Word: as linhas quebram no mesmo lugar.
const IGUAIS: [(&str, &str); 7] = [
    ("Arial", "Liberation Sans"),
    ("Helvetica", "Liberation Sans"),
    ("Times New Roman", "Liberation Serif"),
    ("Times", "Liberation Serif"),
    ("Courier New", "Liberation Mono"),
    ("Calibri", "Carlito"),
    ("Cambria", "Caladea"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pedido {
    arquivo: String,
    destino: Option<String>,
    #[serde(default)]
    mostrar_alteracoes: bool,
}

#[derive(Deserialize)]
struct Resposta {
    paginas: usize,
    /// Fonte pedida e a que foi usada no lugar.
    trocadas: Vec<(String, String)>,
    /// Quantas alterações controladas e quantos comentários o documento tem.
    alteracoes: usize,
    comentarios: usize,
    #[serde(default)]
    pdf_b64: String,
}

pub struct WordParaPdf {
    perfil: Perfil,
}

impl WordParaPdf {
    pub fn nova() -> Self {
        let esquema = json!({
            "type": "object",
            "properties": {
                "arquivo": {"type": "string", "description": "Caminho relativo do .docx, .doc, .rtf ou .odt"},
                "destino": {
                    "type": "string",
                    "description": "Caminho relativo do PDF; sem ele, o mesmo nome com .pdf"
                },
                "mostrar_alteracoes": {
                    "type": "boolean",
                    "description": "Sai com as alterações controladas à vista (excluído riscado); sem isso, sai o texto final"
                }
            },
            "required": ["arquivo"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "documentos.word_para_pdf",
            "Faz o PDF de um documento de texto (.docx, .doc, .rtf ou .odt), sem precisar do Word. Diz \
             quantas páginas saíram e que fontes faltavam no computador: com fonte trocada, as linhas e as \
             páginas podem mudar de lugar.",
            esquema,
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(600);
        WordParaPdf { perfil }
    }
}

impl Default for WordParaPdf {
    fn default() -> Self {
        Self::nova()
    }
}

#[async_trait]
impl Ferramenta for WordParaPdf {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pedido: Pedido = serde_json::from_value(a)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        converter(&pedido, &arquivos::raiz(ctx)?, &ctx.cancelar).await
    }
}

async fn converter(
    pedido: &Pedido,
    raiz: &Path,
    cancelar: &CancellationToken,
) -> Result<Saida, ErroFerramenta> {
    let origem = arquivos::resolver(raiz, &pedido.arquivo)?;
    let nome_destino = pedido.destino.clone().unwrap_or_else(|| {
        let mut p = std::path::PathBuf::from(&pedido.arquivo);
        p.set_extension("pdf");
        p.display().to_string()
    });
    let destino = arquivos::resolver(raiz, &nome_destino)?;
    // No Windows, `A.pdf` e `a.pdf` são o mesmo arquivo.
    if destino.as_os_str().eq_ignore_ascii_case(&origem) {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "o destino não pode ser o próprio original".into(),
        ));
    }
    let falhou = |e: std::io::Error| ErroFerramenta::falhou(format!("{}: {e}", pedido.arquivo));
    if std::fs::metadata(&origem).map_err(falhou)?.len() > MAX_ARQUIVO {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "{} passa de 100 MB",
            pedido.arquivo
        )));
    }
    let arquivo = STANDARD.encode(std::fs::read(&origem).map_err(falhou)?);

    let marcas = pedido.mostrar_alteracoes;
    let entrada = json!({"fazer": "fontes", "arquivo_b64": arquivo, "marcas": marcas});
    let pedidas = chamar(&entrada, cancelar).await?.trocadas;
    let fontes = tokio::task::spawn_blocking(move || {
        let nomes: Vec<&str> = pedidas.iter().map(|(p, _)| p.as_str()).collect();
        fontes_do_computador(&nomes)
    })
    .await
    .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
    let entrada = json!({
        "fazer": "pdf",
        "arquivo_b64": arquivo,
        "fontes_b64": fontes,
        "marcas": marcas,
        "agora": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    });
    let r = chamar(&entrada, cancelar).await?;
    let pdf = STANDARD
        .decode(&r.pdf_b64)
        .map_err(|e| ErroFerramenta::falhou(format!("a peça do Word: {e}")))?;
    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai).map_err(falhou)?;
    }
    arquivos::gravar(&destino, &pdf)
        .map_err(|e| ErroFerramenta::falhou(format!("{nome_destino}: {e}")))?;
    Ok(relato(&r, &nome_destino, marcas))
}

async fn chamar(entrada: &Value, cancelar: &CancellationToken) -> Result<Resposta, ErroFerramenta> {
    let r = chamar_grande(&PECA, entrada, cancelar).await?;
    serde_json::from_value(r).map_err(|e| ErroFerramenta::falhou(format!("a peça do Word: {e}")))
}

/// Os arquivos, em base64, das fontes pedidas que há no computador (ou da livre de mesma medida).
pub(crate) fn fontes_do_computador(pedidas: &[&str]) -> Vec<String> {
    static BANCO: OnceLock<fontdb::Database> = OnceLock::new();
    let banco = BANCO.get_or_init(|| {
        let mut b = fontdb::Database::new();
        b.load_system_fonts();
        b
    });
    let da_familia = |nome: &str| -> Vec<&Path> {
        banco
            .faces()
            .filter(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(nome)))
            .filter_map(|f| match &f.source {
                fontdb::Source::File(p) | fontdb::Source::SharedFile(p, _) => Some(p.as_path()),
                fontdb::Source::Binary(_) => None,
            })
            .collect()
    };
    let mut caminhos: Vec<&Path> = Vec::new();
    for pedida in pedidas {
        let mut desta = da_familia(pedida);
        if desta.is_empty() {
            let igual = IGUAIS.iter().find(|(n, _)| n.eq_ignore_ascii_case(pedida));
            desta = igual.map_or(vec![], |(_, livre)| da_familia(livre));
        }
        caminhos.extend(desta);
    }
    caminhos.sort_unstable();
    caminhos.dedup();
    let mut total = 0;
    let mut prontas = Vec::new();
    for c in caminhos {
        let Ok(bytes) = std::fs::read(c) else {
            continue;
        };
        total += bytes.len();
        if total > MAX_FONTES {
            break;
        }
        prontas.push(STANDARD.encode(bytes));
    }
    prontas
}

fn relato(r: &Resposta, destino: &str, marcas: bool) -> Saida {
    let mut texto = format!("Gravei {destino}, com {} página(s).", r.paginas);
    if r.alteracoes > 0 {
        texto.push_str(&format!(
            " AVISE A PESSOA na resposta: o documento tem {} alteração(ões) controlada(s) sem \
             aceitar nem recusar; no PDF, ",
            r.alteracoes
        ));
        texto.push_str(if marcas {
            "elas aparecem marcadas."
        } else {
            "saiu o texto final, com o excluído de fora e sem marcas. Para vê-las, use \
             mostrar_alteracoes."
        });
    }
    if r.comentarios > 0 {
        texto.push_str(&format!(
            " Os {} comentário(s) da margem ficaram de fora.",
            r.comentarios
        ));
    }
    let mudou: Vec<String> = r
        .trocadas
        .iter()
        .filter(|(pedida, usada)| {
            !IGUAIS
                .iter()
                .any(|(n, livre)| n.eq_ignore_ascii_case(pedida) && livre == usada)
        })
        .map(|(pedida, usada)| format!("{pedida} (usei {usada})"))
        .collect();
    if !mudou.is_empty() {
        texto.push_str(&format!(
            " Faltam fontes neste computador: {}. As linhas e as páginas podem ter mudado de \
             lugar; confira antes de enviar.",
            mudou.join(", ")
        ));
    }
    Saida::texto(texto)
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_pdf::Pdf;

    async fn pdf_de(nome: &str, conteudo: &[u8]) -> Result<(String, Pdf), String> {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(nome), conteudo).unwrap();
        let pedido = serde_json::from_value(json!({"arquivo": nome})).unwrap();
        let saida = converter(
            &pedido,
            &d.path().canonicalize().unwrap(),
            &CancellationToken::new(),
        )
        .await
        .map_err(|e| e.to_string())?;
        let base = nome.rsplit_once('.').unwrap().0;
        let pdf = std::fs::read(d.path().join(format!("{base}.pdf"))).unwrap();
        Ok((format!("{:?}", saida.partes), Pdf::abrir(pdf).unwrap()))
    }

    #[tokio::test]
    async fn alteracao_controlada_e_avisada_e_so_aparece_riscada_a_pedido() {
        let rtf = br"{\rtf1\ansi{\fonttbl{\f0 Arial;}}{\*\revtbl{Unknown;}{Ana;}}
            Multa de {\deleted\revauthdel1 cinco}{\revised\revauth1 dez} por cento.\par}";
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.rtf"), rtf).unwrap();
        for marcas in [false, true] {
            let pedido = json!({"arquivo": "a.rtf", "mostrar_alteracoes": marcas});
            let pedido = serde_json::from_value(pedido).unwrap();
            let saida = converter(
                &pedido,
                &d.path().canonicalize().unwrap(),
                &CancellationToken::new(),
            )
            .await
            .unwrap();
            let aviso = format!("{:?}", saida.partes);
            assert!(aviso.contains("controlada"), "{aviso}");
            assert!(aviso.contains("AVISE A PESSOA"), "{aviso}");
            assert_eq!(aviso.contains("texto final"), !marcas, "{aviso}");
            let pdf = Pdf::abrir(std::fs::read(d.path().join("a.pdf")).unwrap()).unwrap();
            let texto = pdf.pagina(0).unwrap().corrido();
            assert!(texto.contains("dez"), "{texto}");
            assert_eq!(texto.contains("cinco"), marcas, "{texto}");
        }
    }

    #[tokio::test]
    async fn rtf_vira_pdf_com_paginas_acento_e_aviso_da_fonte() {
        let rtf = br"{\rtf1\ansi\ansicpg1252{\fonttbl{\f0 Fonte Que Falta;}}\f0\fs24 \
Peti\'e7\'e3o inicial\par\page Pedidos\par}";
        let (relato, pdf) = pdf_de("a.rtf", rtf).await.unwrap();
        assert!(relato.contains("com 2 página(s)"), "{relato}");
        assert!(relato.contains("Fonte Que Falta"), "{relato}");
        assert_eq!(pdf.pagina(0).unwrap().corrido().trim(), "Petição inicial");
        assert_eq!(pdf.pagina(1).unwrap().corrido().trim(), "Pedidos");
    }

    /// F99.7: arquivos do editor do Everything (MIT), que têm texto em lugar pouco comum.
    #[tokio::test]
    async fn texto_de_campo_de_caixa_e_de_tabela_chega_ao_pdf() {
        let dados = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../zylos-word/tests/dados/everything"
        );
        for (nome, trechos) in [
            ("cell-controls", &["Cell alpha", "Cell eta"][..]),
            (
                "drawing-text-structures-control",
                &["Nested two", "Group neighbor"],
            ),
            ("insert-features-insert-features", &["Plan", "Make", "Ship"]),
            ("unknown-run-child-recovery-both-unsupported", &["BASE"]),
        ] {
            let nome = format!("{nome}.docx");
            let docx = std::fs::read(format!("{dados}/{nome}")).unwrap();
            let (_, pdf) = pdf_de(&nome, &docx).await.unwrap();
            // A célula estreita quebra a linha no meio do trecho.
            let texto = pdf.pagina(0).unwrap().corrido().replace('\n', " ");
            for t in trechos {
                assert!(texto.contains(t), "{nome} perdeu {t:?}: {texto}");
            }
        }
    }

    #[tokio::test]
    async fn arquivo_estragado_diz_o_motivo() {
        let e = pdf_de("a.docx", b"PK\x03\x04 nada").await.err().unwrap();
        assert!(e.contains("DocInvalidoError"), "{e}");
    }

    #[test]
    fn fonte_livre_de_mesma_medida_nao_vira_aviso() {
        let r = |pedida: &str, usada: &str| {
            let trocadas = vec![(pedida.to_string(), usada.to_string())];
            let r = Resposta {
                paginas: 1,
                trocadas,
                pdf_b64: String::new(),
                alteracoes: 0,
                comentarios: 0,
            };
            format!("{:?}", relato(&r, "a.pdf", false).partes)
        };
        assert!(!r("Arial", "Liberation Sans").contains("Faltam"));
        assert!(r("Garamond", "Liberation Serif").contains("Garamond (usei Liberation Serif)"));
    }
}
