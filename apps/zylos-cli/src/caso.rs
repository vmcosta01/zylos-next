//! `zylos caso`: o caso como grafo, num banco SQLite local (F64.5). A lógica está em
//! `zylos_juridico::caso`.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use zylos_juridico::caso::{Caso, Lote};
use zylos_juridico::impacto;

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
    /// Corrige o valor de uma declaração e avisa as conclusões que se apoiavam nela
    Corrigir {
        declaracao: String,
        valor: String,
        /// Trecho citado, onde o valor tem de aparecer
        #[arg(long)]
        trecho: String,
        /// Motivo da correção
        #[arg(long)]
        motivo: String,
    },
    /// Mostra as conclusões, com apoios e avisos de rever
    Conclusoes,
    /// Diz que uma conclusão marcada para rever continua valendo
    Revisar { conclusao: String },
    /// Quem sabia de uma declaração: confirmados e apenas cridos
    QuemSabia { declaracao: String },
    /// Desfaz uma aresta (contradição, sabia_de, participação) sem apagá-la
    Invalidar { aresta: i64, motivo: String },
    /// Mostra as frentes do caso, gravando-as antes se houver arquivo
    Frentes {
        /// Arquivo JSON com as frentes a gravar no banco do caso
        arquivo: Option<PathBuf>,
        /// Data de referência do quadro; sem ela, usa hoje
        #[arg(long)]
        hoje: Option<chrono::NaiveDate>,
    },
    /// Mostra quais pontos já analisados voltam para análise
    Pontos {
        /// Arquivo JSON com os pontos a gravar no banco do caso
        arquivo: Option<PathBuf>,
    },
    /// Reabre só o que o documento muda nos pontos já analisados
    Impacto {
        /// Documento a analisar
        documento: PathBuf,
        /// Resposta do modelo com as marcas; sem ela, mostra o pedido
        #[arg(long)]
        resposta: Option<PathBuf>,
    },
    /// Prazo de guarda do caso: define, mostra o que venceu, apaga o vencido ou apaga tudo agora
    Guarda {
        /// A pasta do caso
        #[arg(long)]
        pasta: PathBuf,
        /// Dias de guarda a partir de hoje (define a guarda)
        #[arg(long)]
        dias: Option<u32>,
        #[arg(long)]
        motivo: Option<String>,
        /// Padrões dos rascunhos (prefixo* ou *.ext)
        #[arg(long, value_delimiter = ',')]
        rascunhos: Vec<String>,
        #[arg(long)]
        dias_rascunho: Option<u32>,
        #[arg(long)]
        apagar_vencidos: bool,
        #[arg(long)]
        apagar_agora: bool,
        /// Confirma que pode apagar (sem isto, só mostra)
        #[arg(long)]
        sim: bool,
    },
}

