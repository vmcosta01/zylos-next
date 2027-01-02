//! Diz se um código Python ou JavaScript só usa módulos conhecidos, e por caminho direto. Sem
//! supervisão, o que passa aqui roda sem perguntar: na dúvida, não é conhecido.

use regex::{Captures, Regex};
use std::sync::LazyLock;

const PYTHON: &[&str] = &[
    "__future__",
    "abc",
    "argparse",
    "base64",
    "bisect",
    "calendar",
    "cmath",
    "codecs",
    "collections",
    "configparser",
    "contextlib",
    "copy",
    "csv",
    "dataclasses",
    "datetime",
    "decimal",
    "difflib",
    "docx",
    "email",
    "enum",
    "fnmatch",
    "fractions",
    "functools",
    "glob",
    "gzip",
    "hashlib",
    "heapq",
    "html",
    "io",
    "itertools",
    "json",
    "locale",
    "logging",
    "math",
    "matplotlib",
    "numbers",
    "numpy",
    "openpyxl",
    "operator",
    "os",
    "pandas",
    "pathlib",
    "PIL",
    "pprint",
    "pptx",
    "pytest",
    "queue",
    "random",
    "re",
    "secrets",
    "shutil",
    "sqlite3",
    "statistics",
    "string",
    "struct",
    "sys",
    "tempfile",
    "textwrap",
    "threading",
    "time",
    "traceback",
    "typing",
    "unicodedata",
    "unittest",
    "uuid",
    "warnings",
    "xlsxwriter",
    "zipfile",
    "zlib",
];

const JS: &[&str] = &[
    "assert",
    "buffer",
    "crypto",
    "events",
    "fs",
    "fs/promises",
    "os",
    "path",
    "perf_hooks",
    "readline",
    "stream",
    "string_decoder",
    "timers",
    "timers/promises",
    "url",
    "util",
    "zlib",
];

/// Módulos em que o nome chamado é o que denuncia: não podem ganhar apelido.
const SEM_APELIDO: &[&str] = &["os", "shutil", "sys"];

const DO_OS: &[&str] = &[
    "getcwd", "linesep", "listdir", "makedirs", "mkdir", "path", "scandir", "sep", "walk",
];
const DO_SHUTIL: &[&str] = &["copy", "copy2", "copyfile", "copytree", "which"];
const DO_SYS: &[&str] = &[
    "argv",
    "exit",
    "maxsize",
    "platform",
    "stderr",
    "stdin",
    "stdout",
    "version",
    "version_info",
];

fn re(padrao: &str) -> Regex {
    Regex::new(padrao).expect("regex de importar")
}

