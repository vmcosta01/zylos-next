//! O fluxo do zylos do jeito que um cliente AG-UI 1.0 espera (F78.5).
//!
//! O [`crate::agui`] fala AG-UI, mas conta pausa, cancelamento e subagente em eventos próprios
//! (`CUSTOM zylos.*`). No protocolo 1.0 a execução que pausa **acaba o fluxo** com
//! `RUN_FINISHED` e `outcome: interrupt`, e continuar é um pedido novo com `resume`. Este
//! módulo soma os eventos oficiais aos que já saem; os do zylos continuam iguais.
//!
//! Formato dos eventos: `@ag-ui/core` 1.0 (MIT, github.com/ag-ui-protocol/ag-ui).

use serde_json::{json, Value};

pub const VERSAO: &str = "1.0";

/// Traduz um fluxo, evento a evento, com o `threadId` e o `runId` que o cliente mandou.
pub struct Tradutor {
    thread: String,
    run: String,
    provedor: String,
    modelo: String,
    passo: Option<String>,
    gasto: Value,
    /// O gasto de antes da retomada: cada pedido do cliente conta só o seu.
    gasto_anterior: Value,
    /// Subagentes que ainda não acabaram.
    subagentes: Vec<Subagente>,
    terminou: bool,
}

#[derive(Clone)]
struct Subagente {
    chamada: String,
    execucao: String,
    perfil: String,
}

impl Subagente {
    fn comecou(&self) -> Value {
        json!({
            "type": "SUBAGENT_STARTED",
            "subagentRunId": self.execucao,
            "name": self.perfil,
            "parentToolCallId": self.chamada,
        })
    }

    fn acabou(&self, falhou: bool) -> Value {
        if falhou {
            return json!({
                "type": "SUBAGENT_ERROR",
                "subagentRunId": self.execucao,
                "message": "o subagente falhou",
            });
        }
        json!({
            "type": "SUBAGENT_FINISHED",
            "subagentRunId": self.execucao,
            "outcome": {"type": "success"},
        })
    }

    fn suspenso(&self) -> Value {
        json!({
            "type": "SUBAGENT_FINISHED",
            "subagentRunId": self.execucao,
            "outcome": {"type": "suspended"},
        })
    }
}

fn texto<'a>(v: &'a Value, campo: &str) -> &'a str {
    v[campo].as_str().unwrap_or_default()
}

impl Tradutor {
    pub fn novo(thread: &str, run: &str) -> Self {
        Self {
            thread: thread.into(),
            run: run.into(),
            provedor: String::new(),
            modelo: String::new(),
            passo: None,
            gasto: Value::Null,
            gasto_anterior: Value::Null,
            subagentes: Vec::new(),
            terminou: false,
        }
    }

    /// Retoma o que `anteriores` (os eventos até a pausa) deixou aberto. Devolve também os
    /// primeiros eventos do fluxo novo: o começo e os subagentes que continuam.
    pub fn retomado(thread: &str, run: &str, anteriores: &[Value]) -> (Self, Vec<Value>) {
        let mut t = Self::novo(thread, run);
        for ev in anteriores {
            match texto(ev, "type") {
                "STATE_DELTA" => t.anotar_gasto(ev),
                "CUSTOM" => {
                    t.acompanhar_subagentes(ev);
                }
                _ => {}
            }
        }
        t.gasto_anterior = t.gasto.clone();
        let mut inicio = vec![json!({
            "type": "RUN_STARTED",
            "threadId": thread,
            "runId": run,
            "protocolVersion": VERSAO,
        })];
        inicio.extend(t.subagentes.iter().map(Subagente::comecou));
        (t, inicio)
    }

    /// O modelo que está respondendo, para o uso de tokens.
    pub fn usar_modelo(&mut self, provedor: &str, modelo: &str) {
        self.provedor = provedor.into();
        self.modelo = modelo.into();
    }

    pub fn tem_subagente(&self) -> bool {
        !self.subagentes.is_empty()
    }

    pub fn terminou(&self) -> bool {
        self.terminou
    }

