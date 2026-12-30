use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Subcommand};
use std::collections::BTreeSet;
use zylos_assinatura::Chave;
use zylos_mods::aprovacao::{Aprovacoes, ARQUIVO_APROVACOES};
use zylos_mods::{
    desligados, gravar_desligados, nativos, Gerente, InfoMod, Opcoes, Relatorio, SemRede, NATIVOS,
};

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
    /// Lista os comandos que os mods oferecem
    Comandos,
    /// Roda um comando de mod (ex.: zylos-cli mods comando clima "SP")
    Comando {
        /// Nome do comando, sem a barra inicial
        comando: String,
        /// Argumentos do comando
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// Lista as ferramentas que os mods oferecem aos modelos
    Ferramentas,
    /// Mostra o texto de status publicado por cada mod
    Status,
    /// Desliga um mod ou um recurso nativo (`nativo:<nome>`)
    Desligar { nome: String },
    /// Liga um mod ou um recurso nativo (`nativo:<nome>`)
    Ligar { nome: String },
    /// Lista os recursos nativos e se estão ligados
    Nativos,
    /// Cria um mod novo a partir do modelo (projeto Rust pronto para compilar)
    Novo {
        nome: String,
        /// O que o mod faz (vai para o mod.toml)
        #[arg(long, default_value = "Mod criado pelo zylos")]
        descricao: String,
        /// Cria também este comando com barra (sem a barra)
        #[arg(long)]
        comando: Option<String>,
        /// Cria também um painel na tela
        #[arg(long)]
        painel: bool,
        /// Pasta onde criar (padrão: a pasta atual)
        #[arg(long)]
        destino: Option<PathBuf>,
    },
    /// Compila a pasta de um mod para `mod.wasm` (precisa de `rustup target add wasm32-unknown-unknown`)
    Compilar { pasta: PathBuf },
    /// Mostra os mods de um catálogo assinado (arquivo local com `.assinatura.json` ao lado).
    /// Sem arquivo, mostra todas as fontes de `mods-fontes.toml`, da maior prioridade para a menor
    Catalogo { arquivo: Option<PathBuf> },
    /// Instala ou atualiza um mod de um catálogo assinado (depois você aprova as permissões).
    /// Sem `--catalogo`, procura nas fontes; de fonte comunitária, pede confirmação.
    /// Atualização que pede permissão nova também pergunta: sem o seu sim, a versão atual fica.
    Instalar {
        nome: String,
        #[arg(long)]
        catalogo: Option<PathBuf>,
        /// Não pergunta ao instalar de uma fonte comunitária
        #[arg(long)]
        sim: bool,
        /// Aceita as permissões novas que uma atualização pedir, sem perguntar
        #[arg(long)]
        aceitar_permissoes: bool,
        /// Troca também os arquivos que você editou ou criou na pasta do mod
        #[arg(long)]
        trocar_editados: bool,
    },
    /// Desinstala um mod do catálogo: apaga só o que o zylos gravou; o que você editou fica
    Desinstalar { nome: String },
}

/// Carrega o gerente de mods sem rede (a CLI nunca roda rede real).
fn gerente(casa: &Path, projeto: Option<PathBuf>) -> (Gerente, Vec<String>) {
    let opcoes = Opcoes {
        casa: casa.to_path_buf(),
        projeto,
        modo_seguro: false,
        http: std::sync::Arc::new(SemRede),
    };
    Gerente::carregar(opcoes)
}

/// Interpreta um nome de alvo: "nativo:x" devolve Some("x") se x existe,
/// None se o alvo é um mod comum, e erro se o nativo não existe.
fn nome_nativo(nome: &str) -> anyhow::Result<Option<&str>> {
    let resto = match nome.strip_prefix("nativo:") {
        Some(r) => r,
        None => return Ok(None),
    };
    if NATIVOS.iter().any(|(n, _)| *n == resto) {
        Ok(Some(resto))
    } else {
        let validos: Vec<&str> = NATIVOS.iter().map(|(n, _)| *n).collect();
        bail!(
            "Nativo desconhecido: '{}'. Nativos válidos: {}",
            resto,
            validos.join(", ")
        )
    }
}

