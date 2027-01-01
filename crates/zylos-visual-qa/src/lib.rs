//! Comparação visual e de estilos entre site original e clone.
//!
//! Este crate é puro: recebe capturas PNG e listas de estilos já extraídas
//! e devolve um relatório estruturado das divergências.

#![forbid(unsafe_code)]

pub mod zonas;

use std::collections::{BTreeMap, BTreeSet};

/// Representa um nó capturado do DOM com seus estilos computados.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct NoEstilo {
    /// Caminho estável do nó: "body>main:nth-of-type(1)>h1:nth-of-type(1)".
    pub caminho: String,
    /// Tag HTML do elemento.
    pub tag: String,
    /// Texto direto do nó (até 80 caracteres).
    pub texto: String,
    /// Caixa delimitadora: [x, y, largura, altura] em px CSS relativos ao documento.
    pub caixa: [f64; 4],
    /// Propriedades CSS computadas relevantes.
    pub estilos: BTreeMap<String, String>,
}

/// Categoria de impacto de uma diferença visual, ordenada por prioridade.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Impacto {
    Geometria,
    Tipografia,
    Cor,
    Outro,
}

/// Determina o impacto de uma propriedade CSS ou da própria caixa.
pub fn impacto_de(propriedade: &str) -> Impacto {
    match propriedade {
        // Geometria
        "width"
        | "height"
        | "min-width"
        | "max-width"
        | "min-height"
        | "max-height"
        | "margin"
        | "margin-top"
        | "margin-right"
        | "margin-bottom"
        | "margin-left"
        | "padding"
        | "padding-top"
        | "padding-right"
        | "padding-bottom"
        | "padding-left"
        | "top"
        | "right"
        | "bottom"
        | "left"
        | "display"
        | "position"
        | "float"
        | "clear"
        | "overflow"
        | "overflow-x"
        | "overflow-y"
        | "flex"
        | "flex-grow"
        | "flex-shrink"
        | "flex-basis"
        | "flex-direction"
        | "flex-wrap"
        | "flex-flow"
        | "justify-content"
        | "align-items"
        | "align-self"
        | "align-content"
        | "order"
        | "grid"
        | "grid-template"
        | "grid-template-rows"
        | "grid-template-columns"
        | "grid-template-areas"
        | "grid-row"
        | "grid-column"
        | "grid-area"
        | "gap"
        | "row-gap"
        | "column-gap"
        | "box-sizing"
        | "border-width"
        | "border-top-width"
        | "border-right-width"
        | "border-bottom-width"
        | "border-left-width"
        | "caixa.x"
        | "caixa.y"
        | "caixa.largura"
        | "caixa.altura" => Impacto::Geometria,

        // Tipografia
        "font" | "font-family" | "font-size" | "font-weight" | "font-style" | "font-variant"
        | "line-height" | "letter-spacing" | "word-spacing" | "text-indent" | "text-transform"
        | "text-decoration" | "text-align" | "vertical-align" | "white-space" | "word-break"
        | "text-overflow" | "text-shadow" => Impacto::Tipografia,

        // Cor
        "color"
        | "background-color"
        | "background-image"
        | "background"
        | "border-color"
        | "border-top-color"
        | "border-right-color"
        | "border-bottom-color"
        | "border-left-color"
        | "opacity"
        | "box-shadow"
        | "outline-color"
        | "fill"
        | "stroke" => Impacto::Cor,

        // Resto
        _ => Impacto::Outro,
    }
}

/// Faixa horizontal da imagem onde há diferença significativa.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Faixa {
    /// Coordenada Y inicial (inclusiva).
    pub y0: u32,
    /// Coordenada Y final (exclusiva).
    pub y1: u32,
    /// Fração de pixels diferentes na faixa (0..1).
    pub fracao_diferente: f64,
}

