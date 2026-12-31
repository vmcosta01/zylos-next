use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Tipo {
    CaminhoPessoal,
    IdInterno,
    Segredo,
    Email,
}

impl std::fmt::Display for Tipo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tipo::CaminhoPessoal => write!(f, "caminho-pessoal"),
            Tipo::IdInterno => write!(f, "id-interno"),
            Tipo::Segredo => write!(f, "segredo"),
            Tipo::Email => write!(f, "email"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Achado {
    pub tipo: Tipo,
    pub commit: String,
    pub arquivo: String,
    pub linha: usize,
    pub trecho: String,
}

pub const ARQ_EXCECOES: &str = ".zylos/vazamento-permitido.txt";

pub enum Visibilidade {
    Publico,
    Privado,
}

pub struct Veredito {
    pub achados: Vec<Achado>,
    pub avisos: Vec<String>,
    pub recusar: bool,
}

impl Veredito {
    /// Não pode sair: algo impróprio num repositório público, ou uma chave em qualquer um.
    pub fn barra(&self) -> bool {
        self.recusar || self.achados.iter().any(|a| a.tipo == Tipo::Segredo)
    }

    pub fn relatorio(&self) -> String {
        let mut out = String::new();
        for a in &self.achados {
            let sha_curto = if a.commit.len() >= 12 {
                &a.commit[..12]
            } else {
                &a.commit
            };
            out.push_str(&format!(
                "{}:{} ({}) {} {}\n",
                a.arquivo, a.linha, sha_curto, a.tipo, a.trecho
            ));
        }
        for aviso in &self.avisos {
            out.push_str(aviso);
            out.push('\n');
        }
        out
    }
}

// --- Utilidades de detecção linear (sem regex) ---

fn eh_hex(c: u8) -> bool {
    c.is_ascii_hexdigit()
}

fn eh_sha40(s: &str) -> bool {
    s.len() == 40 && s.as_bytes().iter().all(|&b| eh_hex(b))
}

fn nome_generico(nome: &str) -> bool {
    let lower = nome.to_ascii_lowercase();
    const GENERICOS: &[&str] = &[
        "user",
        "users",
        "runner",
        "ubuntu",
        "root",
        "public",
        "default",
        "shared",
        "nome",
        "usuario",
        "fulano",
        "exemplo",
        "example",
        "me",
        "you",
        "seu-usuario",
        "%username%",
        "$user",
        "${user}",
        "~",
    ];
    if lower.starts_with('<') {
        return true;
    }
    GENERICOS.contains(&lower.as_str())
}

/// Mostra só o começo do valor. Segredo não mostra nada: o relatório vai para o terminal e
/// pode ir para um log.
fn mascarar(tipo: Tipo, valor: &str) -> String {
    if tipo == Tipo::Segredo {
        return "[segredo]".to_string();
    }
    format!("{}…", valor.chars().take(4).collect::<String>())
}

fn ler_nome(bytes: &[u8], pos: usize) -> (String, usize) {
    let mut fim = pos;
    while fim < bytes.len()
        && (bytes[fim].is_ascii_alphanumeric()
            || bytes[fim] == b'.'
            || bytes[fim] == b'_'
            || bytes[fim] == b'-')
    {
        fim += 1;
    }
    (String::from_utf8_lossy(&bytes[pos..fim]).into_owned(), fim)
}

fn ler_segredo(bytes: &[u8], pos: usize) -> (String, usize) {
    let mut fim = pos;
    while fim < bytes.len()
        && (bytes[fim].is_ascii_alphanumeric() || bytes[fim] == b'_' || bytes[fim] == b'-')
    {
        fim += 1;
    }
    (String::from_utf8_lossy(&bytes[pos..fim]).into_owned(), fim)
}

fn tem_letra_e_digito(s: &str) -> bool {
    s.bytes().any(|b| b.is_ascii_alphabetic()) && s.bytes().any(|b| b.is_ascii_digit())
}

// --- Detectores por tipo ---

fn detectar_caminho_pessoal(texto: &str) -> Vec<String> {
    // Tudo em bytes: o texto pode ter acentos e um corte em `&str` fora da borda de um
    // caractere entraria em pânico.
    let b = texto.as_bytes();
    let barra = |c: u8| c == b'\\' || c == b'/';
    let mut achados = Vec::new();
    for i in 0..b.len() {
        // `X:\Users\NOME`, `X:/Users/NOME` ou com `\\`.
        let windows = b[i].is_ascii_alphabetic()
            && b.get(i + 1) == Some(&b':')
            && b.get(i + 2).is_some_and(|c| barra(*c))
            && b.len() >= i + 9
            && b[i + 3..i + 8].eq_ignore_ascii_case(b"users")
            && barra(b[i + 8]);
        if windows {
            let mut ini = i + 9;
            while b.get(ini) == Some(&b'\\') {
                ini += 1;
            }
            let (nome, _) = ler_nome(b, ini);
            if !nome.is_empty() && !nome_generico(&nome) {
                achados.push(String::from_utf8_lossy(&b[i..ini]).into_owned() + &nome);
            }
        }
        // `/home/NOME/` e `/Users/NOME/`.
        for prefixo in [&b"/home/"[..], &b"/Users/"[..]] {
            if !b[i..].starts_with(prefixo) {
                continue;
            }
            let (nome, fim) = ler_nome(b, i + prefixo.len());
            if b.get(fim) == Some(&b'/') && !nome.is_empty() && !nome_generico(&nome) {
                achados.push(String::from_utf8_lossy(&b[i..=fim]).into_owned());
            }
        }
    }
    achados
}

fn detectar_id_interno(texto: &str) -> Vec<String> {
    let mut achados = Vec::new();
    let bytes = texto.as_bytes();
    let len = bytes.len();
    let prefixos = ["cmsg_", "chan_", "session_", "cse_", "user_01"];

    for pref in &prefixos {
        let mut busca = 0;
        while let Some(pos) = texto[busca..].find(pref) {
            let abs_pos = busca + pos;
            let inicio_val = abs_pos + pref.len();
            let mut fim = inicio_val;
            while fim < len && bytes[fim].is_ascii_alphanumeric() {
                fim += 1;
            }
            if fim - inicio_val >= 20 {
                achados.push(texto[abs_pos..fim].to_string());
            }
            busca = abs_pos + 1;
        }
    }
    achados
}

fn detectar_segredo(texto: &str) -> Vec<String> {
    let mut achados = Vec::new();
    let bytes = texto.as_bytes();
    let len = bytes.len();

    // Tokens com prefixo
    let prefixos = [
        "ghp_",
        "gho_",
        "ghs_",
        "ghu_",
        "github_pat_",
        "sk-ant-",
        "sk-proj-",
        "glpat-",
        "xoxb-",
        "xoxp-",
        "AKIA",
    ];
    for pref in &prefixos {
        let mut busca = 0;
        while let Some(pos) = texto[busca..].find(pref) {
            let abs_pos = busca + pos;
            let inicio_val = abs_pos + pref.len();
            let mut fim = inicio_val;
            while fim < len
                && (bytes[fim].is_ascii_alphanumeric() || bytes[fim] == b'_' || bytes[fim] == b'-')
            {
                fim += 1;
            }
            if fim - inicio_val >= 16 {
                achados.push(texto[abs_pos..fim].to_string());
            }
            busca = abs_pos + 1;
        }
    }

    // Chave privada
    if let Some(pos) = texto.find("-----BEGIN ") {
        let resto = &texto[pos + 11..];
        if let Some(fim) = resto.find("PRIVATE KEY-----") {
            achados.push(texto[pos..pos + 11 + fim + 16].to_string());
        }
    }

    // Atribuição de segredo
    let palavras_chave = ["api_key", "apikey", "secret", "token", "password", "senha"];
    for pk in &palavras_chave {
        let mut busca = 0;
        while let Some(pos) = texto[busca..].find(pk) {
            let abs_pos = busca + pos;
            // Verifica se é palavra inteira
            let antes_ok = abs_pos == 0
                || !bytes[abs_pos - 1].is_ascii_alphanumeric() && bytes[abs_pos - 1] != b'_';
            let depois_idx = abs_pos + pk.len();
            let depois_ok = depois_idx >= len
                || (!bytes[depois_idx].is_ascii_alphanumeric() && bytes[depois_idx] != b'_');

            if antes_ok && depois_ok {
                let mut idx = depois_idx;
                // Pula espaços
                while idx < len && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
                    idx += 1;
                }
                // Espera = ou :
                if idx < len && (bytes[idx] == b'=' || bytes[idx] == b':') {
                    idx += 1;
                    // Pula espaços
                    while idx < len && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
                        idx += 1;
                    }
                    // Pula aspas opcionais
                    if idx < len && (bytes[idx] == b'"' || bytes[idx] == b'\'') {
                        idx += 1;
                    }
                    // Lê valor
                    let (valor, _) = ler_segredo(bytes, idx);
                    if valor.len() >= 16 && tem_letra_e_digito(&valor) {
                        achados.push(valor);
                    }
                }
            }
            busca = abs_pos + 1;
        }
    }

    achados
}

