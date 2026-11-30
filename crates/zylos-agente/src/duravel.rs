//! Execuções que sobrevivem a reinício (fase F4 de `docs/PLANO.md`).
//!
//! Um arquivo SQLite (modo WAL) guarda cada execução inteira e um checkpoint por passo, além
//! dos eventos AG-UI para replay. O [`Gravador`] é um [`Observador`]: basta ligá-lo ao agente.
//!
//! Na subida, [`Banco::carregar`] devolve as execuções. As que estavam rodando passam por
//! [`preparar_retomada`]: chamadas de leitura que ficaram sem resultado rodam de novo; as
//! que têm efeito (enviar, apagar) **não** são repetidas sozinhas, a execução para em
//! `aguardando_aprovacao` para uma pessoa confirmar. Isso evita mandar o mesmo e-mail duas
//! vezes.

use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem};

use crate::{EstadoExecucao, EventoAgente, Execucao, Observador, TipoPasso};

#[derive(Debug, thiserror::Error)]
pub enum ErroBanco {
    #[error("banco de execuções: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("execução gravada ilegível: {0}")]
    Json(#[from] serde_json::Error),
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
CREATE TABLE IF NOT EXISTS eventos (
  execucao_id TEXT NOT NULL,
  seq INTEGER NOT NULL,
  corpo_json TEXT NOT NULL,
  PRIMARY KEY (execucao_id, seq)
);
PRAGMA user_version = 1;
";

/// Uma execução gravada e os eventos dela.
pub struct Gravada {
    pub execucao: Execucao,
    pub eventos: Vec<Value>,
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Result<Banco, ErroBanco> {
        if let Some(p) = caminho.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let c = Connection::open(caminho)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;",
        )?;
        c.execute_batch(ESQUEMA)?;
        Ok(Banco {
            conn: Mutex::new(c),
        })
    }

    pub fn em_memoria() -> Result<Banco, ErroBanco> {
        let c = Connection::open_in_memory()?;
        c.execute_batch(ESQUEMA)?;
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
        let corpo = serde_json::to_string(e)?;
        let estado = serde_json::to_value(e.estado)?;
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO execucoes (id, bot, conversa_id, estado, origem_id, origem_passo, corpo_json, criada_em, atualizada_em)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET estado = excluded.estado, corpo_json = excluded.corpo_json,
               atualizada_em = excluded.atualizada_em",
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
            ],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO checkpoints (execucao_id, passo, corpo_json, criado_em) VALUES (?1, ?2, ?3, ?4)",
            params![e.id, e.passos.len() as i64, corpo, chrono::Utc::now().to_rfc3339()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Acrescenta eventos AG-UI a partir da posição `desde` (0 = primeiro).
    pub fn salvar_eventos(
        &self,
        id: &str,
        desde: usize,
        eventos: &[Value],
    ) -> Result<(), ErroBanco> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        for (i, ev) in eventos.iter().enumerate() {
            tx.execute(
                "INSERT OR REPLACE INTO eventos (execucao_id, seq, corpo_json) VALUES (?1, ?2, ?3)",
                params![id, (desde + i) as i64, ev.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// As `limite` execuções mais recentes, com eventos.
    pub fn carregar(&self, limite: usize) -> Result<Vec<Gravada>, ErroBanco> {
        let c = self.conn();
        let mut q =
            c.prepare("SELECT corpo_json FROM execucoes ORDER BY atualizada_em DESC LIMIT ?1")?;
        let corpos: Vec<String> = q
            .query_map(params![limite as i64], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        let mut ev =
            c.prepare("SELECT corpo_json FROM eventos WHERE execucao_id = ?1 ORDER BY seq")?;
        let mut v = Vec::new();
        for corpo in corpos {
            let Ok(execucao) = serde_json::from_str::<Execucao>(&corpo) else {
                tracing::warn!("execução gravada ilegível; ignorada");
                continue;
            };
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

/// Grava a execução a cada evento que muda o histórico.
pub struct Gravador(pub Arc<Banco>);

#[async_trait]
impl Observador for Gravador {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        // Texto e início de passo não mudam nada que precise voltar depois.
        if matches!(
            ev,
            EventoAgente::Texto { .. } | EventoAgente::PassoIniciado { .. }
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

/// O que fazer com uma execução que estava rodando quando o processo caiu.
#[derive(Debug, Clone, PartialEq)]
pub enum Retomada {
    /// Nada pendente: chamar o modelo de novo.
    Continuar,
    /// Chamadas de leitura sem resultado: rodar de novo e seguir.
    RepetirLeituras(Vec<ChamadaFerramenta>),
    /// Havia chamada com efeito sem resultado: parou para uma pessoa confirmar.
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

/// Prepara uma execução interrompida (estado `rodando` ou `pendente`) para continuar.
pub fn preparar_retomada(e: &mut Execucao, ferramentas: &Registro) -> Retomada {
    let faltam = sem_resultado(e);
    let i = e.novo_passo(
        TipoPasso::Aprovacao,
        json!({"recuperacao": true, "sem_resultado": faltam.iter().map(|c| &c.nome).collect::<Vec<_>>()}),
    );
    e.fechar_passo(i);
    if faltam.is_empty() {
        return Retomada::Continuar;
    }
    // Ferramenta que não está no registro agora (servidor MCP fora do ar, integração
    // desligada) conta como "com efeito": não dá para saber se repetir é seguro.
    let com_efeito = faltam.iter().any(|c| {
        !ferramentas
            .perfil(&c.nome)
            .is_some_and(|p| p.efeito.so_le())
    });
    if com_efeito {
        e.pendentes = faltam;
        e.estado = EstadoExecucao::AguardandoAprovacao;
        e.erro = Some(
            "o zylos reiniciou durante uma chamada com efeito; confirme se ela deve rodar de novo"
                .into(),
        );
        Retomada::Confirmar
    } else {
        Retomada::RepetirLeituras(faltam)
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
            0,
            &[
                json!({"type": "RUN_STARTED"}),
                json!({"type": "STEP_STARTED"}),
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
        match preparar_retomada(&mut e, &reg) {
            Retomada::RepetirLeituras(v) => assert_eq!(v[0].id, "b"),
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
        assert_eq!(preparar_retomada(&mut e, &reg), Retomada::Confirmar);
        assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
        assert_eq!(e.pendentes[0].id, "x");

        // Ferramenta que sumiu do registro (MCP ainda desconectado): não repete às cegas.
        let mut e = execucao();
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![chamada("m", "mcp.fora.enviar")],
        });
        assert_eq!(preparar_retomada(&mut e, &reg), Retomada::Confirmar);

        // Nada pendente.
        let mut e = execucao();
        assert_eq!(preparar_retomada(&mut e, &reg), Retomada::Continuar);
    }
}
