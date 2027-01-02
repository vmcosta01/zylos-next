//! Executor WebAssembly: sempre disponível, sem Docker, sem rede (F17.3, 17.4, 17.5).
//!
//! - **Python**: CPython 3.12 compilado para WASI pela VMware Wasm Labs
//!   (`webassembly-language-runtimes`, licença PSF; biblioteca padrão embutida no `.wasm`).
//! - **JavaScript**: QuickJS-ng compilado para WASI (`qjs-wasi.wasm`, licença MIT).
//! - **Qualquer módulo `.wasm`**: como programa WASI (`_start`) ou chamando uma função exportada.
//!
//! Os runtimes são baixados na primeira vez para `~/.zylos/runtimes/` e conferidos pelo
//! SHA-256 fixado aqui; hash diferente é recusado. A compilação nativa do módulo fica em
//! cache no disco (`runtimes/cache/`) para a segunda execução começar rápido. Baixar e
//! compilar contam no tempo limite da execução: se não couberem, o preparo continua em
//! segundo plano e a resposta avisa (N1). `zylos-cli sandbox baixar-runtimes` e a subida
//! do gateway preparam antes.
//!
//! Isolamento: WASI preview1 sem sockets; só o espaço de trabalho é visível, como `/work`;
//! memória limitada pelo `StoreLimits`; tempo cortado por interrupção de época (epoch).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use wasmtime::{
    Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap, UpdateDeadline,
    Val,
};
use wasmtime_wasi::cli::{AsyncStdinStream, AsyncStdoutStream};
use wasmtime_wasi::p2::pipe::MemoryOutputPipe;
use wasmtime_wasi::preview1::WasiP1Ctx;
use wasmtime_wasi::{DirPerms, FilePerms, I32Exit, WasiCtxBuilder};

use crate::executor::{
    gravar_codigo, id_curto, Capacidades, Disponibilidade, ErroExecucao, Executor, Isolamento,
    Linguagem, PedidoExecucao, ResultadoExecucao,
};
use crate::saida::{limitar, MAX_GUARDADA};

/// Capacidade do buffer de stdout/stderr dentro do WASM (a resposta ainda é cortada depois).
const CAPACIDADE_PIPE: usize = 4 * 1024 * 1024;
/// De quanto em quanto tempo a época avança (resolução do tempo-limite).
const TIQUE: Duration = Duration::from_millis(50);

/// Um runtime baixável com hash fixo.
#[derive(Debug, Clone, Serialize)]
pub struct Runtime {
    pub nome: &'static str,
    pub arquivo: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
    pub licenca: &'static str,
}

pub const PYTHON: Runtime = Runtime {
    nome: "python",
    arquivo: "python-3.12.0.wasm",
    url: "https://github.com/vmware-labs/webassembly-language-runtimes/releases/download/python%2F3.12.0%2B20231211-040d5a6/python-3.12.0.wasm",
    sha256: "e5dc5a398b07b54ea8fdb503bf68fb583d533f10ec3f930963e02b9505f7a763",
    bytes: 26_267_204,
    licenca: "PSF-2.0 (CPython), Apache-2.0 (build da VMware Wasm Labs)",
};

pub const QUICKJS: Runtime = Runtime {
    nome: "javascript",
    arquivo: "qjs-wasi-0.10.1.wasm",
    url: "https://github.com/quickjs-ng/quickjs/releases/download/v0.10.1/qjs-wasi.wasm",
    sha256: "7612b78d07b227c525b5ebbf36d99346a47e0d003cefedf78603464f45f06a7c",
    bytes: 1_404_090,
    licenca: "MIT (QuickJS-ng)",
};

/// Onde ficam os runtimes e se pode baixar.
#[derive(Debug, Clone)]
pub struct OpcoesWasm {
    pub pasta_runtimes: PathBuf,
    /// `false` = só usa o que já estiver no disco (máquina sem internet ou política).
    pub permitir_download: bool,
    /// Troca a URL de download (espelho interno). O hash continua o mesmo.
    pub url_python: Option<String>,
    pub url_quickjs: Option<String>,
}

impl OpcoesWasm {
    pub fn em(pasta_runtimes: impl Into<PathBuf>) -> Self {
        OpcoesWasm {
            pasta_runtimes: pasta_runtimes.into(),
            permitir_download: true,
            url_python: None,
            url_quickjs: None,
        }
    }
}

// ------------------------------------------------------------ motor compartilhado

struct Motor {
    engine: Engine,
    modulos: Mutex<HashMap<String, Module>>,
}

