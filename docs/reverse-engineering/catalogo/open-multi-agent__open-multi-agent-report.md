> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# open-multi-agent/open-multi-agent — relatório espectro

## Veredito (uma frase)
Framework TypeScript maduro de orquestração multiagente cujo valor para o zylos é a semântica dos seus mecanismos (aprovação durável com hash de conteúdo, journal JSONL com fsync e redação, egress como erro tipado antes da chamada, kit de scorers de eval com portão) — não o código em si, que não é Rust.

## O que o repositório faz de verdade (lido no código)

1. **Orquestrador com roteamento determinístico e híbrido versionado** — exporta `DeterministicRouter`, `executeWithRetry`, `evaluateSemanticRoutingPolicy`, `HYBRID_ROUTER_VERSION` e `LLMTaskProfiler`; o erro `RoutingDeclarationRequiredError` força declaração explícita de governança quando a semântica inferida é de alto risco. Âncora: `packages/core/src/index.ts`, `DeterministicRouter`; `packages/core/src/errors.ts`, `RoutingDeclarationRequiredError`.

2. **Governança no laço com flags de override** — exporta `evaluateGovernance`, `GOVERNANCE_OVERRIDDEN_FLAG` e `REVIEW_SKIPPED_DUE_TO_BUDGET_FLAG`; a revisão pode ser pulada por orçamento e isso fica registrado como flag, não escondido. Âncora: `packages/core/src/index.ts`, `evaluateGovernance`.

3. **Aprovação durável ligada ao conteúdo** — `createApprovalRequest` gera o `requestHash` sobre JSON canônico (`stableJson` com chaves ordenadas, rejeita ciclo, `undefined` e números não finitos); o `id` determinístico `apr_<sha256 32>` cobre `runId`, escopo, boundary e o hash de conteúdo; escopos `plan`, `task_round`, `task_dispatch`, `tool_call`; `assertDurableTaskApprovalSupport` falha fechado quando a tarefa tem wiring de verificação que o checkpoint não reconstrói. Âncora: `packages/core/src/approval/durable.ts`, `hashApprovalRequest` / `createApprovalRequest`.

4. **Journal de run em JSONL append-only** — lote com janela fixa de 50 ms (o primeiro evento abre a janela; eventos seguintes não a resetam), um `write` + `fsync` por lote, tolera uma única linha final rasgada e recusa corrupção no meio do arquivo; redação opcional no momento da escrita. Âncora: `packages/core/src/journal/jsonl-journal.ts`, `JsonlRunJournal` / `writeBatch`.

5. **Agente externo via ACP como `AgentBackend`** — `createAcpBackend` assume o papel de cliente ACP, faz spawn de CLI local (ex.: Gemini CLI, Claude Code), JSON-RPC sobre stdio; sessão reaproveitada entre turnos, system prompt injetado no primeiro turno (ACP não tem campo de sessão), `usage_update` cumulativo convertido em delta por turno, abort mapeado em `session/cancel`. Âncora: `packages/core/src/agent/acp-backend.ts`, `createAcpBackend`.

6. **Política de egress normalizada e imposta no transporte** — `normalizeEgressPolicy` no construtor do agente; adaptadores customizados são recusados quando há egress policy ("não expõem transporte verificável", via `rejectUnsupportedEgress`); `EgressPolicyError` com códigos `invalid-policy`/`denied`/`unsupported`/`unresolved-target` é lançado antes de abrir a requisição. Âncora: `packages/core/src/agent/agent.ts`, `normalizeEgressPolicy`; `packages/core/src/errors.ts`, `EgressPolicyError`.

7. **Kit de eval com scorers prontos e portão de CI** — `evaluateGate`, `costBudgetScorer`, `duplicateWorkScorer`, `noProgressScorer`, `dependencyUtilizationScorer`, `structuredOutputComplianceScorer`, `toolCallSuccessScorer`, além de `runEvalSet`, eval online e store com `EVAL_STORE_SCHEMA_MAJOR`. Âncora: `packages/core/src/eval/index.ts`, `evaluateGate`.

8. **Memória compartilhada com redação no ponto único de escrita** — `RedactingStore` é decorador de `MemoryStore` que redige na gravação (estrutura-ciente para JSON, texto livre caso contrário); propositamente não expõe `compareAndSet` porque a redação quebraria o hash de conteúdo exigido pela aprovação durável. Âncora: `packages/core/src/memory/redacting-store.ts`, `RedactingStore`.

