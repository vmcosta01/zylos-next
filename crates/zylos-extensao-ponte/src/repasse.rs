//! Repassa os pedidos do painel ao gateway local, um por tarefa.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::{Client, Response};
use serde::Deserialize;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};
use zylos_extensao_nucleo::identidade::NOME_DO_CANAL;
use zylos_extensao_nucleo::mensagem::{quebrar, DaPonte, DoPainel, Metodo, Situacao};
use zylos_extensao_nucleo::rotas::rota_da_extensao;

use crate::instalar::PROGRAMA;
use crate::integridade::{conferir, Conferencia};
use crate::quadro::{escrever, ler, ErroQuadro};

/// Pedidos do painel atendidos ao mesmo tempo.
const MAX_PEDIDOS: usize = 8;

/// Quanto a pergunta "o zylos está aberto?" espera.
const PRAZO_SITUACAO: Duration = Duration::from_secs(5);

/// Onde a ponte acha a extensão instalada e o gateway.
#[derive(Debug, Clone)]
pub struct Pastas {
    /// Pasta com os arquivos da extensão instalada.
    pub arquivos: PathBuf,
    /// Registro de integridade feito na instalação.
    pub registro: PathBuf,
    /// Porta e token que o gateway grava a cada partida.
    pub ponte: PathBuf,
    /// O que o navegador lê para achar a ponte.
    pub canal: PathBuf,
}

impl Pastas {
    /// As pastas dentro da pasta de dados do zylos.
    pub fn em(dados: PathBuf) -> Self {
        Self::na(dados.join("extensao"))
    }

    /// Dentro da pasta `extensao`, onde ela estiver.
    pub fn na(extensao: PathBuf) -> Self {
        Self {
            arquivos: extensao.join("arquivos"),
            registro: extensao.join("instalada.json"),
            ponte: extensao.join("ponte.json"),
            canal: extensao.join(format!("{NOME_DO_CANAL}.json")),
        }
    }

    /// As pastas da instalação de onde `programa` roda. O navegador não passa `ZYLOS_DADOS`, e o
    /// zylos pode estar usando outra pasta de dados.
    pub fn do_programa(programa: &Path) -> Option<Self> {
        let nome = programa.file_name()?.to_string_lossy();
        let extensao = programa.parent()?;
        nome.starts_with(PROGRAMA)
            .then(|| Self::na(extensao.into()))
    }

    /// `ZYLOS_DADOS`, senão `~/.zylos`.
    pub fn do_ambiente() -> Option<Self> {
        if let Some(dados) = std::env::var_os("ZYLOS_DADOS") {
            return Some(Self::em(dados.into()));
        }
        let casa = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
        Some(Self::em(PathBuf::from(casa).join(".zylos")))
    }
}

/// O conteúdo de `ponte.json`.
#[derive(Deserialize)]
struct Ligacao {
    porta: u16,
    token: String,
}

type Saida = mpsc::Sender<DaPonte>;

/// Atende o painel até a entrada fechar.
///
/// Cancelamento: ao terminar, com ou sem erro, os pedidos em andamento são abortados.
pub async fn atender<R, W>(mut entrada: R, saida: W, pastas: Pastas) -> Result<(), ErroQuadro>
where
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin + Send + 'static,
{
    let (tx, rx) = mpsc::channel(32);
    let escritor = tokio::spawn(escrever_tudo(saida, rx));
    // A leitura corre à parte porque um quadro pela metade não pode ser largado no `select!`.
    let (tx_quadros, mut quadros) = mpsc::channel(8);
    let leitor = tokio::spawn(async move {
        while let Some(quadro) = ler(&mut entrada).await? {
            if tx_quadros.send(quadro).await.is_err() {
                break;
            }
        }
        Ok(())
    });
    let mut ponte = Ponte {
        pastas,
        cliente: Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(std::io::Error::other)?,
        saida: tx,
        tarefas: JoinSet::new(),
        pedidos: HashMap::new(),
    };
    loop {
        tokio::select! {
            quadro = quadros.recv() => match quadro {
                Some(quadro) => ponte.receber(&quadro).await,
                None => break,
            },
            Some(fim) = ponte.tarefas.join_next_with_id() => {
                let tarefa = match &fim {
                    Ok((tarefa, ())) => *tarefa,
                    Err(erro) => erro.id(),
                };
                ponte.encerrar(tarefa, fim.is_err()).await;
            }
        }
    }
    drop(ponte);
    let _ = escritor.await;
    leitor.await.map_err(std::io::Error::other)?
}

