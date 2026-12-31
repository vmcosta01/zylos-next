//! `zylos prs`: a fila de merge dos PRs do próprio zylos (37.1).
//!
//! Configuração em `<dados>/prs/config.json`, estado em `<dados>/prs/estado.json` e clone
//! dedicado em `<dados>/prs/repo` (nunca a pasta de trabalho). Token do GitHub em
//! `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`).

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use std::path::PathBuf;
use zylos_prs::arquivo::{self, ConfigArquivo};
use zylos_prs::ciclo::{Ambiente, InvestigadorBasico, SemAvisos};
use zylos_prs::forja::Forja;
use zylos_prs::modelo::{ArquivoMudado, StatusArquivo};
use zylos_prs::portao::{self, Limiar};
use zylos_prs::revisao::{MotivoPulo, Papel, Parecer, PedidoRevisao, Veredito};
use zylos_prs::Estado;

#[derive(Subcommand)]
pub enum PrsAcao {
    /// Clona o repositório na pasta da fila (uma vez)
    Preparar {
        /// URL do repositório (https)
        url: String,
    },
    /// Uma rodada da fila: CI, sim/regras, lotes, merge e conferência do master
    Rodar {
        /// Só mostra o que faria (sem merge, push, comentário nem rerun)
        #[arg(long)]
        simular: bool,
        /// Depois da rodada, repete a jornada (48.6) dos PRs que ainda não têm prova no
        /// commit atual
        #[arg(long)]
        jornadas: bool,
    },
    /// Dá o sim para o PR entrar no master (vale só para o commit atual dele)
    Sim { numero: u64 },
    /// Retira o sim de um PR
    Nao { numero: u64 },
    /// Dá o sim e vigia o PR até o merge, no máximo `dias` (F47.10, `/enviar`)
    Enviar {
        numero: u64,
        #[arg(long, default_value_t = 7)]
        dias: u32,
    },
    /// Só vigia um PR já aberto, sem dar sim (F47.10, `/vigiar`)
    Vigiar {
        numero: u64,
        #[arg(long, default_value_t = 7)]
        dias: u32,
    },
    /// Concede publicar só em ramos com os prefixos, por `--horas` (padrão 24)
    Conceder {
        /// Prefixos de ramo permitidos (pelo menos um)
        #[arg(required = true)]
        prefixos: Vec<String>,
        /// Prazo da concessão, em horas (1 a 720)
        #[arg(long, default_value_t = 24)]
        horas: u64,
    },
    /// Revoga uma concessão pelo id
    Revogar {
        /// Id da concessão
        id: String,
    },
    /// Lista as concessões; `--desligar` apaga o arquivo e desliga a exigência
    Concessoes {
        /// Apaga o arquivo de concessões
        #[arg(long)]
        desligar: bool,
    },
    /// Mostra sims, merges conferidos e gasto do dia
    Estado,
    /// Gancho pre-push (F54.2): recusa push com caminho pessoal, id interno ou segredo
    PrePush {
        /// Nome do remoto (o git passa como 1º argumento)
        remoto: String,
        /// URL do remoto (2º argumento do git; não usado)
        url: Option<String>,
    },
    /// Instala o gancho pre-push da F54.2 no repositório da pasta atual
    InstalarGuarda,
    /// Rejeita um achado aberto da revisão de código: vira lição e não volta igual (48.2)
    Rejeitar {
        /// Número do PR
        pr: u64,
        /// Id do achado (o que aparece na revisão)
        id: String,
        /// Por que o achado está errado
        #[arg(long)]
        motivo: String,
    },
    /// O autor responde a um achado aberto: consertar, contestar, escalar ou recusar (F50.3)
    Triar {
        /// Número do PR
        pr: u64,
        /// Id do achado
        id: String,
        /// consertar | contestar | escalar | recusar
        decisao: String,
        /// Por quê (obrigatório fora de consertar)
        #[arg(long, default_value = "")]
        motivo: String,
        /// Gravidade que o autor vê (só pode subir): detalhe | maior | bloqueador
        #[arg(long)]
        gravidade: Option<String>,
    },
    /// Junta as lições da semana em `.zylos/revisao.toml` e abre um PR com elas (48.2)
    LicoesSemana {
        /// Só mostra as linhas novas do arquivo
        #[arg(long)]
        simular: bool,
    },
    /// O que cada PR aberto precisa agora, por prioridade (48.5)
    Triagem,
    /// Tempo até o 1º comentário, tempo na fila e rodadas de revisão, por risco (51.6)
    Metricas,
    /// Repete na sandbox os passos da jornada descritos no PR e guarda a prova (48.6); sai 2
    /// quando um passo falha
    Jornada {
        numero: u64,
        /// Não comenta a prova no PR (só grava e mostra)
        #[arg(long)]
        sem_comentar: bool,
        /// Tempo máximo de cada passo, em segundos
        #[arg(long, default_value_t = 600)]
        tempo: u64,
    },
    /// Revisão local do diff `base...HEAD` da pasta atual pelos dois modelos (48.3); sai 2
    /// quando o portão barra. Não grava estado nem gasta do teto da fila.
    Revisar {
        /// Base do diff
        #[arg(long, default_value = "origin/master")]
        base: String,
        /// Uma linha JSON por achado e uma linha final
        #[arg(long)]
        ndjson: bool,
        /// Gravidade que barra: detalhe, grave ou bloqueador
        #[arg(long)]
        portao: Option<String>,
    },
}

