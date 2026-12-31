//! PDF e DOCX baixados da web viram texto (F69.2), em Rust puro. O arquivo vem de qualquer
//! site: tem limite de tamanho, de páginas, de tempo e de expansão, e um arquivo estranho dá
//! erro ou aviso, nunca silêncio.

use std::fmt::Display;
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use flate2::read::DeflateDecoder;
use pdf_extract::{output_doc_page, Document, Object, PlainTextOutput};
use tokio::sync::Semaphore;
use url::Url;

/// Páginas de PDF por leitura.
pub const MAX_PAGINAS: usize = 100;
pub const MAX_BYTES: usize = 25 * 1024 * 1024;
const TEMPO_LIMITE: Duration = Duration::from_secs(40);
/// Soma do que os blocos comprimidos de um PDF podem virar.
const TETO_EXPANDIDO: u64 = 200 * 1024 * 1024;
/// O máximo que um byte comprimido vira (Flate).
const PIOR_EXPANSAO: u64 = 1032;
/// Camadas de compressão medidas num bloco; mais que isto não é documento.
const MAX_CAMADAS: usize = 8;
/// Soma dos blocos cifrados que a biblioteca expande ao abrir, ainda comprimidos.
const TETO_CIFRADO: usize = 2 * 1024 * 1024;
const BOMBA: &str = "PDF com conteúdo comprimido grande demais (possível arquivo-bomba)";
/// Leituras ao mesmo tempo. A licença vai com a tarefa: uma presa segura a sua vaga.
static VAGAS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(2)));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Pdf,
    Docx,
}

impl Formato {
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Pdf => "PDF",
            Formato::Docx => "DOCX",
        }
    }
}

fn achar(onde: &[u8], o_que: &[u8]) -> Option<usize> {
    onde.windows(o_que.len()).position(|j| j == o_que)
}

/// Pelos bytes, porque o tipo declarado e o endereço mentem.
pub fn formato(corpo: &[u8]) -> Option<Formato> {
    if achar(&corpo[..corpo.len().min(1024)], b"%PDF-").is_some() {
        return Some(Formato::Pdf);
    }
    (corpo.starts_with(b"PK\x03\x04") && achar(corpo, b"word/document.xml").is_some())
        .then_some(Formato::Docx)
}

/// O tipo ou o endereço parecem de documento? Só para escolher o limite antes de baixar.
pub fn parece_documento(tipo: &str, url: &Url) -> bool {
    let tipo = tipo.to_ascii_lowercase();
    let caminho = url.path().to_ascii_lowercase();
    tipo.contains("application/pdf")
        || tipo.contains("wordprocessingml.document")
        // Muito site entrega o PDF só como "arquivo".
        || tipo.contains("octet-stream")
        || caminho.ends_with(".pdf")
        || caminho.ends_with(".docx")
}

#[derive(Debug)]
pub struct Lido {
    pub formato: Formato,
    pub titulo: String,
    pub texto: String,
    /// Total de páginas do PDF e o trecho lido; 0 no DOCX.
    pub paginas: usize,
    pub primeira: usize,
    pub ultima: usize,
    pub avisos: Vec<String>,
}

/// `pagina_inicial` começa em 1 e só vale para PDF.
pub async fn ler(corpo: Vec<u8>, formato: Formato, pagina_inicial: usize) -> Result<Lido, String> {
    let leitura = async {
        let vaga = VAGAS
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| e.to_string())?;
        let prazo = Instant::now() + TEMPO_LIMITE;
        tokio::task::spawn_blocking(move || {
            let _vaga = vaga;
            match formato {
                Formato::Pdf => ler_pdf(&corpo, pagina_inicial.max(1), prazo),
                Formato::Docx => ler_docx(&corpo),
            }
        })
        .await
        .map_err(|e| e.to_string())?
    };
    // Folga para o laço de páginas parar sozinho e entregar o que já leu.
    tokio::time::timeout(TEMPO_LIMITE + Duration::from_secs(5), leitura)
        .await
        .map_err(|_| format!("o {} demorou demais para ser lido", formato.nome()))?
}

/// As bibliotecas de PDF entram em pânico com arquivo estranho.
fn sem_panico<T, E: Display>(f: impl FnOnce() -> Result<T, E>) -> Result<T, String> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r.map_err(|e| e.to_string()),
        Err(_) => Err("arquivo estragado".to_string()),
    }
}

