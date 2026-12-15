//! `cargo xtask orcamento` (F59.2): orçamento de desempenho que reprova.
//!
//! Mede o gateway e o daemon de fora do processo ([`medir`]), compara cada métrica com o
//! alvo × (1 + margem) de `docs/orcamentos.toml` ([`regras`]), acrescenta as linhas num TSV e
//! falha se alguma métrica passou do limite ou não foi medida. Se a máquina já estava ocupada
//! por outros programas antes ou depois da rodada, a rodada não vale e é repetida sozinha.
//! Roda toda noite no runner do PC (`noturno.yml`, job "Orçamento de desempenho").

mod medir;
mod regras;

use std::path::PathBuf;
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
    let exe = |nome: &str| binarios.join(format!("{nome}{}", std::env::consts::EXE_SUFFIX));
    let op = medir::Opcoes {
        gateway: crate::opcao(&mut args, "--gateway")?
            .map(PathBuf::from)
            .unwrap_or_else(|| exe("zylos-gateway")),
        daemon: crate::opcao(&mut args, "--daemon")?
            .map(PathBuf::from)
            .unwrap_or_else(|| exe("zylos-daemon")),
        rapido: crate::chave(&mut args, "--rapido"),
    };
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let texto =
        std::fs::read_to_string(&arquivo).with_context(|| format!("ler {}", arquivo.display()))?;
    let orc = regras::ler(&texto).with_context(|| format!("{}", arquivo.display()))?;

    let data = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    for tentativa in 1..=orc.tentativas {
        let carga_antes = medir::carga_da_maquina();
        let medidas = if carga_antes > orc.carga_maxima {
            None
        } else {
            let medidas = medir::rodada(&op).await?;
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
