//! Gerenciamento de serviço do sistema (Linux, macOS e delegação para Windows).
//!
//! Este módulo cuida da instalação, remoção e controle do zylos-daemon como
//! serviço de usuário (systemd --user ou LaunchAgent). No Windows, delega
//! para `crate::servico_windows`.

use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::Command;

#[cfg(not(windows))]
use anyhow::{bail, Context};
use serde::Serialize;

/// Nome interno do serviço no Windows e base para outros SOs.
pub const NOME_SERVICO: &str = "zylos";
/// Rótulo do LaunchAgent no macOS.
// Usado só no macOS; os testes o checam em todas as plataformas.
#[cfg_attr(
    not(target_os = "macos"),
    allow(
        dead_code,
        reason = "rótulo do LaunchAgent usado só no macOS; os testes o conferem em todo sistema"
    )
)]
pub const ROTULO_LAUNCHD: &str = "dev.zylos.gateway";

/// Estado atual do serviço no sistema operacional.
#[derive(Debug, Clone, Serialize)]
pub struct EstadoServico {
    pub instalado: bool,
    pub rodando: bool,
    pub detalhe: String,
}

/// Opções para instalação do serviço.
#[derive(Debug, Clone)]
#[allow(dead_code, reason = "cada sistema usa uma parte dos campos")]
pub struct OpcoesInstalar {
    /// Caminho para o binário do zylos-daemon.
    pub executavel: PathBuf,
    /// Argumentos extras (ex: ["rodar"]).
    pub argumentos: Vec<String>,
    /// Senha para instalação como serviço de máquina no Windows (se aplicável).
    pub senha_windows: Option<String>,
    /// Conta específica no Windows (None = usuário atual).
    pub conta_windows: Option<String>,
}

// --- Delegação Windows ---

#[cfg(windows)]
pub fn instalar(o: &OpcoesInstalar) -> anyhow::Result<String> {
    crate::servico_windows::instalar(o)
}

#[cfg(windows)]
pub fn remover() -> anyhow::Result<String> {
    crate::servico_windows::remover()
}

#[cfg(windows)]
pub fn iniciar() -> anyhow::Result<String> {
    crate::servico_windows::iniciar()
}

#[cfg(windows)]
pub fn parar() -> anyhow::Result<String> {
    crate::servico_windows::parar()
}

#[cfg(windows)]
pub fn estado() -> anyhow::Result<EstadoServico> {
    crate::servico_windows::estado()
}

// --- Implementação Unix (Linux + macOS) ---

#[cfg(unix)]
pub fn instalar(o: &OpcoesInstalar) -> anyhow::Result<String> {
    #[cfg(target_os = "linux")]
    {
        instalar_systemd(o)
    }
    #[cfg(target_os = "macos")]
    {
        instalar_launchd(o)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = o;
        bail!("Instalação como serviço não suportada neste sistema operacional");
    }
}

#[cfg(unix)]
pub fn remover() -> anyhow::Result<String> {
    #[cfg(target_os = "linux")]
    {
        remover_systemd()
    }
    #[cfg(target_os = "macos")]
    {
        remover_launchd()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        bail!("Remoção de serviço não suportada neste sistema operacional");
    }
}

#[cfg(unix)]
pub fn iniciar() -> anyhow::Result<String> {
    #[cfg(target_os = "linux")]
    {
        iniciar_systemd()
    }
    #[cfg(target_os = "macos")]
    {
        iniciar_launchd()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        bail!("Controle de serviço não suportado neste sistema operacional");
    }
}

#[cfg(unix)]
pub fn parar() -> anyhow::Result<String> {
    #[cfg(target_os = "linux")]
    {
        parar_systemd()
    }
    #[cfg(target_os = "macos")]
    {
        parar_launchd()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        bail!("Controle de serviço não suportado neste sistema operacional");
    }
}

