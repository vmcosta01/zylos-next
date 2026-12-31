//! `video.editar`: corta, junta, legenda, troca o som e converte com o FFmpeg da máquina (93.2).
//! O original nunca muda: o resultado é sempre um arquivo novo.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use super::{achar, rodar_ffprobe, truncar, verificar_dependencias, InfoVideo};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_ENTRADAS: usize = 20;
const LADO_MAXIMO: u64 = 7680;
/// Formatos que podem entrar. Fora daqui ficam as listas de reprodução, que fariam o FFmpeg
/// abrir outros arquivos do computador.
const FORMATOS: &str =
    "mov,matroska,webm,avi,mpegts,mpeg,flv,asf,gif,ogg,mp3,wav,aac,flac,amr,aiff,srt,webvtt,ass";
const PAR: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";

pub(super) struct VideoEditar;

/// Os argumentos que só valem para cada operação.
fn proprios(operacao: &str) -> Option<&'static [&'static str]> {
    Some(match operacao {
        "cortar" => &["inicio", "fim"],
        "juntar" => &[],
        "legendar" => &["legenda", "fixa"],
        "trocar_som" => &["som", "misturar"],
        "converter" => &["largura", "altura"],
        _ => return None,
    })
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn texto<'a>(a: &'a Value, campo: &str) -> Result<&'a str, ErroFerramenta> {
    a[campo]
        .as_str()
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| invalido(format!("falta `{campo}`")))
}

