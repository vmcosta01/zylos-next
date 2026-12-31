//! Os lugares onde o zylos procura hoje, na forma que o medidor entende.
//!
//! Fica de fora a busca de conversas: ela mora no gateway e só atende a pessoa, não o bot.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::json;
use zylos_ferramentas::documentos::COLECAO_PADRAO;
use zylos_ferramentas::{Contexto, Ferramenta};
use zylos_rag::{Embeddings, Indice};

use crate::base::{Fonte, TipoFonte};
use crate::nota::{Achado, Buscador};

/// O bot dono das lembranças da prova.
pub const BOT: &str = "assistente";

/// Fontes numa coleção só do índice de documentos, sem separar cliente.
pub struct NoIndice(Arc<Indice>);

impl NoIndice {
    /// Todas as fontes juntas: a linha de base que o cérebro precisa vencer.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub async fn tudo(emb: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Result<Self, String> {
        Self::com(emb, fontes.iter()).await
    }

    /// Só os documentos entregues, que é o que `documentos.buscar` alcança.
    pub async fn documentos(emb: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Result<Self, String> {
        let documentos = fontes.iter().filter(|f| f.tipo == TipoFonte::Documento);
        Self::com(emb, documentos).await
    }

    async fn com(
        emb: Arc<dyn Embeddings>,
        fontes: impl Iterator<Item = &Fonte>,
    ) -> Result<Self, String> {
        let indice = Indice::em_memoria(emb)?;
        for f in fontes {
            indice
                .adicionar(COLECAO_PADRAO, &f.id, "prova", &f.corpo)
                .await?;
        }
        Ok(Self(Arc::new(indice)))
    }

    /// As ferramentas `documentos.*` sobre este índice.
    pub fn ferramentas(&self) -> Vec<Arc<dyn Ferramenta>> {
        zylos_ferramentas::documentos::ferramentas(self.0.clone())
    }
}

#[async_trait]
impl Buscador for NoIndice {
    async fn buscar(&self, pergunta: &str, _: &str, k: usize) -> Result<Vec<Achado>, String> {
        let achados = self.0.buscar(COLECAO_PADRAO, pergunta, k).await?;
        Ok(achados
            .into_iter()
            .map(|a| Achado {
                fonte: a.documento,
                texto: a.texto,
            })
            .collect())
    }
}

/// `memoria.buscar`: as lembranças de um bot, uma frase por lembrança.
pub struct Memoria {
    ferramentas: Vec<Arc<dyn Ferramenta>>,
    fonte_de: HashMap<String, String>,
    _pasta: tempfile::TempDir,
}

impl Memoria {
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub async fn nova(emb: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Result<Self, String> {
        let pasta = tempfile::tempdir().map_err(|e| e.to_string())?;
        let mut memoria = Self {
            ferramentas: zylos_ferramentas::memoria::do_arquivo_com(pasta.path(), Some(emb), None)?,
            fonte_de: HashMap::new(),
            _pasta: pasta,
        };
        for f in fontes.iter().filter(|f| f.tipo == TipoFonte::Lembranca) {
            for frase in f.corpo.split_inclusive(". ").flat_map(str::lines) {
                let frase = frase.trim();
                if frase.is_empty() {
                    continue;
                }
                let dados = memoria
                    .chamar(
                        "memoria.lembrar",
                        json!({ "texto": frase, "origem": "pessoa" }),
                    )
                    .await?;
                let id = dados["id"].as_str().ok_or("lembrança guardada sem id")?;
                memoria.fonte_de.insert(id.to_string(), f.id.clone());
            }
        }
        Ok(memoria)
    }

    /// As ferramentas `memoria.*` sobre estas lembranças. Só o bot [`BOT`] as enxerga.
    pub fn ferramentas(&self) -> Vec<Arc<dyn Ferramenta>> {
        self.ferramentas.clone()
    }

    /// Troca os ids de lembrança citados em `texto` pelo id da fonte. Os ids mudam a cada
    /// montagem; os das fontes, não.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn com_fontes(&self, texto: &str) -> String {
        self.fonte_de
            .iter()
            .fold(texto.to_string(), |t, (id, fonte)| t.replace(id, fonte))
    }

    async fn chamar(
        &self,
        nome: &str,
        argumentos: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let ferramenta = self
            .ferramentas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .ok_or_else(|| format!("sem a ferramenta {nome}"))?;
        let ctx = Contexto {
            bot: Some(BOT.into()),
            ..Default::default()
        };
        let saida = ferramenta
            .executar(argumentos, &ctx)
            .await
            .map_err(|e| format!("{nome}: {e}"))?;
        Ok(saida.dados.unwrap_or_default())
    }
}

#[async_trait]
impl Buscador for Memoria {
    async fn buscar(&self, pergunta: &str, _: &str, k: usize) -> Result<Vec<Achado>, String> {
        let dados = self
            .chamar(
                "memoria.buscar",
                json!({ "consulta": pergunta, "limite": k }),
            )
            .await?;
        dados["itens"]
            .as_array()
            .ok_or("memoria.buscar não devolveu itens")?
            .iter()
            .map(|item| {
                let fonte = item["id"].as_str().and_then(|id| self.fonte_de.get(id));
                let (Some(fonte), Some(texto)) = (fonte, item["texto"].as_str()) else {
                    return Err(format!("lembrança fora da prova: {item}"));
                };
                Ok(Achado {
                    fonte: fonte.clone(),
                    texto: texto.to_string(),
                })
            })
            .collect()
    }
}