#[cfg(unix)]
pub fn estado() -> anyhow::Result<EstadoServico> {
    #[cfg(target_os = "linux")]
    {
        estado_systemd()
    }
    #[cfg(target_os = "macos")]
    {
        estado_launchd()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        bail!("Consulta de estado não suportada neste sistema operacional");
    }
}

// --- Geração de Texto (Pura) ---

/// Gera o conteúdo da unidade systemd user.
// Usado só no Linux; os testes o checam em todas as plataformas.
#[cfg_attr(
    target_os = "macos",
    allow(
        dead_code,
        reason = "unidade systemd só no Linux; os testes conferem o texto em todo sistema"
    )
)]
#[cfg_attr(
    windows,
    allow(
        dead_code,
        reason = "unidade systemd só no Linux; os testes conferem o texto em todo sistema"
    )
)]
pub fn texto_unidade_systemd(executavel: &Path, argumentos: &[String]) -> String {
    // Executável (primeira palavra): entre aspas, `\` e `"` com barra e `%` → `%%`
    // (senão é especificador), mas `$` NÃO é dobrado: o systemd (249) não desfaz `$$`
    // na primeira palavra, então o caminho ficaria errado e `systemd-analyze verify` recusa.
    fn aspas_executavel(p: &str) -> String {
        let e = p
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('%', "%%");
        format!("\"{e}\"")
    }
    // Argumentos: escape completo do systemd, inclusive `$` → `$$` (senão é variável).
    fn aspas_argumento(p: &str) -> String {
        aspas_executavel(p).replace('$', "$$")
    }
    let exec_line = std::iter::once(aspas_executavel(&executavel.display().to_string()))
        .chain(argumentos.iter().map(|p| aspas_argumento(p)))
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r#"[Unit]
Description=Zylos (gateway)
After=network.target

[Service]
Type=simple
ExecStart={exec}
Restart=on-failure
RestartSec=5
KillSignal=SIGTERM
TimeoutStopSec=20
Environment=ZYLOS_DADOS=%h/.zylos

[Install]
WantedBy=default.target
"#,
        exec = exec_line
    )
}

/// Gera o conteúdo do plist para launchd.
#[cfg_attr(
    not(target_os = "macos"),
    allow(
        dead_code,
        reason = "plist só no macOS; os testes conferem o texto em todo sistema"
    )
)]
pub fn texto_plist_launchd(executavel: &Path, argumentos: &[String], pasta_logs: &Path) -> String {
    let mut args_xml = String::new();
    args_xml.push_str(&format!(
        "        <string>{}</string>\n",
        escapar_xml(&executavel.to_string_lossy())
    ));
    for arg in argumentos {
        args_xml.push_str(&format!("        <string>{}</string>\n", escapar_xml(arg)));
    }

    let log_out = pasta_logs.join("daemon-launchd.log");
    let log_err = pasta_logs.join("daemon-launchd.log"); // Mesma saída para simplificar rotação

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{label}</string>
    <key>ProgramArguments</key>
    <array>
{args}    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
    <key>ProcessType</key>
    <string>Background</string>
    <key>StandardOutPath</key>
    <string>{stdout}</string>
    <key>StandardErrorPath</key>
    <string>{stderr}</string>
</dict>
</plist>
"#,
        label = ROTULO_LAUNCHD,
        args = args_xml.trim_end(),
        stdout = escapar_xml(&log_out.to_string_lossy()),
        stderr = escapar_xml(&log_err.to_string_lossy()),
    )
}

#[cfg_attr(
    not(target_os = "macos"),
    allow(
        dead_code,
        reason = "auxiliar do plist, só no macOS; os testes o usam em todo sistema"
    )
)]
fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

// --- Implementações Privadas Linux ---

