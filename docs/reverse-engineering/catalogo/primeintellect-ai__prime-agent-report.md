> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# primeintellect-ai/prime-agent — relatório espectro

## Veredito (uma frase)
É um port Rust fiel e testado de um harness de agente TypeScript maduro (loop com filas de steering, daemon com supervisor e worker por sessão, camada de provedores multi-nuvem com reparo de stream/JSON, CLI com ACP/A2A/RPC), exatamente a peça que o F36 do zylos quer reproduzir — não um esqueleto.

## O que o repositório faz de verdade (lido no código)

1. **Loop de agente com filas de steering/follow-up em dois modos** (`All` drena tudo, `OneAtATime` é o padrão e drena um lote por vez), com `remove_where` por predicado e batches de mensagens — `crates/pa-agent/src/agent.rs`, `PendingMessageQueue`/`QueueMode`.
2. **Ciclo de run com abort e guard de encerramento**: `AbortController`/`AbortSignal` próprios (em `crates/pa-agent/src/abort.rs`), hooks `before_tool_call`/`after_tool_call`, `should_stop_before/after_turn`, `transform_context`, heartbeat de ferramenta (`ToolProgressCadence`, 60s padrão) — `crates/pa-agent/src/agent.rs`, `AgentOptions`.
3. **Eventos reduzidos em estado e difundidos a ouvintes por ordem de inscrição**, com `Subscription::unsubscribe` explícito (o drop não desinscreve) e transform de `MessageEnd` antes de entrar no estado — `crates/pa-agent/src/agent.rs`, `MessageEndTransformFn`.
4. **Camada de provedores multi-nuvem**: Anthropic, OpenAI Completions, OpenAI Responses, OpenAI Codex Responses (com WebSocket), Bedrock (com `goaway.rs`, `eventstream.rs` e auth em `crates/pa-ai/src/providers/bedrock/auth.rs` e `credential_process.rs`), Google e Vertex, Azure, Mistral, além de headers do OpenCode — `crates/pa-ai/src/lib.rs`, `ProviderRegistry`. xAI e GitHub Copilot aparecem só na camada de OAuth (`crates/pa-ai/src/oauth/xai.rs`, `github_copilot.rs`); Cloudflare só como entradas do catálogo de modelos, não como provedor próprio.
5. **Classificação de falha de stream com retry HTTP** e detecção de overflow de contexto como tipos (`StreamFailureKind`, `is_context_overflow`) — `crates/pa-ai/src/utils_inner/stream_failure.rs` (com `stream_failure/http_retry.rs`), reexportado em `crates/pa-ai/src/lib.rs`, `classify_stream_failure`.
6. **Parser de JSON com reparo e parse parcial/streaming** (`parse_json_with_repair`, `parse_partial_json`, `parse_streaming_json`, `StreamingJsonAccumulator`) — `crates/pa-ai/src/utils_inner/json_parse.rs`, reexportado em `crates/pa-ai/src/lib.rs`.
7. **Preços de cache do Anthropic em código** (`get_anthropic_cache_write_cost`, `has_standard_anthropic_cache_pricing`) e catálogo de modelos compilado como último nível da cadeia sem cold start (cache em disco validado → snapshot embutido no pacote → tabela compilada; o arquivo diz que é mantido à mão, sem gerador) — `crates/pa-ai/src/cache_pricing.rs` e `crates/pa-ai/src/models_generated.rs`, `RAW_MODELS`.
8. **OAuth multi-provedor com PKCE** (Anthropic, OpenAI Codex, xAI, Copilot) — `crates/pa-ai/src/oauth/pkce.rs`.
9. **Supervisor de daemon**: worker por sessão via env de papel (`WORKER_ROLE_ENV` + subcomando `worker`, com strip de env herdado em outras invocações), discovery de daemon (`crates/pa-cli/src/daemon_discovery/`: scan/kill/stop/plan) e lifecycle de sessão (`Resident` vs `ClientOwned`) — `crates/pa-cli/src/lib.rs`, `main_with_runtime`; `crates/pa-cli/src/print_runtime.rs`, `headless_daemon_create`.
10. **Modos ACP e A2A sobre sessões do daemon**: ACP é JSON-RPC stdio fino sobre sessão do daemon; A2A é servidor HTTP com token bearer (removido do ambiente antes do runtime subir), arquivo de clientes, `max_contexts` (padrão 64) e token mintado quando nada é configurado — `crates/pa-cli/src/print_runtime.rs`, `run_acp_mode`/`run_a2a_mode`.
11. **Subagentes RLM inline em árvore**: nós de sessão com profundidade máxima, spawn gate, quiescence (a run só termina quando todo descendente assenta), recibos obrigatórios antes do fim, com aviso de recibo tardio — `crates/pa-cli/src/print_rlm.rs`, `InlineSessionNode`/`InlineChild` (`pending_receipts`/`activity`).
12. **Goal continuation com orçamento e compaction**: surface que cruza budget e arma um steer de encerramento, segura a continuação quando há compaction por threshold pendente ou subagente RLM sem assentar (`HeldForRlmWork`), publica `goal_update` deduplicado por projeção — `crates/pa-cli/src/print_goal.rs`, `PrintGoalSurface`/`NaturalContinuation`.
13. **Fluxo coordenado de atualização com restart do daemon** (intent → swap → restart → report, flags internas `--internal-update-restart-*`) — `crates/pa-cli/src/update_flow/` (intent/swap/daemon_restart/report) e `crates/pa-cli/src/public_command.rs`, `handle_public_command`.
14. **Testes de wire por provedor** (fixtures SSE gravadas, ex. `crates/pa-ai/tests/testdata/prime_inference_glm53_flash.sse`; testes de pins de stream, nomes de tool call, max tokens em `crates/pa-ai/src/providers/openai_completions/stream/tests/`) e E2E dos modos (`crates/pa-cli/tests/acp_mode_e2e.rs`, `a2a_mode_e2e.rs`) — o produto é portado "fiel ao TS" com paridade verificada por teste.

