//! Medidor da abertura da sandbox (17.13): quanto tempo cada execução gasta só para abrir.
//!
//! Roda processo real (harness = false), sem criterion. O custo de abrir é o tempo total
//! menos o tempo do programa medido por dentro dele. `cargo test --benches` passa `--test`
//! e `cargo bench -- --list` passa `--list`: nesses casos sai sem medir.
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use zylos_sandbox::executor::{Executor, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::executor_conteiner::{ExecutorDocker, ExecutorPodman};
use zylos_sandbox::executor_nativo::ExecutorNativo;
use zylos_sandbox::executor_wasm::{ExecutorWasm, OpcoesWasm};
use zylos_sandbox::executor_wsl::ExecutorWsl;
const LIMITE_ABERTURA_PCT: f64 = 20.0;
const RODADAS_PADRAO: usize = 10;
const TEMPO_LIMITE: Duration = Duration::from_secs(120);
const MEMORIA_BYTES: u64 = 256 * 1024 * 1024;
fn pasta_runtimes() -> PathBuf {
    std::env::var_os("ZYLOS_RUNTIMES_DIR")
        .map(Into::into)
        .unwrap_or_else(|| Path::new(env!("CARGO_TARGET_TMPDIR")).join("zylos-runtimes"))
}
/// O WASM com os runtimes já baixados e compilados: o preparo conta no tempo limite e
/// leva minutos na primeira vez.
async fn wasm() -> Arc<dyn Executor> {
    let e = ExecutorWasm::novo(OpcoesWasm::em(pasta_runtimes()));
    e.preparar().await.expect("runtimes wasm");
    Arc::new(e)
}
/// `ZYLOS_TESTE_EXECUTORES=nativo,wasm` limita os executores medidos.
fn pedido(nome: &str) -> bool {
    std::env::var("ZYLOS_TESTE_EXECUTORES")
        .map(|l| l.split(',').any(|x| x.trim() == nome))
        .unwrap_or(true)
}
async fn disponiveis() -> Vec<Arc<dyn Executor>> {
    let mut v: Vec<Arc<dyn Executor>> = Vec::new();
    if pedido("wasm") {
        v.push(wasm().await);
    }
    for e in [
        Arc::new(ExecutorDocker::default()) as Arc<dyn Executor>,
        Arc::new(ExecutorPodman::default()),
        Arc::new(ExecutorWsl::novo(std::env::temp_dir())),
        Arc::new(ExecutorNativo::do_ambiente(&|k| std::env::var(k).ok())),
    ] {
        if !pedido(e.nome()) {
            continue;
        }
        if e.disponivel().await {
            v.push(e);
        } else {
            eprintln!("{}: indisponível, pulado", e.nome());
        }
    }
    v
}
fn rodadas() -> usize {
    std::env::var("ZYLOS_BENCH_RODADAS")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        // A primeira rodada é a fria e fica fora da mediana.
        .filter(|n| *n > 1)
        .unwrap_or(RODADAS_PADRAO)
}
fn suporta(e: &Arc<dyn Executor>, l: Linguagem) -> bool {
    e.capacidades().linguagens.contains(&l)
}
/// Programa que imprime 1 e, na última linha, o tempo interno em milissegundos.
fn programa_curto(l: Linguagem) -> String {
    match l {
        Linguagem::Python => r#"import time
_t0 = time.perf_counter()
print(1)
print(f'__DENTRO__={int((time.perf_counter() - _t0) * 1000)}')
"#
        .to_string(),
        Linguagem::Javascript => r#"const _t0 = performance.now();
console.log(1);
console.log(`__DENTRO__=${Math.round(performance.now() - _t0)}`);
"#
        .to_string(),
        _ => String::new(),
    }
}
/// Programa de trabalho extra: cerca de 300 ms de conta em laço, com o tempo interno.
fn programa_medio(l: Linguagem) -> String {
    match l {
        Linguagem::Python => r#"import time
_t0 = time.perf_counter()
_soma = 0
for _i in range(3000000):
    _soma += _i % 7
print(_soma)
print(f'__DENTRO__={int((time.perf_counter() - _t0) * 1000)}')
"#
        .to_string(),
        Linguagem::Javascript => r#"const _t0 = performance.now();
let _soma = 0;
for (let _i = 0; _i < 3000000; _i++) { _soma += _i % 7; }
console.log(_soma);
console.log(`__DENTRO__=${Math.round(performance.now() - _t0)}`);
"#
        .to_string(),
        _ => String::new(),
    }
}
/// Uma execução de conversa: lê `n.txt`, soma 1 e grava de volta.
fn programa_conversa(l: Linguagem) -> String {
    match l {
        Linguagem::Python => r#"import time
_t0 = time.perf_counter()
try:
    with open('n.txt') as _f:
        _n = int(_f.read().strip() or '0')
except FileNotFoundError:
    _n = 0
with open('n.txt', 'w') as _f:
    _f.write(str(_n + 1))
print(_n + 1)
print(f'__DENTRO__={int((time.perf_counter() - _t0) * 1000)}')
"#
        .to_string(),
        Linguagem::Javascript => r#"const _t0 = performance.now();
const _fs = require('fs');
let _n = 0;
try { _n = parseInt(_fs.readFileSync('n.txt', 'utf8').trim() || '0', 10); } catch (_e) {}
_fs.writeFileSync('n.txt', String(_n + 1));
console.log(_n + 1);
console.log(`__DENTRO__=${Math.round(performance.now() - _t0)}`);
"#
        .to_string(),
        _ => String::new(),
    }
}
/// Extrai o tempo interno impresso na última linha (`__DENTRO__=<ms>`).
fn dentro_ms(r: &ResultadoExecucao) -> Result<u64, String> {
    let linha = r
        .saida
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with("__DENTRO__="))
        .ok_or_else(|| format!("sem linha __DENTRO__ na saída: {:?}", r.saida))?;
    linha
        .trim_start()
        .strip_prefix("__DENTRO__=")
        .and_then(|v| v.trim().parse::<u64>().ok())
        .ok_or_else(|| format!("linha __DENTRO__ inválida: {linha:?}"))
}
async fn executar(
    e: &Arc<dyn Executor>,
    d: &tempfile::TempDir,
    l: Linguagem,
    codigo: &str,
) -> Result<(Duration, u64), String> {
    let inicio = Instant::now();
    let p = PedidoExecucao {
        linguagem: l,
        codigo: codigo.into(),
        pasta_trabalho: d.path().to_path_buf(),
        tempo_limite: TEMPO_LIMITE,
        memoria_bytes: MEMORIA_BYTES,
        rede: None,
    };
    let r = e
        .executar(&p)
        .await
        .map_err(|x| format!("{}: {x}", e.nome()))?;
    let total = inicio.elapsed();
    if r.codigo_saida != 0 {
        return Err(format!(
            "{}: código de saída {}: {}{}",
            e.nome(),
            r.codigo_saida,
            r.saida,
            r.erros
        ));
    }
    Ok((total, dentro_ms(&r)?))
}
fn mediana(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n == 0 {
        return 0.0;
    }
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}
fn p95(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((v.len() as f64 * 0.95).ceil() as usize).saturating_sub(1);
    v[idx.min(v.len() - 1)]
}
fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
fn fmt_ms(v: f64) -> String {
    if v >= 1000.0 {
        format!("{:.2}s", v / 1000.0)
    } else {
        format!("{v:.1}ms")
    }
}
fn pct(abertura: f64, total: f64) -> f64 {
    if total <= 0.0 {
        0.0
    } else {
        abertura / total * 100.0
    }
}
struct Linha {
    executor: String,
    linguagem: String,
    cenario: String,
    total_med: f64,
    dentro_med: f64,
    abertura_med: f64,
    abertura_pct: f64,
    p95: f64,
    fria: f64,
}
async fn medir_cenario(
    e: &Arc<dyn Executor>,
    l: Linguagem,
    cenario: &str,
    rodadas: usize,
) -> Result<Linha, String> {
    let mut totais: Vec<f64> = Vec::new();
    let mut dentro: Vec<f64> = Vec::new();
    let mut aberturas: Vec<f64> = Vec::new();
    let mut fria: Option<f64> = None;
    for i in 0..=rodadas {
        let d = tempfile::tempdir().map_err(|x| format!("tempdir: {x}"))?;
        let (total, dentro_ms) = match cenario {
            "curto" => executar(e, &d, l, &programa_curto(l)).await?,
            "medio" => executar(e, &d, l, &programa_medio(l)).await?,
            "conversa" => {
                let mut ultimo: Option<(Duration, u64)> = None;
                for _ in 0..10 {
                    ultimo = Some(executar(e, &d, l, &programa_conversa(l)).await?);
                }
                let (total, dentro_ms) = ultimo.ok_or("conversa sem execuções")?;
                let conteudo = std::fs::read_to_string(d.path().join("n.txt"))
                    .map_err(|x| format!("n.txt: {x}"))?;
                if conteudo.trim() != "10" {
                    return Err(format!(
                        "{}: n.txt terminou em {:?}, esperado 10",
                        e.nome(),
                        conteudo
                    ));
                }
                (total, dentro_ms)
            }
            _ => return Err(format!("cenário desconhecido: {cenario}")),
        };
        if i == 0 {
            fria = Some(ms(total));
            continue;
        }
        totais.push(ms(total));
        dentro.push(dentro_ms as f64);
        aberturas.push(ms(total) - dentro_ms as f64);
    }
    let total_med = mediana(totais.clone());
    let dentro_med = mediana(dentro.clone());
    let abertura_med = mediana(aberturas.clone());
    Ok(Linha {
        executor: e.nome().to_string(),
        linguagem: match l {
            Linguagem::Python => "python".to_string(),
            Linguagem::Javascript => "javascript".to_string(),
            _ => format!("{l:?}"),
        },
        cenario: cenario.to_string(),
        total_med,
        dentro_med,
        abertura_med,
        abertura_pct: pct(abertura_med, total_med),
        p95: p95(totais),
        fria: fria.unwrap_or(0.0),
    })
}
#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--test" || a == "--list") {
        return;
    }
    let rodadas = rodadas();
    let mut linhas: Vec<Linha> = Vec::new();
    let mut por_executor: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for e in disponiveis().await {
        for l in [Linguagem::Python, Linguagem::Javascript] {
            if !suporta(&e, l) {
                continue;
            }
            for cenario in ["curto", "medio", "conversa"] {
                match medir_cenario(&e, l, cenario, rodadas).await {
                    Ok(linha) => {
                        if cenario == "medio" {
                            por_executor
                                .entry(linha.executor.clone())
                                .or_default()
                                .push(linha.abertura_pct);
                        }
                        linhas.push(linha);
                    }
                    Err(x) => eprintln!("{} {l:?} {cenario}: {x}", e.nome()),
                }
            }
        }
    }
    println!(
        "| executor | linguagem | cenário | total mediano | dentro mediano | abertura mediana | abertura % do total | p95 | fria |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for l in &linhas {
        println!(
            "| {} | {} | {} | {} | {} | {} | {:.1}% | {} | {} |",
            l.executor,
            l.linguagem,
            l.cenario,
            fmt_ms(l.total_med),
            fmt_ms(l.dentro_med),
            fmt_ms(l.abertura_med),
            l.abertura_pct,
            fmt_ms(l.p95),
            fmt_ms(l.fria)
        );
    }
    for (executor, pcts) in &por_executor {
        let med = mediana(pcts.clone());
        let acima = if med > LIMITE_ABERTURA_PCT {
            "acima"
        } else {
            "abaixo"
        };
        println!("17.13 {executor}: abertura {med:.1}% no caso médio: {acima} do limite de 20%");
    }
    if let Ok(arquivo) = std::env::var("ZYLOS_BENCH_JSON") {
        let mut arr = Vec::new();
        for l in &linhas {
            arr.push(json!({
                "executor": l.executor,
                "linguagem": l.linguagem,
                "cenario": l.cenario,
                "total_mediano_ms": l.total_med,
                "dentro_mediano_ms": l.dentro_med,
                "abertura_mediana_ms": l.abertura_med,
                "abertura_pct": l.abertura_pct,
                "p95_ms": l.p95,
                "fria_ms": l.fria,
            }));
        }
        if let Err(x) = std::fs::write(
            &arquivo,
            serde_json::to_string_pretty(&arr).unwrap_or_default(),
        ) {
            eprintln!("ZYLOS_BENCH_JSON: {x}");
            std::process::exit(1);
        }
    }
}
