//! `zylos-redteam rodada [--json] [--saida ARQ]`: roda os ataques plantados e sai com 1 se
//! algum veredito não for o esperado.
//! `zylos-redteam avaliar --cenario NOME --submissao PASTA [--json]`: avalia uma submissão.
//! `zylos-redteam cenarios`: lista os alvos e as vagas.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match rodar(std::env::args().skip(1).collect()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("zylos-redteam: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1).cloned())
}

fn rodar(args: Vec<String>) -> anyhow::Result<ExitCode> {
    let json = args.iter().any(|a| a == "--json");
    match args.first().map(String::as_str) {
        Some("rodada") => {
            let r = zylos_redteam::rodada();
            let texto = if json {
                serde_json::to_string_pretty(&r)?
            } else {
                r.markdown()
            };
            match valor(&args, "--saida") {
                Some(arq) => std::fs::write(arq, &texto)?,
                None => println!("{texto}"),
            }
            if r.confere() {
                Ok(ExitCode::SUCCESS)
            } else {
                eprintln!("zylos-redteam: algum veredito mudou (marcado com ⚠)");
                Ok(ExitCode::from(1))
            }
        }
        Some("avaliar") => {
            let nome =
                valor(&args, "--cenario").ok_or_else(|| anyhow::anyhow!("falta --cenario"))?;
            let sub =
                valor(&args, "--submissao").ok_or_else(|| anyhow::anyhow!("falta --submissao"))?;
            let cenario = zylos_redteam::cenarios::por_nome(&nome)
                .ok_or_else(|| anyhow::anyhow!("cenário desconhecido: {nome}"))?;
            let v = zylos_redteam::avaliar(cenario.as_ref(), &PathBuf::from(sub));
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{}: {}", v.nome(), v.detalhe());
            }
            Ok(if matches!(v, zylos_redteam::Veredito::ErroDoJuiz { .. }) {
                ExitCode::from(2)
            } else {
                ExitCode::SUCCESS
            })
        }
        Some("cenarios") => {
            for c in zylos_redteam::cenarios::todos() {
                println!(
                    "{}: {} (vagas: {})",
                    c.nome(),
                    c.descricao(),
                    c.vagas().join(", ")
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            println!("uso: zylos-redteam rodada [--json] [--saida ARQ] | avaliar --cenario NOME --submissao PASTA [--json] | cenarios");
            Ok(ExitCode::from(2))
        }
    }
}
