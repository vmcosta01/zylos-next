//! Fluxos do editor visual (fase F8 do `docs/PLANO.md`).
//!
//! Um [`Fluxo`] é um grafo de blocos ([`No`]) ligados por [`Aresta`]s. Ele é texto
//! versionável (JSON ou TOML), é validado ([`validar`]) e vira o DAG que o orquestrador
//! do gateway executa ([`para_dag`]). [`agenda`] diz quando um fluxo agendado roda e
//! [`langflow`] importa fluxos simples do langflow.

#![forbid(unsafe_code)]

pub mod agenda;
pub mod expressao;
pub mod gatilhos;
pub mod langflow;
pub mod portao;

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// Os blocos do editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoNo {
    /// Valor que chega na execução (texto, arquivo, webhook ou agenda).
    Entrada,
    /// Um bot com ferramentas faz uma tarefa.
    Agente,
    /// Chamada direta a uma ferramenta que não pede aprovação.
    Ferramenta,
    /// Compara um valor e escolhe o ramo (`verdadeiro` / `falso`).
    Condicao,
    /// Repete um bloco para cada item de uma lista.
    Laco,
    /// Junta as saídas anteriores (ou um modelo de texto).
    Juntar,
    /// Uma pessoa aprova na caixa de aprovações.
    Humano,
    /// Lê a checagem da etapa (`check.md`): `fail` para o fluxo ali (F45.3).
    Portao,
    /// O resultado do fluxo.
    Saida,
}

impl TipoNo {
    pub const TODOS: [TipoNo; 9] = [
        TipoNo::Entrada,
        TipoNo::Agente,
        TipoNo::Ferramenta,
        TipoNo::Condicao,
        TipoNo::Laco,
        TipoNo::Juntar,
        TipoNo::Humano,
        TipoNo::Portao,
        TipoNo::Saida,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            TipoNo::Entrada => "entrada",
            TipoNo::Agente => "agente",
            TipoNo::Ferramenta => "ferramenta",
            TipoNo::Condicao => "condicao",
            TipoNo::Laco => "laco",
            TipoNo::Juntar => "juntar",
            TipoNo::Humano => "humano",
            TipoNo::Portao => "portao",
            TipoNo::Saida => "saida",
        }
    }

    pub fn de_nome(n: &str) -> Option<TipoNo> {
        TipoNo::TODOS.into_iter().find(|t| t.nome() == n)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Posicao {
    pub x: f64,
    pub y: f64,
}

/// Um bloco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct No {
    pub id: String,
    pub tipo: TipoNo,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rotulo: String,
    /// Os campos do bloco (veja [`esquemas`]).
    #[serde(default = "objeto_vazio")]
    pub config: Value,
    #[serde(default)]
    pub posicao: Posicao,
}

fn objeto_vazio() -> Value {
    json!({})
}

/// Uma ligação. Saindo de uma condição, `porta` é `verdadeiro` ou `falso`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aresta {
    pub de: String,
    pub para: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porta: Option<String>,
}

/// Um fluxo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fluxo {
    pub id: String,
    pub nome: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub descricao: String,
    /// Sobe a cada gravação; versões antigas ficam guardadas.
    #[serde(default)]
    pub versao: u32,
    #[serde(default)]
    pub nos: Vec<No>,
    #[serde(default)]
    pub arestas: Vec<Aresta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entradas_schema: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saidas_schema: Option<Value>,
    /// Cron de 5 campos (minuto hora dia mês dia-da-semana), no fuso do servidor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agenda: Option<String>,
    /// Entradas usadas quando o fluxo roda pela agenda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entradas_agenda: Option<Value>,
    /// Liga o gatilho por webhook (`POST /api/v1/fluxos/:id/gatilho/:segredo`).
    #[serde(default)]
    pub webhook: bool,
    /// F21: o fluxo é um playbook SOAR e roda quando chega um incidente que casa com o
    /// filtro. O incidente entra como `{{entrada.incidente.*}}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incidente: Option<GatilhoIncidente>,
    /// Gatilho por evento interno do barramento (`ZylosEvent`). Quando presente,
    /// o fluxo dispara automaticamente quando um evento casa com o filtro.
    /// Desligado por padrão (campo ausente = sem gatilho de evento).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gatilho_evento: Option<GatilhoEvento>,
    /// F45: pasta do projeto (método ICM) onde as etapas leem e gravam arquivos. Os blocos
    /// portão leem a checagem dentro dela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pasta: Option<String>,
}

