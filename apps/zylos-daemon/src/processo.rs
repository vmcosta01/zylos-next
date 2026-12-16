//! Identificação e encerramento seguro de processos do ecossistema zylos.
//!
//! Este módulo garante que o supervisor nunca envie sinais para processos
//! alheios, mesmo que o PID tenha sido reaproveitado pelo sistema operacional.

use std::path::Path;

/// Quem é o processo dono de um PID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identidade {
    /// Não existe processo com esse PID (ou já saiu).
    Ausente,
    /// Existe, mas o executável não é nenhum dos esperados.
    /// `exe` contém o caminho ou nome lido (pode ser vazio se o sistema negou a leitura).
    Alheio { exe: String },
    /// Existe e o nome do executável corresponde a um dos nomes esperados.
    Zylos { exe: String },
}

/// Resultado de uma tentativa de encerramento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoSinal {
    /// O sinal foi enviado com sucesso e o processo foi terminado.
    Encerrado,
    /// O processo não existe mais no momento da verificação.
    JaAusente,
    /// O sinal foi recusado por segurança ou erro.
    Recusado { motivo: String },
}

/// Identifica a quem pertence o PID informado comparando com os nomes esperados.
pub fn identificar(pid: u32, nomes_esperados: &[&str]) -> Identidade {
    #[cfg(target_os = "linux")]
    {
        identificar_linux(pid, nomes_esperados)
    }

    #[cfg(target_os = "macos")]
    {
        identificar_macos(pid, nomes_esperados)
    }

    #[cfg(all(unix, not(target_os = "linux"), not(target_os = "macos")))]
    {
        identificar_unix_generico(pid, nomes_esperados)
    }

    #[cfg(windows)]
    {
        identificar_windows(pid, nomes_esperados)
    }
}

/// Pede para o processo sair SÓ se ele for identificado como Zylos.
///
/// # Segurança
/// - PID 0, PID 1 e o próprio processo atual são sempre recusados.
/// - Se não for possível ler o executável (permissão negada), recusa-se o sinal.
/// - Em Unix envia SIGTERM; em Windows usa TerminateProcess.
pub fn encerrar_se_zylos(pid: u32, nomes_esperados: &[&str]) -> ResultadoSinal {
    // Proteções universais contra PIDs especiais e auto-sinalização
    if pid == 0 || pid == 1 {
        return ResultadoSinal::Recusado {
            motivo: format!(
                "PID {} é reservado pelo sistema e não pode ser sinalizado",
                pid
            ),
        };
    }

    let meu_pid = std::process::id();
    if pid == meu_pid {
        return ResultadoSinal::Recusado {
            motivo: "Não é permitido enviar sinal de encerramento para o próprio processo"
                .to_string(),
        };
    }

    match identificar(pid, nomes_esperados) {
        Identidade::Ausente => ResultadoSinal::JaAusente,
        Identidade::Alheio { exe } => ResultadoSinal::Recusado {
            motivo: format!(
                "Processo {} não é do zylos (executável: '{}'). Sinal bloqueado por segurança.",
                pid,
                if exe.is_empty() {
                    "<leitura negada>"
                } else {
                    &exe
                }
            ),
        },
        Identidade::Zylos { .. } => enviar_sinal_encerramento(pid),
    }
}