## Mecanismos que valem para o zylos

1. **Fila de steering em dois modos com batches** — `crates/pa-agent/src/agent.rs`, `PendingMessageQueue`. É o coração do "mensagem nova cancela/entra no turno" (35.10 do zylos). O modo `OneAtATime` (padrão) com preview de lote e o `remove_where` (cancelar mensagem específica) são detalhes que o plano não desenha hoje.
2. **Guard de fim de run em todos os caminhos de saída + abort signal tipado** — `crates/pa-agent/src/agent.rs`, `AgentOptions`/`AbortSignal`. O 37.3 do zylos (ganchos do laço) precisa exatamente dessa forma: hooks como `Option<Fn>` no config do loop, não espalhados pelo código.
3. **Classificação de falha de stream + reparo de JSON parcial** — `crates/pa-ai/src/lib.rs`, `classify_stream_failure`/`parse_json_with_repair`. Falha de provedor deixa de ser "erro genérico" e vira tipo com retry classificado; JSON parcial de tool call é recuperado. Alimenta o gateway do F28 e o 37.7.
4. **Catálogo de modelos em três níveis sem cold start** (cache → snapshot → tabela compilada com compat por modelo: `max_tokens_field`, `thinking_format`, `requires_reasoning_content_on_assistant_messages`) — `crates/pa-ai/src/models_generated.rs`, `RawCompat`. Complementa o 28.3/28.6 do zylos: compatibilidade por modelo declarada, não descoberta.
5. **Supervisor com worker por sessão e lifecycle de sessão** (`Resident`/`ClientOwned`) — `crates/pa-cli/src/print_runtime.rs`, `headless_daemon_create`; `crates/pa-cli/src/lib.rs`, `main_with_runtime`. O F20 do zylos prevê supervisor do gateway; este repo mostra a forma mais fina: um processo por sessão ativa, com passivação implícita quando o ciclo de vida termina.
6. **Goal continuation como surface separada do loop** — `crates/pa-cli/src/print_goal.rs`, `NaturalContinuation`. Condição de término + orçamento + compaction por threshold negociados na fronteira do turno, com frames JSON deduplicados. É a implementação concreta do 37.8 (objetivo verificada a cada turno) e toca o 35.8 (compaction na fronteira ociosa).
7. **Quiescence de subagentes** — `crates/pa-cli/src/print_rlm.rs`, `InlineSessionNode.pending_receipts`/`activity`. O run pai só termina quando todo filho assenta, com aviso de recibo tardio. O 37.13 do zylos (subagentes declarados) precisa desse drive para não terminar cedo.
8. **Atualização coordenada com restart do daemon** — `crates/pa-cli/src/update_flow/` (intent, swap, daemon_restart, report). Corresponde ao 20.6 do zylos e mostra a decomposição em fases pequenas e testáveis.

