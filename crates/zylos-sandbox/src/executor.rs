//! Escada de executores de código (F17 do `docs/PLANO-100.md`).
//!
//! `codigo.executar` não depende mais só do Docker: cada forma de rodar código implementa
//! [`Executor`] e a [`Escada`] escolhe o primeiro disponível que entende a linguagem pedida,
//! na ordem configurada (`docker`, `podman`, `wasm` por padrão; `wsl` entra só se pedido).
//!
//! Todos seguem o mesmo contrato: o espaço de trabalho do agente aparece como `/work`, o
//! código não tem rede, o tempo e a memória são limitados, e a saída volta em memória.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Saída máxima guardada de stdout e de stderr (o resto é cortado com aviso).
pub const MAX_SAIDA: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Linguagem {
    Python,
    /// JavaScript. No Docker/Podman/WSL roda no Node; no WASM, no QuickJS.
    #[serde(alias = "node", alias = "js")]
    Javascript,
    Bash,
}

impl Linguagem {
    pub fn de_nome(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "python" | "python3" | "py" => Some(Linguagem::Python),
            "node" | "javascript" | "js" | "nodejs" => Some(Linguagem::Javascript),
            "bash" | "sh" | "shell" => Some(Linguagem::Bash),
            _ => None,
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Linguagem::Python => "python",
            Linguagem::Javascript => "javascript",
            Linguagem::Bash => "bash",
        }
    }

    pub fn extensao(self) -> &'static str {
        match self {
            Linguagem::Python => "py",
            Linguagem::Javascript => "js",
            Linguagem::Bash => "sh",
        }
    }
}

/// Quão separado do computador o código fica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Isolamento {
    /// Distro WSL: kernel e arquivos compartilhados com a VM do WSL.
    Fraco,
    Medio,
    /// Contêiner sem rede ou WebAssembly sem acesso ao sistema.
    Forte,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capacidades {
    pub linguagens: Vec<Linguagem>,
    /// Consegue usar pacotes com código nativo (numpy, pandas...).
    pub pacotes_nativos: bool,
    /// Poderia ter rede se configurado (o zylos sempre roda sem).
    pub rede_possivel: bool,
    pub isolamento: Isolamento,
    /// Observação curta para o diagnóstico (o que roda, o que não roda).
    pub observacao: String,
}

/// Resposta de "dá para usar este executor agora?".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Disponibilidade {
    pub disponivel: bool,
    /// Por que sim ou por que não, em português claro.
    pub detalhe: String,
    /// O que fazer para ligar, quando não está disponível.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub como_resolver: Option<String>,
}

