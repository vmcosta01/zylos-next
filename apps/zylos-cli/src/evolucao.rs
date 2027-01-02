//! `zylos evolucao` (alias `evoluir`, F33 33.7): o que o zylos aprendeu sozinho, pelo terminal.
//!
//! Fala com as rotas `/api/v1/evolucao/*` do gateway (só quem administra a instalação):
//! resumo do dia, histórico do conhecimento, propostas para aprovar ou rejeitar, o botão de
//! voltar atrás (`desfazer <commit>` ou `desfazer --hoje`), laços de melhoria pausados
//! (`lacos`, `lacos --descartar <id>`, F36 36.9) e o minerador de erros (`minerar` grava falhas
//! repetidas como casos herméticos; `rodar` mostra quais ainda acontecem).

use crate::http::Falar;
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};

#[derive(Subcommand)]
pub enum EvolucaoAcao {
    /// Resumo de um dia (padrão: hoje): o que mudou sozinho, o que espera aprovação, gasto
    Resumo {
        /// Dia, AAAA-MM-DD
        #[arg(long)]
        dia: Option<String>,
    },
    /// Últimos commits do conhecimento (~/.zylos/conhecimento)
    Historico {
        #[arg(long, default_value = "20")]
        limite: u64,
    },
    /// Propostas (pendentes primeiro)
    Propostas,
    /// Aplica uma proposta pendente
    Aprovar { id: String },
    /// Rejeita uma proposta pendente
    Rejeitar { id: String },
    /// Mina agora as falhas repetidas das últimas execuções e grava os casos herméticos
    Minerar,
    /// Roda os casos minerados no zylos de agora (sem gasto) e mostra o que ainda falha
    Rodar {
        /// Vezes por caso (pass^k)
        #[arg(long, default_value = "1")]
        k: u32,
    },
    /// Trilha D: caça falhas agora (caçador e juiz de famílias de modelo diferentes)
    Cacar,
    /// Trilha D: relatório do caçador de um dia (padrão: hoje)
    Cacador {
        /// Dia (AAAA-MM-DD)
        #[arg(long)]
        dia: Option<String>,
    },
    /// Trilha D: o backlog de melhorias (o que o zylos quer corrigir em si mesmo)
    Melhorias,
    /// Trilha D: abre agora o PR rascunho da próxima melhoria, se as travas deixarem
    AbrirMelhoria,
    /// Trilha D (O2): diz se a mudança deste repositório mexe em teste que já existia e por
    /// isso exige revisão à parte (sai com código 2 nesse caso)
    Revisao {
        /// Base da comparação (git diff --name-status BASE...HEAD)
        #[arg(long, default_value = "origin/master")]
        base: String,
    },
    /// F50.8: compara um plano (markdown) com o código Rust acompanhado pelo git e aponta o que
    /// o plano cita e o código não define, e atalhos (`todo!`, simulação) fora de teste. Sai com
    /// código 2 quando acha desvio. Com `--bot`, um modelo também procura modelo incompleto e
    /// arquitetura diferente (só leitura); se ele não conseguir verificar, sai com código 3 e o
    /// `--json` traz `modelo_verificou: false`
    Desvio {
        /// Arquivo do plano (markdown)
        plano: std::path::PathBuf,
        /// Pastas ou arquivos do código (padrão: o repositório inteiro)
        caminhos: Vec<String>,
        /// Bot que faz a parte com modelo (use um de família diferente de quem escreveu)
        #[arg(long)]
        bot: Option<String>,
    },
    /// F50.12: escreve um `_visao.md` em cada pasta do projeto, resumida por um bot (só leitura).
    /// Mais de 15 pastas pede `--sim`; nunca sobrescreve um `_visao.md` escrito à mão
    Pastas {
        /// Bot que lê e resume cada pasta
        #[arg(long)]
        bot: String,
        /// Raiz do projeto
        #[arg(long, default_value = ".")]
        raiz: std::path::PathBuf,
        /// Níveis de pasta abaixo da raiz
        #[arg(long, default_value_t = 2)]
        profundidade: usize,
        /// Maior arquivo lido, em bytes (a pasta inteira leva no máximo 10 vezes isso)
        #[arg(long, default_value_t = 16 * 1024)]
        teto_bytes: u64,
        /// Confirma ler mais de 15 pastas (cada pasta é uma chamada de modelo)
        #[arg(long)]
        sim: bool,
        /// Só mostra o relatório, sem gravar os `_visao.md`
        #[arg(long)]
        sem_gravar: bool,
    },
    /// F56.5: congela a linha de base (hash dos arquivos + resultado de cada teste) antes de
    /// uma reescrita grande
    LinhaBase {
        /// Comando que roda os testes (saída do cargo test, pytest -v ou node --test)
        #[arg(long)]
        testes: String,
        /// Pastas ou arquivos acompanhados (padrão: todo o repositório, pelo git ls-files)
        #[arg(long)]
        caminho: Vec<String>,
        /// Onde gravar a linha de base
        #[arg(long, default_value = ".zylos/linha-base.json")]
        saida: String,
    },
    /// F56.5: confere o candidato contra a linha de base: teste que passava e quebrou ou sumiu
    /// barra (sai com código 3); import quebrado entre mantido e reescrito é apontado
    Candidato {
        /// Comando que roda os testes no candidato
        #[arg(long)]
        testes: String,
        /// Comando que compila (ex.: "cargo check --all-targets"); a saída procura imports
        /// quebrados
        #[arg(long)]
        compilar: Option<String>,
        #[arg(long)]
        caminho: Vec<String>,
        #[arg(long, default_value = ".zylos/linha-base.json")]
        base: String,
    },
    /// F56.11: lê as sessões do Claude Code e do Codex desta máquina (sem rede, chaves
    /// mascaradas) e vira cada memória ou skill achada numa proposta para aprovar uma a uma
    Sessoes {
        /// Pasta das sessões do Claude Code (padrão: ~/.claude/projects)
        #[arg(long)]
        claude: Option<std::path::PathBuf>,
        /// Pasta das sessões do Codex (padrão: ~/.codex/sessions)
        #[arg(long)]
        codex: Option<std::path::PathBuf>,
        /// No máximo quantas sessões de cada programa (as mais novas)
        #[arg(long, default_value_t = 50)]
        max: usize,
        /// Só mostra o que seria proposto; não grava nada
        #[arg(long)]
        simular: bool,
    },
    /// Desfaz um commit, tudo que mudou sozinho hoje (--hoje) ou desde um dia (--desde)
    Desfazer {
        commit: Option<String>,
        #[arg(long, conflicts_with_all = ["commit", "desde"])]
        hoje: bool,
        /// Dia (AAAA-MM-DD, meia-noite local) a partir do qual desfazer o que mudou sozinho
        #[arg(long, conflicts_with = "commit")]
        desde: Option<String>,
    },
    /// Laços de melhoria pausados (retomam sozinhos na próxima volta, de onde pararam)
    Lacos {
        /// Apaga o checkpoint do laço: ele recomeça do zero
        #[arg(long)]
        descartar: Option<String>,
    },
    /// F115.1: confere, sem gastar com modelo, se cada caso da melhoria noturna serve de prova:
    /// aprova quem faz certo e reprova quem não faz nada, troca um valor ou mexe no que ninguém
    /// pediu. Sai com código 2 se algum não servir
    Provar {
        /// Pasta com o casos.json (padrão: evolucao/heldout na pasta do zylos)
        pasta: Option<std::path::PathBuf>,
    },
    /// F43.14: roda agora um experimento de evolução, local, sem gateway: propõe, mede e
    /// mantém só o que melhora a nota; com --pr, abre PR rascunho se algo foi mantido
    Experimento(crate::experimento::Opcoes),
}

