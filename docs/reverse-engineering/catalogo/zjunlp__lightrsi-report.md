> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# zjunlp/lightrsi (TokenPilot) — relatório espectro

## Veredito (uma frase)
TokenPilot é uma suíte de proxies/adapters TypeScript que se interpõe entre hosts (Claude Code, Codex) e o provedor para reduzir, despejar e reescrever o contexto antes da chamada, com prefixo estável, recuperação por MCP e auditoria — código real e bem testado, e as ideias de estimador de eviction, recuperação por ferramenta, cache sob edição e degradação por módulo não estão no plano do zylos.

## O que o repositório faz de verdade (lido no código)
1. Roda um gateway local na frente do Claude Code, com CLI `serve|start|stop|restart|status` e daemon em background — `components/adapters/claude-code/src/cli.ts`, `startClaudeCodeDaemon`.
2. O mesmo vale para o Codex: proxy do protocolo Responses com daemon e status que também expõe o estado do estimador — `components/adapters/codex/src/cli.ts`, `startCodexResponsesProxy`, `codexEstimatorStatusView`.
3. Executa passes de redução antes da chamada (`toolPayloadTrim`, `execOutputTruncation` etc., via `analyzeToolPayloadTrim`, `analyzeExecOutputTruncation` e `resolveReductionPasses`) sobre segmentos anotados, com limiares por ferramenta (ex.: 30.000 chars para bash, infinito para read) — `components/adapters/claude-code/src/reduction.ts`, `thresholdForTool`, `segmentForText`.
4. Rastreia leituras já divulgadas (`disclosedReadOwners`: caminho → `tool_use_id` da leitura que as revelou) e só carrega caminhos cuja leitura reveladora já saiu do histórico, para não quebrar o cache de prompt ao re-trimmar — `components/adapters/claude-code/src/reduction.ts`, `carriedDisclosedReadPaths`, `recordDisclosedReadOwners` (a mesma lógica duplicada no Codex, `components/adapters/codex/src/reduction.ts`).
5. Faz eviction de resultados de ferramenta antigos e mantém registro de turnos/snapshots de sessão — `components/adapters/claude-code/src/gateway-runtime.ts`, `applyClaudeEviction`, `buildToolResultSegments` (importados de `eviction.ts`), `upsertClaudeCodeSessionSnapshot`.
6. Reescreve contexto via plano de mutação com rebase da cadeia de respostas (`mode: "response_chain_rebase"`, `failureMode: "bypass"`, `cooldownMs`), com fallback para o pedido original e rollback de época em falha — `components/adapters/codex/src/context-rebase-smoke.ts` (config e evidência de smoke test); `claudeContextRewriteBackend` importado em `components/adapters/claude-code/src/gateway-runtime.ts`.
7. Usa um estimador de estado da tarefa (opcional, com chave de API própria encaminhada por env) para guiar o rewrite, e o doctor do Codex reporta o diagnóstico dele — `components/adapters/codex/src/cli.ts`, `resolveCodexTaskStateEstimator`; `components/adapters/codex/src/doctor.ts`, `taskStateEstimator`, `codexEstimatorDiagnostic`.
8. Prepara prefixo estável do prompt e delta semântico antes de aplicar planos de mutação — `components/adapters/claude-code/src/gateway-runtime.ts`, `prepareClaudeStablePrefix`, `prepareSemanticDelta`.
9. Tem um "cleaner" separado com agendador, receipt de aplicação e observabilidade; o comando `/lightrsi-clean-apply` é detectado como pedido de controle para não sobrescrever o snapshot em aprovação — `components/adapters/claude-code/src/gateway-runtime.ts`, `isClaudeCleanApplyControlRequest`; `context-cleaner/scheduler.ts` (`readClaudeCleanerSchedule`).
10. O doctor verifica hooks, MCP, proxy, provedor e estado, e marca modo degradado quando o MCP de recuperação está indisponível — `components/adapters/codex/src/doctor.ts`, `recoveryMcpHealthy`, `degradedMode`.
11. Registra efeitos de UX com contagem precisa de tokens (ou chars) economizados por sessão/modelo — `components/adapters/claude-code/src/gateway-runtime.ts`, `recordClaudeRequestReductionUx`, `countTextWithPreciseTokens`.
12. Auditoria de cache de prompt por turnos, com relatório por CLI — `components/adapters/claude-code/src/cache-audit.ts`, `appendClaudeCodeCacheAuditRecord`; script `components/adapters/claude-code/scripts/report-cache-audit-claude-code.ts`.
13. Estabiliza sessões sintéticas: mapeia `claude-synth-<uuid>` para o ID real de sessão, com vínculo persistido que sobrevive a reinícios — `components/adapters/claude-code/src/gateway-runtime.ts`, `resolveObservedClaudeSessionId`; `context-rewrite/session-map.ts` (`recordSessionMapping`).
14. Mede o custo real do rebase contra o provedor: tokens de entrada/saída e cacheados por turno, ponto de equilíbrio (break-even) e overhead do turno de rebase — `components/adapters/codex/src/context-rebase-provider-smoke.ts`, `ProviderUsageEvidence`, `ProviderUsageTurnComparison`.
15. Tem catálogo de compatibilidade de itens do protocolo Responses por política estrutural (transport, replay-candidate, closure-required, exact-payload, deferred) antes de rebasar — `components/adapters/codex/src/context-rebase-provider-smoke.ts`, `CODEX_PROVIDER_COMPATIBILITY_CATALOG`.