/// Aplica ligar/desligar na lista de desligados e grava o arquivo.
fn alternar(casa: &Path, alvo: &str, ligar: bool) -> anyhow::Result<()> {
    match nome_nativo(alvo)? {
        Some(x) => {
            let chave = format!("nativo:{}", x);
            let mut lista: BTreeSet<String> = desligados(casa);
            let mudou = if ligar {
                lista.remove(&chave)
            } else {
                lista.insert(chave.clone())
            };
            if mudou {
                gravar_desligados(casa, &lista)?;
            }
            let verbo = if ligar { "ligado" } else { "DESLIGADO" };
            println!("Nativo '{}' agora está {}.", x, verbo);
        }
        None => {
            let mut lista: BTreeSet<String> = desligados(casa);
            let mudou = if ligar {
                lista.remove(alvo)
            } else {
                lista.insert(alvo.to_string())
            };
            if mudou {
                gravar_desligados(casa, &lista)?;
            }
            let verbo = if ligar { "ligado" } else { "DESLIGADO" };
            println!("Mod '{}' agora está {}.", alvo, verbo);
        }
    }
    Ok(())
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum AcaoModoSeguro {
    Ligar,
    Desligar,
    Status,
}

fn mostrar_avisos(avisos: &[String]) {
    for a in avisos {
        eprintln!("aviso: {a}");
    }
}

/// Lê um catálogo de mods conferindo a assinatura com as chaves de `<casa>/mods-chaves.txt`.
fn abrir_catalogo(casa: &Path, arquivo: &Path) -> Result<zylos_mods::catalogo::Indice> {
    let confianca = zylos_assinatura::Confianca::de_arquivo(&casa.join("mods-chaves.txt"));
    let mut vistos = zylos_assinatura::Vistos::em_memoria();
    zylos_mods::catalogo::verificar_indice(arquivo, &confianca, &mut vistos)
        .map_err(|e| anyhow!("o catálogo não passou na conferência: {e}"))
}

/// Os catálogos a usar: o arquivo dado (tratado como confiável, como antes) ou as fontes
/// de `<casa>/mods-fontes.toml`, em ordem de prioridade. Fonte que falha vira aviso.
fn catalogos(casa: &Path, arquivo: Option<&Path>) -> Result<Vec<zylos_mods::fontes::Lido>> {
    use zylos_mods::fontes;
    if let Some(arquivo) = arquivo {
        return Ok(vec![fontes::Lido {
            fonte: fontes::Fonte {
                nome: "arquivo".into(),
                arquivo: arquivo.to_path_buf(),
                prioridade: 0,
                tipo: fontes::TipoFonte::Confiavel,
            },
            indice: abrir_catalogo(casa, &absoluto(arquivo)?)?,
            do_cache: false,
        }]);
    }
    let lista = fontes::ler_fontes(casa).map_err(|e| anyhow!(e))?;
    if lista.is_empty() {
        return Err(anyhow!(
            "nenhuma fonte de catálogo: passe o arquivo do catálogo ou crie {}",
            casa.join(fontes::ARQUIVO_FONTES).display()
        ));
    }
    let confianca = zylos_assinatura::Confianca::de_arquivo(&casa.join("mods-chaves.txt"));
    let mut lidos = Vec::new();
    for f in &lista {
        match fontes::abrir(casa, f, &confianca) {
            Ok(l) => lidos.push(l),
            Err(e) => eprintln!("aviso: {e}"),
        }
    }
    Ok(lidos)
}

/// Baixa um arquivo do catálogo (só HTTPS, até 16 MiB, 60 s).
fn baixar_https(url: &str) -> std::result::Result<Vec<u8>, String> {
    if !url.starts_with("https://") {
        return Err(format!("só HTTPS: {url}"));
    }
    let url = url.to_string();
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            // Redirecionamentos só para HTTPS, no máximo 5.
            let politica = reqwest::redirect::Policy::custom(|tentativa| {
                if tentativa.url().scheme() != "https" {
                    tentativa.error("redirecionamento para fora do HTTPS")
                } else if tentativa.previous().len() >= 5 {
                    tentativa.stop()
                } else {
                    tentativa.follow()
                }
            });
            let cliente = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .redirect(politica)
                .build()
                .map_err(|e| e.to_string())?;
            let mut r = cliente.get(&url).send().await.map_err(|e| e.to_string())?;
            if !r.status().is_success() {
                return Err(format!("{url}: HTTP {}", r.status()));
            }
            let teto = zylos_mods::catalogo::MAX_BYTES_ARQUIVO;
            if r.content_length().is_some_and(|n| n > teto as u64) {
                return Err(format!("{url}: arquivo grande demais"));
            }
            // Lê aos pedaços e para assim que passar do teto.
            let mut bytes = Vec::new();
            while let Some(pedaco) = r.chunk().await.map_err(|e| e.to_string())? {
                if bytes.len() + pedaco.len() > teto {
                    return Err(format!("{url}: arquivo grande demais"));
                }
                bytes.extend_from_slice(&pedaco);
            }
            Ok(bytes)
        })
    })
}

