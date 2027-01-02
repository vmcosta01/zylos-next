//! O texto do PDF página por página, com as colunas no lugar. Nada sai da máquina.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use zylos_juridico::cobertura::{
    IMAGEM_POR_LER, IMAGEM_SEM_LEITURA, IMAGEM_SEM_OCR, LIDA_DA_IMAGEM,
};
use zylos_pdf::modelo::Releitura;
use zylos_pdf::ocr::{escaneada, ler_paginas, ErroOcr, Leitor};
use zylos_pdf::{Pagina, Pdf};

/// O texto de cada página, sem ler o que é imagem. A que não pôde ser lida sai vazia, como a
/// digitalizada.
pub fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    let pdf = Pdf::abrir(abrir(arquivo)?).map_err(anyhow::Error::msg)?;
    Ok(capturar(&pdf).iter().map(Pagina::com_colunas).collect())
}

/// O texto de cada página, com a escaneada lida da imagem e marcada com [`LIDA_DA_IMAGEM`]
/// (F114.3). Autos grandes não cabem em `tempo`: a página que faltou sai com [`IMAGEM_POR_LER`],
/// e a próxima chamada com o mesmo arquivo continua dali.
pub fn paginas_lidas(arquivo: &Path, tempo: Duration) -> Result<Vec<String>> {
    com_leitor(arquivo, tempo, &Leitor::do_ambiente())
}

fn com_leitor(arquivo: &Path, tempo: Duration, leitor: &Leitor) -> Result<Vec<String>> {
    let prazo = Instant::now() + tempo;
    let bytes = abrir(arquivo)?;
    let sha256 = Sha256::digest(&bytes).to_vec();
    let acabou = |l: &Lido| l.faltam.is_empty() && (l.incertas.is_empty() || !leitor.tem_modelo());
    if let Some(l) = guardado(&sha256).filter(acabou) {
        return Ok(l.paginas);
    }
    let pdf = Pdf::abrir(bytes).map_err(anyhow::Error::msg)?;
    if guardado(&sha256).is_none() {
        let paginas = capturar(&pdf);
        guardar(Lido {
            sha256: sha256.clone(),
            faltam: em_imagem(&pdf, &paginas),
            incertas: Vec::new(),
            paginas: paginas.iter().map(Pagina::com_colunas).collect(),
        });
    }
    let vez = esperar_a_vez(prazo);
    // Enquanto esperava, outra chamada pode ter lido este arquivo.
    let mut lido = guardado(&sha256).context("o texto do PDF se perdeu: peça de novo")?;
    let pedidos = std::mem::take(&mut lido.faltam);
    let lidas = match &vez {
        Some(_) => ler_paginas(leitor, &pdf, &pedidos, Some(prazo)),
        None => vec![None; pedidos.len()],
    };
    let sem_ocr = lidas.contains(&Some(Err(ErroOcr::SemPrograma)));
    let mut saida = lido.paginas.clone();
    for (pedido, leitura) in pedidos.into_iter().zip(lidas) {
        let i = pedido.0;
        if let Some(Ok(l)) = leitura.as_ref().filter(|_| leitor.tem_modelo()) {
            if l.incerta() {
                let carimbo = lido.paginas[i].clone();
                lido.incertas.push((pedido, l.firmes, carimbo));
            }
        }
        let (da_imagem, acabou) = match leitura {
            Some(Ok(l)) if l.legivel() => (format!("{LIDA_DA_IMAGEM}\n{}", l.texto), true),
            Some(Ok(_)) => (IMAGEM_SEM_LEITURA.to_string(), true),
            _ if sem_ocr => (IMAGEM_SEM_OCR.to_string(), false),
            Some(Err(e)) => {
                tracing::warn!("página {} do PDF não lida da imagem: {e}", i + 1);
                (IMAGEM_SEM_LEITURA.to_string(), true)
            }
            None => (IMAGEM_POR_LER.to_string(), false),
        };
        saida[i] = com_carimbo(&lido.paginas[i], da_imagem);
        if acabou {
            lido.paginas[i].clone_from(&saida[i]);
        } else {
            lido.faltam.push(pedido);
        }
    }
    if vez.is_some() {
        // O modelo fica com o tempo que sobrar; a página que ele não alcançou vai na próxima.
        if leitor.tem_modelo() && lido.faltam.is_empty() {
            reler(leitor, &pdf, &mut lido, prazo);
            saida.clone_from(&lido.paginas);
        }
        guardar(lido);
    }
    Ok(saida)
}

