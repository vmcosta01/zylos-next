//! O índice: coleções de documentos em pedaços, com vetores, num arquivo SQLite.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{bm25, cosseno, palavras, pedacos, rrf, Embeddings};

/// Tamanho e sobreposição dos pedaços, em caracteres.
pub const TAMANHO: usize = 900;
pub const SOBREPOSICAO: usize = 150;
/// Quantos candidatos cada lista (texto e vetor) leva para a fusão.
const CANDIDATOS: usize = 50;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Colecao {
    pub nome: String,
    pub modelo: String,
    pub documentos: usize,
    pub pedacos: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocumentoInfo {
    pub nome: String,
    pub origem: String,
    pub pedacos: usize,
    pub criado_em: String,
    /// `false` quando o texto era igual ao já indexado (nada mudou).
    pub novo: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achado {
    pub documento: String,
    pub origem: String,
    pub secao: String,
    pub posicao: usize,
    pub texto: String,
    /// Nota da fusão (maior = melhor).
    pub nota: f64,
    /// Posição na lista por palavras (BM25), começando em 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub por_palavras: Option<usize>,
    /// Posição na lista por significado (vetor), começando em 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub por_significado: Option<usize>,
}

pub struct Indice {
    db: Mutex<Connection>,
    emb: Arc<dyn Embeddings>,
}

fn erro(e: impl std::fmt::Display) -> String {
    format!("índice: {e}")
}

fn para_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn de_bytes(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn nome_ok(s: &str) -> Result<(), String> {
    let ok = !s.trim().is_empty() && s.len() <= 200 && !s.chars().any(char::is_control);
    if ok {
        Ok(())
    } else {
        Err("nome vazio, longo demais ou com caracteres de controle".into())
    }
}

impl Indice {
    fn com(db: Connection, emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;
             CREATE TABLE IF NOT EXISTS colecoes (nome TEXT PRIMARY KEY, modelo TEXT NOT NULL, criada_em TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS documentos (
                id INTEGER PRIMARY KEY, colecao TEXT NOT NULL, nome TEXT NOT NULL, origem TEXT NOT NULL,
                sha TEXT NOT NULL, criado_em TEXT NOT NULL, UNIQUE(colecao, nome));
             CREATE TABLE IF NOT EXISTS pedacos (
                id INTEGER PRIMARY KEY, documento INTEGER NOT NULL, colecao TEXT NOT NULL,
                posicao INTEGER NOT NULL, secao TEXT NOT NULL, texto TEXT NOT NULL, vetor BLOB NOT NULL);
             CREATE INDEX IF NOT EXISTS pedacos_colecao ON pedacos(colecao);",
        )
        .map_err(erro)?;
        Ok(Indice {
            db: Mutex::new(db),
            emb,
        })
    }

    pub fn abrir(caminho: &Path, emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        if let Some(d) = caminho.parent() {
            std::fs::create_dir_all(d).map_err(erro)?;
        }
        Self::com(Connection::open(caminho).map_err(erro)?, emb)
    }

    pub fn em_memoria(emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        Self::com(Connection::open_in_memory().map_err(erro)?, emb)
    }

    pub fn modelo(&self) -> String {
        self.emb.nome()
    }

    fn db(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Confere (ou registra) o modelo da coleção.
    fn conferir_colecao(&self, colecao: &str) -> Result<(), String> {
        nome_ok(colecao)?;
        let db = self.db();
        let m: Option<String> = db
            .query_row(
                "SELECT modelo FROM colecoes WHERE nome = ?1",
                [colecao],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)?;
        match m {
            Some(m) if m != self.emb.nome() => Err(format!(
                "a coleção {colecao} foi indexada com o modelo {m}, e o gateway usa {}; reindexe a coleção",
                self.emb.nome()
            )),
            Some(_) => Ok(()),
            None => {
                db.execute(
                    "INSERT INTO colecoes (nome, modelo, criada_em) VALUES (?1, ?2, ?3)",
                    params![colecao, self.emb.nome(), crate::agora()],
                )
                .map_err(erro)?;
                Ok(())
            }
        }
    }

    /// Indexa (ou atualiza) o documento `nome` da coleção. Texto igual ao já indexado
    /// não gasta embeddings.
    pub async fn adicionar(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
    ) -> Result<DocumentoInfo, String> {
        self.adicionar_com(colecao, nome, origem, texto, true).await
    }

    /// Como [`Indice::adicionar`], mas o vetor sai só do texto, sem o nome do documento na
    /// frente. Para quando o nome é um id sem significado (a memória usa o id do nó): um id
    /// aleatório no vetor é ruído e muda o resultado da busca de uma vez para outra.
    pub async fn adicionar_sem_titulo(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
    ) -> Result<DocumentoInfo, String> {
        self.adicionar_com(colecao, nome, origem, texto, false)
            .await
    }

    async fn adicionar_com(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
        com_titulo: bool,
    ) -> Result<DocumentoInfo, String> {
        nome_ok(nome)?;
        self.conferir_colecao(colecao)?;
        let sha = format!("{:x}", Sha256::digest(texto.as_bytes()));
        let existente: Option<(String, String, String)> = self
            .db()
            .query_row(
                "SELECT sha, origem, criado_em FROM documentos WHERE colecao = ?1 AND nome = ?2",
                params![colecao, nome],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(erro)?;
        if let Some((s, o, c)) = &existente {
            if *s == sha {
                let n = self.contar_pedacos(colecao, nome)?;
                return Ok(DocumentoInfo {
                    nome: nome.into(),
                    origem: o.clone(),
                    pedacos: n,
                    criado_em: c.clone(),
                    novo: false,
                });
            }
        }
        let ps = pedacos(texto, TAMANHO, SOBREPOSICAO);
        let entradas: Vec<String> = ps
            .iter()
            .map(|p| {
                if !com_titulo {
                    p.texto.clone()
                } else if p.secao.is_empty() || p.texto.starts_with('#') {
                    format!("{nome}\n{}", p.texto)
                } else {
                    format!("{nome} — {}\n{}", p.secao, p.texto)
                }
            })
            .collect();
        let vetores = if entradas.is_empty() {
            vec![]
        } else {
            self.emb.vetores(&entradas).await?
        };
        let agora = crate::agora();
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        tx.execute(
            "DELETE FROM pedacos WHERE documento IN (SELECT id FROM documentos WHERE colecao = ?1 AND nome = ?2)",
            params![colecao, nome],
        )
        .map_err(erro)?;
        tx.execute(
            "DELETE FROM documentos WHERE colecao = ?1 AND nome = ?2",
            params![colecao, nome],
        )
        .map_err(erro)?;
        tx.execute(
            "INSERT INTO documentos (colecao, nome, origem, sha, criado_em) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![colecao, nome, origem, sha, agora],
        )
        .map_err(erro)?;
        let doc = tx.last_insert_rowid();
        for (p, v) in ps.iter().zip(&vetores) {
            tx.execute(
                "INSERT INTO pedacos (documento, colecao, posicao, secao, texto, vetor) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![doc, colecao, p.posicao as i64, p.secao, p.texto, para_bytes(v)],
            )
            .map_err(erro)?;
        }
        tx.commit().map_err(erro)?;
        Ok(DocumentoInfo {
            nome: nome.into(),
            origem: origem.into(),
            pedacos: ps.len(),
            criado_em: agora,
            novo: true,
        })
    }

    fn contar_pedacos(&self, colecao: &str, nome: &str) -> Result<usize, String> {
        self.db()
            .query_row(
                "SELECT COUNT(*) FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE d.colecao = ?1 AND d.nome = ?2",
                params![colecao, nome],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n as usize)
            .map_err(erro)
    }

    pub fn remover(&self, colecao: &str, nome: &str) -> Result<bool, String> {
        let db = self.db();
        db.execute(
            "DELETE FROM pedacos WHERE documento IN (SELECT id FROM documentos WHERE colecao = ?1 AND nome = ?2)",
            params![colecao, nome],
        )
        .map_err(erro)?;
        let n = db
            .execute(
                "DELETE FROM documentos WHERE colecao = ?1 AND nome = ?2",
                params![colecao, nome],
            )
            .map_err(erro)?;
        Ok(n > 0)
    }

    pub fn apagar_colecao(&self, colecao: &str) -> Result<bool, String> {
        let db = self.db();
        db.execute("DELETE FROM pedacos WHERE colecao = ?1", [colecao])
            .map_err(erro)?;
        db.execute("DELETE FROM documentos WHERE colecao = ?1", [colecao])
            .map_err(erro)?;
        let n = db
            .execute("DELETE FROM colecoes WHERE nome = ?1", [colecao])
            .map_err(erro)?;
        Ok(n > 0)
    }

    pub fn colecoes(&self) -> Result<Vec<Colecao>, String> {
        let db = self.db();
        let mut st = db
            .prepare(
                "SELECT c.nome, c.modelo,
                    (SELECT COUNT(*) FROM documentos d WHERE d.colecao = c.nome),
                    (SELECT COUNT(*) FROM pedacos p WHERE p.colecao = c.nome)
                 FROM colecoes c ORDER BY c.nome",
            )
            .map_err(erro)?;
        let v = st
            .query_map([], |r| {
                Ok(Colecao {
                    nome: r.get(0)?,
                    modelo: r.get(1)?,
                    documentos: r.get::<_, i64>(2)? as usize,
                    pedacos: r.get::<_, i64>(3)? as usize,
                })
            })
            .map_err(erro)?
            .filter_map(Result::ok)
            .collect();
        Ok(v)
    }

    pub fn documentos(&self, colecao: &str) -> Result<Vec<DocumentoInfo>, String> {
        let db = self.db();
        let mut st = db
            .prepare(
                "SELECT d.nome, d.origem, d.criado_em, (SELECT COUNT(*) FROM pedacos p WHERE p.documento = d.id)
                 FROM documentos d WHERE d.colecao = ?1 ORDER BY d.nome",
            )
            .map_err(erro)?;
        let v = st
            .query_map([colecao], |r| {
                Ok(DocumentoInfo {
                    nome: r.get(0)?,
                    origem: r.get(1)?,
                    criado_em: r.get(2)?,
                    pedacos: r.get::<_, i64>(3)? as usize,
                    novo: false,
                })
            })
            .map_err(erro)?
            .filter_map(Result::ok)
            .collect();
        Ok(v)
    }

    /// Recalcula os vetores da coleção com o modelo atual.
    pub async fn reindexar(&self, colecao: &str) -> Result<usize, String> {
        let itens: Vec<(i64, String)> = {
            let db = self.db();
            let mut st = db
                .prepare(
                    "SELECT p.id, d.nome || CASE WHEN p.secao = '' THEN '' ELSE ' — ' || p.secao END || char(10) || p.texto
                     FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE p.colecao = ?1",
                )
                .map_err(erro)?;
            let v = st
                .query_map([colecao], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(erro)?
                .filter_map(Result::ok)
                .collect();
            v
        };
        let textos: Vec<String> = itens.iter().map(|x| x.1.clone()).collect();
        let vetores = if textos.is_empty() {
            vec![]
        } else {
            self.emb.vetores(&textos).await?
        };
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        for ((id, _), v) in itens.iter().zip(&vetores) {
            tx.execute(
                "UPDATE pedacos SET vetor = ?1 WHERE id = ?2",
                params![para_bytes(v), id],
            )
            .map_err(erro)?;
        }
        tx.execute(
            "INSERT INTO colecoes (nome, modelo, criada_em) VALUES (?1, ?2, ?3)
             ON CONFLICT(nome) DO UPDATE SET modelo = excluded.modelo",
            params![colecao, self.emb.nome(), crate::agora()],
        )
        .map_err(erro)?;
        tx.commit().map_err(erro)?;
        Ok(itens.len())
    }

    /// Busca híbrida: BM25 nas palavras e cosseno nos vetores, fundidos por RRF.
    pub async fn buscar(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        self.buscar_com_minimo(colecao, consulta, limite, 0.05)
            .await
    }

    /// Como [`Indice::buscar`], mas a lista por significado só leva pedaços com
    /// similaridade de pelo menos `minimo` (de 0 a 1).
    pub async fn buscar_com_minimo(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
        minimo: f32,
    ) -> Result<Vec<Achado>, String> {
        let limite = limite.clamp(1, 50);
        let modelo: Option<String> = self
            .db()
            .query_row(
                "SELECT modelo FROM colecoes WHERE nome = ?1",
                [colecao],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)?;
        let Some(modelo) = modelo else {
            return Ok(vec![]);
        };
        let usar_vetor = modelo == self.emb.nome();
        let q_vet = if usar_vetor && !consulta.trim().is_empty() {
            self.emb
                .vetores(&[consulta.to_string()])
                .await?
                .pop()
                .unwrap_or_default()
        } else {
            vec![]
        };
        type Linha = (String, String, String, usize, String, Vec<f32>);
        let linhas: Vec<Linha> = {
            let db = self.db();
            let mut st = db
                .prepare(
                    "SELECT d.nome, d.origem, p.secao, p.posicao, p.texto, p.vetor
                     FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE p.colecao = ?1",
                )
                .map_err(erro)?;
            let v = st
                .query_map([colecao], |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get::<_, i64>(3)? as usize,
                        r.get(4)?,
                        de_bytes(&r.get::<_, Vec<u8>>(5)?),
                    ))
                })
                .map_err(erro)?
                .filter_map(Result::ok)
                .collect();
            v
        };
        let q = palavras(consulta);
        let docs: Vec<Vec<String>> = linhas
            .iter()
            .map(|l| palavras(&format!("{} {} {}", l.0, l.2, l.4)))
            .collect();
        let notas = bm25(&docs, &q);
        let mut por_texto: Vec<usize> = (0..linhas.len()).filter(|&i| notas[i] > 0.0).collect();
        por_texto.sort_by(|a, b| notas[*b].total_cmp(&notas[*a]));
        por_texto.truncate(CANDIDATOS);
        let mut por_vetor: Vec<(usize, f32)> = if q_vet.is_empty() {
            vec![]
        } else {
            linhas
                .iter()
                .enumerate()
                .map(|(i, l)| (i, cosseno(&q_vet, &l.5)))
                .filter(|x| x.1 >= minimo)
                .collect()
        };
        por_vetor.sort_by(|a, b| b.1.total_cmp(&a.1));
        por_vetor.truncate(CANDIDATOS);
        let lista_vetor: Vec<usize> = por_vetor.iter().map(|x| x.0).collect();
        let fundidos = rrf(&[por_texto.clone(), lista_vetor.clone()], 60.0);
        Ok(fundidos
            .into_iter()
            .take(limite)
            .map(|(i, nota)| {
                let l = &linhas[i];
                Achado {
                    documento: l.0.clone(),
                    origem: l.1.clone(),
                    secao: l.2.clone(),
                    posicao: l.3,
                    texto: l.4.clone(),
                    nota,
                    por_palavras: por_texto.iter().position(|x| *x == i).map(|p| p + 1),
                    por_significado: lista_vetor.iter().position(|x| *x == i).map(|p| p + 1),
                }
            })
            .collect())
    }
}
