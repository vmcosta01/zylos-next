//! A2A (Agent2Agent) 1.0 no zylos (F27 27.17 a 27.19).
//!
//! Os tipos seguem o `a2a.proto` da versão 1.0 em JSON (ProtoJSON: campos em camelCase,
//! enums como `TASK_STATE_*`/`ROLE_*`, sem o discriminador `kind` da 0.3). A ligação usada
//! é JSON-RPC 2.0 por HTTP, com SSE para os métodos de fluxo (`SendStreamingMessage`,
//! `SubscribeToTask`). O cartão do agente fica em `/.well-known/agent-card.json`.
//!
//! O gateway usa estes tipos para expor bots como agentes A2A; a ferramenta `agente.a2a`
//! usa o [`cliente::ClienteA2a`] para delegar a um agente remoto.

#![forbid(unsafe_code)]

pub mod cliente;
pub mod enderecos;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Versão do protocolo que o zylos fala (cabeçalho `A2A-Version`, `protocolVersion`).
pub const VERSAO: &str = "1.0";
/// Onde fica o cartão, relativo à base do agente.
pub const CAMINHO_CARTAO: &str = "/.well-known/agent-card.json";
/// `protocolBinding` da ligação JSON-RPC.
pub const LIGACAO_JSONRPC: &str = "JSONRPC";

/// Códigos de erro JSON-RPC do A2A (seção 5.4) e os padrões que o zylos usa.
pub mod codigos {
    pub const TAREFA_NAO_ENCONTRADA: i64 = -32001;
    pub const TAREFA_NAO_CANCELAVEL: i64 = -32002;
    pub const PUSH_NAO_SUPORTADO: i64 = -32003;
    pub const OPERACAO_NAO_SUPORTADA: i64 = -32004;
    pub const CONTEUDO_NAO_SUPORTADO: i64 = -32005;

    pub const CARTAO_ESTENDIDO_AUSENTE: i64 = -32007;
    pub const VERSAO_NAO_SUPORTADA: i64 = -32009;
    pub const JSON_INVALIDO: i64 = -32700;
    pub const PEDIDO_INVALIDO: i64 = -32600;
    pub const METODO_DESCONHECIDO: i64 = -32601;
    pub const PARAMETROS_INVALIDOS: i64 = -32602;
    pub const INTERNO: i64 = -32603;
}

/// Os métodos JSON-RPC da 1.0 (seção 5.3).
pub mod metodos {
    pub const ENVIAR: &str = "SendMessage";
    pub const ENVIAR_FLUXO: &str = "SendStreamingMessage";
    pub const OBTER: &str = "GetTask";
    pub const LISTAR: &str = "ListTasks";
    pub const CANCELAR: &str = "CancelTask";
    pub const ASSINAR: &str = "SubscribeToTask";
    pub const CARTAO_ESTENDIDO: &str = "GetExtendedAgentCard";
}

