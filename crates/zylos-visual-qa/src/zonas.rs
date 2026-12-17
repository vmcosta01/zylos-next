//! F65.21: compara foto e referência por zonas de uma grade (luz, cor e percentis).

use image::imageops::FilterType;
use image::ImageFormat;

/// Médias e percentis de luminância/cor de uma zona.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medida {
    pub luz_media: f64,
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub p10: f64,
    pub p50: f64,
    pub p90: f64,
}

/// Uma célula da grade com a medida da foto e da referência.
#[derive(Debug, Clone, PartialEq)]
pub struct Zona {
    pub linha: u32,
    pub coluna: u32,
    pub foto: Medida,
    pub referencia: Medida,
    pub diferenca: f64,
}

/// Resultado da comparação por zonas.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparacao {
    pub zonas: Vec<Zona>,
    pub reprovadas: Vec<(u32, u32)>,
    pub aprovado: bool,
}

// Mede média e percentis de uma região da imagem.
fn medir(img: &image::RgbaImage, x0: u32, y0: u32, w: u32, h: u32) -> Medida {
    if w == 0 || h == 0 {
        return Medida {
            luz_media: 0.0,
            r: 0.0,
            g: 0.0,
            b: 0.0,
            p10: 0.0,
            p50: 0.0,
            p90: 0.0,
        };
    }
    let mut soma_luz = 0.0;
    let mut soma_r = 0.0;
    let mut soma_g = 0.0;
    let mut soma_b = 0.0;
    let mut luzes = Vec::with_capacity((w as usize) * (h as usize));
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let px = img.get_pixel(x, y);
            let r = px[0] as f64;
            let g = px[1] as f64;
            let b = px[2] as f64;
            let luz = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            soma_luz += luz;
            soma_r += r;
            soma_g += g;
            soma_b += b;
            luzes.push(luz);
        }
    }
    let n = luzes.len() as f64;
    luzes.sort_by(f64::total_cmp);
    let percentil = |p: f64| -> f64 {
        let i = (p * (n - 1.0)).round() as usize;
        luzes[i.min(luzes.len() - 1)]
    };
    Medida {
        luz_media: soma_luz / n,
        r: soma_r / n,
        g: soma_g / n,
        b: soma_b / n,
        p10: percentil(0.10),
        p50: percentil(0.50),
        p90: percentil(0.90),
    }
}

// Maior delta absoluto entre as métricas relevantes.
fn diferenca(a: &Medida, b: &Medida) -> f64 {
    [
        (a.luz_media - b.luz_media).abs(),
        (a.r - b.r).abs(),
        (a.g - b.g).abs(),
        (a.b - b.b).abs(),
        (a.p10 - b.p10).abs(),
        (a.p50 - b.p50).abs(),
        (a.p90 - b.p90).abs(),
    ]
    .into_iter()
    .fold(0.0, f64::max)
}

/// Compara duas telas PNG zona a zona; a foto é redimensionada para o tamanho da referência.
pub fn comparar_png(
    foto_png: &[u8],
    referencia_png: &[u8],
    grade: (u32, u32),
    tolerancia: f64,
) -> Result<Comparacao, String> {
    let (linhas, colunas) = grade;
    if linhas == 0 || colunas == 0 {
        return Err("A grade deve ter linhas e colunas maiores que zero.".to_string());
    }
    if tolerancia < 0.0 || !tolerancia.is_finite() {
        return Err("A tolerância deve ser finita e não negativa.".to_string());
    }
    let foto = image::load_from_memory_with_format(foto_png, ImageFormat::Png)
        .map_err(|e| format!("Falha ao decodificar a foto: {e}"))?
        .to_rgba8();
    let referencia = image::load_from_memory_with_format(referencia_png, ImageFormat::Png)
        .map_err(|e| format!("Falha ao decodificar a referência: {e}"))?
        .to_rgba8();
    if referencia.width() < colunas || referencia.height() < linhas {
        return Err("A referência é menor que a grade.".to_string());
    }
    let foto = if foto.dimensions() != referencia.dimensions() {
        image::imageops::resize(
            &foto,
            referencia.width(),
            referencia.height(),
            FilterType::Triangle,
        )
    } else {
        foto
    };
    let largura_base = referencia.width() / colunas;
    let altura_base = referencia.height() / linhas;
    let resto_w = referencia.width() % colunas;
    let resto_h = referencia.height() % linhas;
    let mut zonas = Vec::with_capacity((linhas as usize) * (colunas as usize));
    let mut reprovadas = Vec::new();
    for linha in 0..linhas {
        for coluna in 0..colunas {
            let w = largura_base + u32::from(coluna < resto_w);
            let h = altura_base + u32::from(linha < resto_h);
            let x0 = coluna * largura_base + coluna.min(resto_w);
            let y0 = linha * altura_base + linha.min(resto_h);
            let m_foto = medir(&foto, x0, y0, w, h);
            let m_ref = medir(&referencia, x0, y0, w, h);
            let d = diferenca(&m_foto, &m_ref);
            if d > tolerancia {
                reprovadas.push((linha, coluna));
            }
            zonas.push(Zona {
                linha,
                coluna,
                foto: m_foto,
                referencia: m_ref,
                diferenca: d,
            });
        }
    }
    let aprovado = reprovadas.is_empty();
    Ok(Comparacao {
        zonas,
        reprovadas,
        aprovado,
    })
}

