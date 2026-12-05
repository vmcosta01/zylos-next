//! `zylos instrucoes ver|iniciar` (F37.2): as instruções de projeto que o agente lê.
//!
//! - `ver <pasta>` mostra, sem gateway, o que entra no começo de uma execução com esta pasta
//!   fixa e quais regras só entram quando o agente tocar um caminho.
//! - `iniciar <bot>` pede ao bot (que trabalha numa pasta fixa) para ler o repositório e
//!   escrever o primeiro `ZYLOS.md`. A escrita pede aprovação como qualquer outra.

use std::path::PathBuf;

use anyhow::Result;
use clap::Subcommand;
use zylos_agente::instrucoes;

#[derive(Subcommand)]
pub enum InstrucoesAcao {
    /// Mostra o que o agente lê nesta pasta (ZYLOS.md, AGENTS.md, CLAUDE.md, regras)
    Ver {
        /// A pasta do repositório (padrão: a pasta atual)
        pasta: Option<PathBuf>,
        /// Simula o agente tocando este caminho (pode repetir): mostra o que entra a mais
        #[arg(long)]
        tocar: Vec<String>,
    },
    /// Pede ao bot para ler o repositório da pasta fixa dele e escrever o primeiro ZYLOS.md
    Iniciar {
        bot: String,
        /// Só inicia e imprime o id, sem acompanhar
        #[arg(long)]
        sem_esperar: bool,
    },
}

pub async fn rodar(base: &str, acao: InstrucoesAcao, json: bool) -> Result<()> {
    match acao {
        InstrucoesAcao::Ver { pasta, tocar } => {
            let raiz = match pasta {
                Some(p) => p,
                None => std::env::current_dir()?,
            };
            let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
            let mut carregadas = Vec::new();
            let inicio = instrucoes::do_inicio(Some(&raiz), Some(&casa), &mut carregadas);
            let tocou = if tocar.is_empty() {
                Vec::new()
            } else {
                instrucoes::ao_tocar(&raiz, Some(&casa), &tocar, &mut carregadas)
            };
            if json {
                let v = serde_json::json!({"inicio": inicio, "ao_tocar": tocou});
                println!("{}", serde_json::to_string_pretty(&v)?);
                return Ok(());
            }
            println!("{}", texto(&inicio, &tocou));
            Ok(())
        }
        InstrucoesAcao::Iniciar { bot, sem_esperar } => {
            crate::executar::executar(
                base,
                &bot,
                instrucoes::PEDIDO_INICIAR,
                sem_esperar,
                json,
                None,
            )
            .await
        }
    }
}

fn texto(inicio: &[instrucoes::Fonte], tocou: &[instrucoes::Fonte]) -> String {
    let mut s = String::new();
    if inicio.is_empty() {
        s.push_str("Nenhuma instrução no começo. Crie um ZYLOS.md na pasta (ou rode `zylos instrucoes iniciar <bot>`).\n");
    } else {
        s.push_str("No começo da execução:\n");
        for f in inicio {
            s.push_str(&linha(f));
        }
    }
    if !tocou.is_empty() {
        s.push_str("\nAo tocar os caminhos pedidos:\n");
        for f in tocou {
            s.push_str(&linha(f));
        }
    }
    s
}

fn linha(f: &instrucoes::Fonte) -> String {
    let motivo = match &f.motivo {
        instrucoes::Motivo::Usuario => "do usuário".to_string(),
        instrucoes::Motivo::Raiz => "da raiz".to_string(),
        instrucoes::Motivo::Subpasta => "da subpasta".to_string(),
        instrucoes::Motivo::Regra { caminhos } if caminhos.is_empty() => "regra".to_string(),
        instrucoes::Motivo::Regra { caminhos } => format!("regra para {}", caminhos.join(", ")),
        instrucoes::Motivo::Importado { por } => format!("importado por {por}"),
        instrucoes::Motivo::Aviso => "aviso".to_string(),
    };
    format!("  - {} ({motivo}, {} bytes)\n", f.caminho, f.texto.len())
}
