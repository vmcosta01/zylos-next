//! Mede a busca de código no próprio repositório (F39.47 e F39.74), com perguntas congeladas em
//! `evals/codigo/`. As perguntas foram escritas por um modelo que viu o começo de cada arquivo;
//! `perguntas.jsonl` só mede, `ajuste.jsonl` só serve para escolher os pesos.
//!
//! O git fica fora da conta: o CI clona raso, e o número tem de sair igual em toda máquina.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde_json::{json, Value};
use zylos_grafo_codigo::ranking::termos_da_pergunta;
use zylos_grafo_codigo::relevancia::{Pesos, Procura, Relevancia};
use zylos_grafo_codigo::simbolo::definicoes;
use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo};

/// Arquivo apagado ou renomeado tira a linha da conta; com menos que isto o corpus envelheceu.
const MINIMO_VALIDAS: usize = 15;

type Codigo = (GrafoCodigo, Vec<(String, String)>);

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn codigo() -> &'static Codigo {
    static C: OnceLock<Codigo> = OnceLock::new();
    C.get_or_init(|| GrafoCodigo::construir_com_textos(&raiz(), &OpcoesGrafo::default()).unwrap())
}

fn linhas(nome: &str) -> Vec<Value> {
    std::fs::read_to_string(raiz().join("evals/codigo").join(nome))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// (pergunta, arquivos que respondem), só as que ainda têm arquivo.
fn perguntas(nome: &str) -> Vec<(String, Vec<String>)> {
    linhas(nome)
        .into_iter()
        .filter_map(|v| {
            let q = v["pergunta"].as_str().unwrap().to_string();
            let mut arquivos: Vec<String> = serde_json::from_value(v["arquivos"].clone()).unwrap();
            arquivos.retain(|a| codigo().1.iter().any(|(nome, _)| nome == a));
            if arquivos.is_empty() {
                eprintln!("[código] fora da conta, o arquivo não existe mais: {q}");
                return None;
            }
            Some((q, arquivos))
        })
        .collect()
}

/// Posição do primeiro arquivo certo na lista.
fn posicao<'a>(mut lista: impl Iterator<Item = &'a str>, certos: &[String]) -> Option<usize> {
    lista.position(|a| certos.iter().any(|c| c == a))
}

fn recall5(p: &[Option<usize>]) -> f64 {
    p.iter().filter(|p| p.is_some_and(|p| p < 5)).count() as f64 / p.len() as f64
}

fn mrr10(p: &[Option<usize>]) -> f64 {
    let soma: f64 = p
        .iter()
        .flatten()
        .filter(|&&p| p < 10)
        .map(|&p| 1.0 / (p + 1) as f64)
        .sum();
    soma / p.len() as f64
}

/// As palavras de cada arquivo, com quantas vezes aparecem.
fn palavras() -> Vec<(&'static str, HashMap<String, usize>)> {
    codigo()
        .1
        .iter()
        .map(|(arquivo, texto)| {
            let mut m = HashMap::new();
            for p in texto.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                *m.entry(p.to_lowercase()).or_default() += 1;
            }
            (arquivo.as_str(), m)
        })
        .collect()
}

/// Linha de base textual, como `rg -i -w` com cada termo da pergunta: primeiro quem tem mais
/// termos, depois quem os repete mais.
fn base_textual<'a>(
    pergunta: &str,
    palavras: &'a [(&'static str, HashMap<String, usize>)],
) -> Vec<&'a str> {
    let termos = termos_da_pergunta(pergunta);
    let mut v: Vec<(usize, usize, &str)> = palavras
        .iter()
        .map(|(arquivo, m)| {
            let vezes: Vec<usize> = termos.iter().filter_map(|t| m.get(t)).copied().collect();
            (vezes.len(), vezes.iter().sum(), *arquivo)
        })
        .collect();
    v.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)).then_with(|| a.2.cmp(b.2)));
    v.into_iter().map(|(_, _, arquivo)| arquivo).collect()
}

/// Deixa o número em `target/busca-codigo-<nome>.json`, para o noturno guardar.
fn relatar(nome: &str, v: &Value) {
    eprintln!("[código] {nome}: {v}");
    let caminho = raiz().join(format!("target/busca-codigo-{nome}.json"));
    let _ = std::fs::write(caminho, v.to_string());
}

