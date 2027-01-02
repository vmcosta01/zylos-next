//! `loja.*` (93.4): publicar um jogo no itch.io e na Steam pelos programas oficiais das lojas.
//!
//! O sim vale para uma versão: ele traz o resumo dos arquivos, e o que sobe é uma cópia que
//! bate com esse resumo.

use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::process::Command;

use crate::conta::chave;
use crate::{
    arquivos, video, Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida,
};

const MAX_ARQUIVOS: usize = 20_000;
const MAX_BYTES: u64 = 10 * 1024 * 1024 * 1024;

pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    let pasta = json!({ "type": "string", "minLength": 1, "description": "a pasta do jogo pronto, dentro da pasta de trabalho" });
    vec![
        Arc::new(Conferir {
            perfil: Perfil::novo(
                "loja.conferir",
                "Confere a pasta de um jogo antes de publicar e devolve o resumo dos arquivos, que \
                 loja.publicar pede. Recusa atalhos, arquivos que não deviam sair, como chaves, e \
                 pasta sem jogo que abra.",
                json!({
                    "type": "object",
                    "properties": { "pasta": pasta.clone() },
                    "required": ["pasta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(10 * 60)),
        }),
        Arc::new(Publicar {
            perfil: Perfil::novo(
                "loja.publicar",
                "Publica um jogo no itch.io ou manda para a Steam. Use antes loja.conferir: a \
                 pessoa aprova cada versão, e só sobe o que bate com o resumo aprovado.",
                json!({
                    "type": "object",
                    "properties": {
                        "loja": { "type": "string", "enum": ["itch", "steam"] },
                        "pasta": pasta,
                        "destino": { "type": "string", "description": "itch: usuario/jogo:canal; steam: appid/depotid" },
                        "versao": { "type": "string", "pattern": "^[A-Za-z0-9._-]{1,40}$" },
                        "resumo": { "type": "string", "description": "o que loja.conferir devolveu" }
                    },
                    "required": ["loja", "pasta", "destino", "versao", "resumo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true)
            .com_tempo_limite(Duration::from_secs(60 * 60)),
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn falhou(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("não consegui preparar os arquivos: {e}"))
}

fn campo<'a>(a: &'a Value, c: &str) -> &'a str {
    a[c].as_str().unwrap_or_default()
}

/// Chaves, senhas e histórico, que ninguém quer publicar com o jogo.
fn nao_devia_sair(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    nome == ".git"
        || nome == ".zylos"
        || nome.starts_with(".env")
        || [".pem", ".key", ".pfx", ".p12", ".jks", ".keystore"]
            .iter()
            .any(|fim| nome.ends_with(fim))
}

#[derive(Debug, PartialEq)]
struct Conferida {
    resumo: String,
    arquivos: usize,
    bytes: u64,
}

/// O resumo muda se mudar o nome, o tamanho ou o conteúdo de qualquer arquivo. Com `copia`, cada
/// arquivo é copiado para lá e o resumo é o da cópia.
fn conferir(pasta: &Path, copia: Option<&Path>) -> Result<Conferida, ErroFerramenta> {
    let mut h = Sha256::new();
    let (mut arquivos, mut bytes) = (0, 0);
    for item in walkdir::WalkDir::new(pasta)
        .min_depth(1)
        .sort_by_file_name()
    {
        let item = item.map_err(falhou)?;
        let relativo = item.path().strip_prefix(pasta).map_err(falhou)?;
        let mostra = relativo.to_string_lossy().replace('\\', "/");
        if item.path_is_symlink() {
            return Err(invalido(format!("{mostra} é um atalho; ponha o arquivo")));
        }
        if nao_devia_sair(&item.file_name().to_string_lossy()) {
            return Err(invalido(format!(
                "{mostra} não devia sair com o jogo; tire da pasta"
            )));
        }
        if item.file_type().is_dir() {
            if let Some(copia) = copia {
                std::fs::create_dir_all(copia.join(relativo)).map_err(falhou)?;
            }
            continue;
        }
        let mut lido = item.path().to_path_buf();
        if let Some(copia) = copia {
            let novo = copia.join(relativo);
            std::fs::copy(&lido, &novo).map_err(falhou)?;
            lido = novo;
        }
        let tamanho = std::fs::metadata(&lido).map_err(falhou)?.len();
        arquivos += 1;
        bytes += tamanho;
        if arquivos > MAX_ARQUIVOS || bytes > MAX_BYTES {
            return Err(invalido("a pasta passa de 20.000 arquivos ou de 10 GB"));
        }
        h.update(format!("{mostra}\0{tamanho}\0"));
        let mut f = std::fs::File::open(&lido).map_err(falhou)?;
        std::io::copy(&mut f, &mut h).map_err(falhou)?;
    }
    if arquivos == 0 {
        return Err(invalido("a pasta está vazia"));
    }
    if let Some(falta) = nao_abre(pasta) {
        return Err(invalido(falta));
    }
    Ok(Conferida {
        resumo: hex::encode(h.finalize()),
        arquivos,
        bytes,
    })
}

/// Pacote que quem baixa não consegue abrir: página do Godot sem um dos arquivos dela, ou nada
/// que se abra.
fn nao_abre(pasta: &Path) -> Option<String> {
    let nomes: Vec<String> = std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let tem = |n: &str| nomes.iter().any(|x| x == n);
    for pagina in nomes.iter().filter(|n| n.ends_with(".html")) {
        let texto = std::fs::read_to_string(pasta.join(pagina)).unwrap_or_default();
        if !texto.contains("GODOT_CONFIG") {
            continue;
        }
        let nome = pagina.trim_end_matches(".html");
        for fim in [".js", ".wasm", ".pck"] {
            if !tem(&format!("{nome}{fim}")) {
                return Some(format!("falta {nome}{fim} ao lado de {pagina}"));
            }
        }
    }
    // O programa pode estar numa subpasta: as duas lojas deixam escolher o que abrir.
    let abre = |e: walkdir::DirEntry| {
        let nome = e.file_name().to_string_lossy().to_lowercase();
        [
            ".exe",
            ".msi",
            ".x86_64",
            ".arm64",
            ".appimage",
            ".sh",
            ".app",
            ".dmg",
            ".apk",
            ".zip",
            ".love",
            ".jar",
        ]
        .iter()
        .any(|fim| nome.ends_with(fim))
            || executavel(e.path())
    };
    let mut itens = walkdir::WalkDir::new(pasta)
        .min_depth(1)
        .into_iter()
        .flatten();
    (!tem("index.html") && !itens.any(abre)).then(|| {
        "não há jogo para abrir na pasta: ponha nela o executável ou, no jogo de navegador, a \
         página com o nome index.html"
            .to_string()
    })
}

#[cfg(unix)]
fn executavel(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    p.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// O Windows não guarda a marca de executável: vale o arquivo sem extensão.
#[cfg(not(unix))]
fn executavel(p: &Path) -> bool {
    p.is_file() && p.extension().is_none()
}

struct Conferir {
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Conferir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pasta = arquivos::resolver(&arquivos::raiz(ctx)?, campo(&a, "pasta"))?;
        let c = tokio::task::spawn_blocking(move || conferir(&pasta, None))
            .await
            .map_err(falhou)??;
        let dados = json!({ "resumo": c.resumo, "arquivos": c.arquivos, "bytes": c.bytes });
        Ok(Saida::texto(format!("{dados:#}")).com_dados(dados))
    }
}

/// `usuario/jogo:canal` no itch.io, `appid/depotid` na Steam.
fn separar_destino<'a>(loja: &str, destino: &'a str) -> Option<(&'a str, &'a str)> {
    let nome = |t: &str| {
        !t.is_empty()
            && !t.starts_with('-')
            && t.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c))
    };
    let numero = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let (antes, depois) = destino.split_once('/')?;
    let certo = if loja == "itch" {
        let (jogo, canal) = depois.split_once(':')?;
        nome(antes) && nome(jogo) && nome(canal)
    } else {
        numero(antes) && numero(depois)
    };
    certo.then_some((antes, depois))
}

/// O pedido de montagem da Steam. Sem `SetLive`: quem põe no ar é a pessoa, no painel. No
/// ensaio, a Steam monta e confere, sem receber nada.
fn montagem(
    (app, deposito): (&str, &str),
    versao: &str,
    copia: &Path,
    saida: &Path,
    ensaio: bool,
) -> String {
    let texto = |p: &Path| {
        p.to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    };
    format!(
        r#""AppBuild"
{{
  "AppID" "{app}"
  "Desc" "{versao}"
  "Preview" "{}"
  "ContentRoot" "{}"
  "BuildOutput" "{}"
  "Depots"
  {{
    "{deposito}"
    {{
      "FileMapping" {{ "LocalPath" "*" "DepotPath" "." "recursive" "1" }}
    }}
  }}
}}
"#,
        u8::from(ensaio),
        texto(copia),
        texto(saida)
    )
}

/// O programa da loja, sem as variáveis de ambiente do zylos, que têm chaves.
fn programa(nome: &str, onde_baixar: &str) -> Result<Command, ErroFerramenta> {
    let caminho = video::achar(nome).ok_or_else(|| {
        ErroFerramenta::falhou(format!(
            "falta o programa {nome}. A pessoa baixa em {onde_baixar}"
        ))
    })?;
    let mut c = Command::new(caminho);
    c.env_clear().stdin(Stdio::null()).kill_on_drop(true);
    for v in [
        "PATH",
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "SystemRoot",
        "TEMP",
        "TMP",
    ] {
        if let Some(valor) = std::env::var_os(v) {
            c.env(v, valor);
        }
    }
    Ok(c)
}

struct Publicar {
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Publicar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let (loja, depois) = if campo(a, "loja") == "itch" {
            (
                "no itch.io",
                "fica no ar na hora, para quem alcança a página",
            )
        } else {
            (
                "na Steam",
                "só chega aos jogadores quando você ativar no painel da Steam",
            )
        };
        Some(format!(
            "publica a versão {} de {} {loja}, em {}; {depois}",
            campo(a, "versao"),
            campo(a, "pasta"),
            campo(a, "destino")
        ))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (loja, destino, versao) =
            (campo(&a, "loja"), campo(&a, "destino"), campo(&a, "versao"));
        let (antes, depois) = separar_destino(loja, destino).ok_or_else(|| {
            invalido("destino: no itch, usuario/jogo:canal em minúsculas; na steam, appid/depotid")
        })?;
        let raiz = arquivos::raiz(ctx)?;
        let pasta = arquivos::resolver(&raiz, campo(&a, "pasta"))?;
        let temporaria = tempfile::tempdir().map_err(falhou)?;
        let copia = temporaria.path().join("jogo");

        let segredo = if loja == "itch" {
            let onde = "a chave se cria em https://itch.io/user/settings/api-keys";
            chave(ctx, "ITCH_CHAVE", onde)?
        } else {
            chave(ctx, "STEAM_USUARIO", "é o nome da conta de publicação")?
        };
        let comando = |ensaio: bool| -> Result<Command, ErroFerramenta> {
            if loja == "itch" {
                let mut c = programa("butler", "https://itch.io/docs/butler/installing.html")?;
                c.arg("push")
                    .arg(&copia)
                    .args([destino, "--userversion", versao]);
                match ensaio {
                    true => c.arg("--dry-run"),
                    false => c.env("BUTLER_API_KEY", &segredo),
                };
                return Ok(c);
            }
            let vdf = temporaria.path().join("app_build.vdf");
            let saida = temporaria.path().join("saida");
            let texto = montagem((antes, depois), versao, &copia, &saida, ensaio);
            std::fs::write(&vdf, texto).map_err(falhou)?;
            let mut c = programa(
                "steamcmd",
                "https://partner.steamgames.com/doc/sdk/uploading",
            )?;
            c.args(["+login", &segredo, "+run_app_build"])
                .arg(&vdf)
                .arg("+quit");
            Ok(c)
        };
        let mut ensaio = comando(true)?;

        let para = copia.clone();
        let conferida = tokio::task::spawn_blocking(move || {
            std::fs::create_dir(&para).map_err(falhou)?;
            conferir(&pasta, Some(&para))
        })
        .await
        .map_err(falhou)??;
        if conferida.resumo != campo(&a, "resumo") {
            return Err(ErroFerramenta::falhou(
                "nada foi enviado: os arquivos não são os do resumo. Confira de novo com \
                 loja.conferir",
            ));
        }

        let agora = chrono::Local::now();
        let nome = format!(
            ".zylos/lojas/{loja}-{versao}-{}.json",
            agora.format("%Y%m%d%H%M%S")
        );
        let recibo = |situacao: &str, ultimas: &str| {
            let r = json!({
                "situacao": situacao,
                "loja": loja,
                "destino": destino,
                "versao": versao,
                "resumo": conferida.resumo,
                "arquivos": conferida.arquivos,
                "bytes": conferida.bytes,
                "quando": agora.to_rfc3339(),
                "ultimas_linhas": ultimas,
            });
            let caminho = raiz.join(&nome);
            std::fs::create_dir_all(raiz.join(".zylos/lojas"))
                .and_then(|()| std::fs::write(caminho, format!("{r:#}")))
                .map_err(|e| ErroFerramenta::falhou(format!("não consegui gravar o recibo: {e}")))
        };
        let tentar = |r: std::process::Output| {
            let saida = [r.stdout, r.stderr]
                .map(|s| String::from_utf8_lossy(&s).replace(&segredo, "***"))
                .join("\n");
            let dica = if loja == "steam" && pede_login(&saida) {
                "Falta o login: a pessoa abre o steamcmd uma vez, à mão, e entra com `login` e o \
                 nome da conta; ele lembra. "
            } else {
                ""
            };
            match deu_certo(loja, r.status, &saida) {
                true => Ok(ultimas_linhas(&saida)),
                false => Err((dica, ultimas_linhas(&saida))),
            }
        };
        // O ensaio da própria loja acha o problema antes de sair qualquer arquivo.
        if let Err((dica, ultimas)) = tentar(ensaio.output().await.map_err(falhou)?) {
            recibo("falhou no ensaio", &ultimas)?;
            return Err(ErroFerramenta::falhou(format!(
                "nada foi enviado: o ensaio do envio falhou. {dica}\n{ultimas}"
            )));
        }
        // Antes de começar: se a execução for interrompida no meio, o recibo diz que começou.
        recibo("começou a enviar", "")?;
        let ultimas = match tentar(comando(false)?.output().await.map_err(falhou)?) {
            Ok(ultimas) => ultimas,
            Err((dica, ultimas)) => {
                recibo("falhou", &ultimas)?;
                return Err(ErroFerramenta::falhou(format!(
                    "a loja não confirmou o envio. {dica}Confira na loja antes de \
                     repetir.\n{ultimas}"
                )));
            }
        };
        recibo("enviado", &ultimas)?;
        Ok(Saida::texto(format!(
            "Versão {versao} enviada para {destino}. Recibo em {nome}."
        ))
        .com_dados(json!({ "recibo": nome, "resumo": conferida.resumo })))
    }
}

/// O steamcmd pode sair com 0 sem ter montado nada.
fn deu_certo(loja: &str, status: ExitStatus, saida: &str) -> bool {
    status.success() && (loja == "itch" || saida.contains("Successfully finished AppID"))
}

fn pede_login(saida: &str) -> bool {
    ["password:", "Steam Guard", "Login Failure", "FAILED ("]
        .iter()
        .any(|t| saida.contains(t))
}

fn ultimas_linhas(saida: &str) -> String {
    let linhas: Vec<&str> = saida.lines().filter(|l| !l.trim().is_empty()).collect();
    linhas[linhas.len().saturating_sub(15)..].join("\n")
}
