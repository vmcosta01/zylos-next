//! Prévia do app com conferência automática (F37.22).
//!
//! `previa.abrir` sobe o servidor de desenvolvimento do app (vite, next, trunk...) em segundo
//! plano (F37.14), acha a URL local na saída e espera a página responder. Daí em diante,
//! cada edição de arquivo da execução confere a página sozinha e, se ela quebrou (status
//! ruim, tela de erro do servidor de dev, sem conexão), o agente recebe o motivo junto com
//! a resposta da edição. `previa.conferir` confere sob pedido (também outra rota) e
//! `previa.fechar` para o servidor. Só endereços locais: a prévia nunca busca fora.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::Digest;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

/// Sinais de tela de erro dos servidores de desenvolvimento mais comuns.
const SINAIS_DE_ERRO: &[&str] = &[
    "[plugin:vite",
    "Failed to compile",
    "Unhandled Runtime Error",
    "Internal Server Error",
    "error-overlay",
];

/// Resultado de uma conferência da página.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Conferencia {
    pub quando: DateTime<Utc>,
    pub status: Option<u16>,
    pub erros: Vec<String>,
    pub ok: bool,
}

/// Uma prévia aberta. Fica ligada à pasta de trabalho (e ao tenant), não só à execução que
/// a abriu: a próxima mensagem do chat, que é outra execução na mesma pasta, continua vendo
/// a mesma prévia, e o servidor de dev não para quando a execução acaba (só com
/// `previa.fechar`, o botão do cockpit ou o limite de 4 h).
#[derive(Debug, Clone, Serialize)]
pub struct Previa {
    /// Identifica a prévia nas rotas do gateway.
    pub chave: String,
    #[serde(skip)]
    pub tenant: Option<String>,
    /// A execução que abriu (o processo de fundo é dela).
    pub execucao: String,
    /// Só o nome da pasta, para mostrar.
    pub pasta: Option<String>,
    pub url: String,
    pub processo: Option<String>,
    pub ultima: Option<Conferencia>,
    /// O que para o servidor quando ele roda dentro do próprio zylos (sem `processo`).
    #[serde(skip)]
    pub parar: Option<CancellationToken>,
}

static REGISTRO: LazyLock<Mutex<HashMap<String, Previa>>> = LazyLock::new(Default::default);

fn registro() -> std::sync::MutexGuard<'static, HashMap<String, Previa>> {
    REGISTRO.lock().unwrap_or_else(|e| e.into_inner())
}

