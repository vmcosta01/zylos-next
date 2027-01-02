//! Recebe os desenhos da página e guarda as letras, já juntas em trechos, e o lugar das imagens.

use hayro::hayro_interpret::font::{Glyph, GlyphRun, OutlineGlyph};
use hayro::hayro_interpret::hayro_cmap::BfString;
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageData, ImageDrawProps,
    RasterImage, SoftMask,
};
use hayro::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape, Vec2};
use hayro::vello_cpu::peniko::color::PremulRgba8;
use hayro::vello_cpu::Pixmap;
use unicode_normalization::char::compose;

use crate::{Caixa, Pagina, Trecho};

/// Entre a letra comum mais grossa (Helvetica, média 78) e o negrito mais fino (Courier e Times,
/// médias 91 e 92).
const TRACO_NEGRITO: f64 = 85.0;

/// Mais grosso que isto é tarja ou fundo, não risco.
const RISCO_GROSSO: f64 = 3.0;
/// Desenho técnico e mapa têm milhões de traços, e nenhuma tabela chega a tantos.
const MAX_RISCOS: usize = 20_000;

/// Uma letra no lugar em que a página a desenha.
struct Letra {
    texto: String,
    inicio: Point,
    /// Do começo ao fim da letra, na direção da escrita.
    avanco: Vec2,
    tamanho: f64,
    peso: Peso,
}

/// O que se sabe da grossura da letra.
enum Peso {
    /// A fonte diz se é negrito.
    Fonte(bool),
    /// A fonte não diz: vale a média do traço das letras do trecho.
    Traco(f64),
}

struct Aberto {
    trecho: Trecho,
    inicio: Point,
    fim: Point,
    /// Onde começa a última letra.
    ultima: Point,
    /// Direção da escrita, com tamanho 1.
    rumo: Vec2,
    /// Soma e quantidade dos traços medidos.
    tracos: (f64, u32),
}

impl Aberto {
    /// Do começo do trecho até o ponto, na direção da escrita.
    fn ate(&self, p: Point) -> f32 {
        (p - self.inicio).dot(self.rumo) as f32
    }

    fn escrever(&mut self, texto: &str, (de, ate): (f32, f32)) {
        self.trecho.texto.push_str(texto);
        let n = texto.chars().count();
        let passo = (ate - de) / n.max(1) as f32;
        let letra = |i: usize| de + passo * i as f32;
        self.trecho
            .letras
            .extend((0..n).map(|i| (letra(i), letra(i + 1))));
    }

    fn pesar(&mut self, peso: &Peso) {
        match peso {
            Peso::Fonte(negrito) => self.trecho.negrito &= negrito,
            Peso::Traco(t) => {
                self.tracos.0 += t;
                self.tracos.1 += 1;
            }
        }
    }
}

/// Procura a imagem que é, sozinha, uma figura da página.
struct Procura {
    parte: Rect,
    achada: Option<Pixmap>,
    /// Outro desenho por cima, ou um segundo no mesmo lugar: a figura não é só a imagem.
    misturada: bool,
}

pub(crate) struct Captura {
    folha: Rect,
    aberto: Option<Aberto>,
    trechos: Vec<Trecho>,
    figuras: Vec<Caixa>,
    riscos: Vec<Caixa>,
    /// Lugar de cada imagem e quantos pontos dela cabem em 1/72 de polegada.
    pub(crate) nitidez: Vec<(Caixa, f32)>,
    ilegiveis: usize,
    /// Pontos da maior imagem da página.
    pub(crate) maior_imagem: u64,
    procura: Option<Procura>,
    /// Recortes em vigor: o que fica fora deles não aparece na página.
    recortes: Vec<Rect>,
    /// Onde as imagens são pintadas sem o que a página põe por cima delas.
    tela: Option<Tela>,
}

/// Uma folha branca que só recebe as imagens.
struct Tela {
    folha: Pixmap,
    /// Pontos dela por ponto da página.
    escala: f64,
}

