//! Sandbox nativo do Linux (F17.11): Landlock (arquivos) + seccomp-bpf (rede e chamadas
//! perigosas) + rlimits, sem namespaces (que o Ubuntu 24.04 bloqueia para usuário comum).
//!
//! Veja `docs/sandbox-nativo.md` (seção Linux). Tudo o que aloca memória é preparado no
//! processo pai; no filho, entre o `fork` e o `exec`, só há chamadas de sistema diretas.
#![allow(
    unsafe_code,
    reason = "seccomp e fork/exec exigem chamadas de sistema diretas"
)]

use std::ffi::CString;
use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::saida::{ler_ate_o_fim_com, AoVivo, MAX_GUARDADA};
use crate::servico;

use super::{Lancamento, SaidaBruta, MAX_ARQUIVO_BYTES, MAX_PROCESSOS};

pub const DESCRICAO: &str = "Linux: Landlock + seccomp + rlimits";

// ---------------------------------------------------------------------------------------
// Landlock (uapi/linux/landlock.h)
// ---------------------------------------------------------------------------------------

const LANDLOCK_CREATE_RULESET_VERSION: u32 = 1;
const LANDLOCK_RULE_PATH_BENEATH: u32 = 1;
const LANDLOCK_RULE_NET_PORT: u32 = 2;

const FS_EXECUTE: u64 = 1 << 0;
const FS_WRITE_FILE: u64 = 1 << 1;
const FS_READ_FILE: u64 = 1 << 2;
const FS_READ_DIR: u64 = 1 << 3;
const FS_MAKE_CHAR: u64 = 1 << 6;
const FS_MAKE_BLOCK: u64 = 1 << 11;
const FS_REFER: u64 = 1 << 13;
const FS_TRUNCATE: u64 = 1 << 14;
const FS_IOCTL_DEV: u64 = 1 << 15;
/// Direitos que valem para arquivos (não pastas) numa regra.
const FS_DE_ARQUIVO: u64 = FS_EXECUTE | FS_WRITE_FILE | FS_READ_FILE | FS_TRUNCATE | FS_IOCTL_DEV;
const FS_LEITURA: u64 = FS_EXECUTE | FS_READ_FILE | FS_READ_DIR;

const NET_BIND_TCP: u64 = 1 << 0;
const NET_CONNECT_TCP: u64 = 1 << 1;
const SCOPE_ABSTRACT_UNIX: u64 = 1 << 0;
const SCOPE_SIGNAL: u64 = 1 << 1;

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
    handled_access_net: u64,
    scoped: u64,
}

/// F56.12: regra de porta TCP (ABI 4).
#[repr(C, packed)]
struct NetPortAttr {
    allowed_access: u64,
    port: u64,
}

#[repr(C, packed)]
struct PathBeneathAttr {
    allowed_access: u64,
    parent_fd: i32,
}

/// Versão da ABI do Landlock neste kernel (0 = não tem ou está desligado).
pub fn abi_landlock() -> u32 {
    // SAFETY: Ponteiro nulo com tamanho 0 e a flag de versão é o uso documentado para perguntar a ABI do Landlock sem criar ruleset.
    let r = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<RulesetAttr>(),
            0usize,
            LANDLOCK_CREATE_RULESET_VERSION,
        )
    };
    if r < 0 {
        0
    } else {
        r as u32
    }
}

fn direitos_fs(abi: u32) -> u64 {
    let mut d = (1u64 << 13) - 1; // ABI 1: bits 0..=12
    if abi >= 2 {
        d |= FS_REFER;
    }
    if abi >= 3 {
        d |= FS_TRUNCATE;
    }
    if abi >= 5 {
        d |= FS_IOCTL_DEV;
    }
    d
}

