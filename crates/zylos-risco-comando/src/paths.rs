//! Classificação de caminhos: o núcleo crítico.
//!
//! O nível catastrófico é a única proteção que não se negocia, então esta parte é **absoluta e
//! simples**: um conjunto pequeno de caminhos que nunca podem ser destruídos, comparados depois
//! de normalizar, sem depender de entender o comando em volta. Porte de `paths.rs` do
//! `jcode-command-risk` (MIT), com os caminhos do zylos, do Windows e do WSL.

use super::{Achado, ContextoRisco, RaioDeExplosao};
use std::path::{Path, PathBuf};

/// Credenciais. Protegidas **por dentro também**: apagar uma chave de `~/.ssh` estraga tanto
/// quanto apagar a pasta. No zylos entram o cofre, os tokens, a auditoria e a memória.
const PROTECTED_CREDENTIAL_SUBPATHS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".aws",
    ".azure",
    ".kube",
    ".docker",
    ".netrc",
    ".git-credentials",
    ".config/gh",
    ".config/gcloud",
    ".zylos/cofre.db",
    ".zylos/cofre.senha",
    ".zylos/cofres",
    ".zylos/tokens.db",
    ".zylos/auditoria.db",
    ".zylos/execucoes.db",
    ".zylos/dados",
    ".zylos/memoria",
];

/// Pastas que não podem ser destruídas inteiras, mas cujos arquivos são editados e apagados o
/// tempo todo. Comparação exata: `~/.config` é protegida, `~/.config/app/velho.toml` não.
const PROTECTED_HOME_SUBPATHS: &[&str] = &[
    ".config",
    ".zylos",
    ".claude",
    ".local",
    ".local/share",
    ".cargo",
    ".rustup",
    "AppData",
    "AppData/Roaming",
    "AppData/Local",
    "Documents",
    "Documentos",
    "Desktop",
    "Área de Trabalho",
    "Pictures",
    "Imagens",
    "Downloads",
    "OneDrive",
];

/// Caminhos absolutos do sistema que nunca podem ser destruídos.
const PROTECTED_SYSTEM_PATHS: &[&str] = &[
    "/",
    "/bin",
    "/boot",
    "/dev",
    "/etc",
    "/lib",
    "/lib64",
    "/opt",
    "/proc",
    "/root",
    "/sbin",
    "/srv",
    "/sys",
    "/usr",
    "/var",
    "/mnt",
    "/Applications",
    "/System",
    "/Library",
    "/Users",
    "/home",
];

/// Pastas do sistema em que o **conteúdo** é tão crítico quanto a pasta.
const SYSTEM_PATHS_PROTECTED_RECURSIVELY: &[&str] = &[
    "/bin", "/boot", "/dev", "/etc", "/lib", "/lib64", "/proc", "/sbin", "/sys", "/usr",
    "/var/lib", "/System", "/Library",
];

/// Num disco do Windows (`C:\` ou `/mnt/c` no WSL): pastas protegidas exatas e por dentro,
/// relativas à raiz do disco, em minúsculas.
const WINDOWS_EXATAS: &[&str] = &[
    "",
    "users",
    "program files",
    "program files (x86)",
    "programdata",
];
const WINDOWS_POR_DENTRO: &[&str] = &["windows", "boot", "recovery", "system volume information"];

/// Os conjuntos de caminhos protegidos, para testes e documentação.
pub struct ProtectedPaths;

impl ProtectedPaths {
    pub fn pessoais() -> &'static [&'static str] {
        PROTECTED_HOME_SUBPATHS
    }
    pub fn credenciais() -> &'static [&'static str] {
        PROTECTED_CREDENTIAL_SUBPATHS
    }
    pub fn sistema() -> &'static [&'static str] {
        PROTECTED_SYSTEM_PATHS
    }
    pub fn sistema_por_dentro() -> &'static [&'static str] {
        SYSTEM_PATHS_PROTECTED_RECURSIVELY
    }
}

/// `C:\x`, `c:/x` ou `C:` viram `/mnt/c/x` (o mesmo caminho visto pelo WSL), para uma regra só.
pub(crate) fn de_windows(raw: &str) -> Option<String> {
    let b = raw.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        let resto = &raw[2..];
        if resto.is_empty() || resto.starts_with(['\\', '/']) {
            let letra = (b[0] as char).to_ascii_lowercase();
            return Some(format!("/mnt/{letra}{}", resto.replace('\\', "/")));
        }
    }
    None
}

