//! PDF e DOCX baixados da web viram texto (F69.2), em Rust puro. O arquivo vem de qualquer
//! site: tem limite de tamanho, de páginas, de tempo e de expansão, e um arquivo estranho dá
//! erro ou aviso, nunca silêncio.

use std::fmt::Display;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use pdf_extract::{output_doc_page, Document, Object, PlainTextOutput};
use tokio::sync::Semaphore;
use url::Url;
use zylos_pdf::bomba::{achar, Medida};

/// Páginas de PDF por leitura.
pub const MAX_PAGINAS: usize = 100;
pub const MAX_BYTES: usize = 25 * 1024 * 1024;
const TEMPO_LIMITE: Duration = Duration::from_secs(40);
/// Soma do que os blocos comprimidos de um PDF podem virar.
const TETO_EXPANDIDO: u64 = 200 * 1024 * 1024;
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
    Medida::nova(TETO_EXPANDIDO).conferir(corpo)?;
    let mut doc = sem_panico(|| Document::load_mem(corpo))
        .map_err(|e| format!("não consegui abrir o PDF: {e}"))?;
    if doc.is_encrypted() && sem_panico(|| doc.decrypt("")).is_err() {
        return Err("PDF protegido por senha".into());
    }
    // As imagens não foram medidas: sem conteúdo, ninguém as expande por engano, nem quando
    // uma página diz que a "imagem" é o texto dela. O resto é medido de novo, agora pelo
    // dicionário de verdade: antes de abrir, um bloco podia estar cifrado ou disfarçado.
    let mut medida = Medida::nova(TETO_EXPANDIDO);
    for objeto in doc.objects.values_mut() {
        if let Object::Stream(s) = objeto {
            if eh_imagem(&s.dict) {
                s.set_content(Vec::new());
            } else if let Ok(filtros) = s.filters() {
                let incomum = filtros
                    .iter()
                    .any(|f| matches!(*f, b"ASCII85Decode" | b"LZWDecode"));
                medida.medir(&s.content, incomum)?;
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

fn eh_imagem(d: &pdf_extract::Dictionary) -> bool {
    d.get(b"Subtype")
        .and_then(Object::as_name)
        .is_ok_and(|n| n == b"Image")
        || d.has(b"Width")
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
