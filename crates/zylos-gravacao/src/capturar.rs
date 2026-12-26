//! Grava a tela e o microfone com o ffmpeg e, no Windows, anota onde a pessoa clicou.
//!
//! O teclado nunca é lido: ali passam senhas.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::midia::{drenar, falha, motivo, subir};
use crate::roteiro::Marca;
use crate::{marcas, Erro};

/// De quanto em quanto tempo o botão do mouse é olhado.
const OLHADA: Duration = Duration::from_millis(15);
/// Quanto o ffmpeg tem para fechar o arquivo depois do pedido de parar.
const FECHAR: Duration = Duration::from_secs(10);

pub struct Opcoes {
    pub ffmpeg: PathBuf,
    /// Recebe `gravacao.mkv` e `marcas.jsonl`.
    pub pasta: PathBuf,
    /// `None` grava só a tela.
    pub microfone: Option<String>,
}

/// Os microfones que o ffmpeg enxerga. Fora do Windows, só o padrão do sistema.
pub fn microfones(ffmpeg: &Path) -> Result<Vec<String>, Erro> {
    if !cfg!(windows) {
        return Ok(vec!["default".to_string()]);
    }
    let mut cmd = Command::new(ffmpeg);
    // Este pedido sempre termina com erro; a lista sai na saída de erro.
    cmd.args(["-hide_banner", "-list_devices", "true", "-f", "dshow", "-i"])
        .arg("dummy")
        .stdin(Stdio::null());
    let saida = subir(&mut cmd, "ffmpeg")?
        .wait_with_output()
        .map_err(|e| falha("ffmpeg", e.to_string()))?;
    Ok(ler_microfones(&String::from_utf8_lossy(&saida.stderr)))
}

/// Lê o stderr do ffmpeg: linhas que contêm `(audio)` com o nome entre as primeiras aspas duplas; ignora "Alternative name".
fn ler_microfones(stderr: &str) -> Vec<String> {
    let mut nomes = Vec::new();
    for linha in stderr.lines() {
        if !linha.contains("(audio)") || linha.contains("Alternative name") {
            continue;
        }
        let Some(abrir) = linha.find('"') else {
            continue;
        };
        let resto = &linha[abrir + 1..];
        let Some(fechar) = resto.find('"') else {
            continue;
        };
        let nome = &resto[..fechar];
        if !nome.is_empty() {
            nomes.push(nome.to_string());
        }
    }
    nomes
}

/// Argumentos do ffmpeg por sistema ("windows", "linux"; outro = Erro::Falta).
fn argumentos(
    sistema: &str,
    tela: &str,
    microfone: Option<&str>,
    saida: &Path,
) -> Result<Vec<OsString>, Erro> {
    let (tela, fonte_da_voz) = match sistema {
        "windows" => (
            ["gdigrab", "desktop"],
            microfone.map(|nome| ("dshow", format!("audio={nome}"))),
        ),
        "linux" => (
            ["x11grab", tela],
            microfone.map(|nome| ("pulse", nome.to_string())),
        ),
        outro => return Err(Erro::Falta(format!("ainda não gravo a tela no {outro}"))),
    };
    let mut args: Vec<OsString> = Vec::new();
    let mut por = |novos: &[&str]| args.extend(novos.iter().map(OsString::from));
    por(&["-hide_banner", "-loglevel", "error", "-nostats"]);
    por(&["-progress", "pipe:1", "-stats_period", "0.1", "-n"]);
    por(&["-f", tela[0], "-framerate", "10", "-i", tela[1]]);
    if let Some((formato, nome)) = &fonte_da_voz {
        por(&["-f", formato, "-i", nome, "-c:a", "aac"]);
    }
    por(&["-c:v", "libx264", "-preset", "ultrafast"]);
    por(&["-tune", "zerolatency", "-crf", "28", "-pix_fmt", "yuv420p"]);
    // O H.264 só aceita lados pares.
    por(&["-vf", "crop=trunc(iw/2)*2:trunc(ih/2)*2"]);
    args.push(saida.into());
    Ok(args)
}