/// A chave da prévia de quem chama: tenant + pasta de trabalho (ou a execução, sem pasta).
pub fn chave(ctx: &Contexto) -> String {
    let lugar = match &ctx.pasta_trabalho {
        Some(p) => std::fs::canonicalize(p)
            .unwrap_or_else(|_| p.clone())
            .to_string_lossy()
            .into_owned(),
        None => format!("execucao:{}", ctx.id_execucao),
    };
    let base = format!("{}\u{1f}{lugar}", ctx.tenant.as_deref().unwrap_or(""));
    // A chave sai nas rotas: um resumo, para não mostrar o caminho.
    let h = sha2::Sha256::digest(base.as_bytes());
    h.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// O servidor da prévia ainda roda?
fn viva(p: &Previa) -> bool {
    match p.processo.as_deref() {
        Some(id) => crate::fundo::achar(&p.execucao, id).is_some_and(|x| x.rodando()),
        None => p.parar.as_ref().is_none_or(|t| !t.is_cancelled()),
    }
}

/// A prévia de quem chama, se houver e estiver viva (morta, é esquecida).
pub fn de(ctx: &Contexto) -> Option<Previa> {
    pela_chave(&chave(ctx))
}

/// A prévia pela chave, se viva.
pub fn pela_chave(k: &str) -> Option<Previa> {
    let p = registro().get(k).cloned()?;
    if viva(&p) {
        Some(p)
    } else {
        registro().remove(k);
        None
    }
}

/// As prévias vivas de um tenant (`None` = local), para o cockpit.
pub fn do_tenant(tenant: Option<&str>) -> Vec<Previa> {
    let mut reg = registro();
    reg.retain(|_, p| viva(p));
    reg.values()
        .filter(|p| p.tenant.as_deref() == tenant)
        .cloned()
        .collect()
}

/// O processo `id` da execução é o servidor de uma prévia? (O fim da execução não o para.)
pub fn eh_processo_de_previa(execucao: &str, id: &str) -> bool {
    registro()
        .values()
        .any(|p| p.execucao == execucao && p.processo.as_deref() == Some(id))
}

/// Para o servidor da prévia e a esquece. `false` se não havia.
pub fn fechar(k: &str) -> bool {
    let Some(p) = registro().remove(k) else {
        return false;
    };
    if let Some(proc) = p
        .processo
        .as_deref()
        .and_then(|id| crate::fundo::achar(&p.execucao, id))
    {
        proc.parar();
    }
    if let Some(t) = &p.parar {
        t.cancel();
    }
    true
}

/// Registra a prévia de um servidor que já roda dentro do zylos (o clone de um site), que
/// `parar` fecha. A nova toma o lugar de outra igual a ela, que é fechada. Se a pasta já tem
/// a prévia de um servidor de desenvolvimento, não mexe nela e devolve `false`.
pub fn registrar_servidor(
    ctx: &Contexto,
    pasta: &str,
    url: &str,
    conferencia: Conferencia,
    parar: CancellationToken,
) -> bool {
    let k = chave(ctx);
    if pela_chave(&k).is_some_and(|p| p.processo.is_some()) {
        return false;
    }
    let nova = Previa {
        chave: k.clone(),
        tenant: ctx.tenant.clone(),
        execucao: ctx.id_execucao.clone(),
        pasta: Some(pasta.to_string()),
        url: url.to_string(),
        processo: None,
        ultima: Some(conferencia),
        parar: Some(parar),
    };
    let antiga = registro().insert(k, nova);
    if let Some(t) = antiga.and_then(|p| p.parar) {
        t.cancel();
    }
    true
}

/// Confere a prévia agora (para o cockpit) e guarda o resultado.
pub async fn conferir_agora(k: &str) -> Option<Conferencia> {
    let p = pela_chave(k)?;
    let c = conferir_http(&p.url).await;
    guardar_conferencia(k, &c);
    Some(c)
}

fn guardar_conferencia(k: &str, c: &Conferencia) {
    if let Some(p) = registro().get_mut(k) {
        p.ultima = Some(c.clone());
    }
}

fn nome_ok(f: &str) -> bool {
    !f.is_empty()
        && f.len() <= 100
        && !f.starts_with('-')
        && f.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '.' | '-'))
}

/// O comando do servidor de desenvolvimento desta pasta.
pub fn comando_dev(pasta: &Path, script: Option<&str>) -> Option<(String, Vec<String>)> {
    let tem = |f: &str| pasta.join(f).exists();
    if tem("package.json") {
        let scripts = std::fs::read_to_string(pasta.join("package.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| v["scripts"].clone())
            .unwrap_or(Value::Null);
        let escolhido = match script {
            Some(s) if nome_ok(s) && scripts.get(s).is_some() => s.to_string(),
            Some(_) => return None,
            None if scripts.get("dev").is_some() => "dev".into(),
            None if scripts.get("start").is_some() => "start".into(),
            None => return None,
        };
        return Some((
            crate::programador::NPM.into(),
            vec!["run".into(), escolhido],
        ));
    }
    if script.is_none() && tem("Cargo.toml") && (tem("Trunk.toml") || tem("index.html")) {
        return Some(("trunk".into(), vec!["serve".into()]));
    }
    None
}

fn sem_ansi(t: &str) -> String {
    static RE: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").expect("regex válida"));
    RE.replace_all(t, "").into_owned()
}

fn eh_local(u: &url::Url) -> bool {
    matches!(u.scheme(), "http" | "https")
        && matches!(
            u.host(),
            Some(url::Host::Domain("localhost"))
                | Some(url::Host::Ipv4(std::net::Ipv4Addr::LOCALHOST))
                | Some(url::Host::Ipv6(std::net::Ipv6Addr::LOCALHOST))
        )
}

fn url_local(s: &str) -> Option<url::Url> {
    url::Url::parse(s).ok().filter(eh_local)
}

/// A primeira URL local numa linha de log (`➜  Local:   http://localhost:5173/`).
pub fn url_na_saida(linha: &str) -> Option<String> {
    static RE: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"https?://[^\s'\x22<>]+").expect("regex válida"));
    let limpa = sem_ansi(linha);
    RE.find_iter(&limpa)
        .map(|m| m.as_str().trim_end_matches(['.', ',', ')']))
        .find_map(|s| url_local(s).map(|_| s.to_string()))
}

