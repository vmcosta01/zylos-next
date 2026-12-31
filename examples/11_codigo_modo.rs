//! 10 — Benchmark do code mode (F30): as mesmas tarefas com chamadas diretas e com
//! `programa.executar`, medindo tokens, voltas do modelo, tempo e acerto.
//!
//! `cargo run -p zylos-exemplos --example 11_codigo_modo`
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo numa tarefa de vários passos (o CI
//! confere que os dois modos acertam e que o programa gasta menos voltas). Com `ZYLOS_BOT`,
//! roda as 20 tarefas com o modelo real:
//!
//! - 5 de um passo, 10 de vários passos e 5 com dados grandes (catálogo de 500 produtos);
//! - `ZYLOS_BENCH_TAREFAS=6` roda só as 2 primeiras de cada grupo (o noturno usa assim);
//! - `ZYLOS_BENCH_REPETICOES=3` repete cada tarefa;
//! - `ZYLOS_BENCH_SAIDA=arquivo.json` grava as medidas;
//! - `ZYLOS_BENCH_GRUPO="dados grandes"` mede um grupo só.
//!
//! As ferramentas são falsas e determinísticas (`loja.*`, `clima.agora`, `cambio.cotacao`),
//! então a resposta certa é conhecida.

use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, EstadoExecucao, Execucao, PedidoExecucao, TipoPasso};
use zylos_exemplos::{agente, limites, modelo_real, resultados, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::Mensagem;

// ------------------------------------------------------------ o mundo falso

const CATEGORIAS: [&str; 5] = ["livros", "ferramentas", "cozinha", "jardim", "brinquedos"];
const CIDADES: [&str; 8] = [
    "Recife",
    "Porto Alegre",
    "Manaus",
    "Curitiba",
    "Salvador",
    "Belo Horizonte",
    "Natal",
    "Goiânia",
];
const MOEDAS: [(&str, f64); 4] = [("USD", 5.12), ("EUR", 5.58), ("GBP", 6.47), ("JPY", 0.034)];

fn preco(id: u64) -> f64 {
    ((id * 7919) % 99_000 + 1_000) as f64 / 100.0
}
fn categoria(id: u64) -> &'static str {
    CATEGORIAS[((id * 31) % 5) as usize]
}
fn estoque(id: u64) -> u64 {
    if id.is_multiple_of(9) {
        0
    } else {
        (id * 13) % 40
    }
}
fn produto(id: u64) -> Value {
    json!({
        "id": id,
        "nome": format!("Produto {id}"),
        "categoria": categoria(id),
        "preco": preco(id),
        "descricao": format!("Descrição longa do produto {id}: {}", "material resistente, garantia de um ano, entrega em todo o Brasil. ".repeat(3)),
    })
}
fn temperatura(c: &str) -> i64 {
    18 + (c.bytes().map(u64::from).sum::<u64>() % 17) as i64
}
fn umidade(c: &str) -> i64 {
    40 + (c.len() as i64 * 7) % 50
}
fn cotacao(m: &str) -> Option<f64> {
    MOEDAS.iter().find(|(n, _)| *n == m).map(|(_, v)| *v)
}

struct Falsa {
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Falsa {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let v = match self.perfil.nome.as_str() {
            "loja.listar" => {
                let p = a["pagina"].as_u64().unwrap_or(1).clamp(1, 10);
                let itens: Vec<Value> = ((p - 1) * 50 + 1..=p * 50).map(produto).collect();
                json!({"pagina": p, "paginas": 10, "itens": itens})
            }
            "loja.produto" => {
                let id = a["id"].as_u64().unwrap_or(0);
                if !(1..=500).contains(&id) {
                    return Err(ErroFerramenta::falhou(format!("produto {id} não existe")));
                }
                let mut p = produto(id);
                p["estoque"] = json!(estoque(id));
                p
            }
            "clima.agora" => {
                let c = a["cidade"].as_str().unwrap_or_default();
                if !CIDADES.contains(&c) {
                    return Err(ErroFerramenta::falhou(format!("cidade desconhecida: {c}")));
                }
                json!({"cidade": c, "temperatura_c": temperatura(c), "umidade": umidade(c),
                       "boletim": "Céu com poucas nuvens, ventos fracos, sem previsão de chuva nas próximas horas. ".repeat(4)})
            }
            "cambio.cotacao" => {
                let m = a["moeda"].as_str().unwrap_or_default();
                match cotacao(m) {
                    Some(v) => json!({"moeda": m, "reais_por_unidade": v}),
                    None => return Err(ErroFerramenta::falhou(format!("moeda desconhecida: {m}"))),
                }
            }
            _ => unreachable!(),
        };
        Ok(Saida::texto(v.to_string()))
    }
}

