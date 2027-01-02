//! Pacote que o bot manda instalar tem de existir (F106.5).
//!
//! Modelo inventa nome de pacote, e quem ataca registra justo os nomes inventados. Antes de rodar
//! um código que instala algo (`pip`, `uv`, `npm`, `pnpm`, `yarn`, `bun`, `cargo`...), cada nome é
//! procurado no registro oficial: o que não está lá, ou está marcado como malicioso no OSV, não
//! roda. Sem rede ou com registro próprio (`--index-url`, `.npmrc`...) não dá para conferir: segue
//! com aviso no log, ou é recusado com `ZYLOS_OSV_EXIGIR=1`.
//!
//! Vale para o nome escrito no comando e no `requirements.txt` que ele usa. Fica de fora o que
//! está num `package.json` ou `Cargo.toml` e o que cada pacote puxa.

use std::path::{Component, Path};
use std::sync::LazyLock;

use regex::Regex;
use zylos_assimilator::entrada::Dependencia;
use zylos_risco_comando::{comandos_do_codigo, tokenize};

use crate::osv::{Osv, CRATES, NPM, PYPI};
use crate::ErroFerramenta;

/// Programas que só passam adiante o comando que vem depois deles.
const ANTES_DO_PROGRAMA: &[&str] = &[
    "sudo", "env", "command", "exec", "nohup", "time", "then", "do", "else", "if", "!", "{",
];

/// Opções que pedem outro registro ou outra origem: o nome pode ser de um pacote particular.
const OUTRA_ORIGEM: &[&str] = &[
    "-i",
    "--index-url",
    "--extra-index-url",
    "--index",
    "--default-index",
    "-f",
    "--find-links",
    "--no-index",
    "--registry",
    "--git",
    "--path",
];

/// Opções que não levam valor. Depois de qualquer outra, a palavra seguinte é tida como valor
/// dela: recusar um pacote honesto por engano seria pior do que deixar de conferir um nome.
const SEM_VALOR: &[&str] = &[
    "-U",
    "-q",
    "-qq",
    "-v",
    "-y",
    "-D",
    "-E",
    "-g",
    "-S",
    "-P",
    "-O",
    "--upgrade",
    "--quiet",
    "--verbose",
    "--yes",
    "--user",
    "--no-cache-dir",
    "--no-cache",
    "--no-deps",
    "--pre",
    "--break-system-packages",
    "--force-reinstall",
    "--ignore-installed",
    "--no-input",
    "--disable-pip-version-check",
    "--system",
    "--dev",
    "--save",
    "--save-dev",
    "--save-exact",
    "--save-optional",
    "--save-peer",
    "--global",
    "--legacy-peer-deps",
    "--force",
    "--no-audit",
    "--no-fund",
    "--no-save",
    "--silent",
    "--ignore-scripts",
    "--prefer-offline",
    "--exact",
    "--optional",
    "--peer",
    "--build",
    "--locked",
    "--offline",
    "--frozen",
    "--no-default-features",
    "--all-features",
    "--debug",
    "--no-warn-script-location",
    "--prefer-binary",
];

/// Arquivos que trocam o registro de quem trabalha na pasta.
const REGISTRO_PROPRIO: &[&str] = &[".npmrc", ".yarnrc", ".yarnrc.yml", "pip.conf", "uv.toml"];

/// Os pacotes que um comando de shell manda instalar do registro oficial.
pub fn pacotes_do_comando(comando: &str) -> Vec<Dependencia> {
    let palavras = tokenize(comando);
    let mut v = Vec::new();
    for trecho in palavras.split(|t| t.is_operator) {
        let trecho: Vec<&str> = trecho
            .iter()
            .filter(|t| !t.is_truncating_redirect_target)
            .map(|t| t.text.as_str())
            .collect();
        v.extend(pacotes_do_trecho(&trecho));
    }
    v
}

