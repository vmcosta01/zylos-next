//! `zylos ato`: o arco do ato judicial (F64.6). O estado fica num JSON (`--estado`); a lógica
//! está em `zylos_juridico::ato`. `zylos ato pronto` sai com 1 enquanto algum portão estiver
//! fechado.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use zylos_juridico::ato::{self, Ato, ErroAto, Secao, Tese};
use zylos_juridico::normas_levantadas::{afastar, levantar};
use zylos_juridico::verificar::Acervo;

#[derive(Args)]
pub struct ArgsAto {
    /// O arquivo de estado do ato (criado se não existir)
    #[arg(long, global = true, default_value = "ato.json")]
    pub estado: PathBuf,
    #[command(subcommand)]
    pub acao: AcaoAto,
}

#[derive(Subcommand)]
pub enum AcaoAto {
    /// Mapeia uma questão a decidir
    Questao { id: String, enunciado: String },
    /// Mapeia a tese de uma parte, com o trecho dos autos de onde veio
    Tese {
        id: String,
        #[arg(long)]
        questao: String,
        #[arg(long)]
        parte: String,
        #[arg(long)]
        texto: String,
        #[arg(long)]
        origem: String,
    },
    /// Registra a decisão de uma questão (a IA decide; diga quem registrou com --por)
    Decidir {
        questao: String,
        resultado: String,
        #[arg(long)]
        por: String,
    },
    /// Corrige uma decisão por acréscimo (a anterior fica no histórico)
    Corrigir {
        questao: String,
        resultado: String,
        #[arg(long)]
        por: String,
        #[arg(long)]
        motivo: String,
    },
    /// Declara uma seção do documento: o marcador que abre a linha e um trecho literal
    Secao {
        id: String,
        #[arg(long)]
        marcador: String,
        #[arg(long)]
        trecho: String,
    },
    /// Diz que uma seção enfrenta uma tese
    Enfrentar { secao: String, tese: String },
    /// Registra a conferência de uma citação fora do acervo
    Conferir {
        citacao: String,
        #[arg(long)]
        por: String,
        #[arg(long)]
        nota: String,
        /// Arquivo consultado (a página da lei ou a decisão salva): se ele mudar depois, a conferência é refeita
        #[arg(long)]
        fonte: Option<PathBuf>,
    },
    /// Levanta uma norma do caso: ela precisa aparecer no documento ou ter --nao-se-aplica com o motivo
    Norma {
        /// A citação, com artigo e norma ("art. 186 do Código Civil")
        citacao: String,
        #[arg(long, value_name = "MOTIVO")]
        nao_se_aplica: Option<String>,
    },
    /// Diz o ano dos fatos: o `pronto` confere se a lei citada já valia nele
    Fatos { ano: i32 },
    /// Registra uma rodada do contraditório (F66.10): papel juiz ou adversario, o modelo que rodou e cada objeção como "alvo::objeção" (sem objeção = nada a opor)
    Rodada {
        papel: String,
        #[arg(long)]
        modelo: String,
        #[arg(long = "objecao")]
        objecoes: Vec<String>,
    },
    /// Responde uma divergência do contraditório: acolhe (corrigiu a peça) ou rebate
    Responder {
        id: String,
        #[arg(long)]
        acolhida: bool,
        #[arg(long)]
        texto: String,
        #[arg(long)]
        por: String,
    },
    /// O mapa: questões, teses, decisões e o que falta decidir
    Mapa,
    /// O manifesto do documento: pronto ou o que falta (sai com 1 se não estiver pronto)
    Pronto {
        documento: PathBuf,
        /// Pasta do acervo de normas
        #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
        acervo: PathBuf,
        /// Banco do caso (F64.5): reprova número, data ou valor sem apoio nele
        #[arg(long)]
        caso: Option<PathBuf>,
    },
}

