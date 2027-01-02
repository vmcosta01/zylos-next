//! Agentes de código externos como ferramentas (F27B, 27.8 a 27.12 e 27.14).
//!
//! O zylos entrega uma tarefa a um agente de código que o usuário já tem instalado (Claude
//! Code, Codex CLI) e lê o que ele faz, passo a passo, pelo formato JSON de cada um:
//!
//! - [`AgenteExterno`]: o contrato (`nome`, `disponivel`, `executar`), com o
//!   [`PedidoAgente`] (tarefa, pasta, [`Permissoes`], tempo, modelo, sessão para retomar) e
//!   o fluxo de [`EventoAgente`] (texto, raciocínio, ferramenta, resultado, fim com custo).
//! - [`claude`] e [`codex`]: as duas CLIs, lidas linha a linha.
//! - [`DelegarCodigo`] (`codigo.delegar_claude`, `codigo.delegar_codex`): a ferramenta que o
//!   bot chama. Pede aprovação por padrão. Quando a permissão deixa editar, o agente trabalha
//!   numa cópia `git worktree` do repositório, nunca na pasta real; o resultado traz o diff,
//!   guardado com um id.
//! - [`AplicarDelegacao`] (`codigo.aplicar_delegacao`): o segundo aceite. Aplica o diff
//!   guardado na pasta real, também com aprovação por padrão.
//! - [`diagnostico`]: o que o `zylos-cli doutor` mostra (instalado, versão, logado).
//!
//! Os agentes externos são programas de terceiros que o usuário instala; o zylos não traz
//! código deles. O caminho de cada um vem de `ZYLOS_CLAUDE_BIN` e `ZYLOS_CODEX_BIN` (padrão:
//! `claude` e `codex` no PATH).

pub mod acp;
pub mod claude;
pub mod codex;
mod copia_leitura;
pub mod envelope;
pub mod fotografia;
mod sessoes;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use zylos_posse::dono;

use crate::arquivos::{raiz, resolver};
use crate::auditoria_externa::{auditar, declarados, Auditoria, Mudancas};
use crate::programador::{git, repositorio, rodar};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Mais passos guardados no resultado (o resto só conta).
const MAX_PASSOS: usize = 300;
/// Mais caracteres do diff no texto que volta ao modelo (o diff inteiro fica guardado).
const MAX_DIFF_TEXTO: usize = 20_000;
/// Mais caracteres do diff nos dados da chamada (rastro e interface).
const MAX_DIFF_DADOS: usize = 200_000;
/// Mais caracteres da saída de erro guardados para a mensagem de falha.
const MAX_STDERR: usize = 4_000;
/// Tempo padrão de uma delegação, em minutos.
const MINUTOS_PADRAO: u64 = 20;
/// Tempo máximo de uma delegação, em minutos.
const MINUTOS_MAX: u64 = 120;

/// O que o agente externo pode fazer na pasta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Permissoes {
    /// Só lê e responde. Roda direto na pasta, sem cópia.
    SoLeitura,
    /// Edita arquivos, sem rodar comandos (no Codex, comandos ficam presos no sandbox dele).
    #[default]
    Edicao,
    /// Edita e roda comandos (testes, build).
    EdicaoComComandos,
}

impl Permissoes {
    pub fn edita(self) -> bool {
        !matches!(self, Permissoes::SoLeitura)
    }

    fn de_texto(s: &str) -> Option<Self> {
        match s {
            "so_leitura" => Some(Permissoes::SoLeitura),
            "edicao" => Some(Permissoes::Edicao),
            "edicao_com_comandos" => Some(Permissoes::EdicaoComComandos),
            _ => None,
        }
    }
}

/// Uma tarefa para o agente externo.
#[derive(Debug, Clone)]
pub struct PedidoAgente {
    pub tarefa: String,
    /// Pasta onde o agente trabalha (já resolvida e conferida).
    pub pasta: PathBuf,
    pub permissoes: Permissoes,
    pub orcamento_tempo: Duration,
    pub modelo: Option<String>,
    /// Sessão anterior do agente para continuar (`--resume` no Claude Code).
    pub retomar: Option<String>,
}

/// Um passo do agente externo, já traduzido para o zylos.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EventoAgente {
    Inicio {
        sessao: Option<String>,
        modelo: Option<String>,
    },
    Texto {
        texto: String,
    },
    Pensamento {
        texto: String,
    },
    Ferramenta {
        id: String,
        nome: String,
        entrada: Value,
    },
    ResultadoFerramenta {
        id: String,
        saida: String,
        erro: bool,
    },
    Fim {
        resposta: Option<String>,
        sessao: Option<String>,
        custo_usd: Option<f64>,
        tokens_entrada: Option<u64>,
        tokens_saida: Option<u64>,
        erro: Option<String>,
    },
}

/// O que sobrou de uma execução do agente externo.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResultadoAgente {
    pub resposta: String,
    pub sessao: Option<String>,
    pub modelo: Option<String>,
    pub custo_usd: Option<f64>,
    pub tokens_entrada: Option<u64>,
    pub tokens_saida: Option<u64>,
    pub passos: Vec<EventoAgente>,
    /// Passos que não couberam em `passos`.
    pub passos_cortados: usize,
    /// O agente disse que falhou (a resposta pode estar vazia).
    pub erro: Option<String>,
}

impl ResultadoAgente {
    /// Junta um evento ao resultado (a ordem importa: o último texto vira a resposta se o
    /// agente não mandar uma no fim).
    pub fn juntar(&mut self, ev: &EventoAgente) {
        match ev {
            EventoAgente::Inicio { sessao, modelo } => {
                if sessao.is_some() {
                    self.sessao = sessao.clone();
                }
                if modelo.is_some() {
                    self.modelo = modelo.clone();
                }
            }
            EventoAgente::Texto { texto } => {
                if !texto.trim().is_empty() {
                    self.resposta = texto.clone();
                }
            }
            EventoAgente::Fim {
                resposta,
                sessao,
                custo_usd,
                tokens_entrada,
                tokens_saida,
                erro,
            } => {
                if let Some(r) = resposta.as_ref().filter(|r| !r.trim().is_empty()) {
                    self.resposta = r.clone();
                }
                if sessao.is_some() {
                    self.sessao = sessao.clone();
                }
                self.custo_usd = custo_usd.or(self.custo_usd);
                self.tokens_entrada = tokens_entrada.or(self.tokens_entrada);
                self.tokens_saida = tokens_saida.or(self.tokens_saida);
                if erro.is_some() {
                    self.erro = erro.clone();
                }
                return;
            }
            _ => {}
        }
        if self.passos.len() < MAX_PASSOS {
            self.passos.push(ev.clone());
        } else {
            self.passos_cortados += 1;
        }
    }
}

/// Se o agente está pronto para uso nesta máquina.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Disponibilidade {
    pub nome: String,
    /// O programa procurado (caminho ou nome no PATH).
    pub programa: String,
    pub instalado: bool,
    pub versao: Option<String>,
    /// `Some(true)` = há sinal de login (sem ler credenciais); `None` = não dá para saber.
    pub logado: Option<bool>,
    pub detalhe: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub como_resolver: Option<String>,
}

