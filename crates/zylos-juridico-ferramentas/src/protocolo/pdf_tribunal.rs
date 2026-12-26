use anyhow::{bail, Context, Result};
use image::{DynamicImage, ImageReader};
use lopdf::{Document, Object, ObjectId, Stream};
use std::collections::BTreeMap;
use std::io::Cursor;

/// Lado maior máximo de imagem (A4 a 200 dpi).
const LADO_MAXIMO: u32 = 2339;
/// Qualidade JPEG da imagem reduzida.
const QUALIDADE_JPEG: u8 = 80;
/// Quantos bytes do fim do arquivo contam para achar o `%%EOF`.
const FIM_ARQUIVO: usize = 2048;
/// Níveis máximos de `Parent` ao procurar um atributo herdado.
const NIVEIS_HERDADOS: usize = 50;

pub struct Exame {
    pub paginas: u32,
    pub avisos: Vec<String>,
}

/// Recusa o que o PJe recusaria: não é PDF, cortado, com senha, danificado ou sem página.
pub fn examinar(pdf: &[u8]) -> Result<Exame> {
    if !pdf.starts_with(b"%PDF-") {
        bail!("não é PDF: o arquivo não começa com %PDF-");
    }
    let inicio = pdf.len().saturating_sub(FIM_ARQUIVO);
    if !pdf[inicio..].windows(5).any(|trecho| trecho == b"%%EOF") {
        bail!("PDF cortado: falta o marcador %%EOF no fim do arquivo");
    }
    let doc = Document::load_mem(pdf).context("PDF danificado: não foi possível ler o arquivo")?;
    if doc.trailer.get(b"Encrypt").is_ok() {
        bail!("PDF protegido por senha: o PJe não aceita arquivo com senha");
    }
    let paginas = doc.get_pages().len() as u32;
    if paginas == 0 {
        bail!("PDF sem páginas");
    }
    Ok(Exame {
        paginas,
        avisos: Vec::new(),
    })
}

pub struct Pedaco {
    pub bytes: Vec<u8>,
    pub pagina_inicio: u32,
    pub pagina_fim: u32,
}

/// Prepara o PDF no tamanho do tribunal: reduz se passar do limite e divide entre páginas o que ainda passar.
pub fn preparar(pdf: &[u8], limite: u64) -> Result<(Vec<Pedaco>, Vec<String>)> {
    let exame = examinar(pdf)?;
    let mut avisos = exame.avisos;
    if (pdf.len() as u64) <= limite {
        return Ok((
            vec![Pedaco {
                bytes: pdf.to_vec(),
                pagina_inicio: 1,
                pagina_fim: exame.paginas,
            }],
            avisos,
        ));
    }
    let reduzido = reduzir(pdf)?;
    if (reduzido.len() as u64) <= limite {
        let pedacos = vec![Pedaco {
            bytes: reduzido,
            pagina_inicio: 1,
            pagina_fim: exame.paginas,
        }];
        provar(pdf, &pedacos)?;
        return Ok((pedacos, avisos));
    }
    let pedacos = dividir(&reduzido, limite, exame.paginas)?;
    if pedacos.len() > 1 {
        avisos.push(format!(
            "o arquivo foi dividido em {} partes",
            pedacos.len()
        ));
    }
    for pedaco in &pedacos {
        if (pedaco.bytes.len() as u64) > limite {
            avisos.push(format!(
                "a página {} sozinha passa do limite de {} MB e ficou num pedaço só",
                pedaco.pagina_inicio,
                mb(limite)
            ));
        }
    }
    provar(pdf, &pedacos)?;
    Ok((pedacos, avisos))
}

