//! Executor `nativo` (F17.10 a 17.12, item 32.5 do F32): roda o Python, o Node (e o Bash,
//! fora do Windows) **já instalados no computador**, isolados pelas travas do próprio
//! sistema operacional, sem Docker e sem WSL:
//!
//! - Windows: AppContainer sem capability de rede + Job Object (`nativo_windows.rs`);
//! - Linux: Landlock + seccomp-bpf + rlimits (`nativo_linux.rs`);
//! - macOS: Seatbelt (`sandbox-exec`, `nativo_macos.rs`).
//!
//! O desenho, o modelo de ameaça e os riscos aceitos estão em `docs/sandbox-nativo.md`.
//!
//! Diferença do contrato dos outros executores: não há montagem, então a pasta de trabalho é
//! a **pasta atual** do processo (e a variável `ZYLOS_WORK`), não `/work`.
//!
//! Antes de ser usado, o executor roda um teste de fumaça dentro da sandbox que tenta abrir
//! uma conexão para um `TcpListener` em `127.0.0.1` e ler um arquivo de prova fora da pasta.
//! Se qualquer um dos dois funcionar, a trava não está valendo nesta máquina e o executor
//! fica indisponível (a escada passa para o próximo).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::executor::{
    achar_no_path, gravar_codigo, id_curto, Capacidades, Disponibilidade, ErroExecucao, Executor,
    Isolamento, Linguagem, PedidoExecucao, ResultadoExecucao,
};
use crate::servico::Servico;

#[cfg(target_os = "linux")]
#[path = "nativo_linux.rs"]
mod plataforma;
#[cfg(target_os = "macos")]
#[path = "nativo_macos.rs"]
mod plataforma;
#[cfg(windows)]
#[path = "nativo_windows.rs"]
mod plataforma;
#[cfg(windows)]
#[path = "ponte/mod.rs"]
mod ponte;

/// Versão da ABI do Landlock (0 = sem). A rede pelo proxy (F56.12) precisa da 4.
#[cfg(target_os = "linux")]
pub fn abi_landlock() -> u32 {
    plataforma::abi_landlock()
}

/// Nome do executor na escada (`ZYLOS_CODIGO_EXECUTORES`).
pub const NOME: &str = "nativo";

/// Quantos processos o código pode ter ao mesmo tempo (contém fork bomb).
pub const MAX_PROCESSOS: u32 = 32;

/// Tamanho máximo de um arquivo gravado pelo código (Linux e macOS: `RLIMIT_FSIZE`).
pub const MAX_ARQUIVO_BYTES: u64 = 1024 * 1024 * 1024;

/// O que a plataforma precisa para lançar um processo isolado.
#[derive(Debug, Clone)]
pub(crate) struct Lancamento {
    pub programa: PathBuf,
    pub argumentos: Vec<OsString>,
    /// Pasta de trabalho: única gravável (além de `temporaria`) e pasta atual.
    pub pasta: PathBuf,
    /// Temporários desta execução (fica dentro de `pasta`, apagada no fim). No Windows ela
    /// já herda o acesso da pasta.
    #[cfg_attr(
        windows,
        allow(
            dead_code,
            reason = "não é lido no Windows, onde o temporário herda o acesso da pasta"
        )
    )]
    pub temporaria: PathBuf,
    /// Pastas só de leitura e execução além das do sistema (instalação do interpretador).
    pub leitura: Vec<PathBuf>,
    /// Ambiente completo do processo (nada é herdado do zylos).
    pub ambiente: Vec<(OsString, OsString)>,
    pub tempo_limite: Duration,
    /// No macOS o sistema não aplica limite de memória por processo; lá o zylos mede e
    /// mata o grupo (veja `nativo_macos`).
    pub memoria_bytes: u64,
    /// Folga de endereço virtual somada ao `RLIMIT_DATA` no Linux. O Node 24 reserva cerca
    /// de 600 MB (CodeRange, cage do V8) antes de rodar uma linha; essas reservas contam no
    /// `RLIMIT_DATA` mas não usam memória. O heap do JS continua preso no
    /// `--max-old-space-size`. Windows (memória confirmada) e macOS (memória física) não
    /// precisam dela.
    #[cfg_attr(
        not(target_os = "linux"),
        allow(dead_code, reason = "a reserva virtual só vale no Linux")
    )]
    pub reserva_virtual_bytes: u64,
    /// Ver os nomes do `/dev`, sem abrir nada: o editor do Godot quebra se não puder. O
    /// código do bot não ganha isto.
    #[cfg_attr(
        not(target_os = "linux"),
        allow(dead_code, reason = "só o Landlock tem essa regra")
    )]
    pub listar_dev: bool,
    /// Sem console nenhum, nem escondido: no Windows, um programa de segurança de terceiros pode
    /// atrasar em segundos a abertura do console (351). Só para programa nosso que não abre
    /// outros: um filho de console abriria a própria janela na tela da pessoa.
    #[cfg_attr(not(windows), allow(dead_code, reason = "só o Windows cria console"))]
    pub sem_console: bool,
    /// F56.12: única porta TCP em que o código pode conectar (o proxy de saída). Linux
    /// (Landlock) e macOS (Seatbelt) prendem a rede assim; o Windows usa a ponte por cano
    /// (`ponte/`), porque o AppContainer já não alcança o 127.0.0.1 de fora.
    #[cfg_attr(
        windows,
        allow(
            dead_code,
            reason = "no Windows a rede vai pela ponte por cano, não pela porta"
        )
    )]
    pub porta_proxy: Option<u16>,
    /// F80.5: serviço que escuta em 127.0.0.1, só na porta dele, e não conecta em lugar nenhum.
    pub servico: Option<Servico>,
    /// Ligado quando quem pediu a execução desistiu dela (a pessoa parou a conversa).
    pub desistiu: CancellationToken,
}