/// O contrato de um agente de código externo.
#[async_trait]
pub trait AgenteExterno: Send + Sync {
    /// Nome curto (`claude`, `codex`): vira `codigo.delegar_<nome>`.
    fn nome(&self) -> &str;
    /// Nome para pessoas (`Claude Code`).
    fn titulo(&self) -> &str;
    async fn disponivel(&self) -> Disponibilidade;
    /// Em só leitura, este agente pode gravar sem perguntar: recebe uma cópia da pasta (292).
    fn le_numa_copia(&self) -> bool {
        false
    }
    /// Roda a tarefa. Cada passo vai para `eventos` assim que chega; o resultado junta tudo.
    async fn executar(
        &self,
        pedido: &PedidoAgente,
        eventos: mpsc::UnboundedSender<EventoAgente>,
        cancelar: CancellationToken,
    ) -> Result<ResultadoAgente, String>;
}

/// Onde achar os agentes e onde guardar as delegações.
#[derive(Debug, Clone)]
pub struct OpcoesAgentes {
    pub claude: String,
    pub codex: String,
    /// Pasta das delegações (cópias de trabalho e diffs): `ZYLOS_DELEGACOES_DIR`, senão
    /// `~/.zylos/delegacoes`.
    pub pasta_delegacoes: PathBuf,
    /// Pasta pessoal (para procurar sinais de login sem ler credenciais).
    pub casa: Option<PathBuf>,
    /// Agentes ACP (`~/.zylos/agentes_acp.toml` por cima das fichas de fábrica).
    pub fichas_acp: Vec<zylos_acp::fichas::FichaAgente>,
}

/// O programa padrão de um agente externo. No Windows o `CreateProcess` só acha um nome sem
/// extensão se ele for `.exe`: o Codex instalado pelo npm é `codex.cmd` (com um `codex` sem
/// extensão ao lado, que é script de shell). Aqui o PATH é varrido na ordem do `PATHEXT` e o
/// primeiro arquivo achado vira o caminho completo; fora do Windows, ou sem achar, fica o nome.
pub(crate) fn programa_padrao(nome: &str, ambiente: &dyn Fn(&str) -> Option<String>) -> String {
    if !cfg!(windows) {
        return nome.into();
    }
    no_path_do_windows(nome, ambiente).unwrap_or_else(|| nome.into())
}

/// O caminho completo do programa, varrendo o `PATH` com as extensões do `PATHEXT`.
fn no_path_do_windows(nome: &str, ambiente: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    // Com pasta no nome, quem configurou já disse onde está.
    if nome.contains(['/', '\\', ':']) {
        return None;
    }
    let path = ambiente("PATH")?;
    let exts = ambiente("PATHEXT").unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into());
    for dir in std::env::split_paths(&path) {
        for ext in exts.split(';').map(str::trim).filter(|e| !e.is_empty()) {
            let p = dir.join(format!("{nome}{}", ext.to_ascii_lowercase()));
            if p.is_file() {
                return Some(p.to_string_lossy().into_owned());
            }
        }
    }
    None
}

impl OpcoesAgentes {
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let valor = |k: &str| ambiente(k).filter(|v| !v.trim().is_empty());
        OpcoesAgentes {
            claude: valor("ZYLOS_CLAUDE_BIN")
                .unwrap_or_else(|| programa_padrao("claude", ambiente)),
            codex: valor("ZYLOS_CODEX_BIN").unwrap_or_else(|| programa_padrao("codex", ambiente)),
            pasta_delegacoes: valor("ZYLOS_DELEGACOES_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("delegacoes")),
            casa: valor("USERPROFILE")
                .or_else(|| valor("HOME"))
                .map(PathBuf::from),
            fichas_acp: {
                let caminho = zylos_acp::fichas::caminho_padrao(ambiente);
                zylos_acp::fichas::carregar(&caminho).unwrap_or_else(|e| {
                    tracing::warn!(erro = %e, "agentes ACP: usando só as fichas de fábrica");
                    zylos_acp::fichas::de_fabrica()
                })
            },
        }
    }

    pub fn agentes(&self) -> Vec<Arc<dyn AgenteExterno>> {
        vec![
            Arc::new(claude::ClaudeCode::novo(&self.claude, self.casa.clone())),
            Arc::new(codex::Codex::novo(&self.codex, self.casa.clone())),
        ]
    }

    pub fn agentes_acp(&self) -> Vec<Arc<dyn AgenteExterno>> {
        self.fichas_acp
            .iter()
            .map(|f| Arc::new(acp::AgenteAcp::novo(f.clone())) as _)
            .collect()
    }

    /// O agente que serve de cérebro (27.13/27.26): `acp = false` procura entre os de linha
    /// de comando (`claude`, `codex`); `acp = true`, entre as fichas ACP pelo nome.
    pub fn por_nome(&self, nome: &str, acp: bool) -> Option<Arc<dyn AgenteExterno>> {
        let todos = if acp {
            self.agentes_acp()
        } else {
            self.agentes()
        };
        todos.into_iter().find(|a| a.nome() == nome)
    }
}

/// As ferramentas `codigo.delegar_*` e `codigo.aplicar_delegacao`.
pub fn ferramentas(op: &OpcoesAgentes) -> Vec<Arc<dyn Ferramenta>> {
    ferramentas_com_contexto(op, None)
}

/// Como `ferramentas`, mas com uma fonte de contexto para injetar na
/// primeira delegação de cada sessão.
pub fn ferramentas_com_contexto(
    op: &OpcoesAgentes,
    fonte: Option<Arc<dyn envelope::FonteContexto>>,
) -> Vec<Arc<dyn Ferramenta>> {
    let mut v: Vec<Arc<dyn Ferramenta>> = op
        .agentes()
        .into_iter()
        .map(|a| {
            let mut d = DelegarCodigo::novo(a, op.pasta_delegacoes.clone());
            if let Some(f) = &fonte {
                d = d.com_contexto(f.clone());
            }
            Arc::new(d) as Arc<dyn Ferramenta>
        })
        .collect();
    let mut acp = DelegarCodigo::acp(op.agentes_acp(), op.pasta_delegacoes.clone());
    if let Some(f) = &fonte {
        acp = acp.com_contexto(f.clone());
    }
    v.push(Arc::new(acp));
    v.push(Arc::new(AplicarDelegacao::novo(
        op.pasta_delegacoes.clone(),
    )));
    v
}

/// Diagnóstico de todos os agentes (para o `doutor` e o assistente).
pub async fn diagnostico(op: &OpcoesAgentes) -> Vec<Disponibilidade> {
    let mut v = Vec::new();
    for a in op.agentes().into_iter().chain(op.agentes_acp()) {
        v.push(a.disponivel().await);
    }
    v
}

// ---------------------------------------------------------------------------------------
// Rodar uma CLI que fala JSON por linha.

/// Uma tarefa que começa com `-` viraria opção da CLI: um espaço na frente não muda o sentido.
pub(crate) fn tarefa_segura(t: &str) -> String {
    if t.starts_with('-') {
        format!(" {t}")
    } else {
        t.to_string()
    }
}