impl Disponibilidade {
    pub fn sim(detalhe: impl Into<String>) -> Self {
        Disponibilidade {
            disponivel: true,
            detalhe: detalhe.into(),
            como_resolver: None,
        }
    }
    pub fn nao(detalhe: impl Into<String>, como_resolver: impl Into<String>) -> Self {
        Disponibilidade {
            disponivel: false,
            detalhe: detalhe.into(),
            como_resolver: Some(como_resolver.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PedidoExecucao {
    pub linguagem: Linguagem,
    pub codigo: String,
    /// Pasta que aparece como `/work`. Precisa existir.
    pub pasta_trabalho: PathBuf,
    pub tempo_limite: Duration,
    pub memoria_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoExecucao {
    /// Qual executor rodou (`docker`, `podman`, `wsl`, `wasm`).
    pub executor: String,
    pub codigo_saida: i64,
    pub saida: String,
    pub erros: String,
    /// Cortado por tempo ou memória.
    pub morto: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motivo_morte: Option<String>,
}

#[derive(Debug, Error)]
pub enum ErroExecucao {
    #[error("{executor} não está disponível: {detalhe}")]
    Indisponivel { executor: String, detalhe: String },
    #[error("{executor} não roda {linguagem}: {dica}")]
    LinguagemNaoSuportada {
        executor: String,
        linguagem: String,
        dica: String,
    },
    #[error("nenhum executor de código disponível para {linguagem}. {detalhes}")]
    NenhumDisponivel { linguagem: String, detalhes: String },
    #[error("runtime: {0}")]
    Runtime(String),
    #[error("falha ao executar: {0}")]
    Falha(String),
}

#[async_trait]
pub trait Executor: Send + Sync {
    /// Nome curto e estável (`docker`, `podman`, `wsl`, `wasm`).
    fn nome(&self) -> &'static str;
    fn capacidades(&self) -> Capacidades;
    /// Verifica de verdade (pergunta ao daemon, procura o binário, confere a distro).
    async fn verificar(&self) -> Disponibilidade;
    async fn disponivel(&self) -> bool {
        self.verificar().await.disponivel
    }
    async fn executar(&self, pedido: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao>;
}

/// Uma linha do diagnóstico (`zylos-cli doutor`, `GET /api/v1/sistema/executores`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDiagnostico {
    pub nome: String,
    /// Posição na escada (0 = primeiro a ser tentado). `None` = existe mas fora da escada.
    pub ordem: Option<usize>,
    #[serde(flatten)]
    pub disponibilidade: Disponibilidade,
    pub capacidades: Capacidades,
}

/// Executores em ordem de preferência.
#[derive(Clone, Default)]
pub struct Escada {
    executores: Vec<Arc<dyn Executor>>,
}

impl Escada {
    pub fn nova(executores: Vec<Arc<dyn Executor>>) -> Self {
        Escada { executores }
    }

    pub fn nomes(&self) -> Vec<&'static str> {
        self.executores.iter().map(|e| e.nome()).collect()
    }

    pub fn executores(&self) -> &[Arc<dyn Executor>] {
        &self.executores
    }

    /// O primeiro executor disponível que entende a linguagem. O erro diz, para cada
    /// executor, por que ele não serviu e o que fazer.
    pub async fn escolher(&self, linguagem: Linguagem) -> Result<Arc<dyn Executor>, ErroExecucao> {
        let mut motivos = Vec::new();
        for e in &self.executores {
            if !e.capacidades().linguagens.contains(&linguagem) {
                motivos.push(format!("{}: não roda {}", e.nome(), linguagem.nome()));
                continue;
            }
            let d = e.verificar().await;
            if d.disponivel {
                return Ok(e.clone());
            }
            let mut m = format!("{}: {}", e.nome(), d.detalhe);
            if let Some(r) = d.como_resolver {
                m.push_str(&format!(" ({r})"));
            }
            motivos.push(m);
        }
        Err(ErroExecucao::NenhumDisponivel {
            linguagem: linguagem.nome().into(),
            detalhes: motivos.join("; "),
        })
    }

    pub async fn diagnostico(&self) -> Vec<ItemDiagnostico> {
        let mut v = Vec::new();
        for (i, e) in self.executores.iter().enumerate() {
            v.push(ItemDiagnostico {
                nome: e.nome().into(),
                ordem: Some(i),
                disponibilidade: e.verificar().await,
                capacidades: e.capacidades(),
            });
        }
        v
    }
}

/// Corta um texto em [`MAX_SAIDA`] caracteres, avisando quanto tinha.
pub fn cortar(t: &str) -> String {
    let n = t.chars().count();
    if n > MAX_SAIDA {
        let mut s: String = t.chars().take(MAX_SAIDA).collect();
        s.push_str(&format!("\n[cortado: {n} caracteres]"));
        s
    } else {
        t.to_string()
    }
}

/// Identificador curto para nomes de arquivos e contêineres.
pub fn id_curto() -> String {
    format!("{:012x}", rand::random::<u64>() & 0xffff_ffff_ffff)
}

/// Grava o código em `<pasta>/.zylos/run-<id>.<ext>` e devolve o caminho relativo a `/work`.
pub fn gravar_codigo(pedido: &PedidoExecucao, id: &str) -> Result<String, ErroExecucao> {
    let pasta = pedido.pasta_trabalho.join(".zylos");
    std::fs::create_dir_all(&pasta).map_err(|e| ErroExecucao::Falha(e.to_string()))?;
    let nome = format!("run-{id}.{}", pedido.linguagem.extensao());
    std::fs::write(pasta.join(&nome), &pedido.codigo)
        .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
    Ok(format!(".zylos/{nome}"))
}

/// Caminho sem o prefixo `\\?\` que o `canonicalize` põe no Windows (Docker, Podman e
/// WSL não entendem esse formato).
pub fn caminho_simples(p: &std::path::Path) -> String {
    let s = p.to_string_lossy();
    if let Some(r) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{r}")
    } else if let Some(r) = s.strip_prefix(r"\\?\") {
        r.to_string()
    } else {
        s.into_owned()
    }
}

/// Procura um programa no PATH (com as extensões do Windows).
pub fn achar_no_path(programa: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
            .split(';')
            .map(|s| s.to_ascii_lowercase())
            .chain(std::iter::once(String::new()))
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let p = dir.join(format!("{programa}{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Falso {
        nome: &'static str,
        ok: bool,
        ling: Vec<Linguagem>,
        chamadas: AtomicUsize,
    }

    #[async_trait]
    impl Executor for Falso {
        fn nome(&self) -> &'static str {
            self.nome
        }
        fn capacidades(&self) -> Capacidades {
            Capacidades {
                linguagens: self.ling.clone(),
                pacotes_nativos: false,
                rede_possivel: false,
                isolamento: Isolamento::Forte,
                observacao: String::new(),
            }
        }
        async fn verificar(&self) -> Disponibilidade {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            if self.ok {
                Disponibilidade::sim("ok")
            } else {
                Disponibilidade::nao("desligado", "ligue")
            }
        }
        async fn executar(&self, _: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
            unreachable!()
        }
    }

    fn falso(nome: &'static str, ok: bool, ling: &[Linguagem]) -> Arc<dyn Executor> {
        Arc::new(Falso {
            nome,
            ok,
            ling: ling.to_vec(),
            chamadas: AtomicUsize::new(0),
        })
    }

    #[tokio::test]
    async fn escolhe_o_primeiro_disponivel_que_entende_a_linguagem() {
        use Linguagem::*;
        let e = Escada::nova(vec![
            falso("docker", false, &[Python, Javascript, Bash]),
            falso("wasm", true, &[Python, Javascript]),
        ]);
        assert_eq!(e.escolher(Python).await.unwrap().nome(), "wasm");
        let erro = e.escolher(Bash).await.err().unwrap().to_string();
        assert!(erro.contains("docker: desligado (ligue)"), "{erro}");
        assert!(erro.contains("wasm: não roda bash"), "{erro}");
    }

    #[test]
    fn nomes_de_linguagem() {
        assert_eq!(Linguagem::de_nome("node"), Some(Linguagem::Javascript));
        assert_eq!(Linguagem::de_nome("Python3"), Some(Linguagem::Python));
        assert_eq!(Linguagem::de_nome("ruby"), None);
        let l: Linguagem = serde_json::from_str("\"node\"").unwrap();
        assert_eq!(l, Linguagem::Javascript);
    }

    #[test]
    fn tira_prefixo_verbatim_do_windows() {
        use std::path::Path;
        assert_eq!(caminho_simples(Path::new(r"\\?\C:\Users\x")), r"C:\Users\x");
        assert_eq!(caminho_simples(Path::new(r"\\?\UNC\srv\a")), r"\\srv\a");
        assert_eq!(caminho_simples(Path::new("/tmp/a")), "/tmp/a");
    }

    #[test]
    fn corta_saida_longa() {
        let t = "a".repeat(MAX_SAIDA + 5);
        assert!(cortar(&t).ends_with(&format!("[cortado: {} caracteres]", MAX_SAIDA + 5)));
        assert_eq!(cortar("oi"), "oi");
    }
}
