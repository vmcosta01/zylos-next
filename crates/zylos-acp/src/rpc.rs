//! JSON-RPC 2.0 nos dois sentidos, uma mensagem por linha (o transporte stdio do ACP).
//!
//! Os dois lados do ACP fazem pedidos: o editor pede `session/prompt` ao agente, e o agente
//! pede `fs/read_text_file` ou `session/request_permission` ao editor no meio do turno. Por
//! isso a [`Conexao`] é simétrica: [`Conexao::pedir`] manda um pedido e espera a resposta;
//! os pedidos que chegam vão para o [`Tratador`], cada um numa tarefa própria (um
//! `session/prompt` longo não trava o `session/cancel` que chega depois).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

/// Maior linha aceita (16 MiB): imagens em base64 cabem, uma linha sem fim não derruba.
pub const MAX_LINHA: usize = 16 * 1024 * 1024;

/// Erro de JSON-RPC (código e mensagem, como vai no fio).
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{mensagem} (código {codigo}){}", detalhe(.dados))]
pub struct ErroRpc {
    pub codigo: i64,
    pub mensagem: String,
    pub dados: Option<Value>,
}

/// O detalhe que o agente mandou em `data` (texto, ou `details`/`message` dentro dele). Sem
/// isso, o modelo só via "Internal error (código -32603)"; o Hermes dizia em `data.details`
/// por que falhou ("Gateway starting: deadline", aceite com modelo real).
fn detalhe(dados: &Option<Value>) -> String {
    let texto = match dados {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(v) => ["details", "message"].iter().find_map(|c| v[c].as_str()),
        None => None,
    };
    let Some(texto) = texto.map(str::trim).filter(|t| !t.is_empty()) else {
        return String::new();
    };
    format!(": {}", texto.chars().take(300).collect::<String>())
}

impl ErroRpc {
    pub fn novo(codigo: i64, mensagem: impl Into<String>) -> Self {
        ErroRpc {
            codigo,
            mensagem: mensagem.into(),
            dados: None,
        }
    }
    pub fn metodo_desconhecido(m: &str) -> Self {
        Self::novo(-32601, format!("método desconhecido: {m}"))
    }
    pub fn parametros(m: impl Into<String>) -> Self {
        Self::novo(-32602, m)
    }
    pub fn interno(m: impl Into<String>) -> Self {
        Self::novo(-32603, m)
    }
    /// ACP: autenticação exigida antes da sessão.
    pub fn autenticacao() -> Self {
        Self::novo(-32000, "autenticação exigida")
    }
    /// A conexão caiu antes da resposta.
    pub fn desconectado() -> Self {
        Self::novo(-32099, "conexão encerrada")
    }
    fn para_json(&self) -> Value {
        let mut v = json!({"code": self.codigo, "message": self.mensagem});
        if let Some(d) = &self.dados {
            v["data"] = d.clone();
        }
        v
    }
    fn de_json(v: &Value) -> Self {
        ErroRpc {
            codigo: v["code"].as_i64().unwrap_or(-32603),
            mensagem: v["message"].as_str().unwrap_or("erro").to_string(),
            dados: v.get("data").cloned(),
        }
    }
}

/// Lê uma linha sem guardar mais que [`MAX_LINHA`] bytes. `None` no fim do fluxo;
/// `Some(false)` quando a linha passou do limite (e foi descartada até o `\n`).
async fn ler_linha<L: tokio::io::AsyncBufRead + Unpin>(
    l: &mut L,
    buf: &mut Vec<u8>,
) -> std::io::Result<Option<bool>> {
    let mut cabe = true;
    loop {
        let pedaco = l.fill_buf().await?;
        if pedaco.is_empty() {
            return Ok(if buf.is_empty() && cabe {
                None
            } else {
                Some(cabe)
            });
        }
        let (fim, achou) = match pedaco.iter().position(|b| *b == b'\n') {
            Some(i) => (i + 1, true),
            None => (pedaco.len(), false),
        };
        if cabe && buf.len() + fim <= MAX_LINHA + 1 {
            buf.extend_from_slice(&pedaco[..fim]);
        } else {
            cabe = false;
            buf.clear();
        }
        l.consume(fim);
        if achou {
            return Ok(Some(cabe));
        }
    }
}

