//! Gravar a tela pelo app e fazer dali um guia com prints (65.17).
//!
//! A gravação só começa com uma pessoa: o comando pergunta num diálogo do sistema e recusa se um
//! agente está controlando o computador. Os comandos que mexem numa gravação são um por vez.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, UNIX_EPOCH};

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use zylos_gravacao::capturar::{self, Ordem};
use zylos_gravacao::guia::Guia;
use zylos_gravacao::midia::{self, Programas};
use zylos_gravacao::processar::{processar, Pedido};
use zylos_gravacao::tarja::{self, Area, Conferencia};
use zylos_gravacao::Erro;

/// Quanto o ffmpeg tem para fechar o vídeo quando o app fecha.
const FECHAR: Duration = Duration::from_secs(12);
/// Quanto o Word ou o LibreOffice tem para fazer o PDF.
const LIMITE_PDF: Duration = Duration::from_secs(180);

/// O que está acontecendo, para a tela.
#[derive(Debug, Clone, Serialize)]
pub struct Estado {
    /// "parada", "gravando", "pausada", "fechando" ou "trabalhando".
    pub fase: &'static str,
    pub nome: Option<String>,
    /// Gravados, sem contar as pausas.
    pub segundos: u64,
    pub trabalho: Option<String>,
    pub erro: Option<String>,
}

/// Uma gravação guardada, para a lista.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub nome: String,
    pub quando: u64,
    pub tem_roteiro: bool,
    pub tem_word: bool,
    pub tem_pdf: bool,
}

/// Resultado de montar: a conferência, se o tesseract existiu, e o aviso, se faltou.
#[derive(Debug, Clone, Serialize)]
pub struct Montado {
    pub conferencia: Option<Conferencia>,
    pub aviso: Option<String>,
}

/// Uma gravação aberta para a tela.
#[derive(Debug, Clone, Serialize)]
pub struct Aberta {
    pub guia: Option<Guia>,
    pub roteiro: String,
    pub fotos: Vec<String>,
    pub sem_conferir: Vec<String>,
    pub duracao_ms: u64,
}

/// Pausa ou volta a gravar.
pub fn atalho_pausa() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::F9)
}

/// Termina a gravação.
pub fn atalho_parada() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::F10)
}

/// Nome de pasta a partir do que a pessoa digitou: letras, números, espaço, `-` e `_`, até 60.
fn nome_pasta(texto: &str) -> String {
    let limpo: String = texto
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_".contains(c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    let junto = limpo.split_whitespace().collect::<Vec<_>>().join(" ");
    let nome: String = junto.chars().take(60).collect();
    let nome = nome.trim_end();
    let maiusculo = nome.to_ascii_uppercase();
    // Nomes que o Windows guarda para si.
    let reservado = matches!(maiusculo.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|p| {
            maiusculo
                .strip_prefix(p)
                .is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()))
        });
    match nome {
        "" => "Gravação".to_string(),
        _ if reservado => format!("{nome}-1"),
        _ => nome.to_string(),
    }
}

/// O nome do arquivo de "foto-001.png" ou "fotos/foto-001.png"; `None` para qualquer outra coisa.
fn nome_da_foto(arquivo: &str) -> Option<&str> {
    let nome = arquivo.strip_prefix("fotos/").unwrap_or(arquivo);
    let digitos = nome.strip_prefix("foto-")?.strip_suffix(".png")?;
    (!digitos.is_empty() && digitos.chars().all(|c| c.is_ascii_digit())).then_some(nome)
}

/// Pasta de uma gravação, filha direta de `gravacoes`, sem atalho.
fn pasta_de(gravacoes: &Path, nome: &str) -> Result<PathBuf, String> {
    // O " 2" de um nome repetido pode passar dos 60, por isso a comparação é por caractere.
    let so_nome = nome
        .chars()
        .all(|c| c.is_alphanumeric() || "-_ ".contains(c));
    if nome.trim().is_empty() || !so_nome {
        return Err(format!("nome de gravação inválido: {nome}"));
    }
    let pasta = gravacoes.join(nome);
    match fs::symlink_metadata(&pasta) {
        Ok(m) if m.is_dir() => Ok(pasta),
        Ok(_) => Err(format!("{nome} não é uma pasta")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("gravação não encontrada: {nome}"))
        }
        Err(e) => Err(format!("não deu para ler {nome}: {e}")),
    }
}

