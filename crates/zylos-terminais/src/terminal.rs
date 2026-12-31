//! Um PTY vivo: o programa roda dentro, a saída fica guardada e o estado vem do manifesto.

use crate::comando::Casca;
use crate::estado::{Detector, Estado, Manifesto};
use crate::firme::Firme;
use crate::marcas::{LeitorDeMarcas, Situacao};
use crate::saida::Saida;
use crate::tela::Tela;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Bytes guardados da saída de cada terminal.
const LIMITE: usize = 1024 * 1024;

/// Pedido de abertura de um terminal.
pub struct Pedido {
    pub programa: String,
    pub args: Vec<String>,
    pub pasta: std::path::PathBuf,
    pub env: Vec<(String, String)>,
    pub linhas: u16,
    pub colunas: u16,
}

/// O que um comando de [`Terminal::rodar`] deixou.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Resultado {
    /// `false`: passou do prazo e segue rodando no terminal.
    pub terminou: bool,
    pub codigo: Option<i32>,
    pub pasta: Option<String>,
    pub saida: String,
    /// O começo da saída já tinha saído da memória do terminal.
    pub perdeu: bool,
}

/// Resumo de um terminal para o painel.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Info {
    pub id: String,
    pub programa: String,
    pub pasta: String,
    pub manifesto: String,
    pub estado: Estado,
    pub fim: u64,
    pub codigo_saida: Option<i32>,
    pub criado_em_s: u64,
    /// Pasta atual, se o shell avisou por marca 633.
    pub pasta_atual: Option<String>,
    /// Código do último comando, se o shell avisou por marca 633.
    pub ultimo_codigo: Option<i32>,
    /// `Some(true)` rodando, `Some(false)` livre, `None` sem aviso ainda.
    pub ocupado: Option<bool>,
    pub visto: bool,
}

/// Um terminal vivo: PTY, filho rodando e saída acumulada.
pub struct Terminal {
    id: String,
    programa: String,
    pasta: String,
    manifesto: String,
    detector: Detector,
    criado_em_s: u64,
    firme: Mutex<Firme>,
    visto: AtomicBool,
    saida: Arc<Mutex<Saida>>,
    tela: Arc<Mutex<Tela>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    codigo: Arc<Mutex<Option<i32>>>,
    terminou: Arc<AtomicBool>,
    /// Um `rodar` por vez.
    rodando: AtomicBool,
    /// Marca de um comando que passou do prazo e ainda ocupa o shell.
    marca_pendente: Mutex<Option<String>>,
    situacao: Arc<Mutex<Situacao>>,
}

/// Conta `ESC[6n` completos, inclusive cortados entre leituras.
/// Guarda só quantos bytes do padrão já casaram; ao falhar, recomeça,
/// e um ESC no meio vale como novo começo.
struct PerguntaDeCursor {
    casaram: usize,
}

impl PerguntaDeCursor {
    const PADRAO: &[u8] = b"\x1b[6n";

    fn novo() -> Self {
        Self { casaram: 0 }
    }

    fn contar(&mut self, pedaco: &[u8]) -> usize {
        let mut achados = 0;
        for &b in pedaco {
            if b != Self::PADRAO[self.casaram] {
                self.casaram = 0;
            }
            if b == Self::PADRAO[self.casaram] {
                self.casaram += 1;
                if self.casaram == Self::PADRAO.len() {
                    achados += 1;
                    self.casaram = 0;
                }
            }
        }
        achados
    }
}

/// `true` se o pedaço é inteiro uma ou mais respostas `ESC[<dígitos>;<dígitos>R`.
fn so_resposta_de_cursor(pedaco: &[u8]) -> bool {
    if pedaco.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < pedaco.len() {
        if pedaco[i] != 0x1b || pedaco.get(i + 1) != Some(&b'[') {
            return false;
        }
        i += 2;
        let inicio = i;
        while i < pedaco.len() && pedaco[i].is_ascii_digit() {
            i += 1;
        }
        if i == inicio || pedaco.get(i) != Some(&b';') {
            return false;
        }
        i += 1;
        let inicio = i;
        while i < pedaco.len() && pedaco[i].is_ascii_digit() {
            i += 1;
        }
        if i == inicio || pedaco.get(i) != Some(&b'R') {
            return false;
        }
        i += 1;
    }
    true
}

