//! F61.12: simulação de daltonismo nas capturas do cockpit e conferência das cores de estado.
//!
//! As matrizes são as de Machado, Oliveira e Fernandes (2009) com severidade 1,0, aplicadas
//! em RGB linear. Cada captura de aba ganha três versões em `daltonismo/` (protanopia,
//! deuteranopia, tritanopia), em meia escala, para olhar sem abrir o cockpit. O teste
//! [`tests::cores_de_estado_se_distinguem_com_daltonismo`] lê `styles/design-tokens.css` e
//! exige que `--ok` e `--err` continuem distintos nas três simulações, no tema claro e no escuro.

use anyhow::{Context, Result};
use image::{imageops::FilterType, ImageFormat, RgbImage};

/// Tipo de daltonismo simulado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl Tipo {
    pub const TODOS: [Tipo; 3] = [Tipo::Protanopia, Tipo::Deuteranopia, Tipo::Tritanopia];

    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Protanopia => "protanopia",
            Tipo::Deuteranopia => "deuteranopia",
            Tipo::Tritanopia => "tritanopia",
        }
    }

    fn matriz(self) -> [[f32; 3]; 3] {
        match self {
            Tipo::Protanopia => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Tipo::Deuteranopia => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Tipo::Tritanopia => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
        }
    }
}

fn para_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn para_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

/// Cor em RGB linear como uma pessoa com `tipo` a veria.
pub fn simular_linear(c: [f32; 3], tipo: Tipo) -> [f32; 3] {
    let m = tipo.matriz();
    let mut r = [0.0; 3];
    for (i, linha) in m.iter().enumerate() {
        r[i] = (linha[0] * c[0] + linha[1] * c[1] + linha[2] * c[2]).clamp(0.0, 1.0);
    }
    r
}

#[cfg(test)]
/// Um pixel sRGB de 8 bits, simulado.
pub fn simular_rgb8(p: [u8; 3], tipo: Tipo) -> [u8; 3] {
    let l = simular_linear(
        [para_linear(p[0]), para_linear(p[1]), para_linear(p[2])],
        tipo,
    );
    [para_srgb(l[0]), para_srgb(l[1]), para_srgb(l[2])]
}

/// A captura (PNG) em meia escala, como uma pessoa com `tipo` a veria, em PNG.
pub fn simular_png(png: &[u8], tipo: Tipo) -> Result<Vec<u8>> {
    let img = image::load_from_memory_with_format(png, ImageFormat::Png)
        .context("captura não é PNG")?
        .to_rgb8();
    let (w, h) = (
        img.width().div_ceil(2).max(1),
        img.height().div_ceil(2).max(1),
    );
    let mut menor: RgbImage = image::imageops::resize(&img, w, h, FilterType::Triangle);
    // A tabela das 256 intensidades evita o powf por pixel.
    let lin: Vec<f32> = (0..=255u8).map(para_linear).collect();
    for p in menor.pixels_mut() {
        let l = simular_linear(
            [
                lin[usize::from(p[0])],
                lin[usize::from(p[1])],
                lin[usize::from(p[2])],
            ],
            tipo,
        );
        p.0 = [para_srgb(l[0]), para_srgb(l[1]), para_srgb(l[2])];
    }
    let mut saida = std::io::Cursor::new(Vec::new());
    menor
        .write_to(&mut saida, ImageFormat::Png)
        .context("gravar PNG simulado")?;
    Ok(saida.into_inner())
}

