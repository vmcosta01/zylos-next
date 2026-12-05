//! Rastro de uma execução em spans (fase F5 de `docs/PLANO.md`).
//!
//! Os spans saem dos próprios passos da [`Execucao`]: um span raiz para a execução e um filho
//! por passo (volta do modelo, chamada de ferramenta, aprovação, compactação), com os atributos
//! das convenções GenAI do OpenTelemetry (`gen_ai.system`, `gen_ai.request.model`,
//! `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.tool.name`) e
//! `zylos.custo_usd`. Como tudo vem da execução gravada, o rastro existe para qualquer execução,
//! também as restauradas do banco, e a soma dos custos dos spans é o gasto da execução.
//!
//! [`otlp_json`] monta o corpo OTLP/HTTP em JSON, e [`ExportadorOtlp`] o envia para um coletor
//! (Jaeger, Grafana Tempo, Langfuse, Phoenix...) quando a execução termina.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::{EstadoExecucao, EventoAgente, Execucao, Observador, TipoPasso};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Span {
    pub trace_id: String,
    pub span_id: String,
    pub pai_id: Option<String>,
    pub nome: String,
    /// `execucao`, `pensamento`, `ferramenta`, `aprovacao` ou `compactacao`.
    pub tipo: String,
    pub inicio: DateTime<Utc>,
    pub fim: DateTime<Utc>,
    pub erro: bool,
    pub atributos: Map<String, Value>,
}

fn hash64(partes: &[&str]) -> u64 {
    let mut h = DefaultHasher::new();
    for p in partes {
        p.hash(&mut h);
    }
    h.finish()
}

/// Id de rastro (32 hex) estável para a execução: o próprio UUID quando é um.
pub fn trace_id(execucao_id: &str) -> String {
    let limpo: String = execucao_id.chars().filter(|c| *c != '-').collect();
    if limpo.len() == 32 && limpo.chars().all(|c| c.is_ascii_hexdigit()) {
        return limpo.to_ascii_lowercase();
    }
    format!(
        "{:016x}{:016x}",
        hash64(&[execucao_id, "a"]),
        hash64(&[execucao_id, "b"])
    )
}

fn span_id(execucao_id: &str, n: usize) -> String {
    let v = hash64(&[execucao_id, &n.to_string()]);
    // Zero é inválido em OTLP.
    format!("{:016x}", if v == 0 { 1 } else { v })
}

fn tipo_nome(t: TipoPasso) -> &'static str {
    match t {
        TipoPasso::Pensamento => "pensamento",
        TipoPasso::Ferramenta => "ferramenta",
        TipoPasso::Aprovacao => "aprovacao",
        TipoPasso::Compactacao => "compactacao",
        TipoPasso::Coordenacao => "coordenacao",
        TipoPasso::Verificacao => "verificacao",
        TipoPasso::Gancho => "gancho",
        TipoPasso::Modo => "modo",
    }
}

