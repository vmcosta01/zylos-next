//! 101.1, teste de carga: 1, 10 e 50 conversas ao mesmo tempo no gateway de verdade, com um
//! modelo de IA de mentira que não custa nada. Mede demora, falhas e memória de fora do
//! processo. Os limites ficam em `docs/orcamentos.toml`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use tokio::process::Command;
use tokio::sync::Barrier;
use tokio::task::JoinSet;
use zylos_modelo_falso::{Config, ModeloFalso};

use super::medir;

const RESPOSTA: &str = "Resposta do teste de carga.";
/// Palavras que o modelo de mentira manda por resposta.
const TOKENS: u32 = 16;
/// Quanto uma conversa pode levar antes de contar como perdida.
const PRAZO: Duration = Duration::from_secs(120);

pub struct Opcoes {
    pub gateway: PathBuf,
    /// Demora de propósito em cada resposta do modelo, para provar que a lentidão reprova.
    pub atraso: Duration,
}

/// Apaga a pasta da rodada também quando ela falha no meio.
struct Pasta(PathBuf);

impl Drop for Pasta {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

pub async fn rodada(op: &Opcoes) -> Result<BTreeMap<String, f64>> {
    let tokens_por_segundo = if op.atraso.is_zero() {
        200.0
    } else {
        f64::from(TOKENS) / op.atraso.as_secs_f64()
    };
    let modelo = ModeloFalso::iniciar(Config {
        tokens_resposta: TOKENS,
        tokens_por_segundo,
        prefill_tokens_por_segundo: 1_000_000.0,
        resposta_fixa: Some(RESPOSTA.into()),
        ..Default::default()
    })
    .await
    .context("subir o modelo de mentira")?;
    let pasta = Pasta(medir::pasta_temporaria("carga")?);
    preparar(&pasta.0, &modelo.endereco_v1())?;

    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    let porta = medir::porta_livre()?;
    let base = format!("http://127.0.0.1:{porta}");
    let mut gateway = medir::subir(
        Command::new(&op.gateway)
            .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
            .env("HERMES_HOME", pasta.0.join("hermes"))
            .env("HOME", &pasta.0)
            .env("USERPROFILE", &pasta.0)
            .env_remove("ZYLOS_COTA_SIMULTANEAS"),
        &pasta.0,
    )?;
    let pid = gateway.id().context("o gateway não deu pid")?;
    medir::esperar_saude(&cliente, &base).await?;
    // A primeira conversa abre bancos e arquivos: fica fora da conta, mas tem de dar certo.
    conversa(&cliente, &base, "aquecimento")
        .await
        .context("a conversa de aquecimento do teste de carga")?;

    let mut mapa = BTreeMap::new();
    let mut falhas = 0;
    for n in [1, 10, 50] {
        let (mut tempos, erradas, memoria) = leva(&cliente, &base, n, pid).await?;
        falhas += erradas;
        if let Some(p95) = percentil95(&mut tempos) {
            mapa.insert(format!("carga_{n}_p95_ms"), p95);
        }
        if let (50, Some(m)) = (n, memoria) {
            mapa.insert("carga_50_memoria_mb".into(), m);
        }
    }
    mapa.insert("carga_falhas".into(), falhas as f64);

    medir::encerrar(&cliente, &base).await;
    if tokio::time::timeout(Duration::from_secs(30), gateway.wait())
        .await
        .is_err()
    {
        gateway.kill().await.ok();
    }
    Ok(mapa)
}

/// O provedor de mentira e o bot do teste, na pasta de dados da rodada.
fn preparar(pasta: &Path, endereco: &str) -> Result<()> {
    let bot = pasta.join("bots").join("carga");
    std::fs::create_dir_all(&bot)?;
    std::fs::create_dir_all(pasta.join("hermes"))?;
    std::fs::write(
        pasta.join("hermes").join(".env"),
        "CARGA_KEY=chave-de-mentira\n",
    )?;
    std::fs::write(
        pasta.join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{endereco}\"\nnome_chave = \"CARGA_KEY\"\n"
        ),
    )?;
    std::fs::write(
        bot.join("bot.toml"),
        "provedor = \"falso\"\nmodelo = \"falso-7b\"\n",
    )?;
    std::fs::write(bot.join("ALMA.md"), "Bot do teste de carga.\n")?;
    Ok(())
}

