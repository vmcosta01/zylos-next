//! Leitor offline de execuções gravadas pelo duravel.
//!
//! Este módulo oferece acesso **somente leitura** ao banco SQLite WAL produzido
//! por `crate::duravel`. Nenhuma operação de escrita, migração ou criação de
//! tabela é executada; bancos com `user_version` fora de [`VERSOES_LIDAS`] resultam em
//! erro explícito. O objetivo é permitir inspeção segura de execuções "estranhas"
//! sem risco de corromper o estado ou disparar retomadas acidentais.

use std::path::Path;

use rusqlite::{params, Connection, OpenFlags};
use serde_json::Value;
use zylos_egress::varredura::{mascarar, Segredos};

/// Versões do banco que este leitor entende. A 3 só acrescentou a coluna `ficha` (F72.5).
const VERSOES_LIDAS: [i64; 2] = [2, 3];

/// Leitor só de leitura. Não tem nenhum método que escreva; a conexão abre com
/// `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX | SQLITE_OPEN_URI` e
/// `PRAGMA query_only = ON`. Não roda migração nem cria tabela: banco de versão
/// desconhecida dá erro claro.
#[derive(Debug)]
pub struct LeitorOffline {
    conn: Connection,
}

/// Erros produzidos pelo leitor offline.
#[derive(Debug, thiserror::Error)]
pub enum ErroLeitor {
    #[error("não consegui abrir {caminho} só para leitura: {erro}")]
    Abrir { caminho: String, erro: String },

    #[error("versão do banco {0} não é uma das que este leitor conhece (2 e 3)")]
    Versao(i64),

    #[error("execução {0} não existe neste banco")]
    NaoExiste(String),

    #[error("execução {id}: corpo gravado ilegível: {erro}")]
    CorpoIlegivel { id: String, erro: String },

    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// Descrição resumida e mascarada de uma execução.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Descricao {
    pub id: String,
    pub bot: String,
    pub tenant: Option<String>,
    pub estado_coluna: String,
    pub estado_corpo: String,
    /// Tarefa mascarada.
    pub tarefa: String,
    pub passos: usize,
    pub ultimo_checkpoint: Option<i64>,
    pub checkpoints: usize,
    pub eventos: usize,
    pub pendentes: usize,
    /// Efeitos associados (sem resultado, apenas metadados).
    pub efeitos: Vec<EfeitoDescrito>,
    /// Soma dos custos individuais de cada passo.
    pub custo_usd: f64,
    /// Resposta final mascarada e truncada.
    pub resposta: Option<String>,
    /// Erro final mascarado e truncado.
    pub erro: Option<String>,
    /// Lista de inconsistências detectadas entre colunas e corpo.
    pub inconsistencias: Vec<String>,
    /// Quantidade total de trechos substituídos por `[segredo removido]`.
    pub segredos_mascarados: usize,
}

/// Metadados de um efeito vinculado à execução.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct EfeitoDescrito {
    pub ferramenta: String,
    pub estado: String,
    pub tentativas: i64,
}

impl LeitorOffline {
    /// Abre o banco no caminho informado em modo somente leitura.
    /// Falha se o arquivo não existir, se não for legível ou se a versão do
    /// esquema não estiver em [`VERSOES_LIDAS`].
    pub fn abrir(caminho: &Path) -> Result<LeitorOffline, ErroLeitor> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI;

        let conn = Connection::open_with_flags(caminho, flags).map_err(|e| ErroLeitor::Abrir {
            caminho: caminho.display().to_string(),
            erro: e.to_string(),
        })?;

        // Garante que nenhuma escrita acidental ocorra mesmo se houver bug futuro.
        conn.pragma_update(None, "query_only", true)?;

        let versao: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if !VERSOES_LIDAS.contains(&versao) {
            return Err(ErroLeitor::Versao(versao));
        }