fn detectar_email(texto: &str) -> Vec<String> {
    let mut achados = Vec::new();
    let bytes = texto.as_bytes();
    let len = bytes.len();

    for i in 0..len {
        if bytes[i] == b'@' && i > 0 && i + 1 < len {
            // Lê local para trás
            let mut inicio_local = i;
            while inicio_local > 0
                && (bytes[inicio_local - 1].is_ascii_alphanumeric()
                    || bytes[inicio_local - 1] == b'.'
                    || bytes[inicio_local - 1] == b'_'
                    || bytes[inicio_local - 1] == b'-'
                    || bytes[inicio_local - 1] == b'+')
            {
                inicio_local -= 1;
            }
            let local = &texto[inicio_local..i];

            // Lê domínio para frente
            let mut fim_dom = i + 1;
            while fim_dom < len
                && (bytes[fim_dom].is_ascii_alphanumeric()
                    || bytes[fim_dom] == b'.'
                    || bytes[fim_dom] == b'-')
            {
                fim_dom += 1;
            }
            let dominio = &texto[i + 1..fim_dom];

            if local.is_empty() || dominio.is_empty() || !dominio.contains('.') {
                continue;
            }

            // Ignora locais genéricos
            let local_lower = local.to_ascii_lowercase();
            if matches!(
                local_lower.as_str(),
                "noreply" | "no-reply" | "git" | "zylos"
            ) {
                continue;
            }

            // Ignora domínios
            let dom_lower = dominio.to_ascii_lowercase();
            if matches!(
                dom_lower.as_str(),
                "example.com"
                    | "example.org"
                    | "example.net"
                    | "localhost"
                    | "users.noreply.github.com"
                    | "noreply.github.com"
            ) {
                continue;
            }
            if dom_lower.ends_with(".invalid") || dom_lower.ends_with(".test") {
                continue;
            }
            if dom_lower == "anthropic.com" && local_lower == "noreply" {
                continue;
            }

            achados.push(format!("{}@{}", local, dominio));
        }
    }
    achados
}