/// Pastas do sistema que o código pode ler (as que existirem).
const LEITURA_SISTEMA: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/lib",
    "/lib32",
    "/lib64",
    "/libx32",
    "/etc",
    "/opt",
    "/sys",
    // Do /dev, só os dispositivos inofensivos: com a pasta inteira o código leria o próprio
    // /dev/pts/N do usuário (teclas digitadas em outro terminal) e o /dev/shm de outros
    // programas.
    "/dev/zero",
    "/dev/urandom",
    "/dev/random",
    "/dev/full",
    "/nix/store",
    // Do /proc, só arquivos globais. A pasta inteira não entra: o Landlock não impede ler
    // /proc/<pid>/environ de outro processo do mesmo usuário (medido no kernel 6.18), e é lá
    // que ficariam as chaves do daemon do zylos.
    "/proc/stat",
    "/proc/meminfo",
    "/proc/cpuinfo",
    "/proc/loadavg",
    "/proc/uptime",
    "/proc/version",
    "/proc/filesystems",
    "/proc/sys/kernel/random/uuid",
    "/proc/sys/vm/overcommit_memory",
];

/// Cria o ruleset do Landlock no processo pai. Devolve o fd (o filho só chama
/// `landlock_restrict_self`).
fn criar_ruleset(abi: u32, l: &Lancamento) -> Result<OwnedFd, String> {
    let fs = direitos_fs(abi);
    let attr = RulesetAttr {
        handled_access_fs: fs,
        // ABI 4: nenhuma regra de TCP = nenhum bind/connect TCP (o seccomp já fecha tudo).
        handled_access_net: if abi >= 4 {
            NET_BIND_TCP | NET_CONNECT_TCP
        } else {
            0
        },
        // ABI 6: sem sinais para fora do domínio e sem socket Unix abstrato.
        scoped: if abi >= 6 {
            SCOPE_ABSTRACT_UNIX | SCOPE_SIGNAL
        } else {
            0
        },
    };
    let tam = if abi >= 6 {
        24
    } else if abi >= 4 {
        16
    } else {
        8
    };
    // SAFETY: `&attr` aponta para uma struct na pilha viva durante a chamada, e `tam` corresponde ao layout da ABI detectada.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            &attr as *const RulesetAttr,
            tam as usize,
            0u32,
        )
    };
    if fd < 0 {
        return Err(format!(
            "landlock_create_ruleset: {}",
            std::io::Error::last_os_error()
        ));
    }
    // SAFETY: O valor foi conferido (>= 0): é um descritor novo, de posse única, que o `OwnedFd` passa a fechar.
    let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };

    let mut regras: Vec<(PathBuf, u64)> = Vec::new();
    for p in LEITURA_SISTEMA {
        regras.push((PathBuf::from(p), FS_LEITURA));
    }
    for p in &l.leitura {
        regras.push((p.clone(), FS_LEITURA));
    }
    if l.listar_dev {
        regras.push((PathBuf::from("/dev"), FS_READ_DIR));
    }
    let gravar = fs & !(FS_MAKE_CHAR | FS_MAKE_BLOCK);
    regras.push((l.pasta.clone(), gravar));
    regras.push((l.temporaria.clone(), gravar));
    regras.push((
        PathBuf::from("/dev/null"),
        FS_READ_FILE | FS_WRITE_FILE | FS_TRUNCATE,
    ));

    for (p, direitos) in regras {
        let Ok(c) = CString::new(p.as_os_str().as_bytes()) else {
            continue;
        };
        // SAFETY: O `CString` termina em nulo e vive até o fim da chamada de `open`; `O_CLOEXEC` evita vazar o fd para filhos.
        let pfd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if pfd < 0 {
            continue; // não existe nesta distro
        }
        // SAFETY: `pfd` foi conferido contra negativo e é um fd `O_PATH` recém-aberto, de posse única.
        let pfd = unsafe { OwnedFd::from_raw_fd(pfd) };
        // SAFETY: `libc::stat` é uma struct C de inteiros; zero é um valor válido.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: `pfd` é um fd válido e `st` está na pilha durante a chamada de `fstat`.
        let eh_pasta = unsafe { libc::fstat(pfd.as_raw_fd(), &mut st) } == 0
            && (st.st_mode & libc::S_IFMT) == libc::S_IFDIR;
        let mut d = direitos & fs;
        if !eh_pasta {
            d &= FS_DE_ARQUIVO;
        }
        let regra = PathBeneathAttr {
            allowed_access: d,
            parent_fd: pfd.as_raw_fd(),
        };
        // SAFETY: O fd do ruleset e o fd `O_PATH` da regra são válidos neste escopo; `&regra` aponta para a pilha.
        let r = unsafe {
            libc::syscall(
                libc::SYS_landlock_add_rule,
                fd.as_raw_fd(),
                LANDLOCK_RULE_PATH_BENEATH,
                &regra as *const PathBeneathAttr,
                0u32,
            )
        };
        if r < 0 {
            return Err(format!(
                "landlock_add_rule({}): {}",
                p.display(),
                std::io::Error::last_os_error()
            ));
        }
    }
    // F56.12: rede só pela porta do proxy de saída (connect; bind continua fechado).
    // F80.5: um serviço só escuta na porta dele e não conecta em lugar nenhum.
    let porta = match &l.servico {
        Some(s) => Some((s.porta, NET_BIND_TCP)),
        None => l.porta_proxy.map(|p| (p, NET_CONNECT_TCP)),
    };
    if let Some((porta, acesso)) = porta {
        if abi < 4 {
            return Err("rede em uma porta só precisa do Landlock ABI 4 (kernel 6.7+)".into());
        }
        let regra = NetPortAttr {
            allowed_access: acesso,
            port: u64::from(porta),
        };
        // SAFETY: o fd do ruleset é válido neste escopo; `&regra` aponta para a pilha, com o
        // layout `repr(C, packed)` que o kernel espera para LANDLOCK_RULE_NET_PORT, e o kernel
        // só lê a struct durante a chamada.
        let r = unsafe {
            libc::syscall(
                libc::SYS_landlock_add_rule,
                fd.as_raw_fd(),
                LANDLOCK_RULE_NET_PORT,
                &regra as *const NetPortAttr,
                0u32,
            )
        };
        if r < 0 {
            return Err(format!(
                "landlock_add_rule(porta {porta}): {}",
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(fd)
}

// ---------------------------------------------------------------------------------------
// seccomp-bpf (montado à mão: poucas regras, e o pid entra no filho sem alocar)
// ---------------------------------------------------------------------------------------

const BPF_LD_W_ABS: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
const BPF_JEQ_K: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
const BPF_JGE_K: u16 = 0x35; // BPF_JMP | BPF_JGE | BPF_K
const BPF_JSET_K: u16 = 0x45; // BPF_JMP | BPF_JSET | BPF_K
const BPF_RET_K: u16 = 0x06; // BPF_RET | BPF_K
const BPF_ALU_AND_K: u16 = 0x54; // BPF_ALU | BPF_AND | BPF_K

const RET_ALLOW: u32 = 0x7fff_0000;
const RET_KILL_PROCESS: u32 = 0x8000_0000;
const RET_ERRNO: u32 = 0x0005_0000;

const OFF_NR: u32 = 0;
const OFF_ARCH: u32 = 4;
const fn off_arg(n: u32) -> u32 {
    16 + 8 * n // metade baixa (little-endian)
}

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xC000_003E; // AUDIT_ARCH_X86_64
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xC000_00B7; // AUDIT_ARCH_AARCH64

/// Chamadas recusadas com `EPERM` (as que existem nesta arquitetura).
fn proibidas() -> Vec<libc::c_long> {
    use libc::*;
    let mut v = vec![
        SYS_socket,
        SYS_ptrace,
        SYS_mount,
        SYS_umount2,
        SYS_pivot_root,
        SYS_chroot,
        SYS_unshare,
        SYS_setns,
        SYS_bpf,
        SYS_perf_event_open,
        SYS_keyctl,
        SYS_add_key,
        SYS_request_key,
        SYS_io_uring_setup,
        SYS_io_uring_enter,
        SYS_io_uring_register,
        SYS_userfaultfd,
        SYS_process_vm_readv,
        SYS_process_vm_writev,
        SYS_open_by_handle_at,
        SYS_name_to_handle_at,
        SYS_truncate,
        SYS_setsid,
        SYS_setpgid,
        SYS_init_module,
        SYS_finit_module,
        SYS_delete_module,
        SYS_kexec_load,
        SYS_kexec_file_load,
        SYS_reboot,
        SYS_swapon,
        SYS_swapoff,
        SYS_acct,
        SYS_quotactl,
        SYS_pidfd_open,
        SYS_pidfd_send_signal,
        SYS_pidfd_getfd,
        SYS_fanotify_init,
        SYS_move_mount,
        SYS_open_tree,
        SYS_fsopen,
        SYS_fsmount,
        SYS_fspick,
        SYS_mount_setattr,
        SYS_personality,
        // Memória que o RLIMIT_DATA não conta e que não aparece no RSS antes de mapeada.
        SYS_memfd_create,
        // System V IPC alcança segmentos de outros processos do mesmo usuário.
        SYS_shmget,
        SYS_shmat,
        SYS_msgget,
        SYS_semget,
        // Prioridade de outros processos do usuário (inclusive PRIO_USER = todos).
        SYS_setpriority,
        SYS_ioprio_set,
        // Dono e atributos estendidos por caminho: o Landlock não cobre metadados e o
        // caminho pode estar fora da pasta.
        SYS_fchownat,
        SYS_setxattr,
        SYS_lsetxattr,
        SYS_removexattr,
        SYS_lremovexattr,
    ];
    #[cfg(target_arch = "x86_64")]
    v.extend([
        SYS_uselib,
        SYS_iopl,
        SYS_ioperm,
        SYS_modify_ldt,
        SYS_chown,
        SYS_lchown,
    ]);
    v
}

/// `chmod` por caminho vira "sucesso sem efeito": o Landlock não controla permissões e o
/// caminho pode ser qualquer arquivo do usuário (`chmod 000 ~/.ssh`). Recusar com erro
/// quebraria `shutil.copy` (que copia o modo); o `fchmod` (por fd, que o Landlock já
/// controlou ao abrir) continua valendo.
fn chmod_por_caminho() -> Vec<libc::c_long> {
    #[allow(
        unused_mut,
        reason = "a lista só precisa de mut no x86_64, que acrescenta SYS_chmod"
    )]
    let mut v = vec![libc::SYS_fchmodat, 452 /* fchmodat2 */];
    #[cfg(target_arch = "x86_64")]
    v.push(libc::SYS_chmod);
    v
}

/// O que o programa pode fazer na rede.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rede {
    Fechada,
    /// F56.12: conectar na porta do proxy de saída ou de um serviço da execução.
    Conectar,
    /// F80.5: escutar na porta do serviço.
    Ouvir,
}

