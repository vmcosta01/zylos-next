//! Execuções que sobrevivem a reinício (fase F4 de `docs/PLANO.md`).
//!
//! Um arquivo SQLite (modo WAL) guarda cada execução inteira e um checkpoint por passo, além
//! dos eventos AG-UI para replay. O [`Gravador`] é um [`Observador`]: basta ligá-lo ao agente.
//!
//! Na subida, [`Banco::carregar`] devolve as execuções. As que estavam rodando passam por
//! [`preparar_retomada`]: chamadas de leitura que ficaram sem resultado rodam de novo. As
//! que têm efeito (enviar, apagar) consultam o livro de efeitos (F32.4, [`crate::efeitos`],
//! tabela `efeitos` deste banco): a que não começou roda, a concluída devolve o resultado
//! gravado, e a que ficou no meio só roda de novo se a ferramenta for idempotente; senão a
//! execução para em `aguardando_aprovacao` com `resultado_desconhecido` para uma pessoa
//! confirmar. Isso evita mandar o mesmo e-mail duas vezes.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use zylos_ferramentas::{Efeito, Registro};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem};

use crate::efeitos::{self, EstadoEfeito, LivroEfeitos};
use crate::fila::{DepositoFila, ItemFila};
use crate::{EstadoExecucao, EventoAgente, Execucao, Observador, TipoPasso};
#[cfg(test)]
use crate::{DONO_LOCAL, TENANT_LOCAL};