/// Gatilho de incidente (F21): playbook SOAR = fluxo com este gatilho.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GatilhoIncidente {
    /// Condição sobre o incidente ([`expressao`]); sem filtro, todo incidente dispara.
    /// Ex.: `severidade >= "alta" && origem == "github"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filtro: Option<String>,
}

/// Os campos de um incidente que um filtro pode ler.
pub const CAMPOS_INCIDENTE: [&str; 9] = [
    "id",
    "origem",
    "severidade",
    "categoria",
    "titulo",
    "descricao",
    "ativos",
    "dados",
    "recebido_em",
];

impl Fluxo {
    /// `true` se o fluxo tem gatilho de incidente e o filtro casa com este incidente.
    pub fn casa_incidente(&self, incidente: &Value) -> bool {
        match &self.incidente {
            None => false,
            Some(GatilhoIncidente { filtro: None }) => true,
            Some(GatilhoIncidente { filtro: Some(f) }) => expressao::compilar(f)
                .map(|e| e.avaliar(incidente))
                .unwrap_or(false),
        }
    }
}

/// Filtro de gatilho por evento interno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatilhoEvento {
    /// Nome do tipo de evento (`TaskCompleted`, `AgentStateChanged`, etc.).
    /// Usa o nome da variante do `ZylosEvent` (tag serde `event_type`).
    pub evento: String,
    /// Filtra pelo bot/agente de origem. Vazio ou ausente = qualquer bot.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bot: String,
    /// Limite de disparos por minuto para este gatilho (0 = sem limite).
    #[serde(default)]
    pub max_por_minuto: u32,
}

/// Um problema encontrado na validação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problema {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no: Option<String>,
    pub mensagem: String,
}

fn problema(no: Option<&str>, m: impl Into<String>) -> Problema {
    Problema {
        no: no.map(str::to_string),
        mensagem: m.into(),
    }
}

/// Id de fluxo ou de nó: `a-z`, `0-9`, `-` e `_`, até 64.
pub fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Os campos de cada bloco, em JSON Schema (o painel de propriedades se monta deles).
pub fn esquemas() -> Value {
    let texto = |d: &str| json!({"type": "string", "description": d});
    json!({
        "entrada": {"type": "object", "properties": {
            "padrao": {"description": "Valor quando a execução não manda esta entrada"}
        }},
        "agente": {"type": "object", "required": ["bot"], "properties": {
            "bot": texto("Nome do bot"),
            "tarefa": texto("O que o bot deve fazer; aceita {{no.campo}}. Opcional com contrato"),
            "contrato": texto("Contrato da etapa dentro da pasta do fluxo (ex.: etapas/02/CONTEXT.md)"),
            "limites": {"type": "object", "properties": {
                "max_passos": {"type": "integer"}, "max_segundos": {"type": "integer"},
                "max_custo_usd": {"type": "number"}
            }}
        }},
        "ferramenta": {"type": "object", "required": ["ferramenta"], "properties": {
            "ferramenta": texto("Nome da ferramenta (ex.: web.rastrear)"),
            "argumentos": {"type": "object", "description": "Argumentos; aceitam {{no.campo}}"}
        }},
        "condicao": {"type": "object", "properties": {
            "expressao": texto("Condição na linguagem dos playbooks; ex.: entrada.incidente.severidade >= \"alta\" && revisor.resposta contem \"ok\""),
            "valor": texto("O que comparar; ex.: {{revisor.resposta}}"),
            "contem": texto("Verdadeiro se o valor contém este texto"),
            "igual": {"description": "Verdadeiro se igual"},
            "diferente": {"description": "Verdadeiro se diferente"},
            "maior": {"type": "number"}, "menor": {"type": "number"},
            "existe": {"type": "boolean"}
        }},
        "laco": {"type": "object", "required": ["lista", "fazer"], "properties": {
            "lista": {"description": "Lista (ou texto com um item por linha); ex.: {{entrada.sites}}"},
            "fazer": {"type": "object", "required": ["tipo"], "properties": {
                "tipo": {"type": "string", "enum": ["agente", "ferramenta", "condicao", "juntar"]},
                "config": {"type": "object", "description": "Config do bloco; use {{item}} e {{indice}}"}
            }},
            "paralelo": {"type": "integer", "minimum": 1, "maximum": 8}
        }},
        "juntar": {"type": "object", "properties": {
            "modelo": texto("Texto com {{no.campo}}; sem ele, junta as saídas anteriores")
        }},
        "humano": {"type": "object", "properties": {
            "mensagem": texto("O que a pessoa vê na caixa de aprovações"),
            "espera_segundos": {"type": "integer"}
        }},
        "portao": {"type": "object", "properties": {
            "arquivo": texto("Checagem dentro da pasta do fluxo (padrão check.md); primeira linha pass ou fail: motivo"),
            "texto": texto("Ou o texto da checagem; ex.: {{revisor.resposta}}")
        }},
        "saida": {"type": "object", "properties": {
            "valor": {"description": "O resultado; sem ele, as saídas anteriores"}
        }}
    })
}