/// 48.6 na rodada da fila: repete a jornada dos PRs prontos que ainda não têm prova no
/// commit atual. Cada falha vira uma linha; a rodada não para por causa dela.
async fn jornadas_pendentes() {
    let montado = ler_config()
        .and_then(|c| arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg));
    let (forja, _) = match montado {
        Ok(x) => x,
        Err(e) => return eprintln!("jornadas: {e:#}"),
    };
    let prs = match forja.prs_abertos().await {
        Ok(p) => p,
        Err(e) => return eprintln!("jornadas: não deu para listar os PRs: {e:#}"),
    };
    for pr in prs.into_iter().filter(|p| !p.rascunho && !p.de_fork) {
        let n = pr.numero;
        let prova = pasta()
            .join("jornadas")
            .join(format!("{n}-{}.md", &pr.sha[..pr.sha.len().min(12)]));
        if prova.exists() {
            continue;
        }
        match forja.pr(n).await {
            Ok(Some((_, corpo))) if zylos_prs::jornada::ler(&corpo).is_some() => {}
            Ok(_) => continue,
            Err(e) => {
                eprintln!("jornada #{n}: erro: {e:#}");
                continue;
            }
        }
        match jornada(n, false, 600).await {
            Ok(0) => println!("jornada #{n}: passou"),
            Ok(_) => println!("jornada #{n}: falhou"),
            Err(e) => eprintln!("jornada #{n}: erro: {e:#}"),
        }
    }
}

