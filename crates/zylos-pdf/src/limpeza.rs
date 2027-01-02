//! Limpa a foto de uma página antes do OCR (F114.2): clareia a sombra, tira o chiado e endireita.

use std::io::Cursor;

use image::imageops::{blur, resize, FilterType};
use image::{GrayImage, ImageReader, Limits, Luma};

/// Uma folha A4 a 300 pontos por polegada, a medida em que o tesseract lê melhor.
const LARGURA: u32 = 2480;
/// O branco do papel depois de limpo.
const PAPEL: u8 = 235;
/// Lado do quadrado em que o fundo é medido: maior que uma letra, menor que uma sombra.
const BLOCO: u32 = 16;
const MAIOR_LADO: u32 = 12_000;
const MAIOR_MEMORIA: u64 = 512 * 1024 * 1024;

/// Abre um PNG ou JPEG em tons de cinza.
pub(crate) fn abrir(bytes: &[u8]) -> Result<GrayImage, String> {
    let mut leitor = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limites = Limits::default();
    limites.max_image_width = Some(MAIOR_LADO);
    limites.max_image_height = Some(MAIOR_LADO);
    limites.max_alloc = Some(MAIOR_MEMORIA);
    leitor.limits(limites);
    Ok(leitor.decode().map_err(|e| e.to_string())?.into_luma8())
}

/// Em PGM, que o tesseract abre sem precisar de compressão.
pub(crate) fn pgm(pagina: &GrayImage) -> Vec<u8> {
    let mut saida = format!("P5\n{} {}\n255\n", pagina.width(), pagina.height()).into_bytes();
    saida.extend_from_slice(pagina.as_raw());
    saida
}

/// A página pequena aumentada até a medida em que o tesseract lê melhor.
pub(crate) fn aumentar(pagina: GrayImage) -> GrayImage {
    let (largura, altura) = pagina.dimensions();
    let nova = u64::from(altura) * u64::from(LARGURA) / u64::from(largura.max(1));
    // Tira comprida não é página: aumentada, encheria a memória.
    if pagina.is_empty() || largura >= LARGURA || nova > u64::from(2 * LARGURA) {
        return pagina;
    }
    resize(&pagina, LARGURA, nova.max(1) as u32, FilterType::CatmullRom)
}

/// A página com o fundo claro por igual, sem chiado e com as linhas deitadas.
pub(crate) fn limpar(pagina: &GrayImage) -> GrayImage {
    if pagina.is_empty() {
        return pagina.clone();
    }
    let mut limpa = blur(pagina, 2.0);
    let fundo = fundo(&limpa);
    for (p, f) in limpa.pixels_mut().zip(fundo.pixels()) {
        let claro = f32::from(p.0[0]) / f32::from(f.0[0].max(1)) * f32::from(PAPEL);
        p.0[0] = claro.min(255.0) as u8;
    }
    match inclinacao(&limpa) {
        0.0 => limpa,
        graus => girar(&limpa, graus),
    }
}

/// O papel sem a tinta: o ponto mais claro em volta de cada bloco, espalhado para a folha toda.
fn fundo(pagina: &GrayImage) -> GrayImage {
    let (largura, altura) = pagina.dimensions();
    let (l, a) = (largura.div_ceil(BLOCO), altura.div_ceil(BLOCO));
    let blocos = resize(pagina, l, a, FilterType::Triangle);
    let claros = GrayImage::from_fn(l, a, |x, y| {
        let vizinhos = (y.saturating_sub(1)..=(y + 1).min(a - 1)).flat_map(|vy| {
            let blocos = &blocos;
            (x.saturating_sub(1)..=(x + 1).min(l - 1)).map(move |vx| blocos.get_pixel(vx, vy).0[0])
        });
        Luma([vizinhos.max().unwrap_or(PAPEL)])
    });
    resize(&blur(&claros, 4.0), largura, altura, FilterType::Triangle)
}

/// Quantos graus girar para deitar as linhas, de -3 a 3; 0 quando já estão deitadas.
fn inclinacao(pagina: &GrayImage) -> f32 {
    let (largura, altura) = pagina.dimensions();
    let pequena = resize(
        pagina,
        (largura / 3).max(1),
        (altura / 3).max(1),
        FilterType::Triangle,
    );
    let mut melhor = (0.0, alinhamento(&pequena, 0.0));
    for passo in (-15..=15).filter(|p| *p != 0) {
        let graus = passo as f32 * 0.2;
        let nota = alinhamento(&pequena, graus);
        if nota > melhor.1 {
            melhor = (graus, nota);
        }
    }
    melhor.0
}

/// O quanto as linhas ficam separadas depois do giro: com o texto deitado, a soma de cada linha
/// de pontos pula entre tinta e papel.
fn alinhamento(pagina: &GrayImage, graus: f32) -> f64 {
    let (seno, cosseno) = graus.to_radians().sin_cos();
    let (cx, cy) = centro(pagina);
    let mut somas = vec![0.0f64; pagina.height() as usize];
    for (x, y, p) in pagina.enumerate_pixels() {
        let destino = (x as f32 - cx) * seno + (y as f32 - cy) * cosseno + cy;
        if destino >= 0.0 {
            if let Some(s) = somas.get_mut(destino.round() as usize) {
                *s += f64::from(PAPEL) - f64::from(p.0[0]);
            }
        }
    }
    somas.windows(2).map(|s| (s[1] - s[0]).powi(2)).sum()
}