fn campo_texto<'a>(c: &'a Value, k: &str) -> Option<&'a str> {
    c.get(k)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn validar_config(tipo: TipoNo, c: &Value, no: &str, out: &mut Vec<Problema>) {
    if !c.is_object() {
        out.push(problema(Some(no), "config precisa ser um objeto"));
        return;
    }
    let falta = |k: &str, out: &mut Vec<Problema>| {
        out.push(problema(Some(no), format!("falta o campo {k}")));
    };
    match tipo {
        TipoNo::Agente => {
            if campo_texto(c, "bot").is_none() {
                falta("bot", out);
            }
            match campo_texto(c, "contrato") {
                Some(contrato) => {
                    if let Err(e) = portao::caminho_relativo(contrato) {
                        out.push(problema(Some(no), format!("contrato: {e}")));
                    }
                }
                None if campo_texto(c, "tarefa").is_none() => falta("tarefa", out),
                None => {}
            }
        }
        TipoNo::Ferramenta => {
            if campo_texto(c, "ferramenta").is_none() {
                falta("ferramenta", out);
            }
            if c.get("argumentos").is_some_and(|a| !a.is_object()) {
                out.push(problema(Some(no), "argumentos precisa ser um objeto"));
            }
        }
        TipoNo::Condicao => match campo_texto(c, "expressao") {
            // F21.1: a expressão é conferida aqui, não na execução.
            Some(e) => {
                if let Err(erro) = expressao::compilar(e) {
                    out.push(problema(Some(no), format!("expressao: {erro}")));
                }
            }
            None if c.get("valor").is_none() => falta("valor (ou expressao)", out),
            None => {}
        },
        TipoNo::Laco => {
            if c.get("lista").is_none() {
                falta("lista", out);
            }
            match c.get("fazer") {
                None => falta("fazer", out),
                Some(f) => {
                    let t = f
                        .get("tipo")
                        .and_then(Value::as_str)
                        .and_then(TipoNo::de_nome);
                    match t {
                        Some(
                            t @ (TipoNo::Agente
                            | TipoNo::Ferramenta
                            | TipoNo::Condicao
                            | TipoNo::Juntar),
                        ) => validar_config(t, f.get("config").unwrap_or(&json!({})), no, out),
                        _ => out.push(problema(
                            Some(no),
                            "fazer.tipo precisa ser agente, ferramenta, condicao ou juntar",
                        )),
                    }
                }
            }
        }
        TipoNo::Portao => {
            if campo_texto(c, "texto").is_some() {
                return;
            }
            let arquivo = campo_texto(c, "arquivo").unwrap_or(portao::ARQUIVO_PADRAO);
            if let Err(e) = portao::caminho_relativo(arquivo) {
                out.push(problema(Some(no), format!("arquivo: {e}")));
            }
        }
        TipoNo::Entrada | TipoNo::Juntar | TipoNo::Humano | TipoNo::Saida => {}
    }
}

