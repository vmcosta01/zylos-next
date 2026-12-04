> Rascunho: gpt-6-astra. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# browser-use/terminal — relatório espectro

## Veredito (uma frase)
É um motor de agente Rust real e bem testado, com portas de segurança sólidas (política de comandos em três camadas, guardião com circuit breaker fail-closed, decisão pura separada de I/O) que valem como referência direta para o zylos — com uma pegadinha importante: o "proxy de rede" é uma costura honestamente declarada no código, não um MITM funcionando.

## O que o repositório faz de verdade (lido no código)

1. **Motor de agente assíncrono em reescrita paralela.** O crate `browser-use-agent` é o motor novo sobre a camada `browser-use-llm` neutra de provedor; a `lib.rs` documenta a estratégia B (reescrita ao lado do legado, com testes de paridade codex) e avisa que partes ainda são andaime congelado. Âncoras: `crates/browser-use-agent/src/lib.rs` (`browser_use_agent`), `crates/browser-use-agent/src/entrypoint/mod.rs` (`run_session_with_config`).
2. **Laço de ferramentas com buffer fundido.** O `entrypoint` monta config → provedor → driver → laço, com buffer compartilhado `Arc<Mutex<Vec<Message>>>` entre o `FusionRecorder` e o `TurnState` (a saída da ferramenta entra no próximo prompt). Âncora: `crates/browser-use-agent/src/entrypoint/mod.rs` (`RecordedBuffer`).
3. **Decisões puras separadas do I/O.** O módulo `decision` é o núcleo síncrono unit-testável. Exemplo mínimo e real: classificação de paralelismo de ferramenta (leitura/escrita de RwLock). Âncora: `crates/browser-use-agent/src/decision/tool_decision.rs` (`classify_parallelism`, `ToolParallelism`).
4. **Política de execução de comandos com três camadas compostas.** `check_amended` compõe exatamente: canonicalizar → aplicar emenda (prefixo allow) → checar contra a política com heurísticas de fallback; um `Prompt` de heurística vira `Allowed` quando existe emenda com prefixo correspondente (testado no próprio arquivo). Âncoras: `crates/browser-use-agent/src/execpolicy/amend.rs` (`check_amended`), `crates/browser-use-agent/src/execpolicy/canonicalize.rs` (`canonicalize_command`).
5. **Emendas de política idempotentes e nunca sobre regra proibida.** `Policy::amend` deduplica prefixos; prefixo vazio é ignorado (no-op, não erro); emenda só instala regra de **allow** — uma proibição com prefixo igual ou mais longo continua vencendo (documentado como paridade codex via `.max()`). Âncora: `crates/browser-use-agent/src/execpolicy/amend.rs` (`Policy::amend`).
6. **Proxy de rede: a fiação é real, a interceptação é costura declarada.** O código diz em comentário "HONESTY": não há MITM, TLS, SOCKS5 nem CA real; o que existe é allowlist/denylist pura (`allows_host`, negação vence), listener de loopback real para exercer handle/shutdown, e CA placeholder rotulada ("NEVER trust it"). Âncoras: `crates/browser-use-agent/src/network/proxy.rs` (`NetworkProxyRuntime::allows_host`, `generate_seam_ca_pem`, `SEAM_CA_PEM_PLACEHOLDER`), `crates/browser-use-agent/src/network/allowlist.rs` (`host_matches_any`).
7. **Guardião fail-closed com circuit breaker puro e determinístico.** Máquina de estados `Closed → Open (após 3 falhas consecutivas, `FAILURE_THRESHOLD = 3`) → HalfOpen (1 tentativa por janela, `trial_outstanding`)`, cooldown de 30 s, tempo injetado (`allows_call_at`, `record_failure_at`). Quando nega, "o chamador DEVE negar". Âncora: `crates/browser-use-agent/src/guardian/circuit.rs` (`CircuitBreaker::allows_call_at`), mais `crates/browser-use-agent/src/guardian/reviewer.rs` e `crates/browser-use-agent/src/guardian/approval.rs` (na árvore).
8. **Sessão com retomada por replay, fork e rollback canônico.** Retomada = reduzir o log de eventos; rollback = um evento `session.rollback` no log e o redutor aplica ao reproduzir (nada é reescrito); fork tem modos `None/All/Summary/LastN` contando viradas de turno reais, não mensagens — e, neste caminho, `Summary` é tratado como `All` (histórico completo reconstruído, sem comportamento distinto). Âncoras: `crates/browser-use-agent/src/session/resume.rs` (`history_from_events`, `fork_history_from_events`, `history_after_rollback`), `crates/browser-use-agent/src/session/rollback.rs`.
9. **Subagentes com opções tipadas e limite de concorrência.** Confirmei no código: `MultiAgentV2Options` com `max_concurrent_threads_per_session` (padrão 4) e timeouts de espera; os módulos de spawn, mailbox, depth, role, registry e tree existem na árvore (código não mostrado, mas presentes). Âncoras: `crates/browser-use-agent/src/config_overrides.rs` (`MultiAgentV2Options`), `crates/browser-use-agent/src/subagents/spawn.rs`, `crates/browser-use-agent/src/subagents/mailbox.rs`, `crates/browser-use-agent/src/subagents/depth.rs`.
10. **Compaction de contexto por modelo, com contabilidade de tokens.** Âncoras: `crates/browser-use-agent/src/compact/mod.rs`, `crates/browser-use-agent/src/context/accounting.rs` (`TokenUsage`, importado pelo entrypoint).
11. **Hooks com runtime próprio** (ganchos de evento do agente; presentes na árvore com config, event e testes). Âncora: `crates/browser-use-agent/src/hooks/runtime.rs`.
12. **Skills com descoberta, injeção e menção** (módulos presentes na árvore). Âncoras: `crates/browser-use-agent/src/skills/discovery.rs`, `crates/browser-use-agent/src/skills/inject.rs`, `crates/browser-use-agent/src/skills/mention.rs`.
13. **MCP como cliente** (stdio, HTTP, OAuth, protocolo, manager; presentes na árvore). Âncoras: `crates/browser-use-agent/src/mcp/oauth.rs`, `crates/browser-use-agent/src/mcp/stdio.rs`.
14. **Executor vivo sobre runtime com journal SQLite e reinício controlado.** `run_blocking` reinicia até 16 vezes quando há mail de gatilho pendente após cancelamento, e registra `session.failed` se faltar. Âncora: `crates/browser-use-agent/src/live_executor.rs` (`RuntimeAgentExecutor::run_blocking`, `append_session_failed_if_missing`).
15. **Histórico de shell persistente com lock, permissão 0o600 e corte por bytes.** Retries de lock (10×5 ms), `mode(0o600)` no Unix com correção de permissão existente, corte a 90 % do teto preservando a entrada mais nova. Âncora: `crates/browser-use-agent/src/history.rs` (`append_message_history_entry`, `enforce_message_history_limit`).

