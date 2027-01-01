//! Como rodar o original para gravar o comportamento dele.
//!
//! [`ComandoOriginal`] roda um programa de fora (o script Python de uma skill, uma CLI) com o
//! contrato do assimilador: a entrada vai em JSON pelo stdin; saída 0 com stdout em JSON (ou
//! texto) é sucesso; saída diferente de 0 é erro, com o tipo lido da última linha do stderr no
//! formato `TipoDoErro: mensagem` (o formato do traceback do Python e dos erros do Node).
//!
//! O processo roda numa pasta temporária vazia, com o ambiente limpo (só `PATH` e o mínimo do
//! sistema), tempo limite e os dublês HTTP e SMTP apontados por variáveis. O executor do
//! `zylos-sandbox` (nativo, Docker ou WASM) entra como outra implementação de [`Original`] no
//! lote 2, junto com o plugin `wasm32-wasip2`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::effects::{Efeito, HttpResponseRule, SinkHttp, SinkSmtp};
use crate::porte::{Ambiente, Porte};
use crate::record::Resultado;
use crate::{ErroAssimilador, Res};

/// Algo que sabe rodar o comportamento de referência.
pub trait Original: Send + Sync {
    /// Uma linha que diz o que está rodando (vai para a auditoria).
    fn descricao(&self) -> String;
    fn executar(
        &self,
        entrada: &Value,
        regras: &[HttpResponseRule],
    ) -> Res<(Resultado, Vec<Efeito>)>;
}

/// Uma implementação Rust usada como referência (testes e self-test).
pub struct OriginalEmProcesso<P: Porte> {
    pub nome: String,
    pub porte: P,
}

impl<P: Porte> Original for OriginalEmProcesso<P> {
    fn descricao(&self) -> String {
        format!("em processo: {}", self.nome)
    }
    fn executar(
        &self,
        entrada: &Value,
        regras: &[HttpResponseRule],
    ) -> Res<(Resultado, Vec<Efeito>)> {
        let mut amb = Ambiente::novo(regras.to_vec(), Vec::new());
        let r = self.porte.chamar(entrada, &mut amb);
        if let Some(v) = amb.violacoes().first() {
            return Err(ErroAssimilador::Original(format!(
                "a referência violou o ambiente: {v:?}"
            )));
        }
        Ok((r, amb.tirar_efeitos()))
    }
}

/// Um programa de fora rodado como processo.
#[derive(Debug, Clone)]
pub struct ComandoOriginal {
    pub programa: String,
    pub args: Vec<String>,
    /// Arquivos que o programa precisa (o script da skill): de onde vêm e onde ficam na pasta
    /// temporária.
    arquivos: Vec<(PathBuf, PathBuf)>,
    pub tempo_limite: Duration,
    /// Variáveis extras (a skill pode precisar de uma configuração fixa).
    pub env: Vec<(String, String)>,
}

impl ComandoOriginal {
    pub fn novo(programa: impl Into<String>, args: &[&str]) -> Self {
        ComandoOriginal {
            programa: programa.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            arquivos: Vec::new(),
            tempo_limite: Duration::from_secs(30),
            env: Vec::new(),
        }
    }

    /// Copia o arquivo para a raiz da pasta temporária, só com o nome dele.
    pub fn com_arquivo(self, caminho: impl Into<PathBuf>) -> Self {
        let caminho = caminho.into();
        let nome = caminho.file_name().map(PathBuf::from).unwrap_or_default();
        self.com_arquivo_em(caminho, nome)
    }

    /// Copia o arquivo para `destino`, relativo à pasta temporária, com as subpastas dele.
    pub fn com_arquivo_em(
        mut self,
        caminho: impl Into<PathBuf>,
        destino: impl Into<PathBuf>,
    ) -> Self {
        self.arquivos.push((caminho.into(), destino.into()));
        self
    }
}