## Mecanismos que valem para o zylos
- **Redução antes da chamada com passes nomeados**: estratégias independentes e combináveis sobre segmentos classificados (stdout, stderr, json, blob), com limiares por ferramenta. Âncora: `components/adapters/claude-code/src/reduction.ts` (`thresholdForTool`, `segmentForText`). Importa porque o zylos pensa em compactação (37.6) e em 3 camadas (35.8); passes finos são um estágio anterior e mais barato.
- **Eviction de resultados de ferramenta antigos**: despeja blocos voláteis do histórico, com proteção do turno ativo, integrado ao runtime do gateway — `components/adapters/claude-code/src/gateway-runtime.ts` (`applyClaudeEviction`, `buildToolResultSegments`). Dá regras concretas e testáveis à poda do 35.8.
- **Estimador de estado da tarefa guiando eviction/rewrite**: um serviço opcional prevê o que ainda será necessário antes de despejar; falha = bypass — `components/adapters/codex/src/cli.ts` (`resolveCodexTaskStateEstimator`), `doctor.ts` (diagnóstico). Não existe no plano: dá critério semântico em vez de só tamanho.
- **Preservação do cache de prompt sob contexto editado**: rastreia donos de leituras divulgadas para não re-trimmar conteúdo que ainda está no histórico — `reduction.ts` (`carriedDisclosedReadPaths`), com teste dedicado `tests/reduction-disclosed-reads.test.ts`. Reforça o 37.7 com um detalhe ausente: editar contexto invalida cache, e isso precisa ser gerenciado.
- **Medição de break-even do rebase**: o custo do turno de rebase (replay) contra a economia por turno subsequente é medido contra o provedor real, não presumido — `context-rebase-provider-smoke.ts` (`ProviderUsageEvidence`). O 37.7 do zylos prevê taxa de acerto, mas não o break-even de reescritas.
- **Recuperação por MCP e modo degradado por módulo**: o doctor trata a ausência do MCP de recuperação como modo degradado e a suíte segue funcionando sem ele — `doctor.ts` (`recoveryMcpHealthy`, `degradedMode`). O `zylos-cli doutor` (17.8, 27.14) cobre o diagnóstico; degradação por módulo é o refinamento que falta.
- **Codec/sessão estável**: ID de sessão sintético mapeado para o real com vínculo persistido — `gateway-runtime.ts` (`resolveObservedClaudeSessionId`), `context-rewrite/session-map.ts`. Lição de arquitetura para o gateway do zylos (F18/F20), não código a copiar.

