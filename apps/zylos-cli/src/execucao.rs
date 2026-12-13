//! `zylos-cli execucao` (F39.104): consulta direta ao banco local de execuções,
//! sem depender do gateway. Útil para inspecionar execuções passadas mesmo com o
//! serviço fora do ar.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::Subcommand;
use zylos_agente::leitor_offline::LeitorOffline;

#[derive(Subcommand)]
pub enum ExecucaoAcao {
    /// Mostra os detalhes de uma execução pelo id
    Descrever {
        /// Id da execução
        id: String,
        /// Saída em JSON (padrão: texto legível)
        #[arg(long)]
        json: bool,
        /// Caminho alternativo para o banco de execuções
        #[arg(long)]
        banco: Option<PathBuf>,
    },
    /// Lista as execuções mais recentes
    Listar {
        /// Quantidade máxima de ids retornados
        #[arg(long, default_value = "20")]
        limite: usize,
        /// Caminho alternativo para o banco de execuções
        #[arg(long)]
        banco: Option<PathBuf>,
    },
}

pub fn rodar(acao: ExecucaoAcao, json_global: bool) -> Result<()> {
    match acao {
        ExecucaoAcao::Descrever { id, json, banco } => {
            let leitor = abrir_leitor(banco.as_deref())?;
            let desc = leitor
                .descrever(&id)
                .map_err(|e| anyhow!("{e}"))
                .with_context(|| format!("não consegui descrever execução {id}"))?;
            if json || json_global {
                println!("{}", serde_json::to_string_pretty(&desc)?);
            } else {
                print!("{}", formatar_descricao(&desc));
            }
        }
        ExecucaoAcao::Listar { limite, banco } => {
            let leitor = abrir_leitor(banco.as_deref())?;
            let ids = leitor
                .ids(limite)
                .map_err(|e| anyhow!("{e}"))
                .context("não consegui listar execuções")?;
            if json_global {
                println!("{}", serde_json::to_string_pretty(&ids)?);
            } else if ids.is_empty() {
                println!("Nenhuma execução encontrada.");
            } else {
                for id in ids {
                    println!("{id}");
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn abrir_leitor(banco: Option<&Path>) -> Result<LeitorOffline> {
    let caminho = caminho_do_banco(banco)?;
    LeitorOffline::abrir(&caminho)
        .map_err(|e| anyhow!("{e}"))
        .with_context(|| format!("não consegui abrir banco {}", caminho.display()))
}

fn caminho_do_banco(explicito: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicito {
        return Ok(p.to_path_buf());
    }
    if let Ok(var) = std::env::var("ZYLOS_EXECUCOES_DB") {
        let v = var.trim();
        if v.is_empty() || v.eq_ignore_ascii_case("desligado") {
            bail!("banco de execuções desligado pela variável ZYLOS_EXECUCOES_DB");
        }
        return Ok(PathBuf::from(v));
    }
    let casa = if cfg!(windows) {
        std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .map(PathBuf::from)
            .context("não encontrei USERPROFILE nem HOME para montar ~/.zylos")?
    } else {
        std::env::var("HOME")
            .map(PathBuf::from)
            .context("não encontrei HOME para montar ~/.zylos")?
    };
    Ok(casa.join(".zylos").join("execucoes.db"))
}

fn formatar_descricao(d: &zylos_agente::leitor_offline::Descricao) -> String {
    let mut s = String::new();
    s.push_str(&format!("Execução {}\n", d.id));
    s.push_str(&format!("  bot: {}\n", d.bot));
    if let Some(t) = &d.tenant {
        s.push_str(&format!("  tenant: {t}\n"));
    }
    s.push_str(&format!(
        "  estado: {} (corpo: {})\n",
        d.estado_coluna, d.estado_corpo
    ));
    s.push_str(&format!("  tarefa: {}\n", d.tarefa));
    s.push_str(&format!(
        "  passos: {}; checkpoints: {} (último {:?}); eventos: {}; pendentes: {}\n",
        d.passos, d.checkpoints, d.ultimo_checkpoint, d.eventos, d.pendentes
    ));
    s.push_str(&format!("  custo: USD {:.6}\n", d.custo_usd));
    if !d.efeitos.is_empty() {
        s.push_str("  efeitos:\n");
        for e in &d.efeitos {
            s.push_str(&format!(
                "    - {} estado={} tentativas={}\n",
                e.ferramenta, e.estado, e.tentativas
            ));
        }
    }
    if let Some(r) = &d.resposta {
        s.push_str(&format!("  resposta: {r}\n"));
    }
    if let Some(e) = &d.erro {
        s.push_str(&format!("  erro: {e}\n"));
    }
    if !d.inconsistencias.is_empty() {
        s.push_str("  inconsistências:\n");
        for i in &d.inconsistencias {
            s.push_str(&format!("    - {i}\n"));
        }
    }
    if d.segredos_mascarados > 0 {
        s.push_str(&format!(
            "  segredos mascarados: {}\n",
            d.segredos_mascarados
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use tempfile::tempdir;
    use zylos_agente::leitor_offline::LeitorOffline;

    /// Banco com o esquema de verdade (o mesmo do gateway) e uma execução gravada.
    fn criar_banco_v2(caminho: &Path) {
        drop(zylos_agente::duravel::Banco::abrir(caminho).expect("criar banco"));
        let conn = Connection::open(caminho).expect("abrir banco");
        conn.execute(
            "INSERT INTO execucoes (id, bot, estado, corpo_json, criada_em, atualizada_em, tenant)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                "abc-123",
                "bot-x",
                "concluida",
                r#"{"id":"abc-123","bot":"bot-x","tenant":"tenant-a","estado":"concluida","passos":[],"tarefa":"[segredo removido]","resposta":"ok"}"#,
                "2026-01-01T00:00:00Z",
                "2026-01-01T00:00:01Z",
                "tenant-a",
            ],
        )
        .expect("inserir linha");
    }

    #[test]
    fn descrever_retorna_texto_legivel_por_padrao() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("execucoes.db");
        criar_banco_v2(&db);

        let leitor = LeitorOffline::abrir(&db).unwrap();
        let desc = leitor.descrever("abc-123").unwrap();
        let texto = formatar_descricao(&desc);
        assert!(texto.contains("Execução abc-123"));
        assert!(texto.contains("bot: bot-x"));
        assert!(texto.contains("tenant: tenant-a"));
    }

    #[test]
    fn listar_respeita_limite() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("execucoes.db");
        criar_banco_v2(&db);

        let leitor = LeitorOffline::abrir(&db).unwrap();
        let ids = leitor.ids(5).unwrap();
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0], "abc-123");
    }
}
