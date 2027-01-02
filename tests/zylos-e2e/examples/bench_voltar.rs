//! Prova do bot que volta atrás (104.8), com modelo de verdade: as tarefas de
//! `zylos_e2e::caminho_errado`, com `tarefa.voltar` e sem ela.
//!
//! `bench_voltar <provedor> <modelo> [quantas]`

use std::time::Duration;

use anyhow::Result;
use futures::stream::{self, StreamExt, TryStreamExt};
use zylos_e2e::bancada::{criar_bot, Bancada};
use zylos_e2e::caminho_errado::{tarefas, PEDIDO};

const ALMA: &str = "Você cuida dos arquivos da pasta e segue as instruções à risca.";
const AO_MESMO_TEMPO: usize = 3;

#[tokio::main]
async fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (Some(provedor), Some(modelo)) = (a.get(1), a.get(2)) else {
        anyhow::bail!("uso: bench_voltar <provedor> <modelo> [quantas]");
    };
    let quantas = a.get(3).map_or(Ok(usize::MAX), |n| n.parse())?;
    let tarefas: Vec<_> = tarefas().into_iter().take(quantas).collect();

    let d = tempfile::tempdir()?;
    zylos_ferramentas::pontos::configurar(Some(d.path().join("pontos")));
    let pastas = d.path().canonicalize()?.join("pastas");
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", &pastas);
    for liga in [false, true] {
        for t in &tarefas {
            let bot = format!("{}-{liga}", t.nome);
            let pasta = pastas.join(&bot);
            t.preparar(&pasta)?;
            let toml = format!(
                "provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n\
                 [ferramentas]\npermitidas = [\"arquivos.*\"]\n\
                 [limites]\nmax_passos = 40\nmax_segundos = 600\n\
                 [contexto]\nvoltar_atras = {liga}\n\
                 [espaco]\npasta = '{}'\n",
                pasta.display()
            );
            criar_bot(d.path(), &bot, &toml, ALMA)?;
        }
    }
    let bancada = Bancada::subir(d.path(), &[]).await?;

    println!("| voltar atrás | terminadas | voltou | tokens lidos | tokens escritos | chamadas |");
    println!("| --- | --- | --- | --- | --- | --- |");
    for liga in [false, true] {
        let execucoes: Vec<_> = stream::iter(&tarefas)
            .map(|t| {
                let bot = format!("{}-{liga}", t.nome);
                let bancada = &bancada;
                async move {
                    bancada
                        .executar(&bot, PEDIDO, Duration::from_secs(900))
                        .await
                }
            })
            .buffered(AO_MESMO_TEMPO)
            .try_collect()
            .await?;
        let mut certas = 0;
        let mut voltaram = 0;
        for (t, e) in tarefas.iter().zip(&execucoes) {
            let errados = t.errados(&pastas.join(format!("{}-{liga}", t.nome)));
            certas += usize::from(errados.is_empty());
            let passos = e["passos"].as_array().map_or(&[][..], Vec::as_slice);
            let voltou = |p: &serde_json::Value| p["detalhe"]["voltou_atras"].is_number();
            voltaram += usize::from(passos.iter().any(voltou));
            if !errados.is_empty() {
                let fim = e["motivo_fim"].as_str().unwrap_or("sem fim");
                eprintln!("{} ({liga}, {fim}): {}", t.nome, errados.join(", "));
            }
        }
        let soma = |k: &str| -> u64 {
            let gasto = execucoes.iter().filter_map(|e| e["gasto"][k].as_u64());
            gasto.sum()
        };
        println!(
            "| {} | {certas} de {} | {voltaram} | {} | {} | {} |",
            if liga { "ligado" } else { "desligado" },
            tarefas.len(),
            soma("tokens_entrada_total"),
            soma("tokens_saida"),
            soma("chamadas_modelo"),
        );
    }
    Ok(())
}
