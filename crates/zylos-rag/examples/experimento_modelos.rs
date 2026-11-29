//! Experimento (temporário, F22.6): mede a avaliação de 200 perguntas com outro modelo de
//! embeddings e/ou um reordenador cujos arquivos já estão numa pasta. Imprime o SHA-256 e
//! o tamanho de cada arquivo, para fixar depois na especificação.
//!
//! `experimento_modelos <pasta_emb> <onnx_emb> <dim> [<pasta_reord> <onnx_reord>]`

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use zylos_rag::embeddings_onnx::{
    sha256_de, ArquivoModelo, Especificacao, EspecificacaoReordenador, Local, Reordenador,
};
use zylos_rag::{Embeddings, Indice, OpcoesBusca};

fn texto(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn arquivo(pasta: &Path, nome: &str) -> ArquivoModelo {
    let c = pasta.join(nome);
    let sha = sha256_de(&c).unwrap();
    let bytes = std::fs::metadata(&c).unwrap().len();
    println!("arquivo {} sha256 {sha} bytes {bytes}", c.display());
    ArquivoModelo {
        nome: texto(nome.into()),
        remoto: texto(nome.into()),
        sha256: texto(sha),
        bytes,
    }
}

fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pe = PathBuf::from(&a[1]);
    let espec = Especificacao {
        id: texto(pe.file_name().unwrap().to_string_lossy().into()),
        nome: texto(format!("exp-{}", pe.file_name().unwrap().to_string_lossy())),
        url_base: "http://127.0.0.1:9",
        onnx: arquivo(&pe, &a[2]),
        tokenizador: arquivo(&pe, "tokenizer.json"),
        dimensao: a[3].parse().unwrap(),
        max_tokens: 512,
        prefixo_consulta: "query: ",
        prefixo_trecho: "passage: ",
        limiar: 0.8,
    };
    let emb: Arc<dyn Embeddings> = Arc::new(Local::com(espec, pe.parent().unwrap(), false, None));
    let mut ind = Indice::em_memoria(emb).unwrap();
    if a.len() > 5 {
        let pr = PathBuf::from(&a[4]);
        let er = EspecificacaoReordenador {
            id: texto(pr.file_name().unwrap().to_string_lossy().into()),
            nome: "exp-reordenador",
            url_base: "http://127.0.0.1:9",
            onnx: arquivo(&pr, &a[5]),
            tokenizador: arquivo(&pr, "tokenizer.json"),
            max_tokens: 512,
        };
        ind = ind.com_reordenador(Arc::new(Reordenador::com(
            er,
            pr.parent().unwrap(),
            false,
            None,
        )));
    }
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../evals/rag");
    let mut docs: Vec<_> = std::fs::read_dir(raiz.join("corpus"))
        .unwrap()
        .flatten()
        .collect();
    docs.sort_by_key(|e| e.file_name());
    let t0 = Instant::now();
    for e in docs {
        let t = std::fs::read_to_string(e.path()).unwrap();
        ind.adicionar("eval", &e.file_name().to_string_lossy(), "c", &t)
            .await
            .unwrap();
    }
    println!("indexado em {:.1} s", t0.elapsed().as_secs_f64());
    let qs: Vec<serde_json::Value> = std::fs::read_to_string(raiz.join("perguntas.jsonl"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for reordenar in [false, true] {
        if reordenar && a.len() <= 5 {
            break;
        }
        for (pp, k) in [(1.0, 60.0), (0.7, 10.0)] {
            let op = OpcoesBusca {
                peso_palavras: pp,
                k,
                reordenar,
                ..Default::default()
            };
            let (mut a1, mut a5, mut rr, mut ms) = (0, 0, 0.0, 0.0);
            for q in &qs {
                let t = Instant::now();
                let r = ind
                    .buscar_com("eval", q["pergunta"].as_str().unwrap(), 10, &op)
                    .await
                    .unwrap();
                ms += t.elapsed().as_secs_f64() * 1000.0;
                let tr = normal(q["trecho"].as_str().unwrap());
                let p = r.iter().position(|x| {
                    x.documento == q["documento"].as_str().unwrap()
                        && normal(&x.texto).contains(&tr)
                });
                if p == Some(0) {
                    a1 += 1;
                }
                if p.is_some_and(|p| p < 5) {
                    a5 += 1;
                }
                if let Some(p) = p {
                    rr += 1.0 / (p as f64 + 1.0);
                }
            }
            println!(
                "RESULTADO reordenar={reordenar} palavras={pp} k={k}: @1 {a1} @5 {a5}/200 ({:.1}%) MRR {:.3} {:.0} ms/consulta",
                a5 as f64 / 2.0, rr / 200.0, ms / 200.0
            );
        }
    }
}
