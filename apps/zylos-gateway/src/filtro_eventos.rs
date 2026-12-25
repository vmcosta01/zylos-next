//! Esconde os segredos conhecidos nos eventos que vão para a tela (F72.3), mesmo quando o
//! segredo chega partido em vários pedaços.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use zylos_egress::redator_fluxo::{esconder_json, RedatorFluxo};
use zylos_egress::varredura::Segredos;

/// Um fluxo aberto: o redator em andamento e o primeiro evento de conteúdo
/// daquele fluxo, para repetir o formato ao soltar o resto no fim.
struct Fluxo {
    redator: RedatorFluxo,
    modelo: Value,
}

pub(crate) struct FiltroEventos {
    segredos: Arc<Segredos>,
    fluxos: HashMap<String, Fluxo>,
}

impl FiltroEventos {
    pub fn novo(segredos: Arc<Segredos>) -> Self {
        Self {
            segredos,
            fluxos: HashMap::new(),
        }
    }

    /// Os segredos que este filtro esconde.
    pub fn segredos(&self) -> Arc<Segredos> {
        self.segredos.clone()
    }

    /// Passa a esconder também `valor` (um segredo guardado no meio da execução).
    pub fn esconder_tambem(&mut self, valor: &str) {
        Arc::make_mut(&mut self.segredos).acrescentar(valor);
    }

    pub fn filtrar(&mut self, novos: Vec<Value>) -> Vec<Value> {
        if self.segredos.is_empty() {
            return novos;
        }
        let mut saida = Vec::new();
        for evento in novos {
            self.processar(evento, &mut saida);
        }
        saida
    }

    // Chave do fluxo: tipo + id, para não misturar texto e ferramenta.
    fn chave(tipo: &str, id: &str) -> String {
        format!("{tipo}:{id}")
    }

    fn texto_de(evento: &Value, campo: &str) -> Option<String> {
        evento.get(campo).and_then(Value::as_str).map(str::to_owned)
    }

    // Pega o fluxo aberto, ou cria um novo guardando o modelo do evento.
    fn fluxo(&mut self, chave: &str, modelo: Value) -> &mut RedatorFluxo {
        &mut self
            .fluxos
            .entry(chave.to_owned())
            .or_insert_with(|| Fluxo {
                redator: RedatorFluxo::novo(Arc::clone(&self.segredos)),
                modelo,
            })
            .redator
    }

    // Solta o resto do fluxo e devolve o evento de conteúdo com o resto.
    fn soltar(&mut self, chave: &str, saida: &mut Vec<Value>) {
        let Some(mut fluxo) = self.fluxos.remove(chave) else {
            return;
        };
        let resto = fluxo.redator.terminar();
        if !resto.is_empty() {
            let mut evento = fluxo.modelo.clone();
            if let Some(texto) = evento.get_mut("delta") {
                *texto = json!(resto);
            } else if let Some(valor) = evento.get_mut("value") {
                if let Some(texto) = valor.get_mut("texto") {
                    *texto = json!(resto);
                }
            }
            saida.push(evento);
        }
    }

    fn processar(&mut self, evento: Value, saida: &mut Vec<Value>) {
        let Some(tipo) = Self::texto_de(&evento, "type") else {
            saida.push(evento);
            return;
        };
        match tipo.as_str() {
            "TEXT_MESSAGE_CONTENT" | "REASONING_MESSAGE_CONTENT" => {
                self.empurrar_delta(&tipo, "messageId", &evento, saida);
            }
            "TEXT_MESSAGE_END" | "REASONING_MESSAGE_END" => {
                if let Some(id) = Self::texto_de(&evento, "messageId") {
                    let chave = Self::chave(&tipo.replace("_END", "_CONTENT"), &id);
                    self.soltar(&chave, saida);
                }
                saida.push(evento);
            }
            "TOOL_CALL_ARGS" => {
                self.empurrar_delta(&tipo, "toolCallId", &evento, saida);
            }
            "TOOL_CALL_END" => {
                if let Some(id) = Self::texto_de(&evento, "toolCallId") {
                    self.soltar(&Self::chave("TOOL_CALL_ARGS", &id), saida);
                }
                saida.push(evento);
            }
            "CUSTOM" => {
                if self.empurrar_progresso(&evento, saida) {
                    return;
                }
                let mut evento = evento;
                esconder_json(&mut evento, &self.segredos);
                saida.push(evento);
            }
            "TOOL_CALL_RESULT" => {
                if let Some(id) = Self::texto_de(&evento, "toolCallId") {
                    self.soltar(&Self::chave("zylos.progresso", &id), saida);
                }
                let mut evento = evento;
                esconder_json(&mut evento, &self.segredos);
                saida.push(evento);
            }
            "RUN_FINISHED" | "RUN_ERROR" => {
                let mut evento = evento;
                esconder_json(&mut evento, &self.segredos);
                let mut chaves: Vec<String> = self.fluxos.keys().cloned().collect();
                chaves.sort();
                for chave in chaves {
                    self.soltar(&chave, saida);
                }
                saida.push(evento);
            }
            _ => {
                let mut evento = evento;
                esconder_json(&mut evento, &self.segredos);
                saida.push(evento);
            }
        }
    }

