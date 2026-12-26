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
pub mod gatilhos_editar;
pub mod langflow;
pub mod portao;
pub mod vigia;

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
    /// Roda outro fluxo (F60.11) com as entradas dele; a saída são as saídas dele.
    Chamar,
    /// Lugar onde um fluxo derivado acrescenta passos (F60.11). Vazio, só repassa.
    Encaixe,
}

impl TipoNo {
    pub const TODOS: [TipoNo; 11] = [
        TipoNo::Entrada,
        TipoNo::Agente,
        TipoNo::Ferramenta,
        TipoNo::Condicao,
        TipoNo::Laco,
        TipoNo::Juntar,
        TipoNo::Humano,
        TipoNo::Portao,
        TipoNo::Saida,
        TipoNo::Chamar,
        TipoNo::Encaixe,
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
            TipoNo::Chamar => "chamar",
            TipoNo::Encaixe => "encaixe",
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
    /// F60.11: fluxo derivado. Roda o fluxo `base` com os `encaixes` preenchidos, sem copiar
    /// o resto (veja [`aplicar_encaixes`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// Os passos que este fluxo põe em cada encaixe do fluxo `base`, pelo nome do encaixe.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub encaixes: BTreeMap<String, Trecho>,
    /// F45: pasta do projeto (método ICM) onde as etapas leem e gravam arquivos. Os blocos
    /// portão leem a checagem dentro dela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pasta: Option<String>,
}

/// Os passos que um fluxo derivado põe num encaixe.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Trecho {
    #[serde(default)]
    pub nos: Vec<No>,
    #[serde(default)]
    pub arestas: Vec<Aresta>,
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
        }},
        "chamar": {"type": "object", "required": ["fluxo"], "properties": {
            "fluxo": texto("Id do fluxo a rodar"),
            "entradas": {"type": "object", "description": "Valor de cada bloco de entrada do outro fluxo; aceita {{no.campo}}"}
        }},
        "encaixe": {"type": "object", "required": ["nome"], "properties": {
            "nome": texto("Nome do encaixe; um fluxo derivado põe passos aqui")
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
        TipoNo::Chamar => {
            match campo_texto(c, "fluxo") {
                Some(f) if id_valido(f) => {}
                Some(f) => out.push(problema(Some(no), format!("id de fluxo inválido: {f:?}"))),
                None => falta("fluxo", out),
            }
            if c.get("entradas").is_some_and(|a| !a.is_object()) {
                out.push(problema(Some(no), "entradas precisa ser um objeto"));
            }
        }
        TipoNo::Encaixe => match campo_texto(c, "nome") {
            Some(n) if id_valido(n) => {}
            Some(n) => out.push(problema(
                Some(no),
                format!("nome de encaixe inválido: {n:?}"),
            )),
            None => falta("nome", out),
        },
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
    if f.base.is_some() || !f.encaixes.is_empty() {
        // Fluxo derivado: os blocos vêm da base; confere-se depois de aplicar os encaixes.
        if f.base.is_none() {
            out.push(problema(
                None,
                "encaixes sem base: diga de qual fluxo eles são",
            ));
        }
        if !f.nos.is_empty() {
            out.push(problema(
                None,
                "fluxo derivado não tem blocos próprios: os passos vão nos encaixes",
            ));
        }
        if let Some(b) = &f.base {
            if !id_valido(b) || b == &f.id {
                out.push(problema(None, format!("base inválida: {b:?}")));
            }
        }
        return out;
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

/// Profundidade máxima de fluxos chamando fluxos (o de fora conta como 1).
pub const MAX_PROFUNDIDADE_CHAMADA: usize = 4;

/// O contrato de um fluxo para quem o chama.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Contrato {
    /// Os nomes de entrada que o fluxo entende: ids dos blocos de entrada, propriedades de
    /// `entradas_schema` e os `entrada.<nome>` que os blocos leem.
    pub entradas: Vec<String>,
    /// As que precisam vir (o `required` de `entradas_schema`).
    pub obrigatorias: Vec<String>,
    /// Ids dos blocos de saída: o que a chamada devolve.
    pub saidas: Vec<String>,
}

/// O contrato de um fluxo (veja [`Contrato`]).
pub fn contrato(f: &Fluxo) -> Contrato {
    let mut entradas: Vec<String> = f
        .nos
        .iter()
        .filter(|n| n.tipo == TipoNo::Entrada)
        .map(|n| n.id.clone())
        .collect();
    let esquema = f.entradas_schema.as_ref();
    if let Some(p) = esquema
        .and_then(|e| e.get("properties"))
        .and_then(Value::as_object)
    {
        entradas.extend(p.keys().cloned());
    }
    for n in &f.nos {
        lidas_de_entrada(&n.config, &mut entradas);
    }
    if let Some(GatilhoIncidente { filtro: Some(t) }) = &f.incidente {
        lidas_de_entrada(&Value::String(t.clone()), &mut entradas);
    }
    entradas.sort();
    entradas.dedup();
    let obrigatorias = esquema
        .and_then(|e| e.get("required"))
        .and_then(Value::as_array)
        .map(|r| {
            r.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let saidas = f
        .nos
        .iter()
        .filter(|n| n.tipo == TipoNo::Saida)
        .map(|n| n.id.clone())
        .collect();
    Contrato {
        entradas,
        obrigatorias,
        saidas,
    }
}

/// Os `<nome>` de cada `entrada.<nome>` nos textos de um valor.
fn lidas_de_entrada(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            let mut resto = s.as_str();
            while let Some(i) = resto.find("entrada.") {
                let antes = resto[..i].chars().next_back();
                let depois = &resto[i + "entrada.".len()..];
                let nome: String = depois
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                    .collect();
                if !antes.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
                    && !nome.is_empty()
                {
                    out.push(nome);
                }
                resto = depois;
            }
        }
        Value::Array(a) => a.iter().for_each(|x| lidas_de_entrada(x, out)),
        Value::Object(o) => o.values().for_each(|x| lidas_de_entrada(x, out)),
        _ => {}
    }
}

/// Põe os passos do fluxo derivado nos encaixes da base. Cada encaixe preenchido some: o que
/// chegava nele passa a chegar nos primeiros passos do trecho (os que não dependem de outro
/// passo do trecho), e o que saía dele sai dos últimos. Encaixe sem trecho fica e só repassa.
/// O resultado tem o id e o nome do derivado.
pub fn aplicar_encaixes(base: &Fluxo, derivado: &Fluxo) -> Result<Fluxo, Vec<Problema>> {
    let mut out = Vec::new();
    if base.base.is_some() {
        out.push(problema(
            None,
            format!(
                "a base {} também é derivada: derive do fluxo original",
                base.id
            ),
        ));
    }
    let encaixes: HashMap<&str, &str> = base
        .nos
        .iter()
        .filter(|n| n.tipo == TipoNo::Encaixe)
        .filter_map(|n| Some((campo_texto(&n.config, "nome")?, n.id.as_str())))
        .collect();
    let mut ids: HashSet<String> = base.nos.iter().map(|n| n.id.clone()).collect();
    for (nome, t) in &derivado.encaixes {
        if !encaixes.contains_key(nome.as_str()) {
            out.push(problema(
                None,
                format!("a base {} não tem o encaixe {nome}", base.id),
            ));
        }
        if t.nos.is_empty() {
            out.push(problema(None, format!("encaixe {nome} sem passos")));
        }
        for n in &t.nos {
            if matches!(n.tipo, TipoNo::Entrada | TipoNo::Saida | TipoNo::Encaixe) {
                out.push(problema(
                    Some(&n.id),
                    "num encaixe não vale entrada, saída nem outro encaixe",
                ));
            }
            if !ids.insert(n.id.clone()) {
                out.push(problema(
                    Some(&n.id),
                    "id já usado na base ou em outro encaixe: escolha outro",
                ));
            }
        }
        for a in &t.arestas {
            let dentro = |x: &str| t.nos.iter().any(|n| n.id == x);
            if !dentro(&a.de) || !dentro(&a.para) {
                out.push(problema(
                    None,
                    format!(
                        "ligação {} → {} do encaixe {nome} sai do trecho",
                        a.de, a.para
                    ),
                ));
            }
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let mut f = base.clone();
    f.id = derivado.id.clone();
    f.nome = derivado.nome.clone();
    if !derivado.descricao.is_empty() {
        f.descricao = derivado.descricao.clone();
    }
    f.versao = derivado.versao;
    for (nome, t) in &derivado.encaixes {
        let slot = encaixes[nome.as_str()].to_string();
        let raizes: Vec<&str> = t
            .nos
            .iter()
            .filter(|n| !t.arestas.iter().any(|a| a.para == n.id))
            .map(|n| n.id.as_str())
            .collect();
        let folhas: Vec<&str> = t
            .nos
            .iter()
            .filter(|n| !t.arestas.iter().any(|a| a.de == n.id))
            .map(|n| n.id.as_str())
            .collect();
        let mut arestas = Vec::new();
        for a in f.arestas.drain(..) {
            if a.para == slot {
                arestas.extend(raizes.iter().map(|r| Aresta {
                    para: r.to_string(),
                    ..a.clone()
                }));
            } else if a.de == slot {
                arestas.extend(folhas.iter().map(|l| Aresta {
                    de: l.to_string(),
                    ..a.clone()
                }));
            } else {
                arestas.push(a);
            }
        }
        arestas.extend(t.arestas.iter().cloned());
        f.arestas = arestas;
        f.nos.retain(|n| n.id != slot);
        f.nos.extend(t.nos.iter().cloned());
    }
    Ok(f)
}

/// Confere as chamadas a outros fluxos: o fluxo chamado existe, as entradas passadas são
/// blocos de entrada dele, as sem padrão foram passadas, não há ciclo (a chama b chama a) e
/// a profundidade não passa de [`MAX_PROFUNDIDADE_CHAMADA`]. `carregar` devolve o fluxo
/// pronto (derivado já com os encaixes aplicados).
pub fn validar_chamadas(f: &Fluxo, carregar: &dyn Fn(&str) -> Option<Fluxo>) -> Vec<Problema> {
    let mut out = Vec::new();
    let mut caminho = vec![f.id.clone()];
    chamadas_de(f, carregar, &mut caminho, &mut out);
    out
}

fn chamadas_de(
    f: &Fluxo,
    carregar: &dyn Fn(&str) -> Option<Fluxo>,
    caminho: &mut Vec<String>,
    out: &mut Vec<Problema>,
) {
    for n in f.nos.iter().filter(|n| n.tipo == TipoNo::Chamar) {
        let Some(alvo) = campo_texto(&n.config, "fluxo") else {
            continue;
        };
        // Só o primeiro nível aponta para o bloco: mais fundo, o problema é do outro fluxo.
        let no = (caminho.len() == 1).then_some(n.id.as_str());
        if caminho.iter().any(|c| c == alvo) {
            out.push(problema(
                no,
                format!("ciclo de chamadas: {} → {alvo}", caminho.join(" → ")),
            ));
            continue;
        }
        if caminho.len() >= MAX_PROFUNDIDADE_CHAMADA {
            out.push(problema(
                no,
                format!(
                    "chamadas fundas demais ({} → {alvo}): no máximo {MAX_PROFUNDIDADE_CHAMADA} níveis",
                    caminho.join(" → ")
                ),
            ));
            continue;
        }
        let Some(filho) = carregar(alvo) else {
            out.push(problema(no, format!("o fluxo {alvo} não existe")));
            continue;
        };
        if caminho.len() == 1 {
            let c = contrato(&filho);
            let passadas = n.config.get("entradas").and_then(Value::as_object);
            for k in passadas.into_iter().flat_map(|m| m.keys()) {
                if !c.entradas.contains(k) {
                    let usa = if c.entradas.is_empty() {
                        "nenhuma".to_string()
                    } else {
                        c.entradas.join(", ")
                    };
                    out.push(problema(
                        no,
                        format!("o fluxo {alvo} não usa a entrada {k} (usa: {usa})"),
                    ));
                }
            }
            for e in &c.obrigatorias {
                if !passadas.is_some_and(|m| m.contains_key(e)) {
                    out.push(problema(
                        no,
                        format!("falta a entrada {e}, obrigatória no fluxo {alvo}"),
                    ));
                }
            }
        }
        caminho.push(alvo.to_string());
        chamadas_de(&filho, carregar, caminho, out);
        caminho.pop();
    }
}

/// Avisos que não impedem o fluxo de rodar: condições que podem não dizer o que parecem
/// (veja [`expressao::explicar`]). Cada aviso diz o que vai acontecer de verdade.
pub fn avisos(f: &Fluxo) -> Vec<Problema> {
    let mut out = Vec::new();
    let mut juntar = |no: Option<&str>, onde: &str, e: &str| {
        if let Ok(v) = expressao::explicar(e) {
            out.extend(v.into_iter().map(|a| {
                problema(
                    no,
                    format!("{onde}: {}; o zylos lê como `{}`", a.mensagem, a.lido_como),
                )
            }));
        }
    };
    for n in f.nos.iter().filter(|n| n.tipo == TipoNo::Condicao) {
        if let Some(e) = campo_texto(&n.config, "expressao") {
            juntar(Some(&n.id), "expressao", e);
        }
    }
    if let Some(GatilhoIncidente {
        filtro: Some(filtro),
    }) = &f.incidente
    {
        juntar(None, "incidente.filtro", filtro);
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

    fn de(v: Value) -> Fluxo {
        serde_json::from_value(v).unwrap()
    }

    fn base_com_encaixe() -> Fluxo {
        de(json!({
            "id": "revisar", "nome": "Revisar",
            "nos": [
                {"id": "pedido", "tipo": "entrada"},
                {"id": "antes", "tipo": "encaixe", "config": {"nome": "antes_de_revisar"}},
                {"id": "revisor", "tipo": "agente", "config": {"bot": "r", "tarefa": "{{pedido}}"}},
                {"id": "fim", "tipo": "saida"}
            ],
            "arestas": [
                {"de": "pedido", "para": "antes"},
                {"de": "antes", "para": "revisor"},
                {"de": "revisor", "para": "fim"}
            ]
        }))
    }

    #[test]
    fn encaixe_vazio_repassa_e_preenchido_entra_no_lugar() {
        let base = base_com_encaixe();
        assert!(validar(&base).is_empty(), "{:?}", validar(&base));
        let derivado = de(json!({
            "id": "revisar-meu", "nome": "Revisar (meu projeto)", "base": "revisar",
            "encaixes": {"antes_de_revisar": {
                "nos": [
                    {"id": "lint", "tipo": "ferramenta", "config": {"ferramenta": "testes.rodar"}},
                    {"id": "doc", "tipo": "ferramenta", "config": {"ferramenta": "docs.conferir"}},
                    {"id": "juntos", "tipo": "juntar"}
                ],
                "arestas": [{"de": "lint", "para": "juntos"}, {"de": "doc", "para": "juntos"}]
            }}
        }));
        assert!(validar(&derivado).is_empty(), "{:?}", validar(&derivado));
        let f = aplicar_encaixes(&base, &derivado).unwrap();
        assert_eq!(f.id, "revisar-meu");
        assert!(validar(&f).is_empty(), "{:?}", validar(&f));
        assert!(!f.nos.iter().any(|n| n.id == "antes"));
        let liga = |de: &str, para: &str| f.arestas.iter().any(|a| a.de == de && a.para == para);
        assert!(liga("pedido", "lint") && liga("pedido", "doc"));
        assert!(liga("juntos", "revisor"));
        assert!(!liga("lint", "revisor"));
        // Na base, o encaixe vazio vira um passo que só repassa.
        let dag = para_dag(&base);
        assert_eq!(
            dag.iter().find(|n| n.id == "antes").unwrap().subsystem,
            "encaixe"
        );
    }

    #[test]
    fn encaixe_errado_e_recusado() {
        let base = base_com_encaixe();
        let mal = de(json!({
            "id": "x", "nome": "x", "base": "revisar",
            "encaixes": {
                "nao_existe": {"nos": [{"id": "a", "tipo": "juntar"}]},
                "antes_de_revisar": {"nos": [{"id": "revisor", "tipo": "juntar"}, {"id": "s", "tipo": "saida"}]}
            }
        }));
        let p = aplicar_encaixes(&base, &mal).unwrap_err();
        let texto = format!("{p:?}");
        assert!(texto.contains("não tem o encaixe nao_existe"), "{texto}");
        assert!(texto.contains("id já usado"), "{texto}");
        assert!(
            texto.contains("entrada, saída nem outro encaixe"),
            "{texto}"
        );
        let com_nos = de(json!({"id": "y", "nome": "y", "base": "revisar",
            "nos": [{"id": "a", "tipo": "juntar"}]}));
        assert!(!validar(&com_nos).is_empty());
    }

    #[test]
    fn chamadas_conferem_contrato_ciclo_e_profundidade() {
        let filho = de(json!({
            "id": "resumir", "nome": "Resumir",
            "entradas_schema": {"properties": {"texto": {}}, "required": ["texto"]},
            "nos": [
                {"id": "lingua", "tipo": "entrada", "config": {"padrao": "pt"}},
                {"id": "fim", "tipo": "saida", "config": {"valor": "{{entrada.tom}}"}}
            ],
            "arestas": [{"de": "lingua", "para": "fim"}]
        }));
        assert_eq!(contrato(&filho).entradas, ["lingua", "texto", "tom"]);
        let chama = |id: &str, alvo: &str, entradas: Value| {
            de(json!({"id": id, "nome": id, "nos": [
                {"id": "c", "tipo": "chamar", "config": {"fluxo": alvo, "entradas": entradas}}
            ]}))
        };
        let pai = chama("pai", "resumir", json!({"texto": "{{entrada.x}}"}));
        assert!(validar(&pai).is_empty());
        let f2 = filho.clone();
        let carregar = move |id: &str| (id == "resumir").then(|| f2.clone());
        assert!(validar_chamadas(&pai, &carregar).is_empty());

        let errado = chama("pai", "resumir", json!({"txt": 1}));
        let t = format!("{:?}", validar_chamadas(&errado, &carregar));
        assert!(
            t.contains("não usa a entrada txt (usa: lingua, texto, tom)"),
            "{t}"
        );
        assert!(t.contains("falta a entrada texto, obrigatória"), "{t}");
        assert!(format!(
            "{:?}",
            validar_chamadas(&chama("p", "sumiu", json!({})), &carregar)
        )
        .contains("não existe"));

        // a → b → a
        let a = chama("a", "b", json!({}));
        let b = chama("b", "a", json!({}));
        let (a2, b2) = (a.clone(), b.clone());
        let ciclo = move |id: &str| match id {
            "a" => Some(a2.clone()),
            "b" => Some(b2.clone()),
            _ => None,
        };
        let t = format!("{:?}", validar_chamadas(&a, &ciclo));
        assert!(t.contains("ciclo de chamadas: a → b"), "{t}");

        // n1 → n2 → n3 → n4 → n5: passa do máximo.
        let fundo = |id: &str| -> Option<Fluxo> {
            let n: usize = id.strip_prefix('n')?.parse().ok()?;
            Some(chama(id, &format!("n{}", n + 1), json!({})))
        };
        let t = format!("{:?}", validar_chamadas(&fundo("n1").unwrap(), &fundo));
        assert!(t.contains("fundas demais"), "{t}");
    }

    #[test]
    fn avisos_de_condicao_dizem_o_que_acontece() {
        let f = de(json!({"id": "c", "nome": "c", "nos": [
            {"id": "e", "tipo": "entrada"},
            {"id": "se", "tipo": "condicao", "config": {"expressao": "!entrada.x == 1"}},
            {"id": "s", "tipo": "saida"}
        ], "arestas": [{"de": "e", "para": "se"}, {"de": "se", "para": "s", "porta": "verdadeiro"}]}));
        assert!(validar(&f).is_empty());
        let a = avisos(&f);
        assert_eq!(a.len(), 1, "{a:?}");
        assert!(a[0].mensagem.contains("`!(entrada.x == 1)`"), "{a:?}");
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
