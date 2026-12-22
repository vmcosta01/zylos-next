//! Memória de longo prazo entre threads (o `Store` do LangGraph): itens por espaço de nomes
//! (`["usuario", "ana", "preferencias"]`), com busca. O gateway liga um armazém sobre o
//! índice do F22 (embeddings); aqui fica o da memória, com busca por palavras.

use std::collections::BTreeMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemArmazem {
    pub espaco: Vec<String>,
    pub chave: String,
    pub valor: Value,
    pub atualizado_em: DateTime<Utc>,
    /// Nota da busca (0 a 1); 0 fora de uma busca.
    #[serde(default)]
    pub nota: f64,
}

#[async_trait]
pub trait Armazem: Send + Sync {
    async fn guardar(&self, espaco: &[String], chave: &str, valor: Value) -> Result<(), String>;
    async fn obter(&self, espaco: &[String], chave: &str) -> Result<Option<ItemArmazem>, String>;
    async fn apagar(&self, espaco: &[String], chave: &str) -> Result<bool, String>;
    /// Itens do espaço (e dos espaços abaixo dele), os mais parecidos com `consulta` primeiro;
    /// sem consulta, os mais recentes.
    async fn buscar(
        &self,
        espaco: &[String],
        consulta: Option<&str>,
        limite: usize,
    ) -> Result<Vec<ItemArmazem>, String>;
}

fn palavras(t: &str) -> Vec<String> {
    t.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 2)
        .map(str::to_string)
        .collect()
}

/// Quanto do texto cobre as palavras da consulta (0 a 1).
pub fn nota_palavras(consulta: &str, texto: &str) -> f64 {
    let q = palavras(consulta);
    if q.is_empty() {
        return 0.0;
    }
    let t = palavras(texto);
    q.iter().filter(|p| t.contains(p)).count() as f64 / q.len() as f64
}

#[derive(Default)]
pub struct ArmazemNaMemoria(Mutex<BTreeMap<(Vec<String>, String), ItemArmazem>>);

#[async_trait]
impl Armazem for ArmazemNaMemoria {
    async fn guardar(&self, espaco: &[String], chave: &str, valor: Value) -> Result<(), String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(
            (espaco.to_vec(), chave.to_string()),
            ItemArmazem {
                espaco: espaco.to_vec(),
                chave: chave.to_string(),
                valor,
                atualizado_em: Utc::now(),
                nota: 0.0,
            },
        );
        Ok(())
    }

    async fn obter(&self, espaco: &[String], chave: &str) -> Result<Option<ItemArmazem>, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&(espaco.to_vec(), chave.to_string()))
            .cloned())
    }

    async fn apagar(&self, espaco: &[String], chave: &str) -> Result<bool, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&(espaco.to_vec(), chave.to_string()))
            .is_some())
    }

    async fn buscar(
        &self,
        espaco: &[String],
        consulta: Option<&str>,
        limite: usize,
    ) -> Result<Vec<ItemArmazem>, String> {
        let m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut v: Vec<ItemArmazem> = m
            .values()
            .filter(|i| i.espaco.starts_with(espaco))
            .cloned()
            .map(|mut i| {
                if let Some(q) = consulta {
                    i.nota = nota_palavras(q, &format!("{} {}", i.chave, i.valor));
                }
                i
            })
            .filter(|i| consulta.is_none() || i.nota > 0.0)
            .collect();
        v.sort_by(|a, b| {
            b.nota
                .total_cmp(&a.nota)
                .then_with(|| b.atualizado_em.cmp(&a.atualizado_em))
        });
        v.truncate(limite);
        Ok(v)
    }
}

/// Cosseno de dois vetores.
fn cosseno(a: &[f32], b: &[f32]) -> f64 {
    let (mut p, mut na, mut nb) = (0f64, 0f64, 0f64);
    for (x, y) in a.iter().zip(b) {
        p += (*x as f64) * (*y as f64);
        na += (*x as f64).powi(2);
        nb += (*y as f64).powi(2);
    }
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        p / (na.sqrt() * nb.sqrt())
    }
}

#[derive(Serialize, Deserialize)]
struct Guardado {
    item: ItemArmazem,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    vetor: Vec<f32>,
}