fn ler_docx(corpo: &[u8]) -> Result<Lido, String> {
    let texto = sem_panico(|| zylos_word::ler_texto(corpo))
        .map_err(|e| format!("não consegui ler o DOCX: {e}"))?;
    if texto.trim().is_empty() {
        return Err("DOCX sem texto".into());
    }
    let titulo = texto.lines().find_map(|l| l.strip_prefix("# "));
    Ok(Lido {
        formato: Formato::Docx,
        titulo: titulo.unwrap_or_default().trim().to_string(),
        texto,
        paginas: 0,
        primeira: 0,
        ultima: 0,
        avisos: Vec::new(),
    })
}

fn ler_pdf(corpo: &[u8], primeira: usize, prazo: Instant) -> Result<Lido, String> {
    let mut expandido = 0;
    conferir_blocos(corpo, &mut expandido)?;
    let mut doc = sem_panico(|| Document::load_mem(corpo))
        .map_err(|e| format!("não consegui abrir o PDF: {e}"))?;
    if doc.is_encrypted() && sem_panico(|| doc.decrypt("")).is_err() {
        return Err("PDF protegido por senha".into());
    }
    // As imagens não foram medidas: sem conteúdo, ninguém as expande por engano, nem quando
    // uma página diz que a "imagem" é o texto dela. O resto é medido de novo, agora pelo
    // dicionário de verdade: antes de abrir, um bloco podia estar cifrado ou disfarçado.
    let mut expandido = 0;
    for objeto in doc.objects.values_mut() {
        if let Object::Stream(s) = objeto {
            if eh_imagem(&s.dict) {
                s.set_content(Vec::new());
            } else if let Ok(filtros) = s.filters() {
                let incomum = filtros
                    .iter()
                    .any(|f| matches!(*f, b"ASCII85Decode" | b"LZWDecode"));
                medir(&s.content, incomum, &mut expandido)?;
            }
        }
    }
    let total = sem_panico(|| Ok::<_, String>(doc.get_pages().len()))?;
    if total == 0 {
        return Err("PDF sem páginas".into());
    }
    if primeira > total {
        return Err(format!("o PDF tem {total} páginas; peça de 1 a {total}"));
    }
    let mut lido = Lido {
        formato: Formato::Pdf,
        titulo: sem_panico(|| Ok::<_, String>(titulo(&doc))).unwrap_or_default(),
        texto: String::new(),
        paginas: total,
        primeira,
        ultima: primeira,
        avisos: Vec::new(),
    };
    let (mut falhas, mut sem_texto) = (Vec::new(), Vec::new());
    let mut tem_letras = false;
    for n in primeira..=total.min(primeira + MAX_PAGINAS - 1) {
        if n > primeira && Instant::now() >= prazo {
            lido.avisos
                .push(format!("parei na página {} por tempo", n - 1));
            break;
        }
        lido.ultima = n;
        let pagina = sem_panico(|| {
            let mut s = String::new();
            output_doc_page(&doc, &mut PlainTextOutput::new(&mut s), n as u32).map(|()| s)
        });
        match pagina {
            Ok(t) if t.chars().any(char::is_alphanumeric) => {
                tem_letras = true;
                lido.texto
                    .push_str(&format!("[página {n}]\n{}\n\n", arrumar(&t)));
            }
            Ok(_) => sem_texto.push(n),
            Err(_) => falhas.push(n),
        }
    }
    if !tem_letras && falhas.is_empty() {
        let resto = if lido.ultima < total {
            format!(
                "; o PDF tem {total} páginas, e as outras se leem com pagina_inicial={}",
                lido.ultima + 1
            )
        } else {
            String::new()
        };
        return Err(format!(
            "PDF sem texto nas páginas {primeira} a {}: parece escaneado (só imagens); use a \
             leitura com OCR{resto}",
            lido.ultima
        ));
    }
    if !tem_letras {
        return Err("nenhuma página do PDF pôde ser lida".into());
    }
    if !falhas.is_empty() {
        lido.avisos.push(format!(
            "páginas que não puderam ser lidas: {}",
            numeros(&falhas)
        ));
    }
    if !sem_texto.is_empty() {
        lido.avisos.push(format!(
            "páginas sem texto (podem ser imagens escaneadas): {}",
            numeros(&sem_texto)
        ));
    }
    if lido.ultima < total {
        lido.avisos.push(format!(
            "li as páginas {primeira} a {} de {total}; para continuar, peça pagina_inicial={}",
            lido.ultima,
            lido.ultima + 1
        ));
    }
    Ok(lido)
}