/// Roda `cmd`, lê o stdout linha a linha (cada linha JSON passa por `ler`) e junta os
/// eventos. Linhas que não são JSON são ignoradas. Mata o processo no cancelamento e no fim
/// do tempo.
pub(crate) async fn rodar_jsonl(
    mut cmd: Command,
    limite: Duration,
    cancelar: CancellationToken,
    eventos: mpsc::UnboundedSender<EventoAgente>,
    mut ler: impl FnMut(&Value) -> Vec<EventoAgente> + Send,
) -> Result<ResultadoAgente, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    zylos_processos::arvore::preparar(&mut cmd);
    zylos_processos::ninhada::marcar(&mut cmd);
    let mut filho = cmd
        .spawn()
        .map_err(|e| format!("não deu para iniciar o agente: {e}"))?;
    // Solta em qualquer saída daqui (até com a tarefa abortada) e leva os netos: a CLI abre
    // outros programas, que continuavam vivos (defeito 97).
    let arvore = zylos_processos::arvore::Arvore::prender(&filho)
        .inspect_err(|e| tracing::warn!("não deu para prender os filhos do agente: {e}"))
        .ok();
    let stdout = filho.stdout.take().ok_or("sem stdout do agente")?;
    let mut stderr = filho.stderr.take().ok_or("sem stderr do agente")?;
    let erro_tarefa = tokio::spawn(async move {
        let mut b = Vec::new();
        let _ = stderr.read_to_end(&mut b).await;
        let t = String::from_utf8_lossy(&b).into_owned();
        let n = t.chars().count();
        if n > MAX_STDERR {
            t.chars().skip(n - MAX_STDERR).collect()
        } else {
            t
        }
    });
    let mut res = ResultadoAgente::default();
    let mut linhas = BufReader::new(stdout).lines();
    let leitura = async {
        while let Some(l) = linhas.next_line().await.map_err(|e| e.to_string())? {
            let l = l.trim();
            if !l.starts_with('{') {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(l) else {
                continue;
            };
            for ev in ler(&v) {
                res.juntar(&ev);
                let _ = eventos.send(ev);
            }
        }
        Ok::<(), String>(())
    };
    let r = tokio::select! {
        r = tokio::time::timeout(limite, leitura) => match r {
            Ok(r) => r,
            Err(_) => Err(format!("o agente passou do tempo de {} min", limite.as_secs() / 60)),
        },
        _ = cancelar.cancelled() => Err("cancelada".to_string()),
    };
    if let Err(e) = r {
        let _ = filho.kill().await;
        return Err(e);
    }
    let status = tokio::time::timeout(Duration::from_secs(10), filho.wait()).await;
    // Um neto vivo segura a saída de erro aberta, e a linha de baixo esperaria por ele.
    drop(arvore);
    let erro_saida = erro_tarefa.await.unwrap_or_default();
    match status {
        Ok(Ok(s)) if s.success() => Ok(res),
        Ok(Ok(s)) => {
            if res.erro.is_none() {
                let motivo = erro_saida.trim();
                res.erro = Some(if motivo.is_empty() {
                    format!("o agente saiu com {s}")
                } else {
                    format!("o agente saiu com {s}: {motivo}")
                });
            }
            Ok(res)
        }
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => {
            let _ = filho.kill().await;
            Ok(res)
        }
    }
}

/// A primeira linha de um comando de versão (até 10 s). Erro = não achou ou não respondeu.
pub(crate) async fn versao(programa: &str, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new(programa);
    // Perguntar a versão já roda o programa: sem as chaves do zylos (defeito 121).
    zylos_acp::limpar_ambiente(&mut c, &[]);
    c.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let saida = tokio::time::timeout(Duration::from_secs(10), c.output())
        .await
        .map_err(|_| "não respondeu em 10 s".to_string())?
        .map_err(|e| e.to_string())?;
    let t = String::from_utf8_lossy(&saida.stdout);
    let t = t.lines().next().unwrap_or("").trim().to_string();
    if saida.status.success() && !t.is_empty() {
        Ok(t)
    } else {
        Err(format!("saiu com {}", saida.status))
    }
}

// ---------------------------------------------------------------------------------------
// Delegações: cópia de trabalho, diff guardado, segundo aceite.

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn novo_id(agente: &str) -> String {
    let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
    format!(
        "{agente}-{}-{}-{n}-{}",
        chrono::Utc::now().format("%Y%m%d%H%M%S"),
        std::process::id(),
        sufixo_aleatorio()
    )
}

/// `modelo` e `retomar` vão para a linha de comando do agente: só um nome simples, sem
/// começar com `-` (senão viram opção, ex. `--dangerously-bypass-approvals-and-sandbox`).
pub fn valor_de_opcao_seguro(v: &str) -> bool {
    v.len() <= 200
        && v.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:/@".contains(c))
}

/// Um id que ninguém adivinha (a pasta das delegações é da máquina toda).
fn sufixo_aleatorio() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_string()
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// O que fica guardado de uma delegação com edição.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Meta {
    agente: String,
    /// Repositório, relativo ao espaço de trabalho da execução.
    repositorio: String,
    execucao: String,
    /// Bot que delegou: só ele aplica.
    #[serde(default)]
    bot: Option<String>,
    arquivos: Vec<String>,
    aplicada: bool,
    /// O que a conferência achou (F39.68), para quem aprova a aplicação. Vazio: nada a dizer.
    #[serde(default)]
    aviso: String,
}

/// Apaga a cópia de trabalho quando a delegação termina, inclusive se a chamada for
/// cancelada no meio. A pasta da delegação sai junto, com a marca de dono, quando não guarda
/// mudanças: cancelar deixava as duas para sempre (233).
struct Arvore {
    repo: PathBuf,
    raiz: PathBuf,
    caminho: PathBuf,
    dir: PathBuf,
    id: String,
}

