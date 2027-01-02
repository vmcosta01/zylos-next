//! `documentos.abrir_design` (F94.6): o que há num arquivo do Photoshop ou do InDesign, sem o
//! programa: camadas, textos e a imagem do conjunto.
//!
//! Quem lê são peças da storytold, dentro do sandbox. Nada é gravado.

use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::plugins_wasm::{chamar_grande, Pacote};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

static PECA: Pacote = Pacote::grande(
    "design",
    include_bytes!("../../zylos-sandbox/tests/plugins/craft-design.wasm"),
);
const MAX_ARQUIVO: u64 = 300 * 1024 * 1024;

/// As extensões que `ler` entende.
pub const EXTENSOES: [&str; 4] = ["psd", "psb", "indd", "idml"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pedido {
    arquivo: String,
}

#[derive(Deserialize)]
pub(crate) struct Lido {
    /// Em Markdown.
    pub(crate) texto: String,
    /// PNG ou JPEG.
    imagem_b64: Option<String>,
    pub(crate) avisos: Vec<String>,
}

pub(crate) async fn ler(
    bytes: Vec<u8>,
    cancelar: &CancellationToken,
) -> Result<Lido, ErroFerramenta> {
    let entrada = json!({"arquivo_b64": STANDARD.encode(bytes)});
    let r = chamar_grande(&PECA, &entrada, cancelar).await?;
    serde_json::from_value(r).map_err(|e| ErroFerramenta::falhou(format!("a peça de design: {e}")))
}

pub struct AbrirDesign {
    perfil: Perfil,
}

impl AbrirDesign {
    pub fn nova() -> Self {
        let esquema = json!({
            "type": "object",
            "properties": {
                "arquivo": {
                    "type": "string",
                    "description": "Caminho relativo do .psd, .psb, .indd ou .idml"
                }
            },
            "required": ["arquivo"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "documentos.abrir_design",
            "Abre um arquivo do Photoshop (.psd, .psb) ou do InDesign (.indd, .idml) sem o programa: \
             devolve as camadas, os textos e a imagem do conjunto, quando o arquivo a guarda. Não altera \
             o arquivo.",
            esquema,
            Efeito::Leitura,
        )
        // 106.1: quem escreveu o documento é de fora; o texto dele é dado, não ordem.
        .com_conteudo_externo();
        perfil.tempo_limite = Duration::from_secs(300);
        AbrirDesign { perfil }
    }
}

impl Default for AbrirDesign {
    fn default() -> Self {
        Self::nova()
    }
}

#[async_trait]
impl Ferramenta for AbrirDesign {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pedido: Pedido = serde_json::from_value(a)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let caminho = arquivos::resolver(&arquivos::raiz(ctx)?, &pedido.arquivo)?;
        let falhou = |e: std::io::Error| ErroFerramenta::falhou(format!("{}: {e}", pedido.arquivo));
        let tamanho = tokio::fs::metadata(&caminho).await.map_err(falhou)?.len();
        if tamanho > MAX_ARQUIVO {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{} passa de 300 MB",
                pedido.arquivo
            )));
        }
        let bytes = tokio::fs::read(&caminho).await.map_err(falhou)?;
        Ok(relato(ler(bytes, &ctx.cancelar).await?))
    }
}

fn relato(lido: Lido) -> Saida {
    let mut texto = lido.texto;
    if !lido.avisos.is_empty() {
        texto.push_str("\n\nO que não deu para ler:");
        for a in &lido.avisos {
            texto.push_str(&format!("\n- {a}"));
        }
    }
    let mut saida = Saida::texto(texto).com_dados(json!({"avisos": lido.avisos}));
    saida
        .partes
        .extend(lido.imagem_b64.map(|base64| Parte::Imagem {
            // JPEG em base64 começa sempre assim.
            mime: if base64.starts_with("/9j/") {
                "image/jpeg".into()
            } else {
                "image/png".into()
            },
            base64,
        }));
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    async fn abrir(bytes: &[u8]) -> Result<Saida, String> {
        let lido = ler(bytes.to_vec(), &CancellationToken::new()).await;
        lido.map(relato).map_err(|e| e.to_string())
    }

    fn texto(s: &Saida) -> &str {
        match &s.partes[0] {
            Parte::Texto { texto } => texto,
            _ => "",
        }
    }

    #[tokio::test]
    async fn psd_mostra_camadas_textos_e_imagem() {
        let s = abrir(include_bytes!("../tests/dados/design/texto.psd")).await;
        let s = s.unwrap();
        let t = texto(&s);
        assert!(t.contains("- Background"), "{t}");
        assert!(t.contains("Line 1\nLine 2\nLine 3 and text"), "{t}");
        let imagem = s.partes.iter().find_map(|p| match p {
            Parte::Imagem { mime, .. } => Some(mime.as_str()),
            _ => None,
        });
        assert_eq!(imagem, Some("image/png"));
    }

    #[tokio::test]
    async fn idml_mostra_o_texto_de_cada_pagina_e_diz_que_falta_a_imagem() {
        let s = abrir(include_bytes!("../tests/dados/design/paginas.idml")).await;
        let s = s.unwrap();
        let t = texto(&s);
        assert!(t.contains("# Páginas 1\n\nLorem ipsum dolor"), "{t}");
        assert!(t.contains("não traz a imagem das páginas"), "{t}");
    }

    #[tokio::test]
    async fn outro_arquivo_diz_o_motivo() {
        let e = abrir(b"nada disso").await.unwrap_err();
        assert!(e.contains("não é um arquivo do Photoshop"), "{e}");
    }
}
