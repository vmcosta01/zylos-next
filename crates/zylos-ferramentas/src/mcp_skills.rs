//! Skills que um servidor MCP oferece (F47.6, extensão `io.modelcontextprotocol/skills`,
//! SEP-2640) e arquivo grande passado por referência a uma ferramenta MCP.
//!
//! Skills: `skills/list` dá o catálogo (`servidor:nome`, guardado em cache), `skills/get` +
//! `resources/read` trazem o `SKILL.md`, conferido pelo `sha256` e pelo tamanho anunciados.
//! Skill "dynamic" (sem como conferir) é recusada.
//!
//! Referência: nos argumentos de `mcp.chamar`, `{"$arquivo": "caminho"}` ou
//! `{"$ref": "sha256:<hex>"}` viram o conteúdo do arquivo só na hora de enviar ao servidor;
//! o modelo vê apenas o aviso com tamanho e hash. A cópia fica em `.zylos/refs/<hex>`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Maior arquivo mandado por referência.
pub const MAX_REF: u64 = 200 * 1024 * 1024;
/// Validade do catálogo quando o servidor não manda `ttlMs`.
pub const CACHE_PADRAO: Duration = Duration::from_secs(300);

pub fn nome_da_entrada(e: &Value) -> Option<&str> {
    e.pointer("/frontmatter/name")?.as_str()
}

pub fn descricao_da_entrada(e: &Value) -> &str {
    e.pointer("/frontmatter/description")
        .and_then(Value::as_str)
        .unwrap_or("")
}

/// "- servidor:nome — descrição" (1ª linha, até 200 caracteres), por nome.
pub fn linhas_do_catalogo(servidor: &str, entradas: &[Value]) -> String {
    let mut linhas: Vec<String> = entradas
        .iter()
        .filter_map(|e| {
            let d: String = descricao_da_entrada(e)
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(200)
                .collect();
            Some(format!("- {servidor}:{} — {d}", nome_da_entrada(e)?))
        })
        .collect();
    linhas.sort();
    linhas.join("\n")
}

pub fn achar<'a>(entradas: &'a [Value], nome: &str) -> Option<&'a Value> {
    entradas.iter().find(|e| nome_da_entrada(e) == Some(nome))
}

/// `(uri, digest, size)` do `SKILL.md` no manifesto da entrada.
pub fn ref_do_skill_md(e: &Value) -> Result<(String, String, u64), String> {
    let uri = e["uri"].as_str().ok_or("entrada sem uri")?;
    let recursos = match &e["resources"] {
        Value::String(s) if s == "dynamic" => {
            return Err("skill dinâmica: não dá para conferir o conteúdo, recusada".into())
        }
        Value::Array(a) => a,
        _ => return Err("entrada sem manifesto de arquivos".into()),
    };
    let r = recursos
        .iter()
        .find(|r| r["uri"].as_str() == Some(uri))
        .ok_or("o SKILL.md não está no manifesto")?;
    let digest = r["digest"].as_str().ok_or("SKILL.md sem digest")?;
    let size = r["size"].as_u64().ok_or("SKILL.md sem tamanho")?;
    Ok((uri.to_string(), digest.to_string(), size))
}

