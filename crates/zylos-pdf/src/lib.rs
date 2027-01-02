//! PDF em Rust puro (F94.1), sem o Poppler: o texto com a posição de cada trecho, as figuras e a
//! página como imagem. Nada sai da máquina, e arquivo estranho dá erro, nunca derruba quem chama.

mod achar;
pub mod bomba;
mod captura;
mod corrido;
mod limpeza;
pub mod modelo;
pub mod ocr;
mod sobras;

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

use hayro::hayro_interpret::{
    interpret_page, Context, InterpreterCache, InterpreterSettings, TransformExt,
};
use hayro::hayro_syntax::object::{Name, Object, Stream};
use hayro::hayro_syntax::{DecryptionError, LoadPdfError};
use hayro::kurbo::Rect;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};

pub use achar::Achado;

/// O que os blocos de um arquivo podem virar, somados: autos com milhares de páginas passam de
/// 200 MB, e cada página é solta antes da seguinte.
const TETO: u64 = 2 * 1024 * 1024 * 1024;
/// Pontos da maior imagem que aceito desenhar.
const MAX_PONTOS: u64 = 150_000_000;
/// O maior lado da imagem de uma página, em pontos da tela.
const MAX_LADO: f32 = 8000.0;

/// Um retângulo na página, em pontos (1/72 de polegada); `y` cresce para baixo.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Caixa {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Um pedaço de linha escrito de uma vez, sem vão grande no meio.
#[derive(Debug, Clone, PartialEq)]
pub struct Trecho {
    pub caixa: Caixa,
    /// A linha em que as letras se apoiam.
    pub base: f32,
    pub texto: String,
    /// Onde cada letra de `texto` começa e acaba, em pontos desde o começo do trecho. Fica vazio
    /// quando a escrita é inclinada.
    pub letras: Vec<(f32, f32)>,
    /// Tamanho da letra, em pontos.
    pub tamanho: f32,
    pub negrito: bool,
    /// Quartos de volta do texto no sentido do relógio: 0 é o normal.
    pub giro: u8,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pagina {
    pub largura: f32,
    pub altura: f32,
    /// Na ordem em que o arquivo os desenha.
    pub trechos: Vec<Trecho>,
    /// Onde há imagem.
    pub figuras: Vec<Caixa>,
    /// Os riscos retos, deitados ou em pé: bordas de tabela, sublinhados, molduras.
    pub riscos: Vec<Caixa>,
    /// Letras que o arquivo desenha sem dizer quais são.
    pub ilegiveis: usize,
}

/// Um PDF aberto.
pub struct Pdf(hayro::hayro_syntax::Pdf);

impl Pdf {
    pub fn abrir(bytes: Vec<u8>) -> Result<Self, String> {
        bomba::Medida::nova(TETO).conferir(&bytes)?;
        let aberto = sem_panico(|| hayro::hayro_syntax::Pdf::new(bytes))?;
        let pdf = aberto.map_err(|e| {
            match e {
                LoadPdfError::Decryption(DecryptionError::PasswordProtected) => {
                    "o PDF pede senha para abrir"
                }
                LoadPdfError::Decryption(_) => "não sei abrir a proteção deste PDF",
                LoadPdfError::Invalid => "o arquivo não é um PDF ou está estragado",
            }
            .to_string()
        })?;
        // Cifrado, só se deixa medir depois de aberto.
        sem_panico(|| medir_blocos(&pdf))??;
        Ok(Pdf(pdf))
    }

    pub fn paginas(&self) -> usize {
        self.0.pages().len()
    }

    /// O texto e as figuras de uma página, contada a partir de 0.
    pub fn pagina(&self, i: usize) -> Result<Pagina, String> {
        self.capturar(i).map(captura::Captura::fim)
    }

    fn capturar(&self, i: usize) -> Result<captura::Captura, String> {
        self.capturar_com(i, captura::Captura::new)
    }

    fn capturar_com(
        &self,
        i: usize,
        nova: impl FnOnce(Rect) -> captura::Captura,
    ) -> Result<captura::Captura, String> {
        let pagina = self.0.pages().get(i).ok_or("o PDF não tem essa página")?;
        sem_panico(|| {
            let (largura, altura) = pagina.render_dimensions();
            let folha = Rect::new(0.0, 0.0, f64::from(largura), f64::from(altura));
            let mut captura = nova(folha);
            let mut contexto = Context::new(
                pagina.initial_transform(true).to_kurbo(),
                folha,
                &InterpreterCache::new(),
                pagina.xref(),
                InterpreterSettings::default(),
            );
            interpret_page(pagina, &mut contexto, &mut captura);
            captura
        })
    }

