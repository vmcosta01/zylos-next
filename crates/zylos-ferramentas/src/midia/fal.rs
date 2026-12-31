//! O serviço fal.ai: preço, fila de criação e resultado.

use super::livro::Preco;
use crate::http::{enviar, Corpo, OpcoesHttp, Pedido, RegraSegredo, Segredos};
use crate::ErroFerramenta;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

pub const CHAVE: &str = "FAL_KEY";

#[derive(Clone)]
pub struct Fal {
    pub api: String,
    pub fila: String,
    pub rede: OpcoesHttp,
}

impl Default for Fal {
    fn default() -> Self {
        let rede = OpcoesHttp::default();
        Self {
            api: "https://api.fal.ai".to_string(),
            fila: "https://queue.fal.run".to_string(),
            // O JSON do preço e do resultado não pode vir cortado.
            rede: OpcoesHttp {
                max_caracteres: rede.max_bytes,
                ..rede
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NaFila {
    pub request_id: String,
    pub status_url: String,
    pub response_url: String,
    pub cancel_url: String,
}

struct RegraFal {
    api: url::Url,
    fila: url::Url,
}

impl RegraSegredo for RegraFal {
    fn pode(&self, nome: &str, url: &url::Url) -> Result<(), String> {
        if nome != CHAVE {
            return Ok(());
        }
        if url.origin() == self.api.origin() || url.origin() == self.fila.origin() {
            Ok(())
        } else {
            Err(format!(
                "a chave {CHAVE} só pode ir para a origem do serviço, não para {}",
                url.host_str().unwrap_or("?")
            ))
        }
    }

    fn host_permitido(&self, url: &url::Url) -> Result<(), String> {
        if url.origin() == self.api.origin() || url.origin() == self.fila.origin() {
            Ok(())
        } else {
            Err(format!(
                "endereço fora do serviço: {}",
                url.host_str().unwrap_or("?")
            ))
        }
    }
}

fn regra(fal: &Fal) -> Result<RegraFal, ErroFerramenta> {
    let api = url::Url::parse(&fal.api)
        .map_err(|_| ErroFerramenta::ArgumentosInvalidos("endereço da API inválido".to_string()))?;
    let fila = url::Url::parse(&fal.fila).map_err(|_| {
        ErroFerramenta::ArgumentosInvalidos("endereço da fila inválido".to_string())
    })?;
    Ok(RegraFal { api, fila })
}

fn cabecalho_chave() -> (String, String) {
    (
        "Authorization".to_string(),
        format!("Key {{{{cofre:{CHAVE}}}}}"),
    )
}

fn numero(texto: &str) -> Option<f64> {
    let valor: f64 = texto.trim().parse().ok()?;
    if valor.is_finite() && valor >= 0.0 {
        Some(valor)
    } else {
        None
    }
}

impl Fal {
    pub async fn preco(
        &self,
        modelo: &str,
        entrada: &Value,
        s: &Segredos,
    ) -> Result<Preco, ErroFerramenta> {
        if !modelo_valido(modelo) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "modelo inválido: {modelo}"
            )));
        }
        let pedido = Pedido {
            metodo: reqwest::Method::POST,
            url: format!(
                "{}/v1/models/pricing/estimate",
                self.api.trim_end_matches('/')
            ),
            cabecalhos: vec![cabecalho_chave()],
            consulta: Vec::new(),
            corpo: Some(Corpo::Json(json!({
                "items": [{
                    "endpoint_id": modelo,
                    "input": entrada,
                }]
            }))),
        };
        let resposta = enviar(&pedido, &self.rede, s, &regra(self)?).await?;
        if resposta.status == 401 || resposta.status == 403 {
            return Err(ErroFerramenta::Negada(format!(
                "a chave {CHAVE} foi recusada pelo serviço (status {})",
                resposta.status
            )));
        }
        if resposta.status == 404 || resposta.status == 422 {
            return Ok(Preco::Desconhecido);
        }
        if resposta.status != 200 {
            return Err(ErroFerramenta::passageiro(format!(
                "falha ao cotar {modelo}: status {}",
                resposta.status
            )));
        }
        Ok(preco_da_resposta(&resposta.corpo))
    }