fn pacotes_do_trecho(palavras: &[&str]) -> Vec<Dependencia> {
    let prefixo = |p: &&&str| ANTES_DO_PROGRAMA.contains(*p) || eh_atribuicao(p);
    let antes = palavras.iter().take_while(prefixo).count();
    let (antes, resto) = palavras.split_at(antes);
    if antes.iter().any(|p| troca_registro(p)) {
        return Vec::new();
    }
    let Some((programa, args)) = resto.split_first() else {
        return Vec::new();
    };
    let programa = programa.rsplit(['/', '\\']).next().unwrap_or(programa);
    let programa = programa.trim_end_matches(".exe").trim_end_matches(".cmd");
    if matches!(programa, "bash" | "sh" | "zsh") {
        let dentro = args
            .iter()
            .skip_while(|a| !a.ends_with('c') || !a.starts_with('-'));
        return dentro
            .skip(1)
            .take(1)
            .flat_map(|c| pacotes_do_comando(c))
            .collect();
    }
    let (ecossistema, args) = match (programa, args) {
        (p, ["-m", "pip", "install", a @ ..]) if p.starts_with("python") || p == "py" => (PYPI, a),
        (p, ["install", a @ ..]) if p.starts_with("pip") => (PYPI, a),
        ("uv", ["pip", "install", a @ ..] | ["add", a @ ..] | ["tool", "install", a @ ..])
        | ("poetry" | "pdm", ["add", a @ ..]) => (PYPI, a),
        ("npm" | "pnpm" | "bun", ["install" | "i" | "add", a @ ..])
        | ("yarn", ["add", a @ ..] | ["global", "add", a @ ..]) => (NPM, a),
        ("cargo", ["add" | "install", a @ ..]) => (CRATES, a),
        // Estes baixam e rodam: só o primeiro nome é pacote, o resto é do programa.
        ("uvx", a) | ("uv", ["tool", "run", a @ ..]) => {
            return nomes(PYPI, a).into_iter().take(1).collect()
        }
        ("npx", ["-y" | "--yes", a @ ..]) | ("bunx", a) | ("pnpm" | "yarn", ["dlx", a @ ..]) => {
            return nomes(NPM, a).into_iter().take(1).collect()
        }
        _ => return Vec::new(),
    };
    nomes(ecossistema, args)
}

fn nomes(ecossistema: &str, args: &[&str]) -> Vec<Dependencia> {
    let mut v = Vec::new();
    let mut valor_de_opcao = false;
    for a in args {
        if std::mem::take(&mut valor_de_opcao) {
            continue;
        }
        if a.starts_with('-') {
            let opcao = a.split('=').next().unwrap_or(a);
            if OUTRA_ORIGEM.contains(&opcao) {
                return Vec::new();
            }
            valor_de_opcao = !a.contains('=') && !SEM_VALOR.contains(a);
            continue;
        }
        v.extend(pacote(ecossistema, a));
    }
    v
}

/// O nome e a versão exata de um pedido; `None` para pasta, arquivo, URL ou nome calculado.
fn pacote(ecossistema: &str, pedido: &str) -> Option<Dependencia> {
    let arquivo = [".whl", ".tar.gz", ".tgz", ".zip"];
    if pedido.contains(['$', '`', '*', '{', ':', '\\']) && !pedido.contains("@npm:")
        || pedido.starts_with(['.', '/', '~'])
        || arquivo.iter().any(|f| pedido.ends_with(f))
    {
        return None;
    }
    let (nome, versao) = if ecossistema == PYPI {
        let fim = pedido.find(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c));
        let (nome, resto) = pedido.split_at(fim.unwrap_or(pedido.len()));
        (nome, resto.split_once("==").map(|(_, v)| v))
    } else {
        // `apelido@npm:real@1.0.0` instala o `real`; `@escopo/nome` começa com arroba
        let pedido = pedido.split_once("@npm:").map_or(pedido, |(_, real)| real);
        match pedido.char_indices().skip(1).find(|(_, c)| *c == '@') {
            Some((i, _)) => (pedido.get(..i)?, pedido.get(i + 1..)),
            None => (pedido, None),
        }
    };
    crate::osv::validar_nome(ecossistema, nome).ok()?;
    let exata = |v: &&str| {
        v.split('.').count() >= 2
            && v.starts_with(|c: char| c.is_ascii_digit())
            && v.chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c))
    };
    Some(Dependencia {
        ecossistema: ecossistema.to_string(),
        nome: nome.to_string(),
        versao: versao.filter(exata).map(str::to_string),
    })
}

fn eh_atribuicao(p: &str) -> bool {
    p.split_once('=')
        .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'))
}