    /// `posicao` é o número do evento no fluxo da execução; entra no id da pausa.
    pub fn traduzir(&mut self, posicao: usize, mut ev: Value) -> Vec<Value> {
        if self.terminou {
            return Vec::new();
        }
        let hora = ev["timestamp"].clone();
        let mut novos = Vec::new();
        match texto(&ev, "type") {
            "RUN_STARTED" => {
                ev["threadId"] = json!(self.thread);
                ev["runId"] = json!(self.run);
                ev["protocolVersion"] = json!(VERSAO);
            }
            "STEP_STARTED" => self.passo = ev["stepName"].as_str().map(str::to_string),
            // A pausa já fechou o passo do pedido anterior.
            "STEP_FINISHED" if self.passo.take().is_none() => return Vec::new(),
            "STATE_DELTA" => self.anotar_gasto(&ev),
            "CUSTOM" => novos = self.oficiais(posicao, &ev),
            "RUN_FINISHED" => {
                novos = self.suspender_subagentes();
                novos.push(self.fim(json!({"type": "success"}), Some(ev["result"].take())));
                return com_hora(novos, &hora);
            }
            "RUN_ERROR" if ev["code"] == "cancelada" => {
                novos = self.suspender_subagentes();
                novos.push(self.fim(json!({"type": "cancelled"}), None));
                return com_hora(novos, &hora);
            }
            "RUN_ERROR" => {
                self.por_uso(&mut ev);
                self.terminou = true;
            }
            _ => {}
        }
        novos.insert(0, ev);
        com_hora(novos, &hora)
    }

    fn anotar_gasto(&mut self, ev: &Value) {
        let mudancas = ev["delta"].as_array().into_iter().flatten();
        if let Some(m) = mudancas.filter(|m| m["path"] == "/gasto").last() {
            self.gasto = m["value"].clone();
        }
    }

    /// Os eventos oficiais que acompanham um evento próprio do zylos.
    fn oficiais(&mut self, posicao: usize, ev: &Value) -> Vec<Value> {
        match pausa(texto(&ev["value"], "execucaoId"), posicao, posicao, ev) {
            Some(p) => self.pausar(p),
            None => self.acompanhar_subagentes(ev),
        }
    }

    fn acompanhar_subagentes(&mut self, ev: &Value) -> Vec<Value> {
        let valor = &ev["value"];
        let chamada = texto(valor, "toolCallId");
        match texto(ev, "name") {
            "zylos.delegou" => {
                let novo = Subagente {
                    chamada: chamada.into(),
                    execucao: texto(valor, "execucaoId").into(),
                    perfil: valor["perfil"].as_str().unwrap_or("subagente").into(),
                };
                let ev = novo.comecou();
                self.subagentes.push(novo);
                vec![ev]
            }
            "zylos.resultado_ferramenta" => {
                let falhou = valor["erro"] == true;
                self.subagentes
                    .extract_if(.., |s| s.chamada == chamada)
                    .map(|s| s.acabou(falhou))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Acaba o fluxo por uma pausa feita com [`pausa`].
    pub fn pausar(&mut self, pausa: Value) -> Vec<Value> {
        let mut v = Vec::new();
        if let Some(p) = self.passo.take() {
            v.push(json!({"type": "STEP_FINISHED", "stepName": p}));
        }
        v.extend(self.suspender_subagentes());
        v.push(self.fim(json!({"type": "interrupt", "interrupts": [pausa]}), None));
        v
    }

    fn suspender_subagentes(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.subagentes)
            .iter()
            .map(Subagente::suspenso)
            .collect()
    }

    fn fim(&mut self, resultado: Value, retorno: Option<Value>) -> Value {
        self.terminou = true;
        let mut ev = json!({
            "type": "RUN_FINISHED",
            "threadId": self.thread,
            "runId": self.run,
            "outcome": resultado,
        });
        if let Some(r) = retorno.filter(|r| !r.is_null()) {
            ev["result"] = r;
        }
        self.por_uso(&mut ev);
        ev
    }

    fn por_uso(&self, ev: &mut Value) {
        let n = |campo: &str| {
            let ate = |g: &Value| g[campo].as_u64().unwrap_or(0);
            ate(&self.gasto).saturating_sub(ate(&self.gasto_anterior))
        };
        let (entrada, saida) = (n("tokens_entrada_total"), n("tokens_saida"));
        if entrada + saida == 0 {
            return;
        }
        ev["usage"] = json!([{
            "provider": self.provedor,
            "model": self.modelo,
            "inputTokens": entrada,
            "outputTokens": saida,
            "totalTokens": entrada + saida,
            "cachedInputTokens": n("tokens_cache_lido"),
            "cacheWriteInputTokens": n("tokens_cache_escrito"),
        }]);
    }
}

fn com_hora(mut eventos: Vec<Value>, hora: &Value) -> Vec<Value> {
    if !hora.is_null() {
        for ev in &mut eventos {
            ev["timestamp"] = hora.clone();
        }
    }
    eventos
}

/// Onde a execução parou: a raiz (a do fluxo do cliente), de que evento dela continuar e a
/// posição do evento de pausa em quem espera (a raiz ou um subagente). A posição torna a
/// pausa única: responder a uma pausa velha não aprova a de agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdDaPausa {
    pub raiz: String,
    pub desde: usize,
    pub marca: usize,
}

impl std::fmt::Display for IdDaPausa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.raiz, self.desde, self.marca)
    }
}