impl Terminal {
    /// Abre o PTY, roda o programa e põe threads de leitura e de espera do filho.
    pub fn abrir(id: String, mut p: Pedido, manifesto: Manifesto) -> Result<Self, String> {
        // Antes do PTY: um manifesto ruim não pode deixar processo vivo sem dono.
        let detector =
            Detector::novo(manifesto.clone()).map_err(|e| format!("manifesto inválido: {e}"))?;
        // Shell conhecido ganha a integração 633; o que já veio em env/args não muda.
        if let Some(casca) = Casca::do_programa(&p.programa) {
            crate::comando::integrar(casca, &mut p.args, &mut p.env);
        }
        let par = native_pty_system()
            .openpty(PtySize {
                rows: p.linhas.max(1),
                cols: p.colunas.max(1),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("abrir pty: {e}"))?;
        let mut cmd = CommandBuilder::new(&p.programa);
        for a in &p.args {
            cmd.arg(a);
        }
        cmd.cwd(&p.pasta);
        for (k, v) in &p.env {
            cmd.env(k, v);
        }
        let mut filho = par
            .slave
            .spawn_command(cmd)
            .map_err(|e| format!("rodar {}: {e}", p.programa))?;
        let mut killer = filho.clone_killer();
        drop(par.slave);
        let leitor = par.master.try_clone_reader().map_err(|e| {
            let _ = killer.kill();
            format!("ler pty: {e}")
        })?;
        let escritor = par.master.take_writer().map_err(|e| {
            let _ = killer.kill();
            format!("escrever no pty: {e}")
        })?;
        let saida = Arc::new(Mutex::new(Saida::nova(LIMITE)));
        let tela = Arc::new(Mutex::new(Tela::nova(p.linhas, p.colunas)));
        let codigo = Arc::new(Mutex::new(None));
        let terminou = Arc::new(AtomicBool::new(false));
        let situacao = Arc::new(Mutex::new(Situacao::default()));
        let writer = Arc::new(Mutex::new(escritor));
        // A thread de saída só avisa; quem escreve a resposta é a thread `cursor-`,
        // para nunca travar o writer esperando a entrada esvaziar.
        let (cursor_tx, cursor_rx) = std::sync::mpsc::sync_channel::<()>(16);
        {
            let writer_fraca = Arc::downgrade(&writer);
            std::thread::Builder::new()
                .name(format!("cursor-{id}"))
                .spawn(move || {
                    while cursor_rx.recv().is_ok() {
                        if let Some(w) = writer_fraca.upgrade() {
                            let mut w = w.lock().unwrap_or_else(|e| e.into_inner());
                            let _ = w.write_all(b"\x1b[1;1R");
                            let _ = w.flush();
                        }
                    }
                })
                .map_err(|e| {
                    let _ = killer.kill();
                    format!("thread de cursor: {e}")
                })?;
        }
        std::thread::Builder::new()
            .name(format!("saida-{id}"))
            .spawn({
                let (s, tl, st) = (Arc::clone(&saida), Arc::clone(&tela), Arc::clone(&situacao));
                move || {
                    let mut r = leitor;
                    let mut leitor_marcas = LeitorDeMarcas::novo("");
                    let mut detector_cursor = PerguntaDeCursor::novo();
                    let mut buf = [0u8; 4096];
                    loop {
                        match r.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                for _ in 0..detector_cursor.contar(&buf[..n]) {
                                    let _ = cursor_tx.try_send(());
                                }
                                // Os bytes guardados continuam crus; as marcas só
                                // alimentam a Situacao, sem travar se não houver.
                                let leitura = leitor_marcas.ler(&buf[..n]);
                                if !leitura.marcas.is_empty() {
                                    let mut st = st.lock().unwrap_or_else(|e| e.into_inner());
                                    for marca in &leitura.marcas {
                                        st.aplicar(&marca.tipo);
                                    }
                                }
                                s.lock()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .escrever(&buf[..n]);
                                tl.lock()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .escrever(&buf[..n]);
                            }
                        }
                    }
                }
            })
            .map_err(|e| {
                let _ = killer.kill();
                format!("thread de saída: {e}")
            })?;
        std::thread::Builder::new()
            .name(format!("espera-{id}"))
            .spawn({
                let (c, t) = (Arc::clone(&codigo), Arc::clone(&terminou));
                move || {
                    let cod = filho.wait().map(|s| s.exit_code() as i32).unwrap_or(-1);
                    *c.lock().unwrap_or_else(|e| e.into_inner()) = Some(cod);
                    t.store(true, Ordering::SeqCst);
                }
            })
            .map_err(|e| {
                let _ = killer.kill();
                format!("thread de espera: {e}")
            })?;
        Ok(Self {
            id,
            programa: p.programa,
            pasta: p.pasta.to_string_lossy().into_owned(),
            manifesto: manifesto.nome,
            detector,
            criado_em_s: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            firme: Mutex::new(Firme::novo(Estado::Ocioso)),
            visto: AtomicBool::new(false),
            saida,
            tela,
            situacao,
            master: Mutex::new(par.master),
            writer,
            killer: Mutex::new(killer),
            codigo,
            terminou,
            rodando: AtomicBool::new(false),
            marca_pendente: Mutex::new(None),
        })
    }

    /// Envia bytes do teclado para o programa dentro do PTY.
    pub fn escrever(&self, bytes: &[u8]) -> Result<(), String> {
        // Resposta de cursor vinda de fora: o serviço já responde, não duplicar.
        if so_resposta_de_cursor(bytes) {
            return Ok(());
        }
        let mut w = self
            .writer
            .lock()
            .map_err(|_| "writer indisponível".to_string())?;
        w.write_all(bytes)
            .and_then(|_| w.flush())
            .map_err(|e| format!("escrever: {e}"))
    }

    /// Muda o tamanho do PTY para o programa notar o novo tamanho.
    pub fn redimensionar(&self, linhas: u16, colunas: u16) -> Result<(), String> {
        // Antes do PTY: o programa redesenha logo que sabe do tamanho novo.
        self.tela
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .redimensionar(linhas, colunas);
        self.master
            .lock()
            .map_err(|_| "master indisponível".to_string())?
            .resize(PtySize {
                rows: linhas.max(1),
                cols: colunas.max(1),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("redimensionar: {e}"))
    }

    /// Bytes da saída a partir de uma posição absoluta.
    pub fn ler(&self, desde: u64, max: usize) -> (Vec<u8>, u64, bool) {
        self.saida
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ler(desde, max)
    }

    /// Estado atual, calculado pelo que está escrito no fim da tela.
    pub fn info(&self) -> Info {
        let fim = self.saida.lock().unwrap_or_else(|e| e.into_inner()).fim();
        let visto_bruto = {
            let tela = self.tela.lock().unwrap_or_else(|e| e.into_inner());
            self.detector.estado(
                tela.fim(),
                tela.parado_s(),
                self.terminou.load(Ordering::SeqCst),
            )
        };
        let situacao = self
            .situacao
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let estado = self
            .firme
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .observar(visto_bruto, Instant::now());
        Info {
            id: self.id.clone(),
            programa: self.programa.clone(),
            pasta: self.pasta.clone(),
            manifesto: self.manifesto.clone(),
            estado,
            fim,
            codigo_saida: *self.codigo.lock().unwrap_or_else(|e| e.into_inner()),
            criado_em_s: self.criado_em_s,
            pasta_atual: situacao.pasta,
            ultimo_codigo: situacao.codigo,
            ocupado: situacao.ocupado,
            visto: self.visto.load(Ordering::SeqCst),
        }
    }

    /// Marca o fim como visto, só quando o programa já terminou.
    pub fn marcar_visto(&self) -> Result<(), String> {
        if !self.terminou.load(Ordering::SeqCst) {
            return Err(format!("terminal {} ainda não terminou", self.id));
        }
        self.visto.store(true, Ordering::SeqCst);
        Ok(())
    }

    fn pendente(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.marca_pendente
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Roda um comando e espera o marcador de fim; não mata o shell ao vencer o prazo.
    pub fn rodar(&self, comando: &str, prazo: Duration) -> Result<Resultado, String> {
        let casca = Casca::do_programa(&self.programa)
            .ok_or_else(|| format!("casca desconhecida: {}", self.programa))?;
        if self.terminou.load(Ordering::SeqCst) {
            return Err("programa já terminou".to_string());
        }
        // Um comando por vez; a guarda solta ao sair, até em pânico.
        if self.rodando.swap(true, Ordering::SeqCst) {
            return Err("já há um comando rodando neste terminal".to_string());
        }
        let _guarda = GuardaRodando(&self.rodando);
        // Se o comando anterior passou do prazo, o shell ainda está ocupado:
        // recusa até o marcador pendente aparecer na saída.
        // `rodando` garante um só por aqui, então soltar a tranca entre ler e limpar é seguro.
        let pendente = self.pendente().clone();
        if let Some(marca) = pendente {
            let (bytes, _, _) = self.ler(0, LIMITE);
            let bruto = String::from_utf8_lossy(&bytes);
            if crate::comando::achar_fim(&bruto, &marca).is_none() {
                return Err("shell ocupado: o comando anterior ainda roda; espere, interrompa ou abra outro terminal".to_string());
            }
            *self.pendente() = None;
        }
        let marca = nova_marca();
        let avisa_pasta = self
            .situacao
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .avisa_pasta;
        let texto = crate::comando::montar(casca, comando, &marca, avisa_pasta)
            .map_err(|e| format!("montar comando: {e}"))?;
        let inicio = {
            let s = self.saida.lock().unwrap_or_else(|e| e.into_inner());
            s.fim()
        };
        self.escrever(texto.as_bytes())?;
        let limite = Instant::now() + prazo;
        let mut fim_visto: u64 = 0;
        loop {
            if self.terminou.load(Ordering::SeqCst) {
                return Err("shell morreu no meio do comando".to_string());
            }
            let (bytes, pos, perdeu) = self.ler(inicio, LIMITE);
            let fim = pos + bytes.len() as u64;
            if fim != fim_visto {
                fim_visto = fim;
                let bruto = String::from_utf8_lossy(&bytes);
                if let Some((saida, fim_cmd)) = crate::comando::achar_fim(&bruto, &marca) {
                    // Cobre sh e cmd, que não avisam código por marca.
                    // Gravar a pasta aqui não liga `avisa_pasta`: só a marca do
                    // prompt (PastaCrua/Cwd) conta como aviso do shell.
                    let mut st = self.situacao.lock().unwrap_or_else(|e| e.into_inner());
                    st.codigo = Some(fim_cmd.codigo);
                    // O cmd sem integração traz a pasta no marcador; com
                    // integração, ela já veio do aviso do prompt.
                    if let Some(p) = fim_cmd.pasta {
                        st.pasta = pasta_confiavel(casca, p);
                    }
                    let pasta = st.pasta.clone();
                    return Ok(Resultado {
                        terminou: true,
                        codigo: Some(fim_cmd.codigo),
                        pasta,
                        saida,
                        perdeu,
                    });
                }
            }
            if Instant::now() >= limite {
                *self.pendente() = Some(marca);
                let bruto = String::from_utf8_lossy(&bytes);
                let saida = crate::sem_ansi(&bruto);
                return Ok(Resultado {
                    terminou: false,
                    codigo: None,
                    pasta: None,
                    saida,
                    perdeu,
                });
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Mata o programa do terminal sem fechar o PTY nesta thread.
    pub fn matar(&self) -> Result<(), String> {
        let erro = {
            let mut killer = self
                .killer
                .lock()
                .map_err(|_| "killer indisponível".to_string())?;
            match killer.kill() {
                Ok(()) => return Ok(()),
                Err(e) => e,
            }
        };
        // No Windows o TerminateProcess devolve o resultado invertido: Err
        // quando deu certo. Espera até 2 s pelo fim, sem segurar a trava.
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(2) {
            if self.terminou.load(Ordering::SeqCst) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err(format!("matar: {erro}"))
    }
}

/// Solta `rodando` ao sair de `rodar`, inclusive em pânico.
struct GuardaRodando<'a>(&'a AtomicBool);

impl Drop for GuardaRodando<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

static CONTADOR_MARCA: AtomicU64 = AtomicU64::new(0);

/// Marca de 32 hex: relógio em nanos, pid e contador; só precisa não repetir.
fn nova_marca() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let n = CONTADOR_MARCA.fetch_add(1, Ordering::SeqCst) as u32;
    format!("{nanos:016x}{:08x}{n:08x}", std::process::id())
}

use portable_pty::ChildKiller;
impl Drop for Terminal {
    /// Terminal descartado não deixa programa vivo sem dono (fechar o master solta a leitura).
    fn drop(&mut self) {
        if !self.terminou.load(Ordering::SeqCst) {
            let _ = self.matar();
        }
    }
}

/// No cmd a pasta é lida do texto da tela, e o Windows às vezes repete uma letra de um
/// caminho comprido: pasta que não existe vale como não informada. Os outros shells a
/// mandam em hexadecimal, que não estraga.
fn pasta_confiavel(casca: Casca, pasta: String) -> Option<String> {
    (casca != Casca::Cmd || std::path::Path::new(&pasta).is_dir()).then_some(pasta)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::estado::embutidos;

    #[test]
    fn cmd_so_guarda_pasta_que_existe() {
        let raiz = std::env::temp_dir();
        let certa = raiz.to_str().unwrap().to_string();
        let errada = raiz.join("testee-184").to_str().unwrap().to_string();
        assert_eq!(pasta_confiavel(Casca::Cmd, certa.clone()), Some(certa));
        assert_eq!(pasta_confiavel(Casca::Cmd, errada.clone()), None);
        assert_eq!(
            pasta_confiavel(Casca::Bash, errada.clone()),
            Some(errada.clone())
        );
        assert_eq!(
            pasta_confiavel(Casca::PowerShell, errada.clone()),
            Some(errada)
        );
    }

    #[test]
    fn detector_inteiro_e_cortado() {
        let mut d = PerguntaDeCursor::novo();
        assert_eq!(d.contar(b"abc\x1b[6nxyz"), 1);
        let mut d = PerguntaDeCursor::novo();
        assert_eq!(d.contar(b"\x1b"), 0);
        assert_eq!(d.contar(b"[6"), 0);
        assert_eq!(d.contar(b"n"), 1);
        let mut d = PerguntaDeCursor::novo();
        assert_eq!(d.contar(b"\x1b[6n\x1b[6n"), 2);
        let mut d = PerguntaDeCursor::novo();
        assert_eq!(d.contar(b"\x1b\x1b[6n"), 1);
        let mut d = PerguntaDeCursor::novo();
        assert_eq!(d.contar(b"\x1b[6"), 0);
        assert_eq!(d.contar(b"\x1b[6n"), 1);
    }

    #[test]
    fn reconhece_resposta_de_cursor() {
        assert!(so_resposta_de_cursor(b"\x1b[1;1R"));
        assert!(so_resposta_de_cursor(b"\x1b[12;34R\x1b[1;1R"));
        assert!(!so_resposta_de_cursor(b""));
        assert!(!so_resposta_de_cursor(b"\x1b[1;1R "));
        assert!(!so_resposta_de_cursor(b"\x1b[1R"));
        assert!(!so_resposta_de_cursor(b"\x1b[1;R"));
        assert!(!so_resposta_de_cursor(b"\x1b[1;1"));
        assert!(!so_resposta_de_cursor(b"a\x1b[1;1R"));
    }

    #[cfg(unix)]
    fn abrir(programa: &str) -> Terminal {
        let pedido = Pedido {
            programa: programa.to_string(),
            args: Vec::new(),
            pasta: std::env::temp_dir(),
            env: Vec::new(),
            linhas: 24,
            colunas: 80,
        };
        let manifesto = crate::estado::escolher(programa, &[]);
        Terminal::abrir("t-rodar".to_string(), pedido, manifesto).expect("abre")
    }

    #[cfg(unix)]
    #[test]
    fn rodar_devolve_codigo_pasta_e_saida() {
        let t = abrir("/bin/sh");
        let r = t.rodar("cd /tmp", Duration::from_secs(10)).unwrap();
        assert_eq!(
            (r.codigo, r.pasta.as_deref()),
            (Some(0), Some("/tmp")),
            "{r:?}"
        );
        assert_eq!(
            t.rodar("false", Duration::from_secs(10)).unwrap().codigo,
            Some(1)
        );
        let r = t
            .rodar("echo oi-$((40+2))", Duration::from_secs(10))
            .unwrap();
        assert!(r.terminou && r.saida.contains("oi-42"), "{r:?}");
    }

    #[cfg(unix)]
    #[test]
    fn rodar_com_prazo_vencido_recusa_o_proximo_ate_acabar() {
        let t = abrir("/bin/sh");
        let r = t.rodar("sleep 2", Duration::from_millis(300)).unwrap();
        assert!(!r.terminou && r.codigo.is_none(), "{r:?}");
        let e = t.rodar("echo a", Duration::from_secs(5)).unwrap_err();
        assert!(e.contains("ocupado"), "{e}");
        assert!(esperar(Duration::from_secs(10), || t
            .rodar("echo b", Duration::from_secs(5))
            .is_ok()));
    }

    #[cfg(unix)]
    #[test]
    fn bash_integrado_avisa_pasta_e_codigo() {
        if !std::path::Path::new("/bin/bash").exists() {
            return;
        }
        let t = abrir("/bin/bash");
        t.escrever(b"cd /tmp\r").expect("escreve cd");
        assert!(
            esperar(Duration::from_secs(10), || {
                t.info().pasta_atual.as_deref() == Some("/tmp")
            }),
            "pasta_atual = {:?}",
            t.info().pasta_atual
        );
        t.escrever(b"(exit 7)\r").expect("escreve exit");
        assert!(
            esperar(Duration::from_secs(10), || {
                t.info().ultimo_codigo == Some(7)
            }),
            "ultimo_codigo = {:?}",
            t.info().ultimo_codigo
        );
    }

    #[cfg(unix)]
    #[test]
    fn rodar_grava_codigo_na_situacao() {
        for programa in ["/bin/sh", "/bin/bash"] {
            if !std::path::Path::new(programa).exists() {
                continue;
            }
            let t = abrir(programa);
            let r = t.rodar("(exit 3)", Duration::from_secs(10)).unwrap();
            assert!(r.terminou && r.codigo == Some(3), "{r:?}");
            // O prompt que vem depois do marcador não pode trocar o 3 pelo código do printf.
            std::thread::sleep(Duration::from_millis(500));
            assert_eq!(t.info().ultimo_codigo, Some(3), "{programa}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn rodar_em_programa_que_nao_e_shell_da_erro() {
        let e = abrir("/bin/cat")
            .rodar("echo oi", Duration::from_secs(5))
            .unwrap_err();
        assert!(e.contains("casca desconhecida"), "{e}");
    }

    #[cfg(unix)]
    #[test]
    fn pty_espera_pergunta_responde_e_encerra() {
        let manifesto: Manifesto = embutidos()
            .into_iter()
            .find(|m| m.nome == "claude")
            .expect("manifesto embutido claude");
        let pedido = Pedido {
            programa: "/bin/sh".to_string(),
            args: vec![
                "-c".to_string(),
                "printf 'Do you want to proceed? (y/n) '; read r; echo resp=$r".to_string(),
            ],
            pasta: std::env::temp_dir(),
            env: Vec::new(),
            linhas: 24,
            colunas: 80,
        };
        let t = Terminal::abrir("t-teste".to_string(), pedido, manifesto).expect("abre o PTY");

        // 1) o agente pergunta e o manifesto reconhece EsperandoVoce.
        let viu_pergunta = esperar(Duration::from_secs(5), || {
            t.info().estado == Estado::EsperandoVoce
        });
        assert!(
            viu_pergunta,
            "não chegou em EsperandoVoce; estado = {:?}",
            t.info().estado
        );

        // 2) responde "s" e o sh encerra.
        t.escrever(b"s\n").expect("escreve a resposta");
        let viu_fim = esperar(Duration::from_secs(5), || {
            t.info().estado == Estado::Terminou
        });
        assert!(viu_fim, "não terminou; estado = {:?}", t.info().estado);

        // 3) a saída ecoada tem a resposta lida.
        let (bytes, _, _) = t.ler(0, 1 << 20);
        let texto = String::from_utf8_lossy(&bytes).into_owned();
        assert!(texto.contains("resp=s"), "saída sem resp=s: {texto:?}");
    }

    #[cfg(unix)]
    #[test]
    fn pty_responde_pergunta_de_cursor() {
        let manifesto: Manifesto = embutidos()
            .into_iter()
            .find(|m| m.nome == "claude")
            .expect("manifesto embutido claude");
        let pedido = Pedido {
            programa: "/bin/sh".to_string(),
            args: vec![
                "-c".to_string(),
                "stty raw -echo; printf '\\033[6n'; dd bs=1 count=6 2>/dev/null; echo; echo fim"
                    .to_string(),
            ],
            pasta: std::env::temp_dir(),
            env: Vec::new(),
            linhas: 24,
            colunas: 80,
        };
        let t = Terminal::abrir("t-cursor".to_string(), pedido, manifesto).expect("abre o PTY");
        assert!(
            esperar(Duration::from_secs(5), || {
                let (bytes, _, _) = t.ler(0, 1 << 20);
                String::from_utf8_lossy(&bytes).contains("fim")
            }),
            "não respondeu a pergunta de cursor; saída = {:?}",
            String::from_utf8_lossy(&t.ler(0, 1 << 20).0)
        );
    }

    #[cfg(unix)]
    #[test]
    fn rodar_em_pasta_longa_devolve_pasta_certa_e_saida_limpa() {
        let base = std::env::temp_dir().join(format!("zylos-longa-{}", std::process::id()));
        let longa = base.join("a".repeat(220));
        std::fs::create_dir_all(&longa).expect("cria pasta longa");
        for programa in ["/bin/sh", "/bin/bash"] {
            if !std::path::Path::new(programa).exists() {
                continue;
            }
            let pedido = Pedido {
                programa: programa.to_string(),
                args: Vec::new(),
                pasta: longa.clone(),
                env: Vec::new(),
                linhas: 24,
                colunas: 80,
            };
            let manifesto = crate::estado::escolher(programa, &[]);
            let t = Terminal::abrir("t-longa".to_string(), pedido, manifesto).expect("abre");
            let r = t.rodar("pwd", Duration::from_secs(10)).unwrap();
            assert_eq!(r.pasta.as_deref(), Some(longa.to_str().unwrap()), "{r:?}");
            assert!(!r.saida.contains("ZF1"), "{r:?}");
            assert!(!r.saida.contains("zf=$?"), "{r:?}");
            assert!(r.saida.contains(longa.to_str().unwrap()), "{r:?}");
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Espera até `lim` ver `pred`; devolve se alcançou.
    fn esperar(lim: Duration, mut pred: impl FnMut() -> bool) -> bool {
        let inicio = Instant::now();
        loop {
            if pred() {
                return true;
            }
            if inicio.elapsed() >= lim {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