/// Quem atende o que chega do outro lado.
#[async_trait]
pub trait Tratador: Send + Sync + 'static {
    async fn pedido(
        &self,
        conexao: &Conexao,
        metodo: &str,
        params: Value,
    ) -> Result<Value, ErroRpc>;
    async fn notificacao(&self, conexao: &Conexao, metodo: &str, params: Value);
}

type Pendentes = Arc<Mutex<HashMap<i64, oneshot::Sender<Result<Value, ErroRpc>>>>>;

/// Um lado da conexão. Barata de clonar.
#[derive(Clone)]
pub struct Conexao {
    saida: mpsc::UnboundedSender<String>,
    pendentes: Pendentes,
    proximo: Arc<AtomicI64>,
    /// A leitura acabou: ninguém mais vai responder.
    fechada: Arc<AtomicBool>,
    /// Rastro do fio desta sessão (F59.11), quando `ZYLOS_RASTRO_FIO` está ligado.
    rastro: Option<Arc<crate::rastro::Rastro>>,
}

impl Conexao {
    /// Liga a conexão a um par leitor/escritor e começa a ler. Devolve a conexão e uma tarefa
    /// que termina quando o outro lado fecha.
    pub fn iniciar<L, E>(
        leitor: L,
        escritor: E,
        tratador: Arc<dyn Tratador>,
    ) -> (Conexao, tokio::task::JoinHandle<()>)
    where
        L: AsyncRead + Unpin + Send + 'static,
        E: AsyncWrite + Unpin + Send + 'static,
    {
        let rastro = crate::rastro::Rastro::do_ambiente("acp", "sessao");
        Self::iniciar_com_rastro(leitor, escritor, tratador, rastro)
    }

