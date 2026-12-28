//! O pacote de um servidor MCP aberto por `npx`, `uvx` e parecidos (32.9).
//!
//! Esses lançadores baixam e rodam o que o registro entregar na hora. Antes de o processo subir,
//! [`preparar`] confere cada pacote no OSV (aviso `MAL-*` não sobe) e fixa a versão: a da primeira
//! vez fica em `<casa>/mcp-pacotes.json` e só muda quando a pessoa aceita outra
//! (`zylos-cli mcp pacotes <servidor> --aceitar`). Vale para o pacote pedido, não para o que ele
//! puxa. Git, URL, pasta, registro próprio e opção desconhecida não dão para conferir: seguem com
//! aviso no log, ou são recusados com `ZYLOS_OSV_EXIGIR=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::osv::{maliciosos, Osv, NPM, PYPI};

/// Um pacote citado nos argumentos do lançador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pacote {
    pub ecossistema: &'static str,
    pub nome: String,
    /// Versão, etiqueta ou faixa, como a pessoa escreveu.
    pub pedido: Option<String>,
    /// `[cli]` do PyPI.
    extras: String,
    /// Posição nos argumentos.
    indice: usize,
    /// `--from=` e parecidos, quando o pacote vem grudado na opção.
    prefixo: String,
    /// PyPI posicional: a opção que recebe a versão fixada (`--from` ou `--spec`).
    opcao: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lancador {
    /// Não é npx, uvx nem parecido.
    Nenhum,
    /// Pacotes do registro público.
    Pacotes(Vec<Pacote>),
    /// Não dá para conferir; o texto diz por quê.
    ForaDoRegistro(String),
}

/// As opções de um lançador. Opção fora destas listas pode levar um valor que pareceria o
/// pacote, ou trocar o registro: aí não dá para conferir.
struct Opcoes {
    ecossistema: &'static str,
    /// Trazem o pacote principal (o posicional vira o comando a rodar).
    pacote: &'static [&'static str],
    /// Trazem pacotes a mais.
    extra: &'static [&'static str],
    com_valor: &'static [&'static str],
    sem_valor: &'static [&'static str],
}

const OPCOES_NPM: Opcoes = Opcoes {
    ecossistema: NPM,
    pacote: &["-p", "--package"],
    extra: &[],
    com_valor: &["-c", "--call", "--cache", "--loglevel", "-w", "--workspace"],
    sem_valor: &[
        "-y",
        "--yes",
        "-q",
        "--quiet",
        "-s",
        "--silent",
        "--verbose",
        "--offline",
        "--prefer-offline",
        "--prefer-online",
        "--ignore-existing",
        "--bun",
    ],
};

const OPCOES_UVX: Opcoes = Opcoes {
    ecossistema: PYPI,
    pacote: &["--from"],
    extra: &["-w", "--with"],
    com_valor: &[
        "-p",
        "--python",
        "--cache-dir",
        "--directory",
        "--env-file",
        "--color",
    ],
    sem_valor: &[
        "-q",
        "--quiet",
        "-v",
        "--verbose",
        "-n",
        "-U",
        "--upgrade",
        "--refresh",
        "--isolated",
        "--offline",
        "--native-tls",
        "--managed-python",
    ],
};

const OPCOES_PIPX: Opcoes = Opcoes {
    ecossistema: PYPI,
    pacote: &["--spec"],
    extra: &["--with"],
    com_valor: &["--python"],
    sem_valor: &["-q", "--quiet", "-v", "--verbose"],
};

/// O nome do programa, sem pasta nem extensão do Windows.
fn programa(comando: &str) -> String {
    let nome = comando.rsplit(['/', '\\']).next().unwrap_or(comando);
    let nome = nome.to_ascii_lowercase();
    [".exe", ".cmd", ".bat", ".ps1"]
        .iter()
        .find_map(|e| nome.strip_suffix(e))
        .unwrap_or(&nome)
        .to_string()
}

