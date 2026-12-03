//! Cliente MCP: as ferramentas de qualquer servidor MCP viram `mcp.<servidor>.<ferramenta>`.
//!
//! Transportes: stdio (processo filho, JSON-RPC por linha) e HTTP "streamable" (POST com
//! resposta JSON ou SSE, sessão por `Mcp-Session-Id`). Implementação própria e enxuta porque
//! o SDK oficial (`rmcp`) exige Rust mais novo que o MSRV do workspace.
//!
//! Servidores declarados em `~/.zylos/mcp.toml` (ou `ZYLOS_MCP_FILE`):
//!
//! ```toml
//! [[servidor]]
//! nome = "fs"
//! comando = "npx"
//! args = ["-y", "@modelcontextprotocol/server-filesystem", "/caminho"]
//! efeito = "escrita_local"            # padrão para as ferramentas deste servidor
//! efeitos = { read_file = "leitura" } # por ferramenta (nome original do servidor)
//!
//! [[servidor]]
//! nome = "remoto"
//! url = "https://exemplo.com/mcp"
//! cabecalhos = { Authorization = "Bearer ..." }
//! ```
//!
//! Sem classificação, toda ferramenta MCP é `escrita_externa` (pede aprovação).

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{oneshot, Mutex};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

pub const VERSAO_PROTOCOLO: &str = "2025-06-18";
const TEMPO_PEDIDO: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArquivoMcp {
    #[serde(default, rename = "servidor")]
    pub servidores: Vec<ConfigServidor>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ConfigServidor {
    pub nome: String,
    #[serde(default)]
    pub comando: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub cabecalhos: BTreeMap<String, String>,
    #[serde(default)]
    pub efeito: Option<Efeito>,
    #[serde(default)]
    pub efeitos: BTreeMap<String, Efeito>,
    /// Desligado = ignorado.
    #[serde(default = "verdadeiro")]
    pub ligado: bool,
    /// Confiar no `idempotentHint` deste servidor (F32.4). A dica é do servidor, que pode ser de
    /// terceiros: só com isto ligado pelo operador ela vale como "deduplica pela chave do
    /// `_meta`" e permite repetir sozinho depois de uma queda. Padrão: não confiar.
    #[serde(default)]
    pub confiar_idempotencia: bool,
}

fn verdadeiro() -> bool {
    true
}

impl ArquivoMcp {
    pub fn ler(caminho: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(caminho) {
            Ok(t) => Self::de_toml(&t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("não li {}: {e}", caminho.display())),
        }
    }

    pub fn de_toml(t: &str) -> Result<Self, String> {
        let a: ArquivoMcp = toml::from_str(t).map_err(|e| format!("mcp.toml inválido: {e}"))?;
        for s in &a.servidores {
            if !s
                .nome
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                || s.nome.is_empty()
            {
                return Err(format!(
                    "nome de servidor MCP inválido: {:?} (use minúsculas, números e _)",
                    s.nome
                ));
            }
            if s.comando.is_some() == s.url.is_some() {
                return Err(format!(
                    "servidor {}: diga `comando` ou `url`, um dos dois",
                    s.nome
                ));
            }
        }
        Ok(a)
    }
}

/// `nome-Da Ferramenta` → `nome_da_ferramenta`.
pub fn nome_interno(nome: &str) -> String {
    let s: String = nome
        .chars()
        .map(|c| {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '_'
            }
        })
        .collect();
    let s = s.trim_matches('_').to_string();
    if s.is_empty() {
        "ferramenta".into()
    } else {
        s
    }
}

/// Uma ferramenta anunciada pelo servidor.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct FerramentaAnunciada {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "inputSchema")]
    pub input_schema: Option<Value>,
    /// Dicas do servidor (`readOnlyHint`, `idempotentHint`...). Só `idempotentHint` é usada:
    /// liga [`Perfil::idempotente`] (F32.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Value>,
}

/// Chave de idempotência no `_meta` do `tools/call` (F32.4). Servidores que deduplicam leem
/// daqui; os outros ignoram o `_meta`, como manda o protocolo.
pub const META_CHAVE_IDEMPOTENCIA: &str = "io.zylos/idempotency-key";

