//! Imagens e gráficos de um slide, como o `slide_record` e o `chart_info` do original.
//! Onde o python-pptx dá um erro que o script não trata, o arquivo inteiro é recusado.

use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde_json::{json, Value};

use crate::pptx::{arquivo_invalido, Erro};

/// Elementos um dentro do outro, para um XML hostil não estourar a pilha.
const PROFUNDIDADE_MAX: usize = 200;
/// Pontos de uma série: o `c:ptCount` vem do arquivo, e o Excel vai até 1.048.576 linhas.
const PONTOS_MAX: usize = 1_048_576;

/// Imagem ligada de fora do arquivo, ou de um formato que o original não aceita.
pub fn imagem_ilegivel() -> Value {
    json!({"filename": null, "ext": null, "size_bytes": null, "note": "linked or unreadable"})
}

/// O nome vem da parte do pacote; a extensão, do conteúdo.
pub fn imagem(parte: &str, bytes: &[u8]) -> Result<Value, Erro> {
    let ext = formato(bytes).ok_or_else(arquivo_invalido)?;
    if ext == "webp" {
        return Ok(imagem_ilegivel());
    }
    let arquivo = parte.rsplit('/').next().unwrap_or(parte);
    let ext_da_parte = arquivo.rsplit_once('.').map_or("", |(_, e)| e);
    Ok(json!({
        "filename": format!("image.{ext_da_parte}"),
        "ext": ext,
        "size_bytes": bytes.len(),
    }))
}

fn formato(b: &[u8]) -> Option<&'static str> {
    const INICIOS: [(&[u8], &str); 13] = [
        (b"BM", "bmp"),
        (b"GIF87a", "gif"),
        (b"GIF89a", "gif"),
        (b"\xFF\xD8\xFF", "jpg"),
        (b"\x89PNG\r\n\x1a\n", "png"),
        (b"MM\0*", "tiff"),
        (b"II*\0", "tiff"),
        (b"MM*\0", "tiff"),
        (b"II\0*", "tiff"),
        (b"MM\0+", "tiff"),
        (b"II+\0", "tiff"),
        (b"\xD7\xCD\xC6\x9A\0\0", "wmf"),
        // EMF: o Pillow chama de WMF; a outra marca dele é conferida abaixo.
        (b"\x01\0\0\0", "emf"),
    ];
    if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        return Some("webp");
    }
    let (_, ext) = INICIOS.iter().find(|(inicio, _)| b.starts_with(inicio))?;
    match *ext {
        "emf" => (b.get(40..44) == Some(b" EMF")).then_some("wmf"),
        ext => Some(ext),
    }
}

/// O tipo, as categorias e as séries de um gráfico, a partir do XML da parte dele.
pub fn grafico(xml: &str) -> Result<Value, Erro> {
    let raiz = arvore(xml)?;
    let area = raiz
        .filho("c:chart")
        .and_then(|c| c.filho("c:plotArea"))
        .ok_or_else(arquivo_invalido)?;
    let mut plots = Vec::new();
    for e in &area.filhos {
        match e.nome.as_str() {
            "c:areaChart" | "c:area3DChart" | "c:barChart" | "c:bubbleChart"
            | "c:doughnutChart" | "c:lineChart" | "c:pieChart" | "c:radarChart"
            | "c:scatterChart" => plots.push(e),
            "c:bar3DChart" | "c:line3DChart" | "c:pie3DChart" | "c:ofPieChart" | "c:stockChart"
            | "c:surfaceChart" | "c:surface3DChart" => return Err(arquivo_invalido()),
            _ => {}
        }
    }
    let primeiro = *plots.first().ok_or_else(arquivo_invalido)?;
    let mut series = Vec::new();
    for plot in &plots {
        series.extend(series_do(plot)?);
    }
    Ok(json!({
        "type": tipo(primeiro).ok_or_else(arquivo_invalido)?,
        "categories": categorias(primeiro)?,
        "series": series,
    }))
}

