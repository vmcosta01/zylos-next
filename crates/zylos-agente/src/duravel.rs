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
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use zylos_ferramentas::{Efeito, Registro};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem};

use crate::efeitos::{self, EstadoEfeito, LivroEfeitos};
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
";

/// Versão do esquema. A 2 (fase F16) põe `tenant` e `dono` em cada execução.
const VERSAO: i64 = 2;

/// Leva um banco de qualquer versão anterior até [`VERSAO`]. Bancos antigos ficam com tudo
/// no tenant `local` e no dono `local:dono`, que é quem usa o modo local sem login.
fn migrar(c: &Connection) -> Result<(), rusqlite::Error> {
    let versao: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if versao >= VERSAO {
        return Ok(());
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
    tx.execute_batch(&format!(
        "CREATE INDEX IF NOT EXISTS execucoes_tenant ON execucoes(tenant, criada_em);
         PRAGMA user_version = {VERSAO};"
    ))?;
    tx.commit()
}

/// Uma execução gravada e os eventos dela.
pub struct Gravada {
    pub execucao: Execucao,
    pub eventos: Vec<Value>,
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Result<Banco, ErroBanco> {
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p)?;
        }
        let c = Connection::open(caminho)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;",
        )?;
        c.execute_batch(ESQUEMA)?;
        migrar(&c)?;
        Ok(Banco {
            conn: Mutex::new(c),
        })
    }

    pub fn em_memoria() -> Result<Banco, ErroBanco> {
        let c = Connection::open_in_memory()?;
        c.execute_batch(ESQUEMA)?;
        migrar(&c)?;
        Ok(Banco {
            conn: Mutex::new(c),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        // Um pânico com o lock na mão não estraga o SQLite; segue com o que há.
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Grava a execução e o checkpoint do passo atual.
    pub fn salvar(&self, e: &Execucao) -> Result<(), ErroBanco> {
        let limpa = (!e.valores_secretos.is_empty()).then(|| {
            let mut c = e.clone();
            crate::valores_secretos::na_execucao(&mut c);
            c
        });
        let segredos = &e.valores_secretos;
        let e = limpa.as_ref().unwrap_or(e);
        let corpo = serde_json::to_string(e)?;
        let estado = serde_json::to_value(e.estado)?;
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let mudou = tx.execute(
            "INSERT INTO execucoes (id, bot, conversa_id, estado, origem_id, origem_passo, corpo_json, criada_em, atualizada_em, tenant, dono)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET estado = excluded.estado, corpo_json = excluded.corpo_json,
               atualizada_em = excluded.atualizada_em
             WHERE execucoes.tenant = excluded.tenant",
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
            ],
        )?;
        // F16: o id já era de outro tenant (o UPDATE do conflito não casou). Nada de checkpoint
        // nem de corpo trocado: a transação cai sem commit.
        if mudou == 0 {
            return Err(ErroBanco::OutroTenant(e.id.clone()));
        }
        tx.execute(
            "INSERT OR REPLACE INTO checkpoints (execucao_id, passo, corpo_json, criado_em) VALUES (?1, ?2, ?3, ?4)",
            params![e.id, e.passos.len() as i64, corpo, chrono::Utc::now().to_rfc3339()],
        )?;
        esconder_nos_antigos(&tx, &e.id, segredos)?;
        tx.commit()?;
        Ok(())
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

    /// Grava eventos AG-UI, cada um com a sua posição (0 = primeiro).
    pub fn salvar_eventos(&self, id: &str, eventos: &[(usize, Value)]) -> Result<(), ErroBanco> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        for (i, ev) in eventos {
            tx.execute(
                "INSERT OR REPLACE INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params![id, *i as i64, ev.to_string()],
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
            "SELECT corpo_json, tenant, dono FROM execucoes WHERE ?1 IS NULL OR tenant = ?1
             ORDER BY atualizada_em DESC LIMIT ?2",
        )?;
        let corpos: Vec<(String, String, String)> = q
            .query_map(params![tenant, limite as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<Result<_, _>>()?;
        let mut ev =
            c.prepare("SELECT corpo_json FROM eventos WHERE execucao_id = ?1 ORDER BY seq")?;
        let mut v = Vec::new();
        for (corpo, tenant, dono) in corpos {
            let Ok(mut execucao) = serde_json::from_str::<Execucao>(&corpo) else {
                tracing::warn!("execução gravada ilegível; ignorada");
                continue;
            };
            // As colunas mandam: uma execução gravada antes da v2 não traz os campos no JSON.
            execucao.tenant = tenant;
            execucao.dono = dono;
            let eventos = ev
                .query_map(params![execucao.id], |r| r.get::<_, String>(0))?
                .filter_map(|s| s.ok().and_then(|s| serde_json::from_str(&s).ok()))
                .collect();
            v.push(Gravada { execucao, eventos });
        }
        v.reverse();
        Ok(v)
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
            Some(c) => Some(serde_json::from_str(&c)?),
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
        let c = self.conn();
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
        self.conn()
            .execute(
                "UPDATE efeitos SET estado = 'concluido', resultado_json = ?2, atualizado_em = ?3 WHERE chave = ?1",
                params![chave, corpo, chrono::Utc::now().to_rfc3339()],
            )
            .map(|_| ())
            .map_err(|x| x.to_string())
    }

    fn marcar_desconhecido(&self, chave: &str) -> Result<(), String> {
        self.conn()
            .execute(
                "UPDATE efeitos SET estado = 'resultado_desconhecido', atualizado_em = ?2
                 WHERE chave = ?1 AND estado <> 'concluido'",
                params![chave, chrono::Utc::now().to_rfc3339()],
            )
            .map(|_| ())
            .map_err(|x| x.to_string())
    }

    fn liberar(&self, chave: &str) -> Result<(), String> {
        self.conn()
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

/// F78.7: os checkpoints de antes de o zylos ver que o campo era de senha.
fn esconder_nos_antigos(c: &Connection, id: &str, segredos: &[String]) -> Result<(), ErroBanco> {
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
            crate::valores_secretos::na_execucao(&mut antiga);
            c.execute(
                "UPDATE checkpoints SET corpo_json = ?3 WHERE execucao_id = ?1 AND passo = ?2",
                params![id, passo, serde_json::to_string(&antiga)?],
            )?;
        }
    }
    Ok(())
}

/// Grava a execução a cada evento que muda o histórico.
pub struct Gravador(pub Arc<Banco>);

#[async_trait]
impl Observador for Gravador {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        // Texto e início de passo não mudam nada que precise voltar depois.
        if matches!(
            ev,
            EventoAgente::Texto { .. }
                | EventoAgente::Raciocinio { .. }
                | EventoAgente::PassoIniciado { .. }
        ) {
            return;
        }
        let banco = self.0.clone();
        let copia = e.clone();
        let r = tokio::task::spawn_blocking(move || banco.salvar(&copia)).await;
        if let Ok(Err(err)) = r {
            tracing::warn!(erro = %err, execucao = %e.id, "não gravou o checkpoint");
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
        let i = e.novo_passo(TipoPasso::Coordenacao, json!({"texto": nota}));
        e.fechar_passo(i);
    }
    let faltam = sem_resultado(e);
    let situacoes: Vec<(&'static str, bool)> = faltam
        .iter()
        .map(|c| situacao(e, c, ferramentas, livro))
        .collect();
    let i = e.novo_passo(
        TipoPasso::Aprovacao,
        json!({
            "recuperacao": true,
            "sem_resultado": faltam.iter().map(|c| &c.nome).collect::<Vec<_>>(),
            "efeitos": faltam.iter().zip(&situacoes)
                .filter(|(_, (s, _))| *s != "leitura")
                .map(|(c, (s, _))| json!({"nome": c.nome, "situacao": s}))
                .collect::<Vec<_>>(),
        }),
    );
    e.fechar_passo(i);
    if faltam.is_empty() {
        return Retomada::Continuar;
    }
    if situacoes.iter().any(|(_, confirmar)| *confirmar) {
        let desconhecido = situacoes
            .iter()
            .any(|(s, _)| *s == "resultado_desconhecido");
        e.pendentes = faltam;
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

    fn chamada(id: &str, nome: &str) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: json!({}),
        }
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

    struct Enviar(zylos_ferramentas::Perfil);

    #[async_trait::async_trait]
    impl zylos_ferramentas::Ferramenta for Enviar {
        fn perfil(&self) -> &zylos_ferramentas::Perfil {
            &self.0
        }
        async fn executar(
            &self,
            _: serde_json::Value,
            _: &zylos_ferramentas::Contexto,
        ) -> Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta> {
            unreachable!()
        }
    }

    /// 76.1: sem as aprovações (a queda as descartou), o que já concluiu no livro não pede de
    /// novo, e o que ainda vai começar pede.
    #[test]
    fn situacao_sem_aprovacao_segue_o_livro() {
        let mut reg = Registro::com_embutidas();
        reg.registrar(Enviar(zylos_ferramentas::Perfil::novo(
            "email.enviar",
            "e",
            json!({"type": "object"}),
            zylos_ferramentas::Efeito::EscritaExterna,
        )))
        .unwrap();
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
        let mut reg = Registro::com_embutidas();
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
        reg.registrar(Enviar(zylos_ferramentas::Perfil::novo(
            "email.enviar",
            "e",
            json!({"type": "object"}),
            zylos_ferramentas::Efeito::EscritaExterna,
        )))
        .unwrap();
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
}
