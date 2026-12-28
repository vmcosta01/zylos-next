//! Banco de 40 perguntas cuja resposta está numa tabela, numa figura ou numa equação (34.7).
//!
//! `evals/rag-figuras/documentos/` tem 4 DOCX e 4 PDF inventados, e `lido/` o texto que o zylos
//! tirou deles (o CI não tem poppler nem tesseract). Acerto = algum dos 5 primeiros trechos é do
//! documento certo e contém tudo o que a pergunta pede. A meta com os modelos de verdade é 80%.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;
use zylos_rag::{Achado, Embeddings, Hash, Indice, Modalidade, Reordenar};

struct Pergunta {
    id: u64,
    documento: String,
    modalidade: String,
    pergunta: String,
    trechos: Vec<String>,
}

fn pasta() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../evals/rag-figuras")
}

/// Sem espaços nem barras de tabela: `(1 + i)` e `(1+i)` são a mesma resposta.
fn junto(s: &str) -> String {
    let fora = |c: &char| !c.is_whitespace() && *c != '|';
    s.chars().filter(fora).collect()
}

fn perguntas() -> Vec<Pergunta> {
    let texto = std::fs::read_to_string(pasta().join("perguntas.jsonl")).unwrap();
    let lidas: Vec<Pergunta> = texto
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            let s = |k: &str| v[k].as_str().unwrap().to_string();
            let trechos = v["trechos"].as_array().unwrap().iter();
            Pergunta {
                id: v["id"].as_u64().unwrap(),
                documento: s("documento"),
                modalidade: s("modalidade"),
                pergunta: s("pergunta"),
                trechos: trechos.map(|t| junto(t.as_str().unwrap())).collect(),
            }
        })
        .collect();
    assert_eq!(lidas.len(), 40);
    lidas
}

fn textos() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(pasta().join("lido"))
        .unwrap()
        .flatten()
        .map(|e| {
            let nome = e.file_name().into_string().unwrap();
            let nome = nome.strip_suffix(".txt").unwrap().to_string();
            (nome, std::fs::read_to_string(e.path()).unwrap())
        })
        .collect();
    v.sort();
    v
}

fn responde(p: &Pergunta, x: &Achado) -> bool {
    let texto = junto(&x.texto);
    x.documento == p.documento && p.trechos.iter().all(|t| texto.contains(t.as_str()))
}

/// A fração de acertos nos 5 primeiros; o que faltou sai no log.
async fn medir(emb: Arc<dyn Embeddings>, reord: Option<Arc<dyn Reordenar>>) -> f64 {
    let mut ind = Indice::em_memoria(emb).unwrap();
    if let Some(r) = reord {
        ind = ind.com_reordenador(r);
    }
    for (nome, texto) in textos() {
        ind.adicionar("figuras", &nome, "banco", &texto)
            .await
            .unwrap();
    }
    let mut certas = 0;
    for p in perguntas() {
        let achados = ind.buscar("figuras", &p.pergunta, 10).await.unwrap();
        let posicao = achados.iter().position(|x| responde(&p, x));
        if posicao.is_some_and(|i| i < 5) {
            certas += 1;
        } else {
            eprintln!(
                "[figuras] {posicao:?} {} {}: {}",
                p.modalidade, p.documento, p.pergunta
            );
        }
    }
    eprintln!("[figuras] {}: {certas} de 40 no top 5", ind.modelo());
    f64::from(certas) / 40.0
}

/// Sem modelo a busca é só por palavras: serve de piso, para uma mudança não piorar calada.
#[tokio::test]
async fn banco_de_figuras_sem_modelo() {
    let acerto = medir(Arc::new(Hash::default()), None).await;
    assert!(acerto >= PISO_HASH, "caiu para {acerto}");
}

const PISO_HASH: f64 = 0.6;

/// A meta do plano, com os mesmos modelos do uso real; no CI, job `rag-modelo`.
#[tokio::test]
async fn banco_de_figuras_com_modelo_local() {
    let (l, r) = zylos_rag::modelos_locais(&|k| std::env::var(k).ok());
    if !l.presente() || r.as_ref().is_some_and(|r| !r.presente()) {
        eprintln!("[figuras] modelo local ausente; pulei");
        return;
    }
    let reord = r.map(|r| Arc::new(r) as Arc<dyn Reordenar>);
    let acerto = medir(Arc::new(l), reord).await;
    assert!(acerto >= 0.8, "a meta é 80% no top 5; deu {acerto}");
}

/// Números de gráfico que o tesseract não leu. Só um bot que enxerga responderia estas.
const NAO_LIDAS: [u64; 3] = [3, 9, 34];

/// Fora essas, a resposta de toda pergunta tem de existir em algum trecho: senão a falha é da
/// leitura, não da busca.
#[tokio::test]
async fn toda_resposta_virou_trecho() {
    let ind = Indice::em_memoria(Arc::new(Hash::default())).unwrap();
    for (nome, texto) in textos() {
        ind.adicionar("figuras", &nome, "banco", &texto)
            .await
            .unwrap();
    }
    let faltam: Vec<String> = perguntas()
        .into_iter()
        .filter(|p| !NAO_LIDAS.contains(&p.id))
        .filter(|p| {
            let ps = ind.pedacos_de("figuras", &p.documento).unwrap();
            !ps.iter().any(|x| {
                let texto = junto(&x.texto);
                let marcado = x.modalidade != Modalidade::Texto || p.modalidade == "equacao";
                marcado && p.trechos.iter().all(|t| texto.contains(t.as_str()))
            })
        })
        .map(|p| format!("{}: {}", p.documento, p.pergunta))
        .collect();
    assert!(faltam.is_empty(), "{}", faltam.join("\n"));
}

/// Lê os documentos de novo e compara com `lido/`; com `ZYLOS_ATUALIZAR_LIDO=1`, regrava.
#[tokio::test]
async fn leitura_continua_igual() {
    let tem = |p: &str| std::process::Command::new(p).arg("-v").output().is_ok();
    if !tem("pdftohtml") || !tem("tesseract") {
        eprintln!("pulei: faltam o poppler e o tesseract");
        return;
    }
    for arquivo in std::fs::read_dir(pasta().join("documentos"))
        .unwrap()
        .flatten()
    {
        let nome = arquivo.file_name().into_string().unwrap();
        let bytes = std::fs::read(arquivo.path()).unwrap();
        let texto = zylos_rag::formatos::ler_documento(&nome, bytes, None)
            .await
            .unwrap();
        let lido = pasta().join("lido").join(format!("{nome}.txt"));
        if std::env::var("ZYLOS_ATUALIZAR_LIDO").is_ok() {
            std::fs::create_dir_all(pasta().join("lido")).unwrap();
            std::fs::write(lido, texto).unwrap();
            continue;
        }
        // O OCR muda com a versão do tesseract: compara só o que não vem dele.
        let sem_ocr = |t: &str| -> Vec<String> {
            let linhas = t.lines().filter(|l| !l.starts_with("Texto lido na imagem"));
            linhas.map(str::to_string).collect()
        };
        let antes = std::fs::read_to_string(lido).unwrap();
        assert_eq!(sem_ocr(&texto), sem_ocr(&antes), "{nome}");
    }
}
