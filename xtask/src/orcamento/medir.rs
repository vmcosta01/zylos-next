//! F59.2, medição de fora do processo: sobe o `zylos-gateway` sozinho e depois pelo
//! `zylos-daemon`, cada um com pasta de dados e portas próprias, e lê memória, CPU e tempos
//! pelo sistema operacional (sysinfo), sem nada dentro dos binários medidos.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tokio::process::{Child, Command};
use tokio::time::sleep_until;

const MB: f64 = 1_048_576.0;

pub struct Opcoes {
    pub gateway: PathBuf,
    pub daemon: PathBuf,
    /// Esperas curtas, para conferir o caminho todo fora do runner noturno.
    pub rapido: bool,
}

/// Fração (0 a 1) da CPU da máquina ocupada agora.
pub fn carga_da_maquina() -> f64 {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL.max(Duration::from_secs(1)));
    sys.refresh_cpu_usage();
    f64::from(sys.global_cpu_usage()) / 100.0
}

/// Uma rodada completa. Métrica que não deu para ler (processo sumiu) fica fora do mapa, e o
/// orçamento a dá como faltando.
pub async fn rodada(op: &Opcoes) -> Result<BTreeMap<String, f64>> {
    // Segundos desde o início do processo: memória parada, janela de CPU, espera da sessão.
    let (parado, cpu_ini, cpu_fim, sessao) = if op.rapido {
        (5, 10, 15, 2)
    } else {
        (30, 60, 90, 5)
    };
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let mut sys = System::new();
    let mut mapa = BTreeMap::new();

    // 1) Gateway sozinho.
    let pasta = pasta_temporaria("gateway")?;
    let porta = porta_livre()?;
    let base = format!("http://127.0.0.1:{porta}");
    let inicio = Instant::now();
    let mut gateway = subir(
        Command::new(&op.gateway).env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}")),
        &pasta,
    )?;
    let pid = gateway.id().context("o gateway não deu pid")?;
    esperar_saude(&cliente, &base).await?;
    mapa.insert("gateway_pronto_ms".into(), ms(inicio.elapsed()));

    sleep_until((inicio + Duration::from_secs(parado)).into()).await;
    gravar(
        &mut mapa,
        "gateway_memoria_parado_mb",
        memoria_mb(&mut sys, pid),
    );

    sleep_until((inicio + Duration::from_secs(cpu_ini)).into()).await;
    let (antes, t) = (cpu_ms(&mut sys, pid), Instant::now());
    let trocas_antes = trocas_de_contexto(pid);
    sleep_until((inicio + Duration::from_secs(cpu_fim)).into()).await;
    // F62.8: trocas de contexto do gateway parado (só no Linux; no Windows fica sem medir e
    // não entra no orçamento, só na comparação entre versões).
    if let (Some(t0), Some(t1)) = (trocas_antes, trocas_de_contexto(pid)) {
        mapa.insert(
            "gateway_trocas_contexto_parado".into(),
            t1.saturating_sub(t0) as f64,
        );
    }
    if let (Some(c0), Some(c1)) = (antes, cpu_ms(&mut sys, pid)) {
        // Porcentagem de um núcleo.
        let pct = c1.saturating_sub(c0) as f64 / ms(t.elapsed()) * 100.0;
        mapa.insert("gateway_cpu_parado_pct".into(), pct);
    }

    let memoria = com_uma_sessao(&base, sessao, || memoria_mb(&mut sys, pid)).await?;
    gravar(&mut mapa, "gateway_memoria_1_sessao_mb", memoria);

    let t = Instant::now();
    encerrar(&cliente, &base).await;
    match tokio::time::timeout(Duration::from_secs(30), gateway.wait()).await {
        Ok(_) => {
            mapa.insert("gateway_fechar_ms".into(), ms(t.elapsed()));
        }
        // Não fechou em 30 s: a métrica fica faltando e o orçamento reprova.
        Err(_) => gateway.kill().await.unwrap_or_default(),
    }
    std::fs::remove_dir_all(&pasta).ok();

    // 2) O daemon, que sobe o seu próprio gateway.
    let pasta = pasta_temporaria("daemon")?;
    let (porta_estado, porta) = (porta_livre()?, porta_livre()?);
    let base = format!("http://127.0.0.1:{porta}");
    let config = pasta.join("daemon.toml");
    // Aspas simples: string literal do TOML, sem escapar as barras dos caminhos do Windows.
    std::fs::write(
        &config,
        format!(
            "porta_estado = {porta_estado}\nporta_gateway = {porta}\nbinario_gateway = '{}'\n",
            op.gateway.display()
        ),
    )?;
    let mut daemon = subir(
        Command::new(&op.daemon)
            .arg("--config")
            .arg(&config)
            .arg("rodar"),
        &pasta,
    )?;
    let pid = daemon.id().context("o daemon não deu pid")?;
    esperar_saude(&cliente, &base).await?;
    tokio::time::sleep(Duration::from_secs(parado / 3)).await;
    gravar(
        &mut mapa,
        "daemon_memoria_parado_mb",
        memoria_mb(&mut sys, pid),
    );
    let memoria = com_uma_sessao(&base, sessao, || memoria_mb(&mut sys, pid)).await?;
    gravar(&mut mapa, "daemon_memoria_1_sessao_mb", memoria);

    // Fecha o gateway com calma antes de matar o daemon. No Windows, matar o daemon não mata
    // o filho: se o encerramento falhar, o gateway filho é morto pelo pid.
    let filhos = filhos_de(&mut sys, pid);
    encerrar(&cliente, &base).await;
    daemon.kill().await.ok();
    tokio::time::sleep(Duration::from_secs(2)).await;
    sys.refresh_processes(ProcessesToUpdate::Some(&filhos), true);
    for f in &filhos {
        if let Some(p) = sys.process(*f) {
            p.kill();
        }
    }
    std::fs::remove_dir_all(&pasta).ok();
    Ok(mapa)
}