/// Parâmetros do `tools/call`, com a chave de idempotência da chamada quando houver.
pub fn parametros_chamada(nome: &str, argumentos: Value, chave: Option<String>) -> Value {
    let mut p = json!({"name": nome, "arguments": argumentos});
    if let Some(k) = chave {
        p["_meta"] = json!({ META_CHAVE_IDEMPOTENCIA: k });
    }
    p
}

type Pendentes = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;

// `Stdio` carrega `tokio::process::Child` + buffers; `Http` é bem menor. O clippy avisa,
// mas a variante maior é a quente (99% dos servidores MCP são stdio) e boxar pioraria a
// legibilidade sem ganho real de stack. Mantido após a mudança de memória_prompt porque
// o build com `-D warnings` exige o allow explícito.
#[allow(clippy::large_enum_variant)]
enum Transporte {
    Stdio {
        _filho: tokio::process::Child,
        entrada: Mutex<tokio::process::ChildStdin>,
        pendentes: Pendentes,
    },
    Http {
        url: String,
        cliente: reqwest::Client,
        cabecalhos: BTreeMap<String, String>,
        sessao: Mutex<Option<String>>,
    },
}

/// Conexão com um servidor MCP.
pub struct ClienteMcp {
    pub nome: String,
    transporte: Transporte,
    proximo: AtomicU64,
}

fn erro(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::passageiro(m)
}

impl ClienteMcp {
    /// Conecta e faz o aperto de mão (`initialize` + `notifications/initialized`).
    pub async fn conectar(cfg: &ConfigServidor) -> Result<Self, ErroFerramenta> {
        let transporte = if let Some(cmd) = &cfg.comando {
            let mut filho = tokio::process::Command::new(cmd)
                .args(&cfg.args)
                .envs(&cfg.env)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .map_err(|e| erro(format!("não iniciei o servidor MCP {}: {e}", cfg.nome)))?;
            let entrada = filho.stdin.take().ok_or_else(|| erro("sem stdin"))?;
            let saida = filho.stdout.take().ok_or_else(|| erro("sem stdout"))?;
            let pendentes: Pendentes = Arc::new(Mutex::new(HashMap::new()));
            let p2 = pendentes.clone();
            tokio::spawn(async move {
                let mut linhas = BufReader::new(saida).lines();
                while let Ok(Some(l)) = linhas.next_line().await {
                    let Ok(v) = serde_json::from_str::<Value>(&l) else {
                        continue;
                    };
                    // Pedidos do servidor (ping, roots/list) e notificações: ignorados aqui.
                    if v.get("method").is_some() {
                        continue;
                    }
                    if let Some(id) = v.get("id").and_then(Value::as_u64) {
                        if let Some(tx) = p2.lock().await.remove(&id) {
                            let _ = tx.send(v);
                        }
                    }
                }
                // Processo terminou: acorda quem espera com erro.
                for (_, tx) in p2.lock().await.drain() {
                    let _ = tx.send(json!({"error": {"message": "o servidor MCP fechou"}}));
                }
            });
            Transporte::Stdio {
                _filho: filho,
                entrada: Mutex::new(entrada),
                pendentes,
            }
        } else {
            Transporte::Http {
                url: cfg.url.clone().unwrap_or_default(),
                cliente: reqwest::Client::builder()
                    .timeout(TEMPO_PEDIDO)
                    .build()
                    .map_err(|e| erro(e.to_string()))?,
                cabecalhos: cfg.cabecalhos.clone(),
                sessao: Mutex::new(None),
            }
        };
        let c = ClienteMcp {
            nome: cfg.nome.clone(),
            transporte,
            proximo: AtomicU64::new(1),
        };
        c.pedir(
            "initialize",
            json!({
                "protocolVersion": VERSAO_PROTOCOLO,
                "capabilities": {},
                "clientInfo": {"name": "zylos", "version": env!("CARGO_PKG_VERSION")}
            }),
        )
        .await?;
        c.notificar("notifications/initialized").await?;
        Ok(c)
    }