fn numeros(paginas: &[usize]) -> String {
    let mut s = paginas
        .iter()
        .take(20)
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    if paginas.len() > 20 {
        s.push_str(&format!(" e mais {}", paginas.len() - 20));
    }
    s
}

/// Sem espaços no fim da linha e no máximo uma linha vazia seguida.
fn arrumar(texto: &str) -> String {
    let mut s = String::new();
    let mut vazias = 0;
    for l in texto.trim().lines().map(str::trim_end) {
        vazias = if l.is_empty() { vazias + 1 } else { 0 };
        if vazias <= 1 {
            s.push_str(l);
            s.push('\n');
        }
    }
    s.trim_end().to_string()
}

fn titulo(doc: &Document) -> String {
    doc.trailer
        .get(b"Info")
        .and_then(|o| doc.dereference(o))
        .and_then(|(_, o)| o.as_dict())
        .and_then(|d| d.get(b"Title"))
        .and_then(|o| doc.dereference(o))
        .and_then(|(_, o)| pdf_extract::decode_text_string(o))
        .map(|t| t.trim().chars().take(200).collect())
        .unwrap_or_default()
}

/// Mede os blocos `stream` antes de a biblioteca abrir o arquivo: ela expande sem limite.
fn conferir_blocos(corpo: &[u8], expandido: &mut u64) -> Result<(), String> {
    let cifrado = achar(&nomes_claros(corpo), b"/Encrypt").is_some();
    let mut cifrados = 0;
    let mut pos = 0;
    while let Some(achado) = achar(&corpo[pos..], b"stream") {
        let palavra = pos + achado;
        pos = palavra + b"stream".len();
        if corpo[..palavra].ends_with(b"end") {
            continue;
        }
        let dados = &corpo[pos..];
        // Espaços e uma quebra de linha só, como a biblioteca: um byte a mais desalinha a medida.
        let espacos = dados.iter().take_while(|b| matches!(b, b' ' | b'\t'));
        let dados = &dados[espacos.count()..];
        let quebras: [&[u8]; 3] = [b"\r\n", b"\n", b"\r"];
        let dados = quebras
            .iter()
            .find_map(|q| dados.strip_prefix(*q))
            .unwrap_or(dados);
        let dicionario = nomes_claros(dicionario_antes(corpo, palavra));
        if cifrado && achar(&dicionario, b"/ObjStm").is_some() {
            // Cifrado, não se deixa medir, e a biblioteca o abre junto com o arquivo.
            cifrados += tamanho_do_bloco(&dicionario, dados);
            if cifrados > TETO_CIFRADO {
                return Err(BOMBA.into());
            }
        }
        // O tamanho declarado pode mentir, e a biblioteca pode acreditar nele: mede até onde
        // o próprio bloco comprimido acaba, não até o `endstream`.
        if !parece_imagem(&dicionario) {
            medir(dados, filtro_incomum(&dicionario), expandido)?;
        }
    }
    Ok(())
}

/// Troca o `#XX` dos nomes pela letra: `/Obj#53tm` vale `/ObjStm`.
fn nomes_claros(bytes: &[u8]) -> Vec<u8> {
    let hexa = |b: Option<&u8>| b.and_then(|b| char::from(*b).to_digit(16));
    let mut claros = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], hexa(bytes.get(i + 1)), hexa(bytes.get(i + 2))) {
            (b'#', Some(a), Some(b)) => {
                claros.push((a * 16 + b) as u8);
                i += 3;
            }
            (b, ..) => {
                claros.push(b);
                i += 1;
            }
        }
    }
    claros
}

/// O maior entre o `/Length` declarado e o `endstream`; com o `/Length` noutro objeto, o resto
/// do arquivo.
fn tamanho_do_bloco(dicionario: &[u8], dados: &[u8]) -> usize {
    let ate_o_fim = achar(dados, b"endstream").unwrap_or(dados.len());
    let texto = String::from_utf8_lossy(dicionario);
    let declarado = texto.split("/Length").skip(1).filter_map(|resto| {
        let mut partes = resto.split(|c: char| !c.is_ascii_alphanumeric());
        let mut partes = partes.by_ref().filter(|p| !p.is_empty());
        let n = partes.next()?.parse::<usize>().ok()?;
        let referencia = partes.nth(1) == Some("R");
        Some(if referencia { dados.len() } else { n })
    });
    declarado.max().unwrap_or(0).max(ate_o_fim).min(dados.len())
}

