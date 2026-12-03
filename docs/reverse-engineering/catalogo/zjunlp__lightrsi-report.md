> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# zjunlp/lightrsi — relatório espectro

## Veredito (uma frase)
TokenPilot é uma suíte de proxies/adapters TypeScript que se interpõe entre hosts (Claude Code, Codex) e o provedor para reduzir, despejar e reescrever o contexto antes da chamada, com recuperação por MCP, prefixo estável para cache e auditoria — código real e testado, e as ideias de estimador de eviction, recuperação por ferramenta, cache sob edição e degradação por módulo não estão no plano do zylos.

## O que o repositório faz de verdade (lido no código)
1. Roda um gateway local na frente do Claude Code, com CLI `serve|start|stop|restart|status` e daemon em background com estado em `stateDir` — `components/adapters/claude-code/src/cli.ts`, `startClaudeCodeDaemon`.
2. A instalação redireciona o host trocando `ANTHROPIC_BASE_URL` para `http://127.0.0.1:<porta>` e o doctor verifica esse roteamento — `components/adapters/claude-code/src/install.ts`, `installClaudeCodeTokenPilot`; `components/adapters/claude-code/src/doctor.ts`, `routedViaGateway`.
3. Decompõe o payload Anthropic Messages num envelope neutro de host, com preservação append-only do system estruturado (falha se mudar de forma não anexada) — `components/adapters/claude-code/src/messages-codec.ts`, `createClaudeMessagesPayloadCodec`, `appendStructuredSystemInstructions`.
4. Executa passes de redução antes da chamada: `readStateCompaction`, `toolPayloadTrim`, `htmlSlimming`, `execOutputTruncation`, `agentsStartupOptimization`, com gatilho por `triggerMinChars` — `components/adapters/claude-code/src/config.ts`, `normalizeTokenPilotClaudeCodeConfig`; `components/adapters/claude-code/src/reduction.ts`, `reduceClaudeRequestEnvelope`.
5. Faz eviction de resultados de ferramenta antigos guiado por sinais de histórico (`REPEATED_READ`, `LARGE_BLOCK`), substituindo o conteúdo pelo ponteiro `[evicted: earlier tool result content removed]` e protegendo o turno ativo (última mensagem de usuário em diante) — `components/adapters/claude-code/src/eviction.ts`, `applyClaudeEviction`, `buildToolResultSegments`.
6. Mantém registro de leituras já divulgadas (`disclosedReadOwners`) e carrega só os caminhos cuja leitura reveladora já saiu do histórico, para não quebrar o cache de prompt ao re-trimmar — `components/adapters/claude-code/src/reduction.ts`, `carriedDisclosedReadPaths`, `recordDisclosedReadOwners`.
7. Reescreve contexto via plano de mutação com rebaseline da cadeia de respostas (`mode: "response_chain_rebase"`, `failureMode: "bypass"`, cooldown configurável) — `components/adapters/codex/src/config.ts`, `normalizeTokenPilotCodexConfig` (`contextRewrite`); `components/adapters/claude-code/src/gateway-runtime.ts`, `claudeContextRewriteBackend`.
8. Usa um estimador de estado da tarefa (opcional, API externa com modelo próprio) para guiar eviction com `evictionLookaheadTurns` e modos de evidência `two_state`/`three_state` — `components/adapters/codex/src/cli.ts`, `resolveCodexTaskStateEstimator`; `components/adapters/claude-code/src/config.ts` (`taskStateEstimator`).
9. Prepara prefixo estável do prompt e delta semântico antes de aplicar planos de mutação — `components/adapters/claude-code/src/gateway-runtime.ts`, `prepareClaudeStablePrefix`, `prepareSemanticDelta`.
10. Tem um "cleaner" separado com agendador, receipt de aplicação e observabilidade, acionado por comando no chat (`/lightrsi-clean-apply`) que é detectado como pedido de controle para não sobrescrever o snapshot em aprovação — `components/adapters/claude-code/src/gateway-runtime.ts`, `isClaudeCleanApplyControlRequest`; `components/adapters/claude-code/src/context-cleaner/scheduler.ts`, `readClaudeCleanerSchedule`.
11. Expõe um MCP de recuperação (`memory_fault_recover`) que reexpõe conteúdo arquivado; o doctor detecta modo degradado quando ele está indisponível — `components/adapters/claude-code/src/doctor.ts`, `recoveryMcpHealthy`, `degradedMode`.
12. Registra efeitos de UX com contagem precisa de tokens (ou chars) economizados por sessão/modelo — `components/adapters/claude-code/src/gateway-runtime.ts`, `recordClaudeRequestReductionUx`, `countTextWithPreciseTokens`.
13. Auditoria de cache de prompt por turnos, com relatório por CLI — `components/adapters/claude-code/src/cache-audit.ts`, `appendClaudeCodeCacheAuditRecord`; script `components/adapters/claude-code/scripts/report-cache-audit-claude-code.ts`.
14. Estabiliza sessões sintéticas: mapeia `claude-synth-<uuid>` para o ID real de sessão, com vínculo persistido que sobrevive a reinícios — `components/adapters/claude-code/src/gateway-runtime.ts`, `resolveObservedClaudeSessionId`; `components/adapters/claude-code/src/context-rewrite/session-map.ts`, `recordSessionMapping`.
15. Cuida da paridade no Codex: proxy do protocolo Responses com codecs próprios e o mesmo conjunto de módulos — `components/adapters/codex/src/cli.ts`, `startCodexResponsesProxy`.