fn registro() -> Registro {
    let mut r = Registro::com_embutidas();
    let defs = [
        (
            "loja.listar",
            "Lista o catálogo da loja, 50 produtos por página (10 páginas).",
            json!({"type":"object","properties":{"pagina":{"type":"integer","minimum":1,"maximum":10}},"required":["pagina"]}),
        ),
        (
            "loja.produto",
            "Um produto do catálogo pelo id (1 a 500), com o estoque.",
            json!({"type":"object","properties":{"id":{"type":"integer"}},"required":["id"]}),
        ),
        (
            "clima.agora",
            "Clima agora numa cidade (temperatura em °C e umidade em %).",
            json!({"type":"object","properties":{"cidade":{"type":"string"}},"required":["cidade"]}),
        ),
        (
            "cambio.cotacao",
            "Quantos reais vale uma unidade da moeda (USD, EUR, GBP, JPY).",
            json!({"type":"object","properties":{"moeda":{"type":"string"}},"required":["moeda"]}),
        ),
    ];
    for (nome, desc, esquema) in defs {
        r.registrar(Falsa {
            perfil: Perfil::novo(nome, desc, esquema, Efeito::Leitura),
        })
        .unwrap();
    }
    r
}

// ------------------------------------------------------------ as tarefas

struct Tarefa {
    grupo: &'static str,
    texto: String,
    esperado: f64,
}

fn tarefas() -> Vec<Tarefa> {
    let soma = |ids: &[u64]| ids.iter().map(|i| preco(*i)).sum::<f64>();
    let todos = 1..=500u64;
    let livros: Vec<f64> = todos
        .clone()
        .filter(|i| categoria(*i) == "livros")
        .map(preco)
        .collect();
    let mais_quente = |cs: &[&str]| -> f64 {
        let c = cs.iter().max_by_key(|c| temperatura(c)).unwrap();
        temperatura(c) as f64
    };
    let t = |grupo, texto: String, esperado| Tarefa {
        grupo,
        texto,
        esperado,
    };
    vec![
        // Um passo.
        t("um passo", "Qual a temperatura agora em Recife, em °C?".into(), temperatura("Recife") as f64),
        t("um passo", "Quanto custa o produto 17 da loja?".into(), preco(17)),
        t("um passo", "Quantos reais vale 1 dólar (USD) agora?".into(), 5.12),
        t("um passo", "Quantas unidades do produto 230 há no estoque?".into(), estoque(230) as f64),
        t("um passo", "Qual a umidade agora em Porto Alegre, em %?".into(), umidade("Porto Alegre") as f64),
        // Vários passos.
        t("vários passos", "Some os preços dos produtos 3, 7, 12, 25 e 40 da loja.".into(), soma(&[3, 7, 12, 25, 40])),
        t("vários passos", "Entre Recife, Manaus, Curitiba, Salvador e Natal, qual a maior temperatura agora, em °C?".into(),
          mais_quente(&["Recife", "Manaus", "Curitiba", "Salvador", "Natal"])),
        t("vários passos", "Qual o maior preço entre os produtos 11, 22, 33, 44, 55, 66, 77 e 88?".into(),
          [11u64, 22, 33, 44, 55, 66, 77, 88].iter().map(|i| preco(*i)).fold(0.0, f64::max)),
        t("vários passos", "Quanto custa o produto 99 em dólares (USD)? Arredonde para 2 casas.".into(),
          (preco(99) / 5.12 * 100.0).round() / 100.0),
        t("vários passos", "Qual a média da umidade agora em Recife, Manaus, Natal e Goiânia? Arredonde para 2 casas.".into(),
          (["Recife", "Manaus", "Natal", "Goiânia"].iter().map(|c| umidade(c)).sum::<i64>() as f64 / 4.0 * 100.0).round() / 100.0),
        t("vários passos", "Some o estoque dos produtos 101, 102, 103, 104, 105 e 106.".into(),
          (101..=106u64).map(estoque).sum::<u64>() as f64),
        t("vários passos", "Qual a diferença de temperatura, em °C, entre Manaus e Curitiba (Manaus menos Curitiba)?".into(),
          (temperatura("Manaus") - temperatura("Curitiba")) as f64),
        t("vários passos", "Dos produtos 9, 18, 20, 27, 31, 36, 40, 45, 50 e 54, quantos estão sem estoque?".into(),
          [9u64, 18, 20, 27, 31, 36, 40, 45, 50, 54].iter().filter(|i| estoque(**i) == 0).count() as f64),
        t("vários passos", "Some os preços dos produtos 5, 6 e 8 e converta para euros (EUR). Arredonde para 2 casas.".into(),
          (soma(&[5, 6, 8]) / 5.58 * 100.0).round() / 100.0),
        t("vários passos", "Quantos reais vale, somando, 1 unidade de cada moeda: USD, EUR, GBP e JPY? Arredonde para 2 casas.".into(),
          (MOEDAS.iter().map(|(_, v)| v).sum::<f64>() * 100.0).round() / 100.0),
        // Dados grandes.
        t("dados grandes", "Quantos produtos da categoria \"ferramentas\" há no catálogo inteiro da loja?".into(),
          todos.clone().filter(|i| categoria(*i) == "ferramentas").count() as f64),
        t("dados grandes", "Qual o preço médio dos produtos da categoria \"livros\" no catálogo inteiro? Arredonde para 2 casas.".into(),
          (livros.iter().sum::<f64>() / livros.len() as f64 * 100.0).round() / 100.0),
        t("dados grandes", "Qual o menor preço do catálogo inteiro da loja?".into(),
          todos.clone().map(preco).fold(f64::MAX, f64::min)),
        t("dados grandes", "Quantos produtos do catálogo inteiro custam mais de 900 reais?".into(),
          todos.clone().filter(|i| preco(*i) > 900.0).count() as f64),
        t("dados grandes", "Some os preços de todos os produtos da página 4 do catálogo. Arredonde para 2 casas.".into(),
          ((151..=200u64).map(preco).sum::<f64>() * 100.0).round() / 100.0),
    ]
}

