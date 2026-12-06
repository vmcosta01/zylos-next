//! Comandos de shell e apagamentos escondidos em código Python e JavaScript.
//!
//! `codigo.executar` também roda Python e Node, e `shutil.rmtree(os.path.expanduser("~"))`
//! apaga a pasta pessoal tão bem quanto `rm -rf ~`. Aqui as chamadas conhecidas viram o comando
//! de shell equivalente (`os.system("x")` → `x`, `shutil.rmtree(p)` → `rm -rf p`) e passam pelo
//! mesmo classificador. Argumento que não é texto literal vira `$expressao`, que o classificador
//! trata como alvo desconhecido (confirmar). Não é um analisador de Python nem de JavaScript:
//! pega as formas comuns e, na dúvida, escala.

use crate::{avaliar, Avaliacao, ContextoRisco};
use regex::Regex;
use std::sync::OnceLock;

/// Como cada chamada vira comando.
#[derive(Clone, Copy)]
enum Forma {
    /// O argumento é a linha de comando (ou a lista de argv).
    Comando,
    /// Apagar recursivo: `rm -rf <arg>`.
    ApagarArvore,
    /// Apagar recursivo só se a chamada tiver `recursive` (Node `fs.rm`).
    ApagarSeRecursivo,
    /// Apagar um arquivo: `rm <arg>`.
    Apagar,
    /// Esvaziar ou sobrescrever: `truncate <arg>`.
    Truncar,
}

fn chamadas_python() -> &'static [(&'static str, Forma)] {
    &[
        ("os.system", Forma::Comando),
        ("os.popen", Forma::Comando),
        ("subprocess.run", Forma::Comando),
        ("subprocess.call", Forma::Comando),
        ("subprocess.check_call", Forma::Comando),
        ("subprocess.check_output", Forma::Comando),
        ("subprocess.Popen", Forma::Comando),
        ("subprocess.getoutput", Forma::Comando),
        ("subprocess.getstatusoutput", Forma::Comando),
        ("shutil.rmtree", Forma::ApagarArvore),
        ("os.removedirs", Forma::ApagarArvore),
        ("os.remove", Forma::Apagar),
        ("os.unlink", Forma::Apagar),
        ("os.rmdir", Forma::Apagar),
        ("os.truncate", Forma::Truncar),
    ]
}

fn chamadas_js() -> &'static [(&'static str, Forma)] {
    &[
        ("execSync", Forma::Comando),
        ("execFileSync", Forma::Comando),
        ("spawnSync", Forma::Comando),
        ("exec", Forma::Comando),
        ("execFile", Forma::Comando),
        ("spawn", Forma::Comando),
        ("rmSync", Forma::ApagarSeRecursivo),
        ("rmdirSync", Forma::ApagarSeRecursivo),
        ("rm", Forma::ApagarSeRecursivo),
        ("rmdir", Forma::ApagarSeRecursivo),
        ("unlinkSync", Forma::Apagar),
        ("unlink", Forma::Apagar),
        ("truncateSync", Forma::Truncar),
        ("writeFileSync", Forma::Truncar),
        ("Deno.remove", Forma::ApagarSeRecursivo),
    ]
}

fn re_python() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        let nomes: Vec<String> = chamadas_python()
            .iter()
            .map(|(n, _)| regex::escape(n))
            .collect();
        Regex::new(&format!(r"(?:^|[^\w.])({})\s*\(", nomes.join("|"))).unwrap()
    })
}

fn re_js() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        let nomes: Vec<String> = chamadas_js()
            .iter()
            .map(|(n, _)| regex::escape(n))
            .collect();
        // `fs.rmSync(`, `child_process.execSync(`, `execSync(` (desestruturado), `cp.exec(`.
        Regex::new(&format!(r"(?:^|[^\w])({})\s*\(", nomes.join("|"))).unwrap()
    })
}

/// O primeiro argumento de uma chamada que começa em `s` (logo depois do `(`), e o texto da
/// chamada inteira (até o `)` que fecha), para procurar opções como `recursive`.
fn primeiro_argumento(s: &str, python: bool) -> (Argumento, &str) {
    let fim = fim_da_chamada(s);
    let chamada = &s[..fim];
    let t = chamada.trim_start();
    (ler_argumento(t, python), chamada)
}

#[derive(Debug, PartialEq)]
enum Argumento {
    Texto(String),
    Lista(Vec<String>),
    /// Expressão que não é literal (variável, concatenação, chamada).
    Expressao(String),
}