fn varrer_linha(linha: &str) -> Vec<(Tipo, String)> {
    let mut res = Vec::new();
    for v in detectar_caminho_pessoal(linha) {
        res.push((Tipo::CaminhoPessoal, v));
    }
    for v in detectar_id_interno(linha) {
        res.push((Tipo::IdInterno, v));
    }
    for v in detectar_segredo(linha) {
        res.push((Tipo::Segredo, v));
    }
    for v in detectar_email(linha) {
        res.push((Tipo::Email, v));
    }
    res
}

/// Varre um texto (linha a linha, linha 1-based).
pub fn varrer_texto(arquivo: &str, texto: &str) -> Vec<Achado> {
    let mut achados = Vec::new();
    for (idx, linha) in texto.lines().enumerate() {
        for (tipo, valor) in varrer_linha(linha) {
            achados.push(Achado {
                tipo,
                commit: String::new(),
                arquivo: arquivo.to_string(),
                linha: idx + 1,
                trecho: mascarar(tipo, &valor),
            });
        }
    }
    achados
}

/// Varre o conteúdo de um arquivo. Num binário, olha os trechos legíveis, um por linha: o
/// compilador guarda no `.wasm` o caminho das bibliotecas, com o nome da pessoa no meio. E-mail não
/// conta ali, porque as interfaces do componente têm a mesma cara (`zylos:skill/host@1.0.0`)
/// e bytes soltos também (`Mx7@…` num plugin que já está no repositório).
pub fn varrer_bytes(arquivo: &str, bytes: &[u8]) -> Vec<Achado> {
    if let Ok(texto) = std::str::from_utf8(bytes) {
        return varrer_texto(arquivo, texto);
    }
    let legivel = bytes
        .split(|b| !(b' '..=b'~').contains(b))
        .filter(|trecho| trecho.len() >= 8)
        .map(String::from_utf8_lossy)
        .collect::<Vec<_>>()
        .join("\n");
    let mut achados = varrer_texto(arquivo, &legivel);
    achados.retain(|a| a.tipo != Tipo::Email);
    achados
}

fn varrer_json_recursivo(arquivo_base: &str, caminho: &str, v: &Value) -> Vec<Achado> {
    let mut achados = Vec::new();
    match v {
        Value::String(s) => {
            let alvo = if caminho.is_empty() {
                arquivo_base.to_string()
            } else {
                format!("{}#{}", arquivo_base, caminho)
            };
            for (tipo, valor) in varrer_linha(s) {
                achados.push(Achado {
                    tipo,
                    commit: String::new(),
                    arquivo: alvo.clone(),
                    linha: 0,
                    trecho: mascarar(tipo, &valor),
                });
            }
        }
        Value::Object(map) => {
            for (chave, val) in map {
                let novo_caminho = if caminho.is_empty() {
                    chave.clone()
                } else {
                    format!("{}.{}", caminho, chave)
                };
                achados.extend(varrer_json_recursivo(arquivo_base, &novo_caminho, val));
            }
        }
        Value::Array(arr) => {
            for (i, val) in arr.iter().enumerate() {
                let novo_caminho = format!("{}[{}]", caminho, i);
                achados.extend(varrer_json_recursivo(arquivo_base, &novo_caminho, val));
            }
        }
        _ => {}
    }
    achados
}