/// Os números de uma resposta (aceita "1.234,56", "1234.56" e "1,234.56").
fn numeros(t: &str) -> Vec<f64> {
    let mut v = Vec::new();
    for bruto in t.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',' || c == '-')) {
        let s = bruto.trim_matches(|c| c == '.' || c == ',');
        if !s.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        let candidatos = [
            s.replace('.', "").replace(',', "."),
            s.replace(',', ""),
            s.to_string(),
        ];
        for c in candidatos {
            if let Ok(x) = c.parse::<f64>() {
                v.push(x);
            }
        }
    }
    v
}

fn acertou(resposta: &str, esperado: f64) -> bool {
    numeros(resposta)
        .iter()
        .any(|x| (x - esperado).abs() <= 0.011 + esperado.abs() * 1e-6)
}

// ------------------------------------------------------------ medir

#[derive(Debug, Clone)]
struct Medida {
    tarefa: usize,
    grupo: &'static str,
    modo: &'static str,
    ok: bool,
    tokens_entrada: u64,
    tokens_saida: u64,
    voltas: u32,
    chamadas_ferramenta: u32,
    /// F40.13: vezes que o zylos pegou o modelo dizendo que terminou sem verificar.
    falsas_conclusoes: u32,
    segundos: f64,
}

impl Medida {
    fn json(&self) -> Value {
        json!({
            "tarefa": self.tarefa, "grupo": self.grupo, "modo": self.modo, "ok": self.ok,
            "tokens_entrada": self.tokens_entrada, "tokens_saida": self.tokens_saida,
            "voltas": self.voltas, "chamadas_ferramenta": self.chamadas_ferramenta,
            "falsas_conclusoes": self.falsas_conclusoes,
            "segundos": self.segundos,
        })
    }
}

const SISTEMA: &str =
    "Você resolve a tarefa com as ferramentas (não invente números) e termina com uma \
frase curta que traz o número pedido.";

async fn rodar(a: &Agente, tarefa: &str) -> (Execucao, f64) {
    let mut l = limites();
    if modelo_real() {
        l.max_passos = 40;
        l.max_segundos = 600;
        l.max_custo_usd = l.max_custo_usd.map(|c| c.max(0.30));
    }
    let t = Instant::now();
    let e = a
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "benchmark".into(),
                sistema: SISTEMA.into(),
                tarefa: tarefa.into(),
                historico: vec![],
                limites: l,
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    zylos_exemplos::gravar_para_portao(&e);
    (e, t.elapsed().as_secs_f64())
}

