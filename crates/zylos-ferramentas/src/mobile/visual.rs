//! Asserções visuais dos fluxos (F25.1g).
//!
//! - `parecido_com`: a tela comparada pixel a pixel com uma imagem de referência. Um pixel conta
//!   como diferente quando algum canal muda mais que [`LIMIAR_CANAL`] (absorve compressão e
//!   anti-serrilhado). A barra de status (o topo, [`TOPO_IGNORADO`] da altura) fica de fora,
//!   porque o relógio muda a cada minuto. Na falha, uma imagem mostra em vermelho o que mudou.
//! - `ver_na_imagem`: o texto lido por OCR contém o texto pedido, sem diferença de caixa,
//!   espaço ou quebra de linha.

use std::io::Cursor;
use std::path::{Component, Path};

use image::{ImageFormat, Rgba, RgbaImage};

/// Quanto um canal pode mudar sem o pixel contar como diferente.
pub const LIMIAR_CANAL: u8 = 24;
/// Fração do topo da tela ignorada (barra de status), quando não há região.
pub const TOPO_IGNORADO: f64 = 0.04;
/// Fração dos pixels que pode mudar sem o passo falhar.
pub const TOLERANCIA_PADRAO: f64 = 0.02;

/// Tamanho máximo do PNG, em bytes, antes de decodificar.
pub const LIMITE_BYTES: usize = 20 * 1024 * 1024;
/// Largura ou altura máxima declarada no cabeçalho do PNG.
pub const LIMITE_DIMENSAO: u32 = 8192;

/// Resultado da comparação.
#[derive(Debug, Clone)]
pub struct Comparacao {
    /// Fração dos pixels comparados que mudaram (0 a 1).
    pub diferenca: f64,
    pub comparados: u64,
    /// A tela atual, apagada, com os pixels diferentes em vermelho (PNG).
    pub png: Vec<u8>,
}

/// A referência fica dentro da pasta do fluxo: caminho relativo, sem `..`.
pub fn caminho_seguro(c: &str) -> bool {
    let p = Path::new(c);
    !c.trim().is_empty()
        && c.len() <= 300
        && !c.contains('\\')
        && p.components().all(|x| matches!(x, Component::Normal(_)))
}

fn conferir_tamanho(n_bytes: usize, qual: &str) -> Result<(), String> {
    if n_bytes > LIMITE_BYTES {
        return Err(format!(
            "a imagem {qual} tem {n_bytes} bytes, acima do limite de {LIMITE_BYTES}"
        ));
    }
    Ok(())
}

/// Largura e altura, só pelo cabeçalho e já dentro dos limites.
pub(super) fn dimensoes(png: &[u8], qual: &str) -> Result<(u32, u32), String> {
    conferir_tamanho(png.len(), qual)?;
    // Lê só o cabeçalho: uma imagem enorme é recusada antes de alocar os pixels.
    let (w, h) = image::ImageReader::with_format(Cursor::new(png), ImageFormat::Png)
        .into_dimensions()
        .map_err(|e| format!("a imagem {qual} não é um PNG válido: {e}"))?;
    if w > LIMITE_DIMENSAO || h > LIMITE_DIMENSAO {
        return Err(format!(
            "a imagem {qual} tem {w}x{h} pixels, acima do limite de {LIMITE_DIMENSAO} por lado"
        ));
    }
    Ok((w, h))
}

pub(super) fn ler(png: &[u8], qual: &str) -> Result<RgbaImage, String> {
    dimensoes(png, qual)?;
    image::load_from_memory_with_format(png, ImageFormat::Png)
        .map(|i| i.to_rgba8())
        .map_err(|e| format!("a imagem {qual} não é um PNG válido: {e}"))
}