## O que já existe no plano do zylos
- Fila de steering e hooks do laço → **37.3, 35.10** (parciais: o modo de fila e o cancelamento por predicado não estão desenhados).
- Classificação de falha de provedor e cache de prompt → **37.7, 28.3, 28.6**.
- Subagentes → **37.13, 27.26**; quiescence não está no texto do plano.
- Goal com condição de término → **37.8**; a negociação com compaction toca **35.8** e **37.6**.
- Supervisor de daemon e serviço → **20.1, 20.6, 34.13** (34.13 tem hibernação por ociosidade, mas não worker-por-sessão com lifecycle `Resident`/`ClientOwned`).
- Capacidades de modelo declaradas → **28.3** já prevê campos de capacidade por modelo; os campos de compat fina (`max_tokens_field`, `thinking_format`, `requires_reasoning_content`) e a cadeia sem cold start é que faltam.
- ACP/A2A → **27.15–27.28, 27.17–27.19**.
- Atualização coordenada → **20.6**.
- Porte geral do harness → **F36** inteiro.

## O que construir no zylos (como e por quê)
1. **Queue de steering tipada** em `crates/zylos-agente/src/fila.rs` (novo): batches, modo `Todos`/`UmPorVez` (este como padrão), `remover_onde` para cancelar mensagem específica. Risco: interação com a preempção do 35.10 — definir quem consome a fila primeiro.
2. **Módulo de compatibilidade de modelos**: tabela compilada + snapshot embutido em `crates/zylos-pensar/src/compat.rs`, estendendo o 28.3. Passos: schema de compat (campo de max tokens, formato de thinking, exige reasoning content na resposta do assistente), fallback em três níveis. Risco: manter a tabela à mão (o repo original também mantém); automatizar a geração a partir de fontes públicas.
3. **Worker por sessão no daemon** (`apps/zylos-daemon/src/worker_sessao.rs`): processo por sessão ativa, lifecycle residente/proprietário do cliente, lease do arquivo de sessão. Risco: custo de RAM no Windows (34.13 já mede); combinar hibernação com lifecycle.
4. **Quiescence de subagentes** em `crates/zylos-agente/src/subagentes.rs`: contador de recibos pendentes + `Notify`, run pai segura o fim até os filhos assentarem, com aviso de recibo tardio. Risco: deadlock se um filho nunca responder — teto de tempo por filho.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.13 | P1 | 2d | Mensagem do usuário nunca se perde: entra como lote no turno atual, pode ser cancelada antes de rodar | Teste: 3 steers em `UmPorVez` drenam em ordem; `remover_onde` cancela o do meio; ganchos 37.3 recebem o lote |
| F39.14 | P1 | 3d | Modelo fraco para de quebrar: falha de stream classificada (rate limit, contexto, rede) e JSON parcial de tool call recuperado | Fixture SSE gravada por provedor; `overflow_de_contexto` muda o comportamento do loop; retry conforme classe |
| F39.15 | P1 | 4d | Run pai não termina com subagente trabalhando; objetivo com orçamento para com steer de encerramento, compaction por threshold segura a continuação | E2E: pai com filho lento só assenta após quiescence; cruzamento de budget arma steer; threshold segura a mint |
| F39.16 | P2 | 3d | Compatibilidade de modelo declarada por modelo (campo de max tokens, formato de thinking), sem cold start no primeiro uso | Tabela compilada + snapshot; teste de compat para 10 modelos; sem rede no primeiro prompt |

