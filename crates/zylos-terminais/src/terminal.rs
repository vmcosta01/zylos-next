//! Um PTY vivo: o programa roda dentro, a saída fica guardada e o estado vem do manifesto.

use crate::estado::{Detector, Estado, Manifesto};
use crate::marcas::{LeitorDeMarcas, Situacao};
use crate::saida::Saida;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Bytes guardados da saída de cada terminal.
const LIMITE: usize = 1024 * 1024;
/// Bytes da cauda usados na detecção de estado.
const CAUDA: usize = 2048;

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
}

/// Um terminal vivo: PTY, filho rodando e saída acumulada.
pub struct Terminal {
    id: String,
    programa: String,
    pasta: String,
    manifesto: String,
    detector: Detector,
    criado_em_s: u64,
    saida: Arc<Mutex<Saida>>,
    ultimo: Arc<Mutex<Instant>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    codigo: Arc<Mutex<Option<i32>>>,
    terminou: Arc<AtomicBool>,
    /// Um `rodar` por vez.
    rodando: AtomicBool,
    /// Marca de um comando que passou do prazo e ainda ocupa o shell.
    marca_pendente: Mutex<Option<String>>,
    situacao: Arc<Mutex<Situacao>>,
}

impl Terminal {
    /// Abre o PTY, roda o programa e põe threads de leitura e de espera do filho.
    pub fn abrir(id: String, mut p: Pedido, manifesto: Manifesto) -> Result<Self, String> {
        // Antes do PTY: um manifesto ruim não pode deixar processo vivo sem dono.
        let detector =
            Detector::novo(manifesto.clone()).map_err(|e| format!("manifesto inválido: {e}"))?;
        // Shell conhecido ganha a integração 633; o que já veio em env/args não muda.
        if let Some(casca) = crate::comando::Casca::do_programa(&p.programa) {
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
        let ultimo = Arc::new(Mutex::new(Instant::now()));
        let codigo = Arc::new(Mutex::new(None));
        let terminou = Arc::new(AtomicBool::new(false));
        let situacao = Arc::new(Mutex::new(Situacao::default()));
        std::thread::Builder::new()
            .name(format!("saida-{id}"))
            .spawn({
                let (s, u, st) = (
                    Arc::clone(&saida),
                    Arc::clone(&ultimo),
                    Arc::clone(&situacao),
                );
                move || {
                    let mut r = leitor;
                    let mut leitor_marcas = LeitorDeMarcas::novo("");
                    let mut buf = [0u8; 4096];
                    loop {
                        match r.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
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
                                *u.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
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
            saida,
            ultimo,
            situacao,
            master: Mutex::new(par.master),
            writer: Mutex::new(escritor),
            killer: Mutex::new(killer),
            codigo,
            terminou,
            rodando: AtomicBool::new(false),
            marca_pendente: Mutex::new(None),
        })
    }

    /// Envia bytes do teclado para o programa dentro do PTY.
    pub fn escrever(&self, bytes: &[u8]) -> Result<(), String> {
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

    /// Estado atual, calculado pela cauda limpa da saída.
    pub fn info(&self) -> Info {
        let (cauda, fim) = {
            let s = self.saida.lock().unwrap_or_else(|e| e.into_inner());
            (s.cauda_texto(CAUDA), s.fim())
        };
        let parado_s = self
            .ultimo
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .elapsed()
            .as_secs();
        let situacao = self
            .situacao
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        Info {
            id: self.id.clone(),
            programa: self.programa.clone(),
            pasta: self.pasta.clone(),
            manifesto: self.manifesto.clone(),
            estado: self
                .detector
                .estado(&cauda, parado_s, self.terminou.load(Ordering::SeqCst)),
            fim,
            codigo_saida: *self.codigo.lock().unwrap_or_else(|e| e.into_inner()),
            criado_em_s: self.criado_em_s,
            pasta_atual: situacao.pasta,
            ultimo_codigo: situacao.codigo,
            ocupado: situacao.ocupado,
        }
    }

    fn pendente(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.marca_pendente
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Roda um comando e espera o marcador de fim; não mata o shell ao vencer o prazo.
    pub fn rodar(&self, comando: &str, prazo: Duration) -> Result<Resultado, String> {
        let casca = crate::comando::Casca::do_programa(&self.programa)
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
            let texto = crate::sem_ansi(&String::from_utf8_lossy(&bytes));
            if crate::comando::achar_fim(&texto, &marca).is_none() {
                return Err("shell ocupado: o comando anterior ainda roda; espere, interrompa ou abra outro terminal".to_string());
            }
            *self.pendente() = None;
        }
        let marca = nova_marca();
        let texto = crate::comando::montar(casca, comando, &marca)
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
                let texto = crate::sem_ansi(&String::from_utf8_lossy(&bytes));
                if let Some((pos, fim_cmd)) = crate::comando::achar_fim(&texto, &marca) {
                    let saida = texto[..pos].to_string();
                    // Cobre sh e cmd, que não avisam código por marca.
                    {
                        let mut st = self.situacao.lock().unwrap_or_else(|e| e.into_inner());
                        st.codigo = Some(fim_cmd.codigo);
                        st.pasta = Some(fim_cmd.pasta.clone());
                    }
                    return Ok(Resultado {
                        terminou: true,
                        codigo: Some(fim_cmd.codigo),
                        pasta: Some(fim_cmd.pasta),
                        saida,
                        perdeu,
                    });
                }
            }
            if Instant::now() >= limite {
                *self.pendente() = Some(marca);
                let saida = crate::sem_ansi(&String::from_utf8_lossy(&bytes));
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
        self.killer
            .lock()
            .map_err(|_| "killer indisponível".to_string())?
            .kill()
            .map_err(|e| format!("matar: {e}"))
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

#[cfg(test)]
mod testes {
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

    use crate::estado::{embutidos, Estado, Manifesto};
    use crate::terminal::{Pedido, Terminal};
    use std::time::{Duration, Instant};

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
}
