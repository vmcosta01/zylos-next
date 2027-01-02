//! Vigia da placa de vídeo: lê temperatura, energia e memória livre, e decide
//! se o motor deve pausar, retomar ou soltar a placa.
//!
//! O vigia só lê e decide, numa linha de execução própria, para nunca
//! segurar a escrita de palavras. Quem aplica a decisão é outro módulo.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Uma leitura da placa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leitura {
    /// Temperatura da placa, em graus Celsius.
    pub graus: f32,
    /// Energia consumida, em watts; `None` quando a placa não informa.
    pub watts: Option<f32>,
    /// Memória livre da placa, em megabytes.
    pub livre_mb: u64,
}

/// Quem lê a placa (o `nvidia-smi` no PC; uma lista pronta nos testes).
pub trait Leitor: Send {
    /// Faz uma leitura da placa.
    fn ler(&mut self) -> Result<Leitura, String>;
}

/// Lê a placa 0 pelo `nvidia-smi`.
pub struct NvidiaSmi {
    /// Programa a executar (por padrão, `"nvidia-smi"`).
    programa: String,
    /// Quanto uma leitura pode demorar antes de contar como falha.
    prazo: Duration,
}

/// Prazo padrão de uma leitura do `nvidia-smi` (ele responde em ~0,1 s).
const PRAZO_DA_LEITURA: Duration = Duration::from_secs(3);

impl NvidiaSmi {
    /// Cria um leitor usando o programa `"nvidia-smi"`.
    pub fn novo() -> Self {
        Self::com_programa("nvidia-smi")
    }

    /// Cria um leitor usando o programa dado.
    pub fn com_programa(p: impl Into<String>) -> Self {
        Self {
            programa: p.into(),
            prazo: PRAZO_DA_LEITURA,
        }
    }

    /// Troca o prazo de cada leitura.
    pub fn com_prazo(mut self, prazo: Duration) -> Self {
        self.prazo = prazo;
        self
    }

    /// Analisa uma linha do `nvidia-smi` no formato
    /// `graus, watts, livre_mb`, ignorando espaços ao redor dos campos.
    /// `watts` pode vir como `"[N/A]"` ou `"[Not Supported]"`, e aí vira
    /// `None`. Qualquer outro formato é um erro.
    fn analisar(linha: &str) -> Result<Leitura, String> {
        let mut campos = linha.split(',').map(str::trim);
        let graus = match campos.next() {
            Some(campo) => campo
                .parse::<f32>()
                .map_err(|_| format!("temperatura inválida: {campo:?}"))?,
            None => return Err("linha vazia".to_string()),
        };
        let watts_texto = match campos.next() {
            Some(campo) => campo,
            None => return Err("linha sem campo de energia".to_string()),
        };
        let livre_mb = match campos.next() {
            Some(campo) => campo
                .parse::<u64>()
                .map_err(|_| format!("memória livre inválida: {campo:?}"))?,
            None => return Err("linha sem campo de memória livre".to_string()),
        };
        if campos.next().is_some() {
            return Err("linha com campos demais".to_string());
        }
        let watts = match watts_texto {
            "[N/A]" | "[Not Supported]" => None,
            _ => Some(
                watts_texto
                    .parse::<f32>()
                    .map_err(|_| format!("energia inválida: {watts_texto:?}"))?,
            ),
        };
        Ok(Leitura {
            graus,
            watts,
            livre_mb,
        })
    }
}

impl Default for NvidiaSmi {
    fn default() -> Self {
        Self::novo()
    }
}

impl Leitor for NvidiaSmi {
    fn ler(&mut self) -> Result<Leitura, String> {
        let mut filho = std::process::Command::new(&self.programa)
            .args([
                "--query-gpu=temperature.gpu,power.draw,memory.free",
                "--format=csv,noheader,nounits",
                "-i",
                "0",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|erro| format!("não consegui rodar {}: {erro}", self.programa))?;
        // Leitura que não volta conta como falha (defeito 362: com a placa travada, o
        // nvidia-smi ficou minutos sem responder, e o vigia junto).
        let fim = std::time::Instant::now() + self.prazo;
        loop {
            match filho.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if std::time::Instant::now() < fim => {
                    thread::sleep(Duration::from_millis(50));
                }
                Ok(None) => {
                    // Não espera ali: um processo preso no driver pode não morrer, e esperar
                    // por ele travaria o vigia de novo. Outra linha recolhe.
                    let _ = filho.kill();
                    recolher(filho);
                    return Err(format!(
                        "{} não respondeu em {} ms",
                        self.programa,
                        self.prazo.as_millis()
                    ));
                }
                Err(erro) => {
                    let _ = filho.kill();
                    recolher(filho);
                    return Err(format!("esperar {}: {erro}", self.programa));
                }
            }
        }
        let saida = filho
            .wait_with_output()
            .map_err(|erro| format!("ler {}: {erro}", self.programa))?;
        if !saida.status.success() {
            return Err(format!(
                "{} terminou com status {}",
                self.programa, saida.status
            ));
        }
        let texto = String::from_utf8_lossy(&saida.stdout);
        let linha = texto.lines().next().unwrap_or("").trim();
        if linha.is_empty() {
            return Err("nvidia-smi não devolveu nenhuma linha".to_string());
        }
        Self::analisar(linha)
    }
}