/// `true` quando o caminho aponta um arquivo abaixo da pasta em que for aplicado: sem `..`, sem
/// raiz e sem unidade de disco.
pub fn caminho_interno(caminho: &Path) -> bool {
    use std::path::Component;
    caminho.file_name().is_some()
        && caminho
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// Variáveis do sistema que um interpretador precisa para subir.
const ENV_BASE: &[&str] = &[
    "PATH",
    "SYSTEMROOT",
    "SystemRoot",
    "WINDIR",
    "COMSPEC",
    "PATHEXT",
    "TEMP",
    "TMP",
    "LANG",
];

/// O último pedaço do caminho. Olha as duas barras, porque a gravação do Windows pode ser lida em
/// outro sistema.
fn so_o_nome(caminho: &str) -> &str {
    caminho
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(caminho)
}

/// Troca um argumento que aponta um lugar do computador (`C:\pasta\a.py`, `/home/x/a.py`,
/// `--dados=C:\pasta`) só pelo nome final. O resto fica como está.
fn sem_pasta_do_computador(arg: &str) -> String {
    let (antes, valor) = match arg.split_once('=') {
        Some((chave, valor)) if chave.starts_with('-') => (&arg[..=chave.len()], valor),
        _ => ("", arg),
    };
    let b = valor.as_bytes();
    let do_windows =
        b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
    // `/c` é opção de programa do Windows, não caminho.
    let da_raiz = valor.starts_with(['/', '\\']) && valor[1..].contains(['/', '\\']);
    if do_windows || da_raiz {
        format!("{antes}{}", so_o_nome(valor))
    } else {
        arg.to_string()
    }
}

impl Original for ComandoOriginal {
    fn descricao(&self) -> String {
        let args: Vec<String> = self
            .args
            .iter()
            .map(|a| sem_pasta_do_computador(a))
            .collect();
        format!("processo: {} {}", so_o_nome(&self.programa), args.join(" "))
    }

    fn executar(
        &self,
        entrada: &Value,
        regras: &[HttpResponseRule],
    ) -> Res<(Resultado, Vec<Efeito>)> {
        let http = SinkHttp::iniciar(regras.to_vec())?;
        let smtp = SinkSmtp::iniciar()?;
        let pasta = tempfile::tempdir()?;
        for (origem, destino) in &self.arquivos {
            if !caminho_interno(destino) {
                return Err(ErroAssimilador::Original(format!(
                    "destino fora da pasta de trabalho: {}",
                    origem.display()
                )));
            }
            let alvo = pasta.path().join(destino);
            if let Some(sub) = alvo.parent() {
                std::fs::create_dir_all(sub)?;
            }
            std::fs::copy(origem, alvo)?;
        }

        let mut cmd = Command::new(&self.programa);
        cmd.args(&self.args)
            .current_dir(pasta.path())
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for k in ENV_BASE {
            if let Ok(v) = std::env::var(k) {
                cmd.env(k, v);
            }
        }
        let smtp_end = smtp.endereco();
        cmd.env("HOME", pasta.path())
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env("PYTHONHASHSEED", "0")
            .env("ZYLOS_HTTP_DUBLE", http.url_base())
            .env("HTTP_PROXY", http.url_base())
            .env("http_proxy", http.url_base())
            .env("NO_PROXY", "")
            .env("no_proxy", "")
            .env("ZYLOS_SMTP_DUBLE", smtp_end.to_string())
            .env("SMTP_HOST", smtp_end.ip().to_string())
            .env("SMTP_PORT", smtp_end.port().to_string());
        for (k, v) in &self.env {
            cmd.env(k, v);
        }

        let mut filho = cmd.spawn().map_err(|e| {
            ErroAssimilador::Original(format!("não consegui iniciar {}: {e}", self.programa))
        })?;
        if let Some(mut stdin) = filho.stdin.take() {
            let _ = stdin.write_all(serde_json::to_string(entrada)?.as_bytes());
        }
        let mut out = filho.stdout.take();
        let mut err = filho.stderr.take();
        let le_out = std::thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(o) = out.as_mut() {
                let _ = o.read_to_end(&mut s);
            }
            s
        });
        let le_err = std::thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(e) = err.as_mut() {
                let _ = e.read_to_end(&mut s);
            }
            s
        });
        let inicio = Instant::now();
        let status = loop {
            if let Some(s) = filho.try_wait()? {
                break s;
            }
            if inicio.elapsed() > self.tempo_limite {
                let _ = filho.kill();
                let _ = filho.wait();
                return Err(ErroAssimilador::Original(format!(
                    "passou de {:?} e foi parado",
                    self.tempo_limite
                )));
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let stdout = String::from_utf8_lossy(&le_out.join().unwrap_or_default()).to_string();
        let stderr = String::from_utf8_lossy(&le_err.join().unwrap_or_default()).to_string();

        let resultado = if status.success() {
            Resultado::Ok {
                valor: ler_saida(&stdout),
            }
        } else {
            let (erro, mensagem) = ler_erro(&stderr).unwrap_or_else(|| {
                (
                    format!("saida:{}", status.code().unwrap_or(-1)),
                    String::new(),
                )
            });
            Resultado::Erro { erro, mensagem }
        };
        let mut efeitos = http.tirar();
        efeitos.extend(smtp.tirar());
        Ok((resultado, efeitos))
    }
}