/// O dicionário logo antes do bloco, até 600 bytes.
fn dicionario_antes(corpo: &[u8], palavra: usize) -> &[u8] {
    let antes = &corpo[palavra.saturating_sub(600)..palavra];
    match antes.windows(4).rposition(|j| j == b" obj") {
        Some(i) => &antes[i..],
        None => antes,
    }
}

/// Imagem não conta: uma figura grande e lisa cabe em pouco e vira muito, e a leitura de texto
/// não a abre. O que a biblioteca expande ao abrir (`ObjStm`, `XRef`) conta sempre; com texto
/// ou comentário no dicionário, que podem esconder outro começo de objeto, também.
fn parece_imagem(dicionario: &[u8]) -> bool {
    let tem = |nome: &[u8]| achar(dicionario, nome).is_some();
    tem(b" obj")
        && tem(b"/Image")
        && tem(b"/Width")
        && !tem(b"/ObjStm")
        && !tem(b"/XRef")
        && !tem(b"(")
        && !tem(b")")
        && !tem(b"%")
}

fn eh_imagem(d: &pdf_extract::Dictionary) -> bool {
    d.get(b"Subtype")
        .and_then(Object::as_name)
        .is_ok_and(|n| n == b"Image")
        || d.has(b"Width")
}

/// Um filtro que não sei medir?
fn filtro_incomum(dicionario: &[u8]) -> bool {
    let filtros: [&[u8]; 5] = [b"/ASCII85", b"/A85", b"/ASCIIHex", b"/AHx", b"/LZW"];
    filtros
        .into_iter()
        .any(|nome| achar(dicionario, nome).is_some())
}

/// Soma em `expandido` quanto o bloco vira, camada por camada de Flate, sem guardar nada.
fn medir(dados: &[u8], incomum: bool, expandido: &mut u64) -> Result<(), String> {
    let mut somar = |n: u64| {
        *expandido += n;
        if *expandido > TETO_EXPANDIDO {
            return Err(BOMBA.to_string());
        }
        Ok(())
    };
    if incomum {
        let fim = achar(dados, b"endstream").unwrap_or(dados.len());
        return somar(fim as u64 * PIOR_EXPANSAO);
    }
    for camadas in 1..=MAX_CAMADAS {
        let mut fluxo: Box<dyn Read> = Box::new(dados);
        for _ in 0..camadas {
            fluxo = Box::new(Camada::nova(fluxo));
        }
        let mut pedaco = [0u8; 32 * 1024];
        let mut saiu = false;
        while let Ok(n @ 1..) = fluxo.read(&mut pedaco) {
            saiu = true;
            somar(n as u64)?;
        }
        if !saiu {
            return Ok(());
        }
    }
    Err(BOMBA.into())
}

/// Uma camada de Flate do jeito da biblioteca: ela não exige o cabeçalho zlib (dois bytes) e
/// aproveita o que saiu antes de um defeito.
struct Camada<'a>(DeflateDecoder<Box<dyn Read + 'a>>);

impl<'a> Camada<'a> {
    fn nova(mut dentro: Box<dyn Read + 'a>) -> Self {
        let _ = dentro.read_exact(&mut [0u8; 2]);
        Camada(DeflateDecoder::new(dentro))
    }
}

