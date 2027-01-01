//! Mede um alvo: roda o comando com tempo fixo e devolve o resultado como `Medida`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

use zylos_processos::arvore::{self, Execucao};

use super::alvo::Alvo;
use super::resultado;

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
        /// Pico de memória do comando e de tudo o que ele abriu, em KB, quando dá para saber.
        #[serde(default)]
        pico_kb: Option<u64>,
        /// O resultado a conferir com o do original (F98.2); vazio quando o alvo não confere.
        #[serde(default)]
        resultado: String,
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

/// A pasta de compilação de uma cópia. Cada cópia tem a sua, mesmo com `CARGO_TARGET_DIR`
/// definida na máquina: numa pasta só, o original e a mudança se sobrescreveriam.
fn compilados(raiz: &Path) -> PathBuf {
    raiz.join("target")
}

fn comando_em(argv: &[String], raiz: &Path) -> tokio::process::Command {
    let pasta = compilados(raiz);
    let texto = pasta.to_string_lossy();
    let mut args = argv.iter().map(|a| a.replace("{compilados}", &texto));
    let mut c = tokio::process::Command::new(args.next().unwrap_or_default());
    c.args(args)
        .current_dir(raiz)
        .env("CARGO_TARGET_DIR", &pasta);
    c
}

/// Roda e separa o que não é nota: `Err` já é a medida da falha.
async fn correr(
    argv: &[String],
    raiz: &Path,
    limite_s: u64,
) -> Result<(String, String, Execucao), Medida> {
    let execucao = arvore::medir(comando_em(argv, raiz), Duration::from_secs(limite_s))
        .await
        .map_err(|e| Medida::Quebrou {
            codigo: None,
            cauda: format!("não consegui rodar: {e}"),
            duracao_ms: 0,
        })?;
    let Some(status) = execucao.status else {
        return Err(Medida::Estourou { limite_s });
    };
    let texto = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let (stdout, stderr) = (texto(&execucao.stdout), texto(&execucao.stderr));
    if !status.success() {
        return Err(Medida::Quebrou {
            codigo: status.code(),
            cauda: montar_cauda(&stdout, &stderr, raiz),
            duracao_ms: execucao.duracao.as_millis() as u64,
        });
    }
    Ok((stdout, stderr, execucao))
}

/// Compila a cópia em `raiz`, se o alvo pedir. `Err` é a medida da falha.
pub async fn preparar(alvo: &Alvo, raiz: &Path) -> Result<(), Medida> {
    if alvo.preparar.is_empty() {
        return Ok(());
    }
    correr(&alvo.preparar, raiz, alvo.tempo_preparar_s)
        .await
        .map(|_| ())
}