/// Filtro pronto, com os lugares onde o pid do filho entra.
pub(crate) struct Filtro {
    pub prog: Vec<libc::sock_filter>,
    /// (índice, negativo?) das instruções cujo `k` é o pid (ou -pid).
    pub lugares_pid: Vec<(usize, bool)>,
}

fn ins(code: u16, jt: u8, jf: u8, k: u32) -> libc::sock_filter {
    libc::sock_filter { code, jt, jf, k }
}

/// Monta o filtro. Sem a ABI 6 do Landlock (sinais isolados), `kill`, `tkill`, `tgkill` e
/// `rt_*sigqueueinfo` só valem para o próprio processo e o próprio grupo.
/// Com rede, `socket` vale só para TCP em IPv4/IPv6; o Landlock limita a porta.
pub(crate) fn montar_filtro(isolar_sinais: bool, rede: Rede) -> Filtro {
    let mut p = Vec::new();
    let mut lugares = Vec::new();
    let errno = RET_ERRNO | libc::EPERM as u32;
    // Arquitetura certa, senão mata (impede o atalho das ABIs de 32 bits).
    p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_ARCH));
    p.push(ins(BPF_JEQ_K, 1, 0, ARCH));
    p.push(ins(BPF_RET_K, 0, 0, RET_KILL_PROCESS));
    p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
    // x32 (bit 30) também mata.
    #[cfg(target_arch = "x86_64")]
    {
        p.push(ins(BPF_JGE_K, 0, 1, 0x4000_0000));
        p.push(ins(BPF_RET_K, 0, 0, RET_KILL_PROCESS));
    }
    if rede != Rede::Fechada {
        // socket(domínio, tipo, protocolo): AF_INET/AF_INET6, SOCK_STREAM (sem contar
        // CLOEXEC/NONBLOCK) e TCP comum: o Landlock não olha a porta de MPTCP nem de SCTP.
        p.push(ins(BPF_JEQ_K, 0, 12, libc::SYS_socket as u32));
        p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(0)));
        p.push(ins(BPF_JEQ_K, 1, 0, libc::AF_INET as u32));
        p.push(ins(BPF_JEQ_K, 0, 7, libc::AF_INET6 as u32));
        p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(1)));
        p.push(ins(BPF_ALU_AND_K, 0, 0, 0xF));
        p.push(ins(BPF_JEQ_K, 0, 4, libc::SOCK_STREAM as u32));
        p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(2)));
        p.push(ins(BPF_JEQ_K, 1, 0, 0));
        p.push(ins(BPF_JEQ_K, 0, 1, libc::IPPROTO_TCP as u32));
        p.push(ins(BPF_RET_K, 0, 0, RET_ALLOW));
        p.push(ins(BPF_RET_K, 0, 0, errno));
        p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
        // MSG_FASTOPEN conecta sem passar pelo `connect` que o Landlock confere.
        for (nr, flags) in [
            (libc::SYS_sendto, 3),
            (libc::SYS_sendmsg, 2),
            (libc::SYS_sendmmsg, 3),
        ] {
            p.push(ins(BPF_JEQ_K, 0, 4, nr as u32));
            p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(flags)));
            p.push(ins(BPF_JSET_K, 0, 1, libc::MSG_FASTOPEN as u32));
            p.push(ins(BPF_RET_K, 0, 0, errno));
            p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
        }
    }
    if rede == Rede::Conectar {
        // `listen` num socket sem `bind` pega uma porta sozinho (o Landlock só olha `bind`
        // e `connect`): seria um servidor aberto para fora. No serviço, que precisa do
        // `listen`, quem confere é `servico::porta_indevida`.
        p.push(ins(BPF_JEQ_K, 0, 1, libc::SYS_listen as u32));
        p.push(ins(BPF_RET_K, 0, 0, errno));
    }
    for nr in proibidas() {
        p.push(ins(BPF_JEQ_K, 0, 1, nr as u32));
        p.push(ins(BPF_RET_K, 0, 0, errno));
    }
    for nr in chmod_por_caminho() {
        p.push(ins(BPF_JEQ_K, 0, 1, nr as u32));
        p.push(ins(BPF_RET_K, 0, 0, RET_ERRNO)); // errno 0 = "deu certo"
    }
    // clone3 recebe uma struct (não dá para olhar as flags): ENOSYS faz a glibc usar clone.
    p.push(ins(BPF_JEQ_K, 0, 1, libc::SYS_clone3 as u32));
    p.push(ins(BPF_RET_K, 0, 0, RET_ERRNO | libc::ENOSYS as u32));
    // clone com namespace novo: recusado.
    let novos_ns = (libc::CLONE_NEWUSER
        | libc::CLONE_NEWNS
        | libc::CLONE_NEWNET
        | libc::CLONE_NEWPID
        | libc::CLONE_NEWIPC
        | libc::CLONE_NEWUTS
        | libc::CLONE_NEWCGROUP
        // CLONE_PARENT: o filho viraria irmão, filho do daemon do zylos (zumbis no daemon).
        | libc::CLONE_PARENT) as u32;
    p.push(ins(BPF_JEQ_K, 0, 4, libc::SYS_clone as u32));
    p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(0)));
    p.push(ins(BPF_JSET_K, 0, 1, novos_ns));
    p.push(ins(BPF_RET_K, 0, 0, errno));
    p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
    // ioctl TIOCSTI (injetar teclas no terminal).
    p.push(ins(BPF_JEQ_K, 0, 4, libc::SYS_ioctl as u32));
    p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(1)));
    p.push(ins(BPF_JEQ_K, 0, 1, libc::TIOCSTI as u32));
    p.push(ins(BPF_RET_K, 0, 0, errno));
    p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
    // prlimit64 e sched_*: só no próprio processo (0 ou o pid). A checagem do kernel é por
    // uid, não por ptrace, e o Landlock não cobre: sem isto o código zeraria os limites do
    // daemon do zylos.
    for nr in [
        libc::SYS_prlimit64,
        libc::SYS_sched_setaffinity,
        libc::SYS_sched_setscheduler,
        libc::SYS_sched_setparam,
        libc::SYS_sched_setattr,
    ] {
        p.push(ins(BPF_JEQ_K, 0, 6, nr as u32));
        p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(0)));
        p.push(ins(BPF_JEQ_K, 2, 0, 0));
        lugares.push((p.len(), false));
        p.push(ins(BPF_JEQ_K, 1, 0, 0));
        p.push(ins(BPF_RET_K, 0, 0, errno));
        p.push(ins(BPF_RET_K, 0, 0, RET_ALLOW));
        p.push(ins(BPF_LD_W_ABS, 0, 0, OFF_NR));
    }
    if !isolar_sinais {
        // kill(pid): só 0, o próprio pid e o próprio grupo (-pid).
        p.push(ins(BPF_JEQ_K, 0, 6, libc::SYS_kill as u32));
        p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(0)));
        p.push(ins(BPF_JEQ_K, 3, 0, 0));
        lugares.push((p.len(), false));
        p.push(ins(BPF_JEQ_K, 2, 0, 0));
        lugares.push((p.len(), true));
        p.push(ins(BPF_JEQ_K, 1, 0, 0));
        p.push(ins(BPF_RET_K, 0, 0, errno));
        p.push(ins(BPF_RET_K, 0, 0, RET_ALLOW));
        // tkill, tgkill, rt_sigqueueinfo, rt_tgsigqueueinfo: primeiro argumento = pid.
        for nr in [
            libc::SYS_tkill,
            libc::SYS_tgkill,
            libc::SYS_rt_sigqueueinfo,
            libc::SYS_rt_tgsigqueueinfo,
        ] {
            p.push(ins(BPF_JEQ_K, 0, 4, nr as u32));
            p.push(ins(BPF_LD_W_ABS, 0, 0, off_arg(0)));
            lugares.push((p.len(), false));
            p.push(ins(BPF_JEQ_K, 1, 0, 0));
            p.push(ins(BPF_RET_K, 0, 0, errno));
            p.push(ins(BPF_RET_K, 0, 0, RET_ALLOW));
        }
    }
    p.push(ins(BPF_RET_K, 0, 0, RET_ALLOW));
    Filtro {
        prog: p,
        lugares_pid: lugares,
    }
}