/// Prova que cada página dos pedaços, na ordem, é a do original.
pub fn provar(original: &[u8], pedacos: &[Pedaco]) -> Result<()> {
    let doc_original = Document::load_mem(original).context("original danificado")?;
    let paginas_original = doc_original.get_pages();
    let total = paginas_original.len() as u32;
    let mut esperado: u32 = 1;
    for pedaco in pedacos {
        if pedaco.pagina_inicio != esperado {
            if pedaco.pagina_inicio > esperado {
                bail!(
                    "falta a página {} no pedaço que começa na página {}",
                    esperado,
                    pedaco.pagina_inicio
                );
            }
            bail!(
                "a página {} se repete: já estava no pedaço anterior",
                pedaco.pagina_inicio
            );
        }
        if pedaco.pagina_fim < pedaco.pagina_inicio {
            bail!(
                "pedaço com fim antes do início: páginas {} a {}",
                pedaco.pagina_inicio,
                pedaco.pagina_fim
            );
        }
        if pedaco.pagina_fim > total {
            bail!(
                "a página {} não existe no original (só há {} páginas)",
                pedaco.pagina_fim,
                total
            );
        }
        let doc = Document::load_mem(&pedaco.bytes).with_context(|| {
            format!(
                "pedaço das páginas {} a {} danificado",
                pedaco.pagina_inicio, pedaco.pagina_fim
            )
        })?;
        let paginas = doc.get_pages();
        let esperado_no_pedaco = (pedaco.pagina_fim - pedaco.pagina_inicio + 1) as usize;
        if paginas.len() != esperado_no_pedaco {
            bail!(
                "pedaço das páginas {} a {} tem {} páginas, mas deveria ter {}",
                pedaco.pagina_inicio,
                pedaco.pagina_fim,
                paginas.len(),
                esperado_no_pedaco
            );
        }
        for (indice, (id_pedaco, id_original)) in paginas
            .values()
            .zip(
                paginas_original
                    .values()
                    .skip((pedaco.pagina_inicio - 1) as usize),
            )
            .enumerate()
        {
            let numero = pedaco.pagina_inicio + indice as u32;
            let conteudo_pedaco = doc
                .get_page_content(*id_pedaco)
                .with_context(|| format!("página {} sem conteúdo legível no pedaço", numero))?;
            let conteudo_original = doc_original
                .get_page_content(*id_original)
                .with_context(|| format!("página {} sem conteúdo legível no original", numero))?;
            if conteudo_pedaco != conteudo_original {
                bail!(
                    "a página {} não bate: o conteúdo é diferente do original",
                    numero
                );
            }
            let medidas_pedaco = medidas(&doc, *id_pedaco);
            let medidas_original = medidas(&doc_original, *id_original);
            if medidas_pedaco != medidas_original {
                bail!(
                    "a página {} não bate: MediaBox, CropBox ou Rotate são diferentes do original",
                    numero
                );
            }
            let recursos_pedaco = recursos_usados(&doc, *id_pedaco);
            let recursos_original = recursos_usados(&doc_original, *id_original);
            if !mesmos_recursos(&recursos_pedaco, &recursos_original) {
                bail!(
                    "a página {} não bate: os recursos usados são diferentes do original",
                    numero
                );
            }
        }
        esperado = pedaco.pagina_fim + 1;
    }
    if esperado <= total {
        bail!(
            "falta a página {} no fim: o último pedaço parou na página {}",
            esperado,
            esperado - 1
        );
    }
    Ok(())
}

/// Procura `chave` na página e, se não houver, nos ancestrais `Parent`, até 50 níveis.
/// Devolve o valor resolvido (referências indiretas desfeitas).
fn herdado(doc: &Document, pagina: ObjectId, chave: &[u8]) -> Option<Object> {
    let mut atual = Some(pagina);
    for _ in 0..=NIVEIS_HERDADOS {
        let id = atual?;
        let objeto = doc.get_object(id).ok()?;
        let dict = objeto.as_dict().ok()?;
        if let Ok(valor) = dict.get(chave) {
            return Some(resolver(doc, valor));
        }
        atual = dict.get(b"Parent").ok().and_then(|v| v.as_reference().ok());
    }
    None
}

/// Desfaz referências indiretas até chegar a um valor concreto.
fn resolver(doc: &Document, valor: &Object) -> Object {
    let mut atual = valor.clone();
    for _ in 0..NIVEIS_HERDADOS {
        let Object::Reference(id) = atual else {
            return atual;
        };
        match doc.get_object(id) {
            Ok(objeto) => atual = objeto.clone(),
            Err(_) => return Object::Null,
        }
    }
    atual
}

/// Medidas da página, com os atributos herdados de `Pages` resolvidos.
fn medidas(doc: &Document, id: ObjectId) -> (Option<Vec<f32>>, Option<Vec<f32>>, Option<i32>) {
    let caixa = herdado(doc, id, b"MediaBox").and_then(|v| caixa_de(&v));
    let corte = herdado(doc, id, b"CropBox").and_then(|v| caixa_de(&v));
    let rotacao = herdado(doc, id, b"Rotate").and_then(|v| v.as_i64().ok().map(|n| n as i32));
    (caixa, corte, rotacao)
}