// ---------------------------------------------------------------------------
// Implementações específicas por plataforma
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
fn identificar_linux(pid: u32, nomes_esperados: &[&str]) -> Identidade {
    let proc_dir = format!("/proc/{}", pid);
    if !Path::new(&proc_dir).exists() {
        return Identidade::Ausente;
    }

    let exe_link = format!("/proc/{}/exe", pid);
    match std::fs::read_link(&exe_link) {
        Ok(path) => {
            // O kernel pode adicionar " (deleted)" quando o binário foi substituído
            let path_str = path.to_string_lossy();
            let limpo = path_str.trim_end_matches(" (deleted)");
            let nome = Path::new(limpo)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("");

            if nomes_esperados.contains(&nome) {
                Identidade::Zylos {
                    exe: limpo.to_string(),
                }
            } else {
                Identidade::Alheio {
                    exe: limpo.to_string(),
                }
            }
        }
        Err(e) => {
            // Se /proc/{pid}/exe existe mas não podemos ler, é permissão negada
            if e.kind() == std::io::ErrorKind::PermissionDenied || Path::new(&proc_dir).exists() {
                // Sem permissão, ou o processo segue lá e o link falhou por um instante (ou já é
                // zumbi): não dá para provar que é do zylos, então é alheio e nunca recebe sinal.
                Identidade::Alheio { exe: String::new() }
            } else {
                // O processo sumiu entre o exists e o read_link.
                Identidade::Ausente
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn identificar_macos(pid: u32, nomes_esperados: &[&str]) -> Identidade {
    // SAFETY: proc_pidpath é uma chamada POSIX segura do libSystem do macOS.
    // O buffer tem tamanho fixo PROC_PIDPATHINFO_MAXSIZE (4096) conforme documentação da Apple.
    // pid_t no macOS é i32, então a conversão de u32 é segura para PIDs válidos.
    let mut buf: [libc::c_char; 4096] = unsafe { std::mem::zeroed() };
    let ret = unsafe {
        libc::proc_pidpath(
            pid as libc::pid_t,
            buf.as_mut_ptr() as *mut libc::c_void,
            buf.len() as u32,
        )
    };

    if ret <= 0 {
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        // ESRCH = processo não existe
        if errno == libc::ESRCH {
            return Identidade::Ausente;
        }
        // Permissão negada ou outro erro → tratamos como alheio sem nome
        return Identidade::Alheio { exe: String::new() };
    }

    // SAFETY: proc_pidpath garante que escreveu uma string null-terminated dentro do buffer
    // quando retorna valor > 0.
    let path_str = unsafe {
        std::ffi::CStr::from_ptr(buf.as_ptr())
            .to_string_lossy()
            .into_owned()
    };

    let nome = Path::new(&path_str)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    if nomes_esperados.iter().any(|n| *n == nome) {
        Identidade::Zylos { exe: path_str }
    } else {
        Identidade::Alheio { exe: path_str }
    }
}

#[cfg(all(unix, not(target_os = "linux"), not(target_os = "macos")))]
#[allow(unsafe_code)]
fn identificar_unix_generico(pid: u32, nomes_esperados: &[&str]) -> Identidade {
    // SAFETY: kill com sinal 0 apenas verifica existência/permissões sem enviar sinal real.
    // É a forma POSIX padrão de checar se um PID existe quando não há /proc nem proc_pidpath.
    let ret = unsafe { libc::kill(pid as libc::pid_t, 0) };

    if ret != 0 {
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        if errno == libc::ESRCH {
            return Identidade::Ausente;
        }
        // EPERM significa que o processo existe mas não temos permissão
        // Como não conseguimos ler o executável nesta plataforma genérica,
        // retornamos Alheio com exe vazio (será recusado no encerramento)
        return Identidade::Alheio { exe: String::new() };
    }

    // Processo existe, mas não temos como verificar o executável nesta plataforma
    let _ = nomes_esperados;
    Identidade::Alheio { exe: String::new() }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn identificar_windows(pid: u32, nomes_esperados: &[&str]) -> Identidade {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, HANDLE};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // SAFETY: OpenProcess com flag válida e PID numérico é seguro.
    // Retorna handle nulo em caso de falha, que verificamos logo abaixo.
    let handle: HANDLE = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };

    if handle.is_null() {
        let err = std::io::Error::last_os_error();
        let code = err.raw_os_error().unwrap_or(0) as u32;
        if code == ERROR_INVALID_PARAMETER {
            return Identidade::Ausente;
        }
        // Acesso negado ou outro erro → alheio sem nome
        return Identidade::Alheio { exe: String::new() };
    }

    // SAFETY: Buffer de 1024 WCHARs é suficiente para MAX_PATH estendido.
    // QueryFullProcessImageNameW preenche size com o comprimento real escrito.
    let mut buf: [u16; 1024] = [0; 1024];
    let mut size: u32 = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size) };

    // SAFETY: Precisamos fechar o handle independente do resultado da query.
    unsafe { CloseHandle(handle) };

    if ok == 0 {
        return Identidade::Alheio { exe: String::new() };
    }

    // SAFETY: size contém o número de caracteres escritos (sem null terminator segundo docs,
    // mas a função escreve null-terminated). Construímos a string até o primeiro null.
    let path_str = String::from_utf16_lossy(&buf[..size as usize])
        .trim_end_matches('\0')
        .to_string();

    let nome = Path::new(&path_str)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    // Comparação case-insensitive no Windows
    if nomes_esperados.iter().any(|n| n.eq_ignore_ascii_case(nome)) {
        Identidade::Zylos { exe: path_str }
    } else {
        Identidade::Alheio { exe: path_str }
    }
}

// ---------------------------------------------------------------------------
// Envio de sinal de encerramento por plataforma
// ---------------------------------------------------------------------------

#[cfg(unix)]
#[allow(unsafe_code)]
fn enviar_sinal_encerramento(pid: u32) -> ResultadoSinal {
    // SAFETY: Já validamos que o PID é do zylos e não é especial/auto.
    // SIGTERM é o sinal POSIX padrão para pedido gracioso de encerramento.
    let ret = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };

    if ret == 0 {
        ResultadoSinal::Encerrado
    } else {
        let err = std::io::Error::last_os_error();
        let errno = err.raw_os_error().unwrap_or(0);
        if errno == libc::ESRCH {
            ResultadoSinal::JaAusente
        } else {
            ResultadoSinal::Recusado {
                motivo: format!("Falha ao enviar SIGTERM para PID {}: {}", pid, err),
            }
        }
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn enviar_sinal_encerramento(pid: u32) -> ResultadoSinal {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    // SAFETY: Abrimos com PROCESS_TERMINATE pois já confirmamos que é um processo zylos.
    let handle: HANDLE = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };

    if handle.is_null() {
        let err = std::io::Error::last_os_error();
        let code = err.raw_os_error().unwrap_or(0) as u32;
        if code == windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER {
            return ResultadoSinal::JaAusente;
        }
        return ResultadoSinal::Recusado {
            motivo: format!("Falha ao abrir PID {} para término: {}", pid, err),
        };
    }

    // SAFETY: Handle válido obtido acima, código de saída 1 indica término anormal controlado.
    let ok = unsafe { TerminateProcess(handle, 1) };
    // SAFETY: Sempre fechar o handle após uso.
    unsafe { CloseHandle(handle) };

    if ok != 0 {
        ResultadoSinal::Encerrado
    } else {
        let err = std::io::Error::last_os_error();
        ResultadoSinal::Recusado {
            motivo: format!("TerminateProcess falhou para PID {}: {}", pid, err),
        }
    }
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 63.19: não encerrar com filho trabalhando
// ---------------------------------------------------------------------------

/// Os filhos vivos de um processo, ou "não verifiquei" se a consulta falhou. Uma consulta
/// que falha nunca vira "sem filhos".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filhos {
    Nenhum,
    Vivos(Vec<u32>),
    NaoVerifiquei(String),
}

/// Descendentes de `raiz` na tabela `(pid, pai)`, sem a cadeia de quem pergunta (`eu` e
/// seus ancestrais), para o supervisor nunca contar a si mesmo como filho a esperar.
pub fn descendentes(pares: &[(u32, u32)], raiz: u32, eu: u32) -> Vec<u32> {
    use std::collections::{HashMap, HashSet};
    let pai_de: HashMap<u32, u32> = pares.iter().copied().collect();
    let mut cadeia = HashSet::new();
    let mut p = eu;
    while cadeia.insert(p) {
        match pai_de.get(&p) {
            Some(&pp) if pp != 0 => p = pp,
            _ => break,
        }
    }
    let mut filhos_de: HashMap<u32, Vec<u32>> = HashMap::new();
    for &(pid, pai) in pares {
        if pid != pai {
            filhos_de.entry(pai).or_default().push(pid);
        }
    }
    let mut saida = Vec::new();
    let mut vistos = HashSet::from([raiz]);
    let mut fila = vec![raiz];
    while let Some(x) = fila.pop() {
        for &f in filhos_de.get(&x).map(Vec::as_slice).unwrap_or(&[]) {
            if vistos.insert(f) && !cadeia.contains(&f) {
                saida.push(f);
                fila.push(f);
            }
        }
    }
    saida.sort_unstable();
    saida
}

/// Lê linhas `pid pai` (saída de `ps` ou da consulta do Windows).
fn pares_de_texto(texto: &str) -> Vec<(u32, u32)> {
    texto
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?))
        })
        .collect()
}

