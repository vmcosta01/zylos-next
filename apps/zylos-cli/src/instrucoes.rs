//! `zylos instrucoes ver|iniciar` (F37.2): as instruções de projeto que o agente lê.
//!
//! - `ver <pasta>` mostra, sem gateway, o que entra no começo de uma execução com esta pasta
//!   fixa e quais regras só entram quando o agente tocar um caminho.
//! - `pilha [pasta]` mostra as camadas (F60.8): qual ficou ativa, qual foi escondida e qual
//!   teve uma seção trocada.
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
    /// Compara as regras do ZYLOS.md com a última versão vista e diz quais specs, planos e
    /// skills citam o que mudou (60.7)
    Revisar {
        /// A pasta do repositório (padrão: a pasta atual)
        pasta: Option<PathBuf>,
        /// Guarda as regras de agora como vistas (depois de revisar)
        #[arg(long)]
        gravar: bool,
    },
    /// Mostra a pilha de instruções do começo: cada camada, o modo dela e se ficou ativa,
    /// escondida ou com uma seção trocada por outra
    Pilha {
        /// A pasta do repositório (padrão: a pasta atual)
        pasta: Option<PathBuf>,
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
        InstrucoesAcao::Revisar { pasta, gravar } => {
            let raiz = match pasta {
                Some(p) => p,
                None => std::env::current_dir()?,
            };
            revisar(&raiz, gravar, json)
        }
        InstrucoesAcao::Pilha { pasta } => {
            let raiz = match pasta {
                Some(p) => p,
                None => std::env::current_dir()?,
            };
            let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
            let (_, composto) = instrucoes::pilha_do_inicio(Some(&raiz), Some(&casa));
            if json {
                println!("{}", serde_json::to_string_pretty(&composto.relatorio)?);
            } else {
                println!("{}", texto_pilha(&composto.relatorio));
            }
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

/// F60.7: o relatório de regras mudadas desde a última versão vista.
fn revisar(raiz: &std::path::Path, gravar: bool, json: bool) -> Result<()> {
    use zylos_agente::regras_versao as rv;
    let Some(arquivo) = rv::arquivo_de_regras(raiz) else {
        anyhow::bail!("não há ZYLOS.md nesta pasta");
    };
    let texto = std::fs::read_to_string(&arquivo)?;
    let agora = rv::vistas_de(&texto);
    for r in rv::repetidas(&texto) {
        eprintln!("Aviso: a regra \"{r}\" aparece mais de uma vez no ZYLOS.md; só a última conta.");
    }
    let vistas = rv::ler_vistas(raiz)?;
    let relatorio = vistas.as_ref().map(|v| rv::comparar(raiz, v, &agora));
    if gravar {
        rv::gravar_vistas(raiz, &agora)?;
    }
    if json {
        let v = serde_json::json!({
            "primeira_vez": vistas.is_none(),
            "regras": agora.regras.len(),
            "versao": agora.versao,
            "relatorio": relatorio,
            "gravado": gravar,
        });
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    let versao = agora
        .versao
        .map_or("sem número".to_string(), |n| n.to_string());
    let Some(r) = relatorio else {
        println!(
            "Primeira revisão: {} regra(s), versão {versao}.",
            agora.regras.len()
        );
        println!("{}", gravar_ou_dica(gravar));
        return Ok(());
    };
    if r.mudancas.is_empty() {
        println!("Nenhuma regra mudou desde a última revisão (versão {versao}).");
        return Ok(());
    }
    print!("{}", texto_revisao(&r));
    println!("{}", gravar_ou_dica(gravar));
    Ok(())
}

fn gravar_ou_dica(gravar: bool) -> &'static str {
    if gravar {
        "Regras de agora guardadas como vistas."
    } else {
        "Depois de revisar, rode de novo com --gravar."
    }
}

fn texto_revisao(r: &zylos_agente::regras_versao::Relatorio) -> String {
    use zylos_agente::regras_versao::Tipo;
    let mut s = String::new();
    for m in &r.mudancas {
        let quem =
            m.id.as_deref()
                .map(|i| format!("[{i}] "))
                .unwrap_or_default();
        match m.tipo {
            Tipo::Nova => s.push_str(&format!(
                "Nova: {quem}{}\n",
                m.depois.as_deref().unwrap_or("")
            )),
            Tipo::Mudou => s.push_str(&format!(
                "Mudou: {quem}{}\n  agora: {}\n",
                m.antes.as_deref().unwrap_or(""),
                m.depois.as_deref().unwrap_or("")
            )),
            Tipo::Saiu => s.push_str(&format!(
                "Saiu: {quem}{}\n",
                m.antes.as_deref().unwrap_or("")
            )),
        }
        if !m.citada_em.is_empty() {
            s.push_str("  rever:\n");
            for c in &m.citada_em {
                s.push_str(&format!("    {c}\n"));
            }
        }
    }
    if r.versao_nao_subiu {
        s.push_str(
            "Aviso: as regras mudaram e a linha \"Versão das regras\" do ZYLOS.md não subiu.\n",
        );
    }
    s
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

/// A pilha em português: uma linha por camada, da mais geral para a mais específica.
pub fn texto_pilha(relatorio: &[zylos_agente::camadas::Linha]) -> String {
    use zylos_agente::camadas::{Estado, Modo};
    if relatorio.is_empty() {
        return "Nenhuma instrução no começo.".to_string();
    }
    let mut s = String::from("Pilha de instruções (da mais geral para a mais específica):\n");
    for (i, l) in relatorio.iter().enumerate() {
        let modo = match &l.modo {
            Modo::Depois => "depois".to_string(),
            Modo::Antes => "antes".to_string(),
            Modo::Envolver => "envolver".to_string(),
            Modo::Trocar { secao: None } => "trocar tudo".to_string(),
            Modo::Trocar { secao: Some(x) } => format!("trocar a seção \"{x}\""),
        };
        let estados: Vec<String> = l
            .estados
            .iter()
            .map(|e| match e {
                Estado::Ativa => "ativa".to_string(),
                Estado::Escondida { por } => format!("ESCONDIDA por {por}"),
                Estado::SecaoTrocada { secao, por } => {
                    format!("seção \"{secao}\" trocada por {por}")
                }
                Estado::SecaoNaoAchada { secao } => {
                    format!("seção \"{secao}\" não existe nas camadas de baixo: entrou no fim")
                }
                Estado::SemMarca => "sem {{anterior}}: entrou no fim".to_string(),
            })
            .collect();
        s.push_str(&format!(
            "  {}. {} [{modo}]: {}\n",
            i + 1,
            l.origem,
            estados.join("; ")
        ));
    }
    s
}
