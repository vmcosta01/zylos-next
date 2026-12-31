//! 53.8 e 53.9: a árvore que não mostra nada útil (WebView opaca, jogo) e a grade numerada
//! sobre a captura, para o modelo tocar pelo número da célula em vez de chutar pixels.

use std::io::Cursor;

use image::{ImageFormat, Rgba, RgbaImage};

use super::{visual, Elemento};

const PACOTE_SISTEMA: &str = "com.android.systemui";
const CLARO: Rgba<u8> = Rgba([255, 255, 255, 255]);
const ESCURO: Rgba<u8> = Rgba([0, 0, 0, 255]);

/// A árvore não ajuda: fora da barra do sistema, nada tem texto nem descrição, e nenhum
/// clicável é menor que 60% da tela (ícones sem rótulo ainda dá para tocar pela árvore).
pub fn cega(tela: &[Elemento]) -> bool {
    let area = |e: &Elemento| {
        let [x1, y1, x2, y2] = e.limites.map(i64::from);
        (x2 - x1) * (y2 - y1)
    };
    let visiveis = || tela.iter().filter(|e| e.visivel());
    let maior = visiveis().map(area).max().unwrap_or(0);
    !visiveis().filter(|e| e.pacote != PACOTE_SISTEMA).any(|e| {
        !e.texto.trim().is_empty()
            || !e.descricao.trim().is_empty()
            || (e.clicavel && area(e) * 10 < maior * 6)
    })
}

/// Células quase quadradas, numeradas de 1, da esquerda para a direita e de cima para baixo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grade {
    pub colunas: u32,
    pub linhas: u32,
    pub largura: u32,
    pub altura: u32,
}

impl Grade {
    /// 6 colunas em pé e 10 deitado.
    pub fn para(largura: u32, altura: u32) -> Self {
        let (l, a) = (largura.max(1), altura.max(1));
        let colunas = if a >= l { 6 } else { 10 };
        // Imagem estreita demais não vira milhares de linhas.
        let linhas = ((a * colunas + l / 2) / l).clamp(1, 60);
        Grade {
            colunas,
            linhas,
            largura,
            altura,
        }
    }

    /// Só pelo cabeçalho do PNG, com os limites de tamanho de sempre.
    pub fn do_png(png: &[u8]) -> Result<Self, String> {
        visual::dimensoes(png, "da tela").map(|(l, a)| Grade::para(l, a))
    }

    pub fn total(&self) -> u32 {
        self.colunas * self.linhas
    }

    pub fn centro(&self, numero: u32) -> Option<(i32, i32)> {
        let i = numero.checked_sub(1).filter(|_| numero <= self.total())?;
        let (col, lin) = (i % self.colunas, i / self.colunas);
        let x = self.largura * (2 * col + 1) / (2 * self.colunas);
        let y = self.altura * (2 * lin + 1) / (2 * self.linhas);
        Some((x as i32, y as i32))
    }
}

/// Dígitos 5×7: cada linha é uma máscara de 5 bits, o bit mais alto à esquerda.
const DIGITOS: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
];

/// A captura com a grade e os números, do MESMO tamanho: as coordenadas valem direto.
pub fn desenhar(png: &[u8]) -> Result<(Vec<u8>, Grade), String> {
    let mut img = visual::ler(png, "da tela")?;
    let (largura, altura) = img.dimensions();
    let g = Grade::para(largura, altura);
    // Um risco claro ao lado de um escuro aparece em qualquer fundo.
    for c in 1..g.colunas {
        let x = largura * c / g.colunas;
        retangulo(&mut img, x, 0, 1, altura, CLARO);
        retangulo(&mut img, x + 1, 0, 1, altura, ESCURO);
    }
    for l in 1..g.linhas {
        let y = altura * l / g.linhas;
        retangulo(&mut img, 0, y, largura, 1, CLARO);
        retangulo(&mut img, 0, y + 1, largura, 1, ESCURO);
    }
    let escala = (largura / g.colunas / 45).clamp(1, 6);
    for n in 0..g.total() {
        let x = largura * (n % g.colunas) / g.colunas;
        let y = altura * (n / g.colunas) / g.linhas;
        numero(&mut img, n + 1, x, y, escala);
    }
    let mut saida = Vec::new();
    img.write_to(&mut Cursor::new(&mut saida), ImageFormat::Png)
        .map_err(|e| format!("não deu para gravar a grade: {e}"))?;
    Ok((saida, g))
}

