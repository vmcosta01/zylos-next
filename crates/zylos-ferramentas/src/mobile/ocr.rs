//! F29 29.D2: OCR local e determinístico (crate `ocrs`, Rust puro) para o [`super::localizar`].
//! Só com a feature `ocr`. Os modelos ficam fora do repositório, na pasta de `ZYLOS_OCR_MODELOS`.
//! Rascunho: claude-sonnet-5-5 via GhostCLI; ajustado pelo coordenador.

use std::path::Path;

use ocrs::TextItem;

use super::localizar::{LeitorTexto, LinhaLida, PalavraLida};

/// Modelo de detecção dentro da pasta.
pub const MODELO_DETECCAO: &str = "text-detection.rten";
/// Modelo de reconhecimento dentro da pasta.
pub const MODELO_RECONHECIMENTO: &str = "text-recognition.rten";
/// Variável de ambiente com a pasta dos modelos.
pub const VAR_MODELOS: &str = "ZYLOS_OCR_MODELOS";
const URL_MODELOS: &str = "https://ocrs-models.s3-accelerate.amazonaws.com";

/// Leitor de texto com o `ocrs` e os modelos locais.
pub struct LeitorOcrs {
    motor: ocrs::OcrEngine,
}

impl LeitorOcrs {
    /// Carrega os dois modelos da pasta.
    pub fn da_pasta(pasta: &Path) -> Result<Self, String> {
        let carregar = |nome: &str| {
            let c = pasta.join(nome);
            if !c.is_file() {
                return Err(format!(
                    "modelo do OCR ausente: falta {nome} em {}; baixe de {URL_MODELOS}/{nome}",
                    pasta.display()
                ));
            }
            rten::Model::load_file(&c).map_err(|e| format!("ocr: não carreguei {nome}: {e}"))
        };
        let det = carregar(MODELO_DETECCAO)?;
        let rec = carregar(MODELO_RECONHECIMENTO)?;
        let motor = ocrs::OcrEngine::new(ocrs::OcrEngineParams {
            detection_model: Some(det),
            recognition_model: Some(rec),
            ..Default::default()
        })
        .map_err(|e| format!("ocr: {e}"))?;
        Ok(LeitorOcrs { motor })
    }

    /// Pasta de `ZYLOS_OCR_MODELOS`; `Ok(None)` se a variável não existe ou está vazia.
    pub fn do_ambiente() -> Result<Option<Self>, String> {
        Self::de_valor(std::env::var(VAR_MODELOS).ok())
    }

    fn de_valor(valor: Option<String>) -> Result<Option<Self>, String> {
        match valor.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(p) => Self::da_pasta(Path::new(p)).map(Some),
        }
    }
}

/// Caixa x1,y1,x2,y2 de uma palavra ou linha lida.
fn caixa_de(item: &impl TextItem) -> [i32; 4] {
    let r = item.bounding_rect();
    [r.left(), r.top(), r.right(), r.bottom()]
}

impl LeitorTexto for LeitorOcrs {
    fn nome(&self) -> String {
        "ocrs-0.14".into()
    }

    fn ler(&self, png: &[u8]) -> Result<Vec<LinhaLida>, String> {
        let img = image::load_from_memory_with_format(png, image::ImageFormat::Png)
            .map_err(|e| format!("captura inválida: {e}"))?
            .into_rgb8();
        let src = ocrs::ImageSource::from_bytes(img.as_raw(), img.dimensions())
            .map_err(|e| format!("captura inválida: {e}"))?;
        let m = &self.motor;
        let entrada = m.prepare_input(src).map_err(|e| format!("ocr: {e}"))?;
        let palavras = m.detect_words(&entrada).map_err(|e| format!("ocr: {e}"))?;
        let linhas = m.find_text_lines(&entrada, &palavras);
        let textos = m
            .recognize_text(&entrada, &linhas)
            .map_err(|e| format!("ocr: {e}"))?;
        Ok(textos
            .into_iter()
            .flatten()
            .filter_map(|l| {
                let texto = l.to_string().trim().to_string();
                let palavras: Vec<PalavraLida> = l
                    .words()
                    .map(|w| PalavraLida {
                        texto: w.to_string().trim().to_string(),
                        caixa: caixa_de(&w),
                    })
                    .filter(|p| !p.texto.is_empty())
                    .collect();
                (!texto.is_empty()).then(|| LinhaLida {
                    texto,
                    caixa: caixa_de(&l),
                    palavras,
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pasta_vazia_diz_o_que_falta_e_de_onde_baixar() {
        let pasta = tempfile::tempdir().unwrap();
        let erro = LeitorOcrs::da_pasta(pasta.path()).err().unwrap();
        assert!(erro.contains(MODELO_DETECCAO), "{erro}");
        assert!(erro.contains(URL_MODELOS), "{erro}");
    }

    #[test]
    fn sem_variavel_nao_tem_leitor() {
        assert!(LeitorOcrs::de_valor(None).unwrap().is_none());
        assert!(LeitorOcrs::de_valor(Some("  ".into())).unwrap().is_none());
        assert!(LeitorOcrs::de_valor(Some("/nao/existe".into())).is_err());
    }

    #[test]
    fn captura_em_branco_nao_tem_texto() {
        let Some(l) = LeitorOcrs::do_ambiente().unwrap() else {
            eprintln!("sem {VAR_MODELOS}; teste do OCR pulado");
            return;
        };
        let img = image::RgbImage::from_pixel(300, 80, image::Rgb([255, 255, 255]));
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert!(l.ler(&png).unwrap().is_empty());
        assert!(l
            .ler(b"nao e png")
            .unwrap_err()
            .contains("captura inválida"));
    }
}
