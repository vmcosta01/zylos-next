use super::*;
use lopdf::{dictionary, Document, Object, Stream};

// Página de teste: texto, imagem JPEG opcional, peso em bytes e link opcional.
struct Pagina {
    texto: String,
    imagem: Option<(u32, u32)>,
    peso: usize,
    vai_para: Option<usize>,
}

impl Pagina {
    fn nova(texto: &str) -> Self {
        Pagina {
            texto: texto.to_string(),
            imagem: None,
            peso: 0,
            vai_para: None,
        }
    }

    fn com_imagem(mut self, largura: u32, altura: u32) -> Self {
        self.imagem = Some((largura, altura));
        self
    }

    fn com_peso(mut self, peso: usize) -> Self {
        self.peso = peso;
        self
    }

    fn com_link(mut self, destino: usize) -> Self {
        self.vai_para = Some(destino);
        self
    }
}

// Gerador simples de números pseudoaleatórios, sem crate.
struct Gerador(u64);

impl Gerador {
    fn proximo(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    fn byte(&mut self) -> u8 {
        (self.proximo() & 0xff) as u8
    }
}

// JPEG RGB com ruído pseudoaleatório, codificado com a crate image.
fn jpeg_ruido(largura: u32, altura: u32) -> Vec<u8> {
    let mut gerador = Gerador(0x9e37_79b9_7f4a_7c15 ^ ((largura as u64) << 32) ^ altura as u64);
    let mut imagem = image::RgbImage::new(largura, altura);
    for pixel in imagem.pixels_mut() {
        *pixel = image::Rgb([gerador.byte(), gerador.byte(), gerador.byte()]);
    }
    let mut saida = std::io::Cursor::new(Vec::new());
    let mut codificador = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut saida, 80);
    if codificador.encode_image(&imagem).is_err() {
        return Vec::new();
    }
    saida.into_inner()
}

// Stream de imagem DeviceGray sem filtro e incompressível, com `peso` bytes.
fn imagem_peso(peso: usize) -> Stream {
    let mut gerador = Gerador(0x2545_f491_4f6c_dd1d ^ peso as u64);
    let mut bytes = Vec::with_capacity(peso);
    for _ in 0..peso {
        bytes.push(gerador.byte());
    }
    let dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => peso as i64,
        "Height" => 1,
        "ColorSpace" => "DeviceGray",
        "BitsPerComponent" => 8,
    };
    Stream::new(dict, bytes)
}

// Monta um PDF com Resources (fonte F1) herdado do nó Pages.
fn pdf(paginas: &[Pagina]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let fonte_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let recursos_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => fonte_id },
    });
    let pages_id = doc.new_object_id();
    let mut ids: Vec<lopdf::ObjectId> = Vec::new();
    for pagina in paginas {
        let mut conteudo: Vec<u8> = Vec::new();
        conteudo.extend_from_slice(b"BT /F1 12 Tf 72 720 Td (");
        conteudo.extend_from_slice(pagina.texto.as_bytes());
        conteudo.extend_from_slice(b") Tj ET");
        let mut dict = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        };
        let mut imagens = lopdf::Dictionary::new();
        if let Some((largura, altura)) = pagina.imagem {
            let bytes = jpeg_ruido(largura, altura);
            let imagem_id = doc.add_object(Stream::new(
                dictionary! {
                    "Type" => "XObject",
                    "Subtype" => "Image",
                    "Width" => largura,
                    "Height" => altura,
                    "ColorSpace" => "DeviceRGB",
                    "BitsPerComponent" => 8,
                    "Filter" => "DCTDecode",
                },
                bytes,
            ));
            conteudo.extend_from_slice(b"q 200 0 0 200 72 72 cm /Im1 Do Q");
            imagens.set("Im1", imagem_id);
        }
        if pagina.peso > 0 {
            let imagem_id = doc.add_object(imagem_peso(pagina.peso));
            conteudo.extend_from_slice(b"q 200 0 0 200 72 72 cm /Im2 Do Q");
            imagens.set("Im2", imagem_id);
        }
        // Página sem imagem fica sem Resources próprio: herda a fonte de Pages.
        if !imagens.is_empty() {
            dict.set(
                "Resources",
                dictionary! { "Font" => dictionary! { "F1" => fonte_id }, "XObject" => imagens },
            );
        }
        let conteudo_id = doc.add_object(Stream::new(
            dictionary! { "Length" => conteudo.len() as i64 },
            conteudo,
        ));
        dict.set("Contents", conteudo_id);
        if let Some(destino) = pagina.vai_para {
            let anot_id = doc.add_object(dictionary! {
                "Type" => "Annot",
                "Subtype" => "Link",
                "Rect" => vec![72.into(), 72.into(), 200.into(), 100.into()],
                "Border" => vec![0.into(), 0.into(), 1.into()],
                "Dest" => vec![(destino as i64).into()],
            });
            dict.set("Annots", vec![anot_id.into()]);
        }
        let id = doc.add_object(dict);
        ids.push(id);
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => ids.iter().map(|id| Object::Reference(*id)).collect::<Vec<_>>(),
            "Count" => paginas.len() as i64,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Resources" => recursos_id,
        }),
    );
    let catalogo_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalogo_id);
    let mut bytes = Vec::new();
    if doc.save_to(&mut bytes).is_err() {
        return Vec::new();
    }
    bytes
}

