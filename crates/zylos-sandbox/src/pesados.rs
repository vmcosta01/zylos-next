//! Orçamento único de processos pesados (F65.2).
//!
//! Builds, testes, revisores e ferramentas externas rodando juntos travam o PC. Cada um pede
//! uma [`Vaga`] antes de começar; as vagas são arquivos travados numa pasta da máquina, então
//! o limite vale entre processos (gateway, daemon e CLI). Padrão: 3 (`ZYLOS_PESADOS_MAX`).
//! O que roda e o que espera neste processo aparece em [`situacao`] (rota do cockpit).

use crate::recursos::{self, Leitura, Limites};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::Serialize;

pub const PADRAO: usize = 3;
/// De quanto em quanto tempo quem espera tenta de novo.
const INTERVALO: Duration = Duration::from_millis(200);

/// `ZYLOS_PESADOS_MAX` (1 a 64); ausente ou inválido = [`PADRAO`].
pub fn maximo() -> usize {
    std::env::var("ZYLOS_PESADOS_MAX")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| (1..=64).contains(n))
        .unwrap_or(PADRAO)
}

/// `ZYLOS_PESADOS_DIR`, ou `zylos-pesados` na pasta temporária da máquina.
pub fn pasta() -> PathBuf {
    std::env::var_os("ZYLOS_PESADOS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("zylos-pesados"))
}

/// Um processo pesado, rodando ou na fila.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Item {
    pub id: u64,
    pub rotulo: String,
    pub desde: DateTime<Utc>,
    /// A vaga que ocupa; `None` = esperando.
    pub vaga: Option<usize>,
    /// Por que espera; `None` quando espera só a vaga.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

/// O que roda e o que espera neste processo, na ordem de chegada.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Situacao {
    pub maximo: usize,
    pub rodando: Vec<Item>,
    pub esperando: Vec<Item>,
    /// As faltas de recurso de agora.
    pub recursos: Vec<String>,
}

static REGISTRO: LazyLock<Mutex<Vec<Item>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static PROXIMO: AtomicU64 = AtomicU64::new(1);

/// Tira o item do registro ao sair (vaga solta ou espera abandonada).
struct NoRegistro(u64);

impl Drop for NoRegistro {
    fn drop(&mut self) {
        if let Ok(mut r) = REGISTRO.lock() {
            r.retain(|i| i.id != self.0);
        }
    }
}

/// Uma vaga ocupada: o arquivo fica travado enquanto ela viver.
pub struct Vaga {
    _arquivo: File,
    _registro: NoRegistro,
}

/// Por que não há vaga.
#[derive(Debug, thiserror::Error)]
pub enum ErroVaga {
    #[error(transparent)]
    Pasta(#[from] std::io::Error),
    #[error("{0}")]
    SemRecurso(String),
}

/// Espera a máquina ter disco e memória e uma vaga livre. Soltar o future enquanto espera tira
/// o pedido da fila.
pub async fn vaga(rotulo: impl Into<String>) -> Result<Vaga, ErroVaga> {
    let registro = entrar(rotulo.into());
    let lim = Limites::do_ambiente();
    esperar_recurso(registro.0, &lim, recursos::ler, Duration::from_secs(5)).await?;
    Ok(pegar(&pasta(), maximo(), registro).await?)
}

/// [`vaga`] com pasta e máximo explícitos; não olha recursos.
#[cfg(test)]
pub async fn vaga_em(
    pasta: &Path,
    maximo: usize,
    rotulo: impl Into<String>,
) -> std::io::Result<Vaga> {
    pegar(pasta, maximo, entrar(rotulo.into())).await
}

/// Põe o pedido na lista de quem espera.
fn entrar(rotulo: String) -> NoRegistro {
    let id = PROXIMO.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut r) = REGISTRO.lock() {
        r.push(Item {
            id,
            rotulo,
            desde: Utc::now(),
            vaga: None,
            motivo: None,
        });
    }
    NoRegistro(id)
}

fn mudar_item(id: u64, mudar: impl FnOnce(&mut Item)) {
    if let Ok(mut r) = REGISTRO.lock() {
        if let Some(i) = r.iter_mut().find(|i| i.id == id) {
            mudar(i);
        }
    }
}

async fn pegar(pasta: &Path, maximo: usize, registro: NoRegistro) -> std::io::Result<Vaga> {
    std::fs::create_dir_all(pasta)?;
    loop {
        if let Some((n, arquivo)) = tentar(pasta, maximo.max(1))? {
            mudar_item(registro.0, |i| {
                i.vaga = Some(n);
                i.desde = Utc::now();
            });
            return Ok(Vaga {
                _arquivo: arquivo,
                _registro: registro,
            });
        }
        tokio::time::sleep(INTERVALO).await;
    }
}

/// Espera haver recurso, conferindo a cada `intervalo`; passou de `lim.espera`, devolve
/// [`ErroVaga::SemRecurso`].
async fn esperar_recurso(
    id: u64,
    lim: &Limites,
    ler: impl Fn() -> Leitura,
    intervalo: Duration,
) -> Result<(), ErroVaga> {
    let inicio = tokio::time::Instant::now();
    loop {
        let faltas = recursos::falta(&ler(), lim).join("; ");
        if faltas.is_empty() {
            mudar_item(id, |i| i.motivo = None);
            return Ok(());
        }
        if inicio.elapsed() >= lim.espera {
            return Err(ErroVaga::SemRecurso(format!(
                "esperei {} s e continua faltando: {faltas}. Libere espaço (o zylos não apaga \
                 nada sozinho) ou mude ZYLOS_DISCO_MIN_PCT e ZYLOS_MEMORIA_MIN_PCT",
                lim.espera.as_secs()
            )));
        }
        mudar_item(id, |i| i.motivo = Some(faltas));
        tokio::time::sleep(intervalo).await;
    }
}