#[test]
fn perguntas_sobre_o_codigo() {
    let (g, textos) = codigo();
    let qs = perguntas("perguntas.jsonl");
    assert!(
        qs.len() >= MINIMO_VALIDAS,
        "só {} perguntas valem",
        qs.len()
    );
    let so_textos: Vec<&str> = qs.iter().map(|(q, _)| q.as_str()).collect();
    let mudancas = HashMap::new();
    let r = Relevancia::nova(g, textos, &mudancas, &so_textos);
    let palavras = palavras();
    let (mut nossa, mut base) = (vec![], vec![]);
    for (q, certos) in &qs {
        let v = r.arquivos(q.as_str(), &Pesos::default(), 10);
        nossa.push(posicao(v.iter().map(|a| a.arquivo.as_str()), certos));
        base.push(posicao(base_textual(q, &palavras).into_iter(), certos));
        eprintln!("[código] {:?} (texto: {:?}) {q}", nossa.last(), base.last());
    }
    relatar(
        "perguntas",
        &json!({
            "perguntas": qs.len(),
            "recall_5": recall5(&nossa),
            "mrr_10": mrr10(&nossa),
            "recall_5_texto": recall5(&base),
            "mrr_10_texto": mrr10(&base),
        }),
    );
    assert!(recall5(&nossa) >= recall5(&base));
}

#[test]
fn simbolos_na_primeira_posicao() {
    let (g, textos) = codigo();
    let (mut validos, mut certos, mut certos_texto) = (0, 0, 0);
    for v in linhas("simbolos.jsonl") {
        let (nome, arquivo) = (
            v["simbolo"].as_str().unwrap(),
            v["arquivo"].as_str().unwrap(),
        );
        let curto = nome.rsplit("::").next().unwrap();
        let define = |texto: &str| {
            texto.split(['\n', ';']).any(|l| {
                let mut p = l.split(|c: char| !(c.is_alphanumeric() || c == '_'));
                p.any(|p| matches!(p, "fn" | "struct" | "enum" | "trait" | "const" | "type"))
                    && p.next() == Some(curto)
            })
        };
        let onde_define = |a: &&(String, String)| define(&a.1);
        if !textos.iter().filter(onde_define).any(|(a, _)| a == arquivo) {
            eprintln!("[código] fora da conta, {nome} não está mais em {arquivo}");
            continue;
        }
        validos += 1;
        let d = definicoes(g, nome, 1);
        if d.first().is_some_and(|d| d.exata && d.arquivo == arquivo) {
            certos += 1;
        } else {
            eprintln!("[código] errou {nome}: {d:?}");
        }
        // Como `rg "fn nome"`: o primeiro arquivo, na ordem do caminho.
        let primeiro = textos.iter().find(onde_define);
        certos_texto += usize::from(primeiro.is_some_and(|(a, _)| a == arquivo));
    }
    assert!(validos >= MINIMO_VALIDAS, "só {validos} símbolos valem");
    relatar(
        "simbolos",
        &json!({"simbolos": validos, "certos": certos, "certos_texto": certos_texto}),
    );
    assert!(certos * 10 >= validos * 9, "{certos} de {validos}");
}