    /// A página desenhada, em PNG. `escala` 1 dá 72 pontos por polegada; `parte` recorta.
    pub fn png(&self, i: usize, escala: f32, parte: Option<Caixa>) -> Result<Vec<u8>, String> {
        self.desenhar(i, escala, parte, &self.capturar(i)?)
    }

    /// Uma figura da página, em PNG. Quando ela é uma imagem só, vai a original, sem redesenhar:
    /// o OCR troca números na redesenhada. Senão, o desenho com a nitidez da imagem (até 300
    /// pontos por polegada).
    pub fn figura(&self, i: usize, parte: Caixa) -> Result<Vec<u8>, String> {
        let captura = self.capturar(i)?;
        if captura.maior_imagem <= MAX_PONTOS {
            let lugar = Rect::new(
                f64::from(parte.x0),
                f64::from(parte.y0),
                f64::from(parte.x1),
                f64::from(parte.y1),
            );
            let busca = self.capturar_com(i, |folha| captura::Captura::procurar(folha, lugar))?;
            if let Some(original) = busca.achada() {
                let png = original.into_png().map_err(|e| e.to_string())?;
                return Ok(com_medida(png));
            }
        }
        let dentro =
            |c: &Caixa| c.x0 < parte.x1 && c.x1 > parte.x0 && c.y0 < parte.y1 && c.y1 > parte.y0;
        let nitidez = captura.nitidez.iter().filter(|(c, _)| dentro(c));
        let escala = nitidez.fold(2.0f32, |maior, (_, n)| maior.max(*n));
        self.desenhar(i, escala.min(300.0 / 72.0), Some(parte), &captura)
    }

    /// Só as imagens da página, cada uma no seu lugar, em PNG: sem o texto nem os traços que ficam
    /// por cima e atrapalham o OCR.
    pub fn so_imagens(&self, i: usize, escala: f32) -> Result<Vec<u8>, String> {
        if self.capturar(i)?.maior_imagem > MAX_PONTOS {
            return Err("a imagem da página é grande demais para desenhar".to_string());
        }
        let captura = self.capturar_com(i, |folha| {
            let maior = folha.x1.max(folha.y1).max(1.0) as f32;
            captura::Captura::so_imagens(folha, f64::from(escala.min(MAX_LADO / maior)))
        })?;
        let folha = captura.tela().ok_or("a página não foi desenhada")?;
        folha.into_png().map_err(|e| e.to_string())
    }

    fn desenhar(
        &self,
        i: usize,
        escala: f32,
        parte: Option<Caixa>,
        captura: &captura::Captura,
    ) -> Result<Vec<u8>, String> {
        if captura.maior_imagem > MAX_PONTOS {
            return Err("a imagem da página é grande demais para desenhar".to_string());
        }
        let pagina = self.0.pages().get(i).ok_or("o PDF não tem essa página")?;
        sem_panico(|| {
            let (l, a) = pagina.render_dimensions();
            let escala = escala.min(MAX_LADO / l.max(a).max(1.0));
            let medidas = PixmapSettings {
                x_scale: escala,
                y_scale: escala,
                bg_color: WHITE,
            };
            let folha = hayro::render(
                pagina,
                &RenderCache::new(),
                &InterpreterSettings::default(),
                &RenderSettings::default(),
                &medidas,
            );
            let folha = match parte {
                Some(c) => captura::recortar(&folha, c, escala).ok_or("figura fora da página")?,
                None => folha,
            };
            folha.into_png().map_err(|e| e.to_string())
        })?
    }
}

/// Diz no PNG que ele tem 72 pontos por polegada. Sem medida nenhuma, o tesseract chuta uma e
/// perde números dos gráficos.
fn com_medida(mut png: Vec<u8>) -> Vec<u8> {
    /// Assinatura e primeiro bloco (IHDR).
    const COMECO: usize = 33;
    let mut bloco = b"pHYs".to_vec();
    let por_metro = 2834u32.to_be_bytes();
    bloco.extend([por_metro, por_metro].concat());
    bloco.push(1);
    let mut soma = flate2::Crc::new();
    soma.update(&bloco);
    let inteiro = [&9u32.to_be_bytes(), &bloco[..], &soma.sum().to_be_bytes()].concat();
    if png.len() > COMECO {
        png.splice(COMECO..COMECO, inteiro);
    }
    png
}

/// Mede o que só dá para ver com o arquivo aberto: os blocos cifrados e os que passaram por
/// imagem sem ser, como o desenho de uma página.
fn medir_blocos(pdf: &hayro::hayro_syntax::Pdf) -> Result<(), String> {
    let mut medida = bomba::Medida::nova(TETO);
    let mut medir = |s: &Stream<'_>| {
        // O tipo do filtro não é público: só o nome dele sai.
        let filtros = format!("{:?}", s.filters());
        let incomum = ["Ascii", "Lzw", "RunLength"]
            .iter()
            .any(|f| filtros.contains(f));
        medida.medir(&s.raw_data(), incomum)
    };
    for pagina in pdf.pages().iter() {
        let desenho = pagina.raw().get::<Object<'_>>(b"Contents".as_slice());
        let partes: Vec<Stream<'_>> = match desenho {
            Some(Object::Stream(s)) => vec![s],
            Some(Object::Array(a)) => a.iter().collect(),
            _ => Vec::new(),
        };
        partes
            .iter()
            .filter(|s| e_imagem(s))
            .try_for_each(&mut medir)?;
    }
    let cifrado = bomba::achar(&bomba::nomes_claros(pdf.data().as_ref()), b"/Encrypt").is_some();
    for objeto in pdf.objects() {
        let Object::Stream(s) = objeto else { continue };
        let sem_medida = cifrado || s.dict().contains_key(b"Width".as_slice());
        if sem_medida && !e_imagem(&s) {
            medir(&s)?;
        }
    }
    Ok(())
}

