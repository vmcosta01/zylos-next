//! Árvore de processos que some inteira (F65.1).
//!
//! No Windows, matar o processo de um comando deixa filhos e netos vivos (cargo, node), e um
//! neto que herdou a saída segura o pipe aberto: a leitura esperava 25-60 s. Aqui o comando
//! vai num Job Object com `KILL_ON_JOB_CLOSE` (no unix, num grupo de processos próprio), então
//! matar a árvore mata tudo o que ele abriu, e a leitura termina [`FECHO_ORFAOS`] depois de o
//! processo principal sair.

// Chamadas ao sistema (Job Object, killpg): cada `unsafe` diz por que é seguro.
#![allow(
    unsafe_code,
    reason = "chamadas ao sistema (Windows/Unix) para controlar processos e energia"
)]

use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};

/// Quanto a leitura espera pelos pipes depois que o processo principal saiu.
pub const FECHO_ORFAOS: Duration = Duration::from_millis(150);

/// Chame antes do `spawn`: no unix põe o filho num grupo de processos próprio. No Windows o
/// Job Object de [`Arvore::prender`] cobre a árvore.
pub fn preparar(c: &mut tokio::process::Command) {
    #[cfg(unix)]
    c.process_group(0);
    #[cfg(not(unix))]
    let _ = c;
}

/// A árvore de um processo: [`Arvore::matar`] mata filhos e netos. Soltar (`Drop`) também mata.
pub struct Arvore {
    #[cfg(unix)]
    pgid: i32,
    #[cfg(windows)]
    job: windows_sys::Win32::Foundation::HANDLE,
}

// SAFETY: o handle do Job Object só é usado por chamadas do Windows que podem vir de qualquer
// thread (TerminateJobObject, CloseHandle), e só é fechado no `Drop`.
#[cfg(windows)]
unsafe impl Send for Arvore {}
// SAFETY: idem; `matar` só lê o handle.
#[cfg(windows)]
unsafe impl Sync for Arvore {}

impl Arvore {
    /// Prende o filho recém-criado (no unix, criado depois de [`preparar`]).
    #[cfg(unix)]
    pub fn prender(filho: &tokio::process::Child) -> std::io::Result<Arvore> {
        let pid = filho
            .id()
            .ok_or_else(|| std::io::Error::other("o processo já terminou"))?;
        Ok(Arvore { pgid: pid as i32 })
    }

    /// Prende o filho recém-criado num Job Object que mata tudo ao fechar.
    #[cfg(windows)]
    pub fn prender(filho: &tokio::process::Child) -> std::io::Result<Arvore> {
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        let processo = filho
            .raw_handle()
            .ok_or_else(|| std::io::Error::other("o processo já terminou"))?;
        // SAFETY: sem atributos nem nome; o retorno é conferido antes de usar.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        // A partir daqui o `Drop` fecha o handle se algo falhar.
        let arvore = Arvore { job };
        // SAFETY: a struct zerada é um valor válido (só números e flags).
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `job` é válido e `info` vive na pilha com o tamanho informado.
        let ok = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `job` é válido e `processo` é o handle vivo do filho.
        if unsafe { AssignProcessToJobObject(job, processo as _) } == 0 {
            // O `Drop` termina o job vazio (não toca no filho) e fecha o handle.
            return Err(std::io::Error::last_os_error());
        }
        Ok(arvore)
    }

    /// Mata a árvore inteira. Pode chamar mais de uma vez.
    pub fn matar(&self) {
        #[cfg(unix)]
        // SAFETY: só manda um sinal; grupo que já não existe devolve ESRCH, ignorado.
        unsafe {
            libc::killpg(self.pgid, libc::SIGKILL);
        }
        #[cfg(windows)]
        // SAFETY: handle válido até o `Drop`; terminar duas vezes é inofensivo.
        unsafe {
            windows_sys::Win32::System::JobObjects::TerminateJobObject(self.job, 1);
        }
    }

