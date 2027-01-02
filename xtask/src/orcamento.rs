//! `cargo xtask orcamento` (F59.2): orçamento de desempenho que reprova.
//!
//! Mede o gateway e o daemon de fora do processo ([`medir`]), compara cada métrica com o
//! alvo × (1 + margem) de `docs/orcamentos.toml` ([`regras`]), acrescenta as linhas num TSV e
//! falha se alguma métrica passou do limite ou não foi medida. Se a máquina já estava ocupada
//! por outros programas antes ou depois da rodada, a rodada não vale e é repetida sozinha.
//! Roda toda noite no runner do PC (`noturno.yml`, job "Orçamento de desempenho").
//!
//! 101.1: a mesma rodada faz o teste de carga, com 1, 10 e 50 conversas ao mesmo tempo num
//! modelo de mentira ([`carga`]). `--carga-atraso-ms N` deixa cada conversa mais lenta, para
//! provar que a lentidão reprova.
//!
//! F62.8: com `--antes PASTA --depois PASTA` (cada uma com `zylos-gateway` e `zylos-daemon`)
//! não confere o orçamento: mede as duas versões alternadas e mostra a diferença de cada
//! métrica contra o ruído da própria máquina ([`comparar`]).

mod carga;
mod comparar;
mod medir;
mod regras;

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};

pub async fn rodar(mut args: Vec<String>) -> Result<()> {
    let raiz = crate::raiz();
    let arquivo = crate::opcao(&mut args, "--orcamentos")?
        .map(PathBuf::from)
        .unwrap_or_else(|| raiz.join("docs").join("orcamentos.toml"));
    let tsv = crate::opcao(&mut args, "--tsv")?
        .map(PathBuf::from)
        .unwrap_or_else(|| raiz.join("target").join("orcamento").join("orcamento.tsv"));
    let binarios = raiz.join("target").join("release");
    let antes = crate::opcao(&mut args, "--antes")?.map(PathBuf::from);
    let depois = crate::opcao(&mut args, "--depois")?.map(PathBuf::from);
    let rodadas: usize = crate::opcao(&mut args, "--rodadas")?
        .map(|n| n.parse())
        .transpose()
        .context("--rodadas N")?
        .unwrap_or(3);
    let gateway = crate::opcao(&mut args, "--gateway")?.map(PathBuf::from);
    let daemon = crate::opcao(&mut args, "--daemon")?.map(PathBuf::from);
    if (gateway.is_some() || daemon.is_some()) && (antes.is_some() || depois.is_some()) {
        bail!("com --antes/--depois os binários vêm das pastas: tire --gateway e --daemon");
    }
    let op = medir::Opcoes {
        gateway: gateway.unwrap_or_else(|| exe(&binarios, "zylos-gateway")),
        daemon: daemon.unwrap_or_else(|| exe(&binarios, "zylos-daemon")),
        rapido: crate::chave(&mut args, "--rapido"),
    };
    let carga = carga::Opcoes {
        gateway: op.gateway.clone(),
        atraso: Duration::from_millis(
            crate::opcao(&mut args, "--carga-atraso-ms")?
                .map(|n| n.parse())
                .transpose()
                .context("--carga-atraso-ms N")?
                .unwrap_or(0),
        ),
    };
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let texto =
        std::fs::read_to_string(&arquivo).with_context(|| format!("ler {}", arquivo.display()))?;
    let orc = regras::ler(&texto).with_context(|| format!("{}", arquivo.display()))?;
    match (antes, depois) {
        (Some(a), Some(d)) => {
            return comparar_versoes(&orc, &a, &d, rodadas.max(2), op.rapido).await;
        }
        (None, None) => {}
        _ => bail!("--antes e --depois andam juntos"),
    }

    let data = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    for tentativa in 1..=orc.tentativas {
        let carga_antes = medir::carga_da_maquina();
        let medidas = if carga_antes > orc.carga_maxima {
            None
        } else {
            let mut medidas = medir::rodada(&op).await?;
            medidas.extend(carga::rodada(&carga).await?);
            // Uns segundos para o rastro dos processos medidos sair da conta da CPU.
            tokio::time::sleep(Duration::from_secs(5)).await;
            (medir::carga_da_maquina() <= orc.carga_maxima).then_some(medidas)
        };
        let Some(medidas) = medidas else {
            println!(
                "tentativa {tentativa}: máquina ocupada (mais de {:.0}% da CPU); rodada não vale",
                orc.carga_maxima * 100.0
            );
            if tentativa < orc.tentativas {
                let espera = if op.rapido { 1 } else { 120 };
                tokio::time::sleep(Duration::from_secs(espera)).await;
            }
            continue;
        };

        let linhas = regras::avaliar(&orc, &medidas);
        acrescentar(&tsv, &regras::tsv(&data, tentativa, &linhas))?;
        for l in &linhas {
            if l.situacao != regras::Situacao::Dentro {
                println!("  ({})", orc.metricas[&l.metrica].descricao);
            }
            let valor = l.valor.map(|v| format!("{v:.1}")).unwrap_or("—".into());
            println!(
                "{:<30} {valor:>10}  alvo {:>8.1}  limite {:>8.1}  {}",
                l.metrica,
                l.alvo,
                l.limite,
                l.situacao.texto()
            );
        }
        println!("TSV: {}", tsv.display());
        if regras::reprovou(&linhas) {
            bail!("orçamento de desempenho estourado (veja as linhas ACIMA ou faltou)");
        }
        return Ok(());
    }
    bail!(
        "máquina ocupada nas {} tentativas: nenhuma rodada valeu",
        orc.tentativas
    )
}

