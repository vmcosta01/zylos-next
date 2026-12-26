//! `POST /api/v1/cerebro/importar-espacos`: as notas dos Espaços viram páginas do caderno (F89.3).
//!
//! Cada Espaço vira um caderno com o nome dele; as notas do Geral ficam soltas. Pode rodar
//! quantas vezes for: cada nota entra uma vez, e a que a pessoa apagou no caderno não volta. As
//! notas antigas continuam onde estavam.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::json;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Nova};
use zylos_cerebro::Erro;

use crate::caderno_api::{falhou, no_cerebro, sem_permissao, Cadernos};
use crate::identidade::Identidade;
use crate::memory_api::{notas_dos_espacos, MemoryHandle};
use crate::spaces_api::{SpacesStore, GENERAL_ID};

const LETRAS_DO_TITULO: usize = 60;

#[derive(Clone)]
pub struct Importacao {
    pub notas: MemoryHandle,
    pub espacos: SpacesStore,
    pub cadernos: Arc<Cadernos>,
}

pub fn rotas(importacao: Importacao) -> Router {
    Router::new()
        .route("/cerebro/importar-espacos", post(importar))
        .with_state(importacao)
}

/// O título da nota ou, se não tem, o começo da primeira linha com letra ou número.
fn titulo_para(titulo: &str, corpo: &str) -> String {
    std::iter::once(titulo)
        .chain(corpo.lines())
        .find(|l| l.contains(char::is_alphanumeric))
        .map(|l| l.trim_start_matches(['#', '-', '*', '>', ' ']))
        .unwrap_or("Nota")
        .chars()
        .take(LETRAS_DO_TITULO)
        .collect()
}

async fn importar(State(i): State<Importacao>, quem: Identidade) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let notas = match notas_dos_espacos(&i.notas, &quem.tenant).await {
        Ok(n) => n,
        Err(e) => return falhou(&e.to_string()),
    };
    let espacos = match i.espacos.list(&quem.tenant).await {
        Ok(e) => e,
        Err(e) => return falhou(&format!("{e:?}")),
    };
    let mut nomes: HashMap<String, String> = espacos.into_iter().map(|e| (e.id, e.name)).collect();
    nomes.insert(GENERAL_ID.to_string(), String::new());
    let trazidas = no_cerebro(&i.cadernos, &quem, move |c| {
        let mut trazidas = 0;
        for n in &notas {
            // Espaço apagado: sobra o código dele.
            let caderno = nomes.get(&n.space_id).unwrap_or(&n.space_id);
            let titulo = titulo_para(&n.title, &n.content);
            let entrou = c.importar(
                &n.key,
                &Nova {
                    autor: Autor::Pessoa,
                    tipo: Tipo::Nota,
                    cliente: None,
                    caderno,
                    titulo: &titulo,
                    corpo: &n.content,
                },
            );
            match entrou {
                Ok(entrou) => trazidas += usize::from(entrou),
                // Uma nota recusada não segura as outras.
                Err(Erro::Invalido(motivo)) => {
                    tracing::warn!(motivo, "nota de Espaço não importada")
                }
                Err(e) => return Err(e),
            }
        }
        Ok(trazidas)
    })
    .await;
    match trazidas {
        Ok(n) => Json(json!({ "trazidas": n })).into_response(),
        Err(r) => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulo_de_nota_sem_titulo() {
        assert_eq!(titulo_para("Obra", "x"), "Obra");
        assert_eq!(titulo_para("", "\n---\n## Comprar cal\nx"), "Comprar cal");
        assert_eq!(titulo_para("", "!!!"), "Nota");
        assert_eq!(titulo_para("", &"é".repeat(90)).chars().count(), 60);
    }

    #[tokio::test]
    async fn notas_do_espaco_viram_caderno_uma_vez_so() {
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;
        use zylos_memory_sync::{MemoryEntry, MemoryStore};

        let d = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(":memory:").await.unwrap();
        let banco = d.path().join("espacos.db");
        let espacos = SpacesStore::connect(&banco.to_string_lossy())
            .await
            .unwrap();
        for (ns, chave) in [
            ("space:geral", "a"),
            ("space:apagado", "b"),
            ("t:acme/space:geral", "de-outro-tenant"),
            ("execucoes", "memoria-de-bot"),
        ] {
            let nota = MemoryEntry::new(ns, chave, format!("texto {chave}"), "cockpit");
            store.upsert(&nota).await.unwrap();
        }
        let cadernos = Arc::new(Cadernos::novo(d.path().join("cerebro")));
        let app = rotas(Importacao {
            notas: Arc::new(crate::memory_api::MemoryHandleInner { store }),
            espacos,
            cadernos: cadernos.clone(),
        })
        .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        for esperado in [2, 0] {
            let pedido = Request::post("/cerebro/importar-espacos");
            let r = app
                .clone()
                .oneshot(pedido.body(Body::empty()).unwrap())
                .await
                .unwrap();
            let corpo = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            let corpo: serde_json::Value = serde_json::from_slice(&corpo).unwrap();
            assert_eq!(corpo, json!({ "trazidas": esperado }));
        }
        let local = cadernos.do_tenant(zylos_agente::TENANT_LOCAL).unwrap();
        let mut arquivos: Vec<String> = local
            .listar(None)
            .unwrap()
            .into_iter()
            .map(|p| p.arquivo)
            .collect();
        arquivos.sort();
        assert_eq!(arquivos, ["geral/apagado/texto b.md", "geral/texto a.md"]);
    }
}