## Mecanismos que valem para o zylos
- **Redução antes da chamada com passes nomeados**: várias estratégias independentes e combináveis (trim de tool payload, truncamento de exec, slimming de HTML) sobre segmentos, com `triggerMinChars`. Âncora: `components/adapters/claude-code/src/reduction.ts` (`reduceClaudeRequestEnvelope`), `config.ts` (`passes`). Importa porque o zylos pensa em compactação (37.6) e em 3 camadas (35.8); passes finos são um estágio anterior e mais barato.
- **Eviction de resultados de ferramenta com sinais de histórico**: despeja blocos marcados `REPEATED_READ`/`LARGE_BLOCK`, deixando ponteiro curto, e protege o turno ativo. Âncora: `eviction.ts` (`applyClaudeEviction`, `collectRuleSignals` via `@lightrsi/history`). Importa: dá regras concretas e testáveis à poda do 35.8.
- **Estimador de estado da tarefa guiando eviction**: um serviço prevê o que ainda será necessário (`evictionLookaheadTurns`) antes de despejar; falha = bypass. Âncora: `codex/src/cli.ts` (`resolveCodexTaskStateEstimator`), `config.ts` (`taskStateEstimator`). Não existe no plano: dá critério semântico em vez de só tamanho.
- **Preservação do cache de prompt sob contexto editado**: rastreia donos de leituras divulgadas para não re-trimmar conteúdo que ainda está no histórico, e mantém `prompt_cache_key` estável no codec. Âncora: `reduction.ts` (`carriedDisclosedReadPaths`), `messages-codec.ts` (`encodeRequest`, `frameworkStablePromptCacheKey`). Reforça 37.7 com um detalhe ausente: editar contexto invalida cache, e isso precisa ser gerenciado.
- **Recuperação por ferramenta MCP (`memory_fault_recover`)**: conteúdo arquivado pode ser pedido de volta; o doctor trata a ausência como modo degradado. Âncora: `doctor.ts` (`recoveryMcpHealthy`), MCP em `products/mcp` referenciado por `install.ts`/`doctor.ts`. Complementa 34.20/35.8: falta no plano o caminho de retorno explícito para o modelo.
- **Doctor de instalação e modo degradado por módulo**: diagnóstico de hooks, MCP, proxy e estado com sugestões de correção; sem eviction/MCP, a redução continua. Âncora: `doctor.ts` (`inspectClaudeCodeDoctor`, `remediationLines`). O `zylos-cli doutor` (17.8, 27.14) cobre o diagnóstico; "modo degradado por módulo" é o refinamento que falta.
- **Codec com system append-only e sessão sintética estável**: o codec rejeita mudança não anexada no system e garante ID de sessão estável com vínculo persistido. Âncora: `messages-codec.ts` (`appendStructuredSystemInstructions`), `context-rewrite/session-map.ts`. Lição de arquitetura para o gateway do zylos (F18/F20), não código a copiar.

