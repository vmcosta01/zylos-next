//! A busca única (F89.4) sobre a base da prova, com um lugar por tipo de fonte, e o
//! `cerebro.buscar` que a entrega a um bot com as marcas da F89.5.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_cerebro::busca::{self, Lugar};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_rag::{Embeddings, Indice};

use crate::base::Fonte;
use crate::nota::{Achado, Buscador};

struct UmTipo {
    indice: Arc<Indice>,
    /// Fonte e o dia dela.
    datas: Arc<HashMap<String, String>>,
    nome: String,
}

fn colecao(cliente: &str, tipo: &str) -> String {
    format!("{cliente}/{tipo}")
}

#[async_trait]
impl Lugar for UmTipo {
    fn nome(&self) -> &str {
        &self.nome
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<busca::Achado>, String> {
        let de = colecao(cliente.unwrap_or_default(), &self.nome);
        let achados = self.indice.buscar(&de, pergunta, limite).await?;
        Ok(achados
            .into_iter()
            .map(|a| busca::Achado {
                lugar: self.nome.clone(),
                titulo: String::new(),
                data: self.datas.get(&a.documento).cloned(),
                id: a.documento,
                trecho: a.texto,
                importante: false,
                troca: None,
            })
            .collect())
    }
}

/// Os lugares da base; com um só, mede aquele lugar sozinho.
pub struct Unica(pub Vec<Arc<dyn Lugar>>);

impl Unica {
    // peça solta: usada pelo exemplo `segundo_cerebro` e pelo teste da busca única
    pub async fn nova(embeddings: Arc<dyn Embeddings>, fontes: &[Fonte]) -> Result<Self, String> {
        let indice = Arc::new(Indice::em_memoria(embeddings)?);
        let datas = Arc::new(
            fontes
                .iter()
                .map(|f| (f.id.clone(), f.data.clone()))
                .collect::<HashMap<_, _>>(),
        );
        let mut lugares: Vec<Arc<dyn Lugar>> = Vec::new();
        for f in fontes {
            let nome = format!("{:?}", f.tipo).to_lowercase();
            indice
                .adicionar(&colecao(&f.cliente, &nome), &f.id, "prova", &f.corpo)
                .await?;
            if !lugares.iter().any(|l| l.nome() == nome) {
                lugares.push(Arc::new(UmTipo {
                    indice: indice.clone(),
                    datas: datas.clone(),
                    nome,
                }));
            }
        }
        Ok(Self(lugares))
    }
}

#[async_trait]
impl Buscador for Unica {
    async fn buscar(&self, pergunta: &str, cliente: &str, k: usize) -> Result<Vec<Achado>, String> {
        let r = busca::buscar(&self.0, pergunta, Some(cliente), k).await;
        if !r.sem_resposta.is_empty() {
            return Err(format!("sem resposta de {:?}", r.sem_resposta));
        }
        Ok(r.achados
            .into_iter()
            .map(|a| Achado {
                fonte: a.id,
                texto: a.trecho,
            })
            .collect())
    }
}

/// `cerebro.buscar` para um bot que atende `cliente`.
pub struct Ferramental {
    perfil: Perfil,
    unica: Arc<Unica>,
    cliente: String,
}

impl Ferramental {
    pub fn novo(unica: Arc<Unica>, cliente: &str) -> Self {
        let perfil = Perfil::novo(
            "cerebro.buscar",
            busca::DESCRICAO,
            json!({
                "type": "object",
                "properties": {
                    "pergunta": {"type": "string", "minLength": 1},
                    "cliente": {"type": "string"},
                    "limite": {"type": "integer", "minimum": 1, "maximum": 20}
                },
                "required": ["pergunta"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        );
        Self {
            perfil,
            unica,
            cliente: cliente.into(),
        }
    }
}

#[async_trait]
impl Ferramenta for Ferramental {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pergunta = a["pergunta"].as_str().unwrap_or_default();
        let limite = a["limite"].as_u64().unwrap_or(8) as usize;
        let mut r = busca::buscar(&self.unica.0, pergunta, Some(&self.cliente), limite).await;
        // O título é o id da fonte, para a prova saber qual foi citada. Só depois da busca: as
        // palavras do id não contam na nota.
        for a in &mut r.achados {
            a.titulo.clone_from(&a.id);
        }
        Ok(Saida::texto(r.em_texto(pergunta, None)).com_dados(r.dados(None)))
    }
}