/// Lê o lançador e os pacotes de um comando de servidor MCP.
pub fn identificar(comando: &str, args: &[String]) -> Lancador {
    let mut nome = programa(comando);
    let mut i = 0;
    // `cmd /c npx ...` e `env A=B npx ...`: o programa de verdade está nos argumentos.
    while matches!(nome.as_str(), "cmd" | "env") {
        let pular = |a: &&String| match nome.as_str() {
            "cmd" => a.starts_with('/'),
            _ => a.contains('='),
        };
        i += args[i..].iter().take_while(pular).count();
        let Some(proximo) = args.get(i) else {
            return Lancador::Nenhum;
        };
        // Comando inteiro num argumento, ou opção do `env` (`-i`, `-u X`, `-S "..."`).
        if proximo.contains(' ') || proximo.starts_with('-') {
            return dentro_de_texto(args);
        }
        nome = programa(proximo);
        i += 1;
    }
    let (sub, opcoes): (&[&[&str]], _) = match nome.as_str() {
        "npx" | "bunx" => (&[&[]], &OPCOES_NPM),
        "npm" => (&[&["exec"], &["x"]], &OPCOES_NPM),
        "pnpm" | "yarn" => (&[&["dlx"]], &OPCOES_NPM),
        "bun" => (&[&["x"]], &OPCOES_NPM),
        "uvx" => (&[&[]], &OPCOES_UVX),
        "uv" => (&[&["tool", "run"]], &OPCOES_UVX),
        "pipx" => (&[&["run"]], &OPCOES_PIPX),
        "sh" | "bash" | "powershell" | "pwsh" => return dentro_de_texto(args),
        _ => return Lancador::Nenhum,
    };
    let resto = &args[i..];
    let Some(n) = sub
        .iter()
        .find(|s| resto.len() >= s.len() && resto.iter().zip(**s).all(|(a, b)| a == b))
        .map(|s| s.len())
    else {
        // `npm --prefix x exec y`: tem o subcomando, mas não onde dá para ler com certeza.
        return if sub
            .iter()
            .any(|s| resto.iter().any(|a| a == s[s.len() - 1]))
        {
            Lancador::ForaDoRegistro(format!("opções antes do subcomando do {nome}"))
        } else {
            Lancador::Nenhum
        };
    };
    match ler_pacotes(args, i + n, opcoes) {
        Ok(p) => Lancador::Pacotes(p),
        Err(motivo) => Lancador::ForaDoRegistro(motivo),
    }
}

/// `sh -c "npx ..."`: o lançador está dentro de um texto que não dá para reescrever.
fn dentro_de_texto(args: &[String]) -> Lancador {
    let tem = args.iter().any(|a| {
        a.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|p| matches!(p, "npx" | "bunx" | "uvx" | "pipx" | "dlx"))
    });
    if tem {
        Lancador::ForaDoRegistro(
            "o pacote é aberto por dentro de um shell ou com opções do env".into(),
        )
    } else {
        Lancador::Nenhum
    }
}

fn ler_pacotes(args: &[String], inicio: usize, o: &Opcoes) -> Result<Vec<Pacote>, String> {
    let mut v = Vec::new();
    let mut tem_principal = false;
    let mut i = inicio;
    while let Some(a) = args.get(i) {
        let (opcao, colado) = match a.split_once('=') {
            Some((op, valor)) if a.starts_with('-') => (op, Some(valor)),
            _ => (a.as_str(), None),
        };
        let principal = o.pacote.contains(&opcao);
        if principal || o.extra.contains(&opcao) {
            tem_principal |= principal;
            let (texto, indice, prefixo) = match colado {
                Some(valor) => (valor, i, format!("{opcao}=")),
                None => {
                    i += 1;
                    let valor = args.get(i).ok_or_else(|| format!("{opcao} sem pacote"))?;
                    (valor.as_str(), i, String::new())
                }
            };
            v.push(ler_pacote(o.ecossistema, texto, indice, prefixo)?);
        } else if o.com_valor.contains(&opcao) {
            i += usize::from(colado.is_none());
        } else if o.sem_valor.contains(&opcao) || opcao.starts_with("--no-") {
        } else if a.starts_with('-') && !(a == "--" && o.ecossistema == NPM) {
            return Err(format!("não sei conferir com a opção {opcao}"));
        } else {
            // O primeiro posicional: o pacote ou, se uma opção já o trouxe, o comando dele. Do
            // resto em diante são argumentos do servidor.
            i += usize::from(a == "--");
            if let (false, Some(texto)) = (tem_principal, args.get(i)) {
                let mut p = ler_pacote(o.ecossistema, texto, i, String::new())?;
                p.opcao = (o.ecossistema == PYPI).then_some(o.pacote[0]);
                v.push(p);
                tem_principal = true;
            }
            break;
        }
        i += 1;
    }
    if tem_principal {
        Ok(v)
    } else {
        Err("não achei o pacote nos argumentos".into())
    }
}