fn exe(pasta: &Path, nome: &str) -> PathBuf {
    pasta.join(format!("{nome}{}", std::env::consts::EXE_SUFFIX))
}

/// F62.8: mede `antes` e `depois` alternados, `rodadas` vezes cada, e mostra a diferença.
async fn comparar_versoes(
    orc: &regras::Orcamentos,
    antes: &Path,
    depois: &Path,
    rodadas: usize,
    rapido: bool,
) -> Result<()> {
    let lado = |pasta: &Path| medir::Opcoes {
        gateway: exe(pasta, "zylos-gateway"),
        daemon: exe(pasta, "zylos-daemon"),
        rapido,
    };
    let (a, d) = (lado(antes), lado(depois));
    if comparar::identicas(&[&a.gateway, &a.daemon], &[&d.gateway, &d.daemon])? {
        println!("⚠️ As duas versões são idênticas (mesmos binários): a comparação não mede nada.");
    }
    let (mut medidas_a, mut medidas_d) = (Vec::new(), Vec::new());
    for i in 0..rodadas * 2 {
        let (op, medidas, nome) = if i % 2 == 0 {
            (&a, &mut medidas_a, "antes")
        } else {
            (&d, &mut medidas_d, "depois")
        };
        let mut tentativa = 1;
        while medir::carga_da_maquina() > orc.carga_maxima {
            if tentativa >= orc.tentativas {
                bail!("máquina ocupada: a rodada {} ({nome}) não valeu", i / 2 + 1);
            }
            tentativa += 1;
            tokio::time::sleep(Duration::from_secs(if rapido { 1 } else { 120 })).await;
        }
        println!("rodada {} ({nome})...", i / 2 + 1);
        medidas.push(medir::rodada(op).await?);
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    print!(
        "{}",
        comparar::tabela(&comparar::comparar(&medidas_a, &medidas_d))
    );
    Ok(())
}

/// Acrescenta ao TSV, com o cabeçalho quando o arquivo é novo.
fn acrescentar(tsv: &std::path::Path, linhas: &str) -> Result<()> {
    use std::io::Write;
    if let Some(pai) = tsv.parent() {
        std::fs::create_dir_all(pai)?;
    }
    let novo = !tsv.exists();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(tsv)
        .with_context(|| format!("abrir {}", tsv.display()))?;
    if novo {
        writeln!(f, "{}", regras::CABECALHO_TSV)?;
    }
    f.write_all(linhas.as_bytes())?;
    Ok(())
}
