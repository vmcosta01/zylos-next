//! Avaliação de 200 perguntas (F22.6).
//!
//! Corpus: `evals/rag/corpus/` (25 documentos do próprio zylos, congelados para o
//! resultado não mudar quando a documentação muda). Perguntas: `evals/rag/perguntas.jsonl`,
//! escritas à mão, quase todas com outras palavras que não as do texto, cada uma com o
//! documento e o trecho exato que responde.
//!
//! Acerto = algum dos 5 primeiros pedaços é do documento certo e contém o trecho inteiro.
//! Métricas: acerto@1, acerto@5, MRR@10 e o tempo por consulta.
//!
//! - Com o modelo local (`multilingual-e5-large` e o reordenador `jina-reranker-v2`) a
//!   meta é **≥ 85% no top 5**. O job `rag-modelo` do CI baixa os dois (com cache) e liga
//!   `ZYLOS_EXIGIR_MODELO=1`.
//! - O hashing local roda sempre, como base de comparação (e para o teste não depender de
//!   rede); a meta dele é só não piorar do que já entregava.
//!
//! O relatório vai para `target/avaliacao-rag-<modelo>.json`; com `ZYLOS_ATUALIZAR_DOCS=1`
//! também reescreve `evals/rag/RESULTADO.md`.

mod figuras;
mod portao;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde_json::{json, Value};
use zylos_rag::contexto;
use zylos_rag::corte::{Corte, Receita};
use zylos_rag::enxugar::{enxugar, Pesos};
use zylos_rag::{Achado, Embeddings, Hash, Indice, OpcoesBusca, Reordenar, Variante};
use zylos_tokens::fidelidade::palavras;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

use portao::Pergunta;

fn perguntas() -> Vec<Pergunta> {
    std::fs::read_to_string(raiz().join("evals/rag/perguntas.jsonl"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            Pergunta {
                id: v["id"].as_u64().unwrap(),
                pergunta: v["pergunta"].as_str().unwrap().into(),
                documento: v["documento"].as_str().unwrap().into(),
                trecho: v["trecho"].as_str().unwrap().into(),
            }
        })
        .collect()
}

