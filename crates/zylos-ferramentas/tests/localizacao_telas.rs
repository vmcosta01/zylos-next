//! F29 29.D1/29.D2: mede a localização nas 20 telas rotuladas de `evals/mobile/telas/`.
//!
//! Acerto = o ponto escolhido cai dentro da caixa certa do alvo. Só com a árvore roda sempre
//! (linha de base); árvore + OCR roda com a feature `ocr` e os modelos em `ZYLOS_OCR_MODELOS`.
//! `ZYLOS_ATUALIZAR_MEDIDAS=1` grava `evals/mobile/medidas.json`.
//! Rascunho: claude-sonnet-5-5 via GhostCLI; ajustado pelo coordenador.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zylos_ferramentas::mobile::localizar::{localizar, Fonte, LeitorTexto};
use zylos_ferramentas::mobile::{ler_tela, Alvo};

/// Telas em que o alvo só existe na imagem (WebView, canvas, Flutter, banner).
const SO_NA_IMAGEM: [&str; 6] = [
    "05-webview-cookies",
    "06-jogo-canvas",
    "07-banner-imagem",
    "13-flutter",
    "14-mapa",
    "18-webview-acento",
];

fn pasta() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/mobile")
}

#[derive(Deserialize)]
struct Telas {
    telas: Vec<Tela>,
}

#[derive(Deserialize)]
struct Tela {
    nome: String,
    alvo: String,
    caixa: [i32; 4],
}

#[derive(Serialize)]
struct ResultadoTela {
    nome: String,
    acertou: bool,
    fonte: Option<Fonte>,
    ponto: Option<(i32, i32)>,
}

#[derive(Serialize)]
struct Medida {
    acertos: usize,
    total: usize,
    por_tela: Vec<ResultadoTela>,
}

fn telas() -> Vec<Tela> {
    let t = std::fs::read_to_string(pasta().join("telas/telas.yaml")).unwrap();
    serde_yaml::from_str::<Telas>(&t).unwrap().telas
}

fn dentro(p: (i32, i32), c: [i32; 4]) -> bool {
    p.0 >= c[0] && p.0 < c[2] && p.1 >= c[1] && p.1 < c[3]
}

fn medir(leitor: Option<&dyn LeitorTexto>) -> Medida {
    let telas = telas();
    let mut por_tela = Vec::new();
    for t in &telas {
        let base = pasta().join("telas");
        let xml = std::fs::read_to_string(base.join(format!("{}.xml", t.nome))).unwrap();
        let lido = leitor.map(|l| {
            let png = std::fs::read(base.join(format!("{}.png", t.nome))).unwrap();
            l.ler(&png)
                .unwrap_or_else(|e| panic!("tela {}: {e}", t.nome))
        });
        let achado = localizar(
            &ler_tela(&xml),
            &Alvo::Texto(t.alvo.clone()),
            lido.as_deref(),
        );
        por_tela.push(ResultadoTela {
            nome: t.nome.clone(),
            acertou: achado.as_ref().is_some_and(|l| dentro(l.ponto, t.caixa)),
            fonte: achado.as_ref().map(|l| l.fonte),
            ponto: achado.map(|l| l.ponto),
        });
    }
    Medida {
        acertos: por_tela.iter().filter(|r| r.acertou).count(),
        total: telas.len(),
        por_tela,
    }
}

fn imprimir(m: &Medida, rotulo: &str) {
    eprintln!("== {rotulo}: {}/{} ==", m.acertos, m.total);
    for r in &m.por_tela {
        let ok = if r.acertou { "ok" } else { "ERRO" };
        eprintln!("{:<22} {ok:<5} {:?} {:?}", r.nome, r.fonte, r.ponto);
    }
}

/// SHA-256 dos modelos do OCR usados na medida (a medida só vale com estes arquivos).
fn modelos() -> serde_json::Value {
    use sha2::{Digest, Sha256};
    let Ok(p) = std::env::var("ZYLOS_OCR_MODELOS") else {
        return serde_json::Value::Null;
    };
    let mut m = serde_json::Map::new();
    for n in ["text-detection.onnx", "text-recognition.onnx"] {
        if let Ok(b) = std::fs::read(Path::new(&p).join(n)) {
            m.insert(n.into(), hex::encode(Sha256::digest(&b)).into());
        }
    }
    m.into()
}

/// Grava a medida; sem OCR, mantém o `arvore_ocr` que já estava no arquivo.
fn gravar(so_arvore: &Medida, com_ocr: Option<(&Medida, String)>) {
    if std::env::var("ZYLOS_ATUALIZAR_MEDIDAS").as_deref() != Ok("1") {
        return;
    }
    let caminho = pasta().join("medidas.json");
    let anterior: serde_json::Value = std::fs::read_to_string(&caminho)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let arvore_ocr = match com_ocr {
        Some((m, leitor)) => serde_json::json!({
            "acertos": m.acertos, "leitor": leitor, "modelos": modelos(), "por_tela": m.por_tela
        }),
        None => anterior.get("arvore_ocr").cloned().unwrap_or_default(),
    };
    let dados = serde_json::json!({
        "data": chrono::Utc::now().format("%Y-%m-%d").to_string(),
        "telas": so_arvore.total,
        "so_arvore": {"acertos": so_arvore.acertos, "por_tela": so_arvore.por_tela},
        "arvore_ocr": arvore_ocr,
    });
    std::fs::write(
        &caminho,
        serde_json::to_string_pretty(&dados).unwrap() + "\n",
    )
    .unwrap();
    eprintln!("medida gravada em {}", caminho.display());
}

#[test]
fn so_arvore_linha_de_base() {
    let m = medir(None);
    imprimir(&m, "só árvore");
    assert_eq!(m.total, 20);
    for r in &m.por_tela {
        let na_arvore = !SO_NA_IMAGEM.contains(&r.nome.as_str());
        assert_eq!(
            r.acertou, na_arvore,
            "tela {}: {:?} {:?}",
            r.nome, r.fonte, r.ponto
        );
    }
    assert_eq!(m.acertos, 14);
    if !cfg!(feature = "ocr") {
        gravar(&m, None);
    }
}

#[cfg(feature = "ocr")]
#[test]
fn arvore_mais_ocr() {
    use zylos_ferramentas::mobile::ocr::LeitorOcrs;
    let Some(leitor) = LeitorOcrs::do_ambiente().unwrap() else {
        // Na CI (job "OCR do celular") a medida é obrigatória: sem modelos, falha.
        assert!(
            std::env::var_os("ZYLOS_EXIGIR_OCR").is_none(),
            "ZYLOS_EXIGIR_OCR definido, mas sem ZYLOS_OCR_MODELOS"
        );
        eprintln!("sem ZYLOS_OCR_MODELOS: medida com OCR pulada (defina a pasta dos modelos)");
        return;
    };
    let base = medir(None);
    let m = medir(Some(&leitor));
    imprimir(&m, "árvore + OCR");
    gravar(&base, Some((&m, leitor.nome())));
    assert!(m.acertos >= 19, "precisa de 19 de 20; deu {}", m.acertos);
    assert!(
        m.acertos >= base.acertos + 3,
        "{} não passa da base {} + 3",
        m.acertos,
        base.acertos
    );
}
