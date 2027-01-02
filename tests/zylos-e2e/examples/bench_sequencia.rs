//! Prova com tarefas em sequência no mesmo projeto (104.5), com modelo de verdade.
//!
//! `bench_sequencia <provedor> <modelo> [sequências separadas por vírgula] [passos]`. Precisa de
//! Python 3.9+. Cada tarefa é uma execução nova na pasta que a anterior deixou.

use std::time::Duration;

use anyhow::{Context, Result};
use zylos_e2e::bancada::{criar_bot, Bancada};
use zylos_e2e::bugs::python;
use zylos_e2e::sequencias::{carregar, contar, Placar, Resultados};

const ALMA: &str = "Você é um engenheiro de software cuidadoso. Leia o código que já existe na \
pasta antes de mudar, faça só o que o pedido diz e não quebre o que já funcionava. Python 3.9, \
só com a biblioteca padrão.";

#[tokio::main]
async fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(provedor), Some(modelo)) = (a.get(1), a.get(2)) else {
        anyhow::bail!("uso: bench_sequencia <provedor> <modelo> [sequências] [passos]");
    };
    let python = python().context("a prova precisa de Python 3.9+")?;
    let mut sequencias = carregar()?;
    if let Some(so) = a.get(3).filter(|s| *s != "todas") {
        sequencias.retain(|s| so.split(',').any(|n| n == s.nome));
    }
    let passos = a.get(4).map_or(Ok(usize::MAX), |n| n.parse())?;

    let d = tempfile::tempdir()?;
    let projetos = d.path().canonicalize()?.join("projetos");
    for s in &sequencias {
        let projeto = projetos.join(&s.nome);
        std::fs::create_dir_all(&projeto)?;
        criar_bot(
            d.path(),
            &s.nome,
            &format!(
                "provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n\
                 [ferramentas]\npermitidas = [\"arquivos.*\", \"testes.rodar\"]\n\
                 [limites]\nmax_passos = 40\nmax_segundos = 600\n\
                 [espaco]\npasta = '{}'\n",
                projeto.display()
            ),
            ALMA,
        )?;
    }
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", &projetos);
    let bancada = Bancada::subir(d.path(), &[]).await?;

    println!("| sequência | passo | resolvidos | quebrados | preservados | tokens | fim |");
    println!("| --- | --- | --- | --- | --- | --- | --- |");
    let mut total = Placar::default();
    for s in &sequencias {
        let mut antes = Resultados::new();
        for (i, pedido) in s.pedidos.iter().enumerate().take(passos) {
            let e = bancada
                .executar(&s.nome, pedido, Duration::from_secs(900))
                .await?;
            let agora = s.testar(python, &projetos.join(&s.nome), i + 1).await?;
            let p = contar(&antes, &agora);
            let g = &e["gasto"];
            println!(
                "| {} | {} | {} de {} | {} | {} | {} | {} |",
                s.nome,
                i + 1,
                p.resolvidos,
                p.do_passo,
                p.quebrados,
                p.preservados,
                g["tokens_entrada_total"].as_u64().unwrap_or(0)
                    + g["tokens_saida"].as_u64().unwrap_or(0),
                e["motivo_fim"].as_str().unwrap_or("sem fim"),
            );
            total.resolvidos += p.resolvidos;
            total.do_passo += p.do_passo;
            total.quebrados += p.quebrados;
            total.preservados += p.preservados;
            antes = agora;
        }
        let falham: Vec<&str> = antes
            .iter()
            .filter(|(_, p)| !**p)
            .map(|(t, _)| t.as_str())
            .collect();
        if !falham.is_empty() {
            eprintln!("{}: no fim falham {}", s.nome, falham.join(", "));
        }
    }
    println!(
        "| **total** | | **{} de {}** | **{}** | **{}** | | |",
        total.resolvidos, total.do_passo, total.quebrados, total.preservados
    );
    Ok(())
}