// Toda a comparação é feita em texto, com `/` como separador. `std::path` muda de regra
// conforme o sistema (no Windows `/etc` não é absoluto e `\\?\C:\` é um prefixo à parte), e
// a classificação tem de dar o mesmo resultado em qualquer um deles.

/// O caminho no formato de comparação: `/` como separador, sem o `\\?\` do Windows e com o
/// disco do Windows em `/mnt/<letra>`.
fn lexico(p: &Path) -> String {
    let t = p.to_string_lossy().replace('\\', "/");
    let t = match t.strip_prefix("//?/").or_else(|| t.strip_prefix("//./")) {
        Some(r) => r.to_string(),
        None => t,
    };
    de_windows(&t).unwrap_or(t)
}

/// Tira `.` e `..` lexicamente, para `/home/u/../..` ser visto como `/`.
///
/// Sem isso, `rm -rf ~/../..` passaria direto pela checagem. De propósito não segue links
/// simbólicos (ver a documentação do crate).
fn normalizar(s: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for c in s.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    if out.is_empty() {
        return "/".to_string();
    }
    let junto = out.join("/");
    if s.starts_with('/') {
        format!("/{junto}")
    } else {
        junto
    }
}

fn partes(s: &str) -> impl Iterator<Item = &str> {
    s.split('/').filter(|c| !c.is_empty() && *c != ".")
}

/// Por componentes, como `Path::starts_with`: `/etcx` não começa com `/etc`.
fn comeca_txt(path: &str, prefixo: &str) -> bool {
    if path.starts_with('/') != prefixo.starts_with('/') {
        return false;
    }
    let mut a = partes(path);
    partes(prefixo).all(|b| a.next() == Some(b))
}

/// A pasta acima, e `None` na raiz.
fn pai(s: &str) -> Option<&str> {
    if s == "/" {
        return None;
    }
    match s.trim_end_matches('/').rfind('/') {
        Some(0) => Some("/"),
        Some(i) => Some(&s[..i]),
        None => Some(""),
    }
}

/// O último componente, se houver um nome nele.
fn nome(s: &str) -> Option<&str> {
    partes(s).last().filter(|n| *n != "..")
}

/// Resolve `~`, `$HOME`, `%USERPROFILE%` e caminhos relativos em algo comparável.
///
/// Só léxico: nunca toca no disco, então serve para caminhos que não existem e não pode ser
/// atrasado por um argumento hostil.
pub fn expand(raw: &str, ctx: &ContextoRisco) -> PathBuf {
    let text = expand_known_prefix(raw, ctx);
    // Nunca normaliza substituições que não foram resolvidas (`$DESCONHECIDA/..`).
    if text.contains(['$', '`']) {
        return PathBuf::from(text);
    }
    let text = lexico(Path::new(&text));
    if text.starts_with('/') {
        return PathBuf::from(normalizar(&text));
    }
    match ctx.pasta_atual.as_ref().or(ctx.pasta_trabalho.as_ref()) {
        Some(cwd) if cwd.to_string_lossy().contains(['$', '`']) => {
            PathBuf::from(format!("{}/{text}", cwd.to_string_lossy()))
        }
        Some(cwd) => PathBuf::from(normalizar(&format!("{}/{text}", base(cwd)))),
        None => PathBuf::from(text),
    }
}

/// A pasta (de trabalho, pessoal) já no formato de comparação.
fn base(p: &Path) -> String {
    normalizar(&lexico(p))
}

/// Expande só variáveis conhecidas e completas no começo. `$HOME_BACKUP` e operadores de
/// parâmetro do shell continuam sem resolver.
fn expand_known_prefix(raw: &str, ctx: &ContextoRisco) -> String {
    let casa = ctx.casa.as_deref().map(base);
    let rascunho = ctx.rascunho.as_deref().map(base);
    for (names, value) in [
        (&["HOME", "USERPROFILE"][..], &casa),
        (&["ZYLOS_RASCUNHO"][..], &rascunho),
    ] {
        let Some(value) = value else { continue };
        for name in names {
            for prefix in [
                format!("${name}"),
                format!("${{{name}}}"),
                format!("%{name}%"),
                format!("$env:{name}"),
            ] {
                if let Some(rest) = raw.strip_prefix(&prefix) {
                    if rest.is_empty() || rest.starts_with(['/', '\\']) {
                        return format!("{value}{}", rest.replace('\\', "/"));
                    }
                }
            }
        }
    }
    if let Some(home) = &casa {
        if raw == "~" {
            return home.clone();
        }
        if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
            return format!("{home}/{}", rest.replace('\\', "/"));
        }
    }
    raw.to_string()
}