/// A primeira vaga livre, travada.
fn tentar(pasta: &Path, maximo: usize) -> std::io::Result<Option<(usize, File)>> {
    for n in 0..maximo {
        let arquivo = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(pasta.join(format!("vaga-{n}.lock")))?;
        match arquivo.try_lock() {
            Ok(()) => return Ok(Some((n, arquivo))),
            Err(TryLockError::WouldBlock) => continue,
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
    Ok(None)
}

/// O que roda e o que espera neste processo.
pub fn situacao() -> Situacao {
    let itens = REGISTRO.lock().map(|r| r.clone()).unwrap_or_default();
    let (rodando, esperando) = itens.into_iter().partition(|i| i.vaga.is_some());
    let recursos = recursos::falta(&recursos::ler(), &Limites::do_ambiente());
    Situacao {
        maximo: maximo(),
        rodando,
        esperando,
        recursos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;

    fn com_rotulo(v: &[Item], prefixo: &str) -> Vec<String> {
        v.iter()
            .filter(|i| i.rotulo.starts_with(prefixo))
            .map(|i| i.rotulo.clone())
            .collect()
    }

    #[tokio::test]
    async fn nunca_passa_do_maximo() {
        let d = tempfile::tempdir().expect("pasta");
        let agora = Arc::new(AtomicUsize::new(0));
        let pico = Arc::new(AtomicUsize::new(0));
        let mut tarefas = Vec::new();
        for i in 0..10 {
            let (p, agora, pico) = (d.path().to_path_buf(), agora.clone(), pico.clone());
            tarefas.push(tokio::spawn(async move {
                let _v = vaga_em(&p, 3, format!("max-{i}")).await.expect("vaga");
                let n = agora.fetch_add(1, Ordering::SeqCst) + 1;
                pico.fetch_max(n, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(100)).await;
                agora.fetch_sub(1, Ordering::SeqCst);
            }));
        }
        for t in tarefas {
            t.await.expect("tarefa");
        }
        assert!(pico.load(Ordering::SeqCst) <= 3);
        assert!(pico.load(Ordering::SeqCst) >= 1);
    }

    #[tokio::test]
    async fn fila_aparece_e_some() {
        let d = tempfile::tempdir().expect("pasta");
        let primeira = vaga_em(d.path(), 1, "fila-a").await.expect("vaga");
        let p = d.path().to_path_buf();
        let segunda = tokio::spawn(async move { vaga_em(&p, 1, "fila-b").await.map(|_| ()) });
        let mut viu = false;
        for _ in 0..50 {
            let s = situacao();
            if com_rotulo(&s.rodando, "fila-") == ["fila-a"]
                && com_rotulo(&s.esperando, "fila-") == ["fila-b"]
            {
                viu = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(viu, "{:?}", situacao());
        drop(primeira);
        segunda.await.expect("tarefa").expect("vaga");
        let s = situacao();
        assert!(com_rotulo(&s.rodando, "fila-").is_empty());
        assert!(com_rotulo(&s.esperando, "fila-").is_empty());
    }

    fn com_disco_livre(livre: u64) -> Leitura {
        Leitura {
            discos: vec![recursos::Disco {
                unidade: "C:\\".into(),
                livre,
                total: 100,
            }],
            memoria: None,
        }
    }

    fn limites(espera: Duration) -> Limites {
        Limites {
            disco_pct: 10,
            memoria_pct: 0,
            espera,
        }
    }

    #[tokio::test]
    async fn sem_disco_espera_e_segue_quando_libera() {
        let livre = Arc::new(AtomicU64::new(5));
        let do_teste = livre.clone();
        let registro = entrar("recurso-x".into());
        let id = registro.0;
        let espera = tokio::spawn(async move {
            let ler = || com_disco_livre(do_teste.load(Ordering::SeqCst));
            let lim = limites(Duration::from_secs(60));
            esperar_recurso(id, &lim, ler, Duration::from_millis(10)).await
        });
        let motivo = || {
            let esperando = situacao().esperando;
            let item = esperando.into_iter().find(|i| i.rotulo == "recurso-x");
            item.and_then(|i| i.motivo)
        };
        while motivo().is_none() {
            assert!(!espera.is_finished());
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        livre.store(50, Ordering::SeqCst);
        espera.await.expect("tarefa").expect("recurso");
        assert_eq!(motivo(), None);
    }

    #[tokio::test]
    async fn sem_disco_alem_do_prazo_vira_erro() {
        let lim = limites(Duration::ZERO);
        let erro = esperar_recurso(0, &lim, || com_disco_livre(5), Duration::ZERO)
            .await
            .expect_err("sem disco");
        assert!(
            erro.to_string().contains("disco C:\\ com 5% livre"),
            "{erro}"
        );
    }

    #[tokio::test]
    async fn espera_solta_sai_da_fila() {
        let d = tempfile::tempdir().expect("pasta");
        let _ocupada = vaga_em(d.path(), 1, "solta-a").await.expect("vaga");
        let r =
            tokio::time::timeout(Duration::from_millis(300), vaga_em(d.path(), 1, "solta-b")).await;
        assert!(r.is_err(), "não devia achar vaga");
        assert!(com_rotulo(&situacao().esperando, "solta-").is_empty());
    }
}