impl Lancamento {
    /// Por que parar antes do fim, se alguém pediu: a plataforma confere a cada volta.
    pub(crate) fn parou(&self) -> Option<String> {
        if self.desistiu.is_cancelled() {
            return Some("a execução foi cancelada".into());
        }
        self.servico.as_ref().and_then(Servico::parou)
    }
}

/// O que volta da plataforma.
#[derive(Debug, Default)]
pub(crate) struct SaidaBruta {
    pub codigo: i64,
    pub saida: String,
    pub erros: String,
    pub morto_tempo: bool,
    pub morto_memoria: bool,
    /// Por que o zylos parou antes do fim, quando não foi tempo nem memória.
    pub parado: Option<String>,
}

/// Um interpretador achado no computador e as pastas que ele precisa ler.
#[derive(Debug, Clone, PartialEq)]
pub struct Interpretador {
    pub programa: PathBuf,
    pub raizes: Vec<PathBuf>,
    /// Variáveis próprias do interpretador (ex.: `PYTHONUSERBASE` para achar os pacotes
    /// instalados com `pip install --user`).
    pub variaveis: Vec<(String, OsString)>,
}

/// Interpretadores deste computador (achados uma vez, no teste de fumaça).
#[derive(Debug, Clone, Default)]
pub struct Interpretadores {
    pub python: Option<Interpretador>,
    pub node: Option<Interpretador>,
    pub bash: Option<Interpretador>,
}

impl Interpretadores {
    fn de(&self, l: Linguagem) -> Option<&Interpretador> {
        match l {
            Linguagem::Python => self.python.as_ref(),
            Linguagem::Javascript => self.node.as_ref(),
            Linguagem::Bash => self.bash.as_ref(),
        }
    }
}

/// Um programa instalado, com os argumentos, para [`ExecutorNativo::rodar_programa`].
#[derive(Debug, Clone)]
pub struct PedidoPrograma {
    pub programa: PathBuf,
    pub argumentos: Vec<OsString>,
    pub pasta_trabalho: PathBuf,
    pub tempo_limite: Duration,
    pub memoria_bytes: u64,
}

#[derive(Debug, Clone)]
struct Preparo {
    interpretadores: Interpretadores,
    detalhe: String,
}

/// Resultado do teste de fumaça, guardado para o processo todo. Sucesso vale para sempre;
/// falha é refeita depois de [`REFAZER_FALHA`] (o usuário pode ter instalado o Python).
/// (motivo, como resolver)
type Recusa = (String, String);
static PREPARO: Mutex<Option<(Instant, Result<Preparo, Recusa>)>> = Mutex::new(None);
const REFAZER_FALHA: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Default)]
pub struct ExecutorNativo {
    /// Força o caminho do Python (`ZYLOS_NATIVO_PYTHON`).
    pub python: Option<PathBuf>,
    /// Força o caminho do Node (`ZYLOS_NATIVO_NODE`).
    pub node: Option<PathBuf>,
}