/// Compara duas capturas PNG em faixas horizontais.
///
/// Pixel é considerado diferente se a distância máxima por canal (R,G,B) exceder `tolerancia`.
/// Imagens de tamanhos diferentes: a área comum é comparada normalmente; a região excedente
/// é tratada como 100% diferente. Apenas faixas com fração acima de `limiar` são retornadas.
pub fn faixas_diferentes(
    original_png: &[u8],
    clone_png: &[u8],
    altura_faixa: u32,
    tolerancia: u8,
    limiar: f64,
) -> Result<Vec<Faixa>, String> {
    if altura_faixa == 0 {
        return Err("altura_faixa deve ser maior que zero".into());
    }
    if !(0.0..=1.0).contains(&limiar) {
        return Err("limiar deve estar entre 0 e 1".into());
    }

    let img_orig = image::load_from_memory_with_format(original_png, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao decodificar PNG original: {e}"))?
        .into_rgb8();
    let img_clone = image::load_from_memory_with_format(clone_png, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao decodificar PNG clone: {e}"))?
        .into_rgb8();

    let w_orig = img_orig.width();
    let h_orig = img_orig.height();
    let w_clone = img_clone.width();
    let h_clone = img_clone.height();

    let max_h = h_orig.max(h_clone);
    let min_w = w_orig.min(w_clone);
    let mut faixas = Vec::new();

    let mut y = 0u32;
    while y < max_h {
        let y1 = (y + altura_faixa).min(max_h);
        let mut diffs = 0u64;
        let mut total = 0u64;

        for py in y..y1 {
            // Área comum em X
            for px in 0..min_w {
                total += 1;
                let p_orig = if py < h_orig && px < w_orig {
                    img_orig.get_pixel(px, py)
                } else {
                    // Fora da imagem original → diferente
                    diffs += 1;
                    continue;
                };
                let p_clone = if py < h_clone && px < w_clone {
                    img_clone.get_pixel(px, py)
                } else {
                    diffs += 1;
                    continue;
                };

                let dr = (p_orig[0] as i16 - p_clone[0] as i16).unsigned_abs();
                let dg = (p_orig[1] as i16 - p_clone[1] as i16).unsigned_abs();
                let db = (p_orig[2] as i16 - p_clone[2] as i16).unsigned_abs();
                if dr.max(dg).max(db) > tolerancia as u16 {
                    diffs += 1;
                }
            }

            // Região excedente em X (se larguras diferem)
            let extra_w = if w_orig > w_clone {
                w_orig - w_clone
            } else {
                w_clone.saturating_sub(w_orig)
            };
            if extra_w > 0 {
                total += extra_w as u64;
                diffs += extra_w as u64;
            }
        }

        if total == 0 {
            y = y1;
            continue;
        }

        let fracao = diffs as f64 / total as f64;
        if fracao > limiar {
            faixas.push(Faixa {
                y0: y,
                y1,
                fracao_diferente: fracao,
            });
        }
        y = y1;
    }

    Ok(faixas)
}

/// Diferença individual de estilo ou geometria entre dois nós correspondentes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Diferenca {
    /// Caminho do nó no DOM.
    pub caminho: String,
    /// Nome da propriedade (ou "caixa.x", etc.).
    pub propriedade: String,
    /// Valor no original (vazio se ausente).
    pub original: String,
    /// Valor no clone (vazio se ausente).
    pub clone: String,
    /// Categoria de impacto.
    pub impacto: Impacto,
    /// Posição Y da caixa do nó (para ordenação).
    pub y: f64,
}

/// Normaliza valores CSS para comparação: remove espaços redundantes,
/// unifica sintaxe de cores rgb() e unidades zero.
fn normalizar_css(valor: &str) -> String {
    let v = valor.trim();
    if v.is_empty() {
        return String::new();
    }

    // Remove espaços após vírgulas e parênteses em funções como rgb(), rgba()
    let mut s = String::with_capacity(v.len());
    let mut chars = v.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ',' || c == '(' {
            s.push(c);
            // Pula espaços seguintes
            while let Some(&' ') = chars.peek() {
                chars.next();
            }
        } else if c == ' ' {
            // Colapsa múltiplos espaços em um
            s.push(' ');
            while let Some(&' ') = chars.peek() {
                chars.next();
            }
        } else {
            s.push(c);
        }
    }

    let resultado = s.trim().to_string();

    // "0px", "0em", "0rem", etc. → "0"
    let fim_numero = resultado
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(resultado.len());
    let (num_part, unidade) = resultado.split_at(fim_numero);
    if matches!(unidade, "px" | "em" | "rem" | "pt" | "%")
        && !num_part.is_empty()
        && num_part.chars().all(|c| c == '0' || c == '.')
        && num_part.contains('0')
    {
        return "0".to_string();
    }

    resultado
}