    async fn notificar(&self, metodo: &str) -> Result<(), ErroFerramenta> {
        let msg = json!({"jsonrpc": "2.0", "method": metodo});
        match &self.transporte {
            Transporte::Stdio { entrada, .. } => {
                let mut e = entrada.lock().await;
                e.write_all(format!("{msg}\n").as_bytes())
                    .await
                    .map_err(|e| erro(e.to_string()))?;
                e.flush().await.map_err(|e| erro(e.to_string()))
            }
            Transporte::Http { .. } => self.post_http(&msg, None).await.map(|_| ()),
        }
    }

    async fn post_http(
        &self,
        msg: &Value,
        id: Option<u64>,
    ) -> Result<Option<Value>, ErroFerramenta> {
        let Transporte::Http {
            url,
            cliente,
            cabecalhos,
            sessao,
        } = &self.transporte
        else {
            unreachable!()
        };
        let mut req = cliente
            .post(url)
            .header("Accept", "application/json, text/event-stream")
            .header("MCP-Protocol-Version", VERSAO_PROTOCOLO)
            .json(msg);
        for (k, v) in cabecalhos {
            req = req.header(k, v);
        }
        if let Some(s) = sessao.lock().await.clone() {
            req = req.header("Mcp-Session-Id", s);
        }
        let r = req
            .send()
            .await
            .map_err(|e| erro(format!("MCP {}: {e}", self.nome)))?;
        if let Some(s) = r
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
        {
            *sessao.lock().await = Some(s.to_string());
        }
        let status = r.status();
        let tipo = r
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let corpo = r.text().await.map_err(|e| erro(e.to_string()))?;
        if !status.is_success() {
            let t: String = corpo.chars().take(200).collect();
            return Err(erro(format!(
                "MCP {} respondeu HTTP {status}: {t}",
                self.nome
            )));
        }
        let Some(id) = id else { return Ok(None) };
        if tipo.contains("text/event-stream") {
            for linha in corpo.lines() {
                if let Some(d) = linha.strip_prefix("data:") {
                    if let Ok(v) = serde_json::from_str::<Value>(d.trim()) {
                        if v.get("id").and_then(Value::as_u64) == Some(id) {
                            return Ok(Some(v));
                        }
                    }
                }
            }
            Err(erro("a resposta SSE do MCP não trouxe o resultado"))
        } else {
            serde_json::from_str(&corpo)
                .map(Some)
                .map_err(|_| erro("a resposta do MCP não é JSON"))
        }
    }

    /// Pedido JSON-RPC; devolve `result` ou erro.
    pub async fn pedir(&self, metodo: &str, params: Value) -> Result<Value, ErroFerramenta> {
        let id = self.proximo.fetch_add(1, Ordering::SeqCst);
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": params});
        let resposta = match &self.transporte {
            Transporte::Stdio {
                entrada, pendentes, ..
            } => {
                let (tx, rx) = oneshot::channel();
                pendentes.lock().await.insert(id, tx);
                {
                    let mut e = entrada.lock().await;
                    e.write_all(format!("{msg}\n").as_bytes())
                        .await
                        .map_err(|e| erro(format!("MCP {}: {e}", self.nome)))?;
                    e.flush().await.map_err(|e| erro(e.to_string()))?;
                }
                match tokio::time::timeout(TEMPO_PEDIDO, rx).await {
                    Ok(Ok(v)) => v,
                    _ => {
                        pendentes.lock().await.remove(&id);
                        return Err(erro(format!("MCP {} não respondeu {metodo}", self.nome)));
                    }
                }
            }
            Transporte::Http { .. } => self
                .post_http(&msg, Some(id))
                .await?
                .ok_or_else(|| erro("sem resposta"))?,
        };
        if let Some(e) = resposta.get("error") {
            return Err(ErroFerramenta::falhou(format!(
                "MCP {}: {}",
                self.nome,
                e.get("message").and_then(Value::as_str).unwrap_or("erro")
            )));
        }
        Ok(resposta.get("result").cloned().unwrap_or(Value::Null))
    }

    /// `tools/list`, seguindo a paginação.
    pub async fn listar(&self) -> Result<Vec<FerramentaAnunciada>, ErroFerramenta> {
        let mut todas = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..50 {
            let params = match &cursor {
                Some(c) => json!({"cursor": c}),
                None => json!({}),
            };
            let r = self.pedir("tools/list", params).await?;
            let itens: Vec<FerramentaAnunciada> =
                serde_json::from_value(r.get("tools").cloned().unwrap_or(json!([])))
                    .map_err(|e| ErroFerramenta::falhou(format!("tools/list estranho: {e}")))?;
            todas.extend(itens);
            cursor = r
                .get("nextCursor")
                .and_then(Value::as_str)
                .map(str::to_string);
            if cursor.is_none() {
                break;
            }
        }
        Ok(todas)
    }