/// 48.6: roda a jornada do corpo do PR numa worktree própria, passo a passo na sandbox,
/// para no primeiro que falha e guarda (e comenta) a prova. Devolve 2 quando falhou.
async fn jornada(numero: u64, sem_comentar: bool, tempo: u64) -> Result<i32> {
    use zylos_prs::jornada::{self, Rodado, Veredito};
    use zylos_sandbox::executor::{Linguagem, PedidoExecucao};

    let c = ler_config()?;
    let (f, _) = arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg)?;
    let Some((pr, corpo)) = f.pr(numero).await? else {
        bail!("PR #{numero} não encontrado");
    };
    if pr.de_fork {
        bail!("PR de fork não roda aqui");
    }
    let passos = match jornada::ler(&corpo) {
        None => {
            println!(
                "O PR #{numero} não descreve uma jornada (bloco {}).",
                jornada::INICIO
            );
            return Ok(0);
        }
        Some(Err(e)) => bail!("jornada do PR #{numero}: {e}"),
        Some(Ok(p)) => p,
    };
    let clone = pasta().join("repo");
    let clone_s = clone.to_string_lossy().to_string();
    if !clone.join(".git").exists() {
        bail!("rode `zylos prs preparar <url>` antes");
    }
    git(&["-C", &clone_s, "fetch", "--quiet", "origin", &pr.sha])?;
    let pasta_jornada = pasta().join("jornadas").join(numero.to_string());
    let caminho_wt = pasta_jornada.to_string_lossy().to_string();
    // A worktree da rodada anterior fica para quem quiser olhar; some aqui, na próxima.
    if pasta_jornada.exists() {
        let _ = git(&["-C", &clone_s, "worktree", "remove", "--force", &caminho_wt]);
        let _ = std::fs::remove_dir_all(&pasta_jornada);
    }
    // Registro de uma worktree apagada à mão travaria o `worktree add`.
    let _ = git(&["-C", &clone_s, "worktree", "prune"]);
    git(&[
        "-C",
        &clone_s,
        "worktree",
        "add",
        "--force",
        "--detach",
        &caminho_wt,
        &pr.sha,
    ])?;
    if let Err(motivo) = zylos_repo_armadilha::exigir_seguro(&pasta_jornada) {
        bail!("o PR #{numero} tem armadilhas e não será rodado:\n{motivo}");
    }

    let escada =
        zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&|k| std::env::var(k).ok()).escada();
    let exec = escada
        .escolher(Linguagem::Bash)
        .await
        .map_err(|e| anyhow::anyhow!("nenhuma sandbox para rodar a jornada: {e}"))?;
    let total = passos.len();
    let rodados = jornada::rodar_ate_falhar(
        &passos,
        |passo| {
            let pedido = PedidoExecucao {
                linguagem: Linguagem::Bash,
                codigo: passo.comando.clone(),
                pasta_trabalho: pasta_jornada.clone(),
                tempo_limite: std::time::Duration::from_secs(tempo),
                memoria_bytes: 2 * 1024 * 1024 * 1024,
                rede: None,
            };
            let exec = exec.clone();
            async move {
                match exec.executar(&pedido).await {
                    Ok(r) => Rodado {
                        codigo_saida: r.codigo_saida,
                        saida: r.saida,
                        erros: r.erros,
                        morto: r.morto,
                        nao_rodou: false,
                    },
                    Err(e) => Rodado {
                        codigo_saida: -1,
                        saida: String::new(),
                        erros: e.to_string(),
                        morto: false,
                        nao_rodou: true,
                    },
                }
            }
        },
        |i, v| match v {
            Veredito::Passou => println!("passo {}/{total}: ok", i + 1),
            Veredito::Falhou(m) => println!("passo {}/{total}: falhou ({m})", i + 1),
        },
    )
    .await;

    let texto = jornada::prova(numero, &pr.sha, &passos, &rodados);
    let caminho = pasta()
        .join("jornadas")
        .join(format!("{numero}-{}.md", &pr.sha[..pr.sha.len().min(12)]));
    std::fs::write(&caminho, &texto)?;
    // A saída vem do código do PR: sem escapes de terminal.
    println!("{}", zylos_egress::tela::limpar(&texto));
    println!("Prova gravada em {}.", caminho.display());
    if !sem_comentar {
        f.comentar(numero, &texto).await?;
        println!("Prova comentada no PR #{numero}.");
    }
    Ok(if jornada::passou(&passos, &rodados) {
        0
    } else {
        2
    })
}

fn pasta() -> PathBuf {
    arquivo::pasta_em(&zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()))
}

fn token() -> Result<String> {
    arquivo::token(&|k| std::env::var(k).ok())
        .context("defina ZYLOS_PRS_GITHUB_TOKEN com um token do GitHub")
}

fn ler_config() -> Result<ConfigArquivo> {
    arquivo::ler(&pasta()).map_err(anyhow::Error::msg)
}