/// Verifica se a caixa de um nó intercepta alguma das faixas fornecidas.
fn caixa_cruza_faixas(caixa: &[f64; 4], faixas: &[Faixa]) -> bool {
    let y_top = caixa[1];
    let y_bottom = y_top + caixa[3];
    faixas.iter().any(|f| {
        let fy0 = f.y0 as f64;
        let fy1 = f.y1 as f64;
        y_bottom > fy0 && y_top < fy1
    })
}

/// Compara estilos e geometria de nós alinhados por caminho.
///
/// Se `so_faixas` for Some, apenas nós cuja caixa cruza alguma faixa são considerados.
/// Retorna (diferenças, nós_só_no_original, nós_só_no_clone).
pub fn diferencas_de_estilo(
    original: &[NoEstilo],
    clone: &[NoEstilo],
    so_faixas: Option<&[Faixa]>,
) -> (Vec<Diferenca>, Vec<String>, Vec<String>) {
    use std::collections::HashMap;

    let map_orig: HashMap<&str, &NoEstilo> =
        original.iter().map(|n| (n.caminho.as_str(), n)).collect();
    let map_clone: HashMap<&str, &NoEstilo> =
        clone.iter().map(|n| (n.caminho.as_str(), n)).collect();

    let mut diffs = Vec::new();
    let mut so_orig = Vec::new();
    let mut so_clone = Vec::new();

    // Coleta todos os caminhos únicos
    let mut todos_caminhos: BTreeSet<&str> = BTreeSet::new();
    for n in original {
        todos_caminhos.insert(n.caminho.as_str());
    }
    for n in clone {
        todos_caminhos.insert(n.caminho.as_str());
    }

    for caminho in todos_caminhos {
        let no_orig = map_orig.get(caminho);
        let no_clone = map_clone.get(caminho);

        match (no_orig, no_clone) {
            (Some(o), None) => {
                // Filtra por faixa se necessário
                if let Some(faixas) = so_faixas {
                    if !caixa_cruza_faixas(&o.caixa, faixas) {
                        continue;
                    }
                }
                so_orig.push(caminho.to_string());
            }
            (None, Some(c)) => {
                if let Some(faixas) = so_faixas {
                    if !caixa_cruza_faixas(&c.caixa, faixas) {
                        continue;
                    }
                }
                so_clone.push(caminho.to_string());
            }
            (Some(o), Some(c)) => {
                // Filtra por faixa se necessário
                if let Some(faixas) = so_faixas {
                    if !caixa_cruza_faixas(&o.caixa, faixas)
                        && !caixa_cruza_faixas(&c.caixa, faixas)
                    {
                        continue;
                    }
                }

                let y_ref = o.caixa[1];

                // Compara caixa com tolerância de 1px
                let nomes_caixa = ["caixa.x", "caixa.y", "caixa.largura", "caixa.altura"];
                for (i, nome) in nomes_caixa.iter().enumerate() {
                    let vo = o.caixa[i];
                    let vc = c.caixa[i];
                    if (vo - vc).abs() > 1.0 {
                        diffs.push(Diferenca {
                            caminho: caminho.to_string(),
                            propriedade: nome.to_string(),
                            original: format!("{:.2}", vo),
                            clone: format!("{:.2}", vc),
                            impacto: Impacto::Geometria,
                            y: y_ref,
                        });
                    }
                }

                // Compara propriedades CSS
                let mut props: BTreeSet<&str> = BTreeSet::new();
                for k in o.estilos.keys() {
                    props.insert(k.as_str());
                }
                for k in c.estilos.keys() {
                    props.insert(k.as_str());
                }

                for prop in props {
                    let val_o = o.estilos.get(prop).map(|s| s.as_str()).unwrap_or("");
                    let val_c = c.estilos.get(prop).map(|s| s.as_str()).unwrap_or("");
                    let norm_o = normalizar_css(val_o);
                    let norm_c = normalizar_css(val_c);

                    if norm_o != norm_c {
                        diffs.push(Diferenca {
                            caminho: caminho.to_string(),
                            propriedade: prop.to_string(),
                            original: val_o.to_string(),
                            clone: val_c.to_string(),
                            impacto: impacto_de(prop),
                            y: y_ref,
                        });
                    }
                }
            }
            (None, None) => {} // impossível
        }
    }

    // Ordena por (impacto, y, caminho, propriedade)
    diffs.sort_by(|a, b| {
        a.impacto
            .cmp(&b.impacto)
            .then(a.y.total_cmp(&b.y))
            .then(a.caminho.cmp(&b.caminho))
            .then(a.propriedade.cmp(&b.propriedade))
    });

    (diffs, so_orig, so_clone)
}

