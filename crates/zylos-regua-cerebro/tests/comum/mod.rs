//! Os lugares onde o zylos procura hoje, na forma que o medidor entende.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::json;
use zylos_ferramentas::{Contexto, Ferramenta};
use zylos_rag::{Embeddings, Indice};
use zylos_regua_cerebro::base::{Fonte, TipoFonte};
use zylos_regua_cerebro::nota::{Achado, Buscador};

/// Tudo numa coleção só, sem separar cliente: a linha de base que o cérebro precisa vencer.
pub struct Crua(Indice);

impl Crua {
    pub async fn nova(emb: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Self {
        Self(indexar(emb, fontes, |_| true).await)
    }
}

#[async_trait]
impl Buscador for Crua {
    async fn buscar(&self, pergunta: &str, _cliente: &str, k: usize) -> Vec<Achado> {
        no_indice(&self.0, pergunta, k).await
    }
}

/// `documentos.buscar`: só os documentos entregues.
pub struct Documentos(Indice);

impl Documentos {
    pub async fn novo(emb: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Self {
        Self(indexar(emb, fontes, |f| f.tipo == TipoFonte::Documento).await)
    }
}

#[async_trait]
impl Buscador for Documentos {
    async fn buscar(&self, pergunta: &str, _cliente: &str, k: usize) -> Vec<Achado> {
        no_indice(&self.0, pergunta, k).await
    }
}

async fn indexar(
    emb: Arc<dyn Embeddings>,
    fontes: &[Fonte],
    entra: impl Fn(&Fonte) -> bool,
) -> Indice {
    let indice = Indice::em_memoria(emb).unwrap();
    for f in fontes.iter().filter(|f| entra(f)) {
        indice
            .adicionar("tudo", &f.id, "prova", &f.corpo)
            .await
            .unwrap();
    }
    indice
}

async fn no_indice(indice: &Indice, pergunta: &str, k: usize) -> Vec<Achado> {
    indice
        .buscar("tudo", pergunta, k)
        .await
        .unwrap()
        .into_iter()
        .map(|a| Achado {
            fonte: a.documento,
            texto: a.texto,
        })
        .collect()
}

/// `memoria.buscar`: as lembranças de um bot, uma frase por lembrança.
pub struct Memoria {
    buscar: Arc<dyn Ferramenta>,
    ctx: Contexto,
    fonte_de: HashMap<String, String>,
    _pasta: tempfile::TempDir,
}

impl Memoria {
    pub async fn nova(fontes: &[Fonte]) -> Self {
        let pasta = tempfile::tempdir().unwrap();
        let ferramentas = zylos_ferramentas::memoria::do_arquivo(pasta.path()).unwrap();
        let achar = |nome: &str| {
            ferramentas
                .iter()
                .find(|f| f.perfil().nome == nome)
                .unwrap()
                .clone()
        };
        let (lembrar, buscar) = (achar("memoria.lembrar"), achar("memoria.buscar"));
        let ctx = Contexto {
            bot: Some("assistente".into()),
            ..Default::default()
        };
        let mut fonte_de = HashMap::new();
        for f in fontes.iter().filter(|f| f.tipo == TipoFonte::Lembranca) {
            for frase in f.corpo.split_inclusive(". ").flat_map(str::lines) {
                let frase = frase.trim();
                if frase.is_empty() {
                    continue;
                }
                let saida = lembrar
                    .executar(json!({ "texto": frase, "origem": "pessoa" }), &ctx)
                    .await
                    .unwrap();
                if let Some(id) = saida.dados.as_ref().and_then(|d| d["id"].as_str()) {
                    fonte_de.insert(id.to_string(), f.id.clone());
                }
            }
        }
        Self {
            buscar,
            ctx,
            fonte_de,
            _pasta: pasta,
        }
    }
}

#[async_trait]
impl Buscador for Memoria {
    async fn buscar(&self, pergunta: &str, _cliente: &str, k: usize) -> Vec<Achado> {
        let saida = self
            .buscar
            .executar(json!({ "consulta": pergunta, "limite": k }), &self.ctx)
            .await
            .unwrap();
        let dados = saida.dados.unwrap_or_default();
        dados["itens"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                Some(Achado {
                    fonte: self.fonte_de.get(i["id"].as_str()?)?.clone(),
                    texto: i["texto"].as_str()?.to_string(),
                })
            })
            .collect()
    }
}