        Ok(LeitorOffline { conn })
    }

    /// Lista os IDs das execuções mais recentes, limitados por `limite`.
    pub fn ids(&self, limite: usize) -> Result<Vec<String>, ErroLeitor> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM execucoes ORDER BY atualizada_em DESC LIMIT ?1")?;
        let ids = stmt
            .query_map(params![limite as i64], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }

    /// A execução gravada inteira (44.7: `zylos-cli doutor --economia`). Sem máscara de
    /// segredos: quem chama só pode mostrar números, nunca texto da execução.
    pub fn execucao(&self, id: &str) -> Result<crate::Execucao, ErroLeitor> {
        let corpo: String = self
            .conn
            .query_row(
                "SELECT corpo_json FROM execucoes WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => ErroLeitor::NaoExiste(id.to_string()),
                other => ErroLeitor::Sqlite(other),
            })?;
        serde_json::from_str(&corpo).map_err(|e| ErroLeitor::CorpoIlegivel {
            id: id.to_string(),
            erro: format!("execução ilegível: {e}"),
        })
    }

    /// Produz uma descrição completa e segura da execução identificada por `id`.
    ///
    /// Retorna erro se a execução não existir ou se o `corpo_json` não puder ser
    /// interpretado como JSON válido contendo os campos obrigatórios `estado` e
    /// `passos` (array). Inconsistências entre colunas e corpo são relatadas em
    /// `Descricao::inconsistencias`, nunca silenciosamente ignoradas.
    pub fn descrever(&self, id: &str) -> Result<Descricao, ErroLeitor> {
        // Busca linha principal.
        let (bot, estado_coluna, corpo_json, tenant): (String, String, String, Option<String>) =
            self.conn
                .query_row(
                    "SELECT bot, estado, corpo_json, tenant FROM execucoes WHERE id = ?1",
                    params![id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .map_err(|e| match e {
                    rusqlite::Error::QueryReturnedNoRows => ErroLeitor::NaoExiste(id.to_string()),
                    other => ErroLeitor::Sqlite(other),
                })?;

        let corpo: Value =
            serde_json::from_str(&corpo_json).map_err(|e| ErroLeitor::CorpoIlegivel {
                id: id.to_string(),
                erro: format!("JSON inválido: {e}"),
            })?;

        let estado_corpo = corpo
            .get("estado")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ErroLeitor::CorpoIlegivel {
                id: id.to_string(),
                erro: "campo 'estado' ausente ou não é string".to_string(),
            })?
            .to_string();

        let passos_val = corpo
            .get("passos")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ErroLeitor::CorpoIlegivel {
                id: id.to_string(),
                erro: "campo 'passos' ausente ou não é array".to_string(),
            })?;

        let segredos = Segredos::default();
        let mut segredos_mascarados: usize = 0;

        // Mascara tarefa.
        let tarefa_raw = corpo
            .get("tarefa")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let (tarefa, tipos_tarefa) = mascarar(&tarefa_raw, &segredos);
        segredos_mascarados += contar_segredos(&tarefa);
        let _ = tipos_tarefa; // mantemos apenas a contagem via marcador

        // Mascara resposta e erro, truncando em 2000 caracteres UTF-8 seguros.
        let resposta = corpo.get("resposta").and_then(|v| v.as_str()).map(|s| {
            let (m, _) = mascarar(s, &segredos);
            segredos_mascarados += contar_segredos(&m);
            truncar_utf8(&m, 2000)
        });

        let erro = corpo.get("erro").and_then(|v| v.as_str()).map(|s| {
            let (m, _) = mascarar(s, &segredos);
            segredos_mascarados += contar_segredos(&m);
            truncar_utf8(&m, 2000)
        });

        let passos = passos_val.len();
        let pendentes = corpo
            .get("pendentes")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        // Custo: soma de custo_usd de cada passo quando presente.
        let custo_usd: f64 = passos_val
            .iter()
            .filter_map(|p| p.get("custo_usd").and_then(|c| c.as_f64()))
            .sum();

        // Checkpoints.
        let mut stmt_cp = self
            .conn
            .prepare("SELECT passo FROM checkpoints WHERE execucao_id = ?1 ORDER BY passo ASC")?;
        let cps: Vec<i64> = stmt_cp
            .query_map(params![id], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let checkpoints = cps.len();
        let ultimo_checkpoint = cps.last().copied();

        // Eventos.
        let mut stmt_ev = self
            .conn
            .prepare("SELECT seq FROM eventos WHERE execucao_id = ?1 ORDER BY seq ASC")?;
        let seqs: Vec<i64> = stmt_ev
            .query_map(params![id], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let eventos = seqs.len();

        // Efeitos.
        let mut stmt_ef = self.conn.prepare(
            "SELECT ferramenta, estado, tentativas FROM efeitos WHERE execucao_id = ?1 ORDER BY criado_em ASC",
        )?;
        let efeitos: Vec<EfeitoDescrito> = stmt_ef
            .query_map(params![id], |row| {
                Ok(EfeitoDescrito {
                    ferramenta: row.get(0)?,
                    estado: row.get(1)?,
                    tentativas: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        // Detecção de inconsistências.
        let mut inconsistencias: Vec<String> = Vec::new();

        // 1. Estado divergente.
        if estado_coluna != estado_corpo {
            inconsistencias.push(format!(
                "estado da coluna '{}' difere do estado no corpo '{}'",
                estado_coluna, estado_corpo
            ));
        }

        // 2. Checkpoint vs passos.
        match ultimo_checkpoint {
            Some(cp) if cp as usize != passos => {
                inconsistencias.push(format!(
                    "maior checkpoint ({}) não confere com número de passos ({})",
                    cp, passos
                ));
            }
            None if passos > 0 => {
                inconsistencias.push(format!(
                    "nenhum checkpoint registrado mas corpo possui {} passos",
                    passos
                ));
            }
            _ => {}
        }

        // 3. Lacuna em eventos.seq.
        for janela in seqs.windows(2) {
            if janela[1] != janela[0] + 1 {
                inconsistencias.push(format!(
                    "lacuna na sequência de eventos entre {} e {}",
                    janela[0], janela[1]
                ));
                break;
            }
        }

        // 4. Terminal com efeito em_andamento.
        let terminal = matches!(estado_corpo.as_str(), "concluida" | "falhou" | "cancelada");
        if terminal && efeitos.iter().any(|e| e.estado == "em_andamento") {
            inconsistencias.push("estado terminal com efeito ainda em_andamento".to_string());
        }

        // 5. resultado_desconhecido fora de aguardando_aprovacao (ou de travada, F72.2).
        if efeitos.iter().any(|e| e.estado == "resultado_desconhecido")
            && !matches!(estado_corpo.as_str(), "aguardando_aprovacao" | "travada")
        {
            inconsistencias.push(
                "efeito com resultado_desconhecido mas estado não é aguardando_aprovacao"
                    .to_string(),
            );
        }

        // 6. Rodando com pendentes não vazio.
        if estado_corpo == "rodando" && pendentes > 0 {
            inconsistencias.push("estado rodando com chamadas pendentes não vazias".to_string());
        }

        // 7. Passos fora de ordem crescente.
        let mut prev_numero: Option<u64> = None;
        for (idx, passo) in passos_val.iter().enumerate() {
            let numero = passo.get("numero").and_then(|n| n.as_u64());
            match (prev_numero, numero) {
                (Some(p), Some(n)) if n <= p => {
                    inconsistencias.push(format!(
                        "passos fora de ordem crescente no índice {} ({} depois de {})",
                        idx, n, p
                    ));
                    break;
                }
                (_, Some(n)) => prev_numero = Some(n),
                _ => {}
            }
        }

        Ok(Descricao {
            id: id.to_string(),
            bot,
            tenant,
            estado_coluna,
            estado_corpo,
            tarefa,
            passos,
            ultimo_checkpoint,
            checkpoints,
            eventos,
            pendentes,
            efeitos,
            custo_usd,
            resposta,
            erro,
            inconsistencias,
            segredos_mascarados,
        })
    }
}

/// Conta quantas vezes o marcador de mascaramento aparece no texto.
fn contar_segredos(texto: &str) -> usize {
    texto.matches("[segredo removido]").count()
}

/// Trunca o texto em até `max_chars` caracteres UTF-8 completos, adicionando
/// reticências quando há corte. Nunca quebra um codepoint.
fn truncar_utf8(texto: &str, max_chars: usize) -> String {
    if texto.chars().count() <= max_chars {
        return texto.to_string();
    }
    let mut s: String = texto.chars().take(max_chars).collect();
    s.push('…');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::fs;
    use tempfile::NamedTempFile;

    const SCHEMA: &str = r#"
        CREATE TABLE execucoes (
            id TEXT PRIMARY KEY,
            bot TEXT NOT NULL,
            conversa_id TEXT,
            estado TEXT NOT NULL,
            origem_id TEXT,
            origem_passo INTEGER,
            corpo_json TEXT NOT NULL,
            criada_em TEXT NOT NULL,
            atualizada_em TEXT NOT NULL,
            tenant TEXT,
            dono TEXT
        );
        CREATE TABLE checkpoints (
            execucao_id TEXT NOT NULL,
            passo INTEGER NOT NULL,
            corpo_json TEXT NOT NULL,
            criado_em TEXT NOT NULL,
            PRIMARY KEY (execucao_id, passo)
        );
        CREATE TABLE efeitos (
            chave TEXT PRIMARY KEY,
            execucao_id TEXT NOT NULL,
            id_chamada TEXT NOT NULL,
            ferramenta TEXT NOT NULL,
            estado TEXT NOT NULL,
            resultado_json TEXT,
            tentativas INTEGER NOT NULL DEFAULT 1,
            criado_em TEXT NOT NULL,
            atualizado_em TEXT NOT NULL
        );
        CREATE TABLE eventos (
            execucao_id TEXT NOT NULL,
            seq INTEGER NOT NULL,
            corpo_json TEXT NOT NULL,
            PRIMARY KEY (execucao_id, seq)
        );
        PRAGMA user_version = 2;
    "#;

    fn criar_banco_teste() -> NamedTempFile {
        let tmp = NamedTempFile::new().expect("criar temp file");
        let conn = Connection::open(tmp.path()).expect("abrir conn teste");
        conn.execute_batch(SCHEMA).expect("aplicar schema");
        drop(conn);
        tmp
    }

    fn corpo_consistente(id: &str) -> String {
        serde_json::json!({
            "id": id,
            "bot": "bot-teste",
            "tenant": "tenant-a",
            "tarefa": "listar usuários",
            "estado": "concluida",
            "sistema": "zylos",
            "mensagens": [],
            "passos": [
                {"numero": 1, "tipo": "acao", "inicio": "2025-01-01T00:00:00Z", "custo_usd": 0.001},
                {"numero": 2, "tipo": "acao", "inicio": "2025-01-01T00:00:01Z", "custo_usd": 0.0025}
            ],
            "pendentes": [],
            "limites": {},
            "aprovacao": null,
            "gasto": 0.0035,
            "criada_em": "2025-01-01T00:00:00Z",
            "atualizada_em": "2025-01-01T00:00:02Z",
            "resposta": "feito",
            "erro": null
        })
        .to_string()
    }

    #[test]
    fn execucao_volta_inteira_e_id_errado_nao_existe() {
        let tmp = criar_banco_teste();
        let mut e = crate::Execucao::nova(crate::PedidoExecucao {
            bot: "bot-teste".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.id = "exec-44".into();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-44",
                    "bot-teste",
                    "rodando",
                    serde_json::to_string(&e).unwrap(),
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
        }
        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        assert_eq!(leitor.execucao("exec-44").unwrap(), e);
        assert!(matches!(
            leitor.execucao("outra"),
            Err(ErroLeitor::NaoExiste(_))
        ));
    }

    #[test]
    fn execucao_consistente_sem_inconsistencias() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em, tenant)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    "exec-1",
                    "bot-teste",
                    "concluida",
                    corpo_consistente("exec-1"),
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:02Z",
                    "tenant-a"
                ],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO checkpoints (execucao_id, passo, corpo_json, criado_em) VALUES (?1, ?2, ?3, ?4)",
                params!["exec-1", 2, "{}", "2025-01-01T00:00:02Z"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params!["exec-1", 0, "{}"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params!["exec-1", 1, "{}"],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-1").unwrap();

        assert!(desc.inconsistencias.is_empty());
        assert_eq!(desc.passos, 2);
        assert_eq!(desc.checkpoints, 1);
        assert_eq!(desc.ultimo_checkpoint, Some(2));
        assert_eq!(desc.eventos, 2);
        assert_eq!(desc.pendentes, 0);
        assert!((desc.custo_usd - 0.0035).abs() < f64::EPSILON);
        assert_eq!(desc.estado_coluna, "concluida");
        assert_eq!(desc.estado_corpo, "concluida");
    }

    #[test]
    fn inconsistencia_estado_divergente() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            let corpo = serde_json::json!({
                "id": "exec-div",
                "bot": "b",
                "tarefa": "x",
                "estado": "rodando",
                "sistema": "z",
                "mensagens": [],
                "passos": [],
                "pendentes": [],
                "limites": {},
                "aprovacao": null,
                "gasto": 0.0,
                "criada_em": "2025-01-01T00:00:00Z",
                "atualizada_em": "2025-01-01T00:00:00Z"
            })
            .to_string();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-div",
                    "b",
                    "concluida",
                    corpo,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-div").unwrap();
        assert!(desc
            .inconsistencias
            .iter()
            .any(|i| i.contains("difere do estado no corpo")));
    }

    #[test]
    fn inconsistencia_checkpoint_faltando() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            let corpo = serde_json::json!({
                "id": "exec-cp",
                "bot": "b",
                "tarefa": "x",
                "estado": "rodando",
                "sistema": "z",
                "mensagens": [],
                "passos": [{"numero": 1, "tipo": "a", "inicio": "2025-01-01T00:00:00Z"}],
                "pendentes": [],
                "limites": {},
                "aprovacao": null,
                "gasto": 0.0,
                "criada_em": "2025-01-01T00:00:00Z",
                "atualizada_em": "2025-01-01T00:00:00Z"
            })
            .to_string();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-cp",
                    "b",
                    "rodando",
                    corpo,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
            // Nenhum checkpoint inserido → inconsistência esperada.
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-cp").unwrap();
        assert!(desc
            .inconsistencias
            .iter()
            .any(|i| i.contains("nenhum checkpoint registrado")));
    }

    #[test]
    fn inconsistencia_lacuna_eventos() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            let corpo = serde_json::json!({
                "id": "exec-ev",
                "bot": "b",
                "tarefa": "x",
                "estado": "concluida",
                "sistema": "z",
                "mensagens": [],
                "passos": [],
                "pendentes": [],
                "limites": {},
                "aprovacao": null,
                "gasto": 0.0,
                "criada_em": "2025-01-01T00:00:00Z",
                "atualizada_em": "2025-01-01T00:00:00Z"
            })
            .to_string();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-ev",
                    "b",
                    "concluida",
                    corpo,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params!["exec-ev", 0, "{}"],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params!["exec-ev", 2, "{}"],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-ev").unwrap();
        assert!(desc
            .inconsistencias
            .iter()
            .any(|i| i.contains("lacuna na sequência de eventos")));
    }

    #[test]
    fn inconsistencia_terminal_com_efeito_em_andamento() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            let corpo = serde_json::json!({
                "id": "exec-term",
                "bot": "b",
                "tarefa": "x",
                "estado": "falhou",
                "sistema": "z",
                "mensagens": [],
                "passos": [],
                "pendentes": [],
                "limites": {},
                "aprovacao": null,
                "gasto": 0.0,
                "criada_em": "2025-01-01T00:00:00Z",
                "atualizada_em": "2025-01-01T00:00:00Z"
            })
            .to_string();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-term",
                    "b",
                    "falhou",
                    corpo,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO efeitos (chave, execucao_id, id_chamada, ferramenta, estado, tentativas, criado_em, atualizado_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    "k1",
                    "exec-term",
                    "c1",
                    "tool-x",
                    "em_andamento",
                    1,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-term").unwrap();
        assert!(desc
            .inconsistencias
            .iter()
            .any(|i| i.contains("efeito ainda em_andamento")));
    }

    #[test]
    fn mascaramento_de_chave_api() {
        let tmp = criar_banco_teste();
        let chave = "sk-ant-api03-abcdefghijklmnopqrstuvwxyz1234567890ABCD";
        {
            let conn = Connection::open(tmp.path()).unwrap();
            let corpo = serde_json::json!({
                "id": "exec-mask",
                "bot": "b",
                "tarefa": format!("use a chave {} para acessar", chave),
                "estado": "concluida",
                "sistema": "z",
                "mensagens": [],
                "passos": [],
                "pendentes": [],
                "limites": {},
                "aprovacao": null,
                "gasto": 0.0,
                "criada_em": "2025-01-01T00:00:00Z",
                "atualizada_em": "2025-01-01T00:00:00Z",
                "resposta": "ok",
                "erro": null
            })
            .to_string();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-mask",
                    "b",
                    "concluida",
                    corpo,
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-mask").unwrap();
        assert!(desc.tarefa.contains("[segredo removido]"));
        assert!(!desc.tarefa.contains(chave));
        assert!(desc.segredos_mascarados >= 1);
    }

    #[test]
    fn corpo_json_invalido_retorna_corpo_ilegivel() {
        let tmp = criar_banco_teste();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-bad",
                    "b",
                    "rodando",
                    "{",
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:00Z"
                ],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let err = leitor.descrever("exec-bad").unwrap_err();
        assert!(matches!(err, ErroLeitor::CorpoIlegivel { .. }));
    }

    #[test]
    fn abre_o_banco_que_o_zylos_grava_hoje() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("execucoes.db");
        drop(crate::duravel::Banco::abrir(&caminho).unwrap());
        assert!(LeitorOffline::abrir(&caminho)
            .unwrap()
            .ids(5)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn versao_desconhecida_retorna_erro() {
        let tmp = NamedTempFile::new().unwrap();
        {
            let conn = Connection::open(tmp.path()).unwrap();
            conn.execute_batch(
                "CREATE TABLE execucoes (id TEXT PRIMARY KEY); PRAGMA user_version = 1;",
            )
            .unwrap();
        }

        let err = LeitorOffline::abrir(tmp.path()).unwrap_err();
        assert!(matches!(err, ErroLeitor::Versao(1)));
    }

    #[test]
    fn id_inexistente_retorna_nao_existe() {
        let tmp = criar_banco_teste();
        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let err = leitor.descrever("nao-existe").unwrap_err();
        assert!(matches!(err, ErroLeitor::NaoExiste(_)));
    }

    #[test]
    fn escrita_pelo_leitor_falha_e_arquivo_nao_muda() {
        let tmp = criar_banco_teste();
        let bytes_antes = fs::read(tmp.path()).unwrap();

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let res = leitor.conn.execute("DELETE FROM execucoes", []);
        assert!(res.is_err());

        let bytes_depois = fs::read(tmp.path()).unwrap();
        assert_eq!(bytes_antes, bytes_depois);
    }

    #[test]
    fn leitor_funciona_com_outra_conexao_wal_aberta() {
        let tmp = criar_banco_teste();
        // Mantém uma conexão de escrita aberta durante a leitura.
        let escritor = Connection::open(tmp.path()).unwrap();
        let modo: String = escritor
            .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
            .unwrap();
        assert_eq!(modo.to_lowercase(), "wal");
        {
            let conn = Connection::open(tmp.path()).unwrap();
            conn.execute(
                "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    "exec-wal",
                    "b",
                    "concluida",
                    corpo_consistente("exec-wal"),
                    "2025-01-01T00:00:00Z",
                    "2025-01-01T00:00:02Z"
                ],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO checkpoints (execucao_id, passo, corpo_json, criado_em) VALUES (?1, ?2, ?3, ?4)",
                params!["exec-wal", 2, "{}", "2025-01-01T00:00:02Z"],
            )
            .unwrap();
        }

        let leitor = LeitorOffline::abrir(tmp.path()).unwrap();
        let desc = leitor.descrever("exec-wal").unwrap();
        assert_eq!(desc.id, "exec-wal");
        assert!(desc.inconsistencias.is_empty());
    }
}