/// stdout em JSON quando der; senão o texto sem espaços nas pontas.
pub fn ler_saida(stdout: &str) -> Value {
    let t = stdout.trim();
    if t.is_empty() {
        return Value::Null;
    }
    serde_json::from_str(t).unwrap_or_else(|_| Value::String(t.to_string()))
}

/// Procura, de baixo para cima, uma linha `Tipo: mensagem` em que `Tipo` parece nome de erro
/// (`ValueError`, `ZeroDivisionError`, `TypeError`, `mod.MeuErro`, `KeyboardInterrupt`).
pub fn ler_erro(stderr: &str) -> Option<(String, String)> {
    for linha in stderr.lines().rev() {
        let linha = linha.trim();
        let (tipo, msg) = match linha.split_once(':') {
            Some((t, m)) => (t.trim(), m.trim()),
            None => (linha, ""),
        };
        let nome = tipo.rsplit('.').next().unwrap_or(tipo);
        let identificador = !tipo.is_empty()
            && tipo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
            && tipo.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        let parece_erro = ["Error", "Exception", "Interrupt", "Exit", "Warning"]
            .iter()
            .any(|s| nome.ends_with(s));
        if identificador && parece_erro {
            return Some((tipo.to_string(), msg.to_string()));
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    /// A descrição vai para o `recording.json`, que a promoção publica (defeito 305).
    #[test]
    fn descricao_nao_leva_pasta_do_computador() {
        for (programa, args, esperado) in [
            (
                "python3",
                &["adaptador.py"][..],
                "processo: python3 adaptador.py",
            ),
            (
                r"C:\Users\fulana\Python312\python.exe",
                &["adaptador.py"],
                "processo: python.exe adaptador.py",
            ),
            (
                r"C:\Python312\python.exe",
                &[r"D:\proj\a.py", r"--dados=C:/x/y.json", "-u"],
                "processo: python.exe a.py --dados=y.json -u",
            ),
            (
                "/home/fulana/venv/bin/python",
                &["/opt/s/a.py"],
                "processo: python a.py",
            ),
            (
                "cmd",
                &["/c", "sub/a.bat", "https://a.b/c"],
                "processo: cmd /c sub/a.bat https://a.b/c",
            ),
        ] {
            assert_eq!(ComandoOriginal::novo(programa, args).descricao(), esperado);
        }
    }

    #[test]
    fn le_ultima_linha_do_traceback() {
        let tb = "Traceback (most recent call last):\n  File \"x.py\", line 3\nZeroDivisionError: division by zero\n";
        assert_eq!(
            ler_erro(tb),
            Some(("ZeroDivisionError".into(), "division by zero".into()))
        );
        assert_eq!(ler_erro("nada aqui"), None);
        assert_eq!(ler_saida(" {\"a\":1} \n"), serde_json::json!({"a": 1}));
        assert_eq!(ler_saida("oi\n"), serde_json::json!("oi"));
    }

    #[test]
    fn caminho_interno_recusa_o_que_sai_da_pasta() {
        for bom in ["a.py", "scripts/a.py", "./scripts/a.py"] {
            assert!(caminho_interno(Path::new(bom)), "{bom}");
        }
        for ruim in ["", ".", "..", "../a.py", "scripts/../../a.py", "/etc/a.py"] {
            assert!(!caminho_interno(Path::new(ruim)), "{ruim}");
        }
        #[cfg(windows)]
        for ruim in ["C:a.py", "C:\\a.py", "\\a.py"] {
            assert!(!caminho_interno(Path::new(ruim)), "{ruim}");
        }
    }
}
