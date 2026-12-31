//! `zylos-cli mcp login <servidor|grupo>`, `mcp logout`, `mcp listar` e `mcp preset` (F37.16,
//! F55): login OAuth nos servidores MCP remotos do `mcp.toml`. Abre o navegador (e mostra o
//! endereço, caso não abra), espera a volta no próprio computador e guarda os tokens só para o
//! usuário. Servidores do mesmo `oauth_grupo` (ex.: os do Google) dividem um só login.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use clap::Subcommand;
use zylos_ferramentas::mcp::{
    caminho_do_ambiente, ArquivoMcp, ConfigServidor, PRESET_GOOGLE, PRESET_ZWORD,
};
use zylos_ferramentas::mcp_laudo::{inspecionar, Laudo, Nivel};
use zylos_ferramentas::mcp_oauth::{self, OpcoesLogin};

#[derive(Subcommand, Debug, Clone)]
pub enum McpAcao {
    /// Faz login OAuth num servidor MCP remoto do mcp.toml, ou em todos de um grupo (google)
    Login { nome: String },
    /// Esquece o login de um servidor ou grupo MCP
    Logout { nome: String },
    /// Põe o zylos como servidor MCP na config de outro programa (F57.1), sem estragar o
    /// arquivo: original em .bak, comentários mantidos
    Inscrever {
        #[arg(value_enum)]
        cliente: crate::mcp_inscrever::Cliente,
        /// Só este bot (`zylos-cli mcp --bot X`)
        #[arg(long)]
        bot: Option<String>,
        /// Tira a entrada do zylos em vez de pôr
        #[arg(long)]
        desfazer: bool,
        /// Outro arquivo de config em vez do padrão do programa
        #[arg(long)]
        arquivo: Option<std::path::PathBuf>,
    },
    /// Lista os servidores MCP do mcp.toml e se há login guardado
    Listar,
    /// Mostra a versão aceita de cada servidor aberto por npx/uvx e a que o registro entrega hoje
    Pacotes {
        /// Só este servidor
        nome: Option<String>,
        /// Passa a usar a versão de hoje para os pacotes mostrados
        #[arg(long)]
        aceitar: bool,
        /// Aceita sem perguntar
        #[arg(long)]
        sim: bool,
    },
    /// Mostra as ferramentas que um servidor mudou depois de aceitas (elas ficam paradas)
    Ferramentas {
        /// Só este servidor
        nome: Option<String>,
        /// Aceita as ferramentas como estão agora
        #[arg(long)]
        aceitar: bool,
        /// Aceita sem perguntar
        #[arg(long)]
        sim: bool,
    },
    /// Verifica um servidor MCP do mcp.toml: só lê a lista e chama
    /// um nome inexistente; nunca usa as ferramentas dele. Funciona mesmo com `ligado = false`.
    Verificar {
        nome: String,
        /// Segundos de espera pelo servidor (1 a 600)
        #[arg(long, default_value_t = 60)]
        prazo: u64,
        /// Imprime o laudo em JSON
        #[arg(long)]
        json: bool,
    },
    /// Acrescenta ao mcp.toml um conjunto pronto de servidores (google, zword)
    Preset {
        nome: String,
        /// JSON do cliente OAuth (padrão: ~/.zylos/google-cliente.json)
        #[arg(long)]
        cliente: Option<String>,
        /// SHA-256 do programa baixado (obrigatório no zword)
        #[arg(long)]
        sha256: Option<String>,
    },
}

