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
        .map(|p| normalizar_str(&p.to_string_lossy()))
        .unwrap_or_default()
}

/// Normalização sem contexto de ambiente: barra `/`, minúsculas, resolve `.` e `..`.
fn normalizar_str(s: &str) -> String {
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

/// Prefixo de um caminho na pasta pessoal quando ela é desconhecida (sem `HOME`): o piso
/// bloqueia por precaução em vez de tratar `~/.bashrc` como relativo ao espaço.
const CASA_DESCONHECIDA: &str = "<casa-desconhecida>";

/// Caminho normalizado (barra `/`, minúsculas, `..` resolvido) a partir do espaço e da casa.
pub fn normalizar(caminho: &str, amb: &Ambiente) -> String {
    let mut c = caminho.trim().to_string();
    let casa = casa_str(amb);
    // `~`, `$HOME`, `%USERPROFILE%` no começo viram a pasta pessoal.
    if let Some(resto) = c.strip_prefix('~').map(|r| r.trim_start_matches('/')) {
        if casa.is_empty() {
            return format!("{CASA_DESCONHECIDA}/{}", resto.to_lowercase());
        }
        c = format!("{casa}/{resto}");
    } else {
        let baixo = c.to_lowercase();
        let prefixo = ["$home/", "${home}/", "%userprofile%/", "$env:userprofile/"]
            .into_iter()
            .find(|p| baixo.replace('\\', "/").starts_with(p));
        if let Some(p) = prefixo {
            let resto = c[p.len()..].to_string();
            if casa.is_empty() {
                return format!("{CASA_DESCONHECIDA}/{}", resto.to_lowercase());
            }
            c = format!("{casa}/{resto}");
        }
    }
    let barras = c.replace('\\', "/");
    if absoluto(&barras) {
        return normalizar_str(&barras).to_lowercase();
    }
    // Relativo: junta com o espaço de trabalho ANTES de resolver `..`, para
    // `../../../etc/passwd` não escapar do piso.
    let espaco = amb.espaco.to_string_lossy().replace('\\', "/");
    if espaco.is_empty() {
        normalizar_str(&barras).to_lowercase()
    } else {
        normalizar_str(&format!("{espaco}/{barras}")).to_lowercase()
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

    // 0. Pasta pessoal desconhecida: não dá para saber se é um perfil de shell.
    if norm.starts_with(CASA_DESCONHECIDA) {
        return Some(Bloqueio {
            categoria: Categoria::ExecutaDepois,
            alvo: caminho.trim().to_string(),
            motivo: "caminho na pasta pessoal, que este processo não conhece".into(),
        });
    }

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
    // WSL: `/mnt/c/...` é o disco C: do Windows e segue as mesmas regras.
    let wsl = {
        let b = norm.as_bytes();
        norm.starts_with("/mnt/")
            && b.len() >= 6
            && b[5].is_ascii_alphabetic()
            && (b.len() == 6 || b[6] == b'/')
    };
    let sem_disco = if disco_win {
        &norm[2..]
    } else if wsl {
        &norm[6..]
    } else {
        &norm[..]
    };
    if comeca_com(&norm, UNIX) {
        return Some(Bloqueio {
            categoria: Categoria::Sistema,
            alvo: norm.clone(),
            motivo: "pasta do sistema Unix".into(),
        });
    }
    if comeca_com(sem_disco, WIN) {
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
        .any(|n| fim == *n)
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
        sem_fim.iter().any(|c| *c == "bin" || *c == "sbin")
            || pai.starts_with("program files/zylos")
            || paizao == "program files" && pai.starts_with("zylos")
            || pai.contains("appdata/local/programs/zylos")
            || amb
                .pasta_exe
                .as_ref()
                .map(|p| {
                    let pe = normalizar_str(&p.to_string_lossy()).to_lowercase();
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

/// Padrões que barram em qualquer lugar do texto (agendadores, registro, git).
fn regexes() -> &'static Vec<Regex> {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        [
            r"(?i)\bsystemctl\s+(-[^\s]+\s+)*enable\b",
            r"(?i)\bschtasks\s+/create\b",
            r"(?i)\bregister-scheduledtask\b",
            r"(?i)\bnew-scheduledtask\b",
            r"(?i)\blaunchctl\s+(load|bootstrap)\b",
            r"(?i)\bgit\s+config\b.*\b(core\.hookspath|core\.fsmonitor|alias\.)",
            r"(?i)\bgit\s+(-c\s+\S+\s+)*-c\s+core\.(hookspath|fsmonitor)",
            r#"(?i)\breg\s+add\b.*currentversion\\run"#,
            r#"(?i)set-itemproperty.*currentversion\\run"#,
        ]
        .iter()
        .filter_map(|p| Regex::new(p).ok())
        .collect()
    })
}

/// Hora do `at` (`at 10:30`, `at now`, `at noon`, `at 9pm`...).
fn hora_do_at(palavra: &str) -> bool {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(now|noon|midnight|teatime|tomorrow|\d{1,2}([:.]\d{2})?(am|pm)?)$").ok()
    })
    .as_ref()
    .is_some_and(|re| re.is_match(palavra))
}

