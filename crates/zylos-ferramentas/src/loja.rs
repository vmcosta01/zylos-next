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
                 loja.publicar pede. Recusa atalhos e arquivos que não deviam sair, como chaves.",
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
    Ok(Conferida {
        resumo: hex::encode(h.finalize()),
        arquivos,
        bytes,
    })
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

/// O pedido de montagem da Steam. Sem `SetLive`: quem põe no ar é a pessoa, no painel.
fn montagem(app: &str, deposito: &str, versao: &str, copia: &Path, saida: &Path) -> String {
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

        let (mut comando, segredo) = if loja == "itch" {
            let segredo = chave(
                ctx,
                "ITCH_CHAVE",
                "a chave se cria em https://itch.io/user/settings/api-keys",
            )?;
            let mut c = programa("butler", "https://itch.io/docs/butler/installing.html")?;
            c.arg("push")
                .arg(&copia)
                .args([destino, "--userversion", versao])
                .env("BUTLER_API_KEY", &segredo);
            (c, segredo)
        } else {
            let usuario = chave(ctx, "STEAM_USUARIO", "é o nome da conta de publicação")?;
            let vdf = temporaria.path().join("app_build.vdf");
            let saida = temporaria.path().join("saida");
            std::fs::write(&vdf, montagem(antes, depois, versao, &copia, &saida))
                .map_err(falhou)?;
            let mut c = programa(
                "steamcmd",
                "https://partner.steamgames.com/doc/sdk/uploading",
            )?;
            c.args(["+login", &usuario, "+run_app_build"])
                .arg(&vdf)
                .arg("+quit");
            (c, usuario)
        };

        let conferida = tokio::task::spawn_blocking(move || {
            std::fs::create_dir(&copia).map_err(falhou)?;
            conferir(&pasta, Some(&copia))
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
        // Antes de começar: se a execução for interrompida no meio, o recibo diz que começou.
        recibo("começou a enviar", "")?;
        let r = comando.output().await.map_err(falhou)?;
        let saida = [r.stdout, r.stderr]
            .map(|s| String::from_utf8_lossy(&s).replace(&segredo, "***"))
            .join("\n");
        let ultimas = ultimas_linhas(&saida);
        if !deu_certo(loja, r.status, &saida) {
            recibo("falhou", &ultimas)?;
            let dica = if loja == "steam" && pede_login(&saida) {
                "Falta o login: a pessoa abre o steamcmd uma vez, à mão, e entra com `login` e o \
                 nome da conta; ele lembra. "
            } else {
                ""
            };
            return Err(ErroFerramenta::falhou(format!(
                "a loja não confirmou o envio. {dica}Confira na loja antes de repetir.\n{ultimas}"
            )));
        }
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