fn extensao(p: &Path) -> String {
    p.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Confere o que não depende dos arquivos e devolve a operação e as entradas.
fn conferir(a: &Value) -> Result<(&str, Vec<&str>), ErroFerramenta> {
    let operacao = texto(a, "operacao")?;
    let aceitos =
        proprios(operacao).ok_or_else(|| invalido(format!("operação desconhecida: {operacao}")))?;
    for campo in a.as_object().into_iter().flat_map(|o| o.keys()) {
        let comum = ["operacao", "entradas", "saida"].contains(&campo.as_str());
        if !comum && !aceitos.contains(&campo.as_str()) {
            return Err(invalido(format!("`{campo}` não vale para {operacao}")));
        }
    }
    let entradas: Vec<&str> = a["entradas"]
        .as_array()
        .and_then(|lista| lista.iter().map(Value::as_str).collect())
        .ok_or_else(|| invalido("`entradas` precisa ser uma lista de caminhos"))?;
    let quantas = if operacao == "juntar" {
        2..=MAX_ENTRADAS
    } else {
        1..=1
    };
    if !quantas.contains(&entradas.len()) {
        return Err(invalido(format!(
            "{operacao} pede de {} a {} arquivos em `entradas`",
            quantas.start(),
            quantas.end()
        )));
    }
    let ext = extensao(Path::new(texto(a, "saida")?));
    match ext.as_str() {
        "mp4" | "mov" | "mkv" | "webm" => {}
        "gif" | "mp3" | "wav" if operacao == "converter" => {}
        _ => {
            return Err(invalido(format!(
                "a saída de {operacao} não pode ser \"{ext}\": use mp4, mov, mkv ou webm \
                 (e gif, mp3 ou wav só em converter)"
            )))
        }
    }
    for campo in ["inicio", "fim"] {
        if !a[campo].is_null() && !a[campo].is_number() {
            return Err(invalido(format!(
                "`{campo}` precisa ser um número, em segundos"
            )));
        }
    }
    for campo in ["fixa", "misturar"] {
        if !a[campo].is_null() && !a[campo].is_boolean() {
            return Err(invalido(format!("`{campo}` precisa ser true ou false")));
        }
    }
    for campo in ["largura", "altura"] {
        let valor = &a[campo];
        if valor.is_null() {
            continue;
        }
        let certo = valor
            .as_u64()
            .is_some_and(|v| (2..=LADO_MAXIMO).contains(&v) && v % 2 == 0);
        if !certo {
            return Err(invalido(format!(
                "`{campo}` precisa ser um número par de 2 a {LADO_MAXIMO}"
            )));
        }
        if matches!(ext.as_str(), "mp3" | "wav") {
            return Err(invalido(format!(
                "`{campo}` não vale para um arquivo só de som"
            )));
        }
    }
    Ok((operacao, entradas))
}

/// O trecho pedido em `inicio` e `fim`, como (início, duração).
fn trecho(a: &Value, duracao_s: f64) -> Result<(f64, f64), ErroFerramenta> {
    let inicio = a["inicio"].as_f64().unwrap_or(0.0);
    let fim = a["fim"].as_f64().unwrap_or(duracao_s).min(duracao_s);
    if inicio < 0.0 || inicio >= fim {
        return Err(invalido(format!(
            "o trecho de {inicio} s a {fim} s não cabe no vídeo, que tem {duracao_s:.2} s"
        )));
    }
    Ok((inicio, fim - inicio))
}

/// Os argumentos do FFmpeg, na ordem em que ele os lê.
#[derive(Default)]
struct Args(Vec<OsString>);

impl Args {
    fn mais<const N: usize>(&mut self, novos: [&str; N]) {
        self.0.extend(novos.map(OsString::from));
    }

    fn entrada(&mut self, p: &Path) {
        self.mais(["-protocol_whitelist", "file", "-format_whitelist", FORMATOS]);
        self.mais(["-i"]);
        self.0.push(p.into());
    }

    fn codec_video(&mut self, ext: &str) {
        match ext {
            "webm" => self.mais([
                "-c:v",
                "libvpx-vp9",
                "-crf",
                "32",
                "-b:v",
                "0",
                "-cpu-used",
                "4",
            ]),
            _ => self.mais(["-c:v", "libx264", "-crf", "20"]),
        }
        self.mais(["-pix_fmt", "yuv420p"]);
    }

    fn codec_som(&mut self, ext: &str) {
        match ext {
            "webm" => self.mais(["-c:a", "libopus"]),
            _ => self.mais(["-c:a", "aac", "-b:a", "192k"]),
        }
    }
}

fn cortar(entrada: &Path, (inicio, duracao): (f64, f64), ext: &str) -> Args {
    let mut args = Args::default();
    args.mais(["-ss", &format!("{inicio:.3}")]);
    args.entrada(entrada);
    args.mais(["-t", &format!("{duracao:.3}"), "-vf", PAR]);
    args.mais(["-map", "0:v:0", "-map", "0:a:0?"]);
    args.codec_video(ext);
    args.codec_som(ext);
    args
}

/// Iguala todos ao tamanho e à velocidade do primeiro; quem não tem som ganha silêncio.
fn juntar(entradas: &[(PathBuf, InfoVideo)], ext: &str) -> Args {
    let mut args = Args::default();
    let com_som = entradas.iter().any(|(_, i)| i.tem_audio);
    let (l, h, fps) = entradas.first().map_or((2, 2, 30.0), |(_, i)| {
        let par = |n: u32| (n - n % 2).max(2);
        (par(i.largura), par(i.altura), i.fps)
    });
    // Vídeo de velocidade variável anuncia taxas absurdas, como 90000.
    let fps = if (1.0..=120.0).contains(&fps) {
        fps
    } else {
        30.0
    };
    let mut filtro = String::new();
    let mut partes = String::new();
    for (n, (caminho, info)) in entradas.iter().enumerate() {
        args.entrada(caminho);
        filtro.push_str(&format!(
            "[{n}:v:0]{},setsar=1,fps={fps:.3},format=yuv420p[v{n}];",
            encaixar(l.into(), h.into())
        ));
        partes.push_str(&format!("[v{n}]"));
        if com_som {
            let formato = "aresample=48000,aformat=channel_layouts=stereo";
            filtro.push_str(&match info.tem_audio {
                true => format!("[{n}:a:0]{formato}[a{n}];"),
                false => format!(
                    "anullsrc=r=48000:cl=stereo,atrim=duration={:.3}[a{n}];",
                    info.duracao_s
                ),
            });
            partes.push_str(&format!("[a{n}]"));
        }
    }
    let (sons, saida) = if com_som { (1, "[v][a]") } else { (0, "[v]") };
    filtro.push_str(&format!(
        "{partes}concat=n={}:v=1:a={sons}{saida}",
        entradas.len()
    ));
    args.mais(["-filter_complex", &filtro, "-map", "[v]"]);
    args.codec_video(ext);
    if com_som {
        args.mais(["-map", "[a]"]);
        args.codec_som(ext);
    }
    args
}

/// Cabe inteiro no tamanho pedido, com barras pretas no que sobrar.
fn encaixar(l: u64, h: u64) -> String {
    format!("scale={l}:{h}:force_original_aspect_ratio=decrease,pad={l}:{h}:(ow-iw)/2:(oh-ih)/2")
}

/// `legenda` é o nome do arquivo na pasta onde o FFmpeg roda: assim nada precisa ser escapado
/// no filtro.
fn legendar(entrada: &Path, legenda: &str, fixa: bool, ext: &str) -> Args {
    let mut args = Args::default();
    args.entrada(entrada);
    if fixa {
        args.mais(["-vf", &format!("subtitles={legenda},{PAR}")]);
        args.mais(["-map", "0:v:0", "-map", "0:a:0?"]);
        args.codec_video(ext);
        args.codec_som(ext);
        return args;
    }
    args.entrada(Path::new(legenda));
    args.mais(["-map", "0:v:0", "-map", "0:a?", "-map", "1:s:0"]);
    if extensao(entrada) == ext {
        args.mais(["-c", "copy"]);
    } else {
        args.mais(["-vf", PAR]);
        args.codec_video(ext);
        args.codec_som(ext);
    }
    let codec = match ext {
        "mkv" if legenda.ends_with(".ass") => "ass",
        "mkv" => "srt",
        "webm" => "webvtt",
        _ => "mov_text",
    };
    args.mais(["-c:s", codec]);
    args
}

fn trocar_som(entrada: &Path, info: &InfoVideo, som: &Path, misturar: bool, ext: &str) -> Args {
    let mut args = Args::default();
    args.entrada(entrada);
    args.entrada(som);
    let filtro = if misturar && info.tem_audio {
        "[0:a:0][1:a:0]amix=inputs=2:duration=longest:normalize=0,apad[a]"
    } else {
        "[1:a:0]apad[a]"
    };
    args.mais(["-filter_complex", filtro, "-map", "0:v:0", "-map", "[a]"]);
    if extensao(entrada) == ext {
        args.mais(["-c:v", "copy"]);
    } else {
        args.mais(["-vf", PAR]);
        args.codec_video(ext);
    }
    args.codec_som(ext);
    args.mais(["-t", &format!("{:.3}", info.duracao_s)]);
    args
}

fn converter(entrada: &Path, largura: Option<u64>, altura: Option<u64>, ext: &str) -> Args {
    let mut args = Args::default();
    args.entrada(entrada);
    if matches!(ext, "mp3" | "wav") {
        args.mais(["-map", "0:a:0"]);
        return args;
    }
    let tamanho = match (largura, altura) {
        (Some(l), Some(h)) => format!("{},setsar=1", encaixar(l, h)),
        (Some(l), None) => format!("scale={l}:-2"),
        (None, Some(h)) => format!("scale=-2:{h}"),
        (None, None) => PAR.to_string(),
    };
    if ext == "gif" {
        // Uma paleta feita das cores do próprio vídeo: a de fábrica do GIF deixa tudo pontilhado.
        let filtro =
            format!("[0:v:0]fps=12,{tamanho},split[a][b];[a]palettegen[p];[b][p]paletteuse[v]");
        args.mais(["-filter_complex", &filtro, "-map", "[v]"]);
        return args;
    }
    args.mais(["-vf", &tamanho, "-map", "0:v:0", "-map", "0:a:0?"]);
    args.codec_video(ext);
    args.codec_som(ext);
    args
}

/// Copia a legenda para a pasta onde o FFmpeg roda e devolve o nome dela lá. Legenda antiga em
/// português costuma vir em Latin-1, que o FFmpeg recusa: vira UTF-8.
async fn copiar_legenda(origem: &Path, pasta: &Path) -> Result<String, ErroFerramenta> {
    let nome = format!("legenda.{}", extensao(origem));
    let bytes = tokio::fs::read(origem)
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("não consegui ler a legenda: {e}")))?;
    let texto = String::from_utf8(bytes)
        .unwrap_or_else(|e| e.as_bytes().iter().map(|b| char::from(*b)).collect());
    tokio::fs::write(pasta.join(&nome), texto)
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("não consegui copiar a legenda: {e}")))?;
    Ok(nome)
}