fn motor() -> &'static Motor {
    static M: OnceLock<Motor> = OnceLock::new();
    M.get_or_init(|| {
        let mut c = Config::new();
        c.epoch_interruption(true);
        let engine = Engine::new(&c).expect("configuração do wasmtime válida");
        let e = engine.clone();
        std::thread::Builder::new()
            .name("zylos-wasm-epoca".into())
            .spawn(move || loop {
                std::thread::sleep(TIQUE);
                e.increment_epoch();
            })
            .expect("thread do relógio do wasm");
        Motor {
            engine,
            modulos: Mutex::new(HashMap::new()),
        }
    })
}

fn sha256_hex(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

/// Compila (ou lê do cache em memória/disco) um módulo já conferido.
// O único `unsafe` é ler o cache que este mesmo motor gravou (ver o SAFETY abaixo).
#[allow(
    unsafe_code,
    reason = "lê o cache gravado pelo próprio motor, chaveado por sha"
)]
pub(crate) fn modulo(
    bytes: &[u8],
    sha: &str,
    cache_disco: Option<&Path>,
) -> Result<Module, ErroExecucao> {
    let m = motor();
    if let Some(md) = m.modulos.lock().ok().and_then(|g| g.get(sha).cloned()) {
        return Ok(md);
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    m.engine.precompile_compatibility_hash().hash(&mut h);
    let arq_cache = cache_disco.map(|d| d.join(format!("{sha}-{:016x}.cwasm", h.finish())));
    let mut md = None;
    if let Some(a) = arq_cache.as_ref().filter(|a| a.is_file()) {
        // SAFETY: o arquivo foi gerado por `Module::serialize` deste mesmo motor (o nome
        // inclui o hash de compatibilidade) na pasta de runtimes do próprio zylos.
        match unsafe { Module::deserialize_file(&m.engine, a) } {
            Ok(x) => md = Some(x),
            Err(e) => {
                tracing::warn!("cache do módulo wasm inválido ({e}); recompilando");
                let _ = std::fs::remove_file(a);
            }
        }
    }
    let md = match md {
        Some(x) => x,
        None => {
            let x = Module::new(&m.engine, bytes)
                .map_err(|e| ErroExecucao::Runtime(format!("módulo wasm inválido: {e}")))?;
            if let Some(a) = &arq_cache {
                if let (Some(pai), Ok(ser)) = (a.parent(), x.serialize()) {
                    let _ = std::fs::create_dir_all(pai);
                    let tmp = a.with_extension(format!("tmp-{}", id_curto()));
                    if std::fs::write(&tmp, ser).is_ok() {
                        let _ = std::fs::rename(&tmp, a);
                    }
                }
            }
            x
        }
    };
    if let Ok(mut g) = m.modulos.lock() {
        g.insert(sha.to_string(), md.clone());
    }
    Ok(md)
}

// ------------------------------------------------------------ download com hash

/// Caminho, tamanho e data de um runtime já conferido.
type MarcaRuntime = (PathBuf, u64, Option<std::time::SystemTime>);

/// Caminho do runtime no disco, baixando e conferindo o hash se preciso.
pub async fn garantir_runtime(op: &OpcoesWasm, rt: &Runtime) -> Result<PathBuf, ErroExecucao> {
    let destino = op.pasta_runtimes.join(rt.arquivo);
    // Já conferido neste processo (mesmo tamanho e data): não relê 26 MB a cada execução.
    let marca = std::fs::metadata(&destino)
        .ok()
        .map(|m| (destino.clone(), m.len(), m.modified().ok()));
    static CONFERIDOS: OnceLock<Mutex<Vec<MarcaRuntime>>> = OnceLock::new();
    let conferidos = CONFERIDOS.get_or_init(Default::default);
    if let Some(m) = &marca {
        if conferidos.lock().map(|g| g.contains(m)).unwrap_or(false) {
            return Ok(destino);
        }
    }
    if destino.is_file() {
        let b = tokio::fs::read(&destino)
            .await
            .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
        if sha256_hex(&b) == rt.sha256 {
            if let (Some(m), Ok(mut g)) = (marca, conferidos.lock()) {
                g.push(m);
            }
            return Ok(destino);
        }
        tracing::warn!(arquivo = %destino.display(), "hash do runtime não confere; baixando de novo");
        let _ = tokio::fs::remove_file(&destino).await;
    }
    if !op.permitir_download {
        return Err(ErroExecucao::Runtime(format!(
            "o runtime {} não está em {} e o download está desligado \
             (ZYLOS_RUNTIMES_DOWNLOAD=0). Copie o arquivo {} para lá ou ligue o download.",
            rt.nome,
            op.pasta_runtimes.display(),
            rt.arquivo
        )));
    }
    let url = match rt.nome {
        "python" => op.url_python.as_deref(),
        _ => op.url_quickjs.as_deref(),
    }
    .unwrap_or(rt.url);
    baixar_conferindo(url, rt.sha256, &destino).await?;
    Ok(destino)
}

/// Tentativas de download antes de desistir (o CDN do GitHub às vezes entrega
/// o arquivo truncado ou trocado; visto duas vezes no CI do Windows).
const TENTATIVAS_DOWNLOAD: u32 = 3;

/// Baixa `url` para `destino` só se o SHA-256 bater; senão tenta de novo e, no
/// fim, apaga e devolve erro claro.
pub async fn baixar_conferindo(url: &str, sha: &str, destino: &Path) -> Result<(), ErroExecucao> {
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
    let mut ultimo_erro = String::new();
    let mut bytes = None;
    for tentativa in 1..=TENTATIVAS_DOWNLOAD {
        if tentativa > 1 {
            tracing::warn!(%url, tentativa, erro = %ultimo_erro, "download do runtime falhou; tentando de novo");
            tokio::time::sleep(Duration::from_millis(500 * u64::from(tentativa))).await;
        }
        tracing::info!(%url, tentativa, "baixando runtime wasm");
        let r = match cli.get(url).send().await.and_then(|r| r.error_for_status()) {
            Ok(r) => r,
            Err(e) => {
                ultimo_erro = format!("não consegui baixar {url}: {e}");
                continue;
            }
        };
        let b = match r.bytes().await {
            Ok(b) => b,
            Err(e) => {
                ultimo_erro = format!("download de {url} caiu: {e}");
                continue;
            }
        };
        let obtido = sha256_hex(&b);
        if obtido == sha {
            bytes = Some(b);
            break;
        }
        ultimo_erro = format!(
            "o arquivo baixado de {url} não confere (SHA-256 {obtido}, {} bytes, esperado {sha}); recusado",
            b.len()
        );
    }
    let Some(b) = bytes else {
        return Err(ErroExecucao::Runtime(format!(
            "{ultimo_erro} (depois de {TENTATIVAS_DOWNLOAD} tentativas)"
        )));
    };
    if let Some(p) = destino.parent() {
        tokio::fs::create_dir_all(p)
            .await
            .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
    }
    let tmp = destino.with_extension(format!("part-{}", id_curto()));
    tokio::fs::write(&tmp, &b)
        .await
        .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
    tokio::fs::rename(&tmp, destino)
        .await
        .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
    Ok(())
}

// ------------------------------------------------------------ preparo (baixar e compilar)

/// Estado do preparo de um runtime neste processo.
#[derive(Debug, Clone)]
enum Preparo {
    Andando,
    Pronto(PathBuf),
    Falhou(String),
}

/// Baixa (se faltar), confere e compila um runtime, deixando o módulo nos caches.
async fn preparar_runtime(op: &OpcoesWasm, rt: &'static Runtime) -> Result<PathBuf, ErroExecucao> {
    let caminho = garantir_runtime(op, rt).await?;
    let cache = op.pasta_runtimes.join("cache");
    let c = caminho.clone();
    tokio::task::spawn_blocking(move || {
        let b = std::fs::read(&c).map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
        modulo(&b, rt.sha256, Some(&cache)).map(|_| ())
    })
    .await
    .map_err(|e| ErroExecucao::Falha(e.to_string()))??;
    Ok(caminho)
}

/// Começa (ou reaproveita) o preparo do runtime em segundo plano. Um só preparo por
/// arquivo no processo; um que falhou é tentado de novo no próximo pedido.
fn iniciar_preparo(op: &OpcoesWasm, rt: &'static Runtime) -> tokio::sync::watch::Receiver<Preparo> {
    static PREPAROS: OnceLock<Mutex<HashMap<PathBuf, tokio::sync::watch::Receiver<Preparo>>>> =
        OnceLock::new();
    let chave = op.pasta_runtimes.join(rt.arquivo);
    let mut g = PREPAROS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(rx) = g.get(&chave) {
        if !matches!(*rx.borrow(), Preparo::Falhou(_)) {
            return rx.clone();
        }
    }
    let (tx, rx) = tokio::sync::watch::channel(Preparo::Andando);
    g.insert(chave, rx.clone());
    let op = op.clone();
    tokio::spawn(async move {
        let inicio = Instant::now();
        let fim = match preparar_runtime(&op, rt).await {
            Ok(c) => {
                tracing::info!(
                    runtime = rt.nome,
                    s = inicio.elapsed().as_secs(),
                    "runtime wasm pronto"
                );
                Preparo::Pronto(c)
            }
            Err(e) => {
                tracing::warn!(runtime = rt.nome, erro = %e, "preparo do runtime wasm falhou");
                Preparo::Falhou(e.to_string())
            }
        };
        let _ = tx.send(fim);
    });
    rx
}

/// Nome do runtime para quem lê a mensagem.
fn nome_bonito(rt: &Runtime) -> &'static str {
    match rt.nome {
        "python" => "Python",
        _ => "JavaScript",
    }
}