/// Caminhos indiretos: chegar a um módulo ou a uma função sem escrever o nome onde ele é usado.
static INDIRETO: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?xm)
        \b(importlib|builtins|runpy|createRequire|getBuiltinModule|mainModule|__\w*(import|builtins|subclasses|dict|globals)__)\b
        | \b(globals|locals|vars|getattr|setattr|attrgetter|methodcaller|Function)\s*\(
        | \bsys\s*\.\s*modules\b | \bprocess\s*\.\s*(binding|dlopen)\b | \bglobalThis\s*\[ | \bBun\s*\.
        | \.\s*(system|popen|Popen|check_output|check_call|startfile)\b
        | \b(Socket|Datagram|HTTP|SMTP|SysLog)Handler\b    # logging.handlers fala com a rede
        # Estas leem endereço da internet no lugar do arquivo.
        | (?s:\b(pandas|numpy|matplotlib)\b.*["'](https?|ftp|s3)://)
        | (?s:["'](https?|ftp|s3)://.*\b(pandas|numpy|matplotlib)\b)
        | (?i:module://|webagg)                           # matplotlib carrega um arquivo ou abre servidor
        | \bfetch\s*($|[;,)\]])                          # a = fetch
        | \.\s*(os|sys|shutil|subprocess|socket)\b       # pathlib.os, ImageShow.subprocess
        | \b(read_pickle|allow_pickle|f2py|ImageGrab|ImageShow|ImageMath|unsafe_eval)\b
        | \b(ctypeslib|load_library|runstring|dictConfig|fileConfig|(ffmpeg|convert)_path)\b
        | \blogging(\s*\.\s*|\s+import\s+)config\b
        | \burllib\s*\.\s*(request|robotparser)\b
        | \.\s*(enable_)?load_extension\b                # sqlite3 carrega programa
        | \]\s*\(                                        # fs["rm" + "Sync"]("a")
        | [=(\[]\s*(os|shutil|sys)\s*($|[;,)\]\#])       # o = os
        | \b_(os|shutil|sys)\b                           # tempfile._os
        | \b(os|shutil|sys|fs)(\s+\.|\.\s)               # os .remove("a")
        | \b(unlink|rm|rmdir)(Sync)?\s*(:|\s+as\s)       # {unlinkSync: u}
        | [{,]\s*(unlink|rm|rmdir)\s*[,}]                # {unlink}
        | \.(unlink|rm|rmdir)(Sync)?\s*($|[;,)\]])       # u = fs.unlinkSync
        | \\[\r\n]                                       # instrução partida em duas linhas
        | [\u{FF01}-\u{FF5E}\u{1D400}-\u{1D7FF}]         # letra que o Python lê como a comum
    "#)
});

/// `import a, b.c as d`. A instrução também pode começar depois de aspas (`python -c "import a"`).
static PY_IMPORT: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|[;:"'\r\n])\s*import\b([^;\#"'\r\n]*)"#));
static PY_FROM: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?:^|[;:"'\r\n])\s*from\b\s*([\w.]+)\s*import\b\s*(\([^)]*\)|[^;\#"'\r\n]*)"#)
});
/// `require` e `import(` com o que vem depois, e o módulo de `import x from "m"`. A primeira
/// opção é do Python (`from x import (`), só para não virar o `import(` do JavaScript.
static JS_MODULO: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"\bfrom\s+[\w.]+\s+import\s*\(|\brequire\b(?:\s*\(\s*["']([^"'\r\n]*)["']\s*\))?|\bimport\s*\((?:\s*["']([^"'\r\n]*)["']\s*\))?|\b(?:from|import)\s*["']([^"'\r\n]*)["']"#,
    )
});

/// O primeiro trecho que o zylos não conhece, se houver.
pub(crate) fn desconhecido(codigo: &str) -> Option<String> {
    let trecho = |c: Captures| c[0].trim().chars().take(60).collect::<String>();
    INDIRETO
        .captures(codigo)
        .or_else(|| {
            JS_MODULO
                .captures_iter(codigo)
                .find(|c| match (1..=3).find_map(|n| c.get(n)) {
                    Some(m) => {
                        !JS.contains(&m.as_str().strip_prefix("node:").unwrap_or(m.as_str()))
                    }
                    None => !c[0].starts_with("from"),
                })
        })
        .or_else(|| {
            PY_IMPORT
                .captures_iter(codigo)
                .find(|c| !import_conhecido(&c[1]))
        })
        .or_else(|| {
            PY_FROM
                .captures_iter(codigo)
                .find(|c| !from_conhecido(&c[1], &c[2]))
        })
        .map(trecho)
}

/// De `urllib`, só `urllib.parse` não abre a rede.
fn python_conhecido(modulo: &str) -> bool {
    modulo == "urllib.parse" || PYTHON.contains(&modulo.split('.').next().unwrap_or_default())
}

fn import_conhecido(lista: &str) -> bool {
    let lista = lista.trim();
    // `import x from "m"`, `import {x} from "m"` e `import("m")`: quem confere é `JS_MODULO`.
    if lista.is_empty() || lista.starts_with(['{', '*', '(']) || lista.ends_with(" from") {
        return true;
    }
    lista.split(',').all(|item| {
        let mut partes = item.split_whitespace();
        let modulo = partes.next().unwrap_or_default();
        let raiz = modulo.split('.').next().unwrap_or_default();
        python_conhecido(modulo) && !(partes.next().is_some() && SEM_APELIDO.contains(&raiz))
    })
}

fn from_conhecido(modulo: &str, nomes: &str) -> bool {
    let permitidos = match modulo {
        "os" => Some(DO_OS),
        "shutil" => Some(DO_SHUTIL),
        "sys" => Some(DO_SYS),
        _ => None,
    };
    python_conhecido(modulo)
        && nomes
            .trim_matches(['(', ')'])
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .all(|item| match permitidos {
                // Com apelido o item não é igual a nenhum nome da lista.
                Some(lista) => lista.contains(&item),
                // `from glob import os` entrega o `os`.
                None => !item
                    .split_whitespace()
                    .next()
                    .is_some_and(|n| SEM_APELIDO.contains(&n) || n == "subprocess"),
            })
}

