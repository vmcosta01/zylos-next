//! F72.13: o programa de fora (git, podman) é conferido antes de rodar. Na primeira chamada
//! guardamos onde ele está e o sha256; um programa falso posto no lugar depois disso não roda.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

/// Programa fixado na primeira chamada: caminho, sha256 e retrato do arquivo.
#[derive(Clone)]
pub struct Fixo {
    caminho: PathBuf,
    sha256: String,
    retrato: Retrato,
    conferido: Instant,
}

// O que muda quando o arquivo é trocado, sem ler o conteúdo inteiro.
#[derive(Clone, PartialEq, Eq)]
struct Retrato {
    tamanho: u64,
    modificado: Option<SystemTime>,
    inode: Option<(u64, u64, i64, i64)>,
}

fn tabela() -> &'static Mutex<HashMap<String, Fixo>> {
    static TABELA: OnceLock<Mutex<HashMap<String, Fixo>>> = OnceLock::new();
    TABELA.get_or_init(|| Mutex::new(HashMap::new()))
}

fn trava() -> std::sync::MutexGuard<'static, HashMap<String, Fixo>> {
    // Trava envenenada: usa o que sobrou em vez de travar o zylos inteiro.
    tabela().lock().unwrap_or_else(|e| e.into_inner())
}

// Retrato do arquivo; no Unix inclui dev, ino e ctime, que mudam até quando
// o conteúdo é regravado igual. Nos outros sistemas, só tamanho e mtime.
fn retrato(caminho: &Path) -> Result<Retrato, String> {
    let meta = fs::metadata(caminho).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(Retrato {
            tamanho: meta.len(),
            modificado: meta.modified().ok(),
            inode: Some((meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())),
        })
    }
    #[cfg(not(unix))]
    Ok(Retrato {
        tamanho: meta.len(),
        modificado: meta.modified().ok(),
        inode: None,
    })
}

// sha256 do conteúdo, em hexadecimal minúsculo.
fn sha256_do(caminho: &Path) -> Result<String, String> {
    let bytes = fs::read(caminho).map_err(|e| e.to_string())?;
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(format!("{:x}", h.finalize()))
}

// Procura `nome` nas pastas absolutas do PATH. No Windows tenta `nome.exe`;
// no Unix exige bit de execução. Devolve o caminho como encontrado, sem
// canonicalizar: o programa pode olhar argv[0] e o nome precisa ser o pedido.
fn achar(nome: &str, path: &OsStr) -> Option<PathBuf> {
    for pasta in std::env::split_paths(path) {
        if !pasta.is_absolute() {
            continue;
        }
        #[cfg(windows)]
        let candidatos: Vec<String> = vec![format!("{nome}.exe"), nome.to_string()];
        #[cfg(not(windows))]
        let candidatos: Vec<String> = vec![nome.to_string()];
        for cand in candidatos {
            let p = pasta.join(cand);
            let Ok(meta) = fs::metadata(&p) else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 == 0 {
                    continue;
                }
            }
            return Some(p);
        }
    }
    None
}

// Conferência pura, sem tocar na tabela global: `agora` vem de fora para
// os testes poderem passar 61 s adiante. Ok(None) = não existe no PATH.
fn conferir_em(
    tabela: &mut HashMap<String, Fixo>,
    nome: &str,
    path: &OsStr,
    agora: Instant,
) -> Result<Option<PathBuf>, String> {
    let Some(caminho) = achar(nome, path) else {
        return Ok(None);
    };
    // O git pode ser link (busybox, brew): canonicaliza para ler o conteúdo,
    // mas guarda o caminho não canônico, que é o que o programa espera em argv[0].
    let canonico = fs::canonicalize(&caminho).unwrap_or_else(|_| caminho.clone());
    let Some(guardado) = tabela.get(nome).cloned() else {
        let sha256 = sha256_do(&canonico)?;
        let retrato = retrato(&canonico)?;
        tabela.insert(
            nome.to_string(),
            Fixo {
                caminho: caminho.clone(),
                sha256,
                retrato,
                conferido: agora,
            },
        );
        return Ok(Some(caminho));
    };
    // Não recalcula o sha256 sempre: o arquivo tem dezenas de MB e o git é
    // chamado muitas vezes por minuto. O retrato barato detecta a troca; o
    // hash só é refeito quando ele muda ou passou o minuto.
    if Some(&guardado.retrato) == retrato(&canonico).ok().as_ref()
        && agora.duration_since(guardado.conferido) < Duration::from_secs(60)
    {
        return Ok(Some(guardado.caminho));
    }
    let sha256 = sha256_do(&canonico)?;
    if sha256 == guardado.sha256 {
        // Mesmo conteúdo regravado: atualiza o retrato e segue.
        tabela.insert(
            nome.to_string(),
            Fixo {
                caminho: guardado.caminho.clone(),
                sha256,
                retrato: retrato(&canonico)?,
                conferido: agora,
            },
        );
        return Ok(Some(guardado.caminho));
    }
    Err(format!(
"o programa {nome} mudou desde que o zylos abriu; por segurança ele não foi chamado. Se você atualizou o {nome}, feche e abra o zylos."
))
}

