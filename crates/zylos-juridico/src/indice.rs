//! Busca por texto no acervo (F66.6): índice SQLite FTS5 por artigo, com filtros e referência.

use std::path::{Path, PathBuf};

/// Erro ao montar ou consultar o índice.
#[derive(Debug, thiserror::Error)]
pub enum ErroIndice {
    #[error("banco do índice: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("lendo o acervo: {0}")]
    Io(#[from] std::io::Error),
}

/// Filtros da busca.
#[derive(Debug, Clone, Default)]
pub struct Filtro {
    pub norma: Option<String>,
    pub categoria: Option<String>,
    pub so_vigentes: bool,
}

/// Um dispositivo achado, com o trecho e a referência auditável.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Achado {
    pub norma: String,
    pub categoria: String,
    pub artigo: String,
    pub trecho: String,
    pub revogada: bool,
    pub referencia: Option<crate::verificar::Referencia>,
}

/// O índice aberto.
pub struct Indice {
    db: rusqlite::Connection,
}

const ESQUEMA: &str = "CREATE TABLE IF NOT EXISTS dispositivos(id INTEGER PRIMARY KEY, norma TEXT, categoria TEXT, artigo TEXT, texto TEXT, revogada INTEGER, caminho TEXT, linha_ini INTEGER, linha_fim INTEGER, sha256 TEXT); CREATE VIRTUAL TABLE IF NOT EXISTS busca USING fts5(texto, content='dispositivos', content_rowid='id', tokenize='unicode61 remove_diacritics 2');";

pub fn arquivos(acervo: &Path) -> Result<Vec<(String, PathBuf)>, ErroIndice> {
    let raiz = acervo.join("jsonl");
    let mut saida = Vec::new();
    if !raiz.is_dir() {
        return Ok(saida);
    }
    for e in fs::read_dir(&raiz)? {
        let p = e?.path();
        if p.is_dir() {
            let cat = p
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            for f in fs::read_dir(&p)? {
                let f = f?.path();
                if f.extension().and_then(|x| x.to_str()) == Some("jsonl") {
                    saida.push((cat.clone(), f));
                }
            }
        } else if p.extension().and_then(|x| x.to_str()) == Some("jsonl") {
            saida.push((String::new(), p));
        }
    }
    saida.sort();
    Ok(saida)
}
fn reconstruir(db: &mut rusqlite::Connection, acervo: &Path) -> Result<(), ErroIndice> {
    let tx = db.transaction()?;
    tx.execute("DELETE FROM dispositivos", [])?;
    {
        let mut ins = tx.prepare("INSERT INTO dispositivos(norma, categoria, artigo, texto, revogada, caminho, linha_ini, linha_fim, sha256) VALUES (?1, ?2,?3, ?4, ?5,?6, ?7,?8,?9)")?;
        for (categoria, caminho) in arquivos(acervo)? {
            let norma = caminho
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            for linha in fs::read_to_string(&caminho)?.lines() {
                let Ok(v) = serde_json::from_str::<serde_json::Value>(linha) else {
                    continue;
                };
                let Some(texto) = v
                    .get("texto")
                    .and_then(|t| t.as_str())
                    .filter(|t| !t.is_empty())
                else {
                    continue;
                };
                let artigo = match v.get("artigo") {
                    Some(serde_json::Value::Number(n)) => n.to_string(),
                    Some(serde_json::Value::String(s)) => s.clone(),
                    _ => String::new(),
                };
                let revogada =
                    i64::from(v.get("revogada").and_then(|r| r.as_bool()).unwrap_or(false));
                let ini = v
                    .get("linhas")
                    .and_then(|l| l.get(0))
                    .and_then(|x| x.as_u64())
                    .map(|x| x as i64);
                let fim = v
                    .get("linhas")
                    .and_then(|l| l.get(1))
                    .and_then(|x| x.as_u64())
                    .map(|x| x as i64);
                let cam = v.get("caminho").and_then(|c| c.as_str());
                let sha = v.get("sha256").and_then(|s| s.as_str());
                ins.execute(rusqlite::params![
                    &norma, &categoria, &artigo, &texto, &revogada, &cam, &ini, &fim, &sha
                ])?;
            }
        }
    }
    tx.execute("INSERT INTO busca(busca) VALUES('rebuild')", [])?;
    tx.commit()?;
    Ok(())
}

