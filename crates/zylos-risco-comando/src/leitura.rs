//! Classifica se um comando de shell é puramente de leitura.

#[cfg(test)]
#[path = "leitura_tests.rs"]
mod tests;

use crate::parece_windows;
use crate::tokenize::split_segments;

/// O que um comando só de leitura vai abrir.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Leitura {
    /// Programas que vão rodar, já limpos (`git status`, `rg`, `cat`...), na ordem.
    pub programas: Vec<String>,
    /// Arquivos e pastas que o comando nomeia para ler (argumentos que não são opção).
    /// Vazio quando lê a pasta atual inteira (por exemplo `git status`, `ls`).
    pub caminhos: Vec<String>,
    /// Todas as palavras depois do programa, já sem aspas, com o valor de `--x=valor` à parte.
    /// Serve para conferir no disco aonde cada caminho leva.
    #[serde(skip)]
    pub palavras: Vec<String>,
}

/// `Some` só quando o comando inteiro é leitura pura; `None` na menor dúvida.
pub fn somente_leitura(comando: &str) -> Option<Leitura> {
    if comando.contains('$')
        || comando.contains("`")
        || comando.contains("<(")
        || comando.contains("<<")
    {
        return None;
    }

    let normalizado = if parece_windows(comando) {
        comando.replace('\\', "/")
    } else {
        comando.to_string()
    };

    let segmentos = split_segments(&normalizado);
    if segmentos.is_empty() {
        return None;
    }

    let mut programas = Vec::new();
    let mut caminhos = Vec::new();
    let mut todas = Vec::new();

    for segmento in segmentos {
        if segmento.iter().any(|t| t.is_operator) {
            return None;
        }

        if segmento
            .iter()
            .any(|t| t.is_truncating_redirect_target && !eh_dev_null(&t.text))
        {
            return None;
        }

        if segmento.is_empty() {
            return None;
        }

        let palavras: Vec<String> = segmento.iter().map(|t| t.text.clone()).collect();

        if palavras[0].contains('=') && !palavras[0].starts_with('-') {
            return None;
        }

        if palavras.contains(&"&".to_string()) {
            return None;
        }

        let nome = nome_limpo(&palavras[0]);
        for p in &palavras[1..] {
            todas.push(p.clone());
            if let Some((_, valor)) = p.split_once('=').filter(|_| p.starts_with('-')) {
                todas.push(valor.to_string());
            }
        }

        if NUNCA_LEITURA.contains(&nome.as_str()) {
            return None;
        }

        match nome.as_str() {
            "git" => {
                if !validar_git(&palavras, &mut caminhos) {
                    return None;
                }
                let sub_idx = palavras
                    .iter()
                    .skip(1)
                    .position(|p| !p.starts_with('-'))
                    .map_or(1, |i| i + 1);
                let subcomando = palavras[sub_idx].to_ascii_lowercase();
                programas.push(format!("git {}", subcomando));
            }
            "cargo" => {
                if !validar_cargo(&palavras) {
                    return None;
                }
                let sub = palavras[1].to_ascii_lowercase();
                programas.push(format!("cargo {}", sub));
            }
            "find" => {
                if !validar_find(&palavras, &mut caminhos) {
                    return None;
                }
                programas.push(nome.clone());
            }
            "sed" => {
                if !validar_sed(&palavras, &mut caminhos) {
                    return None;
                }
                programas.push(nome.clone());
            }

            "jq" => {
                if palavras.iter().any(|p| p == "-i" || p == "--in-place") {
                    return None;
                }
                programas.push(nome.clone());
            }
            n if PROGRAMAS_LEITURA_SIMPLES.contains(&n) => {
                if !opcoes_sem_escrita(n, &palavras) {
                    return None;
                }
                coletar_caminhos_padrao(&palavras, &nome, &mut caminhos);
                programas.push(nome.clone());
            }
            _ => return None,
        }
    }

    if palavras_sensiveis(&normalizado)
        || todas
            .iter()
            .any(|p| caminho_sensivel(p) || glob_de_oculto(p))
    {
        return None;
    }

    Some(Leitura {
        programas,
        caminhos,
        palavras: todas,
    })
}