/// Varre um JSON campo a campo (recibos, relatórios): `arquivo` vira `<arquivo>#<caminho.do.campo>` (ex.: `recibo.json#itens[2].saida`), linha 0.
pub fn varrer_json(arquivo: &str, v: &serde_json::Value) -> Vec<Achado> {
    varrer_json_recursivo(arquivo, "", v)
}

/// Linhas adicionadas de um diff `git show -U0 --format= ` / `git diff -U0`: usa `+++ b/<arq>` e `@@ -a,b +c,d @@` para o número da linha nova; ignora `+++`.
pub fn varrer_diff(commit: &str, diff: &str) -> Vec<Achado> {
    let mut achados = Vec::new();
    let mut arquivo_atual = String::new();
    let mut linha_atual: usize = 0;
    let mut linhas_restantes: usize = 0;

    for l in diff.lines() {
        if l.starts_with("Binary files") {
            continue;
        }
        if let Some(resto) = l.strip_prefix("+++ b/") {
            arquivo_atual = resto.to_string();
            continue;
        }
        if l.starts_with("+++ /dev/null") {
            arquivo_atual.clear();
            continue;
        }
        if l.starts_with("@@ ") {
            // Extrai +c,d do hunk
            if let Some(pos) = l.find(" +") {
                let resto = &l[pos + 2..];
                let fim = resto.find(' ').unwrap_or(resto.len());
                let nums = &resto[..fim];
                let partes: Vec<&str> = nums.split(',').collect();
                linha_atual = partes[0].parse::<usize>().unwrap_or(0);
                linhas_restantes = if partes.len() > 1 {
                    partes[1].parse::<usize>().unwrap_or(1)
                } else {
                    1
                };
            }
            continue;
        }

        if l.starts_with('+') && !arquivo_atual.is_empty() && linhas_restantes > 0 {
            let conteudo = &l[1..];
            for (tipo, valor) in varrer_linha(conteudo) {
                achados.push(Achado {
                    tipo,
                    commit: commit.to_string(),
                    arquivo: arquivo_atual.clone(),
                    linha: linha_atual,
                    trecho: mascarar(tipo, &valor),
                });
            }
            linha_atual += 1;
            linhas_restantes -= 1;
        } else if l.starts_with('-') {
            // Linha removida, não avança linha_atual das adições
        } else if !l.starts_with('\\') {
            // Linha de contexto ou outra coisa: se estivermos num hunk, avança
            if linhas_restantes > 0 {
                linha_atual += 1;
                linhas_restantes -= 1;
            }
        }
    }
    achados
}

pub struct Excecoes {
    entradas: Vec<([u8; 20], String, Tipo)>,
}

