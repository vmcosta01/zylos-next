//! Leitura do texto de ajuda.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::{ErroCli, Res};

/// Uma opção (`-v, --verbose <NIVEL>  descrição`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Opt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curto: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valor: Option<String>,
    pub descricao: String,
}

impl Opt {
    pub fn nome(&self) -> &str {
        self.longo
            .as_deref()
            .or(self.curto.as_deref())
            .unwrap_or("")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CliTree {
    /// Nome do comando (`git`, ou `commit` dentro de `git`).
    pub name: String,
    pub descricao: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uso: Option<String>,
    pub subcommands: Vec<CliTree>,
    pub options: Vec<Opt>,
    /// Como pedir JSON (`--json`, `--format json`), quando a CLI tiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<String>,
    /// Argumentos que mostraram a ajuda (`["commit", "-h"]`), reusados na verificação.
    #[serde(default)]
    pub ajuda: Vec<String>,
}

impl CliTree {
    /// Quantos comandos e opções a árvore tem ao todo.
    pub fn tamanho(&self) -> usize {
        1 + self.options.len() + self.subcommands.iter().map(CliTree::tamanho).sum::<usize>()
    }
}

/// Seções cujas linhas indentadas não são subcomandos.
const NAO_COMANDOS: &[&str] = &[
    "option",
    "flag",
    "argument",
    "example",
    "environment",
    "config",
    "getting help",
    "usage",
    "learn more",
    "feedback",
    "one of",
    "values",
    "following",
    "inherited",
    "global",
];

fn e_cabecalho(linha: &str) -> bool {
    let recuo = linha.len() - linha.trim_start().len();
    let t = linha.trim();
    !t.is_empty() && recuo <= 1 && !t.starts_with('-') && (t.ends_with(':') || recuo == 0)
}

fn secao_de_comandos(cab: &str) -> bool {
    let c = cab.to_lowercase();
    !NAO_COMANDOS.iter().any(|n| c.contains(n))
}

fn secao_de_opcoes(cab: &str) -> bool {
    let c = cab.to_lowercase();
    c.contains("option") || c.contains("flag")
}

/// Divide `espec   descrição` na primeira sequência de 2+ espaços, tab ou ` -- `.
fn dividir(t: &str) -> (String, String) {
    if let Some(i) = t.find(" -- ") {
        return (t[..i].trim().into(), t[i + 4..].trim().into());
    }
    let bytes = t.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'\t' || (bytes[i] == b' ' && bytes.get(i + 1) == Some(&b' ')) {
            return (t[..i].trim().into(), t[i..].trim().into());
        }
    }
    (t.trim().into(), String::new())
}

fn e_nome_comando(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|p| p.is_ascii_lowercase())
        && s.chars()
            .all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '-' || x == '_')
}

fn ler_opcao(t: &str) -> Option<Opt> {
    // `-x`, `--xyz`, `-?`; não "- item de lista" nem "---".
    let depois = t.trim_start_matches('-');
    let tracos = t.len() - depois.len();
    let ok = (tracos == 1 || tracos == 2)
        && depois
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '?');
    if !ok {
        return None;
    }
    let (espec, descricao) = dividir(t);
    let mut o = Opt {
        descricao,
        ..Default::default()
    };
    for parte in espec.split(", ") {
        let parte = parte.trim();
        if !parte.starts_with('-') {
            continue;
        }
        let fim = parte.find([' ', '=', '[', '<']).unwrap_or(parte.len());
        let (flag, resto) = parte.split_at(fim);
        let flag = flag.trim_end_matches("...").to_string();
        let resto = resto.trim_start_matches(['=', ' ']).trim();
        if !resto.is_empty() && o.valor.is_none() {
            o.valor = Some(resto.to_string());
        }
        if flag.starts_with("--") || flag.len() > 2 {
            o.longo.get_or_insert(flag);
        } else {
            o.curto.get_or_insert(flag);
        }
    }
    (o.curto.is_some() || o.longo.is_some()).then_some(o)
}