impl Tela {
    /// `ler` dá a cor de um ponto da imagem, de `lados` pontos, já sobre o branco.
    fn pintar(&mut self, lados: (u32, u32), lugar: Affine, ler: impl Fn(usize) -> [u8; 3]) {
        let para_folha = Affine::scale(self.escala) * lugar;
        if lados.0 == 0 || lados.1 == 0 || para_folha.determinant().abs() < 1e-12 {
            return;
        }
        let (l, a) = (f64::from(lados.0), f64::from(lados.1));
        let area = Rect::new(0.0, 0.0, l, a).to_path(0.1);
        let r = (para_folha * area).bounding_box();
        let (largura, altura) = (self.folha.width(), self.folha.height());
        let ate = |v: f64, max: u16| v.clamp(0.0, f64::from(max)) as u16;
        let volta = para_folha.inverse();
        // Imagem mais nítida que a folha: cada ponto é a média dos que cabem nele.
        let vezes = (volta.determinant().abs().sqrt().ceil() as u32).clamp(1, 4);
        let passo = 1.0 / f64::from(vezes);
        // Menos nítida: repetir os pontos dela faz degraus que o OCR lê como outra letra.
        let menor = volta.determinant().abs() < 0.9;
        for y in ate(r.y0.floor(), altura)..ate(r.y1.ceil(), altura) {
            for x in ate(r.x0.floor(), largura)..ate(r.x1.ceil(), largura) {
                let (mut soma, mut n) = ([0u32; 3], 0);
                for i in 0..vezes * vezes {
                    let dx = (f64::from(i % vezes) + 0.5) * passo;
                    let dy = (f64::from(i / vezes) + 0.5) * passo;
                    let p = volta * Point::new(f64::from(x) + dx, f64::from(y) + dy);
                    if p.x < 0.0 || p.y < 0.0 || p.x >= l || p.y >= a {
                        continue;
                    }
                    let cor = if menor {
                        entre_pontos(lados, p, &ler)
                    } else {
                        ler(p.y as usize * lados.0 as usize + p.x as usize)
                    };
                    for (s, c) in soma.iter_mut().zip(cor) {
                        *s += u32::from(c);
                    }
                    n += 1;
                }
                if n > 0 {
                    let [r, g, b] = soma.map(|s| (s / n) as u8);
                    let i = usize::from(y) * usize::from(largura) + usize::from(x);
                    self.folha.data_mut()[i] = PremulRgba8 { r, g, b, a: 255 };
                }
            }
        }
    }

    fn imagem(&mut self, imagem: &Image<'_, '_>, lugar: Affine) {
        let sobre_branco = |cor: u8, alfa: u8| {
            let (cor, alfa) = (u32::from(cor), u32::from(alfa));
            ((cor * alfa + 255 * (255 - alfa)) / 255) as u8
        };
        match imagem {
            Image::Raster(r) => r.with_rgba(
                |cores, alfa| {
                    let lados = (cores.width(), cores.height());
                    // Transparência de outro tamanho que a imagem não esconde letra: fica de fora.
                    let alfa = alfa.filter(|t| (t.width, t.height) == lados);
                    let opaco = |i: usize| alfa.as_ref().map_or(255, |t| valor(&t.data, i));
                    self.pintar(lados, lugar, |i| {
                        let cor = match &cores {
                            ImageData::Rgb(c) => [0, 1, 2].map(|k| valor(&c.data, i * 3 + k)),
                            ImageData::Luma(c) => [valor(&c.data, i); 3],
                        };
                        cor.map(|c| sobre_branco(c, opaco(i)))
                    });
                },
                None,
            ),
            // Só diz onde vai tinta: preta serve para ler.
            Image::Stencil(e) => e.with_stencil(
                |tinta, _| {
                    let lados = (tinta.width, tinta.height);
                    self.pintar(lados, lugar, |i| [255 - valor(&tinta.data, i); 3]);
                },
                None,
            ),
        }
    }
}

/// A cor no lugar `p` da imagem, misturada a dos quatro pontos em volta.
fn entre_pontos(lados: (u32, u32), p: Point, ler: impl Fn(usize) -> [u8; 3]) -> [u8; 3] {
    let perto = |v: f64, lado: u32| {
        let v = (v - 0.5).clamp(0.0, f64::from(lado - 1));
        let i = v as usize;
        (i, (i + 1).min(lado as usize - 1), v.fract())
    };
    let ((x0, x1, fx), (y0, y1, fy)) = (perto(p.x, lados.0), perto(p.y, lados.1));
    let [a, b, c, d] = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
        .map(|(x, y)| ler(y * lados.0 as usize + x).map(f64::from));
    [0, 1, 2].map(|k| {
        let cima = a[k] * (1.0 - fx) + b[k] * fx;
        let baixo = c[k] * (1.0 - fx) + d[k] * fx;
        (cima * (1.0 - fy) + baixo * fy).round() as u8
    })
}