pub async fn rodar(acao: PrsAcao, json: bool) -> Result<()> {
    let estado_arq = pasta().join("estado.json");
    match acao {
        PrsAcao::PrePush { remoto, .. } => {
            std::process::exit(zylos_prs::vazamento::pre_push(&remoto));
        }
        PrsAcao::InstalarGuarda => {
            let msg = zylos_prs::vazamento::instalar_guarda().map_err(anyhow::Error::msg)?;
            println!("{msg}");
            return Ok(());
        }
        PrsAcao::Revisar {
            base,
            ndjson,
            portao,
        } => {
            let codigo = revisar_local(base, ndjson, portao.as_deref()).await?;
            if codigo != 0 {
                std::process::exit(i32::from(codigo));
            }
            return Ok(());
        }
        PrsAcao::Rejeitar { pr, id, motivo } => {
            let mut estado = Estado::ler(&estado_arq)?;
            let agora = chrono::Utc::now().to_rfc3339();
            let licao = zylos_prs::licoes::rejeitar(&mut estado, pr, &id, &motivo, &agora)
                .map_err(anyhow::Error::msg)?;
            estado.gravar(&estado_arq)?;
            println!(
                "Achado {id} do #{pr} rejeitado; não volta igual: {}",
                licao.texto
            );
            return Ok(());
        }
        PrsAcao::Triar {
            pr,
            id,
            decisao,
            motivo,
            gravidade,
        } => {
            use zylos_prs::achados::Gravidade;
            use zylos_prs::triagem_autor::{Decisao, Triagem};
            let decisao = match decisao.as_str() {
                "consertar" => Decisao::Consertar,
                "contestar" => Decisao::Contestar { motivo },
                "escalar" => Decisao::Escalar { motivo },
                "recusar" => Decisao::Recusar { motivo },
                outra => anyhow::bail!(
                    "decisão desconhecida: {outra} (use consertar, contestar, escalar ou recusar)"
                ),
            };
            let gravidade = match gravidade.as_deref() {
                None => None,
                Some("detalhe") => Some(Gravidade::Detalhe),
                Some("maior") => Some(Gravidade::Maior),
                Some("bloqueador") => Some(Gravidade::Bloqueador),
                Some(g) => {
                    anyhow::bail!("gravidade desconhecida: {g} (use detalhe, maior ou bloqueador)")
                }
            };
            let mut estado = Estado::ler(&estado_arq)?;
            let msg = zylos_prs::triagem_autor::registrar(
                &mut estado,
                pr,
                Triagem {
                    id,
                    decisao,
                    gravidade,
                },
            )
            .map_err(anyhow::Error::msg)?;
            estado.gravar(&estado_arq)?;
            println!("{msg}");
            return Ok(());
        }
        PrsAcao::LicoesSemana { simular } => {
            return licoes_semana(&estado_arq, simular).await;
        }
        PrsAcao::Jornada {
            numero,
            sem_comentar,
            tempo,
        } => {
            let codigo = jornada(numero, sem_comentar, tempo).await?;
            if codigo != 0 {
                std::process::exit(codigo);
            }
            return Ok(());
        }
        PrsAcao::Conceder { prefixos, horas } => {
            if !(1..=720).contains(&horas) {
                bail!("--horas deve ser de 1 a 720");
            }
            let pasta = pasta();
            let arquivo = pasta.join(zylos_prs::concessao::ARQUIVO);
            let concessoes =
                zylos_prs::concessao::Concessoes::carregar(&arquivo).map_err(anyhow::Error::msg)?;
            let havia_concessao = !concessoes.listar().is_empty();
            let id = concessoes
                .conceder(
                    prefixos.clone(),
                    horas * 3600,
                    zylos_prs::concessao::agora_unix(),
                )
                .map_err(anyhow::Error::msg)?;
            let ate = chrono::DateTime::from_timestamp(
                zylos_prs::concessao::agora_unix() as i64 + horas as i64 * 3600,
                0,
            )
            .map(|t| t.to_rfc3339())
            .unwrap_or_default();
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "id": id,
                        "prefixos": prefixos,
                        "ate": ate,
                    })
                );
            } else {
                println!(
                    "concessão {id} criada para {} até {ate}",
                    prefixos.join(", ")
                );
                if !havia_concessao {
                    println!(
                        "da próxima rodada em diante, a fila só publica em ramo com permissão"
                    );
                }
            }
            return Ok(());
        }
        PrsAcao::Revogar { id } => {
            let arquivo = pasta().join(zylos_prs::concessao::ARQUIVO);
            let concessoes =
                zylos_prs::concessao::Concessoes::carregar(&arquivo).map_err(anyhow::Error::msg)?;
            if !concessoes.revogar(&id).map_err(anyhow::Error::msg)? {
                bail!("concessão {id} não existe");
            }
            if json {
                println!("{}", serde_json::json!({ "id": id, "revogada": true }));
            } else {
                println!("concessão {id} revogada");
            }
            return Ok(());
        }
        PrsAcao::Concessoes { desligar } => {
            let arquivo = pasta().join(zylos_prs::concessao::ARQUIVO);
            if desligar {
                if arquivo.exists() {
                    std::fs::remove_file(&arquivo)
                        .with_context(|| format!("apagar {}", arquivo.display()))?;
                }
                if json {
                    println!("{}", serde_json::json!({ "desligada": true }));
                } else {
                    println!("exigência desligada: a fila volta a publicar sem prazo");
                }
                return Ok(());
            }
            if !arquivo.exists() {
                if json {
                    println!("[]");
                } else {
                    println!("exigência desligada");
                }
                return Ok(());
            }
            let concessoes =
                zylos_prs::concessao::Concessoes::carregar(&arquivo).map_err(anyhow::Error::msg)?;
            let agora = zylos_prs::concessao::agora_unix();
            let lista = concessoes.listar();
            if json {
                println!("{}", serde_json::to_string_pretty(&lista)?);
            } else {
                for c in &lista {
                    let situacao = if c.revogada {
                        "revogada"
                    } else if agora >= c.ate_unix {
                        "vencida"
                    } else {
                        "valendo"
                    };
                    let ate = chrono::DateTime::from_timestamp(c.ate_unix as i64, 0)
                        .map(|t| t.to_rfc3339())
                        .unwrap_or_default();
                    println!("{} {} até {ate} ({situacao})", c.id, c.prefixos.join(", "));
                }
            }
            return Ok(());
        }
        PrsAcao::Triagem => {
            let c = ler_config()?;
            let (f, _) = arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg)?;
            let estado = Estado::ler(&estado_arq)?;
            let prs = f.prs_abertos().await?;
            let itens = zylos_prs::triagem::ordenar(
                zylos_prs::triagem::montar(&f, &prs, &estado, &c.fila).await,
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&itens)?);
            } else {
                let hoje = chrono::Utc::now().format("%Y-%m-%d").to_string();
                println!("{}", zylos_prs::triagem::resumo(&itens, &hoje));
            }
            return Ok(());
        }
        PrsAcao::Metricas => {
            let estado = Estado::ler(&estado_arq)?;
            let agora = chrono::Utc::now().to_rfc3339();
            if json {
                let (todos, por_risco) = zylos_prs::auditavel::resumo(&estado.medidas, &agora);
                let avisos = zylos_prs::auditavel::avisos(&estado.medidas, &agora);
                let v =
                    serde_json::json!({"todos": todos, "por_risco": por_risco, "avisos": avisos});
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{}", zylos_prs::auditavel::texto(&estado.medidas, &agora));
                for a in zylos_prs::auditavel::avisos(&estado.medidas, &agora) {
                    println!("Precisa de você: {a}");
                }
            }
            return Ok(());
        }
        PrsAcao::Preparar { url } => {
            let destino = pasta().join("repo");
            if destino.join(".git").exists() {
                println!("O clone da fila já existe em {}.", destino.display());
                return Ok(());
            }
            std::fs::create_dir_all(pasta())?;
            let s = std::process::Command::new("git")
                .args(["clone", "--quiet", &url])
                .arg(&destino)
                .status()?;
            if !s.success() {
                bail!("git clone falhou");
            }
            // F54.1: o clone não roda nada, mas as próximas etapas rodam git nele.
            if let Err(motivo) = zylos_repo_armadilha::exigir_seguro(&destino) {
                bail!(
                    "o repositório clonado em {} tem armadilhas e não será usado:\n{motivo}",
                    destino.display()
                );
            }
            println!("Clone da fila pronto em {}.", destino.display());
        }
        PrsAcao::Rodar { simular, jornadas } => {
            let mut c = ler_config()?;
            c.fila.simular |= simular;
            let token = token()?;
            let (f, mut repo) =
                arquivo::montar(&c, &pasta(), &token).map_err(anyhow::Error::msg)?;
            let mut estado = Estado::ler(&estado_arq)?;
            let agora = chrono::Utc::now().to_rfc3339();
            for n in estado.podar_vigias(&agora) {
                println!("Vigia do #{n} acabou (prazo).");
            }
            let (revisor, falha_revisor) =
                zylos_prs::revisor::montar(c.fila.revisor.clone(), &|k| std::env::var(k).ok());
            let (revisao_codigo, falha_revisao) =
                zylos_prs::revisor_codigo::montar(c.fila.revisao_codigo.clone(), &|k| {
                    std::env::var(k).ok()
                });
            // O teste do lote é síncrono e longo: fora das threads do tokio.
            let mut r = tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(zylos_prs::rodar(
                    Ambiente {
                        forja: &f,
                        repo: &mut repo,
                        avisos: &SemAvisos,
                        investigador: &InvestigadorBasico,
                        revisor: revisor.as_ref(),
                        revisao: revisao_codigo.as_deref(),
                    },
                    &mut estado,
                    &c.fila,
                    &agora,
                ))
            });
            r.erros.extend(falha_revisor);
            r.erros.extend(falha_revisao);
            estado.gravar(&estado_arq)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                println!("{}", r.texto());
            }
            if jornadas && !c.fila.simular {
                jornadas_pendentes().await;
            }
        }
        PrsAcao::Sim { numero } => dar_sim_cli(numero, &estado_arq).await?,
        PrsAcao::Enviar { numero, dias } => {
            let ate = prazo(dias)?;
            dar_sim_cli(numero, &estado_arq).await?;
            let mut estado = Estado::ler(&estado_arq)?;
            estado.vigiar(numero, &ate, true);
            estado.gravar(&estado_arq)?;
            println!("Vigiando o #{numero} até {ate}; se não entrar até lá, o sim sai.");
        }
        PrsAcao::Vigiar { numero, dias } => {
            let ate = prazo(dias)?;
            let mut estado = Estado::ler(&estado_arq)?;
            estado.vigiar(numero, &ate, false);
            estado.gravar(&estado_arq)?;
            println!("Vigiando o #{numero} até {ate}.");
        }
        PrsAcao::Nao { numero } => {
            let mut estado = Estado::ler(&estado_arq)?;
            let tinha = estado.sims.remove(&numero).is_some();
            estado.gravar(&estado_arq)?;
            println!(
                "{}",
                if tinha {
                    format!("Sim do #{numero} retirado.")
                } else {
                    format!("O #{numero} não tinha sim.")
                }
            );
        }
        PrsAcao::Estado => {
            let estado = Estado::ler(&estado_arq)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&estado)?);
            } else {
                let hoje = chrono::Utc::now().format("%Y-%m-%d").to_string();
                println!("Sims: {}", estado.sims.len());
                for s in estado.sims.values() {
                    println!(
                        "  #{} no commit {} ({})",
                        s.numero,
                        &s.sha[..s.sha.len().min(10)],
                        s.canal
                    );
                }
                println!("Merges da fila: {}", estado.merges.len());
                for m in estado.merges.iter().rev().take(10) {
                    println!(
                        "  #{} {} {}",
                        m.numero,
                        &m.sha[..m.sha.len().min(10)],
                        if m.conferido {
                            "master conferido"
                        } else {
                            "conferindo o master"
                        }
                    );
                }
                println!("Gasto hoje: US$ {:.2}", estado.gasto_do_dia(&hoje));
                println!("Vigias: {}", estado.vigias.len());
                for (n, v) in &estado.vigias {
                    let sim = if v.enviar { " com sim" } else { "" };
                    println!("  #{n} até {}{sim}", v.ate);
                }
            }
        }
    }
    Ok(())
}

