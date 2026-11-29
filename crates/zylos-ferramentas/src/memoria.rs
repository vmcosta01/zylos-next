//! Memória de longo prazo do bot: `memoria.lembrar`, `memoria.buscar` e `memoria.esquecer`.
//!
//! Cada bot tem a sua (escopo `Agent` do `zylos-memory-system`, dono = nome do bot). A busca é
//! por palavras (sem acento e sem diferença de maiúsculas), ordenada por quantas palavras da
//! consulta aparecem e, no empate, pela mais recente. A busca por significado vem com os
//! embeddings (fase F10).

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_memory_system::{ContextGraph, ContextNode, ContextQuery, MemoryScope, NodeId};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_TEXTO: usize = 4000;

fn dono(ctx: &Contexto) -> String {
    ctx.bot.clone().unwrap_or_else(|| "geral".to_string())
}

/// Minúsculas e sem acento, para comparar palavras.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

fn palavras(s: &str) -> Vec<String> {
    let mut v: Vec<String> = normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 2)
        .map(str::to_string)
        .collect();
    v.sort();
    v.dedup();
    v
}

fn texto_de(n: &ContextNode) -> &str {
    n.content.get("texto").and_then(Value::as_str).unwrap_or("")
}

fn falha(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("memória: {e}"))
}

struct Lembrar {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
}

#[async_trait]
impl Ferramenta for Lembrar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = a["texto"].as_str().unwrap_or_default().trim().to_string();
        let etiquetas: Vec<String> = a
            .get("etiquetas")
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .filter_map(Value::as_str)
                    .map(|s| normalizar(s.trim()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let dono = dono(ctx);
        // Mesmo texto já guardado: não duplica.
        let existentes = self
            .grafo
            .query(ContextQuery {
                scope: Some(MemoryScope::Agent),
                owner_id: Some(dono.clone()),
                ..Default::default()
            })
            .await
            .map_err(falha)?;
        if let Some(n) = existentes.iter().find(|n| texto_de(n) == texto) {
            return Ok(Saida::texto(format!("Já estava guardado (id {}).", n.id))
                .com_dados(json!({"id": n.id.as_str(), "novo": false})));
        }
        let mut no = ContextNode::new(
            json!({"texto": texto, "execucao": ctx.id_execucao}),
            MemoryScope::Agent,
            dono,
        );
        no.tags = etiquetas;
        let id = self.grafo.add_node(no).await.map_err(falha)?;
        Ok(Saida::texto(format!("Guardado (id {id})."))
            .com_dados(json!({"id": id.as_str(), "novo": true})))
    }
}

struct Buscar {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let consulta = palavras(a["consulta"].as_str().unwrap_or_default());
        let limite = a.get("limite").and_then(Value::as_u64).unwrap_or(5) as usize;
        let etiqueta = a
            .get("etiqueta")
            .and_then(Value::as_str)
            .map(|s| normalizar(s.trim()));
        let todos = self
            .grafo
            .query(ContextQuery {
                scope: Some(MemoryScope::Agent),
                owner_id: Some(dono(ctx)),
                tags: etiqueta.into_iter().collect(),
                ..Default::default()
            })
            .await
            .map_err(falha)?;
        let mut achados: Vec<(usize, &ContextNode)> = todos
            .iter()
            .filter_map(|n| {
                let p = palavras(texto_de(n));
                let pontos = consulta
                    .iter()
                    .filter(|q| p.iter().any(|w| w.starts_with(q.as_str())))
                    .count();
                (consulta.is_empty() || pontos > 0).then_some((pontos, n))
            })
            .collect();
        achados.sort_by(|(pa, a), (pb, b)| pb.cmp(pa).then(b.created_at.cmp(&a.created_at)));
        achados.truncate(limite);
        if achados.is_empty() {
            return Ok(Saida::texto("Nada guardado sobre isso.").com_dados(json!({"itens": []})));
        }
        let linhas: Vec<String> = achados
            .iter()
            .map(|(_, n)| {
                format!(
                    "- {} ({}, id {})",
                    texto_de(n),
                    n.created_at.get(..10).unwrap_or(&n.created_at),
                    n.id
                )
            })
            .collect();
        let itens: Vec<Value> = achados
            .iter()
            .map(|(_, n)| json!({"id": n.id.as_str(), "texto": texto_de(n), "criada_em": n.created_at, "etiquetas": n.tags}))
            .collect();
        Ok(Saida::texto(linhas.join("\n")).com_dados(json!({ "itens": itens })))
    }
}

struct Esquecer {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
}

