//! Servidores MCP declarados dentro do repositório (`.zylos/mcp.toml`, F37.16).
//!
//! Ligar esses servidores roda comandos no computador, então só vale depois que a pessoa
//! aprova AQUELE conteúdo para AQUELA pasta. As decisões ficam em
//! `~/.zylos/mcp-projetos.json` (ou `ZYLOS_MCP_PROJETOS_FILE`), por pasta canônica e
//! impressão SHA-256 do arquivo: se o arquivo muda, pede de novo; recusa também é lembrada,
//! para não perguntar toda vez pelo mesmo conteúdo.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::mcp::ArquivoMcp;

/// O arquivo, relativo à raiz do repositório.
pub const ARQUIVO: &str = ".zylos/mcp.toml";
const LIMITE: u64 = 64 * 1024;

/// O que a pessoa decidiu para uma pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decisao {
    pub hash: String,
    pub aprovado: bool,
    pub quando: String,
}

/// Situação do `.zylos/mcp.toml` de uma pasta.
#[derive(Debug, Clone, PartialEq)]
pub enum Estado {
    Nenhum,
    Aprovado {
        arquivo: ArquivoMcp,
        hash: String,
    },
    Pendente {
        arquivo: ArquivoMcp,
        hash: String,
        mudou: bool,
    },
    Recusado {
        hash: String,
    },
    Invalido(String),
}

/// SHA-256 em hexadecimal.
pub fn impressao(conteudo: &str) -> String {
    Sha256::digest(conteudo.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn arquivo_decisoes() -> PathBuf {
    let amb = |k: &str| std::env::var(k).ok();
    match amb("ZYLOS_MCP_PROJETOS_FILE").filter(|p| !p.trim().is_empty()) {
        Some(p) => PathBuf::from(p),
        None => zylos_pensar::casa_zylos(&amb).join("mcp-projetos.json"),
    }
}

fn chave(pasta: &Path) -> Result<String, String> {
    pasta
        .canonicalize()
        .map(|c| c.to_string_lossy().into_owned())
        .map_err(|e| format!("{}: {e}", pasta.display()))
}

/// Todas as decisões guardadas.
pub fn decisoes() -> BTreeMap<String, Decisao> {
    std::fs::read_to_string(arquivo_decisoes())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Uma escrita por vez neste processo (ler, mudar e gravar o mapa inteiro).
fn trava() -> std::sync::MutexGuard<'static, ()> {
    static T: std::sync::Mutex<()> = std::sync::Mutex::new(());
    T.lock().unwrap_or_else(|e| e.into_inner())
}

fn gravar(mapa: &BTreeMap<String, Decisao>) -> Result<(), String> {
    let destino = arquivo_decisoes();
    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai).map_err(|e| format!("{}: {e}", pai.display()))?;
    }
    let temporario =
        destino.with_extension(format!("{}.tmp", crate::mcp_oauth::estado_aleatorio()));
    let corpo = serde_json::to_vec_pretty(mapa).map_err(|e| e.to_string())?;
    {
        let mut op = std::fs::OpenOptions::new();
        op.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            op.mode(0o600);
        }
        let mut f = op
            .open(&temporario)
            .map_err(|e| format!("{}: {e}", temporario.display()))?;
        use std::io::Write;
        f.write_all(&corpo).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
    }
    std::fs::rename(&temporario, &destino).map_err(|e| {
        let _ = std::fs::remove_file(&temporario);
        format!("{}: {e}", destino.display())
    })
}

/// Guarda a decisão (aprovar ou recusar) para o conteúdo `hash` desta pasta.
pub fn decidir(pasta: &Path, hash: &str, aprovado: bool) -> Result<(), String> {
    let k = chave(pasta)?;
    let _t = trava();
    let mut mapa = decisoes();
    mapa.insert(
        k,
        Decisao {
            hash: hash.to_string(),
            aprovado,
            quando: chrono::Utc::now().to_rfc3339(),
        },
    );
    gravar(&mapa)
}

/// Esquece a decisão desta pasta. `true` se havia uma.
pub fn esquecer(pasta: &Path) -> Result<bool, String> {
    let k = chave(pasta)?;
    let _t = trava();
    let mut mapa = decisoes();
    if mapa.remove(&k).is_none() {
        return Ok(false);
    }
    gravar(&mapa).map(|()| true)
}

/// Lê o arquivo do repositório, sem sair da pasta (link simbólico para fora não vale).
fn ler_dentro(pasta: &Path) -> Result<Option<String>, String> {
    let caminho = pasta.join(ARQUIVO);
    match std::fs::symlink_metadata(&caminho) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", caminho.display())),
        Ok(_) => {}
    }
    let raiz = pasta
        .canonicalize()
        .map_err(|e| format!("{}: {e}", pasta.display()))?;
    let real = caminho
        .canonicalize()
        .map_err(|e| format!("{}: {e}", caminho.display()))?;
    if !real.starts_with(&raiz) {
        return Err(format!("{ARQUIVO} aponta para fora do repositório"));
    }
    let f = std::fs::File::open(&real).map_err(|e| format!("{}: {e}", real.display()))?;
    let mut texto = String::new();
    f.take(LIMITE + 1)
        .read_to_string(&mut texto)
        .map_err(|e| format!("{}: {e}", real.display()))?;
    if texto.len() as u64 > LIMITE {
        return Err(format!("{ARQUIVO} passa de 64 KiB"));
    }
    Ok(Some(texto))
}