/// Compara a tela atual com a referência. `regiao` = x, y, largura, altura.
pub fn comparar(
    atual: &[u8],
    referencia: &[u8],
    regiao: Option<[u32; 4]>,
) -> Result<Comparacao, String> {
    let a = ler(atual, "da tela")?;
    let r = ler(referencia, "de referência")?;
    if a.dimensions() != r.dimensions() {
        return Err(format!(
            "a tela tem {}x{} e a referência {}x{} (outro aparelho ou rotação?); regrave a referência",
            a.width(),
            a.height(),
            r.width(),
            r.height()
        ));
    }
    let (w, h) = a.dimensions();
    let (x0, y0, x1, y1) = match regiao {
        Some([x, y, rw, rh]) => {
            let x1 = x.saturating_add(rw).min(w);
            let y1 = y.saturating_add(rh).min(h);
            if x >= x1 || y >= y1 {
                return Err(format!("a região fica fora da tela ({w}x{h})"));
            }
            (x, y, x1, y1)
        }
        None => (0, ((h as f64) * TOPO_IGNORADO) as u32, w, h),
    };
    let mut marca = RgbaImage::new(w, h);
    let mut diferentes = 0u64;
    let mut comparados = 0u64;
    for (x, y, pa) in a.enumerate_pixels() {
        let dentro = x >= x0 && x < x1 && y >= y0 && y < y1;
        let pr = r.get_pixel(x, y);
        let muda = dentro
            && pa
                .0
                .iter()
                .zip(pr.0.iter())
                .any(|(u, v)| u.abs_diff(*v) > LIMIAR_CANAL);
        if dentro {
            comparados += 1;
        }
        let px = if muda {
            diferentes += 1;
            Rgba([255, 0, 0, 255])
        } else {
            // A tela apagada (cinza claro), para o vermelho saltar aos olhos.
            let l = (u32::from(pa.0[0]) * 3 + u32::from(pa.0[1]) * 6 + u32::from(pa.0[2])) / 10;
            let l = (l / 3 + 170) as u8;
            let fora = if dentro { 0 } else { 40 };
            Rgba([l.saturating_sub(fora), l.saturating_sub(fora), l, 255])
        };
        marca.put_pixel(x, y, px);
    }
    let mut png = Vec::new();
    marca
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(Comparacao {
        diferenca: if comparados == 0 {
            0.0
        } else {
            diferentes as f64 / comparados as f64
        },
        comparados,
        png,
    })
}

fn achatar(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// O texto lido (OCR) contém o procurado, ignorando caixa e espaços.
pub fn texto_contem(lido: &str, procurado: &str) -> bool {
    let p = achatar(procurado);
    !p.is_empty() && achatar(lido).contains(&p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let i = RgbaImage::from_fn(w, h, |x, y| Rgba(f(x, y)));
        let mut v = Vec::new();
        i.write_to(&mut Cursor::new(&mut v), ImageFormat::Png)
            .unwrap();
        v
    }

    #[test]
    fn compara_ignora_ruido_e_barra_de_status() {
        let base = png(100, 100, |_, _| [10, 20, 30, 255]);
        // Ruído leve em tudo e o relógio mudando no topo: passa.
        let ruido = png(100, 100, |x, y| {
            if y < 3 {
                [255, 255, 255, 255]
            } else {
                [10 + (x % 5) as u8, 20, 30, 255]
            }
        });
        let c = comparar(&ruido, &base, None).unwrap();
        assert_eq!(c.diferenca, 0.0);
        assert_eq!(c.comparados, 100 * 96);
        // Um botão novo no meio: 20x20 = 400 pixels de 9600.
        let botao = png(100, 100, |x, y| {
            if (40..60).contains(&x) && (40..60).contains(&y) {
                [200, 0, 0, 255]
            } else {
                [10, 20, 30, 255]
            }
        });
        let c = comparar(&botao, &base, None).unwrap();
        assert!(
            (c.diferenca - 400.0 / 9600.0).abs() < 1e-9,
            "{}",
            c.diferenca
        );
        let marca = image::load_from_memory(&c.png).unwrap().to_rgba8();
        assert_eq!(marca.get_pixel(50, 50).0, [255, 0, 0, 255]);
        assert_ne!(marca.get_pixel(10, 90).0, [255, 0, 0, 255]);
        // Só a região de baixo: o botão fica de fora.
        let c = comparar(&botao, &base, Some([0, 70, 100, 30])).unwrap();
        assert_eq!(c.diferenca, 0.0);
        assert_eq!(c.comparados, 3000);
        // Tamanho diferente e lixo dão erro claro.
        let e = comparar(&png(50, 100, |_, _| [0; 4]), &base, None).unwrap_err();
        assert!(e.contains("50x100") && e.contains("100x100"), "{e}");
        assert!(comparar(b"nada", &base, None).is_err());
        assert!(comparar(&base, &base, Some([200, 200, 5, 5])).is_err());
    }

    #[test]
    fn caminho_e_texto() {
        assert!(caminho_seguro("ref/login.png"));
        assert!(!caminho_seguro("../fora.png"));
        assert!(!caminho_seguro("/etc/x.png"));
        assert!(!caminho_seguro("a\\b.png"));
        assert!(!caminho_seguro(""));
        assert!(texto_contem("Olá,\n  BEM-VINDO   ana", "bem-vindo ana"));
        assert!(!texto_contem("Entrar", "Sair"));
        assert!(!texto_contem("x", "  "));
    }

    #[test]
    fn recusa_bytes_grandes_e_dimensoes_grandes() {
        assert!(conferir_tamanho(LIMITE_BYTES + 1, "t")
            .unwrap_err()
            .contains("acima do limite"));
        assert!(conferir_tamanho(LIMITE_BYTES, "t").is_ok());
        let larga = png(LIMITE_DIMENSAO + 1, 1, |_, _| [0, 0, 0, 255]);
        let e = comparar(&larga, &larga, None).unwrap_err();
        assert!(e.contains("acima do limite") && e.contains("8193x1"), "{e}");
    }
}