## O que já existe no plano do zylos
- Poda/compactação de contexto: 35.8 (3 camadas) e 37.6 (`/contexto`, `/compactar`). O eviction por sinais é refinamento, não item novo.
- Cache de prompt: 37.7 (taxa de acerto no custo). A parte "não invalidar cache ao editar histórico" é lacuna parcial dentro do 37.7.
- Memória com retorno: 34.20 (3 camadas) e 22.x (RAG). A recuperação por ferramenta como contrato explícito (o modelo pede de volta) não está desenhada.
- Diagnóstico: 17.8 e 27.14 cobrem o doctor; só o "modo degradado por módulo" é refinamento.
- Gateway/daemon e proxy por protocolo: F18, F20 e 27.x (MCP/ACP) já cobrem a arquitetura; nada a copiar além das lições de sessão estável.
- Contadores de economia de tokens: motivação já coberta por 25.2.
- Saúde do sistema: 18.8 (`GET /api/v1/health`) já dá o ponto de exposição para bandeiras de degradação.

## O que construir no zylos (como e por quê)
1. **Estimador de estado da tarefa para eviction** — módulo `zylos-contexto::estimador` (ao lado do que 35.8 criar). Passos: contrato `EstimadorTarefa` (entrada: resumo dos turnos concluídos + turno ativo; saída: relevância por segmento com lookahead de N turnos); v1 heurística (recência + repetição de leitura), v2 opcional via modelo barato; plugar na poda do 35.8 com falha = bypass. Riscos: custo/latência por chamada; estimador errado despeja conteúdo necessário — mitigar com quarentena e log de decisão.
2. **Contrato de recuperação de contexto arquivado** — estender 34.20/35.8: toda fatia podada/arquivada ganha `data_key` + faixa; nova ferramenta `memoria.recuperar_faixa` exposta ao agente, que reinsere a fatia no turno. Riscos: o modelo abusar pedindo tudo de volta; limitar por turno e registrar no rastro.
3. **Gerência de cache sob contexto editado** — dentro do 37.7: rastrear quais edições do histórico invalidam o prefixo cacheável; carregar "leituras já divulgadas" para não re-trimmar conteúdo que ainda está no histórico; medir break-even de reescritas (custo do turno de reescrita vs. economia por turno). Risco: acoplamento por provedor (`cache_control` da Anthropic, chaves implícitas na OpenAI) — isolar em `zylos-pensar::cache`.
4. **Modo degradado por módulo no agente** — cada melhoria de contexto (poda, eviction, recuperação, cache) pode falhar de forma independente e o agente segue sem ela, com bandeira no `/health` (18.8) e no doutor (17.8). Pequeno e transversal.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.18 | P1 | 4 d | Eviction de resultados antigos com critério semântico (lookahead), menos alucinação em sessões longas | Em 50 sessões sintéticas, eviction com estimador reduz tokens de entrada ≥20% sem perda em aval de tarefa; falha do estimador = bypass |
| F39.19 | P1 | 3 d | O modelo recupera sozinho conteúdo arquivado por `data_key` + faixa, sem reinjetar tudo | Teste: fatia arquivada é recuperável via ferramenta com rastro do pedido; limite por turno respeitado |
| F39.20 | P1 | 3 d | Cache de prompt sobrevive às edições de histórico: custo cai em sessões longas | Taxa de acerto de cache e break-even de reescrita medidos no rastro; editar histórico não derruba o acerto abaixo do baseline em benchmark próprio |
| F39.21 | P2 | 2 d | Módulos de contexto degradam de forma independente; `/health` e `doutor` mostram qual caiu | Teste de caos: derrubar cada módulo e verificar bandeira + continuidade do turno |

## Licença e riscos de reaproveitamento
MIT — uso e adaptação livres. Riscos: código TypeScript acoplado aos protocolos dos hosts (Anthropic Messages, Codex Responses) e a pacotes internos (`@lightrsi/*`) que não estão todos na árvore mostrada; o valor está nos algoritmos (passes, sinais, disclosed-reads, estimador, break-even) e nos testes como especificação. Portar para Rust é reescrita, não transplante.