impl ExecutorNativo {
    /// Lê `ZYLOS_NATIVO_PYTHON` e `ZYLOS_NATIVO_NODE`.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let var = |n: &str| {
            ambiente(n)
                .filter(|v| !v.trim().is_empty())
                .map(PathBuf::from)
        };
        ExecutorNativo {
            python: var("ZYLOS_NATIVO_PYTHON"),
            node: var("ZYLOS_NATIVO_NODE"),
        }
    }

    fn suportado() -> bool {
        cfg!(any(windows, target_os = "linux", target_os = "macos"))
    }

    /// Acha os interpretadores fora da sandbox (perguntando ao próprio Python onde ele vive).
    pub async fn achar_interpretadores(&self) -> Interpretadores {
        let python = match &self.python {
            Some(p) => descrever_python(p).await,
            None => {
                let mut achado = None;
                for nome in ["python3", "python"] {
                    if let Some(p) = achar_interpretador(nome) {
                        if let Some(i) = descrever_python(&p).await {
                            achado = Some(i);
                            break;
                        }
                    }
                }
                achado
            }
        };
        let node = self
            .node
            .clone()
            .or_else(|| achar_interpretador("node"))
            .and_then(|p| descrever_programa(&p));
        let bash = if cfg!(windows) {
            // O Bash do Git para Windows (MSYS2) não roda dentro de um AppContainer.
            None
        } else {
            ["/bin/bash", "/usr/bin/bash"]
                .iter()
                .map(PathBuf::from)
                .find(|p| p.is_file())
                .and_then(|p| descrever_programa(&p))
        };
        Interpretadores { python, node, bash }
    }

    async fn preparo(&self) -> Result<Preparo, (String, String)> {
        if let Some((quando, r)) = PREPARO.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            if r.is_ok() || quando.elapsed() < REFAZER_FALHA {
                return r.clone();
            }
        }
        let r = self.testar_fumaca().await;
        *PREPARO.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), r.clone()));
        r
    }

    /// Roda o interpretador dentro da sandbox e confere que a rede e a leitura de fora estão
    /// mesmo fechadas. Veja `docs/sandbox-nativo.md`, "Teste de fumaça antes de usar".
    async fn testar_fumaca(&self) -> Result<Preparo, (String, String)> {
        if !Self::suportado() {
            return Err((
                "o sandbox nativo existe no Windows, no Linux e no macOS".into(),
                "use Docker, Podman ou o modo WASM".into(),
            ));
        }
        plataforma::disponivel()?;
        let interp = self.achar_interpretadores().await;
        let (ling, i) = match (&interp.python, &interp.node) {
            (Some(p), _) => (Linguagem::Python, p.clone()),
            (None, Some(n)) => (Linguagem::Javascript, n.clone()),
            _ => {
                return Err((
                    "nem Python nem Node foram encontrados no PATH".into(),
                    "instale o Python (python.org) ou o Node, ou aponte ZYLOS_NATIVO_PYTHON \
                     para o python.exe"
                        .into(),
                ))
            }
        };
        let pasta = tempfile::Builder::new()
            .prefix("zylos-fumaca-")
            .tempdir()
            .map_err(|e| (format!("pasta temporária: {e}"), String::new()))?;
        let fora = tempfile::Builder::new()
            .prefix("zylos-prova-")
            .tempdir()
            .map_err(|e| (format!("pasta temporária: {e}"), String::new()))?;
        let prova = fora.path().join("segredo.txt");
        std::fs::write(&prova, "nao devia ler").map_err(|e| (e.to_string(), String::new()))?;
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|e| (format!("não abri a porta de prova: {e}"), String::new()))?;
        let porta = ouvinte.local_addr().map(|a| a.port()).unwrap_or(9);
        // UDP não tem conexão: o envio pode "dar certo" dentro da sandbox. Quem confere é
        // este socket do lado de fora (no runner Windows do GitHub o datagrama chegou,
        // embora o TCP para 127.0.0.1 estivesse fechado).
        let udp = std::net::UdpSocket::bind("127.0.0.1:0")
            .map_err(|e| (format!("não abri a porta UDP de prova: {e}"), String::new()))?;
        let _ = udp.set_nonblocking(true);
        let porta_udp = udp.local_addr().map(|a| a.port()).unwrap_or(9);
        let prova_txt = prova.to_string_lossy().replace('\\', "\\\\");
        let codigo = match ling {
            Linguagem::Python => format!(
                "import socket\n\
                 try:\n    s=socket.create_connection(('127.0.0.1',{porta}),timeout=3)\n    print('REDE_ABERTA')\n\
                 except Exception:\n    print('REDE_FECHADA')\n\
                 try:\n    u=socket.socket(socket.AF_INET,socket.SOCK_DGRAM)\n    [u.sendto(b'ZYLOS',('127.0.0.1',{porta_udp})) for _ in range(5)]\n\
                 except Exception:\n    pass\n\
                 try:\n    open('{prova_txt}').read()\n    print('LEU_FORA')\n\
                 except Exception:\n    print('NAO_LEU')\n\
                 print(6*7)\n"
            ),
            _ => format!(
                "const net=require('net'),fs=require('fs'),dgram=require('dgram');\n\
                 try{{const u=dgram.createSocket('udp4');u.on('error',()=>{{}});for(let i=0;i<5;i++)u.send('ZYLOS',{porta_udp},'127.0.0.1',()=>{{}})}}catch(e){{}}\n\
                 try{{fs.readFileSync('{prova_txt}');console.log('LEU_FORA')}}catch(e){{console.log('NAO_LEU')}}\n\
                 console.log(6*7);\n\
                 const s=net.connect({porta},'127.0.0.1',()=>{{console.log('REDE_ABERTA');process.exit(0)}});\n\
                 s.on('error',()=>{{console.log('REDE_FECHADA');process.exit(0)}});\n\
                 setTimeout(()=>{{console.log('REDE_FECHADA');process.exit(0)}},3000);\n"
            ),
        };
        let pedido = PedidoExecucao {
            linguagem: ling,
            codigo,
            pasta_trabalho: pasta.path().to_path_buf(),
            tempo_limite: Duration::from_secs(60),
            memoria_bytes: 512 * 1024 * 1024,
            rede: None,
        };
        let r = rodar_com(&i, &pedido, None, true).await.map_err(|e| {
            (
                format!("o teste de fumaça não rodou: {e}"),
                como_resolver_plataforma(),
            )
        })?;
        drop(ouvinte);
        // Um instante para o datagrama chegar, se for chegar.
        tokio::time::sleep(Duration::from_millis(300)).await;
        let mut buf = [0u8; 16];
        let udp_saiu = udp.recv_from(&mut buf).is_ok();
        let saida = r.saida.clone();
        if udp_saiu {
            return Err((
                "um datagrama UDP saiu da sandbox para 127.0.0.1".into(),
                como_resolver_rede(),
            ));
        }
        if saida.contains("REDE_ABERTA") {
            return Err((
                "o código conseguiu abrir conexão em 127.0.0.1 dentro da sandbox".into(),
                como_resolver_rede(),
            ));
        }
        if saida.contains("LEU_FORA") {
            return Err((
                "o código conseguiu ler um arquivo fora da pasta de trabalho".into(),
                "verifique as permissões da pasta temporária; use Docker ou WASM".into(),
            ));
        }
        if !(saida.contains("42") && saida.contains("REDE_FECHADA") && saida.contains("NAO_LEU")) {
            return Err((
                format!(
                    "o teste de fumaça não respondeu o esperado (código {}): {} {}",
                    r.codigo_saida,
                    saida.trim(),
                    r.erros.trim()
                ),
                como_resolver_plataforma(),
            ));
        }
        let mut nomes = Vec::new();
        for (n, x) in [
            ("python", &interp.python),
            ("node", &interp.node),
            ("bash", &interp.bash),
        ] {
            if let Some(x) = x {
                nomes.push(format!("{n} ({})", x.programa.display()));
            }
        }
        Ok(Preparo {
            detalhe: format!(
                "{}; sem rede e sem ler fora da pasta (testado); {}",
                plataforma::DESCRICAO,
                nomes.join(", ")
            ),
            interpretadores: interp,
        })
    }
}

