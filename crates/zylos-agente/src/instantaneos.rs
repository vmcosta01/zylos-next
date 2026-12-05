//! Instantâneos do espaço de trabalho por passo (F25.1d).
//!
//! Antes do primeiro passo que pode escrever no espaço, o agente guarda o estado inicial
//! (passo 0); depois de cada passo que escreveu, guarda o novo estado se algo mudou. Cada
//! instantâneo é uma lista `caminho → sha256`; o conteúdo fica uma vez só em `blobs/` (os
//! arquivos que não mudaram não ocupam espaço de novo, nem entre execuções). Dá para ver um
//! arquivo como estava num passo, o diff entre dois passos e voltar o espaço a um passo.
//!
//! Layout: `<raiz>/blobs/<ab>/<sha>` e `<raiz>/<execução>/<passo>.json`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Arquivos maiores que isto ficam de fora (não são código nem texto de trabalho).
pub const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;
/// Mais arquivos que isto: o instantâneo fica marcado como incompleto.
pub const MAX_ARQUIVOS: usize = 5_000;
/// Pastas que nunca entram (gerados, dependências, controle de versão).
const PULAR: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    ".venv",
    "venv",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    "dist",
    "build",
];
/// Quantos nomes cada lista do resumo mostra.
const MAX_NOMES: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub sha: String,
    pub bytes: u64,
    /// Para não ler de novo o que não mudou.
    #[serde(default)]
    pub mtime_ns: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Manifesto {
    pub passo: u32,
    pub criado_em: Option<chrono::DateTime<chrono::Utc>>,
    pub arquivos: BTreeMap<String, Item>,
    /// Passou de [`MAX_ARQUIVOS`]: restaurar não apaga nada que não esteja aqui.
    #[serde(default)]
    pub incompleto: bool,
    /// Arquivos maiores que [`MAX_ARQUIVO`] deixados de fora.
    #[serde(default)]
    pub grandes: usize,
}

/// O que um instantâneo mudou em relação ao anterior.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resumo {
    pub passo: u32,
    pub arquivos: usize,
    pub bytes: u64,
    pub novos: Vec<String>,
    pub alterados: Vec<String>,
    pub removidos: Vec<String>,
    #[serde(default)]
    pub incompleto: bool,
}

fn pasta_exec(raiz: &Path, execucao: &str) -> io::Result<PathBuf> {
    // O id vem da URL: só letras, números, `-` e `_`.
    if execucao.is_empty()
        || !execucao
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "execução inválida",
        ));
    }
    Ok(raiz.join(execucao))
}

fn blob(raiz: &Path, sha: &str) -> PathBuf {
    raiz.join("blobs").join(&sha[..2.min(sha.len())]).join(sha)
}

/// Contador para nomes temporários únicos.
static CONTADOR_TMP: AtomicU64 = AtomicU64::new(0);

/// Caminho temporário único (pid + contador) ao lado do blob: gravações paralelas do mesmo
/// conteúdo não escrevem no mesmo `.tmp`.
fn tmp_blob(destino: &Path) -> PathBuf {
    let seq = CONTADOR_TMP.fetch_add(1, Ordering::Relaxed);
    destino.with_file_name(format!(".{}.{seq}.tmp", std::process::id()))
}

