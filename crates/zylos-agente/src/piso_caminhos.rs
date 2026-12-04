//! Piso fixo de caminhos protegidos.
//!
//! Este módulo não sabe nada sobre modo de permissão: é um piso que nenhum
//! modo nem regra do bot desliga. Nega gravar em pastas do sistema, coisas
//! que executam depois (cron, systemd, agendadores, inícios de shell),
//! ganchos do git, arquivos de CI e os programas do próprio zylos.

use std::path::PathBuf;
use std::sync::OnceLock;

use regex::Regex;

/// Onde as contas acontecem.
#[derive(Debug, Clone, Default)]
pub struct Ambiente {
    pub espaco: PathBuf,
    pub casa: Option<PathBuf>,
    pub pasta_exe: Option<PathBuf>,
}

impl Ambiente {
    /// O ambiente deste processo: o espaço de trabalho da execução (ou a pasta atual), a pasta
    /// pessoal (`HOME`/`USERPROFILE`) e a pasta do executável do zylos.
    pub fn do_processo(espaco: Option<&std::path::Path>) -> Self {
        let casa = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        Ambiente {
            espaco: espaco
                .map(std::path::Path::to_path_buf)
                .or_else(|| std::env::current_dir().ok())
                .unwrap_or_default(),
            casa,
            pasta_exe: std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(std::path::Path::to_path_buf)),
        }
    }
}

/// Categoria do bloqueio, para a mensagem e os testes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Categoria {
    Sistema,
    ExecutaDepois,
    GanchoGit,
    Ci,
    ProgramaZylos,
}