pub async fn rodar(acao: McpAcao) -> Result<()> {
    match acao {
        McpAcao::Login { nome } => login(&nome).await,
        McpAcao::Logout { nome } => logout(&nome),
        McpAcao::Inscrever {
            cliente,
            bot,
            desfazer,
            arquivo,
        } => crate::mcp_inscrever::inscrever(cliente, bot.as_deref(), desfazer, arquivo),
        McpAcao::Listar => listar(),
        McpAcao::Pacotes { nome, aceitar, sim } => pacotes(nome.as_deref(), aceitar, sim).await,
        McpAcao::Ferramentas { nome, aceitar, sim } => {
            ferramentas(nome.as_deref(), aceitar, sim).await
        }
        McpAcao::Verificar { nome, prazo, json } => verificar(&nome, prazo, json).await,
        McpAcao::Preset {
            nome,
            cliente,
            sha256,
        } => preset(&nome, cliente.as_deref(), sha256.as_deref()),
    }
}

fn caminho_mcp() -> std::path::PathBuf {
    caminho_do_ambiente(&|k| std::env::var(k).ok())
}

async fn pacotes(nome: Option<&str>, aceitar: bool, sim: bool) -> Result<()> {
    use zylos_ferramentas::mcp_pacote::{self, Lancador};
    if aceitar && nome.is_none() {
        bail!("--aceitar precisa de um servidor: `zylos-cli mcp pacotes <servidor> --aceitar`");
    }
    let ambiente = |k: &str| std::env::var(k).ok();
    let osv = zylos_ferramentas::osv::Osv::do_ambiente(&ambiente).map_err(|e| anyhow!(e))?;
    let casa = zylos_pensar::casa_zylos(&ambiente);
    let mut achou = false;
    for cfg in servidores()? {
        let Some(comando) = cfg.comando.as_deref() else {
            continue;
        };
        if nome.is_some_and(|n| n != cfg.nome) {
            continue;
        }
        match mcp_pacote::identificar(comando, &cfg.args) {
            Lancador::Nenhum => continue,
            Lancador::ForaDoRegistro(motivo) => {
                achou = true;
                println!("{}: não dá para conferir ({motivo})", cfg.nome);
                continue;
            }
            Lancador::Pacotes(_) => achou = true,
        }
        let situacao = mcp_pacote::situacao(&cfg.nome, comando, &cfg.args, &casa, &osv)
            .await
            .map_err(|e| anyhow!(e))?;
        let mut novas = BTreeMap::new();
        for s in situacao {
            let aceita = s.aceita.as_deref().unwrap_or("nenhuma ainda");
            let hoje = match &s.atual {
                Ok(v) => v.clone(),
                Err(e) => format!("não consegui ver ({e})"),
            };
            print!(
                "{}: {} | aceita: {aceita} | hoje: {hoje}",
                cfg.nome, s.pacote
            );
            if s.maliciosos.is_empty() {
                println!();
            } else {
                println!(" | MALICIOSO: {}", s.maliciosos.join(", "));
            }
            if let Ok(v) = s.atual {
                if s.aceita.as_ref() != Some(&v) {
                    novas.insert(s.pacote, v);
                }
            }
        }
        if !aceitar {
            continue;
        }
        if novas.is_empty() {
            println!("nada a mudar");
        } else if sim
            || crate::pergunta::confirmar(
                "Aceitar as versões de hoje? [s/N] ",
                "use --sim para aceitar sem perguntar",
            )?
        {
            mcp_pacote::aceitar(&cfg.nome, comando, &cfg.args, &casa, &osv, &novas)
                .await
                .map_err(|e| anyhow!(e))?;
            println!("aceito; vale na próxima vez que o servidor abrir");
        }
    }
    if !achou {
        println!("nenhum servidor aberto por npx ou uvx");
    }
    Ok(())
}