fn troca_registro(p: &str) -> bool {
    let p = p.to_ascii_uppercase();
    p.contains("INDEX") || p.contains("REGISTRY")
}

/// Os pacotes que um código manda instalar, direto no shell ou por `subprocess` e parecidos.
pub fn pacotes_do_codigo(linguagem: &str, codigo: &str) -> Vec<Dependencia> {
    // [sys.executable, "-m", "pip", "install", "x"]: o programa é calculado, mas a lista não.
    static EM_LISTA: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(
            r#"["'](pip3?|npm|cargo)["']\s*,\s*\[?\s*["'](install|i|add)["']((?:\s*,\s*["'][^"'\n]+["'])+)"#,
        )
        .ok()
    });
    let mut v: Vec<Dependencia> = comandos_do_codigo(linguagem, codigo)
        .iter()
        .flat_map(|c| pacotes_do_comando(c))
        .collect();
    for c in EM_LISTA.iter().flat_map(|r| r.captures_iter(codigo)) {
        let lista = c[3].replace([',', '\'', '"'], " ");
        v.extend(pacotes_do_comando(&format!("{} {} {lista}", &c[1], &c[2])));
    }
    let mut vistos = std::collections::HashSet::new();
    v.retain(|d| vistos.insert((d.ecossistema.clone(), d.nome.clone())));
    v
}

/// Os pacotes do `requirements.txt` que o código manda instalar. O arquivo que só vai existir
/// depois de o código rodar, ou que está fora da pasta, não é conferido.
fn pacotes_do_arquivo(codigo: &str, raiz: &Path) -> Vec<Dependencia> {
    static ARQUIVO: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(r#"(?:\s|["'])(?:-r|--requirement)[\s=,"']*([\w./-]+\.txt)"#).ok()
    });
    if !codigo.contains("install") || troca_registro(codigo) {
        return Vec::new();
    }
    let mut v = Vec::new();
    for c in ARQUIVO.iter().flat_map(|r| r.captures_iter(codigo)) {
        let arquivo = Path::new(&c[1]);
        let dentro = arquivo
            .components()
            .all(|p| matches!(p, Component::Normal(_) | Component::CurDir));
        if !dentro {
            continue;
        }
        let Ok(texto) = std::fs::read_to_string(raiz.join(arquivo)) else {
            continue;
        };
        let linhas = || texto.lines().map(str::trim);
        let outra_origem = |l: &str| {
            let opcao = l.split(['=', ' ']).next().unwrap_or(l);
            OUTRA_ORIGEM.contains(&opcao)
        };
        if linhas().any(outra_origem) {
            continue;
        }
        let pedidos = linhas()
            .filter(|l| !l.is_empty() && !l.starts_with(['#', '-']) && !l.contains(" @ "))
            .filter_map(|l| l.split([' ', ';', '#']).next());
        v.extend(pedidos.filter_map(|p| pacote(PYPI, p)));
    }
    v
}

/// Recusa o código que instala pacote que não existe ou é malicioso.
pub async fn recusar_pacote_falso(
    linguagem: &str,
    codigo: &str,
    raiz: &Path,
) -> Result<(), ErroFerramenta> {
    let mut pacotes = pacotes_do_codigo(linguagem, codigo);
    pacotes.extend(pacotes_do_arquivo(codigo, raiz));
    if pacotes.is_empty() {
        return Ok(());
    }
    let osv = Osv::do_ambiente(&|k| std::env::var(k).ok()).map_err(ErroFerramenta::falhou)?;
    conferir(&pacotes, raiz, &osv).await
}