/// F92.1: a mesma medida com o que um modelo escreveu. A pasta traz `resumos.jsonl`
/// (`arquivo`, `resumo`), `palavras.json` (pergunta → palavras a mais) e, depois da primeira
/// rodada, `escolhas.json` (pergunta → arquivos escolhidos entre os 20). Deixa ali os
/// `candidatos.json` que o modelo recebe para escolher.
#[test]
#[ignore = "precisa das respostas de um modelo: ZYLOS_MEDIDA_SENTIDO=<pasta>"]
fn perguntas_pelo_sentido() {
    let pasta = PathBuf::from(std::env::var("ZYLOS_MEDIDA_SENTIDO").unwrap());
    let ler = |nome: &str| std::fs::read_to_string(pasta.join(nome)).ok();
    let resumos: HashMap<String, String> = ler("resumos.jsonl")
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .map(|v| {
            let campo = |c: &str| v[c].as_str().unwrap().to_string();
            (campo("arquivo"), campo("resumo"))
        })
        .collect();
    let palavras: HashMap<String, String> =
        serde_json::from_str(&ler("palavras.json").unwrap()).unwrap();
    let escolhas: HashMap<String, Vec<String>> = ler("escolhas.json")
        .map(|t| serde_json::from_str(&t).unwrap())
        .unwrap_or_default();
    let (g, textos) = codigo();
    let mudancas = HashMap::new();
    let mut candidatos = serde_json::Map::new();
    for conjunto in ["perguntas", "ajuste"] {
        let qs = perguntas(&format!("{conjunto}.jsonl"));
        let procuras: Vec<Procura> = qs
            .iter()
            .map(|(q, _)| Procura {
                pergunta: q,
                palavras: palavras.get(q).map_or("", String::as_str),
            })
            .collect();
        let tudo: Vec<&str> = procuras
            .iter()
            .flat_map(|p| [p.pergunta, p.palavras])
            .collect();
        let r = Relevancia::nova(g, textos, &mudancas, &tudo).com_resumos(&resumos);
        let (mut ordem, mut escolhidos) = (vec![], vec![]);
        for (p, (q, certos)) in procuras.iter().zip(&qs) {
            let v = r.arquivos(*p, &Pesos::default(), 20);
            let nomes: Vec<&str> = v.iter().map(|a| a.arquivo.as_str()).collect();
            ordem.push(posicao(nomes.iter().copied(), certos));
            let escolha = escolhas.get(q).into_iter().flatten().map(String::as_str);
            escolhidos.push(posicao(escolha, certos));
            candidatos.insert(q.clone(), json!(nomes));
            if conjunto == "perguntas" {
                eprintln!("[código] {:?} {:?} {q}", ordem.last(), escolhidos.last());
            }
        }
        relatar(
            &format!("sentido-{conjunto}"),
            &json!({
                "perguntas": qs.len(),
                "recall_5": recall5(&ordem),
                "mrr_10": mrr10(&ordem),
                "entre_20": ordem.iter().flatten().count(),
                "recall_5_escolhido": recall5(&escolhidos),
            }),
        );
    }
    let texto = serde_json::to_string_pretty(&candidatos).unwrap();
    std::fs::write(pasta.join("candidatos.json"), texto).unwrap();
}

#[test]
#[ignore = "à mão: escolhe os pesos"]
fn ajustar_pesos() {
    let (g, textos) = codigo();
    let qs = perguntas("ajuste.jsonl");
    let so_textos: Vec<&str> = qs.iter().map(|(q, _)| q.as_str()).collect();
    let mudancas = HashMap::new();
    let r = Relevancia::nova(g, textos, &mudancas, &so_textos);
    let sinais: Vec<_> = qs
        .iter()
        .map(|(q, certos)| (r.sinais(q.as_str()), certos))
        .collect();
    let medir = |p: &Pesos| {
        let posicoes: Vec<Option<usize>> = sinais
            .iter()
            .map(|(s, certos)| {
                // Quantos passam na frente do melhor arquivo certo.
                let certo = |a: &str| certos.iter().any(|c| c == a);
                let melhor = s
                    .iter()
                    .filter(|s| certo(&s.arquivo))
                    .map(|s| s.nota(p))
                    .fold(0.0, f64::max);
                (melhor > 0.0).then(|| s.iter().filter(|s| s.nota(p) > melhor).count())
            })
            .collect();
        (recall5(&posicoes), mrr10(&posicoes))
    };
    let mut v = vec![];
    for simbolo in [0.0, 0.25, 0.5, 1.0, 1.5] {
        for caminho in [0.0, 0.3, 0.6, 1.0, 1.5] {
            for importancia in [0.0, 0.15, 0.3, 0.6] {
                for teste in [0.3, 0.6, 1.0] {
                    let p = Pesos {
                        simbolo,
                        caminho,
                        importancia,
                        teste,
                        ..Default::default()
                    };
                    v.push((medir(&p), p));
                }
            }
        }
    }
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for (nota, p) in v.iter().take(12) {
        eprintln!("[ajuste] {nota:.3?} {p:?}");
    }
    let palavras = palavras();
    let base: Vec<_> = qs
        .iter()
        .map(|(q, certos)| posicao(base_textual(q, &palavras).into_iter(), certos))
        .collect();
    let padrao = medir(&Pesos::default());
    eprintln!(
        "[ajuste] padrão {padrao:.3?}; texto ({:.3}, {:.3}); {} perguntas",
        recall5(&base),
        mrr10(&base),
        qs.len()
    );
}