// Texto de cada página, na ordem, lendo o conteúdo da página.
fn textos_do_pdf(pdf: &[u8]) -> Vec<String> {
    let doc = Document::load_mem(pdf).unwrap();
    let mut textos = Vec::new();
    for (_, id) in doc.get_pages() {
        let conteudo = doc.get_page_content(id).unwrap();
        let texto = String::from_utf8_lossy(&conteudo).into_owned();
        let inicio = texto.find('(').map(|i| i + 1).unwrap_or(0);
        let fim = texto[inicio..]
            .find(')')
            .map(|i| inicio + i)
            .unwrap_or(texto.len());
        textos.push(texto[inicio..fim].to_string());
    }
    textos
}

// Acha a fonte F1 pela página ou por um ancestral, como o PJe faria.
fn fonte_f1_achavel(doc: &Document, pagina: lopdf::ObjectId) -> bool {
    let mut atual = Some(pagina);
    for _ in 0..=50 {
        let Some(id) = atual else { return false };
        let Ok(objeto) = doc.get_object(id) else {
            return false;
        };
        let Ok(dict) = objeto.as_dict() else {
            return false;
        };
        if let Ok(recursos) = dict.get(b"Resources") {
            let recursos = resolver_local(doc, recursos);
            if let Ok(dict_recursos) = recursos.as_dict() {
                if let Ok(fonte) = dict_recursos.get(b"Font") {
                    let fonte = resolver_local(doc, fonte);
                    if let Ok(dict_fonte) = fonte.as_dict() {
                        if dict_fonte.get(b"F1").is_ok() {
                            return true;
                        }
                    }
                }
            }
        }
        atual = dict.get(b"Parent").ok().and_then(|v| v.as_reference().ok());
    }
    false
}