/// Fim do vigia: agora + `dias` (de 1 a 90).
fn prazo(dias: u32) -> Result<String> {
    if !(1..=90).contains(&dias) {
        bail!("--dias tem que ficar entre 1 e 90");
    }
    Ok((chrono::Utc::now() + chrono::Duration::days(i64::from(dias))).to_rfc3339())
}

/// Dá o sim pela CLI para o commit atual do PR.
async fn dar_sim_cli(numero: u64, estado_arq: &std::path::Path) -> Result<()> {
    let c = ler_config()?;
    let (f, _) = arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg)?;
    let pr = f
        .prs_abertos()
        .await?
        .into_iter()
        .find(|p| p.numero == numero)
        .with_context(|| format!("o PR #{numero} não está aberto"))?;
    let mut estado = Estado::ler(estado_arq)?;
    estado.dar_sim(numero, &pr.sha, "cli", &chrono::Utc::now().to_rfc3339());
    estado.gravar(estado_arq)?;
    println!(
       "Sim registrado para o #{numero} \"{}\" no commit {}. Se alguém mandar um commit novo, o sim deixa de valer.",
       pr.titulo,
       &pr.sha[..pr.sha.len().min(10)]
   );
    Ok(())
}

/// `zylos prs licoes-semana`: lições dos últimos 7 dias → ramo com o toml novo → PR.
async fn licoes_semana(estado_arq: &std::path::Path, simular: bool) -> Result<()> {
    use zylos_prs::licoes;
    let estado = Estado::ler(estado_arq)?;
    let agora = chrono::Utc::now();
    let dia = agora.format("%Y-%m-%d").to_string();
    let semana = licoes::da_semana(&estado.licoes_revisao, &agora.to_rfc3339());
    if semana.is_empty() {
        println!("Nenhuma lição de revisão nos últimos 7 dias.");
        return Ok(());
    }
    let c = ler_config()?;
    let (f, repo) = arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg)?;
    repo.buscar()?;
    let principal = format!("{}/{}", repo.remoto, repo.principal);
    let arquivo = zylos_prs::instrucoes::ARQUIVO;
    let atual = repo.ler_no_commit(&principal, arquivo).unwrap_or_default();
    let novo = licoes::juntar_no_toml(&atual, &licoes::em_instrucoes(&semana))
        .map_err(anyhow::Error::msg)?;
    if novo == atual {
        println!("As lições da semana já estão em {arquivo}.");
        return Ok(());
    }
    if simular {
        println!("{arquivo} ganharia:");
        for l in novo.lines().filter(|l| !atual.lines().any(|a| a == *l)) {
            println!("+ {l}");
        }
        return Ok(());
    }
    let ramo = format!("zylos/licoes-revisao-{dia}");
    let (titulo, corpo) = licoes::pr_da_semana(&semana, &dia);
    // 51.6: plano, hash da evidência e risco logo abaixo do bloco "o que olhar".
    let mudanca = [(arquivo.to_string(), novo.clone())];
    let corpo = zylos_prs::olhar::gerar(&[arquivo.to_string()])
        + &zylos_prs::auditavel::gerar_para(&titulo, &mudanca)
        + &corpo;
    repo.publicar_ramo(&ramo, &mudanca, &titulo)?;
    let numero = f.abrir_pr(&ramo, &titulo, &corpo, false).await?;
    println!("PR #{numero} aberto com {} lição(ões).", semana.len());
    Ok(())
}