fn corpus() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(raiz().join("evals/rag/corpus"))
        .unwrap()
        .flatten()
        .map(|e| {
            (
                e.file_name().into_string().unwrap(),
                std::fs::read_to_string(e.path()).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

struct Resultado {
    modelo: String,
    acerto1: f64,
    acerto5: f64,
    mrr10: f64,
    ms_medio: f64,
    ms_p95: f64,
    indexar_s: f64,
    pedacos: usize,
    erros: Vec<Value>,
    /// MRR do documento esperado na lista de documentos distintos (F39.44).
    mrr_doc: f64,
    /// O mesmo para a linha de base por palavras inteiras (como `rg -nw`).
    mrr_base: f64,
    /// Posição do trecho certo em cada pergunta, para comparar dois cortes par a par (F74.2).
    posicoes: Vec<Option<usize>>,
    /// Tokens dos 5 primeiros pedaços, em média: pedaço grande acerta mais, mas custa contexto.
    tokens_top5: f64,
    /// F39.26: perguntas em que a evidência chegou inteira ao texto que o modelo recebe.
    /// Menor que o acerto@5 = a resposta foi achada e se perdeu no caminho.
    inteira: f64,
    /// Quanto da evidência (palavras distintas) chegou, em média.
    chegou: f64,
}

async fn avaliar(emb: Arc<dyn Embeddings>, reord: Option<Arc<dyn Reordenar>>) -> Resultado {
    avaliar_corte(emb, reord, Corte::padrao().into()).await
}

async fn avaliar_corte(
    emb: Arc<dyn Embeddings>,
    reord: Option<Arc<dyn Reordenar>>,
    receita: Receita,
) -> Resultado {
    let qs = perguntas();
    assert_eq!(qs.len(), 200, "o conjunto tem 200 perguntas");
    let docs = corpus();
    // F39.44: fixtures conferidas antes de tudo; todos os problemas de uma vez.
    let problemas = portao::validar_fixtures(&qs, &docs);
    assert!(
        problemas.is_empty(),
        "fixtures com problema ({}):\n{}",
        problemas.len(),
        problemas.join("\n")
    );
    let modelo = match &reord {
        Some(r) => format!("{} + {}", emb.nome(), r.nome()),
        None => emb.nome(),
    };
    let contador = receita.contador.clone();
    let mut ind = Indice::em_memoria(emb).unwrap().com_receita(receita);
    if let Some(r) = reord {
        ind = ind.com_reordenador(r);
    }
    let t0 = Instant::now();
    let mut pedacos = 0;
    for (n, (nome, texto)) in docs.iter().enumerate() {
        pedacos += ind
            .adicionar("eval", nome, "corpus", texto)
            .await
            .unwrap()
            .pedacos;
        eprintln!(
            "[avaliação RAG] documento {} de {} ({pedacos} pedaços) em {:.0} s",
            n + 1,
            docs.len(),
            t0.elapsed().as_secs_f64()
        );
    }
    let indexar_s = t0.elapsed().as_secs_f64();
    eprintln!("[avaliação RAG] {pedacos} pedaços indexados em {indexar_s:.0} s");
    let (mut a1, mut a5, mut rr) = (0usize, 0usize, 0f64);
    let (mut pos_doc, mut pos_base) = (Vec::new(), Vec::new());
    let mut tempos = Vec::new();
    let mut erros = Vec::new();
    let (mut posicoes, mut tokens) = (Vec::new(), 0);
    let (mut inteiras, mut partes) = (0usize, 0f64);
    for (n, q) in qs.iter().enumerate() {
        let t = Instant::now();
        let r = ind.buscar("eval", &q.pergunta, 10).await.unwrap();
        tempos.push(t.elapsed().as_secs_f64() * 1000.0);
        if (n + 1) % 25 == 0 {
            // Progresso no log do CI: sem isso, lento e travado parecem iguais.
            eprintln!(
                "[avaliação RAG] {} de {} perguntas, {a5} no top 5",
                n + 1,
                qs.len()
            );
        }
        let docs_veio: Vec<String> = r.iter().map(|a| a.documento.clone()).collect();
        pos_doc.push(
            portao::documentos_distintos(&docs_veio)
                .iter()
                .position(|d| *d == q.documento),
        );
        pos_base.push(Some(portao::posicao_linha_de_base(q, &docs)));
        let trecho = normal(&q.trecho);
        let pos = r
            .iter()
            .position(|a| a.documento == q.documento && normal(&a.texto).contains(&trecho));
        posicoes.push(pos);
        tokens += r
            .iter()
            .take(5)
            .map(|a| contador.contar(&a.texto))
            .sum::<usize>();
        let (inteira, parte) = chegou(&q.trecho, &enviado(&r));
        inteiras += usize::from(inteira);
        partes += parte;
        match pos {
            Some(0) => {
                a1 += 1;
                a5 += 1;
            }
            Some(p) if p < 5 => a5 += 1,
            _ => {}
        }
        if let Some(p) = pos {
            rr += 1.0 / (p as f64 + 1.0);
        }
        if pos.is_none_or(|p| p >= 5) {
            erros.push(json!({
                "id": q.id,
                "pergunta": q.pergunta,
                "esperado": q.documento,
                "posicao": pos.map(|p| p + 1),
                "veio": r.iter().take(3).map(|a| format!("{} / {}", a.documento, a.secao)).collect::<Vec<_>>(),
            }));
        }
    }
    tempos.sort_by(f64::total_cmp);
    let n = qs.len() as f64;
    Resultado {
        modelo,
        acerto1: a1 as f64 / n,
        acerto5: a5 as f64 / n,
        mrr10: rr / n,
        ms_medio: tempos.iter().sum::<f64>() / n,
        ms_p95: tempos[(tempos.len() * 95 / 100).min(tempos.len() - 1)],
        indexar_s,
        pedacos,
        erros,
        mrr_doc: portao::mrr_documento(&pos_doc),
        mrr_base: portao::mrr_documento(&pos_base),
        posicoes,
        tokens_top5: tokens as f64 / n,
        inteira: inteiras as f64 / n,
        chegou: partes / n,
    }
}

/// F39.44: confere (ou, com `ZYLOS_GRAVAR_LIMIARES=1`, grava) os limiares de
/// `evals/rag/limiares.json` para o modelo e para a linha de base por palavras.
fn portao_limiares(r: &Resultado) {
    let caminho = raiz().join("evals/rag/limiares.json");
    let texto =
        std::fs::read_to_string(&caminho).unwrap_or_else(|_| "{\"tolerancia\": 0.01}".into());
    let mut l = portao::ler_limiares(&texto).unwrap();
    let medidas = BTreeMap::from([
        ("acerto_5".to_string(), r.acerto5),
        ("mrr_10".to_string(), r.mrr10),
        ("mrr_doc".to_string(), r.mrr_doc),
    ]);
    let base = BTreeMap::from([("mrr_doc".to_string(), r.mrr_base)]);
    if std::env::var("ZYLOS_GRAVAR_LIMIARES").as_deref() == Ok("1") {
        let t = portao::gravar(&r.modelo, &medidas, &l);
        l = portao::ler_limiares(&t).unwrap();
        let t = portao::gravar(portao::LINHA_DE_BASE, &base, &l);
        std::fs::write(&caminho, t + "\n").unwrap();
        return;
    }
    let mut falhas = portao::conferir(&r.modelo, &medidas, &l);
    falhas.extend(portao::conferir(portao::LINHA_DE_BASE, &base, &l));
    assert!(
        falhas.is_empty(),
        "portão da busca (F39.44) vermelho:\n{}",
        falhas.join("\n")
    );
}

/// O texto que `documentos.buscar` manda ao modelo com os 5 primeiros achados.
fn enviado(r: &[Achado]) -> String {
    let r = &r[..r.len().min(5)];
    let textos: Vec<String> = r.iter().map(|a| a.texto.clone()).collect();
    contexto::montar(r, &textos, contexto::MAX_ENVIADO).texto
}

/// F39.26: a evidência está inteira no texto enviado? E que parte das palavras dela chegou?
fn chegou(evidencia: &str, enviado: &str) -> (bool, f64) {
    let distintas = |t: &str| HashSet::<String>::from_iter(palavras(t));
    let (e, v) = (distintas(evidencia), distintas(enviado));
    let parte = e.intersection(&v).count() as f64 / e.len().max(1) as f64;
    (normal(enviado).contains(&normal(evidencia)), parte)
}

fn relatar(r: &Resultado) -> Value {
    let v = json!({
        "modelo": r.modelo,
        "perguntas": 200,
        "documentos": corpus().len(),
        "pedacos": r.pedacos,
        "acerto_1": r.acerto1,
        "acerto_5": r.acerto5,
        "mrr_10": r.mrr10,
        "mrr_doc": r.mrr_doc,
        "mrr_doc_linha_de_base": r.mrr_base,
        "ms_por_consulta_medio": r.ms_medio,
        "ms_por_consulta_p95": r.ms_p95,
        "indexar_segundos": r.indexar_s,
        "evidencia_inteira": r.inteira,
        "evidencia_chegou": r.chegou,
        "erros_top5": r.erros,
    });
    let dir = raiz().join("target");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join(format!(
            "avaliacao-rag-{}.json",
            r.modelo.replace(" + ", "+")
        )),
        serde_json::to_string_pretty(&v).unwrap(),
    );
    eprintln!(
        "[avaliação RAG] {}: acerto@1 {:.1}%, acerto@5 {:.1}%, MRR@10 {:.3}, {:.1} ms/consulta (p95 {:.1}), {} pedaços indexados em {:.1} s, evidência inteira {:.1}%, chegou {:.1}%",
        r.modelo,
        r.acerto1 * 100.0,
        r.acerto5 * 100.0,
        r.mrr10,
        r.ms_medio,
        r.ms_p95,
        r.pedacos,
        r.indexar_s,
        r.inteira * 100.0,
        r.chegou * 100.0
    );
    v
}

#[tokio::test]
async fn hashing_local_serve_de_base() {
    let r = avaliar(Arc::new(Hash::default()), None).await;
    relatar(&r);
    portao_limiares(&r);
    // A base sem modelo: só para pegar regressão da busca por palavras e da fusão.
    assert!(
        r.acerto5 >= 0.50,
        "acerto@5 do hashing caiu: {:.3}",
        r.acerto5
    );
}

/// F74.2: o banco de medida dos cortes. Compara as receitas de `ZYLOS_CORTES` (separadas por
/// `|`) com o corte padrão, no mesmo modelo, e grava `target/avaliacao-cortes.md`. É medição, não
/// portão: roda à mão (`-- --ignored`). `ZYLOS_REORDENADOR=nenhum` mede só o índice, bem mais
/// rápido. Um corte só vira padrão se `vence` disser que sim.
#[tokio::test]
#[ignore = "medição à mão: compara estratégias de corte"]
async fn comparar_cortes() {
    let amb = |k: &str| std::env::var(k).ok();
    let emb = zylos_rag::do_ambiente(&amb);
    let contador = zylos_rag::contador_do_ambiente(&amb);
    let reord = zylos_rag::reordenador_do_ambiente(&amb).map(|de| {
        Arc::new(ComMemoria {
            de,
            notas: Mutex::default(),
        }) as Arc<dyn Reordenar>
    });
    let pedidos = amb("ZYLOS_CORTES").unwrap_or_else(|| "tokens:220/40".into());
    let receitas =
        std::iter::once(Corte::padrao()).chain(pedidos.split('|').map(|r| Corte::ler(r).unwrap()));
    let mut md = format!(
        "Modelo: `{}`; contador: `{}`; 200 perguntas.\n\n| Corte | acerto@1 | acerto@5 | MRR@10 | ganhou / perdeu | pedaços | tokens no top 5 | indexar (s) | vence? |\n|---|---|---|---|---|---|---|---|---|\n",
        emb.nome(),
        contador.nome()
    );
    let mut padrao: Option<Resultado> = None;
    for c in receitas {
        let receita = c.versao();
        let mut corte = Receita::from(c);
        corte.contador = contador.clone();
        let r = avaliar_corte(emb.clone(), reord.clone(), corte).await;
        let (g, p) = padrao.as_ref().map_or((0, 0), |a| ganhos(&r, a));
        let vence = padrao.as_ref().is_some_and(|a| vence(&r, a));
        let linha = format!(
            "| `{receita}` | {:.1}% | {:.1}% | {:.3} | {g} / {p} | {} | {:.0} | {:.0} | {} |\n",
            r.acerto1 * 100.0,
            r.acerto5 * 100.0,
            r.mrr10,
            r.pedacos,
            r.tokens_top5,
            r.indexar_s,
            if padrao.is_none() {
                "(padrão)"
            } else if vence {
                "sim"
            } else {
                "não"
            }
        );
        eprint!("[cortes] {linha}");
        md.push_str(&linha);
        std::fs::write(raiz().join("target/avaliacao-cortes.md"), &md).unwrap();
        padrao.get_or_insert(r);
    }
}

/// Perguntas que só `a` acertou no top 5, e que só `b` acertou.
fn ganhos(a: &Resultado, b: &Resultado) -> (usize, usize) {
    let certo = |p: &Option<usize>| p.is_some_and(|p| p < 5);
    let pares = || a.posicoes.iter().zip(&b.posicoes);
    (
        pares().filter(|(x, y)| certo(x) && !certo(y)).count(),
        pares().filter(|(x, y)| !certo(x) && certo(y)).count(),
    )
}

/// Um corte vence o atual se acerta mais no top 5 (pelo menos 1 ponto, 2 perguntas) sem piorar
/// a ordem (MRR@10).
fn vence(novo: &Resultado, atual: &Resultado) -> bool {
    novo.acerto5 >= atual.acerto5 + 0.01 - 1e-9 && novo.mrr10 >= atual.mrr10
}

/// As variantes de cada pergunta (F78.11), escritas por um modelo que não viu o corpus.
fn variantes() -> BTreeMap<u64, Vec<Variante>> {
    std::fs::read_to_string(raiz().join("evals/rag/variantes.jsonl"))
        .unwrap()
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            let t = |k: &str| v[k].as_str().unwrap().to_string();
            (
                v["id"].as_u64().unwrap(),
                vec![
                    Variante::Palavras(t("palavras")),
                    Variante::Sentido(t("sentido")),
                    Variante::Imaginada(t("imaginada")),
                ],
            )
        })
        .collect()
}