/// Grava até `parar()` ficar verdadeiro. Devolve o número de cliques anotados.
pub fn gravar(o: &Opcoes, parar: &dyn Fn() -> bool) -> Result<usize, Erro> {
    fs::create_dir_all(&o.pasta).map_err(Erro::arquivo(&o.pasta))?;
    let saida = o.pasta.join("gravacao.mkv");
    if saida.exists() {
        return Err(Erro::Formato(format!(
            "já existe {}: escolha outra pasta",
            saida.display()
        )));
    }
    let tela = std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string());
    let mut cmd = Command::new(&o.ffmpeg);
    cmd.args(argumentos(
        std::env::consts::OS,
        &tela,
        o.microfone.as_deref(),
        &saida,
    )?)
    .stdin(Stdio::piped());
    let mut filho = subir(&mut cmd, "ffmpeg")?;
    let comeco = Arc::new(OnceLock::new());
    let andamento = filho.stdout.take().map(|cano| {
        let comeco = Arc::clone(&comeco);
        thread::spawn(move || anotar_comeco(cano, &comeco))
    });
    let erros = drenar(filho.stderr.take());

    let mut vigia = Vigia::default();
    let mut cliques: Vec<(Instant, i32, i32, Option<String>)> = Vec::new();
    let mut acabou = None;
    while acabou.is_none() && !parar() {
        if let Some((x, y, alvo)) = vigia.olhar() {
            cliques.push((Instant::now(), x, y, alvo));
        }
        acabou = filho
            .try_wait()
            .map_err(|e| falha("ffmpeg", e.to_string()))?;
        thread::sleep(OLHADA);
    }
    let morreu = acabou.is_some_and(|status| !status.success());

    // `q` manda o ffmpeg fechar o arquivo direito. Se ele já acabou, o cano está quebrado.
    if let Some(mut entrada) = filho.stdin.take() {
        let _ = entrada.write_all(b"q");
    }
    let limite = Instant::now() + FECHAR;
    while matches!(filho.try_wait(), Ok(None)) {
        if Instant::now() >= limite {
            let _ = filho.kill();
            let _ = filho.wait();
            break;
        }
        thread::sleep(OLHADA);
    }
    if let Some(andamento) = andamento {
        let _ = andamento.join();
    }
    let erros = erros.join().unwrap_or_default();

    let anotadas = comeco
        .get()
        .map(|inicio| cliques_no_video(*inicio, cliques))
        .unwrap_or_default();
    // Mesmo se o ffmpeg morreu no meio, o que foi gravado até ali fica com os cliques.
    marcas::gravar(&o.pasta.join("marcas.jsonl"), &anotadas)?;
    if morreu {
        return Err(falha("ffmpeg", motivo(&erros)));
    }
    if comeco.get().is_none() {
        return Err(falha("ffmpeg", "não gravou nenhum quadro"));
    }
    Ok(anotadas.len())
}

/// Descobre em que instante o vídeo começou, pela primeira linha de andamento com tempo gravado.
/// Continua lendo até o fim: com o cano fechado, o ffmpeg pararia de gravar.
fn anotar_comeco(cano: impl Read, comeco: &OnceLock<Instant>) {
    for linha in BufReader::new(cano).lines().map_while(Result::ok) {
        let gravado = linha
            .strip_prefix("out_time_us=")
            .and_then(|n| n.trim().parse::<u64>().ok())
            .filter(|n| *n > 0);
        if let Some(inicio) =
            gravado.and_then(|n| Instant::now().checked_sub(Duration::from_micros(n)))
        {
            let _ = comeco.set(inicio);
        }
    }
}

fn cliques_no_video(
    inicio: Instant,
    cliques: Vec<(Instant, i32, i32, Option<String>)>,
) -> Vec<Marca> {
    cliques
        .into_iter()
        .filter_map(|(quando, x, y, alvo)| {
            let em_ms = quando.checked_duration_since(inicio)?.as_millis() as u64;
            Some(Marca::Clique { em_ms, x, y, alvo })
        })
        .collect()
}

/// Avisa de cada aperto do botão esquerdo do mouse, uma vez por aperto.
#[derive(Default)]
struct Vigia {
    #[cfg(windows)]
    apertado: bool,
}

impl Vigia {
    #[cfg(windows)]
    fn olhar(&mut self) -> Option<(i32, i32, Option<String>)> {
        let agora = janela::botao_apertado();
        let novo = agora && !self.apertado;
        self.apertado = agora;
        novo.then(janela::sob_o_cursor).flatten()
    }

