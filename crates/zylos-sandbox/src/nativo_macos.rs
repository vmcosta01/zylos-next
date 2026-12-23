//! Sandbox nativo do macOS (F17.12): Seatbelt (`sandbox-exec`) com perfil gerado.
//!
//! Veja `docs/sandbox-nativo.md` (seção macOS). O `sandbox-exec` é marcado como obsoleto
//! pela Apple, mas é o mesmo mecanismo que o Codex e o Gemini CLI usam e continua no
//! sistema. Memória: o macOS não aplica `RLIMIT_DATA`/`RLIMIT_AS`, então o zylos mede a
//! memória física de cada processo acompanhado (`phys_footprint`, a mesma do Monitor de
//! Atividade, que conta páginas comprimidas) a cada 15 ms e mata todos quando a soma passa
//! do limite. Como o Seatbelt não impede `setsid`, os processos são acompanhados pelo grupo
//! e pela árvore de descendentes, não só pelo grupo.
#![allow(unsafe_code, reason = "Seatbelt e medição de memória exigem FFI")]

use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::saida::{ler_ate_o_fim_com, AoVivo, MAX_GUARDADA};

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
         (allow file-read* (literal \"/dev/null\") (literal \"/dev/zero\") \
         (literal \"/dev/urandom\") (literal \"/dev/random\") (literal \"/dev/dtracehelper\"))\n\
         (allow file-write* (subpath {pasta}) (subpath {tmp}) (literal \"/dev/null\"))\n\
         (allow file-ioctl (literal \"/dev/null\"))\n\
         (deny network*)\n{rede}",
        // F56.12: só o proxy de saída, por TCP em 127.0.0.1 (a regra posterior vale).
        // F80.5: o serviço só escuta, e só em 127.0.0.1.
        rede = match (&l.servico, l.porta_proxy) {
            (Some(s), _) => format!(
                "(allow network-bind network-inbound (local ip \"localhost:{}\"))\n",
                s.porta
            ),
            (None, Some(p)) => format!("(allow network-outbound (remote ip \"localhost:{p}\"))\n"),
            (None, None) => String::new(),
        },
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
    fn proc_listchildpids(
        ppid: libc::pid_t,
        buffer: *mut libc::c_void,
        buffersize: libc::c_int,
    ) -> libc::c_int;
}

/// Lê uma lista de pids da libproc num buffer zerado (o valor de retorno muda entre
/// versões, bytes ou quantidade; os pids vazios ficam em 0).
fn listar(f: impl Fn(*mut libc::c_void, libc::c_int) -> libc::c_int) -> Vec<libc::pid_t> {
    let mut pids: [libc::pid_t; 512] = [0; 512];
    let tam = std::mem::size_of_val(&pids) as libc::c_int;
    let _ = f(pids.as_mut_ptr().cast(), tam);
    pids.into_iter().filter(|&p| p > 0).collect()
}

/// Acrescenta a `vistos` os processos do grupo e os descendentes de quem já está lá.
///
/// O Seatbelt não impede `setsid`/`setpgid`: um filho pode sair do grupo e escapar do
/// `killpg`. Por isso o zylos guarda todo descendente que já viu (a cada 15 ms) e mata
/// cada um no fim, além do grupo.
fn acompanhar(lider: libc::pid_t, vistos: &mut Vec<libc::pid_t>) {
    // SAFETY (nas duas chamadas): `listar` passa um buffer válido do tamanho informado.
    for p in listar(|b, t| unsafe { proc_listpgrppids(lider, b, t) }) {
        if !vistos.contains(&p) {
            vistos.push(p);
        }
    }
    let mut i = 0;
    while i < vistos.len() && vistos.len() < 4096 {
        let pai = vistos[i];
        // SAFETY: `listar` passa um buffer de 512 pids válido e o tamanho dele em bytes; a API não escreve além disso.
        for p in listar(|b, t| unsafe { proc_listchildpids(pai, b, t) }) {
            if !vistos.contains(&p) {
                vistos.push(p);
            }
        }
        i += 1;
    }
}

/// Quantos processos do usuário existem agora (o RLIMIT_NPROC do macOS é por usuário).
fn processos_do_usuario() -> Option<u64> {
    // SAFETY: `getuid` não recebe ponteiro e não falha.
    let uid = unsafe { libc::getuid() };
    let o = Command::new("/bin/ps")
        .args(["-U", &uid.to_string(), "-o", "pid="])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !o.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&o.stdout).lines().count() as u64)
}