fn trecho(corpo: &str, pos: usize, len: usize) -> String {
    let ini = corpo[..pos]
        .char_indices()
        .rev()
        .nth(50)
        .map_or(0, |(i, _)| i);
    let fim_desejado = (pos + len + 250).min(corpo.len());
    let fim = (fim_desejado..=corpo.len())
        .find(|i| corpo.is_char_boundary(*i))
        .unwrap_or(corpo.len());
    corpo[ini..fim]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Quanto do corpo da página ler para procurar a tela de erro.
const TETO_CORPO: usize = 2 * 1024 * 1024;

/// Confere a página: responde, com status bom, sem tela de erro do servidor de dev.
pub async fn conferir_http(url: &str) -> Conferencia {
    let mut c = Conferencia {
        quando: Utc::now(),
        status: None,
        erros: Vec::new(),
        ok: false,
    };
    if url_local(url).is_none() {
        c.erros.push(format!("{url} não é um endereço local"));
        return c;
    }
    let cliente = match reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::custom(|a| {
            // Redirecionar para fora do computador não vale.
            if eh_local(a.url()) && a.previous().len() < 5 {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()
    {
        Ok(cl) => cl,
        Err(e) => {
            c.erros.push(e.to_string());
            return c;
        }
    };
    match cliente.get(url).send().await {
        Err(e) => c.erros.push(format!("sem resposta de {url}: {e}")),
        Ok(r) => {
            let status = r.status().as_u16();
            c.status = Some(status);
            let mut r = r;
            let mut bytes = Vec::new();
            while let Ok(Some(pedaco)) = r.chunk().await {
                bytes.extend_from_slice(&pedaco);
                if bytes.len() >= TETO_CORPO {
                    bytes.truncate(TETO_CORPO);
                    break;
                }
            }
            let corpo = String::from_utf8_lossy(&bytes);
            let corpo = corpo.as_ref();
            for s in SINAIS_DE_ERRO {
                if let Some(pos) = corpo.find(s) {
                    c.erros.push(format!(
                        "tela de erro do servidor de dev ({s}): {}",
                        trecho(corpo, pos, s.len())
                    ));
                }
            }
            if !(200..400).contains(&status) {
                c.erros.push(format!("a página respondeu HTTP {status}"));
            }
            c.ok = c.erros.is_empty();
        }
    }
    c
}

macro_rules! ferramenta {
    ($tipo:ident, $nome:expr, $desc:expr, $esquema:expr, $efeito:expr) => {
        pub struct $tipo {
            perfil: Perfil,
        }
        impl Default for $tipo {
            fn default() -> Self {
                $tipo {
                    perfil: Perfil::novo($nome, $desc, $esquema, $efeito),
                }
            }
        }
    };
}

fn resumo(c: &Conferencia) -> String {
    if c.ok {
        format!("a página respondeu bem (HTTP {})", c.status.unwrap_or(0))
    } else {
        format!("a página tem problema:\n- {}", c.erros.join("\n- "))
    }
}

ferramenta!(
    Abrir,
    "previa.abrir",
    "Sobe o servidor de desenvolvimento do app (npm run dev/start ou trunk serve, descoberto \
     pelos arquivos) em segundo plano, acha a URL local e confere a página. Depois disso, \
     cada edição de arquivo confere a página sozinha e avisa se ela quebrou.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta do app. Padrão: raiz."},
            "script": {"type": "string", "description": "Script do package.json (padrão: dev, senão start)."},
            "url": {"type": "string", "description": "URL local da página, se o servidor não a escreve na saída."},
            "espera_s": {"type": "integer", "minimum": 5, "maximum": 300, "description": "Quanto esperar o servidor subir. Padrão 90."}
        },
        "additionalProperties": false
    }),
    Efeito::EscritaExterna
);