async fn ferramentas(nome: Option<&str>, aceitar: bool, sim: bool) -> Result<()> {
    use zylos_ferramentas::mcp::ClienteMcp;
    use zylos_ferramentas::mcp_lacre::{self, Situacao};
    if aceitar && nome.is_none() {
        bail!("--aceitar precisa de um servidor: `zylos-cli mcp ferramentas <servidor> --aceitar`");
    }
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let mut achou = false;
    for cfg in servidores()? {
        if nome.map_or(!cfg.ligado, |n| n != cfg.nome) {
            continue;
        }
        achou = true;
        let lista = match ClienteMcp::conectar(&cfg).await {
            Ok(c) => c.listar().await,
            Err(e) => Err(e),
        };
        let lista = match lista {
            Ok(l) => l,
            Err(e) => {
                println!("{}: não consegui ver ({e})", cfg.nome);
                continue;
            }
        };
        let situacoes = mcp_lacre::conferir(&casa, &cfg.nome, &lista).map_err(|e| anyhow!(e))?;
        let mudaram: Vec<_> = lista
            .iter()
            .filter_map(|f| match situacoes.get(&f.name) {
                Some(Situacao::Mudou(antes)) => Some((f, antes)),
                _ => None,
            })
            .collect();
        if mudaram.is_empty() {
            println!("{}: {} ferramentas, nenhuma mudou", cfg.nome, lista.len());
            continue;
        }
        for (f, antes) in &mudaram {
            println!("{}: {}", cfg.nome, mcp_lacre::explicar(&f.name, antes, f));
        }
        if aceitar
            && (sim
                || crate::pergunta::confirmar(
                    "Aceitar como estão agora? [s/N] ",
                    "use --sim para aceitar sem perguntar",
                )?)
        {
            for (f, _) in &mudaram {
                mcp_lacre::aceitar(&casa, &cfg.nome, f).map_err(|e| anyhow!(e))?;
            }
            println!("aceito; vale na próxima vez que o servidor abrir");
        }
    }
    if !achou {
        println!("nenhum servidor para conferir");
    }
    Ok(())
}

fn servidores() -> Result<Vec<ConfigServidor>> {
    let arquivo = ArquivoMcp::ler(&caminho_mcp()).map_err(|e| anyhow!(e))?;
    Ok(arquivo.servidores)
}

/// Abre o endereço no navegador padrão, sem passar por um shell.
fn abrir_navegador(url: &str) {
    eprintln!("Abra este endereço no navegador para fazer o login:\n{url}");
    // O `rundll32 url.dll` não abria o endereço do Google (longo, com `&`) no teste de
    // 2026-12-11; o `Start-Process` do PowerShell abre. Aspas simples dobradas = literal.
    #[cfg(windows)]
    let r = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command"])
        .arg(format!("Start-Process '{}'", url.replace('\'', "''")))
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(e) = r {
        eprintln!("(não consegui abrir o navegador sozinho: {e})");
    }
}