    /// `tools/call` → partes de texto e imagem.
    pub async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Saida, ErroFerramenta> {
        let r = self
            .pedir(
                "tools/call",
                parametros_chamada(nome, argumentos, crate::idempotencia::chave_atual()),
            )
            .await?;
        let mut partes = Vec::new();
        for c in r
            .get("content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            match c.get("type").and_then(Value::as_str) {
                Some("text") => partes.push(Parte::texto(
                    c.get("text").and_then(Value::as_str).unwrap_or(""),
                )),
                Some("image") => partes.push(Parte::Imagem {
                    mime: c
                        .get("mimeType")
                        .and_then(Value::as_str)
                        .unwrap_or("image/png")
                        .to_string(),
                    base64: c
                        .get("data")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                }),
                Some("resource") => partes.push(Parte::texto(
                    c.pointer("/resource/text")
                        .and_then(Value::as_str)
                        .unwrap_or("[recurso]"),
                )),
                _ => {}
            }
        }
        if partes.is_empty() {
            if let Some(s) = r.get("structuredContent") {
                partes.push(Parte::texto(s.to_string()));
            }
        }
        if r.get("isError").and_then(Value::as_bool).unwrap_or(false) {
            let texto: Vec<String> = partes
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.clone()),
                    _ => None,
                })
                .collect();
            return Err(ErroFerramenta::falhou(texto.join("\n")));
        }
        Ok(Saida {
            partes,
            dados: r.get("structuredContent").cloned(),
        })
    }
}

/// Uma ferramenta de um servidor MCP.
pub struct FerramentaMcp {
    perfil: Perfil,
    nome_original: String,
    cliente: Arc<ClienteMcp>,
}

#[async_trait]
impl Ferramenta for FerramentaMcp {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.cliente.chamar(&self.nome_original, a).await
    }
}

