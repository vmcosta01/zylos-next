//! F59.3: compara duas capturas pixel a pixel.
//!
//! Limiar zero: qualquer pixel com cor diferente conta. A exceção é a suavização de borda
//! (anti-aliasing de fonte e de curvas), que muda de uma máquina para outra sem que a tela
//! tenha mudado; esses pixels são contados à parte. O critério de suavização segue a ideia
//! do pixelmatch (Mapbox, ISC) e do artigo de Vysniauskas (2009): o pixel fica entre um
//! vizinho mais claro e um mais escuro, e esses vizinhos estão dentro de áreas de cor lisa
//! nas duas imagens.
//!
//! Também à parte fica o ruído de arredondamento: o pixel muda no máximo [`RUIDO`] níveis
//! (de 0 a 255) em cada canal. Algumas bordas e degradês saem assim de uma rodada para outra
//! no mesmo Chrome e na mesma máquina (medido: 1 a 2 níveis); uma cor de painel trocada de
//! propósito muda mais do que isso.

use image::{Rgba, RgbaImage};

/// Diferença por canal que ainda conta como ruído de arredondamento.
pub const RUIDO: u8 = 2;

pub struct Comparacao {
    /// Pixels que mudaram de verdade (fazem o job ficar vermelho).
    pub diferentes: u64,
    /// Pixels que só mudaram na suavização de borda.
    pub suavizacao: u64,
    /// Pixels que mudaram no máximo [`RUIDO`] níveis em cada canal.
    pub ruido: u64,
    /// As duas imagens têm tamanhos diferentes (aí `diferentes` é a área inteira).
    pub tamanho_diferente: bool,
    /// Imagem da diferença: a base apagada, vermelho onde mudou, amarelo na suavização.
    pub imagem: RgbaImage,
}

pub fn comparar(base: &RgbaImage, nova: &RgbaImage) -> Comparacao {
    if base.dimensions() != nova.dimensions() {
        return Comparacao {
            diferentes: u64::from(nova.width()) * u64::from(nova.height()),
            suavizacao: 0,
            ruido: 0,
            tamanho_diferente: true,
            imagem: nova.clone(),
        };
    }
    let (w, h) = base.dimensions();
    let mut imagem = RgbaImage::new(w, h);
    let (mut diferentes, mut suavizacao, mut ruido) = (0, 0, 0);
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (base.get_pixel(x, y), nova.get_pixel(x, y));
            let cor = if a == b {
                apagado(a)
            } else if a.0.iter().zip(b.0).all(|(x, y)| x.abs_diff(y) <= RUIDO) {
                ruido += 1;
                apagado(a)
            } else if suavizado(base, nova, x, y) || suavizado(nova, base, x, y) {
                suavizacao += 1;
                Rgba([255, 255, 0, 255])
            } else {
                diferentes += 1;
                Rgba([255, 0, 0, 255])
            };
            imagem.put_pixel(x, y, cor);
        }
    }
    Comparacao {
        diferentes,
        suavizacao,
        ruido,
        tamanho_diferente: false,
        imagem,
    }
}

/// Cinza claro a partir do brilho do pixel, para a diferença aparecer por cima.
fn apagado(p: &Rgba<u8>) -> Rgba<u8> {
    let v = (255.0 - 0.1 * (255.0 - brilho(p))) as u8;
    Rgba([v, v, v, 255])
}

/// Brilho (Y do YIQ) com o pixel misturado ao branco pela transparência.
fn brilho(p: &Rgba<u8>) -> f64 {
    let alfa = f64::from(p[3]) / 255.0;
    let canal = |c: u8| 255.0 + (f64::from(c) - 255.0) * alfa;
    canal(p[0]) * 0.298_895_31 + canal(p[1]) * 0.586_622_47 + canal(p[2]) * 0.114_482_23
}

