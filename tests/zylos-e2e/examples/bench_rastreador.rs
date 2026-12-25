//! Benchmark do rastreador em páginas reais (F25.1a).
//!
//! `cargo run --release -p zylos-e2e --example bench_rastreador -- evals/rastreador/paginas-50.txt <saida>`
//!
//! Lê cada URL da lista (uma página, sem seguir links) com o rastreador do gateway: HTTP
//! simples e, quando a página parece precisar de JavaScript, o navegador. Grava
//! `<saida>/pNNN.md` (o Markdown do texto principal, sem a lista de links do fim, na ordem da
//! lista) e `<saida>/resumo.json`, e imprime páginas e segundos. Até 8 páginas ao mesmo
//! tempo. Quem compara com o crawl4AI é `docs/benchmarks/scripts/real_50.py`.

use std::sync::Arc;
use std::time::Instant;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_rastreador::{Pedido, Rastreador};

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lista = a.get(1).expect("uso: bench_rastreador <lista.txt> <saida>");
    let saida =
        std::path::PathBuf::from(a.get(2).expect("uso: bench_rastreador <lista.txt> <saida>"));
    std::fs::create_dir_all(&saida).unwrap();
    let urls: Vec<(String, String)> = std::fs::read_to_string(lista)
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(c, u)| (c.to_string(), u.trim().to_string()))
        .collect();
    let d = tempfile::tempdir().unwrap();
    let amb = |k: &str| std::env::var(k).ok();
    let web = zylos_ferramentas::web::OpcoesWeb::do_ambiente(&amb);
    let nav = zylos_ferramentas::navegador::Sessoes::travadas_do_ambiente(&amb, web.clone());
    let r = Arc::new(Rastreador::novo(d.path(), web).com_renderizador(Arc::new(
        zylos_ferramentas::renderizar::PeloNavegador::novo(nav),
    )));
    let vagas = Arc::new(tokio::sync::Semaphore::new(8));
    let t = Instant::now();
    let tarefas: Vec<_> = urls
        .iter()
        .enumerate()
        .map(|(i, (cat, url))| {
            let (r, vagas, cat, url, saida) =
                (r.clone(), vagas.clone(), cat.clone(), url.clone(), saida.clone());
            tokio::spawn(async move {
                let _v = vagas.acquire_owned().await.unwrap();
                let inicio = Instant::now();
                let mut p = Pedido::novo(url.clone());
                p.profundidade = 0;
                p.max_paginas = 1;
                let e = match r.criar(p) {
                    Ok(e) => e,
                    Err(m) => return json!({"n": i, "url": url, "categoria": cat, "ok": false, "erro": m}),
                };
                let fim = r.rodar(&e.id, CancellationToken::new(), None).await;
                let pg = r.paginas(&e.id, 1, 1).into_iter().next();
                let s = inicio.elapsed().as_secs_f64();
                match (fim, pg) {
                    (Ok(_), Some(pg)) => {
                        let md = pg.documento.markdown.clone();
                        let corpo = md.rsplit_once("\n\nLinks:\n").map(|x| x.0).unwrap_or(&md);
                        std::fs::write(saida.join(format!("p{i:03}.md")), corpo).unwrap();
                        json!({"n": i, "url": url, "categoria": cat, "ok": true,
                               "renderizada": pg.renderizada, "segundos": s,
                               "palavras": corpo.split_whitespace().count()})
                    }
                    (fim, _) => {
                        let erro = match fim {
                            Err(m) => m,
                            Ok(e) => e.erros.first().map(|x| x.erro.clone()).unwrap_or_default(),
                        };
                        json!({"n": i, "url": url, "categoria": cat, "ok": false, "erro": erro, "segundos": s})
                    }
                }
            })
        })
        .collect();
    let mut resumo: Vec<Value> = Vec::new();
    for t in tarefas {
        resumo.push(t.await.unwrap());
    }
    let segundos = t.elapsed().as_secs_f64();
    let ok = resumo.iter().filter(|x| x["ok"] == true).count();
    std::fs::write(
        saida.join("resumo.json"),
        serde_json::to_string_pretty(
            &json!({"segundos": segundos, "paginas": ok, "itens": resumo}),
        )
        .unwrap(),
    )
    .unwrap();
    println!(
        "zylos: {ok} páginas em {segundos:.2} s ({:.1} pág/min)",
        ok as f64 * 60.0 / segundos
    );
}