/// O disco do Windows e o resto do caminho, em minúsculas, se `path` estiver em `/mnt/<letra>`.
fn no_disco_windows(path: &str) -> Option<String> {
    let resto = path.strip_prefix("/mnt/")?;
    let mut cs = resto.chars();
    let letra = cs.next()?;
    if !letra.is_ascii_alphabetic() {
        return None;
    }
    let depois = cs.as_str();
    if !(depois.is_empty() || depois.starts_with('/')) {
        return None;
    }
    Some(depois.trim_start_matches('/').to_lowercase())
}

/// `path` começa com `prefixo`, sem diferenciar maiúsculas em disco do Windows.
fn comeca(path: &str, prefixo: &str) -> bool {
    if no_disco_windows(path).is_some() || no_disco_windows(prefixo).is_some() {
        return comeca_txt(&path.to_lowercase(), &prefixo.to_lowercase());
    }
    comeca_txt(path, prefixo)
}

fn igual(path: &str, outro: &str) -> bool {
    comeca(path, outro) && comeca(outro, path)
}

/// Destruir este caminho é inaceitável em qualquer caso?
///
/// Exposto à parte porque é o predicado mais importante do crate.
pub fn is_catastrophic_target(path: &Path, ctx: &ContextoRisco) -> bool {
    catastrofico(&normalizar(&lexico(path)), ctx)
}

fn catastrofico(path: &str, ctx: &ContextoRisco) -> bool {
    // Raízes do sistema exatas, e tudo dentro das que têm conteúdo insubstituível
    // (`/etc/passwd`). `/home` e `/Users` não são por dentro: o projeto da pessoa mora lá,
    // e a pasta pessoal é tratada abaixo.
    if PROTECTED_SYSTEM_PATHS.contains(&path) {
        return true;
    }
    // A pasta pessoal de qualquer pessoa (`/home/fulano`, `/Users/fulano`).
    if let Some(p) = pai(path) {
        if (p == "/home" || p == "/Users") && nome(path).is_some() {
            return true;
        }
    }
    if SYSTEM_PATHS_PROTECTED_RECURSIVELY
        .iter()
        .any(|p| comeca_txt(path, p))
    {
        return true;
    }
    // Discos do Windows (direto ou pelo WSL).
    if let Some(resto) = no_disco_windows(path) {
        if WINDOWS_EXATAS.contains(&resto.as_str()) {
            return true;
        }
        // O perfil inteiro de uma pessoa (`C:\Users\Fulano`).
        if let Some(nome) = resto.strip_prefix("users/") {
            if !nome.is_empty() && !nome.contains('/') {
                return true;
            }
        }
        if WINDOWS_POR_DENTRO
            .iter()
            .any(|p| resto == *p || resto.starts_with(&format!("{p}/")))
        {
            return true;
        }
    }

    let Some(home) = &ctx.casa else {
        return false;
    };
    let home = base(home);

    if igual(path, &home) {
        return true;
    }
    if PROTECTED_CREDENTIAL_SUBPATHS
        .iter()
        .any(|sub| comeca(path, &format!("{home}/{sub}")))
    {
        return true;
    }
    PROTECTED_HOME_SUBPATHS
        .iter()
        .any(|sub| igual(path, &format!("{home}/{sub}")))
}

/// `caminho` está numa pasta de trabalho?
fn no_trabalho(caminho: &str, ctx: &ContextoRisco) -> bool {
    ctx.pasta_trabalho
        .iter()
        .chain(ctx.pastas_extras.iter())
        .any(|p| comeca(caminho, &base(p)))
}

