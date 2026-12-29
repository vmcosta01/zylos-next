//! F72.7: apagar com volta atrás. O que a limpeza automática tira da memória fica guardado
//! por [`PRAZO_DIAS`] dias e pode voltar; o que a pessoa manda esquecer (`remove_node`)
//! some de verdade, com as cópias guardadas aqui.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.
use crate::context_graph::{ler_aresta, ler_no, ContextGraph};
use crate::error::Result;
use crate::types::{ContextEdge, ContextNode, MemoryScope, NodeId};
use crate::write_gate::{EvidenceCapsule, GateResult, WriteGate};
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

/// Por quantos dias uma lembrança tirada pela limpeza ainda pode voltar.
pub const PRAZO_DIAS: i64 = 180;

/// O que se mostra de uma lembrança guardada: nunca o conteúdo.
#[derive(Debug, Clone, Serialize)]
pub struct Lapide {
    pub id: String,
    pub scope: MemoryScope,
    pub owner_id: String,
    pub motivo: String,
    pub apagada_em: String,
    pub expira_em: String,
    /// Bytes guardados.
    pub tamanho: i64,
}

/// O que aconteceu com um pedido de restauração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restauro {
    Voltou,
    NaoHa,
    Barrada(String),
}

fn fmt_data(d: DateTime<Utc>) -> String {
    d.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Apaga as cópias guardadas do mesmo dono e escopo com o texto do nó `id`. Basta o texto: a
/// pessoa mandou esquecer o fato, e a cópia de uma repetida tem outra execução e outra data.
pub(crate) fn esquecer_copias(conn: &rusqlite::Connection, id: &str) -> Result<()> {
    let no: Option<(String, String, String)> = conn
        .query_row(
            "SELECT content, scope, owner_id FROM context_nodes WHERE id = ?1",
            params![id],
            |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)),
        )
        .optional()?;
    let Some((conteudo, escopo, dono)) = no else {
        return Ok(());
    };
    let conteudo: Value = serde_json::from_str(&conteudo)?;
    let Some(texto) = texto_do_fato(&conteudo) else {
        return Ok(());
    };
    let guardadas = conn
        .prepare("SELECT id, no_json FROM lapides WHERE scope = ?1 AND owner_id = ?2")?
        .query_map(params![escopo, dono], |l| Ok((l.get(0)?, l.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    for (lapide, no_json) in guardadas {
        // Cópia ilegível também não volta (`restaurar` a lê igual): não impede o esquecimento.
        let Ok(no) = serde_json::from_str::<Value>(&no_json) else {
            continue;
        };
        if texto_do_fato(&no["content"]) == Some(texto) {
            conn.execute("DELETE FROM lapides WHERE id = ?1", params![lapide])?;
        }
    }
    Ok(())
}

fn texto_do_fato(conteudo: &Value) -> Option<&str> {
    let texto = conteudo.get("texto")?.as_str()?.trim();
    (!texto.is_empty()).then_some(texto)
}

impl ContextGraph {
    /// Tira de vez as lembranças guardadas que `sai(dono, texto guardado)` escolher.
    pub async fn esquecer_lapides(&self, sai: impl Fn(&str, &str) -> bool) -> Result<usize> {
        let conn = self.conn.lock().await;
        let ids: Vec<String> = {
            let mut consulta = conn.prepare("SELECT id, owner_id, no_json FROM lapides")?;
            let linhas = consulta.query_map([], |l| {
                Ok((l.get(0)?, l.get::<_, String>(1)?, l.get::<_, String>(2)?))
            })?;
            let lidas: Vec<(String, String, String)> = linhas.collect::<rusqlite::Result<_>>()?;
            lidas
                .into_iter()
                .filter(|(_, dono, no)| sai(dono, no))
                .map(|(id, ..)| id)
                .collect()
        };
        for id in &ids {
            conn.execute("DELETE FROM lapides WHERE id = ?1", params![id])?;
        }
        Ok(ids.len())
    }

    pub(crate) async fn tirar_da_memoria(&self, id: NodeId) -> Result<()> {
        let mut graph = self.graph.write().await;
        let mut node_map = self.node_index_map.write().await;
        if let Some(idx) = node_map.remove(&id) {
            graph.remove_node(idx);
            node_map.clear();
            for idx in graph.node_indices() {
                node_map.insert(graph[idx].id, idx);
            }
        }
        Ok(())
    }

    /// Tira o nó da memória viva e guarda uma cópia (com as arestas) que pode voltar.
    /// Devolve `false` se o nó não existe.
    pub async fn enterrar(&self, id: NodeId, motivo: &str) -> Result<bool> {
        let id_str = id.as_str();
        let agora = Utc::now();
        let expira = agora + chrono::Duration::days(PRAZO_DIAS);
        {
            let mut conn = self.conn.lock().await;
            let tx = conn.transaction()?;
            let no = tx
                .query_row(
                    "SELECT id, content, scope, owner_id, content_hash, created_at, ttl_secs,
                            embedding, tags
                     FROM context_nodes WHERE id = ?1",
                    params![id_str],
                    ler_no,
                )
                .optional()?;
            let Some(no) = no else {
                return Ok(false);
            };
            let arestas = tx
                .prepare(
                    "SELECT from_id, to_id, relation, weight, created_at
                     FROM context_edges WHERE from_id = ?1 OR to_id = ?1",
                )?
                .query_map(params![id_str], ler_aresta)?
                .collect::<rusqlite::Result<Vec<ContextEdge>>>()?;
            tx.execute(
                "INSERT OR REPLACE INTO lapides (id, scope, owner_id, content_hash, no_json,
                                                 arestas_json, motivo, apagada_em, expira_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id_str,
                    no.scope.to_string(),
                    no.owner_id,
                    no.content_hash,
                    serde_json::to_string(&no)?,
                    serde_json::to_string(&arestas)?,
                    motivo,
                    fmt_data(agora),
                    fmt_data(expira)
                ],
            )?;
            tx.execute("DELETE FROM context_nodes WHERE id = ?1", params![id_str])?;
            tx.commit()?;
        }
        self.tirar_da_memoria(id).await?;
        Ok(true)
    }

    /// As lembranças guardadas do escopo cujos donos `aceita` escolher,
    /// as mais novas primeiro, sem as vencidas.
    pub async fn lapides_dos_donos(
        &self,
        scope: MemoryScope,
        aceita: impl Fn(&str) -> bool,
    ) -> Result<Vec<Lapide>> {
        let agora = fmt_data(Utc::now());
        let conn = self.conn.lock().await;
        let mut stmt = conn.prepare(
"SELECT id, scope, owner_id, motivo, apagada_em, expira_em, length(no_json) FROM lapides WHERE scope =?1 AND expira_em >?2 ORDER BY apagada_em DESC",
)?;
        let rows = stmt.query_map(params![scope.to_string(), agora], |row| {
            Ok(Lapide {
                id: row.get(0)?,
                scope: row
                    .get::<_, String>(1)?
                    .parse()
                    .unwrap_or(MemoryScope::Global),
                owner_id: row.get(2)?,
                motivo: row.get(3)?,
                apagada_em: row.get(4)?,
                expira_em: row.get(5)?,
                tamanho: row.get(6)?,
            })
        })?;
        let lidas: Vec<Lapide> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(lidas
            .into_iter()
            .filter(|lapide| aceita(&lapide.owner_id))
            .collect())
    }

    /// As lembranças guardadas deste dono e escopo, as mais novas primeiro, sem as vencidas.
    pub async fn lapides(&self, scope: MemoryScope, owner_id: &str) -> Result<Vec<Lapide>> {
        self.lapides_dos_donos(scope, |dono| dono == owner_id).await
    }

    /// Traz de volta uma lembrança guardada, com o mesmo id e as arestas cujas duas pontas
    /// ainda existem. Só para o mesmo dono e escopo, dentro do prazo e com cápsula aprovada.
    pub async fn restaurar(
        &self,
        id: NodeId,
        scope: MemoryScope,
        owner_id: &str,
        capsula: &EvidenceCapsule,
    ) -> Result<Restauro> {
        // Aqui o aviso também barra: ele diz que a prova veio em branco.
        match WriteGate::new().validate(capsula) {
            GateResult::Pass => {}
            GateResult::Block(m) | GateResult::Warn(m) => return Ok(Restauro::Barrada(m)),
        }
        let id_str = id.as_str();
        let (no, arestas) = {
            let mut conn = self.conn.lock().await;
            let tx = conn.transaction()?;
            let guardada: Option<(String, String)> = tx
                .query_row(
                    "SELECT no_json, arestas_json FROM lapides
                     WHERE id = ?1 AND scope = ?2 AND owner_id = ?3 AND expira_em > ?4",
                    params![id_str, scope.to_string(), owner_id, fmt_data(Utc::now())],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let Some((no_json, arestas_json)) = guardada else {
                return Ok(Restauro::NaoHa);
            };
            let mut no: ContextNode = serde_json::from_str(&no_json)?;
            // Trazer de volta conta como uso: sem isto, a próxima limpeza a apagaria de novo.
            crate::forca::usar(&mut no.content, Utc::now());
            let guardadas: Vec<ContextEdge> = serde_json::from_str(&arestas_json)?;
            tx.execute(
                "INSERT INTO context_nodes (id, content, scope, owner_id, content_hash,
                                            created_at, ttl_secs, embedding, tags)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id_str,
                    serde_json::to_string(&no.content)?,
                    no.scope.to_string(),
                    no.owner_id,
                    no.content_hash,
                    no.created_at,
                    no.ttl_secs.map(|t| t as i64),
                    no.embedding
                        .as_ref()
                        .map(|v| v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<u8>>()),
                    no.tags.join(","),
                ],
            )?;
            let mut arestas = Vec::with_capacity(guardadas.len());
            for a in guardadas {
                // A outra ponta pode ter sido apagada nesse meio-tempo.
                let gravou = tx.execute(
                    "INSERT OR IGNORE INTO context_edges
                         (from_id, to_id, relation, weight, created_at)
                     SELECT ?1, ?2, ?3, ?4, ?5
                     WHERE EXISTS (SELECT 1 FROM context_nodes WHERE id = ?1)
                       AND EXISTS (SELECT 1 FROM context_nodes WHERE id = ?2)",
                    params![
                        a.from.as_str(),
                        a.to.as_str(),
                        a.relation,
                        a.weight,
                        a.created_at
                    ],
                )?;
                if gravou > 0 {
                    arestas.push(a);
                }
            }
            tx.execute("DELETE FROM lapides WHERE id = ?1", params![id_str])?;
            tx.commit()?;
            (no, arestas)
        };
        let mut graph = self.graph.write().await;
        let mut node_map = self.node_index_map.write().await;
        let idx = graph.add_node(no);
        node_map.insert(id, idx);
        for a in arestas {
            if let (Some(&de), Some(&para)) = (node_map.get(&a.from), node_map.get(&a.to)) {
                graph.add_edge(de, para, a);
            }
        }
        Ok(Restauro::Voltou)
    }

    /// Apaga de vez as guardadas cujo prazo passou.
    pub async fn limpar_lapides(&self, agora: DateTime<Utc>) -> Result<usize> {
        let conn = self.conn.lock().await;
        let n = conn.execute(
            "DELETE FROM lapides WHERE expira_em <=?1",
            params![fmt_data(agora)],
        )?;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_gate::Disposition;
    use serde_json::json;

    fn capsula(prova: &[&str]) -> EvidenceCapsule {
        EvidenceCapsule::new(
            "a lembrança faz falta",
            prova.iter().map(|p| p.to_string()).collect(),
            "trazer de volta",
            Disposition::Approved,
        )
    }

    async fn por(g: &ContextGraph, texto: &str, dono: &str) -> NodeId {
        let no = ContextNode::new(json!({ "texto": texto }), MemoryScope::Agent, dono)
            .with_tags(vec!["etiqueta".into()])
            .with_embedding(vec![0.5, -1.0]);
        g.add_node(no).await.unwrap()
    }

    #[tokio::test]
    async fn enterrar_tira_da_busca_e_restaurar_devolve_igual_com_a_aresta() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "um", "ana").await;
        let b = por(&g, "dois", "ana").await;
        g.add_edge(ContextEdge::new(a, b, "liga")).await.unwrap();
        let antes = g.get_node(a).await.unwrap().unwrap();

        assert!(g.enterrar(a, "sem uso há muito tempo").await.unwrap());
        assert!(!g.enterrar(a, "de novo").await.unwrap());
        assert!(g.get_node(a).await.unwrap().is_none());
        let guardadas = g.lapides(MemoryScope::Agent, "ana").await.unwrap();
        assert_eq!(guardadas.len(), 1);
        assert_eq!(guardadas[0].motivo, "sem uso há muito tempo");

        let r = g
            .restaurar(a, MemoryScope::Agent, "ana", &capsula(&["pedido da Ana"]))
            .await
            .unwrap();
        assert_eq!(r, Restauro::Voltou);
        let depois = g.get_node(a).await.unwrap().unwrap();
        assert!(crate::forca::forca(&depois.content, &depois.created_at, Utc::now()) > 1.0);
        let sem_forca = |no: &ContextNode| {
            let mut v = serde_json::to_value(no).unwrap();
            if let Some(c) = v["content"].as_object_mut() {
                c.remove(crate::forca::CAMPO_FORCA);
            }
            v
        };
        assert_eq!(sem_forca(&antes), sem_forca(&depois));
        assert_eq!(g.graph.read().await.edge_count(), 1);
        assert!(g
            .lapides(MemoryScope::Agent, "ana")
            .await
            .unwrap()
            .is_empty());
    }

    #[tokio::test]
    async fn aresta_para_quem_ja_sumiu_nao_volta() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "um", "ana").await;
        let b = por(&g, "dois", "ana").await;
        g.add_edge(ContextEdge::new(a, b, "liga")).await.unwrap();
        g.enterrar(a, "repetida").await.unwrap();
        g.remove_node(b).await.unwrap();
        let r = g
            .restaurar(a, MemoryScope::Agent, "ana", &capsula(&["prova"]))
            .await
            .unwrap();
        assert_eq!(r, Restauro::Voltou);
        assert_eq!(g.graph.read().await.edge_count(), 0);
    }

    #[tokio::test]
    async fn outro_dono_ou_escopo_nao_ve_nem_restaura() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "segredo", "ana").await;
        g.enterrar(a, "repetida").await.unwrap();
        for (escopo, dono) in [(MemoryScope::Agent, "beto"), (MemoryScope::Team, "ana")] {
            assert!(g.lapides(escopo, dono).await.unwrap().is_empty());
            let r = g
                .restaurar(a, escopo, dono, &capsula(&["prova"]))
                .await
                .unwrap();
            assert_eq!(r, Restauro::NaoHa);
        }
    }

    #[tokio::test]
    async fn capsula_sem_prova_ou_com_prova_em_branco_e_barrada() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "um", "ana").await;
        g.enterrar(a, "repetida").await.unwrap();
        for prova in [&[][..], &["  "][..]] {
            let r = g
                .restaurar(a, MemoryScope::Agent, "ana", &capsula(prova))
                .await
                .unwrap();
            assert!(matches!(r, Restauro::Barrada(_)));
        }
    }

    #[tokio::test]
    async fn vencida_nao_volta() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "um", "ana").await;
        g.enterrar(a, "repetida").await.unwrap();
        assert_eq!(g.limpar_lapides(Utc::now()).await.unwrap(), 0);
        let depois = Utc::now() + chrono::Duration::days(PRAZO_DIAS + 1);
        assert_eq!(g.limpar_lapides(depois).await.unwrap(), 1);
        let r = g
            .restaurar(a, MemoryScope::Agent, "ana", &capsula(&["prova"]))
            .await
            .unwrap();
        assert_eq!(r, Restauro::NaoHa);
    }

    #[tokio::test]
    async fn esquecer_leva_a_copia_guardada_mas_nao_a_de_outro_dono() {
        let g = ContextGraph::in_memory().unwrap();
        let a = por(&g, "igual", "ana").await;
        let b = por(&g, "igual", "ana").await;
        let c = por(&g, "igual", "beto").await;
        g.enterrar(a, "repetida").await.unwrap();
        g.enterrar(c, "repetida").await.unwrap();
        g.remove_node(b).await.unwrap();
        assert!(g
            .lapides(MemoryScope::Agent, "ana")
            .await
            .unwrap()
            .is_empty());
        assert_eq!(
            g.lapides(MemoryScope::Agent, "beto").await.unwrap().len(),
            1
        );
    }

    #[tokio::test]
    async fn esquecer_leva_a_copia_repetida_com_outra_execucao() {
        let g = ContextGraph::in_memory().unwrap();
        let mut ids = Vec::new();
        for (texto, execucao) in [("igual", "1"), ("igual", "2"), ("diferente", "3")] {
            let no = ContextNode::new(
                serde_json::json!({"texto": texto, "execucao": execucao}),
                MemoryScope::Agent,
                "dono",
            );
            ids.push(g.add_node(no).await.unwrap());
        }
        g.enterrar(ids[0], "repetida").await.unwrap();
        g.enterrar(ids[2], "sem uso").await.unwrap();

        g.remove_node(ids[1]).await.unwrap();

        let sobrou = g.lapides(MemoryScope::Agent, "dono").await.unwrap();
        assert_eq!(sobrou.len(), 1);
        assert_eq!(sobrou[0].id, ids[2].as_str());
    }

    #[tokio::test]
    async fn sobrevive_a_reabrir_o_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("memoria.db");
        let a = {
            let g = ContextGraph::open(&caminho).unwrap();
            let a = por(&g, "um", "ana").await;
            g.enterrar(a, "repetida").await.unwrap();
            a
        };
        let g = ContextGraph::open(&caminho).unwrap();
        assert!(g.get_node(a).await.unwrap().is_none());
        assert_eq!(g.lapides(MemoryScope::Agent, "ana").await.unwrap().len(), 1);
    }
}