/// Pinta só a parte que cabe na imagem.
fn retangulo(img: &mut RgbaImage, x: u32, y: u32, l: u32, a: u32, cor: Rgba<u8>) {
    let (largura, altura) = img.dimensions();
    for py in y..(y + a).min(altura) {
        for px in x..(x + l).min(largura) {
            img.put_pixel(px, py, cor);
        }
    }
}

fn numero(img: &mut RgbaImage, n: u32, x: u32, y: u32, escala: u32) {
    let texto = n.to_string();
    let largura = (texto.len() as u32 * 6 + 1) * escala;
    retangulo(img, x, y, largura, 9 * escala, ESCURO);
    for (i, d) in texto.bytes().enumerate() {
        let linhas = DIGITOS[usize::from(d - b'0')];
        for (ly, mascara) in linhas.iter().enumerate() {
            for lx in (0..5).filter(|lx| mascara & (16 >> lx) != 0) {
                let px = x + (i as u32 * 6 + 1 + lx) * escala;
                let py = y + (ly as u32 + 1) * escala;
                retangulo(img, px, py, escala, escala, CLARO);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(texto: &str, pacote: &str, clicavel: bool, limites: [i32; 4]) -> Elemento {
        Elemento {
            numero: 0,
            texto: texto.into(),
            id: String::new(),
            descricao: String::new(),
            classe: String::new(),
            clicavel,
            ativo: true,
            marcado: false,
            senha: false,
            focado: false,
            limites,
            pacote: pacote.into(),
        }
    }

    #[test]
    fn cega_so_quando_a_arvore_nao_ajuda() {
        let fundo = el("", "com.app", true, [0, 0, 1080, 1920]);
        let barra = el("12:30", PACOTE_SISTEMA, true, [0, 0, 200, 60]);
        assert!(cega(&[]), "vazia");
        assert!(cega(std::slice::from_ref(&fundo)), "WebView opaca");
        assert!(cega(&[fundo.clone(), barra]), "só a barra tem texto");
        let icone = el("", "com.app", true, [0, 0, 200, 200]);
        assert!(!cega(&[fundo.clone(), icone]), "ícone sem rótulo se toca");
        let botao = el("Entrar", "com.app", true, [400, 1000, 680, 1100]);
        assert!(!cega(&[fundo, botao]));
    }

    #[test]
    fn numera_de_um_ate_o_total() {
        let g = Grade::para(1080, 1920);
        assert_eq!((g.colunas, g.linhas), (6, 11));
        assert_eq!(g.centro(1), Some((90, 87)));
        assert_eq!(g.centro(7), Some((90, 261)));
        assert_eq!(g.centro(66), Some((990, 1832)));
        assert_eq!(g.centro(0), None);
        assert_eq!(g.centro(67), None);
        let g = Grade::para(1920, 1080);
        assert_eq!((g.colunas, g.linhas), (10, 6));
    }

    #[test]
    fn desenha_sem_mudar_o_tamanho() {
        let fundo = Rgba([10, 20, 30, 255]);
        let mut png = Vec::new();
        RgbaImage::from_pixel(360, 640, fundo)
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();
        let (saida, g) = desenhar(&png).unwrap();
        assert_eq!(Grade::do_png(&png).unwrap(), g);
        let img = image::load_from_memory(&saida).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (360, 640));
        // O "1" da primeira célula: pontos claros sobre fundo escuro; o centro fica intacto.
        assert_eq!(*img.get_pixel(0, 0), ESCURO);
        assert_eq!(*img.get_pixel(3, 1), CLARO);
        assert_eq!(*img.get_pixel(30, 30), fundo);
        assert!(desenhar(b"nao e png").is_err());
    }
}