/// Os spans da execução: o raiz primeiro, depois um por passo, em ordem.
pub fn spans(e: &Execucao) -> Vec<Span> {
    let trace = trace_id(&e.id);
    let raiz = span_id(&e.id, 0);
    let fim_exec = e.atualizada_em.max(e.criada_em);
    let mut atr = Map::new();
    atr.insert("zylos.execucao_id".into(), json!(e.id));
    atr.insert("zylos.bot".into(), json!(e.bot));
    atr.insert("zylos.estado".into(), json!(e.estado));
    atr.insert("gen_ai.operation.name".into(), json!("invoke_agent"));
    atr.insert("gen_ai.agent.name".into(), json!(e.bot));
    atr.insert(
        "gen_ai.usage.input_tokens".into(),
        json!(e.gasto.tokens_entrada),
    );
    atr.insert(
        "gen_ai.usage.output_tokens".into(),
        json!(e.gasto.tokens_saida),
    );
    if let Some(c) = e.gasto.custo_usd {
        atr.insert("zylos.custo_usd".into(), json!(c));
    }
    if let Some(c) = &e.conversa_id {
        atr.insert("gen_ai.conversation.id".into(), json!(c));
    }
    if let Some(o) = &e.origem {
        atr.insert("zylos.bifurcada_de".into(), json!(o.execucao_id));
        atr.insert("zylos.bifurcada_no_passo".into(), json!(o.passo));
    }
    let mut v = vec![Span {
        trace_id: trace.clone(),
        span_id: raiz.clone(),
        pai_id: None,
        nome: format!("invoke_agent {}", e.bot),
        tipo: "execucao".into(),
        inicio: e.criada_em,
        fim: fim_exec,
        erro: e.estado == EstadoExecucao::Falhou,
        atributos: atr,
    }];
    for (i, p) in e.passos.iter().enumerate() {
        let d = &p.detalhe;
        let mut atr = Map::new();
        atr.insert("zylos.passo".into(), json!(i + 1));
        let mut erro = false;
        let nome = match p.tipo {
            TipoPasso::Pensamento => {
                let modelo = d["modelo"].as_str().unwrap_or_default();
                atr.insert("gen_ai.operation.name".into(), json!("chat"));
                if let Some(s) = d["provedor"].as_str() {
                    atr.insert("gen_ai.system".into(), json!(s));
                }
                if !modelo.is_empty() {
                    atr.insert("gen_ai.request.model".into(), json!(modelo));
                }
                if let Some(u) = &p.uso {
                    atr.insert("gen_ai.usage.input_tokens".into(), json!(u.entrada));
                    atr.insert("gen_ai.usage.output_tokens".into(), json!(u.saida));
                    if u.cache_lido > 0 {
                        atr.insert("gen_ai.usage.cache_read_tokens".into(), json!(u.cache_lido));
                    }
                }
                if let Some(m) = d["motivo_parada"].as_str() {
                    atr.insert("gen_ai.response.finish_reasons".into(), json!([m]));
                }
                if modelo.is_empty() {
                    "chat".to_string()
                } else {
                    format!("chat {modelo}")
                }
            }
            TipoPasso::Ferramenta => {
                let n = d["nome"].as_str().unwrap_or_default();
                erro = d["erro"].as_bool().unwrap_or(false);
                atr.insert("gen_ai.operation.name".into(), json!("execute_tool"));
                atr.insert("gen_ai.tool.name".into(), json!(n));
                if let Some(id) = d["id_chamada"].as_str() {
                    atr.insert("gen_ai.tool.call.id".into(), json!(id));
                }
                atr.insert(
                    "zylos.argumentos".into(),
                    json!(d["argumentos"].to_string()),
                );
                // F14.6: o rastro aponta para a evidência e diz o que o egress decidiu.
                if let Some(h) = d["evidencia"]["hash"].as_str() {
                    atr.insert("zylos.hash_evidencia".into(), json!(h));
                }
                if let Some(id) = d["evidencia"]["id"].as_str() {
                    atr.insert("zylos.evidencia_id".into(), json!(id));
                }
                let veredito = d["egress"]["veredito"].as_str().unwrap_or("liberar");
                atr.insert("zylos.egress.veredito".into(), json!(veredito));
                if let Some(a) = d["egress"]["achados"].as_array().filter(|a| !a.is_empty()) {
                    let tipos: std::collections::BTreeSet<&str> =
                        a.iter().filter_map(|x| x["tipo"].as_str()).collect();
                    atr.insert("zylos.egress.achados".into(), json!(tipos));
                }
                if d["injecao"]["suspeita"] == true {
                    atr.insert("zylos.injecao.suspeita".into(), json!(true));
                    atr.insert(
                        "zylos.injecao.pontos".into(),
                        d["injecao"]["pontos"].clone(),
                    );
                }
                format!("execute_tool {n}")
            }
            TipoPasso::Aprovacao => {
                for k in ["decisao", "quem", "motivo"] {
                    if let Some(s) = d[k].as_str() {
                        atr.insert(format!("zylos.{k}"), json!(s));
                    }
                }
                "aprovacao".to_string()
            }
            TipoPasso::Compactacao => {
                atr.insert("zylos.removidos".into(), d["removidos"].clone());
                "compactacao".to_string()
            }
            TipoPasso::Coordenacao => {
                let n = d["avisos"].as_array().map_or(0, Vec::len);
                atr.insert("zylos.avisos".into(), json!(n));
                "coordenacao".to_string()
            }
            TipoPasso::Verificacao => {
                atr.insert("zylos.juiz".into(), d["juiz"].clone());
                atr.insert("zylos.veredito".into(), d["resultado"]["veredito"].clone());
                "verificacao".to_string()
            }
            TipoPasso::Gancho => {
                atr.insert("zylos.gancho_evento".into(), d["ganchos"]["evento"].clone());
                "gancho".to_string()
            }
            TipoPasso::Modo => {
                atr.insert("zylos.modo.de".into(), d["de"].clone());
                atr.insert("zylos.modo.para".into(), d["para"].clone());
                format!("modo {}", d["para"].as_str().unwrap_or("?"))
            }
        };
        if let Some(c) = p.custo_usd {
            atr.insert("zylos.custo_usd".into(), json!(c));
        }
        v.push(Span {
            trace_id: trace.clone(),
            span_id: span_id(&e.id, i + 1),
            pai_id: Some(raiz.clone()),
            nome,
            tipo: tipo_nome(p.tipo).into(),
            inicio: p.inicio,
            fim: p.fim.unwrap_or(p.inicio).max(p.inicio),
            erro,
            atributos: atr,
        });
    }
    v
}