/// Tudo o que impede o fluxo de rodar. Vazio = válido.
pub fn validar(f: &Fluxo) -> Vec<Problema> {
    let mut out = Vec::new();
    if !id_valido(&f.id) {
        out.push(problema(None, format!("id do fluxo inválido: {:?}", f.id)));
    }
    if f.nome.trim().is_empty() {
        out.push(problema(None, "o fluxo precisa de um nome"));
    }
    if f.nos.is_empty() {
        out.push(problema(None, "o fluxo não tem blocos"));
    }
    if f.nos.len() > 200 {
        out.push(problema(None, "mais de 200 blocos"));
    }
    let mut tipos: HashMap<&str, TipoNo> = HashMap::new();
    for n in &f.nos {
        if !id_valido(&n.id) || n.id == "entrada" || n.id == "item" || n.id == "indice" {
            out.push(problema(
                Some(&n.id),
                "id inválido (use a-z, 0-9, - e _; entrada, item e indice são reservados)",
            ));
        }
        if tipos.insert(n.id.as_str(), n.tipo).is_some() {
            out.push(problema(Some(&n.id), "id repetido"));
        }
        validar_config(n.tipo, &n.config, &n.id, &mut out);
    }
    let sem_pasta = f.pasta.as_deref().is_none_or(|p| p.trim().is_empty());
    if sem_pasta {
        for n in &f.nos {
            let portao = n.tipo == TipoNo::Portao && campo_texto(&n.config, "texto").is_none();
            let agente = n.tipo == TipoNo::Agente && campo_texto(&n.config, "contrato").is_some();
            if portao {
                out.push(problema(
                    Some(&n.id),
                    "o portão lê a checagem na pasta do fluxo: preencha pasta",
                ));
            }
            if agente {
                out.push(problema(
                    Some(&n.id),
                    "o agente com contrato lê a etapa na pasta do fluxo: preencha pasta",
                ));
            }
        }
    }
    let mut vistos = HashSet::new();
    for a in &f.arestas {
        let (Some(&td), Some(&tp)) = (tipos.get(a.de.as_str()), tipos.get(a.para.as_str())) else {
            out.push(problema(
                None,
                format!("ligação {} → {} usa bloco que não existe", a.de, a.para),
            ));
            continue;
        };
        if a.de == a.para {
            out.push(problema(Some(&a.de), "bloco ligado a si mesmo"));
        }
        if !vistos.insert((a.de.as_str(), a.para.as_str())) {
            out.push(problema(
                Some(&a.para),
                format!("ligação {} → {} repetida", a.de, a.para),
            ));
        }
        if tp == TipoNo::Entrada {
            out.push(problema(Some(&a.para), "nada entra num bloco de entrada"));
        }
        if td == TipoNo::Saida {
            out.push(problema(Some(&a.de), "nada sai de um bloco de saída"));
        }
        match (td, a.porta.as_deref()) {
            (TipoNo::Condicao, Some("verdadeiro" | "falso")) => {}
            (TipoNo::Condicao, _) => out.push(problema(
                Some(&a.de),
                format!(
                    "a ligação {} → {} sai de uma condição e precisa da porta verdadeiro ou falso",
                    a.de, a.para
                ),
            )),
            (_, Some(p)) => out.push(problema(
                Some(&a.de),
                format!("porta {p:?} só existe saindo de uma condição"),
            )),
            (_, None) => {}
        }
    }
    // Um bloco que depende de duas condições precisa estar no mesmo ramo das duas.
    for n in &f.nos {
        let portas: HashSet<&str> = f
            .arestas
            .iter()
            .filter(|a| a.para == n.id)
            .filter_map(|a| a.porta.as_deref())
            .collect();
        if portas.len() > 1 {
            out.push(problema(
                Some(&n.id),
                "recebe o ramo verdadeiro e o falso ao mesmo tempo",
            ));
        }
    }
    if let Some(c) = ciclo(f) {
        out.push(problema(
            Some(&c),
            "o fluxo tem um ciclo; use um bloco de laço para repetir",
        ));
    }
    if let Some(a) = &f.agenda {
        if let Err(e) = agenda::Cron::ler(a) {
            out.push(problema(None, format!("agenda: {e}")));
        }
    }
    if let Some(GatilhoIncidente {
        filtro: Some(filtro),
    }) = &f.incidente
    {
        match expressao::compilar(filtro) {
            Err(e) => out.push(problema(None, format!("incidente.filtro: {e}"))),
            Ok(e) => {
                for r in e.raizes() {
                    if !CAMPOS_INCIDENTE.contains(&r.as_str()) {
                        out.push(problema(
                            None,
                            format!(
                                "incidente.filtro lê {r:?}, que não é campo do incidente (use {})",
                                CAMPOS_INCIDENTE.join(", ")
                            ),
                        ));
                    }
                }
            }
        }
    }
    if let Some(g) = &f.gatilho_evento {
        if g.evento.trim().is_empty() {
            out.push(problema(
                None,
                "gatilho_evento.evento não pode ser vazio".to_string(),
            ));
        }
    }
    out
}

