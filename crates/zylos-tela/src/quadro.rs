use std::borrow::Cow;
use std::fmt;

pub const LADO: u32 = 64;
pub const LADO_MAXIMO: u32 = 1920;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedaco {
    pub x: u16,
    pub y: u16,
    pub largura: u16,
    pub altura: u16,
    pub jpeg: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quadro {
    pub largura: u16,
    pub altura: u16,
    pub pedacos: Vec<Pedaco>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroTela {
    TamanhoInvalido,
    Jpeg(String),
}

impl fmt::Display for ErroTela {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroTela::TamanhoInvalido => write!(f, "tamanho inválido"),
            ErroTela::Jpeg(m) => write!(f, "erro ao codificar JPEG: {m}"),
        }
    }
}

impl std::error::Error for ErroTela {}

#[derive(Default)]
pub struct Comparador {
    anterior: Option<image::RgbImage>,
}

impl Comparador {
    pub fn reiniciar(&mut self) {
        self.anterior = None;
    }

    pub fn comparar(
        &mut self,
        imagem: &image::RgbaImage,
        qualidade: u8,
    ) -> Result<Option<Quadro>, ErroTela> {
        if imagem.width() == 0 || imagem.height() == 0 {
            return Err(ErroTela::TamanhoInvalido);
        }
        // `Borrowed` quando já cabe: a foto inteira não é copiada à toa.
        let imagem = caber(imagem);
        let (alvo_w, alvo_h) = imagem.dimensions();
        let rgb = sem_alfa(&imagem);
        let areas = match &self.anterior {
            Some(anterior) if anterior.dimensions() == rgb.dimensions() => {
                areas_mudadas(anterior, &rgb)
            }
            _ => vec![(0, 0, alvo_w, alvo_h)],
        };
        if areas.is_empty() {
            return Ok(None);
        }
        let mut pedacos = Vec::with_capacity(areas.len());
        for (x, y, largura, altura) in areas {
            let jpeg = if (largura, altura) == rgb.dimensions() {
                codificar(&rgb, qualidade)?
            } else {
                let recorte = image::imageops::crop_imm(&rgb, x, y, largura, altura).to_image();
                codificar(&recorte, qualidade)?
            };
            // Os lados cabem em u16: `LADO_MAXIMO` limita a imagem.
            pedacos.push(Pedaco {
                x: x as u16,
                y: y as u16,
                largura: largura as u16,
                altura: altura as u16,
                jpeg,
            });
        }
        // Só troca a anterior se todos os JPEG deram certo.
        self.anterior = Some(rgb);
        Ok(Some(Quadro {
            largura: alvo_w as u16,
            altura: alvo_h as u16,
            pedacos,
        }))
    }
}

/// A imagem com o lado maior em até [`LADO_MAXIMO`]; nunca aumenta.
fn caber(imagem: &image::RgbaImage) -> Cow<'_, image::RgbaImage> {
    let (largura, altura) = imagem.dimensions();
    let maior = largura.max(altura);
    if maior <= LADO_MAXIMO {
        return Cow::Borrowed(imagem);
    }
    let escala = f64::from(LADO_MAXIMO) / f64::from(maior);
    let lado = |l: u32| ((f64::from(l) * escala).round() as u32).max(1);
    Cow::Owned(image::imageops::resize(
        imagem,
        lado(largura),
        lado(altura),
        image::imageops::FilterType::Triangle,
    ))
}

/// Como [`caber`], para quem fica com a imagem.
pub fn reduzir(imagem: image::RgbaImage) -> image::RgbaImage {
    match caber(&imagem) {
        Cow::Owned(menor) => menor,
        Cow::Borrowed(_) => imagem,
    }
}

fn sem_alfa(imagem: &image::RgbaImage) -> image::RgbImage {
    let mut rgb = image::RgbImage::new(imagem.width(), imagem.height());
    for (para, de) in rgb.pixels_mut().zip(imagem.pixels()) {
        para.0 = [de.0[0], de.0[1], de.0[2]];
    }
    rgb
}

/// Faixas `(x, y, largura, altura)` que mudaram, com os pedaços vizinhos da mesma linha
/// juntos. Se mais da metade mudou, uma faixa só com a imagem inteira.
fn areas_mudadas(antes: &image::RgbImage, agora: &image::RgbImage) -> Vec<(u32, u32, u32, u32)> {
    let (largura, altura) = agora.dimensions();
    let (a, b) = (antes.as_raw(), agora.as_raw());
    let mudou = |x: u32, y: u32| {
        let fim_x = (x + LADO).min(largura);
        (y..(y + LADO).min(altura)).any(|linha| {
            let inicio = (linha as usize * largura as usize + x as usize) * 3;
            let fim = inicio + (fim_x - x) as usize * 3;
            a[inicio..fim] != b[inicio..fim]
        })
    };
    let mut areas = Vec::new();
    let (mut total, mut mudados) = (0usize, 0usize);
    for y in (0..altura).step_by(LADO as usize) {
        let mut comeco: Option<u32> = None;
        for x in (0..largura).step_by(LADO as usize) {
            total += 1;
            if mudou(x, y) {
                mudados += 1;
                comeco.get_or_insert(x);
            } else if let Some(c) = comeco.take() {
                areas.push((c, y, x - c, LADO.min(altura - y)));
            }
        }
        if let Some(c) = comeco {
            areas.push((c, y, largura - c, LADO.min(altura - y)));
        }
    }
    if mudados * 2 > total {
        return vec![(0, 0, largura, altura)];
    }
    areas
}