/// Posição do `)` que fecha a chamada (ou o fim), respeitando aspas e parênteses.
fn fim_da_chamada(s: &str) -> usize {
    let b = s.as_bytes();
    let mut nivel = 0i32;
    let mut i = 0;
    let mut aspas: Option<u8> = None;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = aspas {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                aspas = None;
            }
        } else {
            match c {
                b'"' | b'\'' | b'`' => aspas = Some(c),
                b'(' | b'[' | b'{' => nivel += 1,
                b')' | b']' | b'}' => {
                    if nivel == 0 {
                        return i;
                    }
                    nivel -= 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    b.len()
}

/// Lê um literal de texto no começo de `t` (com prefixo `r`, `f`, `b` do Python). Devolve o
/// conteúdo e o resto.
fn literal(t: &str, python: bool) -> Option<(String, &str)> {
    let mut s = t;
    let mut formatado = false;
    if python {
        let prefixo: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        if prefixo.len() <= 2 && prefixo.chars().all(|c| "rRfFbBuU".contains(c)) {
            formatado = prefixo.to_ascii_lowercase().contains('f');
            s = &s[prefixo.len()..];
        }
    }
    let q = s.chars().next()?;
    if !matches!(q, '"' | '\'' | '`') || (python && q == '`') {
        return None;
    }
    let triplo = python && s.starts_with(&q.to_string().repeat(3));
    let abre = if triplo { 3 } else { 1 };
    let corpo = &s[abre..];
    let fecha = if triplo {
        corpo.find(&q.to_string().repeat(3))?
    } else {
        let mut i = 0;
        let b = corpo.as_bytes();
        loop {
            if i >= b.len() {
                return None;
            }
            if b[i] == b'\\' {
                i += 2;
                continue;
            }
            if b[i] == q as u8 {
                break i;
            }
            i += 1;
        }
    };
    let mut texto = corpo[..fecha]
        .replace("\\\\", "\u{0}")
        .replace(&format!("\\{q}"), &q.to_string())
        .replace('\u{0}', "\\");
    // `f"{x}"` e `` `${x}` `` são calculados na hora: viram `$x` para o classificador.
    if formatado || q == '`' {
        texto = texto
            .replace("${", "$")
            .replace('{', "${")
            .replace("$$", "$");
    }
    Some((texto, &corpo[fecha + abre..]))
}

fn ler_argumento(t: &str, python: bool) -> Argumento {
    if let Some((txt, _)) = literal(t, python) {
        return Argumento::Texto(txt);
    }
    if let Some(dentro) = t.strip_prefix('[') {
        let mut itens = Vec::new();
        let mut resto = dentro.trim_start();
        loop {
            if resto.starts_with(']') || resto.is_empty() {
                return Argumento::Lista(itens);
            }
            match literal(resto, python) {
                Some((txt, r)) => {
                    itens.push(txt);
                    resto = r.trim_start().trim_start_matches(',').trim_start();
                }
                None => {
                    // Item que não é literal: a lista inteira é desconhecida.
                    let fim = fim_da_chamada(dentro);
                    return Argumento::Expressao(dentro[..fim].trim().to_string());
                }
            }
        }
    }
    // `os.path.expanduser("~/x")`, `Path.home()`, `os.homedir()`: a pasta pessoal.
    let sem = t.trim();
    for f in [
        "os.path.expanduser(",
        "Path.home()",
        "os.homedir()",
        "homedir()",
    ] {
        if let Some(r) = sem.strip_prefix(f) {
            if f.ends_with('(') {
                if let Some((txt, _)) = literal(r.trim_start(), python) {
                    return Argumento::Texto(txt);
                }
            } else if r.trim().is_empty() || r.trim_start().starts_with(',') {
                return Argumento::Texto("~".into());
            }
        }
    }
    let fim = {
        // A expressão vai até a vírgula do mesmo nível.
        let b = sem.as_bytes();
        let mut nivel = 0;
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'(' | b'[' | b'{' => nivel += 1,
                b')' | b']' | b'}' => nivel -= 1,
                b',' if nivel == 0 => break,
                _ => {}
            }
            i += 1;
        }
        i
    };
    Argumento::Expressao(sem[..fim].trim().to_string())
}

