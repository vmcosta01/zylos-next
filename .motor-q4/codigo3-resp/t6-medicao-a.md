<!-- modelo: gpt-6-astra -->
¦ //! `medicao.rs` — primeiro contato com a rede: o alvo medido, o corpo do pedido
¦ //! e o registro de cada medida (a função `medir` vem em seguida).
¦ use serde::{Deserialize, Serialize};
¦ use serde_json::json;
¦ 
¦ use crate::leitura::Tempos;
¦ ¦ /// Servidor de inferência: `endereco` é a base, o pedido vai em `{endereco}/chat/completions`.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Alvo {
¦ ····pub endereco: String,
¦ ····pub modelo: String,
¦ ····pub chave: Option<String>,¦ }
¦ 
¦ /// Uma rodada de medição: quanto foi enviado, quanto tempo levou e se a resposta bateu.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Medida {
¦ ····pub tarefa: String,
¦ ····pub categoria: String,¦ ····pub rodada: u32,
¦ ····pub aquecimento: bool,
¦ ····pub enchimento_tokens: usize,
¦ ····pub tempos: Tempos,
¦ ····pub acertou: bool,
¦ ····pub erro: Option<String>,
¦ }
¦ ¦ /// Contexto falso de conversa de agente, determinístico, ~4 caracteres por token.¦ /// Serve para encher o prompt sem depender de rede nem de estado externo.
¦ pub fn contexto_de_agente(tokens_aprox: usize) -> String {
¦ ····if tokens_aprox == 0 {
¦ ········return String::new();
¦ ····}
¦ ····let alvo = tokens_aprox * 4;
¦ ····let mut texto = String::from("### Conversa anterior, resumida automaticamente\n");
¦ ····let mut indice = 1usize;
¦ ····while texto.len() < alvo {
¦ ········texto.push_str(&format!(¦ ············"[{indice:02}] ferramenta `ferramenta_{indice:03}`: consulta o registro interno e devolve uma linha curta em português.\n"¦ ········));
¦ ········indice += 1;
¦ ····}
¦ ····texto.push_str("agente: li as mensagens antigas e mantenho o mesmo tom.\n");
¦ ····texto.push_str("usuário: continue de onde parou, sem repetir o que já foi dito.\n");
¦ ····texto.chars().take(alvo).collect()
¦ }
¦ 
¦ /// Monta o JSON enviado a cada rodada. O enchimento vem antes do system da tarefa e
¦ /// `cache_prompt: false` obriga o llama.cpp a reler a entrada inteira em cada rodada.
¦ pub fn corpo_do_pedido(alvo: &Alvo, tarefa: &Tarefa, enchimento: &str) -> serde_json::Value {
¦ ····let mut partes: Vec<&str> = Vec::new();¦ ····if !enchimento.is_empty() {
¦ ········partes.push(enchimento);
¦ ····}
¦ ····if let Some(sistema) = tarefa
¦ ········.sistema
¦ ········.as_deref()
¦ ········.filter(|texto| !texto.trim().is_empty())
¦ ····{
¦ ········partes.push(sistema);
¦ ····}
¦ ····let mut mensagens = Vec::with_capacity(2);
¦ ····if !partes.is_empty() {
¦ ········mensagens.push(json!({ "role": "system", "content": partes.join("\n\n") }));
¦ ····}
¦ ····mensagens.push(json!({ "role": "user", "content": tarefa.pedido }));¦ ····json!({
¦ ········"model": alvo.modelo,
¦ ········"messages": mensagens,
¦ ········"stream": true,
¦ ········"stream_options": { "include_usage": true },
¦ ········"temperature": 0,
¦ ········"seed": 7,
¦ ········"max_tokens": tarefa.max_tokens,
¦ ········"cache_prompt": false,
¦ ····})
¦ }

— gpt-6-astra via GhostCLI · entrada 1034 / saída 3978 tokens