/// Texto curto para o relatório: só as zonas reprovadas.
pub fn relatorio(c: &Comparacao) -> String {
    if c.aprovado {
        return "Telas iguais por zona.".to_string();
    }
    c.zonas
        .iter()
        .filter(|z| c.reprovadas.contains(&(z.linha, z.coluna)))
        .map(|z| {
            format!(
                "- zona ({}, {}): diferença {:.1} (luz {:.1} → {:.1})",
                z.linha, z.coluna, z.diferenca, z.referencia.luz_media, z.foto.luz_media
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn png(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba(f(x, y)));
        let mut v = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png)
            .expect("falha ao codificar png");
        v
    }

    #[test]
    fn igual_passa() {
        let foto = png(90, 90, |_, _| [128u8, 128, 128, 255]);
        let referencia = png(90, 90, |_, _| [128, 128, 128, 255]);
        let c = comparar_png(&foto, &referencia, (3, 3), 10.0).expect("deve comparar");
        assert!(c.aprovado);
        assert_eq!(c.zonas.len(), 9);
        assert!(c.reprovadas.is_empty());
        assert_eq!(relatorio(&c), "Telas iguais por zona.");
    }

    #[test]
    fn zona_central_reprova() {
        let referencia = png(90, 90, |_, _| [0u8, 0, 0, 255]);
        let foto = png(90, 90, |x, y| {
            if (30..60).contains(&x) && (30..60).contains(&y) {
                [255, 255, 255, 255]
            } else {
                [0, 0, 0, 255]
            }
        });
        let c = comparar_png(&foto, &referencia, (3, 3), 10.0).expect("deve comparar");
        assert!(!c.aprovado);
        assert_eq!(c.reprovadas, vec![(1, 1)]);
        let rel = relatorio(&c);
        assert!(rel.contains("zona (1, 1)"));
        assert_eq!(rel.matches("- zona").count(), 1);
    }

    #[test]
    fn tamanhos_diferentes_passa() {
        let foto = png(180, 180, |_, _| [200u8, 10, 10, 255]);
        let referencia = png(90, 90, |_, _| [200, 10, 10, 255]);
        let c = comparar_png(&foto, &referencia, (3, 3), 10.0).expect("deve comparar");
        assert!(c.aprovado);
        assert_eq!(relatorio(&c), "Telas iguais por zona.");
    }

    #[test]
    fn entradas_invalidas_dao_erro() {
        let foto = png(90, 90, |_, _| [128u8, 128, 128, 255]);
        let referencia = png(90, 90, |_, _| [128, 128, 128, 255]);
        assert!(comparar_png(&foto, &referencia, (0, 3), 10.0).is_err());
        assert!(comparar_png(&foto, &referencia, (3, 3), f64::NAN).is_err());
        assert!(comparar_png(b"isto nao e um png", &referencia, (3, 3), 10.0).is_err());
    }
}