## O que já existe no plano do zylos
- Poda/compactação de contexto: 35.8 (3 camadas) e 37.6 (`/contexto`, `/compactar`). O eviction por sinais é refinamento, não item novo.
- Cache de prompt: 37.7. A parte "não invalidar cache ao editar histórico" é lacuna parcial dentro do 37.7.
- Memória com retorno: 34.20 (3 camadas) e 22.x (RAG). A recuperação por ferramenta como contrato explícito (o modelo pede de volta) não está desenhada.
- Diagnóstico: 17.8 e 27.14 cobrem o doctor; só o "modo degradado por módulo" é refinamento.
- Gateway/daemon e proxy por protocolo: F18, F20 e 27.x (MCP/ACP) já cobrem a arquitetura; nada a copiar além das lições de codec append-only e sessão estável.
- Contadores de economia de tokens: motivação já coberta por 25.2.

## O que construir no zylos (como e por quê)
1. **Estimador de estado da tarefa para eviction** — módulo `zylos-contexto::estimador` (ao lado do que 35.8 criar). Passos: contrato `EstimadorTarefa` (entrada: resumo dos turnos concluídos + turno ativo; saída: relevância por segmento com lookahead de N turnos); v1 heurística (recência + repetição de leitura), v2 opcional via modelo barato; plugar na poda do 35.8 com falha = bypass. Riscos: custo/latência por chamada; estimador errado despeja conteúdo necessário — mitigar com quarentena e log de decisão.
2. **Contrato de recuperação de contexto arquivado** — estender 34.20/35.8: toda fatia podada/arquivada ganha `data_key` + faixa; nova ferramenta `memoria.recuperar_faixa` exposta ao agente, que reinsere a fatia no turno. Riscos: o modelo abusar pedindo tudo de volta; limitar por turno e registrar no rastro.
3. **Gerência de cache sob contexto editado** — dentro do 37.7: rastrear quais edições do histórico invalidam o prefixo cacheável; carregar "leituras já divulgadas" para não re-trimmar conteúdo que voltou ao histórico; métrica de taxa de acerto no rastro. Risco: acoplamento por provedor (`cache_control` da Anthropic, chaves implícitas na OpenAI) — isolar em `zylos-pensar::cache`.
4. **Modo degradado por módulo no agente** — cada melhoria de contexto (poda, eviction, recuperação, cache) pode falhar de forma independente e o agente segue sem ela, com bandeira no `/health` (18.8) e no doutor (17.8). Pequeno e transversal.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.19 | P1 | 4 d | Eviction de resultados antigos com critério semântico (lookahead), menos alucinação em sessões longas | Em 50 sessões sintéticas, eviction com estimador reduz tokens de entrada ≥20% sem perda em aval de tarefa; falha do estimador = bypass |
| F39.20 | P1 | 3 d | O modelo recupera sozinho conteúdo arquivado por `data_key` + faixa, sem reinjetar tudo | Teste: fatia arquivada é recuperável via ferramenta com rastro do pedido; limite por turno respeitado |
| F39.21 | P1 | 3 d | Cache de prompt sobrevive às edições de histórico: custo cai em sessões longas | Taxa de acerto de cache medida no rastro; editar histórico não derruba o acerto abaixo do baseline em benchmark próprio |
| F39.22 | P2 | 2 d | Módulos de contexto degradam de forma independente; `/health` e `doutor` mostram qual caiu | Teste de caos: derrubar cada módulo e verificar bandeira + continuidade do turno |

## Licença e riscos de reaproveitamento
MIT — uso e adaptação livres. Riscos: código TypeScript acoplado aos protocolos dos hosts (Anthropic Messages, Codex Responses) e a pacotes internos (`@lightrsi/*`) que não estão todos na árvore mostrada; o valor está nos algoritmos (passes, sinais, disclosed-reads, estimador) e nos testes como especificação. Portar para Rust é reescrita, não transplante.

## Recomendação (uma linha)
Incorporar as quatro ideias (estimador de eviction, recuperação por ferramenta, cache sob edição, degradação por módulo) como refinamento do 35.8/34.20/37.6/37.7 via F39.19–F39.22, e ignorar a camada de adapters por host, que o zylos já cobre de outra forma.

---

Correções feitas (só o pedido): no item 15, retirei a afirmação "implementado em `proxy-runtime.ts`", pois esse caminho não aparece na árvore de arquivos mostrada — o símbolo `startCodexResponsesProxy` fica ancorado apenas em `components/adapters/codex/src/cli.ts`. Nada mais foi alterado.

## Conferência automática das âncoras

22 caminhos citados; todos encontrados na árvore do repositório. 50 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
