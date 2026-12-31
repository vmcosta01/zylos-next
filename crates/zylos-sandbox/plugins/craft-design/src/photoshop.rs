use craft_psd::{ColorMode, LayerNode, PsdFile};

use crate::{invalido, Falha, Lido};

/// Lado maior da imagem devolvida, em pontos.
const MAX_LADO: usize = 1600;
/// Grupo dentro de grupo além disto é arquivo feito para travar.
const MAX_FUNDO: usize = 100;

pub fn ler(arquivo: &[u8]) -> Result<Lido, Falha> {
    let (psd, estrago) = PsdFile::from_bytes_salvaging(arquivo).map_err(invalido)?;
    let mut lido = Lido::default();
    if let Some(e) = estrago {
        lido.avisos.push(format!("parte do arquivo está estragada: {e}"));
    }
    let mut camadas = String::new();
    let mut textos = String::new();
    // De cima para baixo, como no painel do Photoshop.
    for no in psd.layer_tree_max_depth(MAX_FUNDO).iter().rev() {
        listar(&psd, no, 0, &mut camadas, &mut textos);
    }
    let h = &psd.header;
    lido.texto = format!("Imagem de {} × {} pontos.\n", h.width, h.height);
    if !camadas.is_empty() {
        lido.texto.push_str(&format!("\n# Camadas\n\n{camadas}"));
    }
    if !textos.is_empty() {
        lido.texto.push_str(&format!("\n# Textos\n{textos}"));
    }
    if psd.has_real_merged_data() == Some(false) {
        let falta = "o arquivo foi salvo sem a imagem do conjunto (sem \"maximizar compatibilidade\")";
        lido.avisos.push(falta.into());
        return Ok(lido);
    }
    match imagem(&psd) {
        Ok(png) => lido.imagem = Some(png),
        Err(e) => lido.avisos.push(format!("a imagem do conjunto não foi lida: {e}")),
    }
    Ok(lido)
}

fn listar(psd: &PsdFile, no: &LayerNode, fundo: usize, camadas: &mut String, textos: &mut String) {
    let registro = psd
        .layer_info
        .as_ref()
        .and_then(|l| l.layers.get(no.index()));
    let Some(r) = registro else {
        return;
    };
    let nome = r.name();
    let texto = r.type_layer().map(|t| t.text);
    let mut marcas = Vec::new();
    if no.is_group() {
        marcas.push("grupo");
    }
    if texto.is_some() {
        marcas.push("texto");
    }
    if !r.is_visible() {
        marcas.push("oculta");
    }
    let marcas = match marcas.is_empty() {
        true => String::new(),
        false => format!(" ({})", marcas.join(", ")),
    };
    camadas.push_str(&format!("{}- {nome}{marcas}\n", "  ".repeat(fundo)));
    if let Some(t) = texto.filter(|t| !t.trim().is_empty()) {
        let t = t.replace('\u{3}', "\n");
        textos.push_str(&format!("\n## {nome}\n\n{}\n", t.trim()));
    }
    for filho in no.children().iter().rev() {
        listar(psd, filho, fundo + 1, camadas, textos);
    }
}

fn imagem(psd: &PsdFile) -> Result<Vec<u8>, String> {
    let h = &psd.header;
    let (l, a) = (h.width as usize, h.height as usize);
    let canais = match (h.color_mode, h.depth) {
        (ColorMode::Rgb, 8 | 16 | 32) => 3,
        (ColorMode::Grayscale | ColorMode::Duotone | ColorMode::Indexed, 8 | 16 | 32) => 1,
        (ColorMode::Cmyk, 8 | 16) => 4,
        (modo, bits) => return Err(format!("modo de cor {modo:?} de {bits} bits")),
    };
    let dados = psd.decode_merged().map_err(|e| e.to_string())?;
    let passo = usize::from(h.depth / 8);
    let plano = l * a * passo;
    if l == 0 || a == 0 || dados.len() < plano * canais {
        return Err("faltam pontos".into());
    }
    let valor = |canal: usize, x: usize, y: usize| {
        let i = canal * plano + (y * l + x) * passo;
        match dados[i..i + passo] {
            // Em 32 bits, a luz vai de 0 a 1 sem a curva da tela.
            [a, b, c, d] if canal < canais => {
                let luz = f32::from_be_bytes([a, b, c, d]).clamp(0.0, 1.0);
                (luz.powf(1.0 / 2.2) * 255.0).round() as u8
            }
            [a, b, c, d] => (f32::from_be_bytes([a, b, c, d]).clamp(0.0, 1.0) * 255.0) as u8,
            // De 16 bits, basta o byte de cima.
            _ => dados[i],
        }
    };
    let paleta = &psd.color_mode_data;
    let indexada = h.color_mode == ColorMode::Indexed && paleta.len() >= 768;
    let transparente = |x, y| match psd.merged_has_alpha() {
        true if dados.len() >= plano * (canais + 1) => 255 - valor(canais, x, y),
        _ => 0,
    };
    let salto = l.max(a).div_ceil(MAX_LADO);
    let (nl, na) = (l.div_ceil(salto), a.div_ceil(salto));
    let mut pontos = Vec::with_capacity(nl * na * 3);
    for y in (0..a).step_by(salto) {
        for x in (0..l).step_by(salto) {
            let v = valor(0, x, y);
            let cor = match canais {
                _ if indexada => [0, 256, 512].map(|c| paleta[c + usize::from(v)]),
                1 => [v; 3],
                3 => [v, valor(1, x, y), valor(2, x, y)],
                // O arquivo guarda a tinta ao contrário: 255 é sem tinta.
                _ => {
                    let preto = u32::from(valor(3, x, y));
                    [v, valor(1, x, y), valor(2, x, y)].map(|c| (u32::from(c) * preto / 255) as u8)
                }
            };
            let falta = u32::from(transparente(x, y));
            pontos.extend(cor.map(|c| ((u32::from(c) * (255 - falta) + 255 * falta) / 255) as u8));
        }
    }
    let mut png = Vec::new();
    let mut e = png::Encoder::new(&mut png, nl as u32, na as u32);
    e.set_color(png::ColorType::Rgb);
    let mut e = e.write_header().map_err(|e| e.to_string())?;
    e.write_image_data(&pontos).map_err(|e| e.to_string())?;
    drop(e);
    Ok(png)
}
