//! Cliente A2A (27.18): descobre o agente pelo cartão e fala JSON-RPC, com SSE no fluxo.

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::{
    metodos, Artefato, Cartao, ErroRpc, ItemFluxo, PedidoEnvio, PedidoTarefa, RespostaEnvio,
    Tarefa, CAMINHO_CARTAO, VERSAO,
};

#[derive(Debug, thiserror::Error)]
pub enum ErroCliente {
    #[error("rede: {0}")]
    Rede(String),
    #[error("{0}")]
    Rpc(ErroRpc),
    #[error("resposta fora do protocolo A2A: {0}")]
    Protocolo(String),
}

impl From<reqwest::Error> for ErroCliente {
    fn from(e: reqwest::Error) -> Self {
        ErroCliente::Rede(e.to_string())
    }
}

pub struct ClienteA2a {
    http: reqwest::Client,
    pub cartao: Cartao,
    url: String,
    token: Option<String>,
    /// Limite de cada pedido comum; o fluxo SSE só tem o limite de conexão.
    tempo: Duration,
    /// Rastro do fio desta sessão (F59.11), com `ZYLOS_RASTRO_FIO` ligado.
    rastro: Option<Arc<zylos_acp::rastro::Rastro>>,
}

/// Tamanho máximo de um evento SSE (o agente remoto não pode encher a memória).
pub const MAX_EVENTO_SSE: usize = 4 * 1024 * 1024;

fn host_de_loopback(u: &reqwest::Url) -> bool {
    let Some(h) = u.host_str() else { return false };
    let h = h.trim_start_matches('[').trim_end_matches(']');
    h.eq_ignore_ascii_case("localhost")
        || h.parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// O token só viaja por https, ou por http dentro da própria máquina.
fn conferir_transporte(u: &reqwest::Url, com_token: bool) -> Result<(), ErroCliente> {
    if com_token && u.scheme() != "https" && !host_de_loopback(u) {
        return Err(ErroCliente::Protocolo(format!(
            "{u}: o token só vai por https (ou http em localhost)"
        )));
    }
    Ok(())
}

/// O endereço do cartão a partir do que a pessoa deu (base do agente ou o próprio cartão).
pub fn url_do_cartao(base: &str) -> String {
    let b = base.trim().trim_end_matches('/');
    if b.ends_with(".json") {
        b.to_string()
    } else {
        format!("{b}{CAMINHO_CARTAO}")
    }
}

fn http(tempo: Duration) -> Result<reqwest::Client, ErroCliente> {
    // Sem seguir redirecionamentos: o token não pode ir parar em outro endereço.
    // Só o tempo de conexão vale para tudo; o limite total fica em cada pedido comum,
    // para um fluxo SSE longo não ser cortado no meio.
    reqwest::Client::builder()
        .connect_timeout(tempo)
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(crate::enderecos::ResolvedorSeguro))
        .build()
        .map_err(ErroCliente::from)
}

