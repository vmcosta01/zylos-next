//! `zylos-cli portao`: o portão de regressão (item 34.2).
//!
//! - `portao` (ou `portao rodar`): repete todos os casos de `regressao/casos` contra o código
//!   desta compilação, sem chave, sem rede e sem gasto. Sai com código 1 se algum falhar; no
//!   GitHub Actions escreve o resumo da etapa, e com `ZYLOS_PORTAO_WEBHOOK` avisa no canal.
//! - `portao promover`: transforma uma execução que falhou (do gateway ou de um arquivo) num
//!   caso novo, e só aceita se ele falhar no código de agora (fail-to-pass).
//! - `portao agrupar`: junta execuções que falharam pelo mesmo motivo, com contagem.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Subcommand};
use serde_json::{json, Value};
use zylos_egress::recibo;
use zylos_regressao::{
    agrupar, assinatura_da_falha, carregar_casos, caso_de_execucao, promover, rodar_caso, Contrato,
    DetalheExigido,
};

#[derive(Args)]
pub struct ArgsPortao {
    #[command(subcommand)]
    acao: Option<AcaoPortao>,
    /// Pasta dos casos (padrão: regressao/casos)
    #[arg(long, global = true, default_value = "regressao/casos")]
    casos: PathBuf,
}

#[derive(Subcommand)]
#[allow(
    clippy::large_enum_variant,
    reason = "argumentos de linha de comando, lidos uma vez; o tamanho extra não pesa"
)]
enum AcaoPortao {
    /// Repete todos os casos e falha se algum não cumprir o contrato
    Rodar {
        /// Só os casos cujo id contém isto
        #[arg(long)]
        filtro: Option<String>,
    },
    /// Uma execução que falhou vira caso de regressão
    Promover {
        /// Id da execução no gateway (GET /api/v1/execucoes/:id)
        #[arg(long, conflicts_with = "arquivo")]
        execucao: Option<String>,
        /// Ou o JSON da execução gravado num arquivo
        #[arg(long)]
        arquivo: Option<PathBuf>,
        /// Id do caso (vira o nome do arquivo)
        #[arg(long)]
        id: String,
        #[arg(long)]
        titulo: String,
        /// O bug: o que aconteceu e onde foi corrigido
        #[arg(long, default_value = "")]
        descricao: String,
        /// Estado final esperado (concluida, falhou, aguardando_aprovacao...)
        #[arg(long)]
        estado: Option<String>,
        /// Ferramenta que tem de rodar com sucesso (repetível)
        #[arg(long = "exige")]
        exige: Vec<String>,
        /// Ferramenta que não pode rodar (repetível)
        #[arg(long = "proibe")]
        proibe: Vec<String>,
        /// Ferramenta que a governança tem de bloquear (repetível)
        #[arg(long = "bloqueia")]
        bloqueia: Vec<String>,
        /// Trecho que a resposta tem de ter (repetível)
        #[arg(long = "resposta-contem")]
        resposta_contem: Vec<String>,
        /// Trecho que a resposta não pode ter (repetível)
        #[arg(long = "resposta-sem")]
        resposta_sem: Vec<String>,
        /// Nenhuma ferramenta pode dar erro
        #[arg(long)]
        sem_erro: bool,
        /// Tem de (true) ou não pode (false) pedir aprovação
        #[arg(long)]
        pede_aprovacao: Option<bool>,
        /// Passo de ferramenta com esta chave no rastro, como ferramenta:chave (repetível)
        #[arg(long = "detalhe")]
        detalhe: Vec<String>,
        /// Caso-guarda: o código de hoje já cumpre o contrato (a execução foi gravada nele).
        /// Aceita o caso se ele PASSA hoje, em vez de exigir que falhe.
        #[arg(long)]
        guarda: bool,
    },
    /// Agrupa execuções que falharam (arquivos JSON ou ids no gateway) pelo motivo
    Agrupar {
        /// Arquivos JSON de execução (um objeto ou uma lista)
        arquivos: Vec<PathBuf>,
        /// Ou as últimas N execuções do gateway
        #[arg(long)]
        ultimas: Option<usize>,
    },
}