fn programas() -> Arc<zylos_ferramentas::codigo::ProgramasWasm> {
    let op = zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok());
    Arc::new(zylos_ferramentas::codigo::ProgramasWasm::novo(op.wasm))
}

fn medir(i: usize, t: &Tarefa, modo: &'static str, e: &Execucao, s: f64) -> Medida {
    let resposta = e.resposta.clone().unwrap_or_default();
    Medida {
        tarefa: i + 1,
        grupo: t.grupo,
        modo,
        ok: e.estado == EstadoExecucao::Concluida && acertou(&resposta, t.esperado),
        tokens_entrada: e.gasto.tokens_entrada,
        tokens_saida: e.gasto.tokens_saida,
        voltas: e.gasto.chamadas_modelo,
        chamadas_ferramenta: e
            .passos
            .iter()
            .filter(|p| p.tipo == TipoPasso::Ferramenta)
            .count() as u32,
        falsas_conclusoes: zylos_agente::conclusao::falsas_conclusoes(e),
        segundos: s,
    }
}

fn mediana(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let m = v.len() / 2;
    if v.len().is_multiple_of(2) {
        (v[m - 1] + v[m]) / 2.0
    } else {
        v[m]
    }
}

/// Os modos medidos: só as ferramentas, programa sempre visível e programa sob demanda.
const MODOS: [&str; 3] = ["direto", "programa", "sob_demanda"];

fn relatorio(ms: &[Medida]) {
    println!("\n| Grupo | Modo | Acerto | Tokens de entrada (mediana) | Voltas (mediana) | Tempo s (mediana) |");
    println!("|---|---|---|---|---|---|");
    for g in ["um passo", "vários passos", "dados grandes"] {
        let mut base = None;
        for modo in MODOS {
            let v: Vec<&Medida> = ms
                .iter()
                .filter(|m| m.grupo == g && m.modo == modo)
                .collect();
            if v.is_empty() {
                continue;
            }
            let ok = v.iter().filter(|m| m.ok).count();
            let tok = mediana(v.iter().map(|m| m.tokens_entrada as f64).collect());
            let vol = mediana(v.iter().map(|m| m.voltas as f64).collect());
            let seg = mediana(v.iter().map(|m| m.segundos).collect());
            let var = match base {
                Some((bt, bv, bs)) if modo != "direto" => {
                    let pct = |a: f64, b: f64| {
                        if b > 0.0 {
                            format!(" ({:+.0}%)", (a / b - 1.0) * 100.0)
                        } else {
                            String::new()
                        }
                    };
                    (pct(tok, bt), pct(vol, bv), pct(seg, bs))
                }
                _ => Default::default(),
            };
            println!(
                "| {g} | {modo} | {ok}/{} | {tok:.0}{} | {vol:.1}{} | {seg:.1}{} |",
                v.len(),
                var.0,
                var.1,
                var.2
            );
            if modo == "direto" {
                base = Some((tok, vol, seg));
            }
        }
    }
}

// ------------------------------------------------------------ sem modelo: roteiro

/// Roteiro da tarefa "some os preços de 3, 7, 12, 25 e 40": direto pede um produto por volta;
/// com programa, manda um JavaScript que busca os cinco em paralelo.
fn roteiro(modo: &'static str) -> Arc<CerebroRoteiro> {
    const IDS: [u64; 5] = [3, 7, 12, 25, 40];
    CerebroRoteiro::novo(move |msgs: &[Mensagem]| {
        let n = resultados(msgs);
        if modo == "programa" {
            if n == 0 {
                return Volta::Ferramenta {
                    nome: "programa.executar".into(),
                    argumentos: json!({"linguagem": "javascript", "codigo":
                        "const ps = await Promise.all([3, 7, 12, 25, 40].map(id => zylos.loja.produto({ id })));\n\
                         return Math.round(ps.reduce((s, p) => s + p.preco, 0) * 100) / 100;"}),
                };
            }
            let t = zylos_exemplos::ultimo_resultado(msgs).unwrap_or_default();
            let v = t
                .lines()
                .skip_while(|l| !l.starts_with("Resultado:"))
                .nth(1)
                .unwrap_or("?")
                .to_string();
            return Volta::Texto(format!("A soma é {v}."));
        }
        if n < IDS.len() {
            return Volta::Ferramenta {
                nome: "loja.produto".into(),
                argumentos: json!({"id": IDS[n]}),
            };
        }
        let soma: f64 = msgs
            .iter()
            .filter_map(|m| match m {
                Mensagem::ResultadoFerramenta { partes, .. } => {
                    partes.iter().find_map(|p| match p {
                        zylos_pensar::conversa::Parte::Texto { texto } => {
                            serde_json::from_str::<Value>(texto).ok()?["preco"].as_f64()
                        }
                        _ => None,
                    })
                }
                _ => None,
            })
            .sum();
        Volta::Texto(format!("A soma é {:.2}.", soma))
    })
}