/// Armazém num arquivo JSON, com busca pelos embeddings do F22 (metade significado, metade
/// palavras). Com embeddings por hashing, que não medem significado, só as palavras.
pub struct ArmazemEmPasta {
    arquivo: std::path::PathBuf,
    itens: tokio::sync::Mutex<BTreeMap<(Vec<String>, String), Guardado>>,
    emb: Option<std::sync::Arc<dyn zylos_rag::Embeddings>>,
}

impl ArmazemEmPasta {
    pub fn novo(
        arquivo: impl Into<std::path::PathBuf>,
        emb: Option<std::sync::Arc<dyn zylos_rag::Embeddings>>,
    ) -> Result<Self, String> {
        let arquivo = arquivo.into();
        let lidos: Vec<Guardado> = match std::fs::read(&arquivo) {
            Ok(b) => {
                serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", arquivo.display()))?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.to_string()),
        };
        let emb = emb.filter(|e| !e.nome().starts_with("hash"));
        Ok(ArmazemEmPasta {
            arquivo,
            itens: tokio::sync::Mutex::new(
                lidos
                    .into_iter()
                    .map(|g| ((g.item.espaco.clone(), g.item.chave.clone()), g))
                    .collect(),
            ),
            emb,
        })
    }

    fn gravar(&self, m: &BTreeMap<(Vec<String>, String), Guardado>) -> Result<(), String> {
        if let Some(p) = self.arquivo.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let v: Vec<&Guardado> = m.values().collect();
        let tmp = self.arquivo.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(&v).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.arquivo).map_err(|e| e.to_string())
    }

    fn texto(chave: &str, valor: &Value) -> String {
        match valor {
            Value::String(s) => format!("{chave}: {s}"),
            outro => format!("{chave}: {outro}"),
        }
    }
}

#[async_trait]
impl Armazem for ArmazemEmPasta {
    async fn guardar(&self, espaco: &[String], chave: &str, valor: Value) -> Result<(), String> {
        let vetor = match &self.emb {
            Some(e) => e
                .vetores(&[Self::texto(chave, &valor)])
                .await?
                .pop()
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let mut m = self.itens.lock().await;
        m.insert(
            (espaco.to_vec(), chave.to_string()),
            Guardado {
                item: ItemArmazem {
                    espaco: espaco.to_vec(),
                    chave: chave.to_string(),
                    valor,
                    atualizado_em: Utc::now(),
                    nota: 0.0,
                },
                vetor,
            },
        );
        self.gravar(&m)
    }

    async fn obter(&self, espaco: &[String], chave: &str) -> Result<Option<ItemArmazem>, String> {
        Ok(self
            .itens
            .lock()
            .await
            .get(&(espaco.to_vec(), chave.to_string()))
            .map(|g| g.item.clone()))
    }

    async fn apagar(&self, espaco: &[String], chave: &str) -> Result<bool, String> {
        let mut m = self.itens.lock().await;
        let saiu = m.remove(&(espaco.to_vec(), chave.to_string())).is_some();
        if saiu {
            self.gravar(&m)?;
        }
        Ok(saiu)
    }

    async fn buscar(
        &self,
        espaco: &[String],
        consulta: Option<&str>,
        limite: usize,
    ) -> Result<Vec<ItemArmazem>, String> {
        let q = match (consulta, &self.emb) {
            (Some(c), Some(e)) => Some((
                e.vetores_consulta(&[c.to_string()])
                    .await?
                    .pop()
                    .unwrap_or_default(),
                e.limiar() as f64,
            )),
            _ => None,
        };
        let m = self.itens.lock().await;
        let mut v: Vec<ItemArmazem> = m
            .values()
            .filter(|g| g.item.espaco.starts_with(espaco))
            .map(|g| {
                let mut i = g.item.clone();
                if let Some(c) = consulta {
                    let p = nota_palavras(c, &Self::texto(&i.chave, &i.valor));
                    i.nota = match &q {
                        Some((vq, l)) if !g.vetor.is_empty() => {
                            let s =
                                ((cosseno(vq, &g.vetor) - l) / (1.0 - l).max(1e-6)).clamp(0.0, 1.0);
                            0.5 * s + 0.5 * p
                        }
                        _ => p,
                    };
                }
                i
            })
            .filter(|i| consulta.is_none() || i.nota > 0.0)
            .collect();
        v.sort_by(|a, b| {
            b.nota
                .total_cmp(&a.nota)
                .then_with(|| b.atualizado_em.cmp(&a.atualizado_em))
        });
        v.truncate(limite);
        Ok(v)
    }
}
