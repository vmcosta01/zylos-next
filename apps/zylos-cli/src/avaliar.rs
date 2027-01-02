//! `zylos eval`, `zylos custo` e `zylos rastros` (fase F5).

use crate::http::Falar;
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};
use zylos_egress::recibo;
use zylos_skills::regua::{Comparacao, Regua};

#[derive(Subcommand)]
pub enum EvalAcao {
    /// Lista os datasets
    Datasets,
    /// Roda um dataset contra um bot e, se pedir, compara com outros
    Rodar {
        /// Id do dataset
        dataset: String,
        /// Bot do lado A
        #[arg(long)]
        bot: String,
        /// Bots dos outros lados (pode repetir)
        #[arg(long)]
        comparar: Vec<String>,
        /// Bot cujo modelo dá a nota dos critérios "juiz"
        #[arg(long)]
        juiz: Option<String>,
        /// Não espera terminar: só mostra o id
        #[arg(long)]
        sem_esperar: bool,
    },
    /// Mostra um experimento
    Ver { id: String },
    /// Cria um dataset a partir de um arquivo JSONL (um caso por linha: `entrada`,
    /// `esperado?`, `criterios?`) ou CSV (`entrada,esperado`, com cabeçalho)
    Importar {
        arquivo: std::path::PathBuf,
        #[arg(long)]
        nome: String,
    },
    /// Compara dois experimentos lado a lado (nota, custo e tempo de cada lado e caso a caso)
    Comparar { a: String, b: String },
    /// Mede se a nota do juiz concorda com a sua: compara com os 👍, 👎 e correções que você
    /// deixou no chat (conversas marcadas com "Não usar para ensinar" ficam de fora)
    Juiz {
        /// Bot cujo modelo dá as notas. As conversas avaliadas vão para esse modelo
        #[arg(long)]
        juiz: String,
        /// O que é uma boa resposta
        #[arg(long, default_value = crate::medir_juiz::RUBRICA)]
        rubrica: String,
        /// Quantas vezes o juiz dá cada nota (a final é a média)
        #[arg(long, default_value = "1")]
        amostras: u32,
        /// Só as avaliações mais novas, até este tanto
        #[arg(long, default_value = "100")]
        maximo: usize,
    },
    /// Confere a retomada do trabalho anterior neste zylos: seis provas, sem modelo e sem gateway
    Recuperacao,
    /// Otimiza a ALMA.md de um bot num dataset (variações, avaliação e a melhor)
    Otimizar {
        #[arg(long)]
        bot: String,
        #[arg(long)]
        dataset: String,
        #[arg(long, default_value = "2")]
        rodadas: usize,
        #[arg(long, default_value = "3")]
        variacoes: usize,
        /// Bot cujo modelo escreve as variações (padrão: o próprio bot)
        #[arg(long)]
        propositor: Option<String>,
        #[arg(long)]
        juiz: Option<String>,
        /// Grava a melhor ALMA.md no bot se ela ganhar na validação
        #[arg(long)]
        aplicar: bool,
    },
    /// Skills sugeridas pelo minerador (sequências de ferramentas que se repetem nos rastros)
    Skills {
        #[arg(long, default_value = "3")]
        minimo: usize,
        /// Grava cada SKILL.md sugerida nesta pasta (uma subpasta por skill)
        #[arg(long)]
        salvar: Option<std::path::PathBuf>,
    },
    /// Curva de pontuação ao longo dos commits de uma execução
    Curva {
        /// Repositório git (padrão: diretório atual)
        #[arg(long, default_value = ".")]
        repo: std::path::PathBuf,
        /// Commit inicial (ponto de partida)
        #[arg(long)]
        de: String,
        /// Commit final (padrão: HEAD)
        #[arg(long, default_value = "HEAD")]
        ate: String,
        /// Quantidade de pontos (mínimo 6)
        #[arg(long, default_value = "6")]
        pontos: usize,
        /// Resultado final informado, para conferir o último ponto
        #[arg(long = "final")]
        resultado_final: f64,
        /// Tolerância da conferência do último ponto
        #[arg(long, default_value = "0.000001")]
        tolerancia: f64,
        /// Prefixo da linha de nota na saída do comando
        #[arg(long, default_value = "nota:")]
        prefixo: String,
        /// Limite de tempo do comando, em segundos
        #[arg(long, default_value = "600")]
        limite_s: u64,
        /// Comando a rodar na árvore (após `--`)
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        comando: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum RastrosAcao {
    /// Execuções recentes
    Listar {
        #[arg(long)]
        bot: Option<String>,
        #[arg(long, default_value = "20")]
        limite: usize,
    },
    /// Os spans de uma execução
    Ver { id: String },
    /// O rastro no formato OTLP/HTTP JSON; com `--enviar`, manda a um coletor OTLP
    /// (Langfuse: `https://cloud.langfuse.com/api/public/otel`, com `--cabecalhos
    /// "Authorization=Basic <base64 pk:sk>"`; Phoenix: `http://localhost:6006`; Jaeger,
    /// Tempo, Honeycomb...)
    Exportar {
        id: String,
        #[arg(long)]
        enviar: Option<String>,
        /// `chave=valor,chave2=valor2`, como `OTEL_EXPORTER_OTLP_HEADERS`
        #[arg(long, env = "OTEL_EXPORTER_OTLP_HEADERS")]
        cabecalhos: Option<String>,
    },
    /// As execuções concluídas como dados de ajuste fino (formato de chat com ferramentas):
    /// grava `treino.jsonl`, `validacao.jsonl` e `manifesto.json` na pasta
    Trajetorias {
        /// Pasta de saída
        #[arg(long, default_value = "trajetorias")]
        saida: std::path::PathBuf,
        #[arg(long)]
        bot: Option<String>,
        /// Fração para validação (0 a 0,5)
        #[arg(long, default_value = "0.1")]
        validacao: f64,
        /// Semente da divisão (a mesma semente mantém cada execução do mesmo lado)
        #[arg(long, default_value = "")]
        semente: String,
        /// Inclui execuções em que alguma ferramenta falhou
        #[arg(long)]
        aceitar_erros: bool,
    },
    /// Aulas para o modelo pequeno, só das tarefas que o professor passa e ele não (F109.3):
    /// grava `aulas.jsonl`, `prova.json` e `fora.json` na pasta
    Aulas {
        /// Uma tentativa por linha: {"tarefa", "origem": "publica|inventada|pessoal",
        /// "quem": "professor|aluno", "passou": true|false, "execucao": "<id>"}
        tentativas: std::path::PathBuf,
        /// Pasta de saída
        #[arg(long, default_value = "aulas")]
        saida: std::path::PathBuf,
        /// Fração das tarefas guardada para prova, sem aula (0 a 0,5)
        #[arg(long, default_value = "0.3")]
        prova: f64,
        /// Semente do sorteio da prova
        #[arg(long, default_value = "")]
        semente: String,
    },
}

/// Uma linha JSON por exemplo.
pub fn jsonl(v: &Value) -> String {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|x| format!("{x}\n"))
        .collect()
}

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

fn cliente() -> Result<reqwest::Client> {
    crate::http::cliente(std::time::Duration::from_secs(60))
}

async fn ler(r: reqwest::Response) -> Result<Value> {
    let ok = r.status().is_success();
    let txt = r.text().await.context("resposta do gateway ilegível")?;
    let v: Value = serde_json::from_str(&txt).unwrap_or(Value::Null);
    if !ok {
        let d = v["detail"].as_str().map(str::to_string).unwrap_or(txt);
        bail!("{}", d.trim());
    }
    Ok(v)
}

async fn get(base: &str, caminho: &str) -> Result<Value> {
    let r = cliente()?.get(url(base, caminho)).falar().await?;
    ler(r).await
}

async fn post(base: &str, caminho: &str, corpo: &Value) -> Result<Value> {
    let r = cliente()?
        .post(url(base, caminho))
        .json(corpo)
        .falar()
        .await?;
    ler(r).await
}

fn usd(v: &Value) -> String {
    format!("US$ {:.4}", v.as_f64().unwrap_or(0.0))
}

/// Tabela do resumo de um experimento, um lado por linha.
pub fn texto_do_experimento(x: &Value) -> String {
    let mut s = format!(
        "{} · {} · {}/{} casos\n",
        x["dataset_nome"].as_str().unwrap_or_default(),
        x["estado"].as_str().unwrap_or_default(),
        x["rodadas"].as_array().map(|a| a.len()).unwrap_or(0),
        x["total"].as_u64().unwrap_or(0),
    );
    s.push_str(&format!(
        "{:<16} {:>6} {:>13} {:>9} {:>7}\n",
        "lado", "nota", "custo", "tempo", "falhas"
    ));
    for l in x["resumo"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "{:<16} {:>6} {:>13} {:>8.1}s {:>7}\n",
            l["rotulo"].as_str().unwrap_or_default(),
            nota_ou_traco(&l["nota_media"], |n| format!("{n:.0}%")),
            usd(&l["custo_usd"]),
            l["segundos_medio"].as_f64().unwrap_or(0.0),
            l["falhas"].as_u64().unwrap_or(0),
        ));
    }
    s
}