fn linhas_lacos(v: &Value) -> String {
    let Some(l) = v["lacos"].as_array().filter(|l| !l.is_empty()) else {
        return "nenhum laço pausado\n".into();
    };
    let mut s = String::new();
    for x in l {
        s.push_str(&format!(
            "{}  rodada {}  sem ganho {}  {} recusada(s)  {}\n",
            x["id"].as_str().unwrap_or("?"),
            x["rodada"].as_u64().unwrap_or(0),
            x["sem_ganho"].as_u64().unwrap_or(0),
            x["recusados"].as_u64().unwrap_or(0),
            x["atualizado"].as_str().unwrap_or("")
        ));
    }
    s
}

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/evolucao/{}", base.trim_end_matches('/'), caminho)
}

async fn resposta(r: reqwest::Response) -> Result<Value> {
    let ok = r.status().is_success();
    let t = r.text().await.context("resposta do gateway ilegível")?;
    let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
    if !ok {
        bail!("{}", v["error"].as_str().unwrap_or(&t).trim());
    }
    Ok(v)
}

async fn get(base: &str, caminho: &str) -> Result<Value> {
    let r = crate::http::cliente(std::time::Duration::from_secs(60))?
        .get(url(base, caminho))
        .falar()
        .await?;
    resposta(r).await
}

async fn post(base: &str, caminho: &str, corpo: Value) -> Result<Value> {
    let r = crate::http::cliente(std::time::Duration::from_secs(120))?
        .post(url(base, caminho))
        .json(&corpo)
        .falar()
        .await?;
    resposta(r).await
}

/// Quem fez a mudança, em palavras.
pub fn origem(meta: &Value) -> String {
    let o = &meta["origem"];
    let s = |k: &str| o[k].as_str().unwrap_or_default().to_string();
    match o["tipo"].as_str().unwrap_or_default() {
        "automatica" => format!("sozinho ({})", s("componente")),
        "aprovada" => format!("aprovado por {}", s("aprovado_por")),
        "desfazer" => "desfeito".into(),
        "pessoa" => "você".into(),
        _ => "fora do zylos".into(),
    }
}

/// Meia-noite local de `AAAA-MM-DD`, em RFC 3339.
pub fn meia_noite_local(dia: &str) -> Result<String> {
    use chrono::TimeZone;
    let d = chrono::NaiveDate::parse_from_str(dia.trim(), "%Y-%m-%d")
        .with_context(|| format!("dia inválido: {dia} (use AAAA-MM-DD)"))?;
    let m = d.and_hms_opt(0, 0, 0).context("dia inválido")?;
    let l = chrono::Local
        .from_local_datetime(&m)
        .earliest()
        .context("meia-noite inexistente nesse fuso")?;
    Ok(l.to_rfc3339())
}

/// O desfecho de uma aprovação, em palavras.
pub fn desfecho(d: &Value) -> String {
    match d["tipo"].as_str().unwrap_or_default() {
        "aplicada" => format!(
            "aplicada no commit {}\n",
            d["commit"]["id"].as_str().unwrap_or_default()
        ),
        "sem_mudanca" => "nada mudou (o conteúdo já era esse)\n".into(),
        "pendente" => "ainda pendente\n".into(),
        "recusada" => format!("recusada: {}\n", d["motivo"].as_str().unwrap_or_default()),
        _ => format!("{d}\n"),
    }
}