Também existe `crates/browser-use-agent/src/sandbox_backends/` (linux, seatbelt, policy, provider) na árvore, alinhado ao F17 — não aparece no trecho de código mostrado, então fica como pista a confirmar.

## Mecanismos que valem para o zylos

**1. Política de comandos em três camadas com canonicalização.**
- O que é: toda decisão de permitir/promptar/proibir um comando passa por canonicalizar o argv, aplicar emendas de allow-prefix e avaliar regras de prefixo com heurísticas de fallback; emenda nunca derruba uma proibição.
- Onde: `crates/browser-use-agent/src/execpolicy/amend.rs` (`check_amended`, `Policy::amend`), `crates/browser-use-agent/src/execpolicy/canonicalize.rs` (`canonicalize_command`).
- Por que importa: o 34.1 do plano pede um classificador determinístico de risco por raio de explosão; a canonicalização antes de classificar é a peça que evita bypass por variante de comando (`./x`, caminho absoluto, argumentos trocados). A ordem fixa (emenda → checar) é um contrato fácil de testar — o teste de `amendment_flips_prompt_to_allowed` já demonstra o padrão.

**2. Circuit breaker fail-closed no revisor.**
- O que é: máquina de estados pura que nega ações do agente quando o revisor falha repetidamente (3 falhas → 30 s de negação → 1 tentativa de prova; falha na prova reabre).
- Onde: `crates/browser-use-agent/src/guardian/circuit.rs` (`CircuitBreaker`, com testes unitários inline).
- Por que importa: o F14 liga governança no laço do agente, mas o plano não diz o que fazer quando o próprio verificador (egress, juiz, revisor) fica doente. Fail-closed com tempo injetado é o padrão que falta, e é 100 % determinístico em teste. Note: o código marca isto como adição própria ("browser-use addition, NOT codex parity") — é desenho do repositório, não do codex.

**3. Allowlist/denylist de rede por execução, com negação vencendo.**
- O que é: padrões de domínio por agente, avaliados como `!deny && allow`; o contexto do ambiente carrega as listas (`EnvironmentNetworkContext`).
- Onde: `crates/browser-use-agent/src/network/proxy.rs` (`NetworkProxyRuntime::allows_host`), `crates/browser-use-agent/src/network/config.rs`, `crates/browser-use-agent/src/config_overrides.rs` (`EnvironmentNetworkContext`).
- Por que importa: alimenta o 14.3 (egress de verdade) com a semântica de precedência e o fato de a decisão poder ser pura e testável sem proxy no fio.

