//! `zylos-revisao` (F56.6): prova de revisão no PR.
//!
//! - `zylos-revisao conferir --sha SHA [--texto ARQUIVO]...`: lê o corpo e os comentários do
//!   PR (um arquivo cada, em ordem cronológica) e diz se o marcador mais novo prova revisão
//!   do commit atual por 2 modelos diferentes. Sai com 1 quando não prova.
//! - `zylos-revisao gerar --sha SHA --revisor MODELO=VEREDITO[:ponto;ponto]... --arquivos
//!   ARQUIVO [--veredito aprova|reprova|precisa_discutir]`: escreve o comentário com o
//!   marcador. `--arquivos` tem um caminho mudado por linha (`git diff --name-only`).
//! - `zylos-revisao portao --resposta ARQUIVO [--ndjson] [--portao detalhe|grave|bloqueador]`
//!   (48.3): lê a resposta de um revisor (formato de `achados::INSTRUCOES_FORMATO`) e mostra os
//!   achados (NDJSON com `--ndjson`). Sai com 2 quando o portão barra (não revisado com
//!   `--portao` sempre barra) e com 1 em erro de uso.
//!
//! Leve de propósito (sem clap nem rede) para o CI compilar só este crate.

use std::process::ExitCode;

use zylos_prs::achados::{self, Fim, Leitura};
use zylos_prs::marcador::{self, Marcador, RevisorMarcador, VereditoMarcador};
use zylos_prs::portao::{self, Limiar};

fn veredito(s: &str) -> Result<VereditoMarcador, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "aprova" | "aprovado" => Ok(VereditoMarcador::Aprova),
        "reprova" | "reprovado" => Ok(VereditoMarcador::Reprova),
        "precisa_discutir" | "precisa-discutir" | "discutir" => {
            Ok(VereditoMarcador::PrecisaDiscutir)
        }
        o => Err(format!("veredito desconhecido: {o}")),
    }
}

fn revisor(s: &str) -> Result<RevisorMarcador, String> {
    let (modelo, resto) = s
        .split_once('=')
        .ok_or_else(|| format!("--revisor precisa de MODELO=VEREDITO: {s}"))?;
    let (v, pontos) = match resto.split_once(':') {
        Some((v, p)) => (
            v,
            p.split(';')
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(String::from)
                .collect(),
        ),
        None => (resto, Vec::new()),
    };
    Ok(RevisorMarcador {
        modelo: modelo.trim().to_string(),
        veredito: veredito(v)?,
        pontos,
    })
}

fn valor(args: &[String], i: &mut usize, nome: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("{nome} precisa de um valor"))
}

fn conferir(args: &[String]) -> Result<bool, String> {
    let (mut sha, mut textos) = (None, Vec::new());
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sha" => sha = Some(valor(args, &mut i, "--sha")?),
            "--texto" => {
                let c = valor(args, &mut i, "--texto")?;
                textos.push(std::fs::read_to_string(&c).map_err(|e| format!("{c}: {e}"))?);
            }
            o => return Err(format!("argumento desconhecido: {o}")),
        }
        i += 1;
    }
    let sha = sha.ok_or("falta --sha")?;
    let refs: Vec<&str> = textos.iter().map(String::as_str).collect();
    match marcador::conferir(&marcador::extrair(&refs), &sha) {
        Ok(r) => {
            println!("revisão com prova: {r}");
            Ok(true)
        }
        Err(motivos) => {
            println!("revisão sem prova:");
            for m in motivos {
                println!("- {m}");
            }
            Ok(false)
        }
    }
}

fn gerar(args: &[String]) -> Result<bool, String> {
    let (mut sha, mut revisores, mut arquivos, mut final_) = (None, Vec::new(), Vec::new(), None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sha" => sha = Some(valor(args, &mut i, "--sha")?),
            "--revisor" => revisores.push(revisor(&valor(args, &mut i, "--revisor")?)?),
            "--veredito" => final_ = Some(veredito(&valor(args, &mut i, "--veredito")?)?),
            "--arquivos" => {
                let c = valor(args, &mut i, "--arquivos")?;
                let t = std::fs::read_to_string(&c).map_err(|e| format!("{c}: {e}"))?;
                arquivos.extend(
                    t.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(String::from),
                );
            }
            o => return Err(format!("argumento desconhecido: {o}")),
        }
        i += 1;
    }
    if revisores.is_empty() {
        return Err("falta pelo menos um --revisor".into());
    }
    // Sem --veredito: aprova só se todos aprovaram.
    let final_ = final_.unwrap_or_else(|| {
        if revisores
            .iter()
            .any(|r| r.veredito == VereditoMarcador::PrecisaDiscutir)
        {
            VereditoMarcador::PrecisaDiscutir
        } else if revisores
            .iter()
            .all(|r| r.veredito == VereditoMarcador::Aprova)
        {
            VereditoMarcador::Aprova
        } else {
            VereditoMarcador::Reprova
        }
    });
    let (grupos, ignorados) = marcador::agrupar(&arquivos);
    let m = Marcador {
        commit: sha.ok_or("falta --sha")?,
        revisores,
        veredito: final_,
        grupos,
        ignorados,
        quando: String::new(),
    };
    print!("{}", marcador::renderizar(&m));
    Ok(true)
}

/// Devolve o código de saída do portão (0 ou 2); erro de uso → Err.
fn portao_cmd(args: &[String]) -> Result<u8, String> {
    let (mut resposta, mut ndjson, mut limiar) = (None, false, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--resposta" => resposta = Some(valor(args, &mut i, "--resposta")?),
            "--ndjson" => ndjson = true,
            "--portao" => limiar = Some(Limiar::ler(&valor(args, &mut i, "--portao")?)?),
            o => return Err(format!("argumento desconhecido: {o}")),
        }
        i += 1;
    }
    let caminho = resposta.ok_or("falta --resposta")?;
    let texto = std::fs::read_to_string(&caminho).map_err(|e| format!("{caminho}: {e}"))?;
    let (achados, nao_revisado) = match achados::ler_resposta(&texto, Fim::Completo) {
        Leitura::Revisado { achados, .. } => (achados, None),
        Leitura::NaoRevisado { motivo } => (Vec::new(), Some(motivo)),
    };
    if ndjson {
        println!("{}", portao::ndjson(&achados, nao_revisado.as_deref()));
    } else if let Some(m) = &nao_revisado {
        println!("não revisado: {m}");
    } else {
        println!("{}", portao::texto(&achados));
    }
    Ok(match nao_revisado {
        Some(_) => portao::codigo_saida_nao_revisado(limiar),
        None => portao::codigo_saida(&achados, limiar),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("portao") {
        return match portao_cmd(&args[1..]) {
            Ok(codigo) => ExitCode::from(codigo),
            Err(e) => {
                eprintln!("zylos-revisao: {e}");
                ExitCode::from(1)
            }
        };
    }
    let r = match args.first().map(String::as_str) {
        Some("conferir") => conferir(&args[1..]),
        Some("gerar") => gerar(&args[1..]),
        _ => Err(
            "uso: zylos-revisao conferir|gerar|portao ... (veja o topo de src/bin/zylos-revisao.rs)"
                .into(),
        ),
    };
    match r {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("zylos-revisao: {e}");
            ExitCode::from(2)
        }
    }
}