/// Situação do `.zylos/mcp.toml` desta pasta.
pub fn estado(pasta: &Path) -> Estado {
    let texto = match ler_dentro(pasta) {
        Ok(None) => return Estado::Nenhum,
        Ok(Some(t)) => t,
        Err(e) => return Estado::Invalido(e),
    };
    let arquivo = match ArquivoMcp::de_toml(&texto) {
        Ok(a) => a,
        Err(e) => return Estado::Invalido(e),
    };
    let hash = impressao(&texto);
    let decisao = chave(pasta).ok().and_then(|k| decisoes().remove(&k));
    match decisao {
        Some(d) if d.hash == hash && d.aprovado => Estado::Aprovado { arquivo, hash },
        Some(d) if d.hash == hash => Estado::Recusado { hash },
        Some(_) => Estado::Pendente {
            arquivo,
            hash,
            mudou: true,
        },
        None => Estado::Pendente {
            arquivo,
            hash,
            mudou: false,
        },
    }
}

/// O que cada servidor ligado vai rodar, uma linha por servidor, sem esconder nada (das
/// variáveis e cabeçalhos, só os nomes: os valores podem ser segredos).
pub fn resumo(arquivo: &ArquivoMcp) -> Vec<String> {
    arquivo
        .servidores
        .iter()
        .filter(|s| s.ligado)
        .map(|s| {
            let mut l = match (&s.comando, &s.url) {
                (Some(c), _) => {
                    let mut partes = vec![c.clone()];
                    partes.extend(s.args.iter().map(|a| {
                        if a.is_empty() || a.contains(char::is_whitespace) {
                            format!("{a:?}")
                        } else {
                            a.clone()
                        }
                    }));
                    format!("{}: {}", s.nome, partes.join(" "))
                }
                (None, Some(u)) => format!("{}: conecta em {u}", s.nome),
                (None, None) => format!("{}: (vazio)", s.nome),
            };
            if !s.env.is_empty() {
                let n: Vec<&str> = s.env.keys().map(String::as_str).collect();
                l.push_str(&format!(" (variáveis: {})", n.join(", ")));
            }
            if !s.cabecalhos.is_empty() {
                let n: Vec<&str> = s.cabecalhos.keys().map(String::as_str).collect();
                l.push_str(&format!(" (cabeçalhos: {})", n.join(", ")));
            }
            l
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trava_amb() -> std::sync::MutexGuard<'static, ()> {
        static T: std::sync::Mutex<()> = std::sync::Mutex::new(());
        T.lock().unwrap_or_else(|e| e.into_inner())
    }

    const TOML: &str = "[[servidor]]\nnome = \"teste\"\ncomando = \"echo\"\nargs = [\"oi\", \"a b\"]\nenv = { TOKEN = \"segredo\" }\n\n[[servidor]]\nnome = \"desligado\"\ncomando = \"ls\"\nligado = false\n\n[[servidor]]\nnome = \"remoto\"\nurl = \"https://x/mcp\"\ncabecalhos = { Authorization = \"Bearer y\" }\n";

    fn escrever(p: &Path, t: &str) {
        std::fs::create_dir_all(p.join(".zylos")).unwrap();
        std::fs::write(p.join(ARQUIVO), t).unwrap();
    }

    #[test]
    fn ciclo_de_aprovacao() {
        let _t = trava_amb();
        let dec = tempfile::tempdir().unwrap();
        std::env::set_var("ZYLOS_MCP_PROJETOS_FILE", dec.path().join("d.json"));
        let repo = tempfile::tempdir().unwrap();
        assert_eq!(estado(repo.path()), Estado::Nenhum);
        escrever(repo.path(), TOML);
        let h = impressao(TOML);
        assert!(
            matches!(estado(repo.path()), Estado::Pendente { mudou: false, ref hash, .. } if *hash == h)
        );
        decidir(repo.path(), &h, true).unwrap();
        assert!(matches!(estado(repo.path()), Estado::Aprovado { .. }));
        let novo = TOML.replace("echo", "printf");
        escrever(repo.path(), &novo);
        assert!(matches!(
            estado(repo.path()),
            Estado::Pendente { mudou: true, .. }
        ));
        decidir(repo.path(), &impressao(&novo), false).unwrap();
        assert!(matches!(estado(repo.path()), Estado::Recusado { .. }));
        assert!(esquecer(repo.path()).unwrap());
        assert!(!esquecer(repo.path()).unwrap());
        assert!(matches!(
            estado(repo.path()),
            Estado::Pendente { mudou: false, .. }
        ));
        escrever(
            repo.path(),
            "[[servidor]]\nnome = \"MAU!\"\ncomando = \"x\"\n",
        );
        assert!(matches!(estado(repo.path()), Estado::Invalido(_)));
        escrever(repo.path(), &"#".repeat(70 * 1024));
        assert!(matches!(estado(repo.path()), Estado::Invalido(ref m) if m.contains("64 KiB")));
        std::env::remove_var("ZYLOS_MCP_PROJETOS_FILE");
    }

    #[cfg(unix)]
    #[test]
    fn link_para_fora_nao_vale() {
        let repo = tempfile::tempdir().unwrap();
        let fora = tempfile::tempdir().unwrap();
        std::fs::write(fora.path().join("mcp.toml"), TOML).unwrap();
        std::os::unix::fs::symlink(fora.path(), repo.path().join(".zylos")).unwrap();
        assert!(matches!(estado(repo.path()), Estado::Invalido(ref m) if m.contains("fora")));
    }

    #[test]
    fn resumo_mostra_o_que_roda() {
        let a = ArquivoMcp::de_toml(TOML).unwrap();
        assert_eq!(
            resumo(&a),
            vec![
                "teste: echo oi \"a b\" (variáveis: TOKEN)".to_string(),
                "remoto: conecta em https://x/mcp (cabeçalhos: Authorization)".to_string(),
            ]
        );
    }
}