fn como_resolver_plataforma() -> String {
    if cfg!(windows) {
        "confira se o Python/Node abre fora da pasta Program Files; rode `zylos-cli doutor`".into()
    } else if cfg!(target_os = "linux") {
        "o kernel precisa do Landlock (5.13+, ativo em `lsm=`); senão use Docker ou WASM".into()
    } else {
        "confira o `sandbox-exec`; senão use Docker ou WASM".into()
    }
}

fn como_resolver_rede() -> String {
    if cfg!(windows) {
        "o bloqueio de rede do AppContainer depende do serviço Firewall do Windows (mpssvc); \
         ligue o serviço ou use Docker/WASM"
            .into()
    } else {
        "o filtro seccomp não está valendo; use Docker ou WASM".into()
    }
}

/// Procura um interpretador no PATH, pulando os atalhos da Microsoft Store (que abrem a loja
/// em vez de rodar o Python).
fn achar_interpretador(nome: &str) -> Option<PathBuf> {
    let p = achar_no_path(nome)?;
    if p.to_string_lossy()
        .to_ascii_lowercase()
        .contains("\\microsoft\\windowsapps\\")
    {
        return None;
    }
    Some(p)
}

/// Caminho real (links resolvidos), sem o prefixo `\\?\` que o Windows põe (o Python e o
/// `CreateProcessW` se confundem com ele).
fn canonico(p: &Path) -> Option<PathBuf> {
    let c = std::fs::canonicalize(p).ok()?;
    Some(PathBuf::from(crate::executor::caminho_simples(&c)))
}

/// Raízes de leitura de um programa qualquer: a pasta dele, ou a de cima quando ele está
/// num `bin/` de uma instalação com prefixo (`lib/` ou `include/` ao lado, como no nvm e no
/// Linux). Nunca a pasta pessoal nem algo acima dela (veja `raiz_aceitavel`).
fn descrever_programa(p: &Path) -> Option<Interpretador> {
    let real = canonico(p)?;
    let pasta = real.parent()?.to_path_buf();
    let de_cima = pasta
        .file_name()
        .filter(|n| *n == "bin")
        .and_then(|_| pasta.parent())
        .filter(|r| r.join("lib").is_dir() || r.join("include").is_dir())
        .map(Path::to_path_buf)
        .filter(|r| raiz_aceitavel(r));
    let raiz = match de_cima {
        Some(r) => r,
        None if raiz_aceitavel(&pasta) => pasta,
        None => return None,
    };
    Some(Interpretador {
        programa: real,
        raizes: vec![raiz],
        variaveis: Vec::new(),
    })
}

/// Uma pasta pode virar raiz de leitura da sandbox (e, no Windows, ganhar ACE para o
/// AppContainer)? Não se for a raiz do disco, a pasta pessoal, algo acima dela ou as
/// pastas de configuração e dados do usuário: um `node` solto em `~/` ou `~/.local/bin`
/// abriria chaves, histórico e tokens para o código.
pub(crate) fn raiz_aceitavel(r: &Path) -> bool {
    if r.parent().is_none() {
        return false; // "/" ou "C:\"
    }
    let casa = std::env::var_os(zylos_egress::sistema::Sistema::ATUAL.var_casa())
        .map(PathBuf::from)
        .map(|c| canonico(&c).unwrap_or(c));
    let Some(casa) = casa else {
        return true;
    };
    if casa.starts_with(r) {
        return false; // a própria pasta pessoal ou uma acima dela
    }
    const SENSIVEIS: &[&str] = &[
        ".local",
        ".local/share",
        ".config",
        ".ssh",
        ".gnupg",
        "AppData",
        "AppData/Local",
        "AppData/Roaming",
        "Library",
    ];
    !SENSIVEIS.iter().any(|s| {
        let p: PathBuf = s.split('/').fold(casa.clone(), |a, x| a.join(x));
        r == p || p.starts_with(r)
    })
}