struct Dentro {
    fase: &'static str,
    nome: Option<String>,
    trabalho: Option<String>,
    erro: Option<String>,
    ordem: Ordem,
    /// Tempo gravado até a última pausa, e desde quando grava agora.
    gravado: Duration,
    desde: Option<Instant>,
}

/// A gravação em andamento, se há uma, e a pasta das que já foram feitas.
pub struct Gravador {
    pasta: PathBuf,
    dentro: Mutex<Dentro>,
    cancelar: AtomicBool,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Gravador {
    pub fn novo(pasta: PathBuf) -> Self {
        Gravador {
            pasta,
            dentro: Mutex::new(Dentro {
                fase: "parada",
                nome: None,
                trabalho: None,
                erro: None,
                ordem: Ordem::Parar,
                gravado: Duration::ZERO,
                desde: None,
            }),
            cancelar: AtomicBool::new(false),
            thread: Mutex::new(None),
        }
    }

    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn estado(&self) -> Estado {
        let d = self.dentro();
        let agora = d.desde.map_or(Duration::ZERO, |i| i.elapsed());
        Estado {
            fase: d.fase,
            nome: d.nome.clone(),
            segundos: (d.gravado + agora).as_secs(),
            trabalho: d.trabalho.clone(),
            erro: d.erro.clone(),
        }
    }

    /// Só vale com uma gravação em andamento; depois do pedido de parar, nada mais muda.
    fn mandar(&self, ordem: Ordem) {
        let mut d = self.dentro();
        if !matches!(d.fase, "gravando" | "pausada") || d.ordem == ordem {
            return;
        }
        d.ordem = ordem;
        if let Some(desde) = d.desde.take() {
            d.gravado += desde.elapsed();
        }
        d.fase = match ordem {
            Ordem::Gravar => {
                d.desde = Some(Instant::now());
                "gravando"
            }
            Ordem::Pausar => "pausada",
            Ordem::Parar => "fechando",
        };
    }

    /// O atalho de pausa.
    pub fn alternar_pausa(&self) {
        let pausada = self.dentro().ordem == Ordem::Pausar;
        self.mandar(if pausada {
            Ordem::Gravar
        } else {
            Ordem::Pausar
        });
    }

    /// Termina a gravação ou cancela o trabalho em andamento.
    pub fn parar(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
        self.mandar(Ordem::Parar);
    }

    /// Na saída do app: sem esperar, o ffmpeg deixaria o vídeo sem fechar.
    pub fn encerrar(&self) {
        self.parar();
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        let limite = Instant::now() + FECHAR;
        while thread.as_ref().is_some_and(|t| !t.is_finished()) && Instant::now() < limite {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Marca um trabalho em andamento; ao cair, libera.
struct Trabalho(Arc<Gravador>);

impl Trabalho {
    fn novo(gravador: &Arc<Gravador>, rotulo: &str) -> Result<Self, String> {
        let mut d = gravador.dentro();
        if d.fase != "parada" {
            return Err("espere terminar o que está em andamento".to_string());
        }
        d.fase = "trabalhando";
        d.trabalho = Some(rotulo.to_string());
        d.erro = None;
        gravador.cancelar.store(false, Ordering::Relaxed);
        Ok(Trabalho(Arc::clone(gravador)))
    }

    fn cancelado(&self) -> bool {
        self.0.cancelar.load(Ordering::Relaxed)
    }
}

impl Drop for Trabalho {
    fn drop(&mut self) {
        let mut d = self.0.dentro();
        // `gravacao_comecar` troca a fase com a vez ainda na mão.
        if d.fase == "trabalhando" {
            d.fase = "parada";
        }
        d.trabalho = None;
    }
}

/// Roda `f` fora da janela, com a pasta conferida.
async fn ler<T: Send + 'static>(
    gravador: &Gravador,
    nome: &str,
    f: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let pasta = pasta_de(&gravador.pasta, nome)?;
    tauri::async_runtime::spawn_blocking(move || f(&pasta))
        .await
        .map_err(|e| e.to_string())?
}

/// Como [`ler`], para o que muda a gravação: um trabalho por vez.
async fn mudar<T: Send + 'static>(
    gravador: &Arc<Gravador>,
    nome: &str,
    rotulo: &str,
    f: impl FnOnce(&Path, &dyn Fn() -> bool) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let trabalho = Trabalho::novo(gravador, rotulo)?;
    ler(gravador, nome, move |pasta| {
        f(pasta, &|| trabalho.cancelado())
    })
    .await
}

/// Pergunta num diálogo do sistema, que um bot não alcança pela tela do app.
async fn confirmar<R: Runtime>(
    app: &AppHandle<R>,
    titulo: &str,
    texto: &str,
    sim: &str,
) -> Result<bool, String> {
    let dialogo =
        app.dialog()
            .message(texto)
            .title(titulo)
            .buttons(MessageDialogButtons::OkCancelCustom(
                sim.to_string(),
                "Cancelar".to_string(),
            ));
    tauri::async_runtime::spawn_blocking(move || dialogo.blocking_show())
        .await
        .map_err(|e| e.to_string())
}

fn avisar<R: Runtime>(app: &AppHandle<R>, texto: &str) {
    let _ = app
        .notification()
        .builder()
        .title("Zylos")
        .body(texto)
        .show();
}

/// O endereço que a tela põe na imagem.
fn em_endereco(png: &[u8]) -> String {
    let corpo = base64::engine::general_purpose::STANDARD.encode(png);
    format!("data:image/png;base64,{corpo}")
}

fn texto_do_erro(e: Erro) -> String {
    e.to_string()
}

#[tauri::command]
pub fn gravacao_estado(gravador: State<'_, Arc<Gravador>>) -> Estado {
    gravador.estado()
}

#[tauri::command]
pub async fn gravacao_microfones() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| capturar::microfones(&midia::achar_ffmpeg()))
        .await
        .map_err(|e| e.to_string())?
        .map_err(texto_do_erro)
}