/// O relatório da mineração, em palavras.
pub fn texto_mineracao(m: &Value) -> String {
    let mut s = format!(
        "{} execução(ões), {} grupo(s) de falha, {} caso(s) novo(s)\n",
        m["execucoes"].as_u64().unwrap_or(0),
        m["grupos"].as_u64().unwrap_or(0),
        m["novos"].as_array().map_or(0, Vec::len)
    );
    for n in m["novos"].as_array().into_iter().flatten() {
        let lado = if n["separado"].as_bool().unwrap_or(false) {
            "separado"
        } else {
            "conhecido"
        };
        s.push_str(&format!(
            "  + {} ({lado}, {} vezes)\n",
            n["caso"].as_str().unwrap_or_default(),
            n["suporte"].as_u64().unwrap_or(0)
        ));
    }
    for i in m["ignorados"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "  - {}: {}\n",
            i["assinatura"].as_str().unwrap_or_default(),
            i["motivo"].as_str().unwrap_or_default()
        ));
    }
    s
}

/// A saúde do harness nos casos minerados, em palavras.
pub fn texto_saude(v: &Value) -> String {
    let pct = |x: &Value| (x.as_f64().unwrap_or(0.0) * 100.0).round();
    let mut s = format!(
        "conhecidos: {} caso(s), {}% passam\nseparados: {} caso(s), {}% passam\n",
        v["conhecidos"].as_u64().unwrap_or(0),
        pct(&v["taxa_conhecidos"]),
        v["separados"].as_u64().unwrap_or(0),
        pct(&v["taxa_separados"])
    );
    let falhando: Vec<&str> = v["falhando"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if falhando.is_empty() {
        s.push_str("nenhuma falha minerada acontece mais\n");
    } else {
        s.push_str(&format!("ainda falham: {}\n", falhando.join(", ")));
    }
    s
}

/// Arquivos `.rs` de código (não de teste) modificados cujo módulo `#[cfg(test)]` teve linhas
/// alteradas ou apagadas em `BASE...HEAD`.
fn testes_embutidos_mexidos(
    base: &str,
    diff: &[zylos_evolucao::trilha_d::ArquivoMudado],
) -> Result<Vec<String>> {
    use zylos_evolucao::trilha_d::{e_teste, mexe_no_modulo_de_teste, Alteracao};
    let git = |args: &[&str]| -> Result<String> {
        let s = std::process::Command::new("git")
            .args(args)
            .output()
            .context("não deu para rodar o git")?;
        if !s.status.success() {
            bail!(
                "git {} falhou: {}",
                args.join(" "),
                String::from_utf8_lossy(&s.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&s.stdout).into_owned())
    };
    let raiz = git(&["merge-base", base, "HEAD"])?.trim().to_string();
    let mut achados = vec![];
    for a in diff {
        if a.alteracao != Alteracao::Modificado
            || !a.caminho.ends_with(".rs")
            || e_teste(&a.caminho)
        {
            continue;
        }
        let antes = git(&["show", &format!("{raiz}:{}", a.caminho)])?;
        let d = git(&["diff", "-U0", &format!("{base}...HEAD"), "--", &a.caminho])?;
        if mexe_no_modulo_de_teste(&antes, &d) {
            achados.push(a.caminho.clone());
        }
    }
    Ok(achados)
}

/// O relatório do caçador em palavras: a linha do resumo e os achados confirmados.
pub fn texto_cacada(v: &Value) -> String {
    let mut s = format!("{}\n", v["linha"].as_str().unwrap_or_default());
    let r = &v["relatorio"];
    for j in r["julgados"].as_array().into_iter().flatten() {
        let marca = match j["veredito"].as_str() {
            Some("confirma") => "confirmado",
            Some("refuta") => "refutado",
            _ => "sem veredito",
        };
        let a = &j["achado"];
        s.push_str(&format!(
            "  [{marca}] {}:{} {}\n",
            a["arquivo"].as_str().unwrap_or_default(),
            a["linha"].as_u64().unwrap_or(0),
            a["descricao"].as_str().unwrap_or_default()
        ));
    }
    for n in r["nao_rodou"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "  não rodou {}: {}\n",
            n["etapa"].as_str().unwrap_or_default(),
            n["motivo"].as_str().unwrap_or_default()
        ));
    }
    s
}

/// O backlog em palavras: uma linha por item, `[situacao] (dor N) titulo`, onde situacao é
/// "aberta", "espera a ideia", "PR #N", "feita" ou "descartada: motivo"; e "grande" no fim da
/// linha quando `tamanho` é "grande". Lista vazia: "o backlog de melhorias está vazio\n".
pub fn texto_melhorias(v: &Value) -> String {
    let itens = v["itens"].as_array();
    let Some(itens) = itens else {
        return "o backlog de melhorias está vazio\n".into();
    };
    if itens.is_empty() {
        return "o backlog de melhorias está vazio\n".into();
    }
    let mut s = String::new();
    for i in itens {
        let marca = match i["situacao"]["estado"].as_str() {
            Some("aberta") => "aberta".into(),
            Some("espera_ideia") => "espera a ideia".into(),
            Some("em_pr") => format!("PR #{}", i["situacao"]["numero"].as_u64().unwrap_or(0)),
            Some("feita") => "feita".into(),
            Some("descartada") => {
                format!(
                    "descartada: {}",
                    i["situacao"]["motivo"].as_str().unwrap_or_default()
                )
            }
            _ => "aberta".into(),
        };
        let grande = if i["tamanho"].as_str() == Some("grande") {
            " grande"
        } else {
            ""
        };
        s.push_str(&format!(
            "[{}] (dor {}) {}{}\n",
            marca,
            i["dor"].as_u64().unwrap_or(0),
            i["titulo"].as_str().unwrap_or_default(),
            grande
        ));
    }
    s
}

