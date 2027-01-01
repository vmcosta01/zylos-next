//! Roda o ffmpeg e o whisper.cpp nesta máquina.

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::Erro;

/// Sobe o programa com a entrada fechada e as duas saídas guardadas.
pub(crate) fn subir(cmd: &mut Command, nome: &str) -> Result<Child, Erro> {
    cmd.stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => Erro::Falta(format!(
                "não achei o {nome}: instale ou aponte o executável"
            )),
            _ => falha(nome, e.to_string()),
        })
}

pub(crate) fn falha(nome: &str, detalhe: impl Into<String>) -> Erro {
    Erro::Programa {
        nome: nome.to_string(),
        detalhe: detalhe.into(),
    }
}

/// A última linha com texto da saída de erro, que é onde os dois programas dizem o motivo.
pub(crate) fn motivo(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .rfind(|linha| !linha.trim().is_empty())
        .unwrap_or("sem explicação na saída de erro")
        .trim()
        .to_string()
}

/// Lê um cano até o fim numa linha de execução própria, para o programa não travar com ele cheio.
pub(crate) fn drenar(cano: Option<impl Read + Send + 'static>) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut tudo = Vec::new();
        if let Some(mut cano) = cano {
            // Cano quebrado é o fim do programa: vale o que chegou até ali.
            let _ = cano.read_to_end(&mut tudo);
        }
        tudo
    })
}

/// Roda até o fim e devolve a saída e a saída de erro. `parar()` verdadeiro mata o programa e
/// devolve [`Erro::Cancelado`].
pub fn rodar(
    mut cmd: Command,
    nome: &str,
    parar: &dyn Fn() -> bool,
) -> Result<(Vec<u8>, Vec<u8>), Erro> {
    let mut filho = subir(cmd.stdin(Stdio::null()), nome)?;
    let saida = drenar(filho.stdout.take());
    let erro = drenar(filho.stderr.take());
    let status = loop {
        if parar() {
            let _ = filho.kill();
            let _ = filho.wait();
            return Err(Erro::Cancelado);
        }
        match filho.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(falha(nome, e.to_string())),
        }
    };
    let saida = saida.join().unwrap_or_default();
    let erro = erro.join().unwrap_or_default();
    if status.success() {
        Ok((saida, erro))
    } else {
        Err(falha(nome, motivo(&erro)))
    }
}

/// Onde estão os programas e o modelo de voz.
#[derive(Debug, Clone)]
pub struct Programas {
    pub ffmpeg: PathBuf,
    pub whisper: PathBuf,
    pub modelo: PathBuf,
}

impl Programas {
    /// Lê `ZYLOS_FFMPEG`, `ZYLOS_WHISPER` e `ZYLOS_WHISPER_MODELO`; o modelo pode vir de quem chama.
    pub fn do_ambiente(modelo: Option<PathBuf>) -> Result<Self, Erro> {
        let ffmpeg = achar_ffmpeg();
        let whisper = std::env::var_os("ZYLOS_WHISPER")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("whisper-cli"));
        let modelo = match modelo
            .or_else(|| std::env::var_os("ZYLOS_WHISPER_MODELO").map(PathBuf::from))
        {
            Some(m) => m,
            None => {
                return Err(Erro::Falta(
                    "falta o modelo ggml do whisper.cpp: informe em --modelo ou em ZYLOS_WHISPER_MODELO".to_string(),
                ));
            }
        };
        if !modelo.is_file() {
            return Err(Erro::Falta(format!(
                "modelo do whisper não é um arquivo: {}",
                modelo.display()
            )));
        }
        Ok(Self {
            ffmpeg,
            whisper,
            modelo,
        })
    }

    /// Transcreve a fala e devolve o JSON completo do whisper.cpp.
    pub fn whisper_json(&self, midia: &Path, parar: &dyn Fn() -> bool) -> Result<String, Erro> {
        let pasta = tempfile::tempdir()
            .map_err(|e| Erro::Falta(format!("não consegui criar pasta temporária: {e}")))?;
        let audio = pasta.path().join("audio.wav");
        wav16(&self.ffmpeg, midia, &audio, parar)?;
        let base = pasta.path().join("saida");

        let mut cmd = Command::new(&self.whisper);
        cmd.arg("-m")
            .arg(&self.modelo)
            .arg("-l")
            .arg("pt")
            .arg("-ng")
            .arg("-ojf")
            .arg("-np")
            .arg("-f")
            .arg(&audio)
            .arg("-of")
            .arg(&base);
        rodar(cmd, "whisper-cli", parar)?;
        let json = base.with_extension("json");
        // O whisper.cpp às vezes corta um caractere acentuado no meio: lê sem exigir UTF-8 perfeito.
        let bytes = std::fs::read(&json).map_err(Erro::arquivo(&json))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Converte `midia` para WAV 16 kHz mono em `destino`, com o ffmpeg.
pub(crate) fn wav16(
    ffmpeg: &Path,
    midia: &Path,
    destino: &Path,
    parar: &dyn Fn() -> bool,
) -> Result<(), Erro> {
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(midia)
        .arg("-vn")
        .arg("-ar")
        .arg("16000")
        .arg("-ac")
        .arg("1")
        .arg("-c:a")
        .arg("pcm_s16le")
        .arg(destino);
    rodar(cmd, "ffmpeg", parar)?;
    Ok(())
}

/// O tesseract de `ZYLOS_TESSERACT` ou o do sistema.
pub fn achar_tesseract() -> PathBuf {
    std::env::var_os("ZYLOS_TESSERACT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("tesseract"))
}

/// Uma variável de ambiente, para quem a recebe por parâmetro.
pub(crate) fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok()
}

/// O ffmpeg de `ZYLOS_FFMPEG` ou o do sistema.
pub fn achar_ffmpeg() -> PathBuf {
    std::env::var_os("ZYLOS_FFMPEG")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("ffmpeg"))
}