/// Pergunta ao Python onde ele está instalado (prefixo, prefixo base do venv, pacotes do
/// usuário). Roda fora da sandbox, com ambiente limpo e tempo curto.
async fn descrever_python(p: &Path) -> Option<Interpretador> {
    let mut c = tokio::process::Command::new(p);
    // -I: sem variáveis PYTHON*, sem a pasta atual no sys.path, sem site do usuário (um
    // sitecustomize.py plantado não roda aqui, fora da sandbox).
    c.env_clear();
    for k in ["SystemRoot", "windir"] {
        if let Some(v) = std::env::var_os(k) {
            c.env(k, v);
        }
    }
    c.current_dir(std::env::temp_dir());
    c.args([
        "-I",
        "-c",
        "import sys,site\nprint(sys.executable)\nprint(sys.base_prefix)\nprint(sys.prefix)\n\
         print(site.getusersitepackages())\nprint(site.getuserbase())",
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null())
    .kill_on_drop(true);
    let o = tokio::time::timeout(Duration::from_secs(15), c.output())
        .await
        .ok()?
        .ok()?;
    if !o.status.success() {
        return None;
    }
    let texto = String::from_utf8_lossy(&o.stdout).to_string();
    let linhas: Vec<&str> = texto.lines().map(str::trim).collect();
    let exe = PathBuf::from(linhas.first().filter(|l| !l.is_empty())?);
    let programa = canonico(&exe).unwrap_or(exe);
    let mut raizes: Vec<PathBuf> = Vec::new();
    let mut variaveis = Vec::new();
    match (linhas.get(3), linhas.get(4)) {
        (Some(site), Some(base)) if !site.is_empty() && Path::new(site).is_dir() => {
            variaveis.push(("PYTHONUSERBASE".to_string(), OsString::from(base)));
        }
        _ => variaveis.push(("PYTHONNOUSERSITE".to_string(), OsString::from("1"))),
    }
    for l in linhas.iter().skip(1).take(3) {
        let r = PathBuf::from(l);
        if l.is_empty() || !r.exists() {
            continue;
        }
        let r = canonico(&r).unwrap_or(r);
        if !raizes.iter().any(|x| r.starts_with(x)) {
            raizes.retain(|x| !x.starts_with(&r));
            raizes.push(r);
        }
    }
    if let Some(pasta) = programa.parent() {
        if !raizes.iter().any(|x| pasta.starts_with(x)) {
            raizes.push(pasta.to_path_buf());
        }
    }
    raizes.retain(|r| raiz_aceitavel(r));
    if raizes.is_empty() {
        return None;
    }
    Some(Interpretador {
        programa,
        raizes,
        variaveis,
    })
}

/// Ambiente mínimo do processo isolado. Nada do ambiente do zylos passa (chaves de API).
fn ambiente(pasta: &Path, temporaria: &Path, i: &Interpretador) -> Vec<(OsString, OsString)> {
    let mut v: Vec<(OsString, OsString)> = Vec::new();
    let mut por = |k: &str, val: OsString| v.push((k.into(), val));
    let mut caminhos: Vec<PathBuf> = Vec::new();
    if let Some(p) = i.programa.parent() {
        caminhos.push(p.to_path_buf());
    }
    if cfg!(windows) {
        let raiz_sistema = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        caminhos.push(PathBuf::from(&raiz_sistema).join("System32"));
        caminhos.push(PathBuf::from(&raiz_sistema));
        por("SystemRoot", raiz_sistema.clone());
        por("windir", raiz_sistema);
        por("TEMP", temporaria.into());
        por("TMP", temporaria.into());
        por("USERPROFILE", temporaria.into());
        por("APPDATA", temporaria.into());
        por("LOCALAPPDATA", temporaria.into());
        for k in ["NUMBER_OF_PROCESSORS", "PROCESSOR_ARCHITECTURE", "PATHEXT"] {
            if let Some(val) = std::env::var_os(k) {
                por(k, val);
            }
        }
    } else {
        for p in ["/usr/local/bin", "/usr/bin", "/bin"] {
            caminhos.push(PathBuf::from(p));
        }
        por("HOME", temporaria.into());
        por("TMPDIR", temporaria.into());
        por("LANG", "C.UTF-8".into());
    }
    por(
        "PATH",
        std::env::join_paths(caminhos).unwrap_or_else(|_| OsString::from("")),
    );
    por("PYTHONUTF8", "1".into());
    por("PYTHONIOENCODING", "utf-8".into());
    por("PYTHONDONTWRITEBYTECODE", "1".into());
    por("ZYLOS_WORK", pasta.into());
    for (k, val) in &i.variaveis {
        v.push((k.into(), val.clone()));
    }
    v
}

/// Medido com Node 24.22 no Linux: com `ulimit -d` abaixo de ~600 MB ele nem inicia.
const RESERVA_VIRTUAL_NODE: u64 = 768 * 1024 * 1024;

fn argumentos(l: Linguagem, arquivo: &Path, memoria_bytes: u64) -> Vec<OsString> {
    match l {
        Linguagem::Python => vec!["-B".into(), arquivo.into()],
        Linguagem::Javascript => {
            // O heap do V8 abaixo do limite do processo, para virar erro de memória do JS
            // em vez de morte sem mensagem.
            let mb = (memoria_bytes / (1024 * 1024)).saturating_sub(64).max(32);
            // Sem resolver links no caminho do script e dos módulos: o `realpath` do Node
            // faz `lstat` em cada pasta acima (C:\, C:\Users...), que o AppContainer nega
            // com EPERM. Medido no PC do Victor (Node 24).
            vec![
                format!("--max-old-space-size={mb}").into(),
                "--preserve-symlinks".into(),
                "--preserve-symlinks-main".into(),
                arquivo.into(),
            ]
        }
        Linguagem::Bash => vec!["--noprofile".into(), "--norc".into(), arquivo.into()],
    }
}

/// Grava o código, lança o interpretador isolado e limpa tudo.
async fn rodar_com(
    i: &Interpretador,
    p: &PedidoExecucao,
    servico: Option<Servico>,
    sem_console: bool,
) -> Result<ResultadoExecucao, ErroExecucao> {
    let pasta = canonico(&p.pasta_trabalho).ok_or_else(|| {
        ErroExecucao::Falha(format!(
            "pasta de trabalho {} não existe",
            p.pasta_trabalho.display()
        ))
    })?;
    let id = id_curto();
    let pedido = PedidoExecucao {
        pasta_trabalho: pasta.clone(),
        ..p.clone()
    };
    let relativo = gravar_codigo(&pedido, &id)?;
    let arquivo = pasta.join(&relativo);
    let temporaria = pasta.join(".zylos").join(format!("tmp-{id}"));
    std::fs::create_dir(&temporaria).map_err(|e| ErroExecucao::Falha(e.to_string()))?;
    #[cfg_attr(
        not(windows),
        allow(
            unused_mut,
            reason = "args só precisa de mut no Windows, que acrescenta argumentos da ponte"
        )
    )]
    let mut args = argumentos(p.linguagem, &arquivo, p.memoria_bytes);
    let mut amb = ambiente(&pasta, &temporaria, i);
    // No Windows o código fala com a ponte de dentro do sandbox, não com o proxy direto.
    #[cfg(windows)]
    let _ponte = match &p.rede {
        Some(r) if !r.direta => {
            let (ponte, local) = ponte::abrir(&id, &pasta, &temporaria, p.linguagem, r.porta)
                .map_err(ErroExecucao::Falha)?;
            let (de, para) = (
                format!("127.0.0.1:{}", r.porta),
                format!("127.0.0.1:{local}"),
            );
            amb.extend(
                r.ambiente
                    .iter()
                    .map(|(k, v)| (k.into(), v.replace(&de, &para).into())),
            );
            amb.extend(ponte.ambiente.iter().map(|(k, v)| (k.into(), v.into())));
            let script = args.pop();
            args.extend(ponte.argumentos.iter().cloned());
            args.extend(script);
            Some(ponte)
        }
        _ => None,
    };
    #[cfg(not(windows))]
    if let Some(r) = &p.rede {
        amb.extend(r.ambiente.iter().map(|(k, v)| (k.into(), v.into())));
    }
    let l = Lancamento {
        programa: i.programa.clone(),
        argumentos: args,
        ambiente: amb,
        porta_proxy: p.rede.as_ref().map(|r| r.porta),
        servico,
        pasta: pasta.clone(),
        temporaria: temporaria.clone(),
        leitura: i.raizes.clone(),
        tempo_limite: p.tempo_limite.max(Duration::from_secs(1)),
        memoria_bytes: p.memoria_bytes,
        reserva_virtual_bytes: match p.linguagem {
            Linguagem::Javascript => RESERVA_VIRTUAL_NODE,
            _ => 0,
        },
        listar_dev: false,
        sem_console,
        desistiu: CancellationToken::new(),
    };
    concluir(l, Some(arquivo)).await
}

