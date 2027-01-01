use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Tempos {
    pub ttft_ms: Option<f64>,
    pub total_ms: f64,
    pub tokens_entrada: Option<u64>,
    pub tokens_saida: Option<u64>,
    pub prefill_ms: Option<f64>,
    pub geracao_ms: Option<f64>,
    /// Tokens da entrada reaproveitados do cache do servidor (`timings.cache_n` do llama.cpp).
    #[serde(default)]
    pub tokens_cache: Option<u64>,
    pub texto: String,
    pub raciocinio: String,
    /// Erro que o próprio servidor mandou no fluxo (`{"error": ...}`).
    #[serde(default)]
    pub erro_servidor: Option<String>,
}

fn taxa(tokens: Option<u64>, ms: Option<f64>) -> Option<f64> {
    let (tokens, ms) = (tokens?, ms?);
    if ms <= 0.0 {
        None
    } else {
        Some(tokens as f64 / (ms / 1000.0))
    }
}

impl Tempos {
    /// tokens por segundo no prefill (None se faltar dado ou tempo não positivo)
    pub fn prefill_tok_s(&self) -> Option<f64> {
        taxa(self.tokens_entrada, self.prefill_ms)
    }
    /// tokens por segundo na geração
    pub fn geracao_tok_s(&self) -> Option<f64> {
        taxa(self.tokens_saida, self.geracao_ms)
    }
}

pub struct Leitor {
    buffer: String,
    tempos: Tempos,
    viu_timings: bool,
}

impl Leitor {
    pub fn novo() -> Self {
        Self {
            buffer: String::new(),
            tempos: Tempos::default(),
            viu_timings: false,
        }
    }

    /// Junta pedaços de rede; processa só as linhas já completas (até "\n").
    pub fn alimentar(&mut self, pedaco: &str, agora_ms: f64) {
        self.buffer.push_str(pedaco);
        while let Some(fim) = self.buffer.find('\n') {
            let linha = self.buffer[..fim].to_string();
            self.buffer.drain(..=fim);
            self.processar(&linha, agora_ms);
        }
    }

    pub fn terminar(mut self, agora_ms: f64) -> Tempos {
        // a última linha pode chegar sem "\n" final: processa o que sobrou
        let resto = std::mem::take(&mut self.buffer);
        if !resto.trim().is_empty() {
            self.processar(&resto, agora_ms);
        }
        let total = agora_ms.max(0.0);
        self.tempos.total_ms = total;
        if !self.viu_timings {
            self.tempos.prefill_ms = self.tempos.ttft_ms;
            self.tempos.geracao_ms = match self.tempos.ttft_ms {
                Some(ttft) => Some((total - ttft).max(0.0)),
                None => Some(total),
            };
        }
        self.tempos
    }

    fn processar(&mut self, linha: &str, agora_ms: f64) {
        let Some(dado) = linha.trim().strip_prefix("data:").map(str::trim) else {
            return; // comentário, linha vazia ou outro campo
        };
        if dado.is_empty() || dado == "[DONE]" {
            return;
        }
        let Ok(valor) = serde_json::from_str::<Value>(dado) else {
            return; // JSON malformado: ignora o pedaco
        };
        if let Some(erro) = valor.get("error") {
            if self.tempos.erro_servidor.is_none() {
                let texto = erro
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| erro.to_string());
                self.tempos.erro_servidor = Some(texto);
            }
        }
        if let Some(escolha) = valor.get("choices").and_then(|c| c.get(0)) {
            let delta = escolha
                .get("delta")
                .filter(|d| d.is_object())
                .or_else(|| escolha.get("message"));
            let texto = delta
                .and_then(|d| d.get("content"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let raciocinio = delta
                .and_then(|d| d.get("reasoning_content").or_else(|| d.get("reasoning")))
                .and_then(Value::as_str)
                .unwrap_or("");
            if !texto.is_empty() {
                self.tempos.texto.push_str(texto);
            }
            if !raciocinio.is_empty() {
                self.tempos.raciocinio.push_str(raciocinio);
            }
            if self.tempos.ttft_ms.is_none() && (!texto.is_empty() || !raciocinio.is_empty()) {
                self.tempos.ttft_ms = Some(agora_ms);
            }
        }
        if let Some(uso) = valor.get("usage") {
            if let Some(n) = uso.get("prompt_tokens").and_then(Value::as_u64) {
                self.tempos.tokens_entrada = Some(n);
            }
            if let Some(n) = uso.get("completion_tokens").and_then(Value::as_u64) {
                self.tempos.tokens_saida = Some(n);
            }
        }
        if let Some(t) = valor.get("timings") {
            if let Some(n) = t.get("prompt_n").and_then(Value::as_u64) {
                self.tempos.tokens_entrada = Some(n);
            }
            if let Some(n) = t.get("cache_n").and_then(Value::as_u64) {
                self.tempos.tokens_cache = Some(n);
            }
            if let Some(ms) = t.get("prompt_ms").and_then(Value::as_f64) {
                self.tempos.prefill_ms = Some(ms);
                self.viu_timings = true; // o llama.cpp manda no resto
            }
            if let Some(n) = t.get("predicted_n").and_then(Value::as_u64) {
                self.tempos.tokens_saida = Some(n);
            }
            if let Some(ms) = t.get("predicted_ms").and_then(Value::as_f64) {
                self.tempos.geracao_ms = Some(ms);
                self.viu_timings = true;
            }
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*;

    fn quase(obtido: Option<f64>, esperado: f64) {
        let valor = obtido.unwrap_or(f64::NAN);
        assert!(
            (valor - esperado).abs() < 1e-9,
            "esperado {esperado}, veio {obtido:?}"
        );
    }

    #[test]
    fn tres_pedacos_com_linha_cortada_e_usage() {
        let mut leitor = Leitor::novo();
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"Olá\"}}]}\n",
            100.0,
        );
        leitor.alimentar("data: {\"choices\":[{\"delta\":{\"cont", 140.0);
        leitor.alimentar(
  "ent\":\" mundo\"}}]}\ndata: [DONE]\n\ndata: {\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":5}}\n",
300.0,
);
        let t = leitor.terminar(300.0);
        assert_eq!(t.texto, "Olá mundo");
        assert_eq!(t.raciocinio, "");
        assert_eq!(t.ttft_ms, Some(100.0));
        assert_eq!(t.total_ms, 300.0);
        assert_eq!(t.tokens_entrada, Some(7));
        assert_eq!(t.tokens_saida, Some(5));
        assert_eq!(t.prefill_ms, Some(100.0));
        assert_eq!(t.geracao_ms, Some(200.0));
        quase(t.prefill_tok_s(), 70.0);
        quase(t.geracao_tok_s(), 25.0);
    }