// ------------------------------------------------------------ execução WASI

struct Estado {
    wasi: WasiP1Ctx,
    limites: StoreLimits,
}

/// O que rodar dentro do módulo.
#[derive(Debug, Clone)]
pub enum Entrada {
    /// Programa WASI: chama `_start` com estes `argv`.
    Programa { argv: Vec<String> },
    /// Chama uma função exportada com argumentos numéricos.
    Funcao {
        nome: String,
        argumentos: Vec<serde_json::Value>,
    },
}

/// Resultado de baixo nível de uma execução WASI.
#[derive(Debug, Clone)]
pub struct SaidaWasm {
    pub codigo_saida: i64,
    pub saida: String,
    pub erros: String,
    pub morto: bool,
    pub motivo_morte: Option<String>,
    /// Valores devolvidos pela função (modo `Funcao`).
    pub retorno: Vec<serde_json::Value>,
    pub duracao: Duration,
}

/// Entrada e saída padrão ligadas ao host (code mode, F30). A saída padrão do WASM vai para
/// `saida` e a entrada padrão lê de `entrada`; `tempo_host` acumula o tempo que o host gastou
/// atendendo o programa, que não conta no tempo-limite do WASM. `prazo_total` corta tudo.
pub(crate) struct StdioHost {
    pub entrada: AsyncStdinStream,
    pub saida: AsyncStdoutStream,
    pub tempo_host: Arc<AtomicU64>,
    pub prazo_total: Duration,
}