/// Guarda as notas já dadas: os modos comparados reordenam quase os mesmos pedaços.
struct ComMemoria {
    de: Arc<dyn Reordenar>,
    notas: Mutex<HashMap<(String, String), f32>>,
}

#[async_trait::async_trait]
impl Reordenar for ComMemoria {
    fn nome(&self) -> String {
        self.de.nome()
    }

    async fn notas(&self, consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
        let chave = |t: &String| (consulta.to_string(), t.clone());
        let novos: Vec<String> = {
            let notas = self.notas.lock().unwrap();
            let falta = |t: &&String| !notas.contains_key(&chave(t));
            textos.iter().filter(falta).cloned().collect()
        };
        let vieram = self.de.notas(consulta, &novos).await?;
        let mut notas = self.notas.lock().unwrap();
        notas.extend(novos.iter().map(chave).zip(vieram));
        Ok(textos.iter().map(|t| notas[&chave(t)]).collect())
    }
}

/// F78.11: mede as variantes contra a busca simples, no mesmo índice. É medição, não
/// portão: roda à mão (`-- --ignored`), porque dobra o tempo da avaliação.
#[tokio::test]
#[ignore = "medição à mão: compara a busca com e sem variantes"]
async fn variantes_contra_a_busca_simples() {
    let amb = |k: &str| std::env::var(k).ok();
    let emb = zylos_rag::do_ambiente(&amb);
    let mut ind = Indice::em_memoria(emb.clone()).unwrap();
    if let Some(r) = zylos_rag::reordenador_do_ambiente(&amb) {
        ind = ind.com_reordenador(Arc::new(ComMemoria {
            de: r,
            notas: Mutex::default(),
        }));
    }
    for (nome, texto) in corpus() {
        ind.adicionar("eval", &nome, "corpus", &texto)
            .await
            .unwrap();
    }
    let vs = variantes();
    let op = OpcoesBusca::default();
    let mut linhas = Vec::new();
    for q in perguntas() {
        let trecho = normal(&q.trecho);
        let v = &vs[&q.id];
        let mut linha = json!({"id": q.id});
        for (nome, jeitos) in [
            ("simples", &v[..0]),
            ("palavras", &v[..1]),
            ("sentido", &v[1..2]),
            ("imaginada", &v[2..]),
            ("todas", &v[..]),
        ] {
            let r = ind
                .buscar_com_variantes("eval", &q.pergunta, jeitos, 10, &op)
                .await
                .unwrap();
            let pos = r
                .iter()
                .position(|a| a.documento == q.documento && normal(&a.texto).contains(&trecho));
            linha[nome] = json!(pos.map(|p| p + 1));
            if nome == "simples" {
                linha["notas"] = json!(r.iter().map(|a| a.nota_reordenador).collect::<Vec<_>>());
            }
        }
        eprintln!("[variantes] {linha}");
        linhas.push(linha);
    }
    for nome in ["simples", "palavras", "sentido", "imaginada", "todas"] {
        let ate = |n: u64| {
            let certos = |l: &&Value| l[nome].as_u64().is_some_and(|p| p <= n);
            linhas.iter().filter(certos).count() as f64 / 2.0
        };
        eprintln!(
            "[variantes] {} {nome}: acerto@1 {:.1}%, acerto@5 {:.1}%",
            emb.nome(),
            ate(1),
            ate(5)
        );
    }
}