fn ler_pacote(
    ecossistema: &'static str,
    texto: &str,
    indice: usize,
    prefixo: String,
) -> Result<Pacote, String> {
    let nao_e_do_registro = || format!("{texto} não é um pacote do registro público");
    let t = texto.trim();
    if t.starts_with(['.', '~', '/']) || t.contains([':', '\\', ',', ';']) {
        return Err(nao_e_do_registro());
    }
    let (nome, extras, pedido) = if ecossistema == NPM {
        match t.rfind('@').filter(|i| *i > 0) {
            Some(i) => (&t[..i], "", &t[i + 1..]),
            None => (t, "", ""),
        }
    } else {
        let fim = t.find(|c: char| "=<>!~@ ".contains(c)).unwrap_or(t.len());
        let (base, pedido) = t.split_at(fim);
        let abre = base.find('[').unwrap_or(base.len());
        let (nome, extras) = base.split_at(abre);
        (nome, extras, pedido.trim().trim_start_matches('@').trim())
    };
    crate::osv::validar_nome(ecossistema, nome).map_err(|_| nao_e_do_registro())?;
    Ok(Pacote {
        ecossistema,
        nome: nome.to_string(),
        pedido: (!pedido.is_empty()).then(|| pedido.to_string()),
        extras: extras.to_string(),
        indice,
        prefixo,
        opcao: None,
    })
}

/// O que a pessoa escreveu depois do nome do pacote.
#[derive(Debug, PartialEq, Eq)]
enum Pedido<'a> {
    Exata(&'a str),
    /// Sem versão, ou uma etiqueta (`latest`, `next`): o registro decide.
    Movel(Option<&'a str>),
    /// `^1.0`, `>=2`: não dá para saber qual versão o lançador vai escolher.
    Faixa,
}

impl Pacote {
    fn versao_pedida(&self) -> Pedido<'_> {
        let Some(p) = self.pedido.as_deref() else {
            return Pedido::Movel(None);
        };
        let exata = if self.ecossistema == NPM {
            Some(p).filter(|v| zylos_assimilator::entrada::versao_exata_npm(v))
        } else {
            p.strip_prefix("==")
                .map(|v| v.trim_start_matches('=').trim())
                .or_else(|| p.starts_with(|c: char| c.is_ascii_digit()).then_some(p))
                .filter(|v| !v.contains('*'))
        };
        let etiqueta = p.starts_with(|c: char| c.is_ascii_alphabetic())
            && p != "x"
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        match exata {
            Some(v) => Pedido::Exata(v),
            None if etiqueta => Pedido::Movel(Some(p)),
            None => Pedido::Faixa,
        }
    }

    /// `npm:nome@pedido`: trocar o pedido no mcp.toml pede uma versão aceita nova.
    fn chave(&self) -> String {
        match &self.pedido {
            Some(p) => format!("{}:{}@{p}", self.ecossistema, self.nome),
            None => format!("{}:{}", self.ecossistema, self.nome),
        }
    }

    fn fixar(&self, versao: &str, args: &mut Vec<String>) {
        let Pacote { nome, extras, .. } = self;
        let com_versao = match self.ecossistema {
            NPM => format!("{}{nome}@{versao}", self.prefixo),
            _ => format!("{}{nome}{extras}=={versao}", self.prefixo),
        };
        // `uvx pacote` não aceita `==` em toda versão do uv; `--from pacote==1.0 pacote` sim.
        let novos = match self.opcao {
            Some(op) => vec![op.to_string(), com_versao, nome.clone()],
            None => vec![com_versao],
        };
        args.splice(self.indice..=self.indice, novos);
    }
}

type Versoes = BTreeMap<String, String>;

/// `<casa>/mcp-pacotes.json`: servidor, pacote e versão aceita.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Aceitas {
    versao: u32,
    servidores: BTreeMap<String, Versoes>,
}