    /// Mata e espera a morte, por até `teto`: matar só pede, e o processo ainda pode terminar o
    /// que fazia (criar uma pasta, por exemplo). No unix espera o processo principal, sem
    /// recolhê-lo; no Windows, a árvore inteira. Segura a thread. `false`: o teto passou.
    pub fn matar_e_esperar(&self, teto: Duration) -> bool {
        self.matar();
        let inicio = std::time::Instant::now();
        while self.vivo() {
            if inicio.elapsed() >= teto {
                return false;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        true
    }

    #[cfg(unix)]
    fn vivo(&self) -> bool {
        // SAFETY: a struct zerada é um valor válido (só números e ponteiros nulos).
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        // SAFETY: `info` vive na pilha. `WNOWAIT` deixa o fim do processo para o dono do `Child`.
        let r = unsafe {
            libc::waitid(
                libc::P_PID,
                self.pgid as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        // Vivo: a chamada dá certo e não preenche nada. Já recolhido: ECHILD.
        r == 0 && info.si_signo == 0
    }

    #[cfg(windows)]
    fn vivo(&self) -> bool {
        use windows_sys::Win32::System::JobObjects::{
            JobObjectBasicAccountingInformation, QueryInformationJobObject,
            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
        };
        // SAFETY: a struct zerada é um valor válido (só números).
        let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: handle válido até o `Drop`; `info` vive na pilha com o tamanho informado.
        let ok = unsafe {
            QueryInformationJobObject(
                self.job,
                JobObjectBasicAccountingInformation,
                &mut info as *mut _ as *mut core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                std::ptr::null_mut(),
            )
        };
        ok != 0 && info.ActiveProcesses > 0
    }
}

impl Arvore {
    /// No Windows, o pico da árvore desde o início. No Linux, a soma do pico de cada processo
    /// vivo agora.
    #[cfg(windows)]
    fn memoria_kb(&self) -> Option<u64> {
        use windows_sys::Win32::System::JobObjects::{
            JobObjectExtendedLimitInformation, QueryInformationJobObject,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        };
        // SAFETY: a struct zerada é um valor válido (só números e flags).
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: handle válido até o `Drop`; `info` vive na pilha com o tamanho informado.
        let ok = unsafe {
            QueryInformationJobObject(
                self.job,
                JobObjectExtendedLimitInformation,
                &mut info as *mut _ as *mut core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                std::ptr::null_mut(),
            )
        };
        (ok != 0 && info.PeakJobMemoryUsed > 0).then_some(info.PeakJobMemoryUsed as u64 / 1024)
    }

    /// No Windows, o pico da árvore desde o início. No Linux, a soma do pico de cada processo
    /// vivo agora.
    #[cfg(unix)]
    fn memoria_kb(&self) -> Option<u64> {
        self.somar_kb("VmHWM:")
    }

    /// A memória própria da árvore neste instante, em KB (F98.8): no Linux, a que não vem de
    /// arquivo; no Windows, a reservada por processo. `None` onde não dá para saber.
    #[cfg(unix)]
    pub fn memoria_agora_kb(&self) -> Option<u64> {
        self.somar_kb("RssAnon:")
    }

    /// Soma um campo de `/proc/<pid>/status` nos processos da árvore.
    #[cfg(unix)]
    fn somar_kb(&self, campo: &str) -> Option<u64> {
        let mut total = None;
        let mut fila = vec![self.pgid];
        while let Some(pid) = fila.pop() {
            let valor = std::fs::read_to_string(format!("/proc/{pid}/status"))
                .ok()
                .and_then(|s| {
                    let l = s.lines().find_map(|l| l.strip_prefix(campo))?;
                    l.split_whitespace().next()?.parse::<u64>().ok()
                });
            if let Some(v) = valor {
                total = Some(total.unwrap_or(0) + v);
            }
            let Ok(fios) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
                continue;
            };
            for fio in fios.flatten() {
                let filhos = std::fs::read_to_string(fio.path().join("children"));
                fila.extend(
                    filhos
                        .unwrap_or_default()
                        .split_whitespace()
                        .filter_map(|p| p.parse::<i32>().ok()),
                );
            }
        }
        total
    }

    /// A memória própria da árvore neste instante, em KB (F98.8): no Linux, a que não vem de
    /// arquivo; no Windows, a reservada por processo. `None` onde não dá para saber.
    #[cfg(windows)]
    pub fn memoria_agora_kb(&self) -> Option<u64> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::JobObjects::{
            JobObjectBasicProcessIdList, QueryInformationJobObject,
        };
        use windows_sys::Win32::System::ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
        };
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        /// `JOBOBJECT_BASIC_PROCESS_ID_LIST` com lugar para mais processos.
        #[repr(C)]
        struct Lista {
            atribuidos: u32,
            na_lista: u32,
            ids: [usize; 1024],
        }
        // SAFETY: a struct zerada é um valor válido (só números).
        let mut lista: Lista = unsafe { std::mem::zeroed() };
        // SAFETY: handle válido até o `Drop`; `lista` vive na pilha com o tamanho informado.
        let ok = unsafe {
            QueryInformationJobObject(
                self.job,
                JobObjectBasicProcessIdList,
                &mut lista as *mut _ as *mut core::ffi::c_void,
                std::mem::size_of::<Lista>() as u32,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return None;
        }
        let mut total = None;
        for &pid in lista.ids.iter().take(lista.na_lista as usize) {
            // SAFETY: só consulta; o retorno é conferido antes de usar.
            let p = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid as u32) };
            if p.is_null() {
                continue;
            }
            // SAFETY: a struct zerada é um valor válido (só números).
            let mut m: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
            let tamanho = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            m.cb = tamanho;
            // SAFETY: `p` está aberto; a função aceita a struct `EX` com o tamanho dela em `cb`.
            let ok = unsafe {
                K32GetProcessMemoryInfo(
                    p,
                    &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                    tamanho,
                )
            };
            // SAFETY: handle aberto logo acima, fechado uma vez.
            unsafe { CloseHandle(p) };
            if ok != 0 {
                total = Some(total.unwrap_or(0) + m.PrivateUsage as u64 / 1024);
            }
        }
        total
    }
}