/// Roda o comando do alvo com cwd = raiz e devolve a medida (nota, quebra ou estouro). No fim,
/// nenhum processo aberto pelo comando continua vivo.
pub async fn medir(alvo: &Alvo, raiz: &Path) -> Medida {
    if let Err(e) = resultado::limpar(alvo, raiz) {
        return Medida::Quebrou {
            codigo: None,
            cauda: e,
            duracao_ms: 0,
        };
    }
    let (stdout, stderr, execucao) = match correr(&alvo.comando, raiz, alvo.tempo_limite_s).await {
        Ok(x) => x,
        Err(m) => return m,
    };
    let duracao_ms = execucao.duracao.as_millis() as u64;
    let lido = match achar_nota(&stdout, &alvo.prefixo_nota) {
        None => Err(montar_cauda(&stdout, &stderr, raiz)),
        Some(valor) => resultado::colher(alvo, raiz, &stdout).map(|r| (valor, r)),
    };
    match lido {
        Ok((valor, resultado)) => Medida::Nota {
            valor,
            duracao_ms,
            pico_kb: execucao.pico_kb,
            resultado,
        },
        Err(cauda) => Medida::Quebrou {
            codigo: Some(0),
            cauda,
            duracao_ms,
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Instant;

    fn alvo_comando(comando: &[&str]) -> Alvo {
        let texto = r#"
nome = "teste"
objetivo = "teste"
comando = ["x"]
prefixo_nota = "nota:"
direcao = "menor"
tempo_limite_s = 5
sem_conferencia = "teste"
editaveis = ["src/"]
"#;
        Alvo {
            comando: comando.iter().map(|s| s.to_string()).collect(),
            ..toml::from_str(texto).unwrap()
        }
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn le_nota_da_ultima_linha() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo lixo; echo nota: 1.5"]);
        match medir(&alvo, dir.path()).await {
            Medida::Nota { valor, .. } => assert_eq!(valor, 1.5),
            outro => panic!("deveria ser Nota, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn codigo_3_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo nota: 2; exit 3"]);
        match medir(&alvo, dir.path()).await {
            Medida::Quebrou { codigo, cauda, .. } => {
                assert_eq!(codigo, Some(3));
                assert!(cauda.contains("nota: 2"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn sem_nota_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sh", "-c", "echo nada aqui"]);
        match medir(&alvo, dir.path()).await {
            Medida::Quebrou { cauda, .. } => {
                assert!(cauda.contains("nada aqui"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn dorme_estoura_rapido() {
        let dir = tempfile::tempdir().unwrap();
        let mut alvo = alvo_comando(&["sh", "-c", "sleep 5; echo nota: 1"]);
        alvo.tempo_limite_s = 1;
        let inicio = Instant::now();
        match medir(&alvo, dir.path()).await {
            Medida::Estourou { limite_s } => assert_eq!(limite_s, 1),
            outro => panic!("deveria ser Estourou, foi {:?}", outro),
        }
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn programa_que_nao_existe_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["sem-nome-absurdo-xyz"]);
        match medir(&alvo, dir.path()).await {
            Medida::Quebrou { codigo, cauda, .. } => {
                assert_eq!(codigo, None);
                assert!(cauda.starts_with("não consegui rodar:"));
            }
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    /// O comando imprime a pasta atual (= raiz) e sai sem nota: a cauda troca a raiz por `<raiz>`.
    #[tokio::test]
    async fn cauda_esconde_raiz() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path().canonicalize().unwrap();
        let raiz = PathBuf::from(raiz.to_string_lossy().trim_start_matches(r"\\?\"));
        #[cfg(unix)]
        let alvo = alvo_comando(&["sh", "-c", "pwd"]);
        #[cfg(windows)]
        let alvo = alvo_comando(&["cmd", "/C", "cd"]);
        match medir(&alvo, &raiz).await {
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

    #[tokio::test]
    #[cfg(windows)]
    async fn le_nota_da_ultima_linha() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo lixo & echo nota: 1.5"]);
        match medir(&alvo, dir.path()).await {
            Medida::Nota { valor, .. } => assert_eq!(valor, 1.5),
            outro => panic!("deveria ser Nota, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(windows)]
    async fn codigo_3_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo nota: 2 & exit 3"]);
        match medir(&alvo, dir.path()).await {
            Medida::Quebrou { codigo, .. } => assert_eq!(codigo, Some(3)),
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(windows)]
    async fn sem_nota_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_comando(&["cmd", "/C", "echo nada aqui"]);
        match medir(&alvo, dir.path()).await {
            Medida::Quebrou { .. } => {}
            outro => panic!("deveria ser Quebrou, foi {:?}", outro),
        }
    }

    #[tokio::test]
    #[cfg(windows)]
    async fn dorme_estoura_rapido() {
        let dir = tempfile::tempdir().unwrap();
        let mut alvo = alvo_comando(&["cmd", "/C", "ping -n 6 127.0.0.1 >nul & echo nota: 1"]);
        alvo.tempo_limite_s = 1;
        let inicio = Instant::now();
        match medir(&alvo, dir.path()).await {
            Medida::Estourou { limite_s } => assert_eq!(limite_s, 1),
            outro => panic!("deveria ser Estourou, foi {:?}", outro),
        }
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    /// F98.3: o neto que o comando deixou para trás morre com o estouro.
    #[tokio::test]
    #[cfg(unix)]
    async fn estouro_encerra_os_netos() {
        let dir = tempfile::tempdir().unwrap();
        let mut alvo = alvo_comando(&["sh", "-c", "(sleep 2; echo vivo > neto.txt) & wait"]);
        alvo.tempo_limite_s = 1;
        assert!(matches!(
            medir(&alvo, dir.path()).await,
            Medida::Estourou { .. }
        ));
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(!dir.path().join("neto.txt").exists());
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn cada_copia_compila_na_propria_pasta() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = Alvo {
            preparar: [
                "sh",
                "-c",
                "mkdir -p \"$CARGO_TARGET_DIR\" && echo 7 > {compilados}/n",
            ]
            .map(String::from)
            .to_vec(),
            ..alvo_comando(&["sh", "-c", "echo nota: $(cat {compilados}/n)"])
        };
        preparar(&alvo, dir.path()).await.unwrap();
        assert!(dir.path().join("target/n").exists());
        assert!(matches!(
            medir(&alvo, dir.path()).await,
            Medida::Nota { valor, .. } if valor == 7.0
        ));
    }
}