impl Drop for Arvore {
    fn drop(&mut self) {
        if let Err(e) = dono::conferir(&self.dir, "delegacao", &self.id) {
            tracing::warn!("não apago a árvore de {}: {e}", self.id);
            return;
        }
        // O agente (ou o git) cancelado pode levar um instante para morrer, e no Windows a
        // pasta em uso não sai: insiste por até 2 s. Só depois vem a
        // lista do git: com a pasta em uso, o `worktree remove` falharia.
        for _ in 0..40 {
            if std::fs::remove_dir_all(&self.caminho).is_ok() || !self.caminho.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        // Antes do `remove`: uma entrada pela metade pode fazer o git desistir de todas.
        tirar_pela_metade(&self.repo, &self.caminho);
        let sem_hooks = self.raiz.join(".zylos").join("sem-hooks");
        let _ = std::process::Command::new("git")
            .current_dir(&self.repo)
            .env("GIT_TERMINAL_PROMPT", "0")
            .arg("-c")
            .arg(format!("core.hooksPath={}", sem_hooks.display()))
            // Duas vezes: o `worktree add` cortado no meio deixa a cópia trancada, e o `prune`
            // não tira da lista do git uma cópia trancada.
            .args(["worktree", "remove", "--force", "--force"])
            .arg(&self.caminho)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = std::process::Command::new("git")
            .current_dir(&self.repo)
            .args(["worktree", "prune"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        // `remove_dir` só tira pasta vazia: a que tem `mudancas.patch` fica.
        if std::fs::remove_dir(&self.dir).is_ok() {
            if let Err(e) = dono::esquecer(&self.dir, "delegacao", &self.id) {
                tracing::warn!("a marca da delegação {} ficou: {e}", self.id);
            }
        }
    }
}

/// O `worktree add` morto no começo deixa em `.git/worktrees` uma entrada trancada e pela metade: o
/// `remove` não a tira e o `prune` pula a trancada. Só tira entrada com o nome das nossas cópias, e
/// que passe 1 s assim: um git vivo termina de escrever logo em seguida.
fn tirar_pela_metade(repo: &Path, copia: &Path) {
    let Some(nome) = copia.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let Ok(saida) = std::process::Command::new("git")
        .current_dir(repo)
        .args(["rev-parse", "--git-common-dir"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return;
    };
    let comum = String::from_utf8_lossy(&saida.stdout);
    if !saida.status.success() || comum.trim().is_empty() {
        return;
    }
    let lista = repo.join(comum.trim()).join("worktrees");
    let mut sobras: Vec<PathBuf> = std::fs::read_dir(lista)
        .into_iter()
        .flatten()
        .flatten()
        // O git põe um número no fim quando o nome já existe.
        .filter(|e| {
            let e = e.file_name();
            let numero = e.to_str().and_then(|e| e.strip_prefix(nome));
            numero.is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(|e| e.path())
        .filter(|e| pela_metade(e))
        .collect();
    if sobras.is_empty() {
        return;
    }
    std::thread::sleep(Duration::from_secs(1));
    sobras.retain(|e| pela_metade(e));
    for e in sobras {
        if let Err(erro) = std::fs::remove_dir_all(&e) {
            tracing::warn!("não tirei da lista do git a cópia cortada no começo: {erro}");
        }
    }
}

/// Trancada, e com o `gitdir` (onde fica a cópia) faltando ou incompleto, ou com o `commondir`
/// criado e ainda vazio: o git cria cada arquivo e só depois escreve nele.
fn pela_metade(entrada: &Path) -> bool {
    let ler = |nome: &str| std::fs::read(entrada.join(nome));
    let sem_endereco = match ler("gitdir") {
        Ok(t) => !t.trim_ascii_end().ends_with(b".git"),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    entrada.join("locked").exists()
        && (sem_endereco || ler("commondir").is_ok_and(|t| t.is_empty()))
}

async fn git_ou_erro(
    pasta: &Path,
    raiz: &Path,
    args: &[&str],
    ctx: &Contexto,
) -> Result<String, ErroFerramenta> {
    let r = rodar(git(pasta, raiz, args), ctx, Duration::from_secs(120)).await?;
    if r.codigo == Some(0) {
        Ok(r.saida)
    } else {
        Err(ErroFerramenta::falhou(format!(
            "git {} falhou: {}",
            args.first().copied().unwrap_or(""),
            r.erro.trim()
        )))
    }
}

async fn fotografar(pasta: &Path) -> fotografia::Fotografia {
    let pasta = pasta.to_path_buf();
    tokio::task::spawn_blocking(move || fotografia::Fotografia::tirar(&pasta, fotografia::MAX_NOS))
        .await
        .unwrap_or_else(|_| fotografia::Fotografia::sem_prova())
}

/// F39.68: o que mudou na pasta de verdade enquanto o agente trabalhava na cópia. Sem as
/// pastas (mudam de data junto com o arquivo) nem o que compilar e o zylos mexem sozinhos.
fn na_pasta_real(pasta: &Path, mexidos: Vec<String>) -> Vec<String> {
    mexidos
        .into_iter()
        .filter(|c| {
            !c.split('/')
                .any(|p| matches!(p, "target" | "node_modules" | ".zylos"))
                && !pasta.join(c).is_dir()
        })
        .collect()
}

fn cortar(t: &str, max: usize) -> String {
    crate::corte::inicio(t, max, |n| {
        format!("\n[cortado: {n} caracteres; o diff inteiro está guardado]")
    })
}

/// `codigo.delegar_<agente>`.
pub struct DelegarCodigo {
    /// Um agente (`codigo.delegar_claude`) ou vários escolhidos por `agente`
    /// (`codigo.delegar_acp`).
    agentes: Vec<Arc<dyn AgenteExterno>>,
    multiplo: bool,
    pasta_delegacoes: PathBuf,
    contexto: Option<Arc<dyn envelope::FonteContexto>>,
    perfil: Perfil,
}

impl DelegarCodigo {
    /// `codigo.delegar_acp`: um agente ACP escolhido pelo argumento `agente`.
    pub fn acp(agentes: Vec<Arc<dyn AgenteExterno>>, pasta_delegacoes: PathBuf) -> Self {
        let nomes: Vec<String> = agentes.iter().map(|a| a.nome().to_string()).collect();
        let mut d = Self::novo_com(
            "codigo.delegar_acp".into(),
            format!(
                "a um agente de código pelo ACP (Agent Client Protocol; disponíveis: {}; outros em \
                 ~/.zylos/agentes_acp.toml; os pedidos de permissão dele seguem as `permissoes` \
                 aprovadas nesta chamada)",
                nomes.join(", ")
            ),
            agentes,
            pasta_delegacoes,
        );
        d.multiplo = true;
        d.perfil.esquema["properties"]["agente"] = json!({
            "type": "string", "minLength": 1, "maxLength": 40,
            "description": format!("Qual agente ACP: {}", nomes.join(", "))
        });
        d.perfil.esquema["required"] = json!(["tarefa", "agente"]);
        d.perfil.campos_equivalencia.push("agente".into());
        d
    }

    /// Liga uma fonte de contexto: na primeira delegação da sessão, o
    /// `ZYLOS.md` da pasta e os fatos do bot vão junto com a tarefa.
    pub fn com_contexto(mut self, f: Arc<dyn envelope::FonteContexto>) -> Self {
        self.contexto = Some(f);
        self
    }

    pub fn novo(agente: Arc<dyn AgenteExterno>, pasta_delegacoes: PathBuf) -> Self {
        let nome = format!("codigo.delegar_{}", agente.nome());
        let titulo = format!("ao {} instalado nesta máquina", agente.titulo());
        Self::novo_com(nome, titulo, vec![agente], pasta_delegacoes)
    }

    fn novo_com(
        nome: String,
        titulo: String,
        agentes: Vec<Arc<dyn AgenteExterno>>,
        pasta_delegacoes: PathBuf,
    ) -> Self {
        let descricao = format!(
            "Entrega uma tarefa de código {} e devolve a resposta dele. \
             Com permissão de edição, ele trabalha numa cópia (git worktree) do repositório e o \
             resultado traz o diff com um id; nada muda na pasta real até \
             `codigo.aplicar_delegacao` com esse id. Use `so_leitura` para perguntas sobre o \
             código. `retomar` continua a sessão de uma delegação anterior. \
             O ZYLOS.md da pasta e os fatos do bot vão junto com a tarefa.",
            titulo
        );
        let perfil = Perfil::novo(
            nome,
            descricao,
            json!({
                "type": "object",
                "properties": {
                    "tarefa": {"type": "string", "minLength": 1, "maxLength": 20000,
                               "description": "O que o agente deve fazer, com o contexto necessário"},
                    "caminho": {"type": "string",
                                "description": "Pasta do espaço de trabalho onde ele trabalha (padrão: a raiz)"},
                    "permissoes": {"type": "string", "enum": ["so_leitura", "edicao", "edicao_com_comandos"],
                                   "description": "Padrão: edicao"},
                    "minutos": {"type": "integer", "minimum": 1, "maximum": MINUTOS_MAX,
                                "description": "Tempo máximo (padrão 20)"},
                    "modelo": {"type": "string", "maxLength": 200},
                    "retomar": {"type": "string", "maxLength": 200,
                                "description": "Sessão devolvida por uma delegação anterior"}
                },
                "required": ["tarefa"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        )
        .com_aprovacao_por_padrao(true)
        // A tarefa vai para o provedor do agente externo (sai da máquina).
        .com_envio_para_fora(true)
        .com_campos_sensiveis(&["tarefa"])
        // F39.68: a conferência do que ele mudou vai para o livro.
        .com_evidencia()
        .com_equivalencia(&["tarefa", "caminho", "permissoes", "modelo", "retomar"])
        .com_tempo_limite(Duration::from_secs(MINUTOS_MAX * 60 + 120));
        DelegarCodigo {
            agentes,
            multiplo: false,
            pasta_delegacoes,
            contexto: None,
            perfil,
        }
    }
}

fn opcao(a: &Value, campo: &str) -> Result<Option<String>, ErroFerramenta> {
    match a[campo].as_str().map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) if valor_de_opcao_seguro(v) => Ok(Some(v.to_string())),
        Some(v) => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "{campo} {v:?} inválido (letras, números e - _ . : / @, sem começar com -)"
        ))),
    }
}

#[async_trait]
impl Ferramenta for DelegarCodigo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let tarefa = a["tarefa"].as_str().unwrap_or("").trim().to_string();
        if tarefa.is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos("tarefa vazia".into()));
        }
        let permissoes = match a["permissoes"].as_str() {
            Some(p) => Permissoes::de_texto(p)
                .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos(format!("permissoes {p:?}")))?,
            None => Permissoes::default(),
        };
        let minutos = a["minutos"]
            .as_u64()
            .unwrap_or(MINUTOS_PADRAO)
            .clamp(1, MINUTOS_MAX);
        let raiz = raiz(ctx)?;
        let pasta = resolver(&raiz, a["caminho"].as_str().unwrap_or("."))?;
        if !pasta.is_dir() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "caminho deve ser uma pasta do espaço de trabalho".into(),
            ));
        }
        let agente = if self.multiplo {
            let pedido = a["agente"].as_str().unwrap_or("");
            self.agentes
                .iter()
                .find(|x| x.nome() == pedido)
                .cloned()
                .ok_or_else(|| {
                    ErroFerramenta::ArgumentosInvalidos(format!(
                        "agente {pedido:?} não configurado (há: {})",
                        self.agentes
                            .iter()
                            .map(|x| x.nome())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                })?
        } else {
            self.agentes[0].clone()
        };
        let resolvedor = crate::retomada::Resolvedor::padrao();
        let (retomar, tarefa) = match (opcao(&a, "retomar")?, resolvedor.extrair(&tarefa)) {
            (Some(s), _) => (Some(s), tarefa),
            (None, Some(t)) if t.motor == agente.nome() => {
                (Some(t.sessao), resolvedor.limpar_pedido(&tarefa))
            }
            (None, Some(t)) => {
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "a sessão é de {} e o agente pedido foi {}",
                    t.motor,
                    agente.nome()
                )))
            }
            (None, None) => (None, tarefa),
        };
        let disp = agente.disponivel().await;
        if !disp.instalado {
            return Err(ErroFerramenta::falhou(format!(
                "{} não está disponível: {}{}",
                agente.titulo(),
                disp.detalhe,
                disp.como_resolver
                    .map(|c| format!(". {c}"))
                    .unwrap_or_default()
            )));
        }

        // F39.38: a guarda vale até o fim da chamada.
        let _sessao_retomada = match &retomar {
            Some(s) => Some(sessoes::ocupar(agente.nome(), s).ok_or_else(|| {
                ErroFerramenta::falhou(format!(
                    "a sessão {s} do {} já está sendo usada por outra conversa; espere ela \
                     terminar ou comece uma sessão nova (sem `retomar`)",
                    agente.titulo()
                ))
            })?),
            None => None,
        };

        // Com edição: cópia de trabalho do repositório.
        let id = novo_id(agente.nome());
        let mut copia: Option<copia_leitura::CopiaLeitura> = None;
        let mut arvore: Option<(Arvore, PathBuf, String)> = None;
        let pasta_agente = if permissoes.edita() {
            let repo = repositorio(&pasta, &raiz, ctx).await?.ok_or_else(|| {
                ErroFerramenta::falhou(
                    "para editar, a pasta precisa estar num repositório git (é assim que o diff \
                     é mostrado antes de mudar a pasta real); use permissoes = so_leitura para \
                     só perguntar",
                )
            })?;
            let repo = repo.canonicalize().unwrap_or(repo);
            if !repo.starts_with(&raiz) {
                return Err(ErroFerramenta::falhou(
                    "o repositório começa fora do espaço de trabalho",
                ));
            }
            let dir = self.pasta_delegacoes.join(&id);
            std::fs::create_dir_all(&dir).map_err(|e| {
                ErroFerramenta::falhou(format!("não deu para criar {}: {e}", dir.display()))
            })?;
            dono::marcar(&dir, "delegacao", &id).map_err(|e| {
                ErroFerramenta::falhou(format!("não deu para marcar {}: {e}", dir.display()))
            })?;
            let caminho = dir.join("arvore");
            let caminho_txt = caminho.to_string_lossy().into_owned();
            // Antes do `worktree add`: cancelar no meio dele deixava a cópia pela metade no disco.
            let guarda = Arvore {
                repo: repo.clone(),
                raiz: raiz.clone(),
                caminho: caminho.clone(),
                dir: dir.clone(),
                id: id.clone(),
            };
            git_ou_erro(
                &repo,
                &raiz,
                &["worktree", "add", "--detach", &caminho_txt, "HEAD"],
                ctx,
            )
            .await?;
            let dentro = pasta.strip_prefix(&repo).unwrap_or(Path::new(""));
            let rel_repo = repo
                .strip_prefix(&raiz)
                .unwrap_or(Path::new(""))
                .to_string_lossy()
                .replace('\\', "/");
            let destino = caminho.join(dentro);
            arvore = Some((guarda, dir, rel_repo));
            destino
        } else if agente.le_numa_copia() {
            let feita = copia_leitura::CopiaLeitura::criar(
                &self.pasta_delegacoes,
                agente.nome(),
                retomar.as_deref(),
                &raiz,
                &pasta,
                ctx,
            )
            .await?;
            let caminho = feita.pasta.clone();
            copia = Some(feita);
            caminho
        } else {
            pasta.clone()
        };

        // `retomar` já veio acima: do argumento ou da resposta a uma tarefa antiga (F39.37).
        // Uma vez por sessão: só na primeira delegação, sem `retomar`.
        let mut contexto_injetado = 0;
        let mut tarefa = tarefa;
        if retomar.is_none() {
            let mut partes: Vec<String> = Vec::new();
            // Da pasta verdadeira: a cópia de trabalho fica fora do espaço do bot.
            let instrucoes = envelope::instrucoes_da_pasta(&raiz, &pasta);
            if !instrucoes.trim().is_empty() {
                partes.push(instrucoes);
            }
            if let Some(fonte) = &self.contexto {
                if let Some(fatos) = envelope::buscar_contexto(fonte.as_ref(), &tarefa, ctx).await {
                    partes.push(fatos);
                }
            }
            if !partes.is_empty() {
                let contexto = envelope::preparar(&partes.join("\n\n"));
                contexto_injetado = contexto.chars().count();
                tarefa = envelope::juntar(&contexto, &tarefa);
            }
        }
        if let Some(c) = &copia {
            tarefa = c.para_a_copia(&tarefa);
        }
        let pedido = PedidoAgente {
            tarefa,
            pasta: pasta_agente,
            permissoes,
            orcamento_tempo: Duration::from_secs(minutos * 60),
            modelo: opcao(&a, "modelo")?,
            retomar,
        };
        // 63.1: fotografia antes e depois para provar se o agente mexeu ou não na pasta. Em só
        // leitura é a pasta de verdade; a cópia tem a dela.
        let pasta_foto = if permissoes.edita() {
            pedido.pasta.clone()
        } else {
            pasta.clone()
        };
        let antes = fotografar(&pasta_foto).await;
        let real_antes = match permissoes.edita() {
            true => Some(fotografar(&pasta).await),
            false => None,
        };
        let copia_antes = match &copia {
            Some(c) => Some(fotografar(&c.pasta).await),
            None => None,
        };
        let (tx, mut rx) = mpsc::unbounded_channel();
        // Os passos chegam ao rastro pelo log enquanto rodam; o resultado leva todos.
        // Também viram progresso ao vivo no chat (a cópia do canal some quando o agente
        // termina, antes de a chamada voltar).
        let nome_agente = agente.nome().to_string();
        let execucao = ctx.id_execucao.clone();
        let progresso = Contexto {
            progresso: ctx.progresso.clone(),
            ..Default::default()
        };
        let registro = tokio::spawn(async move {
            // Numa sessão nova o id só aparece aqui. Na retomada ela já é desta chamada.
            let mut _sessao_nova = None;
            while let Some(ev) = rx.recv().await {
                if let EventoAgente::Inicio {
                    sessao: Some(s), ..
                } = &ev
                {
                    _sessao_nova = _sessao_nova.or_else(|| sessoes::ocupar(&nome_agente, s));
                }
                if let EventoAgente::Ferramenta { nome, .. } = &ev {
                    tracing::info!(agente = %nome_agente, execucao = %execucao, ferramenta = %nome, "agente externo");
                    progresso.avisar(format!("{nome_agente}: {nome}"));
                }
            }
        });
        let r = agente.executar(&pedido, tx, ctx.cancelar.clone()).await;
        let _ = registro.await;
        let depois = fotografar(&pasta_foto).await;
        // Só com a prova de que nada foi tocado a tarefa pode ir a outro provedor.
        let nada_tocado = antes.nada_tocado(&depois);
        let mut res = match r {
            Ok(r) => r,
            Err(e) if e == "cancelada" => return Err(ErroFerramenta::Cancelada),
            Err(e) => {
                let prova = if nada_tocado {
                    "nada foi tocado na pasta"
                } else {
                    "a pasta pode ter sido mexida; confira antes de mandar a outro agente"
                };
                return Err(ErroFerramenta::falhou(format!("{e} ({prova})")));
            }
        };
        let mexidos = antes.diferencas(&depois);
        let mut mexidos_na_copia = Vec::new();
        if let (Some(c), Some(antes)) = (&copia, copia_antes) {
            mexidos_na_copia = antes.diferencas(&fotografar(&c.pasta).await);
            res.resposta = c.para_a_real(&res.resposta);
            res.erro = res.erro.map(|e| c.para_a_real(&e));
            if let Some(s) = &res.sessao {
                c.anotar_sessao(&self.pasta_delegacoes, agente.nome(), s);
            }
        }
        drop(copia);

        let mut dados = json!({
            "agente": agente.nome(),
            "sessao": res.sessao,
            "modelo": res.modelo,
            "custo_usd": res.custo_usd,
            "tokens_entrada": res.tokens_entrada,
            "tokens_saida": res.tokens_saida,
            "passos": res.passos,
            "passos_cortados": res.passos_cortados,
            "permissoes": permissoes,
            "nada_tocado": nada_tocado,
            "contexto_injetado": contexto_injetado,
        });
        if !permissoes.edita() && !mexidos.is_empty() {
            dados["mexeu_em_so_leitura"] = json!(mexidos.iter().take(50).collect::<Vec<_>>());
        }
        if !mexidos_na_copia.is_empty() {
            dados["mexeu_na_copia"] = json!(mexidos_na_copia.iter().take(50).collect::<Vec<_>>());
        }
        let mut texto = String::new();
        if let Some(e) = &res.erro {
            texto.push_str(&format!("{} não concluiu: {e}\n\n", agente.titulo()));
        }
        texto.push_str(if res.resposta.trim().is_empty() {
            "(sem resposta em texto)"
        } else {
            res.resposta.trim()
        });
        if !permissoes.edita() && !mexidos.is_empty() {
            texto.push_str(&format!(
                "\n\nAtenção: em só leitura, {} arquivo(s) mudaram na pasta (63.1).",
                mexidos.len()
            ));
        }
        if !mexidos_na_copia.is_empty() {
            texto.push_str(&format!(
                "\n\nAtenção: a tarefa era só leitura, e o agente mudou {} arquivo(s) sem pedir. \
                 Foi numa cópia, que já saiu: nada disso está na pasta.",
                mexidos_na_copia.len()
            ));
        }
        if let Some(s) = &res.sessao {
            texto.push_str(&format!(
                "\n\nSessão: {s} (use em `retomar` para continuar)."
            ));
            if let Some(linha) = resolvedor.formatar(&crate::retomada::TokenRetomada {
                motor: agente.nome().to_string(),
                sessao: s.clone(),
            }) {
                dados["linha_retomada"] = json!(linha);
            }
        }

        if let Some((guarda, dir, rel_repo)) = arvore {
            let pasta_arvore = guarda.caminho.clone();
            git_ou_erro(&pasta_arvore, &pasta_arvore, &["add", "-A"], ctx).await?;
            let diff = git_ou_erro(
                &pasta_arvore,
                &pasta_arvore,
                &["diff", "--cached", "--binary", "HEAD"],
                ctx,
            )
            .await?;
            let estados = git_ou_erro(
                &pasta_arvore,
                &pasta_arvore,
                &[
                    "diff",
                    "--cached",
                    "--name-status",
                    "--no-renames",
                    "-z",
                    "HEAD",
                ],
                ctx,
            )
            .await?;
            let mudancas = Mudancas::do_git(&estados);
            let arquivos = mudancas.todos();
            let dentro = pedido
                .pasta
                .strip_prefix(&pasta_arvore)
                .unwrap_or(Path::new(""));
            let escritos = declarados(&res.passos, &pasta_arvore, dentro);
            let mut auditoria = auditar(mudancas, &escritos, &res.resposta, dentro);
            auditoria.custo_relatado_usd = res.custo_usd;
            auditoria.relato_incompleto = res.passos_cortados > 0;
            if let Some(real) = real_antes {
                let agora = fotografar(&pasta).await;
                // Fotografia cortada no teto pode mostrar pedaços diferentes da mesma pasta.
                if !real.cortada && !agora.cortada {
                    auditoria.na_pasta_real = na_pasta_real(&pasta, real.diferencas(&agora));
                }
            }
            if !diff.trim().is_empty() {
                std::fs::write(dir.join("mudancas.patch"), &diff)
                    .map_err(|e| ErroFerramenta::falhou(format!("não guardou o diff: {e}")))?;
            }
            // Depois do diff gravado: sem ele, a pasta da delegação sai com a cópia.
            drop(guarda);
            if diff.trim().is_empty() {
                // 63.1: terminou "com sucesso" sem mudar nada numa tarefa que podia editar.
                if res.erro.is_none() {
                    return Err(ErroFerramenta::falhou(format!(
                        "{} disse que terminou, mas não mudou nenhum arquivo: entrega recusada \
                         (63.1). Se a tarefa não pedia mudança, use permissoes = so_leitura.",
                        agente.titulo()
                    )));
                }
                texto.push_str(&format!("\n\nNenhum arquivo mudou.{}", auditoria.texto()));
            } else {
                let meta = Meta {
                    agente: agente.nome().into(),
                    repositorio: rel_repo,
                    execucao: ctx.id_execucao.clone(),
                    bot: ctx.bot.clone(),
                    arquivos: arquivos.clone(),
                    aplicada: false,
                    aviso: auditoria.texto(),
                };
                std::fs::write(
                    dir.join("meta.json"),
                    serde_json::to_vec_pretty(&meta).unwrap_or_default(),
                )
                .map_err(|e| ErroFerramenta::falhou(format!("não guardou a delegação: {e}")))?;
                texto.push_str(&format!(
                    "\n\nMudanças propostas em {} arquivo(s), ainda NÃO aplicadas na pasta real. \
                     Delegação {id}. Para aplicar: codigo.aplicar_delegacao com id \"{id}\".{}\n\n{}",
                    arquivos.len(),
                    auditoria.texto(),
                    cortar(&diff, MAX_DIFF_TEXTO)
                ));
                dados["delegacao_id"] = json!(id);
                dados["arquivos"] = json!(arquivos);
                // O diff inteiro fica no arquivo; no rastro vai até um limite.
                dados["diff"] = json!(cortar(&diff, MAX_DIFF_DADOS));
            }
            dados["evidencia"] = auditoria.para_evidencia(agente.nome());
        } else {
            // Só leitura: o certo é nada mudar, nem na cópia, e o que mudou ninguém autorizou.
            let auditoria = Auditoria {
                confere: nada_tocado && mexidos_na_copia.is_empty(),
                nao_relatados: [mexidos, mexidos_na_copia].concat(),
                custo_relatado_usd: res.custo_usd,
                ..Default::default()
            };
            dados["evidencia"] = auditoria.para_evidencia(agente.nome());
        }
        if let Some(linha) = dados["linha_retomada"].as_str() {
            texto = crate::retomada::com_linha_de_retomada(&texto, linha);
        }
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

