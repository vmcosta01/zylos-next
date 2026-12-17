<!-- modelo: claude-opus-5-5 -->
¦ use serde::{Deserialize, Serialize};¦ use serde_json::Value;
¦¦ #[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]¦ pub struct Tempos {
¦ ····pub ttft_ms: Option<f64>,
¦ ····pub total_ms: f64,
¦ ····pub tokens_entrada: Option<u64>,
¦ ····pub tokens_saida: Option<u64>,
¦ ····pub prefill_ms: Option<f64>,
¦ ····pub geracao_ms: Option<f64>,
¦ ····pub texto: String,
¦ ····pub raciocinio: String,
¦ }
¦
¦ fn taxa(tokens: Option<u64>, ms: Option<f64>) -> Option<f64> {
¦ ····let (tokens, ms) = (tokens?, ms?);
¦ ····if ms <= 0.0 {
¦ ·······None
¦ ····} else {
¦ ·······Some(tokens as f64 / (ms / 1000.0))
¦ ····}
¦ }
¦
¦ impl Tempos {
¦ ····/// tokens por segundo no prefill (None se faltar dado ou tempo não positivo)
¦ ····pub fn prefill_tok_s(&self) -> Option<f64> {
¦ ·······taxa(self.tokens_entrada, self.prefill_ms)
¦ ····}
¦ ····/// tokens por segundo na geração
¦ ····pub fn geracao_tok_s(&self) -> Option<f64> {
¦ ·······taxa(self.tokens_saida, self.geracao_ms)
¦ ····}
¦ }
¦
¦ pub struct Leitor {
¦ ····buffer: String,
¦ ····tempos: Tempos,
¦ ····viu_timings: bool,¦ }
¦
¦ impl Leitor {
¦ ····pub fn novo() -> Self {
¦ ·······Self {
¦ ···········buffer: String::new(),
¦ ···········tempos: Tempos::default(),
¦ ···········viu_timings: false,
¦ ·······}
¦ ····}
¦
¦ ····/// Junta pedaços de rede; processa só as linhas já completas (até "\n").
¦ ····pub fn alimentar(&mut self, pedaco: &str, agora_ms: f64) {
¦ ·······self.buffer.push_str(pedaco);
¦ ·······while let Some(fim) = self.buffer.find('\n') {
¦ ···········let linha = self.buffer[..fim].to_string();
¦ ···········self.buffer.drain(..=fim);
¦ ···········self.processar(&linha, agora_ms);
¦ ·······}
¦ ····}
¦
¦ ····pub fn terminar(mut self, agora_ms: f64) -> Tempos {
¦ ·······let total = agora_ms.max(0.0);
¦ ·······self.tempos.total_ms = total;
¦ ·······if !self.viu_timings {
¦ ···········self.tempos.prefill_ms = self.tempos.ttft_ms;
¦ ···········self.tempos.geracao_ms = match self.tempos.ttft_ms {
¦ ···············Some(ttft) => Some((total - ttft).max(0.0)),
¦ ···············None => Some(total),
¦ ···········};
¦ ·······}
¦ ·······self.tempos
¦ ····}
¦
¦ ····fn processar(&mut self, linha: &str, agora_ms: f64) {
¦ ·······let Ok(dado) = linha.trim().strip_prefix("data:").map(str::trim) else {
¦ ···········return; // comentário, linha vazia ou outro campo¦ ·······};
¦ ·······if dado.is_empty() || dado == "[DONE]" {
¦ ···········return;¦ ·······}
¦ ·······let Ok(valor) = serde_json::from_str::<Value>(dado) else {
¦ ···········return; // JSON malformado: ignora o pedaco¦ ·······};
¦ ·······if let Some(escolha) = valor.get("choices").and_then(|c| c.get(0)) {
¦ ···········let delta = escolha.get("delta").or_else(|| escolha.get("message"));
¦ ···········let texto = delta.and_then(|d| d.get("content")).and_then(Value::as_str).unwrap_or("");¦ ···········let raciocinio = delta
¦ ···············.and_then(|d| d.get("reasoning_content").or_else(|| d.get("reasoning")))
¦ ···············.and_then(Value::as_str)
¦ ···············.unwrap_or("");
¦ ···········if !texto.is_empty() {
¦ ···············self.tempos.texto.push_str(texto);
¦ ···········}
¦ ···········if !raciocinio.is_empty() {
¦ ···············self.tempos.raciocinio.push_str(raciocinio);
¦ ···········}
¦ ···········if self.tempos.ttft_ms.is_none() && (!texto.is_empty() || !raciocinio.is_empty()) {
¦ ···············self.tempos.ttft_ms = Some(agora_ms);
¦ ···········}
¦ ·······}
¦ ·······if let Some(uso) = valor.get("usage") {
¦ ···········if let Some(n) = uso.get("prompt_tokens").and_then(Value::as_u64) {
¦ ···············self.tempos.tokens_entrada = Some(n);
¦ ···········}
¦ ···········if let Some(n) = uso.get("completion_tokens").and_then(Value::as_u64) {
¦ ···············self.tempos.tokens_saida = Some(n);
¦ ···········}
¦ ·······}
¦ ·······if let Some(t) = valor.get("timings") {
¦ ···········if let Some(n) = t.get("prompt_n").and_then(Value::as_u64) {
¦ ···············self.tempos.tokens_entrada = Some(n);
¦ ···········}
¦ ···········if let Some(ms) = t.get("prompt_ms").and_then(Value::as_f64) {
¦ ···············self.tempos.prefill_ms = Some(ms);
¦ ···········}
¦ ···········if let Some(n) = t.get("predicted_n").and_then(Value::as_u64) {
¦ ···············self.tempos.tokens_saida = Some(n);
¦ ···········}
¦ ···········if let Some(ms) = t.get("predicted_ms").and_then(Value::as_f64) {
¦ ···············self.tempos.geracao_ms = Some(ms);
¦ ···········}
¦ ···········self.viu_timings = true; // o llama.cpp manda no resto
¦ ·······}
¦ ····}
¦ }

— claude-opus-5-5 via GhostCLI · entrada 913 / saída 6062 tokens
