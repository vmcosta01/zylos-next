//! Reconhece quando uma chamada apaga arquivo e quando o apagar é simples de conferir: alvo
//! escrito por extenso, relativo, dentro da pasta de trabalho. Na dúvida, não é simples.

use regex::Regex;
use std::sync::LazyLock;

/// A ferramenta comum apaga algo nesta chamada?
pub(crate) fn pelos_argumentos(nome: &str, args: &serde_json::Value) -> bool {
    match nome {
        "arquivos.aplicar_patch" => args
            .get("patch")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|patch| {
                patch
                    .lines()
                    .any(|linha| linha.trim_start().starts_with("*** Delete File:"))
            }),
        "memoria.esquecer" => true,
        "navegador.roteiros" => args
            .get("apagar")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|valor| !valor.trim().is_empty()),
        _ => false,
    }
}

static NO_CODIGO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:\b(?:rm|rmdir|unlink|shred)\s|Remove-Item\b|\bfind\b.*?-delete\b|\bgit\s+clean\s+-[A-Za-z]*f|\bgit\s+reset\s+--hard\b|\btruncate\s|\bxargs\s+rm\b|\bos\.(?:remove|unlink|rmdir|removedirs)\b|\brmtree\b|\.unlink\s*\(|\b(?:unlink|rm|rmdir)Sync\s*\(|\bfs\.(?:promises\.)?rm\s*\()",
    )
    .expect("regex de apagar")
});

/// O código ou comando apaga arquivo?
pub(crate) fn no_codigo(codigo: &str) -> bool {
    NO_CODIGO.is_match(codigo)
}

/// Caminho relativo por extenso, que não sai da pasta nem é ela inteira (`.`, `*`).
pub(crate) fn alvo_na_pasta(alvo: &str) -> bool {
    if !alvo.contains(char::is_alphanumeric)
        || alvo.starts_with(['/', '-'])
        || alvo.contains("..")
        || alvo.contains(|c: char| r"\:$%~<>=|&;!`{}()[]".contains(c) || c.is_control())
    {
        return false;
    }
    alvo.split('/')
        .all(|parte| !(parte.starts_with('.') && (parte.contains('*') || parte.contains('?'))))
}

/// Um trecho de shell (sem `;`, `&&`, `|`) que é só um `rm` de alvos escritos?
pub(crate) fn comando_simples(trecho: &str) -> bool {
    let palavras: Vec<&str> = trecho.split_whitespace().collect();
    if palavras.is_empty() {
        return false;
    }
    if !matches!(
        palavras[0],
        "rm" | "rmdir" | "unlink" | "/bin/rm" | "/usr/bin/rm"
    ) {
        return false;
    }
    let mut tem_alvo = false;
    for palavra in &palavras[1..] {
        if *palavra == "2>/dev/null" {
            continue;
        }
        if palavra.starts_with('-') {
            if !opcao_valida(palavra) {
                return false;
            }
            continue;
        }
        tem_alvo = true;
        let sem_aspas = palavra.replace(['\'', '"'], "");
        if !alvo_na_pasta(&sem_aspas) {
            return false;
        }
    }
    tem_alvo
}

fn opcao_valida(palavra: &str) -> bool {
    if palavra == "--" {
        return true;
    }
    if palavra == "--no-preserve-root" {
        return false;
    }
    if let Some(restante) = palavra.strip_prefix("--") {
        return !restante.is_empty()
            && restante.chars().all(|c| c.is_ascii_lowercase() || c == '-');
    }
    if let Some(restante) = palavra.strip_prefix('-') {
        return !restante.is_empty() && restante.chars().all(|c| c.is_ascii_alphabetic());
    }
    false
}

/// Chamada que apaga, com o nome do arquivo por extenso. `require('fs').unlinkSync(` começa no
/// ponto, depois do parêntese, que fica de fora da faixa.
static ALVOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?:\bos\.(?:remove|unlink|rmdir)|\b(?:shutil\.)?rmtree|(?:\)\.|\b(?:\w+\.)*)(?:unlink|rmdir|rm)(?:Sync)?)\s*\(\s*(?:"([^"\\\r\n]*)"|'([^'\\\r\n]*)')\s*[),]|\b(?:pathlib\.)?Path\(\s*(?:"([^"\\\r\n]*)"|'([^'\\\r\n]*)')\s*\)\.(?:unlink|rmdir)\("#,
    )
    .expect("regex de apagar")
});

/// Onde, no código Python ou JavaScript, um arquivo de nome escrito e dentro da pasta é apagado.
pub(crate) fn alvos_escritos(codigo: &str) -> Vec<std::ops::Range<usize>> {
    if codigo.contains("chdir") {
        return Vec::new();
    }
    ALVOS
        .captures_iter(codigo)
        .filter_map(|c| {
            let tudo = c.get(0)?;
            let alvo = (1..=4).find_map(|n| c.get(n))?;
            let inicio = tudo.start() + usize::from(tudo.as_str().starts_with(')'));
            alvo_na_pasta(alvo.as_str()).then_some(inicio..tudo.end())
        })
        .collect()
}