fn caminho(casa: &Path) -> PathBuf {
    casa.join("mcp-pacotes.json")
}

fn ler(casa: &Path) -> Result<Aceitas, String> {
    let caminho = caminho(casa);
    match std::fs::read_to_string(&caminho) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| {
            format!(
                "{} está ilegível ({e}); conserte ou apague para aceitar as versões de novo",
                caminho.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Aceitas::default()),
        Err(e) => Err(format!("não li {}: {e}", caminho.display())),
    }
}

/// Junta `novas` às versões aceitas do servidor.
fn gravar(casa: &Path, servidor: &str, novas: Versoes) -> Result<(), String> {
    static VEZ: Mutex<()> = Mutex::new(());
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let mut a = ler(casa)?;
    a.versao = 1;
    a.servidores
        .entry(servidor.to_string())
        .or_default()
        .extend(novas);
    let caminho = caminho(casa);
    let temporario = caminho.with_extension(format!("{}.tmp", std::process::id()));
    let texto = serde_json::to_string_pretty(&a).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(casa)
        .and_then(|_| std::fs::write(&temporario, texto))
        .and_then(|_| std::fs::rename(&temporario, &caminho))
        .map_err(|e| format!("não gravei {}: {e}", caminho.display()))
}

async fn aceitas_do(casa: &Path, servidor: &str) -> Result<Versoes, String> {
    let (casa, servidor) = (casa.to_path_buf(), servidor.to_string());
    em_thread(move || Ok(ler(&casa)?.servidores.remove(&servidor).unwrap_or_default())).await
}

async fn aceitar_versoes(casa: &Path, servidor: &str, novas: Versoes) -> Result<(), String> {
    let (casa, servidor) = (casa.to_path_buf(), servidor.to_string());
    em_thread(move || gravar(&casa, &servidor, novas)).await
}

async fn em_thread<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

/// Confere os pacotes e devolve os argumentos com a versão fixada. `Err` = o servidor não sobe, e
/// o texto é para a pessoa.
pub async fn preparar(
    servidor: &str,
    comando: &str,
    args: &[String],
    casa: &Path,
    osv: &Osv,
) -> Result<Vec<String>, String> {
    // Sem resposta: recusa quando a pessoa exige a conferência, senão avisa e segue.
    let sem_conferir = |motivo: String| {
        if osv.exigir() {
            return Err(format!(
                "servidor MCP {servidor} recusado: {motivo} (ZYLOS_OSV_EXIGIR está ligado)"
            ));
        }
        tracing::warn!(servidor, motivo, "pacote do servidor MCP sem conferência");
        Ok(())
    };
    let mut args = args.to_vec();
    let pacotes = match identificar(comando, &args) {
        Lancador::Nenhum => return Ok(args),
        Lancador::ForaDoRegistro(motivo) => return sem_conferir(motivo).map(|_| args),
        Lancador::Pacotes(p) => p,
    };
    let aceitas = aceitas_do(casa, servidor).await?;
    let mut novas = Versoes::new();
    // De trás para frente: fixar pode acrescentar argumentos.
    for p in pacotes.iter().rev() {
        let (versao, descoberta) = match (p.versao_pedida(), aceitas.get(&p.chave())) {
            (Pedido::Exata(v), _) => (Some(v.to_string()), false),
            (Pedido::Faixa, _) => (None, false),
            (Pedido::Movel(_), Some(v)) => (Some(v.clone()), false),
            (Pedido::Movel(etiqueta), None) => {
                match osv.versao_atual(p.ecossistema, &p.nome, etiqueta).await {
                    Ok(v) => (Some(v), true),
                    Err(e) => {
                        sem_conferir(e)?;
                        (None, false)
                    }
                }
            }
        };
        let conferida = match osv.avisos(p.ecossistema, &p.nome, versao.as_deref()).await {
            Ok(ids) => {
                recusar_malicioso(p, versao.as_deref(), &ids)
                    .map_err(|e| format!("servidor MCP {servidor} recusado: {e}"))?;
                if !ids.is_empty() {
                    tracing::warn!(
                        servidor,
                        pacote = p.nome,
                        avisos = ids.len(),
                        "pacote com vulnerabilidade conhecida"
                    );
                }
                true
            }
            Err(e) => {
                sem_conferir(e)?;
                false
            }
        };
        let Some(v) = versao else { continue };
        if !matches!(p.versao_pedida(), Pedido::Exata(_)) {
            p.fixar(&v, &mut args);
        }
        if descoberta && conferida {
            novas.insert(p.chave(), v);
        }
    }
    if !novas.is_empty() {
        aceitar_versoes(casa, servidor, novas).await?;
    }
    Ok(args)
}