    pub async fn pedir(
        &self,
        modelo: &str,
        entrada: &Value,
        s: &Segredos,
    ) -> Result<Result<NaFila, String>, ErroFerramenta> {
        if !modelo_valido(modelo) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "modelo inválido: {modelo}"
            )));
        }
        let pedido = Pedido {
            metodo: reqwest::Method::POST,
            url: format!("{}/{}", self.fila.trim_end_matches('/'), modelo),
            cabecalhos: vec![
                cabecalho_chave(),
                ("X-Fal-No-Retry".to_string(), "1".to_string()),
            ],
            consulta: Vec::new(),
            corpo: Some(Corpo::Json(entrada.clone())),
        };
        let resposta = enviar(&pedido, &self.rede, s, &regra(self)?).await?;
        if resposta.status >= 400 && resposta.status < 500 {
            return Ok(Err(format!(
                "o serviço recusou o pedido (status {}): {}",
                resposta.status,
                resposta.corpo.chars().take(500).collect::<String>()
            )));
        }
        if !(200..300).contains(&resposta.status) {
            // Pode ter chegado: repetir sozinho cobraria duas vezes.
            return Err(ErroFerramenta::falhou(format!(
                "o serviço respondeu com o código {} ao pedir {modelo}; o pedido pode ter sido aceito e cobrado",
                resposta.status
            )));
        }
        let valor: Value = serde_json::from_str(&resposta.corpo).unwrap_or(Value::Null);
        let campo = |nome: &str| {
            valor
                .get(nome)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| {
                    ErroFerramenta::falhou(format!(
                    "a resposta do serviço veio sem {nome}; o pedido pode ter sido aceito e cobrado"
                ))
                })
        };
        Ok(Ok(NaFila {
            request_id: campo("request_id")?,
            status_url: campo("status_url")?,
            response_url: campo("response_url")?,
            cancel_url: campo("cancel_url")?,
        }))
    }

    pub async fn esperar(
        &self,
        p: &NaFila,
        s: &Segredos,
        cancelar: &CancellationToken,
        avisar: &(dyn Fn(String) + Send + Sync),
    ) -> Result<Value, ErroFerramenta> {
        let mut espera = 1;
        let mut falhas = 0;
        loop {
            match self.estado(p, s).await {
                Ok(true) => return self.resultado(p, s).await,
                Ok(false) => falhas = 0,
                Err(motivo) => {
                    falhas += 1;
                    if falhas == 5 {
                        return Err(ErroFerramenta::falhou(format!(
                            "não consegui acompanhar o pedido {} ({motivo}); ele já pode ter sido cobrado",
                            p.request_id
                        )));
                    }
                    avisar(format!("{motivo}; vou consultar de novo"));
                }
            }
            tokio::select! {
                () = cancelar.cancelled() => {
                    // O serviço pode já ter terminado: não cancelar lá não muda a resposta aqui.
                    let _ = self.cancelar(p, s).await;
                    return Err(ErroFerramenta::Cancelada);
                }
                () = tokio::time::sleep(std::time::Duration::from_secs(espera)) => {}
            }
            espera = (espera * 2).min(5);
        }
    }

    /// O pedido já terminou? `Err` = não deu para saber agora.
    async fn estado(&self, p: &NaFila, s: &Segredos) -> Result<bool, String> {
        let pedido = Pedido {
            metodo: reqwest::Method::GET,
            url: p.status_url.clone(),
            cabecalhos: vec![cabecalho_chave()],
            consulta: Vec::new(),
            corpo: None,
        };
        let regra = regra(self).map_err(|e| e.to_string())?;
        let r = enviar(&pedido, &self.rede, s, &regra)
            .await
            .map_err(|e| e.to_string())?;
        // O serviço responde 202 enquanto o pedido está na fila.
        if !(200..300).contains(&r.status) {
            return Err(format!("o serviço respondeu com o código {}", r.status));
        }
        let v: Value = serde_json::from_str(&r.corpo).unwrap_or(Value::Null);
        match v.get("status").and_then(Value::as_str) {
            Some("COMPLETED") => Ok(true),
            Some("IN_QUEUE" | "IN_PROGRESS") => Ok(false),
            _ => Err("o serviço deu uma resposta que não entendi".to_string()),
        }
    }

    async fn cancelar(&self, p: &NaFila, s: &Segredos) -> Result<(), ErroFerramenta> {
        let pedido = Pedido {
            metodo: reqwest::Method::PUT,
            url: p.cancel_url.clone(),
            cabecalhos: vec![cabecalho_chave()],
            consulta: Vec::new(),
            corpo: None,
        };
        enviar(&pedido, &self.rede, s, &regra(self)?).await?;
        Ok(())
    }

    async fn resultado(&self, p: &NaFila, s: &Segredos) -> Result<Value, ErroFerramenta> {
        let pedido = Pedido {
            metodo: reqwest::Method::GET,
            url: p.response_url.clone(),
            cabecalhos: vec![cabecalho_chave()],
            consulta: Vec::new(),
            corpo: None,
        };
        let resposta = enviar(&pedido, &self.rede, s, &regra(self)?).await?;
        if resposta.status >= 400 {
            return Err(ErroFerramenta::falhou(format!(
                "o serviço não conseguiu criar o pedido {} (status {}): {}",
                p.request_id,
                resposta.status,
                resposta.corpo.chars().take(500).collect::<String>()
            )));
        }
        serde_json::from_str(&resposta.corpo).map_err(|_| {
            ErroFerramenta::passageiro(format!(
                "resultado do pedido {} sem JSON válido",
                p.request_id
            ))
        })
    }
}