/// Passa pelo modelo do computador as páginas que o tesseract leu sem certeza (F114.4).
fn reler(leitor: &Leitor, pdf: &Pdf, lido: &mut Lido, prazo: Instant) {
    while let Some((pedido, firmes, carimbo)) = lido.incertas.pop() {
        let i = pedido.0;
        match leitor.reler(pdf, pedido, firmes, prazo) {
            Releitura::Lida(texto) => {
                lido.paginas[i] = com_carimbo(&carimbo, format!("{LIDA_DA_IMAGEM}\n{texto}"));
            }
            Releitura::Fica(e) => tracing::warn!("página {} sem o modelo: {e}", i + 1),
            Releitura::Depois(e) => {
                tracing::info!("página {} espera o modelo: {e}", i + 1);
                lido.incertas.push((pedido, firmes, carimbo));
                break;
            }
        }
    }
}

/// O carimbo do tribunal vem antes: é por ele que as peças são separadas.
fn com_carimbo(carimbo: &str, da_imagem: String) -> String {
    match carimbo.trim_end() {
        "" => da_imagem,
        c => format!("{c}\n{da_imagem}"),
    }
}

/// Um documento por vez no OCR: dois juntos tomariam o computador. `None` se a vez não chegou até
/// `prazo`.
fn esperar_a_vez(prazo: Instant) -> Option<MutexGuard<'static, ()>> {
    static VEZ: Mutex<()> = Mutex::new(());
    loop {
        match VEZ.try_lock() {
            Ok(vez) => return Some(vez),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() >= prazo => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// O que já foi lido de um arquivo, e as páginas em imagem que faltam.
#[derive(Clone)]
struct Lido {
    sha256: Vec<u8>,
    paginas: Vec<String>,
    faltam: Vec<(usize, bool)>,
    /// Lidas sem certeza, à espera do modelo: o pedido, as letras firmes e o carimbo da folha.
    incertas: Vec<((usize, bool), usize, String)>,
}

/// Só na memória: o texto dos autos não ganha outra cópia no disco.
static LIDOS: Mutex<VecDeque<Lido>> = Mutex::new(VecDeque::new());

fn guardado(sha256: &[u8]) -> Option<Lido> {
    travar(&LIDOS).iter().find(|l| l.sha256 == sha256).cloned()
}

fn guardar(lido: Lido) {
    const MAXIMO: usize = 16;
    let mut lidos = travar(&LIDOS);
    lidos.retain(|l| l.sha256 != lido.sha256);
    lidos.push_back(lido);
    if lidos.len() > MAXIMO {
        lidos.pop_front();
    }
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn abrir(arquivo: &Path) -> Result<Vec<u8>> {
    std::fs::read(arquivo).context("não consegui abrir o PDF")
}

fn capturar(pdf: &Pdf) -> Vec<Pagina> {
    let pagina = |i| {
        pdf.pagina(i).unwrap_or_else(|e| {
            tracing::warn!("página {} do PDF não lida: {e}", i + 1);
            Pagina::default()
        })
    };
    (0..pdf.paginas()).map(pagina).collect()
}

/// As páginas que precisam do OCR, no formato de [`ler_paginas`]: a escaneada e a que só tem
/// desenho ou letra sem nome.
fn em_imagem(pdf: &Pdf, paginas: &[Pagina]) -> Vec<(usize, bool)> {
    let pedido = |(i, p): (usize, &Pagina)| {
        let desenhada = p.ilegiveis > 0 || !p.figuras.is_empty() || !p.riscos.is_empty();
        if escaneada(pdf, i, p) {
            Some((i, true))
        } else if desenhada && p.com_colunas().trim().is_empty() {
            Some((i, false))
        } else {
            None
        }
    };
    paginas.iter().enumerate().filter_map(pedido).collect()
}

#[cfg(all(test, unix, not(miri)))]
mod testes {
    use super::*;

    /// Duas folhas em imagem, a segunda maior, e o carimbo do PJe nas duas.
    fn autos(pasta: &Path) -> std::path::PathBuf {
        let mut pdf = b"%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
            2 0 obj <</Type /Pages /Kids [3 0 R 4 0 R] /Count 2>> endobj\n\
            7 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica>> endobj\n"
            .to_vec();
        for (n, altura) in [(3, 600), (4, 1000)] {
            let desenho = format!(
                "q 600 0 0 {altura} 0 0 cm /I Do Q BT /F1 8 Tf 20 10 Td (Num. 12345678 - Pag. {n}) Tj ET"
            );
            let pagina = format!(
                "{n} 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 {altura}] \
                 /Contents {} 0 R /Resources <</Font <</F1 7 0 R>> /XObject <</I 8 0 R>>>>>> endobj\n\
                 {} 0 obj <</Length {}>> stream\n{desenho}\nendstream endobj\n",
                n + 2,
                n + 2,
                desenho.len()
            );
            pdf.extend(pagina.as_bytes());
        }
        pdf.extend(
            b"8 0 obj <</Type /XObject /Subtype /Image /Width 300 /Height 400 \
              /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 120000>> stream\n",
        );
        pdf.extend((0..120_000).map(|i| {
            if i / 300 % 20 < 6 && i % 9 < 5 {
                0
            } else {
                255u8
            }
        }));
        pdf.extend(b"\nendstream endobj\ntrailer <</Root 1 0 R>>");
        let arquivo = pasta.join("autos.pdf");
        std::fs::write(&arquivo, pdf).unwrap();
        arquivo
    }

    /// Lê a página pequena e devolve rabisco na grande.
    fn tesseract_falso(pasta: &Path) -> Leitor {
        let programa = pasta.join("tesseract");
        programa_falso(
            &programa,
            "[ $(wc -c) -lt 8000000 ] && t='Recebi R$ 18.746,90 em dinheiro' || t='~'\n\
            printf '5\\t1\\t1\\t1\\t1\\t1\\t0\\t0\\t9\\t9\\t96\\t%s\\n' \"$t\"\n",
        );
        Leitor::novo(programa.to_string_lossy())
    }

    fn programa_falso(programa: &Path, corpo: &str) {
        // Aberto para escrita por este processo, rodá-lo poderia dar "Text file busy".
        let gravou = std::process::Command::new("sh")
            .args([
                "-c",
                "printf '#!/bin/sh\\n%s' \"$2\" > \"$1\" && chmod 755 \"$1\"",
                "sh",
            ])
            .arg(programa)
            .arg(corpo)
            .status();
        assert!(gravou.unwrap().success());
    }

    #[test]
    fn a_pagina_incerta_passa_pelo_modelo() {
        let pasta = tempfile::tempdir().unwrap();
        let mut bytes = std::fs::read(autos(pasta.path())).unwrap();
        // Outro arquivo para a memória, que os testes dividem.
        bytes.extend(b"\n% incerta\n");
        let arquivo = pasta.path().join("incerta.pdf");
        std::fs::write(&arquivo, bytes).unwrap();
        let tesseract = pasta.path().join("tesseract");
        programa_falso(
            &tesseract,
            "cat > /dev/null; printf '5\\t1\\t1\\t1\\t1\\t1\\t0\\t0\\t9\\t9\\t70\\tRecebi R$ 18.146,90\\n'",
        );
        programa_falso(
            &pasta.path().join("llama-mtmd-cli"),
            "echo 'Recebi R$ 18.746,90'",
        );
        for nome in ["leitor.gguf", "mmproj.gguf"] {
            std::fs::write(pasta.path().join(nome), "").unwrap();
        }
        let sem = Leitor::novo(tesseract.to_string_lossy());
        let minuto = Duration::from_secs(60);
        // Em pouco tempo o modelo nem começa, e vale o que o tesseract leu.
        let com = sem.com_modelo(pasta.path());
        let lidas = com_leitor(&arquivo, minuto, &com).unwrap();
        assert!(lidas.iter().all(|p| p.contains("18.146,90")), "{lidas:?}");

        let lidas = com_leitor(&arquivo, 10 * minuto, &com).unwrap();
        for p in &lidas {
            assert!(p.starts_with("Num. 12345678"), "{p}");
            assert!(p.contains(LIDA_DA_IMAGEM) && p.contains("18.746,90"), "{p}");
            assert!(!p.contains("18.146,90"), "{p}");
        }
    }

    #[test]
    fn a_pagina_em_imagem_sai_lida_ou_avisada() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = autos(pasta.path());
        let minuto = Duration::from_secs(60);

        let sem = com_leitor(&arquivo, minuto, &Leitor::novo("/nao/existe/tesseract")).unwrap();
        assert!(sem.iter().all(|p| p.ends_with(IMAGEM_SEM_OCR)), "{sem:?}");

        let leitor = tesseract_falso(pasta.path());
        let sem_tempo = com_leitor(&arquivo, Duration::ZERO, &leitor).unwrap();
        assert!(sem_tempo.iter().all(|p| p.ends_with(IMAGEM_POR_LER)));

        let lidas = com_leitor(&arquivo, minuto, &leitor).unwrap();
        assert!(lidas[0].starts_with("Num. 12345678"), "{lidas:?}");
        assert!(lidas[0].contains(LIDA_DA_IMAGEM) && lidas[0].contains("18.746,90"));
        assert!(lidas[1].ends_with(IMAGEM_SEM_LEITURA));

        // Já lido: nem o tempo nem o programa fazem falta.
        let outra = com_leitor(&arquivo, Duration::ZERO, &Leitor::novo("/nao/existe"));
        assert_eq!(outra.unwrap(), lidas);
        assert!(paginas(&arquivo).unwrap().iter().all(|p| !p.contains('[')));
    }
}