## Licença e riscos de reaproveitamento
MIT — pode copiar com atribuição. É um port "fiel ao TS": muito código carrega convenções do produto original (nomes, mensagens, telemetria `pa_telemetry`, "Prime Inference"). Copiar módulos inteiros arrasta acoplamento a `pa-types` e a decisões do produto deles; melhor extrair padrões (fila, classificação de falha, lifecycle) do que assimilar crates. O catálogo de modelos embutido contém preços e nomes de terceiros — reescrever, não copiar.

## Recomendação (uma linha)
Usar como referência de forma (não de código) para o F36 e os itens 37.3/37.6/37.7/37.8/37.13, com os quatro itens F39.13–F39.16 extraídos como padrões novos.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Todas as âncoras de arquivo conferem na árvore e no código: `agent.rs` (QueueMode/PendingMessageQueue/remove_where, hooks Option, ToolProgressCadence com 60s no doc), `abort.rs`, `stream_failure.rs`+`http_retry.rs`, `json_parse.rs`, `cache_pricing.rs`, `models_generated.rs` (RawCompat com `max_tokens_field`/`thinking_format`/`requires_reasoning_content_on_assistant_messages`), `oauth/{pkce,xai,github_copilot}.rs`, `print_rlm.rs` (`pending_receipts`/`activity`), `print_goal.rs` (`NaturalContinuation`/`HeldForRlmWork`), `update_flow/{intent,swap,daemon_restart,report}.rs`, fixture `prime_inference_glm53_flash.sse` e os E2E `acp_mode_e2e.rs`/`a2a_mode_e2e.rs` existem.
- Afirmações verificáveis no código batem: `max_contexts.unwrap_or(64)`, token A2A removido do env antes do runtime, mint de token quando nada configurado, lifecycle `Resident`/`ClientOwned`, `WORKER_ROLE_ENV` com strip de env herdado.
- Mapeamento contra o índice do zylos é consistente: 35.10, 37.3, 37.7, 37.8, 37.13, 27.26, 28.3/28.6, 35.8, 20.1/20.6, 34.13 e ACP/A2A 27.15–27.28 existem; F36 está no índice e F39.13–F39.16 respeitam a regra de numeração ("novos começam em F39"). Sem duplicação grave: o relatório marca explicitamente o que é parcial (fila tipada, quiescence, worker-por-sessão, cadeia sem cold start).
- Ressalva 1: as alegações do que "não está desenhado" no plano (ex.: modo de fila, quiescence) foram confrontadas apenas com os títulos/uma linha dos itens do índice, não com o texto integral — o veredito de lacuna pode mudar.
- Ressalva 2: esforços (2d/3d/4d) e a nota de que "o modo OneAtATime é o padrão" são afirmados sem trecho que mostre o `#[default]` — o trecho exibido confirma o enum, mas o atributo default cai fora do corte; risco baixo, porém não verificado.
- Prioridade P1 nos quatro itens é proporcional aos riscos descritos (perda de mensagem, falha de provedor, subagente travado) e não exagerada.

## Conferência automática das âncoras

23 caminhos citados; todos encontrados na árvore do repositório. 50 símbolos citados; todos achados nos arquivos lidos.