/// Relatório completo de comparação visual e de estilos.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Relatorio {
    /// Faixas horizontais com diferença significativa.
    pub faixas: Vec<Faixa>,
    /// Diferenças de estilo/geometria ordenadas por (impacto, y, caminho, propriedade).
    pub diferencas: Vec<Diferenca>,
    /// Caminhos presentes apenas no original.
    pub so_no_original: Vec<String>,
    /// Caminhos presentes apenas no clone.
    pub so_no_clone: Vec<String>,
    /// Nota de similaridade (0..100, 100 = idêntico).
    pub nota: f64,
}

/// Calcula a média das frações de TODAS as faixas da imagem (incluindo as abaixo do limiar).
fn nota_de_faixas(
    original_png: &[u8],
    clone_png: &[u8],
    altura_faixa: u32,
    tolerancia: u8,
) -> Result<f64, String> {
    if altura_faixa == 0 {
        return Err("altura_faixa deve ser maior que zero".into());
    }

    let img_orig = image::load_from_memory_with_format(original_png, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao decodificar PNG original: {e}"))?
        .into_rgb8();
    let img_clone = image::load_from_memory_with_format(clone_png, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao decodificar PNG clone: {e}"))?
        .into_rgb8();

    let w_orig = img_orig.width();
    let h_orig = img_orig.height();
    let w_clone = img_clone.width();
    let h_clone = img_clone.height();

    let max_h = h_orig.max(h_clone);
    let min_w = w_orig.min(w_clone);

    if max_h == 0 {
        return Ok(100.0);
    }

    let mut soma_fracoes = 0.0f64;
    let mut num_faixas = 0u64;

    let mut y = 0u32;
    while y < max_h {
        let y1 = (y + altura_faixa).min(max_h);
        let mut diffs = 0u64;
        let mut total = 0u64;

        for py in y..y1 {
            for px in 0..min_w {
                total += 1;
                let p_orig = if py < h_orig && px < w_orig {
                    img_orig.get_pixel(px, py)
                } else {
                    diffs += 1;
                    continue;
                };
                let p_clone = if py < h_clone && px < w_clone {
                    img_clone.get_pixel(px, py)
                } else {
                    diffs += 1;
                    continue;
                };

                let dr = (p_orig[0] as i16 - p_clone[0] as i16).unsigned_abs();
                let dg = (p_orig[1] as i16 - p_clone[1] as i16).unsigned_abs();
                let db = (p_orig[2] as i16 - p_clone[2] as i16).unsigned_abs();
                if dr.max(dg).max(db) > tolerancia as u16 {
                    diffs += 1;
                }
            }

            let extra_w = if w_orig > w_clone {
                w_orig - w_clone
            } else {
                w_clone.saturating_sub(w_orig)
            };
            if extra_w > 0 {
                total += extra_w as u64;
                diffs += extra_w as u64;
            }
        }

        if total > 0 {
            soma_fracoes += diffs as f64 / total as f64;
            num_faixas += 1;
        }

        y = y1;
    }

    if num_faixas == 0 {
        return Ok(100.0);
    }

    let media = soma_fracoes / num_faixas as f64;
    let nota = 100.0 * (1.0 - media);
    // Arredonda para 1 casa decimal
    Ok((nota * 10.0).round() / 10.0)
}

/// Executa a comparação completa entre original e clone.
///
/// Usa parâmetros padrão: altura_faixa=50, tolerancia=16, limiar=0.01.
pub fn comparar(
    original_png: &[u8],
    clone_png: &[u8],
    original: &[NoEstilo],
    clone: &[NoEstilo],
) -> Result<Relatorio, String> {
    const ALTURA_FAIXA: u32 = 50;
    const TOLERANCIA: u8 = 16;
    const LIMIAR: f64 = 0.01;

    let faixas = faixas_diferentes(original_png, clone_png, ALTURA_FAIXA, TOLERANCIA, LIMIAR)?;
    let (diferencas, so_no_original, so_no_clone) =
        diferencas_de_estilo(original, clone, Some(&faixas));

    // `diferencas_de_estilo` já devolve ordenado por (impacto, y, caminho, propriedade).

    let nota = nota_de_faixas(original_png, clone_png, ALTURA_FAIXA, TOLERANCIA)?;

    Ok(Relatorio {
        faixas,
        diferencas,
        so_no_original,
        so_no_clone,
        nota,
    })
}

/// Pinta de cinza liso as caixas `[x, y, largura, altura]` de um PNG: as partes que são
/// diferentes de propósito, como o logo trocado por marcador. Caixa vazia ou inválida é ignorada.
pub fn pintar_caixas(png: &[u8], caixas: &[[f64; 4]]) -> Result<Vec<u8>, String> {
    let mut img = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao decodificar PNG: {e}"))?
        .into_rgb8();
    let (w, h) = (f64::from(img.width()), f64::from(img.height()));
    for &[x, y, largura, altura] in caixas {
        if ![x, y, largura, altura].iter().all(|v| v.is_finite()) {
            continue;
        }
        let (x0, x1) = (x.floor().clamp(0.0, w), (x + largura).ceil().clamp(0.0, w));
        let (y0, y1) = (y.floor().clamp(0.0, h), (y + altura).ceil().clamp(0.0, h));
        for py in y0 as u32..y1 as u32 {
            for px in x0 as u32..x1 as u32 {
                img.put_pixel(px, py, image::Rgb([128, 128, 128]));
            }
        }
    }
    let mut saida = std::io::Cursor::new(Vec::new());
    img.write_to(&mut saida, image::ImageFormat::Png)
        .map_err(|e| format!("falha ao codificar PNG: {e}"))?;
    Ok(saida.into_inner())
}

// peça solta: usada pelo teste que grava o relatório das telas
/// Gera relatório em Markdown (português do Brasil).
pub fn relatorio_markdown(r: &Relatorio) -> String {
    let mut md = String::new();

    md.push_str("# Relatório de Comparação Visual\n\n");
    md.push_str(&format!("**Nota:** {:.1}/100\n\n", r.nota));

    // Tabela de faixas
    md.push_str("## Faixas com Diferença\n\n");
    if r.faixas.is_empty() {
        md.push_str("Nenhuma faixa com diferença significativa.\n\n");
    } else {
        md.push_str("| Faixa Y | Diferença |\n|---------|----------|\n");
        for f in &r.faixas {
            let pct = (f.fracao_diferente * 100.0).round() as u32;
            md.push_str(&format!("| {}–{} | {}% diferente |\n", f.y0, f.y1, pct));
        }
        md.push('\n');
    }

    // Top 50 diferenças agrupadas por impacto
    md.push_str("## Principais Diferenças (Top 50)\n\n");
    if r.diferencas.is_empty() {
        md.push_str("Nenhuma diferença de estilo detectada.\n\n");
    } else {
        let impactos = [
            Impacto::Geometria,
            Impacto::Tipografia,
            Impacto::Cor,
            Impacto::Outro,
        ];
        let labels = ["Geometria", "Tipografia", "Cor", "Outro"];
        let mut count = 0usize;

        for (imp, label) in impactos.iter().zip(labels.iter()) {
            let grupo: Vec<&Diferenca> =
                r.diferencas.iter().filter(|d| d.impacto == *imp).collect();
            if grupo.is_empty() || count >= 50 {
                continue;
            }
            md.push_str(&format!("### {}\n\n", label));
            md.push_str("| Caminho | Propriedade | Original → Clone |\n|---------|------------|------------------|\n");
            for d in grupo {
                if count >= 50 {
                    break;
                }
                let orig_display = if d.original.is_empty() {
                    "(ausente)"
                } else {
                    &d.original
                };
                let clone_display = if d.clone.is_empty() {
                    "(ausente)"
                } else {
                    &d.clone
                };
                md.push_str(&format!(
                    "| `{}` | `{}` | {} → {} |\n",
                    d.caminho, d.propriedade, orig_display, clone_display
                ));
                count += 1;
            }
            md.push('\n');
        }
    }

    // Nós só em um lado
    if !r.so_no_original.is_empty() {
        md.push_str("## Nós Presentes Apenas no Original\n\n");
        for c in &r.so_no_original {
            md.push_str(&format!("- `{}`\n", c));
        }
        md.push('\n');
    }

    if !r.so_no_clone.is_empty() {
        md.push_str("## Nós Presentes Apenas no Clone\n\n");
        for c in &r.so_no_clone {
            md.push_str(&format!("- `{}`\n", c));
        }
        md.push('\n');
    }

    md
}

/// Script JavaScript para captura de nós visíveis no navegador.
///
/// Retorna JSON compatível com `Vec<NoEstilo>` (até 3000 nós).
pub const SCRIPT_CAPTURA: &str = r#"(function() {
  const MAX_NOS = 3000;
  // Só propriedades simples: as compostas (`margin`, `font`, `border`) repetiriam estas.
  const PROPRIEDADES = [
    'width','height','min-width','max-width','min-height','max-height',
    'margin-top','margin-right','margin-bottom','margin-left',
    'padding-top','padding-right','padding-bottom','padding-left',
    'top','right','bottom','left',
    'display','position','float','clear','overflow-x','overflow-y','visibility','z-index',
    'flex-grow','flex-shrink','flex-basis','flex-direction','flex-wrap',
    'justify-content','align-items','align-self','align-content','order',
    'grid-template-rows','grid-template-columns','row-gap','column-gap',
    'box-sizing','object-fit','transform',
    'border-top-width','border-right-width','border-bottom-width','border-left-width',
    'border-top-style','border-right-style','border-bottom-style','border-left-style',
    'border-top-color','border-right-color','border-bottom-color','border-left-color',
    'border-top-left-radius','border-top-right-radius',
    'border-bottom-right-radius','border-bottom-left-radius',
    'font-family','font-size','font-weight','font-style','font-variant',
    'line-height','letter-spacing','word-spacing','text-indent','text-transform',
    'text-decoration-line','text-align','vertical-align','white-space','word-break',
    'text-overflow','text-shadow','list-style-type',
    'color','background-color','background-image','background-size','background-position',
    'background-repeat','opacity','box-shadow'
  ];

  function caminhoNo(el) {
    const partes = [];
    let atual = el;
    while (atual && atual.nodeType === 1) {
      const tag = atual.tagName.toLowerCase();
      if (tag === 'html') {
        partes.unshift('html');
        break;
      }
      const pai = atual.parentElement;
      if (!pai) {
        partes.unshift(tag);
        break;
      }
      let indice = 1;
      let irmao = atual.previousElementSibling;
      while (irmao) {
        if (irmao.tagName === atual.tagName) indice++;
        irmao = irmao.previousElementSibling;
      }
      partes.unshift(tag + ':nth-of-type(' + indice + ')');
      atual = pai;
    }
    return partes.join('>');
  }

  function textoDireto(el) {
    let txt = '';
    for (const filho of el.childNodes) {
      if (filho.nodeType === 3) {
        txt += filho.textContent || '';
      }
    }
    txt = txt.replace(/\s+/g, ' ').trim();
    return txt.substring(0, 80);
  }

  const nos = [];
  const marcas = [];
  const elementos = document.querySelectorAll('body, body *');
  const scrollY = window.scrollY || window.pageYOffset || 0;

  for (const el of elementos) {
    if (nos.length >= MAX_NOS) break;
    if (['script','style','noscript','template','iframe'].includes(el.tagName.toLowerCase())) continue;
    if (el.ownerSVGElement) continue;

    const rect = el.getBoundingClientRect();
    // Só nós visíveis (área > 0 e dentro do viewport estendido)
    if (rect.width <= 0 || rect.height <= 0) continue;

    const style = window.getComputedStyle(el);
    const estilos = {};
    for (const prop of PROPRIEDADES) {
      // O endereço da imagem muda no clone de propósito.
      estilos[prop] = (style.getPropertyValue(prop) || '').replace(/url\([^)]*\)/g, 'url()');
    }

    const caminho = caminhoNo(el);
    if (el.hasAttribute('data-zylos-marca')) marcas.push(caminho);
    nos.push({
      caminho: caminho,
      tag: el.tagName.toLowerCase(),
      texto: textoDireto(el),
      caixa: [
        rect.left,
        rect.top + scrollY,
        rect.width,
        rect.height
      ],
      estilos: estilos
    });
  }

  return { nos: nos, marcas: marcas };
})()"#;