/// Opções de um login para os servidores dados (um servidor ou um grupo): o primeiro arquivo
/// de cliente (id e segredo) ou o primeiro `oauth_client_id`, a união dos escopos na ordem em
/// que aparecem e os parâmetros a mais (o primeiro valor de cada chave vence).
fn opcoes_do_grupo(servidores: &[&ConfigServidor]) -> Result<OpcoesLogin> {
    let mut opcoes = OpcoesLogin::default();
    let mut extras = BTreeMap::new();
    for s in servidores {
        for e in &s.oauth_escopos {
            if !opcoes.escopos.contains(e) {
                opcoes.escopos.push(e.clone());
            }
        }
        for (k, v) in &s.oauth_extras {
            extras.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    opcoes.extras = extras.into_iter().collect();
    if let Some(a) = servidores
        .iter()
        .find_map(|s| s.oauth_cliente_arquivo.as_deref())
    {
        let (id, segredo) =
            mcp_oauth::ler_cliente_arquivo(&mcp_oauth::expandir_casa(a)).map_err(|e| anyhow!(e))?;
        opcoes.client_id = Some(id);
        opcoes.client_secret = segredo;
    } else {
        opcoes.client_id = servidores.iter().find_map(|s| s.oauth_client_id.clone());
    }
    Ok(opcoes)
}

pub async fn login(nome: &str) -> Result<()> {
    let todos = servidores()?;
    let grupo: Vec<&ConfigServidor> = todos
        .iter()
        .filter(|s| s.nome == nome || s.oauth_grupo.as_deref() == Some(nome))
        .collect();
    let Some(primeiro) = grupo.first() else {
        bail!(
            "não há servidor nem grupo MCP {nome:?} em {}",
            caminho_mcp().display()
        );
    };
    if let Some(s) = grupo.iter().find(|s| s.url.is_none()) {
        bail!(
            "o servidor MCP {} roda no computador (comando), não pede login",
            s.nome
        );
    }
    let url = primeiro.url.as_deref().unwrap_or_default();
    let opcoes = opcoes_do_grupo(&grupo)?;
    let login = primeiro.nome_login();
    mcp_oauth::entrar(login, url, &opcoes, abrir_navegador, |codigo| {
        eprintln!("Código de confirmação: {codigo}");
        eprintln!("Ele será pedido na página depois do login.");
    })
    .await
    .map_err(|e| anyhow!(e))?;
    eprintln!(
        "Login feito em {login} ({} servidor(es) usam este login). Recarregue os servidores MCP do gateway para usar.",
        grupo.len()
    );
    Ok(())
}

async fn verificar(nome: &str, prazo: u64, json: bool) -> Result<()> {
    if !(1..=600).contains(&prazo) {
        bail!("o prazo deve ser de 1 a 600 segundos (recebido: {prazo})");
    }
    let servidor = servidores()?
        .into_iter()
        .find(|s| s.nome == nome)
        .ok_or_else(|| {
            anyhow!(
                "não há servidor MCP {nome:?} em {}",
                caminho_mcp().display()
            )
        })?;
    let laudo = inspecionar(&servidor, Duration::from_secs(prazo)).await;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&laudo).map_err(|e| anyhow!(e))?
        );
    } else {
        print!("{}", texto_do_laudo(&laudo));
    }
    if !laudo.aprovado() {
        bail!("o servidor MCP {nome:?} não passou na verificação");
    }
    Ok(())
}

/// Laudo em linguagem simples: uma linha por achado, `erro:` ou `aviso:`.
fn texto_do_laudo(laudo: &Laudo) -> String {
    let mut linhas = vec![format!(
        "servidor {}: {} ferramenta(s)",
        laudo.servidor, laudo.ferramentas
    )];
    for achado in &laudo.achados {
        let rotulo = match achado.nivel {
            Nivel::Erro => "erro",
            Nivel::Aviso => "aviso",
        };
        let onde = match &achado.ferramenta {
            Some(f) => format!(" [{f}]"),
            None => String::new(),
        };
        linhas.push(format!("{rotulo}:{onde} {}", achado.problema));
    }
    linhas.join("\n") + "\n"
}

pub fn logout(nome: &str) -> Result<()> {
    if mcp_oauth::apagar(nome).map_err(|e| anyhow!(e))? {
        eprintln!("Login de {nome} esquecido.");
    } else {
        eprintln!("Não havia login guardado para {nome}.");
    }
    Ok(())
}

fn listar() -> Result<()> {
    for s in servidores()? {
        let mut partes = vec![s.nome.clone()];
        partes.extend(s.url.clone().or_else(|| s.comando.clone()));
        if let Some(g) = &s.oauth_grupo {
            partes.push(format!("grupo={g}"));
        }
        if s.url.is_some() {
            let tem = mcp_oauth::ler(s.nome_login()).is_some();
            partes.push(format!("login: {}", if tem { "sim" } else { "não" }));
        }
        if !s.sempre_aprovar.is_empty() {
            partes.push(format!("sempre aprovar: {}", s.sempre_aprovar.len()));
        }
        if !s.ligado {
            partes.push("desligado".into());
        }
        println!("{}", partes.join("  "));
    }
    Ok(())
}

#[derive(serde::Serialize)]
struct Novos<'a> {
    servidor: Vec<&'a ConfigServidor>,
}

