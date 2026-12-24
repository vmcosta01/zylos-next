//! Bancada de medição do motor local (item 68.1 do `docs/PLANO-100.md`, fase F68).
//!
//! Responde à pergunta que decide o resto da F68: *quantas palavras por segundo, e com que
//! qualidade, um modelo local roda neste PC sem a GPU?* Mede contra qualquer servidor
//! compatível com OpenAI (o `llama-server` do llama.cpp, Ollama, LM Studio), em stream.
//!
//! - [`leitura`]: parte pura que lê o stream e separa o tempo de **leitura da entrada**
//!   (prefill, o maior risco na CPU) do tempo de **geração**.
//! - [`medicao`]: manda o pedido; `cache_prompt: false` obriga o servidor a ler a entrada
//!   toda em cada rodada; o enchimento imita o contexto longo de um agente.
//! - [`corpus`]: corpus dourado em português com verificador automático (sem juiz por modelo).
//! - [`estatistica`]: mediana, intervalo por bootstrap, McNemar e alerta de piora acima de 2%
//!   (ideias do openset-llm, MIT).
//! - [`planejador`]: "cabe / não cabe" antes de baixar um modelo (fórmulas do llmfit, MIT).
//! - [`relatorio`]: junta as medidas num resumo e compara duas rodadas.

#![forbid(unsafe_code)]

pub mod alarme;
pub mod conversa_limpa;
pub mod corpus;
pub mod estatistica;
pub mod leitura;
pub mod medicao;
pub mod planejador;
pub mod relatorio;
pub mod segunda_pergunta;