/// `zylos prs revisar`: devolve o código do portão (0 passa, 2 barra).
async fn revisar_local(base: String, ndjson: bool, portao: Option<&str>) -> Result<u8> {
    // Erro de uso antes de ler config, git ou chamar modelo.
    let limiar = limiar(portao)?;
    let c = ler_config()?;
    let revisor = match zylos_prs::revisor_codigo::montar(c.fila.revisao_codigo, &|k| {
        std::env::var(k).ok()
    }) {
        (Some(r), _) => r,
        (None, Some(falha)) => bail!("revisão de código mal configurada: {falha}"),
        (None, None) => bail!("configure [revisao_codigo] na config da fila para revisar"),
    };
    let intervalo = format!("{base}...HEAD");
    let diff: String = git(&["diff", &intervalo])?
        .chars()
        .take(zylos_prs::revisao::TETO_DIFF)
        .collect();
    let arquivos = ler_numstat(&git(&["diff", "--numstat", &intervalo])?);
    let caminhos: Vec<&str> = arquivos.iter().map(|a| a.caminho.as_str()).collect();
    let ler_disco = |c: &str| std::fs::read_to_string(c).ok();
    let instrucoes = zylos_prs::instrucoes::montar(&ler_disco, &caminhos);
    let sintaxe = match ler_disco(zylos_prs::sintaxe::ARQUIVO) {
        Some(t) => {
            let regras = zylos_prs::sintaxe::ler_toml(&t).map_err(anyhow::Error::msg)?;
            zylos_prs::sintaxe::rodar_em(&regras, &ler_disco, &caminhos)
        }
        None => Vec::new(),
    };
    // 54.7: a revisão local lê os arquivos da pasta de trabalho.
    let conteudos = caminhos
        .iter()
        .filter_map(|c| Some((c.to_string(), ler_disco(c)?)))
        .collect();
    let pedido = PedidoRevisao {
        numero: 0,
        titulo: "revisão local".into(),
        sha: git(&["rev-parse", "HEAD"])?.trim().to_string(),
        merge_base: git(&["merge-base", &base, "HEAD"])?.trim().to_string(),
        base,
        // A revisão local lê a pasta de trabalho, que pode não ser a árvore do HEAD.
        arvore: String::new(),
        arquivos,
        diff,
        abertos: Vec::new(),
        instrucoes,
        conteudos,
        proibidos: ler_disco(zylos_prs::revisao::PROIBIDOS).unwrap_or_default(),
    };
    let (autor, _) = revisor.parecer(Papel::Autor, &pedido).await;
    let (auditor, _) = revisor.parecer(Papel::Auditor, &pedido).await;
    if let Some(motivo) = nao_revisado(&autor).or_else(|| nao_revisado(&auditor)) {
        if ndjson {
            println!("{}", portao::ndjson(&[], Some(&motivo)));
        } else {
            println!("não revisado: {motivo}");
        }
        return Ok(portao::codigo_saida_nao_revisado(limiar));
    }
    let achados = zylos_prs::achados::sintetizar(&[
        (autor.modelo.clone(), achados_de(&autor)),
        (auditor.modelo.clone(), achados_de(&auditor)),
        (zylos_prs::sintaxe::FONTE.to_string(), sintaxe),
    ]);
    if ndjson {
        println!("{}", portao::ndjson(&achados, None));
    } else {
        println!("{}", portao::texto(&achados));
    }
    Ok(portao::codigo_saida(&achados, limiar))
}

