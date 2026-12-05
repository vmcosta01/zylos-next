> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# intelligencedev/manifold — relatório espectro

## Veredito (uma frase)
Manifold é um motor de agentes em Go real e bem testado cujas contribuições distintas para o zylos são o ginásio de memória determinístico (suíte sem LLM + scorecard + sweep por descendência coordenada) e a minificação lexical determinística de contexto por zonas (LexMinify), não a sua pilha de persistência.

## O que o repositório faz de verdade (lido no código)
- Motor de agente com loop de passos e paralelismo de ferramentas controlado por limite configurável (`internal/agent/engine.go`, campo `MaxToolParallelism`: <=0 ilimitado, 1 sequencial; `internal/agent/engine_tools.go`).
- Delegação agente-para-agente como capacidade do núcleo, sem passar por ferramenta HTTP (`internal/agent/engine.go`, campos `Delegator` e `TeamDelegator`).
- Rastro de profundidade de aninhamento para delegações (`internal/agent/engine.go`, campo `AgentDepth`).
- Harness guardado com rollback de stream: quando o validador rejeita uma tentativa já emitida, o callback recebe o número de caracteres que o consumidor deve descartar (`internal/agent/engine.go`, campo `OnStreamRollback` com contrato documentado no comentário; `internal/agent/engine_harness.go`).
- LexMinify: minificação determinística por caracteres/palavras sobre cópias das mensagens antes da chamada ao provedor, com níveis progressivos (1..6 mapeiam L0..L5), máscara de zonas e teto separado para o pedido atual; não muta o histórico permanente; `Engine{}` puro fica desligado (nível 0) e o default recomendado é 6 (`internal/agent/engine.go`, `DefaultLexMinifyLevel`, `LexMinifyLevel`, `LexMinifyZones`, `LexMinifyCurrentMax`; `internal/agent/engine_lexminify.go`; ligado em `cmd/agent/main.go`, `runOrchestrator`).
- Resumo contínuo por orçamento de tokens com reservas configuráveis e cauda mínima preservada em forma crua (`internal/agent/engine.go`, `SummaryReserveBufferTokens`, `SummaryMinKeepLastMessages`; `internal/agent/engine_summarization.go`; `internal/agent/memory/manager_tooldeps.go`).
- Checkpointer de runs retomáveis com interface de carregar/salvar por chave (`internal/agent/engine.go`, `RunCheckpointer`, campo `Checkpointer`; `internal/agent/engine_checkpoint.go`).
- Memória em crenças: promoção entre escopos com decaimento de confiança (0.85 na largura de escopo), piso de confiança 0.80, evidência mínima 2, decaimento por staleness (30 dias, 0.90), expiração e retração; promoção para escopo organizacional exige aprovação manual (`internal/agent/memory/belief/promotion.go`, `DefaultPromotionPolicy`, `LifecycleService.Promote`, `canPromote`).
- Memória evolutiva (busca → síntese → evolução) com pesos de ranking, lambda de MMR (0.7), cache de embedding de consulta com TTL (5 min), persistência com debounce (250 ms) e janitor (`internal/agent/memory/evolving.go`, `NewEvolvingMemory`, `resolveEvolvingMemoryConfig`).
- Camada de decisão com auto-aceitação determinística: aceita candidato só acima de piso de confiança (0.85), sem duplicata por hash de enunciado e sem conflito por similaridade Jaccard de tokens (piso 0.50, com stopwords próprias); conflito marca a decisão existente como `needs_review`, sem mutá-la e sem chamar LLM (`internal/agent/memory/decision/service_autoaccept.go`, `Service.AutoAcceptCandidates`, `findAutoAcceptConflict`, `statementSimilarity`, `decisionFillerTokens`).
- Ginásio de memória: sweep por descendência coordenada totalmente determinístico (sem LLM, sem rede), com guardrails que rejeitam candidato outright, empate determinístico mantendo o valor incumbente e juiz aplicado depois pelo orquestrador, fora do binário; artefatos JSON por run persistidos mesmo em falha parcial (`cmd/memgym-sweep/main.go`, `main`, chamada a `gym.Sweep` com `DefaultKnobs`/`Phase3Dimensions`; `internal/agent/memory/gym/sweep.go`, `score.go`, `knobs.go`, `restartparity.go`, `results.go`, `suite.go`).
- Binário do daemon com supervisor de egress e comandos de storage antes de subir o serviço (`cmd/agentd/main.go`, `egress.RunSupervisorCommand`, `runStorageCommand`).
- Captura de artefatos por episódio a partir de conectores (chat, git, tickets, transit) alimentando destilação de crenças e decisões (`internal/agent/engine_episodes.go`; `internal/agent/memory/artifact/connectors/chat.go`, `git.go`, `tickets.go`, `transit.go`).