/// `codigo.aplicar_delegacao`: aplica na pasta real o diff de uma delegação.
pub struct AplicarDelegacao {
    pasta_delegacoes: PathBuf,
    perfil: Perfil,
}

impl AplicarDelegacao {
    pub fn novo(pasta_delegacoes: PathBuf) -> Self {
        AplicarDelegacao {
            pasta_delegacoes,
            perfil: Perfil::novo(
                "codigo.aplicar_delegacao",
                "Aplica na pasta real o diff de uma delegação a um agente externo \
                 (`codigo.delegar_*`), pelo id que ela devolveu. É o segundo aceite: confira o \
                 diff antes. Falha sem mudar nada se a pasta mudou e o diff não encaixa.",
                json!({
                    "type": "object",
                    "properties": {"id": {"type": "string", "minLength": 1, "maxLength": 100}},
                    "required": ["id"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_aprovacao_por_padrao(true)
            .com_tempo_limite(Duration::from_secs(120)),
        }
    }
}

#[async_trait]
impl Ferramenta for AplicarDelegacao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    /// O aviso da conferência e o diff: sem isto, quem aprova só vê o id.
    fn previa(&self, a: &Value, ctx: &Contexto) -> Option<String> {
        let id = a["id"].as_str().filter(|id| id_valido(id))?;
        let dir = self.pasta_delegacoes.join(id);
        let meta: Meta =
            serde_json::from_slice(&std::fs::read(dir.join("meta.json")).ok()?).ok()?;
        if meta.aplicada || (meta.bot.is_some() && meta.bot != ctx.bot) {
            return None;
        }
        let diff = std::fs::read(dir.join("mudancas.patch")).ok()?;
        let diff = cortar(&String::from_utf8_lossy(&diff), MAX_DIFF_TEXTO);
        Some(format!("{}\n\n{diff}", meta.aviso).trim_start().to_string())
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id = a["id"].as_str().unwrap_or("");
        if !id_valido(id) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "id {id:?} inválido"
            )));
        }
        let dir = self.pasta_delegacoes.join(id);
        let meta_txt = std::fs::read(dir.join("meta.json")).map_err(|_| {
            ErroFerramenta::falhou(format!("delegação {id} não encontrada (ou sem mudanças)"))
        })?;
        let mut meta: Meta = serde_json::from_slice(&meta_txt)
            .map_err(|e| ErroFerramenta::falhou(format!("delegação {id} ilegível: {e}")))?;
        if meta.aplicada {
            return Err(ErroFerramenta::falhou(format!(
                "a delegação {id} já foi aplicada"
            )));
        }
        if meta.bot.is_some() && meta.bot != ctx.bot {
            return Err(ErroFerramenta::falhou(format!(
                "a delegação {id} é de outro bot"
            )));
        }
        let raiz = raiz(ctx)?;
        let repo = resolver(
            &raiz,
            if meta.repositorio.is_empty() {
                "."
            } else {
                &meta.repositorio
            },
        )?;
        let patch = dir.join("mudancas.patch");
        let patch_txt = patch.to_string_lossy().into_owned();
        git_ou_erro(&repo, &raiz, &["apply", "--check", &patch_txt], ctx)
            .await
            .map_err(|e| {
                ErroFerramenta::falhou(format!(
                    "o diff não encaixa mais na pasta (ela mudou depois da delegação?): {e}"
                ))
            })?;
        git_ou_erro(&repo, &raiz, &["apply", &patch_txt], ctx).await?;
        meta.aplicada = true;
        let _ = std::fs::write(
            dir.join("meta.json"),
            serde_json::to_vec_pretty(&meta).unwrap_or_default(),
        );
        Ok(Saida::texto(format!(
            "Aplicado: {} arquivo(s) mudaram na pasta real ({}).",
            meta.arquivos.len(),
            meta.arquivos.join(", ")
        ))
        .com_dados(json!({"id": id, "arquivos": meta.arquivos, "agente": meta.agente})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn programa_padrao_acha_o_cmd_do_npm_no_windows() {
        let pasta = tempfile::tempdir().unwrap();
        // O npm deixa um script de shell sem extensão e o .cmd ao lado.
        std::fs::write(pasta.path().join("codex"), "#!/bin/sh").unwrap();
        std::fs::write(pasta.path().join("codex.cmd"), "@echo off").unwrap();
        let path = pasta.path().to_string_lossy().into_owned();
        let amb = move |k: &str| match k {
            "PATH" => Some(path.clone()),
            "PATHEXT" => Some(".COM;.EXE;.BAT;.CMD".into()),
            _ => None,
        };
        let p = programa_padrao("codex", &amb);
        assert!(p.to_ascii_lowercase().ends_with("codex.cmd"), "{p}");
        // Sem achar, fica o nome puro (o aviso de "não encontrado" continua o mesmo).
        assert_eq!(programa_padrao("nao-existe-xyz", &amb), "nao-existe-xyz");
    }

    /// Defeito 309: `comando = "npx"` do manual não abria no Windows.
    #[test]
    fn no_path_do_windows_acha_o_npx() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("npx"), "#!/bin/sh").unwrap();
        std::fs::write(pasta.path().join("npx.cmd"), "@echo off").unwrap();
        let path = pasta.path().to_string_lossy().into_owned();
        let amb = move |k: &str| (k == "PATH").then(|| path.clone());
        let achado = no_path_do_windows("npx", &amb).unwrap();
        assert!(achado.ends_with("npx.cmd"), "{achado}");
        for fica in ["npx.cmd", "nao-existe-xyz", "./npx", r"C:\node\npx"] {
            assert_eq!(no_path_do_windows(fica, &amb), None, "{fica}");
        }
    }