#[cfg(target_os = "linux")]
fn instalar_systemd(o: &OpcoesInstalar) -> anyhow::Result<String> {
    use std::fs;

    let dir_servico = dirs::config_dir()
        .context("Não foi possível obter diretório de configuração do usuário")?
        .join("systemd/user");

    fs::create_dir_all(&dir_servico)
        .with_context(|| format!("Falha ao criar diretório {:?}", dir_servico))?;

    let arquivo = dir_servico.join(format!("{}.service", NOME_SERVICO));
    let conteudo = texto_unidade_systemd(&o.executavel, &o.argumentos);

    fs::write(&arquivo, conteudo.as_bytes())
        .with_context(|| format!("Falha ao escrever unidade em {:?}", arquivo))?;

    // daemon-reload
    executar_comando(
        "systemctl",
        &["--user", "daemon-reload"],
        "Recarregar unidades systemd",
    )?;

    // enable --now
    executar_comando(
        "systemctl",
        &[
            "--user",
            "enable",
            "--now",
            &format!("{}.service", NOME_SERVICO),
        ],
        "Habilitar e iniciar serviço systemd",
    )?;

    // Tentar enable-linger para funcionar sem login
    let usuario = std::env::var("USER").unwrap_or_else(|_| "$USER".into());
    let linger = Command::new("loginctl")
        .args(["enable-linger", &usuario])
        .output();

    let aviso_linger = match linger {
        Ok(out) if out.status.success() => String::new(),
        _ => format!(
            "\n⚠️  Não foi possível ativar linger automaticamente. \
             Execute 'loginctl enable-linger {}' como root para que o serviço \
             rode sem sessão ativa.",
            usuario
        ),
    };

    Ok(format!(
        "Serviço systemd instalado e iniciado com sucesso.{}",
        aviso_linger
    ))
}

#[cfg(target_os = "linux")]
fn remover_systemd() -> anyhow::Result<String> {
    let dir_servico = dirs::config_dir()
        .context("Diretório de config não encontrado")?
        .join("systemd/user");
    let arquivo = dir_servico.join(format!("{}.service", NOME_SERVICO));

    // Para e desabilita (ignora erros se já parado)
    let _ = executar_comando(
        "systemctl",
        &[
            "--user",
            "disable",
            "--now",
            &format!("{}.service", NOME_SERVICO),
        ],
        "Desabilitar serviço systemd",
    );

    if arquivo.exists() {
        std::fs::remove_file(&arquivo)
            .with_context(|| format!("Falha ao remover {:?}", arquivo))?;
    }

    let _ = executar_comando(
        "systemctl",
        &["--user", "daemon-reload"],
        "Recarregar systemd após remoção",
    );

    Ok("Serviço systemd removido.".into())
}

#[cfg(target_os = "linux")]
fn iniciar_systemd() -> anyhow::Result<String> {
    executar_comando(
        "systemctl",
        &["--user", "start", &format!("{}.service", NOME_SERVICO)],
        "Iniciar serviço systemd",
    )?;
    Ok("Serviço iniciado.".into())
}

#[cfg(target_os = "linux")]
fn parar_systemd() -> anyhow::Result<String> {
    executar_comando(
        "systemctl",
        &["--user", "stop", &format!("{}.service", NOME_SERVICO)],
        "Parar serviço systemd",
    )?;
    Ok("Serviço parado.".into())
}

#[cfg(target_os = "linux")]
fn estado_systemd() -> anyhow::Result<EstadoServico> {
    let output = Command::new("systemctl")
        .args(["--user", "is-active", &format!("{}.service", NOME_SERVICO)])
        .output()
        .context("Falha ao consultar systemctl")?;

    let status_text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let rodando = status_text == "active";

    // Verifica se está habilitado (instalado)
    let enabled_output = Command::new("systemctl")
        .args(["--user", "is-enabled", &format!("{}.service", NOME_SERVICO)])
        .output()
        .context("Falha ao consultar is-enabled")?;

    let enabled_text = String::from_utf8_lossy(&enabled_output.stdout)
        .trim()
        .to_string();
    let instalado = enabled_text == "enabled" || enabled_text == "static";

    Ok(EstadoServico {
        instalado,
        rodando,
        detalhe: if instalado {
            status_text
        } else {
            "não instalado".into()
        },
    })
}

