use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Subcommand};
use zylos_assinatura::Chave;
use zylos_mods::aprovacao::{Aprovacoes, ARQUIVO_APROVACOES};
use zylos_mods::{Gerente, InfoMod, Opcoes, Relatorio, SemRede};

#[derive(Args)]
pub struct ArgsMods {
    #[command(subcommand)]
    acao: Option<AcaoMods>,
    /// Também os mods desta pasta de projeto (`<pasta>/.zylos/mods/`)
    #[arg(long, global = true)]
    projeto: Option<PathBuf>,
}

#[derive(Subcommand)]
enum AcaoMods {
    /// Lista os mods instalados e seus status
    Listar,
    /// Valida um mod (pacote, assinatura, código, permissões, aprovação)
    Validar { pasta: PathBuf },
    /// Aprova um mod (você revisa as permissões antes)
    Aprovar {
        pasta: PathBuf,
        /// Não pergunta
        #[arg(long)]
        sim: bool,
    },
    /// Revoga a aprovação de um mod (ele para de rodar)
    Revogar { nome: String },
    /// Mostra a chave pública desta máquina (cria se não existir)
    Chave,
    /// Assina um mod com a chave desta máquina
    Assinar { pasta: PathBuf },
    /// Liga, desliga ou mostra o modo seguro (nenhum mod roda)
    ModoSeguro {
        #[arg(value_enum)]
        acao: Option<AcaoModoSeguro>,
    },
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum AcaoModoSeguro {
    Ligar,
    Desligar,
    Status,
}

fn casa() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok())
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

fn ler_chave_privada(casa: &Path) -> Result<Option<Chave>> {
    let caminho = casa.join("mods-chave-privada.hex");
    if !caminho.exists() {
        return Ok(None);
    }
    let conteudo = std::fs::read_to_string(&caminho)
        .with_context(|| format!("não consegui ler {}", caminho.display()))?;
    let hex = conteudo.trim();
    Ok(Chave::de_hex(hex))
}