/// Aspas simples de shell em volta, para o classificador ver uma palavra só.
fn citar(s: &str) -> String {
    if s.is_empty() {
        return "''".into();
    }
    if s.chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-~$+:@".contains(c))
    {
        return s.to_string();
    }
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn alvo(a: &Argumento) -> String {
    match a {
        Argumento::Texto(t) => {
            // `$x` (de f-string) continua desconhecido; o resto vai entre aspas simples.
            if t.contains('$') {
                format!("\"{}\"", t.replace('"', "\\\""))
            } else {
                citar(t)
            }
        }
        Argumento::Lista(v) => v.iter().map(|s| citar(s)).collect::<Vec<_>>().join(" "),
        Argumento::Expressao(_) => "\"$EXPRESSAO\"".into(),
    }
}

/// Desfaz os disfarces comuns de nome no Python antes da busca: `__import__("os")`,
/// `getattr(os, "system")`, `import shutil as s` e `from shutil import rmtree [as r]`.
/// Sem isso, `s.rmtree("/")` ou `rmtree("/")` passavam como seguros.
fn normalizar_python(codigo: &str) -> String {
    static RES: OnceLock<[Regex; 4]> = OnceLock::new();
    let [import_dinamico, getattr, import_como, from_import] = RES.get_or_init(|| {
        [
            Regex::new(r#"__import__\(\s*['"]([\w.]+)['"]\s*\)"#).unwrap(),
            Regex::new(r#"getattr\(\s*([\w.]+)\s*,\s*['"](\w+)['"]\s*\)"#).unwrap(),
            Regex::new(r"\bimport\s+([\w.]+)\s+as\s+(\w+)").unwrap(),
            Regex::new(r"(?m)^\s*from\s+([\w.]+)\s+import\s+\(?([^)\n]+)").unwrap(),
        ]
    });
    let mut t = import_dinamico.replace_all(codigo, "$1").into_owned();
    t = getattr.replace_all(&t, "$1.$2").into_owned();
    let mut trocas: Vec<(String, String)> = Vec::new();
    for c in import_como.captures_iter(&t) {
        trocas.push((format!("{}.", &c[2]), format!("{}.", &c[1])));
    }
    for c in from_import.captures_iter(&t) {
        let modulo = &c[1];
        for item in c[2].split(',') {
            let mut partes = item.split_whitespace();
            let (Some(nome), resto) = (partes.next(), partes.collect::<Vec<_>>()) else {
                continue;
            };
            if nome == "*" {
                for (n, _) in chamadas_python() {
                    if let Some(f) = n.strip_prefix(&format!("{modulo}.")) {
                        trocas.push((format!("{f}("), format!("{n}(")));
                    }
                }
                continue;
            }
            let apelido = match resto.as_slice() {
                ["as", a] => *a,
                _ => nome,
            };
            let cheio = format!("{modulo}.{nome}");
            if chamadas_python().iter().any(|(n, _)| *n == cheio) {
                trocas.push((format!("{apelido}("), format!("{cheio}(")));
            }
        }
    }
    for (de, para) in trocas {
        // Só o nome solto (sem letra nem ponto antes), para não mexer em `x.s.algo`.
        let re = Regex::new(&format!(r"(^|[^\w.]){}\s*", regex::escape(&de))).unwrap();
        t = re
            .replace_all(&t, |c: &regex::Captures| format!("{}{para}", &c[1]))
            .into_owned();
    }
    t
}

/// Os comandos de shell equivalentes ao que o código faz, para o classificador.
///
/// `linguagem`: `bash`/`sh`/`shell`, `python` ou `javascript`/`node`/`js`. Outra linguagem não
/// devolve nada.
pub fn comandos_do_codigo(linguagem: &str, codigo: &str) -> Vec<String> {
    let l = linguagem.to_ascii_lowercase();
    let (re, tabela, python) = match l.as_str() {
        "bash" | "sh" | "shell" | "zsh" | "powershell" | "pwsh" | "cmd" => {
            return vec![codigo.to_string()]
        }
        "python" | "python3" | "py" => (re_python(), chamadas_python(), true),
        "javascript" | "node" | "js" | "typescript" | "ts" | "deno" => {
            (re_js(), chamadas_js(), false)
        }
        _ => return Vec::new(),
    };
    let normalizado;
    let codigo = if python {
        normalizado = normalizar_python(codigo);
        normalizado.as_str()
    } else {
        codigo
    };
    let mut v = Vec::new();
    for m in re.captures_iter(codigo) {
        let nome = m.get(1).unwrap().as_str();
        let depois = &codigo[m.get(0).unwrap().end()..];
        let Some(forma) = tabela.iter().find(|(n, _)| *n == nome).map(|(_, f)| *f) else {
            continue;
        };
        let (arg, chamada) = primeiro_argumento(depois, python);
        let cmd = match forma {
            Forma::Comando => match &arg {
                Argumento::Texto(t) => t.clone(),
                Argumento::Lista(l) => l.iter().map(|s| citar(s)).collect::<Vec<_>>().join(" "),
                // Comando calculado: o classificador não vê o programa, então é desconhecido.
                Argumento::Expressao(_) => "eval \"$EXPRESSAO\"".into(),
            },
            Forma::ApagarArvore => format!("rm -rf {}", alvo(&arg)),
            Forma::ApagarSeRecursivo => {
                if chamada.contains("recursive") {
                    format!("rm -rf {}", alvo(&arg))
                } else {
                    format!("rm {}", alvo(&arg))
                }
            }
            Forma::Apagar => format!("rm {}", alvo(&arg)),
            Forma::Truncar => format!("truncate -s 0 {}", alvo(&arg)),
        };
        v.push(cmd);
    }
    v
}

/// Avalia o código inteiro: o pior dos comandos encontrados.
pub fn avaliar_codigo(linguagem: &str, codigo: &str, ctx: &ContextoRisco) -> Avaliacao {
    let mut a = Avaliacao::segura();
    for c in comandos_do_codigo(linguagem, codigo) {
        a.juntar(avaliar(&c, ctx));
    }
    a
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::RaioDeExplosao::*;
    use std::path::PathBuf;

    fn ctx() -> ContextoRisco {
        ContextoRisco {
            pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
            casa: Some(PathBuf::from("/home/u")),
            ..Default::default()
        }
    }

    fn nivel(l: &str, c: &str) -> crate::RaioDeExplosao {
        avaliar_codigo(l, c, &ctx()).nivel
    }

    #[test]
    fn python_que_apaga_a_casa_e_catastrofico() {
        for c in [
            "import shutil, os\nshutil.rmtree(os.path.expanduser('~'))",
            "import shutil\nshutil.rmtree('/home/u')",
            "import os\nos.system('rm -rf ~')",
            "import subprocess\nsubprocess.run(['rm', '-rf', '/home/u/.ssh'])",
            "import subprocess\nsubprocess.run(\"rm -rf /\", shell=True)",
            "from pathlib import Path\nimport shutil\nshutil.rmtree(Path.home())",
            "import os\nos.remove('/home/u/.ssh/id_ed25519')",
        ] {
            assert_eq!(nivel("python", c), Catastrofico, "{c}");
        }
    }

    #[test]
    fn python_comum_passa() {
        for c in [
            "print(1 + 1)",
            "import json\nprint(json.dumps({'a': 1}))",
            "import shutil\nshutil.rmtree('build')",
            "import os\nos.remove('saida.csv')",
            "import subprocess\nprint(subprocess.run(['git', 'status'], capture_output=True).stdout)",
            "with open('x.txt', 'w') as f:\n    f.write('oi')",
        ] {
            assert!(nivel("python", c).roda_direto(), "{c}");
        }
    }

    #[test]
    fn python_com_alvo_calculado_pede_confirmacao() {
        assert_eq!(
            nivel("python", "import shutil\nshutil.rmtree(alvo)"),
            Confirmar
        );
        assert_eq!(nivel("python", "import os\nos.system(cmd)"), Confirmar);
        assert_eq!(
            nivel("python", "import os\nos.system(f'rm -rf {pasta}')"),
            Confirmar
        );
    }

    #[test]
    fn node_que_apaga_a_casa_e_catastrofico() {
        for c in [
            "const fs = require('fs'); const os = require('os');\nfs.rmSync(os.homedir(), {recursive: true, force: true});",
            "require('child_process').execSync('rm -rf ~/.aws')",
            "const { execSync } = require('child_process'); execSync(`rm -rf /`);",
            "require('fs').rmSync('/etc', { recursive: true })",
        ] {
            assert_eq!(nivel("javascript", c), Catastrofico, "{c}");
        }
    }

    #[test]
    fn node_comum_passa() {
        for c in [
            "console.log([1,2,3].map(x => x * 2))",
            "require('fs').writeFileSync('saida.json', '{}')",
            "require('fs').rmSync('dist', { recursive: true, force: true })",
            "const { execSync } = require('child_process'); console.log(execSync('git log -1').toString())",
        ] {
            assert!(nivel("node", c).roda_direto(), "{c}");
        }
    }

    #[test]
    fn template_com_variavel_pede_confirmacao() {
        assert_eq!(
            nivel("js", "require('child_process').execSync(`rm -rf ${alvo}`)"),
            Confirmar
        );
    }

    #[test]
    fn bash_vai_inteiro() {
        assert_eq!(
            comandos_do_codigo("bash", "ls\nrm -rf ~"),
            vec!["ls\nrm -rf ~"]
        );
        assert!(comandos_do_codigo("rust", "fn main(){}").is_empty());
    }
}
