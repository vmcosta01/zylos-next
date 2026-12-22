//! `zylos sustenta` (F78.4): a decisão citada existe, mas sustenta a tese? Um segundo modelo
//! responde e o programa só aceita se ele citar um trecho que está mesmo na decisão.

use anyhow::Context as _;
use std::path::PathBuf;
use zylos_juridico::apoio::{conferir, instrucao, relatorio, Classe, Conferido, Pedido};

/// Argumentos de `zylos sustenta`.
#[derive(clap::Args)]
pub struct ArgsSustenta {
    /// JSONL com {"id","tese","citacao","decisao"}: a decisão vai com o texto
    pub pedidos: PathBuf,
    /// Bot que confere; use um modelo diferente do que escreveu a peça
    #[arg(long)]
    pub bot: String,
}

/// Devolve o código de saída: 0 só quando todas as citações foram confirmadas.
pub async fn rodar(a: ArgsSustenta, json: bool) -> anyhow::Result<i32> {
    let texto = std::fs::read_to_string(&a.pedidos)
        .with_context(|| format!("abrindo {}", a.pedidos.display()))?;
    let pedidos: Vec<Pedido> = texto
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| serde_json::from_str(l).with_context(|| format!("linha {}", n + 1)))
        .collect::<anyhow::Result<_>>()?;
    anyhow::ensure!(
        !pedidos.is_empty(),
        "nenhum pedido em {}",
        a.pedidos.display()
    );

    let cfg = zylos_pensar::Config::do_ambiente();
    let cliente = reqwest::Client::new();
    let ambiente = |k: &str| std::env::var(k).ok();
    let mut itens = Vec::new();
    for p in &pedidos {
        let resposta =
            zylos_pensar::perguntar(&cfg, &cliente, &ambiente, &a.bot, &instrucao(p)).await;
        let conferido = match resposta {
            Ok(r) => conferir(p, &r.resposta),
            // Falha do modelo nunca vira "sustenta".
            Err(e) => Conferido::Recusado {
                motivo: format!("o modelo não respondeu: {e}"),
            },
        };
        itens.push((p.id.clone(), conferido));
    }
    if json {
        println!("{}", serde_json::to_string(&itens)?);
    } else {
        println!("{}", relatorio(&itens));
    }
    let todas = itens
        .iter()
        .all(|(_, i)| matches!(i, Conferido::Aceito(p) if p.classe == Classe::Confirmada));
    Ok(i32::from(!todas))
}
