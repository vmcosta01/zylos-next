//! F56.1: captura das chamadas de rede de uma aba (CDP `Network.*`) durante a gravação, para
//! virarem conectores em [`crate::conector`]. Corpos só de XHR/Fetch; os valores digitados
//! vêm dos passos do [`crate::gravador`] (segredos nunca entram).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tokio::task::JoinHandle;

use crate::cdp::{Aba, Evento, Resultado};
use crate::conector::Troca;
use crate::gravador::Passo;

/// Troca parcialmente montada a partir dos eventos de rede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrocaParcial {
    pub id: String,
    pub troca: Troca,
    pub terminou: bool,
    pub precisa_corpo_pedido: bool,
}

/// Estado interno da captura de rede.
struct EstadoCaptura {
    eventos: Vec<(String, Value)>,
    limite_atingido: bool,
}

/// Captura em andamento das chamadas de rede de uma aba.
pub struct CapturaRede {
    estado: Arc<Mutex<EstadoCaptura>>,
    tarefa: JoinHandle<()>,
}

impl CapturaRede {
    /// Liga `Network.enable` (com `maxPostDataSize: 65536`) e começa a juntar.
    pub async fn comecar(aba: &Aba) -> Resultado<CapturaRede> {
        let mut rx = aba.eventos();
        let sessao_alvo = aba.sessao().to_string();

        let params = serde_json::json!({ "maxPostDataSize": 65536 });
        aba.comando("Network.enable", params).await?;

        let estado = Arc::new(Mutex::new(EstadoCaptura {
            eventos: Vec::new(),
            limite_atingido: false,
        }));
        let estado_clone = Arc::clone(&estado);

        let tarefa = tokio::spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(evento) => {
                        let (sessao, metodo, params): Evento = evento;
                        if sessao.as_deref() == Some(&sessao_alvo) {
                            processar_evento(&estado_clone, &metodo, &params);
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!(perdidos = n, "captura de rede perdeu eventos");
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(CapturaRede { estado, tarefa })
    }

    /// Formulários enviados pela página até aqui (a navegação com POST, que [`Self::parar`]
    /// não devolve).
    pub fn envios(&self) -> Vec<Troca> {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        envios_de(&estado.eventos)
    }

    /// Para a captura, busca os corpos faltantes e devolve as trocas finalizadas.
    pub async fn parar(self, aba: &Aba) -> Vec<Troca> {
        self.tarefa.abort();

        let trocas_parciais = {
            let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            montar_trocas(&estado.eventos)
        };

        let mut resultado = Vec::new();

        for mut tp in trocas_parciais {
            if !tp.terminou {
                continue;
            }
            if tp.troca.tipo_recurso != "XHR" && tp.troca.tipo_recurso != "Fetch" {
                continue;
            }

            // Busca o corpo da resposta
            let params_resp = serde_json::json!({ "requestId": tp.id });
            match aba.comando("Network.getResponseBody", params_resp).await {
                Ok(resp) => {
                    let base64 = resp
                        .get("base64Encoded")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    if !base64 {
                        if let Some(corpo) = resp.get("body").and_then(Value::as_str) {
                            tp.troca.resposta = Some(corpo.to_string());
                        }
                    }
                }
                Err(_) => {
                    // Erros não derrubam, o campo fica None
                }
            }

            // Busca o corpo do pedido se necessário
            if tp.precisa_corpo_pedido {
                let params_req = serde_json::json!({ "requestId": tp.id });
                match aba.comando("Network.getRequestPostData", params_req).await {
                    Ok(resp) => {
                        if let Some(post_data) = resp.get("postData").and_then(Value::as_str) {
                            tp.troca.corpo = Some(post_data.to_string());
                        }
                    }
                    Err(_) => {
                        // Erros não derrubam, o campo fica None
                    }
                }
            }

            resultado.push(tp.troca);
        }

        // Desliga o domínio de rede ignorando erros
        let _ = aba.comando("Network.disable", serde_json::json!({})).await;

        resultado
    }
}

/// Eventos de rede que importam para montar as trocas.
const EVENTOS_REDE: [&str; 4] = [
    "Network.requestWillBeSent",
    "Network.responseReceived",
    "Network.loadingFinished",
    "Network.loadingFailed",
];

/// Teto de eventos guardados (cerca de 4 por troca, para até 500 trocas).
const MAX_EVENTOS: usize = 2000;

/// Guarda o evento bruto; as trocas são montadas no fim, com todos os eventos em ordem.
fn processar_evento(estado: &Arc<Mutex<EstadoCaptura>>, metodo: &str, params: &Value) {
    if !EVENTOS_REDE.contains(&metodo) {
        return;
    }
    let mut guarda = estado.lock().unwrap_or_else(|e| e.into_inner());
    if guarda.eventos.len() >= MAX_EVENTOS {
        if !guarda.limite_atingido {
            tracing::warn!("captura de rede cheia; as chamadas seguintes não viram conector");
            guarda.limite_atingido = true;
        }
        return;
    }
    guarda.eventos.push((metodo.to_string(), params.clone()));
}

/// Um evento por vez: o redirecionamento depois do envio reusa o mesmo id e o encobriria.
fn envios_de(eventos: &[(String, Value)]) -> Vec<Troca> {
    eventos
        .iter()
        .flat_map(|e| montar_trocas(std::slice::from_ref(e)))
        .map(|p| p.troca)
        .filter(|t| t.tipo_recurso == "Document" && t.metodo != "GET")
        .collect()
}

/// Junta eventos já recebidos em trocas, sem navegador.
pub fn montar_trocas(eventos: &[(String, Value)]) -> Vec<TrocaParcial> {
    let mut trocas: Vec<TrocaParcial> = Vec::new();

    for (metodo, params) in eventos {
        match metodo.as_str() {
            "Network.requestWillBeSent" => {
                let id = match params.get("requestId").and_then(Value::as_str) {
                    Some(v) => v.to_string(),
                    None => continue,
                };
                let url = params
                    .get("request")
                    .and_then(|r| r.get("url"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();

                if !(url.starts_with("http://") || url.starts_with("https://")) {
                    continue;
                }

                let req_metodo = params
                    .get("request")
                    .and_then(|r| r.get("method"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();

                let tipo_recurso = params
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();

                let cabecalhos = extrair_cabecalhos(params.get("request"));

                let corpo = params
                    .get("request")
                    .and_then(|r| r.get("postData"))
                    .and_then(Value::as_str)
                    .map(String::from);

                let has_post_data = params
                    .get("request")
                    .and_then(|r| r.get("hasPostData"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false);

                let precisa_corpo_pedido = has_post_data && corpo.is_none();

                let troca = Troca {
                    metodo: req_metodo,
                    url,
                    cabecalhos,
                    corpo,
                    tipo_recurso,
                    status: 0,
                    tipo_conteudo: String::new(),
                    resposta: None,
                };

                let parcial = TrocaParcial {
                    id,
                    troca,
                    terminou: false,
                    precisa_corpo_pedido,
                };

                if let Some(existente) = trocas.iter_mut().find(|t| t.id == parcial.id) {
                    *existente = parcial;
                } else {
                    trocas.push(parcial);
                }
            }
            "Network.responseReceived" => {
                let id = match params.get("requestId").and_then(Value::as_str) {
                    Some(v) => v.to_string(),
                    None => continue,
                };
                let status = params
                    .get("response")
                    .and_then(|r| r.get("status"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as u16;
                let tipo_conteudo = params
                    .get("response")
                    .and_then(|r| r.get("mimeType"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let tipo_recurso = params
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();

                if let Some(t) = trocas.iter_mut().find(|t| t.id == id) {
                    t.troca.status = status;
                    t.troca.tipo_conteudo = tipo_conteudo;
                    if !tipo_recurso.is_empty() {
                        t.troca.tipo_recurso = tipo_recurso;
                    }
                }
            }
            "Network.loadingFinished" => {
                let id = match params.get("requestId").and_then(Value::as_str) {
                    Some(v) => v.to_string(),
                    None => continue,
                };
                if let Some(t) = trocas.iter_mut().find(|t| t.id == id) {
                    t.terminou = true;
                }
            }
            "Network.loadingFailed" => {
                let id = match params.get("requestId").and_then(Value::as_str) {
                    Some(v) => v.to_string(),
                    None => continue,
                };
                trocas.retain(|t| t.id != id);
            }
            _ => {}
        }
    }

    trocas
}

/// Extrai e ordena os cabeçalhos de um objeto de requisição ou resposta.
fn extrair_cabecalhos(objeto: Option<&Value>) -> Vec<(String, String)> {
    let mapa = objeto
        .and_then(|o| o.get("headers"))
        .and_then(Value::as_object);

    let mut ordenado: BTreeMap<String, String> = BTreeMap::new();
    if let Some(mapa) = mapa {
        for (chave, valor) in mapa {
            if let Some(texto) = valor.as_str() {
                ordenado.insert(chave.clone(), texto.to_string());
            }
        }
    }

    ordenado.into_iter().collect()
}

/// Valores que a pessoa digitou (rótulo, valor), na ordem, a partir dos passos gravados.
pub fn digitados_dos_passos(passos: &[Passo]) -> Vec<(String, String)> {
    let mut posicoes: Vec<(String, usize)> = Vec::new();
    let mut valores: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    for passo in passos {
        if let Passo::Digitar {
            seletor,
            rotulo,
            valor,
            segredo,
            ..
        } = passo
        {
            if segredo.is_some() {
                continue;
            }
            if let Some(v) = valor {
                if v.is_empty() {
                    continue;
                }
                let chave = if rotulo.is_empty() {
                    seletor.clone()
                } else {
                    rotulo.clone()
                };

                if !valores.contains_key(&chave) {
                    posicoes.push((chave.clone(), posicoes.len()));
                }
                valores.insert(chave, v.clone());
            }
        }
    }

    posicoes.sort_by_key(|&(_, pos)| pos);

    posicoes
        .into_iter()
        .filter_map(|(chave, _)| valores.remove(&chave).map(|valor| (chave, valor)))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn xhr_post_com_resposta_e_termino() {
        let eventos = vec![
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-1",
                    "type": "XHR",
                    "request": {
                        "method": "POST",
                        "url": "https://exemplo.com/api",
                        "headers": {
                            "Content-Type": "application/json",
                            "Accept": "*/*"
                        },
                        "postData": "{\"chave\":\"valor\"}",
                        "hasPostData": true
                    }
                }),
            ),
            (
                "Network.responseReceived".to_string(),
                json!({
                    "requestId": "req-1",
                    "type": "XHR",
                    "response": {
                        "status": 200,
                        "mimeType": "application/json"
                    }
                }),
            ),
            (
                "Network.loadingFinished".to_string(),
                json!({ "requestId": "req-1" }),
            ),
        ];

        let trocas = montar_trocas(&eventos);
        assert_eq!(trocas.len(), 1);

        let t = &trocas[0];
        assert_eq!(t.id, "req-1");
        assert!(t.terminou);
        assert!(!t.precisa_corpo_pedido);
        assert_eq!(t.troca.metodo, "POST");
        assert_eq!(t.troca.url, "https://exemplo.com/api");
        assert_eq!(t.troca.tipo_recurso, "XHR");
        assert_eq!(t.troca.corpo.as_deref(), Some("{\"chave\":\"valor\"}"));
        assert_eq!(t.troca.status, 200);
        assert_eq!(t.troca.tipo_conteudo, "application/json");
        assert_eq!(
            t.troca.cabecalhos,
            vec![
                ("Accept".to_string(), "*/*".to_string()),
                ("Content-Type".to_string(), "application/json".to_string()),
            ]
        );
    }

    #[test]
    fn pedido_com_falha_desaparece() {
        let eventos = vec![
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-2",
                    "type": "Fetch",
                    "request": {
                        "method": "GET",
                        "url": "https://exemplo.com/falhou",
                        "headers": {}
                    }
                }),
            ),
            (
                "Network.loadingFailed".to_string(),
                json!({ "requestId": "req-2" }),
            ),
        ];

        let trocas = montar_trocas(&eventos);
        assert!(trocas.is_empty());
    }

    #[test]
    fn redirecionamento_usa_ultima_url() {
        let eventos = vec![
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-3",
                    "type": "Document",
                    "request": {
                        "method": "GET",
                        "url": "https://exemplo.com/antigo",
                        "headers": {}
                    }
                }),
            ),
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-3",
                    "type": "Document",
                    "request": {
                        "method": "GET",
                        "url": "https://exemplo.com/novo",
                        "headers": {}
                    }
                }),
            ),
        ];