    /// Como [`Conexao::iniciar`], com o rastro do fio escolhido por quem chama.
    pub fn iniciar_com_rastro<L, E>(
        leitor: L,
        escritor: E,
        tratador: Arc<dyn Tratador>,
        rastro: Option<Arc<crate::rastro::Rastro>>,
    ) -> (Conexao, tokio::task::JoinHandle<()>)
    where
        L: AsyncRead + Unpin + Send + 'static,
        E: AsyncWrite + Unpin + Send + 'static,
    {
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        let conexao = Conexao {
            saida: tx,
            pendentes: Arc::new(Mutex::new(HashMap::new())),
            proximo: Arc::new(AtomicI64::new(0)),
            fechada: Arc::new(AtomicBool::new(false)),
            rastro: rastro.clone(),
        };
        let mut escritor = escritor;
        tokio::spawn(async move {
            while let Some(linha) = rx.recv().await {
                if let Some(r) = &rastro {
                    r.saiu(&linha);
                }
                if escritor.write_all(linha.as_bytes()).await.is_err()
                    || escritor.write_all(b"\n").await.is_err()
                    || escritor.flush().await.is_err()
                {
                    break;
                }
            }
        });
        let c = conexao.clone();
        let leitura = tokio::spawn(async move {
            let mut linhas = BufReader::new(leitor);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match ler_linha(&mut linhas, &mut buf).await {
                    Ok(None) | Err(_) => break,
                    Ok(Some(false)) => {
                        tracing::warn!("linha ACP grande demais, ignorada");
                        continue;
                    }
                    Ok(Some(true)) => {}
                }
                let texto = String::from_utf8_lossy(&buf);
                let l = texto.trim();
                if l.is_empty() {
                    continue;
                }
                if let Some(r) = &c.rastro {
                    r.chegou(l);
                }
                match serde_json::from_str::<Value>(l) {
                    Ok(Value::Array(lote)) => {
                        for m in lote {
                            c.receber(m, &tratador);
                        }
                    }
                    Ok(m) => c.receber(m, &tratador),
                    Err(e) => {
                        let _ = c.enviar(json!({
                            "jsonrpc": "2.0", "id": null,
                            "error": {"code": -32700, "message": format!("JSON inválido: {e}")}
                        }));
                    }
                }
            }
            // Ninguém mais vai responder: solta quem espera (e quem chegar depois vê a marca).
            c.fechada.store(true, Ordering::SeqCst);
            let pend: Vec<_> = c
                .pendentes
                .lock()
                .map(|mut p| p.drain().collect())
                .unwrap_or_default();
            for (_, tx) in pend {
                let _ = tx.send(Err(ErroRpc::desconectado()));
            }
        });
        (conexao, leitura)
    }

    fn enviar(&self, v: Value) -> Result<(), ErroRpc> {
        self.saida
            .send(v.to_string())
            .map_err(|_| ErroRpc::desconectado())
    }

    fn receber(&self, m: Value, tratador: &Arc<dyn Tratador>) {
        let metodo = m.get("method").and_then(Value::as_str).map(str::to_string);
        let id = m.get("id").cloned().filter(|i| !i.is_null());
        match (metodo, id) {
            (Some(metodo), Some(id)) => {
                let c = self.clone();
                let t = tratador.clone();
                let params = m.get("params").cloned().unwrap_or(Value::Null);
                tokio::spawn(async move {
                    let r = t.pedido(&c, &metodo, params).await;
                    // Método que o zylos não atende: erro tipado, a sessão segue, e a
                    // contagem diz o que falta implementar (F59.11).
                    if matches!(&r, Err(e) if e.codigo == -32601) {
                        crate::rastro::contar_falta("acp", &metodo);
                    }
                    let resposta = match r {
                        Ok(v) => json!({"jsonrpc": "2.0", "id": id, "result": v}),
                        Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e.para_json()}),
                    };
                    let _ = c.enviar(resposta);
                });
            }
            (Some(metodo), None) => {
                let c = self.clone();
                let t = tratador.clone();
                let params = m.get("params").cloned().unwrap_or(Value::Null);
                tokio::spawn(async move { t.notificacao(&c, &metodo, params).await });
            }
            (None, Some(id)) => {
                let Some(n) = id.as_i64() else { return };
                let tx = self.pendentes.lock().ok().and_then(|mut p| p.remove(&n));
                if let Some(tx) = tx {
                    let r = match m.get("error") {
                        Some(e) if !e.is_null() => Err(ErroRpc::de_json(e)),
                        _ => Ok(m.get("result").cloned().unwrap_or(Value::Null)),
                    };
                    let _ = tx.send(r);
                }
            }
            (None, None) => {}
        }
    }

    /// Manda um pedido e espera a resposta.
    pub async fn pedir(&self, metodo: &str, params: Value) -> Result<Value, ErroRpc> {
        let id = self.proximo.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        if let Ok(mut p) = self.pendentes.lock() {
            p.insert(id, tx);
        }
        if self.fechada.load(Ordering::SeqCst) {
            if let Ok(mut p) = self.pendentes.lock() {
                p.remove(&id);
            }
            return Err(ErroRpc::desconectado());
        }
        self.enviar(json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": params}))?;
        rx.await.unwrap_or_else(|_| Err(ErroRpc::desconectado()))
    }

    /// Manda uma notificação (sem resposta).
    pub fn notificar(&self, metodo: &str, params: Value) -> Result<(), ErroRpc> {
        self.enviar(json!({"jsonrpc": "2.0", "method": metodo, "params": params}))
    }
}

#[cfg(test)]
mod testes_rpc {
    use super::*;

    #[test]
    fn erro_mostra_o_detalhe_do_agente() {
        let mut e = ErroRpc::interno("Internal error");
        assert_eq!(e.to_string(), "Internal error (código -32603)");
        e.dados = Some(json!({"details": "Gateway starting: deadline"}));
        assert_eq!(
            e.to_string(),
            "Internal error (código -32603): Gateway starting: deadline"
        );
        e.dados = Some(json!({"details": null, "message": "sem cota"}));
        assert_eq!(e.to_string(), "Internal error (código -32603): sem cota");
        e.dados = Some(json!({"outra": 1}));
        assert_eq!(e.to_string(), "Internal error (código -32603)");
    }