/// Roda um módulo conferido com `/work` montado. Bloqueante: chame de `spawn_blocking`, com
/// `desistiu` ligado quando a espera for largada (a tarefa bloqueante não para sozinha).
#[allow(
    clippy::too_many_arguments,
    reason = "cada um é um limite diferente da execução"
)]
pub(crate) fn rodar_modulo(
    md: &Module,
    entrada: &Entrada,
    pasta_trabalho: Option<&Path>,
    env: &[(&str, &str)],
    tempo: Duration,
    memoria_bytes: u64,
    host: Option<StdioHost>,
    desistiu: CancellationToken,
) -> Result<SaidaWasm, ErroExecucao> {
    let m = motor();
    let out = MemoryOutputPipe::new(CAPACIDADE_PIPE);
    let err = MemoryOutputPipe::new(CAPACIDADE_PIPE);
    let mut b = WasiCtxBuilder::new();
    b.stderr(err.clone());
    let mut relogio_host = None;
    match host {
        Some(h) => {
            b.stdin(h.entrada).stdout(h.saida);
            relogio_host = Some((h.tempo_host, h.prazo_total));
        }
        None => {
            b.stdout(out.clone());
        }
    }
    if let Entrada::Programa { argv } = entrada {
        b.args(argv);
    }
    for (k, v) in env {
        b.env(k, v);
    }
    if let Some(p) = pasta_trabalho {
        b.preopened_dir(p, "/work", DirPerms::all(), FilePerms::all())
            .map_err(|e| ErroExecucao::Falha(format!("não consegui montar /work: {e}")))?;
    }
    let limites = StoreLimitsBuilder::new()
        .memory_size(memoria_bytes as usize)
        .instances(4)
        .build();
    let mut store = Store::new(
        &m.engine,
        Estado {
            wasi: b.build_p1(),
            limites,
        },
    );
    store.limiter(|s| &mut s.limites);
    // Uma volta curta: no fim de cada uma, confere se desistiram e se o tempo acabou.
    store.set_epoch_deadline(1);
    let comeco = Instant::now();
    store.epoch_deadline_callback(move |_| {
        let total = comeco.elapsed();
        // O relógio do programa para enquanto o host executa as ferramentas.
        let (no_host, prazo_total) = match &relogio_host {
            Some((t, prazo)) => (Duration::from_nanos(t.load(Ordering::Relaxed)), *prazo),
            None => (Duration::ZERO, tempo),
        };
        let acabou = total.saturating_sub(no_host) >= tempo || total >= prazo_total;
        if acabou || desistiu.is_cancelled() {
            return Err(Trap::Interrupt.into());
        }
        Ok(UpdateDeadline::Continue(1))
    });

    let mut linker: Linker<Estado> = Linker::new(&m.engine);
    wasmtime_wasi::preview1::add_to_linker_sync(&mut linker, |s: &mut Estado| &mut s.wasi)
        .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;

    let inicio = Instant::now();
    let mut retorno = Vec::new();
    let r: anyhow::Result<()> = (|| {
        let inst = linker.instantiate(&mut store, md)?;
        match entrada {
            Entrada::Programa { .. } => {
                let f = inst.get_typed_func::<(), ()>(&mut store, "_start")?;
                f.call(&mut store, ())
            }
            Entrada::Funcao { nome, argumentos } => {
                // Reator WASI: inicializa antes de chamar a função, se o módulo pedir.
                if let Ok(i) = inst.get_typed_func::<(), ()>(&mut store, "_initialize") {
                    i.call(&mut store, ())?;
                }
                let f = inst
                    .get_func(&mut store, nome)
                    .ok_or_else(|| anyhow::anyhow!("o módulo não exporta a função `{nome}`"))?;
                let ty = f.ty(&store);
                let params: Vec<_> = ty.params().collect();
                if params.len() != argumentos.len() {
                    anyhow::bail!(
                        "`{nome}` recebe {} argumento(s), vieram {}",
                        params.len(),
                        argumentos.len()
                    );
                }
                let args = params
                    .iter()
                    .zip(argumentos)
                    .map(|(t, v)| valor_wasm(t, v))
                    .collect::<anyhow::Result<Vec<_>>>()?;
                let mut res = vec![Val::I32(0); ty.results().len()];
                f.call(&mut store, &args, &mut res)?;
                retorno = res.iter().map(valor_json).collect();
                Ok(())
            }
        }
    })();
    let duracao = inicio.elapsed();
    let saida = limitar(&out.contents(), MAX_GUARDADA);
    let mut erros = limitar(&err.contents(), MAX_GUARDADA);
    let (codigo_saida, morto, motivo_morte) = match r {
        Ok(()) => (0, false, None),
        Err(e) => {
            if let Some(x) = e.downcast_ref::<I32Exit>() {
                (i64::from(x.0), false, None)
            } else if matches!(e.downcast_ref::<Trap>(), Some(Trap::Interrupt)) {
                (
                    137,
                    true,
                    Some(format!("passou de {} s", tempo.as_secs().max(1))),
                )
            } else {
                let t = format!("{e:#}");
                let memoria = t.contains("memory") || t.contains("grow");
                if !erros.is_empty() {
                    erros.push('\n');
                }
                erros.push_str(&format!("[wasm] {t}"));
                if memoria {
                    (137, true, Some("passou do limite de memória".into()))
                } else if t.contains("write beyond capacity") {
                    (1, false, Some("a saída passou de 4 MB".into()))
                } else {
                    (1, false, None)
                }
            }
        }
    };
    Ok(SaidaWasm {
        codigo_saida,
        saida,
        erros,
        morto,
        motivo_morte,
        retorno,
        duracao,
    })
}

