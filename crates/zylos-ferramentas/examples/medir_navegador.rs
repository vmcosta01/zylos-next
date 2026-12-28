//! Mede as 20 tarefas de navegador (aceite da 34.24): quantos tokens o modelo lê para achar o
//! que precisa, no HTML, no texto da página e no retrato com refs, e se o alvo aparece com ref.
//! Com `ZYLOS_NAVEGADOR_LEVE` definido, mede também a leitura pelo motor leve.
//!
//! `cargo run --release -p zylos-ferramentas --features navegador --example medir_navegador -- \
//!   evals/rastreador/tarefas-navegador-20.txt saida.json`

use std::time::Instant;

use serde_json::{json, Value};
use zylos_browser::cdp::{Navegador, OpcoesNavegador};
use zylos_browser::snapshot::{montar, Opcoes, Refs};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::roteiro::Roteiro;
use zylos_ferramentas::web::{html_para_markdown, OpcoesWeb};
use zylos_tokens::estimar;

/// O retrato dá uma ref ao alvo?
fn tem_ref(retrato: &str, alvo: &str) -> bool {
    let alvo = alvo.to_lowercase();
    retrato
        .lines()
        .any(|l| l.contains("[ref=") && l.to_lowercase().contains(&alvo))
}

async fn medir(nav: &Navegador, url: &str, alvo: &str) -> Result<Value, String> {
    let erro = |e: zylos_browser::cdp::ErroCdp| e.to_string();
    let aba = nav.nova_aba_isolada().await.map_err(erro)?;
    let lido = async {
        let t = Instant::now();
        aba.navegar(url).await.map_err(erro)?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let html = aba.html().await.map_err(erro)?;
        let segundos = t.elapsed().as_secs_f64();
        let arvore = aba.arvore_acessibilidade().await.map_err(erro)?;
        let retrato = |so_interativos| {
            let op = Opcoes {
                so_interativos,
                ..Default::default()
            };
            montar(&arvore, &mut Refs::default(), &op)
        };
        let (inteiro, curto) = (retrato(false), retrato(true));
        let markdown = html_para_markdown(&html, url).1;
        Ok(json!({
            "url": url, "ok": tem_ref(&curto, alvo), "segundos": segundos,
            "html": estimar(&html), "markdown": estimar(&markdown),
            "retrato": estimar(&inteiro), "retrato_curto": estimar(&curto),
        }))
    }
    .await;
    let _ = aba.fechar().await;
    lido
}

fn mediana(itens: &[Value], campo: &str) -> f64 {
    let mut v: Vec<f64> = itens.iter().filter_map(|i| i[campo].as_f64()).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(lista), Some(saida)) = (a.get(1), a.get(2)) else {
        return Err("uso: medir_navegador <tarefas.txt> <saida.json>".into());
    };
    let amb = |k: &str| std::env::var(k).ok();
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await?;
    // Sem Chrome para onde voltar, a medida do motor leve é só dele.
    let so_leve = |k: &str| match k {
        "ZYLOS_CHROME" => Some("sem-chrome".to_string()),
        _ => amb(k),
    };
    let leve = zylos_browser::leve::achar(&amb)
        .map(|_| Sessoes::travadas_do_ambiente(&so_leve, OpcoesWeb::do_ambiente(&amb)));
    let mut itens = Vec::new();
    for l in std::fs::read_to_string(lista)?.lines() {
        let Some((url, alvo)) = l.split_once(" | ").filter(|_| !l.starts_with('#')) else {
            continue;
        };
        let mut r = medir(&nav, url, alvo)
            .await
            .unwrap_or_else(|e| json!({"url": url, "ok": false, "erro": e}));
        if let Some(s) = &leve {
            let t = Instant::now();
            let lido = s.html_com_roteiro(url, &Roteiro::default()).await;
            r["leve_segundos"] = json!(t.elapsed().as_secs_f64());
            r["leve_tem_o_alvo"] = json!(lido
                .as_ref()
                .is_ok_and(|h| h.to_lowercase().contains(&alvo.to_lowercase())));
            if let Err(e) = lido {
                r["leve_erro"] = json!(e.to_string());
            }
        }
        println!("{r}");
        itens.push(r);
    }
    nav.encerrar().await;
    let achou = itens.iter().filter(|i| i["ok"] == true).count();
    let resumo = json!({
        "tarefas": itens.len(), "alvo_com_ref": achou,
        "mediana": {"html": mediana(&itens, "html"), "markdown": mediana(&itens, "markdown"),
            "retrato": mediana(&itens, "retrato"), "retrato_curto": mediana(&itens, "retrato_curto"),
            "segundos": mediana(&itens, "segundos"), "leve_segundos": mediana(&itens, "leve_segundos")},
    });
    println!("{resumo}");
    std::fs::write(
        saida,
        serde_json::to_string_pretty(&json!({"resumo": resumo, "itens": itens}))?,
    )?;
    Ok(())
}