#[async_trait]
impl Ferramenta for Abrir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let exec = ctx.id_execucao.clone();
        let k = chave(ctx);
        if let Some(p) = pela_chave(&k) {
            return Ok(Saida::texto(format!(
                "A prévia desta pasta já está aberta em {} (use previa.conferir, ou \
                 previa.fechar para subir de novo).",
                p.url
            ))
            .com_dados(json!({"url": p.url, "processo": p.processo, "conferencia": p.ultima})));
        }
        let url_dada = match a.get("url").and_then(Value::as_str) {
            Some(u) => Some(url_local(u).map(|_| u.to_string()).ok_or_else(|| {
                ErroFerramenta::ArgumentosInvalidos(
                    "url deve ser local (localhost, 127.0.0.1 ou [::1])".into(),
                )
            })?),
            None => None,
        };
        let (_, pasta) = crate::programador::pasta_arg(&a, ctx)?;
        let script = a.get("script").and_then(Value::as_str);
        let Some((programa, args)) = comando_dev(&pasta, script) else {
            return Err(ErroFerramenta::falhou(
                "não achei como subir o servidor de dev aqui (package.json com script dev ou \
                 start, ou Cargo.toml com Trunk.toml/index.html)",
            ));
        };
        let espera = Duration::from_secs(
            a.get("espera_s")
                .and_then(Value::as_u64)
                .unwrap_or(90)
                .clamp(5, 300),
        );
        let mut c = Command::new(&programa);
        crate::ambiente_de_projeto(&mut c);
        c.current_dir(&pasta).args(&args);
        let comando = format!("{programa} {}", args.join(" "));
        let p = crate::fundo::iniciar(c, comando.clone(), ctx, Duration::from_secs(4 * 3600))?;
        let inicio = std::time::Instant::now();
        let mut url = url_dada;
        // Acha a URL na saída e espera a página responder alguma coisa.
        let pronto = loop {
            if ctx.cancelar.is_cancelled() {
                p.parar();
                return Err(ErroFerramenta::falhou("execução cancelada"));
            }
            if !p.rodando() {
                let fim: Vec<String> = p
                    .saida()
                    .lines()
                    .rev()
                    .take(20)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                return Err(ErroFerramenta::falhou(format!(
                    "o servidor de dev ({comando}) parou antes de abrir:\n{}",
                    fim.join("\n")
                )));
            }
            if url.is_none() {
                url = p.saida().lines().find_map(url_na_saida);
            }
            if let Some(u) = &url {
                let c = conferir_http(u).await;
                if c.status.is_some() {
                    break Some((u.clone(), c));
                }
            }
            if inicio.elapsed() >= espera {
                break None;
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        };
        let Some((url, conf)) = pronto else {
            p.parar();
            return Err(ErroFerramenta::falhou(format!(
                "o servidor de dev ({comando}) não respondeu em {} s{}",
                espera.as_secs(),
                if url.is_none() {
                    "; não achei a URL na saída: passe `url`"
                } else {
                    ""
                }
            )));
        };
        {
            let mut reg = registro();
            if let Some(outra) = reg.get(&k).cloned() {
                // Outra chamada abriu a prévia desta pasta enquanto esta subia: fica a
                // primeira, e esta segue com ela.
                drop(reg);
                p.parar();
                return Ok(Saida::texto(format!(
                    "A prévia desta pasta já foi aberta em {} por outra chamada; sigo com ela.",
                    outra.url
                ))
                .com_dados(json!({"url": outra.url, "processo": outra.processo})));
            }
            reg.insert(
                k.clone(),
                Previa {
                    chave: k.clone(),
                    tenant: ctx.tenant.clone(),
                    execucao: exec,
                    pasta: pasta.file_name().map(|n| n.to_string_lossy().into_owned()),
                    url: url.clone(),
                    processo: Some(p.id.clone()),
                    ultima: Some(conf.clone()),
                    parar: None,
                },
            );
        }
        Ok(Saida::texto(format!(
            "Prévia aberta em {url} (processo {id}, {comando}): {}. Daqui em diante, cada edição \
             confere a página sozinha.",
            resumo(&conf),
            id = p.id
        ))
        .com_dados(json!({"url": url, "processo": p.id, "conferencia": conf})))
    }
}

ferramenta!(
    Conferir,
    "previa.conferir",
    "Confere a prévia do app agora (ou outra rota dela, como \"/login\").",
    json!({
        "type": "object",
        "properties": {
            "rota": {"type": "string", "description": "Rota da página, começando com /. Padrão: a raiz da prévia."}
        },
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Conferir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let k = chave(ctx);
        let Some(p) = pela_chave(&k) else {
            return Err(ErroFerramenta::falhou(
                "não há prévia aberta nesta pasta; use previa.abrir",
            ));
        };
        let url = match a.get("rota").and_then(Value::as_str) {
            None | Some("") => p.url.clone(),
            Some(r) if r.starts_with('/') && !r.starts_with("//") => {
                format!("{}{r}", p.url.trim_end_matches('/'))
            }
            Some(_) => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "rota deve começar com / (ex. /login)".into(),
                ))
            }
        };
        let c = conferir_http(&url).await;
        guardar_conferencia(&k, &c);
        Ok(Saida::texto(format!("{url}: {}", resumo(&c))).com_dados(json!({"conferencia": c})))
    }
}