async fn escrever_tudo<W: AsyncWrite + Unpin>(mut saida: W, mut rx: mpsc::Receiver<DaPonte>) {
    while let Some(mensagem) = rx.recv().await {
        let Ok(json) = serde_json::to_vec(&mensagem) else {
            continue;
        };
        if let Err(erro) = escrever(&mut saida, &json).await {
            eprintln!("zylos: {erro}");
            return;
        }
    }
}

struct Ponte {
    pastas: Pastas,
    cliente: Client,
    saida: Saida,
    tarefas: JoinSet<()>,
    pedidos: HashMap<u64, AbortHandle>,
}

impl Ponte {
    async fn receber(&mut self, quadro: &[u8]) {
        match serde_json::from_slice(quadro) {
            Ok(DoPainel::Ola { .. }) => {
                let (cliente, pastas, saida) = self.copias();
                self.tarefas.spawn(async move {
                    let situacao = situacao(&cliente, &pastas).await;
                    enviar(&saida, DaPonte::Situacao { situacao }).await;
                });
            }
            Ok(DoPainel::Pedir {
                id,
                metodo,
                rota,
                corpo,
            }) => {
                if let Some(motivo) = self.recusa(id, metodo, &rota) {
                    return falhar(&self.saida, Some(id), motivo).await;
                }
                let (cliente, pastas, saida) = self.copias();
                let tarefa = self.tarefas.spawn(async move {
                    match pedir(&cliente, &pastas, metodo, &rota, corpo).await {
                        Ok(resposta) => repassar(&saida, id, resposta).await,
                        Err(situacao) => {
                            enviar(&saida, DaPonte::Situacao { situacao }).await;
                            falhar(&saida, Some(id), motivo_da(situacao)).await;
                        }
                    }
                });
                self.pedidos.insert(id, tarefa);
            }
            Ok(DoPainel::Cancelar { id }) => {
                // O `Fim` sai em `encerrar`, depois que a tarefa parou de escrever.
                if let Some(tarefa) = self.pedidos.get(&id) {
                    tarefa.abort();
                }
            }
            Err(_) => falhar(&self.saida, None, "não entendi o pedido do painel").await,
        }
    }

    fn copias(&self) -> (Client, Pastas, Saida) {
        (
            self.cliente.clone(),
            self.pastas.clone(),
            self.saida.clone(),
        )
    }

    fn recusa(&self, id: u64, metodo: Metodo, rota: &str) -> Option<&'static str> {
        if !rota_da_extensao(metodo, rota) {
            return Some("a extensão não pode pedir isso ao zylos");
        }
        if self.pedidos.contains_key(&id) {
            return Some("este pedido já está em andamento");
        }
        (self.pedidos.len() >= MAX_PEDIDOS).then_some("há pedidos demais ao mesmo tempo")
    }

    async fn encerrar(&mut self, tarefa: tokio::task::Id, interrompida: bool) {
        let Some(id) = self
            .pedidos
            .iter()
            .find_map(|(id, t)| (t.id() == tarefa).then_some(*id))
        else {
            return;
        };
        self.pedidos.remove(&id);
        if interrompida {
            enviar(&self.saida, DaPonte::Fim { id }).await;
        }
    }
}