fn vazio<T>(v: &[T]) -> bool {
    v.is_empty()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Papel {
    #[serde(rename = "ROLE_UNSPECIFIED")]
    #[default]
    Indefinido,
    #[serde(rename = "ROLE_USER")]
    Usuario,
    #[serde(rename = "ROLE_AGENT")]
    Agente,
}

/// Uma parte de mensagem ou artefato: texto, bytes (base64), URL ou dado JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Parte {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

impl Parte {
    pub fn texto(t: impl Into<String>) -> Self {
        Parte {
            text: Some(t.into()),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Mensagem {
    /// Obrigatório no envio; tolerado vazio na leitura (os exemplos da especificação omitem).
    #[serde(default)]
    pub message_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    pub role: Papel,
    pub parts: Vec<Parte>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
    #[serde(default, skip_serializing_if = "vazio")]
    pub reference_task_ids: Vec<String>,
}

impl Mensagem {
    /// Mensagem nova com um id aleatório.
    pub fn nova(papel: Papel, texto: impl Into<String>) -> Self {
        Mensagem {
            message_id: uuid::Uuid::new_v4().to_string(),
            role: papel,
            parts: vec![Parte::texto(texto)],
            ..Default::default()
        }
    }

    /// O texto das partes (dados JSON viram texto; bytes e URLs viram aviso).
    pub fn texto(&self) -> String {
        texto_das_partes(&self.parts)
    }
}

pub fn texto_das_partes(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| {
            if let Some(t) = &p.text {
                Some(t.clone())
            } else if let Some(d) = &p.data {
                Some(d.to_string())
            } else if let Some(u) = &p.url {
                Some(format!("[arquivo: {u}]"))
            } else {
                p.raw.as_ref().map(|_| {
                    format!(
                        "[arquivo em bytes{}]",
                        p.filename
                            .as_deref()
                            .map(|f| format!(": {f}"))
                            .unwrap_or_default()
                    )
                })
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EstadoTarefa {
    #[serde(rename = "TASK_STATE_UNSPECIFIED")]
    #[default]
    Indefinido,
    #[serde(rename = "TASK_STATE_SUBMITTED")]
    Enviada,
    #[serde(rename = "TASK_STATE_WORKING")]
    Trabalhando,
    #[serde(rename = "TASK_STATE_COMPLETED")]
    Concluida,
    #[serde(rename = "TASK_STATE_FAILED")]
    Falhou,
    #[serde(rename = "TASK_STATE_CANCELED")]
    Cancelada,
    #[serde(rename = "TASK_STATE_INPUT_REQUIRED")]
    PedeEntrada,
    #[serde(rename = "TASK_STATE_REJECTED")]
    Recusada,
    #[serde(rename = "TASK_STATE_AUTH_REQUIRED")]
    PedeAutorizacao,
}

impl EstadoTarefa {
    /// Terminal: a tarefa não muda mais (o fluxo SSE fecha).
    pub fn terminal(self) -> bool {
        matches!(
            self,
            EstadoTarefa::Concluida
                | EstadoTarefa::Falhou
                | EstadoTarefa::Cancelada
                | EstadoTarefa::Recusada
        )
    }

    /// Parada esperando quem pediu (o fluxo também fecha; continua com outra mensagem).
    pub fn interrompida(self) -> bool {
        matches!(
            self,
            EstadoTarefa::PedeEntrada | EstadoTarefa::PedeAutorizacao
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatusTarefa {
    pub state: EstadoTarefa,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Mensagem>,
    /// ISO 8601.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Artefato {
    #[serde(default)]
    pub artifact_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub parts: Vec<Parte>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Tarefa {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_id: Option<String>,
    pub status: StatusTarefa,
    #[serde(default, skip_serializing_if = "vazio")]
    pub artifacts: Vec<Artefato>,
    #[serde(default, skip_serializing_if = "vazio")]
    pub history: Vec<Mensagem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
}

impl Tarefa {
    /// O texto final: os artefatos, senão a mensagem do status.
    pub fn texto(&self) -> String {
        let a = self
            .artifacts
            .iter()
            .map(|a| texto_das_partes(&a.parts))
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !a.is_empty() {
            return a;
        }
        self.status
            .message
            .as_ref()
            .map(Mensagem::texto)
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AtualizacaoStatus {
    pub task_id: String,
    #[serde(default)]
    pub context_id: String,
    pub status: StatusTarefa,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AtualizacaoArtefato {
    pub task_id: String,
    #[serde(default)]
    pub context_id: String,
    pub artifact: Artefato,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub append: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last_chunk: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
}

/// Um item do fluxo (`StreamResponse`): exatamente um dos campos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemFluxo {
    Task(Tarefa),
    Message(Mensagem),
    StatusUpdate(AtualizacaoStatus),
    ArtifactUpdate(AtualizacaoArtefato),
}

impl ItemFluxo {
    /// Depois deste item o fluxo fecha (tarefa terminal ou interrompida, ou só mensagem).
    pub fn fecha(&self) -> bool {
        match self {
            ItemFluxo::Task(t) => t.status.state.terminal() || t.status.state.interrompida(),
            ItemFluxo::StatusUpdate(s) => {
                s.status.state.terminal() || s.status.state.interrompida()
            }
            ItemFluxo::Message(_) => true,
            ItemFluxo::ArtifactUpdate(_) => false,
        }
    }
}

/// Resultado de `SendMessage`: uma tarefa ou uma mensagem direta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RespostaEnvio {
    Task(Tarefa),
    Message(Mensagem),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConfigEnvio {
    #[serde(default, skip_serializing_if = "vazio")]
    pub accepted_output_modes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_length: Option<u32>,
    /// `false` (padrão): `SendMessage` espera a tarefa terminar ou parar pedindo algo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub return_immediately: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PedidoEnvio {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    pub message: Mensagem,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration: Option<ConfigEnvio>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
}

/// Parâmetros de `GetTask`, `CancelTask` e `SubscribeToTask`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PedidoTarefa {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_length: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Interface {
    pub url: String,
    pub protocol_binding: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    pub protocol_version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Provedor {
    pub url: String,
    pub organization: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Capacidades {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub streaming: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extended_agent_card: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Habilidade {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "vazio")]
    pub examples: Vec<String>,
}

/// O cartão do agente (`AgentCard`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Cartao {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub supported_interfaces: Vec<Interface>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provedor>,
    #[serde(default)]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documentation_url: Option<String>,
    #[serde(default)]
    pub capabilities: Capacidades,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub security_schemes: Map<String, Value>,
    #[serde(default, skip_serializing_if = "vazio")]
    pub security_requirements: Vec<Value>,
    #[serde(default)]
    pub default_input_modes: Vec<String>,
    #[serde(default)]
    pub default_output_modes: Vec<String>,
    #[serde(default)]
    pub skills: Vec<Habilidade>,
}

impl Cartao {
    /// A URL JSON-RPC do agente (a primeira interface `JSONRPC`).
    pub fn url_jsonrpc(&self) -> Option<&str> {
        self.supported_interfaces
            .iter()
            .find(|i| i.protocol_binding.eq_ignore_ascii_case(LIGACAO_JSONRPC))
            .map(|i| i.url.as_str())
    }

    /// Esquema "Bearer" (token pessoal do zylos) exigido em todo pedido.
    pub fn com_bearer(mut self, descricao: &str) -> Self {
        self.security_schemes.insert(
            "bearer".into(),
            serde_json::json!({"httpAuthSecurityScheme": {
                "scheme": "Bearer", "description": descricao
            }}),
        );
        self.security_requirements
            .push(serde_json::json!({"schemes": {"bearer": {"list": []}}}));
        self
    }
}

// peça solta: teste de conformidade do cartão, aqui e no gateway
/// Os campos que o `a2a.proto` 1.0 marca como obrigatórios em um cartão, ausentes neste.
/// (Teste de conformidade: o JSON publicado precisa passar vazio.)
pub fn faltando_no_cartao(v: &Value) -> Vec<String> {
    let mut f = Vec::new();
    for k in [
        "name",
        "description",
        "supportedInterfaces",
        "version",
        "capabilities",
        "defaultInputModes",
        "defaultOutputModes",
        "skills",
    ] {
        if v.get(k).is_none() {
            f.push(k.to_string());
        }
    }
    for (i, it) in v["supportedInterfaces"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        for k in ["url", "protocolBinding", "protocolVersion"] {
            if it.get(k).is_none() {
                f.push(format!("supportedInterfaces[{i}].{k}"));
            }
        }
    }
    for (i, s) in v["skills"].as_array().into_iter().flatten().enumerate() {
        for k in ["id", "name", "description", "tags"] {
            if s.get(k).is_none() {
                f.push(format!("skills[{i}].{k}"));
            }
        }
    }
    f
}

/// Erro JSON-RPC (objeto `error`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[error("A2A {code}: {message}")]
pub struct ErroRpc {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ErroRpc {
    pub fn novo(code: i64, message: impl Into<String>) -> Self {
        ErroRpc {
            code,
            message: message.into(),
            data: None,
        }
    }
}

/// Resposta JSON-RPC pronta (sucesso).
pub fn resposta_ok(id: &Value, result: impl Serialize) -> Value {
    serde_json::json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// Resposta JSON-RPC pronta (erro).
pub fn resposta_erro(id: &Value, e: &ErroRpc) -> Value {
    serde_json::json!({"jsonrpc": "2.0", "id": id, "error": e})
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exemplos_da_especificacao_sao_lidos() {
        // Seção 6.2 e 6.3 da especificação 1.0 (copiados).
        let fluxo = [
            r#"{"task": {"id": "task-uuid", "contextId": "context-uuid", "status": {"state": "TASK_STATE_WORKING"}}}"#,
            r##"{"artifactUpdate": {"taskId": "task-uuid", "contextId": "context-uuid", "artifact": {"parts": [{"text": "# Climate Change Report\n\n"}]}}}"##,
            r#"{"statusUpdate": {"taskId": "task-uuid", "contextId": "context-uuid", "status": {"state": "TASK_STATE_COMPLETED"}}}"#,
        ];
        let itens: Vec<ItemFluxo> = fluxo
            .iter()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert!(
            matches!(&itens[0], ItemFluxo::Task(t) if t.status.state == EstadoTarefa::Trabalhando)
        );
        assert!(!itens[1].fecha());
        assert!(itens[2].fecha());
        let r: RespostaEnvio = serde_json::from_value(json!({"task": {"id": "task-uuid",
            "status": {"state": "TASK_STATE_INPUT_REQUIRED", "message": {"role": "ROLE_AGENT",
            "parts": [{"text": "I need more details."}]}}}}))
        .unwrap();
        let RespostaEnvio::Task(t) = r else { panic!() };
        assert!(t.status.state.interrompida());
        assert_eq!(t.texto(), "I need more details.");
        let p: PedidoEnvio = serde_json::from_value(json!({"message": {"taskId": "task-uuid",
            "role": "ROLE_USER", "parts": [{"text": "From San Francisco to New York"}], "messageId": "msg-2"}}))
        .unwrap();
        assert_eq!(p.message.task_id.as_deref(), Some("task-uuid"));
    }

    #[test]
    fn serializa_no_formato_da_1_0() {
        let i = ItemFluxo::StatusUpdate(AtualizacaoStatus {
            task_id: "t".into(),
            context_id: "c".into(),
            status: StatusTarefa {
                state: EstadoTarefa::PedeAutorizacao,
                ..Default::default()
            },
            metadata: None,
        });
        assert_eq!(
            serde_json::to_value(&i).unwrap(),
            json!({"statusUpdate": {"taskId": "t", "contextId": "c", "status": {"state": "TASK_STATE_AUTH_REQUIRED"}}})
        );
        let m = Mensagem::nova(Papel::Usuario, "oi");
        let v = serde_json::to_value(&m).unwrap();
        assert_eq!(v["role"], "ROLE_USER");
        assert!(v.get("kind").is_none() && v["messageId"].as_str().unwrap().len() == 36);
        let c = Cartao {
            name: "x".into(),
            ..Default::default()
        }
        .com_bearer("token");
        let v = serde_json::to_value(&c).unwrap();
        assert_eq!(
            v["securitySchemes"]["bearer"]["httpAuthSecurityScheme"]["scheme"],
            "Bearer"
        );
        assert!(
            faltando_no_cartao(&v).is_empty(),
            "{:?}",
            faltando_no_cartao(&v)
        );
        assert_eq!(faltando_no_cartao(&json!({"name": "x"})).len(), 7);
    }
}