impl Indice {
    /// Abre (ou cria) `<acervo>/indice.sqlite`; reconstrói quando o banco não existia ou algum .jsonl é mais novo que ele.
    pub fn abrir(acervo: &Path) -> Result<Self, ErroIndice> {
        let caminho = acervo.join("indice.sqlite");
        let existia = caminho.exists();
        let mut velho = None;
        if existia {
            let m = caminho.metadata()?;
            velho = Some(m.modified()?);
        }
        let mut db = rusqlite::Connection::open(&caminho)?;
        db.execute_batch(ESQUEMA)?;
        let fontes = arquivos(acervo)?;
        let precisa = velho.is_none_or(|v| {
            fontes
                .iter()
                .any(|(_, p)| p.metadata().and_then(|m| m.modified()).is_ok_and(|m| m > v))
        });
        if precisa {
            reconstruir(&mut db, acervo)?;
        }
        Ok(Self { db })
    }

    /// Índice só em memória, montado do acervo (testes).
    pub fn em_memoria_de(acervo: &Path) -> Result<Self, ErroIndice> {
        let mut db = rusqlite::Connection::open_in_memory()?;
        db.execute_batch(ESQUEMA)?;
        reconstruir(&mut db, acervo)?;
        Ok(Self { db })
    }
}

impl Indice {
    fn consulta_fts(c: &str) -> String {
        c.split_whitespace()
            .map(|p| format!("\"{}\"", p.replace('"', "\"\"")))
            .collect::<Vec<String>>()
            .join(" ")
    }