/// Gira em torno do centro, sem mudar o tamanho da folha.
fn girar(pagina: &GrayImage, graus: f32) -> GrayImage {
    let (seno, cosseno) = graus.to_radians().sin_cos();
    let (cx, cy) = centro(pagina);
    let (maior_x, maior_y) = (pagina.width() - 1, pagina.height() - 1);
    GrayImage::from_fn(pagina.width(), pagina.height(), |x, y| {
        let (dx, dy) = (x as f32 - cx, y as f32 - cy);
        let (ox, oy) = (dx * cosseno + dy * seno + cx, dy * cosseno - dx * seno + cy);
        if ox < 0.0 || oy < 0.0 || ox > maior_x as f32 || oy > maior_y as f32 {
            return Luma([PAPEL]);
        }
        let (x0, y0) = (ox as u32, oy as u32);
        let (x1, y1) = ((x0 + 1).min(maior_x), (y0 + 1).min(maior_y));
        let (fx, fy) = (ox - x0 as f32, oy - y0 as f32);
        let p = |x, y| f32::from(pagina.get_pixel(x, y).0[0]);
        let cima = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
        let baixo = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
        Luma([(cima * (1.0 - fy) + baixo * fy).round() as u8])
    })
}

fn centro(pagina: &GrayImage) -> (f32, f32) {
    let meio = |n: u32| n.saturating_sub(1) as f32 / 2.0;
    (meio(pagina.width()), meio(pagina.height()))
}

/// Uma caixa em frações da folha: esquerda, topo, direita, base.
pub(crate) type Fracao = [f32; 4];

/// Quanto da folha tem tinta que nenhuma das caixas cobre, de 0 a 1.
pub(crate) fn tinta_fora(pagina: &GrayImage, caixas: &[Fracao]) -> f32 {
    const COLUNAS: u32 = 48;
    const LINHAS: u32 = 64;
    /// Diferença entre claro e escuro que já é letra ou traço, e não sombra.
    const CONTRASTE: u8 = 60;
    let (largura, altura) = pagina.dimensions();
    if largura < COLUNAS || altura < LINHAS {
        return 0.0;
    }
    let mut fora = 0;
    for linha in 0..LINHAS {
        for coluna in 0..COLUNAS {
            let (cx, cy) = (
                (coluna as f32 + 0.5) / COLUNAS as f32,
                (linha as f32 + 0.5) / LINHAS as f32,
            );
            if caixas
                .iter()
                .any(|[x0, y0, x1, y1]| (x0..=x1).contains(&&cx) && (y0..=y1).contains(&&cy))
            {
                continue;
            }
            let (mut claro, mut escuro) = (0, 255);
            for y in linha * altura / LINHAS..(linha + 1) * altura / LINHAS {
                for x in coluna * largura / COLUNAS..(coluna + 1) * largura / COLUNAS {
                    let p = pagina.get_pixel(x, y).0[0];
                    claro = claro.max(p);
                    escuro = escuro.min(p);
                }
            }
            fora += u32::from(claro.saturating_sub(escuro) > CONTRASTE);
        }
    }
    fora as f32 / (COLUNAS * LINHAS) as f32
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Linhas de "palavras" numa folha com sombra do lado direito.
    fn folha() -> GrayImage {
        GrayImage::from_fn(900, 1200, |x, y| {
            let tinta = y % 40 < 16 && x % 75 < 54 && (60..840).contains(&x);
            let sombra = 1.0 - 0.4 * x as f32 / 900.0;
            Luma([(if tinta { 40.0 } else { 240.0 } * sombra) as u8])
        })
    }

    #[test]
    fn o_fundo_fica_claro_por_igual() {
        let suja = folha();
        let claro =
            |p: &GrayImage, x: u32| p.get_pixel(x * p.width() / 900, 628 * p.height() / 1200).0[0];
        assert!(claro(&suja, 30) - claro(&suja, 870) > 70);
        let limpa = limpar(&aumentar(suja));
        assert_eq!(limpa.dimensions(), (LARGURA, 3306));
        assert!(claro(&limpa, 30).abs_diff(claro(&limpa, 870)) < 15);
    }

    #[test]
    fn a_pagina_torta_volta_a_ficar_deitada() {
        for torta in [1.6f32, -2.0] {
            let achado = inclinacao(&girar(&folha(), torta));
            assert!((achado + torta).abs() <= 0.21, "{torta} virou {achado}");
        }
        assert!(inclinacao(&folha()).abs() <= 0.21);
    }

    #[test]
    fn imagem_minima_nao_quebra() {
        for (l, a) in [(0, 0), (1, 1), (1, 300)] {
            limpar(&aumentar(GrayImage::new(l, a)));
            assert_eq!(tinta_fora(&GrayImage::new(l, a), &[]), 0.0);
        }
        assert!(abrir(b"nada").is_err());
    }

    #[test]
    fn tinta_coberta_pelo_texto_nao_conta() {
        let p = folha();
        assert!(tinta_fora(&p, &[]) > 0.3);
        assert!(tinta_fora(&p, &[[0.0, 0.0, 1.0, 0.1]]) > 0.2);
        assert_eq!(tinta_fora(&p, &[[0.0, 0.0, 1.0, 1.0]]), 0.0);
    }
}