/// Espera o fim de um processo morto numa linha à parte, sem prender quem chamou.
fn recolher(mut filho: std::process::Child) {
    let recolhe = move || {
        let _ = filho.wait();
    };
    // Sem linha nova, o processo fica sem recolher (no Linux, um zumbi até o fim).
    let _ = thread::Builder::new()
        .name("zylos-vigia-recolhe".to_string())
        .spawn(recolhe);
}

/// Limites que o vigia usa para decidir.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Regras {
    /// Pausa quando a temperatura chega neste valor (ou acima).
    pub teto_graus: f32,
    /// Só retoma quando a temperatura cai abaixo deste valor.
    pub volta_graus: f32,
    /// Pausa quando a energia chega neste valor (ou acima); `None` ignora.
    pub teto_watts: Option<f32>,
    /// Solta a placa quando a memória livre cai abaixo deste valor.
    pub minimo_livre_mb: u64,
    /// Leituras seguidas com erro (ou sem resposta no prazo) que pausam a placa.
    pub falhas_para_pausar: u32,
    /// Leituras seguidas com erro que soltam a placa de vez: sem leitura, a placa é
    /// tratada como quente, e não se segue com o último valor bom.
    pub falhas_para_soltar: u32,
    /// Leituras seguidas boas (abaixo de `volta_graus` e de `teto_watts`)
    /// para retomar.
    pub leituras_para_voltar: u32,
}

impl Default for Regras {
    fn default() -> Self {
        Self {
            // Abaixo dos 85 °C das travas de fora, para o motor agir antes delas
            // (defeito 361: a trava do teste no PC parou a rodada a 85 °C).
            teto_graus: 80.0,
            volta_graus: 70.0,
            teto_watts: None,
            minimo_livre_mb: 256,
            // Defeito 362: a placa travou a 85 °C com a leitura parada junto. A primeira
            // falha já pausa, e três seguidas (uns 6 s a 15 s) soltam.
            falhas_para_pausar: 1,
            falhas_para_soltar: 3,
            leituras_para_voltar: 3,
        }
    }
}

/// O que fazer agora.
#[derive(Debug, Clone, PartialEq)]
pub enum Acao {
    /// Nada a fazer.
    Nada,
    /// Pausar o uso da placa, com o motivo.
    Pausar(String),
    /// Voltar a usar a placa.
    Retomar,
    /// Soltar a placa de vez, com o motivo.
    Soltar(String),
}

/// Estado do vigia entre leituras (pura, sem tempo nem linha de execução,
/// para testar).
#[derive(Debug, Default)]
pub struct Juiz {
    pausada: bool,
    solta: bool,
    falhas: u32,
    boas: u32,
}