#[async_trait]
impl Ferramenta for Esquecer {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id_txt = a["id"].as_str().unwrap_or_default();
        let id = id_txt
            .parse::<NodeId>()
            .map_err(|_| ErroFerramenta::ArgumentosInvalidos(format!("id inválido: {id_txt}")))?;
        let no = self.grafo.get_node(id).await.map_err(falha)?;
        // Só apaga memória do próprio bot.
        match no {
            Some(n) if n.scope == MemoryScope::Agent && n.owner_id == dono(ctx) => {
                self.grafo.remove_node(id).await.map_err(falha)?;
                Ok(Saida::texto("Esquecido."))
            }
            _ => Err(ErroFerramenta::falhou(format!("não há memória {id_txt}"))),
        }
    }
}

/// As três ferramentas sobre um grafo já aberto.
pub fn ferramentas(grafo: Arc<ContextGraph>) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Lembrar {
            perfil: Perfil::novo(
                "memoria.lembrar",
                "Guarda um fato para lembrar em conversas futuras (preferências, decisões, nomes). Uma frase curta e autossuficiente por chamada.",
                json!({
                    "type": "object",
                    "properties": {
                        "texto": {"type": "string", "minLength": 1, "maxLength": MAX_TEXTO},
                        "etiquetas": {"type": "array", "items": {"type": "string", "maxLength": 50}, "maxItems": 10}
                    },
                    "required": ["texto"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            grafo: grafo.clone(),
        }),
        Arc::new(Buscar {
            perfil: Perfil::novo(
                "memoria.buscar",
                "Procura nos fatos guardados com memoria.lembrar, por palavras. Consulta vazia lista os mais relevantes.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "maxLength": 500},
                        "etiqueta": {"type": "string"},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 20}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
            grafo: grafo.clone(),
        }),
        Arc::new(Esquecer {
            perfil: Perfil::novo(
                "memoria.esquecer",
                "Apaga um fato guardado, pelo id que memoria.buscar mostra.",
                json!({
                    "type": "object",
                    "properties": {"id": {"type": "string"}},
                    "required": ["id"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            grafo,
        }),
    ]
}

/// Abre (ou cria) `memoria.db` em `pasta` e devolve as ferramentas.
pub fn do_arquivo(pasta: &std::path::Path) -> Result<Vec<Arc<dyn Ferramenta>>, String> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let g = ContextGraph::open(pasta.join("memoria.db")).map_err(|e| e.to_string())?;
    Ok(ferramentas(Arc::new(g)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(bot: &str) -> Contexto {
        Contexto {
            bot: Some(bot.into()),
            ..Default::default()
        }
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        }
    }

    #[tokio::test]
    async fn lembra_busca_e_esquece() {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo(d.path()).unwrap();
        let (lembrar, buscar) = (fs[0].clone(), fs[1].clone());
        let a = ctx("ana");
        lembrar
            .executar(json!({"texto": "O Paulo prefere relatórios em PDF"}), &a)
            .await
            .unwrap();
        lembrar
            .executar(
                json!({"texto": "A reunião semanal é na terça", "etiquetas": ["Agenda"]}),
                &a,
            )
            .await
            .unwrap();
        // Não duplica.
        let s = lembrar
            .executar(json!({"texto": "A reunião semanal é na terça"}), &a)
            .await
            .unwrap();
        assert_eq!(s.dados.as_ref().unwrap()["novo"], false);

        // Sem acento e por prefixo.
        let s = buscar
            .executar(json!({"consulta": "relatorio paulo"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("PDF"), "{}", texto(&s));
        assert_eq!(
            s.dados.as_ref().unwrap()["itens"].as_array().unwrap().len(),
            1
        );

        let s = buscar
            .executar(json!({"consulta": "", "etiqueta": "agenda"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("terça"));

        // Outro bot não vê.
        let s = buscar
            .executar(json!({"consulta": "paulo"}), &ctx("beto"))
            .await
            .unwrap();
        assert!(texto(&s).contains("Nada"));

        // Persiste ao reabrir.
        let id = {
            let s = buscar
                .executar(json!({"consulta": "pdf"}), &a)
                .await
                .unwrap();
            s.dados.as_ref().unwrap()["itens"][0]["id"]
                .as_str()
                .unwrap()
                .to_string()
        };
        drop((fs, lembrar, buscar));
        let fs = do_arquivo(d.path()).unwrap();
        assert!(fs[2]
            .executar(json!({"id": &id}), &ctx("beto"))
            .await
            .is_err());
        fs[2].executar(json!({"id": id}), &a).await.unwrap();
        let s = fs[1]
            .executar(json!({"consulta": "pdf"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("Nada"));
    }
}