## Mecanismos que valem para o zylos
1. **Ginásio de memória (suíte determinística + scorecard + sweep de knobs)** — `cmd/memgym-sweep/main.go` (chamada a `gym.Sweep`), `internal/agent/memory/gym/knobs.go`, `internal/agent/memory/gym/score.go`, `internal/agent/memory/gym/restartparity.go`. Importa porque dá avaliação objetiva, reprodutível e sem custo de LLM para políticas de memória (promoção, poda, ranking) — exatamente o que falta ao item 34.20 e ao baseline do 22.6. O padrão "avaliador determinístico + juiz LLM só nos finalistas, fora do binário" é transferível.
2. **LexMinify por zonas com teto no pedido atual** — `internal/agent/engine.go` (`LexMinifyLevel`, `LexMinifyZones`, `LexMinifyCurrentMax`), `internal/agent/engine_lexminify.go`, uso em `cmd/agent/main.go` (`runOrchestrator`). Importa porque comprime o prompt de forma determinística e reversível (histórico permanente intacto), complementando a eficiência de tokens do 25.2/37.6 sem os riscos de resumo por LLM.
3. **Rollback de stream do harness guardado** — `internal/agent/engine.go` (`OnStreamRollback`), `internal/agent/engine_harness.go`. Importa como referência direta para a F36: validar a tentativa e, se rejeitar, instruir o consumidor a descartar N caracteres já exibidos.
4. **Auto-aceitação determinística de decisões destiladas** — `internal/agent/memory/decision/service_autoaccept.go` (`Service.AutoAcceptCandidates`, `statementSimilarity`). Importa como padrão de portão sem modelo: piso de confiança + dedupe por hash + similaridade lexical com stopwords, com conflito virando fila de revisão humana — dialoga com o portão do 34.18.
5. **Checkpointer por fronteira de run** — `internal/agent/engine.go` (`RunCheckpointer`), `internal/agent/engine_checkpoint.go`. Já coberto pelo 37.5 em espírito; serve só como confirmação de desenho.

## O que já existe no plano do zylos
- **Checkpoints e retomada**: 37.5 cobre; o checkpointer do manifold é só confirmação.
- **Compactação de contexto**: 37.6 (`/contexto`, `/compactar`) e 35.8 (3 camadas: poda, memória, compactação) cobrem parte do que o resumo contínuo faz; LexMinify é o complemento não coberto.
- **Avaliação de RAG**: 22.6 (200 perguntas) cobre avaliação de recuperação; o ginásio cobre outra coisa (políticas de memória), não duplica.
- **Memória em camadas**: 34.20 (rastro bruto, wiki, skills) e 32.6 (curador de memória) cobrem a estrutura; falta o avaliador.
- **Harness guardado**: F36 em curso é o lugar natural do rollback de stream.
- **Revisor automático com pisos fixos**: 32.2 já cobre pisos no revisor de aprovações; o padrão de auto-aceitação determinística é insumo para o portão do 34.18 (memória), não para aprovações.