impl Juiz {
    /// Cria um juiz sem pausa nem soltura.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Decide a partir de uma leitura (ou do erro dela).
    pub fn decidir(&mut self, leitura: Result<Leitura, String>, regras: &Regras) -> Acao {
        if self.solta {
            return Acao::Nada;
        }
        let leitura = match leitura {
            Ok(leitura) => {
                self.falhas = 0;
                leitura
            }
            Err(erro) => {
                self.falhas = self.falhas.saturating_add(1);
                // Sem leitura, não dá para dizer que esfriou.
                self.boas = 0;
                if self.falhas >= regras.falhas_para_soltar {
                    self.solta = true;
                    self.pausada = false;
                    return Acao::Soltar(format!(
                        "leitura falhou {} vezes seguidas: {erro}",
                        self.falhas
                    ));
                }
                if self.falhas >= regras.falhas_para_pausar && !self.pausada {
                    self.pausada = true;
                    self.boas = 0;
                    return Acao::Pausar(format!(
                        "leitura falhou {} vezes seguidas: {erro}",
                        self.falhas
                    ));
                }
                return Acao::Nada;
            }
        };
        if leitura.livre_mb < regras.minimo_livre_mb {
            self.solta = true;
            self.pausada = false;
            self.falhas = 0;
            self.boas = 0;
            return Acao::Soltar(format!(
                "memória livre da placa caiu para {} MB (mínimo {} MB)",
                leitura.livre_mb, regras.minimo_livre_mb
            ));
        }
        if leitura.graus >= regras.teto_graus {
            self.boas = 0;
            if !self.pausada {
                self.pausada = true;
                return Acao::Pausar(format!(
                    "temperatura da placa em {} graus (teto {} graus)",
                    leitura.graus, regras.teto_graus
                ));
            }
            return Acao::Nada;
        }
        if let Some(teto) = regras.teto_watts {
            if let Some(watts) = leitura.watts {
                if watts >= teto {
                    self.boas = 0;
                    if !self.pausada {
                        self.pausada = true;
                        return Acao::Pausar(format!(
                            "energia da placa em {watts} watts (teto {teto} watts)"
                        ));
                    }
                    return Acao::Nada;
                }
            }
        }
        if self.pausada {
            let abaixo_do_teto = leitura.graus < regras.volta_graus
                && regras
                    .teto_watts
                    .is_none_or(|teto| leitura.watts.is_none_or(|watts| watts < teto));
            if abaixo_do_teto {
                self.boas = self.boas.saturating_add(1);
                if self.boas >= regras.leituras_para_voltar {
                    self.pausada = false;
                    self.boas = 0;
                    return Acao::Retomar;
                }
            } else {
                self.boas = 0;
            }
        }
        Acao::Nada
    }

    /// Diz se a placa está pausada.
    pub fn pausada(&self) -> bool {
        self.pausada
    }

    /// Diz se a placa já foi solta.
    pub fn solta(&self) -> bool {
        self.solta
    }
}

/// Linha de execução "zylos-vigia" que lê a cada `intervalo`, decide e
/// chama `agir` com cada ação diferente de `Nada`.
pub struct Vigia {
    parar: Arc<AtomicBool>,
    ultima: Arc<Mutex<Option<Leitura>>>,
    linha: Option<JoinHandle<()>>,
}

impl Vigia {
    /// Inicia a linha de execução do vigia.
    pub fn iniciar(
        mut leitor: Box<dyn Leitor>,
        regras: Regras,
        intervalo: Duration,
        mut agir: Box<dyn FnMut(&Acao) + Send>,
    ) -> std::io::Result<Self> {
        let parar = Arc::new(AtomicBool::new(false));
        let ultima = Arc::new(Mutex::new(None));
        let parar_linha = Arc::clone(&parar);
        let ultima_linha = Arc::clone(&ultima);
        let linha = thread::Builder::new()
            .name("zylos-vigia".to_string())
            .spawn(move || {
                let mut juiz = Juiz::novo();
                loop {
                    if parar_linha.load(Ordering::SeqCst) {
                        break;
                    }
                    let leitura = leitor.ler();
                    // Sem leitura, nenhuma: o último valor bom não vale mais.
                    if let Ok(mut guarda) = ultima_linha.lock() {
                        *guarda = leitura.as_ref().ok().copied();
                    }
                    let acao = juiz.decidir(leitura, &regras);
                    if acao != Acao::Nada {
                        agir(&acao);
                    }
                    if matches!(acao, Acao::Soltar(_)) {
                        break;
                    }
                    let mut decorrido = Duration::ZERO;
                    while decorrido < intervalo {
                        if parar_linha.load(Ordering::SeqCst) {
                            break;
                        }
                        let passo = (intervalo - decorrido).min(Duration::from_millis(100));
                        thread::sleep(passo);
                        decorrido += passo;
                    }
                }
            })?;
        Ok(Self {
            parar,
            ultima,
            linha: Some(linha),
        })
    }

    /// Devolve a última leitura feita, se houver.
    pub fn ultima(&self) -> Option<Leitura> {
        self.ultima.lock().ok().and_then(|guarda| *guarda)
    }

    /// Para a linha e espera ela acabar (no máximo um intervalo). Também
    /// roda no `Drop`.
    pub fn parar(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(linha) = self.linha.take() {
            let _ = linha.join();
        }
    }
}