/// O `mcp.toml` com os servidores do preset que ainda não existem acrescentados no fim:
/// (texto novo, acrescentados, já existentes). O texto antigo fica intacto.
fn texto_com_preset(
    atual: &str,
    preset: &ArquivoMcp,
) -> Result<(String, Vec<String>, Vec<String>)> {
    let existentes_antes = ArquivoMcp::de_toml(atual).map_err(|e| anyhow!(e))?;
    let (ja, novos): (Vec<&ConfigServidor>, Vec<&ConfigServidor>) = preset
        .servidores
        .iter()
        .partition(|p| existentes_antes.servidores.iter().any(|s| s.nome == p.nome));
    let nomes = |l: &[&ConfigServidor]| l.iter().map(|s| s.nome.clone()).collect::<Vec<_>>();
    let mut texto = atual.to_string();
    if !novos.is_empty() {
        if !texto.is_empty() && !texto.ends_with('\n') {
            texto.push('\n');
        }
        texto.push_str("\n# Preset do zylos\n");
        texto.push_str(&toml::to_string(&Novos {
            servidor: novos.clone(),
        })?);
        ArquivoMcp::de_toml(&texto).map_err(|e| anyhow!(e))?;
    }
    Ok((texto, nomes(&novos), nomes(&ja)))
}

/// O preset zword com a pasta do zylos nos argumentos e o SHA-256 do programa fixado.
fn preset_zword(casa: &Path, sha256: Option<&str>) -> Result<ArquivoMcp> {
    let Some(h) = sha256 else {
        bail!(
            "o zword precisa do SHA-256 do zword-mcp baixado: \
             zylos-cli mcp preset zword --sha256 <hash> (confira o hash na página de versões do projeto)"
        );
    };
    let mut preset = ArquivoMcp::de_toml(PRESET_ZWORD).map_err(|e| anyhow!(e))?;
    let casa = casa.to_string_lossy().replace('\\', "/");
    for s in &mut preset.servidores {
        s.sha256_comando = Some(h.trim().to_ascii_lowercase());
        for a in &mut s.args {
            *a = a.replace("{casa}", &casa);
        }
    }
    let texto = toml::to_string(&preset)?;
    ArquivoMcp::de_toml(&texto).map_err(|e| anyhow!(e))
}

fn preset(nome: &str, cliente: Option<&str>, sha256: Option<&str>) -> Result<()> {
    let preset = match nome {
        "google" => {
            let mut preset = ArquivoMcp::de_toml(PRESET_GOOGLE).map_err(|e| anyhow!(e))?;
            if let Some(c) = cliente {
                for s in &mut preset.servidores {
                    s.oauth_cliente_arquivo = Some(c.to_string());
                }
            }
            preset
        }
        "zword" => {
            let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
            for pasta in ["loja", "amostras"] {
                std::fs::create_dir_all(casa.join("zword").join(pasta))?;
            }
            preset_zword(&casa, sha256)?
        }
        _ => bail!("não há preset {nome:?}; os que existem: google, zword"),
    };
    let caminho = caminho_mcp();
    let atual = match std::fs::read_to_string(&caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => bail!("não li {}: {e}", caminho.display()),
    };
    let (texto, novos, ja) = texto_com_preset(&atual, &preset)?;
    if !novos.is_empty() {
        gravar(&caminho, &texto)?;
        println!(
            "Acrescentados em {}: {}",
            caminho.display(),
            novos.join(", ")
        );
    }
    if !ja.is_empty() {
        println!("Já existiam (sem mudança): {}", ja.join(", "));
    }
    if nome == "google" {
        println!("Próximo passo: zylos-cli mcp login google");
    }
    Ok(())
}