/// `str(chart.chart_type)`; `None` quando o python-pptx não reconhece a combinação.
fn tipo(plot: &Elemento) -> Option<&'static str> {
    let grupo = plot.valor("c:grouping").unwrap_or("standard");
    let nas_series = |caminho: &[&str]| plot.caminho(&[&["c:ser"], caminho].concat());
    let simbolos = nas_series(&["c:marker", "c:symbol"]);
    let primeiro_sem_marcador = simbolos.first().and_then(|s| s.attr("val")) == Some("none");
    let explodido = !nas_series(&["c:explosion"]).is_empty();
    Some(match plot.nome.as_str() {
        "c:areaChart" => match grupo {
            "standard" => "AREA (1)",
            "stacked" => "AREA_STACKED (76)",
            "percentStacked" => "AREA_STACKED_100 (77)",
            _ => return None,
        },
        "c:area3DChart" => match grupo {
            "standard" => "THREE_D_AREA (-4098)",
            "stacked" => "THREE_D_AREA_STACKED (78)",
            "percentStacked" => "THREE_D_AREA_STACKED_100 (79)",
            _ => return None,
        },
        "c:barChart" => {
            let direcao = plot.filho("c:barDir")?.attr("val").unwrap_or("col");
            match (direcao, grupo) {
                ("bar", "clustered") => "BAR_CLUSTERED (57)",
                ("bar", "stacked") => "BAR_STACKED (58)",
                ("bar", "percentStacked") => "BAR_STACKED_100 (59)",
                ("col", "clustered") => "COLUMN_CLUSTERED (51)",
                ("col", "stacked") => "COLUMN_STACKED (52)",
                ("col", "percentStacked") => "COLUMN_STACKED_100 (53)",
                _ => return None,
            }
        }
        "c:bubbleChart" => match nas_series(&["c:bubble3D"]).first() {
            Some(b) if !matches!(b.attr("val"), Some("0" | "false")) => {
                "BUBBLE_THREE_D_EFFECT (87)"
            }
            _ => "BUBBLE (15)",
        },
        "c:doughnutChart" if explodido => "DOUGHNUT_EXPLODED (80)",
        "c:doughnutChart" => "DOUGHNUT (-4120)",
        "c:lineChart" => {
            let sem_marcador = simbolos.iter().any(|s| s.attr("val") == Some("none"));
            match (sem_marcador, grupo) {
                (false, "standard") => "LINE_MARKERS (65)",
                (false, "stacked") => "LINE_MARKERS_STACKED (66)",
                (false, "percentStacked") => "LINE_MARKERS_STACKED_100 (67)",
                (true, "standard") => "LINE (4)",
                (true, "stacked") => "LINE_STACKED (63)",
                (true, "percentStacked") => "LINE_STACKED_100 (64)",
                _ => return None,
            }
        }
        "c:pieChart" if explodido => "PIE_EXPLODED (69)",
        "c:pieChart" => "PIE (5)",
        "c:radarChart" => match plot.filho("c:radarStyle")?.attr("val") {
            Some("filled") => "RADAR_FILLED (82)",
            Some(_) if !primeiro_sem_marcador => "RADAR_MARKERS (81)",
            _ => "RADAR (-4151)",
        },
        "c:scatterChart" => {
            let sem_linha = !nas_series(&["c:spPr", "a:ln", "a:noFill"]).is_empty();
            match plot.filho("c:scatterStyle")?.attr("val") {
                Some("lineMarker") if sem_linha => "XY_SCATTER (-4169)",
                Some("lineMarker") if primeiro_sem_marcador => "XY_SCATTER_LINES_NO_MARKERS (75)",
                Some("lineMarker") => "XY_SCATTER_LINES (74)",
                Some("smoothMarker") if primeiro_sem_marcador => {
                    "XY_SCATTER_SMOOTH_NO_MARKERS (73)"
                }
                Some("smoothMarker") => "XY_SCATTER_SMOOTH (72)",
                _ => "XY_SCATTER (-4169)",
            }
        }
        _ => return None,
    })
}

/// Os rótulos da primeira série; categoria sem rótulo vira "".
fn categorias(plot: &Elemento) -> Result<Vec<String>, Erro> {
    let das_series = plot.caminho(&["c:ser", "c:cat"]);
    let Some(total) = das_series
        .iter()
        .find_map(|c| c.dentro("c:ptCount").first().copied())
    else {
        return Ok(Vec::new());
    };
    let total = quantos(total)?;
    let cat = plot.filho("c:ser").and_then(|s| s.filho("c:cat"));
    // Em categorias de vários níveis, o primeiro é o das folhas.
    let pontos = match cat.and_then(|c| c.dentro("c:lvl").first().copied()) {
        Some(nivel) => nivel.dentro("c:pt"),
        None => cat.map(|c| c.dentro("c:pt")).unwrap_or_default(),
    };
    let mut por_indice = HashMap::new();
    for p in pontos {
        por_indice.insert(indice(p)?, p.filho("c:v").ok_or_else(arquivo_invalido)?);
    }
    let rotulo = |i| por_indice.get(&i).map(|v| v.texto.clone());
    Ok((0..total).map(|i| rotulo(i).unwrap_or_default()).collect())
}

