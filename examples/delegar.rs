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
//!
//! Uma linha `@incluir caminho/do/arquivo.rs` (ou `@incluir caminho.rs:10-80`, só aquelas
//! linhas) é trocada pelo conteúdo do arquivo do checkout, numerado. Assim o pedido cabe no
//! limite do disparo e o modelo lê o código do próprio branch. Só caminhos relativos, sem `..`.
//!
//! Não peça resposta que comece com `<<<`: a GhostCLI some com o texto e devolve vazio (medido em
//! 2026-12-24; os mesmos 12 pedidos com `=== ARQUIVO` deram 11 respostas boas). Quando a
//! resposta vem vazia ou cortada, `<nome>.voltas.json` traz cada volta como chegou.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;
use zylos_agente::cerebro::Cerebro;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente_com, cerebro_com_saida, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, RespostaConversa};
use zylos_pensar::linguas::ErroProvedor;

const SISTEMA: &str = "Você trabalha no zylos-next, um sistema todo em Rust. Responda em \
                       português do Brasil, direto e completo. Quando pedirem código, entregue \
                       o código inteiro, pronto para colar, sem omitir trechos. Quando pedirem \
                       revisão, liste só problemas reais, cada um com arquivo, linha e motivo.";

/// Teto de saída por volta. Sem ele a GhostCLI corta em 4096 tokens, com o raciocínio escondido
/// do modelo contando ali dentro, e um arquivo de código de 200 linhas não cabe.
const MAX_TOKENS: u32 = 16_000;

/// Guarda cada volta do modelo como veio. Quando a resposta falha, o arquivo
/// `<nome>.voltas.json` mostra o porquê (motivo da parada, texto que caiu no raciocínio).
struct Espiao {
    dentro: Arc<dyn Cerebro>,
    voltas: Arc<Mutex<Vec<RespostaConversa>>>,
}

#[async_trait::async_trait]
impl Cerebro for Espiao {
    fn provedor(&self) -> &str {
        self.dentro.provedor()
    }
    fn modelo(&self) -> &str {
        self.dentro.modelo()
    }
    fn local(&self) -> bool {
        self.dentro.local()
    }
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let r = self.dentro.pensar(sistema, mensagens, ferramentas).await?;
        if let Ok(mut v) = self.voltas.lock() {
            v.push(r.clone());
        }
        Ok(r)
    }
}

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

/// Troca cada linha `@incluir caminho[:a-b]` pelo arquivo do checkout, com as linhas numeradas.
fn expandir(texto: &str, raiz: &Path) -> Result<String, String> {
    let mut out = String::with_capacity(texto.len());
    for linha in texto.lines() {
        let Some(resto) = linha.trim().strip_prefix("@incluir ") else {
            out.push_str(linha);
            out.push('\n');
            continue;
        };
        let resto = resto.trim();
        let (caminho, faixa) = match resto.rsplit_once(':') {
            Some((c, f))
                if f.contains('-') && f.chars().all(|x| x.is_ascii_digit() || x == '-') =>
            {
                let (a, b) = f.split_once('-').unwrap_or((f, f));
                (
                    c,
                    Some((
                        a.parse::<usize>().unwrap_or(1),
                        b.parse::<usize>().unwrap_or(usize::MAX),
                    )),
                )
            }
            _ => (resto, None),
        };
        let rel = Path::new(caminho);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err(format!("@incluir recusado: {caminho}"));
        }
        let conteudo = std::fs::read_to_string(raiz.join(rel))
            .map_err(|e| format!("@incluir {caminho}: {e}"))?;
        let (a, b) = faixa.unwrap_or((1, usize::MAX));
        out.push_str(&format!("===== {caminho} =====\n"));
        for (i, l) in conteudo.lines().enumerate() {
            let n = i + 1;
            if n >= a && n <= b {
                out.push_str(&format!("{n:5} {l}\n"));
            }
        }
        out.push_str(&format!("===== fim de {caminho} =====\n"));
    }
    Ok(out)
}

async fn um(arquivo: PathBuf, saida: PathBuf) -> bool {
    let nome = arquivo
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let raiz = std::env::var("ZYLOS_DELEGAR_RAIZ")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let tarefa = match std::fs::read_to_string(&arquivo)
        .map_err(|e| e.to_string())
        .and_then(|t| expandir(&t, &raiz))
    {
        Ok(t) => t,
        Err(e) => {
            let _ = std::fs::write(saida.join(format!("{nome}.erro.txt")), e);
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
    let voltas = Arc::new(Mutex::new(Vec::new()));
    let cerebro = Arc::new(Espiao {
        dentro: cerebro_com_saida(roteiro, Some(MAX_TOKENS)),
        voltas: voltas.clone(),
    });
    let e = agente_com(cerebro, Registro::novo())
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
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
    // Mais de uma volta = a primeira veio vazia ou cortada, mesmo que a execução conclua.
    if let Some(v) = voltas.lock().ok().filter(|v| !ok || v.len() > 1) {
        let bruto = serde_json::to_string_pretty(&*v).unwrap_or_default();
        let _ = std::fs::write(saida.join(format!("{nome}.voltas.json")), bruto);
    }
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