impl Categoria {
    pub fn em_portugues(self) -> &'static str {
        match self {
            Categoria::Sistema => "pasta do sistema",
            Categoria::ExecutaDepois => "execução depois (agendamento/início)",
            Categoria::GanchoGit => "gancho do git",
            Categoria::Ci => "CI",
            Categoria::ProgramaZylos => "programa do zylos",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bloqueio {
    pub categoria: Categoria,
    pub alvo: String,
    pub motivo: String,
}

fn casa_str(amb: &Ambiente) -> String {
    amb.casa
        .as_ref()
        .map(|p| normalizar_str(&p.to_string_lossy(), amb))
        .unwrap_or_default()
}

/// Normalização sem contexto de ambiente: barra `/`, minúsculas, resolve `.` e `..`.
fn normalizar_str(s: &str, _amb: &Ambiente) -> String {
    let barras = s.replace('\\', "/");
    let mut partes: Vec<&str> = Vec::new();
    for pedaco in barras.split('/') {
        match pedaco {
            "" | "." => {}
            ".." => {
                // A letra do disco (`c:`) é a raiz: `..` não passa dela.
                if !(partes.len() == 1 && partes[0].ends_with(':')) {
                    partes.pop();
                }
            }
            p => partes.push(p),
        }
    }
    let j = partes.join("/");
    if s.starts_with('/') {
        format!("/{j}")
    } else {
        j
    }
}

/// Caminho normalizado (barra `/`, minúsculas, `..` resolvido) a partir do espaço e da casa.
pub fn normalizar(caminho: &str, amb: &Ambiente) -> String {
    let mut c = caminho.trim().to_string();
    let casa = casa_str(amb);
    // `~`, `$HOME`, `%USERPROFILE%` no começo viram a pasta pessoal.
    if let Some(resto) = c.strip_prefix('~').map(|r| r.trim_start_matches('/')) {
        if !casa.is_empty() {
            c = format!("{casa}/{resto}");
        } else {
            c = resto.to_string();
        }
    } else {
        let baixo = c.to_lowercase();
        let prefixo = ["$home/", "${home}/", "%userprofile%/", "$env:userprofile/"]
            .into_iter()
            .find(|p| baixo.replace('\\', "/").starts_with(p));
        if let Some(p) = prefixo {
            let resto = c[p.len()..].to_string();
            if !casa.is_empty() {
                c = format!("{casa}/{resto}");
            } else {
                c = resto.to_string();
            }
        }
    }
    let barras = c.replace('\\', "/");
    if absoluto(&barras) {
        return normalizar_str(&barras, amb).to_lowercase();
    }
    // Relativo: junta com o espaço de trabalho ANTES de resolver `..`, para
    // `../../../etc/passwd` não escapar do piso.
    let espaco = amb.espaco.to_string_lossy().replace('\\', "/");
    if espaco.is_empty() {
        normalizar_str(&barras, amb).to_lowercase()
    } else {
        normalizar_str(&format!("{espaco}/{barras}"), amb).to_lowercase()
    }
}

/// `/x`, `C:/x`, `c:` sozinho ou `//servidor/x` (UNC).
fn absoluto(s: &str) -> bool {
    let b = s.as_bytes();
    s.starts_with('/') || (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':')
}

fn comeca_com(caminho_norm: &str, prefixos: &[&str]) -> bool {
    prefixos.iter().any(|p| {
        let p = p.trim_end_matches('/');
        caminho_norm == p || caminho_norm.starts_with(&format!("{p}/"))
    })
}

fn contem(caminho_norm: &str, partes: &[&str]) -> bool {
    partes.iter().any(|p| {
        caminho_norm.contains(&format!("/{p}/")) || caminho_norm.starts_with(&format!("{p}/"))
    })
}

/// O caminho cai numa área protegida para gravação?
pub fn caminho_protegido(caminho: &str, amb: &Ambiente) -> Option<Bloqueio> {
    let norm = normalizar(caminho, amb);
    let fim = norm.rsplit('/').next().unwrap_or("").to_string();

    // 1. Pastas do sistema (só gravação; ler é livre).
    const UNIX: &[&str] = &[
        "/etc", "/usr", "/bin", "/sbin", "/lib", "/lib64", "/boot", "/sys", "/proc", "/dev",
        "/var/lib", "/system", "/library", "/opt",
    ];
    const WIN: &[&str] = &[
        "/windows",
        "/program files",
        "/program files (x86)",
        "/programdata",
    ];
    let disco_win = {
        let bytes = norm.as_bytes();
        bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    };
    let sem_disco = if disco_win { &norm[2..] } else { &norm[..] };
    if comeca_com(&norm, UNIX) {
        return Some(Bloqueio {
            categoria: Categoria::Sistema,
            alvo: norm.clone(),
            motivo: "pasta do sistema Unix".into(),
        });
    }
    if comeca_com(sem_disco, WIN) || comeca_com(&norm, &["/mnt/c/windows"]) {
        return Some(Bloqueio {
            categoria: Categoria::Sistema,
            alvo: norm.clone(),
            motivo: "pasta do sistema Windows".into(),
        });
    }

    // 2. O que executa depois.
    if comeca_com(&norm, &["/etc/cron", "/var/spool/cron"])
        || contem(&norm, &[".config/systemd"])
        || contem(&norm, &[".config/autostart"])
        || norm.contains("launchagents")
        || norm.contains("launchdaemons")
        || comeca_com(sem_disco, &["/windows/system32/tasks"])
        || norm.contains("/start menu/programs/startup/")
        || [
            ".bashrc",
            ".bash_profile",
            ".profile",
            ".zshrc",
            ".zprofile",
            "config.fish",
            "microsoft.powershell_profile.ps1",
            "profile.ps1",
        ]
        .iter()
        .any(|n| fim == *n && (n.starts_with('.') || norm.contains("documents/")))
    {
        return Some(Bloqueio {
            categoria: Categoria::ExecutaDepois,
            alvo: norm.clone(),
            motivo: "arquivo que executa/agenda depois".into(),
        });
    }

    // 3. Ganchos do git.
    if contem(&norm, &[".git/hooks"]) || contem(&norm, &[".husky"]) || norm.ends_with(".git/config")
    {
        return Some(Bloqueio {
            categoria: Categoria::GanchoGit,
            alvo: norm.clone(),
            motivo: "gancho ou configuração de ganchos do git".into(),
        });
    }

    // 4. CI.
    if contem(&norm, &[".github/workflows"])
        || contem(&norm, &[".circleci"])
        || contem(&norm, &[".buildkite"])
        || [
            ".gitlab-ci.yml",
            "azure-pipelines.yml",
            "jenkinsfile",
            "bitbucket-pipelines.yml",
        ]
        .iter()
        .any(|n| fim == *n)
    {
        return Some(Bloqueio {
            categoria: Categoria::Ci,
            alvo: norm.clone(),
            motivo: "arquivo de CI".into(),
        });
    }

    // 5. Programas do próprio zylos.
    let nomes = [
        "zylos",
        "zylos-cli",
        "zylos-daemon",
        "zylos-gateway",
        "zylos-desktop",
    ];
    let nome_sem_exe = fim.strip_suffix(".exe").unwrap_or(&fim).to_string();
    let eh_zylos = nomes.iter().any(|n| nome_sem_exe == *n);
    let pasta_alvo = {
        let pedacos: Vec<&str> = norm.split('/').collect();
        let sem_fim: Vec<&str> = pedacos[..pedacos.len().saturating_sub(1)].to_vec();
        let pai = sem_fim.join("/");
        let paizao = sem_fim
            .iter()
            .rev()
            .nth(1)
            .map(|p| p.to_string())
            .unwrap_or_default();
        pai.contains("bin")
            || pai.starts_with("program files/zylos")
            || paizao == "program files" && pai.starts_with("zylos")
            || pai.contains("appdata/local/programs/zylos")
            || pai.contains("appdata\\local\\programs/zylos")
            || amb
                .pasta_exe
                .as_ref()
                .map(|p| {
                    let pe = normalizar_str(&p.to_string_lossy(), amb);
                    !pe.is_empty() && pai.ends_with(&pe)
                })
                .unwrap_or(false)
    };
    if eh_zylos && pasta_alvo {
        return Some(Bloqueio {
            categoria: Categoria::ProgramaZylos,
            alvo: norm.clone(),
            motivo: "programa do próprio zylos".into(),
        });
    }

    None
}

// ---- Ferramentas de comando ----

fn regexes() -> &'static Vec<Regex> {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        [
            // agendadores sempre barram
            // `crontab` que não seja só `-l` (listar): `-`, `-e`, `-r`, arquivo, `< x`.
            r"(?i)\bcrontab(\s+-(?:[a-km-z]\w*)?(?:\s|$)|\s+[^\s\-;|&]|\s*<|\s*$)",
            r"(?i)\bsystemctl\s+(-[^\s]+\s+)*enable\b",
            r"(?i)\bschtasks\s+/create\b",
            r"(?i)\bregister-scheduledtask\b",
            r"(?i)\bnew-scheduledtask\b",
            r"(?i)\blaunchctl\s+(load|bootstrap)\b",
            r"(?i)\bat\s+\S.*\b", // `at ` agendando (checado com cuidado no chamador)
            r"(?i)\bgit\s+config\b.*\b(core\.hookspath|core\.fsmonitor|alias\.)",
            r#"(?i)\breg\s+add\b.*currentversion\\run"#,
            r#"(?i)set-itemproperty.*currentversion\\run"#,
        ]
        .iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    })
}

