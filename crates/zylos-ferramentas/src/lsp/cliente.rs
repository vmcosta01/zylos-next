//! Cliente LSP: conversa com servidores de linguagem via stdio em quadros JSON-RPC.

use std::collections::{HashMap, VecDeque};

/// Limite máximo de documentos abertos no servidor LSP ao mesmo tempo.
const LIMITE_ABERTOS: usize = 64;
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

/// Erro de um pedido ao servidor de linguagem. `codigo` é o código JSON-RPC quando o servidor
/// respondeu com erro (ex.: -32801 ContentModified): decida por ele, não pelo texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroLsp {
    pub codigo: Option<i64>,
    pub texto: String,
}

impl ErroLsp {
    fn sem_codigo(texto: impl Into<String>) -> Self {
        ErroLsp {
            codigo: None,
            texto: texto.into(),
        }
    }
}

impl std::fmt::Display for ErroLsp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.codigo {
            Some(c) => write!(f, "código {c}: {}", self.texto),
            None => f.write_str(&self.texto),
        }
    }
}

impl From<ErroLsp> for String {
    fn from(e: ErroLsp) -> String {
        e.to_string()
    }
}

/// Cliente de um servidor de linguagem já conectado.
pub struct ClienteLsp {
    escritor: tokio::sync::Mutex<Box<dyn AsyncWrite + Unpin + Send>>,
    proximo_id: AtomicU64,
    pendentes: Mutex<HashMap<u64, oneshot::Sender<Result<Value, ErroLsp>>>>,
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
    /// O servidor responde `textDocument/diagnostic` (pull, LSP 3.17).
    puxa_diagnosticos: AtomicBool,
    /// Última publicação ou mudança de progresso.
    ultimo_evento: Mutex<std::time::Instant>,
    _filho: Mutex<Option<tokio::process::Child>>,
    /// Fila de documentos abertos (chave normalizada, uri original), do mais antigo ao mais recente.
    abertos: Mutex<VecDeque<(String, String)>>,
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
            puxa_diagnosticos: AtomicBool::new(false),
            ultimo_evento: Mutex::new(std::time::Instant::now()),
            _filho: Mutex::new(filho),
            abertos: Mutex::new(VecDeque::new()),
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
                    "diagnostic": {"dynamicRegistration": false},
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
                Ok(Ok(Ok(r))) => {
                    let puxa = r
                        .pointer("/capabilities/diagnosticProvider")
                        .is_some_and(|d| !d.is_null() && d != &Value::Bool(false));
                    cliente.puxa_diagnosticos.store(puxa, Ordering::SeqCst);
                    None
                }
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
        crate::ambiente_de_projeto(&mut cmd);
        cmd.args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .current_dir(raiz);
        let _ = zylos_egress::ambiente_filho::proteger(cmd.as_std_mut(), Some(raiz));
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
    ) -> Result<Value, ErroLsp> {
        if !self.vivo() {
            return Err(ErroLsp::sem_codigo("o servidor de linguagem fechou"));
        }
        let id = self.novo_id();
        let (esp, rcv) = oneshot::channel();
        self.pendentes
            .lock()
            .ok()
            .map(|mut p| p.insert(id, esp))
            .ok_or_else(|| ErroLsp::sem_codigo("mutex travado (poisoned)"))?;
        if let Err(e) = self.enviar_bruto(Some(id), metodo, params).await {
            self.esquecer(id);
            return Err(ErroLsp::sem_codigo(e));
        }
        match tokio::time::timeout(espera, rcv).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err(ErroLsp::sem_codigo("pedido cancelado pelo cliente")),
            Err(_) => {
                self.esquecer(id);
                Err(ErroLsp::sem_codigo(
                    "tempo esgotado esperando resposta do servidor",
                ))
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
        let chave = chave_uri(&uri);

        // Atualiza a fila de abertos e coleta os que devem ser fechados antes de qualquer await.
        // Fila de uso (LRU), atualizada sob uma única trava e antes de qualquer await: os
        // mapas dos documentos que saem são limpos aqui mesmo, para que outra chamada
        // concorrente não veja um documento "meio fechado".
        let (primeira, para_fechar) = {
            let mut abertos = self
                .abertos
                .lock()
                .map_err(|_| "mutex travado".to_string())?;
            let ja_aberto = abertos.iter().any(|(k, _)| k == &chave);
            abertos.retain(|(k, _)| k != &chave);
            abertos.push_back((chave.clone(), uri.clone()));
            let mut fechar = Vec::new();
            while abertos.len() > LIMITE_ABERTOS {
                // O atual está no fim: o da frente nunca é ele.
                let Some((c, u)) = abertos.pop_front() else {
                    break;
                };
                if let Ok(mut t) = self.textos.lock() {
                    t.remove(&c);
                }
                if let Ok(mut d) = self.diagnosticos.lock() {
                    d.remove(&c);
                }
                fechar.push(u);
            }
            if let Ok(mut t) = self.textos.lock() {
                t.insert(chave.clone(), texto.to_string());
            }
            (!ja_aberto, fechar)
        };
        // A versão nunca volta para trás, nem depois de fechar e reabrir: assim uma
        // publicação atrasada do texto antigo continua sendo descartada.
        let versao = {
            let mut versoes = self
                .versoes
                .lock()
                .map_err(|_| "mutex travado".to_string())?;
            let v = versoes.entry(chave).or_insert(0);
            *v += 1;
            *v
        };
        for u in para_fechar {
            let _ = self
                .notificar("textDocument/didClose", json!({"textDocument": {"uri": u}}))
                .await;
        }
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
        // Pull diagnostics: o servidor calcula sobre o texto que ele tem agora (o da última
        // mudança), sem depender de adivinhar quando a publicação push é a definitiva. O
        // rust-analyzer publica push com a versão nova mesmo quando a lista ainda é do texto
        // antigo; no Windows lento isso devolvia erros já corrigidos.
        if self.puxa_diagnosticos.load(Ordering::SeqCst) {
            if let Some(lista) = self.puxar(caminho, &uri, inicio, espera).await {
                return Ok(lista);
            }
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

    /// Pede `textDocument/diagnostic` e converte a resposta `full`. Repete enquanto o
    /// servidor disser que o texto mudou ou que cancelou (ainda processando). `None` = usar
    /// a lista push.
    async fn puxar(
        &self,
        caminho: &Path,
        chave: &str,
        inicio: std::time::Instant,
        espera: Duration,
    ) -> Option<Vec<Diagnostico>> {
        let uri = url::Url::from_file_path(caminho).ok()?.to_string();
        loop {
            let resta = espera
                .saturating_sub(inicio.elapsed())
                .max(Duration::from_secs(5));
            match self
                .pedir(
                    "textDocument/diagnostic",
                    json!({"textDocument": {"uri": uri}}),
                    resta,
                )
                .await
            {
                Ok(r) if r.get("kind").and_then(|k| k.as_str()) == Some("full") => {
                    let itens = r.get("items").and_then(|i| i.as_array())?;
                    return Some(self.converter_diagnosticos(chave, itens));
                }
                // ContentModified (-32801) e ServerCancelled (-32802): o servidor pede outra vez.
                Err(e)
                    if matches!(e.codigo, Some(-32801 | -32802)) && inicio.elapsed() < espera =>
                {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                _ => return None,
            }
        }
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
                let _ = s.send(Err(ErroLsp::sem_codigo("o servidor de linguagem fechou")));
            }
        }
        self.notificador.notify_waiters();
    }

    /// Responde a pedidos originados no próprio servidor.
    async fn responder_pedido(&self, v: &Value, _raiz: &Path) {
        let metodo = v.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = v.get("params").cloned().unwrap_or(Value::Null);
        let id = v.get("id").cloned().unwrap_or(Value::Null);
        let msg = match resposta_a_pedido(metodo, &params) {
            Ok(resultado) => json!({"jsonrpc": "2.0", "id": id, "result": resultado}),
            Err((codigo, mensagem)) => {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": mensagem}})
            }
        };
        let mut w = self.escritor.lock().await;
        let _ = quadro::escrever_quadro(&mut *w, &msg).await;
    }

    /// Entrega a resposta a quem estava esperando.
    fn acordar_pendente(&self, v: &Value) {
        let id = v.get("id").and_then(|i| i.as_u64()).unwrap_or(0);
        let remetente = self.pendentes.lock().ok().and_then(|mut p| p.remove(&id));
        if let Some(esp) = remetente {
            let _ = esp.send(resultado_da_resposta(v));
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
        // Documento que já fechamos (limite de abertos): o servidor costuma publicar uma lista
        // vazia ao fechar; guardar só faria o mapa crescer de novo.
        if self.textos.lock().is_ok_and(|t| !t.contains_key(&uri)) {
            return;
        }
        // Publicação atrasada de uma versão anterior do texto (comum no Windows, onde o
        // servidor demora mais): ignorar, senão a resposta mostra erros já corrigidos.
        if let Some(publicada) = v.pointer("/params/version").and_then(|x| x.as_i64()) {
            let atual = self.versoes.lock().ok().and_then(|m| m.get(&uri).copied());
            if atual.is_some_and(|a| publicada < a) {
                return;
            }
        }
        let lista = v
            .pointer("/params/diagnostics")
            .and_then(|d| d.as_array())
            .map(|arr| self.converter_diagnosticos(&uri, arr))
            .unwrap_or_default();
        if let Ok(mut mapa) = self.diagnosticos.lock() {
            let g = mapa.entry(uri).or_insert((0, Vec::new()));
            g.0 += 1;
            g.1 = lista;
        }
    }

    /// Converte uma lista de diagnósticos LSP (push ou pull) do arquivo de chave `uri`.
    fn converter_diagnosticos(&self, uri: &str, arr: &[Value]) -> Vec<Diagnostico> {
        let texto = self.textos.lock().ok().and_then(|t| t.get(uri).cloned());
        let mut lista = Vec::new();
        {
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
        lista
    }
}

/// Chave dos mapas por arquivo: o caminho da uri `file:` normalizado (no Windows, sem
/// diferença de maiúsculas e com `%3A` decodificado). Outras uris ficam como vieram.
/// Decide o resultado ou erro para um pedido vindo do servidor (função pura).
fn resposta_a_pedido(metodo: &str, params: &Value) -> Result<Value, (i64, String)> {
    match metodo {
        // Retorna uma lista de null com o mesmo tamanho de params.items
        "workspace/configuration" => {
            let n = params
                .get("items")
                .and_then(|i| i.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            Ok(json!(vec![Value::Null; n]))
        }
        // O cliente não aplica edições solicitadas pelo servidor
        "workspace/applyEdit" => Ok(json!({
            "applied": false,
            "failureReason": "o cliente não aplica edições do servidor"
        })),
        // window/showDocument exige campo success
        "window/showDocument" => Ok(json!({"success": false})),
        // workspace/workspaceFolders retorna null explicitamente
        "workspace/workspaceFolders" => Ok(Value::Null),
        // Métodos que aceitam result: null silenciosamente
        "window/workDoneProgress/create"
        | "client/registerCapability"
        | "client/unregisterCapability"
        | "window/showMessageRequest"
        | "workspace/semanticTokens/refresh"
        | "workspace/inlayHint/refresh"
        | "workspace/codeLens/refresh"
        | "workspace/diagnostic/refresh"
        | "workspace/inlineValue/refresh" => Ok(Value::Null),
        // Qualquer outro método é desconhecido e gera erro -32601
        outro => Err((-32601, format!("método não suportado: {}", outro))),
    }
}

/// O resultado de uma resposta JSON-RPC: `error` vira [`ErroLsp`] com o código à parte.
fn resultado_da_resposta(v: &Value) -> Result<Value, ErroLsp> {
    match v.get("error") {
        Some(err) => Err(ErroLsp {
            codigo: err.get("code").and_then(|c| c.as_i64()),
            texto: err
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("erro do servidor")
                .to_string(),
        }),
        None => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
    }
}

#[cfg(test)]
mod testes_pedidos {
    use super::*;
    use serde_json::json;

    #[test]
    fn erro_do_servidor_guarda_o_codigo_a_parte() {
        let e = resultado_da_resposta(
            &json!({"id": 1, "error": {"code": -32801, "message": "content modified"}}),
        )
        .unwrap_err();
        assert_eq!(e.codigo, Some(-32801));
        assert_eq!(e.to_string(), "código -32801: content modified");
        // Um texto que só cita o código não vira código.
        let e = resultado_da_resposta(&json!({"id": 1, "error": {"message": "código -32801"}}))
            .unwrap_err();
        assert_eq!(e.codigo, None);
        assert_eq!(
            resultado_da_resposta(&json!({"id": 1, "result": 7})).unwrap(),
            json!(7)
        );
    }

    #[test]
    fn configuration_com_dois_itens() {
        let params = json!({"items": [{"section": "a"}, {"section": "b"}]});
        let res = resposta_a_pedido("workspace/configuration", &params).unwrap();
        assert_eq!(res, json!([null, null]));
    }

    #[test]
    fn apply_edit_retorna_nao_aplicado() {
        let params = json!({});
        let res = resposta_a_pedido("workspace/applyEdit", &params).unwrap();
        assert_eq!(
            res,
            json!({
                "applied": false,
                "failureReason": "o cliente não aplica edições do servidor"
            })
        );
    }

    #[test]
    fn metodo_desconhecido_gera_erro_32601() {
        let params = json!({});
        let err = resposta_a_pedido("metodo/inventado", &params).unwrap_err();
        assert_eq!(err.0, -32601);
        assert_eq!(err.1, "método não suportado: metodo/inventado");
    }

    #[test]
    fn register_capability_retorna_null() {
        let params = json!({});
        let res = resposta_a_pedido("client/registerCapability", &params).unwrap();
        assert_eq!(res, Value::Null);
    }
}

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

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::io::{duplex, BufReader};

    /// Servidor falso: anuncia pull diagnostics, publica (push) um erro velho logo depois do
    /// didOpen e responde ao pull com lista vazia, como o rust-analyzer quando a correção já
    /// foi analisada mas a publicação push ainda é da versão anterior.
    #[tokio::test]
    async fn pull_vence_publicacao_velha() {
        let (cliente_io, servidor_io) = duplex(1 << 16);
        let (srv_ler, mut srv_esc) = tokio::io::split(servidor_io);
        let (cli_ler, cli_esc) = tokio::io::split(cliente_io);
        let pasta = std::env::temp_dir().join(format!("zylos-lsp-pull-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).expect("pasta");
        let arquivo = pasta.join("a.rs");
        let uri_arquivo = url::Url::from_file_path(&arquivo).expect("uri").to_string();
        let servidor = tokio::spawn(async move {
            let mut ler = BufReader::new(srv_ler);
            let mut pulls = 0;
            while let Ok(Some(v)) = quadro::ler_quadro(&mut ler).await {
                let id = v.get("id").cloned();
                match v.get("method").and_then(|m| m.as_str()) {
                    Some("initialize") => {
                        let r = json!({"jsonrpc":"2.0","id":id,"result":{"capabilities":{
                            "diagnosticProvider":{"interFileDependencies":true,"workspaceDiagnostics":false}}}});
                        quadro::escrever_quadro(&mut srv_esc, &r)
                            .await
                            .expect("init");
                    }
                    Some("textDocument/didOpen") => {
                        let uri = v.pointer("/params/textDocument/uri").cloned();
                        let n = json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
                            "uri":uri,"version":1,"diagnostics":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},
                            "severity":1,"message":"erro velho","source":"falso"}]}});
                        quadro::escrever_quadro(&mut srv_esc, &n)
                            .await
                            .expect("pub");
                    }
                    Some("textDocument/diagnostic") => {
                        pulls += 1;
                        // Primeiro pull: ainda processando (ContentModified); depois, a lista certa.
                        let r = if pulls == 1 {
                            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32801,"message":"content modified"}})
                        } else {
                            json!({"jsonrpc":"2.0","id":id,"result":{"kind":"full","items":[]}})
                        };
                        quadro::escrever_quadro(&mut srv_esc, &r)
                            .await
                            .expect("pull");
                    }
                    _ => {}
                }
            }
        });
        let c = ClienteLsp::conectar(cli_ler, cli_esc, &pasta, None)
            .await
            .expect("conectar");
        let lista = c
            .diagnosticos(
                &arquivo,
                "fn main() {}\n",
                "rust",
                Duration::from_secs(5),
                Duration::from_millis(50),
            )
            .await
            .expect("diagnósticos");
        assert!(lista.is_empty(), "{lista:?} ({uri_arquivo})");
        c.encerrar();
        drop(c);
        servidor.abort();
        let _ = std::fs::remove_dir_all(&pasta);
    }
    /// Passando do limite de documentos abertos, o mais antigo recebe didClose e sai dos mapas;
    /// usar de novo reabre com didOpen, sem a versão voltar para trás.
    #[tokio::test]
    async fn limite_documentos_abertos() {
        let (cliente_io, servidor_io) = duplex(1 << 20);
        let (srv_ler, mut srv_esc) = tokio::io::split(servidor_io);
        let (cli_ler, cli_esc) = tokio::io::split(cliente_io);
        let pasta = std::env::temp_dir().join(format!("zylos-lsp-lim-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).expect("pasta");
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(String, String, i64)>();
        let servidor = tokio::spawn(async move {
            let mut ler = BufReader::new(srv_ler);
            while let Ok(Some(v)) = quadro::ler_quadro(&mut ler).await {
                let id = v.get("id").cloned();
                let metodo = v.get("method").and_then(|m| m.as_str()).unwrap_or("");
                if metodo == "initialize" {
                    let r = json!({"jsonrpc":"2.0","id":id,"result":{"capabilities":{}}});
                    let _ = quadro::escrever_quadro(&mut srv_esc, &r).await;
                } else if metodo == "textDocument/didClose" || metodo == "textDocument/didOpen" {
                    let uri = v
                        .pointer("/params/textDocument/uri")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string();
                    let versao = v
                        .pointer("/params/textDocument/version")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0);
                    let _ = tx.send((metodo.to_string(), uri, versao));
                }
            }
        });
        let c = ClienteLsp::conectar(cli_ler, cli_esc, &pasta, None)
            .await
            .expect("conectar");
        let caminhos: Vec<_> = (0..=LIMITE_ABERTOS)
            .map(|i| pasta.join(format!("arq_{i}.rs")))
            .collect();
        for caminho in &caminhos {
            c.sincronizar(caminho, "fn main() {}\n", "rust")
                .await
                .expect("sincronizar");
        }
        let uri_primeiro = url::Url::from_file_path(&caminhos[0])
            .expect("uri")
            .to_string();
        assert_eq!(c.textos.lock().expect("textos").len(), LIMITE_ABERTOS);
        assert!(!c
            .textos
            .lock()
            .expect("textos")
            .contains_key(&chave_uri(&uri_primeiro)));
        // Reusar o primeiro reabre com didOpen (versão maior que a antiga) e fecha o segundo.
        c.sincronizar(&caminhos[0], "fn main() {}\n", "rust")
            .await
            .expect("reabrir");
        let mut vistos = Vec::new();
        while vistos.len() < LIMITE_ABERTOS + 4 {
            match tokio::time::timeout(Duration::from_secs(5), rx.recv()).await {
                Ok(Some(m)) => vistos.push(m),
                _ => break,
            }
        }
        let fechados: Vec<_> = vistos
            .iter()
            .filter(|(m, _, _)| m == "textDocument/didClose")
            .map(|(_, u, _)| u.clone())
            .collect();
        let uri_segundo = url::Url::from_file_path(&caminhos[1])
            .expect("uri")
            .to_string();
        assert_eq!(
            fechados,
            vec![uri_primeiro.clone(), uri_segundo],
            "{vistos:?}"
        );
        let reaberturas = vistos
            .iter()
            .filter(|(m, u, _)| m == "textDocument/didOpen" && *u == uri_primeiro)
            .map(|(_, _, v)| *v)
            .collect::<Vec<_>>();
        assert_eq!(reaberturas, vec![1, 2], "{vistos:?}");
        c.encerrar();
        drop(c);
        servidor.abort();
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