ferramenta!(
    Fechar,
    "previa.fechar",
    "Para o servidor de desenvolvimento da prévia e para de conferir depois das edições.",
    json!({"type": "object", "properties": {}, "additionalProperties": false}),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Fechar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let k = chave(ctx);
        let Some(p) = pela_chave(&k) else {
            return Ok(Saida::texto("Não havia prévia aberta."));
        };
        fechar(&k);
        Ok(Saida::texto(format!("Prévia de {} fechada.", p.url)))
    }
}

/// Depois de uma edição: se a pasta tem prévia, confere a página e, se quebrou, junta o
/// motivo à resposta da edição. `ZYLOS_PREVIA_APOS_EDITAR=desligado` desliga.
pub async fn anexar_nota(mut saida: Saida, ctx: &Contexto) -> Saida {
    let k = chave(ctx);
    // Sem prévia, ou o servidor de dev parou (fundo.parar, limite de tempo, caiu): nada.
    let Some(p) = pela_chave(&k) else {
        return saida;
    };
    let desligado = std::env::var("ZYLOS_PREVIA_APOS_EDITAR").is_ok_and(|v| {
        matches!(
            v.to_ascii_lowercase().as_str(),
            "desligado" | "0" | "nao" | "não" | "off"
        )
    });
    if desligado {
        return saida;
    }
    // O servidor de dev recarrega depois de ver o arquivo mudar.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let c = conferir_http(&p.url).await;
    guardar_conferencia(&k, &c);
    if !c.ok {
        let erros: Vec<String> = c.erros.iter().take(5).map(|e| format!("- {e}")).collect();
        saida.partes.push(Parte::texto(format!(
            "A prévia do app ({}) quebrou depois desta mudança:\n{}",
            p.url,
            erros.join("\n")
        )));
    }
    saida
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Abrir::default()),
        Arc::new(Conferir::default()),
        Arc::new(Fechar::default()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pasta(arquivos: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (n, t) in arquivos {
            std::fs::write(d.path().join(n), t).unwrap();
        }
        d
    }

    #[test]
    fn comando_do_servidor_de_dev() {
        let d = pasta(&[(
            "package.json",
            r#"{"scripts": {"dev": "vite", "start": "x"}}"#,
        )]);
        assert_eq!(
            comando_dev(d.path(), None),
            Some((
                crate::programador::NPM.into(),
                vec!["run".into(), "dev".into()]
            ))
        );
        assert_eq!(
            comando_dev(d.path(), Some("start")).unwrap().1,
            vec!["run", "start"]
        );
        assert_eq!(comando_dev(d.path(), Some("-x")), None);
        assert_eq!(comando_dev(d.path(), Some("nao_existe")), None);
        let d = pasta(&[("package.json", r#"{"scripts": {"start": "node s.js"}}"#)]);
        assert_eq!(comando_dev(d.path(), None).unwrap().1, vec!["run", "start"]);
        let d = pasta(&[("Cargo.toml", "[package]"), ("index.html", "<html>")]);
        assert_eq!(
            comando_dev(d.path(), None),
            Some(("trunk".into(), vec!["serve".into()]))
        );
        assert_eq!(comando_dev(pasta(&[]).path(), None), None);
    }

    #[test]
    fn url_local_na_saida() {
        assert_eq!(
            url_na_saida("\x1b[32m➜\x1b[39m  \x1b[1mLocal\x1b[22m:   \x1b[36mhttp://localhost:\x1b[1m5173\x1b[22m/\x1b[39m").as_deref(),
            Some("http://localhost:5173/")
        );
        assert_eq!(
            url_na_saida("Server at http://127.0.0.1:3000.").as_deref(),
            Some("http://127.0.0.1:3000")
        );
        assert_eq!(
            url_na_saida("rede http://192.168.0.2:5173/ e http://[::1]:8080/").as_deref(),
            Some("http://[::1]:8080/")
        );
        assert_eq!(url_na_saida("veja https://exemplo.com:3000/"), None);
        assert_eq!(url_na_saida("http://localhost.exemplo.com/"), None);
    }

    async fn servidor(corpo: &'static str, status: u16) -> String {
        let app = axum::Router::new().route(
            "/",
            axum::routing::get(move || async move {
                (axum::http::StatusCode::from_u16(status).unwrap(), corpo)
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        url
    }

    #[tokio::test]
    async fn confere_a_pagina() {
        let boa = conferir_http(&servidor("<div id=app></div>", 200).await).await;
        assert!(boa.ok, "{boa:?}");
        assert_eq!(boa.status, Some(200));
        let vite = conferir_http(
            &servidor("<x>[plugin:vite:react] Unexpected token (3:4)</x>", 200).await,
        )
        .await;
        assert!(!vite.ok);
        assert!(vite.erros[0].contains("Unexpected token"), "{vite:?}");
        let quinhentos = conferir_http(&servidor("falhou", 500).await).await;
        assert!(!quinhentos.ok);
        assert!(quinhentos.erros.iter().any(|e| e.contains("500")));
        let fora = conferir_http("http://exemplo.com/").await;
        assert!(!fora.ok && fora.erros[0].contains("não é um endereço local"));
        let morto = conferir_http("http://127.0.0.1:9/").await;
        assert!(!morto.ok && morto.status.is_none());
    }

    #[tokio::test]
    async fn nota_so_com_previa_e_so_se_quebrou() {
        let pasta = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            id_execucao: "previa-teste-nota".into(),
            pasta_trabalho: Some(pasta.path().to_path_buf()),
            ..Default::default()
        };
        let s = anexar_nota(Saida::texto("ok"), &ctx).await;
        assert_eq!(s.partes.len(), 1);
        let k = chave(&ctx);
        let url = servidor("[plugin:vite] erro", 200).await;
        registro().insert(
            k.clone(),
            Previa {
                chave: k.clone(),
                tenant: None,
                execucao: ctx.id_execucao.clone(),
                pasta: None,
                url,
                processo: None,
                ultima: None,
                parar: None,
            },
        );
        // A próxima mensagem do chat é outra execução na mesma pasta: vê a mesma prévia.
        let outra = Contexto {
            id_execucao: "previa-teste-nota-2".into(),
            pasta_trabalho: Some(pasta.path().to_path_buf()),
            ..Default::default()
        };
        let s = anexar_nota(Saida::texto("ok"), &outra).await;
        assert_eq!(s.partes.len(), 2);
        assert!(pela_chave(&k).unwrap().ultima.is_some());
        // Outro tenant na mesma pasta não vê.
        let alheio = Contexto {
            tenant: Some("outro".into()),
            ..outra.clone()
        };
        assert!(de(&alheio).is_none());
        assert!(do_tenant(Some("outro")).is_empty());
        assert!(do_tenant(None).iter().any(|p| p.chave == k));
        assert!(fechar(&k));
        assert!(de(&ctx).is_none());
    }

    #[test]
    fn servidor_do_proprio_zylos_troca_e_fecha() {
        let ctx = Contexto {
            id_execucao: "previa-teste-servidor".into(),
            ..Default::default()
        };
        let conferencia = Conferencia {
            quando: Utc::now(),
            status: Some(200),
            erros: Vec::new(),
            ok: true,
        };
        let (um, dois) = (CancellationToken::new(), CancellationToken::new());
        let registrar = |url: &str, t: &CancellationToken| {
            registrar_servidor(&ctx, "clone/x", url, conferencia.clone(), t.clone())
        };
        assert!(registrar("http://127.0.0.1:1/", &um));
        assert!(registrar("http://127.0.0.1:2/", &dois));
        assert!(um.is_cancelled() && !dois.is_cancelled());
        assert_eq!(de(&ctx).unwrap().url, "http://127.0.0.1:2/");
        // O servidor parou sozinho (limite de tempo): a prévia some da lista.
        dois.cancel();
        assert!(de(&ctx).is_none());
        let tres = CancellationToken::new();
        assert!(registrar("http://127.0.0.1:3/", &tres));
        assert!(fechar(&chave(&ctx)));
        assert!(tres.is_cancelled() && de(&ctx).is_none());
    }

    #[test]
    fn chave_nao_mostra_o_caminho() {
        let ctx = Contexto {
            pasta_trabalho: Some("/home/alguem/projeto".into()),
            ..Default::default()
        };
        let k = chave(&ctx);
        assert_eq!(k.len(), 24);
        assert!(!k.contains("alguem"));
    }
}