/// Quantos casos servem de prova e por que os outros não.
fn texto_provar(servem: usize, recusados: &[(String, Vec<String>)]) -> String {
    let mut s = format!("{servem} caso(s) servem de prova\n");
    for (id, motivos) in recusados {
        s.push_str(&format!("{id} não serve: {}\n", motivos.join("; ")));
    }
    s
}

/// O veredito da O2 em palavras.
pub fn texto_revisao(r: &zylos_evolucao::trilha_d::Revisao) -> String {
    match r {
        zylos_evolucao::trilha_d::Revisao::Normal => {
            "nenhum teste existente mudou: pode ir com os outros PRs\n".into()
        }
        zylos_evolucao::trilha_d::Revisao::Isolada { testes } => format!(
            "mexe em {} teste(s) que já existia(m): revisão à parte, nunca em lote\n{}",
            testes.len(),
            testes
                .iter()
                .map(|t| format!("  {t}\n"))
                .collect::<String>()
        ),
    }
}

/// Uma linha por commit.
pub fn linhas_historico(v: &Value) -> String {
    let mut s = String::new();
    for c in v["commits"].as_array().into_iter().flatten() {
        let id: String = c["id"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(8)
            .collect();
        let quando = c["quando"].as_str().unwrap_or_default();
        s.push_str(&format!(
            "{id}  {}  {:<28} {}\n",
            quando.get(..16).unwrap_or(quando),
            origem(&c["meta"]),
            c["motivo"].as_str().unwrap_or_default()
        ));
    }
    if s.is_empty() {
        s.push_str("nada ainda\n");
    }
    s
}

/// Uma linha por proposta.
pub fn linhas_propostas(v: &Value) -> String {
    let mut s = String::new();
    for p in v["propostas"].as_array().into_iter().flatten() {
        let arquivos: Vec<&str> = p["mudanca"]["escritas"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| e["caminho"].as_str())
            .collect();
        s.push_str(&format!(
            "{:<10} {}  {}: {} [{}]\n",
            p["estado"].as_str().unwrap_or_default(),
            p["id"].as_str().unwrap_or_default(),
            p["acao"].as_str().unwrap_or_default(),
            p["mudanca"]["motivo"].as_str().unwrap_or_default(),
            arquivos.join(", ")
        ));
    }
    if s.is_empty() {
        s.push_str("nenhuma proposta\n");
    }
    s
}

pub async fn evolucao(base: &str, json_saida: bool, acao: EvolucaoAcao) -> Result<()> {
    let (v, texto) = match acao {
        EvolucaoAcao::Resumo { dia } => {
            let c = match dia {
                Some(d) => format!("resumo?dia={}", d.trim()),
                None => "resumo".into(),
            };
            let v = get(base, &c).await?;
            let t = v["markdown"].as_str().unwrap_or_default().to_string();
            (v, t)
        }
        EvolucaoAcao::Historico { limite } => {
            let v = get(base, &format!("historico?limite={limite}")).await?;
            let t = linhas_historico(&v);
            (v, t)
        }
        EvolucaoAcao::Propostas => {
            let v = get(base, "propostas").await?;
            let t = linhas_propostas(&v);
            (v, t)
        }
        EvolucaoAcao::Aprovar { id } => {
            let v = post(base, &format!("propostas/{}/aprovar", id.trim()), json!({})).await?;
            let t = desfecho(&v["desfecho"]);
            (v, t)
        }
        EvolucaoAcao::Rejeitar { id } => {
            let v = post(
                base,
                &format!("propostas/{}/rejeitar", id.trim()),
                json!({}),
            )
            .await?;
            (v, "rejeitada\n".into())
        }
        EvolucaoAcao::Minerar => {
            let v = post(base, "minerar", json!({})).await?;
            let t = texto_mineracao(&v["mineracao"]);
            (v, t)
        }
        EvolucaoAcao::Rodar { k } => {
            let v = get(base, &format!("saude?k={k}")).await?;
            let t = texto_saude(&v["saude"]);
            (v, t)
        }
        EvolucaoAcao::Cacar => {
            let v = post(base, "cacar", json!({})).await?;
            let t = texto_cacada(&v);
            (v, t)
        }
        EvolucaoAcao::Cacador { dia } => {
            let c = match dia {
                Some(d) => format!("cacador?dia={}", d.trim()),
                None => "cacador".into(),
            };
            let v = get(base, &c).await?;
            let t = texto_cacada(&v);
            (v, t)
        }
        EvolucaoAcao::Melhorias => {
            let v = get(base, "melhorias").await?;
            let t = texto_melhorias(&v);
            (v, t)
        }
        EvolucaoAcao::AbrirMelhoria => {
            let v = post(base, "melhorias/abrir", json!({})).await?;
            let t = match v["pr"].as_u64() {
                Some(n) => format!("abri o PR rascunho #{}\n", n),
                None => "nenhuma melhoria pode virar PR agora (veja `zylos evolucao melhorias`)\n"
                    .into(),
            };
            (v, t)
        }
        EvolucaoAcao::Sessoes {
            claude,
            codex,
            max,
            simular,
        } => return sessoes_externas(claude, codex, max, simular, json_saida).await,
        EvolucaoAcao::LinhaBase {
            testes,
            caminho,
            saida,
        } => {
            let arquivos = ler_arquivos_acompanhados(&caminho)?;
            let saida_testes = rodar_shell(&testes)?;
            let base = zylos_evolucao::linha_base::congelar(&arquivos, &saida_testes);
            if base.testes.is_empty() {
                bail!("nenhum teste reconhecido na saída de `{testes}`: a linha de base não protegeria nada");
            }
            if let Some(p) = std::path::Path::new(&saida).parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(&saida, serde_json::to_string_pretty(&base)?)?;
            println!(
                "linha de base em {saida}: {} arquivos, {} testes ({} passando)",
                base.arquivos.len(),
                base.testes.len(),
                base.testes
                    .values()
                    .filter(|s| **s == zylos_evolucao::linha_base::StatusTeste::Passou)
                    .count()
            );
            return Ok(());
        }
        EvolucaoAcao::Provar { pasta } => {
            let pasta = pasta
                .unwrap_or_else(|| zylos_evolucao::Pastas::na_casa(&crate::mods::casa()).heldout());
            if !pasta.join("casos.json").is_file() {
                bail!("não achei casos.json em {}", pasta.display());
            }
            let casos = zylos_evolucao::proponente::ler_casos(&pasta)?;
            let (servem, recusados) = zylos_evolucao::proponente::separar_casos(casos);
            if json_saida {
                let servem: Vec<&str> = servem.iter().map(|c| c.id.as_str()).collect();
                println!("{}", json!({"servem": servem, "recusados": recusados}));
            } else {
                print!("{}", texto_provar(servem.len(), &recusados));
            }
            if !recusados.is_empty() {
                std::process::exit(2);
            }
            return Ok(());
        }
        EvolucaoAcao::Candidato {
            testes,
            compilar,
            caminho,
            base,
        } => {
            let base: zylos_evolucao::linha_base::LinhaBase =
                serde_json::from_str(&std::fs::read_to_string(&base).with_context(|| {
                    format!("sem linha de base em {base}: rode `linha-base` antes")
                })?)?;
            let arquivos = ler_arquivos_acompanhados(&caminho)?;
            let saida_compilador = match &compilar {
                Some(c) => rodar_shell(c)?,
                None => String::new(),
            };
            let saida_testes = rodar_shell(&testes)?;
            let c = zylos_evolucao::linha_base::conferir(
                &base,
                &arquivos,
                &saida_testes,
                &saida_compilador,
            );
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&c)?);
            } else {
                println!("{}", zylos_evolucao::linha_base::resumo(&c));
                for m in &c.motivos {
                    println!("- {m}");
                }
            }
            std::io::Write::flush(&mut std::io::stdout())?;
            if c.barrado {
                std::process::exit(3);
            }
            return Ok(());
        }
        EvolucaoAcao::Desvio {
            plano,
            caminhos,
            bot,
        } => {
            let texto_plano = std::fs::read_to_string(&plano)
                .with_context(|| format!("não deu para ler o plano {}", plano.display()))?;
            let arquivos: Vec<(String, String)> = ler_arquivos_acompanhados(&caminhos)?
                .into_iter()
                .filter(|(c, _)| c.ends_with(".rs"))
                .filter_map(|(c, b)| String::from_utf8(b).ok().map(|t| (c, t)))
                .collect();
            let mut d = desvios_por_regra(&texto_plano, &arquivos);
            let mut nao_verificado = None;
            let com_modelo = bot.is_some();
            if let Some(bot) = bot {
                let pedido = pedido_desvio(&texto_plano, &arquivos);
                let leitura =
                    match crate::sem_tela::resposta_do_bot(base, &bot, &pedido, DESVIO_SEGUNDOS)
                        .await
                    {
                        Ok(r) => zylos_evolucao::desvio::ler_resposta(&r.texto, r.cortada, &bot),
                        Err(e) => zylos_evolucao::desvio::LeituraDesvio::NaoVerificado {
                            motivo: format!("{e:#}"),
                        },
                    };
                match leitura {
                    zylos_evolucao::desvio::LeituraDesvio::Verificado(do_modelo) => {
                        d = zylos_evolucao::desvio::juntar(vec![d, do_modelo]);
                    }
                    zylos_evolucao::desvio::LeituraDesvio::NaoVerificado { motivo } => {
                        nao_verificado = Some(motivo);
                    }
                }
            }
            if json_saida {
                // Sem `--bot`, a lista; com `--bot`, também se o modelo verificou.
                let v = if com_modelo {
                    json!({"desvios": d, "modelo_verificou": nao_verificado.is_none(), "motivo": nao_verificado})
                } else {
                    serde_json::to_value(&d)?
                };
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", zylos_evolucao::desvio::relatorio(&d));
            }
            if let Some(motivo) = &nao_verificado {
                eprintln!("a parte com modelo não verificou o plano: {motivo}");
            }
            std::io::Write::flush(&mut std::io::stdout())?;
            if !d.is_empty() {
                std::process::exit(2);
            }
            if nao_verificado.is_some() {
                std::process::exit(3);
            }
            return Ok(());
        }
        EvolucaoAcao::Pastas {
            bot,
            raiz,
            profundidade,
            teto_bytes,
            sim,
            sem_gravar,
        } => {
            use zylos_documentos::doc_pasta::{self, Plano};
            let pastas = doc_pasta::pastas_do_projeto(&raiz, profundidade)
                .with_context(|| format!("não deu para ler {}", raiz.display()))?;
            let pastas = match doc_pasta::planejar(pastas, sim) {
                Plano::Rodar(p) => p,
                Plano::PedirConfirmacao { pergunta, .. } => {
                    eprintln!("{pergunta} Rode de novo com --sim para confirmar.");
                    std::process::exit(2);
                }
            };
            let mut leitor = LeitorBot {
                base: base.to_string(),
                bot,
            };
            let resultados = tokio::task::block_in_place(|| {
                doc_pasta::documentar(&raiz, &pastas, teto_bytes, &mut leitor)
            });
            print!("{}", doc_pasta::relatorio(&resultados));
            if !sem_gravar {
                let g = doc_pasta::gravar(&raiz, &resultados);
                println!("\n{} `_visao.md` gravados.", g.gravadas.len());
                for (pasta, motivo) in &g.puladas {
                    println!("- pulada {}: {motivo}", pasta.display());
                }
            }
            return Ok(());
        }
        EvolucaoAcao::Revisao { base } => {
            let saida = std::process::Command::new("git")
                .args(["diff", "--name-status", &format!("{}...HEAD", base.trim())])
                .output()
                .context("não deu para rodar o git")?;
            if !saida.status.success() {
                bail!(
                    "git diff falhou: {}",
                    String::from_utf8_lossy(&saida.stderr).trim()
                );
            }
            let diff = zylos_evolucao::trilha_d::diff_de_name_status(&String::from_utf8_lossy(
                &saida.stdout,
            ));
            let embutidos = testes_embutidos_mexidos(base.trim(), &diff)?;
            let r = zylos_evolucao::trilha_d::revisao_com_embutidos(&diff, &embutidos);
            let t = texto_revisao(&r);
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                print!("{t}");
            }
            // `exit` não esvazia o buffer da saída: sem isto, num pipe o veredito se perde.
            std::io::Write::flush(&mut std::io::stdout())?;
            if !r.aceita_lote() {
                std::process::exit(2);
            }
            return Ok(());
        }
        EvolucaoAcao::Desfazer {
            commit,
            hoje,
            desde,
        } => {
            let corpo = match (commit, hoje, desde) {
                (Some(c), _, _) => json!({"commit": c.trim()}),
                (None, true, _) => json!({}),
                (None, false, Some(d)) => json!({"desde": meia_noite_local(&d)?}),
                (None, false, None) => {
                    bail!("diga o commit (zylos evolucao historico), --hoje ou --desde AAAA-MM-DD")
                }
            };
            let v = post(base, "desfazer", corpo).await?;
            let n = v["desfeitos"].as_array().map_or(0, Vec::len);
            (v, format!("{n} mudança(s) desfeita(s)\n"))
        }
        EvolucaoAcao::Lacos { descartar: None } => {
            let v = get(base, "lacos").await?;
            let t = linhas_lacos(&v);
            (v, t)
        }
        EvolucaoAcao::Lacos {
            descartar: Some(id),
        } => {
            let v = post(base, &format!("lacos/{}/descartar", id.trim()), json!({})).await?;
            (v, format!("laço {} descartado\n", id.trim()))
        }
        EvolucaoAcao::Experimento(o) => {
            // F43.14: o experimento roda local, no repositório, sem gateway. Box::pin: o futuro
            // do laço é grande e ficaria na pilha do main.
            Box::pin(crate::experimento::rodar_experimento(&o)).await?;
            return Ok(());
        }
    };
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        print!("{texto}");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desvio_por_regra_acha_funcao_ausente_e_atalho() {
        let plano =
            "- Passo 1: `gravar_relatorio` salva o relatório.\n- Passo 2: `ler_relatorio`.\n";
        let arquivos = vec![
            (
                "src/lib.rs".to_string(),
                "pub fn ler_relatorio() {}\nfn x() { todo!() }\n".to_string(),
            ),
            (
                "tests/fim.rs".to_string(),
                "fn y() { todo!() }\n".to_string(),
            ),
        ];
        let d = desvios_por_regra(plano, &arquivos);
        let tipos: Vec<_> = d.iter().map(|x| (x.tipo.nome(), x.linha)).collect();
        assert_eq!(d.len(), 2, "{d:?}");
        assert!(
            d.iter().any(|x| x.texto.contains("gravar_relatorio")),
            "{tipos:?}"
        );
        assert!(d
            .iter()
            .any(|x| x.arquivo.as_deref() == Some("src/lib.rs") && x.linha == Some(2)));
        assert!(desvios_por_regra("Sem nomes de código.", &arquivos[..1])
            .iter()
            .all(|x| x.arquivo.is_some()));
    }

    #[test]
    fn historico_mostra_origem_e_motivo() {
        let v = json!({"commits": [{
            "id": "abcdef1234567890", "quando": "2026-12-02T10:11:12-03:00",
            "motivo": "lembrar que prefere relatórios curtos",
            "meta": {"origem": {"tipo": "automatica", "componente": "revisor-memoria"}}
        }]});
        let l = linhas_historico(&v);
        assert!(l.starts_with("abcdef12  2026-12-02T10:11"), "{l}");
        assert!(l.contains("sozinho (revisor-memoria)"));
        assert!(l.contains("relatórios curtos"));
        assert_eq!(linhas_historico(&json!({})), "nada ainda\n");
    }

    #[test]
    fn lacos_listam_rodada() {
        let v = json!({"lacos": [{"id": "skill-relatorio", "rodada": 4, "sem_ganho": 1,
            "recusados": 3, "atualizado": "2026-12-04T03:00:00Z"}]});
        let l = linhas_lacos(&v);
        assert!(
            l.contains("skill-relatorio  rodada 4") && l.contains("3 recusada(s)"),
            "{l}"
        );
        assert_eq!(linhas_lacos(&json!({"lacos": []})), "nenhum laço pausado\n");
    }

    #[test]
    fn propostas_listam_arquivos() {
        let v = json!({"propostas": [{
            "id": "p1", "estado": "pendente", "acao": "editar_prompt",
            "mudanca": {"motivo": "pedir confirmação", "escritas": [{"caminho": "wiki/a.md"}]}
        }]});
        let l = linhas_propostas(&v);
        assert!(
            l.contains("pendente") && l.contains("p1") && l.contains("[wiki/a.md]"),
            "{l}"
        );
        assert!(origem(&Value::Null).contains("fora"));
        let d = json!({"tipo": "aplicada", "commit": {"id": "abc"}, "evidencia": "e"});
        assert_eq!(desfecho(&d), "aplicada no commit abc\n");
        assert!(meia_noite_local("2026-12-02")
            .unwrap()
            .starts_with("2026-12-02T00:00:00"));
        assert!(meia_noite_local("02/12").is_err());
    }

    #[test]
    fn revisao_em_palavras() {
        use zylos_evolucao::trilha_d::Revisao;
        let c = texto_cacada(&json!({
            "linha": "Caçador (2026-12-06): 1 crate(s), 1 achado(s) confirmado(s)",
            "relatorio": {
                "julgados": [{"veredito": "confirma", "achado": {
                    "arquivo": "crates/a/src/lib.rs", "linha": 7, "descricao": "soma errada"}},
                    {"veredito": null, "achado": {
                    "arquivo": "crates/a/src/lib.rs", "linha": 9, "descricao": "outra"}}],
                "nao_rodou": [{"etapa": "juiz:abc", "motivo": "fora do formato"}]
            }
        }));
        assert!(
            c.contains("[confirmado] crates/a/src/lib.rs:7 soma errada"),
            "{c}"
        );
        assert!(c.contains("[sem veredito]"), "{c}");
        assert!(c.contains("não rodou juiz:abc: fora do formato"), "{c}");
        assert!(texto_revisao(&Revisao::Normal).contains("pode ir"));
        let t = texto_revisao(&Revisao::Isolada {
            testes: vec!["a/tests/x.rs".into()],
        });
        assert!(
            t.contains("revisão à parte") && t.contains("  a/tests/x.rs"),
            "{t}"
        );
    }

    #[test]
    fn mineracao_e_saude_em_palavras() {
        let m = json!({"execucoes": 9, "grupos": 2,
            "novos": [{"caso": "minerado-ab", "separado": true, "suporte": 3}],
            "ignorados": [{"assinatura": "cd", "motivo": "erro do modelo, não do harness"}]});
        let t = texto_mineracao(&m);
        assert!(
            t.starts_with("9 execução(ões), 2 grupo(s) de falha, 1 caso(s) novo(s)"),
            "{t}"
        );
        assert!(t.contains("minerado-ab (separado, 3 vezes)") && t.contains("cd: erro do modelo"));
        let s = texto_saude(
            &json!({"conhecidos": 4, "separados": 1, "taxa_conhecidos": 0.75,
            "taxa_separados": 1.0, "falhando": ["minerado-x"]}),
        );
        assert!(
            s.contains("4 caso(s), 75% passam") && s.contains("ainda falham: minerado-x"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod testes_melhorias {
    use super::*;
    use serde_json::json;

    #[test]
    fn texto_melhorias_cobre_as_situacoes() {
        assert_eq!(
            texto_melhorias(&json!({"itens": []})),
            "o backlog de melhorias está vazio\n"
        );
        assert_eq!(
            texto_melhorias(&json!({"itens": [{
                "id": "m1", "fonte": "erro", "titulo": "corrigir travamento", "descricao": "",
                "dor": 7, "tamanho": "pequena", "ideia": null,
                "situacao": {"estado": "aberta"}, "criada": "", "arquivos": []
            }]})),
            "[aberta] (dor 7) corrigir travamento\n"
        );
        assert_eq!(
            texto_melhorias(&json!({"itens": [{
                "id": "m2", "fonte": "erro", "titulo": "trocar parser", "descricao": "",
                "dor": 9, "tamanho": "grande", "ideia": null,
                "situacao": {"estado": "em_pr", "numero": 12}, "criada": "", "arquivos": []
            }]})),
            "[PR #12] (dor 9) trocar parser grande\n"
        );
        assert_eq!(
            texto_melhorias(&json!({"itens": [{
                "id": "m3", "fonte": "erro", "titulo": "limpar log", "descricao": "",
                "dor": 3, "tamanho": "pequena", "ideia": null,
                "situacao": {"estado": "descartada", "motivo": "inviável"}, "criada": "", "arquivos": []
            }]})),
            "[descartada: inviável] (dor 3) limpar log\n"
        );
        assert_eq!(
            texto_melhorias(&json!({"itens": [{
                "id": "m4", "fonte": "erro", "titulo": "esperar ideia", "descricao": "",
                "dor": 5, "tamanho": "grande", "ideia": null,
                "situacao": {"estado": "espera_ideia"}, "criada": "", "arquivos": []
            }]})),
            "[espera a ideia] (dor 5) esperar ideia grande\n"
        );
    }
}

/// Leitor da F50.12 que pergunta a um bot pelo gateway. Roda dentro de `block_in_place`.
struct LeitorBot {
    base: String,
    bot: String,
}

/// Tempo máximo para resumir uma pasta.
const PASTA_SEGUNDOS: u64 = 300;

impl zylos_documentos::doc_pasta::Leitor for LeitorBot {
    fn ler(
        &mut self,
        pasta: &std::path::Path,
        arquivos: &[zylos_documentos::doc_pasta::ArquivoLido],
    ) -> Result<String, String> {
        let pedido = zylos_documentos::doc_pasta::pedido_leitor(pasta, arquivos);
        let r = tokio::runtime::Handle::current()
            .block_on(crate::sem_tela::resposta_do_bot(
                &self.base,
                &self.bot,
                &pedido,
                PASTA_SEGUNDOS,
            ))
            .map_err(|e| format!("{e:#}"))?;
        if r.cortada {
            return Err("resposta cortada antes do fim".into());
        }
        Ok(r.texto)
    }
}

/// Tempo máximo da parte com modelo do desvio.
const DESVIO_SEGUNDOS: u64 = 600;

/// Teto do pedido ao modelo do desvio, em caracteres.
const DESVIO_TETO: usize = 150_000;

/// Pedido ao modelo do desvio (às cegas, com teto).
pub fn pedido_desvio(plano: &str, arquivos: &[(String, String)]) -> String {
    use zylos_evolucao::desvio::{pedido_modelo, ArquivoCodigo};
    let codigo: Vec<ArquivoCodigo> = arquivos
        .iter()
        .map(|(caminho, texto)| ArquivoCodigo { caminho, texto })
        .collect();
    pedido_modelo(plano, &codigo, DESVIO_TETO)
}

/// F50.8: desvios achados por regra (sem modelo) entre o plano e os arquivos `(caminho, texto)`.
pub fn desvios_por_regra(
    plano: &str,
    arquivos: &[(String, String)],
) -> Vec<zylos_evolucao::desvio::Desvio> {
    use zylos_evolucao::desvio::{atalhos, funcoes_ausentes, juntar, ArquivoCodigo};
    let codigo: Vec<ArquivoCodigo> = arquivos
        .iter()
        .map(|(caminho, texto)| ArquivoCodigo { caminho, texto })
        .collect();
    juntar(vec![funcoes_ausentes(plano, &codigo), atalhos(&codigo)])
}

/// Roda um comando no shell e devolve saída + erros juntos (o código de saída não importa:
/// teste que falha também é resultado).
fn rodar_shell(cmd: &str) -> Result<String> {
    let saida = if cfg!(windows) {
        std::process::Command::new("cmd").args(["/C", cmd]).output()
    } else {
        std::process::Command::new("sh").args(["-c", cmd]).output()
    }
    .with_context(|| format!("não deu para rodar `{cmd}`"))?;
    let mut t = String::from_utf8_lossy(&saida.stdout).into_owned();
    t.push('\n');
    t.push_str(&String::from_utf8_lossy(&saida.stderr));
    Ok(t)
}

/// Arquivos acompanhados pelo git (sob `caminhos`, ou todos), com o conteúdo de agora.
/// Apagado no disco fica de fora (a conferência vê como removido).
fn ler_arquivos_acompanhados(caminhos: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
    let mut cmd = std::process::Command::new("git");
    cmd.args([
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ]);
    cmd.args(caminhos);
    let saida = cmd.output().context("não deu para rodar o git")?;
    if !saida.status.success() {
        bail!(
            "git ls-files falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    let mut v = Vec::new();
    for l in String::from_utf8_lossy(&saida.stdout).lines() {
        let l = l.trim();
        if l.is_empty() || l.starts_with(".zylos/") {
            continue;
        }
        if let Ok(b) = std::fs::read(l) {
            v.push((l.to_string(), b));
        }
    }
    Ok(v)
}

/// `zylos evolucao sessoes` (F56.11): tudo nesta máquina; nada vai para a rede.
async fn sessoes_externas(
    claude: Option<std::path::PathBuf>,
    codex: Option<std::path::PathBuf>,
    max: usize,
    simular: bool,
    json_saida: bool,
) -> Result<()> {
    use zylos_evolucao::sessoes_externas::{self as se, Programa};
    // Sem pasta pessoal, só lê as pastas dadas (nunca `./.claude` da pasta atual).
    let casa_pessoa = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from);
    let padrao = |partes: &[&str]| {
        casa_pessoa
            .as_ref()
            .map(|c| partes.iter().fold(c.clone(), |p, x| p.join(x)))
    };
    let segredos = se::segredos_do_ambiente(std::env::vars());
    let mut sessoes = Vec::new();
    for (programa, pasta) in [
        (
            Programa::ClaudeCode,
            claude.or_else(|| padrao(&[".claude", "projects"])),
        ),
        (
            Programa::Codex,
            codex.or_else(|| padrao(&[".codex", "sessions"])),
        ),
    ] {
        let Some(pasta) = pasta else {
            continue;
        };
        for arq in se::arquivos(&pasta, max) {
            // Um byte inválido não descarta a sessão inteira.
            let Ok(bytes) = std::fs::read(&arq) else {
                continue;
            };
            let texto = String::from_utf8_lossy(&bytes);
            let id = arq
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            sessoes.push(se::ler_sessao(programa, &id, &texto, &segredos));
        }
    }
    let mut achados: Vec<se::Achado> = sessoes.iter().flat_map(se::memorias).collect();
    achados.extend(se::skills(&sessoes, 3, 5));
    let mascarados: usize = sessoes.iter().map(|s| s.mascarados).sum();
    let mut propostas = Vec::new();
    if !simular && !achados.is_empty() {
        let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
        let ev = zylos_evolucao::Evolucao::abrir(
            zylos_evolucao::Pastas::na_casa(&casa),
            zylos_evolucao::Politica::default(),
            std::sync::Arc::new(zylos_evolucao::LivroEmMemoria::default()),
        )?;
        for d in se::propor(&ev, zylos_agente::TENANT_LOCAL, &achados).await? {
            if let zylos_evolucao::Desfecho::Pendente { proposta } = d {
                propostas.push(proposta);
            }
        }
    }
    if json_saida {
        println!(
            "{}",
            json!({"sessoes": sessoes.len(), "falas_mascaradas": mascarados,
                   "achados": achados, "propostas": propostas, "simulado": simular})
        );
        return Ok(());
    }
    println!(
        "{} sessões lidas ({} falas com segredo mascarado), {} achados",
        sessoes.len(),
        mascarados,
        achados.len()
    );
    for a in &achados {
        println!(
            "- [{}/{}] {} ({} {})",
            a.tipo, a.rotulo, a.texto, a.programa, a.sessao
        );
    }
    if simular {
        println!("simulação: nada foi gravado");
    } else if !propostas.is_empty() {
        println!(
            "{} propostas esperando você: `zylos evolucao propostas` e `zylos evolucao aprovar <id>`",
            propostas.len()
        );
    }
    Ok(())
}
