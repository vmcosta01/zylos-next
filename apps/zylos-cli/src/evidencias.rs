//! `zylos-cli evidencias` (F14.9): o livro de evidências do gateway.
//!
//! `verificar` baixa o livro inteiro e confere a cadeia **nesta máquina** (a mesma conta do
//! `zylos-verificar`), sem confiar na resposta do gateway. Com `--chave`, a chave pública é
//! a que você guardou; sem ela, vem do gateway e a CLI avisa.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::Value;
use zylos_evidence_ledger::{ler_jsonl, verificar_cadeia};

#[derive(Subcommand)]
pub enum EvidenciasAcao {
    /// Entradas do livro (de uma execução, com --execucao)
    Listar {
        #[arg(long)]
        execucao: Option<String>,
        #[arg(long, default_value = "50")]
        limite: u64,
    },
    /// Confere a cadeia inteira nesta máquina
    Verificar {
        /// Chave pública confiável (hex); sem ela usa a que o gateway informa
        #[arg(long)]
        chave: Option<String>,
    },
    /// Grava o livro em JSONL (para o zylos-verificar ou uma auditoria)
    Exportar {
        #[arg(long, default_value = "evidencias.jsonl")]
        saida: PathBuf,
    },
    /// Troca a chave de assinatura do livro (só com --sim)
    TrocarChave {
        #[arg(long)]
        sim: bool,
    },
}

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

async fn texto(base: &str, caminho: &str) -> Result<String> {
    let r = crate::http::cliente(std::time::Duration::from_secs(120))?
        .get(url(base, caminho))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let ok = r.status().is_success();
    let t = r.text().await.context("resposta do gateway ilegível")?;
    if !ok {
        let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
        bail!("{}", v["error"].as_str().unwrap_or(&t).trim());
    }
    Ok(t)
}

async fn json(base: &str, caminho: &str) -> Result<Value> {
    Ok(serde_json::from_str(&texto(base, caminho).await?)?)
}

async fn json_post(base: &str, caminho: &str) -> Result<Value> {
    let r = crate::http::cliente(std::time::Duration::from_secs(120))?
        .post(url(base, caminho))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let ok = r.status().is_success();
    let t = r.text().await.context("resposta do gateway ilegível")?;
    if !ok {
        let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
        bail!("{}", v["error"].as_str().unwrap_or(&t).trim());
    }
    Ok(serde_json::from_str(&t)?)
}

/// Uma linha por entrada.
pub fn linhas(v: &Value) -> String {
    let mut s = String::new();
    for e in v["entries"].as_array().into_iter().flatten() {
        let p = &e["payload"];
        let mut marcas = Vec::new();
        if let Some(ve) = p["veredito_egress"].as_str().filter(|v| *v != "liberar") {
            marcas.push(format!("egress:{ve}"));
        }
        if p["injecao_suspeita"] == true {
            marcas.push("injeção?".into());
        }
        if let Some(q) = p["aprovado_por"].as_str() {
            marcas.push(format!("aprovado por {q}"));
        }
        if let Some(c) = p["custo_execucao_usd"].as_f64() {
            marcas.push(format!("execução até aqui: US$ {c:.4}"));
        }
        s.push_str(&format!(
            "#{:<5} {}  {:<10} {:<28} {}\n",
            e["sequence"].as_u64().unwrap_or_default(),
            e["timestamp"]
                .as_str()
                .unwrap_or_default()
                .get(..19)
                .unwrap_or(""),
            e["actor"].as_str().unwrap_or_default(),
            e["description"].as_str().unwrap_or_default(),
            marcas.join(", ")
        ));
    }
    if s.is_empty() {
        s.push_str("nenhuma entrada\n");
    }
    s
}

