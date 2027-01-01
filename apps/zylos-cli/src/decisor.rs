//! Decisor em sombra (F77): portão e exportação.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use zylos_decisor::portao::Regras;
use zylos_decisor::previsao::{CasoComResposta, Previsao};
use zylos_decisor::registro::{juntar, observados, Observado};
use zylos_evolucao::anti_sorte::RegrasAntiSorte;
use zylos_evolucao::decisor::{julgar, relatorio};
use zylos_evolucao::decisor_versoes::Tolerancia;
use zylos_evolucao::decisor_versoes::{self as versoes, pode_trocar, pontos_melhores, sem_piora};

use crate::decisor_noite::{comparar_versoes, ler_jsonl, temperaturas};

/// Subcomandos do decisor em sombra.
#[derive(Args)]
pub struct ArgsDecisor {
    /// O que fazer com o decisor em sombra.
    #[command(subcommand)]
    pub acao: AcaoDecisor,
}

/// Ações do decisor em sombra.
#[derive(Subcommand)]
pub enum AcaoDecisor {
    /// Julga os casos gravados contra as regras do portão.
    Portao {
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Mínimo de casos com sombra para avaliar um ponto (padrão: o das regras).
        #[arg(long)]
        minimo: Option<usize>,
    },
    /// Exporta os exemplos de treino em `treino.jsonl`, `validacao.jsonl` e `manifesto.json`.
    Exportar {
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Pasta de saída dos arquivos exportados.
        #[arg(long)]
        saida: PathBuf,
        /// Fração dos exemplos reservada para validação.
        #[arg(long, default_value_t = 0.1)]
        fracao_validacao: f64,
        /// Semente da divisão treino/validação.
        #[arg(long, default_value = "zylos")]
        semente: String,
    },
    /// Cria, rotula e junta exemplos inventados para treinar o decisor (F77.5).
    Exemplos(crate::decisor_exemplos::ArgsExemplos),
    /// Compara duas versões do decisor nos mesmos casos; termina com erro se a nova não serve.
    Comparar(ArgsComparar),
    /// Roda uma noite do decisor: erros do dia, exemplos novos, treino e troca (F77.10).
    /// Não faz nada enquanto não existir `noite.toml` na pasta.
    Noite {
        /// Pasta do decisor (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
    /// Lista os casos observados, os mais novos primeiro.
    Casos {
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Só os casos deste ponto, pelo rótulo (ex.: `juiz`).
        #[arg(long)]
        ponto: Option<String>,
        /// Inclui casos já com desfecho.
        #[arg(long)]
        todos: bool,
        /// Quantos casos mostrar no máximo.
        #[arg(long, default_value_t = 20)]
        limite: usize,
    },
    /// Anota o desfecho de um caso observado.
    Anotar {
        /// Id do caso.
        id: String,
        /// Opção certa, pelo id.
        opcao: String,
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
}

/// Argumentos de `comparar`.
#[derive(Args)]
pub struct ArgsComparar {
    /// Casos com a resposta certa, no formato de `validacao.jsonl`.
    #[arg(long)]
    pub casos: PathBuf,
    /// Previsões da versão que vale hoje. Sem elas, compara com a regra.
    #[arg(long)]
    pub atual: Option<PathBuf>,
    /// Previsões da versão nova.
    #[arg(long)]
    pub nova: PathBuf,
    /// O que está sendo comparado.
    #[arg(long, value_enum)]
    pub modo: ModoComparar,
    /// Grava aqui o resultado em JSON, com as temperaturas da versão nova.
    #[arg(long)]
    pub saida: Option<PathBuf>,
}

/// O que a versão nova precisa provar.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ModoComparar {
    /// Melhorar algum ponto sem piorar nenhum.
    Troca,
    /// Não perder acerto nem calibração (mesma versão, quantizada; F77.7).
    Quantizacao,
    /// Melhorar algum ponto: só nele o especialista fica no lugar do geral (F77.11).
    Especialistas,
}

/// Pasta padrão dos registros do decisor: `~/.zylos/decisor`.
fn pasta_padrao() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()).join("decisor")
}
/// Resolve a pasta de registros, usando o padrão quando não informada.
fn pasta_de(pasta: Option<PathBuf>) -> PathBuf {
    pasta.unwrap_or_else(pasta_padrao)
}