fn recusar_malicioso(p: &Pacote, versao: Option<&str>, ids: &[String]) -> Result<(), String> {
    let ruins = maliciosos(ids).join(", ");
    if ruins.is_empty() {
        return Ok(());
    }
    Err(match versao {
        Some(v) => format!(
            "o pacote {} {v} consta como malicioso no OSV ({ruins}); troque o pacote ou a versão \
             no mcp.toml",
            p.nome
        ),
        None => format!(
            "o pacote {} tem versão maliciosa no OSV ({ruins}); escreva uma versão exata no \
             mcp.toml",
            p.nome
        ),
    })
}

/// Um pacote do servidor, para a pessoa decidir se aceita a versão de hoje.
#[derive(Debug)]
pub struct Situacao {
    pub pacote: String,
    pub aceita: Option<String>,
    /// A que o registro entrega hoje; com versão exata no mcp.toml, ela mesma.
    pub atual: Result<String, String>,
    /// Avisos `MAL-*` da atual.
    pub maliciosos: Vec<String>,
}

pub async fn situacao(
    servidor: &str,
    comando: &str,
    args: &[String],
    casa: &Path,
    osv: &Osv,
) -> Result<Vec<Situacao>, String> {
    let Lancador::Pacotes(pacotes) = identificar(comando, args) else {
        return Ok(Vec::new());
    };
    let aceitas = aceitas_do(casa, servidor).await?;
    let mut v = Vec::new();
    for p in &pacotes {
        let pacote = p.chave();
        let (aceita, mut atual) = match p.versao_pedida() {
            Pedido::Exata(e) => (Some(e.to_string()), Ok(e.to_string())),
            Pedido::Faixa => (None, Err("faixa de versões; escreva uma exata".to_string())),
            Pedido::Movel(etiqueta) => (
                aceitas.get(&pacote).cloned(),
                osv.versao_atual(p.ecossistema, &p.nome, etiqueta).await,
            ),
        };
        let mut ruins = Vec::new();
        if let Ok(versao) = &atual {
            match osv.avisos(p.ecossistema, &p.nome, Some(versao)).await {
                Ok(ids) => ruins = maliciosos(&ids).into_iter().map(String::from).collect(),
                Err(e) => atual = Err(e),
            }
        }
        v.push(Situacao {
            pacote,
            aceita,
            atual,
            maliciosos: ruins,
        });
    }
    Ok(v)
}