#[tokio::main]
async fn main() {
    let todas = tarefas();
    if !modelo_real() {
        let t = &todas[5];
        let mut ms = Vec::new();
        for modo in ["direto", "programa"] {
            let mut a = agente(roteiro(modo), registro());
            if modo == "programa" {
                a = a.com_programas(programas());
            }
            let (e, s) = rodar(&a, &t.texto).await;
            let m = medir(5, t, modo, &e, s);
            println!(
                "{modo}: {} (resposta {:?}, voltas {}, chamadas {})",
                if m.ok { "ok" } else { "ERRO" },
                e.resposta.unwrap_or_default(),
                m.voltas,
                m.chamadas_ferramenta
            );
            ms.push(m);
        }
        assert!(ms.iter().all(|m| m.ok), "as duas formas precisam acertar");
        assert!(
            ms[1].voltas < ms[0].voltas,
            "o programa precisa gastar menos voltas"
        );
        println!("Com ZYLOS_BOT=<bot> o benchmark roda as 20 tarefas com o modelo real.");
        return;
    }

    let n_tarefas: usize = std::env::var("ZYLOS_BENCH_TAREFAS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let reps: usize = std::env::var("ZYLOS_BENCH_REPETICOES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .max(1);
    // Com menos de 20, pega as primeiras de cada grupo, por igual. Com 20 (o padrão), todas:
    // o grupo de vários passos tem 10, e `20.div_ceil(3)` = 7 deixava 3 de fora (aceite de
    // 2026-12-08: a rodada "completa" mediu 17 tarefas).
    let por_grupo = if n_tarefas >= todas.len() {
        todas.len()
    } else {
        n_tarefas.div_ceil(3).max(1)
    };
    // `ZYLOS_BENCH_GRUPO` mede um grupo só (repetir o que um limite de taxa cortou).
    let grupo = std::env::var("ZYLOS_BENCH_GRUPO").ok();
    let escolhidas: Vec<(usize, &Tarefa)> = ["um passo", "vários passos", "dados grandes"]
        .iter()
        .filter(|g| grupo.as_deref().is_none_or(|x| x == **g))
        .flat_map(|g| {
            todas
                .iter()
                .enumerate()
                .filter(move |(_, t)| t.grupo == *g)
                .take(por_grupo)
        })
        .collect();
    let mut ms = Vec::new();
    for (i, t) in escolhidas {
        for _ in 0..reps {
            for modo in MODOS {
                // `sob_demanda` (o padrão do gateway, F30): o programa só aparece quando a
                // execução pede (dados grandes ou laço longo).
                let base = if modo == "direto" {
                    "direto"
                } else {
                    "programa"
                };
                let mut a = agente(roteiro(base), registro());
                if modo != "direto" {
                    a = a.com_programas(programas());
                }
                if modo == "sob_demanda" {
                    a = a.com_programa_sob_demanda(Default::default());
                }
                let (e, s) = rodar(&a, &t.texto).await;
                let m = medir(i, t, modo, &e, s);
                println!(
                    "{:>2}. [{}] {modo}: {} · {} tokens de entrada · {} voltas · {:.1} s · {:?} · {}",
                    i + 1,
                    t.grupo,
                    if m.ok { "ok" } else { "ERRO" },
                    m.tokens_entrada,
                    m.voltas,
                    m.segundos,
                    e.resposta
                        .as_deref()
                        .unwrap_or_else(|| e.erro.as_deref().unwrap_or(""))
                        .chars()
                        .take(100)
                        .collect::<String>(),
                    // O portão do noturno acusa pelo id da execução.
                    e.id
                );
                ms.push(m);
            }
        }
    }
    relatorio(&ms);
    if let Ok(arq) = std::env::var("ZYLOS_BENCH_SAIDA") {
        let v =
            serde_json::to_string_pretty(&ms.iter().map(Medida::json).collect::<Vec<_>>()).unwrap();
        std::fs::write(&arq, v).expect("gravar as medidas");
        println!("medidas em {arq}");
    }
}