/// Algum nó num ciclo (Kahn).
fn ciclo(f: &Fluxo) -> Option<String> {
    let mut grau: HashMap<&str, usize> = f.nos.iter().map(|n| (n.id.as_str(), 0)).collect();
    let mut saem: HashMap<&str, Vec<&str>> = HashMap::new();
    for a in &f.arestas {
        if grau.contains_key(a.de.as_str()) && grau.contains_key(a.para.as_str()) {
            *grau.get_mut(a.para.as_str()).expect("existe") += 1;
            saem.entry(a.de.as_str()).or_default().push(a.para.as_str());
        }
    }
    let mut fila: VecDeque<&str> = grau
        .iter()
        .filter(|(_, g)| **g == 0)
        .map(|(k, _)| *k)
        .collect();
    let mut feitos = 0;
    while let Some(n) = fila.pop_front() {
        feitos += 1;
        for &m in saem.get(n).into_iter().flatten() {
            let g = grau.get_mut(m).expect("existe");
            *g -= 1;
            if *g == 0 {
                fila.push_back(m);
            }
        }
    }
    (feitos < grau.len()).then(|| {
        grau.into_iter()
            .filter(|(_, g)| *g > 0)
            .map(|(k, _)| k.to_string())
            .min()
            .unwrap_or_default()
    })
}

/// Um nó no formato do orquestrador (`DagNode` do gateway).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoDag {
    pub id: String,
    pub subsystem: String,
    pub action: String,
    pub payload: Value,
    pub depends_on: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramo: Option<bool>,
}

/// (subsystem, action, payload) de um bloco.
fn traduzir(tipo: TipoNo, c: &Value) -> (String, String, Value) {
    let s = |k: &str| c.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    match tipo {
        TipoNo::Agente => {
            let mut p = json!({"tarefa": s("tarefa")});
            if let Some(l) = c.get("limites") {
                p["limites"] = l.clone();
            }
            if let Some(contrato) = campo_texto(c, "contrato") {
                p["contrato"] = json!(contrato);
            }
            ("agente".into(), s("bot"), p)
        }
        TipoNo::Ferramenta => (
            "ferramenta".into(),
            s("ferramenta"),
            c.get("argumentos").cloned().unwrap_or_else(|| json!({})),
        ),
        TipoNo::Laco => {
            let fazer = c.get("fazer").cloned().unwrap_or_default();
            let t = fazer
                .get("tipo")
                .and_then(Value::as_str)
                .and_then(TipoNo::de_nome)
                .unwrap_or(TipoNo::Juntar);
            let (sub, acao, carga) = traduzir(t, fazer.get("config").unwrap_or(&json!({})));
            let mut p = json!({
                "lista": c.get("lista").cloned().unwrap_or(Value::Null),
                "fazer": {"subsystem": sub, "action": acao, "payload": carga},
            });
            if let Some(n) = c.get("paralelo") {
                p["paralelo"] = n.clone();
            }
            ("laco".into(), "repetir".into(), p)
        }
        TipoNo::Portao => ("portao".into(), "checar".into(), c.clone()),
        outro => (outro.nome().into(), outro.nome().into(), c.clone()),
    }
}

/// O DAG que o orquestrador executa. Chame depois de [`validar`].
pub fn para_dag(f: &Fluxo) -> Vec<NoDag> {
    f.nos
        .iter()
        .map(|n| {
            let entram: Vec<&Aresta> = f.arestas.iter().filter(|a| a.para == n.id).collect();
            let ramo = entram
                .iter()
                .find_map(|a| a.porta.as_deref())
                .map(|p| p == "verdadeiro");
            let (subsystem, action, mut payload) = traduzir(n.tipo, &n.config);
            let le_pasta = n.tipo == TipoNo::Portao || payload.get("contrato").is_some();
            if let Some(pasta) = f.pasta.as_ref().filter(|_| le_pasta && payload.is_object()) {
                payload["pasta"] = json!(pasta);
            }
            NoDag {
                id: n.id.clone(),
                subsystem,
                action,
                payload,
                depends_on: entram.iter().map(|a| a.de.clone()).collect(),
                ramo,
            }
        })
        .collect()
}

/// Tira os `null` (o TOML não tem null).
fn sem_nulos(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .filter(|(_, x)| !x.is_null())
                .map(|(k, x)| (k.clone(), sem_nulos(x)))
                .collect::<Map<String, Value>>(),
        ),
        Value::Array(a) => Value::Array(a.iter().filter(|x| !x.is_null()).map(sem_nulos).collect()),
        outro => outro.clone(),
    }
}