impl Drop for Arvore {
    fn drop(&mut self) {
        self.matar();
        #[cfg(windows)]
        // SAFETY: handle criado em `prender`, fechado só aqui.
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.job);
        }
    }
}

/// Lê o pipe em blocos para um buffer compartilhado: o que já chegou fica, mesmo se o leitor
/// for abortado depois.
async fn ler(mut pipe: impl AsyncRead + Unpin, destino: Arc<Mutex<Vec<u8>>>) {
    let mut bloco = [0u8; 8192];
    while let Ok(n) = pipe.read(&mut bloco).await {
        if n == 0 {
            break;
        }
        if let Ok(mut v) = destino.lock() {
            v.extend_from_slice(&bloco[..n]);
        }
    }
}

/// Roda o comando com entrada vazia e saídas capturadas, preso numa árvore. Passou de `limite`:
/// mata a árvore e devolve erro. O processo saiu: os pipes têm [`FECHO_ORFAOS`] para terminar
/// (um neto pode segurá-los), depois a árvore morre e a saída volta com o que chegou.
/// Se não der para prender a árvore, roda assim mesmo (com aviso no log).
pub async fn saida(
    c: tokio::process::Command,
    limite: Duration,
) -> Result<std::process::Output, String> {
    let e = correr(c, limite, false).await?;
    match e.status {
        Some(status) => Ok(std::process::Output {
            status,
            stdout: e.stdout,
            stderr: e.stderr,
        }),
        None => Err(format!("não respondeu em {} s", limite.as_secs())),
    }
}

/// Uma execução medida (F98.3).
#[derive(Debug)]
pub struct Execucao {
    /// Como terminou; `None`: passou do limite e a árvore inteira foi encerrada.
    pub status: Option<std::process::ExitStatus>,
    /// O que saiu até o fim.
    pub stdout: Vec<u8>,
    /// O que saiu de erro até o fim.
    pub stderr: Vec<u8>,
    /// Do início do processo principal até ele sair.
    pub duracao: Duration,
    /// Pico de memória da árvore, em KB. No Windows é o do Job Object (memória reservada); no
    /// Linux, o maior valor visto a cada [`OLHADA`]; nos outros sistemas, `None`.
    pub pico_kb: Option<u64>,
}

