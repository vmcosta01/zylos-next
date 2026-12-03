> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# intelligencedev/manifold — relatório espectro

## Veredito (uma frase)
Manifold é um motor de agentes em Go real e bem testado cujas contribuições distintas para o zylos são o ginásio de memória determinístico (suíte sem LLM + scorecard + sweep por descendência coordenada) e a minificação lexical determinística de contexto por zonas (LexMinify), não a sua pilha de persistência.

## O que o repositório faz de verdade (lido no código)
- Motor de agente com loop de passos, paralelismo de ferramentas controlado por semáforo (`sem` com capacidade `MaxToolParallelism`) e delegação agente-para-agente como capacidade do núcleo (`internal/agent/engine.go`, campo `MaxToolParallelism`, `Delegator`; `internal/agent/engine_tools.go`, `dispatchToolsAtStep`).
- Rastro de profundidade de aninhamento para delegações (`internal/agent/engine.go`, `Engine.AgentDepth`).
- Harness guardado que roda o loop em modo "guarded chat": valida a tentativa e, se rejeita, chama rollback de stream já emitido com o número de caracteres a descartar (`internal/agent/engine.go`, `Engine.OnStreamRollback`; `internal/agent/engine_harness.go`, `engineStreamObserver.Reset`).
- Histórico permanente do harness fica íntegro; o provedor vê só uma cópia minificada, reconstruída depois com prefixo original + tentativas novas (`internal/agent/engine_harness.go`, `applyProviderContentToHarness`, `appendHarnessAttempts`).
- LexMinify: níveis progressivos (config 1..6 mapeia L0..L5) sobre cópias das mensagens antes da chamada ao provedor, com máscara de zonas (runtime context, histórico, ferramentas, assistente, prompt de sistema) e teto separado para o pedido atual; não altera o histórico; o default de produto vem de `config.LexMinify.EngineSettings()` e `Engine{}` puro fica desligado (`internal/agent/engine.go`, `LexMinifyLevel`, `LexMinifyZones`, `LexMinifyCurrentMax`, `DefaultLexMinifyLevel`; `internal/agent/engine_lexminify.go`; ligado em `cmd/agent/main.go`, `runOrchestrator`).
- Resumo contínuo por orçamento de tokens com reservas configuráveis, cauda mínima preservada e preservação da cadeia ferramenta→assistant ao cortar (`internal/agent/engine_summarization.go`, `maybeSummarize`, `adjustCutIndexForToolDeps`, `adjustCutIndexForLatestUser`).
- Checkpointer de runs retomáveis: resultados de ferramentas por passo salvos e reutilizados, chave = passo + ID da chamada (`internal/agent/engine_tools.go`, `checkpointedToolResult`, `executeToolCallForStep`; `internal/agent/engine.go`, `Checkpointer`).
- Memória em crenças: episódios por objetivo, destilação com trilha de auditoria, promoção entre escopos com decaimento de confiança (0.85 na largura de escopo, piso 0.80 de confiança, evidência mínima 2), expiração, decaimento por staleness e retração; promoção para escopo organizacional exige aprovação manual (`internal/agent/engine_episodes.go`, `distillBeliefs`, `recordRunEpisode`, `captureArtifacts`; `internal/agent/memory/belief/promotion.go`, `LifecycleService.Promote`, `PromotionPolicy`, `canPromote`).
- Memória evolutiva (busca → síntese → evolução) com pesos de ranking, MMR, cache de embedding de consulta com TTL, persistência com debounce (250 ms) e janitor (`internal/agent/memory/evolving.go`, `NewEvolvingMemory`, `resolveEvolvingMemoryConfig`).
- Camada de decisão com auto-aceitação determinística: aceita candidato só acima de piso de confiança (0.85), sem duplicata por hash de enunciado e sem conflito por similaridade Jaccard de tokens (piso 0.50, com stopwords próprias); conflito marca `needs_review` na decisão existente, sem mutar nem chamar LLM (`internal/agent/memory/decision/service_autoaccept.go`, `Service.AutoAcceptCandidates`, `findAutoAcceptConflict`, `statementSimilarity`; acionado por `internal/agent/engine_episodes.go`, `autoActivateDecisionCandidates`).
- Ginásio de memória: suíte determinística sem LLM/rede, scorecard, paridade de restart e sweep por descendência coordenada sobre knobs, com empate determinístico mantendo o valor incumbente e juiz aplicado depois, fora do binário, só sobre finalistas; artefatos JSON por run persistidos mesmo em falha parcial (`cmd/memgym-sweep/main.go`, `gym.Sweep`; `internal/agent/memory/gym/`, pacote com `sweep.go`, `score.go`, `knobs.go`, `restartparity.go`, `results.go`, `suite.go`).
- Binário do daemon com supervisor de egress e comandos de storage antes de subir o serviço (`cmd/agentd/main.go`, `egress.RunSupervisorCommand`, `runStorageCommand`).
- Capture de artefatos por episódio a partir de conectores (chat, git, tickets, transit) alimentando destilação de crenças e decisões (`internal/agent/engine_episodes.go`, `captureArtifacts`; `internal/agent/memory/artifact/connectors/`).

## Mecanismos que valem para o zylos
1. **Ginásio de memória (suíte determinística + scorecard + sweep de knobs)** — `cmd/memgym-sweep/main.go` (`gym.Sweep`), `internal/agent/memory/gym/score.go` (`BuildScorecard`), `internal/agent/memory/gym/knobs.go` (`DefaultKnobs`, `Phase3Dimensions`), `internal/agent/memory/gym/restartparity.go`. Importa porque dá avaliação objetiva, reprodutível e sem custo de LLM para políticas de memória (promoção, poda, ranking) — exatamente o que falta ao item 34.20 e ao baseline do 22.6. O padrão "avaliador determinístico + juiz LLM só nos finalistas, fora do binário" é transferível.
2. **LexMinify por zonas com teto no pedido atual** — `internal/agent/engine.go` (`LexMinifyLevel`, `LexMinifyZones`, `LexMinifyCurrentMax`), `internal/agent/engine_lexminify.go`, uso em `cmd/agent/main.go` (`runOrchestrator`). Importa porque comprime o prompt de forma determinística e reversível (histórico permanente intacto, inclusive no harness), complementando a eficiência de tokens do 25.2/37.6 sem os riscos de resumo por LLM.
3. **Rollback de stream do harness guardado** — `internal/agent/engine.go` (`OnStreamRollback`), `internal/agent/engine_harness.go` (`engineStreamObserver.Reset`). Importa como referência direta para a F36: validar a tentativa e, se rejeitar, instruir o consumidor a descartar N caracteres já exibidos.
4. **Auto-aceitação determinística de decisões destiladas** — `internal/agent/memory/decision/service_autoaccept.go` (`Service.AutoAcceptCandidates`). Importa como padrão de portão sem modelo: piso de confiança + dedupe por hash + similaridade lexical com stopwords, com conflito virando fila de revisão humana — dialoga com o portão do 34.18.
5. **Checkpointer por passo de ferramenta** — `internal/agent/engine_tools.go` (`checkpointedToolResult`), `internal/agent/engine.go` (`Checkpointer`). Já coberto pelo 37.5 em espírito; serve só como confirmação de desenho (chave = passo + ID da chamada).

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

## Conferência automática das âncoras

21 caminhos citados; todos encontrados na árvore do repositório. 41 símbolos citados; todos achados nos arquivos lidos.