pub fn texto_dos_custos(v: &Value) -> String {
    let mut s = format!(
        "Últimos {} dias: {} em {} execuções ({} tokens de entrada, {} de saída)\n",
        v["dias"].as_i64().unwrap_or(0),
        usd(&v["total_usd"]),
        v["execucoes"].as_u64().unwrap_or(0),
        v["tokens_entrada"].as_u64().unwrap_or(0),
        v["tokens_saida"].as_u64().unwrap_or(0),
    );
    for (titulo, lista, chave) in [
        ("Por bot", "por_bot", "bot"),
        ("Por modelo", "por_modelo", "modelo"),
        ("Por dia", "por_dia", "dia"),
    ] {
        let itens = v[lista].as_array().cloned().unwrap_or_default();
        if itens.is_empty() {
            continue;
        }
        s.push_str(&format!("\n{titulo}\n"));
        for i in itens {
            s.push_str(&format!(
                "  {:<24} {:>13}  {} chamadas\n",
                i[chave].as_str().unwrap_or_default(),
                usd(&i["custo_usd"]),
                i["chamadas"].as_u64().unwrap_or(0),
            ));
        }
    }
    if let Some(f) = v["por_ferramenta"].as_array().filter(|a| !a.is_empty()) {
        s.push_str("\nPor ferramenta\n");
        for i in f {
            s.push_str(&format!(
                "  {:<24} {:>5} chamadas  {:>3} erros  {:.1}s\n",
                i["ferramenta"].as_str().unwrap_or_default(),
                i["chamadas"].as_u64().unwrap_or(0),
                i["erros"].as_u64().unwrap_or(0),
                i["segundos"].as_f64().unwrap_or(0.0),
            ));
        }
    }
    s
}