async fn conferir(pacotes: &[Dependencia], raiz: &Path, osv: &Osv) -> Result<(), ErroFerramenta> {
    let nao_conferidos = if REGISTRO_PROPRIO.iter().any(|a| raiz.join(a).exists()) {
        vec!["a pasta usa um registro próprio".to_string()]
    } else {
        let r = osv.instalaveis(pacotes).await;
        if !r.recusados.is_empty() {
            return Err(ErroFerramenta::Negada(format!(
                "nada foi instalado. Confira o nome certo na documentação oficial antes de tentar \
                 de novo:\n{}",
                r.recusados.join("\n")
            )));
        }
        r.nao_conferidos
    };
    if nao_conferidos.is_empty() {
        return Ok(());
    }
    let motivos = nao_conferidos.join("; ");
    if osv.exigir() {
        return Err(ErroFerramenta::Negada(format!(
            "não deu para conferir se o pacote existe, e ZYLOS_OSV_EXIGIR está ligado: {motivos}"
        )));
    }
    tracing::warn!("pacote instalado sem conferir: {motivos}");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::{http::StatusCode, http::Uri, Router};

    fn lidos(comando: &str) -> Vec<String> {
        escritos(pacotes_do_comando(comando))
    }

    fn escritos(v: Vec<Dependencia>) -> Vec<String> {
        v.into_iter()
            .map(|d| match d.versao {
                Some(v) => format!("{}:{}={v}", d.ecossistema, d.nome),
                None => format!("{}:{}", d.ecossistema, d.nome),
            })
            .collect()
    }

    #[test]
    fn acha_os_pacotes_de_cada_instalador() {
        for (comando, esperado) in [
            ("pip install requests", vec!["PyPI:requests"]),
            (
                "pip3 install -q --no-cache-dir 'pandas>=2' numpy==1.26.4 uvicorn[standard]",
                vec!["PyPI:pandas", "PyPI:numpy=1.26.4", "PyPI:uvicorn"],
            ),
            ("sudo python3 -m pip install flask", vec!["PyPI:flask"]),
            (
                "uv pip install httpx && uv add rich",
                vec!["PyPI:httpx", "PyPI:rich"],
            ),
            ("uvx ruff check .", vec!["PyPI:ruff"]),
            (
                "npm install --save-dev @types/node@20.1.0 vite@latest",
                vec!["npm:@types/node=20.1.0", "npm:vite"],
            ),
            (
                "npm i apelido@npm:lodash@4.17.21",
                vec!["npm:lodash=4.17.21"],
            ),
            (
                "yarn global add serve; pnpm add zod",
                vec!["npm:serve", "npm:zod"],
            ),
            ("npx -y cowsay oi", vec!["npm:cowsay"]),
            (
                "CI=1 cargo add serde --features derive",
                vec!["crates.io:serde"],
            ),
            (
                "cargo install ripgrep@14.1.0",
                vec!["crates.io:ripgrep=14.1.0"],
            ),
            (
                "bash -c 'cd app && pip install django'",
                vec!["PyPI:django"],
            ),
        ] {
            assert_eq!(lidos(comando), esperado, "{comando}");
        }
    }

    #[test]
    fn o_que_nao_vem_do_registro_oficial_fica_de_fora() {
        for comando in [
            "pip install -r requirements.txt",
            "pip install -e .",
            "pip install ./pacote.whl git+https://exemplo.com/x.git",
            "pip install --index-url https://interno.exemplo.com/simple pacote-da-casa",
            "PIP_INDEX_URL=https://interno.exemplo.com pip install pacote-da-casa",
            "npm install",
            "npm install --registry=https://interno.exemplo.com pacote-da-casa",
            "npm install --prefix app",
            "npx tsc --noEmit",
            "cargo add --path ../outro outro",
            "cargo install --git https://exemplo.com/x ferramenta",
            "pip install $PACOTE",
            "echo pip install nada",
            "pip list",
        ] {
            assert_eq!(lidos(comando), Vec::<String>::new(), "{comando}");
        }
    }

    #[test]
    fn instalacao_por_dentro_do_python_e_do_node_tambem_conta() {
        for (linguagem, codigo, esperado) in [
            (
                "python",
                "import subprocess, sys\nsubprocess.check_call([sys.executable, '-m', 'pip', 'install', '-q', 'flask'])",
                "PyPI:flask",
            ),
            ("python", "import os\nos.system('pip install flask')", "PyPI:flask"),
            (
                "node",
                "require('child_process').execSync('npm install zod')",
                "npm:zod",
            ),
            (
                "node",
                "const {spawnSync} = require('child_process')\nspawnSync('npm', ['install', 'zod'])",
                "npm:zod",
            ),
        ] {
            let v = escritos(pacotes_do_codigo(linguagem, codigo));
            assert_eq!(v, [esperado], "{codigo}");
        }
    }

    #[test]
    fn o_requirements_da_pasta_tambem_e_lido() {
        let d = tempfile::tempdir().unwrap();
        let lista = "# web\nflask>=3 ; python_version > '3.8'\nrich==13.7.0  # cores\n-e .\n\
                     casa @ https://exemplo.com/casa.zip\n";
        std::fs::write(d.path().join("requirements.txt"), lista).unwrap();
        let particular = "--extra-index-url https://interno.exemplo.com\npacote-da-casa\n";
        std::fs::write(d.path().join("casa.txt"), particular).unwrap();
        let ler = |codigo: &str| escritos(pacotes_do_arquivo(codigo, d.path()));
        for codigo in [
            "pip install -r requirements.txt",
            "subprocess.run(['pip', 'install', '-r', './requirements.txt'])",
        ] {
            assert_eq!(ler(codigo), ["PyPI:flask", "PyPI:rich=13.7.0"], "{codigo}");
        }
        for codigo in [
            "pip install -r casa.txt",
            "pip install -r falta.txt",
            "pip install -r ../requirements.txt",
            "pip install --index-url https://interno.exemplo.com -r requirements.txt",
            "rm -r requirements.txt",
        ] {
            assert_eq!(ler(codigo), Vec::<String>::new(), "{codigo}");
        }
    }

    /// Registro de mentira: só existem `flask`, `zod` e `serde`; `ruim` existe e é malicioso.
    async fn registro() -> Osv {
        let app = Router::new().fallback(|uri: Uri, corpo: String| async move {
            let achou = |r: &str| (StatusCode::OK, r.to_string());
            match uri.path() {
                "/v1/query" if corpo.contains("ruim") => {
                    achou(r#"{"vulns":[{"id":"MAL-2026-1"}]}"#)
                }
                "/v1/query" => achou("{}"),
                "/pypi/flask/json" => achou(r#"{"info":{"version":"3.0.0"}}"#),
                "/zod/latest" | "/ruim/latest" => achou(r#"{"version":"3.0.0"}"#),
                "/se/rd/serde" => achou("{\"vers\":\"1.0.0\"}\n{\"vers\":\"1.0.1\"}\n"),
                "/quebrado/latest" => (StatusCode::BAD_GATEWAY, String::new()),
                _ => (StatusCode::NOT_FOUND, String::new()),
            }
        });
        let escuta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", escuta.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(escuta, app).await.unwrap() });
        Osv::com_bases(&base, &base, &base, false)
            .unwrap()
            .com_crates(&base)
    }

    #[tokio::test]
    async fn nome_inventado_e_recusado_nas_tres_linguagens() {
        let osv = registro().await;
        let pasta = tempfile::tempdir().unwrap();
        for comando in ["pip install flask", "npm install zod", "cargo add serde"] {
            let v = pacotes_do_comando(comando);
            assert!(conferir(&v, pasta.path(), &osv).await.is_ok(), "{comando}");
        }
        for (comando, nome) in [
            (
                "pip install flask flask-inventado==1.0.0",
                "flask-inventado",
            ),
            ("npm install zod-inventado", "zod-inventado"),
            ("cargo add serde-inventado", "serde-inventado"),
            ("npm install ruim", "ruim"),
        ] {
            let e = conferir(&pacotes_do_comando(comando), pasta.path(), &osv)
                .await
                .unwrap_err();
            assert!(
                matches!(&e, ErroFerramenta::Negada(m) if m.contains(nome)),
                "{e}"
            );
        }
    }

    #[tokio::test]
    async fn sem_como_conferir_segue_ou_para_conforme_o_ajuste() {
        let osv = registro().await;
        let pasta = tempfile::tempdir().unwrap();
        let quebrado = pacotes_do_comando("npm install quebrado");
        assert!(conferir(&quebrado, pasta.path(), &osv).await.is_ok());
        let fora = "http://127.0.0.1:9";
        let exigente = Osv::com_bases(fora, fora, fora, true).unwrap();
        assert!(conferir(&quebrado, pasta.path(), &exigente).await.is_err());

        std::fs::write(pasta.path().join(".npmrc"), "").unwrap();
        let particular = pacotes_do_comando("npm install zod-inventado");
        assert!(conferir(&particular, pasta.path(), &osv).await.is_ok());
    }
}
