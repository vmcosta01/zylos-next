//! Prova fixa da leitura de página escaneada (F114.5), com o tesseract de verdade. As páginas são
//! inventadas: três fotos tortas, com sombra e chiado, e uma digitalização boa.
//!
//! Sem o tesseract com o português instalado, os testes avisam e passam; com `ZYLOS_EXIGE_OCR=1`,
//! como no CI, falham.
#![cfg(not(miri))]

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

use zylos_pdf::ocr::{escaneada, Leitor, Leitura};
use zylos_pdf::Pdf;

fn tem_tesseract() -> bool {
    let idiomas = Command::new("tesseract").arg("--list-langs").output();
    let tem = idiomas.is_ok_and(|s| {
        let lista = String::from_utf8_lossy(&s.stdout).into_owned();
        lista.lines().any(|l| l.trim() == "por")
    });
    assert!(
        tem || std::env::var_os("ZYLOS_EXIGE_OCR").is_none(),
        "falta o tesseract com o português (tesseract-ocr e tesseract-ocr-por)"
    );
    if !tem {
        eprintln!("PULADO: falta o tesseract com o português");
    }
    tem
}

fn arquivo(nome: &str) -> PathBuf {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    pasta.join("tests/paginas").join(nome)
}

/// Um PDF A4 com o JPEG na folha inteira e o carimbo por cima, em linhas no rodapé.
fn pdf(imagem: &str, carimbo: &[&str]) -> Pdf {
    let jpeg = std::fs::read(arquivo(imagem)).unwrap();
    // O quadro SOF0 diz a altura e a largura.
    let sof = jpeg.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
    let lado = |i: usize| u16::from_be_bytes([jpeg[sof + i], jpeg[sof + i + 1]]);
    let (altura, largura) = (lado(5), lado(7));
    let mut desenho = "q 595 0 0 842 0 0 cm /I Do Q".to_string();
    for (i, linha) in carimbo.iter().enumerate() {
        desenho.push_str(&format!(
            " BT /F1 7 Tf 30 {} Td ({linha}) Tj ET",
            40 - 9 * i
        ));
    }
    let mut corpo = format!(
        "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
         2 0 obj <</Type /Pages /Kids [3 0 R] /Count 1>> endobj\n\
         3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R \
         /Resources <</Font <</F1 6 0 R>> /XObject <</I 5 0 R>>>>>> endobj\n\
         4 0 obj <</Length {}>> stream\n{desenho}\nendstream endobj\n\
         6 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica>> endobj\n\
         5 0 obj <</Type /XObject /Subtype /Image /Width {largura} /Height {altura} \
         /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /DCTDecode /Length {}>> stream\n",
        desenho.len(),
        jpeg.len()
    )
    .into_bytes();
    corpo.extend(jpeg);
    corpo.extend(b"\nendstream endobj\ntrailer <</Root 1 0 R>>");
    Pdf::abrir(corpo).unwrap()
}

/// Os números do texto, como `18.746,90` e `10/01/2023`, e quantas vezes cada um aparece.
fn numeros(texto: &str) -> HashMap<String, usize> {
    let mut conta = HashMap::new();
    for pedaco in texto.split(|c: char| !c.is_ascii_digit() && !".,/-".contains(c)) {
        let n = pedaco.trim_matches(|c: char| !c.is_ascii_digit());
        if !n.is_empty() {
            *conta.entry(n.to_string()).or_default() += 1;
        }
    }
    conta
}

/// Quantos números da página a leitura acertou.
fn acertos(pagina: &str, lida: &Leitura) -> usize {
    let certo = std::fs::read_to_string(arquivo(&format!("{pagina}.txt"))).unwrap();
    let lidos = numeros(&lida.texto);
    let certos = numeros(&certo);
    let iguais = certos
        .iter()
        .map(|(n, vezes)| vezes.min(lidos.get(n).unwrap_or(&0)));
    iguais.sum()
}

fn ler(leitor: &Leitor, imagem: &str, carimbo: &[&str]) -> Leitura {
    let pdf = pdf(imagem, carimbo);
    assert!(escaneada(&pdf, 0, &pdf.pagina(0).unwrap()), "{imagem}");
    leitor.ler_pagina(&pdf, 0, true).unwrap()
}

/// Cada foto tem um mínimo de números certos, e sem a limpeza nenhuma chega nele: se a limpeza
/// parar de funcionar, este teste acusa.
#[test]
fn a_foto_ruim_e_lida_porque_e_limpa_antes() {
    if !tem_tesseract() {
        return;
    }
    let com = Leitor::novo("tesseract");
    let sem = com.clone().sem_limpeza();
    std::thread::scope(|s| {
        for (pagina, minimo) in [("peticao", 24), ("tabela", 25), ("cheia", 95)] {
            let (com, sem) = (&com, &sem);
            s.spawn(move || {
                let foto = format!("{pagina}-foto.jpg");
                let lida = ler(com, &foto, &[]);
                let n = acertos(pagina, &lida);
                assert!(lida.limpa && n >= minimo, "{pagina}: {n} de {minimo}");
                let n = acertos(pagina, &ler(sem, &foto, &[]));
                assert!(n < minimo, "{pagina} sem a limpeza: {n}");
            });
        }
    });
}

#[test]
fn a_pagina_boa_nao_piora() {
    if !tem_tesseract() {
        return;
    }
    let com = Leitor::novo("tesseract");
    let n = acertos("tabela", &ler(&com, "tabela-boa.jpg", &[]));
    let antes = acertos("tabela", &ler(&com.sem_limpeza(), "tabela-boa.jpg", &[]));
    assert!(n >= 50 && n >= antes, "{n}, e sem a limpeza {antes}");
}

/// O carimbo comprido fazia a página inteira sumir.
#[test]
fn o_carimbo_nao_esconde_a_pagina() {
    if !tem_tesseract() {
        return;
    }
    let carimbo =
        ["Documento inventado, assinado eletronicamente por Fulana de Tal em 01/01/2026"; 4];
    let lida = ler(&Leitor::novo("tesseract"), "cheia-foto.jpg", &carimbo);
    assert!(acertos("cheia", &lida) >= 95);
    assert!(
        !lida.texto.contains("inventado, assinado"),
        "{}",
        lida.texto
    );
    let declaracoes = lida.texto.matches("testemunha número").count();
    assert!(declaracoes >= 13, "{declaracoes} de 14 declarações");
}