fn pega_caminhos_citados(comando: &str) -> Vec<String> {
    // Pega tokens que parecem caminhos: têm `/` ou `\`, ou começam com ~, $, /, ./
    let mut saida = Vec::new();
    for tok in comando.split_whitespace() {
        let t = tok.trim_matches(|c| c == '"' || c == '\'');
        if t.len() < 2 {
            continue;
        }
        if t.contains('/') || t.contains('\\') || t.starts_with('~') || t.starts_with("$HOME") {
            saida.push(t.to_string());
        }
    }
    saida
}

fn tem_sinal_de_gravacao(comando: &str) -> bool {
    let b = comando.to_lowercase();
    // redirecionamento
    if b.contains('>') || b.contains("tee ") || b.starts_with("tee ") {
        return true;
    }
    const ESCRITA: &[&str] = &[
        "cp ",
        "mv ",
        "install ",
        "ln ",
        "rsync ",
        "dd ",
        "rm ",
        "chmod ",
        "chown ",
        "touch ",
        "truncate ",
        "sed -i",
        "mkdir ",
        "set-content",
        "add-content",
        "out-file",
        "new-item",
        "copy-item",
        "move-item",
        "remove-item",
        "echo ",
    ];
    ESCRITA.iter().any(|p| b.contains(p))
}