fn valor_wasm(t: &wasmtime::ValType, v: &serde_json::Value) -> anyhow::Result<Val> {
    use wasmtime::ValType as T;
    let erro = || anyhow::anyhow!("argumento {v} não serve para o tipo {t}");
    Ok(match t {
        T::I32 => Val::I32(v.as_i64().ok_or_else(erro)? as i32),
        T::I64 => Val::I64(v.as_i64().ok_or_else(erro)?),
        T::F32 => Val::F32((v.as_f64().ok_or_else(erro)? as f32).to_bits()),
        T::F64 => Val::F64(v.as_f64().ok_or_else(erro)?.to_bits()),
        _ => return Err(erro()),
    })
}

fn valor_json(v: &Val) -> serde_json::Value {
    match v {
        Val::I32(i) => (*i).into(),
        Val::I64(i) => (*i).into(),
        Val::F32(b) => serde_json::json!(f32::from_bits(*b)),
        Val::F64(b) => serde_json::json!(f64::from_bits(*b)),
        _ => serde_json::Value::Null,
    }
}

/// Executa bytes `.wasm` arbitrários (já lidos do espaço de trabalho). Base de
/// `codigo.executar_wasm`.
pub async fn executar_bytes(
    bytes: Vec<u8>,
    entrada: Entrada,
    pasta_trabalho: PathBuf,
    tempo: Duration,
    memoria_bytes: u64,
) -> Result<SaidaWasm, ErroExecucao> {
    let desistiu = CancellationToken::new();
    let _desistir = desistiu.clone().drop_guard();
    tokio::task::spawn_blocking(move || {
        let sha = sha256_hex(&bytes);
        let md = modulo(&bytes, &sha, None)?;
        rodar_modulo(
            &md,
            &entrada,
            Some(&pasta_trabalho),
            &[],
            tempo,
            memoria_bytes,
            None,
            desistiu,
        )
    })
    .await
    .map_err(|e| ErroExecucao::Falha(e.to_string()))?
}