/// Monta a árvore a partir do texto de ajuda (sem subcomandos recursivos).
pub fn parse_help_text(nome: &str, texto: &str) -> CliTree {
    let mut arv = CliTree {
        name: nome.into(),
        ..Default::default()
    };
    let mut secao = String::new();
    let mut proximo_e_uso = false;
    let mut vistos = std::collections::BTreeSet::new();
    // Cabeçalho da seção de cada subcomando candidato (filtrado no fim).
    let mut secoes: Vec<String> = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim_end().replace('\t', "    ");
        let t = linha.trim();
        if t.is_empty() {
            continue;
        }
        let minus = t.to_lowercase();
        if proximo_e_uso {
            arv.uso.get_or_insert(t.to_string());
            proximo_e_uso = false;
            continue;
        }
        if minus.starts_with("usage:") {
            let resto = t[6..].trim();
            if resto.is_empty() {
                proximo_e_uso = true;
            } else {
                arv.uso.get_or_insert(resto.to_string());
            }
            secao = "usage".into();
            continue;
        }
        // Continuação do uso em várias linhas (git).
        let recuo_atual = linha.len() - linha.trim_start().len();
        if secao == "usage" && recuo_atual >= 4 && !t.starts_with('-') {
            if let Some(u) = arv.uso.as_mut() {
                u.push(' ');
                u.push_str(t);
                continue;
            }
        }
        if minus == "usage" {
            proximo_e_uso = true;
            continue;
        }
        if let Some(o) = ler_opcao(t) {
            if !arv.options.iter().any(|x| x.nome() == o.nome()) {
                arv.options.push(o);
            }
            continue;
        }
        if e_cabecalho(&linha) {
            if arv.descricao.is_empty()
                && !t.ends_with(':')
                && t.len() > 10
                && !minus.starts_with(&nome.to_lowercase())
                && t.chars().any(|c| c.is_ascii_lowercase())
            {
                arv.descricao = t.to_string();
            }
            secao = t.to_string();
            continue;
        }
        if secao.is_empty() || !secao_de_comandos(&secao) || secao_de_opcoes(&secao) {
            continue;
        }
        let recuo = linha.len() - linha.trim_start().len();
        if recuo < 2 {
            continue;
        }
        // Lista separada por vírgulas (npm: "access, adduser, audit,").
        if t.contains(", ") && !t.contains("  ") {
            let nomes: Vec<&str> = t
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if nomes.len() > 1 && nomes.iter().all(|n| e_nome_comando(n)) {
                for n in nomes {
                    if vistos.insert(n.to_string()) {
                        arv.subcommands.push(CliTree {
                            name: n.into(),
                            ..Default::default()
                        });
                        secoes.push(secao.clone());
                    }
                }
            }
            continue;
        }
        let (espec, descricao) = dividir(t);
        if descricao.is_empty() {
            continue;
        }
        // "build, b", "auth:", "buildx*"
        let primeiro = espec
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .trim_end_matches([':', '*'])
            .to_string();
        if e_nome_comando(&primeiro)
            && espec.split_whitespace().count() <= 3
            && vistos.insert(primeiro.clone())
        {
            arv.subcommands.push(CliTree {
                name: primeiro,
                descricao,
                ..Default::default()
            });
            secoes.push(secao.clone());
        }
    }
    // Só é subcomando se a seção diz "command" ou se o uso aceita um comando (`git <command>`,
    // `docker COMMAND`). Sem isso, listas de valores (`gnu`, `posix` do tar) virariam
    // subcomandos.
    let uso_aceita = arv
        .uso
        .as_deref()
        .map(|u| u.to_lowercase().contains("command"))
        .unwrap_or(false);
    let subs = std::mem::take(&mut arv.subcommands);
    arv.subcommands = subs
        .into_iter()
        .zip(secoes)
        .filter(|(_, sec)| uso_aceita || sec.to_lowercase().contains("command"))
        .map(|(s, _)| s)
        .collect();
    arv.json = detectar_json(&arv.options);
    arv
}

fn detectar_json(opcoes: &[Opt]) -> Option<String> {
    for o in opcoes {
        if o.longo.as_deref() == Some("--json") {
            return Some("--json".into());
        }
    }
    for o in opcoes {
        let v = o.valor.clone().unwrap_or_default().to_lowercase();
        let d = o.descricao.to_lowercase();
        let nome = o.nome();
        let formato = matches!(
            nome,
            "--format" | "--output" | "-o" | "--output-format" | "--out"
        );
        if formato && (v.contains("json") || d.contains("json")) {
            return Some(format!("{nome} json"));
        }
    }
    None
}

fn nome_valido(bin: &str) -> bool {
    !bin.is_empty()
        && bin
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c))
}