**4. Retomada por replay com rollback canônico via evento no log.**
- O que é: estado da sessão reconstruído reduzindo o journal; rollback não reescreve o passado, acrescenta um evento que o redutor respeita; fork carrega N viradas de turno.
- Onde: `crates/browser-use-agent/src/session/resume.rs` (`history_after_rollback`, `fork_history_from_events`), `crates/browser-use-agent/src/session/reconstruct.rs`.
- Por que importa: o 37.5 pede checkpoints e voltar atrás; o desenho "rollback como evento aplicado no replay" é mais simples e auditável do que snapshots, e casa com o 26.5 (lease/réplicas) porque o log é a fonte única.

**5. Honestidade de costura documentada no código.**
- O que é: o módulo de proxy declara explicitamente o que é real e o que é placeholder (`SEAM_CA_PEM_PLACEHOLDER`, "NEVER trust it").
- Onde: `crates/browser-use-agent/src/network/proxy.rs` (`generate_seam_ca_pem`).
- Por que importa: método replicável no zylos (o detector de simulação do 13.5 ganha um aliado em nível de fonte).

## O que já existe no plano do zylos

- **Allowlist de saída e decisão de rede** → 14.3 (egress de verdade), reforçado por 14.2 (perfil da ferramenta diz o que sai). Não duplicar: só copiar a semântica de precedência e os testes.
- **Segredos por domínio, cofre por tenant** → 16.5; tokens pessoais em 16.6.
- **Landlock/Seatbelt** → 17.11 e 17.12; sandbox nativo do SO consolidado em 32.5.
- **Classificador de comando** → 34.1 (a canonicalização do item 1 acima é um reforço, não fase nova).
- **Checkpoints/rollback de execução** → 37.5; a ideia de "rollback como evento no log" é um desenho para implementar o 37.5, não item novo. O journal com durabilidade informa o 26.5.
- **Subagentes declarados com limites** → 37.13; hooks do laço → 37.3; skills com carregamento progressivo → 37.12; compaction → 37.6; cliente MCP (OAuth, stdio) → 37.16/27A.
- **Modo paralelo/serial de ferramenta** → tangenciado por 34.22 e 32.10; o classificador `RwLock` é trivial e não justifica item.

## O que construir no zylos (como e por quê)

**1. Canonicalização antes do classificador de comandos (refino do 34.1).**
- Crate/módulo: `crates/zylos-ferramentas/src/comando_canonico.rs` (novo), consumido pelo classificador do 34.1 e pela governança do 14.1.
- Passos: (a) portar a ideia de `canonicalize_command` — resolver caminho do binário, normalizar flags e env; (b) compor decisão na ordem fixa: emendas de "sempre permitir" (o 15.5 já tem regras lembradas) → heurísticas de raio de explosão → regras de proibição; (c) proibição vence empatando ou com prefixo mais longo (contrato `.max()` do repositório).
- Riscos: canonicalização incompleta cria falso negativo (comando disfarçado); mitigar com fuzzing do parser (26.2) e testes de propriedade.

**2. Circuit breaker fail-closed para verificadores do zylos.**
- Crate/módulo: `crates/zylos-agente/src/governanca/circuito.rs` (novo), plugado na trait de governança do 14.1.
- Passos: (a) máquina de estados pura com tempo injetado (cópia conceitual do desenho de `CircuitBreaker`, não do código); (b) aplicar ao egress (14.3), ao revisor de aprovação (32.2) e ao juiz de objetivo (32.3); (c) quando aberto, a ação é negada e vira evidência no livro (14.4), nunca silenciosamente permitida.
- Riscos: falso positivo trava o agente; medir taxa de abertura no noturno (13.7) antes de apertar o limiar.

**3. Honestidade de costura como prática verificada.**
- Módulo: estender `scripts/checar_simulados.sh` (13.5) para exigir que todo placeholder tenha rótulo type-level (constante nomeada com `SEAM`/`SIMULADO`) e teste que falha se o placeholder for consumido em caminho de produção.
- Risco: baixo; é processo, não código crítico.