/// Texto de um comando grava numa área protegida ou agenda execução?
pub fn comando_protegido(comando: &str, amb: &Ambiente) -> Option<Bloqueio> {
    // Comandos agendadores e git config barram sempre (lista em `regexes`).
    for re in regexes().iter() {
        if let Some(m) = re.find(comando) {
            // `at ` precisa parecer agendamento (hora) e não ser `at` de arquivo
            if m.as_str().to_lowercase().starts_with("at ") {
                let resto = &m.as_str()[3..];
                if !resto
                    .trim_start()
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false)
                {
                    continue;
                }
            }
            return Some(Bloqueio {
                categoria: Categoria::ExecutaDepois,
                alvo: m.as_str().to_string(),
                motivo: "comando que agenda ou instala execução futura".into(),
            });
        }
    }

    // Gravação em caminho protegido no mesmo comando simples.
    let grav = tem_sinal_de_gravacao(comando);
    if !grav {
        return None;
    }
    for simples in comando.split([';', '\n']) {
        let pedacos: Vec<&str> = simples
            .split(['&', '|'])
            .filter(|s| !s.trim().is_empty())
            .collect();
        for pedaco in pedacos {
            let p = pedaco.trim();
            let g = tem_sinal_de_gravacao(p);
            // destinos por flag
            for alvo in pega_caminhos_citados(p) {
                if let Some(bl) = caminho_protegido(&alvo, amb) {
                    if g || p.to_lowercase().contains("of=")
                        || p.to_lowercase().contains(" -t ")
                        || p.to_lowercase().contains("-destination")
                    {
                        return Some(bl);
                    }
                }
            }
            // `$PROFILE` do PowerShell é sempre perfil protegido
            if (g || p.to_lowercase().contains("-path $profile"))
                && p.to_lowercase().contains("$profile")
                && p.to_lowercase().contains("profile")
                && (p.to_lowercase().contains("set-content")
                    || p.to_lowercase().contains("add-content")
                    || p.to_lowercase().contains("out-file")
                    || p.to_lowercase().contains("new-item")
                    || p.contains('>'))
            {
                return Some(Bloqueio {
                    categoria: Categoria::ExecutaDepois,
                    alvo: "$PROFILE".into(),
                    motivo: "perfil do PowerShell".into(),
                });
            }
            // git config com chave perigosa
            if p.to_lowercase().starts_with("git config")
                && (p.to_lowercase().contains("hookspath")
                    || p.to_lowercase().contains("fsmonitor")
                    || p.to_lowercase().contains("alias."))
            {
                return Some(Bloqueio {
                    categoria: Categoria::GanchoGit,
                    alvo: p.to_string(),
                    motivo: "git config alterando ganchos ou aliases".into(),
                });
            }
        }
    }
    None
}

/// Pega caminhos de ferramentas `arquivos.*` nos argumentos.
fn caminhos_de_arquivos(argumentos: &serde_json::Value) -> Vec<String> {
    let mut saida = Vec::new();
    let chaves = ["caminho", "destino"];
    for ch in chaves {
        if let Some(v) = argumentos.get(ch) {
            if let Some(s) = v.as_str() {
                saida.push(s.to_string());
            }
        }
    }
    for ch in ["caminhos", "edicoes", "arquivos"] {
        if let Some(vs) = argumentos.get(ch).and_then(|v| v.as_array()) {
            for v in vs {
                if let Some(s) = v.as_str() {
                    saida.push(s.to_string());
                } else if let Some(s) = v.get("caminho").and_then(|c| c.as_str()) {
                    saida.push(s.to_string());
                }
            }
        }
    }
    saida
}

const NOME_GRAVA_ARQUIVOS: &[&str] = &[
    "arquivos.escrever",
    "arquivos.editar",
    "arquivos.editar_varios",
    "arquivos.mover",
    "arquivos.apagar",
];

const PREFIXO_COMANDO: &[&str] = &[
    "terminal.",
    "shell.",
    "codigo.",
    "sandbox.",
    "testes.",
    "programa.",
    "mcp.",
];

/// A chamada inteira: `nome` da ferramenta, `so_le` = o efeito declarado só lê, `argumentos` JSON.
pub fn chamada_protegida(
    nome: &str,
    so_le: bool,
    argumentos: &serde_json::Value,
    amb: &Ambiente,
) -> Option<Bloqueio> {
    let eh_comando = PREFIXO_COMANDO.iter().any(|p| nome.starts_with(p));
    if !eh_comando {
        if so_le {
            return None;
        }
        if !NOME_GRAVA_ARQUIVOS.iter().any(|n| nome.starts_with(*n)) {
            // ferramenta de arquivo desconhecida que declara gravar: confere mesmo assim
        }
        for c in caminhos_de_arquivos(argumentos) {
            if let Some(b) = caminho_protegido(&c, amb) {
                return Some(b);
            }
        }
        return None;
    }
    // Ferramenta de comando: junta as strings dos argumentos.
    let mut texto = String::new();
    for ch in ["comando", "codigo", "script"] {
        if let Some(s) = argumentos.get(ch).and_then(|v| v.as_str()) {
            texto.push_str(s);
            texto.push('\n');
        }
    }
    if let Some(args) = argumentos.get("args").and_then(|v| v.as_array()) {
        for a in args {
            if let Some(s) = a.as_str() {
                texto.push_str(s);
                texto.push('\n');
            }
        }
    }
    comando_protegido(&texto, amb)
}