    #[cfg(not(windows))]
    fn olhar(&mut self) -> Option<(i32, i32, Option<String>)> {
        None
    }
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "só as consultas ao Windows abaixo, cada uma com o seu SAFETY"
)]
mod janela {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetPhysicalCursorPos, GetWindowTextW, WindowFromPhysicalPoint, GA_ROOT,
    };

    /// Só o botão do mouse: perguntar por qualquer tecla aqui anotaria senhas.
    pub fn botao_apertado() -> bool {
        // SAFETY: só consulta o estado do botão; não recebe ponteiro.
        (unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) }) < 0
    }

    /// Onde está o cursor e o título da janela debaixo dele.
    pub fn sob_o_cursor() -> Option<(i32, i32, Option<String>)> {
        let mut ponto = POINT { x: 0, y: 0 };
        // SAFETY: `ponto` é nosso e vive até o fim da chamada, que escreve só nele.
        if unsafe { GetPhysicalCursorPos(&mut ponto) } == 0 {
            return None;
        }
        // SAFETY: recebe o ponto por valor; devolve nulo se não há janela.
        let janela = unsafe { WindowFromPhysicalPoint(ponto) };
        // SAFETY: aceita janela nula ou já fechada e devolve nulo.
        let raiz = unsafe { GetAncestor(janela, GA_ROOT) };
        let mut titulo = [0u16; 256];
        // SAFETY: o tamanho passado é o do vetor; janela nula ou fechada devolve 0.
        let n = unsafe { GetWindowTextW(raiz, titulo.as_mut_ptr(), titulo.len() as i32) };
        let titulo = String::from_utf16_lossy(&titulo[..usize::try_from(n).unwrap_or(0)]);
        let titulo = titulo.trim();
        Some((
            ponto.x,
            ponto.y,
            (!titulo.is_empty()).then(|| titulo.to_string()),
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn microfones_do_stderr() {
        let stderr = "[dshow @ 000001] \"Webcam C920\" (video)\n\
            [dshow @ 000001]   Alternative name \"@device_pnp_x\"\n\
            [dshow @ 000001] \"Microfone (USB)\" (audio)\n\
            [dshow @ 000001]   Alternative name \"@device_cm_{33D9A762}\\wave_1\"\n\
            [dshow @ 000001] \"Áudio do Notebook\" (audio)\n";
        assert_eq!(
            ler_microfones(stderr),
            ["Microfone (USB)", "Áudio do Notebook"]
        );
    }

    #[test]
    fn argumentos_windows_com_microfone() {
        let args = argumentos(
            "windows",
            ":0.0",
            Some("Microfone (USB)"),
            Path::new("gravacao.mkv"),
        )
        .unwrap();
        assert!(args
            .windows(4)
            .any(|a| a == ["-f", "dshow", "-i", "audio=Microfone (USB)"]));
    }

    #[test]
    fn argumentos_windows_sem_microfone() {
        let args = argumentos("windows", ":0.0", None, Path::new("gravacao.mkv")).unwrap();
        assert!(!args.contains(&OsString::from("dshow")));
    }

    #[test]
    fn clique_de_antes_do_video_fica_de_fora() {
        let inicio = Instant::now();
        let antes = inicio - Duration::from_millis(5);
        let depois = inicio + Duration::from_millis(700);
        let marcas = cliques_no_video(inicio, vec![(antes, 1, 1, None), (depois, 2, 3, None)]);
        assert_eq!(
            marcas,
            [Marca::Clique {
                em_ms: 700,
                x: 2,
                y: 3,
                alvo: None
            }]
        );
    }

    #[test]
    fn comeco_do_video_sai_do_primeiro_andamento_com_tempo() {
        let comeco = OnceLock::new();
        let texto = "out_time_us=N/A\nout_time_us=0\nout_time_us=2000000\nout_time_us=9000000\n";
        anotar_comeco(texto.as_bytes(), &comeco);
        let atras = comeco.get().unwrap().elapsed();
        assert!(atras >= Duration::from_secs(2) && atras < Duration::from_secs(5));
    }

    #[test]
    fn argumentos_sistema_desconhecido() {
        let erro = argumentos("macos", ":0.0", None, Path::new("gravacao.mkv")).unwrap_err();
        assert!(matches!(erro, Erro::Falta(_)));
    }

    #[test]
    fn pasta_com_gravacao_existente_e_recusada() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("gravacao.mkv"), b"").unwrap();
        let o = Opcoes {
            ffmpeg: PathBuf::from("ffmpeg-inexistente"),
            pasta: dir.path().to_path_buf(),
            microfone: None,
        };
        let erro = gravar(&o, &|| false).unwrap_err();
        assert!(matches!(erro, Erro::Formato(_)));
    }
}
