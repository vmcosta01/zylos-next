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
//!
//! Saber se uma mudança no motor piorou o modelo (F81):
//!
//! - [`captura`]: faz as mesmas perguntas ao servidor, guarda as 32 palavras mais prováveis de
//!   cada passo e repete cada pergunta depois de outras conversas ([`conversa_limpa`], 81.3).
//! - [`alarme`] e [`alarme_lote`]: comparam duas capturas palavra por palavra (81.2).
//! - [`autos`]: autos inventados e longos, para conferir a memória da conversa comprimida (68.9).
//! - [`rascunho`]: se o rascunho rápido piorou e se vale ligá-lo (81.5).
//!
//! Aprender sem se enganar (F84):
//!
//! - [`aula`] e [`conversa_qwen4`]: recusa exemplos de treino ruins antes de gastar horas (84.1).
//! - [`boletim`]: compara com a melhor nota que o modelo já teve em cada matéria (84.2).
//! - [`prova`] e [`margem`]: nota por matéria e quanto dela é sorte (84.3).
//! - [`correcoes`] e [`aprendizado`]: correções viram aula, com uma parte guardada para prova,
//!   e quem só decorou é reprovado (84.4).
//! - [`segredo`]: recusa a versão que decora frases do treino (84.5).
//! - [`freio`] e [`troca`]: espera depois de um treino que falha, e troca de versão que se
//!   conserta sozinha depois de uma queda (84.6).

#![forbid(unsafe_code)]

pub mod alarme;
pub mod alarme_lote;
pub mod aprendizado;
mod arquivo;
pub mod aula;
pub mod autos;
pub mod boletim;
pub mod captura;
pub mod conversa_limpa;
pub mod conversa_qwen4;
pub mod corpus;
pub mod correcoes;
pub mod estatistica;
pub mod freio;
pub mod leitura;
pub mod margem;
pub mod medicao;
pub mod planejador;
pub mod prova;
pub mod rascunho;
pub mod relatorio;
pub mod segredo;
pub mod segunda_pergunta;
pub mod troca;