fn valor(dados: &[u8], i: usize) -> u8 {
    dados.get(i).copied().unwrap_or(255)
}

impl Captura {
    pub(crate) fn new(folha: Rect) -> Self {
        Captura {
            folha,
            aberto: None,
            trechos: Vec::new(),
            figuras: Vec::new(),
            riscos: Vec::new(),
            nitidez: Vec::new(),
            ilegiveis: 0,
            maior_imagem: 0,
            procura: None,
            recortes: Vec::new(),
            tela: None,
        }
    }

    pub(crate) fn procurar(folha: Rect, parte: Rect) -> Self {
        Captura {
            procura: Some(Procura {
                parte,
                achada: None,
                misturada: false,
            }),
            ..Captura::new(folha)
        }
    }

    /// Pinta as imagens da página numa folha à parte; com `escala` 1, a 72 pontos por polegada.
    pub(crate) fn so_imagens(folha: Rect, escala: f64) -> Self {
        let lado = |v: f64| (v * escala).round().clamp(1.0, f64::from(u16::MAX)) as u16;
        let mut branca = Pixmap::new(lado(folha.x1), lado(folha.y1));
        branca.data_mut().fill(PremulRgba8 {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        });
        Captura {
            tela: Some(Tela {
                folha: branca,
                escala,
            }),
            ..Captura::new(folha)
        }
    }

    pub(crate) fn tela(self) -> Option<Pixmap> {
        self.tela.map(|t| t.folha)
    }

    pub(crate) fn achada(self) -> Option<Pixmap> {
        self.procura.filter(|p| !p.misturada)?.achada
    }

    /// Algo desenhado em `r`: se a imagem já veio, está por baixo.
    fn cobrir(&mut self, r: Rect) {
        if let Some(p) = &mut self.procura {
            p.misturada |= p.achada.is_some() && r.overlaps(p.parte);
        }
    }