#[cfg(test)]
mod testes {
    use super::{normalizar_css, pintar_caixas};

    #[test]
    fn pintar_caixas_corta_na_borda_e_ignora_invalida() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(10, 10, image::Rgb([255, 0, 0]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let caixas = [
            [2.0, 2.0, 3.0, 3.0],
            [8.0, 8.0, 10.0, 10.0],
            [f64::NAN, 0.0, 1.0, 1.0],
            [-5.0, 0.0, 6.0, 1.0],
            [5.0, 0.0, 0.0, 5.0],
        ];
        let saida = pintar_caixas(png.get_ref(), &caixas).unwrap();
        let img = image::load_from_memory(&saida).unwrap().into_rgb8();
        let cinza = |x, y| img.get_pixel(x, y).0 == [128, 128, 128];
        assert!(cinza(2, 2) && cinza(4, 4) && cinza(9, 9) && cinza(0, 0));
        assert!(!cinza(5, 5) && !cinza(1, 1) && !cinza(5, 2));
        assert!(pintar_caixas(b"nao e png", &[]).is_err());
    }

    #[test]
    fn zero_com_qualquer_unidade_vira_zero() {
        for v in ["0px", "0em", "0rem", "0.0rem", "0pt", "0%"] {
            assert_eq!(normalizar_css(v), "0", "{v}");
        }
        assert_eq!(normalizar_css("10rem"), "10rem");
        assert_eq!(normalizar_css("0.5em"), "0.5em");
    }
}