/// De quanto em quanto tempo a memória da árvore é olhada no Linux.
pub const OLHADA: Duration = Duration::from_millis(100);

/// Como [`saida`], mas o estouro também conta o que aconteceu, a memória é medida e o comando não
/// roda se não der para prender a árvore.
pub async fn medir(c: tokio::process::Command, limite: Duration) -> Result<Execucao, String> {
    correr(c, limite, true).await
}

async fn correr(
    mut c: tokio::process::Command,
    limite: Duration,
    medindo: bool,
) -> Result<Execucao, String> {
    preparar(&mut c);
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let inicio = std::time::Instant::now();
    let mut filho = c.spawn().map_err(|e| e.to_string())?;
    let arvore = match Arvore::prender(&filho) {
        Ok(a) => Some(a),
        Err(e) if medindo => return Err(format!("sem árvore de processos: {e}")),
        Err(e) => {
            tracing::warn!("comando sem árvore de processos: {e}");
            None
        }
    };
    let saida = Arc::new(Mutex::new(Vec::new()));
    let erro = Arc::new(Mutex::new(Vec::new()));
    let mut leitores = Vec::new();
    if let Some(p) = filho.stdout.take() {
        leitores.push(tokio::spawn(ler(p, saida.clone())));
    }
    if let Some(p) = filho.stderr.take() {
        leitores.push(tokio::spawn(ler(p, erro.clone())));
    }
    let mut pico_kb = None;
    let espera = {
        let olhar = async {
            match arvore
                .as_ref()
                .filter(|_| medindo && cfg!(target_os = "linux"))
            {
                Some(a) => loop {
                    pico_kb = pico_kb.max(a.memoria_kb());
                    tokio::time::sleep(OLHADA).await;
                },
                None => std::future::pending::<()>().await,
            }
        };
        tokio::select! {
            r = tokio::time::timeout(limite, filho.wait()) => r,
            () = olhar => return Err("a medida de memória parou".into()),
        }
    };
    let duracao = inicio.elapsed();
    let status = match espera {
        Ok(Ok(s)) => Some(s),
        Ok(Err(e)) => return Err(e.to_string()),
        // `kill_on_drop` cobre o caso sem árvore.
        Err(_) => None,
    };
    if let Some(a) = arvore.as_ref().filter(|_| medindo) {
        if cfg!(windows) {
            pico_kb = a.memoria_kb();
        }
        if status.is_none() {
            a.matar_e_esperar(Duration::from_secs(5));
        }
    }
    for l in leitores {
        let aborta = l.abort_handle();
        if tokio::time::timeout(FECHO_ORFAOS, l).await.is_err() {
            aborta.abort();
        }
    }
    drop(arvore);
    let tirar = |b: &Arc<Mutex<Vec<u8>>>| b.lock().map(|v| v.clone()).unwrap_or_default();
    Ok(Execucao {
        status,
        stdout: tirar(&saida),
        stderr: tirar(&erro),
        duracao,
        pico_kb,
    })
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;
    use std::time::Instant;
    use tokio::io::AsyncBufReadExt;

    fn sh(script: &str) -> tokio::process::Command {
        let mut c = tokio::process::Command::new("/bin/sh");
        c.arg("-c").arg(script);
        c
    }

    /// Morto ou zumbi (estado `Z` em /proc).
    fn morto(pid: i32) -> bool {
        // SAFETY: sinal 0 só pergunta se o processo existe.
        if unsafe { libc::kill(pid, 0) } != 0 {
            return true;
        }
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .map(|s| {
                s.rsplit_once(')')
                    .is_some_and(|(_, r)| r.trim_start().starts_with('Z'))
            })
            .unwrap_or(true)
    }

    async fn morre_em(pid: i32, teto: Duration) -> bool {
        let inicio = Instant::now();
        while inicio.elapsed() < teto {
            if morto(pid) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        false
    }

    /// Sobe um shell com um neto dormindo e devolve a árvore e o pid do neto.
    async fn com_neto() -> (Arvore, tokio::process::Child, i32) {
        let mut c = sh("sleep 60 & echo $!; wait");
        preparar(&mut c);
        c.stdin(Stdio::null()).stdout(Stdio::piped());
        let mut filho = c.spawn().expect("spawn");
        let arvore = Arvore::prender(&filho).expect("prender");
        let mut linha = String::new();
        tokio::io::BufReader::new(filho.stdout.take().expect("stdout"))
            .read_line(&mut linha)
            .await
            .expect("pid do neto");
        (arvore, filho, linha.trim().parse().expect("pid"))
    }

    #[tokio::test]
    async fn neto_morre_ao_matar() {
        let (arvore, _filho, neto) = com_neto().await;
        arvore.matar();
        assert!(morre_em(neto, Duration::from_secs(2)).await);
    }

    /// Defeito 233: na volta o processo já morreu, e o dono ainda lê como ele terminou.
    #[tokio::test]
    async fn matar_e_esperar_so_volta_com_o_processo_morto() {
        use std::os::unix::process::ExitStatusExt;
        for _ in 0..50 {
            let mut c = sh("while :; do :; done");
            preparar(&mut c);
            let mut filho = c.spawn().expect("spawn");
            let arvore = Arvore::prender(&filho).expect("prender");
            assert!(arvore.vivo());
            let pid = filho.id().expect("pid") as i32;
            assert!(arvore.matar_e_esperar(Duration::from_secs(5)));
            assert!(morto(pid));
            let fim = filho.wait().await.expect("fim");
            assert_eq!(fim.signal(), Some(libc::SIGKILL));
            // Já recolhido: não há o que esperar.
            assert!(!arvore.vivo());
        }
    }

    #[tokio::test]
    async fn soltar_a_arvore_mata() {
        let (arvore, _filho, neto) = com_neto().await;
        drop(arvore);
        assert!(morre_em(neto, Duration::from_secs(2)).await);
    }

    #[tokio::test]
    async fn leitura_nao_espera_o_neto() {
        let inicio = Instant::now();
        let o = saida(sh("sleep 30 & echo pronto"), Duration::from_secs(10))
            .await
            .expect("saída");
        assert!(
            inicio.elapsed() < Duration::from_millis(500),
            "{:?}",
            inicio.elapsed()
        );
        assert!(o.status.success());
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "pronto");
    }

    #[tokio::test]
    async fn tempo_limite_mata_a_arvore() {
        let inicio = Instant::now();
        let e = saida(sh("sleep 30"), Duration::from_millis(300))
            .await
            .expect_err("estoura");
        assert!(inicio.elapsed() < Duration::from_secs(2));
        assert!(e.contains("não respondeu"), "{e}");
    }

    #[tokio::test]
    async fn medir_estouro_mata_o_neto_e_guarda_a_saida() {
        let e = medir(sh("sleep 60 & echo $!; wait"), Duration::from_millis(300))
            .await
            .expect("execução");
        assert!(e.status.is_none());
        let neto = String::from_utf8_lossy(&e.stdout).trim().parse();
        assert!(morre_em(neto.expect("pid do neto"), Duration::from_secs(2)).await);
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn medir_ve_a_memoria_do_filho() {
        // O neto guarda uns 40 MB numa variável do shell.
        let pesado =
            "/bin/sh -c 'x=$(head -c 40000000 /dev/zero | tr \"\\0\" a); sleep 0.4; : $x' & wait";
        let leve = medir(sh("sleep 0.3"), Duration::from_secs(10)).await;
        let pesado = medir(sh(pesado), Duration::from_secs(20)).await;
        let kb = |e: Result<Execucao, String>| e.expect("execução").pico_kb.expect("pico");
        let (leve, pesado) = (kb(leve), kb(pesado));
        assert!(pesado > leve + 30_000, "{leve} KB contra {pesado} KB");
    }
}
