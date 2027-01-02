//! Ler o texto de uma imagem com o leitor do próprio Windows (105.1): de graça, sem internet e
//! com o lugar de cada linha, para o agente clicar num texto que a acessibilidade não mostra.

/// Uma linha de texto e o retângulo dela, em pixels da imagem recebida.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub texto: String,
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Leitura {
    /// Idioma do leitor usado (`pt-BR`).
    pub idioma: String,
    pub linhas: Vec<Linha>,
}

impl Leitura {
    pub fn portugues(&self) -> bool {
        self.idioma.to_lowercase().starts_with("pt")
    }
}

/// Quanto ampliar antes de ler: letra pequena de tela sai melhor em 1,5x. O leitor tem um lado
/// máximo, e o que passa dele é encolhido.
#[cfg(any(windows, test))]
fn escala(largura: u32, altura: u32, maximo: u32) -> f32 {
    let (maior, maximo) = (largura.max(altura) as f32, maximo as f32);
    if maior * 1.5 <= maximo {
        1.5
    } else {
        (maximo / maior).min(1.0)
    }
}

#[cfg(not(windows))]
pub fn ler(_img: &image::RgbaImage) -> Result<Leitura, String> {
    Err("a leitura de texto da tela só existe no Windows".into())
}

/// Roda numa thread própria: o leitor é assíncrono e não pode prender quem chama.
#[cfg(windows)]
pub fn ler(img: &image::RgbaImage) -> Result<Leitura, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let copia = img.clone();
    std::thread::spawn(move || {
        let _ = tx.send(sistema::ler(&copia));
    });
    rx.recv_timeout(std::time::Duration::from_secs(15))
        .map_err(|_| "o leitor de texto do Windows demorou demais".to_string())?
}

#[cfg(windows)]
mod sistema {
    use image::imageops::{resize, FilterType};
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Security::Cryptography::CryptographicBuffer;

    use super::{Leitura, Linha};

    fn motor() -> windows::core::Result<Option<OcrEngine>> {
        let mut idiomas: Vec<(String, Language)> = OcrEngine::AvailableRecognizerLanguages()?
            .into_iter()
            .filter_map(|l| Some((l.LanguageTag().ok()?.to_string().to_lowercase(), l)))
            .filter(|(tag, _)| tag.starts_with("pt"))
            .collect();
        // O português do Brasil primeiro.
        idiomas.sort_by_key(|(tag, _)| tag != "pt-br");
        if let Some((_, l)) = idiomas.first() {
            if let Ok(m) = OcrEngine::TryCreateFromLanguage(l) {
                return Ok(Some(m));
            }
        }
        // Sem motor, o Windows devolve vazio, que aqui chega como erro.
        Ok(OcrEngine::TryCreateFromUserProfileLanguages().ok())
    }

    pub fn ler(img: &image::RgbaImage) -> Result<Leitura, String> {
        reconhecer(img)
            .map_err(|e| format!("o leitor de texto do Windows falhou: {}", e.message()))?
    }

    fn reconhecer(img: &image::RgbaImage) -> windows::core::Result<Result<Leitura, String>> {
        let (largura, altura) = img.dimensions();
        if largura == 0 || altura == 0 {
            return Ok(Err("a imagem está vazia".into()));
        }
        let Some(motor) = motor()? else {
            return Ok(Err("o Windows não tem leitor de texto instalado".into()));
        };
        let escala = super::escala(largura, altura, OcrEngine::MaxImageDimension()?);
        let novo = |lado: u32| ((lado as f32 * escala) as u32).max(1);
        let (l, a) = (novo(largura), novo(altura));
        let mut pontos = resize(img, l, a, FilterType::CatmullRom).into_raw();
        for p in pontos.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            p[3] = 255;
        }
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &CryptographicBuffer::CreateFromByteArray(&pontos)?,
            BitmapPixelFormat::Bgra8,
            l as i32,
            a as i32,
        )?;
        let lido = motor.RecognizeAsync(&bitmap)?.get()?;
        let mut linhas = Vec::new();
        for linha in lido.Lines()? {
            let texto = linha.Text()?.to_string().trim().to_string();
            // (esquerda, topo, direita, base) de todas as palavras da linha.
            let mut area: Option<(f32, f32, f32, f32)> = None;
            for palavra in linha.Words()? {
                let r = palavra.BoundingRect()?;
                let (d, b) = (r.X + r.Width, r.Y + r.Height);
                area = Some(area.map_or((r.X, r.Y, d, b), |(x0, y0, x1, y1)| {
                    (x0.min(r.X), y0.min(r.Y), x1.max(d), y1.max(b))
                }));
            }
            let Some((x0, y0, x1, y1)) = area.filter(|_| !texto.is_empty()) else {
                continue;
            };
            linhas.push(Linha {
                texto,
                x: x0 / escala,
                y: y0 / escala,
                largura: (x1 - x0) / escala,
                altura: (y1 - y0) / escala,
            });
        }
        let idioma = motor.RecognizerLanguage()?.LanguageTag()?.to_string();
        Ok(Ok(Leitura { idioma, linhas }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amplia_o_que_cabe_e_encolhe_o_que_passa() {
        assert_eq!(escala(1000, 500, 10_000), 1.5);
        assert_eq!(escala(8000, 500, 10_000), 1.0);
        assert_eq!(escala(500, 20_000, 10_000), 0.5);
    }

    #[test]
    fn portugues_pelo_idioma_do_leitor() {
        let l = |idioma: &str| Leitura {
            idioma: idioma.into(),
            linhas: vec![],
        };
        assert!(l("pt-BR").portugues());
        assert!(!l("en-US").portugues());
    }

    /// Sem leitor instalado o Windows diz; com leitor, uma imagem lisa não tem texto.
    #[cfg(windows)]
    #[test]
    fn imagem_lisa_nao_tem_texto() {
        let img = image::RgbaImage::from_pixel(200, 80, image::Rgba([255, 255, 255, 255]));
        match ler(&img) {
            Ok(l) => assert!(l.linhas.is_empty(), "{l:?}"),
            Err(e) => assert!(e.contains("não tem leitor"), "{e}"),
        }
    }
}