fn series_do(plot: &Elemento) -> Result<Vec<Value>, Erro> {
    let mut series = Vec::new();
    for ser in plot.filhos.iter().filter(|e| e.nome == "c:ser") {
        let ordem = ser.valor("c:order").and_then(|v| v.parse::<u32>().ok());
        series.push((ordem.ok_or_else(arquivo_invalido)?, ser));
    }
    series.sort_by_key(|(ordem, _)| *ordem);
    let valores = match plot.nome.as_str() {
        "c:scatterChart" | "c:bubbleChart" => "c:yVal",
        _ => "c:val",
    };
    let ler = |(_, ser): (u32, &Elemento)| {
        let nomes = ser
            .filho("c:tx")
            .map(|t| t.dentro("c:pt"))
            .unwrap_or_default();
        let nome = nomes.first().and_then(|p| p.filho("c:v"));
        Ok(json!({
            "name": nome.map_or("", |v| &v.texto),
            "values": ser.filho(valores).map(numeros).transpose()?.unwrap_or_default(),
        }))
    };
    series.into_iter().map(ler).collect()
}

/// Os valores de uma série; ponto que falta (célula vazia) vira `None`.
fn numeros(e: &Elemento) -> Result<Vec<Option<f64>>, Erro> {
    let Some(total) = e.dentro("c:ptCount").first().copied() else {
        return Ok(Vec::new());
    };
    let mut valores = vec![None; quantos(total)?];
    for p in e.dentro("c:pt") {
        let Some(lugar) = valores.get_mut(indice(p)?) else {
            continue;
        };
        let numero = p.filho("c:v").and_then(|v| v.texto.trim().parse().ok());
        *lugar = Some(numero.ok_or_else(arquivo_invalido)?);
    }
    Ok(valores)
}

fn quantos(pt_count: &Elemento) -> Result<usize, Erro> {
    let n = pt_count.attr("val").and_then(|v| v.parse().ok());
    n.filter(|n| *n <= PONTOS_MAX).ok_or_else(arquivo_invalido)
}

fn indice(ponto: &Elemento) -> Result<usize, Erro> {
    let i = ponto.attr("idx").and_then(|v| v.parse().ok());
    i.ok_or_else(arquivo_invalido)
}

#[derive(Default)]
struct Elemento {
    nome: String,
    atributos: Vec<(String, String)>,
    filhos: Vec<Elemento>,
    texto: String,
}

impl Elemento {
    fn filho(&self, nome: &str) -> Option<&Elemento> {
        self.filhos.iter().find(|e| e.nome == nome)
    }

    fn attr(&self, nome: &str) -> Option<&str> {
        let par = self.atributos.iter().find(|(n, _)| n == nome);
        par.map(|(_, v)| v.as_str())
    }

    /// O `@val` do filho.
    fn valor(&self, filho: &str) -> Option<&str> {
        self.filho(filho)?.attr("val")
    }

    /// Todos os elementos no fim de um caminho de filhos diretos, na ordem do arquivo.
    fn caminho(&self, nomes: &[&str]) -> Vec<&Elemento> {
        let mut atuais = vec![self];
        for nome in nomes {
            let filhos = atuais.into_iter().flat_map(|e| &e.filhos);
            atuais = filhos.filter(|e| e.nome == *nome).collect();
        }
        atuais
    }

    /// Todos os elementos com o nome, em qualquer nível, na ordem do arquivo.
    fn dentro(&self, nome: &str) -> Vec<&Elemento> {
        let mut achados = Vec::new();
        for e in &self.filhos {
            if e.nome == nome {
                achados.push(e);
            }
            achados.extend(e.dentro(nome));
        }
        achados
    }
}

fn arvore(xml: &str) -> Result<Elemento, Erro> {
    let mut leitor = Reader::from_str(xml);
    leitor.config_mut().expand_empty_elements = true;
    // O primeiro da pilha faz as vezes do documento, com a raiz como filho.
    let mut pilha = vec![Elemento::default()];
    loop {
        match leitor.read_event().map_err(|_| arquivo_invalido())? {
            Event::Start(_) if pilha.len() > PROFUNDIDADE_MAX => return Err(arquivo_invalido()),
            Event::Start(e) => pilha.push(abrir(&e)?),
            Event::End(_) => {
                let pronto = pilha.pop().ok_or_else(arquivo_invalido)?;
                let pai = pilha.last_mut().ok_or_else(arquivo_invalido)?;
                pai.filhos.push(pronto);
            }
            Event::Text(t) => {
                let texto = t.unescape().map_err(|_| arquivo_invalido())?;
                if let Some(e) = pilha.last_mut() {
                    e.texto.push_str(&texto);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let documento = pilha.pop().filter(|_| pilha.is_empty());
    let raiz = documento.and_then(|mut d| d.filhos.pop());
    raiz.ok_or_else(arquivo_invalido)
}

fn abrir(e: &BytesStart) -> Result<Elemento, Erro> {
    let texto = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let mut novo = Elemento {
        nome: texto(e.name().as_ref()),
        ..Default::default()
    };
    for a in e.attributes() {
        let a = a.map_err(|_| arquivo_invalido())?;
        let valor = a.unescape_value().map_err(|_| arquivo_invalido())?;
        novo.atributos
            .push((texto(a.key.as_ref()), valor.into_owned()));
    }
    Ok(novo)
}