// ------------------------------------------------------------ o executor

/// Inicialização do Python: entra em `/work` e roda o arquivo como `__main__`.
const BOOT_PYTHON: &str = "import os,sys;os.chdir('/work');sys.path.insert(0,'/work');\
p=sys.argv[1];sys.argv=sys.argv[1:];g={'__name__':'__main__','__file__':p};\
exec(compile(open(p).read(),p,'exec'),g)";

/// Apaga o arquivo do código quando a execução termina, também se ela foi abandonada.
struct ApagarNoFim(PathBuf);

impl Drop for ApagarNoFim {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[derive(Debug, Clone)]
pub struct ExecutorWasm {
    pub op: OpcoesWasm,
}

impl ExecutorWasm {
    pub fn novo(op: OpcoesWasm) -> Self {
        ExecutorWasm { op }
    }

    fn runtime(l: Linguagem) -> Option<&'static Runtime> {
        match l {
            Linguagem::Python => Some(&PYTHON),
            Linguagem::Javascript => Some(&QUICKJS),
            Linguagem::Bash => None,
        }
    }

    /// Baixa e compila os dois runtimes agora (`zylos-cli sandbox baixar-runtimes`), para a
    /// primeira execução não esperar.
    pub async fn preparar(&self) -> Result<Vec<PathBuf>, ErroExecucao> {
        let mut v = Vec::new();
        for rt in [&PYTHON, &QUICKJS] {
            v.push(preparar_runtime(&self.op, rt).await?);
        }
        Ok(v)
    }

    /// Começa a baixar e compilar os runtimes em segundo plano (subida do gateway).
    /// Sem download permitido, só compila os que já estão no disco.
    pub fn preparar_em_segundo_plano(&self) {
        for rt in [&PYTHON, &QUICKJS] {
            if self.op.permitir_download || self.op.pasta_runtimes.join(rt.arquivo).is_file() {
                let _ = iniciar_preparo(&self.op, rt);
            }
        }
    }
}

/// Módulos Python comuns que precisam de código nativo e não existem no WASM.
const NATIVOS_PY: &[&str] = &[
    "numpy",
    "pandas",
    "scipy",
    "sklearn",
    "matplotlib",
    "torch",
    "tensorflow",
    "cv2",
    "PIL",
    "lxml",
    "polars",
    "pyarrow",
];

/// Pacote nativo conhecido importado pelo código (`import numpy`, `from pandas import`).
pub fn pacote_nativo_importado(codigo: &str) -> Option<&'static str> {
    for linha in codigo.lines() {
        let l = linha.trim_start();
        let resto = if let Some(r) = l.strip_prefix("import ") {
            r
        } else if let Some(r) = l.strip_prefix("from ") {
            r
        } else {
            continue;
        };
        for parte in resto.split([',', ' ']) {
            let raiz = parte.trim().split('.').next().unwrap_or("");
            if let Some(n) = NATIVOS_PY.iter().find(|n| **n == raiz) {
                return Some(n);
            }
            if l.starts_with("from ") {
                break;
            }
        }
    }
    None
}

/// Dica para quem só tem o WASM e precisa de mais.
pub const DICA_MAIS_QUE_WASM: &str = "instale o Python (python.org) ou o Node no computador, \
que o executor `nativo` usa isolado pelo próprio sistema; ou o Docker Desktop (ou o Podman); \
ou, no Windows, rode `zylos-cli sandbox preparar-wsl` e use `codigo.executar_wsl`";

