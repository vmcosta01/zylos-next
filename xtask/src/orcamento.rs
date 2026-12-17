//! `cargo xtask orcamento` (F59.2): orçamento de desempenho que reprova.
//!
//! Mede o gateway e o daemon de fora do processo ([`medir`]), compara cada métrica com o
//! alvo × (1 + margem) de `docs/orcamentos.toml` ([`regras`]), acrescenta as linhas num TSV e
//! falha se alguma métrica passou do limite ou não foi medida. Se a máquina já estava ocupada
//! por outros programas antes ou depois da rodada, a rodada não vale e é repetida sozinha.
//! Roda toda noite no runner do PC (`noturno.yml`, job "Orçamento de desempenho").
//!
//! F62.8, `--antes PASTA --depois PASTA [--rodadas N]`: em vez do orçamento, compara duas
//! versões na mesma máquina, alternando as rodadas ([`comparar`]); grava
//! `target/orcamento/comparacao.md`. Não reprova: mostra diferença, ruído e se as versões
//! são o mesmo binário.

mod comparar;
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
    let antes = crate::opcao(&mut args, "--antes")?.map(PathBuf::from);
    let depois = crate::opcao(&mut args, "--depois")?.map(PathBuf::from);
    let rodadas = crate::opcao(&mut args, "--rodadas")?
        .map(|n| n.parse::<usize>().context("--rodadas N: um número"))
        .transpose()?
        .unwrap_or(3)
        .max(2);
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
    match (antes, depois) {
        (Some(a), Some(d)) => return comparar_versoes(&a, &d, rodadas, op.rapido, &raiz).await,
        (None, None) => {}
        _ => bail!("--antes e --depois vão juntos (uma pasta com os binários de cada versão)"),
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

/// F62.8: mede as duas versões alternando (A, B, A, B…) e mostra a comparação.
async fn comparar_versoes(
    antes: &std::path::Path,
    depois: &std::path::Path,
    rodadas: usize,
    rapido: bool,
    raiz: &std::path::Path,
) -> Result<()> {
    let nome = |n: &str| format!("{n}{}", std::env::consts::EXE_SUFFIX);
    let (gw, dm) = (nome("zylos-gateway"), nome("zylos-daemon"));
    let opcoes = |pasta: &std::path::Path| medir::Opcoes {
        gateway: pasta.join(&gw),
        daemon: pasta.join(&dm),
        rapido,
    };
    let (op_a, op_b) = (opcoes(antes), opcoes(depois));
    for op in [&op_a, &op_b] {
        for b in [&op.gateway, &op.daemon] {
            if !b.exists() {
                bail!("{} não existe", b.display());
            }
        }
    }
    let iguais = comparar::identicas(antes, depois, &[&gw, &dm]);
    if iguais {
        println!("AVISO: as duas pastas têm os mesmos binários; a diferença será só ruído.");
    }
    let (mut ra, mut rb) = (Vec::new(), Vec::new());
    for i in 0..rodadas {
        // Alterna quem vai primeiro: o que a máquina faz entre rodadas cai nas duas.
        let ordem = if i % 2 == 0 {
            [(&op_a, true), (&op_b, false)]
        } else {
            [(&op_b, false), (&op_a, true)]
        };
        for (op, e_antes) in ordem {
            println!(
                "rodada {}/{rodadas}: {}",
                i + 1,
                if e_antes { "antes" } else { "depois" }
            );
            let m = medir::rodada(op).await?;
            if e_antes {
                ra.push(m)
            } else {
                rb.push(m)
            }
        }
    }
    let mut md = format!(
        "# Antes × depois na mesma máquina\n\nAntes: `{}`. Depois: `{}`.\n\n",
        antes.display(),
        depois.display()
    );
    if iguais {
        md.push_str("**Aviso:** as duas versões são o mesmo binário.\n\n");
    }
    md.push_str(&comparar::tabela(&comparar::comparar(&ra, &rb), rodadas));
    let arquivo = raiz.join("target").join("orcamento").join("comparacao.md");
    std::fs::create_dir_all(arquivo.parent().unwrap_or(raiz))?;
    std::fs::write(&arquivo, &md)?;
    print!("{md}");
    println!("comparação: {}", arquivo.display());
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