fn caixa_de(valor: &Object) -> Option<Vec<f32>> {
    valor.as_array().ok().map(|arr| {
        arr.iter()
            .filter_map(|v| v.as_float().ok())
            .collect::<Vec<f32>>()
    })
}

/// Nomes de XObject e de Font da página, com os recursos herdados de `Pages` resolvidos. Imagem
/// leva junto a proporção largura/altura.
fn recursos_usados(doc: &Document, id: ObjectId) -> BTreeMap<String, Option<f64>> {
    let mut nomes = BTreeMap::new();
    let Some(recursos) = herdado(doc, id, b"Resources") else {
        return nomes;
    };
    let Ok(recursos) = recursos.as_dict() else {
        return nomes;
    };
    for grupo in ["XObject", "Font"] {
        let Ok(valor) = recursos.get(grupo.as_bytes()) else {
            continue;
        };
        let valor = resolver(doc, valor);
        let Ok(itens) = valor.as_dict() else {
            continue;
        };
        for (nome, item) in itens.iter() {
            let proporcao = resolver(doc, item)
                .as_stream()
                .ok()
                .and_then(tamanho_da_imagem)
                .map(|(largura, altura)| f64::from(largura) / f64::from(altura));
            nomes.insert(
                format!("{grupo}:{}", String::from_utf8_lossy(nome)),
                proporcao,
            );
        }
    }
    nomes
}

/// Reduzir a imagem arredonda os lados, então a proporção é comparada com folga de 1%.
fn mesmos_recursos(a: &BTreeMap<String, Option<f64>>, b: &BTreeMap<String, Option<f64>>) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((na, pa), (nb, pb))| {
            na == nb
                && match (pa, pb) {
                    (Some(x), Some(y)) => (x - y).abs() <= x.abs() * 0.01,
                    (None, None) => true,
                    _ => false,
                }
        })
}

/// Reduz o PDF: primeiro poda e comprime; depois encolhe imagens JPEG grandes.
fn reduzir(pdf: &[u8]) -> Result<Vec<u8>> {
    let mut doc = Document::load_mem(pdf).context("PDF danificado")?;
    doc.prune_objects();
    doc.compress();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)
        .context("não foi possível regravar o PDF")?;
    let mut doc = Document::load_mem(&bytes).context("PDF danificado após a compressão")?;
    let mut ids: Vec<ObjectId> = doc
        .objects
        .iter()
        .filter(|(_, objeto)| objeto.as_stream().is_ok())
        .map(|(id, _)| *id)
        .collect();
    ids.sort_unstable();
    let mut mudou = false;
    for id in ids {
        let Some(stream) = doc.objects.get(&id).and_then(|o| o.as_stream().ok()) else {
            continue;
        };
        if !eh_imagem_jpeg(&doc, stream) {
            continue;
        }
        let Some((largura, altura)) = tamanho_da_imagem(stream) else {
            continue;
        };
        if largura.max(altura) <= LADO_MAXIMO {
            continue;
        }
        let Some(nova) = encolher_imagem(&stream.content, largura, altura) else {
            continue;
        };
        if nova.len() >= stream.content.len() {
            continue;
        }
        let Some(nova_imagem) = decodificar(&nova) else {
            continue;
        };
        let mut novo = stream.clone();
        novo.content = nova;
        novo.dict.set("Width", nova_imagem.width() as i64);
        novo.dict.set("Height", nova_imagem.height() as i64);
        novo.dict.set("Length", novo.content.len() as i64);
        doc.objects.insert(id, Object::Stream(novo));
        mudou = true;
    }
    if !mudou {
        return Ok(bytes);
    }
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)
        .context("não foi possível regravar o PDF")?;
    Ok(bytes)
}