O proxy MITM de rede **não** vale como item: no repositório é costura; no zylos o egress do 14.3 já cobre o controle no ponto de chamada, e um MITM real traria carga de CA/TLS desproporcional.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.91 Canonicalização de comando antes do classificador (refino do 34.1): resolver binário, normalizar argv, ordem fixa emenda→heurística→proibição; proibição com prefixo maior vence | P1 | 3 d | Comandos disfarçados (`./cargo`, caminho absoluto) deixam de escapar do portão de risco | 30 casos de bypass em `tests/` passando: mesma decisão canônica para variantes do mesmo comando; fuzz do normalizador sem pânico |
| F39.92 Circuit breaker fail-closed nos verificadores (egress 14.3, revisor 32.2, juiz 32.3): 3 falhas seguidas → nega por 30 s → 1 prova; estado aberto vira evidência | P0 | 2 d | Nenhuma ação sensível é aprovada quando o verificador está doente; o usuário vê no livro que o portão fechou | Teste determinístico da máquina de estados (tempo injetado) + e2e: revisor forçado a falhar 3× → próxima ação negada e registrada |
| F39.93 Placeholders rotulados e verificáveis (extensão do 13.5): constante nomeada por costura + teste que falha se placeholder chegar a caminho de produção | P2 | 1 d | Documentação "o que funciona" passa a ser conferida pelo CI, não por promessa | CI falha ao injetar placeholder em rota de produção; detector do 13.5 atualizado |

(Rollback como evento no log não é item novo: já é coberto pelo 37.5 — a ideia fica como desenho de implementação citado naquele item.)

## Licença e riscos de reaproveitamento

- Licença MIT: reaproveitamento livre, inclusive trechos literais, com atribuição no `deny.toml`/NOTICE.
- O código é uma reengenharia de paridade com o Codex (comentários citam arquivos e linhas do codex-rs); os desenhos são sólidos, mas muito acoplados às convenções do projeto de origem — portar ideias e testes, não arquivos inteiros.
- O proxy de rede é o maior risco de cópia ingênua: parece pronto e não intercepta nada; só o núcleo puro de allowlist vale.
- Partes do motor ainda são andaime congelado (documentado na `lib.rs`); vários módulos citados (hooks, skills, MCP, sandbox_backends, subagentes além das opções) só foram confirmados pela árvore, não pelo corpo do código — verificar símbolo por símbolo antes de citar como funcional.
- Default de modelo embutido aponta para `"gpt-5.5"` (`BUNDLED_DEFAULT_MODEL` em `config_model.rs`) — irrelevante para o zylos, mas mostra que constantes de paridade não devem ser copiadas sem leitura.

## Recomendação (uma linha)
Reaproveitar como referência de desenho (não de código inteiro) os itens F39.91 e F39.92, que fecham duas lacunas reais do plano — canonicalização antes do risco e fail-closed quando o verificador cai.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Âncoras conferidas no código mostrado: `check_amended`/`Policy::amend` (amend.rs), `classify_parallelism`, `RecordedBuffer`, `CircuitBreaker::allows_call_at` (threshold 3, cooldown 30 s, tempo injetado), seam HONESTY do proxy (`SEAM_CA_PEM_PLACEHOLDER`, `allows_host`), `history_after_rollback`/`fork_history_from_events` (Summary tratado como All, viradas de turno), restart < 16 em `run_blocking`, `0o600`/10×5 ms/90 % em history.rs, `MultiAgentV2Options` (default 4), `BUNDLED_DEFAULT_MODEL = "gpt-5.5"` — todas existem e sustentam o relatório.
- Achado: a semântica "proibição com prefixo igual/mais longo vence" e "emenda nunca sobre regra proibida" está só em comentário/paridade codex no código mostrado; não há teste exibido que a cubra — o aceite do F39.91 deveria incluir esse caso.
- Achado: `host_matches_any` (allowlist.rs) e `rollback.rs`/`reviewer.rs` não têm corpo exibido; o relatório mesmo sinaliza isso, mas a afirmação "negação vence" também depende de corpo não mostrado.
- Achado: itens de árvore sem corpo (hooks, skills, MCP, sandbox_backends, subagentes além das opções) são citados como presentes; o relatório já se autocorrige, mas a tabela F39 não depende deles — sem duplicação.
- Duplicação com o plano: nenhum dos três itens propostos duplica fase; 34.1, 14.1/14.3/14.4, 32.2/32.3, 37.5, 15.5, 13.5, 26.2 existem no índice e os itens são posicionados como refinos — correto.
- Prioridade: F39.92 como P0 é defensável (fail-closed de verificador), mas o plano não declara lacuna equivalente; marcar como "novo risco identificado" deixaria a justificativa mais honesta. F39.93 como P2 está bem calibrado.
- O aviso sobre andaime congelado na `lib.rs` está correto e o relatório o respeita; licença MIT compatível com reaproveitamento.

## Conferência automática das âncoras

29 caminhos citados; todos encontrados na árvore do repositório. 42 símbolos citados; não achados nos arquivos lidos: `browser_use_agent`.