fn valor_otlp(v: &Value) -> Value {
    match v {
        Value::Bool(b) => json!({ "boolValue": b }),
        Value::Number(n) if n.is_i64() || n.is_u64() => json!({ "intValue": n.to_string() }),
        Value::Number(n) => json!({ "doubleValue": n.as_f64() }),
        Value::String(s) => json!({ "stringValue": s }),
        Value::Array(a) => {
            json!({ "arrayValue": { "values": a.iter().map(valor_otlp).collect::<Vec<_>>() } })
        }
        Value::Null => json!({ "stringValue": "" }),
        Value::Object(_) => json!({ "stringValue": v.to_string() }),
    }
}

fn nanos(t: DateTime<Utc>) -> String {
    t.timestamp_nanos_opt()
        .unwrap_or_default()
        .max(0)
        .to_string()
}

/// Corpo OTLP/HTTP (JSON) com os spans da execução.
pub fn otlp_json(e: &Execucao, servico: &str) -> Value {
    let spans: Vec<Value> = spans(e)
        .into_iter()
        .map(|s| {
            let kind = match s.tipo.as_str() {
                "pensamento" => 3, // CLIENT: chamada ao provedor
                _ => 1,            // INTERNAL
            };
            let atributos: Vec<Value> = s
                .atributos
                .iter()
                .map(|(k, v)| json!({ "key": k, "value": valor_otlp(v) }))
                .collect();
            let mut o = json!({
                "traceId": s.trace_id,
                "spanId": s.span_id,
                "name": s.nome,
                "kind": kind,
                "startTimeUnixNano": nanos(s.inicio),
                "endTimeUnixNano": nanos(s.fim),
                "attributes": atributos,
                "status": { "code": if s.erro { 2 } else { 1 } },
            });
            if let Some(p) = s.pai_id {
                o["parentSpanId"] = json!(p);
            }
            o
        })
        .collect();
    json!({
        "resourceSpans": [{
            "resource": { "attributes": [
                { "key": "service.name", "value": { "stringValue": servico } },
            ]},
            "scopeSpans": [{
                "scope": { "name": "zylos-agente", "version": env!("CARGO_PKG_VERSION") },
                "spans": spans,
            }],
        }],
    })
}

/// Manda o rastro para um coletor OTLP/HTTP quando a execução termina.
pub struct ExportadorOtlp {
    cliente: reqwest::Client,
    /// URL completa de traces (`.../v1/traces`).
    url: String,
    cabecalhos: Vec<(String, String)>,
    servico: String,
}