/// Opções que fazem um programa "de leitura" gravar arquivo, rodar outro
/// programa ou mudar o sistema. `false` = não é leitura pura.
fn opcoes_sem_escrita(programa: &str, palavras: &[String]) -> bool {
    let opcoes = || palavras.iter().skip(1).filter(|p| p.starts_with('-'));
    // `-abc` curto com a letra `letra` em qualquer posição do grupo.
    let curta_com =
        |p: &str, letra: char| p.starts_with('-') && !p.starts_with("--") && p[1..].contains(letra);
    let longa = |p: &str, nome: &str| p == nome || p.starts_with(&format!("{nome}="));
    match programa {
        // `--pre` roda um programa por arquivo; `ag --pager` também. Seguir atalhos numa
        // varredura leva para fora da pasta pedida.
        "rg" | "ag" => !opcoes().any(|p| {
            p.starts_with("--pre")
                || p.starts_with("--pager")
                || p.starts_with("--follow")
                || curta_com(p, if programa == "rg" { 'L' } else { 'f' })
        }),
        "grep" | "egrep" | "fgrep" => {
            !opcoes().any(|p| curta_com(p, 'R') || p.starts_with("--deref"))
        }
        "du" => !opcoes().any(|p| curta_com(p, 'L') || p.starts_with("--deref")),
        "ls" | "dir" => {
            !(opcoes().any(|p| curta_com(p, 'R') || p.starts_with("--rec"))
                && opcoes().any(|p| curta_com(p, 'L') || p.starts_with("--deref")))
        }
        "tree" => !opcoes().any(|p| curta_com(p, 'o') || curta_com(p, 'l') || longa(p, "--output")),
        "sort" => !opcoes().any(|p| {
            curta_com(p, 'o') || longa(p, "--output") || p.starts_with("--compress-program")
        }),
        "diff" => !opcoes().any(|p| longa(p, "--output")),
        // `uniq ENTRADA SAIDA` grava no segundo nome.
        "uniq" => {
            palavras
                .iter()
                .skip(1)
                .filter(|p| !p.starts_with('-'))
                .count()
                <= 1
        }
        "date" => !opcoes().any(|p| curta_com(p, 's') || longa(p, "--set")),
        // `file -C` compila um arquivo de "magic" e grava o `.mgc`.
        "file" => !opcoes().any(|p| curta_com(p, 'C') || longa(p, "--compile")),
        _ => true,
    }
}

/// Segredos que não devem ir para o modelo sem a pessoa ver: ambiente inteiro
/// (`env`, `printenv`) já fica fora da lista; aqui ficam os arquivos.
fn palavras_sensiveis(comando: &str) -> bool {
    const SENSIVEIS: &[&str] = &[
        ".ssh/",
        "id_rsa",
        "id_ed25519",
        "id_ecdsa",
        ".gnupg",
        ".aws/",
        ".azure/",
        ".kube/",
        ".docker/config",
        ".netrc",
        ".git-credentials",
        ".npmrc",
        ".pypirc",
        "/etc/shadow",
        "/etc/sudoers",
        ".pem",
        ".key",
        ".p12",
        ".pfx",
        "credentials",
        "secrets",
        ".env",
    ];
    let minusculo = comando.to_ascii_lowercase();
    SENSIVEIS.iter().any(|s| minusculo.contains(s))
}

/// O caminho leva a um arquivo ou pasta de senhas? Aceita `\\` e `/`, e ignora o que o Windows
/// ignora no nome: ponto e espaço no fim e o nome do fluxo (`::$DATA`).
pub fn caminho_sensivel(caminho: &str) -> bool {
    let limpo: Vec<String> = caminho
        .replace('\\', "/")
        .split('/')
        .map(|parte| {
            parte
                .split("::")
                .next()
                .unwrap_or_default()
                .trim_end_matches(['.', ' '])
                .to_string()
        })
        .collect();
    // A barra no fim faz a pasta sozinha (`/home/u/.ssh`) contar como o que há nela.
    palavras_sensiveis(&format!("{}/", limpo.join("/")))
}

/// Curinga que alcança arquivo oculto (`.e*`): não dá para saber qual, só pelo texto.
fn glob_de_oculto(palavra: &str) -> bool {
    palavra
        .replace('\\', "/")
        .split('/')
        .any(|parte| parte.contains(['*', '?', '[', '{']) && (parte.starts_with(['.', '{'])))
}

