//! Mede um alvo: roda o comando com tempo fixo e devolve o resultado como `Medida`.

use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::alvo::Alvo;

/// Teto de bytes guardados por fluxo (stdout ou stderr).
const TETO_FLUXO: u64 = 1024 * 1024;
/// Passo do laço de espera.
const PASSO: Duration = Duration::from_millis(50);
/// Máximo de linhas e de chars da cauda.
const CAUDA_LINHAS: usize = 20;
const CAUDA_CHARS: usize = 2000;

/// O resultado de uma medição: nota boa, quebra ou estouro de tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Medida {
    /// Rodou e deu uma nota.
    Nota {
        /// O valor da nota.
        valor: f64,
        /// Tempo de execução em milissegundos.
        duracao_ms: u64,
    },
    /// Saída != 0 ou sem nota.
    Quebrou {
        /// Código de saída, se houver.
        codigo: Option<i32>,
        /// Últimas linhas da saída para entender o que aconteceu.
        cauda: String,
        /// Tempo de execução em milissegundos.
        duracao_ms: u64,
    },
    /// Passou do tempo limite.
    Estourou {
        /// O limite aplicado, em segundos.
        limite_s: u64,
    },
}

/// Lê um fluxo até acabar ou atingir o teto; devolve o texto (perda de UTF-8 é tolerada).
fn ler_fluxo<R: Read + Send + 'static>(mut fluxo: R) -> String {
    let mut guardado: Vec<u8> = Vec::new();
    let mut pedaco = [0u8; 8192];
    loop {
        match fluxo.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                if (guardado.len() as u64) < TETO_FLUXO {
                    let fim = ((TETO_FLUXO as usize) - guardado.len()).min(n);
                    guardado.extend_from_slice(&pedaco[..fim]);
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&guardado).into_owned()
}

/// Corta a saída nas últimas linhas, com teto de chars, e esconde a raiz.
fn montar_cauda(stdout: &str, stderr: &str, raiz: &Path) -> String {
    let mut linhas: Vec<&str> = Vec::new();
    for parte in [stdout, stderr] {
        linhas.extend(parte.lines());
    }
    let fim = linhas.len().saturating_sub(CAUDA_LINHAS);
    let mut texto: String = linhas[fim..].join("\n");
    if texto.chars().count() > CAUDA_CHARS {
        let inicio = texto
            .char_indices()
            .nth(texto.chars().count() - CAUDA_CHARS)
            .map(|(i, _)| i)
            .unwrap_or_default();
        texto = texto[inicio..].to_string();
    }
    // Troca o caminho absoluto da raiz por `<raiz>` para não vazar caminhos.
    let raiz_texto = raiz.to_string_lossy();
    if !raiz_texto.is_empty() {
        texto = texto.replace(raiz_texto.as_ref(), "<raiz>");
    }
    texto
}

/// Acha a nota: última linha do stdout que começa com o prefixo e parse f64 do resto.
fn achar_nota(stdout: &str, prefixo: &str) -> Option<f64> {
    stdout
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| l.starts_with(prefixo))
        .and_then(|l| l[prefixo.len()..].trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
}