pub fn texto_do_rastro(v: &Value) -> String {
    let mut s = String::new();
    for sp in v["spans"].as_array().into_iter().flatten() {
        let ini = sp["inicio"].as_str().unwrap_or_default();
        let fim = sp["fim"].as_str().unwrap_or_default();
        let dur = match (
            chrono::DateTime::parse_from_rfc3339(ini),
            chrono::DateTime::parse_from_rfc3339(fim),
        ) {
            (Ok(a), Ok(b)) => (b - a).num_milliseconds() as f64 / 1000.0,
            _ => 0.0,
        };
        let recuo = if sp["pai_id"].is_null() { "" } else { "  " };
        let custo = sp["atributos"]["zylos.custo_usd"]
            .as_f64()
            .map(|c| format!("  US$ {c:.4}"))
            .unwrap_or_default();
        let erro = if sp["erro"].as_bool().unwrap_or(false) {
            "  ERRO"
        } else {
            ""
        };
        s.push_str(&format!(
            "{recuo}{:<40} {:>7.2}s{custo}{erro}\n",
            sp["nome"].as_str().unwrap_or_default(),
            dur
        ));
    }
    s
}

pub async fn eval(base: &str, json_saida: bool, acao: EvalAcao) -> Result<()> {
    match acao {
        EvalAcao::Datasets => {
            let v = get(base, "datasets").await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for d in v["datasets"].as_array().into_iter().flatten() {
                    println!(
                        "{}  {}  ({} casos)",
                        d["id"].as_str().unwrap_or_default(),
                        d["nome"].as_str().unwrap_or_default(),
                        d["casos"]
                    );
                }
            }
        }
        EvalAcao::Rodar {
            dataset,
            bot,
            comparar,
            juiz,
            sem_esperar,
        } => {
            let mut lados = vec![json!({"bot": bot})];
            lados.extend(comparar.iter().map(|b| json!({"bot": b})));
            let mut corpo = json!({"dataset": dataset, "lados": lados});
            if let Some(j) = juiz {
                corpo["juiz"] = json!(j);
            }
            let v = post(base, "experimentos", &corpo).await?;
            let id = v["experimento_id"].as_str().unwrap_or_default().to_string();
            if sem_esperar {
                println!("{id}");
                return Ok(());
            }
            eprintln!("experimento {id} rodando...");
            loop {
                let x = get(base, &format!("experimentos/{id}")).await?;
                if x["estado"] == "concluido" {
                    if json_saida {
                        println!("{}", serde_json::to_string_pretty(&x)?);
                    } else {
                        print!("{}", texto_do_experimento(&x));
                    }
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
        }
        EvalAcao::Ver { id } => {
            let x = get(base, &format!("experimentos/{id}")).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&x)?);
            } else {
                print!("{}", texto_do_experimento(&x));
            }
        }
        EvalAcao::Importar { arquivo, nome } => {
            let texto = std::fs::read_to_string(&arquivo)
                .with_context(|| format!("não li {}", arquivo.display()))?;
            let casos = casos_do_arquivo(&arquivo.to_string_lossy(), &texto)?;
            let n = casos.len();
            let v = post(base, "datasets", &json!({"nome": nome, "casos": casos})).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{}  ({n} casos)", v["id"].as_str().unwrap_or_default());
            }
        }
        EvalAcao::Comparar { a, b } => {
            let xa = get(base, &format!("experimentos/{a}")).await?;
            let xb = get(base, &format!("experimentos/{b}")).await?;
            if json_saida {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "a": xa,
                        "b": xb,
                        "incomparavel": incomparavel(&xa, &xb),
                    }))?
                );
            } else {
                print!("{}", texto_da_comparacao(&xa, &xb));
            }
        }
        EvalAcao::Juiz {
            juiz,
            rubrica,
            amostras,
            maximo,
        } => {
            let r = cliente()?
                .get(url(base, "correcoes/exportar"))
                .falar()
                .await?;
            let status = r.status();
            let texto = r.text().await.context("resposta do gateway ilegível")?;
            if !status.is_success() {
                bail!("o gateway respondeu {status} {texto}");
            }
            let avaliadas = crate::medir_juiz::ler_avaliadas(&texto, maximo)?;
            let itens = crate::medir_juiz::itens(&avaliadas);
            let notas = if itens.is_empty() {
                Value::Null
            } else {
                eprintln!("o juiz vai dar {} notas; pode demorar...", itens.len());
                let corpo =
                    json!({"juiz": juiz, "rubrica": rubrica, "amostras": amostras, "itens": itens});
                // O pedido só volta com todas as notas.
                let r = crate::http::cliente(std::time::Duration::from_secs(3600))?
                    .post(url(base, "juiz/notas"))
                    .json(&corpo)
                    .falar()
                    .await?;
                let notas = ler(r).await?;
                if !notas["notas"].is_array() {
                    bail!("o gateway respondeu sem as notas do juiz");
                }
                notas
            };
            let medida = crate::medir_juiz::medir(&avaliadas, &notas);
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&medida)?);
            } else {
                print!("{}", medida.texto());
            }
        }
        EvalAcao::Recuperacao => {
            let provas = zylos_avaliacao::compactacao_dura::bateria_de_recuperacao().await;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&provas)?);
            } else {
                for p in &provas {
                    let marca = if p.passou { "passou" } else { "FALHOU" };
                    println!("{marca}: {} ({})", p.nome, p.detalhe);
                }
            }
            let falharam = provas.iter().filter(|p| !p.passou).count();
            if falharam > 0 {
                bail!("{falharam} de {} provas falharam", provas.len());
            }
        }
        EvalAcao::Otimizar {
            bot,
            dataset,
            rodadas,
            variacoes,
            propositor,
            juiz,
            aplicar,
        } => {
            let mut corpo =
                json!({"bot": bot, "dataset": dataset, "rodadas": rodadas, "variacoes": variacoes});
            if let Some(p) = propositor {
                corpo["propositor"] = json!(p);
            }
            if let Some(j) = juiz {
                corpo["juiz"] = json!(j);
            }
            let v = post(base, "otimizacoes", &corpo).await?;
            let id = v["otimizacao_id"].as_str().unwrap_or_default().to_string();
            eprintln!("otimização {id} rodando...");
            let mut ultima = String::new();
            let x = loop {
                let x = get(base, &format!("otimizacoes/{id}")).await?;
                if x["estado"] != "rodando" {
                    break x;
                }
                let etapa = x["etapa"].as_str().unwrap_or_default().to_string();
                if etapa != ultima {
                    eprintln!("  {etapa}");
                    ultima = etapa;
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            };
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&x)?);
            } else {
                println!(
                    "validação: original {:.1} → melhor {:.1} ({:+.1} pontos)\n{}",
                    x["validacao_original"].as_f64().unwrap_or(0.0),
                    x["validacao_melhor"].as_f64().unwrap_or(0.0),
                    x["ganho_pontos"].as_f64().unwrap_or(0.0),
                    x["explicacao"].as_str().unwrap_or_default()
                );
                if let Some(e) = x["erro"].as_str() {
                    println!("aviso: {e}");
                }
            }
            if aplicar {
                if x["ganho_pontos"].as_f64().unwrap_or(0.0) > 0.0 {
                    let r = post(base, &format!("otimizacoes/{id}/aplicar"), &json!({})).await?;
                    eprintln!(
                        "ALMA.md aplicada (anterior em {})",
                        r["copia_anterior"].as_str().unwrap_or_default()
                    );
                } else {
                    eprintln!("nada aplicado: a melhor não ganhou na validação");
                }
            }
        }
        EvalAcao::Curva {
            repo,
            de,
            ate,
            pontos,
            resultado_final,
            tolerancia,
            prefixo,
            limite_s,
            comando,
        } => {
            let pontuador = zylos_avaliacao::curva::PorComando {
                comando,
                prefixo,
                limite: std::time::Duration::from_secs(limite_s),
            };
            let pedido = zylos_avaliacao::curva::Pedido {
                repo,
                de,
                ate,
                pontos,
                resultado_final,
                tolerancia,
            };
            let curva =
                zylos_avaliacao::curva::medir(&pedido, &pontuador).map_err(anyhow::Error::msg)?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&curva)?);
            } else {
                print!("{}", curva.markdown());
            }
            if !curva.verificada {
                std::process::exit(1);
            }
        }
        EvalAcao::Skills { minimo, salvar } => {
            let v = get(base, &format!("skills/sugeridas?minimo={minimo}")).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{} execuções lidas", v["execucoes_lidas"]);
                for s in v["sugestoes"].as_array().into_iter().flatten() {
                    println!(
                        "{}  (em {} execuções)  {}",
                        s["nome"].as_str().unwrap_or_default(),
                        s["apoio"],
                        s["passos"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(" → ")
                    );
                }
            }
            if let Some(pasta) = salvar {
                for s in v["sugestoes"].as_array().into_iter().flatten() {
                    let nome = s["nome"].as_str().unwrap_or("skill");
                    let d = pasta.join(nome);
                    std::fs::create_dir_all(&d)?;
                    std::fs::write(
                        d.join("SKILL.md"),
                        s["skill_md"].as_str().unwrap_or_default(),
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// A URL de traces de um coletor: base (`http://localhost:4318`) ou já `.../v1/traces`.
pub fn url_otlp(destino: &str) -> String {
    let b = destino.trim_end_matches('/');
    if b.ends_with("/v1/traces") {
        b.to_string()
    } else {
        format!("{b}/v1/traces")
    }
}

/// `a=1,b=2` → pares (o valor pode ter `=`, como no base64).
pub fn pares(t: &str) -> Vec<(String, String)> {
    t.split(',')
        .filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            let k = k.trim();
            (!k.is_empty()).then(|| (k.to_string(), v.trim().to_string()))
        })
        .collect()
}

/// Casos de um arquivo JSONL ou CSV (`entrada,esperado`, primeira linha é o cabeçalho).
pub fn casos_do_arquivo(nome: &str, texto: &str) -> Result<Vec<Value>> {
    let mut casos = Vec::new();
    if nome.to_lowercase().ends_with(".csv") {
        for (i, linha) in texto.lines().enumerate().skip(1) {
            if linha.trim().is_empty() {
                continue;
            }
            let campos = campos_csv(linha);
            let entrada = campos.first().cloned().unwrap_or_default();
            if entrada.trim().is_empty() {
                bail!("linha {}: sem entrada", i + 1);
            }
            let mut c = json!({"entrada": entrada});
            if let Some(e) = campos.get(1).filter(|e| !e.trim().is_empty()) {
                c["esperado"] = json!(e);
            }
            casos.push(c);
        }
    } else {
        for (i, linha) in texto.lines().enumerate() {
            if linha.trim().is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(linha)
                .with_context(|| format!("linha {}: JSON inválido", i + 1))?;
            if !v["entrada"].is_string() {
                bail!("linha {}: falta `entrada`", i + 1);
            }
            casos.push(v);
        }
    }
    if casos.is_empty() {
        bail!("o arquivo não tem casos");
    }
    Ok(casos)
}

/// Um campo CSV com aspas duplas (e `""` dentro delas).
fn campos_csv(linha: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut it = linha.chars().peekable();
    while let Some(c) = it.next() {
        match (c, aspas) {
            ('"', true) if it.peek() == Some(&'"') => {
                atual.push('"');
                it.next();
            }
            ('"', _) => aspas = !aspas,
            (',', false) => v.push(std::mem::take(&mut atual)),
            _ => atual.push(c),
        }
    }
    v.push(atual);
    v
}

/// A nota de 0 a 100, ou "—" quando nada foi medido.
fn nota_ou_traco(nota: &Value, formato: impl Fn(f64) -> String) -> String {
    nota.as_f64()
        .map_or_else(|| "—".to_string(), |n| formato(n * 100.0))
}

/// Por que as notas de dois experimentos não se comparam (63.14), ou `None` se comparam.
/// Experimentos antigos, os dois sem régua, seguem como antes.
fn incomparavel(a: &Value, b: &Value) -> Option<String> {
    let ler = |x: &Value| serde_json::from_value::<Option<Regua>>(x["regua"].clone());
    let (Ok(a), Ok(b)) = (ler(a), ler(b)) else {
        return Some("não entendi a régua de uma das medições".into());
    };
    match Regua::comparar(b.as_ref(), a.as_ref()) {
        Comparacao::Comparavel => None,
        Comparacao::Incomparavel(motivo) => Some(motivo),
    }
}

/// Dois experimentos lado a lado.
pub fn texto_da_comparacao(a: &Value, b: &Value) -> String {
    let mut s = String::new();
    for (rot, x) in [("A", a), ("B", b)] {
        for l in x["resumo"].as_array().into_iter().flatten() {
            s.push_str(&format!(
                "{rot} {:<20} nota {:>5}  {}  {:>6.2}s  falhas {}\n",
                l["rotulo"].as_str().unwrap_or_default(),
                nota_ou_traco(&l["nota_media"], |n| format!("{n:.1}")),
                usd(&l["custo_usd"]),
                l["segundos_medio"].as_f64().unwrap_or(0.0),
                l["falhas"],
            ));
        }
    }
    let nota = |x: &Value, caso: &str| {
        x["rodadas"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["caso_id"] == caso && r["lado"] == 0)
            .map(|r| r["nota"].as_f64().unwrap_or(0.0))
            .next()
    };
    let mut casos: Vec<String> = a["rodadas"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r["caso_id"].as_str().map(str::to_string))
        .collect();
    casos.sort();
    casos.dedup();
    let mut melhor = Vec::new();
    let mut pior = Vec::new();
    for c in &casos {
        if let (Some(x), Some(y)) = (nota(a, c), nota(b, c)) {
            if y > x + 1e-9 {
                melhor.push(c.as_str());
            } else if y + 1e-9 < x {
                pior.push(c.as_str());
            }
        }
    }
    if let Some(motivo) = incomparavel(a, b) {
        s.push_str(&format!(
            "incomparável: {motivo}. Rode os dois com o mesmo dataset, o mesmo juiz e as mesmas amostras.\n"
        ));
    } else {
        let lista = |casos: &[&str]| {
            if casos.is_empty() {
                String::new()
            } else {
                format!(" ({})", casos.join(", "))
            }
        };
        s.push_str(&format!(
            "B melhor que A em {} caso(s){}; pior em {}{}\n",
            melhor.len(),
            lista(&melhor),
            pior.len(),
            lista(&pior),
        ));
    }
    s
}

/// `--desde 7d` ou `--desde 30` → dias.
pub fn dias(desde: &str) -> Result<i64> {
    let t = desde.trim().trim_end_matches(['d', 'D']);
    t.parse::<i64>()
        .ok()
        .filter(|n| *n > 0)
        .with_context(|| format!("--desde precisa ser em dias, como 7d (veio {desde})"))
}

pub async fn custo(base: &str, json_saida: bool, desde: &str, bot: Option<String>) -> Result<()> {
    let mut caminho = format!("custos?dias={}", dias(desde)?);
    if let Some(b) = bot {
        caminho.push_str(&format!("&bot={b}"));
    }
    let v = get(base, &caminho).await?;
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        print!("{}", texto_dos_custos(&v));
    }
    Ok(())
}

pub async fn rastros(base: &str, json_saida: bool, acao: RastrosAcao) -> Result<()> {
    match acao {
        RastrosAcao::Listar { bot, limite } => {
            let mut c = format!("execucoes?limite={limite}");
            if let Some(b) = bot {
                c.push_str(&format!("&bot={b}"));
            }
            let v = get(base, &c).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for e in v["execucoes"].as_array().into_iter().flatten() {
                    println!(
                        "{}  {:<12} {:<22} {}  {}",
                        e["id"].as_str().unwrap_or_default(),
                        e["bot"].as_str().unwrap_or_default(),
                        e["estado"].as_str().unwrap_or_default(),
                        usd(&e["gasto"]["custo_usd"]),
                        e["tarefa"]
                            .as_str()
                            .unwrap_or_default()
                            .chars()
                            .take(60)
                            .collect::<String>(),
                    );
                }
            }
        }
        RastrosAcao::Ver { id } => {
            let v = get(base, &format!("execucoes/{id}/rastro")).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", texto_do_rastro(&v));
            }
        }
        RastrosAcao::Exportar {
            id,
            enviar,
            cabecalhos,
        } => {
            let v = get(base, &format!("execucoes/{id}/rastro/otlp")).await?;
            match enviar {
                None => println!("{}", serde_json::to_string_pretty(&v)?),
                Some(destino) => {
                    let url = url_otlp(&destino);
                    let destino = recibo::Destino::de_url(recibo::TipoDestino::Conector, &url);
                    let consentimento = recibo::Consentimento::Configuracao {
                        chave: "rastros:enviar".into(),
                    };
                    recibo::registrar(&destino, v.to_string().as_bytes(), consentimento)
                        .map_err(|b| anyhow::anyhow!("envio bloqueado: {b:?}"))?;
                    let mut r = cliente()?.post(&url).json(&v);
                    for (k, val) in pares(cabecalhos.as_deref().unwrap_or("")) {
                        r = r.header(k, val);
                    }
                    let resp = r.send().await.context("o coletor não respondeu")?;
                    let st = resp.status();
                    if !st.is_success() {
                        let t = resp.text().await.unwrap_or_default();
                        bail!("o coletor respondeu {st}: {}", t.trim());
                    }
                    let n = v["resourceSpans"][0]["scopeSpans"][0]["spans"]
                        .as_array()
                        .map_or(0, Vec::len);
                    println!("{n} spans enviados para {url}");
                }
            }
        }
        RastrosAcao::Trajetorias {
            saida,
            bot,
            validacao,
            semente,
            aceitar_erros,
        } => {
            let mut c = format!(
                "trajetorias?validacao={validacao}&aceitar_erros={aceitar_erros}&semente={}",
                url_cod(&semente)
            );
            if let Some(b) = bot {
                c.push_str(&format!("&bot={}", url_cod(&b)));
            }
            let v = get(base, &c).await?;
            std::fs::create_dir_all(&saida)?;
            std::fs::write(saida.join("treino.jsonl"), jsonl(&v["treino"]))?;
            std::fs::write(saida.join("validacao.jsonl"), jsonl(&v["validacao"]))?;
            std::fs::write(
                saida.join("manifesto.json"),
                serde_json::to_string_pretty(
                    &serde_json::json!({"exemplos": v["manifesto"], "descartadas": v["descartadas"]}),
                )?,
            )?;
            let n = |k: &str| v[k].as_array().map_or(0, Vec::len);
            if json_saida {
                println!(
                    "{}",
                    serde_json::json!({"treino": n("treino"), "validacao": n("validacao"), "descartadas": v["descartadas"]})
                );
            } else {
                println!(
                    "{} exemplos de treino e {} de validação em {}; {} execução(ões) ficaram de fora (motivos em manifesto.json)",
                    n("treino"),
                    n("validacao"),
                    saida.display(),
                    n("descartadas")
                );
            }
        }
        RastrosAcao::Aulas {
            tentativas,
            saida,
            prova,
            semente,
        } => {
            let texto = std::fs::read_to_string(&tentativas)
                .with_context(|| format!("não consegui ler {}", tentativas.display()))?;
            let linhas = texto
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim().is_empty())
                .map(|(i, l)| {
                    serde_json::from_str(l).with_context(|| format!("linha {} inválida", i + 1))
                })
                .collect::<Result<Vec<Value>>>()?;
            let v = post(
                base,
                "trajetorias/aulas",
                &serde_json::json!({"tentativas": linhas, "prova": prova, "semente": semente}),
            )
            .await?;
            std::fs::create_dir_all(&saida)?;
            std::fs::write(saida.join("aulas.jsonl"), jsonl(&v["treino"]))?;
            for nome in ["prova", "fora"] {
                std::fs::write(
                    saida.join(format!("{nome}.json")),
                    serde_json::to_string_pretty(&v[nome])?,
                )?;
            }
            let n = |k: &str| v[k].as_array().map_or(0, Vec::len);
            if json_saida {
                println!(
                    "{}",
                    serde_json::json!({"aulas": n("treino"), "prova": v["prova"], "fora": v["fora"]})
                );
            } else {
                println!(
                    "{} aula(s) em {}; {} tarefa(s) guardada(s) para prova; {} ficaram de fora (motivos em fora.json)",
                    n("treino"),
                    saida.display(),
                    n("prova"),
                    n("fora")
                );
            }
        }
    }
    Ok(())
}