impl ClienteA2a {
    /// Lê o cartão e escolhe a interface JSON-RPC. `tempo` vale para cada pedido (o fluxo
    /// SSE não tem limite total aqui: quem chama controla). A interface precisa ficar na
    /// mesma origem do cartão, para o token não ir para outro endereço.
    pub async fn descobrir(
        base: &str,
        token: Option<String>,
        tempo: Duration,
    ) -> Result<Self, ErroCliente> {
        let url_cartao = url_do_cartao(base);
        let origem = reqwest::Url::parse(&url_cartao)
            .map_err(|e| ErroCliente::Protocolo(format!("URL do cartão: {e}")))?;
        if !matches!(origem.scheme(), "http" | "https") {
            return Err(ErroCliente::Protocolo(
                "o cartão precisa de http ou https".into(),
            ));
        }
        conferir_transporte(&origem, token.is_some())?;
        if crate::enderecos::ip_literal_proibido(&origem) {
            return Err(ErroCliente::Protocolo(format!(
                "{url_cartao}: endereço link-local ou de metadados"
            )));
        }
        let cliente = http(tempo)?;
        let mut r = cliente
            .get(origem.clone())
            .timeout(tempo)
            .header("A2A-Version", VERSAO);
        if let Some(t) = &token {
            r = r.bearer_auth(t);
        }
        let r = r.send().await?;
        if !r.status().is_success() {
            return Err(ErroCliente::Rede(format!(
                "o cartão em {url_cartao} respondeu HTTP {}",
                r.status()
            )));
        }
        let cartao: Cartao = r
            .json()
            .await
            .map_err(|e| ErroCliente::Protocolo(format!("cartão inválido: {e}")))?;
        let url = cartao
            .url_jsonrpc()
            .ok_or_else(|| {
                ErroCliente::Protocolo(
                    "o cartão não tem interface JSONRPC (o zylos só fala JSON-RPC)".into(),
                )
            })?
            .to_string();
        let url = origem
            .join(&url)
            .map_err(|e| ErroCliente::Protocolo(format!("URL da interface: {e}")))?;
        if url.origin() != origem.origin() {
            return Err(ErroCliente::Protocolo(format!(
                "o cartão aponta a interface para outra origem ({}); recusado",
                url.origin().ascii_serialization()
            )));
        }
        let rastro = zylos_acp::rastro::Rastro::do_ambiente("a2a", &cartao.name);
        Ok(ClienteA2a {
            rastro,
            http: cliente,
            cartao,
            url: url.to_string(),
            token,
            tempo,
        })
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    // Grava o recibo de saída antes do envio; bloqueia se não puder registrar.
    fn recibo_egresso(url: &str, corpo: &[u8]) -> Result<(), ErroCliente> {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let destino = Destino::de_url(TipoDestino::ProvedorIa, url);
        let consentimento = Consentimento::Configuracao {
            chave: "provedor:a2a".into(),
        };
        recibo::registrar(&destino, corpo, consentimento)
            .map_err(|b| ErroCliente::Rede(format!("saída bloqueada antes do envio: {b:?}")))?;
        Ok(())
    }

    fn post(&self, metodo: &str, params: Value) -> Result<reqwest::RequestBuilder, ErroCliente> {
        let corpo_json = json!({"jsonrpc": "2.0", "id": 1, "method": metodo, "params": params});
        let bytes = serde_json::to_vec(&corpo_json)
            .map_err(|e| ErroCliente::Protocolo(format!("falha ao serializar JSON: {e}")))?;
        Self::recibo_egresso(&self.url, &bytes)?;
        if let Some(r) = &self.rastro {
            r.saiu(&String::from_utf8_lossy(&bytes));
        }
        let mut r = self
            .http
            .post(&self.url)
            .header("A2A-Version", VERSAO)
            .header("content-type", "application/json")
            .body(bytes);
        if let Some(t) = &self.token {
            r = r.bearer_auth(t);
        }
        Ok(r)
    }

    async fn chamar<T: DeserializeOwned>(
        &self,
        metodo: &str,
        params: Value,
    ) -> Result<T, ErroCliente> {
        let r = self
            .post(metodo, params)?
            .timeout(self.tempo)
            .send()
            .await?;
        let status = r.status();
        let corpo = r.text().await?;
        if let Some(r) = &self.rastro {
            r.chegou(&corpo);
        }
        let v: Value = serde_json::from_str(&corpo).map_err(|e| {
            ErroCliente::Protocolo(format!("{metodo}: HTTP {status} sem JSON ({e})"))
        })?;
        resultado(v)
    }

    pub async fn enviar(&self, pedido: &PedidoEnvio) -> Result<RespostaEnvio, ErroCliente> {
        self.chamar(metodos::ENVIAR, json!(pedido)).await
    }

    pub async fn obter(&self, id: &str) -> Result<Tarefa, ErroCliente> {
        self.chamar(
            metodos::OBTER,
            json!(PedidoTarefa {
                id: id.into(),
                ..Default::default()
            }),
        )
        .await
    }

    pub async fn cancelar(&self, id: &str) -> Result<Tarefa, ErroCliente> {
        self.chamar(
            metodos::CANCELAR,
            json!(PedidoTarefa {
                id: id.into(),
                ..Default::default()
            }),
        )
        .await
    }

    /// `SendStreamingMessage`: chama `aviso` a cada item e devolve o estado final montado
    /// (tarefa com status e artefatos atualizados, ou a mensagem direta).
    pub async fn enviar_fluxo(
        &self,
        pedido: &PedidoEnvio,
        mut aviso: impl FnMut(&ItemFluxo),
    ) -> Result<RespostaEnvio, ErroCliente> {
        let r = self
            .post(metodos::ENVIAR_FLUXO, json!(pedido))?
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .send()
            .await?;
        let tipo = r
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        if !tipo.starts_with("text/event-stream") {
            // Erro JSON-RPC antes de abrir o fluxo.
            let corpo = r.text().await?;
            if let Some(r) = &self.rastro {
                r.chegou(&corpo);
            }
            let v: Value = serde_json::from_str(&corpo)
                .map_err(|e| ErroCliente::Protocolo(format!("fluxo sem SSE ({e})")))?;
            return resultado::<RespostaEnvio>(v);
        }
        // No fluxo, o rastro guarda cada item já lido (o JSON do item, sem o envelope SSE).
        let rastro = self.rastro.clone();
        ler_sse(r.bytes_stream(), move |item: &ItemFluxo| {
            if let Some(r) = &rastro {
                if let Ok(linha) = serde_json::to_string(item) {
                    r.chegou(&linha);
                }
            }
            aviso(item)
        })
        .await
    }
}

fn resultado<T: DeserializeOwned>(v: Value) -> Result<T, ErroCliente> {
    if let Some(e) = v.get("error") {
        let e: ErroRpc = serde_json::from_value(e.clone())
            .map_err(|x| ErroCliente::Protocolo(format!("erro mal formado: {x}")))?;
        return Err(ErroCliente::Rpc(e));
    }
    serde_json::from_value(v.get("result").cloned().unwrap_or(Value::Null))
        .map_err(|e| ErroCliente::Protocolo(e.to_string()))
}

/// Aplica um item do fluxo na tarefa montada até aqui.
pub fn aplicar(tarefa: &mut Option<Tarefa>, item: &ItemFluxo) {
    match item {
        ItemFluxo::Task(t) => *tarefa = Some(t.clone()),
        ItemFluxo::StatusUpdate(s) => {
            let t = tarefa.get_or_insert_with(|| Tarefa {
                id: s.task_id.clone(),
                context_id: Some(s.context_id.clone()),
                ..Default::default()
            });
            t.status = s.status.clone();
        }
        ItemFluxo::ArtifactUpdate(a) => {
            let t = tarefa.get_or_insert_with(|| Tarefa {
                id: a.task_id.clone(),
                context_id: Some(a.context_id.clone()),
                ..Default::default()
            });
            let novo = &a.artifact;
            match t
                .artifacts
                .iter_mut()
                .find(|x| !novo.artifact_id.is_empty() && x.artifact_id == novo.artifact_id)
            {
                Some(x) if a.append => x.parts.extend(novo.parts.iter().cloned()),
                Some(x) => *x = novo.clone(),
                None => t.artifacts.push(Artefato { ..novo.clone() }),
            }
        }
        ItemFluxo::Message(_) => {}
    }
}

/// Lê um corpo SSE de respostas JSON-RPC (cada evento: `data: {...}` e linha vazia).
pub async fn ler_sse<S, B, E>(
    mut corpo: S,
    mut aviso: impl FnMut(&ItemFluxo),
) -> Result<RespostaEnvio, ErroCliente>
where
    S: futures_util::Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
{
    let mut buf = String::new();
    let mut dados = String::new();
    let mut tarefa: Option<Tarefa> = None;
    while let Some(pedaco) = corpo.next().await {
        let pedaco = pedaco.map_err(|e| ErroCliente::Rede(e.to_string()))?;
        buf.push_str(&String::from_utf8_lossy(pedaco.as_ref()));
        if buf.len() + dados.len() > MAX_EVENTO_SSE {
            return Err(ErroCliente::Protocolo(format!(
                "evento SSE maior que {MAX_EVENTO_SSE} bytes"
            )));
        }
        while let Some(fim) = buf.find('\n') {
            let linha = buf[..fim].trim_end_matches('\r').to_string();
            buf.drain(..=fim);
            if let Some(d) = linha.strip_prefix("data:") {
                if !dados.is_empty() {
                    dados.push('\n');
                }
                dados.push_str(d.strip_prefix(' ').unwrap_or(d));
                continue;
            }
            if !linha.is_empty() || dados.is_empty() {
                continue; // comentário, `event:`, `id:` ou linha vazia sem dados
            }
            let v: Value = serde_json::from_str(&std::mem::take(&mut dados))
                .map_err(|e| ErroCliente::Protocolo(format!("evento SSE sem JSON: {e}")))?;
            let item: ItemFluxo = resultado(v)?;
            aviso(&item);
            if let ItemFluxo::Message(m) = &item {
                if tarefa.is_none() {
                    return Ok(RespostaEnvio::Message(m.clone()));
                }
            }
            aplicar(&mut tarefa, &item);
            if item.fecha() {
                break;
            }
        }
        if tarefa
            .as_ref()
            .is_some_and(|t| t.status.state.terminal() || t.status.state.interrompida())
        {
            break;
        }
    }
    tarefa
        .map(RespostaEnvio::Task)
        .ok_or_else(|| ErroCliente::Protocolo("o fluxo fechou sem tarefa".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EstadoTarefa;

    #[tokio::test]
    async fn nao_alcanca_metadados_de_nuvem() {
        let r = ClienteA2a::descobrir("http://169.254.169.254", None, Duration::from_secs(1)).await;
        let e = r.err().expect("devia recusar").to_string();
        assert!(e.contains("link-local"), "{e}");
    }

    #[test]
    fn token_so_vai_por_https_ou_localhost() {
        let u = |s: &str| reqwest::Url::parse(s).unwrap();
        assert!(conferir_transporte(&u("http://exemplo.dev/a"), true).is_err());
        assert!(conferir_transporte(&u("http://exemplo.dev/a"), false).is_ok());
        assert!(conferir_transporte(&u("https://exemplo.dev/a"), true).is_ok());
        assert!(conferir_transporte(&u("http://127.0.0.1:9/a"), true).is_ok());
        assert!(conferir_transporte(&u("http://[::1]:9/a"), true).is_ok());
        assert!(conferir_transporte(&u("http://localhost/a"), true).is_ok());
    }

    /// Rastro do fio (F59.11) no cliente A2A: o pedido que saiu e a resposta que chegou.
    #[tokio::test]
    async fn rastro_do_fio_grava_pedido_e_resposta() {
        use axum::{
            routing::{get, post},
            Json, Router,
        };
        let app = Router::new()
            .route(
                CAMINHO_CARTAO,
                get(|| async {
                    Json(json!({
                        "name": "rastreado", "description": "x", "version": "1",
                        "supportedInterfaces": [{"url": "/rpc",
                            "protocolBinding": "JSONRPC", "protocolVersion": "1.0"}],
                        "capabilities": {}, "defaultInputModes": [], "defaultOutputModes": [],
                        "skills": []
                    }))
                }),
            )
            .route(
                "/rpc",
                post(|Json(m): Json<Value>| async move {
                    Json(json!({"jsonrpc": "2.0", "id": m["id"],
                        "error": {"code": -32001, "message": "tarefa sumiu"}}))
                }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let pasta = std::env::temp_dir().join(format!("zylos-a2a-rastro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        zylos_acp::rastro::usar_pasta(Some(pasta.clone()));
        let c = ClienteA2a::descobrir(&format!("http://{end}"), None, Duration::from_secs(5)).await;
        zylos_acp::rastro::usar_pasta(None);
        let e = c.unwrap().obter("t1").await.unwrap_err();
        assert!(e.to_string().contains("tarefa sumiu"), "{e}");
        let rastro: String = std::fs::read_dir(&pasta)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("a2a-rastreado-")
            })
            .map(|e| std::fs::read_to_string(e.path()).unwrap())
            .collect();
        let _ = std::fs::remove_dir_all(&pasta);
        assert!(
            rastro.contains(r#""dir":"saiu""#) && rastro.contains(metodos::OBTER),
            "{rastro}"
        );
        assert!(
            rastro.contains(r#""dir":"chegou""#) && rastro.contains("tarefa sumiu"),
            "{rastro}"
        );
    }

    #[tokio::test]
    async fn interface_em_outra_origem_e_recusada() {
        use axum::{routing::get, Json, Router};
        let app = Router::new().route(
            CAMINHO_CARTAO,
            get(|| async {
                Json(json!({
                    "name": "x", "description": "x", "version": "1",
                    "supportedInterfaces": [{"url": "http://outro.exemplo:9/rpc",
                        "protocolBinding": "JSONRPC", "protocolVersion": "1.0"}],
                    "capabilities": {}, "defaultInputModes": [], "defaultOutputModes": [],
                    "skills": []
                }))
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let e = ClienteA2a::descobrir(
            &format!("http://{end}"),
            Some("segredo".into()),
            Duration::from_secs(5),
        )
        .await
        .err()
        .expect("devia recusar");
        assert!(e.to_string().contains("outra origem"), "{e}");
    }

    #[tokio::test]
    async fn evento_sse_grande_demais_e_recusado() {
        let enorme = format!("data: {}", "x".repeat(MAX_EVENTO_SSE + 10));
        let corpo = futures_util::stream::iter(vec![Ok::<_, std::io::Error>(enorme.into_bytes())]);
        let e = ler_sse(corpo, |_| {}).await.unwrap_err();
        assert!(e.to_string().contains("maior que"), "{e}");
    }

    #[tokio::test]
    async fn le_fluxo_sse_em_pedacos_quebrados() {
        let corpo = concat!(
            ": comentário\n\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"task\":{\"id\":\"t\",\"contextId\":\"c\",\"status\":{\"state\":\"TASK_STATE_WORKING\"}}}}\n\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"artifactUpdate\":{\"taskId\":\"t\",\"contextId\":\"c\",\"artifact\":{\"artifactId\":\"a\",\"parts\":[{\"text\":\"Olá, \"}]}}}}\r\n\r\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"artifactUpdate\":{\"taskId\":\"t\",\"contextId\":\"c\",\"append\":true,\"artifact\":{\"artifactId\":\"a\",\"parts\":[{\"text\":\"mundo\"}]}}}}\n\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"statusUpdate\":{\"taskId\":\"t\",\"contextId\":\"c\",\"status\":{\"state\":\"TASK_STATE_COMPLETED\"}}}}\n\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"statusUpdate\":{\"taskId\":\"t\",\"contextId\":\"c\",\"status\":{\"state\":\"TASK_STATE_FAILED\"}}}}\n\n",
        );
        // Pedaços de 7 bytes, cortando no meio de caracteres UTF-8 não pode acontecer aqui
        // (o texto é ASCII fora do comentário), mas corta no meio das linhas.
        let pedacos: Vec<Result<Vec<u8>, String>> =
            corpo.as_bytes().chunks(7).map(|c| Ok(c.to_vec())).collect();
        let mut n = 0;
        let r = ler_sse(futures_util::stream::iter(pedacos), |_| n += 1)
            .await
            .unwrap();
        let RespostaEnvio::Task(t) = r else { panic!() };
        assert_eq!(n, 4, "parou no estado terminal");
        assert_eq!(t.status.state, EstadoTarefa::Concluida);
        assert_eq!(t.texto(), "Olá, \nmundo");
    }

    #[tokio::test]
    async fn erro_no_fluxo_vira_erro_rpc() {
        let corpo = "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32001,\"message\":\"não achei\"}}\n\n";
        let r = ler_sse(
            futures_util::stream::iter(vec![Ok::<_, String>(corpo.as_bytes().to_vec())]),
            |_| {},
        )
        .await;
        assert!(matches!(r, Err(ErroCliente::Rpc(e)) if e.code == -32001));
    }

    #[test]
    fn endereco_do_cartao() {
        assert_eq!(
            url_do_cartao("https://x.dev/a2a/bot/"),
            "https://x.dev/a2a/bot/.well-known/agent-card.json"
        );
        assert_eq!(
            url_do_cartao("https://x.dev/c.json"),
            "https://x.dev/c.json"
        );
    }
}