/// Divide o comando em comandos simples (por `;`, quebra de linha, `&&`, `||`, `|`, `&`
/// fora de aspas) e cada um em palavras, já sem as aspas. Redirecionamentos (`>`, `>>`,
/// `2>`) viram palavras próprias.
fn dividir_comando(comando: &str) -> Vec<Vec<String>> {
    let mut comandos: Vec<Vec<String>> = Vec::new();
    let mut atual: Vec<String> = Vec::new();
    let mut palavra = String::new();
    let mut tem_palavra = false;
    let mut aspas: Option<char> = None;
    let mut chars = comando.chars().peekable();
    let fechar = |palavra: &mut String, tem: &mut bool, atual: &mut Vec<String>| {
        if *tem {
            atual.push(std::mem::take(palavra));
            *tem = false;
        }
    };
    while let Some(c) = chars.next() {
        if let Some(q) = aspas {
            if c == q {
                aspas = None;
            } else {
                palavra.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                aspas = Some(c);
                tem_palavra = true;
            }
            ';' | '\n' | '&' | '|' => {
                // `>&1`/`2>&1` não separam: o `&` faz parte do redirecionamento.
                if c == '&' && palavra.ends_with('>') {
                    palavra.push(c);
                    continue;
                }
                fechar(&mut palavra, &mut tem_palavra, &mut atual);
                if !atual.is_empty() {
                    comandos.push(std::mem::take(&mut atual));
                }
            }
            '>' => {
                // `2>` e `>>` grudam no número/sinal anterior; o destino vira palavra seguinte.
                if !palavra.chars().all(|x| x.is_ascii_digit() || x == '>') {
                    fechar(&mut palavra, &mut tem_palavra, &mut atual);
                }
                palavra.push('>');
                tem_palavra = true;
                if chars.peek() != Some(&'>') && chars.peek() != Some(&'&') {
                    fechar(&mut palavra, &mut tem_palavra, &mut atual);
                }
            }
            c if c.is_whitespace() => fechar(&mut palavra, &mut tem_palavra, &mut atual),
            c => {
                palavra.push(c);
                tem_palavra = true;
            }
        }
    }
    fechar(&mut palavra, &mut tem_palavra, &mut atual);
    if !atual.is_empty() {
        comandos.push(atual);
    }
    comandos
}

/// Nome do programa sem pasta e sem `.exe`, em minúsculas.
fn programa(palavra: &str) -> String {
    let p = palavra.replace('\\', "/");
    let nome = p.rsplit('/').next().unwrap_or("").to_lowercase();
    nome.strip_suffix(".exe").unwrap_or(&nome).to_string()
}

fn parece_caminho(t: &str) -> bool {
    t.len() >= 2
        && (t.contains('/')
            || t.contains('\\')
            || t.starts_with('~')
            || t.to_lowercase().starts_with("$home")
            || t.to_lowercase().starts_with("${home}")
            || t.starts_with('.'))
}

