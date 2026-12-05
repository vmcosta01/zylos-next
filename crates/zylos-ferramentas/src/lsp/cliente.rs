//! Cliente LSP: conversa com servidores de linguagem via stdio em quadros JSON-RPC.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite, BufReader};
use tokio::sync::{oneshot, Notify};

use super::posicao;
use super::quadro;

/// Severidade de um diagnóstico (ordem do LSP: 1 = erro).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Severidade {
    Erro,
    Aviso,
    Info,
    Dica,
}

impl Severidade {
    fn do_numero(n: i64) -> Self {
        match n {
            2 => Severidade::Aviso,
            3 => Severidade::Info,
            4 => Severidade::Dica,
            _ => Severidade::Erro,
        }
    }
}

/// Diagnóstico convertido do LSP, com posição 1-based e coluna em caracteres.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Diagnostico {
    pub linha: u32,
    pub coluna: u32,
    pub severidade: Severidade,
    pub mensagem: String,
    pub codigo: Option<String>,
    pub fonte: Option<String>,
}

/// Cliente de um servidor de linguagem já conectado.
pub struct ClienteLsp {
    escritor: tokio::sync::Mutex<Box<dyn AsyncWrite + Unpin + Send>>,
    proximo_id: AtomicU64,
    pendentes: Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>,
    diagnosticos: Mutex<HashMap<String, (u64, Vec<Diagnostico>)>>,
    versoes: Mutex<HashMap<String, i64>>,
    textos: Mutex<HashMap<String, String>>,
    notificador: Notify,
    vivo: AtomicBool,
    /// Trabalhos em andamento no servidor (`$/progress` begin/end), como indexar ou rodar o
    /// `cargo check`: enquanto houver algum, os diagnósticos ainda podem mudar.
    progresso: Mutex<std::collections::HashSet<String>>,
    /// `experimental/serverStatus` do rust-analyzer: `false` = ainda trabalhando.
    quieto_servidor: AtomicBool,
    /// Última publicação ou mudança de progresso.
    ultimo_evento: Mutex<std::time::Instant>,
    _filho: Mutex<Option<tokio::process::Child>>,
}

impl ClienteLsp {
    /// Conecta um cliente a um par de streams (leitor/escritor) já estabelecido.
    pub async fn conectar<R, W>(
        leitor: R,
        escritor: W,
        raiz: &Path,
        filho: Option<tokio::process::Child>,
    ) -> Result<Arc<ClienteLsp>, String>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let cliente = Arc::new(ClienteLsp {
            escritor: tokio::sync::Mutex::new(Box::new(escritor)),
            proximo_id: AtomicU64::new(1),
            pendentes: Mutex::new(HashMap::new()),
            diagnosticos: Mutex::new(HashMap::new()),
            versoes: Mutex::new(HashMap::new()),
            textos: Mutex::new(HashMap::new()),
            notificador: Notify::new(),
            vivo: AtomicBool::new(true),
            progresso: Mutex::new(std::collections::HashSet::new()),
            quieto_servidor: AtomicBool::new(true),
            ultimo_evento: Mutex::new(std::time::Instant::now()),
            _filho: Mutex::new(filho),
        });

        // Tarefa leitora: consume quadros até o fim do stream.
        let (tx, mut rx) = tokio::sync::mpsc::channel::<Result<Value, String>>(64);
        tokio::spawn(async move {
            let mut leitor = BufReader::new(leitor);
            loop {
                match quadro::ler_quadro(&mut leitor).await {
                    Ok(Some(v)) => {
                        if tx.send(Ok(v)).await.is_err() {
                            break;
                        }
                    }
                    Ok(None) => break, // EOF limpo
                    Err(e) => {
                        let _ = tx.send(Err(e.to_string())).await;
                        break;
                    }
                }
            }
        });

        // Trabalho de tratamento das mensagens recebidas.
        let c = Arc::clone(&cliente);
        let raiz = raiz.to_path_buf();
        let raiz_leitura = raiz.clone();
        tokio::spawn(async move { c.processar_leitura(&mut rx, &raiz_leitura).await });