fn eh_dev_null(caminho: &str) -> bool {
    matches!(caminho, "/dev/null" | "/dev/stdout" | "/dev/stderr" | "NUL")
}

fn nome_limpo(texto: &str) -> String {
    let base = texto.rsplit('/').next().unwrap_or(texto);
    let base = base.rsplit('\\').next().unwrap_or(base);
    let lower = base.to_ascii_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

const PROGRAMAS_LEITURA_SIMPLES: &[&str] = &[
    "ls",
    "dir",
    "pwd",
    "cat",
    "head",
    "tail",
    "wc",
    "file",
    "stat",
    "tree",
    "du",
    "df",
    "grep",
    "egrep",
    "fgrep",
    "rg",
    "ag",
    "which",
    "whoami",
    "echo",
    "printf",
    "diff",
    "cmp",
    "uniq",
    "sort",
    "cut",
    "tr",
    "nl",
    "basename",
    "dirname",
    "realpath",
    "readlink",
    "date",
    "uname",
    "type",
    "test",
    "true",
    "false",
    "get-childitem",
    "get-content",
    "select-string",
    "gci",
    "gc",
    "sls",
];

const NUNCA_LEITURA: &[&str] = &[
    "rm",
    "curl",
    "wget",
    "invoke-webrequest",
    "iwr",
    "scp",
    "rsync",
    "ssh",
    "nc",
    "python",
    "node",
    "bash",
    "sh",
    "pwsh",
    "powershell",
    "cmd",
    "sudo",
    "xargs",
    "awk",
    "less",
    "more",
    "eval",
];

fn validar_git(palavras: &[String], caminhos: &mut Vec<String>) -> bool {
    if palavras.len() < 2 {
        return false;
    }

    for p in palavras.iter().skip(1) {
        if p.starts_with("-c")
            || p.starts_with("--exec-path")
            || p.starts_with("--config-env")
            || p.starts_with("--ext-diff")
            || p.starts_with("--textconv")
            || p.starts_with("--open-files-in-pager")
            || p.starts_with("-O")
        {
            return false;
        }
    }

    let sub_idx = palavras
        .iter()
        .skip(1)
        .position(|p| !p.starts_with('-'))
        .map_or(1, |i| i + 1);
    let subcomando = palavras[sub_idx].to_ascii_lowercase();

    let permitidos = [
        "status",
        "log",
        "diff",
        "show",
        "branch",
        "blame",
        "grep",
        "ls-files",
        "ls-tree",
        "rev-parse",
        "describe",
        "remote",
        "tag",
        "config",
        "shortlog",
        "cat-file",
        "reflog",
    ];

    if !permitidos.contains(&subcomando.as_str()) {
        return false;
    }

    if ["diff", "log", "show"].contains(&subcomando.as_str()) {
        for p in &palavras[sub_idx + 1..] {
            if p == "--output" || p.starts_with("--output=") || p == "-o" {
                return false;
            }
        }
    }

    match subcomando.as_str() {
        "branch" => {
            let proibidas = [
                "-d", "-D", "-m", "-M", "-c", "-C", "--delete", "--move", "--copy",
            ];
            for p in &palavras[sub_idx + 1..] {
                if proibidas.contains(&p.as_str()) {
                    return false;
                }
            }
            let args: Vec<&String> = palavras[sub_idx + 1..]
                .iter()
                .filter(|p| !p.starts_with('-'))
                .collect();
            if !args.is_empty() {
                return false;
            }
        }
        "remote" => {
            if palavras.get(sub_idx + 1).map(String::as_str) != Some("-v")
                || palavras.len() > sub_idx + 2
            {
                return false;
            }
        }
        "tag" => {
            let args: Vec<&String> = palavras[sub_idx + 1..]
                .iter()
                .filter(|p| !p.starts_with('-') || *p == "-l" || *p == "--list")
                .collect();
            for p in &palavras[sub_idx + 1..] {
                if p.starts_with('-') && p != "-l" && p != "--list" {
                    return false;
                }
            }
            // Sem `-l`, um nome cria a tag.
            let lista = args.iter().any(|p| *p == "-l" || *p == "--list");
            if !lista && !args.is_empty() {
                return false;
            }
        }
        "config" => {
            let tem_get = palavras
                .iter()
                .any(|p| p == "--get" || p == "--list" || p == "-l");
            if !tem_get {
                return false;
            }
        }
        "reflog" => {
            if let Some(prox) = palavras.get(sub_idx + 1) {
                if prox != "show" {
                    return false;
                }
            }
        }
        "show" | "diff" | "log" | "blame" => {
            for p in &palavras[sub_idx + 1..] {
                if !p.starts_with('-') {
                    adicionar_caminho(caminhos, p.clone());
                }
            }
        }
        _ => {}
    }

    true
}

fn validar_cargo(palavras: &[String]) -> bool {
    if palavras.len() < 2 {
        return false;
    }
    let sub = palavras[1].to_ascii_lowercase();
    sub == "metadata" || sub == "tree"
}

fn validar_find(palavras: &[String], caminhos: &mut Vec<String>) -> bool {
    let proibidos = [
        "-L", "-follow", "-exec", "-execdir", "-ok", "-okdir", "-delete", "-fprint", "-fprint0",
        "-fprintf", "-fls",
    ];
    for p in palavras {
        if proibidos.contains(&p.as_str()) {
            return false;
        }
    }
    if let Some(primeiro) = palavras.get(1) {
        if !primeiro.starts_with('-') {
            adicionar_caminho(caminhos, primeiro.clone());
        }
    }
    true
}

fn validar_sed(palavras: &[String], caminhos: &mut Vec<String>) -> bool {
    let mut tem_n = false;
    for p in palavras {
        if p == "-n" {
            tem_n = true;
        }
        if p == "-i"
            || p.starts_with("--in-place")
            || p.starts_with("-i")
            || p.starts_with("-f")
            || p.starts_with("--file")
        {
            return false;
        }
    }
    if !tem_n {
        return false;
    }

    // Só o script conta (depois de `-e`/`--expression`, ou a primeira palavra que não é
    // opção): `w`/`W` gravam, `e` roda comando. Caminhos com essas letras não reprovam.
    let mut scripts: Vec<&str> = Vec::new();
    let mut i = 1;
    let mut tem_e = false;
    while i < palavras.len() {
        let p = palavras[i].as_str();
        if p == "-e" || p == "--expression" {
            tem_e = true;
            if let Some(v) = palavras.get(i + 1) {
                scripts.push(v);
            }
            i += 2;
            continue;
        }
        if let Some(v) = p.strip_prefix("--expression=") {
            tem_e = true;
            scripts.push(v);
        }
        i += 1;
    }
    if !tem_e {
        if let Some(primeiro) = palavras.iter().skip(1).find(|p| !p.starts_with('-')) {
            scripts.push(primeiro);
        }
    }
    if scripts.is_empty() {
        return false;
    }
    for script in scripts {
        let script = script.trim_matches('\'').trim_matches('"');
        if script.contains(['w', 'W', 'e']) {
            return false;
        }
    }

    if let Some(ultimo) = palavras.last() {
        if !ultimo.starts_with('-') && ultimo != "sed" {
            adicionar_caminho(caminhos, ultimo.clone());
        }
    }

    true
}

fn coletar_caminhos_padrao(palavras: &[String], programa: &str, caminhos: &mut Vec<String>) {
    let args: Vec<&String> = palavras
        .iter()
        .skip(1)
        .filter(|p| !p.starts_with('-'))
        .collect();

    match programa {
        "cat" | "head" | "tail" | "wc" | "ls" | "file" | "stat" | "tree" | "du" | "diff"
        | "cmp" | "nl" | "get-content" | "gc" | "get-childitem" | "gci" => {
            for a in args {
                adicionar_caminho(caminhos, (*a).clone());
            }
        }
        "grep" | "egrep" | "fgrep" | "rg" | "ag" | "select-string" | "sls" => {
            for a in args.iter().skip(1) {
                adicionar_caminho(caminhos, (**a).clone());
            }
        }
        _ => {}
    }
}

fn adicionar_caminho(caminhos: &mut Vec<String>, caminho: String) {
    if !caminhos.contains(&caminho) {
        caminhos.push(caminho);
    }
}