/// As gravações guardadas, da mais nova para a mais antiga.
#[tauri::command]
pub fn gravacoes(gravador: State<'_, Arc<Gravador>>) -> Vec<Item> {
    let em_andamento = gravador.estado().nome;
    let mut itens: Vec<Item> = fs::read_dir(&gravador.pasta)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entrada| {
            let nome = entrada.file_name().into_string().ok()?;
            let pasta = pasta_de(&gravador.pasta, &nome).ok()?;
            let video = fs::metadata(pasta.join("gravacao.mkv")).ok()?;
            let quando = video.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some(Item {
                quando: quando.as_secs(),
                tem_roteiro: pasta.join("roteiro.md").is_file(),
                tem_word: pasta.join("guia.docx").is_file(),
                tem_pdf: pasta.join("guia.pdf").is_file(),
                nome,
            })
        })
        .filter(|item| em_andamento.as_ref() != Some(&item.nome))
        .collect();
    itens.sort_by_key(|i| std::cmp::Reverse(i.quando));
    itens
}

/// Pergunta e começa a gravar. Devolve o nome da gravação, ou `None` se a pessoa desistiu.
#[tauri::command]
pub async fn gravacao_comecar<R: Runtime>(
    app: AppHandle<R>,
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    microfone: Option<String>,
) -> Result<Option<String>, String> {
    let gravador = gravador.inner().clone();
    // Segura a vez enquanto o diálogo está aberto.
    let vez = Trabalho::novo(&gravador, "começar")?;
    if app
        .try_state::<Arc<crate::computador::Controle>>()
        .is_some_and(|c| c.em_uso())
    {
        return Err("um agente está controlando o computador; espere ele terminar".to_string());
    }
    let texto = "Tudo o que aparecer em todas as telas entra no vídeo.\n\n\
                 Antes de senha ou dado de cliente, pause com Ctrl+Shift+F9. \
                 Para terminar, Ctrl+Shift+F10.\n\n\
                 Os arquivos ficam só neste computador.";
    if !confirmar(&app, "Gravar a tela agora?", texto, "Gravar").await? {
        return Ok(None);
    }
    let base = nome_pasta(&nome);
    let nome = std::iter::once(base.clone())
        .chain((2..).map(|n| format!("{base} {n}")))
        .find(|nome| !gravador.pasta.join(nome).exists())
        .unwrap_or(base);
    let atalhos = [atalho_pausa(), atalho_parada()];
    if let Err(e) = app.global_shortcut().register_multiple(atalhos) {
        let _ = app.global_shortcut().unregister_multiple(atalhos);
        // Sem o atalho não há como pausar antes de uma senha com outra janela na frente.
        return Err(format!("outro programa já usa Ctrl+Shift+F9 ou F10: {e}"));
    }
    let opcoes = capturar::Opcoes {
        ffmpeg: midia::achar_ffmpeg(),
        pasta: gravador.pasta.join(&nome),
        microfone,
        ignorar_janela: Some("Zylos".to_string()),
    };
    {
        let mut d = gravador.dentro();
        d.fase = "gravando";
        d.nome = Some(nome.clone());
        d.ordem = Ordem::Gravar;
        d.gravado = Duration::ZERO;
        d.desde = Some(Instant::now());
    }
    drop(vez);
    avisar(&app, "Gravando a tela.");
    let dono = Arc::clone(&gravador);
    let thread = std::thread::spawn(move || {
        let resultado = capturar::gravar(&opcoes, &|| dono.dentro().ordem);
        let _ = app.global_shortcut().unregister_multiple(atalhos);
        let erro = resultado.err().map(texto_do_erro);
        match &erro {
            None => avisar(
                &app,
                "Gravação pronta. Abra os Documentos para fazer o guia.",
            ),
            Some(e) => avisar(&app, &format!("A gravação parou: {e}")),
        }
        let mut d = dono.dentro();
        d.fase = "parada";
        d.nome = None;
        d.desde = None;
        d.erro = erro;
    });
    *gravador.thread.lock().unwrap_or_else(|e| e.into_inner()) = Some(thread);
    Ok(Some(nome))
}