fn resolver_local(doc: &Document, valor: &Object) -> Object {
    let mut atual = valor.clone();
    for _ in 0..50 {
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

#[test]
fn cabe_no_limite_devolve_bytes_identicos() {
    let original = pdf(&[Pagina::nova("primeira"), Pagina::nova("segunda")]);
    let (pedacos, avisos) = preparar(&original, 1_000_000).unwrap();
    assert_eq!(pedacos.len(), 1);
    assert_eq!(pedacos[0].bytes, original);
    assert_eq!(pedacos[0].pagina_inicio, 1);
    assert_eq!(pedacos[0].pagina_fim, 2);
    assert!(avisos.is_empty());
}

#[test]
fn dez_paginas_pesadas_dividem_dentro_do_limite() {
    let paginas: Vec<Pagina> = (1..=10)
        .map(|n| Pagina::nova(&format!("pagina {n}")).com_peso(30_000))
        .collect();
    let original = pdf(&paginas);
    let (pedacos, _avisos) = preparar(&original, 100_000).unwrap();
    assert!(pedacos.len() > 1);
    let mut esperado = 1;
    for pedaco in &pedacos {
        assert!((pedaco.bytes.len() as u64) <= 100_000);
        assert_eq!(pedaco.pagina_inicio, esperado);
        assert!(pedaco.pagina_fim >= pedaco.pagina_inicio);
        esperado = pedaco.pagina_fim + 1;
    }
    assert_eq!(esperado, 11);
    let mut textos: Vec<String> = Vec::new();
    for pedaco in &pedacos {
        textos.extend(textos_do_pdf(&pedaco.bytes));
    }
    let esperados: Vec<String> = (1..=10).map(|n| format!("pagina {n}")).collect();
    assert_eq!(textos, esperados);
    for pedaco in &pedacos {
        let doc = Document::load_mem(&pedaco.bytes).unwrap();
        assert!(doc
            .get_pages()
            .values()
            .all(|id| fonte_f1_achavel(&doc, *id)));
    }
    provar(&original, &pedacos).unwrap();
}

#[test]
fn links_entre_paginas_ficam_dentro_do_limite() {
    let paginas: Vec<Pagina> = (1..=10)
        .map(|n| {
            Pagina::nova(&format!("pagina {n}"))
                .com_peso(30_000)
                .com_link(((n % 10) + 1) as usize)
        })
        .collect();
    let original = pdf(&paginas);
    let (pedacos, _avisos) = preparar(&original, 100_000).unwrap();
    assert!(pedacos.len() > 1);
    for pedaco in &pedacos {
        assert!((pedaco.bytes.len() as u64) <= 100_000);
    }
    provar(&original, &pedacos).unwrap();
}

#[test]
fn pagina_unica_maior_que_o_limite_sai_inteira_com_aviso() {
    let paginas = vec![
        Pagina::nova("vizinha antes"),
        Pagina::nova("gigante").com_peso(150_000),
        Pagina::nova("vizinha depois"),
    ];
    let original = pdf(&paginas);
    let (pedacos, avisos) = preparar(&original, 100_000).unwrap();
    assert_eq!(pedacos.len(), 3);
    assert_eq!(pedacos[0].pagina_inicio, 1);
    assert_eq!(pedacos[0].pagina_fim, 1);
    assert_eq!(pedacos[1].pagina_inicio, 2);
    assert_eq!(pedacos[1].pagina_fim, 2);
    assert_eq!(pedacos[2].pagina_inicio, 3);
    assert_eq!(pedacos[2].pagina_fim, 3);
    assert!(avisos.iter().any(|a| a.contains("página 2")));
    assert_eq!(
        textos_do_pdf(&pedacos[0].bytes),
        vec!["vizinha antes".to_string()]
    );
    assert_eq!(
        textos_do_pdf(&pedacos[1].bytes),
        vec!["gigante".to_string()]
    );
    assert_eq!(
        textos_do_pdf(&pedacos[2].bytes),
        vec!["vizinha depois".to_string()]
    );
}

#[test]
fn provar_recusa_paginas_trocadas() {
    let original = pdf(&[Pagina::nova("um"), Pagina::nova("dois")]);
    let trocado = pdf(&[Pagina::nova("dois"), Pagina::nova("um")]);
    let pedacos = vec![Pedaco {
        bytes: trocado,
        pagina_inicio: 1,
        pagina_fim: 2,
    }];
    assert!(provar(&original, &pedacos).is_err());
}

#[test]
fn provar_recusa_pagina_faltando_no_fim() {
    let original = pdf(&[Pagina::nova("um"), Pagina::nova("dois")]);
    let (pedacos, _) = preparar(&original, 1_000_000).unwrap();
    let pedacos = vec![Pedaco {
        bytes: pedacos[0].bytes.clone(),
        pagina_inicio: 1,
        pagina_fim: 1,
    }];
    assert!(provar(&original, &pedacos).is_err());
}

#[test]
fn provar_recusa_pagina_repetida() {
    let original = pdf(&[Pagina::nova("um"), Pagina::nova("dois")]);
    let (pedacos, _) = preparar(&original, 1_000_000).unwrap();
    let repetido = vec![
        Pedaco {
            bytes: pedacos[0].bytes.clone(),
            pagina_inicio: 1,
            pagina_fim: 1,
        },
        Pedaco {
            bytes: pedacos[0].bytes.clone(),
            pagina_inicio: 1,
            pagina_fim: 1,
        },
    ];
    assert!(provar(&original, &repetido).is_err());
}

#[test]
fn provar_recusa_texto_diferente() {
    let original = pdf(&[Pagina::nova("um"), Pagina::nova("dois")]);
    let outro = pdf(&[Pagina::nova("um"), Pagina::nova("tres")]);
    let pedacos = vec![Pedaco {
        bytes: outro,
        pagina_inicio: 1,
        pagina_fim: 2,
    }];
    assert!(provar(&original, &pedacos).is_err());
}

#[test]
fn lixo_cortado_e_com_senha_sao_recusados_com_motivos_diferentes() {
    let erro_lixo = examinar(b"isto nao e um pdf")
        .err()
        .map(|e| e.to_string())
        .unwrap();
    let original = pdf(&[Pagina::nova("um")]);
    let metade = original.len() / 2;
    let erro_cortado = examinar(&original[..metade])
        .err()
        .map(|e| e.to_string())
        .unwrap();
    let mut doc = Document::with_version("1.5");
    doc.trailer
        .set("Encrypt", dictionary! { "Filter" => "StdCF" });
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let erro_senha = examinar(&bytes).err().map(|e| e.to_string()).unwrap();
    assert_ne!(erro_lixo, erro_cortado);
    assert_ne!(erro_lixo, erro_senha);
    assert_ne!(erro_cortado, erro_senha);
}

#[test]
fn imagem_de_3000_por_2000_encolhe_e_a_prova_passa() {
    let original = pdf(&[Pagina::nova("com imagem").com_imagem(3000, 2000)]);
    let (pedacos, _avisos) = preparar(&original, 1_000_000).unwrap();
    assert_eq!(pedacos.len(), 1);
    let doc = Document::load_mem(&pedacos[0].bytes).unwrap();
    let mut maior = 0u32;
    for objeto in doc.objects.values() {
        if let Ok(stream) = objeto.as_stream() {
            if let Ok(largura) = stream.dict.get(b"Width").and_then(|v| v.as_i64()) {
                if let Ok(altura) = stream.dict.get(b"Height").and_then(|v| v.as_i64()) {
                    if largura > 0 && altura > 0 {
                        maior = maior.max(largura as u32).max(altura as u32);
                    }
                }
            }
        }
    }
    assert_eq!(maior, 2339);
    provar(&original, &pedacos).unwrap();
}

#[test]
fn imagem_em_pe_2000_por_3000_encolhe() {
    let original = pdf(&[Pagina::nova("em pe").com_imagem(2000, 3000)]);
    let (pedacos, _avisos) = preparar(&original, 1_000_000).unwrap();
    assert_eq!(pedacos.len(), 1);
    let doc = Document::load_mem(&pedacos[0].bytes).unwrap();
    let mut maior = 0u32;
    for objeto in doc.objects.values() {
        if let Ok(stream) = objeto.as_stream() {
            if let Ok(largura) = stream.dict.get(b"Width").and_then(|v| v.as_i64()) {
                if let Ok(altura) = stream.dict.get(b"Height").and_then(|v| v.as_i64()) {
                    if largura > 0 && altura > 0 {
                        maior = maior.max(largura as u32).max(altura as u32);
                    }
                }
            }
        }
    }
    assert_eq!(maior, 2339);
    provar(&original, &pedacos).unwrap();
}

#[test]
fn resources_herdado_sobrevive_em_cada_pedaco() {
    let paginas: Vec<Pagina> = (1..=10)
        .map(|n| Pagina::nova(&format!("pagina {n}")).com_peso(30_000))
        .collect();
    let original = pdf(&paginas);
    let (pedacos, _avisos) = preparar(&original, 100_000).unwrap();
    assert!(pedacos.len() > 1);
    for pedaco in &pedacos {
        let doc = Document::load_mem(&pedaco.bytes).unwrap();
        for (_, id) in doc.get_pages() {
            assert!(fonte_f1_achavel(&doc, id));
        }
    }
}