    #[test]
    fn timings_do_llama_cpp_manda() {
        let mut leitor = Leitor::novo();
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"oi\"}}]}\n",
            50.0,
        );
        leitor.alimentar(
"data: {\"timings\":{\"prompt_n\":12,\"prompt_ms\":240.0,\"predicted_n\":6,\"predicted_ms\":300.0},\"usage\":{\"prompt_tokens\":99,\"completion_tokens\":99}}\n",
  400.0,
);
        let t = leitor.terminar(400.0);
        assert_eq!(t.texto, "oi");
        assert_eq!(t.ttft_ms, Some(50.0));
        assert_eq!(t.tokens_entrada, Some(12));
        assert_eq!(t.tokens_saida, Some(6));
        assert_eq!(t.prefill_ms, Some(240.0));
        assert_eq!(t.geracao_ms, Some(300.0));
        assert_eq!(t.total_ms, 400.0);
        quase(t.prefill_tok_s(), 50.0);
        quase(t.geracao_tok_s(), 20.0);
    }

    #[test]
    fn raciocinio_separa_do_texto() {
        let mut leitor = Leitor::novo();
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"pensando\"}}]}\n",
            80.0,
        );
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"reasoning\":\" rápido\"}}]}\n",
            90.0,
        );
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"resposta\"}}]}\n",
            120.0,
        );
        let t = leitor.terminar(120.0);
        assert_eq!(t.raciocinio, "pensando rápido");
        assert_eq!(t.texto, "resposta");
        assert_eq!(t.ttft_ms, Some(80.0));
        assert_eq!(t.geracao_ms, Some(40.0));
    }

    #[test]
    fn sem_conteudo_nao_ha_ttft_nem_taxas() {
        let mut leitor = Leitor::novo();
        leitor.alimentar("data: {\"usage\":{\"prompt_tokens\":3}}\n", 250.0);
        let t = leitor.terminar(250.0);
        assert_eq!(t.ttft_ms, None);
        assert_eq!(t.texto, "");
        assert!(t.prefill_tok_s().is_none());
        assert!(t.geracao_tok_s().is_none());
    }

    #[test]
    fn done_e_comentarios_sao_ignorados() {
        let mut leitor = Leitor::novo();
        leitor.alimentar(": keep-alive\n\ndata: [DONE]\n", 10.0);
        leitor.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"fim\"}}]}\ndata: [DONE]\n",
            30.0,
        );
        let t = leitor.terminar(30.0);
        assert_eq!(t.texto, "fim");
        assert_eq!(t.ttft_ms, Some(30.0));
        assert_eq!(t.total_ms, 30.0);
        assert!(t.geracao_tok_s().is_none());
    }

    #[test]
    fn taxas_none_com_ms_nao_positivo() {
        let base = Tempos {
            tokens_entrada: Some(4),
            tokens_saida: Some(2),
            prefill_ms: Some(1000.0),
            geracao_ms: Some(1000.0),
            ..Tempos::default()
        };
        let prefill_zero = Tempos {
            prefill_ms: Some(0.0),
            ..base.clone()
        };
        assert!(prefill_zero.prefill_tok_s().is_none());
        assert!(prefill_zero.geracao_tok_s().is_some());
        let geracao_negativa = Tempos {
            geracao_ms: Some(-1.0),
            ..base
        };
        assert!(geracao_negativa.geracao_tok_s().is_none());
        assert!(geracao_negativa.prefill_tok_s().is_some());
    }

    #[test]
    fn ultima_linha_sem_quebra_e_lida_no_fim() {
        let mut l = Leitor::novo();
        l.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"oi\"}}]}\n",
            10.0,
        );
        l.alimentar("data: {\"usage\":{\"completion_tokens\":7}}", 20.0);
        let t = l.terminar(30.0);
        assert_eq!(t.tokens_saida, Some(7));
        assert_eq!(t.texto, "oi");
    }

    #[test]
    fn timings_vazio_nao_desliga_o_calculo_pelo_relogio() {
        let mut l = Leitor::novo();
        l.alimentar(
            "data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}],\"timings\":{}}\n",
            100.0,
        );
        let t = l.terminar(300.0);
        assert_eq!(t.prefill_ms, Some(100.0));
        assert_eq!(t.geracao_ms, Some(200.0));
    }

    #[test]
    fn erro_do_servidor_fica_guardado() {
        let mut l = Leitor::novo();
        l.alimentar("data: {\"error\":{\"message\":\"sem memoria\"}}\n", 5.0);
        let t = l.terminar(6.0);
        assert_eq!(t.erro_servidor.as_deref(), Some("sem memoria"));
    }
}