fn url_cod(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trajetorias_em_jsonl() {
        let v = serde_json::json!([{"messages": [{"role": "user", "content": "a\nb"}]}, {"messages": []}]);
        let t = jsonl(&v);
        assert_eq!(t.lines().count(), 2);
        // A ordem das chaves muda com o recurso `preserve_order` do serde_json, ligado por
        // outros pacotes do workspace: confere a linha lida de volta.
        let primeira: Value = serde_json::from_str(t.lines().next().unwrap()).unwrap();
        assert_eq!(primeira, v[0], "{t}");
        assert_eq!(jsonl(&Value::Null), "");
        assert_eq!(url_cod("a b&c"), "a%20b%26c");
    }

    #[test]
    fn comparacao_exige_mesma_regua() {
        let regua = |motor: &str| Regua::de(&json!({"versao": 1}), motor, 2);
        let exp = |motor: &str| {
            json!({
                "resumo": [],
                "rodadas": [],
                "regua": regua(motor),
            })
        };
        assert_eq!(incomparavel(&exp("a/m1"), &exp("a/m1")), None);
        assert_eq!(
            incomparavel(&exp("a/m1"), &exp("b/m2")),
            Some("o motor (juiz) mudou".to_string())
        );
        let sem = json!({"resumo": [], "rodadas": []});
        assert_eq!(incomparavel(&sem, &sem), None);
        assert!(incomparavel(&sem, &exp("a/m1")).is_some());
        assert!(incomparavel(&json!({"regua": "x"}), &exp("a/m1")).is_some());
        let texto = texto_da_comparacao(&exp("a/m1"), &exp("b/m2"));
        assert!(texto.contains("incomparável"), "{texto}");
        assert!(!texto.contains("melhor que"), "{texto}");
        let texto = texto_da_comparacao(&sem, &sem);
        assert!(texto.contains("B melhor que A"), "{texto}");
    }

    #[test]
    fn casos_de_jsonl_e_csv() {
        let j = casos_do_arquivo(
            "c.jsonl",
            "{\"entrada\": \"oi\", \"esperado\": \"olá\"}\n\n{\"entrada\": \"2+2\"}\n",
        )
        .unwrap();
        assert_eq!(j.len(), 2);
        assert_eq!(j[0]["esperado"], "olá");
        assert!(casos_do_arquivo("c.jsonl", "{\"x\": 1}").is_err());
        let c = casos_do_arquivo(
            "c.csv",
            "entrada,esperado\n\"Quanto é 1,5 + 1?\",\"2,5\"\nsó entrada,\n",
        )
        .unwrap();
        assert_eq!(c[0]["entrada"], "Quanto é 1,5 + 1?");
        assert_eq!(c[0]["esperado"], "2,5");
        assert!(c[1].get("esperado").is_none());
        assert!(casos_do_arquivo("c.csv", "entrada,esperado\n").is_err());
    }

    #[test]
    fn otlp_url_e_cabecalhos() {
        assert_eq!(
            url_otlp("http://localhost:6006/"),
            "http://localhost:6006/v1/traces"
        );
        assert_eq!(
            url_otlp("https://cloud.langfuse.com/api/public/otel/v1/traces"),
            "https://cloud.langfuse.com/api/public/otel/v1/traces"
        );
        assert_eq!(
            pares("Authorization=Basic cGs6c2s=, x-a = 1"),
            vec![
                ("Authorization".to_string(), "Basic cGs6c2s=".to_string()),
                ("x-a".to_string(), "1".to_string())
            ]
        );
    }

    #[test]
    fn le_dias() {
        assert_eq!(dias("7d").unwrap(), 7);
        assert_eq!(dias("30").unwrap(), 30);
        assert!(dias("semana").is_err());
        assert!(dias("0d").is_err());
    }

    #[test]
    fn tabelas() {
        let x = json!({
            "dataset_nome": "contas", "estado": "concluido", "total": 2,
            "rodadas": [{}, {}],
            "resumo": [{"rotulo": "A", "nota_media": 0.5, "custo_usd": 0.01, "segundos_medio": 1.5, "falhas": 1}]
        });
        let t = texto_do_experimento(&x);
        assert!(t.contains("2/2"));
        assert!(t.contains("50%"));
        let c = texto_dos_custos(&json!({"dias": 7, "total_usd": 1.0, "execucoes": 2,
            "por_bot": [{"bot": "calc", "custo_usd": 1.0, "chamadas": 3}]}));
        assert!(c.contains("calc"));
        let r = texto_do_rastro(&json!({"spans": [
            {"nome": "invoke_agent calc", "pai_id": null, "inicio": "2026-01-01T00:00:00Z", "fim": "2026-01-01T00:00:02Z", "atributos": {}},
            {"nome": "chat m", "pai_id": "x", "inicio": "2026-01-01T00:00:00Z", "fim": "2026-01-01T00:00:01Z", "atributos": {"zylos.custo_usd": 0.5}, "erro": true}
        ]}));
        assert!(r.contains("2.00s"));
        assert!(r.contains("  chat m"));
        assert!(r.contains("ERRO"));
    }
}