/// Destinos de gravação de um comando simples (palavras já sem aspas).
fn destinos(palavras: &[String]) -> Vec<String> {
    let mut saida = Vec::new();
    // Redirecionamentos em qualquer ponto: `> x`, `>> x`, `2> x`. `>&2` e `/dev/null` não gravam.
    let mut resto: Vec<&String> = Vec::new();
    let mut i = 0;
    while i < palavras.len() {
        let w = &palavras[i];
        if !w.is_empty()
            && w.trim_start_matches(|c: char| c.is_ascii_digit())
                .starts_with('>')
        {
            if w.ends_with('&') || w.contains(">&") {
                i += 1; // `>&2`, `2>&1`: o destino é um descritor
                continue;
            }
            if let Some(alvo) = palavras.get(i + 1) {
                if !alvo.starts_with('&')
                    && alvo != "/dev/null"
                    && !alvo.eq_ignore_ascii_case("nul")
                {
                    saida.push(alvo.clone());
                }
            }
            i += 2;
            continue;
        }
        resto.push(w);
        i += 1;
    }
    // Tira `sudo`/`doas`/`env` e as opções deles.
    let mut k = 0;
    while k < resto.len() && matches!(programa(resto[k]).as_str(), "sudo" | "doas" | "env") {
        k += 1;
        while k < resto.len() && (resto[k].starts_with('-') || resto[k].contains('=')) {
            k += 1;
        }
    }
    let Some(prog) = resto.get(k).map(|p| programa(p)) else {
        return saida;
    };
    let args: Vec<&String> = resto[k + 1..].to_vec();
    match prog.as_str() {
        // Cópia: só o DESTINO grava (`-t DIR`, `--target-directory=DIR` ou o último argumento).
        "cp" | "mv" | "install" | "rsync" | "copy-item" | "move-item" => {
            let mut alvo: Option<String> = None;
            let mut j = 0;
            while j < args.len() {
                let a = args[j].as_str();
                let baixo = a.to_lowercase();
                if a == "-t" || baixo == "--target-directory" || baixo == "-destination" {
                    alvo = args.get(j + 1).map(|s| s.to_string());
                    j += 2;
                    continue;
                }
                if let Some(v) = a.strip_prefix("--target-directory=") {
                    alvo = Some(v.to_string());
                }
                j += 1;
            }
            let ultimo = args
                .iter()
                .rev()
                .find(|a| !a.starts_with('-'))
                .map(|s| s.to_string());
            if let Some(a) = alvo.or(ultimo) {
                saida.push(a);
            }
        }
        "dd" => saida.extend(
            args.iter()
                .filter_map(|a| a.strip_prefix("of="))
                .map(str::to_string),
        ),
        "tee" | "ln" | "rm" | "chmod" | "chown" | "touch" | "truncate" | "mkdir" | "sed"
        | "set-content" | "add-content" | "out-file" | "new-item" | "remove-item" => {
            if prog == "sed" && !args.iter().any(|a| a.starts_with("-i")) {
                return saida;
            }
            saida.extend(
                args.iter()
                    .filter(|a| !a.starts_with('-') && parece_caminho(a))
                    .map(|s| s.to_string()),
            );
        }
        _ => {}
    }
    saida
}

/// `crontab` só passa como listagem pura: `crontab -l` ou `crontab -u USUÁRIO -l`.
fn crontab_so_lista(palavras: &[String]) -> bool {
    if palavras.first().map(|p| programa(p)) != Some("crontab".into()) {
        return false;
    }
    let mut args = palavras[1..].iter().map(String::as_str);
    let mut listou = false;
    while let Some(a) = args.next() {
        match a {
            "-l" if !listou => listou = true,
            "-u" => {
                if args.next().is_none() {
                    return false;
                }
            }
            _ => return false,
        }
    }
    listou
}

