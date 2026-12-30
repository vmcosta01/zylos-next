//! Grava a tela e o microfone com o ffmpeg e, no Windows, anota onde a pessoa clicou.
//!
//! O teclado nunca é lido: ali passam senhas. Na pausa, nada é gravado: o trecho
//! fecha e um novo começa quando a gravação volta.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::midia::{drenar, duracao, falha, motivo, rodar, subir};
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
    /// Cliques numa janela com este título não são anotados (é a janela do próprio programa).
    pub ignorar_janela: Option<String>,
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
    stderr
        .lines()
        .filter(|linha| linha.contains("(audio)") && !linha.contains("Alternative name"))
        .filter_map(|linha| {
            linha
                .split('"')
                .nth(1)
                .filter(|_| linha.matches('"').count() >= 2)
        })
        .filter(|nome| !nome.is_empty())
        .map(str::to_string)
        .collect()
}

/// Argumentos do ffmpeg por sistema ("windows", "linux"; outro = Erro::Falta).
fn argumentos(sistema: &str, microfone: Option<&str>, saida: &Path) -> Result<Vec<OsString>, Erro> {
    let (tela, fonte_da_voz) = match sistema {
        "windows" => (
            ["gdigrab", "desktop"],
            microfone.map(|nome| ("dshow", format!("audio={nome}"))),
        ),
        "linux" => (
            // Sem nome, o ffmpeg usa a tela do DISPLAY.
            ["x11grab", ""],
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

/// O que a pessoa quer agora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ordem {
    Gravar,
    Pausar,
    Parar,
}

/// Grava enquanto a ordem for `Gravar`. Devolve o número de cliques anotados.
pub fn gravar(o: &Opcoes, ordem: &dyn Fn() -> Ordem) -> Result<usize, Erro> {
    fs::create_dir_all(&o.pasta).map_err(Erro::arquivo(&o.pasta))?;
    for nome in ["gravacao.mkv", "trecho-001.mkv"] {
        let saida = o.pasta.join(nome);
        if saida.exists() {
            return Err(Erro::Formato(format!(
                "já existe {}: escolha outra pasta",
                saida.display()
            )));
        }
    }
    let mut vigia = Vigia::default();
    let mut anotadas = Vec::new();
    let mut trechos = Vec::new();
    let mut gravado_ms = 0;
    let mut quebra = None;
    while quebra.is_none() {
        match ordem() {
            Ordem::Parar => break,
            Ordem::Pausar => {
                thread::sleep(OLHADA);
                continue;
            }
            Ordem::Gravar => {}
        }
        let caminho = o.pasta.join(format!("trecho-{:03}.mkv", trechos.len() + 1));
        let trecho = match gravar_trecho(o, &caminho, &mut vigia, ordem) {
            Ok(trecho) => trecho,
            Err(e) => {
                quebra = Some(e);
                break;
            }
        };
        quebra = trecho.quebra.map(|motivo| falha("ffmpeg", motivo));
        let Some(inicio) = trecho.inicio else {
            let _ = fs::remove_file(&caminho);
            continue;
        };
        anotadas.extend(cliques_no_video(inicio, gravado_ms, trecho.cliques));
        match duracao(&o.ffmpeg, &caminho) {
            Ok(ms) => gravado_ms += ms,
            // Sem a duração, os cliques do próximo trecho cairiam no lugar errado.
            Err(e) => quebra = quebra.or(Some(e)),
        }
        trechos.push(caminho);
    }
    // Mesmo se algo falhou no meio, o que foi gravado até ali fica com os cliques.
    marcas::gravar(&o.pasta.join("marcas.jsonl"), &anotadas)?;
    if !trechos.is_empty() {
        juntar(o, &trechos)?;
    }
    if let Some(erro) = quebra {
        return Err(erro);
    }
    if trechos.is_empty() {
        return Err(falha("ffmpeg", "não gravou nenhum quadro"));
    }
    Ok(anotadas.len())
}

/// Um pedaço da gravação, entre duas pausas.
struct Pedaco {
    /// Quando o vídeo começou; `None` se nenhum quadro foi gravado.
    inicio: Option<Instant>,
    cliques: Vec<(Instant, i32, i32, Option<String>)>,
    /// Por que o ffmpeg acabou sem ninguém pedir.
    quebra: Option<String>,
}

/// Grava um trecho até a ordem deixar de ser `Gravar` ou o ffmpeg acabar.
fn gravar_trecho(
    o: &Opcoes,
    caminho: &Path,
    vigia: &mut Vigia,
    ordem: &dyn Fn() -> Ordem,
) -> Result<Pedaco, Erro> {
    let mut cmd = Command::new(&o.ffmpeg);
    cmd.args(argumentos(
        std::env::consts::OS,
        o.microfone.as_deref(),
        caminho,
    )?)
    .stdin(Stdio::piped());
    let mut filho = subir(&mut cmd, "ffmpeg")?;
    let comeco = Arc::new(OnceLock::new());
    let andamento = filho.stdout.take().map(|cano| {
        let comeco = Arc::clone(&comeco);
        thread::spawn(move || anotar_comeco(cano, &comeco))
    });
    let erros = drenar(filho.stderr.take());

    let mut cliques = Vec::new();
    let mut acabou = None;
    while acabou.is_none() && ordem() == Ordem::Gravar {
        if let Some((x, y, alvo)) = vigia.olhar() {
            if o.ignorar_janela.is_none() || o.ignorar_janela != alvo {
                cliques.push((Instant::now(), x, y, alvo));
            }
        }
        acabou = filho
            .try_wait()
            // Sem isto o ffmpeg seguiria gravando a tela sozinho.
            .inspect_err(|_| drop(filho.kill()))
            .map_err(|e| falha("ffmpeg", e.to_string()))?;
        thread::sleep(OLHADA);
    }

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
    Ok(Pedaco {
        inicio: comeco.get().copied(),
        cliques,
        quebra: acabou.map(|_| motivo(&erros)),
    })
}

/// Junta os trechos em `gravacao.mkv`, sem comprimir de novo.
fn juntar(o: &Opcoes, trechos: &[PathBuf]) -> Result<(), Erro> {
    let destino = o.pasta.join("gravacao.mkv");
    if let [unico] = trechos {
        return fs::rename(unico, &destino).map_err(Erro::arquivo(unico));
    }
    let lista = o.pasta.join("trechos.txt");
    // O ffmpeg procura cada nome ao lado da lista.
    let nomes: String = (1..=trechos.len())
        .map(|n| format!("file 'trecho-{n:03}.mkv'\n"))
        .collect();
    fs::write(&lista, nomes).map_err(Erro::arquivo(&lista))?;
    let mut cmd = Command::new(&o.ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-n"])
        .args(["-f", "concat", "-i"])
        .arg(&lista)
        .args(["-c", "copy"])
        .arg(&destino);
    rodar(cmd, "ffmpeg", &|| false)?;
    for sobra in trechos.iter().chain([&lista]) {
        let _ = fs::remove_file(sobra);
    }
    Ok(())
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

/// Os cliques do trecho que começou em `inicio`, com `antes_ms` de vídeo já gravado antes dele.
fn cliques_no_video(
    inicio: Instant,
    antes_ms: u64,
    cliques: Vec<(Instant, i32, i32, Option<String>)>,
) -> Vec<Marca> {
    cliques
        .into_iter()
        .filter_map(|(quando, x, y, alvo)| {
            let em_ms = quando.checked_duration_since(inicio)?.as_millis() as u64 + antes_ms;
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
        GetAncestor, GetPhysicalCursorPos, GetSystemMetrics, GetWindowTextW,
        WindowFromPhysicalPoint, GA_ROOT, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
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
        // O vídeo começa no canto da tela virtual, não no canto da tela principal.
        // SAFETY: só consulta métricas do sistema; não recebe ponteiro.
        let origem_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        // SAFETY: só consulta métricas do sistema; não recebe ponteiro.
        let origem_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
        Some((
            ponto.x - origem_x,
            ponto.y - origem_y,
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
        let args = argumentos("windows", None, Path::new("gravacao.mkv")).unwrap();
        assert!(!args.contains(&OsString::from("dshow")));
    }

    #[test]
    fn clique_de_antes_do_video_fica_de_fora() {
        let inicio = Instant::now();
        let antes = inicio - Duration::from_millis(5);
        let depois = inicio + Duration::from_millis(700);
        let marcas = cliques_no_video(inicio, 300, vec![(antes, 1, 1, None), (depois, 2, 3, None)]);
        assert_eq!(
            marcas,
            [Marca::Clique {
                em_ms: 1000,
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
        let erro = argumentos("macos", None, Path::new("gravacao.mkv")).unwrap_err();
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
            ignorar_janela: None,
        };
        let erro = gravar(&o, &|| Ordem::Parar).unwrap_err();
        assert!(matches!(erro, Erro::Formato(_)));
    }

    /// Um "ffmpeg" de mentira que grava um trecho e some do disco quando perguntam a duração.
    #[cfg(target_os = "linux")]
    #[test]
    fn trecho_que_falha_nao_leva_os_anteriores() {
        let dir = tempdir().unwrap();
        let ffmpeg = dir.path().join("ffmpeg");
        // O `sh` cria o arquivo: aberto por este processo, ele daria "Text file busy".
        let criar = r#"cat > "$0" <<'FIM'
#!/bin/sh
for ultimo in "$@"; do :; done
case "$*" in
*x11grab*) echo video > "$ultimo"; echo out_time_us=1000; head -c 1 > /dev/null ;;
*) rm "$0"; echo "  Duration: 00:00:02.00, start: 0" >&2; exit 1 ;;
esac
FIM
chmod +x "$0""#;
        let feito = Command::new("sh").args(["-c", criar]).arg(&ffmpeg).status();
        assert!(feito.unwrap().success());
        let pasta = dir.path().join("aula");
        let o = Opcoes {
            ffmpeg,
            pasta: pasta.clone(),
            microfone: None,
            ignorar_janela: None,
        };
        let voltas = std::cell::Cell::new(0);
        let erro = gravar(&o, &|| {
            voltas.set(voltas.get() + 1);
            // Uma pausa depois de alguns quadros; na volta, o ffmpeg já não existe.
            if voltas.get() == 20 {
                Ordem::Pausar
            } else {
                Ordem::Gravar
            }
        })
        .unwrap_err();
        assert!(matches!(erro, Erro::Falta(_)), "{erro:?}");
        assert!(pasta.join("gravacao.mkv").is_file());
        assert!(pasta.join("marcas.jsonl").is_file());
    }
}