fn salvar_chave_privada(casa: &Path, chave: &Chave) -> Result<()> {
    let caminho = casa.join("mods-chave-privada.hex");
    std::fs::write(&caminho, chave.em_hex())
        .with_context(|| format!("não consegui escrever {}", caminho.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perm = std::fs::metadata(&caminho)?.permissions();
        perm.set_mode(0o600);
        std::fs::set_permissions(&caminho, perm)?;
    }

    Ok(())
}

fn ler_chaves_publicas(casa: &Path) -> Result<Vec<String>> {
    let caminho = casa.join("mods-chaves.txt");
    if !caminho.exists() {
        return Ok(vec![]);
    }
    let conteudo = std::fs::read_to_string(&caminho)
        .with_context(|| format!("não consegui ler {}", caminho.display()))?;
    Ok(conteudo
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

fn adicionar_chave_publica(casa: &Path, chave: &Chave) -> Result<bool> {
    let caminho = casa.join("mods-chaves.txt");
    let existentes = ler_chaves_publicas(casa)?;
    let publica = chave.publica_hex();

    if existentes.contains(&publica) {
        return Ok(false);
    }

    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&caminho)
        .with_context(|| format!("não consegui abrir {}", caminho.display()))?;
    writeln!(arquivo, "{}", publica)?;

    Ok(true)
}

fn obter_ou_criar_chave(casa: &Path) -> Result<Chave> {
    if let Some(chave) = ler_chave_privada(casa)? {
        return Ok(chave);
    }

    let chave = Chave::gerar();
    salvar_chave_privada(casa, &chave)?;
    adicionar_chave_publica(casa, &chave)?;

    Ok(chave)
}

fn texto_lista(infos: &[InfoMod], avisos: &[String], seguro: bool, casa: &Path) -> String {
    let mut saida = String::new();

    if seguro {
        saida.push_str("Modo seguro LIGADO: nenhum mod roda (desligue com `zylos-cli mods modo-seguro desligar`)\n");
    }

    if infos.is_empty() {
        saida.push_str(&format!(
            "Nenhum mod instalado. Mods ficam em {}/mods/<nome>/ ou <projeto>/.zylos/mods/<nome>/.\n",
            casa.display()
        ));
        return saida;
    }

    for info in infos {
        let escopo = match info.escopo {
            zylos_mods::Escopo::Usuario => "do usuário",
            zylos_mods::Escopo::Projeto => "do projeto",
        };
        saida.push_str(&format!(
            "- {} v{} ({}): {} ganchos\n",
            info.nome, info.versao, escopo, info.ganchos
        ));

        for permissao in &info.permissoes {
            saida.push_str(&format!("  {}\n", permissao));
        }
    }

    if !avisos.is_empty() {
        saida.push_str("\nAvisos:\n");
        for aviso in avisos {
            saida.push_str(&format!("- {}\n", aviso));
        }
    }

    saida
}

fn texto_validacao(r: &Relatorio) -> String {
    let mut saida = String::new();

    if let Some(nome) = &r.nome {
        if let Some(versao) = r.versao {
            saida.push_str(&format!("Pacote: {} v{} - ok\n", nome, versao));
        } else {
            saida.push_str(&format!("Pacote: {} - ok\n", nome));
        }
    } else {
        saida.push_str("Pacote: não encontrado\n");
    }

    if let Some(erro) = &r.pacote {
        saida.push_str(&format!("  Erro no pacote: {}\n", erro));
    }

    if let Some(erro) = &r.assinatura {
        saida.push_str(&format!("Assinatura: {}\n", erro));
    } else {
        saida.push_str("Assinatura: ok\n");
    }

    if let Some(erro) = &r.codigo {
        saida.push_str(&format!("Código wasm: {}\n", erro));
    } else {
        saida.push_str("Código wasm: ok\n");
    }

    if !r.permissoes.is_empty() {
        saida.push_str("Permissões pedidas:\n");
        for permissao in &r.permissoes {
            saida.push_str(&format!("  {}\n", permissao));
        }
    }

    saida.push_str(&format!("Aprovação: {}\n", r.aprovacao));

    saida
}

pub fn rodar(a: ArgsMods) -> Result<()> {
    let casa = casa();
    let acao = a.acao.unwrap_or(AcaoMods::Listar);

    match acao {
        AcaoMods::Listar => {
            let opcoes = Opcoes {
                casa: casa.clone(),
                projeto: a.projeto.clone(),
                modo_seguro: false,
                http: std::sync::Arc::new(SemRede),
            };
            let (gerente, avisos) = Gerente::carregar(opcoes);
            let infos = gerente.lista();
            let seguro = gerente.modo_seguro();

            let texto = texto_lista(&infos, &avisos, seguro, &casa);
            print!("{}", texto);
        }

        AcaoMods::Validar { pasta } => {
            let pasta = absoluto(&pasta)?;
            let relatorio = zylos_mods::validar_pasta(&pasta, &casa);
            let texto = texto_validacao(&relatorio);
            print!("{}", texto);

            if !relatorio.ok() {
                bail!("Validação falhou");
            }
        }

        AcaoMods::Aprovar { pasta, sim } => {
            let pasta = absoluto(&pasta)?;
            let pacote = zylos_mods::ler_pasta(&pasta).map_err(|e| anyhow!("{}", e))?;

            println!("Mod: {} v{}", pacote.nome, pacote.versao);
            println!("Autor: {}", pacote.autor);
            println!("Descrição: {}", pacote.descricao);
            println!();

            println!("Permissões:");
            for permissao in pacote.permissoes.resumo() {
                println!("  {}", permissao);
            }
            println!();

            if !pacote.gancho.is_empty() {
                println!("Ganchos:");
                for gancho in &pacote.gancho {
                    println!("  {} ({})", gancho.nome, gancho.evento);
                }
                println!();
            }

            let arquivo_ap = casa.join(ARQUIVO_APROVACOES);
            let mut aprovacoes = Aprovacoes::do_arquivo(&arquivo_ap);

            match aprovacoes.situacao(&pacote) {
                zylos_mods::Situacao::Aprovado => {
                    println!("Este mod já está aprovado com as mesmas permissões.");
                    return Ok(());
                }
                zylos_mods::Situacao::PermissoesMudaram { novas } => {
                    println!("Permissões NOVAS:");
                    for nova in &novas {
                        println!("  {}", nova);
                    }
                    println!();
                }
                zylos_mods::Situacao::NuncaAprovado { .. } => {}
            }

            let aprovar = if sim {
                true
            } else {
                confirmar("Aprovar? O mod só poderá fazer o que está listado acima. [s/N] ")?
            };

            if aprovar {
                aprovacoes.aprovar(&pacote).map_err(|e| anyhow!(e))?;
                println!("Aprovado: {} v{}", pacote.nome, pacote.versao);
            } else {
                println!("Não aprovado.");
            }
        }

        AcaoMods::Revogar { nome } => {
            let arquivo_ap = casa.join(ARQUIVO_APROVACOES);
            let mut aprovacoes = Aprovacoes::do_arquivo(&arquivo_ap);

            match aprovacoes.revogar(&nome) {
                Ok(true) => {
                    println!("O mod {} para de rodar na próxima execução.", nome);
                }
                Ok(false) => {
                    bail!("O mod {} não estava aprovado.", nome);
                }
                Err(e) => {
                    bail!("Erro ao revogar: {}", e);
                }
            }
        }

        AcaoMods::Chave => {
            let chave = obter_ou_criar_chave(&casa)?;
            let publica = chave.publica_hex();

            println!("Chave pública desta máquina:");
            println!("{}", publica);

            if adicionar_chave_publica(&casa, &chave)? {
                println!("Adicionei esta chave a mods-chaves.txt");
            }
        }

        AcaoMods::Assinar { pasta } => {
            let pasta = absoluto(&pasta)?;
            let pacote = zylos_mods::ler_pasta(&pasta).map_err(|e| anyhow!("{}", e))?;

            let chave = obter_ou_criar_chave(&casa)?;

            zylos_assinatura::assinar_pasta(&pasta, &pacote.nome, pacote.versao, &chave)
                .map_err(|e| anyhow!("{}", e))?;

            println!("Assinado: {} v{}", pacote.nome, pacote.versao);
        }

        AcaoMods::ModoSeguro { acao } => {
            let arquivo = casa.join("mods-modo-seguro");
            let acao = acao.unwrap_or(AcaoModoSeguro::Status);

            match acao {
                AcaoModoSeguro::Ligar => {
                    std::fs::write(&arquivo, "")?;
                    println!("Modo seguro ligado: nenhum mod roda até você desligar.");
                }
                AcaoModoSeguro::Desligar => {
                    if arquivo.exists() {
                        std::fs::remove_file(&arquivo)?;
                    }
                    println!("Modo seguro desligado: os mods aprovados voltam a rodar.");
                }
                AcaoModoSeguro::Status => {
                    if arquivo.exists() {
                        println!("Modo seguro LIGADO (ZYLOS_MODS_MODO_SEGURO=1 também liga)");
                    } else {
                        println!("Modo seguro desligado (ZYLOS_MODS_MODO_SEGURO=1 também liga)");
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;
    use zylos_mods::{Escopo, InfoMod};

    #[test]
    fn teste_texto_lista_vazia() {
        let infos = vec![];
        let avisos = vec![];
        let casa = PathBuf::from("/home/usuario/.zylos");
        let texto = texto_lista(&infos, &avisos, false, &casa);

        assert!(texto.contains("Nenhum mod instalado"));
        assert!(texto.contains("/home/usuario/.zylos/mods/"));
    }

    #[test]
    fn teste_texto_lista_com_mods() {
        let infos = vec![InfoMod {
            nome: "meu-mod".to_string(),
            versao: 1,
            escopo: Escopo::Usuario,
            pasta: PathBuf::from("/tmp"),
            permissoes: vec!["acesso a arquivos".to_string()],
            ganchos: 3,
        }];
        let avisos = vec![];
        let casa = PathBuf::from("/home/usuario/.zylos");
        let texto = texto_lista(&infos, &avisos, false, &casa);

        assert!(texto.contains("meu-mod v1"));
        assert!(texto.contains("do usuário"));
        assert!(texto.contains("3 ganchos"));
        assert!(texto.contains("acesso a arquivos"));
    }

    #[test]
    fn teste_texto_lista_modo_seguro() {
        let infos = vec![];
        let avisos = vec![];
        let casa = PathBuf::from("/home/usuario/.zylos");
        let texto = texto_lista(&infos, &avisos, true, &casa);

        assert!(texto.contains("Modo seguro LIGADO"));
        assert!(texto.contains("modo-seguro desligar"));
    }

    #[test]
    fn teste_texto_validacao_ok() {
        let relatorio = Relatorio {
            nome: Some("meu-mod".to_string()),
            versao: Some(1),
            permissoes: vec!["acesso a arquivos".to_string()],
            pacote: None,
            assinatura: None,
            codigo: None,
            aprovacao: "aprovado".to_string(),
        };
        let texto = texto_validacao(&relatorio);

        assert!(texto.contains("meu-mod v1"));
        assert!(texto.contains("Pacote: meu-mod v1 - ok"));
        assert!(texto.contains("Assinatura: ok"));
        assert!(texto.contains("Código wasm: ok"));
        assert!(texto.contains("Permissões pedidas:"));
        assert!(texto.contains("acesso a arquivos"));
        assert!(texto.contains("Aprovação: aprovado"));
    }
}