// Caminho fixado e conferido, para quem monta `Command`.
pub fn conferido(nome: &str) -> Result<PathBuf, String> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut t = trava();
    conferir_em(&mut t, nome, &path, Instant::now())
        .and_then(|o| o.ok_or_else(|| format!("programa {nome} não encontrado no PATH")))
}

// Para quem monta `Command`: achou e confere => o caminho fixado; não existe
// no PATH => `nome` puro, para o erro de "não encontrado" de hoje continuar;
// mudou => caminho que não existe, para a chamada falhar em vez de rodar
// o programa trocado.
pub fn comando(nome: &str) -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut t = trava();
    match conferir_em(&mut t, nome, &path, Instant::now()) {
        Ok(Some(c)) => c,
        Ok(None) => PathBuf::from(nome),
        Err(msg) => {
            tracing::error!("{msg}");
            PathBuf::from(format!("zylos-recusou-{nome}-que-mudou"))
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn escrever(pasta: &Path, nome: &str, conteudo: &str) -> PathBuf {
        let p = pasta.join(nome);
        let mut f = fs::File::create(&p).unwrap();
        f.write_all(conteudo.as_bytes()).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        p
    }

    #[test]
    fn primeiro_uso_fixa() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "git", "conteudo");
        let mut t: HashMap<String, Fixo> = HashMap::new();
        let agora = Instant::now();
        let r = conferir_em(&mut t, "git", dir.path().as_os_str(), agora).unwrap();
        assert_eq!(r, Some(dir.path().join("git")));
        assert!(t.contains_key("git"));
    }

    #[test]
    fn conteudo_trocado_com_mesmo_tamanho_recusado_apos_60s() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "git", "aaaa");
        let mut t: HashMap<String, Fixo> = HashMap::new();
        let agora = Instant::now();
        conferir_em(&mut t, "git", dir.path().as_os_str(), agora).unwrap();
        escrever(dir.path(), "git", "bbbb");
        let r = conferir_em(
            &mut t,
            "git",
            dir.path().as_os_str(),
            agora + Duration::from_secs(61),
        );
        assert!(r.is_err());
    }

    #[test]
    fn conteudo_trocado_recusado_na_hora_quando_retrato_muda() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "git", "aaaa");
        let mut t: HashMap<String, Fixo> = HashMap::new();
        let agora = Instant::now();
        conferir_em(&mut t, "git", dir.path().as_os_str(), agora).unwrap();
        escrever(dir.path(), "git", "outro tamanho");
        let r = conferir_em(&mut t, "git", dir.path().as_os_str(), agora);
        assert!(r.is_err());
    }

    #[test]
    fn regravar_mesmo_conteudo_passa() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "git", "mesmo");
        let mut t: HashMap<String, Fixo> = HashMap::new();
        let agora = Instant::now();
        conferir_em(&mut t, "git", dir.path().as_os_str(), agora).unwrap();
        escrever(dir.path(), "git", "mesmo");
        let r = conferir_em(
            &mut t,
            "git",
            dir.path().as_os_str(),
            agora + Duration::from_secs(61),
        )
        .unwrap();
        assert_eq!(r, Some(dir.path().join("git")));
    }

    #[test]
    fn programa_que_nao_existe_da_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut t: HashMap<String, Fixo> = HashMap::new();
        let r = conferir_em(&mut t, "git", dir.path().as_os_str(), Instant::now()).unwrap();
        assert_eq!(r, None);
    }
}