    // Empurra o `delta` de um evento de conteúdo para o fluxo do tipo/id e, se sobrar
    // texto filtrado, devolve o evento com o `delta` trocado.
    fn empurrar_delta(
        &mut self,
        tipo: &str,
        campo_id: &str,
        evento: &Value,
        saida: &mut Vec<Value>,
    ) {
        let Some(id) = Self::texto_de(evento, campo_id) else {
            saida.push(evento.clone());
            return;
        };
        let chave = Self::chave(tipo, &id);
        let texto = Self::texto_de(evento, "delta").unwrap_or_default();
        let filtrado = self.fluxo(&chave, evento.clone()).empurrar(&texto);
        if !filtrado.is_empty() {
            let mut evento = evento.clone();
            evento["delta"] = json!(filtrado);
            saida.push(evento);
        }
    }

    // Empurra o `texto` de um `CUSTOM` de progresso para o fluxo dele. Devolve `true`
    // quando o evento era de progresso (consumido, com ou sem saída), `false` caso contrário.
    fn empurrar_progresso(&mut self, evento: &Value, saida: &mut Vec<Value>) -> bool {
        if evento.get("name").and_then(Value::as_str) != Some("zylos.progresso") {
            return false;
        }
        let Some(id) = evento
            .get("value")
            .and_then(|v| v.get("toolCallId"))
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return false;
        };
        let chave = Self::chave("zylos.progresso", &id);
        let texto = evento
            .get("value")
            .and_then(|v| v.get("texto"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let filtrado = self.fluxo(&chave, evento.clone()).empurrar(&texto);
        if !filtrado.is_empty() {
            let mut evento = evento.clone();
            if let Some(valor) = evento.get_mut("value") {
                valor["texto"] = json!(filtrado);
            }
            saida.push(evento);
        }
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn segredos_com(valor: &str) -> Arc<Segredos> {
        let mut segredos = Segredos::default();
        segredos.acrescentar(valor);
        Arc::new(segredos)
    }

    #[test]
    fn segredo_partido_em_dois_deltas() {
        let segredos = segredos_com("segredo-123");
        let mut filtro = FiltroEventos::novo(Arc::clone(&segredos));
        let saida = filtro.filtrar(vec![
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "o segredo-"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "123 aparece"}),
        ]);
        let junto: String = saida
            .iter()
            .filter_map(|e| e.get("delta").and_then(Value::as_str))
            .collect();
        assert!(!junto.contains("segredo-123"));
        assert!(junto.contains("aparece"));
    }

    #[test]
    fn resto_sai_antes_do_end() {
        let segredos = segredos_com("abcdefgh");
        let mut filtro = FiltroEventos::novo(Arc::clone(&segredos));
        let saida = filtro.filtrar(vec![
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "abcdefgh"}),
            json!({"type": "TEXT_MESSAGE_END", "messageId": "m1"}),
        ]);
        assert_eq!(saida.len(), 2);
        assert_eq!(saida[0]["type"], "TEXT_MESSAGE_CONTENT");
        assert_eq!(saida[1]["type"], "TEXT_MESSAGE_END");
    }

    #[test]
    fn argumento_de_ferramenta_partido() {
        let segredos = segredos_com("token-999");
        let mut filtro = FiltroEventos::novo(Arc::clone(&segredos));
        let saida = filtro.filtrar(vec![
            json!({"type": "TOOL_CALL_ARGS", "toolCallId": "t1", "delta": "{\"k\": \"tok"}),
            json!({"type": "TOOL_CALL_ARGS", "toolCallId": "t1", "delta": "en-99\"}"}),
            json!({"type": "TOOL_CALL_END", "toolCallId": "t1"}),
        ]);
        let junto: String = saida
            .iter()
            .filter_map(|e| e.get("delta").and_then(Value::as_str))
            .collect();
        assert!(!junto.contains("token-999"));
        assert_eq!(saida.last().unwrap()["type"], "TOOL_CALL_END");
    }

    #[test]
    fn progresso_solta_no_resultado() {
        let segredos = segredos_com("chave-77");
        let mut filtro = FiltroEventos::novo(Arc::clone(&segredos));
        let saida = filtro.filtrar(vec![
json!({"type": "CUSTOM", "name": "zylos.progresso", "value": {"toolCallId": "t1", "texto": "chave-77"}}),
json!({"type": "TOOL_CALL_RESULT", "toolCallId": "t1", "content": "ok"}),
]);
        assert_eq!(saida.last().unwrap()["type"], "TOOL_CALL_RESULT");
        for evento in &saida {
            assert!(!evento.to_string().contains("chave-77"));
        }
    }

    #[test]
    fn snapshot_com_segredo_aninhado() {
        let segredos = segredos_com("senha-11");
        let mut filtro = FiltroEventos::novo(Arc::clone(&segredos));
        let saida = filtro.filtrar(vec![
            json!({"type": "STATE_SNAPSHOT", "snapshot": {"a": {"b": "senha-11"}}}),
        ]);
        assert!(!saida[0].to_string().contains("senha-11"));
    }

    #[test]
    fn sem_segredos_nada_muda() {
        let segredos = Arc::new(Segredos::default());
        let mut filtro = FiltroEventos::novo(segredos);
        let eventos =
            vec![json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "oi"})];
        assert_eq!(filtro.filtrar(eventos.clone()), eventos);
    }
}