impl Drop for Vigia {
    fn drop(&mut self) {
        self.parar();
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// As contas dos testes foram feitas com teto 85 e volta 75.
    fn regras_85() -> Regras {
        Regras {
            teto_graus: 85.0,
            volta_graus: 75.0,
            falhas_para_pausar: 3,
            falhas_para_soltar: 1000,
            ..Regras::default()
        }
    }

    #[test]
    fn sem_leitura_pausa_na_primeira_e_solta_na_terceira() {
        let regras = Regras::default();
        let mut juiz = Juiz::novo();
        let falha = || Err::<Leitura, _>("não respondeu".to_string());
        assert!(matches!(juiz.decidir(falha(), &regras), Acao::Pausar(_)));
        assert_eq!(juiz.decidir(falha(), &regras), Acao::Nada);
        assert!(matches!(juiz.decidir(falha(), &regras), Acao::Soltar(_)));
        assert!(juiz.solta());
        // Uma leitura boa no meio zera a conta: só seguidas soltam.
        let mut juiz = Juiz::novo();
        assert!(matches!(juiz.decidir(falha(), &regras), Acao::Pausar(_)));
        assert_eq!(
            juiz.decidir(Ok(leitura(60.0, None, 2048)), &regras),
            Acao::Nada
        );
        assert_eq!(juiz.decidir(falha(), &regras), Acao::Nada);
        assert_eq!(juiz.decidir(falha(), &regras), Acao::Nada);
        assert!(!juiz.solta());
    }

    #[cfg(unix)]
    #[test]
    fn leitura_que_nao_volta_no_prazo_falha() {
        // Um "nvidia-smi" que dorme: a leitura tem de voltar com erro no prazo.
        let pasta = std::env::temp_dir().join(format!("zylos-vigia-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let programa = pasta.join("dorme.sh");
        std::fs::write(&programa, "#!/bin/sh\nsleep 30\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&programa, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut leitor = NvidiaSmi::com_programa(programa.to_string_lossy())
            .com_prazo(Duration::from_millis(300));
        let t = std::time::Instant::now();
        let erro = leitor.ler().unwrap_err();
        assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        assert!(erro.contains("não respondeu"), "{erro}");
        let _ = std::fs::remove_dir_all(&pasta);
    }
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    /// Leitor falso que devolve uma lista de leituras em ordem.
    struct Lista {
        leituras: Vec<Result<Leitura, String>>,
        indice: usize,
    }

    impl Lista {
        fn nova(leituras: Vec<Result<Leitura, String>>) -> Self {
            Self {
                leituras,
                indice: 0,
            }
        }
    }

    impl Leitor for Lista {
        fn ler(&mut self) -> Result<Leitura, String> {
            if self.indice < self.leituras.len() {
                let leitura = self.leituras[self.indice].clone();
                self.indice += 1;
                leitura
            } else {
                // Repete a última: o vigia pode ler de novo antes de parar, e um erro
                // aqui apagaria a última leitura boa (que agora não sobrevive a falhas).
                self.leituras
                    .last()
                    .cloned()
                    .unwrap_or_else(|| Err("sem leituras".to_string()))
            }
        }
    }

    fn leitura(graus: f32, watts: Option<f32>, livre_mb: u64) -> Leitura {
        Leitura {
            graus,
            watts,
            livre_mb,
        }
    }

    #[test]
    fn analisar_linha_completa() {
        let lida = NvidiaSmi::analisar("71, 45.20, 1234").unwrap();
        assert_eq!(lida.graus, 71.0);
        assert_eq!(lida.watts, Some(45.2));
        assert_eq!(lida.livre_mb, 1234);
    }

    #[test]
    fn analisar_sem_energia() {
        let lida = NvidiaSmi::analisar("71, [N/A], 900").unwrap();
        assert_eq!(lida.graus, 71.0);
        assert_eq!(lida.watts, None);
        assert_eq!(lida.livre_mb, 900);
        let lida = NvidiaSmi::analisar("71, [Not Supported], 900").unwrap();
        assert_eq!(lida.watts, None);
    }

    #[test]
    fn analisar_linha_ruim() {
        assert!(NvidiaSmi::analisar("").is_err());
        assert!(NvidiaSmi::analisar("71, 45.20").is_err());
        assert!(NvidiaSmi::analisar("71, 45.20, 1234, extra").is_err());
        assert!(NvidiaSmi::analisar("quente, 45.20, 1234").is_err());
    }

    #[test]
    fn juiz_teto_e_volta() {
        let regras = regras_85();
        let mut juiz = Juiz::novo();
        assert_eq!(
            juiz.decidir(Ok(leitura(84.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(85.0, None, 1024)), &regras),
            Acao::Pausar("temperatura da placa em 85 graus (teto 85 graus)".to_string())
        );
        assert!(juiz.pausada());
        assert_eq!(
            juiz.decidir(Ok(leitura(86.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(80.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Retomar
        );
        assert!(!juiz.pausada());
    }

    #[test]
    fn juiz_entre_volta_e_teto_zera_boas() {
        let regras = regras_85();
        let mut juiz = Juiz::novo();
        assert!(matches!(
            juiz.decidir(Ok(leitura(85.0, None, 1024)), &regras),
            Acao::Pausar(_)
        ));
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(80.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Retomar
        );
    }

    #[test]
    fn juiz_falhas_pausam_e_boas_retomam() {
        let regras = regras_85();
        let mut juiz = Juiz::novo();
        assert_eq!(
            juiz.decidir(Err("sem placa".to_string()), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Err("sem placa".to_string()), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Err("sem placa".to_string()), &regras),
            Acao::Pausar("leitura falhou 3 vezes seguidas: sem placa".to_string())
        );
        assert!(juiz.pausada());
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, None, 1024)), &regras),
            Acao::Retomar
        );
    }

    #[test]
    fn juiz_memoria_baixa_solta_para_sempre() {
        let regras = regras_85();
        let mut juiz = Juiz::novo();
        assert_eq!(
            juiz.decidir(Ok(leitura(71.0, None, 100)), &regras),
            Acao::Soltar("memória livre da placa caiu para 100 MB (mínimo 256 MB)".to_string())
        );
        assert!(juiz.solta());
        assert_eq!(
            juiz.decidir(Ok(leitura(71.0, None, 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Err("sem placa".to_string()), &regras),
            Acao::Nada
        );
    }

    #[test]
    fn juiz_teto_de_watts_pausa() {
        let regras = Regras {
            teto_watts: Some(60.0),
            ..regras_85()
        };
        let mut juiz = Juiz::novo();
        assert_eq!(
            juiz.decidir(Ok(leitura(71.0, Some(65.0), 1024)), &regras),
            Acao::Pausar("energia da placa em 65 watts (teto 60 watts)".to_string())
        );
        assert!(juiz.pausada());
    }

    #[test]
    fn juiz_watts_acima_do_teto_na_volta_zera_boas() {
        let regras = Regras {
            teto_watts: Some(60.0),
            ..regras_85()
        };
        let mut juiz = Juiz::novo();
        assert!(matches!(
            juiz.decidir(Ok(leitura(85.0, None, 1024)), &regras),
            Acao::Pausar(_)
        ));
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, Some(50.0), 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, Some(65.0), 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, Some(50.0), 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, Some(50.0), 1024)), &regras),
            Acao::Nada
        );
        assert_eq!(
            juiz.decidir(Ok(leitura(70.0, Some(50.0), 1024)), &regras),
            Acao::Retomar
        );
    }

    #[test]
    fn vigia_le_decide_e_guarda_ultima() {
        let leitor = Box::new(Lista::nova(vec![
            Ok(leitura(85.0, None, 1024)),
            Ok(leitura(70.0, None, 1024)),
            Ok(leitura(70.0, None, 1024)),
            Ok(leitura(70.0, None, 1024)),
        ]));
        let acoes: Arc<Mutex<Vec<Acao>>> = Arc::new(Mutex::new(Vec::new()));
        let acoes_linha = Arc::clone(&acoes);
        let mut vigia = Vigia::iniciar(
            leitor,
            regras_85(),
            Duration::from_millis(1),
            Box::new(move |acao: &Acao| {
                if let Ok(mut guarda) = acoes_linha.lock() {
                    guarda.push(acao.clone());
                }
            }),
        )
        .unwrap();
        let limite = Instant::now() + Duration::from_secs(2);
        loop {
            let pronto = acoes
                .lock()
                .map(|guarda| guarda.len() >= 2)
                .unwrap_or(false);
            if pronto {
                break;
            }
            if Instant::now() >= limite {
                panic!("vigia não devolveu Pausar e Retomar em 2 s");
            }
            thread::sleep(Duration::from_millis(1));
        }
        vigia.parar();
        let guardadas = acoes.lock().unwrap();
        assert_eq!(guardadas.len(), 2);
        assert!(matches!(guardadas[0], Acao::Pausar(_)));
        assert_eq!(guardadas[1], Acao::Retomar);
        drop(guardadas);
        assert_eq!(vigia.ultima(), Some(leitura(70.0, None, 1024)));
    }
}
