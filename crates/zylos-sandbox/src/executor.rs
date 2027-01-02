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
    /// F56.12: rede só pelo proxy de saída (porta em 127.0.0.1 e variáveis do proxy e dos
    /// marcadores do cofre). `None` = sem rede, como sempre. Executor que não sabe prender a
    /// rede nessa porta recusa o pedido.
    pub rede: Option<RedeProxy>,
}

/// Executor que não sabe prender a rede na porta do proxy recusa pedido com rede (a escada
/// passa para o próximo).
pub fn recusar_rede(p: &PedidoExecucao, executor: &str) -> Result<(), ErroExecucao> {
    match p.rede {
        Some(_) => Err(ErroExecucao::Indisponivel {
            executor: executor.into(),
            detalhe: "não sabe limitar a rede ao proxy de saída (F56.12)".into(),
        }),
        None => Ok(()),
    }
}

/// Rede pelo proxy de saída (F56.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedeProxy {
    pub porta: u16,
    /// A porta é a de um serviço da própria execução (F80.5), não a do proxy: no Windows o
    /// código conecta sem a ponte, porque os dois estão no mesmo AppContainer.
    pub direta: bool,
    /// Variáveis a somar no ambiente do processo (proxy, certificado, marcadores).
    pub ambiente: Vec<(String, String)>,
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
    /// 63.7: o canário antes da execução mostrou que a trava não está contendo.
    #[error("a contenção do sandbox falhou no canário, execução abortada: {0}")]
    ContencaoFurou(String),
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
    /// Pode rodar esta linguagem agora? Por padrão é o [`Executor::verificar`]; quem acha
    /// o interpretador de cada linguagem na hora (o `nativo`) responde por linguagem, para a
    /// escada passar adiante em vez de escolher um executor que vai recusar (B2, rodada 2).
    async fn verificar_linguagem(&self, _linguagem: Linguagem) -> Disponibilidade {
        self.verificar().await
    }
    /// O interpretador que vai rodar esta linguagem, quando é um programa deste computador.
    async fn programa_de(&self, _linguagem: Linguagem) -> Option<PathBuf> {
        None
    }
    async fn executar(&self, pedido: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao>;
    /// Quem sabe guardar o ambiente entre chamadas usa a chave da conversa; os outros
    /// rodam do zero.
    async fn executar_na_conversa(
        &self,
        pedido: &PedidoExecucao,
        _conversa: &str,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        self.executar(pedido).await
    }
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
            let d = e.verificar_linguagem(linguagem).await;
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

/// Identificador curto para nomes de arquivos e contêineres.
pub fn id_curto() -> String {
    format!("{:012x}", rand::random::<u64>() & 0xffff_ffff_ffff)
}

/// Grava o código em `<pasta>/.zylos/run-<id>.<ext>` e devolve o caminho relativo a `/work`.
pub fn gravar_codigo(pedido: &PedidoExecucao, id: &str) -> Result<String, ErroExecucao> {
    let pasta = pasta_zylos_segura(&pedido.pasta_trabalho)
        .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
    gravar_codigo_em(&pasta, pedido, id).map(|nome| format!(".zylos/{nome}"))
}

/// Grava o código em `<pasta>/run-<id>.<ext>` e devolve o nome do arquivo.
pub(crate) fn gravar_codigo_em(
    pasta: &std::path::Path,
    pedido: &PedidoExecucao,
    id: &str,
) -> Result<String, ErroExecucao> {
    let falha = |e: std::io::Error| ErroExecucao::Falha(e.to_string());
    let nome = format!("run-{id}.{}", pedido.linguagem.extensao());
    // create_new = O_EXCL: não segue um link que o código de uma execução anterior tenha
    // deixado com este nome.
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(pasta.join(&nome))
        .map_err(falha)?;
    std::io::Write::write_all(&mut f, pedido.codigo.as_bytes()).map_err(falha)?;
    Ok(nome)
}

/// `.zylos` dentro da pasta de trabalho, garantidamente uma pasta de verdade.
///
/// O código de uma execução anterior pode ter trocado `.zylos` por um link (symlink ou
/// junção) para fora da pasta; o zylos, que roda sem sandbox, gravaria e apagaria lá. Se
/// não for uma pasta comum, o link é removido (só o link) e a pasta é recriada.
pub fn pasta_zylos_segura(trabalho: &std::path::Path) -> std::io::Result<PathBuf> {
    let pasta = trabalho.join(".zylos");
    match std::fs::symlink_metadata(&pasta) {
        Ok(m) if m.file_type().is_dir() && !m.file_type().is_symlink() => {}
        Ok(_) => {
            if std::fs::remove_file(&pasta).is_err() {
                // junção ou link de pasta no Windows
                std::fs::remove_dir(&pasta)?;
            }
            std::fs::create_dir(&pasta)?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => std::fs::create_dir(&pasta)?,
        Err(e) => return Err(e),
    }
    let m = std::fs::symlink_metadata(&pasta)?;
    if !m.file_type().is_dir() || m.file_type().is_symlink() {
        return Err(std::io::Error::other(".zylos não é uma pasta comum"));
    }
    Ok(pasta)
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
    let exts = zylos_egress::sistema::Sistema::ATUAL
        .extensoes_do_path(std::env::var("PATHEXT").ok().as_deref());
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

    /// Como o `nativo` com Node mas sem Python utilizável: diz que roda Python nas
    /// capacidades e está disponível, mas não para Python.
    struct SemPython;

    #[async_trait]
    impl Executor for SemPython {
        fn nome(&self) -> &'static str {
            "nativo"
        }
        fn capacidades(&self) -> Capacidades {
            Capacidades {
                linguagens: vec![Linguagem::Python, Linguagem::Javascript],
                pacotes_nativos: true,
                rede_possivel: false,
                isolamento: Isolamento::Medio,
                observacao: String::new(),
            }
        }
        async fn verificar(&self) -> Disponibilidade {
            Disponibilidade::sim("node ok")
        }
        async fn verificar_linguagem(&self, l: Linguagem) -> Disponibilidade {
            if l == Linguagem::Python {
                Disponibilidade::nao("python não está instalado neste computador", "instale")
            } else {
                self.verificar().await
            }
        }
        async fn executar(&self, _: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
            unreachable!()
        }
    }

    /// B2 (rodada 2): Python ia para o nativo, que falhava; agora passa para o WASM.
    #[tokio::test]
    async fn linguagem_indisponivel_passa_para_o_proximo() {
        use Linguagem::*;
        let e = Escada::nova(vec![
            Arc::new(SemPython),
            falso("wasm", true, &[Python, Javascript]),
        ]);
        assert_eq!(e.escolher(Python).await.unwrap().nome(), "wasm");
        assert_eq!(e.escolher(Javascript).await.unwrap().nome(), "nativo");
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
}