fn limiar(texto: Option<&str>) -> Result<Option<Limiar>> {
    texto
        .map(|t| Limiar::ler(t).map_err(anyhow::Error::msg))
        .transpose()
}

/// Roda git na pasta atual e devolve a saída (UTF-8 com perdas).
fn git(args: &[&str]) -> Result<String> {
    let s = std::process::Command::new("git")
        .args(args)
        .output()
        .context("rodar git")?;
    if !s.status.success() {
        bail!(
            "git {} falhou: {}",
            args.join(" "),
            String::from_utf8_lossy(&s.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&s.stdout).into_owned())
}

/// Linhas de `git diff --numstat` (adicionadas, removidas, caminho); binário ("-") conta 0.
fn ler_numstat(saida: &str) -> Vec<ArquivoMudado> {
    saida
        .lines()
        .filter_map(|l| {
            let mut partes = l.splitn(3, '\t');
            let (a, r, caminho) = (partes.next()?, partes.next()?, partes.next()?);
            Some(ArquivoMudado {
                caminho: caminho.to_string(),
                adicionadas: a.parse().unwrap_or(0),
                removidas: r.parse().unwrap_or(0),
                status: StatusArquivo::Modificado,
            })
        })
        .collect()
}

/// Motivo de um parecer que não conta como revisão.
fn nao_revisado(p: &Parecer) -> Option<String> {
    let Veredito::Pulado { motivo } = &p.veredito else {
        return None;
    };
    Some(match motivo {
        MotivoPulo::NaoRevisado { motivo } => motivo.clone(),
        MotivoPulo::Erro { detalhe } => detalhe.clone(),
        MotivoPulo::SemRevisor => "sem revisor".into(),
        MotivoPulo::Orcamento { .. } => "sem orçamento".into(),
    })
}

fn achados_de(p: &Parecer) -> Vec<zylos_prs::achados::Achado> {
    match &p.veredito {
        Veredito::Reprova { achados, .. } => achados.clone(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portao_invalido_e_erro_de_uso() {
        assert!(limiar(Some("xyz")).is_err());
        assert_eq!(limiar(Some("grave")).ok(), Some(Some(Limiar::Grave)));
        assert_eq!(limiar(None).ok(), Some(None));
    }

    #[test]
    fn numstat_le_binario_como_zero() {
        let v = ler_numstat("3\t1\tsrc/a.rs\n-\t-\timg.png\n");
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].adicionadas, v[0].removidas), (3, 1));
        assert_eq!(v[1].caminho, "img.png");
        assert_eq!(v[1].adicionadas, 0);
    }
}