// --- Implementações Privadas macOS ---

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "getuid não recebe argumento e nunca falha")]
fn uid_atual() -> u32 {
    // SAFETY: getuid não recebe argumentos e nunca falha.
    unsafe { libc::getuid() }
}

#[cfg(target_os = "macos")]
fn dominio_gui() -> String {
    format!("gui/{}", uid_atual())
}

#[cfg(target_os = "macos")]
fn caminho_plist() -> anyhow::Result<PathBuf> {
    let home = dirs::home_dir().context("Não foi possível obter HOME")?;
    Ok(home
        .join("Library/LaunchAgents")
        .join(format!("{}.plist", ROTULO_LAUNCHD)))
}

#[cfg(target_os = "macos")]
fn instalar_launchd(o: &OpcoesInstalar) -> anyhow::Result<String> {
    use std::fs;

    let agents_dir = dirs::home_dir()
        .context("HOME não encontrado")?
        .join("Library/LaunchAgents");
    fs::create_dir_all(&agents_dir).context("Falha ao criar ~/Library/LaunchAgents")?;

    let pasta_logs = dirs::home_dir()
        .context("HOME não encontrado")?
        .join(".zylos/logs");
    fs::create_dir_all(&pasta_logs).context("Falha ao criar pasta de logs")?;

    let plist_path = caminho_plist()?;
    let conteudo = texto_plist_launchd(&o.executavel, &o.argumentos, &pasta_logs);

    fs::write(&plist_path, conteudo.as_bytes())
        .with_context(|| format!("Falha ao escrever plist em {:?}", plist_path))?;

    // bootstrap gui/<uid> <plist>
    let dominio = dominio_gui();
    executar_comando(
        "launchctl",
        &["bootstrap", &dominio, &plist_path.to_string_lossy()],
        "Registrar LaunchAgent",
    )?;

    Ok(format!(
        "LaunchAgent {ROTULO_LAUNCHD} instalado e registrado."
    ))
}

#[cfg(target_os = "macos")]
fn remover_launchd() -> anyhow::Result<String> {
    let plist_path = caminho_plist()?;
    let dominio = dominio_gui();

    // bootout ignora erro se já descarregado
    let _ = executar_comando(
        "launchctl",
        &["bootout", &dominio, &plist_path.to_string_lossy()],
        "Descarregar LaunchAgent",
    );

    if plist_path.exists() {
        std::fs::remove_file(&plist_path)
            .with_context(|| format!("Falha ao remover {:?}", plist_path))?;
    }

    Ok("LaunchAgent removido.".into())
}

#[cfg(target_os = "macos")]
fn iniciar_launchd() -> anyhow::Result<String> {
    let alvo = format!("{}/{}", dominio_gui(), ROTULO_LAUNCHD);
    executar_comando(
        "launchctl",
        &["kickstart", "-k", &alvo],
        "Iniciar LaunchAgent",
    )?;
    Ok("Serviço iniciado via kickstart.".into())
}

#[cfg(target_os = "macos")]
fn parar_launchd() -> anyhow::Result<String> {
    let alvo = format!("{}/{}", dominio_gui(), ROTULO_LAUNCHD);
    executar_comando(
        "launchctl",
        &["kill", "SIGTERM", &alvo],
        "Parar LaunchAgent",
    )?;
    Ok("Sinal SIGTERM enviado ao serviço.".into())
}