/// Sobe o binário com a pasta de dados própria e sem servir o cockpit; morre junto com o
/// `Child` se a medição falhar no meio.
pub(super) fn subir(cmd: &mut Command, pasta: &Path) -> Result<Child> {
    cmd.env("ZYLOS_DADOS", pasta)
        .env("ZYLOS_COCKPIT_DIR", "")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("subir o binário medido")
}

/// Mantém um fluxo de eventos (SSE) aberto, como um cockpit ligado, e mede com ele aberto.
async fn com_uma_sessao<T>(base: &str, segundos: u64, medir: impl FnOnce() -> T) -> Result<T> {
    // Sem tempo limite: o fluxo fica aberto enquanto mede.
    let fluxo = reqwest::get(format!("{base}/api/v1/events"))
        .await
        .context("abrir a sessão de eventos")?;
    tokio::time::sleep(Duration::from_secs(segundos)).await;
    let valor = medir();
    drop(fluxo);
    Ok(valor)
}

pub(super) async fn encerrar(cliente: &reqwest::Client, base: &str) {
    // Se falhar, o processo é morto depois de qualquer jeito.
    let _ = cliente
        .post(format!("{base}/api/v1/sistema/encerrar"))
        .send()
        .await;
}

pub(super) async fn esperar_saude(cliente: &reqwest::Client, base: &str) -> Result<()> {
    let limite = Instant::now() + Duration::from_secs(60);
    while Instant::now() < limite {
        if let Ok(r) = cliente.get(format!("{base}/api/v1/health")).send().await {
            if r.status().is_success() {
                return Ok(());
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    bail!("{base}/api/v1/health não respondeu em 60 s")
}

fn gravar(mapa: &mut BTreeMap<String, f64>, nome: &str, valor: Option<f64>) {
    if let Some(v) = valor {
        mapa.insert(nome.into(), v);
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

pub(super) fn pasta_temporaria(nome: &str) -> Result<PathBuf> {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let p = std::env::temp_dir().join(format!(
        "zylos-orcamento-{nome}-{}-{agora}",
        std::process::id()
    ));
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

pub(super) fn porta_livre() -> Result<u16> {
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0")?;
    Ok(ouvinte.local_addr()?.port())
}

/// Processos cujo pai é `pid` (o gateway que o daemon subiu).
fn filhos_de(sys: &mut System, pid: u32) -> Vec<Pid> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let pai = Pid::from_u32(pid);
    sys.processes()
        .iter()
        .filter(|(_, p)| p.parent() == Some(pai))
        .map(|(f, _)| *f)
        .collect()
}

fn atualizar(sys: &mut System, pid: u32) -> Option<&sysinfo::Process> {
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
    sys.process(pid)
}

pub(super) fn memoria_mb(sys: &mut System, pid: u32) -> Option<f64> {
    atualizar(sys, pid).map(|p| p.memory() as f64 / MB)
}

fn cpu_ms(sys: &mut System, pid: u32) -> Option<u64> {
    atualizar(sys, pid).map(|p| p.accumulated_cpu_time())
}

/// Trocas de contexto (voluntárias + forçadas) de todas as threads do processo, de
/// `/proc/<pid>/task/*/status` (o `status` do processo conta só a thread principal). Só existe
/// no Linux; nos outros sistemas devolve None.
fn trocas_de_contexto(pid: u32) -> Option<u64> {
    let mut total = 0;
    for thread in std::fs::read_dir(format!("/proc/{pid}/task")).ok()? {
        let status = std::fs::read_to_string(thread.ok()?.path().join("status")).ok()?;
        total += somar_trocas(&status)?;
    }
    Some(total)
}

fn somar_trocas(status: &str) -> Option<u64> {
    let mut total = None;
    for linha in status.lines() {
        if let Some(resto) = linha
            .strip_prefix("voluntary_ctxt_switches:")
            .or_else(|| linha.strip_prefix("nonvoluntary_ctxt_switches:"))
        {
            *total.get_or_insert(0) += resto.trim().parse::<u64>().ok()?;
        }
    }
    total
}

#[cfg(test)]
mod testes {
    #[test]
    fn soma_as_duas_trocas_de_contexto() {
        let status =
            "Name:\tzylos\nvoluntary_ctxt_switches:\t120\nnonvoluntary_ctxt_switches:\t7\n";
        assert_eq!(super::somar_trocas(status), Some(127));
        assert_eq!(super::somar_trocas("Name:\tzylos\n"), None);
    }
}