    /// Defeito 121: a pergunta de versão entregava as chaves do zylos ao programa. O próprio
    /// cargo põe `CARGO_PKG_NAME` no ambiente do teste, e ela não está na lista do que passa.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_pergunta_de_versao_nao_leva_as_chaves() {
        assert!(std::env::var_os("CARGO_PKG_NAME").is_some());
        let v = versao("sh", &["-c", "echo \"v1 [$CARGO_PKG_NAME]\""]).await;
        assert_eq!(v.as_deref(), Ok("v1 []"));
    }

    #[test]
    fn juntar_guarda_ultimo_texto_e_fim() {
        let mut r = ResultadoAgente::default();
        r.juntar(&EventoAgente::Inicio {
            sessao: Some("s1".into()),
            modelo: Some("m".into()),
        });
        r.juntar(&EventoAgente::Texto {
            texto: "primeiro".into(),
        });
        r.juntar(&EventoAgente::Texto {
            texto: "segundo".into(),
        });
        r.juntar(&EventoAgente::Fim {
            resposta: None,
            sessao: None,
            custo_usd: Some(0.5),
            tokens_entrada: Some(10),
            tokens_saida: None,
            erro: None,
        });
        assert_eq!(r.resposta, "segundo");
        assert_eq!(r.sessao.as_deref(), Some("s1"));
        assert_eq!(r.custo_usd, Some(0.5));
        assert_eq!(r.passos.len(), 3);
    }

    #[test]
    fn tarefa_com_traco_nao_vira_opcao() {
        assert_eq!(tarefa_segura("--help"), " --help");
        assert_eq!(tarefa_segura("corrija"), "corrija");
    }

    /// Resto do 233: o corte antes de o `gitdir` ou o `commondir` ficar pronto, que nem o `remove`
    /// nem o `prune` tiram.
    #[test]
    fn copia_cortada_pela_metade_sai_da_lista_do_git() {
        let d = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let s = std::process::Command::new("git")
                .current_dir(d.path())
                .args(args)
                .status()
                .unwrap();
            assert!(s.success(), "{args:?}");
        };
        git(&["init", "-q"]);
        let lista = d.path().join(".git/worktrees");
        let entrada = |nome: &str| {
            std::fs::create_dir_all(lista.join(nome)).unwrap();
            std::fs::write(lista.join(nome).join("locked"), "initializing").unwrap();
        };
        for nome in [
            "arvore",
            "arvore1",
            "arvore2",
            "arvore3",
            "arvore4",
            "arvore5",
            "arvore-da-pessoa",
        ] {
            entrada(nome);
        }
        // O git morre entre criar o arquivo e escrever nele.
        std::fs::write(lista.join("arvore1/gitdir"), "").unwrap();
        std::fs::write(lista.join("arvore4/gitdir"), "/w/.git\n").unwrap();
        std::fs::write(lista.join("arvore4/commondir"), "").unwrap();
        std::fs::write(lista.join("arvore5/gitdir"), "/w/.g").unwrap();
        // Uma cópia pronta, e outra que um git vivo está criando agora.
        std::fs::write(lista.join("arvore2/gitdir"), "/x/.git\n").unwrap();
        std::fs::write(lista.join("arvore2/commondir"), "../..\n").unwrap();
        let vivo = lista.join("arvore3/gitdir");
        let grava = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            std::fs::write(vivo, "/y/.git").unwrap();
        });
        git(&["worktree", "prune"]);
        assert_eq!(
            std::fs::read_dir(&lista).unwrap().count(),
            7,
            "o git passou a tirar sozinho"
        );
        tirar_pela_metade(d.path(), Path::new("/z/arvore"));
        grava.join().unwrap();
        let mut ficaram: Vec<_> = std::fs::read_dir(&lista)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        ficaram.sort();
        assert_eq!(ficaram, ["arvore-da-pessoa", "arvore2", "arvore3"]);
    }

    #[test]
    fn ids() {
        assert!(id_valido("claude-20261201-1-0"));
        assert!(!id_valido("../x"));
        assert!(!id_valido(""));
        assert!(!id_valido("a/b"));
    }

    #[test]
    fn perfis_pedem_aprovacao() {
        let op = OpcoesAgentes::do_ambiente(&|_| None);
        let fs = ferramentas(&op);
        let nomes: Vec<_> = fs.iter().map(|f| f.perfil().nome.clone()).collect();
        assert_eq!(
            nomes,
            [
                "codigo.delegar_claude",
                "codigo.delegar_codex",
                "codigo.delegar_acp",
                "codigo.aplicar_delegacao"
            ]
        );
        for f in &fs {
            assert!(
                f.perfil().pede_aprovacao_por_padrao(),
                "{}",
                f.perfil().nome
            );
        }
    }
}