pub(crate) fn casa() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok())
}

fn absoluto(p: &Path) -> Result<PathBuf> {
    if p.is_absolute() {
        return Ok(p.to_path_buf());
    }
    Ok(std::env::current_dir()?.join(p))
}

/// O mod que a pessoa apontou: o caminho da pasta dele ou só o nome (do projeto antes do da casa,
/// como na hora de carregar).
fn pasta_do_mod(casa: &Path, projeto: Option<&Path>, alvo: &Path) -> Result<PathBuf> {
    if alvo.is_dir() {
        return absoluto(alvo);
    }
    let so_nome = alvo.file_name() == Some(alvo.as_os_str());
    if !so_nome {
        bail!("a pasta {} não existe", alvo.display());
    }
    let candidatas: Vec<PathBuf> = projeto
        .map(|p| p.join(".zylos").join("mods"))
        .into_iter()
        .chain([casa.join("mods")])
        .map(|mods| mods.join(alvo))
        .collect();
    if let Some(achada) = candidatas.iter().find(|p| p.is_dir()) {
        return absoluto(achada);
    }
    let onde: Vec<String> = candidatas.iter().map(|p| p.display().to_string()).collect();
    bail!(
        "não achei o mod {}: não existe {}",
        alvo.display(),
        onde.join(" nem ")
    );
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

pub(crate) fn obter_ou_criar_chave(casa: &Path) -> Result<Chave> {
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

    if infos.is_empty() && avisos.is_empty() {
        saida.push_str(&format!(
            "Nenhum mod instalado. Mods ficam em {}/mods/<nome>/ ou <projeto>/.zylos/mods/<nome>/.\n",
            casa.display()
        ));
        return saida;
    }

    if infos.is_empty() {
        saida.push_str("Nenhum mod em uso.\n");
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
        // Sem pacote não há o que conferir no resto.
        saida.push_str(&format!("  Erro no pacote: {}\n", erro));
        saida.push_str("Assinatura, código wasm e aprovação: não conferidos\n");
        return saida;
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
            let (gerente, avisos) = gerente(&casa, a.projeto.clone());
            let infos = gerente.lista();
            let seguro = gerente.modo_seguro();

            let texto = texto_lista(&infos, &avisos, seguro, &casa);
            print!("{}", texto);
        }

        AcaoMods::Validar { pasta } => {
            let pasta = pasta_do_mod(&casa, a.projeto.as_deref(), &pasta)?;
            let relatorio = zylos_mods::validar_pasta(&pasta, &casa);
            let texto = texto_validacao(&relatorio);
            print!("{}", texto);

            if !relatorio.ok() {
                bail!("Validação falhou");
            }
        }

        AcaoMods::Aprovar { pasta, sim } => {
            let pasta = pasta_do_mod(&casa, a.projeto.as_deref(), &pasta)?;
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

            let aprovar = sim
                || crate::pergunta::confirmar(
                    "Aprovar? O mod só poderá fazer o que está listado acima. [s/N] ",
                    "use --sim para aprovar",
                )?;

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
            let pasta = pasta_do_mod(&casa, a.projeto.as_deref(), &pasta)?;
            let pacote = zylos_mods::ler_pasta(&pasta).map_err(|e| anyhow!("{}", e))?;

            let chave = obter_ou_criar_chave(&casa)?;

            zylos_assinatura::assinar_pasta(&pasta, &pacote.nome, pacote.versao, &chave)
                .map_err(|e| anyhow!("{}", e))?;

            println!("Assinado: {} v{}", pacote.nome, pacote.versao);
        }

        AcaoMods::Comandos => {
            let (gerente, avisos) = gerente(&casa, a.projeto.clone());
            mostrar_avisos(&avisos);
            let comandos = gerente.comandos();
            if comandos.is_empty() {
                println!("Nenhum comando de mod.");
            } else {
                for c in comandos {
                    println!("/{}  ({})  {}", c.nome, c.mod_nome, c.descricao);
                }
            }
        }
        AcaoMods::Comando { comando, args } => {
            let (gerente, avisos) = gerente(&casa, a.projeto.clone());
            mostrar_avisos(&avisos);
            println!(
                "Aviso: comandos de mod com rede usam a rede real só no gateway; \
                 na CLI eles rodam sem rede."
            );
            let args_juntos = args.join(" ");
            match gerente.rodar_comando(&comando, &args_juntos) {
                Ok(texto) => println!("{}", texto),
                Err(erro) => bail!("Comando '/{}' falhou: {}", comando, erro),
            }
        }
        AcaoMods::Ferramentas => {
            let (gerente, avisos) = gerente(&casa, a.projeto.clone());
            mostrar_avisos(&avisos);
            let ferramentas = gerente.ferramentas();
            if ferramentas.is_empty() {
                println!("Nenhuma ferramenta de mod.");
            } else {
                for f in ferramentas {
                    let rede = if f.usa_rede { " [rede]" } else { "" };
                    println!("{}  ({}){}  {}", f.nome, f.mod_nome, rede, f.descricao);
                }
            }
        }
        AcaoMods::Status => {
            let (gerente, avisos) = gerente(&casa, a.projeto.clone());
            mostrar_avisos(&avisos);
            for s in gerente.status() {
                println!("{}: {}", s.mod_nome, s.texto);
            }
        }
        AcaoMods::Desligar { nome } => alternar(&casa, &nome, false)?,
        AcaoMods::Ligar { nome } => alternar(&casa, &nome, true)?,
        AcaoMods::Nativos => {
            for n in nativos(&casa) {
                let estado = if n.ligado { "ligado" } else { "DESLIGADO" };
                println!("{}  [{}]  {}", n.nome, estado, n.descricao);
            }
            println!("Dica: zylos-cli mods desligar nativo:<nome>");
        }
        AcaoMods::Novo {
            nome,
            descricao,
            comando,
            painel,
            destino,
        } => {
            let destino = match destino {
                Some(d) => absoluto(&d)?,
                None => std::env::current_dir()?,
            };
            let m = zylos_mods::criar::Modelo {
                nome,
                descricao,
                comando,
                painel,
            };
            let pasta = zylos_mods::criar::novo(&destino, &m).map_err(|e| anyhow!(e))?;
            println!("Mod criado em {}.", pasta.display());
            println!("Próximos passos: edite src/lib.rs, depois `zylos-cli mods compilar {0}`, `zylos-cli mods assinar {0}` e `zylos-cli mods aprovar {0}`.", pasta.display());
        }
        AcaoMods::Compilar { pasta } => {
            let pasta = pasta_do_mod(&casa, a.projeto.as_deref(), &pasta)?;
            let wasm = zylos_mods::criar::compilar(&pasta).map_err(|e| anyhow!(e))?;
            println!("Compilado: {}", wasm.display());
        }
        AcaoMods::Catalogo { arquivo } => {
            let lidos = catalogos(&casa, arquivo.as_deref())?;
            let (gerente, _) = gerente(&casa, a.projeto.clone());
            let instalados = gerente.lista();
            for lido in &lidos {
                if arquivo.is_none() {
                    let tipo = if lido.fonte.pode_instalar() {
                        "pode instalar"
                    } else {
                        "comunitária: só para descobrir, instalar pede confirmação"
                    };
                    let cache = if lido.do_cache {
                        ", cópia guardada"
                    } else {
                        ""
                    };
                    println!(
                        "Fonte {} (prioridade {}, {tipo}{cache}):",
                        lido.fonte.nome, lido.fonte.prioridade
                    );
                }
                if lido.indice.mods.is_empty() {
                    println!("O catálogo está vazio.");
                }
                for e in &lido.indice.mods {
                    let atual = instalados.iter().find(|i| i.nome == e.nome);
                    let pacote_atual = atual.and_then(|i| zylos_mods::ler_pasta(&i.pasta).ok());
                    let sit = zylos_mods::catalogo::situacao(
                        e,
                        pacote_atual.as_ref().map(|p| (p.versao, &p.permissoes)),
                    );
                    let texto = match sit {
                        zylos_mods::catalogo::Situacao::NaoInstalado => "não instalado".to_string(),
                        zylos_mods::catalogo::Situacao::Atualizado => {
                            "instalado e em dia".to_string()
                        }
                        zylos_mods::catalogo::Situacao::Atualizacao {
                            de,
                            para,
                            permissoes_novas,
                        } => {
                            if permissoes_novas.is_empty() {
                                format!("atualização v{de} → v{para}")
                            } else {
                                format!(
                                    "atualização v{de} → v{para}, PEDE PERMISSÃO NOVA: {}",
                                    permissoes_novas.join("; ")
                                )
                            }
                        }
                    };
                    println!("- {} v{}: {} [{}]", e.nome, e.versao, e.descricao, texto);
                }
            }
        }
        AcaoMods::Instalar {
            nome,
            catalogo,
            sim,
            aceitar_permissoes,
            trocar_editados,
        } => {
            let lidos = catalogos(&casa, catalogo.as_deref())?;
            let (fonte, entrada) = zylos_mods::fontes::escolher(&lidos, &nome)
                .ok_or_else(|| anyhow!("nenhum catálogo tem o mod {nome}"))?;
            let dono = dono_do_mod(&nome);
            let pasta = format!("mods/{nome}");
            if !trocar_editados {
                let mexidos =
                    zylos_pensar::donos::mexidos(&casa, &dono, &pasta).map_err(|e| anyhow!(e))?;
                if !mexidos.is_empty() {
                    bail!(
                        "o mod {nome} tem arquivos que você editou ou criou:\n{}\n\num mod assinado não pode misturar arquivos de versões diferentes, então nada foi trocado.\nCopie o que quer guardar e rode com --trocar-editados.",
                        mexidos.join("\n")
                    );
                }
            }
            if !fonte.pode_instalar() {
                println!(
                    "O mod {nome} vem da fonte comunitária {}: ela serve para descobrir, \
                     ninguém conferiu o que está lá.",
                    fonte.nome
                );
                if !sim
                    && !crate::pergunta::confirmar(
                        "Instalar mesmo assim? [s/N] ",
                        "use --sim para instalar",
                    )?
                {
                    return Err(anyhow!(
                        "não instalado: confirme com s, ou use --sim para instalar de fonte comunitária"
                    ));
                }
            }
            println!("O mod {} v{} pede:", entrada.nome, entrada.versao);
            for p in entrada.permissoes.resumo() {
                println!("  {p}");
            }
            let a_mais = zylos_mods::catalogo::permissoes_a_mais(entrada, &casa);
            if !a_mais.is_empty() {
                println!("Permissões que a versão instalada não tinha:");
                for p in &a_mais {
                    println!("  {p}");
                }
                if !aceitar_permissoes
                    && !crate::pergunta::confirmar(
                        "Atualizar com essas permissões novas? [s/N] ",
                        "use --aceitar-permissoes para atualizar",
                    )?
                {
                    return Err(anyhow!(
                        "não atualizado: a versão instalada do mod {nome} continua como estava"
                    ));
                }
            }
            let baixar = |url: &str| -> std::result::Result<Vec<u8>, String> { baixar_https(url) };
            let pasta = zylos_mods::catalogo::instalar(entrada, &casa, true, &baixar)
                .map_err(|e| anyhow!(e))?;
            registrar_arquivos(&casa, &dono, &pasta)?;
            println!(
                "Instalado em {}. Ele só roda depois que você aprovar: `zylos-cli mods aprovar {}`.",
                pasta.display(),
                pasta.display()
            );
        }
        AcaoMods::Desinstalar { nome } => {
            if nome.is_empty() || nome.contains('/') || nome.contains('\\') || nome.contains("..") {
                bail!("nome de mod inválido: {nome}");
            }
            let relatorio = desinstalar(&casa, &nome)?;
            println!(
                "Desinstalado: {} arquivo(s) apagado(s).",
                relatorio.apagados.len()
            );
            for aviso in &relatorio.avisos {
                println!("aviso: {aviso}");
            }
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

/// O dono do mod `nome` no manifesto de arquivos.
fn dono_do_mod(nome: &str) -> String {
    format!("mod:{nome}")
}

/// Lê os arquivos da pasta instalada e registra com `donos::instalar`.
fn registrar_arquivos(casa: &Path, dono: &str, pasta: &Path) -> Result<()> {
    let mut arquivos: Vec<(String, Vec<u8>)> = Vec::new();
    let mut pilha = vec![pasta.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        let mut entradas: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| anyhow!("lendo {}: {e}", dir.display()))?
            .collect::<std::io::Result<Vec<_>>>()?;
        entradas.sort_by_key(|e| e.file_name());
        for entrada in entradas {
            let tipo = entrada.file_type().map_err(|e| anyhow!(e))?;
            let caminho = entrada.path();
            if tipo.is_dir() {
                pilha.push(caminho);
            } else if tipo.is_file() {
                let relativo = caminho
                    .strip_prefix(casa)
                    .map_err(|e| anyhow!(e))?
                    .to_string_lossy()
                    .replace('\\', "/");
                let conteudo = std::fs::read(&caminho).map_err(|e| anyhow!(e))?;
                arquivos.push((relativo, conteudo));
            }
        }
    }
    zylos_pensar::donos::instalar(casa, dono, &arquivos).map_err(|e| anyhow!(e))?;
    Ok(())
}

/// Desinstala o mod: retira o dono do manifesto e revoga a aprovação.
fn desinstalar(casa: &Path, nome: &str) -> Result<zylos_pensar::donos::Relatorio> {
    let relatorio =
        zylos_pensar::donos::desinstalar(casa, &dono_do_mod(nome)).map_err(|e| anyhow!(e))?;
    if relatorio.apagados.is_empty() && relatorio.avisos.is_empty() {
        bail!(
            "o zylos não tem registro dos arquivos do mod {nome}; a pasta pode ser apagada à mão"
        );
    }
    let arquivo_ap = casa.join(ARQUIVO_APROVACOES);
    let mut aprovacoes = Aprovacoes::do_arquivo(&arquivo_ap);
    aprovacoes
        .revogar(nome)
        .map_err(|e| anyhow!("os arquivos saíram, mas a aprovação ficou: {e}"))?;
    Ok(relatorio)
}

#[cfg(test)]
mod testes {
    use super::nome_nativo;

    #[test]
    fn nativo_valido_devolve_some() {
        let primeiro = NATIVOS[0].0;
        let alvo = format!("nativo:{}", primeiro);
        let obtido = nome_nativo(&alvo).expect("deve ser válido");
        assert_eq!(obtido, Some(primeiro));
    }

    #[test]
    fn nome_de_mod_devolve_none() {
        let obtido = nome_nativo("clima").expect("mod comum não deve dar erro");
        assert_eq!(obtido, None);
    }

    #[test]
    fn nativo_inexistente_devolve_erro() {
        assert!(nome_nativo("nativo:nao_existe").is_err());
    }

    #[test]
    fn registrar_e_desinstalar_deixa_o_editado() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("mods/clima");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("a.md"), "v1").unwrap();
        std::fs::write(pasta.join("b.md"), "v1").unwrap();
        super::registrar_arquivos(d.path(), "mod:clima", &pasta).unwrap();
        std::fs::write(pasta.join("b.md"), "meu").unwrap();
        let r = super::desinstalar(d.path(), "clima").unwrap();
        assert_eq!(r.apagados, vec!["mods/clima/a.md"]);
        assert!(!pasta.join("a.md").exists());
        assert_eq!(std::fs::read_to_string(pasta.join("b.md")).unwrap(), "meu");
    }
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

    /// Aceite de 23/12: pasta que não existe mostrava "Assinatura: ok" antes de falhar.
    #[test]
    fn sem_pacote_nada_aparece_como_conferido() {
        let d = tempfile::tempdir().unwrap();
        let texto = texto_validacao(&zylos_mods::validar_pasta(&d.path().join("nada"), d.path()));
        // Só no fim da linha: o nome sorteado da pasta temporária pode ter "ok" no meio.
        assert!(!texto.lines().any(|l| l.ends_with(" ok")), "{texto}");
        assert!(texto.contains("não conferidos"), "{texto}");
    }

    #[test]
    fn lista_mostra_por_que_o_mod_nao_entrou() {
        let avisos = ["mod clima: sem assinatura".to_string()];
        let texto = texto_lista(&[], &avisos, false, Path::new("/casa"));
        assert!(!texto.contains("Nenhum mod instalado"), "{texto}");
        assert!(texto.contains("- mod clima: sem assinatura"), "{texto}");
    }

    #[test]
    fn mod_se_acha_pelo_nome_ou_pela_pasta() {
        let d = tempfile::tempdir().unwrap();
        let (casa, projeto) = (d.path().join("casa"), d.path().join("projeto"));
        let da_casa = casa.join("mods").join("clima-de-teste");
        std::fs::create_dir_all(&da_casa).unwrap();
        let nome = Path::new("clima-de-teste");
        assert_eq!(pasta_do_mod(&casa, Some(&projeto), nome).unwrap(), da_casa);
        assert_eq!(pasta_do_mod(&casa, None, &da_casa).unwrap(), da_casa);

        let do_projeto = projeto.join(".zylos").join("mods").join("clima-de-teste");
        std::fs::create_dir_all(&do_projeto).unwrap();
        assert_eq!(
            pasta_do_mod(&casa, Some(&projeto), nome).unwrap(),
            do_projeto
        );

        let erro = pasta_do_mod(&casa, None, Path::new("nao-ha")).unwrap_err();
        assert!(erro.to_string().contains("casa"), "{erro}");
        assert!(pasta_do_mod(&casa, None, Path::new("x/clima-de-teste")).is_err());
    }
}