fn preco_da_resposta(corpo: &str) -> Preco {
    let Ok(valor) = serde_json::from_str::<Value>(corpo) else {
        return Preco::Desconhecido;
    };
    if valor.get("currency").and_then(Value::as_str) != Some("USD") {
        return Preco::Desconhecido;
    }
    if valor.get("status").and_then(Value::as_str) != Some("complete") {
        return Preco::Desconhecido;
    }
    let Some(item) = valor
        .get("items")
        .and_then(Value::as_array)
        .and_then(|v| v.first())
    else {
        return Preco::Desconhecido;
    };
    if item.get("status").and_then(Value::as_str) != Some("complete") {
        return Preco::Desconhecido;
    }
    if !item.get("error").is_none_or(Value::is_null) {
        return Preco::Desconhecido;
    }
    let Some(per) = item.get("per_request") else {
        return Preco::Desconhecido;
    };
    let Some(conf) = per.get("confidence").and_then(Value::as_str) else {
        return Preco::Desconhecido;
    };
    let Some(custo) = per
        .get("cost_subtotal")
        .and_then(Value::as_str)
        .and_then(numero)
    else {
        return Preco::Desconhecido;
    };
    match conf {
        "exact" => Preco::Exato(custo),
        "approximate" => {
            let maximo = per.get("maximum").and_then(Value::as_str).and_then(numero);
            Preco::Aproximado {
                previsto: custo,
                maximo,
            }
        }
        _ => Preco::Desconhecido,
    }
}

pub fn arquivos(resultado: &Value) -> Vec<String> {
    let mut vistos: Vec<String> = Vec::new();
    fn andar(valor: &Value, vistos: &mut Vec<String>) {
        match valor {
            Value::Object(mapa) => {
                for (chave, filho) in mapa {
                    if chave == "url" {
                        if let Value::String(texto) = filho {
                            if !vistos.contains(texto) {
                                vistos.push(texto.clone());
                            }
                        }
                    }
                    andar(filho, vistos);
                }
            }
            Value::Array(itens) => {
                for filho in itens {
                    andar(filho, vistos);
                }
            }
            _ => {}
        }
    }
    andar(resultado, &mut vistos);
    vistos
}

pub fn modelo_valido(modelo: &str) -> bool {
    let partes: Vec<&str> = modelo.split('/').collect();
    if !(2..=6).contains(&partes.len()) {
        return false;
    }
    partes.iter().all(|parte| {
        !parte.is_empty()
            && *parte != "."
            && *parte != ".."
            && parte
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    })
}