impl ExportadorOtlp {
    /// `endpoint` é a base (`http://localhost:4318`) ou já a URL de traces.
    pub fn novo(endpoint: &str) -> Self {
        let base = endpoint.trim_end_matches('/');
        let url = if base.ends_with("/v1/traces") {
            base.to_string()
        } else {
            format!("{base}/v1/traces")
        };
        ExportadorOtlp {
            cliente: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
            url,
            cabecalhos: Vec::new(),
            servico: "zylos".into(),
        }
    }

    /// Cabeçalhos no formato de `OTEL_EXPORTER_OTLP_HEADERS` (`a=1,b=2`).
    pub fn com_cabecalhos(mut self, texto: &str) -> Self {
        self.cabecalhos = texto
            .split(',')
            .filter_map(|par| {
                let (k, v) = par.split_once('=')?;
                let (k, v) = (k.trim(), v.trim());
                (!k.is_empty()).then(|| (k.to_string(), v.to_string()))
            })
            .collect();
        self
    }

    pub fn com_servico(mut self, nome: impl Into<String>) -> Self {
        self.servico = nome.into();
        self
    }

    /// `ZYLOS_OTLP_ENDPOINT` (ou `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` /
    /// `OTEL_EXPORTER_OTLP_ENDPOINT`) e `OTEL_EXPORTER_OTLP_HEADERS`.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        let ep = [
            "ZYLOS_OTLP_ENDPOINT",
            "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
            "OTEL_EXPORTER_OTLP_ENDPOINT",
        ]
        .iter()
        .find_map(|k| ambiente(k).filter(|v| !v.trim().is_empty()))?;
        let mut x = ExportadorOtlp::novo(&ep);
        if let Some(h) = ambiente("OTEL_EXPORTER_OTLP_HEADERS") {
            x = x.com_cabecalhos(&h);
        }
        if let Some(s) = ambiente("OTEL_SERVICE_NAME").filter(|s| !s.trim().is_empty()) {
            x = x.com_servico(s);
        }
        Some(x)
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub async fn enviar(&self, e: &Execucao) -> Result<(), String> {
        let mut r = self
            .cliente
            .post(&self.url)
            .json(&otlp_json(e, &self.servico));
        for (k, v) in &self.cabecalhos {
            r = r.header(k, v);
        }
        let resp = r.send().await.map_err(|err| err.to_string())?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(format!("coletor respondeu {}", resp.status()))
        }
    }
}