/// Roda o comando do alvo com cwd = raiz e devolve a medida (nota, quebra ou estouro).
pub fn medir(alvo: &Alvo, raiz: &Path) -> Medida {
    let inicio = Instant::now();
    let limite = Duration::from_secs(alvo.tempo_limite_s);

    let mut comando = Command::new(&alvo.comando[0]);
    comando
        .args(&alvo.comando[1..])
        .current_dir(raiz)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut filho = match comando.spawn() {
        Ok(f) => f,
        Err(e) => {
            return Medida::Quebrou {
                codigo: None,
                cauda: format!("não consegui rodar: {}", e),
                duracao_ms: inicio.elapsed().as_millis() as u64,
            };
        }
    };

    // Lê os pipes em duas threads para não travar se a saída crescer muito.
    let stdout_pipe = filho.stdout.take();
    let stderr_pipe = filho.stderr.take();
    let t_stdout = std::thread::spawn(move || stdout_pipe.map(ler_fluxo).unwrap_or_default());
    let t_stderr = std::thread::spawn(move || stderr_pipe.map(ler_fluxo).unwrap_or_default());

    let codigo;
    loop {
        match filho.try_wait() {
            Ok(Some(status)) => {
                codigo = status.code();
                break;
            }
            Ok(None) => {
                if inicio.elapsed() >= limite {
                    // Estourou: mata e espera encerrar.
                    let _ = filho.kill();
                    let _ = filho.wait();
                    // Não espera as threads de leitura: um neto do comando (ex.: o `ping` de um
                    // script) pode segurar o pipe aberto depois do kill; elas acabam sozinhas.
                    drop(t_stdout);
                    drop(t_stderr);
                    return Medida::Estourou {
                        limite_s: alvo.tempo_limite_s,
                    };
                }
                std::thread::sleep(PASSO);
            }
            Err(_) => {
                codigo = None;
                break;
            }
        }
    }

    let stdout = t_stdout.join().unwrap_or_default();
    let stderr = t_stderr.join().unwrap_or_default();
    let duracao_ms = inicio.elapsed().as_millis() as u64;
    let cauda = montar_cauda(&stdout, &stderr, raiz);

    if codigo != Some(0) {
        return Medida::Quebrou {
            codigo,
            cauda,
            duracao_ms,
        };
    }
    match achar_nota(&stdout, &alvo.prefixo_nota) {
        Some(valor) => Medida::Nota { valor, duracao_ms },
        None => Medida::Quebrou {
            codigo: Some(0),
            cauda,
            duracao_ms,
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;

    fn alvo_comando(comando: &[&str]) -> Alvo {
        Alvo {
            nome: "teste".into(),
            objetivo: "teste".into(),
            comando: comando.iter().map(|s| s.to_string()).collect(),
            prefixo_nota: "nota:".into(),
            direcao: super::super::alvo::Direcao::Menor,
            tempo_limite_s: 5,
            max_tentativas: 20,
            custo_por_linha_pct: 0.05,
            paciencia: None,
            empacou_apos: 3,
            max_trocas: 2,
            editaveis: vec!["src/".into()],
            selados: vec![],
        }
    }

    #[test]
    #[cfg(unix)]
    fn le_nota_da_ultima_linha() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo lixo; echo nota: 1.5"]);
        match medir(&alvo, dir.path()) {
            Medida::Nota { valor, .. } => assert_eq!(valor, 1.5),
            outro => panic!("deveria ser Nota, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(unix)]
    fn codigo_3_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo nota: 2; exit 3"]);
        match medir(&alvo, dir.path()) {
            Medida::Quebrou { codigo, cauda, .. } => {
                assert_eq!(codigo, Some(3));
                assert!(cauda.contains("nota: 2"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(unix)]
    fn sem_nota_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo nada aqui"]);
        match medir(&alvo, dir.path()) {
            Medida::Quebrou { cauda, .. } => {
                assert!(cauda.contains("nada aqui"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(unix)]
    fn dorme_estoura_rapido() {
        let dir = tempfile::tempdir().unwrap();
        let mut alvo = alvo_comando(&["sh", "-c", "sleep 5; echo nota: 1"]);
        alvo.tempo_limite_s = 1;
        let inicio = Instant::now();
        match medir(&alvo, dir.path()) {
            Medida::Estourou { limite_s } => assert_eq!(limite_s, 1),
            outro => panic!("deveria ser Estourou, foi {:?}", outro),
        }
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    #[test]
    #[cfg(unix)]
    fn programa_que_nao_existe_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sem-nome-absurdo-xyz"]);
        match medir(&alvo, dir.path()) {
            Medida::Quebrou { codigo, cauda, .. } => {
                assert_eq!(codigo, None);
                assert!(cauda.starts_with("não consegui rodar:"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    /// O comando imprime a pasta atual (= raiz) e sai sem nota: a cauda troca a raiz por `<raiz>`.
    #[test]
    fn cauda_esconde_raiz() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path().canonicalize().unwrap();
        let raiz = PathBuf::from(raiz.to_string_lossy().trim_start_matches(r"\\?\"));
        #[cfg(unix)]
        let alvo = alvo_comando(&["sh", "-c", "pwd"]);
        #[cfg(windows)]
        let alvo = alvo_comando(&["cmd", "/C", "cd"]);
        match medir(&alvo, &raiz) {
            Medida::Quebrou { cauda, .. } => {
                assert!(cauda.contains("<raiz>"), "cauda: {}", cauda);
                assert!(
                    !cauda.contains(&*raiz.to_string_lossy()),
                    "cauda: {}",
                    cauda
                );
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    /// Nota com espaço à esquerda vale; NaN e infinito não valem.
    #[test]
    fn nota_indentada_e_nao_finita() {
        assert_eq!(achar_nota("  nota: 2.5  ", "nota:"), Some(2.5));
        assert_eq!(achar_nota("nota: NaN", "nota:"), None);
        assert_eq!(achar_nota("nota: inf", "nota:"), None);
        assert_eq!(achar_nota("\u{a0}nota: 1", "nota:"), Some(1.0));
    }

    #[test]
    #[cfg(windows)]
    fn le_nota_da_ultima_linha() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo lixo & echo nota: 1.5"]);
        match medir(&alvo, dir.path()) {
            Medida::Nota { valor, .. } => assert_eq!(valor, 1.5),
            outro => panic!("deveria ser Nota, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(windows)]
    fn codigo_3_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo nota: 2 & exit 3"]);
        match medir(&alvo, dir.path()) {
            Medida::Quebrou { codigo, .. } => assert_eq!(codigo, Some(3)),
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(windows)]
    fn sem_nota_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo nada aqui"]);
        match medir(&alvo, dir.path()) {
            Medida::Quebrou { .. } => {}
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[test]
    #[cfg(windows)]
    fn dorme_estoura_rapido() {
        let dir = tempfile::tempdir().unwrap();
        let mut alvo = alvo_comando(&["cmd", "/C", "ping -n 6 127.0.0.1 >nul & echo nota: 1"]);
        alvo.tempo_limite_s = 1;
        let inicio = Instant::now();
        match medir(&alvo, dir.path()) {
            Medida::Estourou { limite_s } => assert_eq!(limite_s, 1),
            outro => panic!("deveria ser Estourou, foi {:?}", outro),
        }
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }
}