fn eh_imagem_jpeg(doc: &Document, stream: &Stream) -> bool {
    let Ok(tipo) = stream.dict.get(b"Subtype") else {
        return false;
    };
    if tipo.as_name().map(|nome| nome != b"Image").unwrap_or(true) {
        return false;
    }
    let Ok(filtros) = stream.dict.get(b"Filter") else {
        return false;
    };
    let filtros: Vec<&[u8]> = match filtros {
        Object::Name(nome) => vec![nome],
        Object::Array(arr) => arr.iter().filter_map(|v| v.as_name().ok()).collect(),
        _ => Vec::new(),
    };
    if filtros.len() != 1 || filtros[0] != b"DCTDecode" {
        return false;
    }
    if stream.dict.get(b"Decode").is_ok() || stream.dict.get(b"SMask").is_ok() {
        return false;
    }
    let Ok(espacos) = stream.dict.get(b"ColorSpace") else {
        return false;
    };
    if !cor_simples(doc, espacos) {
        return false;
    }
    stream
        .dict
        .get(b"BitsPerComponent")
        .and_then(|v| v.as_i64())
        .map(|v| v == 8)
        .unwrap_or(false)
}

/// Cinza ou RGB, direto ou com perfil de cor (ICC), como os scanners gravam. CMYK fica de fora:
/// regravar em JPEG trocaria as cores.
fn cor_simples(doc: &Document, espaco: &Object) -> bool {
    match resolver(doc, espaco) {
        Object::Name(nome) => nome == b"DeviceRGB" || nome == b"DeviceGray",
        Object::Array(arr) => {
            let icc = arr.first().and_then(|v| v.as_name().ok()) == Some(b"ICCBased".as_slice());
            let canais = arr.get(1).map(|v| resolver(doc, v)).and_then(|perfil| {
                let perfil = perfil.as_stream().ok()?;
                perfil.dict.get(b"N").ok()?.as_i64().ok()
            });
            icc && matches!(canais, Some(1 | 3))
        }
        _ => false,
    }
}

fn tamanho_da_imagem(stream: &Stream) -> Option<(u32, u32)> {
    let largura = stream.dict.get(b"Width").ok()?.as_i64().ok()? as u32;
    let altura = stream.dict.get(b"Height").ok()?.as_i64().ok()? as u32;
    if largura == 0 || altura == 0 {
        return None;
    }
    Some((largura, altura))
}

fn decodificar(bytes: &[u8]) -> Option<DynamicImage> {
    ImageReader::new(Cursor::new(bytes.to_vec()))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()
}

fn encolher_imagem(bytes: &[u8], largura: u32, altura: u32) -> Option<Vec<u8>> {
    let imagem = decodificar(bytes)?;
    let (nova_largura, nova_altura) = if largura >= altura {
        (
            LADO_MAXIMO,
            ((altura as f64 * (LADO_MAXIMO as f64 / largura as f64)) as u32).max(1),
        )
    } else {
        (
            ((largura as f64 * (LADO_MAXIMO as f64 / altura as f64)) as u32).max(1),
            LADO_MAXIMO,
        )
    };
    let reduzida = imagem.resize(
        nova_largura,
        nova_altura,
        image::imageops::FilterType::Lanczos3,
    );
    let mut saida = Cursor::new(Vec::new());
    let mut codificador =
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut saida, QUALIDADE_JPEG);
    codificador.encode_image(&reduzida).ok()?;
    Some(saida.into_inner())
}

/// Divide o PDF em pedaços que cabem no limite, juntando páginas enquanto o pedaço gravado cabe.
fn dividir(pdf: &[u8], limite: u64, total: u32) -> Result<Vec<Pedaco>> {
    let mut pedacos = Vec::new();
    let mut inicio: u32 = 1;
    while inicio <= total {
        let fim = maior_trecho(pdf, inicio, total, limite)?;
        let bytes = montar_pedaco(pdf, inicio, fim)?;
        pedacos.push(Pedaco {
            bytes,
            pagina_inicio: inicio,
            pagina_fim: fim,
        });
        inicio = fim + 1;
    }
    Ok(pedacos)
}

/// Maior fim de trecho, a partir de `inicio`, cujo pedaço gravado cabe no limite.
fn maior_trecho(pdf: &[u8], inicio: u32, total: u32, limite: u64) -> Result<u32> {
    let mut baixo = inicio;
    let mut alto = total;
    let mut melhor = inicio;
    while baixo <= alto {
        let meio = baixo + (alto - baixo) / 2;
        let bytes = montar_pedaco(pdf, inicio, meio)?;
        if (bytes.len() as u64) <= limite {
            melhor = meio;
            baixo = meio + 1;
        } else {
            alto = meio - 1;
        }
    }
    Ok(melhor)
}

