//! Sandbox nativo do macOS (F17.12): Seatbelt (`sandbox-exec`) com perfil gerado.
//!
//! Veja `docs/sandbox-nativo.md` (seção macOS). O `sandbox-exec` é marcado como obsoleto
//! pela Apple, mas é o mesmo mecanismo que o Codex e o Gemini CLI usam e continua no
//! sistema. Memória: o macOS não aplica `RLIMIT_DATA`/`RLIMIT_AS`, então o zylos mede a
//! memória física de cada processo do grupo (`phys_footprint`, a mesma do Monitor de
//! Atividade, que conta páginas comprimidas) a cada 15 ms e mata o grupo inteiro quando a
//! soma passa do limite.
#![allow(unsafe_code)]

use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::{Lancamento, SaidaBruta, MAX_ARQUIVO_BYTES};

pub const DESCRICAO: &str = "macOS: Seatbelt (sandbox-exec)";
const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

pub fn disponivel() -> Result<(), (String, String)> {
    if Path::new(SANDBOX_EXEC).is_file() {
        Ok(())
    } else {
        Err((
            format!("{SANDBOX_EXEC} não existe"),
            "use Docker, Podman ou WASM".into(),
        ))
    }
}

fn aspas(p: &Path) -> String {
    let s = p.to_string_lossy();
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Perfil SBPL: nega tudo, lê o sistema e o interpretador, grava só na pasta, sem rede.
pub fn perfil(l: &Lancamento) -> String {
    let mut leitura: Vec<PathBuf> = [
        "/usr",
        "/bin",
        "/sbin",
        "/System",
        "/Library",
        "/private/etc",
        "/etc",
        "/opt",
        "/dev",
        "/private/var/db/dyld",
        "/Applications/Xcode.app",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    leitura.extend(l.leitura.iter().cloned());
    let le: Vec<String> = leitura
        .iter()
        .map(|p| format!("(subpath {})", aspas(p)))
        .collect();
    format!(
        "(version 1)\n\
         (deny default)\n\
         (allow process-fork)\n\
         (allow process-exec)\n\
         (allow signal (target same-sandbox))\n\
         (allow sysctl-read)\n\
         (allow file-read-metadata)\n\
         (allow file-read* (literal \"/\") {le} (subpath {pasta}))\n\
         (allow file-write* (subpath {pasta}) (subpath {tmp}) (literal \"/dev/null\"))\n\
         (allow file-ioctl (literal \"/dev/null\"))\n\
         (deny network*)\n",
        le = le.join(" "),
        pasta = aspas(&l.pasta),
        tmp = aspas(&l.temporaria),
    )
}

// libproc (parte da libSystem): não estão no crate `libc`.
extern "C" {
    fn proc_listpgrppids(
        pgrpid: libc::pid_t,
        buffer: *mut libc::c_void,
        buffersize: libc::c_int,
    ) -> libc::c_int;
    fn proc_pid_rusage(
        pid: libc::c_int,
        flavor: libc::c_int,
        buffer: *mut libc::c_void,
    ) -> libc::c_int;
}

/// `phys_footprint` de um processo, em bytes (0 se ele já saiu).
fn memoria_do_processo(pid: libc::pid_t) -> u64 {
    // RUSAGE_INFO_V0: uuid (16 bytes) e depois u64: user, system, pkg_idle_wkups,
    // interrupt_wkups, pageins, wired_size, resident_size, phys_footprint, ...
    // O buffer sobra de propósito; phys_footprint fica no u64 de índice 9.
    let mut buf = [0u64; 32];
    // SAFETY: o buffer é maior que rusage_info_v0 e fica vivo durante a chamada.
    let r = unsafe { proc_pid_rusage(pid, 0, buf.as_mut_ptr().cast()) };
    if r == 0 {
        buf[9]
    } else {
        0
    }
}

/// Soma a memória de todos os processos do grupo (o líder sempre entra).
fn memoria_do_grupo(pgid: libc::pid_t) -> u64 {
    let mut pids: [libc::pid_t; 512] = [0; 512];
    let tam = std::mem::size_of_val(&pids) as libc::c_int;
    // SAFETY: o buffer tem `tam` bytes; ele começa zerado, então pids vazios ficam em 0.
    let _ = unsafe { proc_listpgrppids(pgid, pids.as_mut_ptr().cast(), tam) };
    let mut total = memoria_do_processo(pgid);
    for &p in pids.iter().filter(|&&p| p > 0 && p != pgid) {
        total = total.saturating_add(memoria_do_processo(p));
    }
    total
}

fn ler_em_thread<R: Read + Send + 'static>(mut r: R) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut v = Vec::new();
        let mut buf = [0u8; 8192];
        const MAX: usize = 256 * 1024;
        while let Ok(n) = r.read(&mut buf) {
            if n == 0 {
                break;
            }
            if v.len() < MAX {
                let cabe = (MAX - v.len()).min(n);
                v.extend_from_slice(&buf[..cabe]);
            }
        }
        v
    })
}

pub(crate) fn rodar(l: &Lancamento) -> Result<SaidaBruta, String> {
    let mut c = Command::new(SANDBOX_EXEC);
    c.arg("-p")
        .arg(perfil(l))
        .arg(&l.programa)
        .args(&l.argumentos)
        .env_clear()
        .envs(l.ambiente.iter().map(|(k, v)| (k, v)))
        .current_dir(&l.pasta)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: só chamadas de sistema diretas entre fork e exec.
    unsafe {
        c.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            let lim = |r, v: u64| {
                let x = libc::rlimit {
                    rlim_cur: v as libc::rlim_t,
                    rlim_max: v as libc::rlim_t,
                };
                libc::setrlimit(r, &x)
            };
            lim(libc::RLIMIT_FSIZE, MAX_ARQUIVO_BYTES);
            lim(libc::RLIMIT_CORE, 0);
            lim(libc::RLIMIT_NPROC, u64::from(super::MAX_PROCESSOS) * 8);
            Ok(())
        });
    }
    let mut filho = c.spawn().map_err(|e| format!("sandbox-exec: {e}"))?;
    let pid = filho.id() as i32;
    let le_saida = ler_em_thread(filho.stdout.take().ok_or("sem stdout")?);
    let le_erros = ler_em_thread(filho.stderr.take().ok_or("sem stderr")?);
    let fim = Instant::now() + l.tempo_limite;
    let mut morto_tempo = false;
    let mut morto_memoria = false;
    loop {
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let r = unsafe {
            libc::waitid(
                libc::P_PID,
                pid as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if r == 0 && unsafe { info.si_pid() } == pid {
            break;
        }
        if Instant::now() >= fim {
            morto_tempo = true;
            break;
        }
        if memoria_do_grupo(pid) > l.memoria_bytes {
            morto_memoria = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    unsafe { libc::killpg(pid, libc::SIGKILL) };
    let status = filho.wait().map_err(|e| e.to_string())?;
    let saida = le_saida.join().unwrap_or_default();
    let erros = le_erros.join().unwrap_or_default();
    let codigo = match (status.code(), status.signal()) {
        (Some(c), _) => i64::from(c),
        (None, Some(s)) => 128 + i64::from(s),
        _ => -1,
    };
    Ok(SaidaBruta {
        codigo: if morto_tempo || morto_memoria {
            137
        } else {
            codigo
        },
        saida,
        erros,
        morto_tempo,
        morto_memoria,
    })
}