        // Fase de initialize: anuncia capacidades e aguarda a resposta.
        let uri_raiz = url::Url::from_directory_path(&raiz)
            .map_err(|_| "raiz inválida para converter em uri".to_string())?;
        let id = cliente.novo_id();
        let (esp, rcv) = oneshot::channel();
        cliente
            .pendentes
            .lock()
            .ok()
            .map(|mut p| p.insert(id, esp))
            .ok_or("mutex travado (poisoned)")?;
        let params = json!({
            "processId": std::process::id(),
            "rootUri": uri_raiz.as_str(),
            "workspaceFolders": [{"uri": uri_raiz.as_str(), "name": raiz.file_name().and_then(|s| s.to_str()).unwrap_or("projeto")}],
            "capabilities": {
                "textDocument": {
                    "publishDiagnostics": {},
                    "definition": {"linkSupport": true},
                    "references": {},
                    "synchronization": {"didSave": true}
                },
                "workspace": {"configuration": true, "workspaceFolders": true},
                "window": {"workDoneProgress": true},
                "experimental": {"serverStatusNotification": true}
            }
        });
        let falha = match cliente.enviar_bruto(Some(id), "initialize", params).await {
            Err(e) => Some(e),
            Ok(()) => match tokio::time::timeout(Duration::from_secs(60), rcv).await {
                Ok(Ok(Ok(_))) => None,
                Ok(Ok(Err(e))) => Some(format!("initialize falhou: {e}")),
                Ok(Err(_)) | Err(_) => Some("initialize: tempo esgotado ou servidor caiu".into()),
            },
        };
        if let Some(e) = falha {
            cliente.esquecer(id);
            cliente.encerrar();
            return Err(e);
        }
        if let Err(e) = cliente.notificar("initialized", json!({})).await {
            cliente.encerrar();
            return Err(e);
        }
        Ok(cliente)
    }

    /// Sobe o servidor como processo filho e conecta o cliente aos seus stdio.
    pub async fn iniciar(
        comando: &str,
        args: &[String],
        raiz: &Path,
    ) -> Result<Arc<ClienteLsp>, String> {
        let mut cmd = tokio::process::Command::new(comando);
        cmd.args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .current_dir(raiz);
        let mut filho = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!("o programa {comando} não foi encontrado")
            } else {
                format!("falha ao iniciar {comando}: {e}")
            }
        })?;
        let stdout = filho
            .stdout
            .take()
            .ok_or("stdout do servidor indisponível")?;
        let stdin = filho.stdin.take().ok_or("stdin do servidor indisponível")?;
        Self::conectar(stdout, stdin, raiz, Some(filho)).await
    }

    /// Indica se o servidor continua respondendo.
    pub fn vivo(&self) -> bool {
        self.vivo.load(Ordering::SeqCst)
    }

    /// Envia um pedido (request) e aguarda a resposta até `espera`.
    pub async fn pedir(
        &self,
        metodo: &str,
        params: Value,
        espera: Duration,
    ) -> Result<Value, String> {
        if !self.vivo() {
            return Err("o servidor de linguagem fechou".into());
        }
        let id = self.novo_id();
        let (esp, rcv) = oneshot::channel();
        self.pendentes
            .lock()
            .ok()
            .map(|mut p| p.insert(id, esp))
            .ok_or("mutex travado (poisoned)")?;
        if let Err(e) = self.enviar_bruto(Some(id), metodo, params).await {
            self.esquecer(id);
            return Err(e);
        }
        match tokio::time::timeout(espera, rcv).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err("pedido cancelado pelo cliente".into()),
            Err(_) => {
                self.esquecer(id);
                Err("tempo esgotado esperando resposta do servidor".into())
            }
        }
    }

    /// Tira um pedido do mapa de pendentes (resposta que não vai mais ser esperada).
    fn esquecer(&self, id: u64) {
        if let Ok(mut p) = self.pendentes.lock() {
            p.remove(&id);
        }
    }

    /// Mata o processo do servidor e marca o cliente como fechado. As tarefas de leitura
    /// terminam sozinhas quando o stdout do processo fecha.
    pub fn encerrar(&self) {
        self.vivo.store(false, Ordering::SeqCst);
        if let Ok(mut f) = self._filho.lock() {
            if let Some(filho) = f.as_mut() {
                let _ = filho.start_kill();
            }
        }
        if let Ok(mut p) = self.pendentes.lock() {
            p.clear();
        }
        self.notificador.notify_waiters();
    }

    /// Envia uma notificação (sem resposta esperada).
    pub async fn notificar(&self, metodo: &str, params: Value) -> Result<(), String> {
        self.enviar_bruto(None, metodo, params).await
    }

    /// Abre ou atualiza o documento no servidor e dispara um save.
    pub async fn sincronizar(
        &self,
        caminho: &Path,
        texto: &str,
        id_linguagem: &str,
    ) -> Result<(), String> {
        let uri = url::Url::from_file_path(caminho)
            .map_err(|_| "caminho inválido para uri".to_string())?
            .to_string();
        self.textos
            .lock()
            .ok()
            .map(|mut t| t.insert(chave_uri(&uri), texto.to_string()))
            .ok_or("mutex travado (poisoned)")?;
        let (primeira, versao) = {
            let mut versoes = self
                .versoes
                .lock()
                .map_err(|_| "mutex travado".to_string())?;
            let v = versoes.entry(chave_uri(&uri)).or_insert(0);
            *v += 1;
            (*v == 1, *v)
        };
        if primeira {
            self.notificar(
                "textDocument/didOpen",
                json!({
                    "textDocument": {
                        "uri": uri, "languageId": id_linguagem,
                        "version": versao, "text": texto
                    }
                }),
            )
            .await?;
        } else {
            self.notificar(
                "textDocument/didChange",
                json!({
                    "textDocument": {"uri": uri, "version": versao},
                    "contentChanges": [{"text": texto}]
                }),
            )
            .await?;
        }
        self.notificar(
            "textDocument/didSave",
            json!({"textDocument": {"uri": uri}, "text": texto}),
        )
        .await
    }

    /// Sincroniza o arquivo e coleta os diagnósticos publicados.
    pub async fn diagnosticos(
        &self,
        caminho: &Path,
        texto: &str,
        id_linguagem: &str,
        espera: Duration,
        quieto: Duration,
    ) -> Result<Vec<Diagnostico>, String> {
        let uri = chave_uri(
            url::Url::from_file_path(caminho)
                .map_err(|_| "caminho inválido para uri".to_string())?
                .as_str(),
        );
        let geracao_inicial = self
            .diagnosticos
            .lock()
            .map_err(|_| "mutex travado".to_string())?
            .get(&uri)
            .map(|(g, _)| *g)
            .unwrap_or(0);
        self.sincronizar(caminho, texto, id_linguagem).await?;
        let inicio = std::time::Instant::now();
        // Espera: chegou publicação nova para este arquivo, o servidor não tem trabalho em
        // andamento e passou um período de silêncio. Nunca passa de `espera`.
        //
        // O rust-analyzer pode publicar logo depois da mudança uma lista ainda calculada sobre
        // o texto anterior (já com a versão nova) e só depois a lista certa. Por isso:
        // - se o servidor foi visto trabalhando depois da mudança e voltou a ficar quieto,
        //   basta o silêncio normal (`quieto`);
        // - se não, o silêncio exigido cresce com a demora do servidor: o dobro do tempo
        //   até a primeira publicação nova, nunca menos que `quieto`. Em máquina lenta
        //   (runner do Windows) isso dá tempo ao recálculo.
        let mut viu_trabalho = false;
        let mut primeira_publicacao: Option<Duration> = None;
        while self.vivo() && inicio.elapsed() < espera {
            // Registra a espera antes de olhar o estado, para não perder um aviso no meio.
            let fut = self.notificador.notified();
            let geracao = self.geracao(&uri);
            let ocupado = !self.quieto_servidor.load(Ordering::SeqCst)
                || self
                    .progresso
                    .lock()
                    .map(|p| !p.is_empty())
                    .unwrap_or(false);
            viu_trabalho |= ocupado;
            let silencio = self
                .ultimo_evento
                .lock()
                .map(|t| t.elapsed())
                .unwrap_or_default();
            if geracao != geracao_inicial {
                let atraso = *primeira_publicacao.get_or_insert_with(|| inicio.elapsed());
                let exigido = if viu_trabalho {
                    quieto
                } else {
                    quieto.max(atraso.saturating_mul(2))
                };
                if !ocupado && silencio >= exigido {
                    break;
                }
            }
            let _ = tokio::time::timeout(Duration::from_millis(100), fut).await;
        }
        if !self.vivo() {
            return Err("o servidor de linguagem fechou".into());
        }
        let lista = self
            .diagnosticos
            .lock()
            .map_err(|_| "mutex travado".to_string())?
            .get(&uri)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        Ok(lista)
    }

    // ---------- internos ----------

    fn geracao(&self, uri: &str) -> u64 {
        self.diagnosticos
            .lock()
            .ok()
            .and_then(|d| d.get(uri).map(|(g, _)| *g))
            .unwrap_or(0)
    }

    fn marcar_evento(&self) {
        if let Ok(mut t) = self.ultimo_evento.lock() {
            *t = std::time::Instant::now();
        }
        self.notificador.notify_waiters();
    }

    fn guardar_progresso(&self, v: &Value) {
        let token = match &v["params"]["token"] {
            Value::String(s) => s.clone(),
            outro => outro.to_string(),
        };
        let tipo = v["params"]["value"]["kind"].as_str().unwrap_or("");
        if let Ok(mut p) = self.progresso.lock() {
            match tipo {
                "begin" => {
                    p.insert(token);
                }
                "end" => {
                    p.remove(&token);
                }
                _ => {}
            }
        }
    }

    fn novo_id(&self) -> u64 {
        self.proximo_id.fetch_add(1, Ordering::SeqCst)
    }

    /// Serializa e escreve um pedido/notificação no stream de saída.
    async fn enviar_bruto(
        &self,
        id: Option<u64>,
        metodo: &str,
        params: Value,
    ) -> Result<(), String> {
        let mut msg = json!({"jsonrpc": "2.0", "method": metodo, "params": params});
        if let Some(i) = id {
            msg["id"] = json!(i);
        }
        let mut w = self.escritor.lock().await;
        quadro::escrever_quadro(&mut *w, &msg)
            .await
            .map_err(|e| format!("falha ao escrever no servidor: {e}"))
    }

    /// Laço de tratamento das mensagens vindas do servidor.
    async fn processar_leitura(
        &self,
        rx: &mut tokio::sync::mpsc::Receiver<Result<Value, String>>,
        raiz: &Path,
    ) {
        while let Some(msg) = rx.recv().await {
            match msg {
                Err(_) => break, // erro de quadro ou fim de stream
                Ok(v) => {
                    let tem_metodo = v.get("method").is_some();
                    let tem_id = v.get("id").is_some();
                    if tem_metodo && tem_id {
                        self.responder_pedido(&v, raiz).await;
                    } else if tem_metodo {
                        match v.get("method").and_then(|m| m.as_str()) {
                            Some("textDocument/publishDiagnostics") => {
                                self.guardar_diagnosticos(&v);
                                self.marcar_evento();
                            }
                            Some("$/progress") => {
                                self.guardar_progresso(&v);
                                self.marcar_evento();
                            }
                            Some("experimental/serverStatus") => {
                                let q = v["params"]["quiescent"].as_bool().unwrap_or(true);
                                self.quieto_servidor.store(q, Ordering::SeqCst);
                                self.marcar_evento();
                            }
                            _ => {} // outras notificações são ignoradas
                        }
                    } else if tem_id {
                        self.acordar_pendente(&v);
                    }
                }
            }
        }
        // Fim da leitura: marca morte e falha todos os pendentes.
        self.vivo.store(false, Ordering::SeqCst);
        if let Ok(mut p) = self.pendentes.lock() {
            for (_, s) in p.drain() {
                let _ = s.send(Err("o servidor de linguagem fechou".into()));
            }
        }
        self.notificador.notify_waiters();
    }

    /// Responde a pedidos originados no próprio servidor.
    async fn responder_pedido(&self, v: &Value, _raiz: &Path) {
        let metodo = v.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let resultado = if metodo == "workspace/configuration" {
            let n = v
                .pointer("/params/items")
                .and_then(|i| i.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            json!(vec![Value::Null; n])
        } else {
            Value::Null
        };
        let id = v.get("id").cloned().unwrap_or(Value::Null);
        let msg = json!({"jsonrpc": "2.0", "id": id, "result": resultado});
        let mut w = self.escritor.lock().await;
        let _ = quadro::escrever_quadro(&mut *w, &msg).await;
    }

    /// Entrega a resposta a quem estava esperando.
    fn acordar_pendente(&self, v: &Value) {
        let id = v.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
        let remetente = self.pendentes.lock().ok().and_then(|mut p| p.remove(&id));
        if let Some(esp) = remetente {
            let resultado = if let Some(err) = v.get("error") {
                Err(err
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("erro do servidor")
                    .to_string())
            } else {
                Ok(v.get("result").cloned().unwrap_or(Value::Null))
            };
            let _ = esp.send(resultado);
        }
    }

    /// Converte a notificação publishDiagnostics em Diagnostico e guarda.
    fn guardar_diagnosticos(&self, v: &Value) {
        let uri = v
            .pointer("/params/uri")
            .and_then(|u| u.as_str())
            .unwrap_or("")
            .to_string();
        if uri.is_empty() {
            return;
        }
        // O servidor pode escrever a mesma uri de outro jeito (no Windows, `c%3A` e letra
        // minúscula): a chave dos mapas é o caminho normalizado.
        let uri = chave_uri(&uri);
        // Publicação atrasada de uma versão anterior do texto (comum no Windows, onde o
        // servidor demora mais): ignorar, senão a resposta mostra erros já corrigidos.
        if let Some(publicada) = v.pointer("/params/version").and_then(|x| x.as_i64()) {
            let atual = self.versoes.lock().ok().and_then(|m| m.get(&uri).copied());
            if atual.is_some_and(|a| publicada < a) {
                return;
            }
        }
        let textos = self.textos.lock().ok();
        let texto = textos.as_ref().and_then(|t| t.get(&uri)).cloned();
        let mut lista = Vec::new();
        if let Some(arr) = v.pointer("/params/diagnostics").and_then(|d| d.as_array()) {
            for d in arr {
                let linha0 = d
                    .pointer("/range/start/line")
                    .and_then(|l| l.as_u64())
                    .unwrap_or(0) as u32;
                let col16 = d
                    .pointer("/range/start/character")
                    .and_then(|c| c.as_u64())
                    .unwrap_or(0) as u32;
                let coluna = match texto
                    .as_deref()
                    .and_then(|t| posicao::linha_de(t, linha0).into())
                {
                    Some(linha) => posicao::utf16_para_char(linha, col16),
                    None => col16,
                };
                let severidade = d
                    .get("severity")
                    .and_then(|s| s.as_i64())
                    .map(Severidade::do_numero)
                    .unwrap_or(Severidade::Erro);
                let codigo = match d.get("code") {
                    Some(Value::Number(n)) => Some(n.to_string()),
                    Some(Value::String(s)) => Some(s.clone()),
                    _ => None,
                };
                lista.push(Diagnostico {
                    linha: linha0 + 1,
                    coluna: coluna + 1,
                    severidade,
                    mensagem: d
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("")
                        .to_string(),
                    codigo,
                    fonte: d.get("source").and_then(|s| s.as_str()).map(String::from),
                });
            }
        }
        if let Ok(mut mapa) = self.diagnosticos.lock() {
            let g = mapa.entry(uri).or_insert((0, Vec::new()));
            g.0 += 1;
            g.1 = lista;
        }
    }
}

/// Chave dos mapas por arquivo: o caminho da uri `file:` normalizado (no Windows, sem
/// diferença de maiúsculas e com `%3A` decodificado). Outras uris ficam como vieram.
pub(crate) fn chave_uri(uri: &str) -> String {
    let caminho = url::Url::parse(uri)
        .ok()
        .and_then(|u| u.to_file_path().ok())
        .map(|p| p.to_string_lossy().into_owned());
    match caminho {
        Some(c) if cfg!(windows) => c.to_lowercase(),
        Some(c) => c,
        None => uri.to_string(),
    }
}