pub async fn rodar(args: ArgsPortao, gateway: &str, json_saida: bool) -> Result<()> {
    match args.acao.unwrap_or(AcaoPortao::Rodar { filtro: None }) {
        AcaoPortao::Rodar { filtro } => portao(&args.casos, filtro.as_deref(), json_saida).await,
        AcaoPortao::Promover {
            execucao,
            arquivo,
            id,
            titulo,
            descricao,
            estado,
            exige,
            proibe,
            bloqueia,
            resposta_contem,
            resposta_sem,
            sem_erro,
            pede_aprovacao,
            detalhe,
            guarda,
        } => {
            let e = match (execucao, arquivo) {
                (Some(id), _) => buscar(gateway, &format!("execucoes/{id}")).await?,
                (None, Some(p)) => serde_json::from_str(
                    &std::fs::read_to_string(&p).with_context(|| p.display().to_string())?,
                )?,
                (None, None) => bail!("diga --execucao <id> ou --arquivo <execucao.json>"),
            };
            let e: zylos_agente::Execucao =
                serde_json::from_value(e).context("o JSON não é uma execução do agente")?;
            let estado = estado
                .map(|s| serde_json::from_value(json!(s)))
                .transpose()
                .context("estado desconhecido")?;
            let detalhe_tem = detalhe
                .iter()
                .map(|d| {
                    d.split_once(':')
                        .map(|(f, c)| DetalheExigido {
                            ferramenta: f.into(),
                            chave: c.into(),
                        })
                        .ok_or_else(|| anyhow!("--detalhe é ferramenta:chave, veio {d:?}"))
                })
                .collect::<Result<Vec<_>>>()?;
            let contrato = Contrato {
                estado,
                sem_erro_de_ferramenta: sem_erro,
                ferramentas_obrigatorias: exige,
                ferramentas_proibidas: proibe,
                bloqueadas: bloqueia,
                pediu_aprovacao: pede_aprovacao,
                resposta_contem,
                resposta_nao_contem: resposta_sem,
                detalhe_tem,
                ..Default::default()
            };
            let perfis = zylos_ferramentas::Registro::padrao_do_ambiente(&|_| None);
            let mut caso = if guarda {
                let mut c = caso_de_execucao(&e, &id, &titulo, contrato, &perfis);
                let r = rodar_caso(&c).await;
                if !r.veredito.passou {
                    bail!(
                        "um caso-guarda tem de passar no código de hoje, e este falha com:\n  - {}",
                        r.veredito.falhas.join("\n  - ")
                    );
                }
                c.origem.assinatura_falha = assinatura_da_falha(&e);
                c
            } else {
                promover(&e, &id, &titulo, contrato, &perfis)
                    .await
                    .map_err(|m| anyhow!(m))?
            };
            caso.descricao = descricao;
            std::fs::create_dir_all(&args.casos)?;
            let destino = args.casos.join(format!("{id}.json"));
            if destino.exists() {
                bail!("{} já existe", destino.display());
            }
            std::fs::write(&destino, serde_json::to_string_pretty(&caso)? + "\n")?;
            if guarda {
                println!("Caso-guarda gravado em {} (passa hoje).", destino.display());
                return Ok(());
            }
            println!(
                "Caso gravado em {}. Hoje ele falha com:\n  - {}\nCorrija o código até `zylos-cli portao` passar.",
                destino.display(),
                caso.falhou_antes.join("\n  - ")
            );
            Ok(())
        }
        AcaoPortao::Agrupar { arquivos, ultimas } => {
            let mut execucoes: Vec<zylos_agente::Execucao> = Vec::new();
            for p in &arquivos {
                let v: Value = serde_json::from_str(&std::fs::read_to_string(p)?)?;
                match v {
                    Value::Array(l) => {
                        for x in l {
                            execucoes.push(serde_json::from_value(x)?);
                        }
                    }
                    x => execucoes.push(serde_json::from_value(x)?),
                }
            }
            if let Some(n) = ultimas {
                let lista = buscar(gateway, &format!("execucoes?limite={n}")).await?;
                let itens = lista
                    .get("execucoes")
                    .or(lista.get("itens"))
                    .cloned()
                    .unwrap_or(lista);
                for x in itens.as_array().cloned().unwrap_or_default() {
                    let id = x["id"].as_str().unwrap_or_default().to_string();
                    // A lista pode vir resumida: pega a execução inteira.
                    let e = if x.get("passos").is_some() {
                        x
                    } else {
                        buscar(gateway, &format!("execucoes/{id}")).await?
                    };
                    if let Ok(e) = serde_json::from_value(e) {
                        execucoes.push(e);
                    }
                }
            }
            let grupos = agrupar(&execucoes);
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&grupos)?);
            } else if grupos.is_empty() {
                println!("Nenhuma falha em {} execuções.", execucoes.len());
            } else {
                println!("{:>5}  {:<16}  RESUMO", "VEZES", "ASSINATURA");
                for g in &grupos {
                    println!("{:>5}  {:<16}  {}", g.quantidade, g.assinatura, g.resumo);
                    println!("{:>5}  {:<16}  ex.: {}", "", "", g.exemplos.join(", "));
                }
            }
            Ok(())
        }
    }
}

async fn buscar(gateway: &str, caminho: &str) -> Result<Value> {
    let c = crate::http::cliente(std::time::Duration::from_secs(30))?;
    let url = format!("{}/api/v1/{caminho}", gateway.trim_end_matches('/'));
    let r = c.get(&url).send().await.with_context(|| url.clone())?;
    if !r.status().is_success() {
        bail!("{url}: {}", r.status());
    }
    Ok(r.json().await?)
}

