//! Apresentações sem o PowerPoint (F94.4): monta o .pptx a partir de uma lista de slides, desenha
//! cada um e aponta o texto que não coube. Também abre .pptx e .ppt, para desenhar ou para passar
//! o antigo para .pptx (F94.5).

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use deckcraft_engine::Session;
use deckcraft_fonts::FontDb;
use deckcraft_model::{resolve, resolve::Ctx, walk, Presentation, Shape, ShapeId, ShapeKind};
use serde::Deserialize;
use serde_json::{json, Value};

type Falha = (String, String);

/// O espaço abaixo do título, em pontos, num slide de 960 × 540.
const CORPO: [f64; 4] = [60.0, 144.0, 840.0, 343.0];
/// A metade da direita, quando há texto na esquerda.
const METADE: [f64; 4] = [490.0, 144.0, 410.0, 343.0];
/// Em pontos: sobra menor que isto não se vê.
const TOLERANCIA: f64 = 2.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entrada {
    /// Uma apresentação pronta (.pptx ou .ppt); sem ela, a de `slides`.
    arquivo_b64: Option<String>,
    #[serde(default)]
    slides: Vec<Slide>,
    #[serde(default)]
    titulo: String,
    tema: Option<String>,
    /// Família usada em tudo; precisa existir no computador de quem abre.
    fonte: Option<String>,
    #[serde(default)]
    fontes_b64: Vec<String>,
    /// Pontos de imagem por 1/72 de polegada; sem ela, nenhum slide é desenhado.
    escala: Option<f64>,
    /// Devolve o .pptx.
    #[serde(default)]
    pptx: bool,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Slide {
    tipo: Tipo,
    titulo: String,
    /// Uma linha por tópico; tabulação no começo faz subtópico.
    texto: String,
    /// A coluna da direita.
    texto2: String,
    notas: String,
    tabela: Vec<Vec<String>>,
    grafico: Option<Grafico>,
    imagem: Option<Imagem>,
}

#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Tipo {
    Capa,
    Secao,
    #[default]
    Conteudo,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Grafico {
    tipo: TipoGrafico,
    #[serde(default)]
    titulo: String,
    categorias: Vec<String>,
    series: Vec<Serie>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TipoGrafico {
    Colunas,
    Barras,
    Linhas,
    Pizza,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Serie {
    nome: String,
    valores: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Imagem {
    b64: String,
    /// O que a imagem mostra, para quem não a vê.
    descricao: String,
}

fn falha(tipo: &str, mensagem: impl ToString) -> Falha {
    (tipo.into(), mensagem.to_string())
}

fn bytes(b64: &str) -> Result<Vec<u8>, Falha> {
    B64.decode(b64).map_err(|e| falha("ValueError", e))
}

struct Mesa(Session);

impl Mesa {
    fn mandar(&mut self, comando: &str, p: Value) -> Result<Value, Falha> {
        self.0
            .execute(comando, &p)
            .map_err(|e| falha("SlidesError", e))
    }

    fn doc(&self) -> Result<&Presentation, Falha> {
        let d = self.0.doc().map_err(|e| falha("SlidesError", e))?;
        Ok(&d.doc)
    }
}

pub fn chamar(entrada: &str) -> Result<String, Falha> {
    let e: Entrada = serde_json::from_str(entrada).map_err(|e| falha("ValueError", e))?;
    for f in &e.fontes_b64 {
        FontDb::global().add_font(bytes(f)?);
    }
    let mut mesa = Mesa(Session::new());
    let mut saida = json!({});
    match &e.arquivo_b64 {
        Some(a) => {
            let nome = if bytes(a)?.starts_with(b"PK") { "a.pptx" } else { "a.ppt" };
            let r = mesa.mandar("file.openBytes", json!({"name": nome, "data": a}))?;
            saida["perdidos"] = json!([r["lostSlides"], r["damagedMedia"], r["importWarnings"]]);
        }
        None => montar(&mut mesa, &e)?,
    }
    let doc = mesa.doc()?;
    saida["fontes_faltando"] = json!(deckcraft_engine::fonts::missing_fonts(doc));
    saida["avisos"] = json!(nao_couberam(doc));
    saida["slides"] = json!(doc.slides.len());
    if let Some(escala) = e.escala {
        let quantos = doc.slides.len();
        let mut imagens = Vec::with_capacity(quantos);
        for i in 0..quantos {
            let r = mesa.mandar("file.render", json!({"slide": i, "scale": escala}))?;
            imagens.push(r["png"].clone());
        }
        saida["imagens"] = json!(imagens);
    }
    if e.pptx {
        saida["pptx_b64"] = mesa.mandar("file.saveBytes", json!({"format": "pptx"}))?["data"].take();
    }
    Ok(saida.to_string())
}

fn montar(mesa: &mut Mesa, e: &Entrada) -> Result<(), Falha> {
    if e.slides.is_empty() {
        return Err(falha("ValueError", "a apresentação precisa de ao menos um slide"));
    }
    let mut nova = json!({"blank": true});
    if let Some(t) = &e.tema {
        nova["theme"] = json!(t);
    }
    mesa.mandar("file.new", nova)?;
    if let Some(f) = &e.fonte {
        mesa.mandar("design.fonts", json!({"major": f, "minor": f}))?;
    }
    let sobra = mesa.doc()?.slides.len();
    for (i, s) in e.slides.iter().enumerate() {
        slide(mesa, s).map_err(|(t, m)| (t, format!("slide {}: {m}", i + 1)))?;
    }
    for _ in 0..sobra {
        mesa.mandar("slide.delete", json!({"index": 0}))?;
    }
    mesa.mandar("file.properties", json!({"title": e.titulo}))?;
    Ok(())
}

fn slide(mesa: &mut Mesa, s: &Slide) -> Result<(), Falha> {
    let objetos = usize::from(!s.tabela.is_empty())
        + usize::from(s.grafico.is_some())
        + usize::from(s.imagem.is_some());
    let com_texto = !s.texto.is_empty();
    let leiaute = match s.tipo {
        _ if objetos > 1 => {
            return Err(falha("ValueError", "use só uma tabela, um gráfico ou uma imagem"))
        }
        Tipo::Capa | Tipo::Secao if objetos > 0 || !s.texto2.is_empty() => {
            return Err(falha("ValueError", "capa e seção só têm título e texto"))
        }
        _ if objetos > 0 && !s.texto2.is_empty() => {
            return Err(falha("ValueError", "texto2 não cabe com tabela, gráfico ou imagem"))
        }
        Tipo::Capa => "title",
        Tipo::Secao => "sectionHeader",
        _ if !s.texto2.is_empty() || (objetos > 0 && com_texto) => "twoContent",
        _ if objetos > 0 => "titleOnly",
        _ => "titleAndContent",
    };
    let fim = mesa.doc()?.slides.len();
    mesa.mandar("slide.new", json!({"layout": leiaute, "at": fim}))?;
    // As caixas vêm na ordem do leiaute: título, texto, segunda coluna.
    let caixas = caixas_de_texto(mesa.doc()?, fim);
    let textos = [&s.titulo, &s.texto, &s.texto2];
    let mut vazias = Vec::new();
    for (i, id) in caixas.iter().enumerate() {
        match textos.get(i).filter(|t| !t.trim().is_empty()) {
            Some(t) => {
                mesa.mandar("text.set", json!({"slide": fim, "id": id, "text": "", "outline": true}))?;
                mesa.mandar("text.set", json!({"slide": fim, "id": id, "text": t, "outline": true}))?;
            }
            None => vazias.push(*id),
        }
    }
    // Caixa sem texto aparece na edição como "clique para adicionar".
    if !vazias.is_empty() {
        mesa.mandar("edit.delete", json!({"ids": vazias}))?;
    }
    let lugar = if com_texto { METADE } else { CORPO };
    if let Some(g) = &s.grafico {
        grafico(mesa, g, lugar)?;
    }
    if !s.tabela.is_empty() {
        tabela(mesa, &s.tabela, lugar)?;
    }
    if let Some(i) = &s.imagem {
        imagem(mesa, i, lugar)?;
    }
    if !s.notas.is_empty() {
        mesa.mandar("slide.notes", json!({"index": fim, "text": s.notas}))?;
    }
    Ok(())
}

fn caixas_de_texto(doc: &Presentation, slide: usize) -> Vec<ShapeId> {
    let formas = doc.slides.get(slide).map(|s| s.shapes.as_slice());
    let formas = formas.unwrap_or_default().iter();
    formas.filter(|f| f.ph.is_some()).map(|f| f.id).collect()
}

fn id_de(r: &Value) -> Result<Value, Falha> {
    match &r["id"] {
        Value::Null => Err(falha("SlidesError", "a peça não disse o que criou")),
        id => Ok(id.clone()),
    }
}

fn grafico(mesa: &mut Mesa, g: &Grafico, lugar: [f64; 4]) -> Result<(), Falha> {
    let certas = |s: &Serie| s.valores.len() == g.categorias.len();
    if g.series.is_empty() || !g.series.iter().all(certas) {
        return Err(falha("ValueError", "cada série precisa de um valor por categoria"));
    }
    let tipo = match g.tipo {
        TipoGrafico::Colunas => "column",
        TipoGrafico::Barras => "bar",
        TipoGrafico::Linhas => "line",
        TipoGrafico::Pizza => "pie",
    };
    let series: Vec<_> = g
        .series
        .iter()
        .map(|s| json!({"name": s.nome, "values": s.valores}))
        .collect();
    let r = mesa.mandar(
        "insert.chart",
        json!({"type": tipo, "rect": lugar, "categories": g.categorias, "series": series}),
    )?;
    let titulo = Some(&g.titulo).filter(|t| !t.is_empty());
    let legenda = (g.series.len() > 1 || tipo == "pie").then_some("b");
    mesa.mandar(
        "chart.options",
        json!({"id": id_de(&r)?, "title": titulo, "legend": legenda, "dataLabels": true}),
    )?;
    Ok(())
}

fn tabela(mesa: &mut Mesa, linhas: &[Vec<String>], [x, y, l, _]: [f64; 4]) -> Result<(), Falha> {
    let colunas = linhas.iter().map(Vec::len).max().unwrap_or(0);
    if colunas == 0 || colunas > 12 || linhas.len() > 40 {
        return Err(falha("ValueError", "a tabela vai até 12 colunas e 40 linhas"));
    }
    let altura = 28.0 * linhas.len() as f64;
    let r = mesa.mandar(
        "insert.table",
        json!({"rows": linhas.len(), "cols": colunas, "rect": [x, y, l, altura]}),
    )?;
    let id = id_de(&r)?;
    for (i, linha) in linhas.iter().enumerate() {
        for (j, texto) in linha.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
            mesa.mandar("text.set", json!({"id": id, "cell": [i, j], "text": texto}))?;
        }
    }
    mesa.mandar("edit.select", json!({"ids": [id]}))?;
    mesa.mandar("format.size", json!({"size": 14}))?;
    Ok(())
}

fn imagem(mesa: &mut Mesa, i: &Imagem, [x, y, l, a]: [f64; 4]) -> Result<(), Falha> {
    let r = mesa.mandar("insert.picture", json!({"data": i.b64, "name": "imagem"}))?;
    let id = id_de(&r)?;
    let medida = {
        let doc = mesa.doc()?;
        let ultima = doc.slides.last().and_then(|s| s.shapes.last());
        ultima.and_then(|f| f.xfrm).map(|x| (x.w, x.h))
    };
    let (largura, altura) = medida.unwrap_or((l, a));
    let vezes = (l / largura.max(1.0)).min(a / altura.max(1.0));
    let (largura, altura) = (largura * vezes, altura * vezes);
    mesa.mandar(
        "shape.setBounds",
        json!({"id": id, "x": x + (l - largura) / 2.0, "y": y + (a - altura) / 2.0,
            "w": largura, "h": altura}),
    )?;
    mesa.mandar("shape.altText", json!({"text": i.descricao, "ids": [id]}))?;
    Ok(())
}

/// Texto maior que a caixa e tabela que passa do fim do slide.
fn nao_couberam(doc: &Presentation) -> Vec<Value> {
    let mut avisos = Vec::new();
    for (i, slide) in doc.slides.iter().enumerate() {
        let Some(ctx) = Ctx::for_slide(doc, slide) else {
            continue;
        };
        walk(&slide.shapes, &mut |forma, nivel| {
            let caixa = resolve::xfrm(&ctx, forma);
            let (precisa, tem) = match &forma.kind {
                ShapeKind::Table(t) if nivel == 0 => {
                    let alturas =
                        deckcraft_render::table_row_heights(&ctx, t, &deckcraft_text::NoFields);
                    (alturas.iter().sum(), doc.slide_size.height - caixa.y)
                }
                _ => match altura_do_texto(&ctx, forma, caixa.w, caixa.h) {
                    Some(precisa) => (precisa, caixa.h),
                    None => return,
                },
            };
            if precisa > tem + TOLERANCIA {
                avisos.push(json!({
                    "slide": i + 1,
                    "vezes": (precisa / tem.max(1.0) * 10.0).round() / 10.0,
                    "comeco": comeco(forma),
                }));
            }
        });
    }
    avisos
}

fn altura_do_texto(ctx: &Ctx, forma: &Shape, l: f64, a: f64) -> Option<f64> {
    let texto = forma.text.as_ref()?;
    if texto.paragraphs.iter().all(|p| p.runs.is_empty()) {
        return None;
    }
    let area = deckcraft_render::shape_geometry(forma, l, a).text_rect;
    Some(deckcraft_text::fit_height(ctx, forma, texto, area, &deckcraft_text::NoFields))
}

fn comeco(forma: &Shape) -> String {
    let texto = match (&forma.kind, &forma.text) {
        (ShapeKind::Table(_), _) => "tabela".to_string(),
        (_, Some(t)) => t.text(),
        _ => String::new(),
    };
    texto.chars().take(40).collect()
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct Slides;

    impl Guest for Slides {
        fn chamar(entrada: String) -> Result<String, Erro> {
            crate::chamar(&entrada).map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(Slides);
}