fn e_imagem(s: &Stream<'_>) -> bool {
    let tipo = s.dict().get::<Name<'_>>(b"Subtype".as_slice());
    tipo.is_some_and(|t| t.as_ref() == b"Image")
}

/// Arquivo estranho pode fazer a biblioteca entrar em pânico: aqui vira erro.
fn sem_panico<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f))
        .map_err(|_: Box<dyn Any + Send>| "o PDF tem uma parte estragada".to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um PDF de uma página com esse desenho e a Helvetica em `/F1`.
    fn pdf(desenho: &str) -> Pdf {
        let n = desenho.len();
        let corpo = format!(
            "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
             2 0 obj <</Type /Pages /Kids [3 0 R] /Count 1>> endobj\n\
             3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents 4 0 R \
             /Resources <</Font <</F1 5 0 R /F2 6 0 R>>>>>> endobj\n\
             4 0 obj <</Length {n}>> stream\n{desenho}\nendstream endobj\n\
             5 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica \
             /Encoding /WinAnsiEncoding>> endobj\n\
             6 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold \
             /Encoding /WinAnsiEncoding>> endobj\ntrailer <</Root 1 0 R>>"
        );
        Pdf::abrir(corpo.into_bytes()).unwrap()
    }

    fn pagina(desenho: &str) -> Pagina {
        pdf(desenho).pagina(0).unwrap()
    }

    #[test]
    fn desenho_de_pagina_que_se_diz_imagem_tem_limite() {
        let abrir = |tipo: &str, tamanho: usize| {
            let corpo = format!(
                "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
                 2 0 obj <</Type /Pages /Kids [3 0 R] /Count 1>> endobj\n\
                 3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 9 9] /Contents [4 0 R]>> endobj\n\
                 4 0 obj <<{tipo} /Width 1 /Filter /LZWDecode /Length {tamanho}>> stream\n\
                 {}\nendstream endobj\ntrailer <</Root 1 0 R>>",
                "x".repeat(tamanho)
            );
            Pdf::abrir(corpo.into_bytes()).map(|_| ())
        };
        for tipo in ["/Subtype /Image", "/Subtype /Form /X /Image"] {
            assert_eq!(abrir(tipo, 1000), Ok(()));
            assert_eq!(abrir(tipo, 3_000_000), Err(bomba::BOMBA.to_string()));
        }
    }

    #[test]
    fn texto_com_acento_lugar_e_negrito() {
        let p = pagina(
            "BT /F2 14 Tf 72 720 Td (Peti\\347\\343o) Tj ET \
             BT /F1 12 Tf 72 700 Td [(Jui) -20 (zado) -400 (da Vara)] TJ ET",
        );
        assert_eq!(p.corrido(), "Petição\nJuizado da Vara");
        let t = &p.trechos[0];
        assert!(t.negrito && !p.trechos[1].negrito);
        assert_eq!((t.tamanho.round(), t.caixa.x0.round()), (14.0, 72.0));
        assert_eq!((t.base.round(), t.giro, p.ilegiveis), (80.0, 0, 0));
    }

    #[test]
    fn figura_e_a_imagem_original_se_nada_a_muda() {
        // Dois pontos, um preto e um branco, esticados para 100 × 50.
        let imagem = "q 100 0 0 50 72 700 cm BI /W 2 /H 1 /CS /G /BPC 8 /F /AHx ID 00FF> EI Q";
        let lados = |desenho: &str| {
            let p = pdf(desenho);
            let lugar = p.pagina(0).unwrap().figuras[0];
            let png = p.figura(0, lugar).unwrap();
            let lado = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
            (lado(16), lado(20))
        };
        assert_eq!(lados(imagem), (2, 1));
        // Tarja por cima, recorte ou letra: vale o que a página mostra, não o que está por baixo.
        let tarja = format!("{imagem} 0 g 80 710 30 20 re f");
        let recorte = format!("q 72 700 40 50 re W n {imagem} Q");
        let letra = format!("{imagem} BT /F1 12 Tf 80 710 Td (oi) Tj ET");
        for mudada in [&tarja, &recorte, &letra] {
            assert_eq!(lados(mudada), (200, 100), "{mudada}");
        }
    }

    #[test]
    fn colunas_ficam_no_lugar() {
        let p = pagina(
            "BT /F1 10 Tf 50 700 Td (Item) Tj 200 0 Td (Valor) Tj \
             -200 -14 Td (Luz) Tj 200 0 Td (20,00) Tj ET",
        );
        let linhas = p.com_colunas();
        let linhas: Vec<&str> = linhas.lines().collect();
        assert_eq!(linhas.len(), 2);
        assert_eq!(linhas[0].find("Valor"), linhas[1].find("20,00"));
        assert!(linhas[0].contains("Item    "), "{linhas:?}");
    }

    #[test]
    fn negrito_falso_sai_uma_vez() {
        let p = pagina(
            "BT /F1 12 Tf 72 700 Td (Multa) Tj ET BT /F1 12 Tf 72.4 700 Td (Multa) Tj ET \
             BT /F1 12 Tf 72 680 Td (Multa) Tj ET",
        );
        assert_eq!(p.corrido(), "Multa\nMulta");
    }

    #[test]
    fn acento_desenhado_a_parte_vira_uma_letra() {
        // O agudo por cima do "e" que vem depois, como no LaTeX.
        let p = pagina("BT /F1 12 Tf 72 700 Td (R\\264) Tj -4.5 0 Td 12.7 0 Td (eu) Tj ET");
        assert_eq!(p.corrido(), "Réu");
    }

    #[test]
    fn palavra_cortada_se_junta_e_o_pronome_nao() {
        let linhas = |a: &str, b: &str| {
            pagina(&format!(
                "BT /F1 12 Tf 72 700 Td ({a}) Tj 0 -14 Td ({b}) Tj ET"
            ))
            .corrido()
        };
        assert_eq!(linhas("a conde-", "nada pagou"), "a condenada pagou");
        assert_eq!(linhas("intime-", "se o autor"), "intime-\nse o autor");
        assert_eq!(linhas("Lei 9.099-", "95"), "Lei 9.099-\n95");
    }

    #[test]
    fn texto_de_lado_e_texto_invisivel() {
        let p = pagina(
            "BT /F1 12 Tf 0 1 -1 0 30 100 Tm (carimbo) Tj ET \
             BT 3 Tr /F1 12 Tf 72 700 Td (do OCR) Tj ET",
        );
        let achados: Vec<_> = p
            .trechos
            .iter()
            .map(|t| (t.texto.as_str(), t.giro))
            .collect();
        assert_eq!(achados, [("carimbo", 3), ("do OCR", 0)]);
        assert_eq!(p.com_colunas(), "do OCR\ncarimbo");
    }

    #[test]
    fn pagina_vira_png_e_a_parte_tambem() {
        let p = pdf("0 0 0 rg 100 600 200 100 re f");
        let medidas = |png: &[u8]| {
            assert!(png.starts_with(b"\x89PNG"));
            let n = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
            (n(16), n(20))
        };
        assert_eq!(medidas(&p.png(0, 1.0, None).unwrap()), (600, 800));
        assert_eq!(medidas(&p.png(0, 100.0, None).unwrap()).1, 8000);
        let parte = Caixa {
            x0: 100.0,
            y0: 100.0,
            x1: 300.0,
            y1: 200.0,
        };
        assert_eq!(medidas(&p.png(0, 2.0, Some(parte)).unwrap()), (400, 200));
        assert!(p.png(1, 1.0, None).is_err());
    }

    #[test]
    fn arquivo_estranho_da_o_motivo() {
        let erro = |b: &[u8]| Pdf::abrir(b.to_vec()).err().unwrap();
        assert!(erro(b"PK\x03\x04 nada").contains("não é um PDF"));
        assert!(erro(b"").contains("não é um PDF"));
    }
}