/// Tabela `(pid, pai)` de todos os processos.
fn tabela_processos() -> Result<Vec<(u32, u32)>, String> {
    #[cfg(target_os = "linux")]
    {
        let mut v = Vec::new();
        for ent in std::fs::read_dir("/proc").map_err(|e| format!("/proc: {e}"))? {
            let Ok(ent) = ent else { continue };
            let Some(pid) = ent.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else {
                continue;
            };
            // Processo que saiu no meio da leitura some da tabela: não é erro.
            let Ok(stat) = std::fs::read_to_string(ent.path().join("stat")) else {
                continue;
            };
            // `pid (nome com espaços) estado pai ...`: o pai vem depois do último ')'.
            let pai = stat
                .rsplit_once(')')
                .and_then(|(_, r)| r.split_whitespace().nth(1))
                .and_then(|x| x.parse::<u32>().ok());
            match pai {
                Some(p) => v.push((pid, p)),
                None => return Err(format!("/proc/{pid}/stat ilegível")),
            }
        }
        if v.is_empty() {
            return Err("/proc sem processos".into());
        }
        Ok(v)
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        let out = std::process::Command::new("ps")
            .args(["-A", "-o", "pid=,ppid="])
            .output()
            .map_err(|e| format!("ps: {e}"))?;
        if !out.status.success() {
            return Err(format!("ps saiu com {}", out.status));
        }
        let v = pares_de_texto(&String::from_utf8_lossy(&out.stdout));
        if v.is_empty() {
            return Err("ps não listou processos".into());
        }
        Ok(v)
    }
    #[cfg(windows)]
    {
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId)\" }",
            ])
            .output()
            .map_err(|e| format!("powershell: {e}"))?;
        if !out.status.success() {
            return Err(format!("consulta de processos saiu com {}", out.status));
        }
        let v = pares_de_texto(&String::from_utf8_lossy(&out.stdout));
        if v.is_empty() {
            return Err("a consulta de processos não listou nada".into());
        }
        Ok(v)
    }
}