/// O que há dentro do arquivo de mídia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faixas {
    pub video: bool,
    pub audio: bool,
}

/// Quanto dura o arquivo, em ms, pela linha `Duration:` que o ffmpeg escreve.
pub fn duracao(ffmpeg: &Path, midia: &Path) -> Result<u64, Erro> {
    let stderr = info(ffmpeg, midia)?;
    ler_duracao(&stderr).ok_or_else(|| {
        Erro::Formato(format!(
            "{} não tem duração que o ffmpeg leia",
            midia.display()
        ))
    })
}

/// O que o ffmpeg escreve sobre o arquivo. Sem saída pedida ele sempre termina com erro; o que
/// interessa vem antes.
fn info(ffmpeg: &Path, midia: &Path) -> Result<String, Erro> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-i"])
        .arg(midia)
        .stdin(Stdio::null());
    let saida = subir(&mut cmd, "ffmpeg")?
        .wait_with_output()
        .map_err(|e| falha("ffmpeg", e.to_string()))?;
    Ok(String::from_utf8_lossy(&saida.stderr).into_owned())
}

fn ler_duracao(stderr: &str) -> Option<u64> {
    let resto = stderr.lines().find_map(|l| l.split_once("Duration:"))?.1;
    let mut partes = resto.split(',').next()?.trim().split(':');
    let horas: u64 = partes.next()?.parse().ok()?;
    let minutos: u64 = partes.next()?.parse().ok()?;
    let segundos: f64 = partes.next()?.parse().ok()?;
    Some((horas * 60 + minutos) * 60_000 + (segundos * 1000.0).round() as u64)
}

/// Pergunta ao ffmpeg o que há no arquivo.
pub fn faixas(ffmpeg: &Path, midia: &Path) -> Result<Faixas, Erro> {
    let stderr = info(ffmpeg, midia)?;
    ler_faixas(&stderr).ok_or_else(|| {
        Erro::Formato(format!(
            "{} não é um vídeo ou áudio que o ffmpeg leia",
            midia.display()
        ))
    })
}

fn ler_faixas(stderr: &str) -> Option<Faixas> {
    let linhas: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("Stream #"))
        .collect();
    let faixas = Faixas {
        // A capa de um MP3 aparece como vídeo, mas é uma figura parada.
        video: linhas
            .iter()
            .any(|l| l.contains(" Video: ") && !l.contains("(attached pic)")),
        audio: linhas.iter().any(|l| l.contains(" Audio: ")),
    };
    (faixas.video || faixas.audio).then_some(faixas)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Instant;

    #[cfg(unix)]
    fn sh(comando: &str) -> Command {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(comando);
        cmd
    }

    #[cfg(unix)]
    #[test]
    fn saida_grande_nao_trava() {
        let cmd = sh("head -c 200000 /dev/zero | tr '\\0' 'a'");
        let (stdout, _) = rodar(cmd, "sh", &|| false).unwrap();
        assert_eq!(stdout.len(), 200_000);
    }

    #[cfg(unix)]
    #[test]
    fn codigo_3_com_quebrou_vira_programa() {
        let cmd = sh("echo quebrou >&2; exit 3");
        let erro = rodar(cmd, "sh", &|| false).unwrap_err();
        match erro {
            Erro::Programa { nome, detalhe } => {
                assert_eq!(nome, "sh");
                assert_eq!(detalhe, "quebrou");
            }
            outro => panic!("esperava Erro::Programa, veio {outro:?}"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn parar_cancela_sleep() {
        let inicio = Instant::now();
        let cmd = sh("sleep 30");
        let erro = rodar(cmd, "sh", &|| true).unwrap_err();
        assert!(matches!(erro, Erro::Cancelado));
        assert!(inicio.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn programa_inexistente_vira_falta() {
        let cmd = Command::new("zylos-programa-que-nao-existe-12345");
        let erro = rodar(cmd, "zylos-programa-que-nao-existe-12345", &|| false).unwrap_err();
        match erro {
            Erro::Falta(msg) => {
                assert!(msg.contains("não achei o zylos-programa-que-nao-existe-12345"))
            }
            outro => panic!("esperava Erro::Falta, veio {outro:?}"),
        }
    }

    #[test]
    fn faixas_da_lista_do_ffmpeg() {
        let video =
            "Input #0, matroska\n  Stream #0:0: Video: h264, yuv420p\n  Stream #0:1: Audio: aac\n";
        assert_eq!(
            ler_faixas(video),
            Some(Faixas {
                video: true,
                audio: true
            })
        );
        let mp3 = "  Stream #0:0: Audio: mp3\n  Stream #0:1: Video: mjpeg (attached pic)\n";
        assert_eq!(
            ler_faixas(mp3),
            Some(Faixas {
                video: false,
                audio: true
            })
        );
        assert_eq!(ler_faixas("texto.txt: Invalid data found"), None);
    }

    #[test]
    fn duracao_da_linha_do_ffmpeg() {
        let linha =
            |t: &str| format!("Input #0\n  Duration: {t}, start: 0.000000, bitrate: 1 kb/s");
        assert_eq!(ler_duracao(&linha("00:01:02.35")), Some(62_350));
        assert_eq!(ler_duracao(&linha("01:00:00.05")), Some(3_600_050));
        assert_eq!(ler_duracao(&linha("N/A")), None);
    }

    #[test]
    fn modelo_inexistente_vira_falta() {
        let erro =
            Programas::do_ambiente(Some(PathBuf::from("/caminho/que/nao/existe/modelo.bin")))
                .unwrap_err();
        assert!(matches!(erro, Erro::Falta(_)));
    }
}