fn hex_para_bytes(s: &str) -> Option<[u8; 20]> {
    if s.len() != 40 {
        return None;
    }
    let mut out = [0u8; 20];
    let bytes = s.as_bytes();
    for i in 0..20 {
        let hi = match bytes[i * 2] {
            b @ b'0'..=b'9' => b - b'0',
            b @ b'a'..=b'f' => b - b'a' + 10,
            b @ b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
        let lo = match bytes[i * 2 + 1] {
            b @ b'0'..=b'9' => b - b'0',
            b @ b'a'..=b'f' => b - b'a' + 10,
            b @ b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

fn parse_tipo(s: &str) -> Option<Tipo> {
    match s {
        "caminho-pessoal" => Some(Tipo::CaminhoPessoal),
        "id-interno" => Some(Tipo::IdInterno),
        "segredo" => Some(Tipo::Segredo),
        "email" => Some(Tipo::Email),
        _ => None,
    }
}

impl Excecoes {
    /// Formato: uma por linha `<sha40> <arquivo> <tipo>` (tipo = caminho-pessoal|id-interno|segredo|email); `#` comenta. SHA que não tenha exatamente 40 hex é ignorado e vira aviso (retornado em `Vec<String>`).
    pub fn ler(texto: &str) -> (Excecoes, Vec<String>) {
        let mut entradas = Vec::new();
        let mut avisos = Vec::new();

        for linha in texto.lines() {
            let linha = linha.trim();
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            let partes: Vec<&str> = linha.splitn(3, ' ').collect();
            if partes.len() < 3 {
                continue;
            }
            let sha = partes[0];
            let arq = partes[1];
            let tipo_str = partes[2];

            if !eh_sha40(sha) {
                avisos.push(format!("aviso: SHA inválido ignorado na exceção: {}", sha));
                continue;
            }

            if let Some(tipo) = parse_tipo(tipo_str) {
                if let Some(bytes) = hex_para_bytes(sha) {
                    entradas.push((bytes, arq.to_string(), tipo));
                }
            }
        }

        (Excecoes { entradas }, avisos)
    }

    pub fn permite(&self, a: &Achado) -> bool {
        if a.commit.len() != 40 {
            return false;
        }
        let Some(sha_bytes) = hex_para_bytes(&a.commit) else {
            return false;
        };
        self.entradas
            .iter()
            .any(|(sha, arq, tipo)| *sha == sha_bytes && arq == &a.arquivo && *tipo == a.tipo)
    }
}

/// Roda no repositório `repo`. `linhas_stdin` = o que o git passa ao gancho pre-push: `<ref local> <sha local> <ref remota> <sha remoto>` por linha. `remoto` = nome do remoto (1º argumento do gancho). `base` = ramo base onde as exceções valem (ex.: "master"): exceções lidas SÓ de `git show <remoto>/<base>:.zylos/vazamento-permitido.txt` (nunca do que está sendo enviado; arquivo ausente = sem exceções).
/// Para cada linha: sha local todo zero = apagar ramo, pula. Sha remoto todo zero = ramo novo: commits = `git rev-list <sha local> --not --remotes=<remoto>`; senão `git rev-list <sha remoto>..<sha local>`. Para cada commit: `git show -U0 --format= --no-ext-diff --no-textconv --no-color <commit>` → varrer_diff. Achados permitidos por exceção saem da lista. recusar = Publico && !achados.is_empty(). Privado nunca recusa (só avisa).
pub fn verificar_push(
    repo: &std::path::Path,
    remoto: &str,
    base: &str,
    linhas_stdin: &str,
    vis: Visibilidade,
) -> Result<Veredito, String> {
    let nulo = "0000000000000000000000000000000000000000";

    // Lê exceções do remoto/base
    let exc_saida = Command::new("git")
        .arg("-c")
        .arg("core.fsmonitor=false")
        .arg("show")
        .arg(format!("{}/{}:{}", remoto, base, ARQ_EXCECOES))
        .current_dir(repo)
        .output()
        .map_err(|e| format!("falha ao executar git show: {}", e))?;

    let (excecoes, avisos) = if exc_saida.status.success() {
        let texto = String::from_utf8_lossy(&exc_saida.stdout).into_owned();
        Excecoes::ler(&texto)
    } else {
        (Excecoes { entradas: vec![] }, vec![])
    };

    let mut todos_achados = Vec::new();

    for linha in linhas_stdin.lines() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let partes: Vec<&str> = linha.split_whitespace().collect();
        if partes.len() < 4 {
            continue;
        }
        let sha_local = partes[1];
        let sha_remoto = partes[3];

        // Apagar ramo
        if sha_local == nulo {
            continue;
        }

        // Lista commits
        let remotos = format!("--remotes={}", remoto);
        let intervalo = format!("{}..{}", sha_remoto, sha_local);
        let rev_args = if sha_remoto == nulo {
            vec![
                "-c",
                "core.fsmonitor=false",
                "rev-list",
                sha_local,
                "--not",
                &remotos,
            ]
        } else {
            vec!["-c", "core.fsmonitor=false", "rev-list", &intervalo]
        };

        let rev_saida = Command::new("git")
            .args(&rev_args)
            .current_dir(repo)
            .output()
            .map_err(|e| format!("falha ao executar git rev-list: {}", e))?;

        if !rev_saida.status.success() {
            return Err(format!(
                "git rev-list falhou: {}",
                String::from_utf8_lossy(&rev_saida.stderr)
            ));
        }

        let commits_str = String::from_utf8_lossy(&rev_saida.stdout);
        for commit in commits_str.lines() {
            let commit = commit.trim();
            if commit.is_empty() {
                continue;
            }

            let show_saida = Command::new("git")
                .arg("-c")
                .arg("core.fsmonitor=false")
                .arg("show")
                .arg("-U0")
                .arg("--format=")
                .arg("--no-ext-diff")
                .arg("--no-textconv")
                .arg("--no-color")
                .arg(commit)
                .current_dir(repo)
                .output()
                .map_err(|e| format!("falha ao executar git show {}: {}", commit, e))?;

            let diff_texto = String::from_utf8_lossy(&show_saida.stdout);
            let mut achados_commit = varrer_diff(commit, &diff_texto);

            // Filtra exceções
            achados_commit.retain(|a| !excecoes.permite(a));
            todos_achados.extend(achados_commit);
        }
    }

    let recusar = matches!(vis, Visibilidade::Publico) && !todos_achados.is_empty();

    Ok(Veredito {
        achados: todos_achados,
        avisos,
        recusar,
    })
}

/// O ramo principal do remoto (`refs/remotes/<remoto>/HEAD`); sem ele, `master`.
fn ramo_padrao(repo: &Path, remoto: &str) -> String {
    let alvo = format!("refs/remotes/{remoto}/HEAD");
    Command::new("git")
        .args([
            "-c",
            "core.fsmonitor=false",
            "symbolic-ref",
            "--short",
            &alvo,
        ])
        .current_dir(repo)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            let nome = String::from_utf8_lossy(&o.stdout).trim().to_string();
            nome.strip_prefix(&format!("{remoto}/")).map(str::to_string)
        })
        .unwrap_or_else(|| "master".to_string())
}

/// Visibilidade pela config `zylos.repoPublico` do repositório (`git config --get zylos.repoPublico`): "false"/"0"/"nao" = Privado; ausente ou qualquer outro = Publico (falha fechada).
pub fn visibilidade(repo: &Path) -> Visibilidade {
    let saida = Command::new("git")
        .arg("-c")
        .arg("core.fsmonitor=false")
        .arg("config")
        .arg("--get")
        .arg("zylos.repoPublico")
        .current_dir(repo)
        .output();

    match saida {
        Ok(s) if s.status.success() => {
            let val = String::from_utf8_lossy(&s.stdout)
                .trim()
                .to_ascii_lowercase();
            if val == "false" || val == "0" || val == "nao" {
                Visibilidade::Privado
            } else {
                Visibilidade::Publico
            }
        }
        _ => Visibilidade::Publico,
    }
}

/// Conteúdo do gancho `.git/hooks/pre-push` (sh): chama `zylos prs pre-push "$1" "$2"` repassando o stdin; sai com o código dele.
pub fn script_gancho() -> &'static str {
    "#!/bin/sh\nexec zylos prs pre-push \"$1\" \"$2\"\n"
}