    /// Uma linha riscada, ou um retângulo pintado tão fino que é uma linha.
    fn guardar_riscos(&mut self, traco: &BezPath, pintado: bool) {
        let mut area: Option<Rect> = None;
        let (mut primeiro, mut atual) = (Point::ZERO, Point::ZERO);
        for e in traco.elements() {
            let de = atual;
            match *e {
                PathEl::MoveTo(p) => {
                    self.risco(area.take());
                    (primeiro, atual) = (p, p);
                }
                PathEl::LineTo(p) => atual = p,
                PathEl::ClosePath => atual = primeiro,
                PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                    atual = p;
                    if !pintado {
                        continue;
                    }
                }
            }
            let lado = Rect::from_points(de, atual);
            if pintado {
                area = Some(area.map_or(lado, |a| a.union(lado)));
            } else {
                self.risco(Some(lado));
            }
        }
        self.risco(area);
    }

    fn risco(&mut self, r: Option<Rect>) {
        let Some(r) = r.map(|r| r.intersect(self.folha)) else {
            return;
        };
        let (menor, maior) = (r.width().min(r.height()), r.width().max(r.height()));
        if (0.0..=RISCO_GROSSO).contains(&menor)
            && maior > 2.0 * RISCO_GROSSO
            && self.riscos.len() < MAX_RISCOS
        {
            self.riscos.push(caixa(r));
        }
    }

    fn guardar_original(&mut self, imagem: &Image<'_, '_>, lugar: Affine, r: Rect) {
        self.cobrir(r);
        let inteira = self.recortes.iter().all(|c| contem(*c, r));
        let Some(p) = &mut self.procura else {
            return;
        };
        let [a, b, c, d, ..] = lugar.as_coeffs();
        let de_pe = a > 0.0 && d > 0.0 && b.abs() < 1e-6 && c.abs() < 1e-6;
        if !inteira || !de_pe || !contem(r, p.parte) || !contem(p.parte, r) {
            return;
        }
        if let Image::Raster(imagem) = imagem {
            p.achada = pontos_da_imagem(imagem);
        }
    }

    pub(crate) fn fim(mut self) -> Pagina {
        self.fechar();
        Pagina {
            largura: self.folha.x1 as f32,
            altura: self.folha.y1 as f32,
            trechos: self.trechos,
            figuras: self.figuras,
            riscos: self.riscos,
            ilegiveis: self.ilegiveis,
        }
    }

    fn fechar(&mut self) {
        let Some(mut a) = self.aberto.take() else {
            return;
        };
        a.trecho.texto.truncate(a.trecho.texto.trim_end().len());
        if a.trecho.texto.is_empty() {
            return;
        }
        a.trecho.letras.truncate(a.trecho.texto.chars().count());
        if a.rumo.x.abs().max(a.rumo.y.abs()) < 0.999 {
            a.trecho.letras.clear();
        }
        let (soma, letras) = a.tracos;
        a.trecho.negrito &= letras == 0 || soma / f64::from(letras) > TRACO_NEGRITO;
        // Da linha de apoio, as letras sobem uns 3/4 do tamanho e descem 1/4.
        let cima = Vec2::new(a.rumo.y, -a.rumo.x) * f64::from(a.trecho.tamanho);
        let cantos = [
            a.inicio + cima * 0.75,
            a.inicio - cima * 0.25,
            a.fim + cima * 0.75,
            a.fim - cima * 0.25,
        ];
        let mut r = Rect::from_points(cantos[0], cantos[1]);
        for c in cantos {
            r = r.union_pt(c);
        }
        a.trecho.caixa = caixa(r);
        a.trecho.base = a.inicio.y as f32;
        // O trecho inteiro escrito de novo quase no mesmo lugar também é negrito falso.
        let folga = a.trecho.tamanho * 0.15;
        let perto = |x: f32, y: f32| (x - y).abs() < folga;
        let de_novo = |t: &Trecho| {
            t.texto == a.trecho.texto
                && perto(t.caixa.x0, a.trecho.caixa.x0)
                && perto(t.base, a.trecho.base)
        };
        if self.trechos.iter().rev().take(200).any(de_novo) {
            return;
        }
        self.trechos.push(a.trecho);
    }

    fn escrever(&mut self, l: Letra) {
        let fora = !self.folha.inflate(2.0, 2.0).contains(l.inicio);
        if fora || l.tamanho <= 0.0 || l.avanco.hypot() == 0.0 && l.texto.trim().is_empty() {
            return;
        }
        let espaco = l.texto.chars().all(char::is_whitespace);
        let rumo = if l.avanco.hypot() > 0.0 {
            l.avanco.normalize()
        } else {
            self.aberto.as_ref().map_or(Vec2::new(1.0, 0.0), |a| a.rumo)
        };
        let fim = l.inicio + l.avanco;
        if let Some(a) = &mut self.aberto {
            let salto = l.inicio - a.fim;
            let adiante = salto.dot(a.rumo);
            let desvio = salto.cross(a.rumo).abs();
            let corpo = f64::from(a.trecho.tamanho).max(l.tamanho);
            let mesma = rumo.dot(a.rumo) > 0.99 && desvio < corpo * 0.4;
            // A mesma letra de novo no mesmo lugar é negrito falso ou sombra.
            let por_cima = (l.inicio - a.ultima).hypot() < corpo * 0.1;
            if mesma && por_cima && a.trecho.texto.ends_with(&l.texto) {
                return;
            }
            if mesma && acento(&mut a.trecho.texto, &l.texto, adiante / corpo) {
                if (fim - a.fim).dot(a.rumo) > 0.0 {
                    a.fim = fim;
                }
                return;
            }
            if mesma && adiante > -corpo * 0.5 && adiante < corpo * 1.5 {
                let vazio = a.trecho.texto.ends_with(' ');
                if (espaco || adiante > l.tamanho * 0.1) && !vazio {
                    let vao = (a.ate(a.fim), a.ate(l.inicio));
                    a.escrever(" ", vao);
                }
                if !espaco {
                    let lugar = (a.ate(l.inicio), a.ate(fim));
                    a.escrever(&l.texto, lugar);
                    a.pesar(&l.peso);
                    a.trecho.tamanho = a.trecho.tamanho.max(l.tamanho as f32);
                    a.fim = fim;
                    a.ultima = l.inicio;
                }
                return;
            }
        }
        self.fechar();
        if espaco {
            return;
        }
        let giro = (rumo.y.atan2(rumo.x) / std::f64::consts::FRAC_PI_2).round() as i32;
        let mut novo = Aberto {
            trecho: Trecho {
                caixa: Caixa::default(),
                base: 0.0,
                texto: String::new(),
                letras: Vec::new(),
                tamanho: l.tamanho as f32,
                negrito: true,
                giro: giro.rem_euclid(4) as u8,
            },
            inicio: l.inicio,
            fim,
            ultima: l.inicio,
            rumo,
            tracos: (0.0, 0),
        };
        novo.escrever(&l.texto, (0.0, l.avanco.hypot() as f32));
        novo.pesar(&l.peso);
        self.aberto = Some(novo);
    }
}