## Recomendação (uma linha)
Incorporar as quatro ideias (estimador de eviction, recuperação por ferramenta, cache sob edição, degradação por módulo) como refinamento do 35.8/34.20/37.6/37.7 via F39.18–F39.21, e ignorar a camada de adapters por host, que o zylos já cobre de outra forma.

---

**Correção aplicada**: a única âncora inexistente era o símbolo `htmlSlimming` no item 3. Não há pass com esse nome nos arquivos mostrados — os passes reais visíveis em `reduction.ts` (via `@lightrsi/reduction`) são `analyzeToolPayloadTrim` (`toolPayloadTrim`) e `analyzeExecOutputTruncation` (`execOutputTruncation`), mais a classificação `payloadKindForText` que detecta payloads HTML-like como `"blob"`. O item 3 foi reescrito para citar apenas esses símbolos. Nenhum caminho de arquivo precisou de correção.

## Auditoria independente

Veredito da auditoria: APROVADO

- Todas as âncoras conferem contra o código: `cli.ts` (serve/start/stop/restart/status, daemon), `startCodexResponsesProxy`/`codexEstimatorStatusView`, `thresholdForTool` (bash 30.000, read Infinity), `segmentForText`, `carriedDisclosedReadPaths`/`recordDisclosedReadOwners` (presentes e duplicados nos dois adapters), `applyClaudeEviction`/`buildToolResultSegments`, `prepareClaudeStablePrefix`, `prepareSemanticDelta`, `isClaudeCleanApplyControlRequest`, `recordClaudeRequestReductionUx`/`countTextWithPreciseTokens`, `resolveObservedClaudeSessionId`/`recordSessionMapping`, `appendClaudeCodeCacheAuditRecord` + script de relatório, `recoveryMcpHealthy`/`degradedMode`/`codexEstimatorDiagnostic`, `ProviderUsageEvidence` com `observedBreakEvenTurn`/`rebaseTurnOverheadTokens` e `CODEX_PROVIDER_COMPATIBILITY_CATALOG` — todos existem nos arquivos citados.
- O teste dedicado `tests/reduction-disclosed-reads.test.ts` existe nos dois adapters, confirmando o item 4.
- `mode: "response_chain_rebase"`, `failureMode: "bypass"` e `cooldownMs` aparecem em `context-rebase-smoke.ts`; a reportagem marca corretamente que é evidência de smoke test, não runtime comprovado em produção.
- A autocorreção sobre `htmlSlimming` é consistente: os passes visíveis são `analyzeToolPayloadTrim`/`analyzeExecOutputTruncation` via `@lightrsi/reduction`, e `payloadKindForText` classifica HTML-like como `"blob"`.
- Verificação contra o plano: 35.8, 37.6, 37.7, 34.20, 17.8, 27.14, 18.8, 25.2, F18/F20 e 27.x existem no índice e as sobreposições declaradas ("o que já existe") estão corretas; F39.18–F39.21 não colidem com nada (F39 é a faixa indicada para itens novos).
- Ressalva menor 1: a afirmação "medido contra o provedor real" vale para o smoke de provider; o smoke mock mede break-even contra upstream scriptado — o relatório separa os dois, mas o aceite do F39.20 deveria exigir evidência de provider real, não mock.
- Ressalva menor 2: o repositório também tem um adapter `deepseek-harness` não mencionado; não invalida nada, mas o retrato "hosts (Claude Code, Codex)" está incompleto.
- Ressalva menor 3: metas numéricas do aceite (ex.: ≥20% no F39.18) são propostas do autor, sem base no código — aceitável como proposta, não como fato observado.
- Licença MIT confirmada pelo arquivo LICENSE na árvore.

## Conferência automática das âncoras

18 caminhos citados; todos encontrados na árvore do repositório. 36 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