/// Executa a verificação de pre-push a partir do CLI. Lê stdin inteiro, usa o diretório atual como repo, base "master" ou env ZYLOS_PRS_BASE. Imprime relatório no stderr e retorna 1 se recusar.
pub fn pre_push(remoto: &str) -> i32 {
    let mut stdin_buf = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut stdin_buf) {
        eprintln!("erro ao ler stdin: {}", e);
        return 1;
    }

    let repo = match std::env::current_dir() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("erro ao obter diretório atual: {}", e);
            return 1;
        }
    };

    let base = std::env::var("ZYLOS_PRS_BASE").unwrap_or_else(|_| ramo_padrao(&repo, remoto));
    let vis = visibilidade(&repo);

    match verificar_push(&repo, remoto, &base, &stdin_buf, vis) {
        Ok(veredito) => {
            let rel = veredito.relatorio();
            if !rel.is_empty() {
                eprint!("{}", rel);
            }
            if veredito.recusar {
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("erro na verificação: {}", e);
            1
        }
    }
}

/// Instala o gancho pre-push em `.git/hooks/pre-push` com permissão 0o755.
pub fn instalar_guarda() -> Result<String, String> {
    let hook_path = Path::new(".git/hooks/pre-push");

    if let Some(parent) = hook_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("falha ao criar diretório de hooks: {}", e))?;
    }

    std::fs::write(hook_path, script_gancho())
        .map_err(|e| format!("falha ao escrever hook: {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(hook_path, perms)
            .map_err(|e| format!("falha ao definir permissão do hook: {}", e))?;
    }

    Ok("gancho pre-push instalado em .git/hooks/pre-push".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn teste_varrer_texto_caminhos() {
        // Monta strings em tempo de execução para o próprio arquivo de teste não disparar
        let caminho_win = format!("{}:\\Users\\Fulano2\\x", 'C');
        let texto = format!("linha normal\n{}\noutra linha", caminho_win);
        let achados = varrer_texto("teste.txt", &texto);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].tipo, Tipo::CaminhoPessoal);
        assert_eq!(achados[0].linha, 2);
        assert_eq!(achados[0].trecho, "C:\\U…");

        // Genérico deve ser ignorado
        let caminho_gen = format!("{}:\\Users\\<nome>\\x", 'C');
        let achados2 = varrer_texto("teste.txt", &caminho_gen);
        assert!(achados2.is_empty());

        // /home/user/ genérico
        let achados3 = varrer_texto("teste.txt", "/home/user/x");
        assert!(achados3.is_empty());
    }

    #[test]
    fn texto_com_acentos_nao_entra_em_panico() {
        // Cada detector anda por bytes; um corte fora da borda de um caractere quebraria aqui.
        let base = "ação é: çã/ü\\Ü@ñ.ê sk-ãé ghp_é password=ç ";
        for corte in 0..base.len() {
            if base.is_char_boundary(corte) {
                let _ = varrer_texto("x", &base[corte..]);
            }
        }
    }

    #[test]
    fn teste_varrer_texto_id_interno() {
        let id = format!("cmsg_{}", "a".repeat(26));
        let achados = varrer_texto("log.txt", &format!("evento {}", id));
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].tipo, Tipo::IdInterno);
        assert_eq!(achados[0].trecho, "cmsg…");
    }

    #[test]
    fn teste_varrer_texto_segredo() {
        let token = format!("ghp_{}", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8");
        let achados = varrer_texto("env.txt", &format!("TOKEN={}", token));
        assert!(achados.iter().any(|a| a.tipo == Tipo::Segredo));

        // Senha curta não deve disparar
        let achados2 = varrer_texto("env.txt", "password = \"curta\"");
        assert!(achados2.is_empty());
    }

    #[test]
    fn teste_varrer_diff_linha_certa() {
        let caminho = format!("{}:\\Users\\Fulano2\\docs", 'C');
        let diff = format!(
            "--- a/arquivo.txt\n+++ b/arquivo.txt\n@@ -0,0 +5,2 @@\n+linha normal\n+{caminho}\n"
        );
        let achados = varrer_diff("abc123", &diff);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].linha, 6);
        assert_eq!(achados[0].arquivo, "arquivo.txt");
        assert_eq!(achados[0].commit, "abc123");
    }

    #[test]
    fn binario_ignora_email_e_barra_o_resto() {
        let tipos = |meio: &[u8]| -> Vec<Tipo> {
            let b = [b"\0asm\xff\0".as_slice(), meio, b"\0\xfe"].concat();
            varrer_bytes("x.wasm", &b).iter().map(|a| a.tipo).collect()
        };
        assert!(tipos(b"zylos:skill/host@0.1.0-http").is_empty());
        assert_eq!(tipos(b"/home/fulana/.cargo/x"), [Tipo::CaminhoPessoal]);
    }

    #[test]
    fn teste_varrer_json_caminho() {
        let json_str = r#"{"itens": [{"saida": "/home/JoaoTrabalho/dados"}]}"#;
        let v: Value = serde_json::from_str(json_str).unwrap();
        let achados = varrer_json("recibo.json", &v);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].arquivo, "recibo.json#itens[0].saida");
        assert_eq!(achados[0].linha, 0);
        assert_eq!(achados[0].tipo, Tipo::CaminhoPessoal);
    }

    #[test]
    fn teste_excecoes() {
        let sha_curto = "abc123";
        let sha40 = "a".repeat(40);
        let texto = format!(
            "# comentario\n{} arquivo.txt caminho-pessoal\n{} outro.txt segredo\n",
            sha_curto, sha40
        );
        let (exc, avisos) = Excecoes::ler(&texto);
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("SHA inválido"));
        assert_eq!(exc.entradas.len(), 1);

        let achado = Achado {
            tipo: Tipo::Segredo,
            commit: sha40.clone(),
            arquivo: "outro.txt".to_string(),
            linha: 1,
            trecho: "abcd…".to_string(),
        };
        assert!(exc.permite(&achado));

        let achado2 = Achado {
            tipo: Tipo::Email,
            commit: sha40,
            arquivo: "outro.txt".to_string(),
            linha: 1,
            trecho: "abcd…".to_string(),
        };
        assert!(!exc.permite(&achado2));
    }

    fn git_disponivel() -> bool {
        Command::new("git")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn git_cmd(repo: &Path, args: &[&str]) -> Result<String, String> {
        let out = Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    #[test]
    fn teste_integracao_git() {
        if !git_disponivel() {
            eprintln!("git não disponível, pulando teste de integração");
            return;
        }

        let dir = tempfile::tempdir().expect("criar tempdir");
        let remoto_dir = dir.path().join("remoto.git");
        let clone_dir = dir.path().join("clone");

        // Cria repo bare remoto
        git_cmd(
            dir.path(),
            &["init", "--bare", remoto_dir.to_str().unwrap()],
        )
        .unwrap();

        // Clona
        git_cmd(
            dir.path(),
            &[
                "clone",
                remoto_dir.to_str().unwrap(),
                clone_dir.to_str().unwrap(),
            ],
        )
        .unwrap();

        let cfg = &["-c", "user.name=t", "-c", "user.email=t@example.com"];

        // Commit normal
        std::fs::write(clone_dir.join("README.md"), "# Projeto\n").unwrap();
        let mut cmd_add = Command::new("git");
        cmd_add
            .args(cfg)
            .args(["add", "README.md"])
            .current_dir(&clone_dir);
        assert!(
            cmd_add.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let mut cmd_commit = Command::new("git");
        cmd_commit
            .args(cfg)
            .args(["commit", "-m", "inicial"])
            .current_dir(&clone_dir);
        assert!(
            cmd_commit.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let mut cmd_push = Command::new("git");
        cmd_push
            .args(cfg)
            .args(["push", "origin", "master"])
            .current_dir(&clone_dir);
        assert!(
            cmd_push.output().unwrap().status.success(),
            "git falhou no teste"
        );

        // Verifica push normal (sem vazamento)
        let sha_remoto = git_cmd(&clone_dir, &["rev-parse", "HEAD"]).unwrap();
        let _stdin_normal = format!(
            "refs/heads/master {} refs/heads/master 0000000000000000000000000000000000000000\n",
            sha_remoto
        );
        // Para o primeiro push (ramo novo no contexto do hook), usamos sha_remoto todo zero
        let stdin_primeiro = format!(
            "refs/heads/master {} refs/heads/master 0000000000000000000000000000000000000000\n",
            sha_remoto
        );

        let veredito = verificar_push(
            &clone_dir,
            "origin",
            "master",
            &stdin_primeiro,
            Visibilidade::Publico,
        )
        .unwrap();
        assert!(!veredito.recusar, "push normal não deve recusar");

        // Commit com caminho pessoal
        let caminho_vazado = format!("{}:\\Users\\CarlosDev\\projeto", 'C');
        std::fs::write(clone_dir.join("config.txt"), &caminho_vazado).unwrap();

        let mut cmd_add2 = Command::new("git");
        cmd_add2
            .args(cfg)
            .args(["add", "config.txt"])
            .current_dir(&clone_dir);
        assert!(
            cmd_add2.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let mut cmd_commit2 = Command::new("git");
        cmd_commit2
            .args(cfg)
            .args(["commit", "-m", "adiciona config"])
            .current_dir(&clone_dir);
        assert!(
            cmd_commit2.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let sha_novo = git_cmd(&clone_dir, &["rev-parse", "HEAD"]).unwrap();
        let stdin_vazado = format!(
            "refs/heads/master {} refs/heads/master {}\n",
            sha_novo, sha_remoto
        );

        // Público deve recusar
        let veredito_pub = verificar_push(
            &clone_dir,
            "origin",
            "master",
            &stdin_vazado,
            Visibilidade::Publico,
        )
        .unwrap();
        assert!(veredito_pub.recusar, "público deve recusar vazamento");
        assert!(!veredito_pub.achados.is_empty());
        let rel = veredito_pub.relatorio();
        assert!(
            rel.contains("config.txt:1"),
            "relatório deve apontar arquivo:1, got: {}",
            rel
        );

        // Privado não recusa mas avisa
        let veredito_priv = verificar_push(
            &clone_dir,
            "origin",
            "master",
            &stdin_vazado,
            Visibilidade::Privado,
        )
        .unwrap();
        assert!(!veredito_priv.recusar, "privado não deve recusar");
        assert!(!veredito_priv.achados.is_empty());

        // Grava exceção no master remoto
        let exc_content = format!("{} config.txt caminho-pessoal\n", sha_novo);
        std::fs::create_dir_all(clone_dir.join(".zylos")).unwrap();
        std::fs::write(clone_dir.join(ARQ_EXCECOES), &exc_content).unwrap();

        let mut cmd_add3 = Command::new("git");
        cmd_add3
            .args(cfg)
            .args(["add", ARQ_EXCECOES])
            .current_dir(&clone_dir);
        assert!(
            cmd_add3.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let mut cmd_commit3 = Command::new("git");
        cmd_commit3
            .args(cfg)
            .args(["commit", "-m", "adiciona excecao"])
            .current_dir(&clone_dir);
        assert!(
            cmd_commit3.output().unwrap().status.success(),
            "git falhou no teste"
        );

        let mut cmd_push2 = Command::new("git");
        cmd_push2
            .args(cfg)
            .args(["push", "origin", "master"])
            .current_dir(&clone_dir);
        assert!(
            cmd_push2.output().unwrap().status.success(),
            "git falhou no teste"
        );

        // Agora verifica novamente com exceção no remoto
        let veredito_exc = verificar_push(
            &clone_dir,
            "origin",
            "master",
            &stdin_vazado,
            Visibilidade::Publico,
        )
        .unwrap();
        assert!(
            !veredito_exc.recusar,
            "com exceção gravada no remoto, não deve recusar"
        );
    }
}