    struct Nada;
    #[async_trait]
    impl Tratador for Nada {
        async fn pedido(&self, _: &Conexao, m: &str, _: Value) -> Result<Value, ErroRpc> {
            Err(ErroRpc::metodo_desconhecido(m))
        }
        async fn notificacao(&self, _: &Conexao, _: &str, _: Value) {}
    }

    #[tokio::test]
    async fn pedido_depois_do_fim_nao_trava() {
        let (c, leitura) = Conexao::iniciar(tokio::io::empty(), tokio::io::sink(), Arc::new(Nada));
        leitura.await.unwrap();
        let r = tokio::time::timeout(std::time::Duration::from_secs(2), c.pedir("x", Value::Null))
            .await
            .expect("pedir travou depois do EOF");
        assert_eq!(r.unwrap_err(), ErroRpc::desconectado());
    }

    #[tokio::test]
    async fn linha_gigante_e_descartada_e_a_seguinte_e_lida() {
        let mut dados = vec![b'x'; MAX_LINHA + 50];
        dados.extend_from_slice(b"\nok\n");
        let mut l = BufReader::new(&dados[..]);
        let mut buf = Vec::new();
        assert_eq!(ler_linha(&mut l, &mut buf).await.unwrap(), Some(false));
        assert!(buf.is_empty());
        buf.clear();
        assert_eq!(ler_linha(&mut l, &mut buf).await.unwrap(), Some(true));
        assert_eq!(buf, b"ok\n");
        buf.clear();
        assert_eq!(ler_linha(&mut l, &mut buf).await.unwrap(), None);
    }

    struct SoPing;
    #[async_trait]
    impl Tratador for SoPing {
        async fn pedido(&self, _: &Conexao, m: &str, _: Value) -> Result<Value, ErroRpc> {
            match m {
                "ping" => Ok(json!({})),
                _ => Err(ErroRpc::metodo_desconhecido(m)),
            }
        }
        async fn notificacao(&self, _: &Conexao, _: &str, _: Value) {}
    }

    /// F59.11: o outro lado chama um método que não existe; a sessão segue viva, a contagem
    /// sobe e o rastro grava as duas direções.
    #[tokio::test]
    async fn metodo_inexistente_nao_derruba_a_sessao_e_conta() {
        let dir = tempfile::tempdir().unwrap();
        let rastro = crate::rastro::Rastro::em(dir.path(), "acp", "teste").unwrap();
        let (a, b) = tokio::io::duplex(64 * 1024);
        let (a_le, a_escreve) = tokio::io::split(a);
        let (b_le, b_escreve) = tokio::io::split(b);
        let (_zylos, _) =
            Conexao::iniciar_com_rastro(a_le, a_escreve, Arc::new(SoPing), Some(rastro));
        let (outro, _) = Conexao::iniciar(b_le, b_escreve, Arc::new(Nada));
        let antes = crate::rastro::metodos_que_faltam()
            .get("acp:metodo/inexistente")
            .copied()
            .unwrap_or(0);

        let erro = outro
            .pedir("metodo/inexistente", Value::Null)
            .await
            .unwrap_err();
        assert_eq!(erro.codigo, -32601);
        assert_eq!(outro.pedir("ping", Value::Null).await.unwrap(), json!({}));
        assert_eq!(
            crate::rastro::metodos_que_faltam()["acp:metodo/inexistente"],
            antes + 1
        );
        let arquivo = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .next()
            .unwrap()
            .path();
        let texto = std::fs::read_to_string(arquivo).unwrap();
        assert_eq!(texto.lines().count(), 4, "{texto}");
        assert!(texto.contains("metodo/inexistente"));
        assert!(texto.contains(r#""dir":"saiu""#));
    }
}