/// Texto de um comando grava numa área protegida ou agenda execução?
pub fn comando_protegido(comando: &str, amb: &Ambiente) -> Option<Bloqueio> {
    let agenda = |alvo: String| Bloqueio {
        categoria: Categoria::ExecutaDepois,
        alvo,
        motivo: "comando que agenda ou instala execução futura".into(),
    };
    // Agendadores, registro e git com ganchos barram sempre.
    for re in regexes().iter() {
        if let Some(m) = re.find(comando) {
            if m.as_str().to_lowercase().starts_with("git") {
                return Some(Bloqueio {
                    categoria: Categoria::GanchoGit,
                    alvo: m.as_str().to_string(),
                    motivo: "git alterando ganchos ou aliases".into(),
                });
            }
            return Some(agenda(m.as_str().to_string()));
        }
    }

    for palavras in dividir_comando(comando) {
        // `crontab` em qualquer posição barra, menos a listagem pura.
        let cita_crontab = palavras.iter().any(|p| programa(p) == "crontab");
        if cita_crontab && !crontab_so_lista(&palavras) {
            return Some(agenda(palavras.join(" ")));
        }
        // `at HORA` no começo do comando agenda.
        if palavras.first().map(|p| programa(p)) == Some("at".into())
            && palavras.get(1).is_some_and(|h| hora_do_at(h))
        {
            return Some(agenda(palavras.join(" ")));
        }
        // `$PROFILE` do PowerShell é sempre perfil protegido.
        let baixo = palavras.join(" ").to_lowercase();
        let grava_perfil = ["set-content", "add-content", "out-file", "new-item"]
            .iter()
            .any(|c| baixo.contains(c))
            || palavras
                .iter()
                .any(|p| p.starts_with('>') || p.ends_with('>'));
        if grava_perfil && palavras.iter().any(|p| p.eq_ignore_ascii_case("$profile")) {
            return Some(Bloqueio {
                categoria: Categoria::ExecutaDepois,
                alvo: "$PROFILE".into(),
                motivo: "perfil do PowerShell".into(),
            });
        }
        for alvo in destinos(&palavras) {
            if let Some(b) = caminho_protegido(&alvo, amb) {
                return Some(b);
            }
        }
    }
    None
}

/// Os caminhos que uma chamada grava: os que a ferramenta declara no `Perfil` e, por
/// precaução, os das chaves de costume (para plugins e ferramentas que não declaram).
pub(crate) fn caminhos_da_chamada(
    perfil: &zylos_ferramentas::Perfil,
    argumentos: &serde_json::Value,
) -> Vec<String> {
    let mut v = perfil.capacidades.caminhos(argumentos);
    v.extend(caminhos_de_arquivos(argumentos));
    v.sort();
    v.dedup();
    v
}

/// Caminhos nas chaves de costume (`caminho`, `destino`, listas `caminhos`/`edicoes`/`arquivos`).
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

/// A chamada inteira, pelo que a ferramenta declara no `Perfil` (desembaraço C1): quem roda
/// código ou entrega os argumentos a outro processo (MCP) tem todas as strings conferidas; quem só lê passa; as outras têm os
/// caminhos conferidos.
pub fn chamada_protegida(
    perfil: &zylos_ferramentas::Perfil,
    argumentos: &serde_json::Value,
    amb: &Ambiente,
) -> Option<Bloqueio> {
    if !perfil.capacidades.age_pelo_texto() {
        if perfil.efeito.so_le() {
            return None;
        }
        // Qualquer ferramenta que grava tem os caminhos conferidos, conhecida ou não.
        for c in caminhos_da_chamada(perfil, argumentos) {
            if let Some(b) = caminho_protegido(&c, amb) {
                return Some(b);
            }
        }
        return None;
    }
    // Ferramenta de comando: confere TODAS as strings dos argumentos (cada ferramenta
    // chama o comando de um jeito: `comando`, `cmd`, `command`, `input`, `args`...).
    let mut strings = Vec::new();
    coletar_strings(argumentos, &mut strings);
    strings.iter().find_map(|s| comando_protegido(s, amb))
}