fn codificar(imagem: &image::RgbImage, qualidade: u8) -> Result<Vec<u8>, ErroTela> {
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, qualidade)
        .encode_image(imagem)
        .map_err(|e| ErroTela::Jpeg(e.to_string()))?;
    Ok(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn imagem_lisa(largura: u32, altura: u32, cor: Rgb<u8>) -> image::RgbaImage {
        let mut img = ImageBuffer::new(largura, altura);
        for pixel in img.pixels_mut() {
            *pixel = image::Rgba([cor.0[0], cor.0[1], cor.0[2], 255]);
        }
        img
    }

    fn abrir(jpeg: &[u8]) -> image::DynamicImage {
        image::load_from_memory(jpeg).unwrap()
    }

    #[test]
    fn primeira_vem_inteira() {
        let mut c = Comparador::default();
        let img = imagem_lisa(128, 64, Rgb([10, 20, 30]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.largura, 128);
        assert_eq!(q.altura, 64);
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].x, 0);
        assert_eq!(q.pedacos[0].y, 0);
        assert_eq!(q.pedacos[0].largura, 128);
        assert_eq!(q.pedacos[0].altura, 64);
        let dec = abrir(&q.pedacos[0].jpeg);
        assert_eq!((dec.width(), dec.height()), (128, 64));
    }

    #[test]
    fn igual_devolve_none() {
        let mut c = Comparador::default();
        let img = imagem_lisa(64, 64, Rgb([1, 2, 3]));
        c.comparar(&img, 70).unwrap();
        assert!(c.comparar(&img, 70).unwrap().is_none());
    }

    #[test]
    fn um_pixel_mudado_um_pedaco_64() {
        let mut c = Comparador::default();
        let mut img = imagem_lisa(128, 128, Rgb([0, 0, 0]));
        c.comparar(&img, 70).unwrap();
        img.put_pixel(70, 10, image::Rgba([255, 255, 255, 255]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].x, 64);
        assert_eq!(q.pedacos[0].y, 0);
        assert_eq!(q.pedacos[0].largura, 64);
        assert_eq!(q.pedacos[0].altura, 64);
        let dec = abrir(&q.pedacos[0].jpeg);
        assert_eq!((dec.width(), dec.height()), (64, 64));
    }

    #[test]
    fn dois_vizinhos_viram_faixa_128() {
        let mut c = Comparador::default();
        let mut img = imagem_lisa(192, 128, Rgb([0, 0, 0]));
        c.comparar(&img, 70).unwrap();
        img.put_pixel(10, 10, image::Rgba([255, 255, 255, 255]));
        img.put_pixel(70, 10, image::Rgba([255, 255, 255, 255]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].x, 0);
        assert_eq!(q.pedacos[0].y, 0);
        assert_eq!(q.pedacos[0].largura, 128);
        assert_eq!(q.pedacos[0].altura, 64);
        let dec = abrir(&q.pedacos[0].jpeg);
        assert_eq!((dec.width(), dec.height()), (128, 64));
    }

    #[test]
    fn borda_com_sobra_100x70() {
        let mut c = Comparador::default();
        let mut img = imagem_lisa(100, 70, Rgb([0, 0, 0]));
        c.comparar(&img, 70).unwrap();
        img.put_pixel(99, 69, image::Rgba([255, 255, 255, 255]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].x, 64);
        assert_eq!(q.pedacos[0].y, 64);
        assert_eq!(q.pedacos[0].largura, 36);
        assert_eq!(q.pedacos[0].altura, 6);
        let dec = abrir(&q.pedacos[0].jpeg);
        assert_eq!((dec.width(), dec.height()), (36, 6));
    }

    #[test]
    fn mais_da_metade_vira_inteira() {
        let mut c = Comparador::default();
        let mut img = imagem_lisa(128, 64, Rgb([0, 0, 0]));
        c.comparar(&img, 70).unwrap();
        // Muda os dois blocos (2 de 2 > metade).
        img.put_pixel(10, 10, image::Rgba([255, 255, 255, 255]));
        img.put_pixel(70, 10, image::Rgba([255, 255, 255, 255]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].x, 0);
        assert_eq!(q.pedacos[0].y, 0);
        assert_eq!(q.pedacos[0].largura, 128);
        assert_eq!(q.pedacos[0].altura, 64);
    }

    #[test]
    fn mudanca_de_tamanho_vira_inteira() {
        let mut c = Comparador::default();
        let img1 = imagem_lisa(64, 64, Rgb([0, 0, 0]));
        c.comparar(&img1, 70).unwrap();
        let img2 = imagem_lisa(128, 64, Rgb([0, 0, 0]));
        let q = c.comparar(&img2, 70).unwrap().unwrap();
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].largura, 128);
        assert_eq!(q.pedacos[0].altura, 64);
    }

    #[test]
    fn reduz_3840x2160_para_1920x1080() {
        let mut c = Comparador::default();
        let img = imagem_lisa(3840, 2160, Rgb([5, 5, 5]));
        let q = c.comparar(&img, 70).unwrap().unwrap();
        assert_eq!(q.largura, 1920);
        assert_eq!(q.altura, 1080);
        assert_eq!(q.pedacos.len(), 1);
        assert_eq!(q.pedacos[0].largura, 1920);
        assert_eq!(q.pedacos[0].altura, 1080);
        let dec = abrir(&q.pedacos[0].jpeg);
        assert_eq!((dec.width(), dec.height()), (1920, 1080));
    }

    #[test]
    fn tamanho_zero_e_erro() {
        let mut c = Comparador::default();
        let img = ImageBuffer::new(0, 10);
        assert_eq!(c.comparar(&img, 70), Err(ErroTela::TamanhoInvalido));
    }
}
