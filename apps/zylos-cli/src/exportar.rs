//! F60.6: `zylos exportar --para <agente>` instala as skills do zylos na pasta de skills de
//! outro agente de código (Claude Code, Codex, Copilot, Gemini CLI), sempre como arquivos com
//! dono (F60.5): exportar de novo só troca o que você não editou e `--desfazer` só apaga o que
//! continua como o zylos gravou.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Args;
use zylos_pensar::donos;

/// Um agente de código que lê skills no formato `<pasta>/<nome>/SKILL.md`.
pub struct Agente {
    pub nome: &'static str,
    pub pasta: &'static str,
}

/// Os agentes conhecidos e onde cada um procura as skills do projeto.
pub const AGENTES: &[Agente] = &[
    Agente {
        nome: "claude-code",
        pasta: ".claude/skills",
    },
    Agente {
        nome: "codex",
        pasta: ".agents/skills",
    },
    Agente {
        nome: "copilot",
        pasta: ".github/skills",
    },
    Agente {
        nome: "gemini",
        pasta: ".gemini/skills",
    },
];

/// A skill que ensina o ciclo da especificação (F56.7 + F60) a qualquer agente.
const CICLO_DA_SPEC: &str = include_str!("exportar_ciclo_da_spec.md");

#[derive(Args, Debug)]
pub struct ExportarArgs {
    /// Agente de destino: claude-code, codex, copilot ou gemini
    #[arg(long = "para")]
    pub para: String,
    /// Pasta com as skills (`<nome>/SKILL.md`); padrão: `skills/` do projeto, se existir
    #[arg(long, conflicts_with = "desfazer")]
    pub skills: Option<PathBuf>,
    /// Raiz do projeto que recebe as skills
    #[arg(long, default_value = ".")]
    pub destino: PathBuf,
    /// Retira o que esta exportação gravou (o que você editou fica)
    #[arg(long)]
    pub desfazer: bool,
}

fn agente(nome: &str) -> Result<&'static Agente> {
    AGENTES.iter().find(|a| a.nome == nome).with_context(|| {
        let nomes: Vec<&str> = AGENTES.iter().map(|a| a.nome).collect();
        format!(
            "agente \"{nome}\" desconhecido; use um de: {}",
            nomes.join(", ")
        )
    })
}

/// Põe a marca de origem logo depois do cabeçalho `---` (ou no topo, se não houver).
fn com_marca(texto: &str, agente: &str) -> String {
    let marca = format!(
        "<!-- exportado pelo zylos para {agente}: edite à vontade, o zylos não sobrescreve \
         o que você mudou -->\n"
    );
    if let Some(resto) = texto.strip_prefix("---\n") {
        if let Some(fim) = resto.find("\n---\n") {
            let corte = "---\n".len() + fim + "\n---\n".len();
            return format!("{}{marca}{}", &texto[..corte], &texto[corte..]);
        }
    }
    format!("{marca}{texto}")
}

/// As skills a exportar: `(nome, texto)`, em ordem de nome, mais a do ciclo da spec.
fn ler_skills(pasta: Option<&Path>) -> Result<Vec<(String, String)>> {
    let mut skills = vec![("ciclo-da-spec".to_string(), CICLO_DA_SPEC.to_string())];
    let Some(pasta) = pasta else {
        return Ok(skills);
    };
    let mut achadas = Vec::new();
    for item in fs::read_dir(pasta).with_context(|| format!("ler {}", pasta.display()))? {
        let item = item?;
        let arquivo = item.path().join("SKILL.md");
        let Some(nome) = item.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if nome == "ciclo-da-spec" || !arquivo.is_file() {
            continue;
        }
        let texto =
            fs::read_to_string(&arquivo).with_context(|| format!("ler {}", arquivo.display()))?;
        achadas.push((nome, texto));
    }
    achadas.sort();
    skills.extend(achadas);
    Ok(skills)
}

pub fn rodar(args: ExportarArgs, json: bool) -> Result<()> {
    let agente = agente(&args.para)?;
    let dono = format!("exportar:{}", agente.nome);
    let relatorio = if args.desfazer {
        donos::desinstalar(&args.destino, &dono)?
    } else {
        let padrao = args.destino.join("skills");
        let pasta = match &args.skills {
            Some(p) if !p.is_dir() => bail!("{} não é uma pasta", p.display()),
            Some(p) => Some(p.clone()),
            None => padrao.is_dir().then_some(padrao),
        };
        let arquivos: Vec<(String, Vec<u8>)> = ler_skills(pasta.as_deref())?
            .into_iter()
            .map(|(nome, texto)| {
                let caminho = format!("{}/{nome}/SKILL.md", agente.pasta);
                (caminho, com_marca(&texto, agente.nome).into_bytes())
            })
            .collect();
        donos::instalar(&args.destino, &dono, &arquivos)?
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&relatorio)?);
        return Ok(());
    }
    println!(
        "{}: {} gravado(s), {} igual(is), {} mantido(s), {} apagado(s)",
        agente.nome,
        relatorio.escritos.len(),
        relatorio.iguais.len(),
        relatorio.mantidos.len(),
        relatorio.apagados.len()
    );
    for aviso in &relatorio.avisos {
        println!("aviso: {aviso}");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn marca_vai_depois_do_cabecalho() {
        let t = com_marca("---\nname: x\n---\ncorpo\n", "codex");
        assert!(t.starts_with("---\nname: x\n---\n<!-- exportado pelo zylos para codex"));
        assert!(t.ends_with("-->\ncorpo\n"));
        assert!(com_marca("sem cabeçalho\n", "codex").starts_with("<!-- exportado"));
    }

    #[test]
    fn agente_desconhecido_lista_os_conhecidos() {
        let erro = agente("cursor").err().unwrap().to_string();
        assert!(erro.contains("claude-code, codex, copilot, gemini"));
    }
}