#[async_trait]
impl Observador for ExportadorOtlp {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        if !matches!(ev, EventoAgente::Terminou { .. }) {
            return;
        }
        if let Err(err) = self.enviar(e).await {
            tracing::warn!(erro = %err, execucao = %e.id, "não exportou o rastro OTLP");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PedidoExecucao;
    use zylos_pensar::conversa::UsoConversa;

    fn execucao() -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "calc".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: Some("conv".into()),
        });
        e.id = "6f1c2a3b-0000-4000-8000-00000000abcd".into();
        let i = e.novo_passo(
            TipoPasso::Pensamento,
            json!({"provedor": "openai", "modelo": "gpt-x", "chamadas": 1, "motivo_parada": "tool_calls"}),
        );
        e.passos[i].uso = Some(UsoConversa {
            entrada: 100,
            saida: 10,
            ..Default::default()
        });
        e.passos[i].custo_usd = Some(0.002);
        e.fechar_passo(i);
        let i = e.novo_passo(
            TipoPasso::Ferramenta,
            json!({"nome": "web.ler", "id_chamada": "c1", "argumentos": {"url": "https://a"}, "erro": true}),
        );
        e.fechar_passo(i);
        let i = e.novo_passo(TipoPasso::Pensamento, json!({"modelo": "gpt-x"}));
        e.passos[i].custo_usd = Some(0.003);
        e.fechar_passo(i);
        e.gasto.custo_usd = Some(0.005);
        e
    }

    #[test]
    fn spans_com_atributos_genai() {
        let e = execucao();
        let s = spans(&e);
        assert_eq!(s.len(), 4);
        assert_eq!(s[0].trace_id, "6f1c2a3b00004000800000000000abcd");
        assert!(s[0].pai_id.is_none());
        assert!(s[1..]
            .iter()
            .all(|x| x.pai_id.as_deref() == Some(s[0].span_id.as_str())));
        assert_eq!(s[1].nome, "chat gpt-x");
        assert_eq!(s[1].atributos["gen_ai.system"], "openai");
        assert_eq!(s[1].atributos["gen_ai.usage.input_tokens"], 100);
        assert_eq!(s[2].nome, "execute_tool web.ler");
        assert!(s[2].erro);
        assert_eq!(s[0].atributos["gen_ai.conversation.id"], "conv");
        // A soma dos custos dos spans filhos bate com o gasto da execução.
        let soma: f64 = s[1..]
            .iter()
            .filter_map(|x| x.atributos.get("zylos.custo_usd").and_then(Value::as_f64))
            .sum();
        assert!((soma - e.gasto.custo_usd.unwrap()).abs() < 1e-12);
        // Ids estáveis.
        assert_eq!(spans(&e)[2].span_id, s[2].span_id);
        assert_eq!(trace_id("nao-uuid").len(), 32);
    }

    #[test]
    fn span_de_ferramenta_aponta_a_evidencia_e_o_egress() {
        let mut e = execucao();
        let i = e
            .passos
            .iter()
            .position(|p| p.tipo == TipoPasso::Ferramenta)
            .unwrap();
        let s = spans(&e);
        assert_eq!(s[i + 1].atributos["zylos.egress.veredito"], "liberar");
        assert!(s[i + 1].atributos.get("zylos.hash_evidencia").is_none());
        e.passos[i].detalhe["evidencia"] = json!({"id": "ev-1", "hash": "abc"});
        e.passos[i].detalhe["egress"] = json!({
            "veredito": "exigir_aprovacao",
            "achados": [{"tipo": "cpf", "caminho": "$.a"}, {"tipo": "cpf", "caminho": "$.b"}]
        });
        let s = spans(&e);
        let a = &s[i + 1].atributos;
        assert_eq!(a["zylos.hash_evidencia"], "abc");
        assert_eq!(a["zylos.evidencia_id"], "ev-1");
        assert_eq!(a["zylos.egress.veredito"], "exigir_aprovacao");
        assert_eq!(a["zylos.egress.achados"], json!(["cpf"]));
    }

    #[test]
    fn corpo_otlp() {
        let v = otlp_json(&execucao(), "zylos-teste");
        let rs = &v["resourceSpans"][0];
        assert_eq!(
            rs["resource"]["attributes"][0]["value"]["stringValue"],
            "zylos-teste"
        );
        let spans = rs["scopeSpans"][0]["spans"].as_array().unwrap();
        assert_eq!(spans.len(), 4);
        assert_eq!(spans[1]["kind"], 3);
        assert_eq!(spans[2]["status"]["code"], 2);
        assert!(spans[1]["parentSpanId"].is_string());
        let atr = spans[1]["attributes"].as_array().unwrap();
        let tok = atr
            .iter()
            .find(|a| a["key"] == "gen_ai.usage.input_tokens")
            .unwrap();
        assert_eq!(tok["value"]["intValue"], "100");
    }

    #[test]
    fn ambiente_e_cabecalhos() {
        let amb = |k: &str| match k {
            "OTEL_EXPORTER_OTLP_ENDPOINT" => Some("http://coletor:4318/".to_string()),
            "OTEL_EXPORTER_OTLP_HEADERS" => Some("authorization=Bearer x, x-y = 2".to_string()),
            _ => None,
        };
        let x = ExportadorOtlp::do_ambiente(&amb).unwrap();
        assert_eq!(x.url(), "http://coletor:4318/v1/traces");
        assert_eq!(x.cabecalhos.len(), 2);
        assert_eq!(x.cabecalhos[1], ("x-y".to_string(), "2".to_string()));
        assert!(ExportadorOtlp::do_ambiente(&|_| None).is_none());
    }
}
