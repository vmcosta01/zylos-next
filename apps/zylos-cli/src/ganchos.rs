//! `zylos-cli ganchos` (F37.3): ver e aprovar as regras que rodam sozinhas antes e depois das
//! ações do agente.
//!
//! Um arquivo `ganchos.toml` só vale depois de aprovado aqui. A aprovação guarda uma cópia do
//! conteúdo: se o arquivo mudar (inclusive pelo próprio agente), continua valendo a versão
//! aprovada até o dono aprovar a nova; se for apagado, a aprovada continua até `remover`.
//!
//! - `ganchos` (ou `ganchos listar`): cada arquivo, a situação e o que cada regra faz.
//! - `ganchos aprovar <arquivo>`: mostra as regras e pede confirmação (ou `--sim`).
//! - `ganchos remover <arquivo>`: tira a aprovação (as regras dele param de valer).

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Subcommand};
use zylos_ganchos::{Aprovacoes, EstadoFonte, Gancho, Situacao};

#[derive(Args)]
pub struct ArgsGanchos {
    #[command(subcommand)]
    acao: Option<AcaoGanchos>,
    /// Também os ganchos deste bot (`<bots>/<bot>/ganchos.toml`)
    #[arg(long, global = true)]
    bot: Option<String>,
    /// Também os desta pasta de projeto (`<pasta>/.zylos/ganchos.toml`)
    #[arg(long, global = true)]
    projeto: Option<PathBuf>,
}

#[derive(Subcommand)]
enum AcaoGanchos {
    /// Lista os arquivos de ganchos e a situação de cada um
    Listar,
    /// Aprova um arquivo de ganchos (a versão que está nele agora)
    Aprovar {
        arquivo: PathBuf,
        /// Não pergunta
        #[arg(long)]
        sim: bool,
    },
    /// Tira a aprovação de um arquivo (as regras dele param de valer)
    Remover { arquivo: PathBuf },
}

fn casa() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok())
}

pub fn rodar(a: ArgsGanchos) -> Result<()> {
    let casa = casa();
    let arquivo_ap = zylos_ganchos::arquivo_aprovacoes(&casa);
    let mut ap = Aprovacoes::abrir(&arquivo_ap).map_err(|m| anyhow!(m))?;
    match a.acao.unwrap_or(AcaoGanchos::Listar) {
        AcaoGanchos::Listar => {
            let bots = zylos_pensar::Config::do_ambiente().pasta_bots;
            let mut fontes: Vec<PathBuf> =
                zylos_ganchos::fontes_padrao(&casa, &bots, a.bot.as_deref(), a.projeto.as_deref())
                    .iter()
                    .map(|p| zylos_ganchos::normalizar(p))
                    .collect();
            // As já aprovadas aparecem sempre (mesmo de outros bots ou projetos).
            for f in ap.fontes() {
                let p = PathBuf::from(f);
                if !fontes.contains(&p) {
                    fontes.push(p);
                }
            }
            let estados = zylos_ganchos::estado(&fontes, &ap);
            print!("{}", listar(&estados));
        }
        AcaoGanchos::Aprovar { arquivo, sim } => {
            let caminho = absoluto(&arquivo)?;
            let texto = std::fs::read_to_string(&caminho)
                .with_context(|| format!("não consegui ler {}", caminho.display()))?;
            let fonte = zylos_ganchos::normalizar(&caminho).display().to_string();
            let ganchos = zylos_ganchos::ler_toml(&texto, &fonte).map_err(|m| anyhow!(m))?;
            println!("Regras em {fonte}:\n");
            for g in &ganchos {
                println!("{}", explicar(g));
            }
            if matches!(ap.aprovado(&fonte), Some(Ok(t)) if t == texto) {
                println!("\nEsta versão já está aprovada.");
                return Ok(());
            }
            if !sim
                && !confirmar("\nAprovar estas regras? Comandos delas rodam nesta máquina. [s/N] ")?
            {
                bail!("não aprovado");
            }
            ap.aprovar(&fonte, &texto);
            ap.salvar().map_err(|m| anyhow!(m))?;
            println!("Aprovado. Vale para as próximas execuções.");
        }
        AcaoGanchos::Remover { arquivo } => {
            let fonte = absoluto(&arquivo)
                .map(|p| zylos_ganchos::normalizar(&p).display().to_string())
                .unwrap_or_else(|_| arquivo.display().to_string());
            if !ap.remover(&fonte) {
                bail!("{fonte} não estava aprovado");
            }
            ap.salvar().map_err(|m| anyhow!(m))?;
            println!("Aprovação removida: as regras de {fonte} param de valer.");
        }
    }
    Ok(())
}

fn absoluto(p: &Path) -> Result<PathBuf> {
    if p.is_absolute() {
        return Ok(p.to_path_buf());
    }
    Ok(std::env::current_dir()?.join(p))
}

fn confirmar(pergunta: &str) -> Result<bool> {
    print!("{pergunta}");
    std::io::stdout().flush()?;
    let mut linha = String::new();
    std::io::stdin().lock().read_line(&mut linha)?;
    Ok(matches!(
        linha.trim().to_lowercase().as_str(),
        "s" | "sim" | "y" | "yes"
    ))
}

/// Uma regra em português simples.
pub fn explicar(g: &Gancho) -> String {
    let quando = g.evento.descricao();
    let onde = if g.ferramentas.is_empty() {
        String::new()
    } else {
        format!(" ({})", g.ferramentas.join(", "))
    };
    let faz = match g.tipo {
        zylos_ganchos::Tipo::Comando => {
            format!(
                "roda o comando `{}`",
                g.comando.as_deref().unwrap_or_default()
            )
        }
        zylos_ganchos::Tipo::Http => {
            format!("chama {}", g.url.as_deref().unwrap_or_default())
        }
        zylos_ganchos::Tipo::Modelo => format!(
            "pergunta a um modelo: \"{}\"",
            g.instrucao.as_deref().unwrap_or_default()
        ),
        zylos_ganchos::Tipo::Verificador => format!(
            "um subagente verifica: \"{}\"",
            g.instrucao.as_deref().unwrap_or_default()
        ),
    };
    let falha = if g.bloqueia_se_falhar() {
        "se a regra falhar, a ação é barrada"
    } else {
        "se a regra falhar, segue com aviso"
    };
    format!("- {}: {quando}{onde}, {faz}; {falha}.", g.nome)
}

fn listar(estados: &[EstadoFonte]) -> String {
    if estados.is_empty() {
        return "Nenhum arquivo de ganchos.\n".into();
    }
    let mut s = String::new();
    for e in estados {
        let situacao = match e.situacao {
            Situacao::Aprovada => "aprovado, valendo",
            Situacao::Pendente => "NÃO aprovado (não vale; use `zylos-cli ganchos aprovar`)",
            Situacao::Mudou => "mudou desde a aprovação (vale a versão aprovada; aprove de novo)",
            Situacao::Apagada => "apagado (a versão aprovada continua valendo; use `remover`)",
            Situacao::Ausente => continue,
        };
        s.push_str(&format!("{} — {situacao}\n", e.fonte));
        if let Some(m) = &e.erro {
            s.push_str(&format!("  erro: {m}\n"));
        }
        for g in &e.ganchos {
            s.push_str(&format!("  {}\n", explicar(g)));
        }
    }
    if s.is_empty() {
        return "Nenhum arquivo de ganchos.\n".into();
    }
    s
}