/// Roda o decisor em sombra: portão ou exportação.
pub async fn rodar(a: ArgsDecisor, json: bool) -> Result<()> {
    match a.acao {
        AcaoDecisor::Portao { pasta, minimo } => portao(pasta, minimo, json),
        AcaoDecisor::Exportar {
            pasta,
            saida,
            fracao_validacao,
            semente,
        } => exportar(pasta, saida, fracao_validacao, semente),
        AcaoDecisor::Exemplos(a) => crate::decisor_exemplos::rodar(a, json),
        AcaoDecisor::Comparar(a) => comparar(&a, json),
        AcaoDecisor::Noite { pasta } => crate::decisor_noite::rodar(&pasta_de(pasta)).await,
        AcaoDecisor::Casos {
            pasta,
            ponto,
            todos,
            limite,
        } => casos(pasta, ponto, todos, limite, json),
        AcaoDecisor::Anotar { id, opcao, pasta } => anotar_cli(pasta, id, opcao, json),
    }
}

/// Compara duas versões e diz se a nova serve.
fn comparar(a: &ArgsComparar, json: bool) -> Result<()> {
    let casos: Vec<CasoComResposta> = ler_jsonl(&a.casos)?;
    let nova: Vec<Previsao> = ler_jsonl(&a.nova)?;
    let atual: Option<Vec<Previsao>> = a.atual.as_deref().map(ler_jsonl).transpose()?;
    let tolerancia = match a.modo {
        ModoComparar::Quantizacao => Tolerancia::QUANTIZACAO,
        ModoComparar::Troca | ModoComparar::Especialistas => Tolerancia::TROCA,
    };
    let comparacoes = comparar_versoes(&casos, atual.as_deref(), &nova, &tolerancia)?;
    let melhores = pontos_melhores(&comparacoes);
    let aprovada = match a.modo {
        ModoComparar::Troca => pode_trocar(&comparacoes),
        ModoComparar::Quantizacao => sem_piora(&comparacoes),
        ModoComparar::Especialistas => !melhores.is_empty(),
    };
    let resultado = serde_json::to_string_pretty(&serde_json::json!({
        "aprovada": aprovada,
        "pontos_melhores": melhores,
        "temperaturas": temperaturas(&casos, &nova)?,
        "comparacoes": comparacoes,
    }))?;
    if let Some(saida) = &a.saida {
        crate::decisor_exemplos::gravar(saida, &resultado)?;
    }
    if json {
        println!("{resultado}");
    } else {
        print!("{}", versoes::relatorio(&comparacoes));
    }
    if !aprovada {
        bail!("a versão nova não passou na comparação");
    }
    Ok(())
}