impl Read for Camada<'_> {
    fn read(&mut self, saida: &mut [u8]) -> std::io::Result<usize> {
        Ok(self.0.read(saida).unwrap_or(0))
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use pdf_extract::{dictionary, Stream};
    use std::io::Write;

    /// PDF mínimo, uma string por página (vazia = página em branco).
    pub(crate) fn pdf(paginas: &[&str], titulo: &str) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let raiz = doc.new_object_id();
        let fonte = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let filhas: Vec<Object> = paginas
            .iter()
            .map(|t| {
                let desenho = if t.is_empty() {
                    String::new()
                } else {
                    format!("BT /F1 12 Tf 72 720 Td ({t}) Tj ET")
                };
                let conteudo = doc.add_object(Stream::new(dictionary! {}, desenho.into_bytes()));
                doc.add_object(dictionary! {
                    "Type" => "Page", "Parent" => raiz, "Contents" => conteudo,
                })
                .into()
            })
            .collect();
        let total = filhas.len() as i64;
        doc.objects.insert(
            raiz,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => filhas, "Count" => total,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
            }),
        );
        let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => raiz });
        doc.trailer.set("Root", catalogo);
        let info = doc.add_object(dictionary! { "Title" => Object::string_literal(titulo) });
        doc.trailer.set("Info", info);
        doc.compress();
        let mut saida = Vec::new();
        doc.save_to(&mut saida).unwrap();
        saida
    }

    fn comprimir(escrever: impl FnOnce(&mut dyn Write)) -> Vec<u8> {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        escrever(&mut z);
        z.finish().unwrap()
    }

    fn zeros() -> Vec<u8> {
        comprimir(|w| {
            let mb = vec![0u8; 1024 * 1024];
            for _ in 0..210 {
                w.write_all(&mb).unwrap();
            }
        })
    }

    fn com_bloco(dicionario: &str, bloco: &[u8]) -> Vec<u8> {
        let mut c = format!("%PDF-1.5\n1 0 obj\n<< {dicionario} >>\nstream\n").into_bytes();
        c.extend_from_slice(bloco);
        c.extend_from_slice(b"\nendstream\nendobj\n");
        c
    }

    #[tokio::test]
    async fn le_o_pdf_pagina_a_pagina() {
        let p = pdf(
            &["Primeira parte", "Segunda parte", "Terceira parte"],
            "Edital 7",
        );
        assert_eq!(formato(&p), Some(Formato::Pdf));
        let l = ler(p.clone(), Formato::Pdf, 0).await.unwrap();
        assert_eq!((l.titulo.as_str(), l.paginas), ("Edital 7", 3));
        assert!(
            l.texto.starts_with("[página 1]\nPrimeira parte"),
            "{}",
            l.texto
        );
        assert!(l.avisos.is_empty(), "{:?}", l.avisos);

        let l = ler(p.clone(), Formato::Pdf, 2).await.unwrap();
        assert_eq!((l.primeira, l.ultima), (2, 3));
        assert!(!l.texto.contains("Primeira") && l.texto.contains("Terceira"));

        let e = ler(p, Formato::Pdf, 4).await.unwrap_err();
        assert!(e.contains("tem 3 páginas"), "{e}");
    }

    #[tokio::test]
    async fn pdf_longo_diz_de_onde_continuar() {
        let l = ler(pdf(&["texto"; MAX_PAGINAS + 1], ""), Formato::Pdf, 1)
            .await
            .unwrap();
        assert_eq!(l.ultima, MAX_PAGINAS);
        assert!(l.avisos[0].contains("pagina_inicial=101"), "{:?}", l.avisos);
    }

    #[tokio::test]
    async fn pagina_sem_texto_e_avisada() {
        let l = ler(pdf(&["um", "", "tres"], ""), Formato::Pdf, 1)
            .await
            .unwrap();
        assert!(l.avisos[0].ends_with("escaneadas): 2"), "{:?}", l.avisos);
        let e = ler(pdf(&["", ""], ""), Formato::Pdf, 1).await.unwrap_err();
        assert!(e.contains("escaneado"), "{e}");
    }

    #[tokio::test]
    async fn arquivo_estragado_da_erro() {
        for lixo in ["%PDF-1.4 lixo", "%PDF-1.5\nstream", "%PDF-"] {
            assert!(ler(lixo.into(), Formato::Pdf, 1).await.is_err(), "{lixo}");
        }
        let mut cortado = pdf(&["texto"; 5], "");
        cortado.truncate(cortado.len() / 2);
        let _ = ler(cortado, Formato::Pdf, 1).await;
        assert!(
            ler(b"PK\x03\x04word/document.xml".to_vec(), Formato::Docx, 1)
                .await
                .is_err()
        );
    }

    /// Figura lisa de um artigo real: pequena no arquivo, enorme aberta.
    #[tokio::test]
    async fn imagem_grande_nao_e_bomba_nem_e_aberta() {
        let mut doc = Document::load_mem(&pdf(&["Artigo com figura"], "")).unwrap();
        doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => 20000, "Height" => 11000,
                "Filter" => "FlateDecode",
            },
            zeros(),
        ));
        let mut p = Vec::new();
        doc.save_to(&mut p).unwrap();
        let l = ler(p, Formato::Pdf, 1).await.unwrap();
        assert!(l.texto.contains("Artigo com figura"), "{}", l.texto);

        // Disfarçada de imagem, mas aberta junto com o arquivo.
        let p = com_bloco(
            "/Type /ObjStm /Subtype /Image /Width 1 /Filter /FlateDecode",
            &zeros(),
        );
        let e = ler(p, Formato::Pdf, 1).await.unwrap_err();
        assert!(e.contains("grande demais"), "{e}");
    }

    #[tokio::test]
    async fn arquivo_bomba_e_recusado() {
        let simples = zeros();
        let dupla = comprimir(|w| w.write_all(&simples).unwrap());
        let ascii = vec![b'z'; 300 * 1024];
        let mut com_espacos = b"%PDF-1.5\n1 0 obj\n<</Filter /FlateDecode>>\nstream \t\n".to_vec();
        com_espacos.extend_from_slice(&simples);
        let mut sem_cabecalho = simples.clone();
        sem_cabecalho[..2].copy_from_slice(b"\nx");
        let funda = (0..4).fold(simples.clone(), |b, _| {
            comprimir(|w| w.write_all(&b).unwrap())
        });
        for corpo in [
            com_bloco("/Filter /FlateDecode", &simples),
            com_bloco("/Length 5 /Filter /FlateDecode", &simples),
            com_bloco("/Filter [/FlateDecode /FlateDecode]", &dupla),
            com_bloco("/Filter [/ASCII85Decode /FlateDecode]", &ascii),
            com_bloco("/Filter /FlateDecode", &sem_cabecalho),
            com_espacos,
            com_bloco(&format!("/Filter [{}]", "/FlateDecode ".repeat(5)), &funda),
            com_bloco(
                "/Type /Obj#53tm /Subtype /Image /Width 1 /Filter /FlateDecode",
                &simples,
            ),
            com_bloco(
                "/Type /ObjStm /X ( obj /Image /Width) /Filter /FlateDecode",
                &simples,
            ),
        ] {
            let e = ler(corpo, Formato::Pdf, 1).await.unwrap_err();
            assert!(e.contains("grande demais"), "{e}");
        }
    }

    /// O conteúdo da página diz que é imagem só num dicionário de dentro.
    #[tokio::test]
    async fn bloco_disfarcado_e_medido_depois_de_abrir() {
        let mut doc = Document::load_mem(&pdf(&["texto"], "")).unwrap();
        doc.add_object(Stream::new(
            dictionary! {
                "Filter" => "FlateDecode",
                "X" => dictionary! { "Subtype" => "Image", "Width" => 1 },
            },
            zeros(),
        ));
        let mut p = Vec::new();
        doc.save_to(&mut p).unwrap();
        let e = ler(p, Formato::Pdf, 1).await.unwrap_err();
        assert!(e.contains("grande demais"), "{e}");
    }

    #[test]
    fn bloco_cifrado_que_abre_junto_tem_limite() {
        let cifrado = |dicionario: &str, tamanho: usize| {
            let mut p = com_bloco(dicionario, &vec![b'x'; tamanho]);
            p.extend_from_slice(b"trailer << /Encryp#74 9 0 R >>");
            conferir_blocos(&p, &mut 0)
        };
        assert!(cifrado("/Type /ObjStm /Length 1000", 1000).is_ok());
        assert!(cifrado("/Type /ObjStm /Length 5", TETO_CIFRADO + 1).is_err());
        assert!(cifrado("/Length 5", TETO_CIFRADO + 1).is_ok());

        let conta = |d: &str| tamanho_do_bloco(d.as_bytes(), b"abendstreamcdefghij");
        assert_eq!(conta("<</Length 9>>"), 9);
        assert_eq!(conta("<</Length 1>>"), 2);
        assert_eq!(conta("<</Length 7 0 R>>"), 19);
    }

    #[test]
    fn formato_pelos_bytes_e_limite_pelo_nome() {
        assert_eq!(
            formato(b"PK\x03\x04..word/document.xml.."),
            Some(Formato::Docx)
        );
        assert_eq!(formato(b"PK\x03\x04..xl/workbook.xml.."), None);
        assert_eq!(formato(b"<html>%PDF</html>"), None);
        assert_eq!(formato(b""), None);
        let u = |s: &str| Url::parse(s).unwrap();
        assert!(parece_documento("text/html", &u("https://x.com/a.PDF?b=1")));
        assert!(parece_documento("Application/PDF", &u("https://x.com/a")));
        assert!(!parece_documento("text/html", &u("https://x.com/a?f=.pdf")));
    }
}
