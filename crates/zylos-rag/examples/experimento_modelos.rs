//! Experimento (temporário, F22.6): mede a avaliação de 200 perguntas com outro modelo de
//! embeddings e/ou um reordenador cujos arquivos já estão numa pasta. Imprime o SHA-256 e
//! o tamanho de cada arquivo, para fixar depois na especificação.
//!
//! `experimento_modelos <pasta_emb> <onnx_emb> <dim> [<pasta_reord> <onnx_reord> <max_tokens>]`
//!
//! O reordenador dá nota uma vez aos 30 primeiros da fusão; as variantes (quantos reordenar,
//! nota pura ou fundida com a posição da fusão) são medidas sobre essas notas.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use zylos_rag::embeddings_onnx::{
    sha256_de, ArquivoModelo, Especificacao, EspecificacaoReordenador, Local, Reordenador,
};
use zylos_rag::{Achado, Embeddings, Indice, OpcoesBusca, Reordenar};

const CANDIDATOS: usize = 30;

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

struct Pergunta {
    texto: String,
    documento: String,
    trecho: String,
}

impl Pergunta {
    fn certo(&self, a: &Achado) -> bool {
        a.documento == self.documento && normal(&a.texto).contains(&self.trecho)
    }
}

fn placar(nome: &str, posicoes: &[Option<usize>]) {
    let a1 = posicoes.iter().filter(|p| **p == Some(0)).count();
    let a5 = posicoes.iter().filter(|p| p.is_some_and(|p| p < 5)).count();
    let rr: f64 = posicoes
        .iter()
        .flatten()
        .filter(|p| **p < 10)
        .map(|p| 1.0 / (*p as f64 + 1.0))
        .sum();
    println!(
        "RESULTADO {nome}: @1 {a1} @5 {a5}/200 ({:.1}%) MRR {:.3}",
        a5 as f64 / 2.0,
        rr / 200.0
    );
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
    let ind = Indice::em_memoria(emb).unwrap();
    let reord = (a.len() > 6).then(|| {
        let pr = PathBuf::from(&a[4]);
        let er = EspecificacaoReordenador {
            id: texto(pr.file_name().unwrap().to_string_lossy().into()),
            nome: "exp-reordenador",
            url_base: "http://127.0.0.1:9",
            onnx: arquivo(&pr, &a[5]),
            tokenizador: arquivo(&pr, "tokenizer.json"),
            max_tokens: a[6].parse().unwrap(),
        };
        Reordenador::com(er, pr.parent().unwrap(), false, None)
    });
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
    let qs: Vec<Pergunta> = std::fs::read_to_string(raiz.join("perguntas.jsonl"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            Pergunta {
                texto: v["pergunta"].as_str().unwrap().into(),
                documento: v["documento"].as_str().unwrap().into(),
                trecho: normal(v["trecho"].as_str().unwrap()),
            }
        })
        .collect();

    for (pp, k) in [(1.0, 60.0), (0.7, 10.0)] {
        let op = OpcoesBusca {
            peso_palavras: pp,
            k,
            reordenar: false,
            ..Default::default()
        };
        // Por pergunta: a posição certa na fusão e as notas do reordenador nos candidatos.
        let mut fusao = Vec::new();
        let mut notas: Vec<Vec<(bool, f32)>> = Vec::new();
        let (mut ms_busca, mut ms_reord, mut pares) = (0.0, 0.0, 0usize);
        for (i, q) in qs.iter().enumerate() {
            let t = Instant::now();
            let r = ind
                .buscar_com("eval", &q.texto, CANDIDATOS, &op)
                .await
                .unwrap();
            ms_busca += t.elapsed().as_secs_f64() * 1000.0;
            fusao.push(r.iter().position(|x| q.certo(x)));
            if let Some(re) = &reord {
                let textos: Vec<String> = r.iter().map(Achado::texto_para_reordenar).collect();
                let t = Instant::now();
                let n = re.notas(&q.texto, &textos).await.unwrap();
                ms_reord += t.elapsed().as_secs_f64() * 1000.0;
                pares += textos.len();
                notas.push(r.iter().map(|x| q.certo(x)).zip(n).collect());
            }
            if i % 50 == 49 {
                println!("... {} perguntas", i + 1);
            }
        }
        let rec = fusao.iter().filter(|p| p.is_some()).count();
        println!(
            "fusao palavras={pp} k={k}: certo nos {CANDIDATOS} primeiros em {rec}/200, {:.0} ms/consulta",
            ms_busca / 200.0
        );
        placar(&format!("fusao palavras={pp} k={k}"), &fusao);
        if reord.is_none() {
            continue;
        }
        println!(
            "reordenador: {:.0} ms/par, {:.0} ms para 20 pares",
            ms_reord / pares as f64,
            ms_reord / pares as f64 * 20.0
        );
        for n in [5, 10, 15, 20, 30] {
            // Nota pura nos n primeiros.
            let pura: Vec<Option<usize>> = notas
                .iter()
                .map(|c| {
                    let mut idx: Vec<usize> = (0..c.len()).collect();
                    let m = n.min(c.len());
                    idx[..m].sort_by(|x, y| c[*y].1.total_cmp(&c[*x].1));
                    idx.iter().position(|i| c[*i].0)
                })
                .collect();
            placar(&format!("palavras={pp} k={k} reordenar n={n} pura"), &pura);
            // Posição da fusão e posição do reordenador fundidas (RRF k=5, pesos w e 1).
            for w in [0.5, 1.0] {
                let mix: Vec<Option<usize>> = notas
                    .iter()
                    .map(|c| {
                        let m = n.min(c.len());
                        let mut ord: Vec<usize> = (0..m).collect();
                        ord.sort_by(|x, y| c[*y].1.total_cmp(&c[*x].1));
                        let mut s = vec![0.0f64; c.len()];
                        for (pos, i) in ord.iter().enumerate() {
                            s[*i] += 1.0 / (5.0 + pos as f64);
                        }
                        for (i, v) in s.iter_mut().enumerate().take(m) {
                            *v += w / (5.0 + i as f64);
                        }
                        let mut idx: Vec<usize> = (0..c.len()).collect();
                        idx[..m].sort_by(|x, y| s[*y].total_cmp(&s[*x]));
                        idx.iter().position(|i| c[*i].0)
                    })
                    .collect();
                placar(
                    &format!("palavras={pp} k={k} reordenar n={n} mistura w={w}"),
                    &mix,
                );
            }
        }
    }
}