## O que construir no zylos (como e por quê)
1. **Ginásio de memória** — crate novo `crates/zylos-memgym` (ou módulo de testes em `zylos-rag`). Passos: (a) suíte de cenários determinísticos de memória (gravar, recuperar, promover, podar, sobreviver a restart) sem rede nem LLM; (b) scorecard com guardrails (precisão de recuperação, custo de tokens, paridade após restart); (c) sweep por descendência coordenada sobre knobs (limiares de promoção, pesos de ranking, tamanhos de janela) com empate mantendo o default; (d) artefatos JSON por run para auditoria. Ligado ao baseline do 34.20/22.6. Riscos: definir cenários representativos em português; sweep pode demorar — manter dimensões pequenas e paralelizar; depende de knobs de memória que só existirão com o 34.20.
2. **LexMinify determinístico por zonas** — módulo `zylos-contexto/minificar.rs` no crate do agente. Passos: níveis progressivos sobre cópias das mensagens antes da chamada ao provedor; máscara de zonas (contexto runtime, histórico, ferramentas, sistema); teto mais fraco no pedido atual; histórico permanente nunca mutado; métrica de tokens antes/depois no rastro. Riscos: minificação agressiva pode quebrar ferramentas sensíveis a formatação (JSON de tool calls) — excluir zona de tool calls nos níveis altos e validar no ginásio.
3. **Rollback de stream no harness (F36)** — callback `rollback_stream(n_chars)` no laço do agente do zylos: quando o validador rejeita a tentativa, emite o delta de descarte para o cockpit/CLI. Esforço pequeno; risco baixo; só a interface com o streaming do gateway merece cuidado.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.4 | P1 | 4 | Zylos ganha avaliação objetiva e reprodutível das políticas de memória do 34.20, sem custo de LLM | `cargo run -p zylos-memgym -- sweep` gera `sweep-summary.json` com scorecard; empates mantêm o default; suíte roda sem rede |
| F39.5 | P1 | 3 | Eficiência de tokens do 25.2/37.6 ganha um mecanismo determinístico adicional, com histórico intacto | Com nível alto ativo, tokens do prompt caem medido no rastro; histórico persistido é idêntico byte a byte ao sem minificação; tool calls não minificados |
| F39.6 | P1 | 1 | F36 ganha rollback de stream: nada de resposta rejeitada fica visível para o usuário | Teste E2E: tentativa rejeitada após 200 caracteres emitidos → UI descarta exatamente 200 e mostra a tentativa seguinte |
| F39.7 | P2 | 2 | Portão do 34.18 ganha o padrão de auto-aceitação sem LLM: piso de confiança + dedupe por hash + similaridade lexical com fila de revisão | Teste de propriedade: nenhum candidato abaixo do piso ativa; conflito por Jaccard ≥ 0.5 vira fila de revisão, não mutação |

## Licença e riscos de reaproveitamento
MIT — reaproveitamento livre, inclusive comercial. Riscos: o restante da pilha (Postgres, pgx, Keycloak, ClickHouse, Vue) colide com a arquitetura Rust/SQLite do zylos e deve ficar só como inspiração de desenho; LexMinify agressivo pode degradar ferramentas sensíveis a formato; o sweep do ginásio só faz sentido depois que as knobs de memória do 34.20 existirem de fato.

## Recomendação (uma linha)
Absorver o ginásio de memória e o LexMinify como itens F39 (avaliação determinística e compressão de contexto), usar o rollback de stream como insumo imediato da F36 e ignorar a pilha de persistência do manifold.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras conferidas no código: `MaxToolParallelism`, `Delegator`/`TeamDelegator`, `AgentDepth`, `OnStreamRollback`, `RunCheckpointer`, campos LexMinify e `DefaultLexMinifyLevel = 6` existem em `internal/agent/engine.go` conforme descrito.
- Números conferidos: promoção (0.80/0.85/2/30 dias/0.90, manual para escopo org) bate com `promotion.go`; auto-aceitação (0.85, Jaccard 0.50, hash de enunciado, `needs_review` sem LLM) bate com `service_autoaccept.go`; MMR 0.7, TTL 5 min, debounce 250 ms batem com `evolving.go`.
- Ginásio: `cmd/memgym-sweep/main.go` confirma sweep determinístico sem LLM/rede, guardrails, empate mantendo incumbente, juiz fora do binário e artefatos persistidos mesmo em falha parcial.
- Não há duplicação com o plano: o relatório marca o checkpointer como só confirmação do 37.5 e distingue o ginásio do 22.6; os itens F39.4–F39.7 são novos (o índice diz que a campanha começa em F39).
- Ressalva 1: o juiz do sweep está hardcoded como `claude_fable_5` no comentário do binário — dependência de modelo específico que o relatório não menciona ao propor a transferência do padrão.
- Ressalva 2: `engine_harness.go`, `restartparity.go` e `score.go` só aparecem na árvore; seus conteúdos não foram auditados, então as afirmações sobre rollback (contrato do callback) e paridade de restart repousam parcialmente no comentário de `engine.go`.
- Ressalva 3: os itens começam em F39.4, sugerindo F39.8–39.3 já ocupados; o relatório não justifica a numeração nem confirma ausência de colisão.
- Ressalva 4: F39.4 é P1 com dependência declarada das knobs do 34.20 (ainda inexistentes) — prioridade e dependência convivem sem sequenciamento explícito.
- Licença MIT e rejeição da pilha de persistência (Postgres/pgx/Keycloak/ClickHouse) são coerentes com a árvore e com o plano Rust/SQLite do zylos.

## Conferência automática das âncoras

27 caminhos citados; todos encontrados na árvore do repositório. 30 símbolos citados; todos achados nos arquivos lidos.