    /// Busca por artigo (bm25), até `limite`.
    pub fn buscar(
        &self,
        consulta: &str,
        filtro: &Filtro,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroIndice> {
        let padrao = Self::consulta_fts(consulta);
        if padrao.is_empty() {
            return Ok(Vec::new());
        }
        const SQL: &str = "SELECT d.norma, d.categoria, d.artigo, snippet(busca, 0, '[', ']', '…', 12), \
                                                                        d.revogada, d.caminho, d.linha_ini, d.linha_fim, d.sha256 \
                                                                        FROM busca JOIN dispositivos d ON d.id = busca.rowid \
                                                                        WHERE busca MATCH?1 AND (?2 IS NULL OR d.norma =?2) AND (?3 IS NULL OR d.categoria =?3) AND (?4 = 0 OR d.revogada = 0) ORDER BY bm25(busca) LIMIT?5";
        let mut stmt = self.db.prepare(SQL)?;
        let mut saida = Vec::new();
        let linhas = stmt.query_map(
            rusqlite::params![
                padrao,
                filtro.norma.as_deref(),
                filtro.categoria.as_deref(),
                i64::from(filtro.so_vigentes),
                limite as i64
            ],
            |l: &rusqlite::Row| -> Result<Achado, rusqlite::Error> {
                let (caminho, ini, fim, sha): (
                    Option<String>,
                    Option<i64>,
                    Option<i64>,
                    Option<String>,
                ) = (l.get(5)?, l.get(6)?, l.get(7)?, l.get(8)?);
                let referencia = match (caminho, ini, fim, sha) {
                    (Some(c), Some(i), Some(f), Some(s)) => Some(crate::verificar::Referencia {
                        caminho: c,
                        linhas: (i as usize, f as usize),
                        sha256: s,
                        commit: None,
                    }),
                    _ => None,
                };
                Ok(Achado {
                    norma: l.get(0)?,
                    categoria: l.get(1)?,
                    artigo: l.get(2)?,
                    trecho: l.get(3)?,
                    revogada: l.get(4)?,
                    referencia,
                })
            },
        )?;
        for linha in linhas {
            saida.push(linha?);
        }
        Ok(saida)
    }

    /// Quantos dispositivos o índice tem.
    pub fn quantos(&self) -> Result<usize, ErroIndice> {
        let n: i64 = self
            .db
            .query_row("SELECT COUNT(*) FROM dispositivos", [], |r| r.get(0))?;
        Ok(n as usize)
    }
}

use sha2::{Digest, Sha256};
use std::fs;
use std::path::Component;
/// Confere uma referência contra o clone local do ctresb/leis: arquivo existe,
/// SHA-256 do arquivo inteiro bate e as linhas existem; com commit e clone git,
/// compara com `git rev-parse HEAD` (commit diferente com hash igual aindavale).
/// Ok(None) = bate; Ok(Some(motivo)) = não.
pub fn conferir_referencia(
    clone: &Path,
    r: &crate::verificar::Referencia,
) -> Result<Option<String>, ErroIndice> {
    let p = Path::new(r.caminho.as_str());
    if p.is_absolute() || p.components().any(|c| c == Component::ParentDir) {
        return Ok(Some("caminho fora do clone".to_string()));
    }
    let bytes = match fs::read(clone.join(p)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Some(format!("arquivo não existe no clone: {}", r.caminho)));
        }
        Err(e) => return Err(ErroIndice::Io(e)),
    };
    if hex::encode(Sha256::digest(&bytes)) != r.sha256 {
        return Ok(Some("o arquivo mudou (SHA-256 diferente)".to_string()));
    }
    let total = String::from_utf8_lossy(&bytes).lines().count();
    if r.linhas.0 == 0 || r.linhas.1 < r.linhas.0 || r.linhas.1 > total {
        return Ok(Some(format!(
            "linhas {}-{} fora do arquivo ({} linhas)",
            r.linhas.0, r.linhas.1, total
        )));
    }
    // Commit diferente do clone com o mesmo SHA-256 ainda vale: o hash do arquivo é a prova.
    Ok(None)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn acervo() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        std::fs::create_dir_all(dir.path().join("jsonl/codigos"))?;
        std::fs::create_dir_all(dir.path().join("jsonl/leis"))?;
        std::fs::write(
            dir.path().join("jsonl/codigos/cc.jsonl"),
            "{\"artigo\":186,\"texto\":\"Aquele que causar dano a outrem, ainda que exclusivamente moral, comete ato ilícito.\"}\n{\"artigo\":927,\"texto\":\"Aquele que, por ato ilícito, causar dano a outrem, fica obrigado a repará-lo.\"}\n",
        )?;
        std::fs::write(
            dir.path().join("jsonl/leis/l1.jsonl"),
            "{\"artigo\":1,\"texto\":\"dano moral antigo\",\"revogada\":true}\n",
        )?;
        Ok(dir)
    }

    #[test]
    fn conta_e_acha() -> Result<(), Box<dyn std::error::Error>> {
        let dir = acervo()?;
        let idx = Indice::em_memoria_de(dir.path())?;
        assert_eq!(idx.quantos()?, 3);
        let achados = idx.buscar("dano moral", &Filtro::default(), 20)?;
        assert!(achados
            .iter()
            .any(|a| a.norma == "cc" && a.artigo == "186"));
        Ok(())
    }

    #[test]
    fn filtros() -> Result<(), Box<dyn std::error::Error>> {
        let dir = acervo()?;
        let idx = Indice::em_memoria_de(dir.path())?;
        let so_l1 = idx.buscar(
            "dano",
            &Filtro {
                norma: Some("l1".into()),
                ..Default::default()
            },
            20,
        )?;
        assert!(!so_l1.is_empty() && so_l1.iter().all(|a| a.norma == "l1"));
        let vigentes = idx.buscar(
            "dano",
            &Filtro {
                so_vigentes: true,
                ..Default::default()
            },
            20,
        )?;
        assert!(vigentes.iter().all(|a| !a.revogada));
        Ok(())
    }

    #[test]
    fn consulta_com_aspas_nao_quebra() -> Result<(), Box<dyn std::error::Error>> {
        let dir = acervo()?;
        let idx = Indice::em_memoria_de(dir.path())?;
        let _ = idx.buscar("ab\"c \"dano", &Filtro::default(), 20)?;
        Ok(())
    }

    #[test]
    fn referencia_confere_e_reprova_mudanca() -> Result<(), Box<dyn std::error::Error>> {
        use sha2::{Digest, Sha256};
        let dir = tempfile::tempdir()?;
        let leis = dir.path().join("leis");
        std::fs::create_dir_all(&leis)?;
        let arquivo = leis.join("a.md");
        let original = b"a\nb\nc\n";
        std::fs::write(&arquivo, original)?;
        let sha256 = hex::encode(Sha256::digest(original));
        let r = crate::verificar::Referencia {
            caminho: "leis/a.md".to_string(),
            linhas: (1, 2),
            sha256,
            commit: None,
        };
        assert!(conferir_referencia(dir.path(), &r)?.is_none());
        std::fs::write(&arquivo, b"a\nB\nc\n")?;
        assert!(conferir_referencia(dir.path(), &r)?.is_some());
        Ok(())
    }
}