/// O acento desenhado à parte, por cima da letra (LaTeX): vira uma letra só. `adiante` é a
/// distância até o fim do texto, em tamanhos de letra.
fn acento(texto: &mut String, novo: &str, adiante: f64) -> bool {
    let so_um = |s: &str| {
        let mut c = s.chars();
        c.next().filter(|_| c.next().is_none())
    };
    let (Some(ultima), Some(nova)) = (texto.chars().last(), so_um(novo)) else {
        return false;
    };
    let junta = match (combinante(ultima), combinante(nova)) {
        (Some(c), None) if adiante < -0.1 => compose(nova, c),
        (None, Some(c)) if adiante < -0.1 => compose(ultima, c),
        _ => None,
    };
    if let Some(j) = junta {
        texto.pop();
        texto.push(j);
    }
    junta.is_some()
}

fn combinante(c: char) -> Option<char> {
    Some(match c {
        '`' | '\u{2cb}' => '\u{300}',
        '\u{b4}' | '\u{2ca}' => '\u{301}',
        '^' | '\u{2c6}' => '\u{302}',
        '~' | '\u{2dc}' => '\u{303}',
        '\u{a8}' => '\u{308}',
        '\u{2da}' => '\u{30a}',
        '\u{2c7}' => '\u{30c}',
        '\u{b8}' => '\u{327}',
        '\u{300}'..='\u{36f}' => c,
        _ => return None,
    })
}

fn texto_de(g: &Glyph<'_>) -> Option<String> {
    let t = match (g.as_unicode(), g) {
        (Some(BfString::Char(c)), _) => c.to_string(),
        (Some(BfString::String(s)), _) => s,
        // Letra desenhada, sem dizer qual é: o código dela costuma ser o do ASCII.
        (None, Glyph::Type3(t)) => {
            let c = u8::try_from(t.char_code()).ok().map(char::from);
            c.filter(|c| (' '..='~').contains(c))?.to_string()
        }
        (None, Glyph::Outline(_)) => return None,
    };
    // Ligaduras viram as letras delas, e o hífen de quebra vira hífen.
    let mut limpo = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '\u{fb00}' => limpo.push_str("ff"),
            '\u{fb01}' => limpo.push_str("fi"),
            '\u{fb02}' => limpo.push_str("fl"),
            '\u{fb03}' => limpo.push_str("ffi"),
            '\u{fb04}' => limpo.push_str("ffl"),
            '\u{ad}' => limpo.push('-'),
            c if c.is_whitespace() => limpo.push(' '),
            c if c.is_control() => {}
            c => limpo.push(c),
        }
    }
    (!limpo.is_empty()).then_some(limpo)
}

fn peso(g: &OutlineGlyph) -> Peso {
    if let Some(f) = g.font_data() {
        let nome = f.postscript_name.unwrap_or_default().to_lowercase();
        return Peso::Fonte(
            f.weight.is_some_and(|p| p >= 600)
                || ["bold", "cmbx"].iter().any(|n| nome.contains(n))
                || nome.ends_with("-medi"),
        );
    }
    Peso::Traco(traco(&g.outline()))
}

/// A grossura média do traço da letra, em milésimos do tamanho dela: a área dividida por metade
/// do contorno.
fn traco(desenho: &BezPath) -> f64 {
    let contorno = desenho.perimeter(1.0);
    if contorno > 0.0 {
        2.0 * desenho.area().abs() / contorno
    } else {
        0.0
    }
}

fn caixa(r: Rect) -> Caixa {
    Caixa {
        x0: r.x0 as f32,
        y0: r.y0 as f32,
        x1: r.x1 as f32,
        y1: r.y1 as f32,
    }
}

/// Se `fora` contém `dentro`, com folga de um ponto.
fn contem(fora: Rect, dentro: Rect) -> bool {
    fora.inflate(1.0, 1.0).union(dentro) == fora.inflate(1.0, 1.0)
}