fn gravar(caminho: &Path, texto: &str) -> Result<()> {
    if let Some(pasta) = caminho.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::write(caminho, texto).map_err(|e| anyhow!("não gravei {}: {e}", caminho.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset() -> ArquivoMcp {
        ArquivoMcp::de_toml(PRESET_GOOGLE).unwrap()
    }

    #[test]
    fn texto_do_laudo_lista_erro_e_aviso() {
        let laudo = Laudo {
            servidor: "google".into(),
            ferramentas: 3,
            achados: vec![
                zylos_ferramentas::mcp_laudo::Achado {
                    nivel: Nivel::Erro,
                    ferramenta: Some("ler".into()),
                    problema: "falhou ao listar".into(),
                },
                zylos_ferramentas::mcp_laudo::Achado {
                    nivel: Nivel::Aviso,
                    ferramenta: None,
                    problema: "sem login guardado".into(),
                },
            ],
        };
        assert_eq!(
            texto_do_laudo(&laudo),
            "servidor google: 3 ferramenta(s)\n\
             erro: [ler] falhou ao listar\n\
             aviso: sem login guardado\n"
        );
    }

    #[test]
    fn texto_do_laudo_sem_achados_so_resumo() {
        let laudo = Laudo {
            servidor: "local".into(),
            ferramentas: 0,
            achados: vec![],
        };
        assert_eq!(texto_do_laudo(&laudo), "servidor local: 0 ferramenta(s)\n");
    }

    #[test]
    fn preset_zword_exige_hash_e_preenche_a_casa() {
        let casa = Path::new("/casa/zylos");
        assert!(preset_zword(casa, None).is_err());
        let h = "AB".repeat(32);
        let p = preset_zword(casa, Some(&h)).unwrap();
        let s = &p.servidores[0];
        assert_eq!(s.sha256_comando.as_deref(), Some("ab".repeat(32).as_str()));
        assert!(s.args.contains(&"/casa/zylos/zword/loja".to_string()));
        assert!(s.args.iter().all(|a| !a.contains("{casa}")));
        assert!(preset_zword(casa, Some("xyz")).is_err());
    }

    #[test]
    fn preset_entra_so_com_o_que_falta() {
        let (texto, novos, ja) = texto_com_preset("", &preset()).unwrap();
        assert_eq!(novos.len(), 8);
        assert!(ja.is_empty());
        assert_eq!(ArquivoMcp::de_toml(&texto).unwrap().servidores.len(), 8);

        let antigo = "[[servidor]]\nnome = \"gmail\"\ncomando = \"x\"\n";
        let (texto, novos, ja) = texto_com_preset(antigo, &preset()).unwrap();
        assert!(texto.starts_with(antigo));
        assert_eq!(novos.len(), 7);
        assert_eq!(ja, ["gmail"]);
        let a = ArquivoMcp::de_toml(&texto).unwrap();
        assert_eq!(a.servidores.len(), 8);
        assert_eq!(a.servidores[0].comando.as_deref(), Some("x"));
    }

    #[test]
    fn grupo_junta_escopos_extras_e_cliente() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("cliente.json");
        std::fs::write(
            &arq,
            r#"{"installed":{"client_id":"id1","client_secret":"s1"}}"#,
        )
        .unwrap();
        let um = ConfigServidor {
            nome: "a".into(),
            oauth_escopos: vec!["a".into(), "b".into()],
            oauth_extras: [("access_type".to_string(), "offline".to_string())].into(),
            ..Default::default()
        };
        let dois = ConfigServidor {
            nome: "b".into(),
            oauth_escopos: vec!["b".into(), "c".into()],
            oauth_cliente_arquivo: Some(arq.to_string_lossy().into_owned()),
            ..Default::default()
        };
        let o = opcoes_do_grupo(&[&um, &dois]).unwrap();
        assert_eq!(o.escopos, ["a", "b", "c"]);
        assert_eq!(o.client_id.as_deref(), Some("id1"));
        assert_eq!(o.client_secret.as_deref(), Some("s1"));
        assert_eq!(
            o.extras,
            [("access_type".to_string(), "offline".to_string())]
        );
    }
}