/// Roda `args` com ambiente de ajuda (sem cor, sem paginador) e devolve stdout+stderr se
/// parecer ajuda.
pub(crate) fn rodar_ajuda(bin: &str, args: &[String], limite: Duration) -> Option<(i32, String)> {
    let pasta = tempfile::tempdir().ok()?;
    let mut c = Command::new(bin);
    c.args(args)
        .current_dir(pasta.path())
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for k in [
        "PATH",
        "SYSTEMROOT",
        "SystemRoot",
        "WINDIR",
        "PATHEXT",
        "TEMP",
        "TMP",
        "HOME",
        "USERPROFILE",
        "LANG",
    ] {
        if let Ok(v) = std::env::var(k) {
            c.env(k, v);
        }
    }
    c.env("NO_COLOR", "1")
        .env("PAGER", "cat")
        .env("GIT_PAGER", "cat")
        .env("MANPAGER", "cat")
        .env("TERM", "dumb")
        .env("COLUMNS", "120")
        .env("GH_NO_UPDATE_NOTIFIER", "1");
    let mut filho = c.spawn().ok()?;
    let mut out = filho.stdout.take()?;
    let mut err = filho.stderr.take()?;
    let a = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut out, &mut s);
        s
    });
    let b = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut err, &mut s);
        s
    });
    let inicio = Instant::now();
    let status = loop {
        match filho.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if inicio.elapsed() > limite => {
                let _ = filho.kill();
                let _ = filho.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => return None,
        }
    };
    let mut texto = a.join().unwrap_or_default();
    let e = b.join().unwrap_or_default();
    if texto.trim().is_empty() {
        texto = e;
    }
    Some((status.code().unwrap_or(-1), texto))
}

pub(crate) fn parece_ajuda(codigo: i32, texto: &str) -> bool {
    let m = texto.to_lowercase();
    let palavras =
        m.contains("usage") || m.contains("options") || m.contains("commands") || m.contains(" -h");
    !texto.trim().is_empty()
        && (codigo == 0 || palavras)
        && texto.lines().count() >= 2
        && !m.contains("command not found")
        && !m.contains("unknown command")
}

fn obter(bin: &str, prefixo: &[String]) -> Option<(Vec<String>, String)> {
    let mut tentativas: Vec<Vec<String>> = vec![
        [prefixo, &["--help".to_string()]].concat(),
        [prefixo, &["-h".to_string()]].concat(),
    ];
    tentativas.push([&["help".to_string()], prefixo].concat());
    for args in tentativas {
        if let Some((c, t)) = rodar_ajuda(bin, &args, Duration::from_secs(10)) {
            if parece_ajuda(c, &t) {
                return Some((args, t));
            }
        }
    }
    None
}

/// Lê a ajuda do binário e de até `max_sub` subcomandos (um nível).
pub fn parse_help_com(bin: &str, max_sub: usize) -> Res<CliTree> {
    if !nome_valido(bin) {
        return Err(ErroCli::NomeInvalido(bin.into()));
    }
    if rodar_ajuda(bin, &["--version".into()], Duration::from_secs(10)).is_none()
        && rodar_ajuda(bin, &["--help".into()], Duration::from_secs(10)).is_none()
    {
        return Err(ErroCli::NaoEncontrado(bin.into()));
    }
    let (ajuda, texto) = obter(bin, &[]).ok_or_else(|| ErroCli::SemAjuda(bin.into()))?;
    let mut arv = parse_help_text(bin, &texto);
    arv.ajuda = ajuda;
    for sub in arv.subcommands.iter_mut().take(max_sub) {
        if let Some((args, t)) = obter(bin, std::slice::from_ref(&sub.name)) {
            let filho = parse_help_text(&sub.name, &t);
            sub.options = filho.options;
            sub.uso = filho.uso;
            sub.json = filho.json;
            if sub.descricao.is_empty() {
                sub.descricao = filho.descricao;
            }
            sub.ajuda = args;
        }
    }
    if arv.json.is_none() && arv.subcommands.iter().any(|s| s.json.is_some()) {
        arv.json = arv.subcommands.iter().find_map(|s| s.json.clone());
    }
    Ok(arv)
}

/// Lê a ajuda do binário e de até 40 subcomandos.
pub fn parse_help(bin: &str) -> Res<CliTree> {
    parse_help_com(bin, 40)
}