/// A imagem como está guardada no PDF, quando não tem transparência (com ela, vale o
/// desenho da página).
fn pontos_da_imagem(imagem: &RasterImage<'_>) -> Option<Pixmap> {
    let mut folha = None;
    imagem.with_rgba(
        |cores, alfa| {
            let lados = (cores.width().try_into(), cores.height().try_into());
            let (Ok(l), Ok(a)) = lados else {
                return;
            };
            if alfa.is_some() {
                return;
            }
            let ponto = |[r, g, b]: [u8; 3]| PremulRgba8 { r, g, b, a: 255 };
            let pontos: Vec<_> = match &cores {
                ImageData::Rgb(c) => c
                    .data
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| ponto([c[0], c[1], c[2]]))
                    .collect(),
                ImageData::Luma(c) => c.data.iter().map(|c| ponto([*c; 3])).collect(),
            };
            let mut nova = Pixmap::new(l, a);
            if nova.data().len() == pontos.len() {
                nova.data_mut().copy_from_slice(&pontos);
                folha = Some(nova);
            }
        },
        None,
    );
    folha
}

/// O pedaço da folha desenhada que mostra a figura.
pub(crate) fn recortar(folha: &Pixmap, c: Caixa, escala: f32) -> Option<Pixmap> {
    let ate = |v: f32, max: u16| (v * escala).round().clamp(0.0, f32::from(max)) as u16;
    let (x0, x1) = (ate(c.x0, folha.width()), ate(c.x1, folha.width()));
    let (y0, y1) = (ate(c.y0, folha.height()), ate(c.y1, folha.height()));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut parte = Pixmap::new(x1 - x0, y1 - y0);
    let (de, para) = (usize::from(folha.width()), usize::from(x1 - x0));
    let linhas = folha
        .data()
        .chunks_exact(de)
        .skip(usize::from(y0))
        .take(usize::from(y1 - y0));
    for (destino, origem) in parte.data_mut().chunks_exact_mut(para).zip(linhas) {
        destino.copy_from_slice(&origem[usize::from(x0)..usize::from(x1)]);
    }
    Some(parte)
}

impl<'a> Device<'a> for Captura {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for g in run.glyphs() {
            let Some(texto) = texto_de(g) else {
                self.ilegiveis += 1;
                continue;
            };
            let largura = match &**g {
                Glyph::Outline(o) => o.advance_width(),
                Glyph::Type3(t) => t.advance_width(),
            };
            let lugar: Affine = props.transform * g.transform();
            let inicio = lugar * Point::ZERO;
            self.cobrir(Rect::from_center_size(inicio, (1.0, 1.0)));
            self.escrever(Letra {
                texto,
                inicio,
                avanco: lugar * Point::new(f64::from(largura.unwrap_or(500.0)), 0.0) - inicio,
                tamanho: (lugar * Point::new(0.0, 1000.0) - inicio).hypot(),
                peso: match &**g {
                    Glyph::Outline(o) => peso(o),
                    Glyph::Type3(_) => Peso::Fonte(false),
                },
            });
        }
    }

    fn draw_image(&mut self, imagem: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let pontos = u64::from(imagem.width()) * u64::from(imagem.height());
        self.maior_imagem = self.maior_imagem.max(pontos);
        let area = Rect::new(
            0.0,
            0.0,
            f64::from(imagem.width()),
            f64::from(imagem.height()),
        );
        let inteira = (props.transform * area.to_path(0.1)).bounding_box();
        let r = inteira.intersect(self.folha);
        if r.width() > 0.0 && r.height() > 0.0 {
            let nitidez = (pontos as f64 / inteira.area()).sqrt() as f32;
            self.nitidez.push((caixa(r), nitidez));
            self.figuras.push(caixa(r));
            self.guardar_original(&imagem, props.transform, inteira);
            if let Some(t) = &mut self.tela {
                t.imagem(&imagem, props.transform);
            }
        }
    }

    fn draw_path(&mut self, traco: &BezPath, props: DrawProps<'a>, modo: &DrawMode) {
        let traco = props.transform * traco.clone();
        self.cobrir(traco.bounding_box());
        self.guardar_riscos(&traco, matches!(modo, DrawMode::Fill(_)));
    }

    fn push_clip_path(&mut self, recorte: &ClipPath) {
        self.recortes.push(recorte.path.bounding_box());
    }

    fn push_transparency_group(
        &mut self,
        opacidade: f32,
        mascara: Option<SoftMask<'a>>,
        mistura: BlendMode,
        _: bool,
        _: bool,
    ) {
        let muda = opacidade < 1.0 || mascara.is_some() || mistura != BlendMode::Normal;
        // Transparência ou máscara mudam o que a página mostra: nenhuma imagem dali serve.
        self.recortes
            .push(if muda { Rect::ZERO } else { self.folha });
    }

    fn pop_clip(&mut self) {
        self.recortes.pop();
    }

    fn pop_transparency_group(&mut self) {
        self.recortes.pop();
    }
}