#[derive(Debug, thiserror::Error)]
pub enum ErroBanco {
    #[error("banco de execuções: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("execução gravada ilegível: {0}")]
    Json(#[from] serde_json::Error),
    #[error("pasta do banco de execuções: {0}")]
    Pasta(#[from] std::io::Error),
    /// Já existe uma execução com este id em outro tenant: nada é gravado (F16).
    #[error("a execução {0} é de outro tenant")]
    OutroTenant(String),
    /// A ficha mudou desde a leitura: outro processo assumiu a execução (72.5).
    #[error("a execução {0} foi assumida por outro processo")]
    PerdeuPosse(String),
}

/// Início e fim.
type Intervalo = (DateTime<Utc>, DateTime<Utc>);

/// O tempo de trabalho de uma execução ("O que automatizar", F47.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Tempo {
    pub id: String,
    pub conversa: Option<String>,
    pub tarefa: String,
    pub criada_em: chrono::DateTime<chrono::Utc>,
    pub segundos: f64,
}

impl Tempo {
    /// `None`: não é uma tarefa que a pessoa pediu e que pode aparecer.
    pub fn de(e: &Execucao) -> Option<Tempo> {
        if !e.estado.terminou() || e.pai_id.is_some() || e.aninhada {
            return None;
        }
        if e.escolha.temporaria || e.escolha.texto_de_fora {
            return None;
        }
        let mut intervalos = Vec::new();
        for p in &e.passos {
            let Some(fim) = p.fim else { continue };
            match p.tipo {
                TipoPasso::Pensamento => intervalos.push((p.inicio, fim)),
                TipoPasso::Ferramenta
                    if p.ferramenta().is_none_or(|f| f.nome != "humano.perguntar") =>
                {
                    intervalos.push((p.inicio, fim));
                }
                _ => {}
            }
        }
        Some(Tempo {
            id: e.id.clone(),
            conversa: e.conversa_id.clone(),
            tarefa: e.tarefa.clone(),
            criada_em: e.criada_em,
            segundos: segundos_ativos(intervalos),
        })
    }
}

fn segundos_ativos(intervalos: Vec<Intervalo>) -> f64 {
    let mut ordenados: Vec<_> = intervalos
        .into_iter()
        .filter(|(inicio, fim)| fim >= inicio)
        .collect();
    ordenados.sort_by_key(|(inicio, _)| *inicio);
    let mut total = 0;
    let mut atual: Option<Intervalo> = None;
    for (inicio, fim) in ordenados {
        match &mut atual {
            Some((_, fim_atual)) if &inicio <= fim_atual => {
                if fim > *fim_atual {
                    *fim_atual = fim;
                }
            }
            _ => {
                if let Some((inicio_atual, fim_atual)) = atual.take() {
                    total += (fim_atual - inicio_atual).num_milliseconds();
                }
                atual = Some((inicio, fim));
            }
        }
    }
    if let Some((inicio, fim)) = atual {
        total += (fim - inicio).num_milliseconds();
    }
    total as f64 / 1000.0
}

/// O que o resumo do mês precisa de uma execução gravada.
#[derive(Debug, Clone, PartialEq)]
pub struct Contadores {
    pub id: String,
    pub bot: String,
    pub conversa: Option<String>,
    /// RFC 3339.
    pub criada_em: String,
    pub tarefa: String,
    pub custo_usd: f64,
}

pub struct Banco {
    conn: Mutex<Connection>,
    /// Há versão antiga com senha no `-wal`, e o último [`Banco::apagar_rastros`] não
    /// conseguiu (outro programa lia o banco). A próxima gravação tenta de novo.
    rastros: AtomicBool,
    /// 334: tira as imagens das ferramentas quando a execução termina.
    sem_imagens_no_fim: AtomicBool,
}

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS execucoes (
  id TEXT PRIMARY KEY,
  bot TEXT NOT NULL,
  conversa_id TEXT,
  estado TEXT NOT NULL,
  origem_id TEXT,
  origem_passo INTEGER,
  corpo_json TEXT NOT NULL,
  criada_em TEXT NOT NULL,
  atualizada_em TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS execucoes_atualizada ON execucoes(atualizada_em);
CREATE TABLE IF NOT EXISTS checkpoints (
  execucao_id TEXT NOT NULL,
  passo INTEGER NOT NULL,
  corpo_json TEXT NOT NULL,
  criado_em TEXT NOT NULL,
  PRIMARY KEY (execucao_id, passo)
);
CREATE TABLE IF NOT EXISTS efeitos (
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
CREATE TABLE IF NOT EXISTS eventos (
  execucao_id TEXT NOT NULL,
  seq INTEGER NOT NULL,
  corpo_json TEXT NOT NULL,
  PRIMARY KEY (execucao_id, seq)
);
CREATE TABLE IF NOT EXISTS orientacoes (
  chave TEXT PRIMARY KEY,
  execucao_id TEXT NOT NULL,
  texto TEXT NOT NULL,
  criada_em TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS orientacoes_execucao ON orientacoes(execucao_id);
CREATE TABLE IF NOT EXISTS citados (
  lugar TEXT NOT NULL,
  fonte TEXT NOT NULL,
  execucao_id TEXT NOT NULL,
  PRIMARY KEY (lugar, fonte, execucao_id)
) WITHOUT ROWID;
";

/// Versão do esquema. A 2 (fase F16) põe `tenant` e `dono` em cada execução.
/// A 3 (72.5) põe a `ficha` de posse: só quem tem a ficha atual grava.
/// A 4 (F39.105) tira do disco as prévias de aprovação que versões antigas gravaram.
const VERSAO: i64 = 4;

/// O evento de aprovação pendente sem as prévias, que mostram o arquivo da pessoa: elas só
/// vivem na memória, e quem religa a execução as refaz. `None`: nada a tirar.
fn sem_previas(evento: &Value) -> Option<Value> {
    if evento["name"] != crate::agui::APROVACAO_PENDENTE {
        return None;
    }
    evento.pointer("/value/previas")?;
    let mut limpo = evento.clone();
    limpo.get_mut("value")?.as_object_mut()?.remove("previas");
    Some(limpo)
}

/// As prévias que versões antigas gravaram, nas três tabelas que já as guardaram.
const TIRAR_PREVIAS: &str = "
UPDATE eventos SET corpo_json = json_remove(corpo_json, '$.value.previas')
 WHERE CASE WHEN corpo_json LIKE '%zylos.aprovacao_pendente%' AND json_valid(corpo_json)
            THEN json_type(corpo_json, '$.value.previas') IS NOT NULL ELSE 0 END;
UPDATE execucoes SET corpo_json = json_remove(corpo_json, '$.previas')
 WHERE CASE WHEN corpo_json LIKE '%\"previas\"%' AND json_valid(corpo_json)
            THEN json_type(corpo_json, '$.previas') IS NOT NULL ELSE 0 END;
UPDATE checkpoints SET corpo_json = json_remove(corpo_json, '$.previas')
 WHERE CASE WHEN corpo_json LIKE '%\"previas\"%' AND json_valid(corpo_json)
            THEN json_type(corpo_json, '$.previas') IS NOT NULL ELSE 0 END;
";

/// Leva um banco de qualquer versão anterior até [`VERSAO`]. Bancos antigos ficam com tudo
/// no tenant `local` e no dono `local:dono`, que é quem usa o modo local sem login. Devolve
/// se tirou algo do banco, e aí o `-wal` também precisa ser limpo.
fn migrar(c: &Connection) -> Result<bool, rusqlite::Error> {
    let versao: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if versao >= VERSAO {
        return Ok(false);
    }
    let tem = |coluna: &str| -> Result<bool, rusqlite::Error> {
        c.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('execucoes') WHERE name = ?1",
            params![coluna],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
    };
    let tx = c.unchecked_transaction()?;
    if !tem("tenant")? {
        tx.execute_batch("ALTER TABLE execucoes ADD COLUMN tenant TEXT NOT NULL DEFAULT 'local';")?;
    }
    if !tem("dono")? {
        tx.execute_batch(
            "ALTER TABLE execucoes ADD COLUMN dono TEXT NOT NULL DEFAULT 'local:dono';",
        )?;
    }
    if !tem("ficha")? {
        tx.execute_batch("ALTER TABLE execucoes ADD COLUMN ficha INTEGER NOT NULL DEFAULT 0;")?;
    }
    let antes = tx.total_changes();
    tx.execute_batch(TIRAR_PREVIAS)?;
    let tirou = tx.total_changes() > antes;
    tx.execute_batch(&format!(
        "CREATE INDEX IF NOT EXISTS execucoes_tenant ON execucoes(tenant, criada_em);
         PRAGMA user_version = {VERSAO};"
    ))?;
    tx.commit()?;
    Ok(tirou)
}

/// Uma execução gravada e os eventos dela.
pub struct Gravada {
    pub execucao: Execucao,
    pub eventos: Vec<Value>,
}

/// Volta ao `synchronous=NORMAL` ao soltar a trava.
struct ConexaoFirme<'a>(std::sync::MutexGuard<'a, Connection>);

impl std::ops::Deref for ConexaoFirme<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.0
    }
}

impl Drop for ConexaoFirme<'_> {
    fn drop(&mut self) {
        if let Err(e) = self.0.pragma_update(None, "synchronous", "NORMAL") {
            tracing::warn!(erro = %e, "o banco segue com synchronous=FULL");
        }
    }
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Result<Banco, ErroBanco> {
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p)?;
        }
        let c = Connection::open(caminho)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;
             PRAGMA secure_delete=ON;",
        )?;
        c.execute_batch(ESQUEMA)?;
        let tirou = migrar(&c)?;
        let banco = Banco {
            conn: Mutex::new(c),
            rastros: AtomicBool::new(false),
            sem_imagens_no_fim: AtomicBool::new(false),
        };
        if tirou {
            banco.apagar_rastros();
        }
        Ok(banco)
    }

    /// Onde o banco está gravado.
    pub fn arquivo(&self) -> Option<std::path::PathBuf> {
        let c = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        c.path().filter(|p| !p.is_empty()).map(Into::into)
    }

    pub fn em_memoria() -> Result<Banco, ErroBanco> {
        let c = Connection::open_in_memory()?;
        c.execute_batch(ESQUEMA)?;
        migrar(&c)?;
        Ok(Banco {
            conn: Mutex::new(c),
            rastros: AtomicBool::new(false),
            sem_imagens_no_fim: AtomicBool::new(false),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        // Um pânico com o lock na mão não estraga o SQLite; segue com o que há.
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// F78.7: trocar a senha na linha não a tira do arquivo: a versão antiga fica no `-wal`
    /// até ele ser reaproveitado. Leva tudo para o banco e zera o `-wal`; o que sai do banco
    /// é apagado de fato pelo `secure_delete`.
    pub fn apagar_rastros(&self) {
        let feito = self
            .conn()
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
                r.get::<_, i64>(0)
            });
        let sobrou = !matches!(feito, Ok(0));
        if sobrou {
            tracing::warn!("o banco de execuções estava em uso: limpo o -wal na próxima gravação");
        }
        self.rastros.store(sobrou, Ordering::Relaxed);
    }

    /// Grava a execução e o checkpoint do passo atual.
    pub fn salvar(&self, e: &Execucao) -> Result<(), ErroBanco> {
        let trocou = self.gravar(e)?;
        if trocou || self.rastros.load(Ordering::Relaxed) {
            self.apagar_rastros();
        }
        Ok(())
    }

    /// 334: daqui em diante, as imagens que as ferramentas devolvem saem do banco quando a
    /// execução termina. As das execuções que já tinham terminado ficam.
    pub fn nao_guardar_imagens(&self) {
        self.sem_imagens_no_fim.store(true, Ordering::Relaxed);
    }

    /// `true` quando uma versão já gravada tinha a senha, ou imagens, e foi trocada.
    fn gravar(&self, e: &Execucao) -> Result<bool, ErroBanco> {
        // O JSON da execução já sai sem o que foi digitado em campo de senha.
        let mut corpo = serde_json::to_string(e)?;
        let tirar_imagens = e.estado.terminou() && self.sem_imagens_no_fim.load(Ordering::Relaxed);
        if tirar_imagens {
            corpo = sem_imagens(&corpo)?.unwrap_or(corpo);
        }
        let estado = serde_json::to_value(e.estado)?;
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let mudou = tx.execute(
            "INSERT INTO execucoes (id, bot, conversa_id, estado, origem_id, origem_passo, corpo_json, criada_em, atualizada_em, tenant, dono, ficha)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET estado = excluded.estado, corpo_json = excluded.corpo_json,
               atualizada_em = excluded.atualizada_em
             WHERE execucoes.tenant = excluded.tenant AND execucoes.ficha = excluded.ficha",
            params![
                e.id,
                e.bot,
                e.conversa_id,
                estado.as_str().unwrap_or_default(),
                e.origem.as_ref().map(|o| o.execucao_id.clone()),
                e.origem.as_ref().map(|o| o.passo),
                corpo,
                e.criada_em.to_rfc3339(),
                e.atualizada_em.to_rfc3339(),
                e.tenant,
                e.dono,
                e.ficha,
            ],
        )?;
        // F16/72.5: o UPDATE do conflito não casou. Se o tenant gravado difere, é outro tenant;
        // se é o mesmo, a ficha mudou e outro processo assumiu a execução.
        if mudou == 0 {
            let gravado: Option<String> = tx
                .query_row(
                    "SELECT tenant FROM execucoes WHERE id = ?1",
                    params![e.id],
                    |r| r.get(0),
                )
                .optional()?;
            return Err(match gravado {
                Some(t) if t != e.tenant => ErroBanco::OutroTenant(e.id.clone()),
                _ => ErroBanco::PerdeuPosse(e.id.clone()),
            });
        }
        // Antes do checkpoint de agora, que pode ficar no lugar de um com a senha.
        let mut trocou = esconder_nos_antigos(&tx, &e.id, &e.valores_secretos)?;
        if tirar_imagens {
            trocou |= tirar_imagens_dos_passos(&tx, &e.id)?;
        }
        tx.execute(
            "INSERT OR REPLACE INTO checkpoints (execucao_id, passo, corpo_json, criado_em) VALUES (?1, ?2, ?3, ?4)",
            params![e.id, e.passos.len() as i64, corpo, chrono::Utc::now().to_rfc3339()],
        )?;
        if e.estado.terminou() {
            tx.execute(
                "DELETE FROM orientacoes WHERE execucao_id = ?1",
                params![e.id],
            )?;
            for (_, t) in e.origens.citados().filter(|(_, t)| !t.id.is_empty()) {
                tx.execute(
                    "INSERT OR IGNORE INTO citados (lugar, fonte, execucao_id) VALUES (?1, ?2, ?3)",
                    params![t.lugar, t.id, e.id],
                )?;
            }
        } else {
            for chave in &e.orientacoes_recebidas {
                tx.execute("DELETE FROM orientacoes WHERE chave = ?1", params![chave])?;
            }
        }
        tx.commit()?;
        Ok(trocou)
    }

    /// Tira as imagens que as ferramentas devolveram das execuções terminadas entre `desde` e
    /// `ate`: a conversa e cada checkpoint guardam uma cópia. O que a pessoa anexou fica.
    /// Devolve quantas execuções mudaram.
    pub fn apagar_imagens(
        &self,
        desde: Option<chrono::DateTime<chrono::Utc>>,
        ate: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize, ErroBanco> {
        let ids: Vec<String> = {
            let c = self.conn();
            let mut q = c.prepare(
                "SELECT id, estado FROM execucoes WHERE atualizada_em >= ?1 AND atualizada_em < ?2",
            )?;
            let linhas = q.query_map(
                params![
                    desde.map(|d| d.to_rfc3339()).unwrap_or_default(),
                    ate.to_rfc3339()
                ],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )?;
            linhas
                .filter_map(Result::ok)
                .filter(|(_, estado)| estado_terminou(estado))
                .map(|(id, _)| id)
                .collect()
        };
        let mut mudaram = 0;
        for id in ids {
            // A trava é por execução, para não segurar quem está trabalhando.
            let c = self.conn();
            let tx = c.unchecked_transaction()?;
            let mut mudou = false;
            // Pode ter sido retomada depois da lista.
            let lida: Option<(String, String)> = tx
                .query_row(
                    "SELECT corpo_json, estado FROM execucoes WHERE id = ?1 AND atualizada_em < ?2",
                    params![id, ate.to_rfc3339()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((corpo, _)) = lida.filter(|(_, estado)| estado_terminou(estado)) else {
                continue;
            };
            if let Some(limpo) = sem_imagens(&corpo)? {
                tx.execute(
                    "UPDATE execucoes SET corpo_json = ?2 WHERE id = ?1",
                    params![id, limpo],
                )?;
                mudou = true;
            }
            mudou |= tirar_imagens_dos_passos(&tx, &id)?;
            tx.commit()?;
            mudaram += usize::from(mudou);
        }
        if mudaram > 0 {
            self.apagar_rastros();
        }
        Ok(mudaram)
    }

    /// A conexão com `synchronous=FULL` enquanto a trava está presa (72.2). No WAL o normal
    /// perde as últimas gravações numa queda de energia: para um checkpoint tudo bem, para o
    /// registro de um pagamento não.
    fn conn_firme(&self) -> Result<ConexaoFirme<'_>, rusqlite::Error> {
        let c = self.conn();
        c.pragma_update(None, "synchronous", "FULL")?;
        Ok(ConexaoFirme(c))
    }

    /// 72.5: assume a execução para continuar. Só um ganha: ela precisa estar num dos
    /// `estados`, no mesmo ponto e com a ficha que quem chama leu. Devolve a ficha nova, ou
    /// `None` se outro chegou antes.
    pub fn assumir(
        &self,
        e: &Execucao,
        estados: &[EstadoExecucao],
    ) -> Result<Option<i64>, ErroBanco> {
        let nomes: Vec<String> = estados
            .iter()
            .filter_map(|s| match serde_json::to_value(s) {
                Ok(serde_json::Value::String(s)) => Some(s),
                _ => None,
            })
            .collect();
        let ficha = self
            .conn()
            .query_row(
                "UPDATE execucoes SET ficha = ficha + 1
                 WHERE id = ?1 AND tenant = ?2 AND ficha = ?3
                   AND estado IN (SELECT value FROM json_each(?4))
                   AND (SELECT COALESCE(MAX(passo), 0) FROM checkpoints
                        WHERE execucao_id = execucoes.id) = ?5
                 RETURNING ficha",
                params![
                    e.id,
                    e.tenant,
                    e.ficha,
                    serde_json::to_string(&nomes)?,
                    e.passos.len() as i64,
                ],
                |r| r.get(0),
            )
            .optional()?;
        Ok(ficha)
    }

    /// Custo de cada execução do tenant criada desde `desde` (id e US$), lido do corpo gravado.
    /// Serve à cota diária: as execuções que já saíram da memória também contam.
    pub fn custos_desde(
        &self,
        tenant: &str,
        desde: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<(String, f64)>, ErroBanco> {
        let c = self.conn();
        let mut q = c.prepare(
            "SELECT id, corpo_json FROM execucoes WHERE tenant = ?1 AND criada_em >= ?2",
        )?;
        let linhas = q.query_map(params![tenant, desde.to_rfc3339()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut v = Vec::new();
        for l in linhas {
            let (id, corpo) = l?;
            let custo = serde_json::from_str::<Value>(&corpo)
                .ok()
                .and_then(|j| j.pointer("/gasto/custo_usd").and_then(Value::as_f64))
                .unwrap_or(0.0);
            v.push((id, custo));
        }
        Ok(v)
    }

    /// O tempo de trabalho de cada execução do tenant criada desde `desde`, inclusive das
    /// que já saíram da memória ("O que automatizar", F47.2).
    pub fn tempos_desde(
        &self,
        tenant: &str,
        dono: &str,
        desde: DateTime<Utc>,
    ) -> Result<Vec<Tempo>, ErroBanco> {
        let c = self.conn();
        // A conta dos passos fica no SQLite: o corpo traz também a conversa inteira.
        let mut q = c.prepare(
            "WITH e AS (
                 SELECT id, conversa_id, criada_em,
                        CASE WHEN json_valid(corpo_json) THEN corpo_json ELSE '{}' END AS corpo
                 FROM execucoes
                 WHERE tenant = ?1 AND dono = ?2 AND criada_em >= ?3
                   AND estado IN ('concluida', 'falhou', 'cancelada')
             )
             SELECT e.id, e.conversa_id, e.criada_em, json_extract(e.corpo, '$.tarefa'),
                    json_extract(p.value, '$.inicio'), json_extract(p.value, '$.fim')
             FROM e LEFT JOIN json_each(e.corpo, '$.passos') p
               ON json_extract(p.value, '$.fim') IS NOT NULL
              AND (json_extract(p.value, '$.tipo') = 'pensamento'
                   OR (json_extract(p.value, '$.tipo') = 'ferramenta'
                       AND json_extract(p.value, '$.detalhe.nome') IS NOT 'humano.perguntar'))
             WHERE json_extract(e.corpo, '$.tarefa') IS NOT NULL
               AND json_extract(e.corpo, '$.pai_id') IS NULL
               AND json_extract(e.corpo, '$.aninhada') IS NOT 1
               AND json_extract(e.corpo, '$.escolha.temporaria') IS NOT 1
               AND json_extract(e.corpo, '$.escolha.texto_de_fora') IS NOT 1
             ORDER BY e.criada_em, e.id",
        )?;
        let data = |t: String| DateTime::parse_from_rfc3339(&t).map(|d| d.with_timezone(&Utc));
        let mut achados: Vec<(Tempo, Vec<Intervalo>)> = Vec::new();
        let mut linhas = q.query(params![tenant, dono, desde.to_rfc3339()])?;
        while let Some(r) = linhas.next()? {
            let id: String = r.get(0)?;
            if achados.last().is_none_or(|(t, _)| t.id != id) {
                let Ok(criada_em) = data(r.get(2)?) else {
                    continue;
                };
                let tempo = Tempo {
                    id,
                    conversa: r.get(1)?,
                    tarefa: r.get(3)?,
                    criada_em,
                    segundos: 0.0,
                };
                achados.push((tempo, Vec::new()));
            }
            let (inicio, fim): (Option<String>, Option<String>) = (r.get(4)?, r.get(5)?);
            if let (Some(Ok(inicio)), Some(Ok(fim)), Some((_, intervalos))) =
                (inicio.map(data), fim.map(data), achados.last_mut())
            {
                intervalos.push((inicio, fim));
            }
        }
        Ok(achados
            .into_iter()
            .map(|(t, intervalos)| Tempo {
                segundos: segundos_ativos(intervalos),
                ..t
            })
            .collect())
    }

    /// Os contadores de cada execução do tenant criada desde `desde`, inclusive das que já
    /// saíram da memória ("Meu mês", F47.7).
    pub fn contadores_desde(
        &self,
        tenant: &str,
        desde: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<Contadores>, ErroBanco> {
        let c = self.conn();
        let mut q = c.prepare(
            "SELECT id, bot, conversa_id, criada_em, json_extract(corpo_json, '$.tarefa'),
                    json_extract(corpo_json, '$.gasto.custo_usd')
             FROM execucoes
             WHERE tenant = ?1 AND criada_em >= ?2 AND json_valid(corpo_json)",
        )?;
        let linhas = q.query_map(params![tenant, desde.to_rfc3339()], |r| {
            Ok(Contadores {
                id: r.get(0)?,
                bot: r.get(1)?,
                conversa: r.get(2)?,
                criada_em: r.get(3)?,
                tarefa: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                custo_usd: r.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
            })
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    /// Já há uma execução gravada com este id (de qualquer tenant)?
    pub fn existe(&self, id: &str) -> Result<bool, ErroBanco> {
        let n: i64 = self.conn().query_row(
            "SELECT COUNT(*) FROM execucoes WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// A execução terminada mais nova do tenant e do dono, com `id` ou
    /// `conversa_id` igual a `chave`. `None` quando não há nenhuma.
    pub fn ultima_de(
        &self,
        tenant: &str,
        dono: &str,
        chave: &str,
    ) -> Result<Option<Execucao>, ErroBanco> {
        let linha = self.conn().query_row(
            "SELECT corpo_json FROM execucoes
             WHERE tenant = ?1 AND dono = ?2
               AND (id = ?3 OR conversa_id = ?3)
               AND estado IN ('concluida', 'falhou', 'cancelada')
             ORDER BY atualizada_em DESC LIMIT 1",
            params![tenant, dono, chave],
            |r| r.get::<_, String>(0),
        );
        match linha {
            Ok(corpo) => Ok(Some(serde_json::from_str(&corpo)?)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Grava eventos AG-UI, cada um com a sua posição (0 = primeiro). As prévias de aprovação
    /// ficam de fora (F39.105): é a única porta dos eventos para o disco.
    pub fn salvar_eventos(&self, id: &str, eventos: &[(usize, Value)]) -> Result<(), ErroBanco> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        for (i, ev) in eventos {
            let corpo = sem_previas(ev).as_ref().unwrap_or(ev).to_string();
            tx.execute(
                "INSERT OR REPLACE INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params![id, *i as i64, corpo],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// As `limite` execuções mais recentes, com eventos.
    pub fn carregar(&self, limite: usize) -> Result<Vec<Gravada>, ErroBanco> {
        self.carregar_onde(None, limite)
    }

    /// As `limite` execuções mais recentes de um tenant, com eventos.
    pub fn carregar_do_tenant(
        &self,
        tenant: &str,
        limite: usize,
    ) -> Result<Vec<Gravada>, ErroBanco> {
        self.carregar_onde(Some(tenant), limite)
    }

    fn carregar_onde(
        &self,
        tenant: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Gravada>, ErroBanco> {
        let c = self.conn();
        let mut q = c.prepare(
            "SELECT corpo_json, tenant, dono, ficha FROM execucoes WHERE ?1 IS NULL OR tenant = ?1
             ORDER BY atualizada_em DESC LIMIT ?2",
        )?;
        let corpos: Vec<(String, String, String, i64)> = q
            .query_map(params![tenant, limite as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<Result<_, _>>()?;
        let mut ev =
            c.prepare("SELECT corpo_json FROM eventos WHERE execucao_id = ?1 ORDER BY seq")?;
        let mut v = Vec::new();
        for (corpo, tenant, dono, ficha) in corpos {
            let Ok(mut execucao) = serde_json::from_str::<Execucao>(&corpo) else {
                tracing::warn!("execução gravada ilegível; ignorada");
                continue;
            };
            // As colunas mandam: uma execução gravada antes da v2 não traz os campos no JSON.
            execucao.tenant = tenant;
            execucao.dono = dono;
            execucao.ficha = ficha;
            let eventos = ev
                .query_map(params![execucao.id], |r| r.get::<_, String>(0))?
                .filter_map(|s| s.ok().and_then(|s| serde_json::from_str(&s).ok()))
                .collect();
            v.push(Gravada { execucao, eventos });
        }
        v.reverse();
        Ok(v)
    }

    /// F110.5: as execuções terminadas do tenant cuja resposta citou esta fonte, da mais nova
    /// para a mais velha.
    pub fn que_citaram(
        &self,
        tenant: &str,
        lugar: &str,
        fonte: &str,
    ) -> Result<Vec<Execucao>, ErroBanco> {
        let c = self.conn();
        let mut q = c.prepare(
            "SELECT e.corpo_json FROM citados c JOIN execucoes e ON e.id = c.execucao_id
             WHERE c.lugar = ?1 AND c.fonte = ?2 AND e.tenant = ?3
             ORDER BY e.criada_em DESC",
        )?;
        let corpos = q.query_map(params![lugar, fonte, tenant], |l| l.get::<_, String>(0))?;
        let mut v = Vec::new();
        for corpo in corpos {
            v.push(serde_json::from_str(&corpo?)?);
        }
        Ok(v)
    }

    /// Troca o texto guardado das execuções terminadas do tenant, onde `troca` devolver o novo.
    /// Devolve quantas mudaram; com `aplicar` falso, só conta.
    pub fn reescrever(
        &self,
        tenant: &str,
        troca: &dyn Fn(&str) -> Option<String>,
        aplicar: bool,
    ) -> Result<usize, ErroBanco> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let ids: Vec<String> = tx
            .prepare(
                "SELECT id FROM execucoes
                 WHERE tenant = ?1 AND estado IN ('concluida','falhou','cancelada')",
            )?
            .query_map([tenant], |l| l.get(0))?
            .collect::<Result<_, _>>()?;
        let mut mudaram = 0;
        for id in ids {
            let mut mudou = false;
            for (tabela, chave, coluna) in [
                ("execucoes", "id", "corpo_json"),
                ("checkpoints", "execucao_id", "corpo_json"),
                ("eventos", "execucao_id", "corpo_json"),
                ("efeitos", "execucao_id", "resultado_json"),
            ] {
                let textos: Vec<(i64, String)> = tx
                    .prepare_cached(&format!(
                        "SELECT rowid, {coluna} FROM {tabela}
                         WHERE {chave} = ?1 AND {coluna} IS NOT NULL"
                    ))?
                    .query_map([&id], |l| Ok((l.get(0)?, l.get(1)?)))?
                    .collect::<Result<_, _>>()?;
                for (n, texto) in textos {
                    if let Some(novo) = troca(&texto) {
                        mudou = true;
                        tx.execute(
                            &format!("UPDATE {tabela} SET {coluna} = ?2 WHERE rowid = ?1"),
                            params![n, novo],
                        )?;
                    }
                }
            }
            mudaram += usize::from(mudou);
        }
        // Sem o commit, a transação se desfaz sozinha.
        if aplicar {
            tx.commit()?;
        }
        Ok(mudaram)
    }

    /// As orientações da execução que ainda não entraram na conversa, na ordem de chegada.
    pub fn orientacoes(&self, execucao: &str) -> Result<Vec<ItemFila>, ErroBanco> {
        let c = self.conn();
        let mut q = c.prepare(
            "SELECT chave, texto, criada_em FROM orientacoes WHERE execucao_id = ?1 ORDER BY rowid",
        )?;
        let itens = q
            .query_map(params![execucao], |r| {
                Ok(ItemFila {
                    // Só vale dentro de um processo: a fila dá outro.
                    id: 0,
                    chave: r.get(0)?,
                    texto: r.get(1)?,
                    criada_em: r
                        .get::<_, String>(2)?
                        .parse()
                        .unwrap_or_else(|_| chrono::Utc::now()),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(itens)
    }

    /// O checkpoint de uma execução depois de `passo` passos (o mais próximo abaixo, se não
    /// houver exatamente esse).
    pub fn checkpoint(&self, id: &str, passo: u32) -> Result<Option<Execucao>, ErroBanco> {
        let c = self.conn();
        let corpo: Option<String> = c
            .query_row(
                "SELECT corpo_json FROM checkpoints WHERE execucao_id = ?1 AND passo <= ?2 ORDER BY passo DESC LIMIT 1",
                params![id, passo as i64],
                |r| r.get(0),
            )
            .optional()?;
        Ok(match corpo {
            Some(c) => {
                let mut execucao: Execucao = serde_json::from_str(&c)?;
                // O checkpoint serve para bifurcar: nasce sem posse, a ficha é 0.
                execucao.ficha = 0;
                Some(execucao)
            }
            None => None,
        })
    }

    /// Apaga checkpoints intermediários de execuções terminadas há mais de `dias` (o último fica).
    pub fn limpar(&self, dias: i64) -> Result<usize, ErroBanco> {
        let corte = (chrono::Utc::now() - chrono::Duration::days(dias)).to_rfc3339();
        let c = self.conn();
        let n = c.execute(
            "DELETE FROM checkpoints WHERE execucao_id IN (
               SELECT id FROM execucoes WHERE atualizada_em < ?1 AND estado IN ('concluida','falhou','cancelada'))
             AND passo < (SELECT MAX(passo) FROM checkpoints c2 WHERE c2.execucao_id = checkpoints.execucao_id)",
            params![corte],
        )?;
        Ok(n)
    }
}

impl DepositoFila for Banco {
    /// A que chega quando a execução acabou de terminar não tem mais para onde ir.
    fn guardar(&self, execucao: &str, item: &ItemFila) -> Result<(), String> {
        self.conn_firme()
            .and_then(|c| {
                c.execute(
                    "INSERT INTO orientacoes (chave, execucao_id, texto, criada_em)
                     SELECT ?1, ?2, ?3, ?4 WHERE NOT EXISTS (
                       SELECT 1 FROM execucoes
                       WHERE id = ?2 AND estado IN ('concluida','falhou','cancelada'))",
                    params![
                        item.chave,
                        execucao,
                        item.texto,
                        item.criada_em.to_rfc3339()
                    ],
                )
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn apagar(&self, chave: &str) -> Result<(), String> {
        self.conn()
            .execute("DELETE FROM orientacoes WHERE chave = ?1", params![chave])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// O livro de efeitos (F32.4) no mesmo SQLite das execuções: a reivindicação e o checkpoint
/// sobrevivem juntos a um `kill -9`.
impl crate::efeitos::LivroEfeitos for Banco {
    fn reivindicar(
        &self,
        chave: &str,
        execucao: &str,
        id_chamada: &str,
        ferramenta: &str,
    ) -> Result<crate::efeitos::Reivindicacao, String> {
        use crate::efeitos::{resultado_de_json, EstadoEfeito, Reivindicacao};
        let agora = chrono::Utc::now().to_rfc3339();
        let c = self.conn_firme().map_err(|x| x.to_string())?;
        let e = |x: rusqlite::Error| x.to_string();
        // Atômico: INSERT que não sobrescreve, ou UPDATE condicionado a `liberado`.
        let inseriu = c
            .execute(
                "INSERT INTO efeitos (chave, execucao_id, id_chamada, ferramenta, estado, tentativas, criado_em, atualizado_em)
                 VALUES (?1, ?2, ?3, ?4, 'em_andamento', 1, ?5, ?5) ON CONFLICT(chave) DO NOTHING",
                params![chave, execucao, id_chamada, ferramenta, agora],
            )
            .map_err(e)?;
        if inseriu == 1 {
            return Ok(Reivindicacao::Nova);
        }
        let reabriu = c
            .execute(
                "UPDATE efeitos SET estado = 'em_andamento', tentativas = tentativas + 1, atualizado_em = ?2
                 WHERE chave = ?1 AND estado = 'liberado'",
                params![chave, agora],
            )
            .map_err(e)?;
        if reabriu == 1 {
            return Ok(Reivindicacao::Nova);
        }
        let (estado, resultado): (String, Option<String>) = c
            .query_row(
                "SELECT estado, resultado_json FROM efeitos WHERE chave = ?1",
                params![chave],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(e)?;
        let estado = EstadoEfeito::de_texto(&estado).unwrap_or(EstadoEfeito::ResultadoDesconhecido);
        Ok(match estado {
            EstadoEfeito::Concluido => match resultado
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .as_ref()
                .and_then(resultado_de_json)
            {
                Some(r) => Reivindicacao::Concluida(r),
                None => Reivindicacao::Ocupada(EstadoEfeito::ResultadoDesconhecido),
            },
            outro => Reivindicacao::Ocupada(outro),
        })
    }

    fn concluir(
        &self,
        chave: &str,
        r: &Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta>,
    ) -> Result<(), String> {
        let corpo = crate::efeitos::resultado_para_json(r).to_string();
        self.conn_firme()
            .map_err(|x| x.to_string())?
            .execute(
                "UPDATE efeitos SET estado = 'concluido', resultado_json = ?2, atualizado_em = ?3 WHERE chave = ?1",
                params![chave, corpo, chrono::Utc::now().to_rfc3339()],
            )
            .map(|_| ())
            .map_err(|x| x.to_string())
    }

    fn marcar_desconhecido(&self, chave: &str) -> Result<(), String> {
        self.conn_firme()
            .map_err(|x| x.to_string())?
            .execute(
                "UPDATE efeitos SET estado = 'resultado_desconhecido', atualizado_em = ?2
                 WHERE chave = ?1 AND estado <> 'concluido'",
                params![chave, chrono::Utc::now().to_rfc3339()],
            )
            .map(|_| ())
            .map_err(|x| x.to_string())
    }

    fn liberar(&self, chave: &str) -> Result<(), String> {
        self.conn_firme()
            .map_err(|x| x.to_string())?
            .execute(
                "UPDATE efeitos SET estado = 'liberado', atualizado_em = ?2
                 WHERE chave = ?1 AND estado <> 'concluido'",
                params![chave, chrono::Utc::now().to_rfc3339()],
            )
            .map(|_| ())
            .map_err(|x| x.to_string())
    }

    fn consultar(&self, chave: &str) -> Result<Option<crate::efeitos::RegistroEfeito>, String> {
        self.conn()
            .query_row(
                "SELECT estado, resultado_json, tentativas FROM efeitos WHERE chave = ?1",
                params![chave],
                |r| {
                    let estado: String = r.get(0)?;
                    let resultado: Option<String> = r.get(1)?;
                    let tentativas: i64 = r.get(2)?;
                    Ok(crate::efeitos::RegistroEfeito {
                        chave: chave.to_string(),
                        estado: crate::efeitos::EstadoEfeito::de_texto(&estado)
                            .unwrap_or(crate::efeitos::EstadoEfeito::ResultadoDesconhecido),
                        resultado: resultado.and_then(|s| serde_json::from_str(&s).ok()),
                        tentativas: tentativas as u32,
                    })
                },
            )
            .optional()
            .map_err(|x| x.to_string())
    }
}

fn estado_terminou(estado: &str) -> bool {
    serde_json::from_value::<crate::EstadoExecucao>(serde_json::json!(estado))
        .is_ok_and(|e| e.terminou())
}

/// Tira as imagens das ferramentas dos checkpoints da execução. Devolve se algum mudou.
fn tirar_imagens_dos_passos(c: &Connection, id: &str) -> Result<bool, ErroBanco> {
    let passos: Vec<i64> = c
        .prepare("SELECT passo FROM checkpoints WHERE execucao_id = ?1")?
        .query_map(params![id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let mut mudou = false;
    for passo in passos {
        let corpo: String = c.query_row(
            "SELECT corpo_json FROM checkpoints WHERE execucao_id = ?1 AND passo = ?2",
            params![id, passo],
            |r| r.get(0),
        )?;
        if let Some(limpo) = sem_imagens(&corpo)? {
            c.execute(
                "UPDATE checkpoints SET corpo_json = ?3 WHERE execucao_id = ?1 AND passo = ?2",
                params![id, passo, limpo],
            )?;
            mudou = true;
        }
    }
    Ok(mudou)
}

/// O JSON da execução com um aviso no lugar de cada imagem devolvida por ferramenta; `None` se
/// não há nenhuma. Mexe só no JSON, para não perder campo que esta versão não conhece.
fn sem_imagens(corpo: &str) -> Result<Option<String>, ErroBanco> {
    if !corpo.contains(r#""base64""#) {
        return Ok(None);
    }
    let mut v: serde_json::Value = serde_json::from_str(corpo)?;
    let mut mudou = false;
    let mensagens = v["mensagens"].as_array_mut().into_iter().flatten();
    for m in mensagens.filter(|m| m["papel"] == "resultado_ferramenta") {
        for parte in m["partes"].as_array_mut().into_iter().flatten() {
            if parte["tipo"] == "imagem" {
                *parte = serde_json::json!({
                    "tipo": "texto",
                    "texto": "[imagem apagada: passou do prazo de guarda]",
                });
                mudou = true;
            }
        }
    }
    Ok(if mudou {
        Some(serde_json::to_string(&v)?)
    } else {
        None
    })
}

/// F78.7: os checkpoints de antes de o zylos ver que o campo era de senha.
/// Devolve se algum foi trocado.
fn esconder_nos_antigos(c: &Connection, id: &str, segredos: &[String]) -> Result<bool, ErroBanco> {
    let mut trocou = false;
    for s in segredos {
        // Como o valor aparece dentro do JSON; se o pedaço não está lá, nem lê a linha.
        let escrito = serde_json::to_string(s)?;
        let dentro = &escrito[1..escrito.len() - 1];
        let achados: Vec<(i64, String)> = c
            .prepare(
                "SELECT passo, corpo_json FROM checkpoints
                 WHERE execucao_id = ?1 AND instr(corpo_json, ?2) > 0",
            )?
            .query_map(params![id, dentro], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for (passo, corpo) in achados {
            let mut antiga: Execucao = serde_json::from_str(&corpo)?;
            antiga.valores_secretos = segredos.to_vec();
            let limpo = serde_json::to_string(&antiga)?;
            // "12" dentro de "2012" é achado, mas não é a senha.
            if limpo == corpo {
                continue;
            }
            trocou = true;
            c.execute(
                "UPDATE checkpoints SET corpo_json = ?3 WHERE execucao_id = ?1 AND passo = ?2",
                params![id, passo, limpo],
            )?;
        }
    }
    Ok(trocou)
}

/// Grava a execução a cada evento que muda o histórico.
pub struct Gravador(pub Arc<Banco>);

/// Como o `Gravador`, mas avisa `ao_perder` quando outro processo assume a execução.
pub struct GravadorComPosse {
    pub banco: Arc<Banco>,
    pub ao_perder: Arc<dyn Fn(&str) + Send + Sync>,
}

/// Grava e devolve `false` se outro processo assumiu a execução.
async fn gravar(banco: Arc<Banco>, ev: &EventoAgente, e: &Execucao) -> bool {
    // Texto e início de passo não mudam nada que precise voltar depois.
    if matches!(
        ev,
        EventoAgente::Texto { .. }
            | EventoAgente::Raciocinio { .. }
            | EventoAgente::PassoIniciado { .. }
    ) {
        return true;
    }
    let copia = e.clone();
    match tokio::task::spawn_blocking(move || banco.salvar(&copia)).await {
        Ok(Err(err)) => {
            tracing::warn!(erro = %err, execucao = %e.id, "não gravou o checkpoint");
            !matches!(err, ErroBanco::PerdeuPosse(_))
        }
        _ => true,
    }
}

#[async_trait]
impl Observador for Gravador {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        gravar(self.0.clone(), ev, e).await;
    }
}

#[async_trait]
impl Observador for GravadorComPosse {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        if !gravar(self.banco.clone(), ev, e).await {
            (self.ao_perder)(&e.id);
        }
    }
}

/// F43.8: vai para o modelo quando uma execução caída continua sozinha.
pub const NOTA_RETOMADA: &str = "O zylos caiu no meio desta execução e voltou. Antes de repetir \
     qualquer ação, confira o que já foi feito (git status/log, PRs e comentários, arquivos \
     gravados, mensagens enviadas) e não repita o que já aconteceu.";

/// Põe a [`NOTA_RETOMADA`] no fim da conversa, sem duplicar em quedas seguidas.
pub fn anotar_retomada(e: &mut Execucao) {
    let nota = Mensagem::usuario(NOTA_RETOMADA);
    if e.mensagens.last() != Some(&nota) {
        e.mensagens.push(nota);
    }
}

/// 72.5: o que fazer com uma execução interrompida, tirado só do diário e do livro de efeitos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rumo {
    Iniciar,
    Retomar,
    Reiniciar,
    PrecisaCompensar,
    PrecisaRevisar,
    Terminal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanoVolta {
    pub rumo: Rumo,
    /// Sem horários: a mesma queda dá sempre o mesmo id.
    pub plano_id: String,
}

/// O que fazer com uma execução que estava rodando quando o processo caiu.
#[derive(Debug, Clone, PartialEq)]
pub enum Retomada {
    /// Nada pendente: chamar o modelo de novo.
    Continuar,
    /// Chamadas sem resultado que podem rodar de novo sem repetir efeito: leituras, efeitos
    /// que não chegaram a começar, efeitos concluídos (o livro devolve o resultado gravado) e
    /// efeitos idempotentes (rodam com a mesma chave).
    Repetir(Vec<ChamadaFerramenta>),
    /// Havia chamada com efeito de resultado desconhecido: parou para uma pessoa confirmar.
    Confirmar,
}

/// 72.5: plano de volta tirado só do diário e do livro de efeitos.
pub fn plano_de_volta(
    e: &Execucao,
    faltam: &[ChamadaFerramenta],
    situacoes: &[(&'static str, bool)],
) -> PlanoVolta {
    // As tentativas de volta e a nota não são avanço: sem isso, cada queda daria um id novo.
    let passos = e.passos.iter().filter(|p| !de_recuperacao(p)).count();
    let rumo = if e.estado == EstadoExecucao::Concluida || e.estado == EstadoExecucao::Falhou {
        Rumo::Terminal
    } else if passos == 0 && faltam.is_empty() {
        Rumo::Iniciar
    } else if faltam.is_empty() {
        Rumo::Retomar
    } else if situacoes
        .iter()
        .any(|(s, _)| *s == "resultado_desconhecido")
    {
        Rumo::PrecisaCompensar
    } else if situacoes.iter().any(|(_, confirmar)| *confirmar) {
        Rumo::PrecisaRevisar
    } else {
        Rumo::Reiniciar
    };
    let nota = Mensagem::usuario(NOTA_RETOMADA);
    let mensagens = e.mensagens.iter().filter(|m| **m != nota).count();
    let lista: Vec<serde_json::Value> = faltam
        .iter()
        .zip(situacoes.iter())
        .map(|(c, (s, _))| json!({"id": c.id, "nome": c.nome, "situacao": s}))
        .collect();
    let plano_id = crate::governanca::hash_canonico(
        &json!({"execucao": e.id, "rumo": rumo, "passos": passos, "mensagens": mensagens, "faltam": lista}),
    );
    PlanoVolta { rumo, plano_id }
}

fn de_recuperacao(p: &crate::Passo) -> bool {
    p.detalhe["recuperacao"] == true
}

/// 72.5: já tentou este plano de volta? Evita o laço de cair e voltar no mesmo ponto.
pub fn ja_tentado(e: &Execucao, plano_id: &str) -> bool {
    e.passos
        .iter()
        .any(|p| de_recuperacao(p) && p.detalhe["plano_id"] == plano_id)
}

/// Chamadas da última resposta do modelo que não têm resultado no histórico.
pub fn sem_resultado(e: &Execucao) -> Vec<ChamadaFerramenta> {
    let Some(pos) = e
        .mensagens
        .iter()
        .rposition(|m| matches!(m, Mensagem::Assistente { .. }))
    else {
        return Vec::new();
    };
    let Mensagem::Assistente { chamadas, .. } = &e.mensagens[pos] else {
        return Vec::new();
    };
    let respondidas: Vec<&str> = e.mensagens[pos + 1..]
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { id_chamada, .. } => Some(id_chamada.as_str()),
            _ => None,
        })
        .collect();
    chamadas
        .iter()
        .filter(|c| !respondidas.contains(&c.id.as_str()))
        .cloned()
        .collect()
}

/// Situação de uma chamada com efeito na retomada (vai para o passo de recuperação).
fn situacao(
    e: &Execucao,
    c: &ChamadaFerramenta,
    ferramentas: &Registro,
    livro: Option<&dyn LivroEfeitos>,
) -> (&'static str, bool) {
    // Ferramenta que não está no registro agora (servidor MCP fora do ar, integração
    // desligada) conta como "com efeito": não dá para saber se repetir é seguro.
    let Some(p) = ferramentas.perfil(&c.nome) else {
        return ("ferramenta_ausente", true);
    };
    if p.efeito.so_le() {
        return ("leitura", false);
    }
    // Só escrita externa e irreversível passam pelo livro; escrita local continua pedindo
    // confirmação, como antes do F32.4.
    if !matches!(p.efeito, Efeito::EscritaExterna | Efeito::Irreversivel) {
        return ("sem_livro", true);
    }
    let falta_aprovar = crate::precisa_aprovacao_no(p, &e.aprovacao, ferramentas)
        && !e.aprovadas.contains(&p.assinatura(&c.argumentos));
    // O que vai (re)começar sem aprovação válida volta para a pessoa.
    let comecar = |nome| {
        if falta_aprovar {
            ("aguardando_aprovacao", true)
        } else {
            (nome, false)
        }
    };
    // O livro vem antes da aprovação: efeito já concluído não pede de novo, mesmo com as
    // aprovações descartadas pela queda (76.1).
    let Some(l) = livro else {
        return if falta_aprovar {
            ("aguardando_aprovacao", true)
        } else {
            ("sem_livro", true)
        };
    };
    let k = efeitos::chave(&e.id, c);
    match l.consultar(&k) {
        // A reivindicação vem antes da ferramenta: sem linha, ela nem começou.
        Ok(None) => comecar("nao_comecou"),
        Ok(Some(r)) if r.estado == EstadoEfeito::Concluido => ("concluido", false),
        // Liberada (uma pessoa confirmou) e ainda não reivindicada: também não começou.
        Ok(Some(r)) if r.estado == EstadoEfeito::Liberado => comecar("liberado"),
        Ok(Some(_)) if p.idempotente => {
            if l.liberar(&k).is_ok() {
                comecar("repetir_com_a_mesma_chave")
            } else {
                ("resultado_desconhecido", true)
            }
        }
        Ok(Some(_)) => {
            if let Err(err) = l.marcar_desconhecido(&k) {
                tracing::warn!(erro = %err, chave = %k, "não marcou resultado_desconhecido");
            }
            ("resultado_desconhecido", true)
        }
        Err(_) => ("livro_indisponivel", true),
    }
}

/// Prepara uma execução interrompida (estado `rodando` ou `pendente`) para continuar.
pub fn preparar_retomada(
    e: &mut Execucao,
    ferramentas: &Registro,
    livro: Option<&dyn LivroEfeitos>,
) -> Retomada {
    // A sobreposição vive só em memória; ao reiniciar, as mudanças não aplicadas se perdem.
    if e.espaco_modo == zylos_pensar::bots::ModoEspaco::Sobreposicao {
        let nota = "Retomada em modo sobreposição: as mudanças não aplicadas na execução \
                    anterior se perderam (a sobreposição vive só em memória).";
        tracing::warn!(execucao = %e.id, %nota);
        let i = e.novo_passo(
            TipoPasso::Coordenacao,
            json!({"texto": nota, "recuperacao": true}),
        );
        e.fechar_passo(i);
    }
    let faltam = sem_resultado(e);
    let situacoes: Vec<(&'static str, bool)> = faltam
        .iter()
        .map(|c| situacao(e, c, ferramentas, livro))
        .collect();
    let mut plano = plano_de_volta(e, &faltam, &situacoes);
    let repetido = ja_tentado(e, &plano.plano_id)
        && matches!(plano.rumo, Rumo::Iniciar | Rumo::Retomar | Rumo::Reiniciar);
    if repetido {
        plano.rumo = Rumo::PrecisaRevisar;
    }
    let i = e.novo_passo(
        TipoPasso::Aprovacao,
        json!({
            "recuperacao": true,
            "rumo": plano.rumo,
            "plano_id": plano.plano_id,
            "sem_resultado": faltam.iter().map(|c| &c.nome).collect::<Vec<_>>(),
            "efeitos": faltam
                .iter()
                .zip(&situacoes)
                .filter(|(_, (s, _))| *s != "leitura")
                .map(|(c, (s, _))| json!({"nome": c.nome, "situacao": s}))
                .collect::<Vec<_>>(),
        }),
    );
    e.fechar_passo(i);
    if repetido {
        e.pendentes = faltam;
        e.selos_aprovacao = crate::selo_aprovacao::da_execucao(e);
        e.estado = EstadoExecucao::AguardandoAprovacao;
        e.erro = Some("recuperacao_repetida: o zylos já tentou continuar deste mesmo ponto e caiu de novo; confirme se ele deve tentar outra vez".into());
        e.pedido = Some(crate::pedidos::PedidoHumano::novo(crate::pedidos::TipoPedido::Aprovar, "Confirme a retomada", "O zylos já tentou continuar deste mesmo ponto e caiu de novo. Confirme se ele deve tentar outra vez."));
        return Retomada::Confirmar;
    }
    if faltam.is_empty() {
        return Retomada::Continuar;
    }
    if situacoes.iter().any(|(_, confirmar)| *confirmar) {
        let desconhecido = situacoes
            .iter()
            .any(|(s, _)| *s == "resultado_desconhecido");
        e.pendentes = faltam;
        e.selos_aprovacao = crate::selo_aprovacao::da_execucao(e);
        e.estado = EstadoExecucao::AguardandoAprovacao;
        e.erro = Some(if desconhecido {
            "resultado_desconhecido: o zylos reiniciou no meio de uma chamada com efeito e não \
             sabe se ela terminou; confirme se ela deve rodar de novo"
                .into()
        } else {
            "o zylos reiniciou durante uma chamada com efeito; confirme se ela deve rodar de novo"
                .into()
        });
        Retomada::Confirmar
    } else {
        Retomada::Repetir(faltam)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Passo;
    use crate::PedidoExecucao;
    use zylos_pensar::conversa::Parte;

    fn execucao() -> Execucao {
        Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    #[test]
    fn imagens_antigas_somem_do_banco_e_dos_checkpoints() {
        let banco = Banco::em_memoria().unwrap();
        let imagem = |b: &str| Parte::Imagem {
            mime: "image/png".into(),
            base64: b.into(),
        };
        let mut e = execucao();
        e.mensagens = vec![
            Mensagem::Usuario {
                partes: vec![imagem("ANEXO")],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("print 1"), imagem("TELA")],
                erro: false,
            },
        ];
        let mut aberta = e.clone();
        aberta.id = "aberta".into();
        aberta.estado = crate::EstadoExecucao::Rodando;
        banco.salvar(&aberta).unwrap();
        e.estado = crate::EstadoExecucao::Concluida;
        banco.salvar(&e).unwrap();
        let tem = |id: &str, o_que: &str| -> i64 {
            banco
                .conn()
                .query_row(
                    "SELECT (SELECT count(*) FROM execucoes WHERE id = ?1 AND instr(corpo_json, ?2))
                          + (SELECT count(*) FROM checkpoints WHERE execucao_id = ?1 AND instr(corpo_json, ?2))",
                    params![id, o_que],
                    |r| r.get(0),
                )
                .unwrap()
        };
        let depois = e.atualizada_em + chrono::Duration::hours(1);
        assert_eq!(banco.apagar_imagens(None, e.atualizada_em).unwrap(), 0);
        assert_eq!(tem(&e.id, "TELA"), 2);
        assert_eq!(banco.apagar_imagens(None, depois).unwrap(), 1);
        assert_eq!(tem(&e.id, "TELA"), 0);
        assert_eq!(tem(&e.id, "ANEXO"), 2, "o anexo da pessoa fica");
        assert_eq!(tem("aberta", "TELA"), 2, "a que não terminou fica");
        assert_eq!(banco.apagar_imagens(None, depois).unwrap(), 0);

        // Sem guardar: a imagem vale enquanto a tarefa roda e sai quando ela termina.
        banco.nao_guardar_imagens();
        banco.salvar(&aberta).unwrap();
        assert_eq!(tem("aberta", "TELA"), 2);
        aberta.novo_passo(crate::TipoPasso::Ferramenta, serde_json::json!({}));
        aberta.estado = crate::EstadoExecucao::Cancelada;
        banco.salvar(&aberta).unwrap();
        assert_eq!(tem("aberta", "TELA"), 0);
        assert_eq!(tem("aberta", "ANEXO"), 3);
    }

    #[test]
    fn ultima_de_por_id_e_por_conversa() {
        let banco = Banco::em_memoria().unwrap();
        let mut velha = execucao();
        velha.id = "e-velha".into();
        velha.conversa_id = Some("c-1".into());
        velha.tenant = "t".into();
        velha.dono = "d".into();
        velha.estado = EstadoExecucao::Concluida;
        velha.atualizada_em = Utc::now();
        let mut nova = velha.clone();
        nova.id = "e-nova".into();
        nova.atualizada_em = velha.atualizada_em + chrono::Duration::days(1);
        banco.salvar(&velha).unwrap();
        banco.salvar(&nova).unwrap();
        let achada = banco.ultima_de("t", "d", "e-velha").unwrap().unwrap();
        assert_eq!(achada.id, "e-velha");
        let achada = banco.ultima_de("t", "d", "c-1").unwrap().unwrap();
        assert_eq!(achada.id, "e-nova");
        assert!(banco.ultima_de("t", "outro", "c-1").unwrap().is_none());
    }

    fn chamada(id: &str, nome: &str) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: json!({}),
        }
    }

    /// Ferramenta de mentira com efeito externo, registrada no teste.
    struct Enviar(zylos_ferramentas::Perfil);

    #[async_trait]
    impl zylos_ferramentas::Ferramenta for Enviar {
        fn perfil(&self) -> &zylos_ferramentas::Perfil {
            &self.0
        }
        async fn executar(
            &self,
            _: Value,
            _: &zylos_ferramentas::Contexto,
        ) -> Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta> {
            unreachable!()
        }
    }

    fn registro_com_enviar() -> Registro {
        let mut reg = Registro::com_embutidas();
        reg.registrar(Enviar(zylos_ferramentas::Perfil::novo(
            "email.enviar",
            "e",
            json!({"type": "object"}),
            zylos_ferramentas::Efeito::EscritaExterna,
        )))
        .unwrap();
        reg
    }

    #[test]
    fn livro_de_efeitos_no_sqlite_cumpre_o_contrato_e_sobrevive_a_reabrir() {
        crate::efeitos::testes::contrato(&Banco::em_memoria().unwrap());
        let d = tempfile::tempdir().unwrap();
        let caminho = d.path().join("execucoes.db");
        {
            let b = Banco::abrir(&caminho).unwrap();
            assert_eq!(
                b.reivindicar("k", "e", "c", "f").unwrap(),
                crate::efeitos::Reivindicacao::Nova
            );
        }
        // "Queda": outro processo abre o mesmo arquivo e não consegue reivindicar.
        let b = Banco::abrir(&caminho).unwrap();
        assert_eq!(
            b.reivindicar("k", "e", "c", "f").unwrap(),
            crate::efeitos::Reivindicacao::Ocupada(EstadoEfeito::EmAndamento)
        );
    }

    #[test]
    fn banco_v1_de_verdade_migra_para_v2_sem_perder_nada() {
        let d = tempfile::tempdir().unwrap();
        let caminho = d.path().join("execucoes.db");
        let fixture =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/execucoes_v1.db");
        std::fs::copy(&fixture, &caminho).unwrap();
        {
            let c = Connection::open(&caminho).unwrap();
            let v: i64 = c
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(v, 1, "a fixture tem de ser um banco v1");
        }

        let b = Banco::abrir(&caminho).unwrap();
        let antigas = b.carregar(10).unwrap();
        assert_eq!(antigas.len(), 1);
        let e = &antigas[0].execucao;
        assert_eq!(e.id, "exec-v1-antiga");
        assert_eq!(e.resposta.as_deref(), Some("feito"));
        assert_eq!(
            (e.tenant.as_str(), e.dono.as_str()),
            (TENANT_LOCAL, DONO_LOCAL)
        );

        assert_eq!(antigas[0].eventos.len(), 1);
        assert!(b.checkpoint("exec-v1-antiga", 99).unwrap().is_some());

        let c = b.conn();
        let v: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, VERSAO);
        let indice: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'execucoes_tenant'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(indice, 1);
        drop(c);
        drop(b);
        // Abrir de novo não migra duas vezes.
        assert_eq!(
            Banco::abrir(&caminho).unwrap().carregar(10).unwrap().len(),
            1
        );
    }

    #[test]
    fn previas_gravadas_por_versao_antiga_saem_do_arquivo() {
        const LINHA: &str = "linha-so-do-arquivo-antigo";
        let d = tempfile::tempdir().unwrap();
        let caminho = d.path().join("execucoes.db");
        let e = execucao();
        let evento = json!({
            "type": "CUSTOM", "name": crate::agui::APROVACAO_PENDENTE,
            "value": {"execucaoId": e.id, "previas": {"c1": LINHA}},
        });
        {
            let b = Banco::abrir(&caminho).unwrap();
            b.salvar(&e).unwrap();
            // Como a versão 3 gravava.
            let c = b.conn();
            c.execute(
                "INSERT INTO eventos VALUES (?1, 0, ?2), (?1, 1, 'não é json: zylos.aprovacao_pendente')",
                params![e.id, evento.to_string()],
            )
            .unwrap();
            for tabela in ["execucoes", "checkpoints"] {
                c.execute(
                    &format!("UPDATE {tabela} SET corpo_json = json_set(corpo_json, '$.previas', json_object('c1', ?1))"),
                    params![LINHA],
                )
                .unwrap();
            }
            c.execute_batch("PRAGMA user_version = 3;").unwrap();
        }
        let b = Banco::abrir(&caminho).unwrap();
        for arquivo in std::fs::read_dir(d.path()).unwrap().flatten() {
            let bytes = std::fs::read(arquivo.path()).unwrap();
            assert!(
                !bytes.windows(LINHA.len()).any(|w| w == LINHA.as_bytes()),
                "{:?}",
                arquivo.file_name()
            );
        }
        // O resto do evento e a execução continuam lá.
        let c = b.conn();
        let corpo: String = c
            .query_row("SELECT corpo_json FROM eventos WHERE seq = 0", [], |r| {
                r.get(0)
            })
            .unwrap();
        let corpo: Value = serde_json::from_str(&corpo).unwrap();
        assert_eq!(corpo["value"]["execucaoId"], e.id.as_str());
        drop(c);
        assert!(b.checkpoint(&e.id, 0).is_ok());
    }

    #[test]
    fn cada_tenant_ve_so_as_suas() {
        let b = Banco::em_memoria().unwrap();
        let local = execucao();
        let mut outra = execucao();
        outra.tenant = "acme".into();
        outra.dono = "acme:ana".into();
        b.salvar(&local).unwrap();
        b.salvar(&outra).unwrap();

        let acme = b.carregar_do_tenant("acme", 10).unwrap();
        assert_eq!(acme.len(), 1);
        assert_eq!(acme[0].execucao.id, outra.id);
        assert_eq!(acme[0].execucao.dono, "acme:ana");
        let so_local = b.carregar_do_tenant(TENANT_LOCAL, 10).unwrap();
        assert_eq!(so_local.len(), 1);
        assert_eq!(so_local[0].execucao.id, local.id);
        assert!(b.carregar_do_tenant("ninguem", 10).unwrap().is_empty());
        assert_eq!(b.carregar(10).unwrap().len(), 2);
    }

    #[test]
    fn id_de_outro_tenant_nao_sobrescreve_a_execucao() {
        let b = Banco::em_memoria().unwrap();
        let mut vitima = execucao();
        vitima.resposta = Some("da vítima".into());
        b.salvar(&vitima).unwrap();
        assert!(b.existe(&vitima.id).unwrap());
        assert!(!b.existe("nao-existe").unwrap());
        // Outro tenant grava com o mesmo id: recusado, e nada muda no banco.
        let mut forjada = vitima.clone();
        forjada.tenant = "acme".into();
        forjada.dono = "acme:eva".into();
        forjada.resposta = Some("forjada".into());
        assert!(matches!(b.salvar(&forjada), Err(ErroBanco::OutroTenant(_))));
        let todas = b.carregar(10).unwrap();
        assert_eq!(todas.len(), 1);
        assert_eq!(todas[0].execucao.resposta.as_deref(), Some("da vítima"));
        assert_eq!(todas[0].execucao.tenant, TENANT_LOCAL);
        // O próprio tenant segue atualizando a sua.
        vitima.resposta = Some("nova".into());
        b.salvar(&vitima).unwrap();
        let todas = b.carregar(10).unwrap();
        assert_eq!(todas[0].execucao.resposta.as_deref(), Some("nova"));
    }

    #[test]
    fn orientacao_espera_em_disco_ate_a_conversa_com_ela_ser_gravada() {
        let banco = Arc::new(Banco::em_memoria().unwrap());
        let fila = || crate::fila::FilaOrientacoes::default().com_deposito(banco.clone());
        let mut e = execucao();
        banco.salvar(&e).unwrap();
        let antes = fila();
        for t in ["a", "b", "c", "d"] {
            antes.empurrar(&e.id, t).unwrap();
        }
        let segunda = antes.pendentes(&e.id)[1].id;
        assert!(antes.cancelar(&e.id, segunda));
        // Saiu da fila, mas o zylos caiu antes de gravar: volta.
        let modo = crate::fila::ModoFila::UmPorVez;
        antes.retirar(&e.id, modo);
        let depois = fila();
        depois.repor(&e.id, banco.orientacoes(&e.id).unwrap());
        let textos: Vec<_> = depois
            .pendentes(&e.id)
            .into_iter()
            .map(|i| i.texto)
            .collect();
        assert_eq!(textos, ["a", "c", "d"]);
        // Entrou e foi gravada: não volta mais.
        let entrou = depois.retirar(&e.id, modo).remove(0);
        e.orientacoes_recebidas.push(entrou.chave);
        banco.salvar(&e).unwrap();
        let no_disco: Vec<_> = banco
            .orientacoes(&e.id)
            .unwrap()
            .into_iter()
            .map(|i| i.texto)
            .collect();
        assert_eq!(no_disco, ["c", "d"]);
        e.estado = EstadoExecucao::Concluida;
        banco.salvar(&e).unwrap();
        assert!(banco.orientacoes(&e.id).unwrap().is_empty());
        depois.empurrar(&e.id, "tarde demais").unwrap();
        assert!(banco.orientacoes(&e.id).unwrap().is_empty());
    }

    #[test]
    fn grava_e_carrega() {
        let d = tempfile::tempdir().unwrap();
        let b = Banco::abrir(&d.path().join("x.db")).unwrap();
        let mut e = execucao();
        b.salvar(&e).unwrap();
        e.novo_passo(TipoPasso::Pensamento, json!({}));
        e.estado = EstadoExecucao::Rodando;
        b.salvar(&e).unwrap();
        b.salvar_eventos(
            &e.id,
            &[
                (0, json!({"type": "RUN_STARTED"})),
                (1, json!({"type": "STEP_STARTED"})),
            ],
        )
        .unwrap();
        drop(b);
        let b = Banco::abrir(&d.path().join("x.db")).unwrap();
        let g = b.carregar(10).unwrap();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].execucao.estado, EstadoExecucao::Rodando);
        assert_eq!(g[0].eventos.len(), 2);
        assert_eq!(b.checkpoint(&e.id, 0).unwrap().unwrap().passos.len(), 0);
        assert_eq!(b.checkpoint(&e.id, 9).unwrap().unwrap().passos.len(), 1);
        assert!(b.checkpoint("nada", 1).unwrap().is_none());
    }

    /// 76.1: sem as aprovações (a queda as descartou), o que já concluiu no livro não pede de
    /// novo, e o que ainda vai começar pede.
    #[test]
    fn situacao_sem_aprovacao_segue_o_livro() {
        let reg = registro_com_enviar();
        let e = execucao();
        let c = chamada("x", "email.enviar");
        let livro = Banco::em_memoria().unwrap();
        let ver = || situacao(&e, &c, &reg, Some(&livro));
        assert_eq!(ver(), ("aguardando_aprovacao", true));

        let k = efeitos::chave(&e.id, &c);
        livro.reivindicar(&k, &e.id, "x", "email.enviar").unwrap();
        livro
            .concluir(&k, &Ok(zylos_ferramentas::Saida::texto("ok")))
            .unwrap();
        assert_eq!(ver(), ("concluido", false));
    }

    #[test]
    fn tempos_desde_soma_sem_duplicar_e_ignora_humano_perguntar() {
        let b = Banco::em_memoria().unwrap();
        let mut e = execucao();
        e.tenant = "t1".into();
        e.dono = "d1".into();
        e.estado = EstadoExecucao::Concluida;
        let base = chrono::Utc::now() - chrono::Duration::hours(1);
        let passo = |numero: u32,
                     tipo: TipoPasso,
                     inicio: DateTime<Utc>,
                     fim: DateTime<Utc>,
                     nome: &str| Passo {
            numero,
            tipo,
            inicio,
            fim: Some(fim),
            uso: None,
            custo_usd: None,
            detalhe: json!({"nome": nome}),
        };
        e.passos.push(passo(
            0,
            TipoPasso::Pensamento,
            base,
            base + chrono::Duration::seconds(10),
            "pensar",
        ));
        e.passos.push(passo(
            1,
            TipoPasso::Ferramenta,
            base + chrono::Duration::seconds(5),
            base + chrono::Duration::seconds(15),
            "ler",
        ));
        e.passos.push(passo(
            2,
            TipoPasso::Ferramenta,
            base + chrono::Duration::seconds(20),
            base + chrono::Duration::seconds(30),
            "humano.perguntar",
        ));
        e.passos.push(passo(
            3,
            TipoPasso::Ferramenta,
            base + chrono::Duration::seconds(40),
            base + chrono::Duration::seconds(35),
            "ler",
        ));
        b.salvar(&e).unwrap();
        let v = b
            .tempos_desde("t1", "d1", base - chrono::Duration::hours(1))
            .unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].id, e.id);
        assert_eq!(v[0].segundos, 15.0);
        assert_eq!(v[0], Tempo::de(&e).unwrap());
    }

    #[test]
    fn tempos_desde_deixa_fora_subagente_temporaria_e_outro_dono() {
        let b = Banco::em_memoria().unwrap();
        let mut e = execucao();
        e.tenant = "t1".into();
        e.dono = "d1".into();
        e.estado = EstadoExecucao::Concluida;
        let base = chrono::Utc::now() - chrono::Duration::hours(1);
        e.passos.push(Passo {
            numero: 0,
            tipo: TipoPasso::Pensamento,
            inicio: base,
            fim: Some(base + chrono::Duration::seconds(10)),
            uso: None,
            custo_usd: None,
            detalhe: json!({"nome": "pensar"}),
        });
        b.salvar(&e).unwrap();
        let mut sub = execucao();
        sub.tenant = "t1".into();
        sub.dono = "d1".into();
        sub.estado = EstadoExecucao::Concluida;
        sub.pai_id = Some(e.id.clone());
        b.salvar(&sub).unwrap();
        let mut temp = execucao();
        temp.tenant = "t1".into();
        temp.dono = "d1".into();
        temp.estado = EstadoExecucao::Concluida;
        temp.escolha.temporaria = true;
        b.salvar(&temp).unwrap();
        let mut outro = execucao();
        outro.tenant = "t1".into();
        outro.dono = "d2".into();
        outro.estado = EstadoExecucao::Concluida;
        b.salvar(&outro).unwrap();
        let v = b
            .tempos_desde("t1", "d1", base - chrono::Duration::hours(1))
            .unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].id, e.id);
        assert_eq!(v[0].segundos, 10.0);
    }

    #[test]
    fn contadores_leem_o_corpo_do_tenant_no_periodo() {
        let b = Banco::em_memoria().unwrap();
        for (tenant, custo) in [("t1", Some(1.5)), ("t1", None), ("t2", Some(9.0))] {
            let mut e = execucao();
            e.tenant = tenant.into();
            e.gasto.custo_usd = custo;
            b.salvar(&e).unwrap();
        }
        let agora = chrono::Utc::now();
        let ontem = agora - chrono::Duration::days(1);
        let v = b.contadores_desde("t1", ontem).unwrap();
        assert_eq!(v.len(), 2);
        assert!(v.iter().all(|c| c.bot == "b" && c.tarefa == "t"));
        assert_eq!(v.iter().map(|c| c.custo_usd).sum::<f64>(), 1.5);
        let amanha = agora + chrono::Duration::days(1);
        assert!(b.contadores_desde("t1", amanha).unwrap().is_empty());
    }

    #[test]
    fn retomada_nao_repete_efeito() {
        let reg = Registro::com_embutidas();
        // Só leitura sem resultado: repete.
        let mut e = execucao();
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![
                chamada("a", "matematica.calcular"),
                chamada("b", "relogio.agora"),
            ],
        });
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: "a".into(),
            partes: vec![Parte::texto("2")],
            erro: false,
        });
        match preparar_retomada(&mut e, &reg, None) {
            Retomada::Repetir(v) => assert_eq!(v[0].id, "b"),
            outra => panic!("{outra:?}"),
        }

        // Efeito sem resultado: para e pede confirmação.
        let reg = registro_com_enviar();
        let mut e = execucao();
        e.estado = EstadoExecucao::Rodando;
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![chamada("x", "email.enviar")],
        });
        assert_eq!(preparar_retomada(&mut e, &reg, None), Retomada::Confirmar);
        assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
        assert_eq!(e.pendentes[0].id, "x");

        // Ferramenta que sumiu do registro (MCP ainda desconectado): não repete às cegas.
        let mut e = execucao();
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![chamada("m", "mcp.fora.enviar")],
        });
        assert_eq!(preparar_retomada(&mut e, &reg, None), Retomada::Confirmar);

        // Nada pendente.
        let mut e = execucao();
        assert_eq!(preparar_retomada(&mut e, &reg, None), Retomada::Continuar);

        anotar_retomada(&mut e);
        anotar_retomada(&mut e);
        assert_eq!(e.mensagens.last(), Some(&Mensagem::usuario(NOTA_RETOMADA)));
        assert_eq!(e.mensagens.len(), 2);
    }

    #[test]
    fn so_um_assume_a_execucao() {
        let d = tempfile::tempdir().unwrap();
        let caminho = d.path().join("execucoes.db");
        let b1 = Banco::abrir(&caminho).unwrap();
        let b2 = Banco::abrir(&caminho).unwrap();
        let mut e = execucao();
        e.estado = EstadoExecucao::Rodando;
        b1.salvar(&e).unwrap();
        let lidas = b1.carregar(10).unwrap();
        assert_eq!(lidas.len(), 1);
        let e1 = lidas[0].execucao.clone();
        let e2 = lidas[0].execucao.clone();
        assert_eq!(
            b1.assumir(&e1, &[EstadoExecucao::Rodando]).unwrap(),
            Some(1)
        );
        assert_eq!(b2.assumir(&e2, &[EstadoExecucao::Rodando]).unwrap(), None);
        let mut perdedora = e2.clone();
        perdedora.resposta = Some("do perdedor".into());
        assert!(matches!(
            b2.salvar(&perdedora),
            Err(ErroBanco::PerdeuPosse(_))
        ));
        let gravada = b1.carregar(10).unwrap();
        assert_eq!(gravada.len(), 1);
        assert_eq!(gravada[0].execucao.resposta, None);
        let mut vencedora = e1.clone();
        vencedora.ficha = 1;
        b1.salvar(&vencedora).unwrap();
        let b3 = Banco::abrir(&caminho).unwrap();
        let relida = b3.carregar(10).unwrap();
        assert_eq!(relida.len(), 1);
        assert_eq!(relida[0].execucao.ficha, 1);
    }

    #[test]
    fn assumir_exige_estado_e_ponto() {
        let b = Banco::em_memoria().unwrap();
        let mut e = execucao();
        e.estado = EstadoExecucao::Rodando;
        b.salvar(&e).unwrap();
        let lida = b.carregar(10).unwrap();
        assert_eq!(lida.len(), 1);
        let e1 = lida[0].execucao.clone();
        assert_eq!(b.assumir(&e1, &[EstadoExecucao::Pendente]).unwrap(), None);
        let mut outra = e1.clone();
        outra.novo_passo(TipoPasso::Aprovacao, serde_json::json!({}));
        b.salvar(&outra).unwrap();
        assert_eq!(b.assumir(&e1, &[EstadoExecucao::Rodando]).unwrap(), None);
    }

    #[test]
    fn outro_tenant_nao_assume() {
        let b = Banco::em_memoria().unwrap();
        let mut e = execucao();
        e.estado = EstadoExecucao::Rodando;
        b.salvar(&e).unwrap();
        let lida = b.carregar(10).unwrap();
        assert_eq!(lida.len(), 1);
        let mut copia = lida[0].execucao.clone();
        copia.tenant = "acme".into();
        assert_eq!(b.assumir(&copia, &[EstadoExecucao::Rodando]).unwrap(), None);
    }

    #[test]
    fn mesma_queda_duas_vezes_da_o_mesmo_plano() {
        let mut e = execucao();
        e.estado = EstadoExecucao::Rodando;
        let faltam = vec![chamada("c1", "ler")];
        let situacoes = vec![("leitura", false)];
        let primeiro = plano_de_volta(&e, &faltam, &situacoes);
        let segundo = plano_de_volta(&e, &faltam, &situacoes);
        assert_eq!(primeiro.plano_id, segundo.plano_id);
        assert_eq!(primeiro.rumo, segundo.rumo);
        let faltam_nova = vec![chamada("c1", "ler"), chamada("c2", "ler")];
        let situacoes_nova = vec![("leitura", false), ("leitura", false)];
        let outro = plano_de_volta(&e, &faltam_nova, &situacoes_nova);
        assert_ne!(outro.plano_id, primeiro.plano_id);
    }

    #[test]
    fn segunda_queda_no_mesmo_ponto_pergunta_a_pessoa() {
        for modo in [
            zylos_pensar::bots::ModoEspaco::default(),
            zylos_pensar::bots::ModoEspaco::Sobreposicao,
        ] {
            let mut e = execucao();
            e.espaco_modo = modo;
            e.estado = EstadoExecucao::Rodando;
            let r = Registro::novo();
            assert!(matches!(
                preparar_retomada(&mut e, &r, None),
                Retomada::Continuar
            ));
            assert!(
                matches!(preparar_retomada(&mut e, &r, None), Retomada::Confirmar),
                "{modo:?}"
            );
            assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
        }
    }

    #[test]
    fn execucoes_sorteadas_carregam_uma_vez_com_o_ultimo_estado() {
        zylos_relogio::semente::para_cada(200, |_, g| {
            let b = Banco::em_memoria().unwrap();
            let n = 1 + g.ate(8);
            let mut esperado: std::collections::BTreeMap<String, EstadoExecucao> =
                std::collections::BTreeMap::new();
            let mut execucoes = Vec::new();
            for i in 0..n {
                let mut e = execucao();
                e.id = format!("exec-{i}");
                execucoes.push(e);
            }
            let gravacoes = g.ate(31);
            for _ in 0..gravacoes {
                let i = g.ate(n) as usize;
                let estado = match g.ate(6) {
                    0 => EstadoExecucao::Pendente,
                    1 => EstadoExecucao::Rodando,
                    2 => EstadoExecucao::AguardandoAprovacao,
                    3 => EstadoExecucao::Concluida,
                    4 => EstadoExecucao::Falhou,
                    _ => EstadoExecucao::Cancelada,
                };
                execucoes[i].estado = estado;
                b.salvar(&execucoes[i]).unwrap();
                esperado.insert(execucoes[i].id.clone(), estado);
            }
            let carregadas = b.carregar(100).unwrap();
            assert_eq!(carregadas.len(), esperado.len());
            for gravada in carregadas {
                let id = &gravada.execucao.id;
                assert_eq!(
                    &gravada.execucao.estado,
                    esperado.get(id).unwrap(),
                    "estado de {id}"
                );
            }
        });
    }

    #[test]
    fn retomada_sorteada() {
        zylos_relogio::semente::para_cada(200, |_, g| {
            let reg = registro_com_enviar();
            let n = 1 + g.ate(6);
            let mut chamadas = Vec::new();
            let mut faltam: Vec<ChamadaFerramenta> = Vec::new();
            let mut com_resultado = Vec::new();
            for i in 0..n {
                let id = format!("c{i}");
                let nome = match g.ate(3) {
                    0 => "matematica.calcular",
                    1 => "relogio.agora",
                    _ => "email.enviar",
                };
                let c = chamada(&id, nome);
                if g.chance(0.5) {
                    faltam.push(c.clone());
                } else {
                    com_resultado.push(id);
                }
                chamadas.push(c);
            }
            let mut e = execucao();
            e.mensagens.push(Mensagem::Assistente {
                partes: vec![],
                chamadas,
            });
            for id in com_resultado {
                e.mensagens.push(Mensagem::ResultadoFerramenta {
                    id_chamada: id,
                    partes: vec![Parte::texto("ok")],
                    erro: false,
                });
            }
            let tem_efeito = faltam.iter().any(|c| c.nome == "email.enviar");
            match preparar_retomada(&mut e, &reg, None) {
                Retomada::Continuar => {
                    assert!(faltam.is_empty(), "Continuar com faltantes: {faltam:?}");
                }
                Retomada::Repetir(v) => {
                    assert!(!tem_efeito, "Repetir com efeito faltante: {faltam:?}");
                    assert_eq!(v, faltam);
                }
                Retomada::Confirmar => {
                    assert!(tem_efeito, "Confirmar sem efeito faltante: {faltam:?}");
                    assert_eq!(e.pendentes, faltam);
                }
            }
        });
    }
}