/// F39.27: quanto da resposta sobrevive quando o contexto é enxugado, com 5 e com 10 trechos.
/// Os pesos saem das perguntas pares e a tabela, das ímpares. É medição, não portão: roda à mão
/// (`-- --ignored`) e grava `target/avaliacao-enxugar.md`.
#[tokio::test]
#[ignore = "medição à mão: precisa do modelo local"]
async fn enxugar_contra_o_texto_inteiro() {
    const LIMITES: [usize; 2] = [5, 10];
    const FRACOES: [f64; 5] = [1.0, 0.6, 0.5, 0.45, 0.35];

    /// Evidências inteiras e tokens enviados, para cada limite e fração.
    type Somas = [[(usize, usize); FRACOES.len()]; LIMITES.len()];
    let amb = |k: &str| std::env::var(k).ok();
    let mut ind = Indice::em_memoria(zylos_rag::do_ambiente(&amb)).unwrap();
    if let Some(r) = zylos_rag::reordenador_do_ambiente(&amb) {
        ind = ind.com_reordenador(Arc::new(ComMemoria {
            de: r,
            notas: Mutex::default(),
        }));
    }
    for (nome, texto) in corpus() {
        ind.adicionar("eval", &nome, "corpus", &texto)
            .await
            .unwrap();
    }
    let mut pesos = Vec::new();
    for titulo in [false, true] {
        for trecho in [0.0, 0.3, 0.6, 1.0] {
            for vizinha in [0.35, 0.6] {
                pesos.push(Pesos {
                    trecho,
                    vizinha,
                    titulo,
                });
            }
        }
    }
    // [perguntas pares, ímpares], por peso.
    let mut somas = [
        vec![Somas::default(); pesos.len()],
        vec![Somas::default(); pesos.len()],
    ];
    let perguntas = perguntas();
    for (n, q) in perguntas.iter().enumerate() {
        for (l, limite) in LIMITES.iter().enumerate() {
            let r = ind.buscar("eval", &q.pergunta, *limite).await.unwrap();
            let textos: Vec<String> = r.iter().map(|a| a.texto.clone()).collect();
            for (p, soma) in pesos.iter().zip(&mut somas[n % 2]) {
                for (fracao, (inteiras, tokens)) in FRACOES.iter().zip(&mut soma[l]) {
                    let e = enxugar(&q.pergunta, &textos, *fracao, ind.juiz(), *p)
                        .await
                        .unwrap();
                    let t = contexto::montar(&r, &e.textos, contexto::MAX_ENVIADO).texto;
                    *inteiras += usize::from(chegou(&q.trecho, &t).0);
                    *tokens += zylos_tokens::estimar(&t);
                }
            }
        }
    }
    // Ganha o peso que mais guarda a evidência nas perguntas pares, somando os casos enxugados.
    let acertos = |s: &Somas| s.iter().flatten().map(|(i, _)| i).sum::<usize>();
    let melhor = (0..pesos.len())
        .rev()
        .max_by_key(|&p| acertos(&somas[0][p]))
        .unwrap();
    let mut md = String::new();
    for (p, peso) in pesos.iter().enumerate() {
        let (a, b) = (acertos(&somas[0][p]), acertos(&somas[1][p]));
        md.push_str(&format!("{peso:?}: {a} nas pares, {b} nas ímpares\n"));
    }
    md.push_str(&format!(
        "\nPesos: {:?}\n\n| Trechos | Tamanho pedido | evidência inteira | tokens (média) | quantas vezes menor |\n|---|---|---|---|---|\n",
        pesos[melhor]
    ));
    let metade = (perguntas.len() / 2) as f64;
    for (limite, linha) in LIMITES.iter().zip(&somas[1][melhor]) {
        for (fracao, (inteiras, tokens)) in FRACOES.iter().zip(linha) {
            md.push_str(&format!(
                "| {limite} | {fracao} | {:.1}% | {:.0} | {:.2} |\n",
                *inteiras as f64 * 100.0 / metade,
                *tokens as f64 / metade,
                linha[0].1 as f64 / (*tokens).max(1) as f64,
            ));
        }
    }
    eprintln!("{md}");
    std::fs::write(raiz().join("target/avaliacao-enxugar.md"), md).unwrap();
}