fn hex_valido(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Bytes conferidos com o `sha256:<hex>` e o tamanho anunciados.
pub fn conferir(bytes: &[u8], digest: &str, size: u64) -> Result<(), String> {
    let hex = digest
        .strip_prefix("sha256:")
        .map(str::to_ascii_lowercase)
        .filter(|h| hex_valido(h))
        .ok_or("digest malformado")?;
    if bytes.len() as u64 != size {
        return Err(format!("tamanho {} ≠ {size} anunciado", bytes.len()));
    }
    if sha256_hex(bytes) != hex {
        return Err("conteúdo não bate com o digest anunciado".into());
    }
    Ok(())
}

/// Bytes do primeiro conteúdo de um `resources/read`.
pub fn bytes_do_conteudo(r: &Value) -> Result<Vec<u8>, String> {
    let c = r.pointer("/contents/0").ok_or("resposta sem conteúdo")?;
    if let Some(t) = c["text"].as_str() {
        return Ok(t.as_bytes().to_vec());
    }
    let b = c["blob"].as_str().ok_or("conteúdo sem text nem blob")?;
    base64::engine::general_purpose::STANDARD
        .decode(b)
        .map_err(|e| format!("blob inválido: {e}"))
}

/// Catálogo de skills de um servidor, válido por `ttlMs` (ou [`CACHE_PADRAO`]).
#[derive(Default)]
pub struct Cache(Mutex<Option<(Instant, Vec<Value>)>>);

impl Cache {
    pub fn pegar(&self) -> Option<Vec<Value>> {
        let m = self.0.lock().unwrap_or_else(|p| p.into_inner());
        m.as_ref()
            .filter(|(ate, _)| Instant::now() < *ate)
            .map(|(_, v)| v.clone())
    }

    pub fn guardar(&self, entradas: Vec<Value>, ttl_ms: Option<u64>) {
        let ttl = ttl_ms.map_or(CACHE_PADRAO, Duration::from_millis);
        *self.0.lock().unwrap_or_else(|p| p.into_inner()) = Some((Instant::now() + ttl, entradas));
    }
}

/// Troca `{"$arquivo": ...}` e `{"$ref": "sha256:..."}` pelo conteúdo (texto, ou base64 se
/// não for UTF-8) e devolve um aviso por arquivo, sem o conteúdo.
pub fn expandir_referencias(
    args: &mut Value,
    raiz: &Path,
    resolver: &dyn Fn(&Path, &str) -> Result<PathBuf, String>,
) -> Result<Vec<String>, String> {
    let mut avisos = Vec::new();
    expandir(args, raiz, resolver, &mut avisos)?;
    Ok(avisos)
}

/// O arquivo que um objeto `{"$arquivo": ...}` ou `{"$ref": ...}` aponta (rótulo e caminho).
fn alvo(
    m: &serde_json::Map<String, Value>,
    raiz: &Path,
    resolver: &dyn Fn(&Path, &str) -> Result<PathBuf, String>,
) -> Result<Option<(String, PathBuf)>, String> {
    if m.len() != 1 {
        return Ok(None);
    }
    if let Some(rel) = m.get("$arquivo").and_then(Value::as_str) {
        return Ok(Some((rel.to_string(), resolver(raiz, rel)?)));
    }
    let Some(r) = m.get("$ref").and_then(Value::as_str) else {
        return Ok(None);
    };
    let hex = r
        .strip_prefix("sha256:")
        .filter(|h| hex_valido(h))
        .ok_or("referência malformada (use sha256:<64 hex>)")?;
    Ok(Some((
        format!("sha256:{hex}"),
        raiz.join(".zylos/refs").join(hex),
    )))
}

fn expandir(
    v: &mut Value,
    raiz: &Path,
    resolver: &dyn Fn(&Path, &str) -> Result<PathBuf, String>,
    avisos: &mut Vec<String>,
) -> Result<(), String> {
    let (rotulo, caminho) = match v {
        Value::Object(m) => match alvo(m, raiz, resolver)? {
            Some(a) => a,
            None => {
                return m
                    .values_mut()
                    .try_for_each(|x| expandir(x, raiz, resolver, avisos))
            }
        },
        Value::Array(a) => {
            return a
                .iter_mut()
                .try_for_each(|x| expandir(x, raiz, resolver, avisos))
        }
        _ => return Ok(()),
    };
    let meta = std::fs::metadata(&caminho)
        .map_err(|_| format!("{rotulo}: arquivo ou referência desconhecida"))?;
    if !meta.is_file() || meta.len() > MAX_REF {
        return Err(format!(
            "{rotulo}: tem que ser um arquivo de até {MAX_REF} bytes"
        ));
    }
    let bytes = std::fs::read(&caminho).map_err(|e| format!("{rotulo}: {e}"))?;
    if bytes.len() as u64 > MAX_REF {
        return Err(format!("{rotulo}: passou de {MAX_REF} bytes"));
    }
    let hex = sha256_hex(&bytes);
    // A cópia guardada pode ter sido trocada no disco: a referência vale pelo hash.
    if let Some(esperado) = rotulo.strip_prefix("sha256:") {
        if hex != esperado {
            return Err(format!("{rotulo}: a cópia guardada não bate com o hash"));
        }
    }
    let refs = raiz.join(".zylos/refs");
    if !refs.join(&hex).exists() {
        std::fs::create_dir_all(&refs).map_err(|e| format!("refs: {e}"))?;
        std::fs::write(refs.join(&hex), &bytes).map_err(|e| format!("refs: {e}"))?;
    }
    avisos.push(format!(
        "{rotulo} ({} bytes) enviado por referência sha256:{hex}",
        bytes.len()
    ));
    *v = Value::String(match String::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => base64::engine::general_purpose::STANDARD.encode(e.as_bytes()),
    });
    Ok(())
}