/// O pixel (x, y) de `img` parece suavização de borda (comparando com `outra`)?
fn suavizado(img: &RgbaImage, outra: &RgbaImage, x: u32, y: u32) -> bool {
    let centro = brilho(img.get_pixel(x, y));
    let (mut iguais, mut menor, mut maior) = (0, 0.0, 0.0);
    let (mut p_menor, mut p_maior) = (None, None);
    for (vx, vy) in vizinhos(img, x, y) {
        let delta = brilho(img.get_pixel(vx, vy)) - centro;
        if delta == 0.0 {
            iguais += 1;
            // Mais de dois vizinhos iguais: é área lisa, não borda.
            if iguais > 2 {
                return false;
            }
        } else if delta < menor {
            menor = delta;
            p_menor = Some((vx, vy));
        } else if delta > maior {
            maior = delta;
            p_maior = Some((vx, vy));
        }
    }
    // Sem vizinho mais escuro e mais claro ao mesmo tempo, não é borda.
    let (Some((nx, ny)), Some((mx, my))) = (p_menor, p_maior) else {
        return false;
    };
    (muitos_iguais(img, nx, ny) && muitos_iguais(outra, nx, ny))
        || (muitos_iguais(img, mx, my) && muitos_iguais(outra, mx, my))
}

/// O pixel tem três ou mais vizinhos idênticos (está numa área de cor lisa)?
fn muitos_iguais(img: &RgbaImage, x: u32, y: u32) -> bool {
    let (w, h) = img.dimensions();
    let p = img.get_pixel(x, y);
    // Na beirada da imagem, um vizinho fora conta como igual.
    let mut iguais = u32::from(x == 0 || y == 0 || x == w - 1 || y == h - 1);
    for (vx, vy) in vizinhos(img, x, y) {
        if img.get_pixel(vx, vy) == p {
            iguais += 1;
            if iguais > 2 {
                return true;
            }
        }
    }
    false
}

fn vizinhos(img: &RgbaImage, x: u32, y: u32) -> impl Iterator<Item = (u32, u32)> {
    let (w, h) = img.dimensions();
    let xs = x.saturating_sub(1)..=(x + 1).min(w - 1);
    xs.flat_map(move |vx| (y.saturating_sub(1)..=(y + 1).min(h - 1)).map(move |vy| (vx, vy)))
        .filter(move |&(vx, vy)| (vx, vy) != (x, y))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lisa(w: u32, h: u32, cor: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba(cor))
    }

    #[test]
    fn iguais_nao_tem_diferenca() {
        let a = lisa(8, 8, [10, 20, 30, 255]);
        let c = comparar(&a, &a.clone());
        assert_eq!(
            (c.diferentes, c.suavizacao, c.tamanho_diferente),
            (0, 0, false)
        );
    }

    #[test]
    fn cor_do_painel_mudada_conta_como_diferente() {
        let a = lisa(10, 10, [255, 255, 255, 255]);
        let mut b = a.clone();
        for y in 2..6 {
            for x in 2..6 {
                b.put_pixel(x, y, Rgba([250, 255, 255, 255]));
            }
        }
        let c = comparar(&a, &b);
        assert_eq!(c.diferentes, 16);
        assert_eq!(c.imagem.get_pixel(3, 3), &Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn borda_suavizada_conta_a_parte() {
        // Metade preta, metade branca; a coluna da borda é cinza (suavização) e muda de tom.
        let mut a = lisa(9, 9, [255, 255, 255, 255]);
        for y in 0..9 {
            for x in 0..4 {
                a.put_pixel(x, y, Rgba([0, 0, 0, 255]));
            }
            a.put_pixel(4, y, Rgba([120, 120, 120, 255]));
        }
        let mut b = a.clone();
        b.put_pixel(4, 4, Rgba([140, 140, 140, 255]));
        let c = comparar(&a, &b);
        assert_eq!((c.diferentes, c.suavizacao), (0, 1));
    }

    #[test]
    fn ate_dois_niveis_por_canal_e_ruido() {
        let a = lisa(5, 5, [40, 35, 28, 255]);
        let mut b = a.clone();
        b.put_pixel(2, 2, Rgba([38, 34, 28, 255]));
        let c = comparar(&a, &b);
        assert_eq!((c.diferentes, c.suavizacao, c.ruido), (0, 0, 1));
    }

    #[test]
    fn tamanho_diferente_e_tudo_diferente() {
        let c = comparar(&lisa(4, 4, [0, 0, 0, 255]), &lisa(4, 5, [0, 0, 0, 255]));
        assert!(c.tamanho_diferente);
        assert_eq!(c.diferentes, 20);
    }
}