#[cfg(feature = "local")]
#[tokio::test]
async fn modelo_local_acerta_85_por_cento_no_top_5() {
    let amb = |k: &str| std::env::var(k).ok();
    let (l, r) = zylos_rag::modelos_locais(&amb);
    if !l.presente() || r.as_ref().is_some_and(|r| !r.presente()) {
        assert_ne!(
            std::env::var("ZYLOS_EXIGIR_MODELO").as_deref(),
            Ok("1"),
            "ZYLOS_EXIGIR_MODELO=1 e o modelo não está em {}",
            l.pasta().display()
        );
        eprintln!("modelo local ausente; avaliação pulada (rode `zylos modelos baixar`)");
        return;
    }
    let reord = r.map(|r| Arc::new(r) as Arc<dyn Reordenar>);
    let r = avaliar(Arc::new(l), reord).await;
    let v = relatar(&r);
    portao_limiares(&r);
    if std::env::var("ZYLOS_ATUALIZAR_DOCS").as_deref() == Ok("1") {
        let base = avaliar(Arc::new(Hash::default()), None).await;
        let md = format!(
            "# Avaliação da busca (F22.6)\n\n\
             Gerado por `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-rag --test avaliacao` com o modelo em `ZYLOS_MODELOS_DIR`.\n\n\
             200 perguntas em português sobre {} documentos do zylos ({} pedaços). Acerto = o trecho anotado está num dos 5 primeiros pedaços.\n\n\
             | Embeddings | acerto@1 | acerto@5 | MRR@10 | ms/consulta (média) | ms/consulta (p95) | evidência inteira no texto enviado | quanto da evidência chegou |\n|---|---|---|---|---|---|---|---|\n\
             | `{}` (padrão) | {:.1}% | **{:.1}%** | {:.3} | {:.1} | {:.1} | {:.1}% | {:.1}% |\n\
             | `{}` (sem modelo) | {:.1}% | {:.1}% | {:.3} | {:.1} | {:.1} | {:.1}% | {:.1}% |\n\n\
             Meta do plano: ≥ 85% no top 5 com o modelo local.\n\nPerguntas que ficaram fora do top 5 com o modelo local: {}.\n",
            corpus().len(),
            r.pedacos,
            r.modelo,
            r.acerto1 * 100.0,
            r.acerto5 * 100.0,
            r.mrr10,
            r.ms_medio,
            r.ms_p95,
            r.inteira * 100.0,
            r.chegou * 100.0,
            base.modelo,
            base.acerto1 * 100.0,
            base.acerto5 * 100.0,
            base.mrr10,
            base.ms_medio,
            base.ms_p95,
            base.inteira * 100.0,
            base.chegou * 100.0,
            r.erros
                .iter()
                .map(|e| e["id"].to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        std::fs::write(raiz().join("evals/rag/RESULTADO.md"), md).unwrap();
    }
    assert!(
        r.acerto5 >= 0.85,
        "acerto@5 {:.3} abaixo da meta de 0,85: {}",
        r.acerto5,
        serde_json::to_string_pretty(&v["erros_top5"]).unwrap()
    );
}
