//! Lê um SVG escrito à mão num modelo simples: caixas, textos e setas, já no sistema de
//! coordenadas do desenho. O que não dá para ler com certeza vai para `nao_conferido`.

use std::collections::{BTreeSet, HashMap};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

pub const TAMANHO_MAXIMO: usize = 2 * 1024 * 1024;
/// Tamanho de letra de um navegador quando o SVG não diz.
const LETRA_PADRAO: f64 = 16.0;

type Ponto = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caixa {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Caixa {
    pub fn largura(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn altura(&self) -> f64 {
        self.y1 - self.y0
    }

    pub fn meio(&self) -> Ponto {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }

    pub fn tem(&self, (x, y): Ponto) -> bool {
        self.x0 <= x && x <= self.x1 && self.y0 <= y && y <= self.y1
    }

    /// `outra` cabe aqui dentro, com meia unidade de folga.
    pub fn contem(&self, outra: &Caixa) -> bool {
        self.sobra(outra) <= 0.5
    }

    /// Quanto `outra` passa da borda, no lado em que mais passa (negativo: está dentro).
    pub fn sobra(&self, outra: &Caixa) -> f64 {
        (self.x0 - outra.x0)
            .max(self.y0 - outra.y0)
            .max(outra.x1 - self.x1)
            .max(outra.y1 - self.y1)
    }

    /// Largura e altura do pedaço em comum (negativas quando não se cruzam).
    pub fn cruzamento(&self, outra: &Caixa) -> (f64, f64) {
        (
            self.x1.min(outra.x1) - self.x0.max(outra.x0),
            self.y1.min(outra.y1) - self.y0.max(outra.y0),
        )
    }

    /// Distância do ponto até a borda, por dentro ou por fora.
    pub fn distancia(&self, (x, y): Ponto) -> f64 {
        if self.tem((x, y)) {
            return (x - self.x0)
                .min(self.x1 - x)
                .min(y - self.y0)
                .min(self.y1 - y);
        }
        let dx = (self.x0 - x).max(x - self.x1).max(0.0);
        let dy = (self.y0 - y).max(y - self.y1).max(0.0);
        dx.hypot(dy)
    }

    fn em_volta(pontos: &[Ponto]) -> Option<Self> {
        let (&(x, y), resto) = pontos.split_first()?;
        let inicio = Caixa {
            x0: x,
            y0: y,
            x1: x,
            y1: y,
        };
        Some(resto.iter().fold(inicio, |c, &(x, y)| Caixa {
            x0: c.x0.min(x),
            y0: c.y0.min(y),
            x1: c.x1.max(x),
            y1: c.y1.max(y),
        }))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Forma {
    pub caixa: Caixa,
    /// Moldura de um grupo (tracejada ou sem preenchimento): outras formas podem cruzá-la.
    pub grupo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ancora {
    Inicio,
    Meio,
    Fim,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Texto {
    pub conteudo: String,
    pub x: f64,
    /// A linha de base das letras.
    pub y: f64,
    pub tamanho: f64,
    pub ancora: Ancora,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Seta {
    pub inicio: Ponto,
    pub fim: Ponto,
    pub marca_inicio: Option<String>,
    pub marca_fim: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Desenho {
    pub area: Option<Caixa>,
    /// A largura em pixels com que o desenho aparece, quando o SVG diz.
    pub largura_mostrada: Option<f64>,
    pub formas: Vec<Forma>,
    pub textos: Vec<Texto>,
    pub setas: Vec<Seta>,
    pub marcadores: BTreeSet<String>,
    pub nao_conferido: Vec<String>,
}

/// O que um elemento herda de quem está em volta.
#[derive(Clone)]
struct Contexto {
    dx: f64,
    dy: f64,
    escala: f64,
    letra: f64,
    ancora: Ancora,
    /// Fora do desenho: definições, escondidos e o que não dá para ler.
    ignorar: bool,
}

impl Contexto {
    fn ponto(&self, (x, y): Ponto) -> Ponto {
        (self.dx + x * self.escala, self.dy + y * self.escala)
    }
}

/// Atributos com os do `style="..."` por cima.
struct Atributos(HashMap<String, String>);

impl Atributos {
    fn de(e: &BytesStart) -> Self {
        let mut mapa = HashMap::new();
        for a in e.attributes().flatten() {
            let nome = String::from_utf8_lossy(a.key.local_name().as_ref()).into_owned();
            let bruto = String::from_utf8_lossy(&a.value).into_owned();
            let valor = quick_xml::escape::unescape(&bruto)
                .map(|v| v.into_owned())
                .unwrap_or(bruto);
            mapa.insert(nome, valor);
        }
        let estilo = mapa.remove("style").unwrap_or_default();
        for (nome, valor) in estilo.split(';').filter_map(|p| p.split_once(':')) {
            mapa.insert(nome.trim().into(), valor.trim().into());
        }
        Self(mapa)
    }

    fn texto(&self, nome: &str) -> Option<&str> {
        self.0.get(nome).map(String::as_str)
    }

    /// Número em unidades do desenho ou px; `%`, `em` e outras medidas não contam.
    fn numero(&self, nome: &str) -> Option<f64> {
        let t = self.texto(nome)?.trim();
        finito(t.strip_suffix("px").unwrap_or(t).trim())
    }

    fn ponto(&self, x: &str, y: &str) -> Ponto {
        (self.numero(x).unwrap_or(0.0), self.numero(y).unwrap_or(0.0))
    }

    fn marca(&self, nome: &str) -> Option<String> {
        let dentro = self.texto(nome)?.trim().strip_prefix("url(")?;
        let id = dentro.strip_suffix(')')?.trim_matches(['"', '\'', ' ']);
        id.strip_prefix('#').map(str::to_string)
    }
}

fn finito(t: &str) -> Option<f64> {
    t.parse().ok().filter(|v: &f64| v.is_finite())
}

/// Os números de uma lista SVG: "1,2", "1 -2" e "1-2" dão dois números.
fn numeros(t: &str) -> Vec<f64> {
    let mut partes = vec![String::new()];
    let mut anterior = ' ';
    for c in t.chars() {
        let sinal_novo = matches!(c, '-' | '+') && !matches!(anterior, 'e' | 'E');
        let ponto_novo = c == '.' && partes.last().is_some_and(|p| p.contains('.'));
        if c.is_whitespace() || c == ',' || sinal_novo || ponto_novo {
            partes.push(String::new());
        }
        if !c.is_whitespace() && c != ',' {
            if let Some(p) = partes.last_mut() {
                p.push(c);
            }
        }
        anterior = c;
    }
    partes.iter().filter_map(|p| finito(p)).collect()
}

fn pontos(t: &str) -> Vec<Ponto> {
    numeros(t)
        .chunks_exact(2)
        .filter_map(|p| Some((*p.first()?, *p.get(1)?)))
        .collect()
}

/// Aplica `translate` e `scale` (igual nos dois eixos); `None` para qualquer outro.
fn transformar(ctx: &Contexto, t: &str) -> Option<Contexto> {
    let mut novo = ctx.clone();
    for parte in t.split(')').map(|p| p.trim_matches([' ', ',', '\n', '\t'])) {
        if parte.is_empty() {
            continue;
        }
        let (nome, valores) = parte.split_once('(')?;
        let v = numeros(valores);
        match (nome.trim(), v.as_slice()) {
            ("translate", [x]) => (novo.dx, novo.dy) = novo.ponto((*x, 0.0)),
            ("translate", [x, y]) => (novo.dx, novo.dy) = novo.ponto((*x, *y)),
            ("scale", [e]) => novo.escala *= e,
            ("scale", [x, y]) if x == y => novo.escala *= x,
            _ => return None,
        }
    }
    (novo.escala > 0.0).then_some(novo)
}

/// Onde um `path` começa e acaba. `None` se tiver comando que não conhecemos.
fn pontas_do_path(d: &str) -> Option<(Ponto, Ponto)> {
    let mut inicio = None;
    let mut subcaminho = (0.0, 0.0);
    let mut atual = (0.0, 0.0);
    let mut resto = d.trim_start();
    while let Some(comando) = resto.chars().next() {
        if !comando.is_ascii_alphabetic() {
            return None;
        }
        let corpo = resto.get(1..)?;
        let fim = corpo
            .find(|c: char| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E'))
            .unwrap_or(corpo.len());
        let (valores, proximo) = corpo.split_at(fim);
        resto = proximo;
        let por_vez = match comando.to_ascii_uppercase() {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'S' | 'Q' => 4,
            'C' => 6,
            'A' => 7,
            'Z' => {
                atual = subcaminho;
                continue;
            }
            _ => return None,
        };
        let base = |v: f64| {
            if comando.is_ascii_lowercase() {
                v
            } else {
                0.0
            }
        };
        for (i, v) in numeros(valores).chunks_exact(por_vez).enumerate() {
            let ultimo = *v.last()?;
            atual = match comando.to_ascii_uppercase() {
                'H' => (base(atual.0) + ultimo, atual.1),
                'V' => (atual.0, base(atual.1) + ultimo),
                _ => (
                    base(atual.0) + v.get(por_vez.checked_sub(2)?)?,
                    base(atual.1) + ultimo,
                ),
            };
            if i == 0 && comando.eq_ignore_ascii_case(&'m') {
                subcaminho = atual;
                inicio = inicio.or(Some(atual));
            }
        }
    }
    Some((inicio?, atual))
}

struct Leitor {
    desenho: Desenho,
    pilha: Vec<Contexto>,
    texto: Option<Texto>,
}

pub fn ler(fonte: &str) -> Result<Desenho, String> {
    if fonte.len() > TAMANHO_MAXIMO {
        return Err("o SVG passa de 2 MB".into());
    }
    let mut leitor = Leitor {
        desenho: Desenho::default(),
        pilha: Vec::new(),
        texto: None,
    };
    let mut xml = Reader::from_str(fonte);
    let mut viu_svg = false;
    loop {
        match xml.read_event().map_err(|e| format!("SVG inválido: {e}"))? {
            Event::Start(e) => {
                viu_svg |= leitor.abrir(&e, viu_svg)?;
            }
            Event::Empty(e) => {
                viu_svg |= leitor.abrir(&e, viu_svg)?;
                leitor.fechar(e.local_name().as_ref());
            }
            Event::End(e) => leitor.fechar(e.local_name().as_ref()),
            Event::Text(t) => leitor.escrever(&String::from_utf8_lossy(&t)),
            Event::CData(t) => leitor.escrever(&String::from_utf8_lossy(&t)),
            // Uma entidade (`&amp;`, `&#233;`) ocupa uma letra.
            Event::GeneralRef(_) => leitor.escrever("&"),
            Event::Eof => break,
            _ => {}
        }
    }
    if !viu_svg {
        return Err("o arquivo não tem um elemento <svg>".into());
    }
    if !leitor.pilha.is_empty() {
        return Err("SVG inválido: falta fechar um elemento".into());
    }
    Ok(leitor.desenho)
}

impl Leitor {
    /// Entra num elemento; `true` se ele é o `<svg>` de fora.
    fn abrir(&mut self, e: &BytesStart, dentro: bool) -> Result<bool, String> {
        let nome = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
        let a = Atributos::de(e);
        if !dentro {
            if nome != "svg" {
                return Err(format!("esperava <svg> e veio <{nome}>"));
            }
            self.ler_raiz(&a);
        }
        let ctx = self.contexto(&nome, &a);
        if nome == "marker" {
            if let Some(id) = a.texto("id") {
                self.desenho.marcadores.insert(id.into());
            }
        }
        if !ctx.ignorar {
            self.ler_elemento(&nome, &a, &ctx);
        }
        self.pilha.push(ctx);
        Ok(!dentro)
    }

    fn fechar(&mut self, nome: &[u8]) {
        self.pilha.pop();
        if nome == b"text" {
            self.guardar_texto();
        }
    }

    fn escrever(&mut self, t: &str) {
        if let Some(texto) = &mut self.texto {
            texto.conteudo.push_str(t);
        }
    }

    fn ler_raiz(&mut self, a: &Atributos) {
        let tamanho = a.numero("width").zip(a.numero("height"));
        let vista = a.texto("viewBox").map(numeros).unwrap_or_default();
        let (x, y, largura, altura) = match (vista.as_slice(), tamanho) {
            (&[x, y, l, h], _) => (x, y, l, h),
            (_, Some((l, h))) => (0.0, 0.0, l, h),
            _ => return,
        };
        // Área vazia ou ao contrário não serve de medida: fica "sem área".
        if largura <= 0.0 || altura <= 0.0 {
            return;
        }
        self.desenho.largura_mostrada = a.numero("width");
        self.desenho.area = Some(Caixa {
            x0: x,
            y0: y,
            x1: x + largura,
            y1: y + altura,
        });
    }

    fn contexto(&mut self, nome: &str, a: &Atributos) -> Contexto {
        let mut ctx = self.pilha.last().cloned().unwrap_or(Contexto {
            dx: 0.0,
            dy: 0.0,
            escala: 1.0,
            letra: LETRA_PADRAO,
            ancora: Ancora::Inicio,
            ignorar: false,
        });
        if matches!(
            nome,
            "defs"
                | "marker"
                | "pattern"
                | "clipPath"
                | "mask"
                | "symbol"
                | "style"
                | "title"
                | "desc"
        ) || a.texto("display") == Some("none")
            || a.texto("visibility") == Some("hidden")
        {
            ctx.ignorar = true;
        }
        if ctx.ignorar {
            return ctx;
        }
        if let Some(t) = a.texto("transform") {
            match transformar(&ctx, t) {
                Some(novo) => ctx = novo,
                None => {
                    ctx.ignorar = true;
                    self.desenho
                        .nao_conferido
                        .push(format!("<{nome}> com transform \"{t}\""));
                }
            }
        }
        if let Some(l) = a.numero("font-size") {
            ctx.letra = l;
        }
        match a.texto("text-anchor") {
            Some("start") => ctx.ancora = Ancora::Inicio,
            Some("middle") => ctx.ancora = Ancora::Meio,
            Some("end") => ctx.ancora = Ancora::Fim,
            _ => {}
        }
        ctx
    }

    fn ler_elemento(&mut self, nome: &str, a: &Atributos, ctx: &Contexto) {
        match nome {
            "rect" => {
                let (x, y) = a.ponto("x", "y");
                let (l, h) = a.ponto("width", "height");
                if l > 0.0 && h > 0.0 {
                    self.guardar_forma(&[(x, y), (x + l, y + h)], a, ctx);
                }
            }
            "circle" | "ellipse" => {
                let (x, y) = a.ponto("cx", "cy");
                let (rx, ry) = match a.numero("r") {
                    Some(r) => (r, r),
                    None => a.ponto("rx", "ry"),
                };
                self.guardar_forma(&[(x - rx, y - ry), (x + rx, y + ry)], a, ctx);
            }
            "polygon" => {
                self.guardar_forma(&pontos(a.texto("points").unwrap_or_default()), a, ctx);
            }
            "text" | "tspan" => self.ler_texto(nome, a, ctx),
            "line" => {
                self.guardar_seta(Some((a.ponto("x1", "y1"), a.ponto("x2", "y2"))), a, ctx);
            }
            "polyline" => {
                let p = pontos(a.texto("points").unwrap_or_default());
                self.guardar_seta(p.first().copied().zip(p.last().copied()), a, ctx);
            }
            "path" => {
                self.guardar_seta(pontas_do_path(a.texto("d").unwrap_or_default()), a, ctx);
            }
            _ => {}
        }
    }

    fn guardar_forma(&mut self, pontos: &[Ponto], a: &Atributos, ctx: &Contexto) {
        let pontos: Vec<Ponto> = pontos.iter().map(|p| ctx.ponto(*p)).collect();
        let Some(caixa) = Caixa::em_volta(&pontos) else {
            return;
        };
        // O retângulo do tamanho do desenho é o fundo.
        if self.desenho.area.is_some_and(|area| caixa.contem(&area)) {
            return;
        }
        let tracejada = a.texto("stroke-dasharray").is_some_and(|t| t != "none");
        self.desenho.formas.push(Forma {
            caixa,
            grupo: tracejada || a.texto("fill") == Some("none"),
        });
    }

    fn guardar_seta(&mut self, pontas: Option<(Ponto, Ponto)>, a: &Atributos, ctx: &Contexto) {
        let (marca_inicio, marca_fim) = (a.marca("marker-start"), a.marca("marker-end"));
        if marca_inicio.is_none() && marca_fim.is_none() {
            return;
        }
        match pontas {
            Some((inicio, fim)) => self.desenho.setas.push(Seta {
                inicio: ctx.ponto(inicio),
                fim: ctx.ponto(fim),
                marca_inicio,
                marca_fim,
            }),
            None => self
                .desenho
                .nao_conferido
                .push("uma seta com traçado que não sei ler".into()),
        }
    }

    /// Um `<tspan>` com posição própria começa outra linha.
    fn ler_texto(&mut self, nome: &str, a: &Atributos, ctx: &Contexto) {
        let (mut x, mut y) = ctx.ponto(a.ponto("x", "y"));
        if nome == "tspan" {
            let dy = a.numero("dy").unwrap_or(0.0) * ctx.escala;
            if a.texto("x").is_none() && a.texto("y").is_none() && dy == 0.0 {
                return;
            }
            if let Some(anterior) = &self.texto {
                x = if a.texto("x").is_some() {
                    x
                } else {
                    anterior.x
                };
                y = if a.texto("y").is_some() {
                    y
                } else {
                    anterior.y
                } + dy;
            }
            self.guardar_texto();
        }
        self.texto = Some(Texto {
            conteudo: String::new(),
            x,
            y,
            tamanho: ctx.letra * ctx.escala,
            ancora: ctx.ancora,
        });
    }

    fn guardar_texto(&mut self) {
        let Some(mut t) = self.texto.take() else {
            return;
        };
        t.conteudo = t.conteudo.split_whitespace().collect::<Vec<_>>().join(" ");
        if !t.conteudo.is_empty() {
            self.desenho.textos.push(t);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numeros_colados_e_pontas_do_path() {
        assert_eq!(numeros("1-2,3.5.5 1e-2"), [1.0, -2.0, 3.5, 0.5, 0.01]);
        assert_eq!(numeros("nan 1 inf"), [1.0], "só número de verdade");
        let ao_contrario = ler(r#"<svg viewBox="0 0 -100 100"></svg>"#).unwrap();
        assert!(ao_contrario.area.is_none());
        assert_eq!(
            pontas_do_path("M10 10 h20 v-5 c1 1 2 2 10,0 L 50 60"),
            Some(((10.0, 10.0), (50.0, 60.0)))
        );
        assert_eq!(
            pontas_do_path("m5 5 l10 0 0 10 z"),
            Some(((5.0, 5.0), (5.0, 5.0)))
        );
        assert_eq!(pontas_do_path("M1 1 X3"), None);
    }

    #[test]
    fn grupo_deslocado_linhas_e_entidades() {
        let d = ler(r##"<svg viewBox="0 0 200 100"><g transform="translate(10,20) scale(2)" font-size="8">
            <rect x="1" y="1" width="30" height="10"/>
            <text x="5" y="6">Um &amp; <tspan font-weight="bold">dois</tspan><tspan x="5" dy="9">três</tspan></text>
        </g><g transform="rotate(5)"><rect width="9" height="9"/></g></svg>"##)
        .unwrap();
        let c = d.formas[0].caixa;
        assert_eq!((c.x0, c.y0, c.x1, c.y1), (12.0, 22.0, 72.0, 42.0));
        assert_eq!(d.formas.len(), 1);
        assert_eq!(d.textos[0].conteudo, "Um & dois");
        assert_eq!((d.textos[0].tamanho, d.textos[0].y), (16.0, 32.0));
        assert_eq!(
            (d.textos[1].conteudo.as_str(), d.textos[1].y),
            ("três", 50.0)
        );
        assert_eq!(d.nao_conferido.len(), 1);
    }

    #[test]
    fn arquivo_quebrado_e_erro() {
        for ruim in ["", "<html/>", "<svg><g></svg>", "<svg><g>"] {
            assert!(ler(ruim).is_err(), "{ruim}");
        }
    }
}
