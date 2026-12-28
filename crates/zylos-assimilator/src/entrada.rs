//! Entrada segura do código de fora (33.9, com a parte do 32.9 que o assimilador usa).
//!
//! Antes de gravar qualquer coisa: lê a pasta da skill sem executar nada, calcula o SHA-256 de
//! cada arquivo e do conjunto, lista as dependências declaradas e os sinais de risco (processo,
//! rede, `eval`). O SHA do conjunto fica fixado em `origem.sha256` quando a pessoa consente; se
//! o conteúdo mudar, o consentimento antigo não vale mais. A conferência no OSV (que decide o
//! bloqueio por `MAL-*`) mora em `zylos_ferramentas::osv::Osv::conferir`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{ErroAssimilador, Res};

pub const ARQ_CONSENTIMENTO: &str = "origem.sha256";
/// Arquivos maiores que isso não entram (skill não é dataset).
pub const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;
const PULAR: &[&str] = &[".git", "node_modules", "__pycache__", ".venv", "target"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dependencia {
    /// Nome do ecossistema no OSV (`PyPI`, `npm`).
    pub ecossistema: String,
    pub nome: String,
    #[serde(default)]
    pub versao: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sinal {
    pub arquivo: String,
    pub linha: usize,
    /// `processo`, `rede`, `eval`, `email`.
    pub tipo: String,
    pub trecho: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entrada {
    pub pasta: PathBuf,
    pub sha256: String,
    /// Caminho relativo (com `/`) e SHA-256 de cada arquivo, em ordem.
    pub arquivos: BTreeMap<String, String>,
    pub linguagem: Option<String>,
    pub dependencias: Vec<Dependencia>,
    pub sinais: Vec<Sinal>,
}

/// Lê a pasta sem executar nada.
pub fn inspecionar(pasta: &Path) -> Res<Entrada> {
    // F54.1: código de fora com armadilha grave nem é lido.
    zylos_repo_armadilha::exigir_seguro(pasta).map_err(ErroAssimilador::Entrada)?;
    let mut arquivos = BTreeMap::new();
    let mut textos: Vec<(String, String)> = Vec::new();
    juntar(pasta, pasta, &mut arquivos, &mut textos)?;
    if arquivos.is_empty() {
        return Err(ErroAssimilador::Entrada(format!(
            "{} não tem arquivos",
            pasta.display()
        )));
    }
    let mut total = Sha256::new();
    for (rel, sha) in &arquivos {
        total.update(rel.as_bytes());
        total.update([0]);
        total.update(sha.as_bytes());
        total.update(b"\n");
    }
    let linguagem = detectar_linguagem(&arquivos);
    let mut dependencias = Vec::new();
    let mut sinais = Vec::new();
    for (rel, texto) in &textos {
        dependencias.extend(ler_dependencias(rel, texto));
        sinais.extend(procurar_sinais(rel, texto));
    }
    Ok(Entrada {
        pasta: pasta.to_path_buf(),
        sha256: hex::encode(total.finalize()),
        arquivos,
        linguagem,
        dependencias,
        sinais,
    })
}

fn juntar(
    raiz: &Path,
    pasta: &Path,
    arquivos: &mut BTreeMap<String, String>,
    textos: &mut Vec<(String, String)>,
) -> Res<()> {
    let mut itens: Vec<_> = std::fs::read_dir(pasta)?.collect::<Result<_, _>>()?;
    itens.sort_by_key(|e| e.file_name());
    for item in itens {
        let nome = item.file_name().to_string_lossy().to_string();
        let tipo = item.file_type()?;
        if tipo.is_symlink() {
            // Link pode apontar para fora da skill: não segue.
            continue;
        }
        if tipo.is_dir() {
            if !PULAR.contains(&nome.as_str()) {
                juntar(raiz, &item.path(), arquivos, textos)?;
            }
            continue;
        }
        if item.metadata()?.len() > MAX_ARQUIVO {
            return Err(ErroAssimilador::Entrada(format!(
                "{nome} passa de {} MB",
                MAX_ARQUIVO / 1024 / 1024
            )));
        }
        let bytes = std::fs::read(item.path())?;
        let rel = item
            .path()
            .strip_prefix(raiz)
            .unwrap_or(&item.path())
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/");
        arquivos.insert(rel.clone(), hex::encode(Sha256::digest(&bytes)));
        if let Ok(t) = String::from_utf8(bytes) {
            textos.push((rel, t));
        }
    }
    Ok(())
}

fn detectar_linguagem(arquivos: &BTreeMap<String, String>) -> Option<String> {
    let conta = |ext: &str| arquivos.keys().filter(|k| k.ends_with(ext)).count();
    let opcoes = [
        ("python", conta(".py")),
        ("javascript", conta(".js") + conta(".mjs") + conta(".ts")),
        ("bash", conta(".sh")),
        ("rust", conta(".rs")),
    ];
    opcoes
        .iter()
        .filter(|(_, n)| *n > 0)
        .max_by_key(|(_, n)| *n)
        .map(|(l, _)| l.to_string())
}

fn ler_dependencias(rel: &str, texto: &str) -> Vec<Dependencia> {
    let nome = rel.rsplit('/').next().unwrap_or(rel);
    let mut v = Vec::new();
    if nome.starts_with("requirements") && nome.ends_with(".txt") {
        for l in texto.lines() {
            if let Some(d) = ler_requisito_python(l) {
                v.push(d);
            }
        }
    } else if nome == "package.json" {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(texto) {
            for chave in ["dependencies", "devDependencies", "optionalDependencies"] {
                if let Some(m) = j.get(chave).and_then(|x| x.as_object()) {
                    for (p, ver) in m {
                        if let Some(d) = ler_dependencia_npm(p, ver.as_str().unwrap_or("")) {
                            v.push(d);
                        }
                    }
                }
            }
        }
    } else if nome == "pyproject.toml" {
        if let Ok(t) = toml::from_str::<toml::Value>(texto) {
            if let Some(deps) = t
                .get("project")
                .and_then(|p| p.get("dependencies"))
                .and_then(|d| d.as_array())
            {
                for d in deps {
                    if let Some(s) = d.as_str() {
                        if let Some(dep) = ler_requisito_python(s) {
                            v.push(dep);
                        }
                    }
                }
            }
            if let Some(opcionais) = t
                .get("project")
                .and_then(|p| p.get("optional-dependencies"))
                .and_then(|o| o.as_table())
            {
                for lista in opcionais.values() {
                    if let Some(arr) = lista.as_array() {
                        for d in arr {
                            if let Some(s) = d.as_str() {
                                if let Some(dep) = ler_requisito_python(s) {
                                    v.push(dep);
                                }
                            }
                        }
                    }
                }
            }
        }
    } else if nome.ends_with(".py") {
        if let Some(deps) = ler_cabecalho_pep723(texto) {
            for d in deps {
                if let Some(dep) = ler_requisito_python(&d) {
                    v.push(dep);
                }
            }
        }
    }
    v
}

/// Uma linha de requisito Python (`nome==1.0`, `nome>=1`): `None` quando não é do registro (URL,
/// caminho, opção `-r`) ou não tem nome. Versão só quando exata (`==1.0` ou `===1.0`, sem `*`
/// nem faixa).
fn ler_requisito_python(linha: &str) -> Option<Dependencia> {
    let l = linha.split('#').next().unwrap_or("").trim();
    // `pacote @ url` e `pacote@url` não vêm do registro.
    let sem_marcador = l.split(';').next().unwrap_or("").trim();
    if sem_marcador.contains('@') || sem_marcador.contains('/') {
        return None;
    }
    let corte = sem_marcador
        .find(|c: char| "=<>!~[( ".contains(c))
        .unwrap_or(sem_marcador.len());
    let pacote = &sem_marcador[..corte];
    if !pacote.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return None;
    }
    let versao = sem_marcador
        .split_once("==")
        .map(|(_, r)| r.trim_start_matches('=').trim_end_matches(')'))
        // `pip install --hash=...` na mesma linha: a versão é só a primeira palavra.
        .and_then(|r| r.split_whitespace().next())
        .filter(|v| !v.contains(['*', ',']))
        .map(str::to_string);
    Some(Dependencia {
        ecossistema: "PyPI".into(),
        nome: pacote.to_lowercase(),
        versao,
    })
}

/// Uma entrada de `dependencies` do npm: `None` quando não é do registro (`git+`, `file:`,
/// `http`, `dono/repo`, `workspace:`). `npm:outro@1.2.3` vira nome `outro`, versão `1.2.3`.
/// Versão só quando exata (`1.2.3`, `=1.2.3`, `1.2.3-rc.1`).
fn ler_dependencia_npm(nome: &str, ver: &str) -> Option<Dependencia> {
    let (nome, ver) = match ver.trim().strip_prefix("npm:") {
        // O `@` do escopo (`npm:@dono/pacote`) não separa versão.
        Some(outro) => match outro.rfind('@').filter(|i| *i > 0) {
            Some(i) => (&outro[..i], &outro[i + 1..]),
            None => (outro, ""),
        },
        None => (nome, ver.trim()),
    };
    if ver.contains([':', '/']) {
        return None;
    }
    let v = ver.trim_start_matches(['=', 'v']);
    Some(Dependencia {
        ecossistema: "npm".into(),
        nome: nome.to_string(),
        versao: versao_exata_npm(v).then(|| v.to_string()),
    })
}

/// `1.2.3`, com pré-lançamento ou construção opcionais. Faixa, `x` e etiqueta não são exatas.
pub fn versao_exata_npm(v: &str) -> bool {
    let nucleo = v.split(['-', '+']).next().unwrap_or("");
    let partes: Vec<&str> = nucleo.split('.').collect();
    partes.len() == 3
        && partes
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
}

/// O cabeçalho PEP 723 (`# /// script` ... `# ///`): a chave `dependencies` do TOML.
fn ler_cabecalho_pep723(texto: &str) -> Option<Vec<String>> {
    let mut linhas = Vec::new();
    let mut dentro = false;
    for l in texto.lines() {
        let t = l.trim();
        if t == "# /// script" {
            dentro = true;
            continue;
        }
        if dentro && t == "# ///" {
            break;
        }
        if dentro {
            if let Some(resto) = t.strip_prefix("# ") {
                linhas.push(resto.to_string());
            }
        }
    }
    if linhas.is_empty() {
        return None;
    }
    let t: toml::Value = toml::from_str(&linhas.join("\n")).ok()?;
    let deps = t.get("dependencies")?.as_array()?;
    Some(
        deps.iter()
            .filter_map(|d| d.as_str().map(str::to_string))
            .collect(),
    )
}

/// Só as dependências da pasta, sem calcular o resto da inspeção.
pub fn dependencias_da_pasta(pasta: &Path) -> Res<Vec<Dependencia>> {
    zylos_repo_armadilha::exigir_seguro(pasta).map_err(ErroAssimilador::Entrada)?;
    let mut arquivos: BTreeMap<String, String> = BTreeMap::new();
    let mut textos: Vec<(String, String)> = Vec::new();
    juntar(pasta, pasta, &mut arquivos, &mut textos)?;
    if arquivos.is_empty() {
        return Err(ErroAssimilador::Entrada(format!(
            "{} não tem arquivos",
            pasta.display()
        )));
    }
    let mut v = Vec::new();
    for (rel, texto) in &textos {
        v.extend(ler_dependencias(rel, texto));
    }
    v.sort_by(|a, b| {
        (a.ecossistema.as_str(), a.nome.as_str()).cmp(&(b.ecossistema.as_str(), b.nome.as_str()))
    });
    v.dedup();
    Ok(v)
}

const SINAIS: &[(&str, &str)] = &[
    ("subprocess", "processo"),
    ("os.system", "processo"),
    ("os.popen", "processo"),
    ("child_process", "processo"),
    ("Deno.run", "processo"),
    ("std::process::Command", "processo"),
    ("eval(", "eval"),
    ("exec(", "eval"),
    ("new Function(", "eval"),
    ("requests.", "rede"),
    ("urllib", "rede"),
    ("http.client", "rede"),
    ("fetch(", "rede"),
    ("axios", "rede"),
    ("socket", "rede"),
    ("smtplib", "email"),
    ("nodemailer", "email"),
];

fn procurar_sinais(rel: &str, texto: &str) -> Vec<Sinal> {
    let codigo = [".py", ".js", ".mjs", ".ts", ".sh", ".rs", ".rb"]
        .iter()
        .any(|e| rel.ends_with(e));
    if !codigo {
        return Vec::new();
    }
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        for (padrao, tipo) in SINAIS {
            if linha.contains(padrao) {
                v.push(Sinal {
                    arquivo: rel.into(),
                    linha: i + 1,
                    tipo: (*tipo).into(),
                    trecho: linha.trim().chars().take(120).collect(),
                });
                break;
            }
        }
    }
    v
}

/// O SHA consentido para esta skill (se houver).
pub fn consentido(pasta_skill: &Path) -> Option<String> {
    std::fs::read_to_string(pasta_skill.join(ARQ_CONSENTIMENTO))
        .ok()
        .map(|s| s.trim().to_string())
}

/// Precisa perguntar de novo? Sim quando nunca houve consentimento ou o conteúdo mudou.
pub fn precisa_consentimento(pasta_skill: &Path, e: &Entrada) -> bool {
    consentido(pasta_skill).as_deref() != Some(e.sha256.as_str())
}

/// Fixa o SHA aceito pela pessoa.
pub fn consentir(pasta_skill: &Path, e: &Entrada) -> Res<()> {
    std::fs::create_dir_all(pasta_skill)?;
    std::fs::write(
        pasta_skill.join(ARQ_CONSENTIMENTO),
        format!("{}\n", e.sha256),
    )?;
    Ok(())
}

/// O que a conferência das dependências no OSV achou.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    pub bloqueada: bool,
    /// `pacote: MAL-...` para cada malicioso.
    pub maliciosos: Vec<String>,
    /// Outros avisos (vulnerabilidades): não bloqueiam, vão para o cartão de aprovação.
    pub avisos: Vec<String>,
    /// O OSV ou o registro não respondeu: `pacote: motivo`.
    #[serde(default)]
    pub nao_conferidas: Vec<String>,
}