/// Conecta num servidor e devolve as ferramentas dele, já classificadas.
pub async fn ferramentas_do_servidor(
    cfg: &ConfigServidor,
) -> Result<(Arc<ClienteMcp>, Vec<Arc<dyn Ferramenta>>), ErroFerramenta> {
    let cliente = Arc::new(ClienteMcp::conectar(cfg).await?);
    let anunciadas = cliente.listar().await?;
    let mut fs: Vec<Arc<dyn Ferramenta>> = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for a in anunciadas {
        let nome = format!("mcp.{}.{}", cfg.nome, nome_interno(&a.name));
        if !vistos.insert(nome.clone()) {
            continue;
        }
        let efeito = cfg
            .efeitos
            .get(&a.name)
            .copied()
            .or(cfg.efeito)
            .unwrap_or(Efeito::EscritaExterna);
        let idempotente = a
            .annotations
            .as_ref()
            .and_then(|x| x.get("idempotentHint"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
            && cfg.confiar_idempotencia;
        let mut esquema = a.input_schema.unwrap_or_else(|| json!({"type": "object"}));
        if esquema.get("type").is_none() {
            esquema["type"] = json!("object");
        }
        fs.push(Arc::new(FerramentaMcp {
            perfil: Perfil::novo(
                nome,
                a.description.unwrap_or_else(|| {
                    format!("Ferramenta {} do servidor MCP {}", a.name, cfg.nome)
                }),
                esquema,
                efeito,
            )
            // Os argumentos vão para outro processo ou servidor, qualquer que seja o efeito.
            .com_envio_para_fora(true)
            .com_idempotencia(idempotente)
            .com_tempo_limite(TEMPO_PEDIDO + Duration::from_secs(5)),
            nome_original: a.name,
            cliente: cliente.clone(),
        }));
    }
    Ok((cliente, fs))
}

/// Resultado de carregar os servidores do arquivo.
pub struct Carga {
    pub clientes: Vec<Arc<ClienteMcp>>,
    pub ferramentas: Vec<Arc<dyn Ferramenta>>,
    /// Servidor → motivo, para os que falharam (os outros seguem).
    pub falhas: Vec<(String, String)>,
}

/// Conecta em todos os servidores ligados.
pub async fn carregar(arquivo: &ArquivoMcp) -> Carga {
    let mut c = Carga {
        clientes: Vec::new(),
        ferramentas: Vec::new(),
        falhas: Vec::new(),
    };
    for s in arquivo.servidores.iter().filter(|s| s.ligado) {
        match tokio::time::timeout(Duration::from_secs(30), ferramentas_do_servidor(s)).await {
            Ok(Ok((cl, fs))) => {
                c.clientes.push(cl);
                c.ferramentas.extend(fs);
            }
            Ok(Err(e)) => c.falhas.push((s.nome.clone(), e.to_string())),
            Err(_) => c
                .falhas
                .push((s.nome.clone(), "não respondeu em 30 s".into())),
        }
    }
    c
}

/// `ZYLOS_MCP_FILE`, senão `~/.zylos/mcp.toml`.
pub fn caminho_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> std::path::PathBuf {
    ambiente("ZYLOS_MCP_FILE")
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("mcp.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Registro;

    /// Servidor MCP mínimo em Python (stdio).
    const SERVIDOR_PY: &str = r#"
import json, sys
for linha in sys.stdin:
    m = json.loads(linha)
    if "id" not in m:
        continue
    met, i = m["method"], m["id"]
    if met == "initialize":
        r = {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": "t", "version": "1"}}
    elif met == "tools/list":
        if m.get("params", {}).get("cursor") is None:
            r = {"tools": [{"name": "somar", "description": "soma", "inputSchema": {"type": "object", "properties": {"a": {"type": "number"}, "b": {"type": "number"}}, "required": ["a", "b"]}}], "nextCursor": "p2"}
        else:
            r = {"tools": [{"name": "Falhar-Sempre", "inputSchema": {"type": "object"}}]}
    elif met == "tools/call":
        n, a = m["params"]["name"], m["params"]["arguments"]
        if n == "somar":
            r = {"content": [{"type": "text", "text": str(a["a"] + a["b"])}]}
        else:
            r = {"content": [{"type": "text", "text": "deu ruim"}], "isError": True}
    else:
        print(json.dumps({"jsonrpc": "2.0", "id": i, "error": {"code": -32601, "message": "não sei"}}), flush=True)
        continue
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": r}), flush=True)
"#;

    fn python() -> Option<String> {
        ["python3", "python"]
            .into_iter()
            .find(|p| {
                std::process::Command::new(p)
                    .arg("--version")
                    .output()
                    .is_ok_and(|o| o.status.success())
            })
            .map(str::to_string)
    }

    #[test]
    fn le_o_arquivo() {
        let a = ArquivoMcp::de_toml(
            "[[servidor]]\nnome = \"fs\"\ncomando = \"npx\"\nefeito = \"leitura\"\n\n[[servidor]]\nnome = \"r\"\nurl = \"http://x\"\n",
        )
        .unwrap();
        assert_eq!(a.servidores.len(), 2);
        assert_eq!(a.servidores[0].efeito, Some(Efeito::Leitura));
        assert!(ArquivoMcp::de_toml("[[servidor]]\nnome = \"X\"\ncomando = \"a\"\n").is_err());
        assert!(ArquivoMcp::de_toml("[[servidor]]\nnome = \"x\"\n").is_err());
        assert_eq!(nome_interno("Falhar-Sempre"), "falhar_sempre");
    }

    #[tokio::test]
    async fn stdio_lista_e_chama() {
        let Some(py) = python() else {
            eprintln!("sem python: teste pulado");
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let script = d.path().join("srv.py");
        std::fs::write(&script, SERVIDOR_PY).unwrap();
        let cfg = ConfigServidor {
            nome: "teste".into(),
            comando: Some(py),
            args: vec![script.to_string_lossy().into_owned()],
            efeitos: [("somar".to_string(), Efeito::Leitura)].into(),
            ligado: true,
            ..Default::default()
        };
        let carga = carregar(&ArquivoMcp {
            servidores: vec![cfg],
        })
        .await;
        assert!(carga.falhas.is_empty(), "{:?}", carga.falhas);
        let mut r = Registro::novo();
        for f in carga.ferramentas {
            r.registrar_arc(f).unwrap();
        }
        assert_eq!(
            r.nomes().collect::<Vec<_>>(),
            vec!["mcp.teste.falhar_sempre", "mcp.teste.somar"]
        );
        assert_eq!(r.perfil("mcp.teste.somar").unwrap().efeito, Efeito::Leitura);
        assert_eq!(
            r.perfil("mcp.teste.falhar_sempre").unwrap().efeito,
            Efeito::EscritaExterna
        );
        let s = r
            .chamar(
                "mcp.teste.somar",
                json!({"a": 2, "b": 3}),
                &Contexto::default(),
            )
            .await
            .unwrap();
        assert_eq!(s.partes[0], Parte::texto("5"));
        let e = r
            .chamar("mcp.teste.somar", json!({"a": 2}), &Contexto::default())
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)));
        let e = r
            .chamar("mcp.teste.falhar_sempre", json!({}), &Contexto::default())
            .await
            .unwrap_err();
        assert!(e.to_string().contains("deu ruim"));
    }

    #[tokio::test]
    async fn http_com_sessao_e_sse() {
        use axum::http::HeaderMap;
        use axum::response::IntoResponse;
        use axum::routing::post;
        async fn h(cab: HeaderMap, axum::Json(m): axum::Json<Value>) -> axum::response::Response {
            let met = m["method"].as_str().unwrap_or("");
            if met == "initialize" {
                return (
                    [("mcp-session-id", "s1")],
                    axum::Json(json!({"jsonrpc":"2.0","id":m["id"],"result":{"protocolVersion":"2025-06-18"}})),
                )
                    .into_response();
            }
            assert_eq!(cab.get("mcp-session-id").unwrap(), "s1");
            if m.get("id").is_none() {
                return axum::http::StatusCode::ACCEPTED.into_response();
            }
            let r = match met {
                "tools/list" => json!({"tools":[{"name":"eco","inputSchema":{"type":"object"}}]}),
                _ => json!({"content":[{"type":"text","text": m["params"]["arguments"]["t"]}]}),
            };
            let corpo = format!(
                "event: message\ndata: {}\n\n",
                json!({"jsonrpc":"2.0","id":m["id"],"result":r})
            );
            ([("content-type", "text/event-stream")], corpo).into_response()
        }
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/mcp", l.local_addr().unwrap());
        tokio::spawn(async move {
            axum::serve(l, axum::Router::new().route("/mcp", post(h)))
                .await
                .unwrap()
        });
        let (_c, fs) = ferramentas_do_servidor(&ConfigServidor {
            nome: "web".into(),
            url: Some(url),
            ligado: true,
            ..Default::default()
        })
        .await
        .unwrap();
        assert_eq!(fs[0].perfil().nome, "mcp.web.eco");
        let s = fs[0]
            .executar(json!({"t": "olá"}), &Contexto::default())
            .await
            .unwrap();
        assert_eq!(s.partes[0], Parte::texto("olá"));
    }

    #[tokio::test]
    async fn servidor_que_nao_existe_vira_falha() {
        let c = carregar(&ArquivoMcp {
            servidores: vec![ConfigServidor {
                nome: "x".into(),
                comando: Some("/nao/existe/servidor".into()),
                ligado: true,
                ..Default::default()
            }],
        })
        .await;
        assert_eq!(c.falhas.len(), 1);
        assert!(c.ferramentas.is_empty());
    }

    #[test]
    fn chave_de_idempotencia_vai_no_meta() {
        let p = parametros_chamada("enviar", json!({"a": 1}), Some("k9".into()));
        assert_eq!(p["_meta"][META_CHAVE_IDEMPOTENCIA], "k9");
        assert_eq!(p["arguments"]["a"], 1);
        assert!(parametros_chamada("enviar", json!({}), None)
            .get("_meta")
            .is_none());
    }

    #[test]
    fn idempotent_hint_e_lido() {
        let a: FerramentaAnunciada = serde_json::from_value(json!({
            "name": "x", "annotations": {"idempotentHint": true}
        }))
        .unwrap();
        assert_eq!(a.annotations.unwrap()["idempotentHint"], true);
    }
}