pub async fn evidencias(base: &str, json_saida: bool, acao: EvidenciasAcao) -> Result<()> {
    match acao {
        EvidenciasAcao::Listar { execucao, limite } => {
            let mut c = format!("evidence/entries?limit={limite}");
            if let Some(id) = &execucao {
                c.push_str(&format!("&execucao={id}"));
            }
            let v = json(base, &c).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", linhas(&v));
            }
        }
        EvidenciasAcao::Verificar { chave } => {
            let (chave, da_gateway) = match chave {
                Some(c) => (c.trim().to_string(), false),
                None => (
                    json(base, "evidence/chave").await?["chave_publica"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    true,
                ),
            };
            let entradas = ler_jsonl(&texto(base, "evidence/exportar").await?)?;
            let r = verificar_cadeia(&entradas, &chave);
            let ruins: Vec<_> = r.iter().zip(&entradas).filter(|(v, _)| !v.valid).collect();
            if json_saida {
                println!(
                    "{}",
                    serde_json::json!({
                        "valida": ruins.is_empty(),
                        "total": r.len(),
                        "chave_publica": chave,
                        "chave_do_gateway": da_gateway,
                        "invalidas": ruins.iter().map(|(v, e)| serde_json::json!({
                            "id": e.id, "sequencia": e.sequence,
                            "falhas": v.checks.iter().filter(|c| !c.passed).map(|c| &c.name).collect::<Vec<_>>(),
                        })).collect::<Vec<_>>(),
                    })
                );
            } else {
                if da_gateway {
                    eprintln!(
                        "aviso: chave pública informada pelo próprio gateway; para auditoria, passe --chave com a que você guardou"
                    );
                }
                if ruins.is_empty() {
                    println!("ok: {} entradas, cadeia íntegra", r.len());
                } else {
                    println!(
                        "PROBLEMA: {} de {} entradas não conferem",
                        ruins.len(),
                        r.len()
                    );
                    for (v, e) in &ruins {
                        let f: Vec<&str> = v
                            .checks
                            .iter()
                            .filter(|c| !c.passed)
                            .map(|c| c.name.as_str())
                            .collect();
                        println!("  #{} {}: {}", e.sequence, e.id, f.join(", "));
                    }
                }
            }
            if !ruins.is_empty() {
                std::process::exit(1);
            }
        }
        EvidenciasAcao::TrocarChave { sim } => {
            if !sim {
                println!(
                    "Trocar a chave do livro de evidências gera uma nova chave de assinatura e grava uma entrada de rotação no livro. A chave antiga continua valendo para as entradas já assinadas. Use --sim para confirmar."
                );
                return Ok(());
            }
            let v = json_post(base, "evidence/rotacionar").await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                let chave = v["chave_publica"].as_str().unwrap_or_default();
                println!(
                    "chave nova: {chave}\nGuarde essa chave em um lugar seguro: ela é a chave pública atual do livro."
                );
            }
        }
        EvidenciasAcao::Exportar { saida } => {
            let t = texto(base, "evidence/exportar").await?;
            let n = ler_jsonl(&t)?.len();
            let chave = json(base, "evidence/chave").await?["chave_publica"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            std::fs::write(&saida, &t).with_context(|| format!("{}", saida.display()))?;
            if json_saida {
                println!(
                    "{}",
                    serde_json::json!({"arquivo": saida, "entradas": n, "chave_publica": chave})
                );
            } else {
                println!(
                    "{n} entradas em {}\nconfira com: zylos-verificar {} --chave {chave}",
                    saida.display(),
                    saida.display()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn linha_mostra_egress_injecao_e_aprovacao() {
        let v = serde_json::json!({"entries": [{
            "sequence": 3, "timestamp": "2026-11-29T22:00:01.123Z", "actor": "ana",
            "description": "mcp.efeito.registrar (passo 4)",
            "payload": {"veredito_egress": "exigir_aprovacao", "injecao_suspeita": true, "aprovado_por": "victor", "custo_execucao_usd": 0.01234}
        }]});
        let l = linhas(&v);
        assert!(l.starts_with("#3     2026-11-29T22:00:01  ana"), "{l}");
        assert!(
            l.contains("egress:exigir_aprovacao, injeção?, aprovado por victor, execução até aqui: US$ 0.0123"),
            "{l}"
        );
        assert_eq!(
            linhas(&serde_json::json!({"entries": []})),
            "nenhuma entrada\n"
        );
    }

    #[tokio::test]
    async fn verificar_e_exportar_contra_um_gateway() {
        use axum::{routing::get, Router};
        use zylos_evidence_ledger::{AppendRequest, EvidenceLedger, LedgerKeys};
        let l = EvidenceLedger::open(":memory:").await.unwrap();
        let k = LedgerKeys::generate();
        for i in 0..3 {
            l.append(
                &AppendRequest {
                    evidence_type: "chamada_ferramenta".into(),
                    actor: "ana".into(),
                    description: format!("p{i}"),
                    payload: serde_json::json!({"passo": i}),
                    tags: vec![],
                },
                &k,
            )
            .await
            .unwrap();
        }
        let jsonl = l.export_jsonl().await.unwrap();
        let chave = k.public_hex();
        let c2 = chave.clone();
        let app = Router::new()
            .route(
                "/api/v1/evidence/exportar",
                get(move || async move { jsonl }),
            )
            .route(
                "/api/v1/evidence/chave",
                get(move || async move { axum::Json(serde_json::json!({"chave_publica": c2})) }),
            );
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", ouvinte.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(ouvinte, app).await.unwrap() });

        evidencias(
            &base,
            true,
            EvidenciasAcao::Verificar {
                chave: Some(chave.clone()),
            },
        )
        .await
        .unwrap();
        let d = tempfile::tempdir().unwrap();
        let saida = d.path().join("ev.jsonl");
        evidencias(
            &base,
            true,
            EvidenciasAcao::Exportar {
                saida: saida.clone(),
            },
        )
        .await
        .unwrap();
        let lidas = ler_jsonl(&std::fs::read_to_string(&saida).unwrap()).unwrap();
        assert_eq!(lidas.len(), 3);
        assert!(verificar_cadeia(&lidas, &chave).iter().all(|v| v.valid));
    }
}
