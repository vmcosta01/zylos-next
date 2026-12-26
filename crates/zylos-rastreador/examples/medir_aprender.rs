//! Aceite da 34.6 em 20 sites: `web.aprender` em cada um, depois `web.consultar` com argumentos
//! novos, comparando o tempo com o de abrir o navegador. Passa com 70% dos sites respondendo
//! sem navegador e mediana de tempo 5 vezes menor.
//!
//! `cargo run --release -p zylos-rastreador --example medir_aprender -- \
//!   evals/rastreador/sites-aprender-20.json saida.json`

use std::time::Instant;

use serde_json::{json, Value};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::roteiro::{AcaoPagina, Roteiro};
use zylos_ferramentas::web::{esquecer_robots, OpcoesWeb};
use zylos_ferramentas::Contexto;
use zylos_rastreador::aprender::{Argumentos, Receita};
use zylos_rastreador::ferramenta_aprender::ferramentas;

fn mediana(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(lista), Some(saida)) = (a.get(1), a.get(2)) else {
        return Err("uso: medir_aprender <sites.json> <saida.json>".into());
    };
    let amb = |k: &str| std::env::var(k).ok();
    let op = OpcoesWeb::do_ambiente(&amb);
    let sessoes = Sessoes::travadas_do_ambiente(&amb, op.clone());
    let pasta = std::env::temp_dir().join(format!("zylos-medir-aprender-{}", std::process::id()));
    let fs = ferramentas(op, sessoes.clone(), pasta.clone());
    let f = |n: &str| fs.iter().find(|f| f.perfil().nome == n).cloned();
    let (aprender, consultar) = (
        f("web.aprender").ok_or("sem web.aprender")?,
        f("web.consultar").ok_or("sem web.consultar")?,
    );
    let ctx = Contexto::default();
    let sites: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(lista)?)?;
    let mut itens = Vec::new();
    for s in &sites {
        let mut r = json!({"nome": s["nome"], "url": s["url"]});
        let pedido = json!({"nome": s["nome"], "descricao": "medição", "url": s["url"],
            "acoes": s.get("acoes").cloned().unwrap_or(json!([])), "exemplos": s["exemplos"]});
        match aprender.executar(pedido, &ctx).await {
            Ok(x) => r["aprendeu"] = x.dados.unwrap_or_default(),
            Err(e) => r["erro"] = json!(e.to_string()),
        }
        if r["erro"].is_null() {
            // Como na primeira consulta do dia: sem as regras do site já em mãos.
            esquecer_robots();
            let t = Instant::now();
            let lido = consultar
                .executar(json!({"nome": s["nome"], "argumentos": s["nova"]}), &ctx)
                .await;
            r["consulta_segundos"] = json!(t.elapsed().as_secs_f64());
            match lido {
                Ok(x) => r["consulta"] = x.dados.unwrap_or_default(),
                Err(e) => r["erro"] = json!(e.to_string()),
            }
            let t = Instant::now();
            let _ = consultar
                .executar(json!({"nome": s["nome"], "argumentos": s["nova"]}), &ctx)
                .await;
            r["seguinte_segundos"] = json!(t.elapsed().as_secs_f64());
            let receita = Receita {
                url: s["url"].as_str().unwrap_or_default().into(),
                acoes: serde_json::from_value::<Vec<AcaoPagina>>(
                    s.get("acoes").cloned().unwrap_or(json!([])),
                )?,
            };
            let novos: Argumentos = serde_json::from_value(s["nova"].clone())?;
            let (url, acoes) = receita.preencher(&novos)?;
            let t = Instant::now();
            let roteiro = Roteiro {
                acoes,
                ..Default::default()
            };
            if sessoes.html_com_roteiro(&url, &roteiro).await.is_ok() {
                r["navegador_segundos"] = json!(t.elapsed().as_secs_f64());
            }
        }
        println!("{r}");
        itens.push(r);
    }
    zylos_ferramentas::navegador::encerrar_todos().await;
    let _ = std::fs::remove_dir_all(pasta);
    let sem_navegador: Vec<&Value> = itens
        .iter()
        .filter(|i| i["erro"].is_null() && i["consulta"]["nivel"] == "http")
        .collect();
    let tempos = |c: &str| mediana(sem_navegador.iter().filter_map(|i| i[c].as_f64()).collect());
    let (rapido, lento) = (tempos("consulta_segundos"), tempos("navegador_segundos"));
    let fracao = sem_navegador.len() as f64 / itens.len().max(1) as f64;
    let vezes = if rapido > 0.0 { lento / rapido } else { 0.0 };
    let resumo = json!({"sites": itens.len(), "sem_navegador": sem_navegador.len(),
        "consulta_mediana_s": rapido, "seguinte_mediana_s": tempos("seguinte_segundos"), "navegador_mediana_s": lento, "vezes_mais_rapido": vezes,
        "passou": fracao >= 0.7 && vezes >= 5.0});
    println!("{resumo}");
    std::fs::write(
        saida,
        serde_json::to_string_pretty(&json!({"resumo": resumo, "itens": itens}))?,
    )?;
    Ok(())
}