/// Painel que já fechou não precisa da resposta: o erro de envio é esperado.
async fn enviar(saida: &Saida, mensagem: DaPonte) {
    let _ = saida.send(mensagem).await;
}

async fn falhar(saida: &Saida, id: Option<u64>, erro: &str) {
    let erro = erro.to_string();
    enviar(saida, DaPonte::Falha { id, erro }).await;
}

fn motivo_da(situacao: Situacao) -> &'static str {
    match situacao {
        Situacao::ArquivoAlterado => {
            "algum arquivo da extensão foi trocado; instale a extensão de novo pelo zylos"
        }
        _ => "o zylos está desligado",
    }
}

async fn situacao(cliente: &Client, pastas: &Pastas) -> Situacao {
    let pedido = pedir(cliente, pastas, Metodo::Get, "/api/v1/extensao/sites", None);
    let resposta = match tokio::time::timeout(PRAZO_SITUACAO, pedido).await {
        Ok(Ok(resposta)) => resposta,
        Ok(Err(situacao)) => return situacao,
        Err(_) => return Situacao::Desligado,
    };
    match resposta.status().as_u16() {
        200 => Situacao::Ligada,
        403 => Situacao::Recusada,
        409 => Situacao::EsperandoSim,
        _ => Situacao::Desligado,
    }
}

/// Confere os arquivos da extensão, relê porta e token e chama o gateway. O erro é a situação
/// que impediu a chamada.
async fn pedir(
    cliente: &Client,
    pastas: &Pastas,
    metodo: Metodo,
    rota: &str,
    corpo: Option<serde_json::Value>,
) -> Result<Response, Situacao> {
    if !matches!(
        conferir(&pastas.arquivos, &pastas.registro),
        Ok(Conferencia::Igual)
    ) {
        return Err(Situacao::ArquivoAlterado);
    }
    let ligacao: Ligacao = std::fs::read(&pastas.ponte)
        .ok()
        .and_then(|json| serde_json::from_slice(&json).ok())
        .ok_or(Situacao::Desligado)?;
    let url = format!("http://127.0.0.1:{}{rota}", ligacao.porta);
    let mut pedido = match metodo {
        Metodo::Get => cliente.get(url),
        Metodo::Post => cliente.post(url),
    }
    .bearer_auth(ligacao.token);
    if let Some(corpo) = corpo {
        pedido = pedido
            .header("content-type", "application/json")
            .body(corpo.to_string());
    }
    pedido.send().await.map_err(|_| Situacao::Desligado)
}

/// Devolve a resposta em partes, conforme chega.
async fn repassar(saida: &Saida, id: u64, resposta: Response) {
    let status = resposta.status().as_u16();
    enviar(saida, DaPonte::Inicio { id, status }).await;
    let mut pendentes = Vec::new();
    let mut corpo = resposta.bytes_stream();
    while let Some(pedaco) = corpo.next().await {
        let Ok(pedaco) = pedaco else {
            return falhar(saida, Some(id), "a resposta do zylos foi interrompida").await;
        };
        pendentes.extend_from_slice(&pedaco);
        for parte in quebrar(id, &tirar_texto(&mut pendentes)) {
            enviar(saida, parte).await;
        }
    }
    for parte in quebrar(id, &String::from_utf8_lossy(&pendentes)) {
        enviar(saida, parte).await;
    }
    enviar(saida, DaPonte::Fim { id }).await;
}

/// Tira de `bytes` o texto pronto; um caractere cortado no fim fica para o próximo pedaço.
fn tirar_texto(bytes: &mut Vec<u8>) -> String {
    let fim = match std::str::from_utf8(bytes) {
        Err(e) if e.error_len().is_none() => e.valid_up_to(),
        _ => bytes.len(),
    };
    let pronto: Vec<u8> = bytes.drain(..fim).collect();
    String::from_utf8_lossy(&pronto).into_owned()
}