/// Lista os casos observados, os mais novos primeiro.
fn casos(
    pasta: Option<PathBuf>,
    ponto: Option<String>,
    todos: bool,
    limite: usize,
    json: bool,
) -> Result<()> {
    let pasta = pasta_de(pasta);
    let achados = observados(&pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    let mostrados = casos_para_mostrar(achados, ponto.as_deref(), todos, limite);
    if json {
        let casos: Vec<_> = mostrados
            .iter()
            .map(|o| {
                serde_json::json!({
                    "id": o.caso.id,
                    "ponto": o.caso.ponto.rotulo(),
                    "escolha_da_regra": o.escolha_da_regra,
                    "sombra": o.sombra,
                    "desfecho": o.desfecho,
                    "estado": o.caso.estado,
                    "opcoes": o.caso.opcoes,
                })
            })
            .collect();
        let texto = serde_json::to_string_pretty(&serde_json::json!({ "casos": casos }))
            .context("falha ao serializar os casos em JSON")?;
        println!("{texto}");
        return Ok(());
    }
    if mostrados.is_empty() {
        println!("nenhum caso observado. Ligue a sombra com ZYLOS_DECISOR=sombra.");
        return Ok(());
    }
    for o in &mostrados {
        println!("{} ({})", o.caso.id, o.caso.ponto.rotulo());
        println!("  escolha da regra: {}", o.escolha_da_regra);
        if let Some(sombra) = &o.sombra {
            let opcao = sombra.escolha();
            println!("  decisor: {opcao} ({:.0}%)", sombra.prob(opcao) * 100.0);
        }
        if let Some((opcao, fonte)) = &o.desfecho {
            println!("  desfecho: {opcao} ({fonte})");
        }
        println!("  estado: {}", o.caso.estado);
        for opcao in &o.caso.opcoes {
            println!("  opção: {}: {}", opcao.id, opcao.descricao);
        }
    }
    Ok(())
}

/// Filtra os casos observados: só os sem desfecho, salvo `--todos`, e só o
/// ponto pedido. Devolve os mais novos primeiro, até `limite`.
fn casos_para_mostrar(
    mut casos: Vec<Observado>,
    ponto: Option<&str>,
    todos: bool,
    limite: usize,
) -> Vec<Observado> {
    if let Some(ponto) = ponto {
        casos.retain(|o| o.caso.ponto.rotulo() == ponto);
    }
    if !todos {
        casos.retain(|o| o.desfecho.is_none());
    }
    casos.sort_by_key(|c| std::cmp::Reverse(c.hora));
    casos.truncate(limite);
    casos
}

/// Anota o desfecho de um caso e confirma em uma linha.
fn anotar_cli(pasta: Option<PathBuf>, id: String, opcao: String, json: bool) -> Result<()> {
    let pasta = pasta_de(pasta);
    let texto = anotar(&pasta, &id, &opcao)
        .with_context(|| format!("não consegui anotar o desfecho de {id}"))?;
    if json {
        println!(
            "{}",
            serde_json::to_string(&serde_json::json!({ "texto": texto }))?
        );
    } else {
        println!("{texto}");
    }
    Ok(())
}

/// Anota o desfecho de um caso, conferindo id e opção. Devolve a confirmação.
fn anotar(pasta: &std::path::Path, id: &str, opcao: &str) -> Result<String> {
    let mut casos = observados(pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    casos.sort_by_key(|c| std::cmp::Reverse(c.hora));
    let Some(caso) = casos.iter().find(|o| o.caso.id == id) else {
        bail!("caso {id} não encontrado");
    };
    if !caso.caso.opcoes.iter().any(|o| o.id == opcao) {
        let ids: Vec<&str> = caso.caso.opcoes.iter().map(|o| o.id.as_str()).collect();
        bail!(
            "opção {opcao} não está no caso {id}; opções: {}",
            ids.join(", ")
        );
    }
    let tinha = caso.desfecho.is_some();
    zylos_decisor::registro::anotar_desfecho(pasta, id, opcao, "pessoa")
        .with_context(|| format!("não consegui gravar o desfecho de {id}"))?;
    if tinha {
        Ok(format!("desfecho de {id} trocado para {opcao} (pessoa)"))
    } else {
        Ok(format!("desfecho de {id} anotado: {opcao} (pessoa)"))
    }
}

/// Julga os casos da pasta e imprime o relatório do portão.
fn portao(pasta: Option<PathBuf>, minimo: Option<usize>, json: bool) -> Result<()> {
    let pasta = pasta_de(pasta);
    let mut regras = Regras::default();
    if let Some(minimo) = minimo {
        regras.minimo_casos = minimo;
    }
    let exemplos = juntar(&pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    let julgamentos = julgar(&exemplos, &regras, &RegrasAntiSorte::default());
    if json {
        let texto = serde_json::to_string_pretty(&julgamentos)
            .context("falha ao serializar os julgamentos em JSON")?;
        println!("{texto}");
    } else {
        println!("{}", relatorio(&julgamentos, &regras));
    }
    Ok(())
}

/// Exporta os exemplos de treino para a pasta de saída.
fn exportar(
    pasta: Option<PathBuf>,
    saida: PathBuf,
    fracao_validacao: f64,
    semente: String,
) -> Result<()> {
    let pasta = pasta_de(pasta);
    let exemplos = juntar(&pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    let x = zylos_agente::trajetorias::exportar_decisor(&exemplos, fracao_validacao, &semente);
    std::fs::create_dir_all(&saida)
        .with_context(|| format!("não consegui criar {}", saida.display()))?;
    let jsonl = |linhas: &[serde_json::Value]| -> String {
        linhas.iter().map(|l| format!("{l}\n")).collect()
    };
    let gravar = |nome: &str, conteudo: String| -> Result<()> {
        let caminho = saida.join(nome);
        std::fs::write(&caminho, conteudo)
            .with_context(|| format!("não consegui gravar {}", caminho.display()))
    };
    gravar("treino.jsonl", jsonl(&x.treino))?;
    gravar("validacao.jsonl", jsonl(&x.validacao))?;
    gravar(
        "manifesto.json",
        serde_json::to_string_pretty(&x.manifesto)?,
    )?;
    gravar(
        "descartadas.json",
        serde_json::to_string_pretty(&x.descartadas)?,
    )?;
    println!(
        "{} exemplos de treino, {} de validação e {} descartados, em {}",
        x.treino.len(),
        x.validacao.len(),
        x.descartadas.len(),
        saida.display()
    );
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_decisor::sombra::Gravador as _;
    use zylos_decisor::{Caso, Opcao, Ponto};

    #[test]
    fn pasta_padrao_eh_dentro_da_casa_zylos() {
        let pasta = pasta_padrao();
        assert!(
            pasta.ends_with("decisor"),
            "a pasta padrão deve terminar em decisor: {}",
            pasta.display()
        );
    }

    fn observado(
        id: &str,
        hora: u64,
        ponto: Ponto,
        desfecho: Option<(String, String)>,
    ) -> Observado {
        Observado {
            hora,
            caso: Caso {
                id: id.to_string(),
                ponto,
                estado: "estado".to_string(),
                opcoes: vec![
                    Opcao {
                        id: "a".to_string(),
                        descricao: "opção a".to_string(),
                    },
                    Opcao {
                        id: "b".to_string(),
                        descricao: "opção b".to_string(),
                    },
                ],
            },
            escolha_da_regra: "a".to_string(),
            sombra: None,
            desfecho,
        }
    }

    #[test]
    fn casos_para_mostrar_filtra_ponto_e_sem_desfecho() {
        let casos = vec![
            observado("c1", 10, Ponto::Juiz, None),
            observado("c2", 20, Ponto::Roteador, None),
            observado(
                "c3",
                30,
                Ponto::Juiz,
                Some(("a".to_string(), "pessoa".to_string())),
            ),
        ];
        let mostrados = casos_para_mostrar(casos, Some("juiz"), false, 20);
        assert_eq!(mostrados.len(), 1);
        assert_eq!(mostrados[0].caso.id, "c1");
    }

    #[test]
    fn casos_para_mostrar_todos_e_limite() {
        let casos = vec![
            observado("c1", 10, Ponto::Juiz, None),
            observado(
                "c2",
                20,
                Ponto::Juiz,
                Some(("a".to_string(), "pessoa".to_string())),
            ),
            observado("c3", 30, Ponto::Juiz, None),
        ];
        let mostrados = casos_para_mostrar(casos, None, true, 2);
        assert_eq!(mostrados.len(), 2);
        assert_eq!(mostrados[0].caso.id, "c3");
        assert_eq!(mostrados[1].caso.id, "c2");
    }

    #[test]
    fn anotar_grava_e_troca() {
        let pasta = std::env::temp_dir().join(format!("zylos-cli-anotar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let gravador = zylos_decisor::registro::GravadorJsonl::novo(
            &pasta,
            std::sync::Arc::new(|e: &str| e.to_string()),
        );
        gravador.gravar(&zylos_decisor::sombra::Registro {
            caso: Caso {
                id: "c1".to_string(),
                ponto: Ponto::Juiz,
                estado: "estado".to_string(),
                opcoes: vec![
                    Opcao {
                        id: "a".to_string(),
                        descricao: "opção a".to_string(),
                    },
                    Opcao {
                        id: "b".to_string(),
                        descricao: "opção b".to_string(),
                    },
                ],
            },
            escolha_da_regra: "a".to_string(),
            decisor: "teste".to_string(),
            sombra: None,
            erro: None,
            ms: 0,
        });
        let texto = anotar(&pasta, "c1", "b").unwrap();
        assert!(texto.contains("anotado"));
        let texto = anotar(&pasta, "c1", "a").unwrap();
        assert!(texto.contains("trocado"));
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn anotar_recusa_id_e_opcao_desconhecidos() {
        let pasta =
            std::env::temp_dir().join(format!("zylos-cli-anotar-err-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let gravador = zylos_decisor::registro::GravadorJsonl::novo(
            &pasta,
            std::sync::Arc::new(|e: &str| e.to_string()),
        );
        gravador.gravar(&zylos_decisor::sombra::Registro {
            caso: Caso {
                id: "c1".to_string(),
                ponto: Ponto::Juiz,
                estado: "estado".to_string(),
                opcoes: vec![
                    Opcao {
                        id: "a".to_string(),
                        descricao: "opção a".to_string(),
                    },
                    Opcao {
                        id: "b".to_string(),
                        descricao: "opção b".to_string(),
                    },
                ],
            },
            escolha_da_regra: "a".to_string(),
            decisor: "teste".to_string(),
            sombra: None,
            erro: None,
            ms: 0,
        });
        assert!(anotar(&pasta, "c9", "a")
            .unwrap_err()
            .to_string()
            .contains("não encontrado"));
        let erro = anotar(&pasta, "c1", "z").unwrap_err().to_string();
        assert!(erro.contains("a, b"));
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