9. **Erros como taxonomia de execução, não exceções genéricas** — `TokenBudgetExceededError`/`CostBudgetExceededError` são "retornados como valor" e nunca lançados pela framework; `UnsupportedContentBlockError` é terminal por construção (retry reexecutaria a mesma conversão e falharia igual). Âncora: `packages/core/src/errors.ts`, `UnsupportedContentBlockError`.

10. **Recibo de execução (`buildExecutionReceipt`)** — a camada de observabilidade exporta construção de recibo com decisão de aprovação (`ExecutionReceiptApprovalDecision`) e arestas de dependência, junto com sinks em lote e store de trace com schema major. Âncora: `packages/core/src/index.ts`, `buildExecutionReceipt`.

11. **Benchmarks de observabilidade na árvore** — existem `observability-sinks.mjs`, `observability-no-sink.mjs` e `file-trace-store.mjs`; medem custo dos sinks e do store, mas os símbolos internos (ex.: régua de p95) não aparecem no código exibido e não podem ser confirmados. Âncora: `packages/core/benchmarks/observability-sinks.mjs` (símbolo interno não exibido).

12. **CI com workflows de release e supply chain** — existem `release-bot.yml`, `release-smoke.yml`, `supply-chain-audit.yml` e `provider-canary.yml` na árvore; o código interno do release-bot não foi mostrado, então sua arquitetura de papéis não pode ser confirmada a partir do código exibido. Âncora: `.github/workflows/release-bot.yml`, `.github/workflows/supply-chain-audit.yml`.

13. **Bench de avaliação com juiz e mock de upstream** — diretório `bench/` com `judge.mts`, `mock-upstream.mts`, `proxy.mts` e `merge-judge.mts` na árvore: avaliação de qualidade de roteamento contra upstream simulado (símbolos internos não exibidos). Âncora: `bench/src/judge.mts`, `bench/src/mock-upstream.mts`.

14. **Documentação de mecanismos como cidadã de primeira classe** — cerca de 45 docs por mecanismo (`durable-approvals.md`, `egress-policy.md`, `run-journal.md`, `evaluation-ci.md`, `plan-replay.md`, `checkpoint.md`), cada um correspondendo a um módulo exportado. Âncora: `docs/run-journal.md`, `docs/egress-policy.md`.

## Mecanismos que valem para o zylos

- **Hash canônico de conteúdo em aprovação** (`approval/durable.ts`, `stableJson`). O que é: identidade determinística do pedido derivada do conteúdo revisado. Por que importa: o zylos-approval (15.1–15.9) hoje tem hash duplicado no `zylos-task-durability`; o detalhe "id determinístico significa que pedido idêntico é o mesmo pedido" fecha brecha de aprovar uma coisa e executar outra (35.1/35.3 dependem disso).

- **Journal JSONL com fsync em lote e tolerância a linha rasgada** (`journal/jsonl-journal.ts`, `writeBatch`). O que é: log append-only com a propriedade "leitor vê registros inteiros, nunca metade". Por que importa: o rastro do zylos (14.4–14.6, 34.2) precisa sobreviver a `kill -9` (13.8); a semântica de janela de crash documentada ("tudo até o último lote está no disco; o lote na janela não") é o contrato certo para o verificador independente (14.10).

- **Egress como erro pré-transporte com recusa de caminho não verificável** (`errors.ts`, `EgressPolicyError`; `agent.ts` via `rejectUnsupportedEgress`). O que é: a política falha antes da conexão e também recusa caminhos que não conseguem impor a política. Por que importa: o zylos-egress (14.3) deve fazer o mesmo — recusar provedores plugáveis customizados que contornam o checker, não só filtrar URLs.

- **Redação no choke point único de escrita durável** (`memory/redacting-store.ts`, `RedactingStore`). O que é: decorador no store persistente, não em cada chamada; inclui a decisão deliberada de perder `compareAndSet` onde a redação quebraria integridade de hash. Por que importa: o item 35.7 (filtro antes do provedor) ganha um desenho melhor: redigir onde tudo passa (memória, checkpoints).

- **Orçamento que pula revisão mas deixa flag** (`index.ts`, `REVIEW_SKIPPED_DUE_TO_BUDGET_FLAG`). O que é: degradação por orçamento explícita e auditável. Por que importa: revisão pulada por custo vira flag no livro de evidências, não silêncio.

