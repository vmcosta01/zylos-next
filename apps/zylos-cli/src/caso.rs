//! `zylos caso`: o caso como grafo, num banco SQLite local (F64.5). A lógica está em
//! `zylos_juridico::caso`.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use zylos_juridico::caso::{Caso, Lote};

#[derive(Args)]
pub struct ArgsCaso {
    /// O banco do caso (criado se não existir)
    #[arg(long, global = true, default_value = "caso.db")]
    pub banco: PathBuf,
    #[command(subcommand)]
    pub acao: AcaoCaso,
}

#[derive(Subcommand)]
pub enum AcaoCaso {
    /// Cadastra uma chave no índice do caso (ex.: valor_do_contrato)
    Chave { chave: String, descricao: String },
    /// Ingere um lote JSON (fonte, pessoas, declarações, eventos, participações, sabia_de)
    Ingerir { lote: PathBuf },
    /// Declarações e contradições de uma chave
    Consultar { chave: String },
    /// Quem sabia de uma declaração: confirmados e apenas cridos
    QuemSabia { declaracao: String },
    /// Desfaz uma aresta (contradição, sabia_de, participação) sem apagá-la
    Invalidar { aresta: i64, motivo: String },
}

pub fn rodar(a: ArgsCaso, json: bool) -> Result<i32> {
    let mut caso =
        Caso::abrir(&a.banco).with_context(|| format!("abrindo {}", a.banco.display()))?;
    match a.acao {
        AcaoCaso::Chave { chave, descricao } => {
            caso.adicionar_chave(&chave, &descricao)?;
            println!("chave '{chave}' cadastrada");
        }
        AcaoCaso::Ingerir { lote } => {
            let texto = std::fs::read_to_string(&lote)
                .with_context(|| format!("lendo {}", lote.display()))?;
            let l: Lote = serde_json::from_str(&texto).context("o lote não é um JSON válido")?;
            let r = caso.ingerir(&l)?;
            if json {
                println!("{}", serde_json::to_string(&r)?);
            } else {
                println!(
                    "{} gravada(s), {} recusada(s), {} contradição(ões) nova(s)",
                    r.gravadas.len(),
                    r.recusadas.len(),
                    r.contradicoes_novas
                );
                for (id, motivo) in &r.recusadas {
                    println!("  recusada {id}: {motivo}");
                }
            }
            // Recusa não é silêncio: sai com 1 para quem chama ver.
            return Ok(i32::from(!r.recusadas.is_empty()));
        }
        AcaoCaso::Consultar { chave } => {
            let ds = caso.declaracoes(&chave)?;
            let cs = caso.contradicoes(Some(&chave))?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "declaracoes": ds, "contradicoes": cs })
                );
            } else {
                for d in &ds {
                    println!(
                        "{}: {} diz \"{}\" (sobre {})",
                        d.id,
                        d.pessoa,
                        d.valor,
                        d.refere_se_a.as_deref().unwrap_or("-")
                    );
                }
                for c in &cs {
                    println!(
                        "contradição #{}: {} × {}",
                        c.aresta, c.declaracao_a, c.declaracao_b
                    );
                }
            }
        }
        AcaoCaso::QuemSabia { declaracao } => {
            let q = caso.quem_sabia(&declaracao)?;
            if json {
                println!("{}", serde_json::to_string(&q)?);
            } else {
                for (p, desde) in &q.confirmados {
                    println!("sabia (confirmado): {p} desde {desde}");
                }
                for p in &q.apenas_crido {
                    println!("apenas crido (estava no evento, sem confirmação): {p}");
                }
            }
        }
        AcaoCaso::Invalidar { aresta, motivo } => {
            if caso.invalidar(aresta, &motivo)? {
                println!("aresta #{aresta} desfeita (o histórico fica)");
            } else {
                println!("aresta #{aresta} não existe ou já estava desfeita");
                return Ok(1);
            }
        }
    }
    Ok(0)
}