/// O que pode sobrar num código que só apaga: importar `os` ou `fs` e dizer que terminou.
static SOBRA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^(?:|import os|import fs from ["'](?:node:)?fs["']|(?:(?:const|let|var) (?:fs|\{[\w ,]+\}) = )?require\(["'](?:node:)?fs["']\)|(?:print|console\.log)\((?:"[^"\\]*"|'[^'\\]*')\)|(?:#|//).*)$"#,
    )
    .expect("regex de apagar")
});

/// O código Python ou JavaScript inteiro só apaga arquivos de nome escrito?
pub(crate) fn so_apaga(codigo: &str) -> bool {
    let faixas = alvos_escritos(codigo);
    let mut resto = String::with_capacity(codigo.len());
    let mut pos = 0;
    for f in &faixas {
        if !codigo[f.clone()].ends_with(')') {
            return false;
        }
        resto.push_str(&codigo[pos..f.start]);
        pos = f.end;
    }
    resto.push_str(&codigo[pos..]);
    !faixas.is_empty()
        && resto
            .split(['\n', '\r', '\u{2028}', '\u{2029}', ';'])
            .all(|t| SOBRA.is_match(t.trim()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn argumentos_patch() {
        let args = json!({ "patch": "*** Begin Patch\n*** Delete File: a.txt\n" });
        assert!(pelos_argumentos("arquivos.aplicar_patch", &args));
        let args = json!({ "patch": "*** Begin Patch\n*** Update File: a.txt\n" });
        assert!(!pelos_argumentos("arquivos.aplicar_patch", &args));
        assert!(!pelos_argumentos("arquivos.aplicar_patch", &json!({})));
    }

    #[test]
    fn argumentos_outros() {
        assert!(pelos_argumentos("memoria.esquecer", &json!({})));
        assert!(pelos_argumentos(
            "navegador.roteiros",
            &json!({ "apagar": "x" })
        ));
        assert!(!pelos_argumentos(
            "navegador.roteiros",
            &json!({ "apagar": "  " })
        ));
        assert!(!pelos_argumentos("navegador.roteiros", &json!({})));
        assert!(!pelos_argumentos("outra", &json!({ "apagar": "x" })));
    }

    #[test]
    fn codigo_apaga() {
        assert!(no_codigo("rm -rf build"));
        assert!(no_codigo("rmdir x"));
        assert!(no_codigo("unlink x"));
        assert!(no_codigo("shred -u f"));
        assert!(no_codigo("Remove-Item x"));
        assert!(no_codigo("find . -name '*.tmp' -delete"));
        assert!(no_codigo("git clean -fd"));
        assert!(no_codigo("git reset --hard HEAD"));
        assert!(no_codigo("truncate -s 0 f"));
        assert!(no_codigo("xargs rm"));
        assert!(no_codigo("os.remove('a')"));
        assert!(no_codigo("os.unlink('a')"));
        assert!(no_codigo("os.rmdir('a')"));
        assert!(no_codigo("os.removedirs('a')"));
        assert!(no_codigo("shutil.rmtree('a')"));
        assert!(no_codigo("x.unlink('a')"));
        assert!(no_codigo("unlinkSync('a')"));
        assert!(no_codigo("rmSync('a')"));
        assert!(no_codigo("rmdirSync('a')"));
        assert!(no_codigo("fs.rm('a')"));
        assert!(no_codigo("fs.promises.rm('a')"));
    }

    #[test]
    fn codigo_nao_apaga() {
        assert!(!no_codigo("lista.remove(x)"));
        assert!(!no_codigo("df.drop('a')"));
        assert!(!no_codigo("del x"));
        assert!(!no_codigo("confirm "));
        assert!(!no_codigo("rm"));
        assert!(!no_codigo("print('rm')"));
    }

    #[test]
    fn alvo_ok() {
        assert!(alvo_na_pasta("a.txt"));
        assert!(alvo_na_pasta("a/b.txt"));
        assert!(alvo_na_pasta("./a"));
        assert!(alvo_na_pasta(".git"));
        assert!(alvo_na_pasta("a b.txt"));
        assert!(alvo_na_pasta("relatório.txt"));
        assert!(alvo_na_pasta("a*.txt"));
        assert!(alvo_na_pasta("a?.txt"));
    }

    #[test]
    fn alvo_ruim() {
        assert!(!alvo_na_pasta(""));
        assert!(!alvo_na_pasta("."));
        assert!(!alvo_na_pasta("*"));
        assert!(!alvo_na_pasta("./*"));
        assert!(!alvo_na_pasta("/etc/a"));
        assert!(!alvo_na_pasta("\\a"));
        assert!(!alvo_na_pasta("~"));
        assert!(!alvo_na_pasta("-rf"));
        assert!(!alvo_na_pasta("../a"));
        assert!(!alvo_na_pasta("a/../b"));
        assert!(!alvo_na_pasta("a:b"));
        assert!(!alvo_na_pasta("a$b"));
        assert!(!alvo_na_pasta("a%b"));
        assert!(!alvo_na_pasta("a~b"));
        assert!(!alvo_na_pasta("a<b"));
        assert!(!alvo_na_pasta("a>b"));
        assert!(!alvo_na_pasta("a=b"));
        assert!(!alvo_na_pasta("a|b"));
        assert!(!alvo_na_pasta("a&b"));
        assert!(!alvo_na_pasta("a;b"));
        assert!(!alvo_na_pasta("a!b"));
        assert!(!alvo_na_pasta("a`b"));
        assert!(!alvo_na_pasta("a{b"));
        assert!(!alvo_na_pasta("a}b"));
        assert!(!alvo_na_pasta("a(b"));
        assert!(!alvo_na_pasta("a)b"));
        assert!(!alvo_na_pasta("a[b"));
        assert!(!alvo_na_pasta("a]b"));
        assert!(!alvo_na_pasta("a\tb"));
        assert!(!alvo_na_pasta(".*"));
        assert!(!alvo_na_pasta(".a*"));
        assert!(!alvo_na_pasta("x/.?"));
    }

    #[test]
    fn simples_ok() {
        assert!(comando_simples("rm -rf build"));
        assert!(comando_simples("rm -rf build 2>/dev/null"));
        assert!(comando_simples("rmdir a/b"));
        assert!(comando_simples("unlink 'a.txt'"));
        assert!(comando_simples("/bin/rm -f a.txt"));
        assert!(comando_simples("/usr/bin/rm -- a.txt"));
        assert!(comando_simples("rm --force a.txt"));
    }

    #[test]
    fn simples_ruim() {
        assert!(!comando_simples("rm -rf /"));
        assert!(!comando_simples("rm -rf ~"));
        assert!(!comando_simples("rm $X"));
        assert!(!comando_simples("rm ../a"));
        assert!(!comando_simples("rm .*"));
        assert!(!comando_simples("rm"));
        assert!(!comando_simples("rm a > b"));
        assert!(!comando_simples("rm --no-preserve-root a"));
        assert!(!comando_simples("rm -1 a"));
        assert!(!comando_simples("rm -rf"));
        assert!(!comando_simples("rm a; rm b"));
        assert!(!comando_simples("ls a"));
    }

    #[test]
    fn alvos_ok() {
        for c in [
            "os.remove(\"a.txt\")",
            "shutil.rmtree('build',",
            "fs.promises.rm('a.txt')",
            "Path('a.txt').unlink(",
            "pathlib.Path('a').rmdir(",
        ] {
            assert_eq!(alvos_escritos(c), vec![0..c.len()], "{c}");
        }
        assert_eq!(alvos_escritos("f().unlinkSync('a')"), vec![3..19]);
    }

    #[test]
    fn alvos_ruim() {
        assert!(alvos_escritos("os.remove(nome)").is_empty());
        assert!(alvos_escritos("os.remove(f\"{x}\")").is_empty());
        assert!(alvos_escritos("os.remove(\"/etc/a\")").is_empty());
        assert!(alvos_escritos("os.remove(\"C:\\\\a\")").is_empty());
        assert!(alvos_escritos("os.remove(\"a.txt\")\nos.chdir(\"/\")").is_empty());
        assert!(alvos_escritos("xos.remove(\"a.txt\")").is_empty());
        assert!(alvos_escritos("confirm('a')").is_empty());
    }

    #[test]
    fn so_apaga_ok() {
        assert!(so_apaga("import os\nos.remove(\"a.txt\")\nprint(\"ok\")"));
        assert!(so_apaga("require('fs').unlinkSync('a.txt')"));
        assert!(so_apaga(
            "const fs = require('fs'); fs.unlinkSync('a.txt');"
        ));
        assert!(so_apaga("import fs from \"fs\"\nfs.unlinkSync('a.txt')"));
        assert!(so_apaga("# nota\nos.remove('a.txt')"));
        assert!(so_apaga("// nota\nfs.unlinkSync('a.txt')"));
    }

    #[test]
    fn so_apaga_ruim() {
        assert!(!so_apaga("import os, evil\nos.remove(\"a\")"));
        assert!(!so_apaga("import util\nos.remove(\"a\")"));
        assert!(!so_apaga("os.remove(nome)"));
        assert!(!so_apaga("os.remove(f\"{x}\")"));
        assert!(!so_apaga("os.remove(\"/etc/a\")"));
        assert!(!so_apaga("os.remove(\"C:\\\\a\")"));
        assert!(!so_apaga("os.remove(\"a.txt\", extra)"));
        assert!(!so_apaga("os.remove(\"a.txt\")\nprint(nome)"));
        assert!(!so_apaga("os.remove(\"a.txt\")\nimport sys"));
        assert!(!so_apaga("print(\"ok\")"));
        assert!(!so_apaga("os.remove('a')\nprint('a' + f('b'))"));
        assert!(!so_apaga("# nota\rf()\ros.remove('a')"));
        assert!(!so_apaga("os.remove('a').f()"));
        assert!(!so_apaga("os.remove(\"a.txt\")\nchdir(\"/\")"));
    }
}