/// `n` conversas que começam juntas: os tempos das certas (ms), quantas falharam e o pico de
/// memória do gateway.
async fn leva(
    cliente: &reqwest::Client,
    base: &str,
    n: usize,
    pid: u32,
) -> Result<(Vec<f64>, usize, Option<f64>)> {
    let esperadas: Vec<String> = (0..n).map(|i| format!("carga {n}-{i}: responda")).collect();
    let largada = Arc::new(Barrier::new(n));
    let mut conversas = JoinSet::new();
    for tarefa in esperadas.clone() {
        let (cliente, base, largada) = (cliente.clone(), base.to_string(), largada.clone());
        conversas.spawn(async move {
            largada.wait().await;
            let inicio = Instant::now();
            conversa(&cliente, &base, &tarefa)
                .await
                .map(|()| inicio.elapsed().as_secs_f64() * 1000.0)
                .with_context(|| tarefa)
        });
    }
    let mut sys = sysinfo::System::new();
    let mut pico: Option<f64> = None;
    let mut relogio = tokio::time::interval(Duration::from_millis(200));
    let mut tempos = Vec::new();
    let mut falhas = 0;
    loop {
        tokio::select! {
            fim = conversas.join_next() => match fim {
                None => break,
                Some(Ok(Ok(ms))) => tempos.push(ms),
                Some(Ok(Err(e))) => {
                    println!("  conversa que falhou: {e:#}");
                    falhas += 1;
                }
                Some(Err(e)) => bail!("a conversa de teste parou no meio: {e}"),
            },
            _ = relogio.tick() => {
                if let Some(m) = medir::memoria_mb(&mut sys, pid) {
                    pico = Some(pico.map_or(m, |p| p.max(m)));
                }
            }
        }
    }
    // Uma que falhou pode também ter sumido da lista: conta duas vezes, e reprova igual.
    falhas += faltas_e_repeticoes(&esperadas, &listar(cliente, base).await?);
    Ok((tempos, falhas, pico))
}

/// Manda a tarefa e espera a resposta, que tem de vir certa.
async fn conversa(cliente: &reqwest::Client, base: &str, tarefa: &str) -> Result<()> {
    let corpo = json!({"tarefa": tarefa, "conversa_id": tarefa.replace([' ', ':'], "-")});
    let pedido = cliente
        .post(format!("{base}/api/v1/bots/carga/executar"))
        .json(&corpo);
    let v = corpo_certo(pedido).await?;
    let id = v["execucao_id"].as_str().context("sem execucao_id")?;
    let url = format!("{base}/api/v1/execucoes/{id}");
    // Acompanha pelo fluxo de eventos, como o cockpit, que fecha no fim da execução. Perguntar
    // o estado de 50 em 50 ms batia no limite de pedidos por segundo do gateway.
    let eventos = cliente.get(format!("{url}/eventos")).timeout(PRAZO).send();
    eventos.await?.error_for_status()?.bytes().await?;
    let e = corpo_certo(cliente.get(&url)).await?;
    if e["estado"] != "concluida" || e["resposta"] != RESPOSTA {
        bail!("{} {} {}", e["estado"], e["erro"], e["resposta"]);
    }
    Ok(())
}

/// O JSON da resposta; fora do 2xx, o erro leva o motivo que o gateway deu.
async fn corpo_certo(pedido: reqwest::RequestBuilder) -> Result<Value> {
    let r = pedido.send().await?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or_default();
    if !status.is_success() {
        bail!("HTTP {status}: {}", v["detail"]);
    }
    Ok(v)
}

/// As tarefas que o gateway diz ter recebido.
async fn listar(cliente: &reqwest::Client, base: &str) -> Result<Vec<String>> {
    let url = format!("{base}/api/v1/execucoes?bot=carga&limite=200");
    let v = corpo_certo(cliente.get(url)).await?;
    let lista = v["execucoes"].as_array().context("lista de execuções")?;
    Ok(lista
        .iter()
        .filter_map(|e| e["tarefa"].as_str().map(str::to_string))
        .collect())
}

/// O valor até onde ficam 95 de cada 100 (posto mais próximo).
fn percentil95(valores: &mut [f64]) -> Option<f64> {
    valores.sort_by(f64::total_cmp);
    let posto = (0.95 * valores.len() as f64).ceil() as usize;
    valores.get(posto.saturating_sub(1)).copied()
}

/// Cada tarefa tem de aparecer uma vez: soma as que faltam e as que sobram.
fn faltas_e_repeticoes(esperadas: &[String], vistas: &[String]) -> usize {
    esperadas
        .iter()
        .map(|e| vistas.iter().filter(|v| *v == e).count().abs_diff(1))
        .sum()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn percentil_pelo_posto_mais_proximo() {
        let ate = |n: u32| (1..=n).rev().map(f64::from).collect::<Vec<_>>();
        assert_eq!(percentil95(&mut ate(20)), Some(19.0));
        assert_eq!(percentil95(&mut ate(50)), Some(48.0));
        assert_eq!(percentil95(&mut ate(10)), Some(10.0));
        assert_eq!(percentil95(&mut ate(1)), Some(1.0));
        assert_eq!(percentil95(&mut []), None);
    }

    #[test]
    fn conversa_perdida_e_repetida_contam() {
        let v = |t: &str| t.chars().map(String::from).collect::<Vec<_>>();
        assert_eq!(faltas_e_repeticoes(&v("abc"), &v("cab")), 0);
        assert_eq!(faltas_e_repeticoes(&v("abc"), &v("aac")), 2);
        assert_eq!(faltas_e_repeticoes(&v("a"), &v("aaa")), 2);
    }
}