async fn rodar(
    args: Args,
    pasta: &Path,
    destino: &Path,
    cancelar: &CancellationToken,
) -> Result<(), ErroFerramenta> {
    let bin = achar("ffmpeg").ok_or_else(|| ErroFerramenta::falhou(super::mensagem_falta()))?;
    let filho = Command::new(bin)
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"])
        .args(args.0)
        .arg(destino)
        .current_dir(pasta)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("erro ao iniciar ffmpeg: {e}")))?;
    let saida = tokio::select! {
        () = cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        s = filho.wait_with_output() => {
            s.map_err(|e| ErroFerramenta::falhou(format!("erro ao esperar ffmpeg: {e}")))?
        }
    };
    if !saida.status.success() {
        let motivo = String::from_utf8_lossy(&saida.stderr);
        return Err(ErroFerramenta::falhou(format!(
            "o ffmpeg não conseguiu: {}",
            truncar(motivo.trim(), 500)
        )));
    }
    Ok(())
}

#[async_trait]
impl Ferramenta for VideoEditar {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
            let lado = json!({ "type": "integer", "minimum": 2, "maximum": LADO_MAXIMO, "description": "converter: número par; com só um dos dois, o outro segue a proporção" });
            let esquema = json!({
                "type": "object",
                "properties": {
                    "operacao": { "type": "string", "enum": ["cortar", "juntar", "legendar", "trocar_som", "converter"] },
                    "entradas": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": MAX_ENTRADAS, "description": "Vídeos na pasta da execução; mais de um só em juntar, na ordem" },
                    "saida": { "type": "string", "description": "Arquivo novo; a extensão escolhe o formato: mp4, mov, mkv, webm (e gif, mp3 ou wav em converter)" },
                    "inicio": { "type": "number", "minimum": 0, "description": "cortar: início em segundos (padrão 0)" },
                    "fim": { "type": "number", "minimum": 0, "description": "cortar: fim em segundos (padrão: o fim do vídeo)" },
                    "legenda": { "type": "string", "description": "legendar: arquivo .srt, .vtt ou .ass" },
                    "fixa": { "type": "boolean", "description": "legendar: true desenha na imagem (padrão); false cria uma faixa que se liga e desliga" },
                    "som": { "type": "string", "description": "trocar_som: arquivo com o som novo; a duração final é a do vídeo" },
                    "misturar": { "type": "boolean", "description": "trocar_som: true soma ao som original; false troca (padrão)" },
                    "largura": lado,
                    "altura": lado
                },
                "required": ["operacao", "entradas", "saida"],
                "additionalProperties": false
            });
            let mut p = Perfil::novo(
                "video.editar",
                "Edita vídeo nesta máquina: corta, junta, legenda, troca o som ou muda o formato e o \
                 tamanho. Grava sempre um arquivo novo; o original não muda.",
                esquema,
                Efeito::EscritaLocal,
            );
            p.tempo_limite = Duration::from_secs(30 * 60);
            p
        })
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        verificar_dependencias()?;
        let (operacao, entradas) = conferir(&a)?;
        let raiz = std::path::absolute(arquivos::raiz(ctx)?)
            .map_err(|e| ErroFerramenta::falhou(format!("pasta da execução inválida: {e}")))?;
        let existente = |relativo: &str| {
            let p = arquivos::resolver(&raiz, relativo)?;
            match p.is_file() {
                true => Ok(p),
                false => Err(invalido(format!("arquivo não encontrado: {relativo}"))),
            }
        };
        let caminhos = entradas
            .into_iter()
            .map(existente)
            .collect::<Result<Vec<_>, _>>()?;
        let nome_saida = texto(&a, "saida")?;
        let saida = arquivos::resolver(&raiz, nome_saida)?;
        if saida.exists() {
            return Err(invalido(format!(
                "{nome_saida} já existe: escolha outro nome"
            )));
        }
        let ext = extensao(&saida);
        let entrada = &caminhos[0];
        let trabalho = tempfile::tempdir()
            .map_err(|e| ErroFerramenta::falhou(format!("sem pasta temporária: {e}")))?;

        let args = match operacao {
            "cortar" => {
                let info = rodar_ffprobe(entrada, &ctx.cancelar).await?;
                cortar(entrada, trecho(&a, info.duracao_s)?, &ext)
            }
            "juntar" => {
                let mut videos = Vec::with_capacity(caminhos.len());
                for c in caminhos {
                    let info = rodar_ffprobe(&c, &ctx.cancelar).await?;
                    videos.push((c, info));
                }
                juntar(&videos, &ext)
            }
            "legendar" => {
                let legenda = existente(texto(&a, "legenda")?)?;
                let fixa = a["fixa"].as_bool().unwrap_or(true);
                match extensao(&legenda).as_str() {
                    "srt" | "vtt" => {}
                    "ass" if fixa || ext == "mkv" => {}
                    "ass" => return Err(invalido("legenda .ass solta só cabe em mkv")),
                    _ => return Err(invalido("a legenda precisa ser .srt, .vtt ou .ass")),
                }
                let nome = copiar_legenda(&legenda, trabalho.path()).await?;
                legendar(entrada, &nome, fixa, &ext)
            }
            "trocar_som" => {
                let som = existente(texto(&a, "som")?)?;
                let info = rodar_ffprobe(entrada, &ctx.cancelar).await?;
                let misturar = a["misturar"].as_bool().unwrap_or(false);
                trocar_som(entrada, &info, &som, misturar, &ext)
            }
            _ => converter(entrada, a["largura"].as_u64(), a["altura"].as_u64(), &ext),
        };

        let pasta = saida.parent().unwrap_or(&raiz);
        std::fs::create_dir_all(pasta)
            .map_err(|e| ErroFerramenta::falhou(format!("não consegui criar a pasta: {e}")))?;
        // Some sozinho em erro, cancelamento ou abandono; só vira a saída quando está inteiro.
        let provisorio = tempfile::Builder::new()
            .prefix(".zylos-")
            .suffix(&format!(".{ext}"))
            .tempfile_in(pasta)
            .map_err(|e| ErroFerramenta::falhou(format!("não consegui gravar na pasta: {e}")))?
            .into_temp_path();
        rodar(args, trabalho.path(), &provisorio, &ctx.cancelar).await?;

        let info = match ext.as_str() {
            "mp3" | "wav" => None,
            _ => Some(rodar_ffprobe(&provisorio, &ctx.cancelar).await?),
        };
        provisorio.persist_noclobber(&saida).map_err(|e| {
            ErroFerramenta::falhou(format!("não consegui gravar {nome_saida}: {e}"))
        })?;
        let mut resposta = format!("Pronto: {nome_saida}.");
        if let Some(i) = &info {
            resposta.push_str(&format!(
                " {:.2} s, {}x{}, {} som.",
                i.duracao_s,
                i.largura,
                i.altura,
                if i.tem_audio { "com" } else { "sem" }
            ));
        }
        Ok(Saida::texto(resposta).com_dados(json!({ "arquivo": nome_saida, "info": info })))
    }
}