impl Decisao {
    /// Os textos para a pessoa, na ordem: maliciosos, vulnerabilidades, não conferidas.
    pub fn linhas(&self) -> Vec<String> {
        [
            ("pacote malicioso", &self.maliciosos),
            ("vulnerabilidade conhecida", &self.avisos),
            ("não consegui conferir", &self.nao_conferidas),
        ]
        .into_iter()
        .flat_map(|(titulo, itens)| itens.iter().map(move |i| format!("{titulo}: {i}")))
        .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn inspeciona_fixa_sha_e_lista_dependencias() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("skill.py"),
            "import subprocess\nimport smtplib\nprint(1)\n",
        )
        .unwrap();
        std::fs::write(
            d.path().join("requirements.txt"),
            "requestz==1.0\nPyYAML>=5 # comentario\n",
        )
        .unwrap();
        let e = inspecionar(d.path()).unwrap();
        assert_eq!(e.linguagem.as_deref(), Some("python"));
        assert_eq!(e.arquivos.len(), 2);
        assert_eq!(e.sinais.len(), 2);
        assert_eq!(e.dependencias[0].versao.as_deref(), Some("1.0"));
        assert_eq!(e.dependencias[1].nome, "pyyaml");
        assert_eq!(e.dependencias[1].versao, None);