// ---------------------------------------------------------------------------------------
// Lançamento
// ---------------------------------------------------------------------------------------

pub fn disponivel() -> Result<(), (String, String)> {
    if !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
        return Err((
            "o filtro seccomp do zylos existe só para x86_64 e aarch64".into(),
            "use Docker, Podman ou WASM".into(),
        ));
    }
    match abi_landlock() {
        0 => Err((
            "o kernel não tem Landlock (ou ele está desligado)".into(),
            "use um kernel 5.13+ com `landlock` em `lsm=`; senão use Docker, Podman ou WASM".into(),
        )),
        _ => Ok(()),
    }
}

fn ler_em_thread<R: Read + Send + 'static>(
    r: R,
    ao_vivo: Option<AoVivo>,
) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || ler_ate_o_fim_com(r, MAX_GUARDADA, ao_vivo))
}

/// O processo `pid` já saiu? (sem colher: o pid e o grupo continuam reservados até o
/// `wait`, então o `killpg` não acerta outro grupo).
fn saiu_sem_colher(pid: i32) -> bool {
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
    r == 0 && unsafe { info.si_pid() } == pid
}

/// Quantos processos (e threads, que o kernel também conta) o usuário atual tem agora.
fn processos_do_usuario() -> u64 {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: `getuid` não recebe ponteiro e não falha.
    let uid = unsafe { libc::getuid() };
    let Ok(d) = std::fs::read_dir("/proc") else {
        return 4096;
    };
    let mut n = 0u64;
    for e in d.flatten() {
        let nome = e.file_name();
        if !nome.as_bytes().iter().all(u8::is_ascii_digit) {
            continue;
        }
        if e.metadata().is_ok_and(|m| m.uid() == uid) {
            let tarefas = std::fs::read_dir(e.path().join("task"))
                .map(|t| t.count() as u64)
                .unwrap_or(1);
            n += tarefas.max(1);
        }
    }
    n
}