/// "pausar", "continuar" ou "parar"; "parar" também cancela o trabalho em andamento.
#[tauri::command]
pub fn gravacao_ordem(gravador: State<'_, Arc<Gravador>>, ordem: String) -> Result<(), String> {
    match ordem.as_str() {
        "pausar" => gravador.mandar(Ordem::Pausar),
        "continuar" => gravador.mandar(Ordem::Gravar),
        "parar" => gravador.parar(),
        _ => return Err(format!("ordem desconhecida: {ordem}")),
    }
    Ok(())
}

/// Transcreve, tira os prints, faz o rascunho do guia e cobre os dados sigilosos dos prints.
#[tauri::command]
pub async fn gravacao_montar(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    titulo: String,
    nomes: Vec<String>,
) -> Result<Montado, String> {
    mudar(gravador.inner(), &nome, "montar", move |pasta, parar| {
        if !pasta.join("roteiro.md").is_file() {
            let pedido = Pedido {
                entrada: pasta,
                saida: pasta,
                titulo: &titulo,
            };
            let programas = Programas::do_ambiente(None).map_err(texto_do_erro)?;
            processar(&pedido, &programas, parar).map_err(texto_do_erro)?;
        }
        match tarja::conferir(&tarja::achar_tesseract(), pasta, &nomes, parar) {
            Ok(feito) => Ok(Montado {
                conferencia: Some(feito),
                aviso: None,
            }),
            // O guia sai do mesmo jeito, e a pessoa confere os prints olhando.
            Err(Erro::Falta(falta)) => Ok(Montado {
                conferencia: None,
                aviso: Some(falta),
            }),
            Err(e) => Err(texto_do_erro(e)),
        }
    })
    .await
}

#[tauri::command]
pub async fn gravacao_abrir(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
) -> Result<Aberta, String> {
    ler(gravador.inner(), &nome, |pasta| {
        let tem_guia = pasta.join("guia.json").is_file();
        let tem_fotos = pasta.join("fotos").is_dir();
        let (fotos, sem_conferir) = if tem_fotos {
            (
                tarja::nomes_das_fotos(pasta).map_err(texto_do_erro)?,
                tarja::sem_conferir(pasta).map_err(texto_do_erro)?,
            )
        } else {
            (Vec::new(), Vec::new())
        };
        Ok(Aberta {
            guia: tem_guia
                .then(|| Guia::ler(pasta))
                .transpose()
                .map_err(texto_do_erro)?,
            roteiro: fs::read_to_string(pasta.join("roteiro.md")).unwrap_or_default(),
            fotos: fotos.iter().map(|f| format!("fotos/{f}")).collect(),
            sem_conferir: sem_conferir.iter().map(|f| format!("fotos/{f}")).collect(),
            duracao_ms: midia::duracao(&midia::achar_ffmpeg(), &pasta.join("gravacao.mkv"))
                .map_err(texto_do_erro)?,
        })
    })
    .await
}

#[tauri::command]
pub async fn gravacao_foto(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    arquivo: String,
) -> Result<String, String> {
    ler(gravador.inner(), &nome, move |pasta| {
        let foto = nome_da_foto(&arquivo).ok_or("foto desconhecida")?;
        let png = fs::read(pasta.join("fotos").join(foto))
            .map_err(|e| format!("não consegui ler {foto}: {e}"))?;
        Ok(em_endereco(&png))
    })
    .await
}