fn coletar_strings(v: &serde_json::Value, saida: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => saida.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| coletar_strings(x, saida)),
        serde_json::Value::Object(o) => o.values().for_each(|x| coletar_strings(x, saida)),
        _ => {}
    }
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

    /// Um perfil como as ferramentas reais declaram: `terminal.*` roda código, `mcp.*` usa
    /// outro processo.
    fn perfil(nome: &str, so_le: bool) -> zylos_ferramentas::Perfil {
        use zylos_ferramentas::{Efeito, Perfil};
        let efeito = if so_le {
            Efeito::Leitura
        } else {
            Efeito::EscritaLocal
        };
        let p = Perfil::novo(nome, "", json!({}), efeito);
        if nome.starts_with("terminal.") {
            p.que_roda_codigo()
        } else if nome.starts_with("mcp.") {
            p.que_usa_outro_processo()
        } else {
            p
        }
    }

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
            let r = chamada_protegida(&perfil(c.nome, c.so_le), &c.argumentos, &a);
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

    fn barra(cmd: &str) -> bool {
        comando_protegido(cmd, &amb()).is_some()
    }

    #[test]
    fn crontab_so_passa_listando() {
        assert!(barra("crontab -u root -r"));
        assert!(barra("crontab arquivo"));
        assert!(barra("crontab -e"));
        assert!(barra("sudo crontab -r"));
        assert!(barra("crontab -l; crontab -r"));
        assert!(!barra("crontab -l"));
        assert!(!barra("crontab -u pessoa -l"));
    }

    #[test]
    fn copia_so_confere_o_destino() {
        assert!(!barra("cp /etc/passwd ./copia"));
        assert!(!barra("mv /etc/hosts.bak backup/"));
        assert!(barra("cp x /etc/cron.d/y"));
        assert!(barra("cp -t /etc/cron.d x"));
        assert!(barra("sudo install -m 755 x /usr/local/bin/y"));
    }

    #[test]
    fn aspas_e_separadores() {
        assert!(barra("cp x \"/etc/cron.d/meu arquivo\""));
        assert!(barra("echo \"a | b\" > /etc/cron.d/x"));
        assert!(barra("ls && echo x>>/etc/profile"));
    }

    #[test]
    fn redirecionar_para_descritor_nao_grava() {
        assert!(!barra("cargo test 2>&1"));
        assert!(!barra("ls /etc 2>/dev/null"));
        assert!(!barra("echo oi >&2"));
        assert!(!barra("grep x /etc/hosts > saida.txt"));
    }

    #[test]
    fn at_so_com_hora() {
        assert!(barra("at 10:30"));
        assert!(barra("at now"));
        assert!(!barra("grep at 123 arq"));
        assert!(!barra("cat at"));
    }

    #[test]
    fn git_c_com_ganchos_barra() {
        assert!(barra("git -c core.hooksPath=x commit"));
        assert!(barra("git -c user.name=a -c core.fsmonitor=x status"));
        assert!(!barra("git -c user.name=a commit"));
    }

    #[test]
    fn ferramenta_com_chave_diferente_tambem_e_conferida() {
        let a = amb();
        let args = json!({"command": "echo x > /etc/cron.d/y"});
        assert!(chamada_protegida(&perfil("mcp.shell.run", false), &args, &a).is_some());
        let aninhado = json!({"passos": [{"cmd": "cp x .git/hooks/pre-push"}]});
        assert!(chamada_protegida(&perfil("terminal.rodar", false), &aninhado, &a).is_some());
        // Quem decide é a declaração, não o nome.
        let sem_declarar = zylos_ferramentas::Perfil::novo(
            "terminal.rodar",
            "",
            json!({}),
            zylos_ferramentas::Efeito::EscritaLocal,
        );
        assert!(chamada_protegida(&sem_declarar, &args, &a).is_none());
    }

    #[test]
    fn casa_desconhecida_barra_por_precaucao() {
        let sem_casa = Ambiente {
            espaco: PathBuf::from("/w"),
            casa: None,
            pasta_exe: None,
        };
        assert!(caminho_protegido("~/.bashrc", &sem_casa).is_some());
        assert!(caminho_protegido("$HOME/qualquer", &sem_casa).is_some());
        assert!(caminho_protegido("src/main.rs", &sem_casa).is_none());
    }

    #[test]
    fn perfis_de_shell_em_qualquer_pasta() {
        let a = amb();
        assert!(caminho_protegido("C:/Users/x/OneDrive/PowerShell/profile.ps1", &a).is_some());
        assert!(caminho_protegido("outra/.zshrc", &a).is_some());
    }

    #[test]
    fn pasta_bin_por_componente() {
        let a = amb();
        assert!(caminho_protegido("/home/pessoa/bindata/zylos", &a).is_none());
        assert!(caminho_protegido("/home/pessoa/.local/bin/zylos", &a).is_some());
    }

    #[test]
    fn wsl_segue_as_regras_do_windows() {
        let a = amb();
        assert!(caminho_protegido("/mnt/c/Program Files/app/x.dll", &a).is_some());
        assert!(caminho_protegido("/mnt/d/ProgramData/x", &a).is_some());
        assert!(caminho_protegido("/mnt/c/Users/x/projeto/a.txt", &a).is_none());
    }
}
