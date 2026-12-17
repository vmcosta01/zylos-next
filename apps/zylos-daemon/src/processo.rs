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
#[allow(
    unsafe_code,
    reason = "proc_pidpath grava num buffer fixo de 4096, como a Apple documenta"
)]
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
#[allow(unsafe_code, reason = "kill com sinal 0 só testa se o processo existe")]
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
#[allow(
    unsafe_code,
    reason = "OpenProcess com acesso limitado; handle nulo é conferido antes do uso"
)]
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
#[allow(
    unsafe_code,
    reason = "SIGTERM só depois de confirmar que o PID é do zylos"
)]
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
#[allow(
    unsafe_code,
    reason = "handle com PROCESS_TERMINATE aberto depois de conferir a identidade do PID"
)]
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

    /// Processo falso do teste abaixo: o próprio binário de testes, rodando só este teste com a
    /// variável ligada, fica dormindo. Sem a variável não faz nada.
    #[cfg(unix)]
    #[test]
    fn dorme_como_gateway_falso() {
        if std::env::var("ZYLOS_TESTE_DORMIR").is_ok() {
            std::thread::sleep(Duration::from_secs(30));
        }
    }

    #[cfg(unix)]
    #[test]
    fn identifica_e_encerra_processo_zylos_simulado() {
        // O processo falso é o próprio binário de testes com o nome `zylos-gateway`. Antes era
        // uma cópia de /bin/sleep, mas no Ubuntu 26.04 (coreutils em Rust) ele é um binário
        // único que escolhe o utilitário pelo nome: chamado de `zylos-gateway`, saía na hora e
        // o teste caía às vezes (exe ilegível de um zumbi, ou processo já morto na recusa).
        let exe = std::env::current_exe().expect("binário de testes");
        let tempdir = tempfile::tempdir().expect("falha ao criar tempdir");
        // Caminho canônico: no macOS a pasta pode passar por link (/var → /private/var), e o
        // sistema devolve o executável pelo caminho real.
        let pasta = std::fs::canonicalize(tempdir.path()).expect("tempdir canônico");
        let fake_gateway = pasta.join("zylos-gateway");
        // Cópia, não link físico: com link físico o macOS pode devolver o outro nome do arquivo.
        std::fs::copy(&exe, &fake_gateway).expect("falha ao copiar o binário de testes");

        // ETXTBSY: outro teste do mesmo binário pode fazer fork enquanto a cópia ainda está
        // aberta para escrita; o filho dele herda o descritor até o exec e o nosso exec recebe
        // "Text file busy". Passa em milissegundos: tenta de novo só nesse erro.
        let mut tentativas = 0;
        let mut child = loop {
            match Command::new(&fake_gateway)
                .args([
                    "--exact",
                    "processo::tests::dorme_como_gateway_falso",
                    "--test-threads=1",
                ])
                .env("ZYLOS_TESTE_DORMIR", "1")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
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
}