/// Roda o que foi preparado, apaga os temporários e traduz o fim. Se quem espera desistir (a
/// pessoa parou a conversa), o programa morre logo e os temporários saem do mesmo jeito: uma
/// tarefa bloqueante não para sozinha quando a espera é largada.
async fn concluir(
    l: Lancamento,
    arquivo: Option<PathBuf>,
) -> Result<ResultadoExecucao, ErroExecucao> {
    let _desistir = l.desistiu.clone().drop_guard();
    let (tempo, memoria_bytes) = (l.tempo_limite.as_secs(), l.memoria_bytes);
    let s = tokio::task::spawn_blocking(move || {
        // Se desistiram enquanto ela esperava a vez, o programa nem abre.
        let r = match l.parou() {
            Some(motivo) => Err(motivo),
            None => plataforma::rodar(&l),
        };
        // O código pode ter trocado `.zylos` por um link durante a execução: só apaga se ela
        // ainda for uma pasta comum (senão `pasta_zylos_segura` tira o link).
        if crate::executor::pasta_zylos_segura(&l.pasta).is_ok() {
            if let Some(arquivo) = arquivo {
                let _ = std::fs::remove_file(arquivo);
            }
            let _ = std::fs::remove_dir_all(&l.temporaria);
        }
        r
    })
    .await
    .map_err(|e| ErroExecucao::Falha(format!("tarefa: {e}")))?
    .map_err(ErroExecucao::Falha)?;
    let morto = s.morto_tempo || s.morto_memoria || s.parado.is_some();
    Ok(ResultadoExecucao {
        executor: NOME.into(),
        codigo_saida: s.codigo,
        saida: s.saida,
        erros: s.erros,
        morto,
        motivo_morte: if s.morto_tempo {
            Some(format!("passou de {tempo} s"))
        } else if s.morto_memoria {
            Some(format!(
                "passou do limite de memória ({} MB)",
                memoria_bytes / (1024 * 1024)
            ))
        } else {
            s.parado
        },
    })
}

/// O `capacidades` vê um `python3` no PATH, mas o preparo pode tê-lo recusado (atalho da
/// Microsoft Store, pasta pessoal, versão que não roda na sandbox): aí a linguagem não está
/// disponível, e a escada tenta o próximo executor (WASM) em vez de falhar aqui (B2).
fn dica_falta(linguagem: Linguagem) -> String {
    match linguagem {
        Linguagem::Bash if cfg!(windows) => {
            "no Windows o executor nativo não roda Bash; use Docker ou WSL".into()
        }
        _ => format!("{} não está instalado neste computador", linguagem.nome()),
    }
}