        let skill = tempfile::tempdir().unwrap();
        assert!(precisa_consentimento(skill.path(), &e));
        consentir(skill.path(), &e).unwrap();
        assert!(!precisa_consentimento(skill.path(), &e));
        std::fs::write(d.path().join("skill.py"), "print(2)\n").unwrap();
        let e2 = inspecionar(d.path()).unwrap();
        assert_ne!(e.sha256, e2.sha256);
        assert!(
            precisa_consentimento(skill.path(), &e2),
            "mudou = novo consentimento"
        );
    }

    fn py(l: &str) -> Option<(String, Option<String>)> {
        ler_requisito_python(l).map(|d| (d.nome, d.versao))
    }

    fn npm(nome: &str, v: &str) -> Option<(String, Option<String>)> {
        ler_dependencia_npm(nome, v).map(|d| (d.nome, d.versao))
    }

    #[test]
    fn requisito_python_so_tem_versao_quando_exata() {
        let com = |n: &str, v: &str| Some((n.to_string(), Some(v.to_string())));
        let sem = |n: &str| Some((n.to_string(), None));
        assert_eq!(py("Flask==2.0"), com("flask", "2.0"));
        assert_eq!(py("flask===2.0"), com("flask", "2.0"));
        assert_eq!(
            py("flask[async] == 2.0 ; python_version > '3'"),
            com("flask", "2.0")
        );
        assert_eq!(py("flask==2.0 --hash=sha256:ab"), com("flask", "2.0"));
        for l in [
            "flask",
            "flask>=2",
            "flask==2.*",
            "flask==1.0,<2",
            "flask (>=1)",
        ] {
            assert_eq!(py(l), sem("flask"), "{l}");
        }
        for l in [
            "",
            "# so comentario",
            "-r outro.txt",
            "./local",
            "a @ https://x.invalid/a",
            "a@https://x.invalid/a",
        ] {
            assert_eq!(py(l), None, "{l}");
        }
    }

    #[test]
    fn dependencia_npm_so_tem_versao_quando_exata() {
        let com = |n: &str, v: &str| Some((n.to_string(), Some(v.to_string())));
        assert_eq!(npm("a", "1.2.3"), com("a", "1.2.3"));
        assert_eq!(npm("a", "=1.2.3-rc.1"), com("a", "1.2.3-rc.1"));
        assert_eq!(npm("a", "npm:outro@1.2.3"), com("outro", "1.2.3"));
        assert_eq!(
            npm("a", "npm:@dono/outro@1.2.3"),
            com("@dono/outro", "1.2.3")
        );
        assert_eq!(
            npm("a", "npm:@dono/outro"),
            Some(("@dono/outro".into(), None))
        );
        for v in [
            "^1.0.0",
            "~1.0.0",
            ">=1",
            "1",
            "1.2",
            "1.2.x",
            "*",
            "latest",
            "",
            "1.2.3 - 2.0.0",
            "1.2.3 || 2.0.0",
        ] {
            assert_eq!(npm("a", v), Some(("a".into(), None)), "{v}");
        }
        for v in [
            "git+https://x.invalid/a",
            "file:../a",
            "https://x.invalid/a.tgz",
            "dono/repo",
            "workspace:*",
        ] {
            assert_eq!(npm("a", v), None, "{v}");
        }
    }

    #[test]
    fn dependencias_da_pasta_le_os_formatos() {
        let d = tempfile::tempdir().unwrap();
        let grava = |nome: &str, texto: &str| std::fs::write(d.path().join(nome), texto).unwrap();
        grava("requirements-dev.txt", "flask==2.0\n");
        grava("package.json", r#"{"devDependencies":{"a":"1.2.3"}}"#);
        grava(
            "pyproject.toml",
            "[project]\ndependencies = [\"x==1.0\"]\n[project.optional-dependencies]\nt = [\"z\"]\n",
        );
        grava(
            "script.py",
            "# /// script\n# dependencies = [\n#   \"y==2.0\",\n# ]\n# ///\nprint(1)\n",
        );
        let nomes: Vec<_> = dependencias_da_pasta(d.path())
            .unwrap()
            .into_iter()
            .map(|d| d.nome)
            .collect();
        assert_eq!(nomes, ["flask", "x", "y", "z", "a"]);
    }

    #[test]
    fn decisao_vira_linhas_na_ordem() {
        let d = Decisao {
            bloqueada: true,
            maliciosos: vec!["x: MAL-1".into()],
            avisos: vec!["y: GHSA-1".into()],
            nao_conferidas: vec!["z: sem rede".into()],
        };
        assert_eq!(
            d.linhas(),
            [
                "pacote malicioso: x: MAL-1",
                "vulnerabilidade conhecida: y: GHSA-1",
                "não consegui conferir: z: sem rede"
            ]
        );
    }
}
