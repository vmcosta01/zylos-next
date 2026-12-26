//! Mede o `web.ler` numa lista de endereços reais (aceite da F69): taxa de sucesso, tempo
//! típico e lento por categoria, e por qual caminho cada página foi lida.
//!
//! `cargo run --release -p zylos-ferramentas --features navegador --example medir_web_ler -- \
//!   evals/rastreador/paginas-ler-100.txt saida.json [filtro]`

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use serde_json::{json, Value};
use zylos_ferramentas::Contexto;
use zylos_pensar::conversa::Parte;

fn percentil(v: &[f64], p: f64) -> f64 {
    let Some(ultimo) = v.len().checked_sub(1) else {
        return 0.0;
    };
    v[(ultimo as f64 * p).round() as usize]
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(lista), Some(saida)) = (a.get(1), a.get(2)) else {
        return Err("uso: medir_web_ler <lista.txt> <saida.json> [filtro]".into());
    };
    let filtro = a.get(3).cloned().unwrap_or_default();
    let amb = |k: &str| std::env::var(k).ok();
    let ler = zylos_ferramentas::web::todas_do_ambiente(&amb)
        .into_iter()
        .find(|f| f.perfil().nome == "web.ler")
        .ok_or("sem web.ler")?;
    let vagas = Arc::new(tokio::sync::Semaphore::new(6));
    let tarefas: Vec<_> = std::fs::read_to_string(lista)?
        .lines()
        .filter(|l| !l.starts_with('#') && l.contains(&filtro))
        .filter_map(|l| l.split_once(' '))
        .map(|(c, u)| {
            let (c, u) = (c.to_string(), u.trim().to_string());
            let (ler, vagas) = (ler.clone(), vagas.clone());
            tokio::spawn(async move {
                let _vaga = vagas.acquire_owned().await;
                let t = Instant::now();
                let r = ler.executar(json!({"url": u}), &Contexto::default()).await;
                let s = t.elapsed().as_secs_f64();
                match r {
                    Ok(x) => {
                        let texto = match x.partes.first() {
                            Some(Parte::Texto { texto }) => texto.as_str(),
                            _ => "",
                        };
                        let caminho = x.dados.as_ref().map(|d| d["caminho"].clone());
                        json!({"categoria": c, "url": u, "ok": true, "segundos": s,
                            "caminho": caminho, "palavras": texto.split_whitespace().count(),
                            "comeco": texto.chars().take(300).collect::<String>()})
                    }
                    Err(e) => json!({"categoria": c, "url": u, "ok": false, "segundos": s,
                        "erro": e.to_string()}),
                }
            })
        })
        .collect();
    let mut itens: Vec<Value> = Vec::new();
    for t in tarefas {
        itens.push(t.await?);
    }
    let mut grupos: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for i in &itens {
        for g in [i["categoria"].as_str().unwrap_or_default(), "todas"] {
            grupos.entry(g.to_string()).or_default().push(i);
        }
    }
    let mut resumo = serde_json::Map::new();
    for (g, v) in grupos {
        let ok = v.iter().filter(|i| i["ok"] == true).count();
        let mut s: Vec<f64> = v.iter().filter_map(|i| i["segundos"].as_f64()).collect();
        s.sort_by(f64::total_cmp);
        let (p50, p95) = (percentil(&s, 0.5), percentil(&s, 0.95));
        println!(
            "{g:10} {ok:3}/{:<3} p50 {p50:6.2} s  p95 {p95:6.2} s",
            v.len()
        );
        resumo.insert(
            g,
            json!({"ok": ok, "total": v.len(), "p50": p50, "p95": p95}),
        );
    }
    std::fs::write(
        saida,
        serde_json::to_string_pretty(&json!({"resumo": resumo, "itens": itens}))?,
    )?;
    zylos_ferramentas::navegador::encerrar_todos().await;
    Ok(())
}