#[cfg(test)]
/// `oklch(L% C H)` em RGB linear (cortado ao intervalo do sRGB).
pub fn oklch_para_linear(l: f32, c: f32, h: f32) -> [f32; 3] {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l3, m3, s3) = (l_.powi(3), m_.powi(3), s_.powi(3));
    [
        (4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3).clamp(0.0, 1.0),
        (-1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3).clamp(0.0, 1.0),
        (-0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3).clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
fn para_oklab(c: [f32; 3]) -> [f32; 3] {
    let l = 0.412_221_46 * c[0] + 0.536_332_55 * c[1] + 0.051_445_995 * c[2];
    let m = 0.211_903_5 * c[0] + 0.680_699_5 * c[1] + 0.107_396_96 * c[2];
    let s = 0.088_302_46 * c[0] + 0.281_718_85 * c[1] + 0.629_978_7 * c[2];
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

#[cfg(test)]
/// Distância entre duas cores (RGB linear) no OKLab. Perto de 0,02 é o limite do perceptível.
pub fn distancia(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (a, b) = (para_oklab(a), para_oklab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
/// Valor `oklch(...)` da variável `nome` no primeiro bloco do CSS que começa em `seletor`.
pub fn token_oklch(css: &str, seletor: &str, nome: &str) -> Option<[f32; 3]> {
    let ini = css.find(seletor)?;
    let bloco = &css[ini..];
    let bloco = &bloco[..bloco.find('}').unwrap_or(bloco.len())];
    let decl = format!("{nome}:");
    let resto = bloco[bloco.find(&decl)? + decl.len()..].trim_start();
    let dentro = resto.strip_prefix("oklch(")?;
    let dentro = &dentro[..dentro.find(')')?];
    let mut it = dentro.split_whitespace();
    let l = it.next()?;
    let l: f32 = match l.strip_suffix('%') {
        Some(p) => p.parse::<f32>().ok()? / 100.0,
        None => l.parse().ok()?,
    };
    let c: f32 = it.next()?.parse().ok()?;
    let h: f32 = it.next()?.parse().ok()?;
    Some([l, c, h])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Menor distância aceita entre `--ok` e `--err` em qualquer simulação.
    const MINIMO: f32 = 0.06;

    #[test]
    fn cinza_continua_cinza_e_vermelho_muda() {
        for t in Tipo::TODOS {
            let g = simular_rgb8([128, 128, 128], t);
            assert!(g.iter().all(|&c| c.abs_diff(128) <= 2), "{t:?} {g:?}");
        }
        let v = simular_rgb8([220, 30, 30], Tipo::Deuteranopia);
        assert!(v[1] > 100, "vermelho puxa para o amarelo/oliva: {v:?}");
    }

    #[test]
    fn png_simulado_sai_em_meia_escala() {
        let mut img = RgbImage::new(4, 3);
        for p in img.pixels_mut() {
            p.0 = [200, 20, 20];
        }
        let mut png = std::io::Cursor::new(Vec::new());
        img.write_to(&mut png, ImageFormat::Png).unwrap();
        let out = simular_png(&png.into_inner(), Tipo::Protanopia).unwrap();
        let o = image::load_from_memory(&out).unwrap().to_rgb8();
        assert_eq!((o.width(), o.height()), (2, 2));
        assert_ne!(o.get_pixel(0, 0).0, [200, 20, 20]);
        assert!(simular_png(b"nao e png", Tipo::Tritanopia).is_err());
    }

    #[test]
    fn le_o_token_do_bloco_certo() {
        let css = ":root {\n  --ok: oklch(48% 0.13 155);\n}\n:root[data-theme=\"dark\"] {\n  --ok: oklch(80% 0.15 155);\n}";
        assert_eq!(
            token_oklch(css, ":root {", "--ok"),
            Some([0.48, 0.13, 155.0])
        );
        assert_eq!(
            token_oklch(css, ":root[data-theme=\"dark\"]", "--ok"),
            Some([0.80, 0.15, 155.0])
        );
        assert_eq!(token_oklch(css, ":root {", "--err"), None);
    }

    /// Verde de "deu certo" e vermelho de "falhou" não podem virar a mesma cor para quem
    /// tem daltonismo (no escuro, com a mesma claridade, a deuteranopia quase os juntava).
    #[test]
    fn cores_de_estado_se_distinguem_com_daltonismo() {
        let css = include_str!("../../styles/design-tokens.css");
        for tema in [":root {", ":root[data-theme=\"dark\"]"] {
            let cor = |n| {
                let [l, c, h] =
                    token_oklch(css, tema, n).unwrap_or_else(|| panic!("{n} sem oklch em {tema}"));
                oklch_para_linear(l, c, h)
            };
            let (ok, err) = (cor("--ok"), cor("--err"));
            for t in Tipo::TODOS {
                let d = distancia(simular_linear(ok, t), simular_linear(err, t));
                assert!(
                    d >= MINIMO,
                    "{tema} {}: --ok e --err ficam a {d:.3} (mínimo {MINIMO})",
                    t.nome()
                );
            }
        }
    }
}