impl std::str::FromStr for IdDaPausa {
    type Err = String;

    fn from_str(id: &str) -> Result<Self, String> {
        let ler = || {
            let mut partes = id.rsplitn(3, ':');
            let marca = partes.next()?.parse().ok()?;
            let desde = partes.next()?.parse().ok()?;
            let raiz = partes.next()?.to_string();
            Some(Self { raiz, desde, marca })
        };
        ler().ok_or_else(|| format!("pausa desconhecida: {id}"))
    }
}

/// `true` se o evento é o pedido de aprovação ou a pergunta que parou a execução.
pub fn e_pausa(ev: &Value) -> bool {
    matches!(
        texto(ev, "name"),
        "zylos.aprovacao_pendente" | "zylos.pergunta"
    )
}

/// O `Interrupt` de um evento de pausa; `None` para qualquer outro evento.
pub fn pausa(raiz: &str, desde: usize, marca: usize, ev: &Value) -> Option<Value> {
    if !e_pausa(ev) {
        return None;
    }
    let valor = &ev["value"];
    let mut pausa = if texto(ev, "name") == "zylos.pergunta" {
        de_pergunta(valor)
    } else {
        de_aprovacao(valor)
    };
    let id = IdDaPausa {
        raiz: raiz.into(),
        desde,
        marca,
    };
    pausa["id"] = json!(id.to_string());
    let quem = texto(valor, "execucaoId");
    if quem != raiz {
        pausa["subagentRunId"] = json!(quem);
    }
    Some(pausa)
}

/// Uma pausa só para o lote: no zylos a decisão vale para todas as chamadas pendentes.
fn de_aprovacao(valor: &Value) -> Value {
    let chamadas = valor["chamadas"].as_array().map_or(&[][..], Vec::as_slice);
    let nomes: Vec<&str> = chamadas.iter().filter_map(|c| c["nome"].as_str()).collect();
    let ids: Vec<&str> = chamadas.iter().filter_map(|c| c["id"].as_str()).collect();
    let mut pausa = json!({
        "reason": "tool_call",
        "message": format!("Aprovar: {}", nomes.join(", ")),
        "responseSchema": {
            "type": "object",
            "properties": {"approved": {"type": "boolean"}, "reason": {"type": "string"}},
            "required": ["approved"],
        },
        "metadata": {"zylos": {"chamadas": ids}},
    });
    if let Some(id) = ids.first() {
        pausa["toolCallId"] = json!(id);
    }
    pausa
}

fn de_pergunta(valor: &Value) -> Value {
    let mut resposta = json!({"type": "string"});
    if valor["opcoes"].as_array().is_some_and(|o| !o.is_empty()) {
        // Sugestões, não uma lista fechada: o zylos aceita outra resposta.
        resposta["examples"] = valor["opcoes"].clone();
    }
    json!({
        "reason": "input_required",
        "message": texto(valor, "pergunta"),
        "responseSchema": {
            "type": "object",
            "properties": {"answer": resposta},
            "required": ["answer"],
        },
    })
}