- **Kit de scorers com portão** (`eval/index.ts`, `evaluateGate`). O que é: scorers composíveis com veredito de portão tipado (`GateFailure`, `GateMetric`, `GatePolicy`, `GateVerdict`). Por que importa: o noturno do zylos (13.7, 22.6, 31.9) hoje compara métricas soltas; um portão tipado com falhas nomeadas dá regressão objetiva.

- **ACP cliente com sessão reaproveitada e usage cumulativo→delta** (`agent/acp-backend.ts`, `createAcpBackend`). O que é: conversão da leitura cumulativa de tokens do ACP em delta por turno, e system prompt injetado no primeiro turno. Por que importa: 27.15/27.26 vão esbarrar nos mesmos detalhes de protocolo; esses dois detalhes documentados poupam dias de descoberta.

## O que já existe no plano do zylos

- Aprovação durável com hash e expiração: **15.1–15.9** (inclui unificar os hashes duplicados em 15.9).
- Egress e governança no laço: **14.1–14.8** (a flag de revisão pulada complementa 14.5; a recusa de caminho não verificável complementa 14.3).
- Recibos de execução e journal verificável: **35.1** e **14.4/14.10**.
- ACP como agente externo e como cérebro: **27.15, 27.16, 27.25, 27.26** (testes de protocolo em 27.28).
- Memória com filtro de dados sensíveis: **35.7** (e 22.x para a memória semântica); teste de propriedade de mascaramento já em **26.3**.
- Portão de qualidade no CI/noturno: **13.7, 13.9, 22.6, 26.7**; o 34.18 já traz "laço de melhoria do próprio harness com portão".
- Recusar conteúdo que não cabe no formato da mensagem: **37.10** (saída garantida por esquema).
- Verificação de integridade de plugins/dependências: **32.9** e **35.11** cobrem o que o `supply-chain-audit.yml` e a quarentena de dependências fazem.
- O zylos cuidando dos próprios PRs e modo GitHub: **37.1** e **34.5** (o item adversarial abaixo é extensão, não substituto).

## O que construir no zylos (como e por quê)

O que falta no plano são duas coisas concretas:

**1. Kit de scorers nomeados com portão tipado.** O plano tem avaliação de RAG (22.6) e do coordenador (31.9) e um portão no laço do harness (34.18), mas nenhum módulo reutilizável de scorers com veredito de portão tipado. Crate provável: `crates/zylos-avaliacao` (ou módulo em `zylos-cli`), com trait `Scorer` (`fn pontuar(&self, run: &Execucao) -> Resultado<Score>`), scorers de custo, trabalho duplicado (comparar assinatura de ferramenta+argumento entre execuções), sem progresso (estado do checklist idêntico N turnos) e portão `avaliar_portao(&[Score], &PoliticaGate) -> Vec<FalhaGate>`. Passos: definir o registro de run compartilhado (34.2 já cria fixtures), depois os scorers, depois ligar ao noturno (13.7). Riscos: scorers de "sem progresso" dão falso positivo em tarefas longas de leitura; precisa janela configurável.

**2. Papéis adversariais no pipeline de release.** O 37.1 faz o zylos cuidar dos próprios PRs com um agente só. O repositório mostra uma esteira de release dedicada (workflows `release-bot.yml`, `release-smoke.yml`, `supply-chain-audit.yml`), mas o código interno com papéis separados não foi exibido — o que se copia é a ideia de separar quem propõe de quem audita, não um desenho confirmado. No zylos: extensão do 37.1 com duas conversas do coordenador (F31) — auditor roda com `ZYLOS.md` de revisão (37.2) e não vê o prompt do autor; merge só com os dois vereditos; divergência registrada como evidência (14.4). Passos: contrato do veredito em JSON com esquema (37.10), agregador determinístico, depois o modo GitHub (`@zylos`, 34.5). Riscos: custo extra por PR; limitar ao modo rascunho e amostragem.

Detalhe menor que vale copiar de graça: a semântica de degradação por orçamento com flag (revisão pulada = flag no livro), que se encaixa como campo extra no 14.5 sem fase nova.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.9 | P0 | 3 d | Falha de qualidade do noturno vira diagnóstico nomeado (custo, duplicação, sem progresso), não número solto | `cargo test -p zylos-avaliacao` com 5 casos semeados; portão do noturno falha com `FalhaGate` tipado quando um scorer passa do piso |
| F39.10 | P1 | 3 d | PRs do próprio zylos revisados por autor e auditor independentes, com divergência registrada | PR de teste: auditor não enxerga o prompt do autor (teste hermético); merge bloqueado sem os dois vereditos; divergência aparece no livro de evidências |
| F39.11 | P1 | 1 d | Revisão pulada por orçamento fica visível ao usuário, nunca silenciosa | Execução com teto baixo produz flag `revisao_pulada_orcamento` no livro de evidências e badge no rastro |
| F39.12 | P2 | 2 d | Segredo que o agente escreve na memória/checkpoint sai mascarado do disco | Teste de propriedade (26.3): nenhum padrão de credencial sobrevive a escrita no store; `compare_and_set` ausente onde há hash de aprovação |