pub fn rodar(a: ArgsCaso, json: bool) -> Result<i32> {
    // A guarda mexe só na pasta do caso: não abre nem cria o banco.
    let acao = match a.acao {
        AcaoCaso::Guarda {
            pasta,
            dias,
            motivo,
            rascunhos,
            dias_rascunho,
            apagar_vencidos,
            apagar_agora,
            sim,
        } => {
            return guarda(
                pasta,
                dias,
                motivo,
                rascunhos,
                dias_rascunho,
                apagar_vencidos,
                apagar_agora,
                sim,
                json,
            );
        }
        outra => outra,
    };
    let mut caso =
        Caso::abrir(&a.banco).with_context(|| format!("abrindo {}", a.banco.display()))?;
    match acao {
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
        AcaoCaso::Corrigir {
            declaracao,
            valor,
            trecho,
            motivo,
        } => {
            let a_rever = caso.corrigir(&declaracao, &valor, &trecho, &motivo)?;
            if json {
                println!("{}", serde_json::to_string(&a_rever)?);
            } else if a_rever.is_empty() {
                println!("correção gravada; nenhuma conclusão para rever");
            } else {
                for c in &a_rever {
                    println!(
                        "a rever: {}: {} ({})",
                        c.id,
                        c.texto,
                        c.a_rever.as_deref().unwrap_or("-")
                    );
                }
            }
        }
        AcaoCaso::Revisar { conclusao } => {
            if !caso.revisar(&conclusao)? {
                anyhow::bail!("não há conclusão '{conclusao}' para rever");
            }
            println!("conclusão '{conclusao}' revista");
        }
        AcaoCaso::Conclusoes => {
            let cs = caso.conclusoes()?;
            if json {
                println!("{}", serde_json::to_string(&cs)?);
            } else {
                for c in &cs {
                    println!("{}: {}", c.id, c.texto);
                    println!("  apoios: {}", c.apoios.join(", "));
                    if let Some(aviso) = &c.a_rever {
                        println!("  a rever: {aviso}");
                    }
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
        AcaoCaso::Frentes { arquivo, hoje } => {
            if let Some(arquivo) = arquivo {
                let f: Vec<zylos_juridico::frentes::Frente> = crate::peca::ler_json(&arquivo)?;
                caso.gravar_frentes(&f)?;
            }
            let f = caso.frentes()?;
            return crate::peca::mostrar_frentes(&f, hoje, json);
        }
        AcaoCaso::Pontos { arquivo } => {
            if let Some(arquivo) = arquivo {
                let p: Vec<impacto::Ponto> = crate::peca::ler_json(&arquivo)?;
                caso.gravar_pontos(&p)?;
            }
            let p = caso.pontos()?;
            let refazer = caso.a_refazer()?;
            return crate::peca::mostrar_refazer(&refazer, p.len(), json);
        }
        AcaoCaso::Impacto {
            documento,
            resposta,
        } => {
            let documento = crate::peca::ler(&documento)?;
            if caso.documento_visto(&documento)? {
                if json {
                    println!("[]");
                } else {
                    println!("documento já analisado: não reabre mais nada");
                }
                return Ok(0);
            }
            let Some(resposta) = resposta else {
                let p = caso.pontos()?;
                println!("{}", impacto::pedido(&p, &documento));
                return Ok(0);
            };
            let marcas = match impacto::ler_marcas(&crate::peca::ler(&resposta)?) {
                Ok(m) => m,
                Err(problema) => {
                    eprintln!("marcas recusadas: {problema}");
                    return Ok(1);
                }
            };
            let refazer = match caso.aplicar_documento(&documento, &marcas) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return Ok(1);
                }
            };
            return crate::peca::mostrar_refazer(&refazer, caso.pontos()?.len(), json);
        }
        AcaoCaso::Invalidar { aresta, motivo } => {
            if caso.invalidar(aresta, &motivo)? {
                println!("aresta #{aresta} desfeita (o histórico fica)");
            } else {
                println!("aresta #{aresta} não existe ou já estava desfeita");
                return Ok(1);
            }
        }
        // Tratada acima, antes de abrir o banco.
        AcaoCaso::Guarda { .. } => {}
    }
    Ok(0)
}

#[allow(
    clippy::too_many_arguments,
    reason = "cada argumento é uma opção do comando `zylos caso guarda`"
)]
fn guarda(
    pasta: PathBuf,
    dias: Option<u32>,
    motivo: Option<String>,
    rascunhos: Vec<String>,
    dias_rascunho: Option<u32>,
    apagar_vencidos: bool,
    apagar_agora: bool,
    sim: bool,
    json: bool,
) -> Result<i32> {
    // data local do dia
    let hoje = chrono::Local::now().date_naive();
    if apagar_agora {
        let m = motivo.clone().context("apagar_agora exige --motivo")?;
        if !sim {
            println!("apagaria TUDO de {}; repita com --sim", pasta.display());
            return Ok(1);
        }
        let n = zylos_juridico::guarda::apagar_agora(&pasta, hoje, &m)
            .context("falha ao apagar tudo")?;
        println!("apagados {n} arquivo(s); ficou o registro da exclusão");
        return Ok(0);
    }
    if let Some(d) = dias {
        let m = motivo.clone().context("define a guarda com --motivo")?;
        let g = zylos_juridico::guarda::definir(&pasta, hoje, d, &m, &rascunhos, dias_rascunho)
            .context("falha ao definir guarda")?;
        println!("guarda até {} ({})", g.guardar_ate, g.motivo);
        return Ok(0);
    }
    let v = zylos_juridico::guarda::vencidos(&pasta, hoje).context("falha ao listar vencidos")?;
    if json && !apagar_vencidos {
        let g = zylos_juridico::guarda::ler(&pasta).context("falha ao ler guarda")?;
        let arquivos: Vec<String> = v.arquivos.iter().map(|a| a.display().to_string()).collect();
        let out = serde_json::json!({"guarda": g, "vencidos": {"caso_inteiro": v.caso_inteiro, "arquivos": arquivos}});
        println!(
            "{}",
            serde_json::to_string(&out).context("falha ao serializar JSON")?
        );
        return Ok(0);
    }
    match zylos_juridico::guarda::ler(&pasta).context("falha ao ler guarda")? {
        Some(g) => println!("guarda até {} ({})", g.guardar_ate, g.motivo),
        None => println!("sem guarda definida"),
    }
    if v.caso_inteiro {
        println!("caso inteiro vencido");
    } else {
        for a in &v.arquivos {
            println!("vencido: {}", a.display());
        }
    }
    if !apagar_vencidos {
        return Ok(0);
    }
    if !sim {
        println!(
            "isto apagaria {} arquivo(s); repita com --sim",
            v.arquivos.len()
        );
        return Ok(1);
    }
    let n = zylos_juridico::guarda::apagar(&pasta, &v, hoje).context("falha ao apagar vencidos")?;
    println!("apagados {n}");
    Ok(0)
}