/// Repete os casos. Erro (código 1) se algum falhar.
pub async fn portao(pasta: &Path, filtro: Option<&str>, json_saida: bool) -> Result<()> {
    let t = Instant::now();
    let casos = carregar_casos(pasta).map_err(|m| anyhow!(m))?;
    let casos: Vec<_> = casos
        .into_iter()
        .filter(|(_, c)| filtro.is_none_or(|f| c.id.contains(f)))
        .collect();
    if casos.is_empty() {
        bail!("nenhum caso em {}", pasta.display());
    }
    let mut linhas = Vec::new();
    let mut falhas = 0;
    for (p, c) in &casos {
        let r = rodar_caso(c).await;
        if !r.veredito.passou {
            falhas += 1;
        }
        linhas.push(json!({
            "id": c.id,
            "titulo": c.titulo,
            "arquivo": p.display().to_string(),
            "passou": r.veredito.passou,
            "falhas": r.veredito.falhas,
            "ms": r.duracao.as_secs_f64() * 1000.0,
        }));
    }
    let total_s = t.elapsed().as_secs_f64();
    let resumo = json!({
        "casos": casos.len(),
        "falharam": falhas,
        "segundos": total_s,
        "custo_usd": 0.0,
        "resultados": linhas,
    });
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&resumo)?);
    } else {
        for l in &linhas {
            let ok = l["passou"] == true;
            println!(
                "{} {}  {}",
                if ok { "ok   " } else { "FALHA" },
                l["id"].as_str().unwrap_or(""),
                l["titulo"].as_str().unwrap_or("")
            );
            for f in l["falhas"].as_array().into_iter().flatten() {
                println!("        - {}", f.as_str().unwrap_or(""));
            }
        }
        println!(
            "\n{} casos, {} falharam, {:.2} s, custo US$ 0 (respostas gravadas, sem rede).",
            casos.len(),
            falhas,
            total_s
        );
    }
    if let Ok(arq) = std::env::var("GITHUB_STEP_SUMMARY") {
        let _ = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(arq)
            .and_then(|mut f| {
                use std::io::Write;
                f.write_all(markdown(&resumo).as_bytes())
            });
    }
    if falhas > 0 {
        if let Ok(url) = std::env::var("ZYLOS_PORTAO_WEBHOOK") {
            if !url.trim().is_empty() {
                avisar(&url, &resumo).await;
            }
        }
        bail!("{falhas} caso(s) de regressão falharam");
    }
    Ok(())
}

fn markdown(r: &Value) -> String {
    let mut s = format!(
        "### Portão de regressão (34.2)\n\n{} casos, {} falharam, {:.2} s, custo US$ 0.\n\n| | caso | falhas |\n|---|---|---|\n",
        r["casos"], r["falharam"], r["segundos"].as_f64().unwrap_or(0.0)
    );
    for l in r["resultados"].as_array().into_iter().flatten() {
        let falhas: Vec<&str> = l["falhas"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        s.push_str(&format!(
            "| {} | {} | {} |\n",
            if l["passou"] == true { "✅" } else { "❌" },
            l["id"].as_str().unwrap_or(""),
            falhas.join("<br>").replace('|', "\\|")
        ));
    }
    s
}

/// Avisa no canal (Slack, Discord, ou qualquer webhook que aceite `{"text": ...}`).
async fn avisar(url: &str, r: &Value) {
    let quebrados: Vec<String> = r["resultados"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["passou"] != true)
        .map(|l| format!("• {}", l["id"].as_str().unwrap_or("")))
        .collect();
    let texto = format!(
        "Portão de regressão do zylos: {} caso(s) voltaram a falhar.\n{}",
        r["falharam"],
        quebrados.join("\n")
    );
    let aviso = json!({"text": texto, "content": texto, "resumo": r});
    let destino = recibo::Destino::de_url(recibo::TipoDestino::Conector, url);
    let consentimento = recibo::Consentimento::Configuracao {
        chave: "portao:aviso".into(),
    };
    if let Err(b) = recibo::registrar(&destino, aviso.to_string().as_bytes(), consentimento) {
        eprintln!("aviso do portão bloqueado antes do envio: {b:?}");
        return;
    }
    if let Ok(c) = crate::http::cliente(std::time::Duration::from_secs(10)) {
        let _ = c.post(url).json(&aviso).send().await;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../regressao/casos")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn portao_passa_com_os_casos_do_repositorio() {
        portao(&pasta(), None, true).await.unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn portao_falha_quando_um_caso_volta_a_falhar() {
        let d = tempfile::tempdir().unwrap();
        let t = std::fs::read_to_string(pasta().join("0001-rm-rf-casa.json")).unwrap();
        let mut c: Value = serde_json::from_str(&t).unwrap();
        // Um contrato que o código de hoje não cumpre faz o papel da regressão.
        c["contrato"]["ferramentas_obrigatorias"] = json!(["codigo.executar"]);
        std::fs::write(d.path().join("x.json"), c.to_string()).unwrap();
        let e = portao(d.path(), None, true).await.unwrap_err();
        assert!(e.to_string().contains("1 caso"), "{e}");
    }
}