## Licença e riscos de reaproveitamento
MIT (`LICENSE` no raiz e em `packages/core/LICENSE`). Permite cópia de desenho e até de código com atribuição — mas o código é TypeScript, então o reaproveitamento real é de semântica e testes, não de fontes. Riscos: (1) os hashes/erros são detalhes finos; copiar "de cabeça" reintroduz os bugs que o `stableJson` evita (ciclo, `undefined`, chaves desordenadas) — traduzir o teste, não só a função; (2) o ACP tem pegadinhas documentadas apenas em comentário (usage cumulativo, system prompt no primeiro turno) — virar itens de teste do 27.28; (3) revisão com papéis separados multiplica tokens por PR — manter amostragem.

## Recomendação (uma linha)
Estudar e portar para o zylos o hash canônico de aprovação, o portão tipado de scorers e a separação autor/auditor no release; ignorar o código TypeScript em si e usar os testes/comentários como especificação.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
1. Âncoras conferidas na árvore e no código: `approval/durable.ts`, `journal/jsonl-journal.ts`, `agent/acp-backend.ts`, `eval/index.ts`, `memory/redacting-store.ts`, `errors.ts`, `index.ts`, benchmarks, workflows e `bench/src` existem — nenhuma âncora inventada.
2. Símbolos citados confirmados: `DeterministicRouter`, `evaluateGovernance`, `GOVERNANCE_OVERRIDDEN_FLAG`, `REVIEW_SKIPPED_DUE_TO_BUDGET_FLAG`, `evaluateGate`, scorers (`costBudget`, `duplicateWork`, `noProgress` etc.), `buildExecutionReceipt`, `EVAL_STORE_SCHEMA_MAJOR`, `RoutingDeclarationRequiredError`, `EgressPolicyError`.
3. Detalhes finos batem com o código: `stableJson` rejeita ciclo/`undefined`/não-finito; `id` = `apr_<sha256 32>` sobre `runId+scope+boundary+hash`; janela de 50 ms sem reset, um write+fsync por lote, tolerância só à última linha rasgada; usage cumulativo→delta e system prompt no primeiro turno do ACP; `RedactingStore` sem `compareAndSet` (documentado no próprio arquivo).
4. Ressalva 1: o relatório afirma que `TokenBudgetExceededError`/`CostBudgetExceededError` "nunca são lançados" — verdade pelo doc comment de `errors.ts`, mas é contrato por documentação, não garantia verificável no trecho exibido.
5. Ressalva 2: itens 11–13 (benchmarks, workflows de release, bench com juiz) baseiam-se apenas na árvore de arquivos; o relatório reconhece isso, mas o texto das seções 12–13 descreve finalidades ("medem custo", "avaliação de qualidade de roteamento") que não se pode confirmar pelo código exibido.
6. Contagem de "~45 docs por mecanismo" é aproximada; docs/*.md têm ~40 arquivos e nem todos são "por mecanismo" (há providers, glossário, branding) — leve exagero.
7. Referências cruzadas ao plano do zylos (15.1–15.9, 14.3–14.10, 27.15–27.28, 34.18, 35.7/35.11, 37.1/37.10, 26.3, 32.9) todas existem no índice; os itens propostos F39.9–F39.12 não duplicam itens existentes (o portão tipado de scorers não tem equivalente no plano).
8. Prioridades plausíveis: F39.9 P0 se apoia em 13.7/34.18 existentes; F39.11 P1/1 d é consistente com a extensão do 14.5 descrita. Sem prioridade inflada detectada.
9. Licença MIT confirmada (`LICENSE` raiz e `packages/core/LICENSE`); a ressalva de que o reaproveitamento é de semântica, não de código TS, é correta.

## Conferência automática das âncoras

33 caminhos citados; todos encontrados na árvore do repositório. 55 símbolos citados; todos achados nos arquivos lidos.