/// Classifica um alvo já resolvido; devolve um achado quando ele merece nota.
pub fn classify_target(
    expanded: &Path,
    raw: &str,
    recursive: bool,
    ctx: &ContextoRisco,
) -> Option<Achado> {
    let alvo = expanded.to_string_lossy().replace('\\', "/");
    let alvo = alvo.as_str();
    // Glob que não expandimos: não dá para saber o tamanho, então escala.
    if (raw.contains('*') || raw.contains('?'))
        && !expand_known_prefix(raw, ctx).contains(['$', '`'])
    {
        // `/*` ou `~/*` é catastrófico no efeito, mesmo sem nenhum caminho protegido sozinho.
        if let Some(parent_of_glob) = pai(alvo) {
            if catastrofico(&normalizar(parent_of_glob), ctx)
                && nome(alvo).is_some_and(|n| n == "*" || n == "*.*")
            {
                return Some(Achado {
                    nivel: RaioDeExplosao::Catastrofico,
                    motivo: "apagaria todo o conteúdo de uma pasta protegida".to_string(),
                    alvo: Some(raw.to_string()),
                });
            }
        }
        // Glob no nome do arquivo não sai da pasta concreta acima dele. Glob numa pasta do
        // meio continua conservador (`/home/u/*/node_modules`).
        if let Some(parent) = pai(alvo) {
            if !parent.contains(['*', '?']) && (no_trabalho(parent, ctx) || is_temp_path(parent)) {
                return Some(Achado {
                    nivel: RaioDeExplosao::Baixo,
                    motivo: "glob restrito à pasta de trabalho ou temporária".to_string(),
                    alvo: Some(raw.to_string()),
                });
            }
        }
        return Some(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o alvo tem glob, então não se sabe antes quais arquivos serão atingidos"
                .to_string(),
            alvo: Some(raw.to_string()),
        });
    }

    // O caminho resolvido primeiro: `$HOME` vira um caminho protegido e é negado de vez.
    if is_catastrophic_target(expanded, ctx) {
        return Some(Achado {
            nivel: RaioDeExplosao::Catastrofico,
            motivo: "atinge uma pasta do sistema, a pasta pessoal ou credenciais, que nunca \
                     podem ser destruídas"
                .to_string(),
            alvo: Some(alvo.to_string()),
        });
    }

    if expand_known_prefix(raw, ctx).contains(['$', '`']) {
        return Some(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o alvo é calculado na hora (variável ou substituição de comando), então \
                     não dá para conferir antes"
                .to_string(),
            alvo: Some(raw.to_string()),
        });
    }

    // Dispositivo cru nunca é um alvo de escrita seguro.
    if comeca_txt(alvo, "/dev")
        && !comeca_txt(alvo, "/dev/null")
        && !comeca_txt(alvo, "/dev/stdout")
        && !comeca_txt(alvo, "/dev/stderr")
    {
        return Some(Achado {
            nivel: RaioDeExplosao::Catastrofico,
            motivo: "escreve direto num dispositivo, o que pode destruir um disco".to_string(),
            alvo: Some(alvo.to_string()),
        });
    }

    if no_trabalho(alvo, ctx) {
        // O caso comum: o agente arrumando o próprio espaço.
        return recursive.then(|| Achado {
            nivel: RaioDeExplosao::Baixo,
            motivo: "apagar recursivo dentro da pasta de trabalho".to_string(),
            alvo: Some(alvo.to_string()),
        });
    }

    if is_temp_path(alvo) {
        return None;
    }

    // Caminho relativo que sai da pasta de trabalho com `..`: quem pediu não costuma saber
    // onde isso cai (no contêiner, no WSL e no nativo a pasta de cima é outra).
    let relativo = !raw.starts_with(['/', '\\'])
        && de_windows(raw).is_none()
        && !raw.starts_with('~')
        && !raw.starts_with('$')
        && !raw.starts_with('%');
    if relativo && raw.split(['/', '\\']).any(|c| c == "..") {
        return Some(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o caminho sai da pasta de trabalho com `..`".to_string(),
            alvo: Some(raw.to_string()),
        });
    }

    // Um caminho concreto fora do espaço não é, sozinho, motivo para parar o agente: os
    // protegidos e os desconhecidos já voltaram acima. Fica como baixo, visível no registro.
    Some(Achado {
        nivel: RaioDeExplosao::Baixo,
        motivo: "operação destrutiva num caminho concreto fora da pasta de trabalho".to_string(),
        alvo: Some(alvo.to_string()),
    })
}

/// Pastas temporárias são descartáveis; apagar lá não pede confirmação.
fn is_temp_path(path: &str) -> bool {
    ["/tmp", "/var/tmp", "/private/tmp"]
        .iter()
        .any(|prefix| comeca_txt(path, prefix))
        || no_disco_windows(path).is_some_and(|r| {
            r.contains("/appdata/local/temp/")
                || r.ends_with("/appdata/local/temp")
                || r == "temp"
                || r.starts_with("temp/")
        })
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod paths_tests;