/// Espera a thread de leitura por até `prazo`. Um processo que escapou e segura o tubo
/// não pode travar o zylos para sempre: passado o prazo, a saída fica vazia.
fn juntar(h: std::thread::JoinHandle<String>, prazo: Duration) -> String {
    let fim = Instant::now() + prazo;
    while !h.is_finished() && Instant::now() < fim {
        std::thread::sleep(Duration::from_millis(10));
    }
    if h.is_finished() {
        h.join().unwrap_or_default()
    } else {
        String::new()
    }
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

/// Soma a memória de todos os processos acompanhados.
fn memoria_de(pids: &[libc::pid_t]) -> u64 {
    pids.iter()
        .fold(0u64, |t, &p| t.saturating_add(memoria_do_processo(p)))
}

fn ler_em_thread<R: Read + Send + 'static>(
    r: R,
    ao_vivo: Option<AoVivo>,
) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || ler_ate_o_fim_com(r, MAX_GUARDADA, ao_vivo))
}

pub(crate) fn rodar(l: &Lancamento) -> Result<SaidaBruta, String> {
    let nproc = processos_do_usuario()
        .map(|n| n + u64::from(super::MAX_PROCESSOS))
        .unwrap_or(u64::from(super::MAX_PROCESSOS) * 8);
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
        c.pre_exec(move || {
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
            lim(libc::RLIMIT_NPROC, nproc);
            Ok(())
        });
    }
    let mut filho = c.spawn().map_err(|e| format!("sandbox-exec: {e}"))?;
    let pid = filho.id() as i32;
    let ao_vivo = l.servico.as_ref().map(|s| s.ao_vivo.clone());
    let le_saida = ler_em_thread(filho.stdout.take().ok_or("sem stdout")?, ao_vivo.clone());
    let le_erros = ler_em_thread(filho.stderr.take().ok_or("sem stderr")?, ao_vivo);
    let fim = Instant::now() + l.tempo_limite;
    let mut morto_tempo = false;
    let mut morto_memoria = false;
    let mut parado = None;
    let mut vistos: Vec<libc::pid_t> = vec![pid];
    loop {
        acompanhar(pid, &mut vistos);
        // SAFETY: `siginfo_t` é uma struct C em que zero é válido; `waitid` a preenche antes de qualquer leitura.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        // SAFETY: `info` está na pilha durante a chamada; `WNOWAIT` não colhe o processo.
        let r = unsafe {
            libc::waitid(
                libc::P_PID,
                pid as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        // SAFETY: `waitid` devolveu 0, então o kernel preencheu `info` e `si_pid()` lê um campo válido.
        if r == 0 && unsafe { info.si_pid() } == pid {
            break;
        }
        parado = l.servico.as_ref().and_then(|s| s.parou());
        if parado.is_some() {
            break;
        }
        if Instant::now() >= fim {
            morto_tempo = true;
            break;
        }
        if memoria_de(&vistos) > l.memoria_bytes {
            morto_memoria = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    // O líder ainda não foi colhido: o pid dele e do grupo seguem reservados.
    acompanhar(pid, &mut vistos);
    // SAFETY: `killpg` só recebe um número; o `setsid` do `pre_exec` fez do pid o líder do grupo criado pela sandbox.
    unsafe { libc::killpg(pid, libc::SIGKILL) };
    for &p in vistos.iter().filter(|&&p| p != pid) {
        // SAFETY: `kill` só recebe números; os pids em `vistos` foram coletados da árvore do processo da sandbox.
        unsafe { libc::kill(p, libc::SIGKILL) };
    }
    let status = filho.wait().map_err(|e| e.to_string())?;
    let saida = juntar(le_saida, Duration::from_secs(2));
    let erros = juntar(le_erros, Duration::from_secs(2));
    let codigo = match (status.code(), status.signal()) {
        (Some(c), _) => i64::from(c),
        (None, Some(s)) => 128 + i64::from(s),
        _ => -1,
    };
    Ok(SaidaBruta {
        codigo: if morto_tempo || morto_memoria || parado.is_some() {
            137
        } else {
            codigo
        },
        saida,
        erros,
        morto_tempo,
        morto_memoria,
        parado,
    })
}