/// Monta um pedaço com as páginas `inicio..=fim`, mantendo os atributos herdados de `Pages`.
fn montar_pedaco(pdf: &[u8], inicio: u32, fim: u32) -> Result<Vec<u8>> {
    let mut doc = Document::load_mem(pdf).context("PDF danificado")?;
    let paginas = doc.get_pages();
    let ids: Vec<ObjectId> = paginas
        .iter()
        .skip((inicio - 1) as usize)
        .take((fim - inicio + 1) as usize)
        .map(|(_, id)| *id)
        .collect();
    if ids.is_empty() {
        bail!("trecho sem páginas: {} a {}", inicio, fim);
    }
    let fora: Vec<u32> = paginas
        .iter()
        .filter(|(_, id)| !ids.contains(id))
        .map(|(numero, _)| *numero)
        .collect();
    if !fora.is_empty() {
        doc.delete_pages(&fora);
    }
    // `delete_pages` pode remover o nó `Pages` que carregava atributos herdados;
    // se a página não tiver o atributo, copia do ancestral para a própria página.
    for id in &ids {
        for chave in ["MediaBox", "CropBox", "Rotate", "Resources"].map(str::as_bytes) {
            if herdado(&doc, *id, chave).is_none() {
                continue;
            }
            if let Ok(objeto) = doc.get_object(*id) {
                if let Ok(dict) = objeto.as_dict() {
                    if dict.get(chave).is_ok() {
                        continue;
                    }
                }
            }
            if let Some(valor) = herdado(&doc, *id, chave) {
                if let Ok(objeto) = doc.get_object_mut(*id) {
                    if let Ok(dict) = objeto.as_dict_mut() {
                        dict.set(chave.to_vec(), valor);
                    }
                }
            }
        }
    }
    // Anotações que apontam para outra página prendem as páginas que saíram.
    for id in &ids {
        let mut remover: Vec<usize> = Vec::new();
        if let Ok(objeto) = doc.get_object(*id) {
            if let Ok(dict) = objeto.as_dict() {
                if let Ok(annots) = dict.get(b"Annots") {
                    let annots = resolver(&doc, annots);
                    let Ok(arr) = annots.as_array() else {
                        continue;
                    };
                    for (indice, anot) in arr.iter().enumerate() {
                        let anot = resolver(&doc, anot);
                        let Ok(dict_anot) = anot.as_dict() else {
                            continue;
                        };
                        if dict_anot.get(b"Dest").is_ok() {
                            remover.push(indice);
                            continue;
                        }
                        if let Ok(a) = dict_anot.get(b"A") {
                            let a = resolver(&doc, a);
                            let Ok(dict_a) = a.as_dict() else {
                                continue;
                            };
                            if dict_a.get(b"D").is_ok() && dict_a.get(b"URI").is_err() {
                                remover.push(indice);
                            }
                        }
                    }
                }
            }
        }
        if remover.is_empty() {
            continue;
        }
        if let Ok(objeto) = doc.get_object_mut(*id) {
            if let Ok(dict) = objeto.as_dict_mut() {
                if let Ok(annots) = dict.get_mut(b"Annots") {
                    if let Ok(arr) = annots.as_array_mut() {
                        for indice in remover.iter().rev() {
                            arr.remove(*indice);
                        }
                    }
                }
            }
        }
    }
    // Artigos (`B`) também prendem páginas vizinhas.
    for id in &ids {
        if let Ok(objeto) = doc.get_object_mut(*id) {
            if let Ok(dict) = objeto.as_dict_mut() {
                dict.remove(b"B");
            }
        }
    }
    if let Ok(cat_id) = doc.trailer.get(b"Root").and_then(Object::as_reference) {
        if let Ok(cat) = doc.get_object_mut(cat_id) {
            if let Ok(dict) = cat.as_dict_mut() {
                for chave in [
                    "Outlines",
                    "Names",
                    "Dests",
                    "StructTreeRoot",
                    "AcroForm",
                    "OpenAction",
                ] {
                    dict.remove(chave.as_bytes());
                }
            }
        }
    }
    doc.prune_objects();
    doc.renumber_objects();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)
        .context("não foi possível gravar o pedaço")?;
    Ok(bytes)
}

/// Tamanho em MB com vírgula decimal, sem casas desnecessárias.
fn mb(bytes: u64) -> String {
    let valor = bytes as f64 / 1_000_000.0;
    let texto = format!("{:.2}", valor);
    let texto = texto.trim_end_matches('0').trim_end_matches('.');
    texto.replace('.', ",")
}

#[cfg(test)]
mod testes;