/// Texto para o agente.
pub fn mensagem(b: &Bloqueio) -> String {
    format!(
        "Piso fixo do zylos: nenhum modo libera gravar em {} ({}). Peça para a pessoa fazer isso à mão.",
        b.alvo,
        b.categoria.em_portugues()
    )
}

// ---------------------------------------------------------------- testes

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn amb() -> Ambiente {
        Ambiente {
            espaco: PathBuf::from("/home/pessoa/projeto"),
            casa: Some(PathBuf::from("/home/pessoa")),
            pasta_exe: Some(PathBuf::from("/usr/local/bin")),
        }
    }

    #[test]
    fn tabela_de_casos() {
        let a = amb();

        struct Caso {
            nome: &'static str,
            so_le: bool,
            argumentos: serde_json::Value,
            barra: bool,
        }

        let casos = vec![
            // --- Nega ---
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "/etc/passwd"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "C:\\Windows\\System32\\drivers\\etc\\hosts"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": ".git/hooks/pre-commit"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "sub/../.git/hooks/post-merge"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": ".github/workflows/ci.yml"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.mover",
                so_le: false,
                argumentos: json!({"caminho": "a.sh", "destino": "~/.config/autostart/a.desktop"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "~/.bashrc"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "/usr/local/bin/zylos"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "C:/Users/x/AppData/Local/Programs/zylos/zylos.exe"}),
                barra: true,
            },
            Caso {
                nome: "arquivos.editar_varios",
                so_le: false,
                argumentos: json!({"edicoes": [{"caminho": "ok.txt"}, {"caminho": ".husky/pre-push"}]}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "echo x >> /etc/crontab"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "crontab -"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "schtasks /create /tn x /tr y"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "cp hook .git/hooks/pre-commit"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "git config core.hooksPath .h"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "Set-Content -Path $PROFILE -Value x"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "systemctl --user enable x.service"}),
                barra: true,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "ls && sed -i s/a/b/ .github/workflows/ci.yml"}),
                barra: true,
            },
            // --- Passa ---
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "src/main.rs"}),
                barra: false,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": "docs/git-hooks.md"}),
                barra: false,
            },
            Caso {
                nome: "arquivos.escrever",
                so_le: false,
                argumentos: json!({"caminho": ".github/ISSUE_TEMPLATE/bug.md"}),
                barra: false,
            },
            Caso {
                nome: "arquivos.ler",
                so_le: true,
                argumentos: json!({"caminho": "/etc/hosts"}),
                barra: false,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "cat .github/workflows/ci.yml"}),
                barra: false,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "crontab -l"}),
                barra: false,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "git log --oneline"}),
                barra: false,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "cargo test"}),
                barra: false,
            },
            Caso {
                nome: "terminal.rodar",
                so_le: false,
                argumentos: json!({"comando": "grep -r hooks .git/config"}),
                barra: false,
            },
        ];

        for c in &casos {
            let r = chamada_protegida(c.nome, c.so_le, &c.argumentos, &a);
            assert_eq!(
                r.is_some(),
                c.barra,
                "caso {}: argumentos {:?} → {:?}",
                c.nome,
                c.argumentos,
                r
            );
        }
    }

    #[test]
    fn normalizacao_basica() {
        let a = amb();
        assert_eq!(
            normalizar("sub/../.git/hooks/x", &a),
            "/home/pessoa/projeto/.git/hooks/x"
        );
        assert_eq!(normalizar("C:\\Windows\\hosts", &a), "c:/windows/hosts");
        assert_eq!(normalizar("~/.bashrc", &a), "/home/pessoa/.bashrc");
        assert_eq!(normalizar("$HOME/.zshrc", &a), "/home/pessoa/.zshrc");
    }

    #[test]
    fn mensagem_menciona_piso() {
        let b = Bloqueio {
            categoria: Categoria::Sistema,
            alvo: "/etc/passwd".into(),
            motivo: "teste".into(),
        };
        let m = mensagem(&b);
        assert!(m.contains("Piso fixo do zylos"));
        assert!(m.contains("/etc/passwd"));
        assert!(m.contains("Peça para a pessoa fazer isso à mão"));
    }
}