/// Passa a aceitar as versões que a pessoa viu (`vistas`: pacote e versão). Recusa se o registro
/// já entrega outra ou se a versão é maliciosa.
pub async fn aceitar(
    servidor: &str,
    comando: &str,
    args: &[String],
    casa: &Path,
    osv: &Osv,
    vistas: &BTreeMap<String, String>,
) -> Result<(), String> {
    let hoje = situacao(servidor, comando, args, casa, osv).await?;
    for (pacote, vista) in vistas {
        let s = hoje
            .iter()
            .find(|s| s.pacote == *pacote)
            .ok_or_else(|| format!("o servidor {servidor} não usa {pacote}"))?;
        if s.atual.as_ref() != Ok(vista) {
            return Err(format!("{pacote} mudou desde a consulta; veja de novo"));
        }
        if !s.maliciosos.is_empty() {
            return Err(format!(
                "{pacote} {vista} consta como malicioso no OSV ({}); não aceitei",
                s.maliciosos.join(", ")
            ));
        }
    }
    aceitar_versoes(casa, servidor, vistas.clone()).await
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::extract::{Path as UrlPath, State};
    use axum::{routing::get, routing::post, Json, Router};
    use serde_json::{json, Value};
    use std::sync::Arc;

    fn args(linha: &str) -> Vec<String> {
        linha.split_whitespace().map(String::from).collect()
    }

    /// `nome@pedido` de cada pacote, ou o motivo.
    fn ler_linha(linha: &str) -> Result<Vec<String>, String> {
        let a = args(linha);
        match identificar(&a[0], &a[1..]) {
            Lancador::Nenhum => Ok(vec![]),
            Lancador::Pacotes(v) => Ok(v.iter().map(Pacote::chave).collect()),
            Lancador::ForaDoRegistro(m) => Err(m),
        }
    }

    #[test]
    fn identifica_os_pacotes() {
        for (linha, esperado) in [
            ("npx -y a --porta 1", &["npm:a"][..]),
            ("C:\\node\\NPX.CMD a", &["npm:a"]),
            ("cmd /d /C npx -y @e/x@1.2.3 /pasta", &["npm:@e/x@1.2.3"]),
            ("cmd /c uvx b", &["PyPI:b"]),
            ("env A=1 B=2 npx a", &["npm:a"]),
            ("npx --package=a -p b cmd", &["npm:a", "npm:b"]),
            ("npx -- a@next", &["npm:a@next"]),
            ("npm exec --yes a", &["npm:a"]),
            ("pnpm dlx a", &["npm:a"]),
            ("uvx --python 3.12 b[cli]@latest -v", &["PyPI:b@latest"]),
            (
                "uvx --from b==1.0 --with c cmd",
                &["PyPI:b@==1.0", "PyPI:c"],
            ),
            ("uv tool run --with c b", &["PyPI:c", "PyPI:b"]),
            ("pipx run --spec=b cmd", &["PyPI:b"]),
            ("python server.py", &[]),
            ("npm run start", &[]),
            ("bash servidor.sh", &[]),
        ] {
            assert_eq!(ler_linha(linha).unwrap(), esperado, "{linha}");
        }
        for linha in [
            "npx github:dono/repo",
            "npx dono/repo",
            "npx ./local",
            "npx --registry https://x.invalid a",
            "npx --registry=https://x.invalid a",
            "npx --opcao-nova valor a",
            "npx -y",
            "npm --prefix x exec a",
            "uvx --from git+https://x.invalid/b b",
            "uvx --index-url https://x.invalid b",
            "uvx --with c",
            "sh -c npx a",
            "env -i npx a",
            "env -u X uvx b",
        ] {
            assert!(ler_linha(linha).is_err(), "{linha}");
        }
        let texto = ["/c".to_string(), "npx -y a".to_string()];
        assert!(matches!(
            identificar("cmd", &texto),
            Lancador::ForaDoRegistro(_)
        ));
    }

    #[test]
    fn separa_versao_exata_de_etiqueta_e_faixa() {
        for (linha, esperado) in [
            ("npx a@1.2.3", Pedido::Exata("1.2.3")),
            ("npx a@next", Pedido::Movel(Some("next"))),
            ("npx a", Pedido::Movel(None)),
            ("npx a@^1.0.0", Pedido::Faixa),
            ("npx a@1", Pedido::Faixa),
            ("npx a@x", Pedido::Faixa),
            ("uvx a@1.2", Pedido::Exata("1.2")),
            ("uvx --from a==1.2 a", Pedido::Exata("1.2")),
            ("uvx --from a==1.* a", Pedido::Faixa),
            ("uvx --from a>=1 a", Pedido::Faixa),
        ] {
            let a = args(linha);
            let Lancador::Pacotes(v) = identificar(&a[0], &a[1..]) else {
                panic!("{linha}");
            };
            assert_eq!(v[0].versao_pedida(), esperado, "{linha}");
        }
    }

    /// Registro e OSV falsos: a versão "atual" muda por fora, e `9.9.9` é maliciosa.
    async fn servidor(atual: Arc<Mutex<&'static str>>, exigir: bool) -> Osv {
        let app = Router::new()
            .route(
                "/v1/query",
                post(|Json(c): Json<Value>| async move {
                    match c["version"].as_str() {
                        Some("9.9.9") => Json(json!({"vulns": [{"id": "MAL-1"}]})),
                        _ => Json(json!({})),
                    }
                }),
            )
            .route(
                "/:nome/:etiqueta",
                get(|State(v): State<Arc<Mutex<&'static str>>>| async move {
                    Json(json!({"version": *v.lock().unwrap()}))
                }),
            )
            .route(
                "/pypi/:nome/json",
                get(
                    |State(v): State<Arc<Mutex<&'static str>>>, _: UrlPath<String>| async move {
                        Json(json!({"info": {"version": *v.lock().unwrap()}}))
                    },
                ),
            )
            .with_state(atual);
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        Osv::com_bases(&base, &base, &base, exigir).unwrap()
    }

    #[tokio::test]
    async fn fixa_na_primeira_vez_e_so_muda_com_aceite() {
        let casa = tempfile::tempdir().unwrap();
        let casa = casa.path();
        let atual = Arc::new(Mutex::new("1.0.0"));
        let osv = servidor(atual.clone(), false).await;
        let a = args("-y a --porta 1");
        let fixo = args("-y a@1.0.0 --porta 1");
        assert_eq!(preparar("s", "npx", &a, casa, &osv).await.unwrap(), fixo);
        *atual.lock().unwrap() = "2.0.0";
        assert_eq!(preparar("s", "npx", &a, casa, &osv).await.unwrap(), fixo);

        let s = situacao("s", "npx", &a, casa, &osv).await.unwrap();
        assert_eq!(s[0].aceita.as_deref(), Some("1.0.0"));
        let vistas = |v: &str| Versoes::from([(s[0].pacote.clone(), v.to_string())]);
        let velha = aceitar("s", "npx", &a, casa, &osv, &vistas("1.5.0")).await;
        assert!(velha.is_err(), "o registro já entrega outra");
        aceitar("s", "npx", &a, casa, &osv, &vistas("2.0.0"))
            .await
            .unwrap();
        assert_eq!(
            preparar("s", "npx", &a, casa, &osv).await.unwrap()[1],
            "a@2.0.0"
        );

        *atual.lock().unwrap() = "9.9.9";
        let e = aceitar("s", "npx", &a, casa, &osv, &vistas("9.9.9")).await;
        assert!(e.unwrap_err().contains("malicioso"));
        let e = preparar("outro", "npx", &a, casa, &osv).await.unwrap_err();
        assert!(e.contains("outro recusado") && e.contains("MAL-1"), "{e}");
    }

    #[tokio::test]
    async fn fixa_no_formato_de_cada_lancador() {
        let casa = tempfile::tempdir().unwrap();
        let osv = servidor(Arc::new(Mutex::new("1.0")), false).await;
        for (antes, depois) in [
            ("uvx b[cli] -v", "--from b[cli]==1.0 b -v"),
            ("uvx --from=b --with c d", "--from=b==1.0 --with c==1.0 d"),
            ("pipx run b", "run --spec b==1.0 b"),
            ("uvx b@0.9", "b@0.9"),
            ("uvx --from b>=1 b", "--from b>=1 b"),
        ] {
            let a = args(antes);
            let r = preparar("s", &a[0], &a[1..], casa.path(), &osv).await;
            assert_eq!(r.unwrap(), args(depois), "{antes}");
        }
    }

    #[tokio::test]
    async fn osv_fora_do_ar_segue_sem_gravar_e_exigir_recusa() {
        let casa = tempfile::tempdir().unwrap();
        let casa = casa.path();
        let fora = "http://127.0.0.1:1";
        let a = args("-y a");
        let osv = Osv::com_bases(fora, fora, fora, false).unwrap();
        assert_eq!(preparar("s", "npx", &a, casa, &osv).await.unwrap(), a);
        assert!(!caminho(casa).exists());
        let osv = Osv::com_bases(fora, fora, fora, true).unwrap();
        assert!(preparar("s", "npx", &a, casa, &osv).await.is_err());
        let git = args("github:dono/repo");
        assert!(preparar("s", "npx", &git, casa, &osv).await.is_err());

        std::fs::write(caminho(casa), "{ruim").unwrap();
        let osv = servidor(Arc::new(Mutex::new("1.0.0")), false).await;
        let e = preparar("s", "npx", &a, casa, &osv).await.unwrap_err();
        assert!(e.contains("ilegível"), "{e}");
    }
}