/// Soma do RSS (inclui memória compartilhada já tocada) dos processos do grupo `pgid`.
fn memoria_do_grupo(pgid: i32) -> u64 {
    // SAFETY: `sysconf` só recebe uma constante; o `.max(4096)` cobre retorno de erro.
    let pagina = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
    let Ok(d) = std::fs::read_dir("/proc") else {
        return 0;
    };
    let mut total = 0u64;
    for e in d.flatten() {
        let nome = e.file_name();
        if !nome.as_bytes().iter().all(u8::is_ascii_digit) {
            continue;
        }
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else {
            continue;
        };
        // Campos depois do nome (que pode ter espaços e parênteses): estado ppid pgrp ...
        let Some(resto) = stat.rsplit_once(')').map(|(_, r)| r) else {
            continue;
        };
        let grupo = resto
            .split_whitespace()
            .nth(2)
            .and_then(|g| g.parse::<i32>().ok());
        if grupo != Some(pgid) {
            continue;
        }
        let rss = std::fs::read_to_string(e.path().join("statm"))
            .ok()
            .and_then(|m| m.split_whitespace().nth(1)?.parse::<u64>().ok())
            .unwrap_or(0);
        total = total.saturating_add(rss.saturating_mul(pagina));
    }
    total
}

pub(crate) fn rodar(l: &Lancamento) -> Result<SaidaBruta, String> {
    let abi = abi_landlock();
    if abi == 0 {
        return Err("o kernel não tem Landlock".into());
    }
    let ruleset = criar_ruleset(abi, l)?;
    let ruleset_fd = ruleset.as_raw_fd();
    let rede = match (&l.servico, l.porta_proxy) {
        (Some(_), _) => Rede::Ouvir,
        (None, Some(_)) => Rede::Conectar,
        (None, None) => Rede::Fechada,
    };
    let mut filtro = montar_filtro(abi >= 6, rede);
    let memoria = l.memoria_bytes.saturating_add(l.reserva_virtual_bytes);
    // O RLIMIT_NPROC conta todos os processos do usuário: o teto é o que ele já tem mais a
    // folga do zylos (contém fork bomb sem travar quem já tem muitos processos abertos).
    let nproc = processos_do_usuario() + u64::from(MAX_PROCESSOS);

    let mut c = Command::new(&l.programa);
    c.args(&l.argumentos)
        .env_clear()
        .envs(l.ambiente.iter().map(|(k, v)| (k, v)))
        .current_dir(&l.pasta)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: o fecho roda no filho entre fork e exec; só faz chamadas de sistema diretas e
    // escreve em memória já alocada pelo pai (o filtro), sem alocar nem travar.
    unsafe {
        c.pre_exec(move || {
            let erro = std::io::Error::last_os_error;
            if libc::setsid() < 0 {
                return Err(erro());
            }
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            // Nenhum fd do daemon passa para o filho, mesmo um aberto sem O_CLOEXEC
            // (0, 1 e 2 já são os tubos). Em kernel sem close_range (< 5.11) falha e segue.
            libc::syscall(
                libc::SYS_close_range,
                3u32,
                u32::MAX,
                4u32, /* CLOSE_RANGE_CLOEXEC */
            );
            let limite = |r, v: u64| {
                let lim = libc::rlimit {
                    rlim_cur: v as libc::rlim_t,
                    rlim_max: v as libc::rlim_t,
                };
                libc::setrlimit(r, &lim)
            };
            if limite(libc::RLIMIT_DATA, memoria) < 0
                || limite(libc::RLIMIT_FSIZE, MAX_ARQUIVO_BYTES) < 0
                || limite(libc::RLIMIT_CORE, 0) < 0
                || limite(libc::RLIMIT_NPROC, nproc) < 0
            {
                return Err(erro());
            }
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) < 0 {
                return Err(erro());
            }
            if libc::syscall(libc::SYS_landlock_restrict_self, ruleset_fd, 0u32) < 0 {
                return Err(erro());
            }
            libc::close(ruleset_fd);
            let pid = libc::getpid() as u32;
            for &(i, negativo) in &filtro.lugares_pid {
                filtro.prog[i].k = if negativo { pid.wrapping_neg() } else { pid };
            }
            let prog = libc::sock_fprog {
                len: filtro.prog.len() as u16,
                filter: filtro.prog.as_mut_ptr(),
            };
            if libc::prctl(
                libc::PR_SET_SECCOMP,
                libc::SECCOMP_MODE_FILTER as libc::c_ulong,
                &prog as *const libc::sock_fprog,
            ) < 0
            {
                return Err(erro());
            }
            Ok(())
        });
    }
    let mut filho = c
        .spawn()
        .map_err(|e| format!("lançar {}: {e}", l.programa.display()))?;
    drop(ruleset);
    let pid = filho.id() as i32;
    let ao_vivo = l.servico.as_ref().map(|s| s.ao_vivo.clone());
    let le_saida = ler_em_thread(filho.stdout.take().ok_or("sem stdout")?, ao_vivo.clone());
    let le_erros = ler_em_thread(filho.stderr.take().ok_or("sem stderr")?, ao_vivo);

    let fim = Instant::now() + l.tempo_limite;
    let mut morto_tempo = false;
    let mut morto_memoria = false;
    let mut parado = None;
    let mut volta = 0u32;
    while !saiu_sem_colher(pid) {
        if Instant::now() >= fim {
            morto_tempo = true;
            break;
        }
        // O RLIMIT_DATA vale por processo e não conta memória compartilhada; a cada ~45 ms
        // o zylos soma o RSS do grupo inteiro (o filtro impede sair do grupo).
        if volta.is_multiple_of(3) && memoria_do_grupo(pid) > l.memoria_bytes {
            morto_memoria = true;
            break;
        }
        parado = match &l.servico {
            Some(s) => s
                .parou()
                .or_else(|| servico::porta_indevida(pid, s.porta, true)),
            None => l
                .porta_proxy
                .and_then(|p| servico::porta_indevida(pid, p, false)),
        };
        if parado.is_some() {
            break;
        }
        volta = volta.wrapping_add(1);
        std::thread::sleep(Duration::from_millis(15));
    }
    // No tempo limite e sempre no fim: o grupo inteiro morre (o filtro impede sair dele).
    // SAFETY: `killpg` só recebe números; o `setsid` do `pre_exec` fez do pid o líder do grupo da sandbox.
    unsafe { libc::killpg(pid, libc::SIGKILL) };
    let status = filho.wait().map_err(|e| e.to_string())?;
    let saida = le_saida.join().unwrap_or_default();
    let erros = le_erros.join().unwrap_or_default();
    let (codigo, sinal) = match (status.code(), status.signal()) {
        (Some(c), _) => (i64::from(c), None),
        (None, Some(s)) => (128 + i64::from(s), Some(s)),
        _ => (-1, None),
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
        // SIGKILL sem ter sido o zylos no tempo limite = corte de memória (do zylos ou do
        // OOM killer).
        morto_memoria: morto_memoria
            || (!morto_tempo && parado.is_none() && sinal == Some(libc::SIGKILL)),
        parado,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_comeca_conferindo_a_arquitetura_e_termina_permitindo() {
        let f = montar_filtro(false, Rede::Fechada);
        assert_eq!(f.prog[0].k, OFF_ARCH);
        assert_eq!(f.prog[1].k, ARCH);
        assert_eq!(f.prog[2].k, RET_KILL_PROCESS);
        assert_eq!(f.prog.last().unwrap().k, RET_ALLOW);
        // prlimit64/sched_*: 5; kill: 2 lugares (pid e -pid); tkill/tgkill/sigqueue: 4.
        assert_eq!(f.lugares_pid.len(), 11);
        assert!(f.prog.len() < 4096);
        let f6 = montar_filtro(true, Rede::Fechada);
        assert_eq!(f6.lugares_pid.len(), 5);
    }

    #[test]
    fn saltos_do_filtro_ficam_dentro_do_programa() {
        for f in [Rede::Fechada, Rede::Conectar, Rede::Ouvir]
            .into_iter()
            .flat_map(|r| [montar_filtro(false, r), montar_filtro(true, r)])
        {
            for (i, x) in f.prog.iter().enumerate() {
                if x.code & 0x07 == 0x05 {
                    assert!(i + 1 + (x.jt as usize) < f.prog.len(), "jt em {i}");
                    assert!(i + 1 + (x.jf as usize) < f.prog.len(), "jf em {i}");
                }
            }
        }
    }

    #[test]
    fn direitos_por_abi() {
        assert_eq!(direitos_fs(1), 0x1fff);
        assert_eq!(direitos_fs(3) & FS_TRUNCATE, FS_TRUNCATE);
        assert_eq!(direitos_fs(4) & FS_IOCTL_DEV, 0);
        assert_eq!(direitos_fs(5) & FS_IOCTL_DEV, FS_IOCTL_DEV);
    }
}