#[cfg(test)]
mod testes {
    use super::desconhecido;

    #[test]
    fn modulos_conhecidos_passam() {
        for c in [
            "",
            "print('os arquivos')",
            "x = \"importante\"\nprint(\"vem de longe\")",
            "import json, os, re",
            "import os.path",
            "import numpy as np; import pandas as pd",
            "if x: import json",
            "import os  # apaga, subprocess",
            "from os import path, getcwd",
            "from os.path import join as j",
            "from collections import (\n  Counter,\n  deque,\n)",
            "from datetime import datetime",
            "import zipfile, sqlite3, html",
            "print('https://x.y')",
            "import numpy as np\nnp.loadtxt('a.csv')",
            "import openpyxl\nfrom docx import Document",
            "from urllib.parse import quote",
            "import os\nos.remove('a.txt')",
            "import fs from \"fs\"",
            "import * as p from 'node:path'",
            "import {\n  readFileSync,\n  writeFileSync\n} from \"node:fs\"",
            "const fs = require('fs');\nfs.unlinkSync('a')",
            "const {readFileSync, unlinkSync} = require(\"node:fs\")",
            "await import('fs/promises')",
            "python3 -c \"import json, sys\"",
        ] {
            assert_eq!(desconhecido(c), None, "{c}");
        }
    }

    #[test]
    fn modulo_desconhecido_ou_indireto_nao_passa() {
        for c in [
            "import os, subprocess",
            "import json, os as o",
            "import subprocess as s",
            "if x: import socket",
            "x = 1; import socket",
            "import\tsocket",
            "import os, \\\n  subprocess",
            "python3 -c 'import os, subprocess'",
            "from os import system",
            "from os import path as p",
            "from os import *",
            "from os import (\n  path,\n  system\n)",
            "from shutil import rmtree",
            "from subprocess import run",
            "from glob import os as o",
            "from urllib import request",
            "import urllib.request",
            "import urllib.parse\nurllib.request.urlopen(u)",
            "c.load_extension('x')",
            "u = 'https://x.y/a'\nimport pandas as pd\npd.read_csv(u)",
            "import logging.config",
            "from PIL import ImageMath",
            "import numpy as np\nnp.loadtxt('https://x.y/a.csv')",
            "import matplotlib.pyplot as plt\nplt.style.use('https://x.y/a')",
            "import matplotlib\nmatplotlib.use('module://a')",
            "import matplotlib\nmatplotlib.use('WebAgg')",
            "from PIL import ImageShow\nImageShow.subprocess.run(['x'])",
            "import numpy as np\nnp.load('a.npy', allow_pickle=True)",
            "from . import x",
            "from .m import x",
            "import importlib",
            "__import__('x')",
            "o = os\no.remove('x')",
            "f(os)",
            "os .remove('x')",
            "getattr(os, 're' + 'move')('x')",
            "sys.modules['os']",
            "json.os.system",
            "import tempfile\ntempfile._os.remove('x')",
            "os.ｒemove('x')",
            "const {exec} = require(\"child_process\")",
            "require('node:child_process')",
            "require(nome)",
            "require(`child_process`)",
            "const r = require;",
            "require('./x')",
            "import cp from \"node:child_process\"",
            "import {\n  exec\n} from 'child_process'",
            "import 'x'",
            "export * from 'x'",
            "await import('child_process')",
            "await import(nome)",
            "import {unlinkSync as u} from \"fs\"",
            "const {unlinkSync: u} = require('fs')",
            "const {unlink} = require('fs')",
            "const u = fs.unlinkSync;",
            "fs['rm' + 'Sync']('x')",
            "process.binding('fs')",
            "import pandas as pd\npd.read_csv('https://x.y/a.csv')",
            "import pandas as pd\nu = 'https://x.y/a.csv'\npd.read_csv(u)",
            "const a = fetch;\na('https://x.y')",
        ] {
            assert!(desconhecido(c).is_some(), "{c}");
        }
    }
}