fn mtime_ns(m: &std::fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Os arquivos de `pasta` (caminho relativo com `/`), sem as pastas de [`PULAR`] nem links.
fn varrer(pasta: &Path) -> (Vec<(String, PathBuf, std::fs::Metadata)>, bool) {
    let mut v = Vec::new();
    let mut pilha = vec![(pasta.to_path_buf(), String::new())];
    let mut incompleto = false;
    while let Some((dir, rel)) = pilha.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut itens: Vec<_> = rd.flatten().collect();
        itens.sort_by_key(|e| e.file_name());
        for e in itens {
            let nome = e.file_name().to_string_lossy().into_owned();
            let Ok(m) = std::fs::symlink_metadata(e.path()) else {
                continue;
            };
            let r = if rel.is_empty() {
                nome.clone()
            } else {
                format!("{rel}/{nome}")
            };
            if m.is_dir() {
                if !PULAR.contains(&nome.as_str()) {
                    pilha.push((e.path(), r));
                }
            } else if m.is_file() {
                if v.len() >= MAX_ARQUIVOS {
                    incompleto = true;
                    break;
                }
                v.push((r, e.path(), m));
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    (v, incompleto)
}

fn manifestos(raiz: &Path, execucao: &str) -> io::Result<Vec<Manifesto>> {
    let dir = pasta_exec(raiz, execucao)?;
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut v: Vec<Manifesto> = rd
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read(e.path()).ok())
        .filter_map(|b| serde_json::from_slice(&b).ok())
        .collect();
    v.sort_by_key(|m| m.passo);
    Ok(v)
}

fn manifesto(raiz: &Path, execucao: &str, passo: u32) -> io::Result<Option<Manifesto>> {
    let p = pasta_exec(raiz, execucao)?.join(format!("{passo:06}.json"));
    match std::fs::read(p) {
        Ok(b) => Ok(serde_json::from_slice(&b).ok()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Já existe algum instantâneo desta execução?
pub fn tem(raiz: &Path, execucao: &str) -> bool {
    manifestos(raiz, execucao).is_ok_and(|v| !v.is_empty())
}

fn resumir(antes: Option<&Manifesto>, m: &Manifesto) -> Resumo {
    let vazio = BTreeMap::new();
    let a = antes.map(|x| &x.arquivos).unwrap_or(&vazio);
    let mut r = Resumo {
        passo: m.passo,
        arquivos: m.arquivos.len(),
        bytes: m.arquivos.values().map(|i| i.bytes).sum(),
        incompleto: m.incompleto,
        ..Default::default()
    };
    for (k, i) in &m.arquivos {
        match a.get(k) {
            None => r.novos.push(k.clone()),
            Some(x) if x.sha != i.sha => r.alterados.push(k.clone()),
            _ => {}
        }
    }
    r.removidos = a
        .keys()
        .filter(|k| !m.arquivos.contains_key(*k))
        .cloned()
        .collect();
    for l in [&mut r.novos, &mut r.alterados, &mut r.removidos] {
        l.truncate(MAX_NOMES);
    }
    r
}

/// Guarda o estado de `pasta` como o instantâneo do `passo`. `None` quando nada mudou desde o
/// último (aí não grava nada).
pub fn tirar(raiz: &Path, execucao: &str, passo: u32, pasta: &Path) -> io::Result<Option<Resumo>> {
    let dir = pasta_exec(raiz, execucao)?;
    let anterior = manifestos(raiz, execucao)?.pop();
    let (lista, incompleto) = varrer(pasta);
    let mut m = Manifesto {
        passo,
        criado_em: Some(chrono::Utc::now()),
        incompleto,
        ..Default::default()
    };
    // O atalho por data só vale para arquivo parado há 2 s (data de resolução grossa).
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    for (rel, caminho, meta) in lista {
        if meta.len() > MAX_ARQUIVO {
            m.grandes += 1;
            continue;
        }
        let t = mtime_ns(&meta);
        if let Some(i) = anterior
            .as_ref()
            .and_then(|a| a.arquivos.get(&rel))
            .filter(|i| {
                i.bytes == meta.len()
                    && i.mtime_ns == t
                    && t != 0
                    && agora.saturating_sub(t) > 2_000_000_000
            })
        {
            m.arquivos.insert(rel, i.clone());
            continue;
        }
        let Ok(conteudo) = std::fs::read(&caminho) else {
            continue;
        };
        let sha = format!("{:x}", Sha256::digest(&conteudo));
        let b = blob(raiz, &sha);
        if !b.exists() {
            std::fs::create_dir_all(b.parent().expect("blob tem pasta"))?;
            let tmp = tmp_blob(&b);
            std::fs::write(&tmp, &conteudo)?;
            if let Err(e) = std::fs::rename(&tmp, &b) {
                let _ = std::fs::remove_file(&tmp);
                // Outro gravador chegou antes com o mesmo conteúdo: tudo certo.
                if !b.exists() {
                    return Err(e);
                }
            }
        }
        m.arquivos.insert(
            rel,
            Item {
                sha,
                bytes: conteudo.len() as u64,
                mtime_ns: t,
            },
        );
    }
    let mudou = anterior.as_ref().is_none_or(|a| {
        a.arquivos.len() != m.arquivos.len()
            || a.arquivos
                .iter()
                .any(|(k, i)| m.arquivos.get(k).is_none_or(|x| x.sha != i.sha))
    });
    if !mudou {
        return Ok(None);
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join(format!("{passo:06}.json")),
        serde_json::to_vec(&m).map_err(io::Error::other)?,
    )?;
    Ok(Some(resumir(anterior.as_ref(), &m)))
}

/// Os instantâneos da execução, cada um com o que mudou em relação ao anterior.
pub fn listar(raiz: &Path, execucao: &str) -> io::Result<Vec<Resumo>> {
    let ms = manifestos(raiz, execucao)?;
    Ok(ms
        .iter()
        .enumerate()
        .map(|(i, m)| resumir(i.checked_sub(1).map(|j| &ms[j]), m))
        .collect())
}

/// O instantâneo vigente no `passo`: o último guardado até ele.
fn vigente(raiz: &Path, execucao: &str, passo: u32) -> io::Result<Option<Manifesto>> {
    if let Some(m) = manifesto(raiz, execucao, passo)? {
        return Ok(Some(m));
    }
    Ok(manifestos(raiz, execucao)?
        .into_iter()
        .rev()
        .find(|m| m.passo <= passo))
}

/// O conteúdo de `caminho` como estava no `passo`.
pub fn ler(raiz: &Path, execucao: &str, passo: u32, caminho: &str) -> io::Result<Option<Vec<u8>>> {
    let Some(m) = vigente(raiz, execucao, passo)? else {
        return Ok(None);
    };
    let Some(i) = m.arquivos.get(caminho.trim_start_matches('/')) else {
        return Ok(None);
    };
    std::fs::read(blob(raiz, &i.sha)).map(Some)
}

/// Os arquivos do instantâneo vigente no `passo`.
pub fn arquivos(raiz: &Path, execucao: &str, passo: u32) -> io::Result<Option<Manifesto>> {
    vigente(raiz, execucao, passo)
}

/// Diff unificado de todos os arquivos que mudaram entre os passos `de` e `ate`.
pub fn diff(raiz: &Path, execucao: &str, de: u32, ate: u32) -> io::Result<String> {
    let a = vigente(raiz, execucao, de)?.unwrap_or_default();
    let b = vigente(raiz, execucao, ate)?.unwrap_or_default();
    let texto = |i: Option<&Item>| -> io::Result<Option<Option<String>>> {
        // None = não existe; Some(None) = binário.
        match i {
            None => Ok(None),
            Some(i) => {
                let c = std::fs::read(blob(raiz, &i.sha))?;
                Ok(Some(String::from_utf8(c).ok()))
            }
        }
    };
    let mut nomes: Vec<&String> = a.arquivos.keys().chain(b.arquivos.keys()).collect();
    nomes.sort();
    nomes.dedup();
    let mut s = String::new();
    for n in nomes {
        let (x, y) = (a.arquivos.get(n), b.arquivos.get(n));
        if x.map(|i| &i.sha) == y.map(|i| &i.sha) {
            continue;
        }
        match (texto(x)?, texto(y)?) {
            (Some(None), _) | (_, Some(None)) => {
                s.push_str(&format!("Arquivos binários diferem: {n}\n"));
            }
            (antes, depois) => {
                let antes = antes.flatten();
                match depois.flatten() {
                    Some(d) => {
                        s.push_str(&zylos_ferramentas::diff::unificado(n, antes.as_deref(), &d))
                    }
                    None => {
                        let d = zylos_ferramentas::diff::unificado(n, antes.as_deref(), "");
                        s.push_str(&d.replacen(&format!("+++ b/{n}"), "+++ /dev/null", 1));
                    }
                }
            }
        }
    }
    Ok(s)
}

fn relativo_seguro(rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

/// Volta `pasta` ao instantâneo do `passo`: regrava o que mudou, recria o que sumiu e apaga o
/// que não existia (menos as pastas de [`PULAR`], e nada é apagado se o instantâneo ficou
/// incompleto). Devolve (regravados, apagados).
pub fn restaurar(
    raiz: &Path,
    execucao: &str,
    passo: u32,
    pasta: &Path,
) -> io::Result<(usize, usize)> {
    let Some(m) = vigente(raiz, execucao, passo)? else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "sem instantâneo até esse passo",
        ));
    };
    let (atuais, _) = varrer(pasta);
    let mut apagados = 0;
    if !m.incompleto {
        for (rel, caminho, meta) in &atuais {
            if !m.arquivos.contains_key(rel) && meta.len() <= MAX_ARQUIVO {
                std::fs::remove_file(caminho)?;
                apagados += 1;
            }
        }
    }
    let mut regravados = 0;
    for (rel, i) in &m.arquivos {
        if !relativo_seguro(rel) {
            continue;
        }
        let destino = pasta.join(rel);
        let igual =
            std::fs::read(&destino).is_ok_and(|c| format!("{:x}", Sha256::digest(&c)) == i.sha);
        if igual {
            continue;
        }
        if let Some(p) = destino.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(blob(raiz, &i.sha), &destino)?;
        regravados += 1;
    }
    Ok((regravados, apagados))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_le_compara_e_restaura() {
        let d = tempfile::tempdir().unwrap();
        let (raiz, esp) = (d.path().join("inst"), d.path().join("esp"));
        std::fs::create_dir_all(esp.join("src")).unwrap();
        std::fs::create_dir_all(esp.join("node_modules/x")).unwrap();
        std::fs::write(esp.join("src/a.py"), "def a():\n    return 1\n").unwrap();
        std::fs::write(esp.join("node_modules/x/i.js"), "ignorado").unwrap();
        let r0 = tirar(&raiz, "ex1", 0, &esp).unwrap().unwrap();
        assert_eq!(r0.novos, vec!["src/a.py"]);
        // Nada mudou: não grava.
        assert!(tirar(&raiz, "ex1", 1, &esp).unwrap().is_none());

        std::fs::write(esp.join("src/a.py"), "def a():\n    return 2\n").unwrap();
        std::fs::write(esp.join("notas.md"), "# notas\n").unwrap();
        let r2 = tirar(&raiz, "ex1", 2, &esp).unwrap().unwrap();
        assert_eq!(r2.alterados, vec!["src/a.py"]);
        assert_eq!(r2.novos, vec!["notas.md"]);
        std::fs::remove_file(esp.join("notas.md")).unwrap();
        let r3 = tirar(&raiz, "ex1", 3, &esp).unwrap().unwrap();
        assert_eq!(r3.removidos, vec!["notas.md"]);

        let l = listar(&raiz, "ex1").unwrap();
        assert_eq!(l.iter().map(|r| r.passo).collect::<Vec<_>>(), [0, 2, 3]);
        // Passo 1 não tem instantâneo próprio: vale o do passo 0.
        assert_eq!(
            ler(&raiz, "ex1", 1, "src/a.py").unwrap().unwrap(),
            b"def a():\n    return 1\n"
        );
        assert_eq!(
            ler(&raiz, "ex1", 2, "notas.md").unwrap().unwrap(),
            b"# notas\n"
        );
        assert!(ler(&raiz, "ex1", 3, "notas.md").unwrap().is_none());
        let df = diff(&raiz, "ex1", 0, 2).unwrap();
        assert!(df.contains("-    return 1\n+    return 2\n"), "{df}");
        assert!(df.contains("+++ b/notas.md"), "{df}");
        let df = diff(&raiz, "ex1", 2, 3).unwrap();
        assert!(df.contains("+++ /dev/null"), "{df}");

        // Volta ao passo 2: a.py com 2, notas.md de volta; um arquivo novo some.
        std::fs::write(esp.join("lixo.txt"), "x").unwrap();
        let (reg, apag) = restaurar(&raiz, "ex1", 2, &esp).unwrap();
        assert_eq!((reg, apag), (1, 1));
        assert!(!esp.join("lixo.txt").exists());
        assert_eq!(
            std::fs::read_to_string(esp.join("notas.md")).unwrap(),
            "# notas\n"
        );
        assert!(
            esp.join("node_modules/x/i.js").exists(),
            "pastas puladas ficam"
        );
        // O conteúdo igual entre execuções fica uma vez só.
        tirar(&raiz, "ex2", 0, &esp).unwrap();
        let blobs = walk_count(&raiz.join("blobs"));
        assert_eq!(blobs, 3, "a.py v1, a.py v2 e notas.md");
        assert!(pasta_exec(&raiz, "../fora").is_err());
    }

    #[test]
    fn gravacao_paralela_do_mesmo_blob_nao_falha() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().join("inst");
        let conteudo = "conteudo identico para teste paralelo\n";
        let sha = format!("{:x}", Sha256::digest(conteudo.as_bytes()));
        let b = blob(&raiz, &sha);
        let fios: Vec<_> = (0..4)
            .map(|i| {
                let raiz = raiz.clone();
                let esp = d.path().join(format!("esp_{i}"));
                std::thread::spawn(move || {
                    std::fs::create_dir_all(&esp).unwrap();
                    std::fs::write(esp.join("arquivo.txt"), conteudo).unwrap();
                    tirar(&raiz, &format!("ex_{i}"), 0, &esp).unwrap();
                })
            })
            .collect();
        for f in fios {
            f.join().unwrap();
        }
        assert_eq!(std::fs::read_to_string(&b).unwrap(), conteudo);
        let sobras = std::fs::read_dir(b.parent().unwrap())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(sobras, 0);
    }

    fn walk_count(p: &Path) -> usize {
        std::fs::read_dir(p)
            .unwrap()
            .flatten()
            .map(|e| {
                if e.path().is_dir() {
                    walk_count(&e.path())
                } else {
                    1
                }
            })
            .sum()
    }
}