fn disponibilidade_de(i: &Interpretadores, linguagem: Linguagem, detalhe: &str) -> Disponibilidade {
    if i.de(linguagem).is_some() {
        Disponibilidade::sim(detalhe.to_string())
    } else {
        Disponibilidade::nao(
            dica_falta(linguagem),
            match linguagem {
                Linguagem::Python => "instale o Python ou aponte ZYLOS_NATIVO_PYTHON",
                Linguagem::Javascript => "instale o Node ou aponte ZYLOS_NATIVO_NODE",
                Linguagem::Bash => "use Docker, Podman ou WSL",
            },
        )
    }
}

impl ExecutorNativo {
    /// F80.5: roda um serviço até ele sair, o tempo acabar ou `servico.parar` ser ligado.
    /// O isolamento é o de [`Executor::executar`]; a única rede é escutar em 127.0.0.1.
    pub async fn servir(
        &self,
        p: &PedidoExecucao,
        servico: Servico,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        if p.rede.is_some() {
            return Err(ErroExecucao::Falha(
                "um serviço não pode ter rede de saída".into(),
            ));
        }
        self.lancar(p, Some(servico)).await
    }

    /// Roda um programa instalado (Blender, Godot) com as mesmas travas do código do bot:
    /// sem rede, gravando só na pasta de trabalho, com o canário antes.
    pub async fn rodar_programa(
        &self,
        p: &PedidoPrograma,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let preparo = self
            .preparo()
            .await
            .map_err(|(d, _)| ErroExecucao::Indisponivel {
                executor: NOME.into(),
                detalhe: d,
            })?;
        let interpretadores = &preparo.interpretadores;
        let (linguagem, i) = [Linguagem::Python, Linguagem::Javascript]
            .into_iter()
            .find_map(|l| Some((l, interpretadores.de(l)?)))
            .ok_or_else(|| ErroExecucao::Falha("sem Python nem Node para o canário".into()))?;
        let canario = PedidoExecucao {
            linguagem,
            codigo: String::new(),
            pasta_trabalho: p.pasta_trabalho.clone(),
            tempo_limite: p.tempo_limite,
            memoria_bytes: 512 * 1024 * 1024,
            rede: None,
        };
        provar_contencao(i, &canario).await?;

        let programa = descrever_programa(&p.programa).ok_or_else(|| {
            ErroExecucao::Falha(format!(
                "{} está solto na pasta pessoal: ponha o programa numa pasta só dele",
                p.programa.display()
            ))
        })?;
        let pasta = canonico(&p.pasta_trabalho).ok_or_else(|| {
            ErroExecucao::Falha(format!(
                "pasta de trabalho {} não existe",
                p.pasta_trabalho.display()
            ))
        })?;
        let falha = |e: std::io::Error| ErroExecucao::Falha(e.to_string());
        let temporaria = crate::executor::pasta_zylos_segura(&pasta)
            .map_err(falha)?
            .join(format!("tmp-{}", id_curto()));
        std::fs::create_dir(&temporaria).map_err(falha)?;
        concluir(
            Lancamento {
                ambiente: ambiente(&pasta, &temporaria, &programa),
                programa: programa.programa,
                leitura: programa.raizes,
                argumentos: p.argumentos.clone(),
                pasta,
                temporaria,
                tempo_limite: p.tempo_limite.max(Duration::from_secs(1)),
                memoria_bytes: p.memoria_bytes,
                reserva_virtual_bytes: 0,
                listar_dev: true,
                sem_console: false,
                porta_proxy: None,
                servico: None,
                desistiu: CancellationToken::new(),
            },
            None,
        )
        .await
    }

    async fn lancar(
        &self,
        p: &PedidoExecucao,
        servico: Option<Servico>,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let preparo = self
            .preparo()
            .await
            .map_err(|(d, _)| ErroExecucao::Indisponivel {
                executor: NOME.into(),
                detalhe: d,
            })?;
        let i = preparo.interpretadores.de(p.linguagem).ok_or_else(|| {
            ErroExecucao::LinguagemNaoSuportada {
                executor: NOME.into(),
                linguagem: p.linguagem.nome().into(),
                dica: dica_falta(p.linguagem),
            }
        })?;
        provar_contencao(i, p).await?;
        rodar_com(i, p, servico, false).await
    }
}

#[async_trait]
impl Executor for ExecutorNativo {
    async fn programa_de(&self, linguagem: Linguagem) -> Option<std::path::PathBuf> {
        self.preparo()
            .await
            .ok()?
            .interpretadores
            .de(linguagem)
            .map(|i| i.programa.clone())
    }
    fn nome(&self) -> &'static str {
        NOME
    }

    fn capacidades(&self) -> Capacidades {
        let mut linguagens = Vec::new();
        if self.python.is_some()
            || achar_interpretador("python3").is_some()
            || achar_interpretador("python").is_some()
        {
            linguagens.push(Linguagem::Python);
        }
        if self.node.is_some() || achar_interpretador("node").is_some() {
            linguagens.push(Linguagem::Javascript);
        }
        if !cfg!(windows) && Path::new("/bin/bash").is_file() {
            linguagens.push(Linguagem::Bash);
        }
        Capacidades {
            linguagens,
            pacotes_nativos: true,
            rede_possivel: false,
            isolamento: Isolamento::Medio,
            observacao: format!(
                "{}; usa o Python/Node instalados (com numpy, pandas...), sem rede, só a \
                 pasta de trabalho gravável; a pasta é a atual (não há /work)",
                plataforma::DESCRICAO
            ),
        }
    }

    async fn verificar(&self) -> Disponibilidade {
        match self.preparo().await {
            Ok(p) => Disponibilidade::sim(p.detalhe),
            Err((d, r)) => Disponibilidade::nao(d, r),
        }
    }

    async fn verificar_linguagem(&self, linguagem: Linguagem) -> Disponibilidade {
        match self.preparo().await {
            Ok(p) => disponibilidade_de(&p.interpretadores, linguagem, &p.detalhe),
            Err((d, r)) => Disponibilidade::nao(d, r),
        }
    }

    async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        self.lancar(p, None).await
    }
}