#[async_trait]
impl Executor for ExecutorWasm {
    fn nome(&self) -> &'static str {
        "wasm"
    }

    fn capacidades(&self) -> Capacidades {
        Capacidades {
            linguagens: vec![Linguagem::Python, Linguagem::Javascript],
            pacotes_nativos: false,
            rede_possivel: false,
            isolamento: Isolamento::Forte,
            observacao: "Python 3.12 só com a biblioteca padrão e JavaScript (QuickJS, sem \
                         os módulos do Node); sem rede, sem Bash; 3 a 5 vezes mais lento"
                .into(),
        }
    }

    async fn verificar(&self) -> Disponibilidade {
        let tem = |rt: &Runtime| self.op.pasta_runtimes.join(rt.arquivo).is_file();
        match (tem(&PYTHON), tem(&QUICKJS)) {
            (true, true) => Disponibilidade::sim(format!(
                "runtimes Python e JavaScript prontos em {}",
                self.op.pasta_runtimes.display()
            )),
            _ if self.op.permitir_download => Disponibilidade::sim(format!(
                "pronto; os runtimes que faltam (Python {} MB, JavaScript {} MB) são baixados \
                 na primeira execução, com hash conferido",
                PYTHON.bytes / 1_000_000,
                QUICKJS.bytes / 1_000_000
            )),
            _ => Disponibilidade::nao(
                format!(
                    "faltam runtimes em {} e o download está desligado",
                    self.op.pasta_runtimes.display()
                ),
                "rode `zylos-cli sandbox baixar-runtimes` numa máquina com internet ou ligue \
                 ZYLOS_RUNTIMES_DOWNLOAD",
            ),
        }
    }

    async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        crate::executor::recusar_rede(p, "wasm")?;
        let rt = Self::runtime(p.linguagem).ok_or_else(|| ErroExecucao::LinguagemNaoSuportada {
            executor: "wasm".into(),
            linguagem: p.linguagem.nome().into(),
            dica: format!("Bash precisa de um sistema de verdade; {DICA_MAIS_QUE_WASM}"),
        })?;
        if p.linguagem == Linguagem::Python {
            if let Some(n) = pacote_nativo_importado(&p.codigo) {
                return Err(ErroExecucao::LinguagemNaoSuportada {
                    executor: "wasm".into(),
                    linguagem: format!("python com {n}"),
                    dica: format!(
                        "{n} não está disponível neste executor (Python em WebAssembly só tem \
                         a biblioteca padrão); reescreva sem {n} ou {DICA_MAIS_QUE_WASM}"
                    ),
                });
            }
        }
        // N1: baixar (26 MB) e compilar o Python leva minutos na primeira vez. Isso conta
        // no tempo limite: se não terminar dentro dele, o preparo segue em segundo plano e
        // a resposta diz o que está acontecendo, em vez de travar a execução.
        let inicio = Instant::now();
        let mut rx = iniciar_preparo(&self.op, rt);
        let pronto = matches!(*rx.borrow(), Preparo::Pronto(_));
        let estado = match tokio::time::timeout(
            p.tempo_limite,
            rx.wait_for(|e| !matches!(e, Preparo::Andando)),
        )
        .await
        {
            Ok(Ok(e)) => e.clone(),
            Ok(Err(_)) => Preparo::Falhou("o preparo do runtime parou sem resposta".into()),
            Err(_) => Preparo::Andando,
        };
        let caminho = match estado {
            Preparo::Pronto(c) => c,
            Preparo::Falhou(m) => return Err(ErroExecucao::Runtime(m)),
            Preparo::Andando => {
                return Err(ErroExecucao::Runtime(format!(
                    "preparando o {} pela primeira vez (baixa o runtime de {} MB e compila; \
                     leva alguns minutos e continua em segundo plano). O código não rodou; \
                     tente de novo daqui a pouco, ou rode `zylos-cli sandbox baixar-runtimes` \
                     antes",
                    nome_bonito(rt),
                    rt.bytes / 1_000_000
                )))
            }
        };
        // O tempo gasto preparando sai do tempo do código.
        let gasto = if pronto {
            Duration::ZERO
        } else {
            inicio.elapsed()
        };
        let tempo_codigo = p.tempo_limite.saturating_sub(gasto);
        if tempo_codigo.is_zero() {
            return Err(ErroExecucao::Runtime(format!(
                "o {} ficou pronto agora, mas o preparo usou todo o tempo limite; o código não \
                 rodou, tente de novo",
                nome_bonito(rt)
            )));
        }
        let id = id_curto();
        let arquivo = gravar_codigo(p, &id)?;
        let script = format!("/work/{arquivo}");
        let argv: Vec<String> = match p.linguagem {
            Linguagem::Python => vec!["python".into(), "-c".into(), BOOT_PYTHON.into(), script],
            _ => vec!["qjs".into(), "--std".into(), script],
        };
        let pasta = p.pasta_trabalho.clone();
        let cache = self.op.pasta_runtimes.join("cache");
        let sha = rt.sha256;
        let (tempo, memoria) = (tempo_codigo, p.memoria_bytes);
        let linguagem = p.linguagem;
        let desistiu = CancellationToken::new();
        let _desistir = desistiu.clone().drop_guard();
        let codigo = ApagarNoFim(p.pasta_trabalho.join(&arquivo));
        let r = tokio::task::spawn_blocking(move || {
            let _codigo = codigo;
            let bytes =
                std::fs::read(&caminho).map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
            let md = modulo(&bytes, sha, Some(&cache))?;
            let env: &[(&str, &str)] = match linguagem {
                Linguagem::Python => &[
                    ("PYTHONDONTWRITEBYTECODE", "1"),
                    ("PYTHONUNBUFFERED", "1"),
                    ("HOME", "/work"),
                ],
                _ => &[("HOME", "/work")],
            };
            rodar_modulo(
                &md,
                &Entrada::Programa { argv },
                Some(&pasta),
                env,
                tempo,
                memoria,
                None,
                desistiu,
            )
        })
        .await
        .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
        let mut s = r?;
        // Módulo que não existe no WASM: explica para o modelo o que fazer.
        if let Some(i) = s.erros.find("ModuleNotFoundError: No module named '") {
            let resto = &s.erros[i + 38..];
            let nome = resto.split('\'').next().unwrap_or("").to_string();
            s.erros.push_str(&format!(
                "\n[zylos] o módulo '{nome}' não está disponível no executor WASM (só a \
                 biblioteca padrão do Python); {DICA_MAIS_QUE_WASM}"
            ));
        }
        Ok(ResultadoExecucao {
            executor: "wasm".into(),
            codigo_saida: s.codigo_saida,
            saida: s.saida,
            erros: s.erros,
            morto: s.morto,
            motivo_morte: s.motivo_morte,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_pacote_nativo() {
        assert_eq!(pacote_nativo_importado("import numpy as np"), Some("numpy"));
        assert_eq!(pacote_nativo_importado("import os, pandas"), Some("pandas"));
        assert_eq!(
            pacote_nativo_importado("  from sklearn.linear_model import X"),
            Some("sklearn")
        );
        assert_eq!(pacote_nativo_importado("import statistics\nprint(1)"), None);
        assert_eq!(pacote_nativo_importado("from os import numpy"), None);
    }

    #[tokio::test]
    async fn hash_errado_e_recusado() {
        let d = tempfile::tempdir().unwrap();
        // Servidor local que devolve bytes que não batem com o hash.
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        let pedidos = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let contador = pedidos.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            while let Ok((mut s, _)) = l.accept().await {
                contador.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mut b = [0u8; 1024];
                let _ = s.read(&mut b).await;
                let _ = s
                    .write_all(
                        b"HTTP/1.1 200 OK\r\ncontent-length: 4\r\nconnection: close\r\n\r\nfake",
                    )
                    .await;
            }
        });
        let destino = d.path().join("x.wasm");
        let e = baixar_conferindo(
            &format!("http://127.0.0.1:{porta}/x.wasm"),
            PYTHON.sha256,
            &destino,
        )
        .await
        .unwrap_err()
        .to_string();
        assert!(e.contains("não confere"), "{e}");
        assert!(e.contains("recusado"), "{e}");
        assert!(e.contains("4 bytes"), "{e}");
        assert!(!destino.exists());
        // Tentou de novo antes de desistir.
        assert_eq!(
            pedidos.load(std::sync::atomic::Ordering::SeqCst),
            TENTATIVAS_DOWNLOAD
        );
    }

    /// N1: com o download lento, a execução volta dentro do tempo limite dizendo que o
    /// runtime está sendo preparado, em vez de esperar o download inteiro.
    #[tokio::test]
    async fn preparo_lento_respeita_o_tempo_limite() {
        let d = tempfile::tempdir().unwrap();
        // Servidor que aceita e não responde (download "eterno").
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            let mut abertas = Vec::new();
            while let Ok((s, _)) = l.accept().await {
                abertas.push(s);
            }
        });
        let mut op = OpcoesWasm::em(d.path());
        op.url_python = Some(format!("http://127.0.0.1:{porta}/python.wasm"));
        let ex = ExecutorWasm::novo(op);
        let pedido = PedidoExecucao {
            linguagem: Linguagem::Python,
            codigo: "print(1)".into(),
            pasta_trabalho: d.path().to_path_buf(),
            tempo_limite: Duration::from_secs(1),
            memoria_bytes: 64 * 1024 * 1024,
            rede: None,
        };
        let t = Instant::now();
        let e = ex.executar(&pedido).await.unwrap_err().to_string();
        assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        assert!(e.contains("preparando o Python pela primeira vez"), "{e}");
        // O segundo pedido reaproveita o mesmo preparo (não abre outro download).
        let e = ex.executar(&pedido).await.unwrap_err().to_string();
        assert!(e.contains("preparando o Python"), "{e}");
    }

    #[tokio::test]
    async fn sem_download_e_sem_arquivo_explica() {
        let d = tempfile::tempdir().unwrap();
        let mut op = OpcoesWasm::em(d.path());
        op.permitir_download = false;
        let ex = ExecutorWasm::novo(op.clone());
        assert!(!ex.verificar().await.disponivel);
        let e = garantir_runtime(&op, &PYTHON)
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("download está desligado"), "{e}");
    }
}
