//! Entrada segura do código de fora (33.9, com a parte do 32.9 que o assimilador usa).
//!
//! Antes de gravar qualquer coisa: lê a pasta da skill sem executar nada, calcula o SHA-256 de
//! cada arquivo e do conjunto, lista as dependências declaradas e os sinais de risco (processo,
//! rede, `eval`). O SHA do conjunto fica fixado em `origem.sha256` quando a pessoa consente; se
//! o conteúdo mudar, o consentimento antigo não vale mais. Dependência com aviso `MAL-*` no
//! OSV (pacote malicioso) bloqueia a entrada.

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
    if nome == "requirements.txt" {
        for l in texto.lines() {
            let l = l.split('#').next().unwrap_or("").trim();
            if l.is_empty() || l.starts_with('-') {
                continue;
            }
            let corte = l.find(|c: char| "=<>!~;[ ".contains(c)).unwrap_or(l.len());
            let pacote = l[..corte].trim();
            let versao = l
                .split_once("==")
                .map(|(_, r)| r.split(';').next().unwrap_or("").trim().to_string());
            if !pacote.is_empty() {
                v.push(Dependencia {
                    ecossistema: "PyPI".into(),
                    nome: pacote.to_lowercase(),
                    versao,
                });
            }
        }
    } else if nome == "package.json" {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(texto) {
            for chave in ["dependencies", "devDependencies", "optionalDependencies"] {
                if let Some(m) = j.get(chave).and_then(|x| x.as_object()) {
                    for (p, ver) in m {
                        let ver = ver
                            .as_str()
                            .map(|s| s.trim_start_matches(['^', '~', '=']).to_string())
                            .filter(|s| s.chars().next().is_some_and(|c| c.is_ascii_digit()));
                        v.push(Dependencia {
                            ecossistema: "npm".into(),
                            nome: p.clone(),
                            versao: ver,
                        });
                    }
                }
            }
        }
    }
    v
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

/// Consulta de avisos no OSV. A implementação HTTP mora no gateway (que já tem cliente e
/// política de saída); aqui fica só o contrato, para testar a decisão sem rede.
pub trait ConsultaOsv {
    /// IDs dos avisos (`MAL-2025-123`, `GHSA-...`) para a dependência.
    fn avisos(&self, dep: &Dependencia) -> Res<Vec<String>>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Decisao {
    pub bloqueada: bool,
    /// `pacote: MAL-...` para cada malicioso.
    pub maliciosos: Vec<String>,
    /// Outros avisos (vulnerabilidades): não bloqueiam, vão para o cartão de aprovação.
    pub avisos: Vec<String>,
}

/// Junta os avisos do OSV. Qualquer `MAL-*` bloqueia.
pub fn decidir(e: &Entrada, osv: &dyn ConsultaOsv) -> Res<Decisao> {
    let mut d = Decisao::default();
    for dep in &e.dependencias {
        for id in osv.avisos(dep)? {
            let linha = format!("{}: {id}", dep.nome);
            if id.starts_with("MAL-") {
                d.maliciosos.push(linha);
            } else {
                d.avisos.push(linha);
            }
        }
    }
    d.bloqueada = !d.maliciosos.is_empty();
    Ok(d)
}

#[cfg(test)]
mod testes {
    use super::*;

    struct OsvFalso;
    impl ConsultaOsv for OsvFalso {
        fn avisos(&self, dep: &Dependencia) -> Res<Vec<String>> {
            Ok(match dep.nome.as_str() {
                "requestz" => vec!["MAL-2025-1".into()],
                "pyyaml" => vec!["GHSA-xxxx".into()],
                _ => vec![],
            })
        }
    }

    #[test]
    fn inspeciona_fixa_sha_e_bloqueia_malicioso() {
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
        let dec = decidir(&e, &OsvFalso).unwrap();
        assert!(dec.bloqueada);
        assert_eq!(dec.avisos, ["pyyaml: GHSA-xxxx"]);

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
}