#[cfg(target_os = "macos")]
fn estado_launchd() -> anyhow::Result<EstadoServico> {
    let alvo = format!("{}/{}", dominio_gui(), ROTULO_LAUNCHD);
    let output = Command::new("launchctl")
        .args(["print", &alvo])
        .output()
        .context("Falha ao executar launchctl print")?;

    if !output.status.success() {
        return Ok(EstadoServico {
            instalado: false,
            rodando: false,
            detalhe: "não registrado".into(),
        });
    }

    let texto = String::from_utf8_lossy(&output.stdout);
    // launchctl print mostra "state = running" ou "pid = <num>"
    let rodando =
        texto.contains("state = running") || texto.lines().any(|l| l.trim().starts_with("pid ="));
    let instalado = true; // Se print funcionou, está instalado

    let detalhe = if rodando {
        "running".into()
    } else {
        "carregado (parado)".into()
    };

    Ok(EstadoServico {
        instalado,
        rodando,
        detalhe,
    })
}

// --- Utilitário de execução ---

#[cfg(unix)]
fn executar_comando(programa: &str, args: &[&str], descricao: &str) -> anyhow::Result<()> {
    let output = Command::new(programa)
        .args(args)
        .output()
        .with_context(|| format!("Falha ao executar '{}' ({})", programa, descricao))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        bail!(
            "{} falhou (código {:?}).\nComando: {} {}\nStderr: {}\nStdout: {}",
            descricao,
            output.status.code(),
            programa,
            args.join(" "),
            stderr.trim(),
            stdout.trim()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn teste_unidade_systemd_caminho_com_espaco_e_ampersand() {
        let exe = PathBuf::from("/opt/minha pasta/app & tool/zylos-daemon");
        let args = vec!["rodar".into(), "--config=/etc/zylos/config.toml".into()];
        let texto = texto_unidade_systemd(&exe, &args);

        assert!(texto.contains(r#"ExecStart="/opt/minha pasta/app & tool/zylos-daemon" "rodar" "--config=/etc/zylos/config.toml""#));
        // No executável o `$` fica simples; no argumento ele dobra.
        let t = texto_unidade_systemd(Path::new("/x/50%$a"), &["--y=$HOME".to_string()]);
        assert!(t.contains(r#"ExecStart="/x/50%%$a" "--y=$$HOME""#), "{t}");
        assert!(texto.contains("Type=simple"));
        assert!(texto.contains("Restart=on-failure"));
        assert!(texto.contains("WantedBy=default.target"));
        assert!(texto.contains("Description=Zylos (gateway)"));
    }

    #[test]
    fn teste_plist_launchd_xml_bem_formado_e_escape() {
        let exe = PathBuf::from("/Applications/Zylos App/daemon");
        let args = vec!["rodar".into(), "arg com <tag> & \"aspas\"".into()];
        let logs = PathBuf::from("/Users/teste/.zylos/logs");
        let texto = texto_plist_launchd(&exe, &args, &logs);

        // XML bem formado: abre e fecha tags principais
        assert!(texto.starts_with("<?xml"));
        assert!(texto.contains("<plist version=\"1.0\">"));
        assert!(texto.ends_with("</plist>\n"));
        assert!(texto.contains("<dict>"));
        assert!(texto.contains("</dict>"));
        assert!(texto.contains("<array>"));
        assert!(texto.contains("</array>"));

        // Escapes corretos
        assert!(texto.contains("&lt;tag&gt;"));
        assert!(texto.contains("&amp;"));
        assert!(texto.contains("&quot;aspas&quot;"));
        assert!(texto.contains("/Applications/Zylos App/daemon"));
        assert!(texto.contains("daemon-launchd.log"));
        assert!(texto.contains("<key>RunAtLoad</key>"));
        assert!(texto.contains("<key>ProcessType</key>"));
        assert!(texto.contains("<string>Background</string>"));
    }

    #[test]
    fn teste_plist_sem_argumentos_extras() {
        let exe = PathBuf::from("/usr/local/bin/zylos-daemon");
        let logs = PathBuf::from("/tmp/logs");
        let texto = texto_plist_launchd(&exe, &[], &logs);

        // Deve conter apenas o executável no array
        assert!(texto.contains("<array>"));
        assert!(texto.contains("/usr/local/bin/zylos-daemon"));
        assert!(texto.contains("</array>"));
    }
}