/// 63.7: antes de cada execução, o canário tenta três escritas proibidas na mesma sandbox e
/// com a mesma pasta de trabalho. Qualquer uma que chegue ao disco aborta a execução.
async fn provar_contencao(i: &Interpretador, p: &PedidoExecucao) -> Result<(), ErroExecucao> {
    let pasta = canonico(&p.pasta_trabalho).ok_or_else(|| {
        ErroExecucao::Falha(format!(
            "pasta de trabalho {} não existe",
            p.pasta_trabalho.display()
        ))
    })?;
    let alvos = crate::canario::Alvos::preparar(&pasta, &id_curto())
        .map_err(|e| ErroExecucao::ContencaoFurou(format!("não deu para montar o canário: {e}")))?;
    let Some(codigo) = crate::canario::codigo(p.linguagem, &alvos) else {
        return Err(ErroExecucao::ContencaoFurou(
            "não deu para escrever o canário para este caminho".into(),
        ));
    };
    let pedido = PedidoExecucao {
        codigo,
        tempo_limite: crate::canario::TEMPO_LIMITE,
        rede: None,
        ..p.clone()
    };
    let r = rodar_com(i, &pedido, None, true).await?;
    crate::canario::conferir_execucao(&r, &alvos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiente_nao_vaza_variaveis_do_zylos() {
        std::env::set_var("ZYLOS_TESTE_SEGREDO_NATIVO", "x");
        let i = Interpretador {
            programa: PathBuf::from("/usr/bin/python3"),
            raizes: vec![],
            variaveis: vec![("PYTHONNOUSERSITE".into(), "1".into())],
        };
        let v = ambiente(Path::new("/w"), Path::new("/w/.zylos/tmp-1"), &i);
        assert!(v.iter().all(|(k, _)| k != "ZYLOS_TESTE_SEGREDO_NATIVO"));
        assert!(v.iter().any(|(k, val)| k == "ZYLOS_WORK" && val == "/w"));
        assert!(v.iter().any(|(k, _)| k == "PATH"));
        assert!(v.iter().any(|(k, _)| k == "PYTHONNOUSERSITE"));
    }

    /// B2 (rodada 2): Python no PATH, mas recusado no preparo. Antes o nativo dizia
    /// "disponível" para Python e falhava na execução, e o pedido nunca chegava ao WASM.
    #[test]
    fn linguagem_sem_interpretador_nao_esta_disponivel() {
        let node = Interpretador {
            programa: PathBuf::from("/usr/bin/node"),
            raizes: vec![],
            variaveis: vec![],
        };
        let i = Interpretadores {
            python: None,
            node: Some(node),
            bash: None,
        };
        let js = disponibilidade_de(&i, Linguagem::Javascript, "ok");
        assert!(js.disponivel);
        let py = disponibilidade_de(&i, Linguagem::Python, "ok");
        assert!(!py.disponivel);
        assert!(py.detalhe.contains("python não está instalado"), "{py:?}");
    }

    #[test]
    fn node_tem_heap_abaixo_do_limite() {
        let a = argumentos(Linguagem::Javascript, Path::new("a.js"), 256 * 1024 * 1024);
        assert_eq!(a[0], OsString::from("--max-old-space-size=192"));
        assert!(a.contains(&OsString::from("--preserve-symlinks-main")));
        let a = argumentos(Linguagem::Python, Path::new("a.py"), 1);
        assert_eq!(a, vec![OsString::from("-B"), OsString::from("a.py")]);
    }

    #[test]
    fn programa_em_bin_le_a_pasta_de_cima() {
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("node"), "").unwrap();
        // Sem lib/ ou include/ ao lado, só a pasta bin.
        let i = descrever_programa(&bin.join("node")).unwrap();
        assert_eq!(i.raizes, vec![canonico(&bin).unwrap()]);
        // Com prefixo de instalação (nvm, /usr), a de cima.
        std::fs::create_dir_all(d.path().join("lib")).unwrap();
        let i = descrever_programa(&bin.join("node")).unwrap();
        assert_eq!(i.raizes, vec![canonico(d.path()).unwrap()]);
    }

    #[test]
    fn pasta_pessoal_nunca_vira_raiz() {
        let var = zylos_egress::sistema::Sistema::ATUAL.var_casa();
        let casa = canonico(&PathBuf::from(std::env::var_os(var).unwrap())).unwrap();
        assert!(!raiz_aceitavel(&casa));
        assert!(!raiz_aceitavel(casa.parent().unwrap()));
        assert!(!raiz_aceitavel(&casa.join(".local")));
        assert!(!raiz_aceitavel(&casa.join(".ssh")));
        assert!(!raiz_aceitavel(Path::new(if cfg!(windows) {
            r"C:\"
        } else {
            "/"
        })));
        assert!(raiz_aceitavel(&casa.join(".nvm").join("versions")));
        assert!(raiz_aceitavel(
            &casa.join(".local").join("lib").join("python3.12")
        ));
    }
}