/// Filhos vivos de `pid` (a árvore toda), sem a cadeia do processo atual.
pub fn filhos_vivos(pid: u32) -> Filhos {
    match tabela_processos() {
        Err(e) => Filhos::NaoVerifiquei(e),
        Ok(t) => {
            let d = descendentes(&t, pid, std::process::id());
            if d.is_empty() {
                Filhos::Nenhum
            } else {
                Filhos::Vivos(d)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::process::Command;
    #[cfg(unix)]
    use std::time::{Duration, Instant};

    #[test]
    fn pid_inexistente_retorna_ausente() {
        // PID extremamente alto que muito provavelmente não existe
        let identidade = identificar(4_000_000_000, &["zylos-gateway"]);
        assert_eq!(identidade, Identidade::Ausente);
    }

    #[test]
    fn proprio_processo_e_alheio_e_encerramento_e_recusado() {
        let meu_pid = std::process::id();
        let identidade = identificar(meu_pid, &["zylos-gateway"]);

        // O binário de teste não se chama zylos-gateway
        match &identidade {
            Identidade::Alheio { .. } => {} // esperado
            other => panic!(
                "Esperado Alheio para o próprio processo de teste, got {:?}",
                other
            ),
        }

        let resultado = encerrar_se_zylos(meu_pid, &["zylos-gateway"]);
        assert!(matches!(resultado, ResultadoSinal::Recusado { .. }));
    }

    #[test]
    fn pids_reservados_sao_recusados() {
        let r0 = encerrar_se_zylos(0, &["zylos-gateway"]);
        assert!(matches!(r0, ResultadoSinal::Recusado { .. }));

        let r1 = encerrar_se_zylos(1, &["zylos-gateway"]);
        assert!(matches!(r1, ResultadoSinal::Recusado { .. }));
    }

    #[cfg(unix)]
    #[test]
    fn identifica_e_encerra_processo_zylos_simulado() {
        // Verifica se /bin/sleep existe; se não, pula o teste
        if !Path::new("/bin/sleep").exists() {
            eprintln!("Pulando teste: /bin/sleep não encontrado neste sistema");
            return;
        }

        let tempdir = tempfile::tempdir().expect("falha ao criar tempdir");
        // Caminho canônico: no macOS o tempdir fica em /var, que é link para /private/var,
        // e o sistema devolve o executável pelo caminho real.
        let pasta = std::fs::canonicalize(tempdir.path()).expect("tempdir canônico");
        let fake_gateway = pasta.join("zylos-gateway");
        std::fs::copy("/bin/sleep", &fake_gateway).expect("falha ao copiar /bin/sleep");

        // Torna executável (copia deve preservar, mas garantimos)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(&fake_gateway, perms).ok();
        }

        // ETXTBSY: outro teste do mesmo binário pode fazer fork enquanto a cópia ainda está
        // aberta para escrita; o filho dele herda o descritor até o exec e o nosso exec recebe
        // "Text file busy". Passa em milissegundos: tenta de novo só nesse erro.
        let mut tentativas = 0;
        let mut child = loop {
            match Command::new(&fake_gateway).arg("30").spawn() {
                Ok(c) => break c,
                Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && tentativas < 50 => {
                    tentativas += 1;
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => panic!("falha ao iniciar zylos-gateway simulado: {e}"),
            }
        };

        let pid = child.id();

        // Deve identificar como Zylos quando o nome bate. Logo depois do spawn o
        // `/proc/<pid>/exe` pode falhar por um instante (o CI de cobertura viu
        // `Alheio { exe: "" }`): a função responde "alheio" sem provar nada, que é o certo para
        // quem vai mandar sinal, e o teste espera o link aparecer (até 2 s).
        let mut id_z = identificar(pid, &["zylos-gateway"]);
        for _ in 0..100 {
            if matches!(id_z, Identidade::Zylos { .. }) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            id_z = identificar(pid, &["zylos-gateway"]);
        }
        assert_eq!(
            id_z,
            Identidade::Zylos {
                exe: fake_gateway.to_string_lossy().into_owned()
            },
            "esperado Zylos com nome correto"
        );

        // Deve identificar como Alheio quando o nome não bate
        let id_a = identificar(pid, &["outro"]);
        assert!(
            matches!(id_a, Identidade::Alheio { .. }),
            "esperado Alheio com nome errado, got {:?} (filho: {:?})",
            id_a,
            child.try_wait()
        );

        // Encerrar com nome errado deve recusar e processo continua vivo
        let r_recusado = encerrar_se_zylos(pid, &["outro"]);
        assert!(
            matches!(r_recusado, ResultadoSinal::Recusado { .. }),
            "esperado Recusado com nome errado, got {:?}",
            r_recusado
        );
        assert!(
            child.try_wait().unwrap().is_none(),
            "processo deveria continuar vivo após recusa"
        );

        // Encerrar com nome correto deve funcionar
        let r_ok = encerrar_se_zylos(pid, &["zylos-gateway"]);
        assert_eq!(r_ok, ResultadoSinal::Encerrado);

        // Aguarda até 5 segundos para o processo realmente sair
        let inicio = Instant::now();
        let timeout = Duration::from_secs(5);
        loop {
            match child.try_wait() {
                Ok(Some(_status)) => break,
                Ok(None) => {
                    if inicio.elapsed() > timeout {
                        panic!("processo não encerrou dentro de 5 segundos após SIGTERM");
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => panic!("erro ao esperar processo: {}", e),
            }
        }
    }

    #[test]
    fn descendentes_pegam_a_arvore_e_pulam_a_cadeia_de_quem_pergunta() {
        // 1 → 10 (supervisor) → 20 (gateway) → 30 → 40; 20 → 31; 10 → 11 (outro filho).
        // Quem pergunta é 50, filho de 20 (ex.: um ajudante): ele e seus pais saem.
        let t = [
            (1, 0),
            (10, 1),
            (20, 10),
            (30, 20),
            (40, 30),
            (31, 20),
            (11, 10),
            (50, 20),
        ];
        assert_eq!(descendentes(&t, 20, 50), vec![30, 31, 40]);
        assert_eq!(descendentes(&t, 40, 50), Vec::<u32>::new());
        // Laço na tabela (pid reaproveitado) não trava.
        assert_eq!(descendentes(&[(5, 6), (6, 5)], 5, 99), vec![6]);
    }

    #[test]
    fn le_linhas_pid_pai() {
        assert_eq!(
            pares_de_texto("  10   1\nlixo\n20 10\n"),
            vec![(10, 1), (20, 10)]
        );
    }

    #[cfg(unix)]
    #[test]
    fn filho_vivo_de_verdade_aparece() {
        let mut c = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .unwrap();
        let eu = std::process::id();
        match filhos_vivos(eu) {
            Filhos::Vivos(v) => assert!(v.contains(&c.id()), "{v:?}"),
            outro => panic!("esperava o sleep como filho: {outro:?}"),
        }
        let _ = c.kill();
        let _ = c.wait();
    }
}