/// Um quadro do vídeo, para a pessoa escolher onde cortar.
#[tauri::command]
pub async fn gravacao_quadro(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    em_ms: u64,
) -> Result<String, String> {
    ler(gravador.inner(), &nome, move |pasta| {
        let mut cmd = std::process::Command::new(midia::achar_ffmpeg());
        cmd.args(["-hide_banner", "-loglevel", "error", "-ss"])
            .arg(format!("{}.{:03}", em_ms / 1000, em_ms % 1000))
            .arg("-i")
            .arg(pasta.join("gravacao.mkv"))
            .args(["-frames:v", "1", "-vf", "scale='min(640,iw)':-2"])
            .args(["-c:v", "png", "-f", "image2pipe", "-"]);
        let (png, _) = midia::rodar(cmd, "ffmpeg", &|| false).map_err(texto_do_erro)?;
        if png.is_empty() {
            return Err("o vídeo acaba antes desse tempo".to_string());
        }
        Ok(em_endereco(&png))
    })
    .await
}

#[tauri::command]
pub async fn gravacao_cobrir(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    arquivo: String,
    areas: Vec<Area>,
) -> Result<(), String> {
    mudar(gravador.inner(), &nome, "cobrir", move |pasta, _| {
        let foto = nome_da_foto(&arquivo).ok_or("foto desconhecida")?;
        tarja::cobrir(pasta, foto, &areas).map_err(texto_do_erro)
    })
    .await
}

#[tauri::command]
pub async fn gravacao_conferir(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    nomes: Vec<String>,
) -> Result<Conferencia, String> {
    mudar(gravador.inner(), &nome, "conferir", move |pasta, parar| {
        tarja::conferir(&tarja::achar_tesseract(), pasta, &nomes, parar).map_err(texto_do_erro)
    })
    .await
}

/// A pessoa olhou os prints e disse que podem sair como estão.
#[tauri::command]
pub async fn gravacao_aceitar_fotos(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
) -> Result<(), String> {
    mudar(gravador.inner(), &nome, "aceitar", |pasta, _| {
        tarja::aceitar(pasta).map_err(texto_do_erro)
    })
    .await
}

/// Tira um trecho do vídeo. Devolve a nova duração, ou `None` se a pessoa desistiu.
#[tauri::command]
pub async fn gravacao_cortar<R: Runtime>(
    app: AppHandle<R>,
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    de_ms: u64,
    ate_ms: u64,
) -> Result<Option<u64>, String> {
    let texto = "O trecho some do vídeo de vez, e o texto, os prints e o guia precisam ser \
                 montados de novo.";
    if !confirmar(&app, "Cortar este trecho?", texto, "Cortar").await? {
        return Ok(None);
    }
    mudar(gravador.inner(), &nome, "cortar", move |pasta, parar| {
        zylos_gravacao::cortar::cortar(&midia::achar_ffmpeg(), pasta, de_ms, ate_ms, parar)
            .map(Some)
            .map_err(texto_do_erro)
    })
    .await
}

/// O texto da gravação sem os dados sigilosos: é o que pode ir para um bot.
#[tauri::command]
pub async fn gravacao_texto(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    nomes: Vec<String>,
) -> Result<String, String> {
    ler(gravador.inner(), &nome, move |pasta| {
        fs::read_to_string(pasta.join("roteiro.md"))
            .map(|texto| tarja::no_texto(&texto, &nomes))
            .map_err(|e| format!("não consegui ler o roteiro: {e}"))
    })
    .await
}

#[tauri::command]
pub async fn gravacao_salvar_guia(
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    guia: Guia,
) -> Result<(), String> {
    mudar(gravador.inner(), &nome, "salvar", move |pasta, _| {
        guia.validar(pasta)
            .and_then(|()| guia.gravar(pasta))
            .map_err(texto_do_erro)
    })
    .await
}