        let trocas = montar_trocas(&eventos);
        assert_eq!(trocas.len(), 1);
        assert_eq!(trocas[0].troca.url, "https://exemplo.com/novo");
    }

    #[test]
    fn has_post_data_sem_post_data() {
        let eventos = vec![(
            "Network.requestWillBeSent".to_string(),
            json!({
                "requestId": "req-4",
                "type": "XHR",
                "request": {
                    "method": "POST",
                    "url": "https://exemplo.com/dados",
                    "headers": {},
                    "hasPostData": true
                }
            }),
        )];

        let trocas = montar_trocas(&eventos);
        assert_eq!(trocas.len(), 1);
        assert!(trocas[0].precisa_corpo_pedido);
        assert!(trocas[0].troca.corpo.is_none());
    }

    #[test]
    fn urls_data_sao_ignoradas() {
        let eventos = vec![
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-5",
                    "type": "Image",
                    "request": {
                        "method": "GET",
                        "url": "data:image/png;base64,abc",
                        "headers": {}
                    }
                }),
            ),
            (
                "Network.requestWillBeSent".to_string(),
                json!({
                    "requestId": "req-6",
                    "type": "Other",
                    "request": {
                        "method": "GET",
                        "url": "blob:https://exemplo.com/uuid",
                        "headers": {}
                    }
                }),
            ),
        ];

        let trocas = montar_trocas(&eventos);
        assert!(trocas.is_empty());
    }

    #[test]
    fn digitados_filtra_segredos_e_repeticoes() {
        let passos = vec![
            Passo::Digitar {
                seletor: "#usuario".to_string(),
                rotulo: String::new(),
                valor: Some("joao".to_string()),
                segredo: None,
                alternativos: Vec::new(),
                ate: None,
            },
            Passo::Digitar {
                seletor: "#senha".to_string(),
                rotulo: "Senha".to_string(),
                valor: Some("segredo123".to_string()),
                segredo: Some("*".to_string()),
                alternativos: Vec::new(),
                ate: None,
            },
            Passo::Digitar {
                seletor: "#email".to_string(),
                rotulo: String::new(),
                valor: Some("primeiro@teste.com".to_string()),
                segredo: None,
                alternativos: Vec::new(),
                ate: None,
            },
            Passo::Digitar {
                seletor: "#email".to_string(),
                rotulo: String::new(),
                valor: Some("ultimo@teste.com".to_string()),
                segredo: None,
                alternativos: Vec::new(),
                ate: None,
            },
            Passo::Clicar {
                seletor: "#botao".to_string(),
                rotulo: "Enviar".to_string(),
                alternativos: Vec::new(),
                ate: None,
            },
        ];

        let resultado = digitados_dos_passos(&passos);

        // Segredo foi ignorado, rótulo vazio usou seletor, repetição ficou com último valor
        assert_eq!(
            resultado,
            vec![
                ("#usuario".to_string(), "joao".to_string()),
                ("#email".to_string(), "ultimo@teste.com".to_string()),
            ]
        );
    }
}