/// O que a pessoa respondeu a uma pausa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resposta {
    Aprovar,
    Negar(Option<String>),
    Responder(String),
}

/// Lê uma entrada de `resume`. `pergunta`: a execução espera um texto, não uma aprovação.
/// Resposta incompleta é erro: nada é aprovado por falta de informação.
pub fn ler_resposta(entrada: &Value, pergunta: bool) -> Result<Resposta, String> {
    let dados = &entrada["payload"];
    match texto(entrada, "status") {
        "cancelled" => return Ok(Resposta::Negar(None)),
        "resolved" => {}
        outro => return Err(format!("status de retomada desconhecido: \"{outro}\"")),
    }
    if pergunta {
        let resposta = dados.as_str().or(dados["answer"].as_str());
        return resposta
            .filter(|r| !r.trim().is_empty())
            .map(|r| Resposta::Responder(r.to_string()))
            .ok_or_else(|| "a resposta (payload.answer) veio vazia".to_string());
    }
    match dados.as_bool().or(dados["approved"].as_bool()) {
        Some(true) => Ok(Resposta::Aprovar),
        Some(false) => Ok(Resposta::Negar(
            dados["reason"].as_str().map(str::to_string),
        )),
        None => Err("diga payload.approved: true ou false".to_string()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tradutor() -> Tradutor {
        Tradutor::novo("t1", "r1")
    }

    fn tipos(v: &[Value]) -> Vec<&str> {
        v.iter().map(|e| texto(e, "type")).collect()
    }

    fn custom(nome: &str, valor: Value) -> Value {
        json!({"type": "CUSTOM", "name": nome, "value": valor, "timestamp": 7})
    }

    #[test]
    fn aprovacao_pausa_e_acaba_o_fluxo() {
        let mut t = tradutor();
        t.traduzir(1, json!({"type": "STEP_STARTED", "stepName": "passo 1"}));
        t.traduzir(
            2,
            json!({"type": "STATE_DELTA", "delta": [{"op": "replace", "path": "/gasto",
                "value": {"tokens_entrada_total": 10, "tokens_saida": 4}}]}),
        );
        let v = t.traduzir(
            3,
            custom(
                "zylos.aprovacao_pendente",
                json!({"execucaoId": "e1", "chamadas": [{"id": "c1", "nome": "terminal.executar"}]}),
            ),
        );
        assert_eq!(tipos(&v), ["CUSTOM", "STEP_FINISHED", "RUN_FINISHED"]);
        let fim = &v[2];
        assert_eq!(fim["runId"], "r1");
        assert_eq!(fim["timestamp"], 7);
        assert_eq!(fim["usage"][0]["totalTokens"], 14);
        let pausa = &fim["outcome"]["interrupts"][0];
        assert_eq!(pausa["id"], "e1:3:3");
        assert_eq!(pausa["toolCallId"], "c1");
        assert_eq!(pausa["message"], "Aprovar: terminal.executar");
        assert!(t.terminou());
        assert!(t.traduzir(4, json!({"type": "STEP_STARTED"})).is_empty());
    }

    #[test]
    fn pergunta_leva_as_opcoes() {
        let v = tradutor().traduzir(
            5,
            custom(
                "zylos.pergunta",
                json!({"execucaoId": "e1", "pergunta": "Qual?", "opcoes": ["a", "b"]}),
            ),
        );
        let pausa = &v[1]["outcome"]["interrupts"][0];
        assert_eq!(pausa["reason"], "input_required");
        assert_eq!(
            pausa["responseSchema"]["properties"]["answer"]["examples"],
            json!(["a", "b"])
        );
    }

    #[test]
    fn cancelada_nao_e_erro_e_erro_continua_erro() {
        let v = tradutor().traduzir(1, json!({"type": "RUN_ERROR", "code": "cancelada"}));
        assert_eq!(tipos(&v), ["RUN_FINISHED"]);
        assert_eq!(v[0]["outcome"]["type"], "cancelled");
        let v = tradutor().traduzir(1, json!({"type": "RUN_ERROR", "code": "limite_passos"}));
        assert_eq!(tipos(&v), ["RUN_ERROR"]);
    }

    #[test]
    fn subagente_comeca_termina_e_fica_suspenso_na_pausa() {
        let abre = |c: &str, e: &str| {
            custom(
                "zylos.delegou",
                json!({"toolCallId": c, "execucaoId": e, "perfil": "leitor"}),
            )
        };
        let mut t = tradutor();
        let v = t.traduzir(1, abre("c1", "f1"));
        assert_eq!(tipos(&v), ["CUSTOM", "SUBAGENT_STARTED"]);
        assert_eq!(v[1]["name"], "leitor");
        let v = t.traduzir(
            2,
            custom(
                "zylos.resultado_ferramenta",
                json!({"toolCallId": "c1", "erro": false}),
            ),
        );
        assert_eq!(tipos(&v), ["CUSTOM", "SUBAGENT_FINISHED"]);
        t.traduzir(3, abre("c2", "f2"));
        let v = t.traduzir(4, custom("zylos.pergunta", json!({"execucaoId": "e1"})));
        assert_eq!(tipos(&v), ["CUSTOM", "SUBAGENT_FINISHED", "RUN_FINISHED"]);
        assert_eq!(v[1]["subagentRunId"], "f2");
        assert_eq!(v[1]["outcome"]["type"], "suspended");
    }

    #[test]
    fn nada_e_aprovado_por_falta_de_informacao() {
        let r = |status: &str, payload: Value| {
            ler_resposta(&json!({"status": status, "payload": payload}), false)
        };
        assert_eq!(
            r("resolved", json!({"approved": true})),
            Ok(Resposta::Aprovar)
        );
        assert_eq!(
            r("resolved", json!({"approved": false, "reason": "não"})),
            Ok(Resposta::Negar(Some("não".into())))
        );
        assert_eq!(
            r("cancelled", json!({"approved": true})),
            Ok(Resposta::Negar(None))
        );
        for ruim in [
            json!(null),
            json!({}),
            json!({"approved": "true"}),
            json!("sim"),
        ] {
            assert!(r("resolved", ruim).is_err());
        }
        assert!(r("talvez", json!(true)).is_err());
        let vazia = json!({"status": "resolved", "payload": {"answer": " "}});
        assert!(ler_resposta(&vazia, true).is_err());
    }

    #[test]
    fn retomada_conta_so_o_proprio_gasto_e_reabre_o_subagente() {
        let gasto = |n: u64| {
            json!({"type": "STATE_DELTA", "delta": [{"op": "replace", "path": "/gasto",
                "value": {"tokens_entrada_total": n, "tokens_saida": 1}}]})
        };
        let antes = [
            gasto(100),
            custom(
                "zylos.delegou",
                json!({"toolCallId": "c1", "execucaoId": "f1", "perfil": "leitor"}),
            ),
        ];
        let (mut t, inicio) = Tradutor::retomado("t1", "r2", &antes);
        assert_eq!(tipos(&inicio), ["RUN_STARTED", "SUBAGENT_STARTED"]);
        // O fim do passo que a pausa já tinha fechado não sai de novo.
        let v = t.traduzir(3, json!({"type": "STEP_FINISHED", "stepName": "passo 1"}));
        assert!(v.is_empty());
        t.traduzir(4, gasto(130));
        let v = t.traduzir(
            5,
            json!({"type": "RUN_FINISHED", "result": {"resposta": "ok"}}),
        );
        assert_eq!(v[1]["usage"][0]["inputTokens"], 30);
        assert_eq!(v[1]["result"]["resposta"], "ok");
    }

    #[test]
    fn id_da_pausa_vai_e_volta_e_diz_quem_pediu() {
        let ev = custom("zylos.pergunta", json!({"execucaoId": "filha"}));
        let p = pausa("mae", 4, 9, &ev).unwrap();
        assert_eq!(p["subagentRunId"], "filha");
        let id: IdDaPausa = texto(&p, "id").parse().unwrap();
        assert_eq!((id.raiz.as_str(), id.desde, id.marca), ("mae", 4, 9));
        assert!("mae:4".parse::<IdDaPausa>().is_err());
    }
}
