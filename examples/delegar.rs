//! Delegar: manda pedidos de texto para um modelo de verdade e grava as respostas.
//!
//! Ferramenta de desenvolvimento, não exemplo numerado (o noturno só roda os `0N_*`). O workflow
//! `delegar.yml` usa isto no runner do PC do Victor, o único IP que a chave da GhostCLI aceita,
//! para que rascunhos, leitura em massa e revisões saiam da GhostCLI.
//!
//! ```text
//! ZYLOS_BOT=<bot> ZYLOS_DELEGAR_PEDIDOS=<pasta com *.md> ZYLOS_DELEGAR_SAIDA=<pasta> \
//!   cargo run -p zylos-exemplos --example delegar
//! ```
//!
//! Cada `<nome>.md` da pasta de pedidos vira `<nome>.resposta.md` na saída (ou
//! `<nome>.erro.txt`). Sem ferramentas: o pedido leva todo o contexto que o modelo precisa.
//! `ZYLOS_DELEGAR_PARALELO` (padrão 4) limita quantos pedidos vão ao mesmo tempo e
//! `ZYLOS_TETO_CUSTO_USD` (padrão 3, preço pessimista) limita cada pedido.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;

const SISTEMA: &str = "Você trabalha no zylos-next, um sistema todo em Rust. Responda em \
                       português do Brasil, direto e completo. Quando pedirem código, entregue \
                       o código inteiro, pronto para colar, sem omitir trechos. Quando pedirem \
                       revisão, liste só problemas reais, cada um com arquivo, linha e motivo.";

fn pasta(nome: &str) -> PathBuf {
    PathBuf::from(
        std::env::var(nome)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| panic!("defina {nome}")),
    )
}

fn pedidos(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("não leu {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md") && p.is_file())
        .collect();
    v.sort();
    v
}

async fn um(arquivo: PathBuf, saida: PathBuf) -> bool {
    let nome = arquivo
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tarefa = match std::fs::read_to_string(&arquivo) {
        Ok(t) => t,
        Err(e) => {
            let _ = std::fs::write(saida.join(format!("{nome}.erro.txt")), e.to_string());
            return false;
        }
    };
    let roteiro = CerebroRoteiro::novo(|_| Volta::Texto(String::new()));
    let limites = zylos_agente::Limites {
        max_passos: 2,
        max_segundos: 900,
        max_custo_usd: Some(
            std::env::var("ZYLOS_TETO_CUSTO_USD")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(3.0),
        ),
        ..Default::default()
    };
    let inicio = std::time::Instant::now();
    let e = agente(roteiro, Registro::novo())
        .executar(
            PedidoExecucao {
                bot: "delegar".into(),
                sistema: SISTEMA.into(),
                tarefa,
                historico: vec![],
                limites,
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    let ok = e.estado == EstadoExecucao::Concluida && e.resposta.is_some();
    println!(
        "{nome}: {:?} em {:.0} s, {} tokens de entrada, {} de saída",
        e.estado,
        inicio.elapsed().as_secs_f64(),
        e.gasto.tokens_entrada,
        e.gasto.tokens_saida
    );
    let r = if ok {
        std::fs::write(
            saida.join(format!("{nome}.resposta.md")),
            e.resposta.unwrap_or_default(),
        )
    } else {
        std::fs::write(
            saida.join(format!("{nome}.erro.txt")),
            format!("{:?}: {:?}", e.estado, e.erro),
        )
    };
    r.is_ok() && ok
}

#[tokio::main]
async fn main() {
    assert!(modelo_real(), "defina ZYLOS_BOT com um bot de modelo real");
    let entrada = pasta("ZYLOS_DELEGAR_PEDIDOS");
    let saida = pasta("ZYLOS_DELEGAR_SAIDA");
    std::fs::create_dir_all(&saida).expect("pasta de saída");
    let lista = pedidos(&entrada);
    assert!(!lista.is_empty(), "nenhum .md em {}", entrada.display());
    let paralelo = std::env::var("ZYLOS_DELEGAR_PARALELO")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .filter(|n: &usize| *n > 0)
        .unwrap_or(4);
    let vagas = Arc::new(Semaphore::new(paralelo));
    let mut tarefas = tokio::task::JoinSet::new();
    for arquivo in lista {
        let vagas = vagas.clone();
        let saida = saida.clone();
        tarefas.spawn(async move {
            let _vaga = vagas.acquire_owned().await.expect("semáforo");
            um(arquivo, saida).await
        });
    }
    let (mut certos, mut falhas) = (0, 0);
    while let Some(r) = tarefas.join_next().await {
        if r.unwrap_or(false) {
            certos += 1;
        } else {
            falhas += 1;
        }
    }
    println!("{certos} respondidos, {falhas} com erro");
    if certos == 0 {
        std::process::exit(1);
    }
}