/// O fluxo em TOML (para revisar em PR e editar à mão).
pub fn para_toml(f: &Fluxo) -> Result<String, String> {
    let v = sem_nulos(&serde_json::to_value(f).map_err(|e| e.to_string())?);
    toml::to_string_pretty(&v).map_err(|e| e.to_string())
}

pub fn de_toml(t: &str) -> Result<Fluxo, String> {
    let v: toml::Value = toml::from_str(t).map_err(|e| e.message().to_string())?;
    serde_json::from_value(serde_json::to_value(v).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

/// Resumo para listas.
pub fn resumo(f: &Fluxo) -> Value {
    let mut por_tipo: BTreeMap<&str, usize> = BTreeMap::new();
    for n in &f.nos {
        *por_tipo.entry(n.tipo.nome()).or_default() += 1;
    }
    json!({
        "id": f.id,
        "nome": f.nome,
        "descricao": f.descricao,
        "versao": f.versao,
        "blocos": f.nos.len(),
        "por_tipo": por_tipo,
        "agenda": f.agenda,
        "webhook": f.webhook,
        "incidente": f.incidente,
        "gatilho_evento": f.gatilho_evento,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn exemplo() -> Fluxo {
        serde_json::from_value(json!({
            "id": "manha", "nome": "Resumo da manhã",
            "agenda": "0 8 * * 1-5",
            "entradas_agenda": {"sites": ["https://a.example", "https://b.example"]},
            "nos": [
                {"id": "inicio", "tipo": "entrada", "posicao": {"x": 0, "y": 0}},
                {"id": "ler", "tipo": "laco", "config": {
                    "lista": "{{entrada.sites}}",
                    "fazer": {"tipo": "ferramenta", "config": {"ferramenta": "web.rastrear", "argumentos": {"url": "{{item}}", "max_paginas": 3}}}
                }},
                {"id": "resumir", "tipo": "agente", "config": {"bot": "redator", "tarefa": "Resuma: {{ler.resultados}}"}},
                {"id": "ok", "tipo": "humano", "config": {"mensagem": "Mandar o resumo no Slack?"}},
                {"id": "tem", "tipo": "condicao", "config": {"valor": "{{resumir.resposta}}", "existe": true}},
                {"id": "enviar", "tipo": "agente", "config": {"bot": "mensageiro", "tarefa": "Envie no Slack: {{resumir.resposta}}"}},
                {"id": "nada", "tipo": "saida", "config": {"valor": "sem resumo"}},
                {"id": "fim", "tipo": "saida"}
            ],
            "arestas": [
                {"de": "inicio", "para": "ler"},
                {"de": "ler", "para": "resumir"},
                {"de": "resumir", "para": "tem"},
                {"de": "tem", "para": "ok", "porta": "verdadeiro"},
                {"de": "tem", "para": "nada", "porta": "falso"},
                {"de": "ok", "para": "enviar"},
                {"de": "enviar", "para": "fim"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn portao_valida_e_vai_para_o_dag() {
        let f: Fluxo = serde_json::from_value(json!({
            "id": "com-portao", "nome": "Com portão", "pasta": "/tmp/proj",
            "nos": [
                {"id": "inicio", "tipo": "entrada"},
                {"id": "gate", "tipo": "portao", "config": {"arquivo": "etapas/01/check.md"}},
                {"id": "fim", "tipo": "saida"}
            ],
            "arestas": [{"de": "inicio", "para": "gate"}, {"de": "gate", "para": "fim"}]
        }))
        .unwrap();
        assert_eq!(validar(&f), vec![]);
        let dag = para_dag(&f);
        let gate = dag.iter().find(|n| n.id == "gate").unwrap();
        assert_eq!(gate.subsystem, "portao");
        assert_eq!(gate.action, "checar");
        assert_eq!(
            gate.payload,
            json!({"arquivo": "etapas/01/check.md", "pasta": "/tmp/proj"})
        );

        let mut sem_pasta = f.clone();
        sem_pasta.pasta = None;
        let problemas = validar(&sem_pasta);
        assert_eq!(problemas.len(), 1);
        assert_eq!(problemas[0].no.as_deref(), Some("gate"));

        let mut fora = f.clone();
        fora.nos[1].config = json!({"arquivo": "../fora.md"});
        assert!(validar(&fora)
            .iter()
            .any(|p| p.mensagem.starts_with("arquivo:")));
    }

    #[test]
    fn agente_com_contrato_dispensa_tarefa_e_leva_a_pasta() {
        let f: Fluxo = serde_json::from_value(json!({
            "id": "etapas", "nome": "Etapas", "pasta": "/tmp/proj",
            "nos": [
                {"id": "inicio", "tipo": "entrada"},
                {"id": "e1", "tipo": "agente", "config": {"bot": "b", "contrato": "etapas/01/CONTEXT.md"}}
            ],
            "arestas": [{"de": "inicio", "para": "e1"}]
        }))
        .unwrap();
        assert_eq!(validar(&f), vec![]);
        let dag = para_dag(&f);
        assert_eq!(
            dag[1].payload,
            json!({"tarefa": "", "contrato": "etapas/01/CONTEXT.md", "pasta": "/tmp/proj"})
        );

        let mut sem_pasta = f.clone();
        sem_pasta.pasta = None;
        assert_eq!(validar(&sem_pasta).len(), 1);

        let mut fora = f.clone();
        fora.nos[1].config = json!({"bot": "b", "contrato": "../CONTEXT.md"});
        assert!(validar(&fora)
            .iter()
            .any(|p| p.mensagem.starts_with("contrato:")));

        let mut sem_nada = f.clone();
        sem_nada.nos[1].config = json!({"bot": "b"});
        assert!(validar(&sem_nada)
            .iter()
            .any(|p| p.mensagem == "falta o campo tarefa"));
    }

    #[test]
    fn exemplo_valido_vira_dag() {
        let f = exemplo();
        assert_eq!(validar(&f), vec![]);
        let d = para_dag(&f);
        let ler = d.iter().find(|n| n.id == "ler").unwrap();
        assert_eq!(ler.subsystem, "laco");
        assert_eq!(ler.payload["fazer"]["subsystem"], "ferramenta");
        assert_eq!(ler.payload["fazer"]["action"], "web.rastrear");
        assert_eq!(ler.payload["fazer"]["payload"]["url"], "{{item}}");
        let resumir = d.iter().find(|n| n.id == "resumir").unwrap();
        assert_eq!(
            (resumir.subsystem.as_str(), resumir.action.as_str()),
            ("agente", "redator")
        );
        assert_eq!(resumir.depends_on, ["ler"]);
        assert_eq!(d.iter().find(|n| n.id == "nada").unwrap().ramo, Some(false));
        assert_eq!(d.iter().find(|n| n.id == "ok").unwrap().ramo, Some(true));
        assert_eq!(d.iter().find(|n| n.id == "enviar").unwrap().ramo, None);
    }

    #[test]
    fn toml_ida_e_volta_fica_igual() {
        let f = exemplo();
        let t = para_toml(&f).unwrap();
        assert!(t.contains("[[nos]]"), "{t}");
        let mut editado = t.replace("Resumo da manhã", "Resumo cedo");
        editado.push('\n');
        let g = de_toml(&editado).unwrap();
        assert_eq!(g.nome, "Resumo cedo");
        let mut f2 = f.clone();
        f2.nome = "Resumo cedo".into();
        assert_eq!(g, f2);
    }

    #[test]
    fn gatilho_evento_valida_e_serializa() {
        let mut f = exemplo();
        // Fluxo antigo sem gatilho segue válido.
        assert!(f.gatilho_evento.is_none());
        assert_eq!(validar(&f), vec![]);

        // Gatilho com evento vazio é problema.
        f.gatilho_evento = Some(GatilhoEvento {
            evento: String::new(),
            bot: String::new(),
            max_por_minuto: 0,
        });
        assert!(validar(&f)
            .iter()
            .any(|p| p.mensagem.contains("gatilho_evento.evento")));

        // Gatilho válido.
        f.gatilho_evento = Some(GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: "redator".into(),
            max_por_minuto: 5,
        });
        assert_eq!(validar(&f), vec![]);

        // Ida e volta em JSON mantém o campo.
        let json = serde_json::to_value(&f).unwrap();
        assert_eq!(json["gatilho_evento"]["evento"], "TaskCompleted");
        let back: Fluxo = serde_json::from_value(json).unwrap();
        assert_eq!(back.gatilho_evento, f.gatilho_evento);

        // TOML também.
        let toml_str = para_toml(&f).unwrap();
        assert!(toml_str.contains("gatilho_evento"));
        let back2 = de_toml(&toml_str).unwrap();
        assert_eq!(back2.gatilho_evento, f.gatilho_evento);
    }

    #[test]
    fn fluxo_antigo_sem_gatilho_carrega_igual() {
        let json = json!({
            "id": "sem-gatilho", "nome": "Antigo",
            "nos": [{"id": "e", "tipo": "entrada"}, {"id": "s", "tipo": "saida"}],
            "arestas": [{"de": "e", "para": "s"}]
        });
        let f: Fluxo = serde_json::from_value(json).unwrap();
        assert!(f.gatilho_evento.is_none());
        assert_eq!(validar(&f), vec![]);
    }

    #[test]
    fn acha_os_problemas() {
        let mut f = exemplo();
        f.arestas.push(Aresta {
            de: "fim".into(),
            para: "inicio".into(),
            porta: None,
        });
        f.arestas.push(Aresta {
            de: "ler".into(),
            para: "x".into(),
            porta: None,
        });
        f.arestas.push(Aresta {
            de: "ler".into(),
            para: "ok".into(),
            porta: Some("verdadeiro".into()),
        });
        f.nos[2].config = json!({"bot": "redator"});
        f.nos.push(No {
            id: "ler".into(),
            tipo: TipoNo::Saida,
            rotulo: String::new(),
            config: json!({}),
            posicao: Posicao::default(),
        });
        f.agenda = Some("todo dia".into());
        let p: Vec<String> = validar(&f).into_iter().map(|p| p.mensagem).collect();
        let tem = |s: &str| p.iter().any(|m| m.contains(s));
        assert!(tem("nada entra num bloco de entrada"), "{p:?}");
        assert!(tem("nada sai de um bloco de saída"));
        assert!(tem("não existe"));
        assert!(tem("só existe saindo de uma condição"));
        assert!(tem("falta o campo tarefa"));
        assert!(tem("id repetido"));
        assert!(tem("agenda"));
        let mut c = exemplo();
        c.arestas.push(Aresta {
            de: "enviar".into(),
            para: "ler".into(),
            porta: None,
        });
        assert!(validar(&c).iter().any(|p| p.mensagem.contains("ciclo")));
        let mut sem_porta = exemplo();
        sem_porta.arestas[3].porta = None;
        assert!(validar(&sem_porta)
            .iter()
            .any(|p| p.mensagem.contains("precisa da porta")));
    }

    #[test]
    fn gatilho_de_incidente_valida_e_filtra() {
        let mut f = exemplo();
        f.incidente = Some(GatilhoIncidente {
            filtro: Some(r#"severidade >= "alta" && origem == "github""#.into()),
        });
        assert!(validar(&f).is_empty(), "{:?}", validar(&f));
        let alta = json!({"origem": "github", "severidade": "critica"});
        let baixa = json!({"origem": "github", "severidade": "baixa"});
        assert!(f.casa_incidente(&alta));
        assert!(!f.casa_incidente(&baixa));
        // Sem gatilho, nunca; sem filtro, sempre.
        assert!(!exemplo().casa_incidente(&alta));
        f.incidente = Some(GatilhoIncidente { filtro: None });
        assert!(f.casa_incidente(&baixa));
        // Erro de escrita e campo que não existe aparecem na validação.
        f.incidente = Some(GatilhoIncidente {
            filtro: Some("severidade = 'alta'".into()),
        });
        assert!(validar(&f)[0].mensagem.starts_with("incidente.filtro:"));
        f.incidente = Some(GatilhoIncidente {
            filtro: Some("sevridade >= 'alta'".into()),
        });
        assert!(validar(&f)[0].mensagem.contains("sevridade"));
        // E o gatilho volta igual do TOML.
        f.incidente = Some(GatilhoIncidente {
            filtro: Some("origem == 'github'".into()),
        });
        assert_eq!(
            de_toml(&para_toml(&f).unwrap()).unwrap().incidente,
            f.incidente
        );
    }

    #[test]
    fn condicao_com_expressao_e_validada() {
        let mut f = exemplo();
        f.nos.push(
            serde_json::from_value(json!({
                "id": "grave", "tipo": "condicao",
                "config": {"expressao": "entrada.incidente.severidade >= 'alta'"}
            }))
            .unwrap(),
        );
        assert!(validar(&f).is_empty(), "{:?}", validar(&f));
        f.nos.last_mut().unwrap().config = json!({"expressao": "a == (1"});
        let p = validar(&f);
        assert_eq!(p[0].no.as_deref(), Some("grave"));
        assert!(p[0].mensagem.starts_with("expressao:"));
        f.nos.last_mut().unwrap().config = json!({});
        assert!(validar(&f)[0].mensagem.contains("falta o campo valor"));
    }
}