/// Faz o Word e, se pedido, o PDF, e mostra o arquivo na pasta. O texto que volta é o motivo de o
/// PDF não ter saído.
#[tauri::command]
pub async fn gravacao_documento<R: Runtime>(
    app: AppHandle<R>,
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
    nomes: Vec<String>,
    pdf: bool,
) -> Result<Option<String>, String> {
    let (pronto, aviso) = mudar(gravador.inner(), &nome, "documento", move |pasta, _| {
        if !tarja::sem_conferir(pasta)
            .map_err(texto_do_erro)?
            .is_empty()
        {
            return Err("confira os prints antes".to_string());
        }
        let mut guia = Guia::ler(pasta).map_err(texto_do_erro)?;
        guia.sem_sigilo(&nomes);
        guia.gravar(pasta).map_err(texto_do_erro)?;
        let docx = guia.word(pasta).map_err(texto_do_erro)?;
        // Um PDF antigo mostraria o texto e os prints de antes.
        let destino = pasta.join("guia.pdf");
        let _ = fs::remove_file(&destino);
        if !pdf {
            return Ok((docx, None));
        }
        let conversores = zylos_word::pdf::conversores(&|nome| std::env::var(nome).ok());
        let feito = zylos_word::pdf::para_pdf(&docx, &conversores, LIMITE_PDF)
            .and_then(|(bytes, _)| Ok(fs::write(&destino, bytes)?));
        Ok(match feito {
            Ok(()) => (destino, None),
            Err(e) => (docx, Some(format!("{e:#}"))),
        })
    })
    .await?;
    let _ = app.opener().reveal_item_in_dir(&pronto);
    Ok(aviso)
}

/// Apaga a gravação inteira. `false` se a pessoa desistiu.
#[tauri::command]
pub async fn gravacao_apagar<R: Runtime>(
    app: AppHandle<R>,
    gravador: State<'_, Arc<Gravador>>,
    nome: String,
) -> Result<bool, String> {
    let titulo = format!("Apagar \"{nome}\"?");
    let texto = "O vídeo, os prints e o guia somem de vez.";
    if !confirmar(&app, &titulo, texto, "Apagar").await? {
        return Ok(false);
    }
    mudar(gravador.inner(), &nome, "apagar", |pasta, _| {
        fs::remove_dir_all(pasta).map_err(|e| format!("não consegui apagar: {e}"))
    })
    .await?;
    Ok(true)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_vira_pasta_que_o_windows_aceita() {
        for (texto, pasta) in [
            ("a/b\\c", "a b c"),
            ("  ..\\x: ", "x"),
            ("   ", "Gravação"),
            ("con", "con-1"),
            ("LPT1", "LPT1-1"),
            ("Emitir nota no café", "Emitir nota no café"),
        ] {
            assert_eq!(nome_pasta(texto), pasta);
        }
        assert_eq!(nome_pasta(&"a".repeat(70)).len(), 60);
    }

    #[test]
    fn so_foto_da_gravacao_tem_nome() {
        assert_eq!(nome_da_foto("fotos/foto-003.png"), Some("foto-003.png"));
        for ruim in [
            "foto-.png",
            "../foto-1.png",
            "fotos/foto-1.png/x",
            "foto-01.jpg",
        ] {
            assert_eq!(nome_da_foto(ruim), None);
        }
    }

    #[test]
    fn pasta_so_dentro_das_gravacoes() {
        let base = tempfile::tempdir().unwrap();
        fs::create_dir(base.path().join("real")).unwrap();
        assert!(pasta_de(base.path(), "real").is_ok());
        for ruim in ["..", "", " ", "real/..", "nada"] {
            assert!(pasta_de(base.path(), ruim).is_err(), "{ruim}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(base.path().join("real"), base.path().join("atalho"))
                .unwrap();
            assert!(pasta_de(base.path(), "atalho").is_err());
        }
    }

    #[test]
    fn um_trabalho_por_vez_e_a_pausa_nao_conta_tempo() {
        let g = Arc::new(Gravador::novo(std::env::temp_dir()));
        let primeiro = Trabalho::novo(&g, "montar").unwrap();
        assert!(Trabalho::novo(&g, "cortar").is_err());
        g.parar();
        assert!(primeiro.cancelado());
        drop(primeiro);
        // Um pedido de parar antigo não cancela o próximo trabalho.
        assert!(!Trabalho::novo(&g, "cortar").unwrap().cancelado());

        g.mandar(Ordem::Pausar);
        assert_eq!(g.estado().fase, "parada");
        {
            let mut d = g.dentro();
            d.fase = "gravando";
            d.ordem = Ordem::Gravar;
            d.desde = Instant::now().checked_sub(Duration::from_secs(5));
        }
        g.alternar_pausa();
        assert_eq!((g.estado().fase, g.estado().segundos), ("pausada", 5));
        assert!(g.dentro().desde.is_none());
        g.alternar_pausa();
        assert_eq!(g.estado().fase, "gravando");
        g.parar();
        g.alternar_pausa();
        assert_eq!(g.estado().fase, "fechando");
    }
}