fn ler(caminho: &Path) -> Result<Ato> {
    match std::fs::read_to_string(caminho) {
        Ok(t) => {
            serde_json::from_str(&t).with_context(|| format!("{} corrompido", caminho.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Ato::default()),
        Err(e) => Err(e).with_context(|| format!("lendo {}", caminho.display())),
    }
}

fn gravar(caminho: &Path, ato: &Ato) -> Result<()> {
    let tmp = caminho.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(ato)?)?;
    std::fs::rename(&tmp, caminho).with_context(|| format!("gravando {}", caminho.display()))
}

pub fn rodar(a: ArgsAto, json: bool) -> Result<i32> {
    let mut ato = ler(&a.estado)?;
    let mudou = match a.acao {
        AcaoAto::Questao { id, enunciado } => ato.adicionar_questao(&id, &enunciado).map(|_| true),
        AcaoAto::Tese {
            id,
            questao,
            parte,
            texto,
            origem,
        } => ato
            .adicionar_tese(Tese {
                id,
                questao,
                parte,
                texto,
                origem,
            })
            .map(|_| true),
        AcaoAto::Decidir {
            questao,
            resultado,
            por,
        } => ato.decidir(&questao, &resultado, &por).map(|_| true),
        AcaoAto::Corrigir {
            questao,
            resultado,
            por,
            motivo,
        } => ato
            .corrigir(&questao, &resultado, &por, &motivo)
            .map(|_| true),
        AcaoAto::Secao {
            id,
            marcador,
            trecho,
        } => ato
            .declarar_secao(Secao {
                id,
                marcador,
                trecho,
            })
            .map(|_| true),
        AcaoAto::Enfrentar { secao, tese } => ato.enfrentar(&secao, &tese).map(|_| true),
        AcaoAto::Conferir {
            citacao,
            por,
            nota,
            fonte,
        } => match fonte {
            Some(f) => {
                let onde = std::fs::canonicalize(&f)
                    .with_context(|| format!("lendo a fonte {}", f.display()))?;
                let conteudo = std::fs::read(&onde)
                    .with_context(|| format!("lendo a fonte {}", onde.display()))?;
                let quando = chrono::Utc::now().to_rfc3339();
                ato.conferir_na_fonte(
                    &citacao,
                    &por,
                    &nota,
                    &onde.to_string_lossy(),
                    &conteudo,
                    &quando,
                )
                .map(|reabertas| {
                    if !reabertas.is_empty() {
                        println!("a fonte mudou; confira de novo: {}", reabertas.join(", "));
                    }
                    true
                })
            }
            None => ato.conferir(&citacao, &por, &nota).map(|_| true),
        },
        AcaoAto::Norma {
            citacao,
            nao_se_aplica,
        } => {
            // Aqui só se reconhece a citação; a conferência no acervo é do `pronto`.
            let sem_acervo = Acervo::de_memoria(Vec::new());
            match nao_se_aplica {
                Some(m) => afastar(&mut ato.normas, &citacao, &m, &sem_acervo),
                None => levantar(&mut ato.normas, &citacao, &sem_acervo),
            }
            .map(|_| true)
            .map_err(ErroAto)
        }
        AcaoAto::Fatos { ano } => ato.fatos(ano).map(|_| true),
        AcaoAto::Rodada {
            papel,
            modelo,
            objecoes,
        } => (|| -> Result<bool, ErroAto> {
            let papel_enum = match papel.as_str() {
                "juiz" => Ok(zylos_juridico::contraditorio::Papel::Juiz),
                "adversario" | "adversário" => {
                    Ok(zylos_juridico::contraditorio::Papel::Adversario)
                }
                _ => Err(ErroAto(format!("papel desconhecido: {papel}"))),
            }?;
            let mut pares: Vec<(String, String)> = Vec::new();
            for obj in objecoes {
                let (alvo, texto) = obj
                    .split_once("::")
                    .ok_or_else(|| ErroAto("objeção sem alvo: use alvo::objeção".to_string()))?;
                pares.push((alvo.to_string(), texto.to_string()));
            }
            let ids = ato
                .contraditorio
                .registrar(papel_enum, &modelo, &pares)
                .map_err(ErroAto)?;
            if ids.is_empty() {
                println!("nada a opor");
            } else {
                println!("divergências: {}", ids.join(", "));
            }
            Ok(true)
        })(),
        AcaoAto::Responder {
            id,
            acolhida,
            texto,
            por,
        } => ato
            .contraditorio
            .responder(&id, acolhida, &texto, &por)
            .map(|_| true)
            .map_err(ErroAto),
        AcaoAto::Mapa => {
            if json {
                println!("{}", serde_json::to_string(&ato)?);
            } else {
                if let Some(ano) = ato.ano_fatos {
                    println!("fatos de {ano}");
                }
                for q in &ato.questoes {
                    println!("questão {}: {}", q.id, q.enunciado);
                    for t in ato.teses.iter().filter(|t| t.questao == q.id) {
                        println!("  tese {} ({}): {}", t.id, t.parte, t.texto);
                    }
                    for d in ato.decisoes.iter().filter(|d| d.questao == q.id) {
                        let marca = if d.corrigida { " (corrigida)" } else { "" };
                        println!("  decisão: {} por {}{marca}", d.resultado, d.por);
                    }
                }
                for n in &ato.normas {
                    match &n.nao_se_aplica {
                        Some(m) => println!("norma {}: não se aplica ({m})", n.citacao),
                        None => println!("norma {}", n.citacao),
                    }
                }
                let p = ato.pendencias();
                if !p.is_empty() {
                    println!("Falta a decisão do magistrado em: {}", p.join(", "));
                }
            }
            return Ok(0);
        }
        AcaoAto::Pronto {
            documento,
            acervo,
            caso,
        } => {
            let doc = std::fs::read_to_string(&documento)
                .with_context(|| format!("lendo {}", documento.display()))?;
            let acervo = Acervo::carregar(&acervo).context("lendo o acervo de normas")?;
            // F66.12: se o arquivo consultado mudou, a conferência feita nele não vale mais.
            let mut avisos_fonte = Vec::new();
            let mut atuais = std::collections::HashMap::new();
            for f in &ato.fontes.fontes {
                match std::fs::read(&f.onde) {
                    Ok(bytes) => {
                        atuais.insert(f.id.clone(), bytes);
                    }
                    Err(e) => {
                        avisos_fonte.push(format!("não consegui reler a fonte {}: {e}", f.onde))
                    }
                }
            }
            for (onde, citacoes) in ato.reabrir_mudadas(&atuais) {
                avisos_fonte.push(format!(
                    "a fonte {onde} mudou desde a conferência: confira de novo {}",
                    citacoes.join(", ")
                ));
            }
            let mut m = match caso {
                Some(c) => {
                    let caso = zylos_juridico::caso::Caso::abrir(&c).context("abrindo o caso")?;
                    let apoios = caso.apoios().context("lendo o caso")?;
                    for conclusao in caso.conclusoes().context("lendo o caso")? {
                        if let Some(motivo) = conclusao.a_rever {
                            avisos_fonte.push(format!(
                                "reveja a conclusão \"{}\": {motivo}",
                                conclusao.texto
                            ));
                        }
                    }
                    ato::manifesto_com_apoios(&ato, &doc, &acervo, Some(&apoios))
                }
                None => ato::manifesto(&ato, &doc, &acervo),
            };
            m.avisos.extend(avisos_fonte);
            if json {
                println!("{}", serde_json::to_string(&m)?);
            } else if m.pronto {
                println!("PRONTO: todos os portões abertos.");
            } else {
                println!("NÃO está pronto. Falta:");
                for f in &m.falta {
                    println!("  - {f}");
                }
            }
            if !json {
                for aviso in &m.avisos {
                    println!("aviso: {aviso}");
                }
            }
            return Ok(i32::from(!m.pronto));
        }
    };
    match mudou {
        Ok(_) => {
            gravar(&a.estado, &ato)?;
            println!("ok");
            Ok(0)
        }
        Err(e) => {
            eprintln!("recusado: {e}");
            Ok(1)
        }
    }
}
