# Catálogo — lote 038

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 13 · descartar 35 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [severity1/claude-code-prompt-improver](https://github.com/severity1/claude-code-prompt-improver) | garimpar | Motor de ganchos declarativo pequeno e bem testado (regras JSON validadas, injeção de contexto por prioridade), útil como referência de desenho para os ganchos do laço do agente, mas é Python e acoplado ao Claude Code. |
| 2 | [sgl-project/sglang](https://github.com/sgl-project/sglang) | garimpar | É um motor de inferência/serving de LLM, não agentes, mas o roteador Rust (sgl-router) tem mecanismos concretos de gateway multi-worker reaproveitáveis como referência para o gateway do zylos. |
| 3 | [shadiazzeh11/claude-meta-skills](https://github.com/shadiazzeh11/claude-meta-skills) | garimpar | Conjunto funcional de hooks Python/Bash para o Claude Code (portão de escrita, verificador de conclusão, recuperação de contexto) com instalação idempotente e suíte de validação grande, mas acoplado ao formato de settings/hooks do Claude Code, não ao Rust do zylos. |
| 4 | [sheitabrk/backend-design](https://github.com/sheitabrk/backend-design) | garimpar | Plugin de hooks/skills para Claude Code com código Python real de checagem pré-escrita (segurança, migrações, reflexos de backend), útil como referência de regras heurísticas para os ganchos e skills do zylos, mas não é orquestração de agentes nem Rust. |
| 5 | [siddharthkandan/universal-remote-control](https://github.com/siddharthkandan/universal-remote-control) | garimpar | Código real (bash+Python) de coordenação multi-CLI via tmux + servidor MCP com SQLite; a maior parte já é coberta pelo plano, mas há mecanismos pontuais (heartbeat com % de contexto, circuit breaker por agente, sinal de inbox O(1)) que valem uma garimpada. |
| 6 | [skillpanel/maister](https://github.com/skillpanel/maister) | garimpar | Plugin de prompts/hooks para Claude Code e Copilot CLI (sem Rust), mas tem código real de motor de workflows com validação de grafo, overlays, checkpoints e um medidor de turnos/tokens por nó que pode informar fases do zylos. |
| 7 | [smtg-ai/claude-squad](https://github.com/smtg-ai/claude-squad) | garimpar | TUI Go funcional e madura para orquestrar vários agentes de código em worktrees git isolados com tmux e daemon de autoyes; mecanismos de isolamento por worktree, handoff (checkout/pausa/retomada) e monitoramento de sessões são aproveitáveis, embora o plano já cubra muito disso (F31, F37). |
| 8 | [snapsynapse/skill-provenance](https://github.com/snapsynapse/skill-provenance) | garimpar | Código real e bem defensado de verificação de integridade de skills (MANIFEST.yaml + SHA-256) e evals adversariais com canários, mas a maior parte já é coberta pelos itens 32.9 e 35.4 do plano. |
| 9 | [sno-ai/sno-station](https://github.com/sno-ai/sno-station) | garimpar | Código TypeScript real e extenso de memória/RAG (chunking, embeddings ONNX locais, busca híbrida RRF/BM25, SQLite criptografado) robusto e medido, mas em JS/TS, não Rust, e o plano zylos já cobre o núcleo em F22. |
| 10 | [sodiumsun/agenttrail](https://github.com/sodiumsun/agenttrail) | garimpar | Observador local de sessões de agentes (Claude Code e Codex) via hooks e leitura de logs, com painel de mapa — mecanismo concreto e reaproveitável para observabilidade do cockpit, mas JavaScript, não Rust |
| 11 | [softaworks/agent-trail](https://github.com/softaworks/agent-trail) | garimpar | Visualizador de sessões JSONL do Claude Code/Codex CLI em TypeScript com parser real, busca, SSE ao vivo e deteção de estado — mecanismo concreto de leitura de rastros de sessão que o plano cobre apenas parcialmente. |
| 12 | [songtonyli/claude-sqlite-plugin](https://github.com/songtonyli/claude-sqlite-plugin) | garimpar | Código real e funcional (TypeScript/Bun) de ingestão de sessões do Claude Code em SQLite com viewer web, SSE e servidor MCP — mecanismos pontuais aproveitáveis, mas quase tudo já coberto pelo plano. |
| 13 | [sopaco/terrain](https://github.com/sopaco/terrain) | garimpar | Código Rust real e denso de base de conhecimento de repositórios (scan, freshness, citações, busca, ACP, skills) que pode reaproveitar peças ao RAG/memória e ao ACP do zylos, embora a maior parte já esteja coberta pelo plano. |
| 14 | [shaharia-lab/slackcli](https://github.com/shaharia-lab/slackcli) | descartar | É um CLI TypeScript completo para Slack (auth, mensagens, canvas, emoji, busca), não tem nada de agentes/orquestração; mecanismos úteis (rate limit, retry, redação de segredos) já são cobertos pelo plano do zylos. |
| 15 | [shalomeir/gemini-plugin-cc](https://github.com/shalomeir/gemini-plugin-cc) | descartar | Plugin JavaScript para Claude Code que delega ao Gemini CLI via subprocesso; mecanismos (jobs em arquivo, wrapper de CLI) já cobertos pelo plano e em Rust |
| 16 | [shengranhu/adas](https://github.com/shengranhu/adas) | descartar | É um framework de pesquisa (ADAS) em Python para evoluir prompts/agentes em benchmarks acadêmicos (ARC, DROP, GPQA, MMLU, MGSM), sem gateway, CLI, cockpit, daemon, sandbox, memória/RAG nem MCP; nada reaproveitável para o plano Rust do zylos. |
| 17 | [sheredom/subprocess.h](https://github.com/sheredom/subprocess.h) | descartar | Biblioteca C de criação de subprocessos (single-header), sem relação com agentes; o zylos já executa processos via Rust std/tokio e o plano tem executores próprios. |
| 18 | [shichun-liu/agent-memory-paper-list](https://github.com/shichun-liu/agent-memory-paper-list) | descartar | Não há código algum: é apenas uma lista de artigos com README, licença e imagens, sem mecanismo reaproveitável. |
| 19 | [shipbook/shipbook-mcp](https://github.com/shipbook/shipbook-mcp) | descartar | Não há código real: 14 arquivos, zero bytes de código, apenas README, JSONs de configuração e SKILL.md de habilidades para o serviço externo Shipbook. |
| 20 | [shipstatic/plugin](https://github.com/shipstatic/plugin) | descartar | Repositório sem nenhum código: só manifestos de plugin (Claude/Codex/Cursor/Gemini), workflows de release e um SKILL.md descritivo, 0 KB de código. |
| 21 | [shipwright-ai/shipwright](https://github.com/shipwright-ai/shipwright) | descartar | Não há código algum: 42 arquivos, todos Markdown/JSON (metodologia, agentes e skills como prompts), zero bytes de código — nada executável ou reaproveitável para o zylos. |
| 22 | [shivyadavus/hipaalint](https://github.com/shivyadavus/hipaalint) | descartar | Linter TypeScript de conformidade HIPAA com detecção de PHI e servidor MCP próprio; domínio de saúde/regulação, sem mecanismo de agentes que o plano não cubra. |
| 23 | [shmayro/singularity-claude](https://github.com/shmayro/singularity-claude) | descartar | Plugin para Claude Code, sem Rust: só 2 scripts bash de pontuação/telemetria de skills e vários Markdowns; mecanismo trivial e já coberto pelas fases de memória/skills do plano. |
| 24 | [shopify/liquid-skills](https://github.com/shopify/liquid-skills) | descartar | Não há nenhum código real: 23 arquivos, zero bytes de código, é só documentação de skills em Markdown e JSONs de configuração de plugin Claude, sobre temas Shopify Liquid — domínio sem relação com o zylos. |
| 25 | [shopify/shopify-ai-toolkit](https://github.com/shopify/shopify-ai-toolkit) | descartar | É um pacote de skills em Markdown/manifestos para agentes externos (Claude Code, Cursor, Hermes etc.) focado no ecossistema Shopify, com telemetria própria e scripts gerados; não há mecanismo de orquestração de agentes reutilizável pelo zylos. |
| 26 | [shopify/shopify-plugins](https://github.com/shopify/shopify-plugins) | descartar | Repositório sem nenhum código real: são só manifestos de plugin (JSON) e documentação/meta do GitHub, sem mecanismo aproveitável. |
| 27 | [show-karma/skills](https://github.com/show-karma/skills) | descartar | Coleção de skills em Markdown para o plugin Claude/Karma (documentação, sem código real além de um hook shell trivial), nada reaproveitável para o zylos. |
| 28 | [siathalysedi/evolver--evomap](https://github.com/siathalysedi/evolver--evomap) | descartar | JavaScript auto-evolutivo voltado a um hub externo (EvoMap) com sandbox/validação próprios; mecanismos já cobertos pelo plano e arquitetura incompatível com o zylos em Rust. |
| 29 | [silvakazu-cell/infiniteclaud](https://github.com/silvakazu-cell/infiniteclaud) | descartar | Plugin Python/JS para Claude Code com muito site promocional e mecanismos triviais (memória JSON, fuzzy matching, MCP server com fastmcp) já cobertos pelo plano; sem licença. |
| 30 | [sitemd-cc/sitemd](https://github.com/sitemd-cc/sitemd) | descartar | Repositório sem nenhum código real: é só conteúdo Markdown de um gerador de site estático (páginas, templates, tema), com zero bytes de código em qualquer linguagem — não há agente, orquestração nem nada reaproveitável em Rust. |
| 31 | [sjtu-sai-agents/ml-master](https://github.com/sjtu-sai-agents/ml-master) | descartar | Agente de pesquisa em Python para competições Kaggle via MCTS (fork de AI-Scientist/ADR estilo MLE-Bench), sem licença e sem mecanismo reaproveitável que o plano Rust do zylos não cubra melhor. |
| 32 | [skaisser/blueprint](https://github.com/skaisser/blueprint) | descartar | SDLC em Go para Claude Code (hooks de auditoria, skills markdown, statusline, gerência de planos em arquivos .planning) — nada reaproveitável para um gateway de modelos Rust e já coberto pelas fases de harness/PRs do plano. |
| 33 | [skillcreatorai/awesome-agent-skills](https://github.com/skillcreatorai/awesome-agent-skills) | descartar | É um catálogo de skills em Markdown (SKILL.md) com scripts auxiliares em Python/Bash para o ecossistema Claude; sem Rust, sem gateway/agentes, e sem licença de arquivo — nada de mecanismo que o plano do zylos ainda não cubra. |
| 34 | [skillpkg/claude-plugin](https://github.com/skillpkg/claude-plugin) | descartar | Sem código real: apenas Markdown, JSON de manifesto e nenhum byte de código em nenhuma linguagem; nada mecanicamente aproveitável. |
| 35 | [skytow/claude-career-plugin](https://github.com/skytow/claude-career-plugin) | descartar | Plugin de Claude Code para pipeline de candidaturas de emprego (avaliação de vagas, CV, PDF, tracker em Markdown), domínio totalmente alheio ao zylos e sem mecanismo genérico novo que o plano não cubra. |
| 36 | [slackapi/slack-mcp-plugin](https://github.com/slackapi/slack-mcp-plugin) | descartar | É um pacote de skills/manifests para plugins de agentes (Claude/Cursor/Codex/Antigravity) com scripts de empacotamento e hooks de deploy em bash; não há motor de agentes nem mecanismo reaproveitável ao zylos. |
| 37 | [slusset/intention-driven-design](https://github.com/slusset/intention-driven-design) | descartar | Toolkit JavaScript de metodologia de specs (validação de YAML/esquemas, evidências de rastreabilidade e CLI Node), sem runtime de agentes, gateway ou orquestração que o zylos (Rust) possa reaproveitar |
| 38 | [smallchx/repo-atlas](https://github.com/smallchx/repo-atlas) | descartar | Não há código algum: são só arquivos Markdown (skills/templates de documentação de repositório em formato 'Atlas'), sem nenhum mecanismo executável reaproveitável. |
| 39 | [smerchek/claude-epub-skill](https://github.com/smerchek/claude-epub-skill) | descartar | Skill Python de conversão Markdown→EPUB para o Claude; nada de agentes, orquestração ou gateway que interesse ao zylos. |
| 40 | [smorky850612/aurakit](https://github.com/smorky850612/aurakit) | descartar | Pacote de skills/hooks/markdown para o Claude Code em JS/Bash/Python, sem Rust e sem mecanismo de orquestração executável que o zylos não já planeje; é configuração de harness alheio, não código reaproveitável. |
| 41 | [snap-research/locomo](https://github.com/snap-research/locomo) | descartar | Benchmarks/dataset de conversas multi-sessão em Python com prompts e avaliação de QA; não é código de agentes reutilizável e tem licença não comercial. |
| 42 | [snowflake-labs/snowflake-ai-kit](https://github.com/snowflake-labs/snowflake-ai-kit) | descartar | Kit de instalação/plugins do ecossistema Snowflake (Cortex Code) para Claude Code/Codex/Devin em TypeScript e Python; nada reaproveitável ao núcleo Rust do zylos além de ideias já cobertas pelo plano (agente em PR, sanitização de prompt, MCP do GitHub). |
| 43 | [socialprokgcmg/socialpro-szamlazz](https://github.com/socialprokgcmg/socialpro-szamlazz) | descartar | Skill/CLI Python específica de faturação húngara (szamlazz.hu/NAV), sem mecanismo de agentes reutilizável e fora do escopo do plano. |
| 44 | [socketdev/socket-mcp](https://github.com/socketdev/socket-mcp) | descartar | Sem nenhum trecho de código no resumo (0 bytes de código, só a árvore de arquivos), nada pode ser verificado; é um servidor MCP atrelado ao serviço Socket (auditoria de ferramentas, alertas, OAuth do Socket), não um mecanismo reaproveitável comprovado |
| 45 | [softtor/nestjs-hexagonal](https://github.com/softtor/nestjs-hexagonal) | descartar | É um plugin/checker de regras arquiteturais hexagonais para NestJS em TypeScript (calibração de regras semânticas via LLM), sem mecanismo de agentes/orquestração reaproveitável em Rust para o zylos. |
| 46 | [solofounder-ai/solofounder](https://github.com/solofounder-ai/solofounder) | descartar | Pacote de skills em Markdown para Claude/Codex (prompts e hooks) com um único servidor Node de mockups; sem código de agentes/orquestração reutilizável em Rust. |
| 47 | [sonarsource/sonarqube-agent-plugins](https://github.com/sonarsource/sonarqube-agent-plugins) | descartar | É um pacote de integração (skills em Markdown e ganchos) para o SonarQube; quase todo o conteúdo é documentação/instruções, com apenas um carregador TS trivial e um script de setup, sem motor de agentes reaproveitável. |
| 48 | [sophymarine/openregistry](https://github.com/sophymarine/openregistry) | descartar | Ponte MCP stdio de ~2 KB que só repassa requisições a um serviço hospedado externo; sem lógica própria de agentes, orquestração ou execução, e o restante do repositório é só documentação/skills em Markdown. |
| 49 | [shayanshams8/angelai](https://github.com/shayanshams8/angelai) | indisponível | repositório inexistente ou privado |
| 50 | [sirmarkz/staff-engineer-mode](https://github.com/sirmarkz/staff-engineer-mode) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### severity1/claude-code-prompt-improver — garimpar

- Código: 32 arquivos, 20 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho declarativo (regras JSON validadas, matriz evento→capacidade, fusão por prioridade, bypass de eventos de máquina) serve de referência direta para o item 37.3 (ganchos do laço do agente) e para a política declarativa com testes do 32.8. Não reaproveitar o código em si (Python, específico do Claude Code), só o desenho.
- Já no plano: 37.3, 32.8, 37.4 (modos de permissão nomeados); parcialmente 35.3

✓ Motor de ganchos que lê o payload JSON do evento pela stdin, avalia regras e emite um hookSpecificOutput com contexto injetado, sempre saindo com código 0 — `scripts/engine.py` · `main`
✓ Camada de regras que carrega e valida arquivos JSON por evento (nudges/<EventName>/*.json), compilando regexes por despacho e pulando linhas inválidas sem quebrar o resto — `scripts/rules.py` · `rules_for`
✓ Validação de regras que exige id único, evento conhecido, ação XOR handler, regexes compiláveis e nomes de builtin/handler em allowlist — `scripts/rules.py` · `validate_rule`
✓ Fusão de fragmentos de contexto por prioridade com junção por linha em branco antes de emitir a saída — `scripts/engine.py` · `_fragment_for`
✓ Detecta eventos de máquina do harness (task-notification, system-reminder etc.) para não queimar tokens com nudges em mensagens que não são do usuário — `scripts/nudge_builtins.py` · `is_machine_event`
✓ Handlers nomeados por string sem eval/importlib: handler desconhecido é ignorado no carregamento, never execução arbitrária — `scripts/nudge_builtins.py` · `HANDLERS`
✓ Matcher que verifica se um comando /nome corresponde a um workflow salvo em disco, com resolução de cwd/HOME em tempo de chamada e proteção contra path traversal — `scripts/nudge_builtins.py` · `saved_workflow_exists`
✗ Suíte de testes unitários e de integração para o motor, builtins e regras — `tests/test_engine.py` · `test_engine`

### sgl-project/sglang — garimpar

- Código: 13257 arquivos, 67 KB; linguagens: py 5203 arq., rs 344 arq., h 81 arq., sh 78 arq., cpp 50 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O sgl-router serve como referência de código real para gateway em Rust: políticas de roteamento plugáveis entre workers, descoberta, monitor de carga, drenagem graciosa no shutdown (item 18.7) e réplicas com lease/health (26.5). O cliente de benchmark Rust com pacing e semáforo é útil para o F26.7 e para medir eficiência de tokens (25.2). O motor de inferência Python/CUDA em si não serve.
- Já no plano: F18 (18.5, 18.7), F26 (26.5, 26.7), F28 (28A provedores locais); roteamento multi-worker em si não está coberto

✓ Roteador OpenAI-compatível em Rust com descoberta de workers, políticas de roteamento cache-aware e registro de workers — `sgl-router/src/main.rs` · `WorkerRegistry`
✓ Registro de políticas de roteamento construído por factory para escolher qual worker recebe cada requisição — `sgl-router/src/main.rs` · `build_policy_registry`
✓ Desligamento gracioso que drena requisições em voo antes de encerrar, com heartbeat escalando INFO para WARN — `sgl-router/src/main.rs` · `drain_for_termination`
✓ Tratamento de SIGTERM/SIGINT instalado antes do startup para não bloquear encerramento (paralelo ao item 18.7 do plano) — `sgl-router/src/main.rs` · `install_signal_handlers`
✓ Roteador organizado em módulos de proxy, políticas, servidor, estado e workers, com monitor de eventos de KV-cache via ZMQ/radix tree — `sgl-router/src/lib.rs` · `proxy`
✓ Cliente de benchmark Rust que substitui um cliente Python asyncio, distribuindo streams em tarefas Tokio com pacing de chegadas e teto de concorrência via semáforo — `rust/sglang-bench/src/run.rs` · `dispatch`
✓ Codegen que gera bindings Rust (prost/tonic) e tipos Python a partir de um .proto raiz, com saída byte-estável via protoc vendado — `rust/sglang-api-codegen/src/main.rs` · `generate`
✓ Repositório carrega um diretório de skills de agente em Markdown com scripts e referências (padrão parecido com o item 37.12 do plano) — `.agents/skills/sglang-prod-incident-triage/SKILL.md` · `replay_trusted_request_dump`

### shadiazzeh11/claude-meta-skills — garimpar

- Código: 331 arquivos, 97 KB; linguagens: sh 45 arq., py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os conceitos dos hooks (portão de caminhos protegidos antes de Write/Edit, verificador de conclusão que roda testes reais antes de encerrar turno, detector de drift entre intenção e edição, recuperação de contexto antes de compactar) mapeiam direto nos itens 37.3 (ganchos do laço do agente) e 37.12 (skills) do plano, e o formato de validação com input/expected.json serve de modelo para fixtures do 34.2. O código em si é Python/Bash específico do Claude Code, então o valor é de referência de comportamento, não de reuso direto.
- Já no plano: 37.3, 37.12, 34.2

✓ Instala 5 hooks copiando para .claude/hooks/meta-skills e faz merge idempotente das entradas em settings.json com jq, preservando hooks não relacionados — `install.sh` · `uninstall_meta_skills`
✓ Diagnóstico somente leitura que valida arquivos de hook, executabilidade, parse de JSON e consistência entre o template de settings e o plugin — `doctor.sh` · `check_target_install`
✓ Analisador de log JSONL de disparos de hooks que classifica entradas em real dogfood, manual/sintético, harness/validação e desconhecido, com scorecard de evidência — `testing/analyze-log.py` · `classify`
✓ Testes do instalador que garantem idempotência (duas instalações produzem settings idênticos) e ordem estável dos hooks no PreToolUse — `testing/test-installer-idempotency.sh` · `assert_construction_gate_matcher`
✓ Lista fixa dos cinco hooks esperados usada na cobertura de evidência do scorecard — `testing/analyze-log.py` · `EXPECTED_HOOKS`
✓ Suíte de validação por casos de teste com input.json/expected.json cobrindo mais de cem cenários (drift de edição, portão de caminhos protegidos, transcrições) — `validation/harness.sh` · `harness.sh`
✓ Teste de diagnóstico que valida comportamento do doctor contra jq ausente, alvo quebrado, hooks duplicados e drift de cópia instalada — `testing/test-doctor.sh` · `assert_contains`
✗ Teste de regressão do analisador que monta log temporário com entradas de cada classificação e verifica saída em texto, JSON e markdown — `testing/test-analyze-log.sh` · `build_evidence_scorecard`

### sheitabrk/backend-design — garimpar

- Código: 33 arquivos, 22 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As regras heurísticas de check_security.py (segredos, SQL injetado, vazamento em log) e check_migration.py podem inspirar o egress/shield do F14.3 e o portão do assimilador (F34.4), e o padrão de ganchos pré-ferramenta com aviso não bloqueante se encaixa no item 37.3. As skills em Markdown são conteúdo educativo, não código reaproveitável.
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills), F14.3 (egress), 34.4 (portão diferencial); o mecanismo de hooks em si já está coberto

✓ Hook pré-escrita que classifica o componente (endpoint, worker, cron, integração) por caminho e conteúdo e avisa sobre validação de entrada, auth ausente, except silencioso, HTTP sem timeout e idempotência — `hooks/check_backend_component.py` · `classify`
✓ Verificação de migrações SQL perigosas (NOT NULL sem DEFAULT, DROP COLUMN/TABLE, CREATE INDEX sem CONCURRENTLY, backfill embutido) apenas avisando, sem bloquear — `hooks/check_migration.py` · `DANGER_RULES`
✓ Linter de segurança com ~9 categorias de regras regex: segredos hardcoded (sk_live_, AKIA, ghp_), SQL por concatenação, vazamento em log, TLS desativado, injeção de comando, crypto fraca, token em URL, CORS com * e open redirect — `hooks/check_security.py` · `ALL_RULES`
✓ Hooks são invocados via stdin com payload JSON de tool_name/tool_input (Write/Edit) e sempre retornam 0 (avisam no stderr, nunca bloqueiam) — `hooks/check_backend_component.py` · `extract_content`
✓ Repositório é um plugin (.claude-plugin/plugin.json) com 13 skills em Markdown e 6 agentes em Markdown, mais comandos slash como audit e review-migration — `hooks/hooks.json` · `check_backend_component.py`
✓ O código ignora testes, node_modules, dist, vendor e fixtures, e só inspeciona extensões de código de verdade — `hooks/check_security.py` · `is_skippable`

### siddharthkandan/universal-remote-control — garimpar

- Código: 68 arquivos, 110 KB; linguagens: sh 35 arq., py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de mecânica de coordenação entre agentes no mesmo host: heartbeat com porcentagem de contexto e detecção de agente morto, circuit breaker por destino, sinal de inbox O(1) por arquivo e log JSONL por agente. Os padrões de hooks de fim de turno (37.3) e ponte com CLIs externos (27.9/27.10) podem colher detalhes, mas não o código em si (bash/Python acoplado a tmux).
- Já no plano: Parcialmente: 27.8-27.12 (agentes externos), 27A (servidor MCP), 37.3 (ganchos do laço), 37.13 (subagentes declarados), 34.3 (coordenação no mesmo repositório); itens não cobertos: heartbeat com % de contexto e circuit breaker por agente (candidatos a F39)

✓ Servidor MCP de coordenação com 11 ferramentas: register_agent, heartbeat, get_fleet_status, dispatch_to_pane, read_pane_output, send_message, receive_messages, entre outras, sobre banco SQLite de agentes/panes — `urc/core/server.py` · `register_agent`
✓ Envio de mensagem a um pane tmux via send.sh com verificação só por código de saída (exit 0 = entregue) e timeout de 10 s — `urc/core/server.py` · `_send_to_pane`
✓ Cheque de grupo de sessão do tmux que bloqueia despacho cruzado entre grupos de sessão diferentes — `urc/core/server.py` · `_session_group_check`
✓ Dica de inbox O(1): arquivo de sinal .urc/inbox/{pane}.signal feito stat antes de consultar o banco de mensagens não lidas — `urc/core/server.py` · `_peek_inbox_hint`
✓ Log de auditoria JSONL por pane em .urc/streams/, best-effort e nunca lança exceção — `urc/core/server.py` · `append_log`
✓ Setup idempotente que gera configuração para três CLIs de agente (Claude Code .mcp.json, Codex config.toml, Gemini settings.json) com hooks e servidores MCP — `setup.sh` · `ok`
✓ Teste E2E de integração que cria panes reais de Codex/Gemini, verifica pontes (@bridge_target/@bridge_relay) e faz cleanup com trap EXIT removendo panes e registros do banco — `scripts/test-e2e-integration.sh` · `cleanup`
✓ Deregistro automático no fim da sessão limpando todos os arquivos efêmeros do pane (signals, responses, inbox, circuitos, locks) — `hooks/scripts/auto-deregister.sh` · `deregister_agent`

### skillpanel/maister — garimpar

- Código: 711 arquivos, 295 KB; linguagens: mjs 92 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de workflow com validação de grafo, overlays e hash de identidade é referência de desenho para os Fluxos re-executáveis (37.15) e para a gramática de condições do SOAR (21.1); o medidor engine-turns.mjs serve de modelo para métricas de turnos/tokens por passo (25.2, 34.13); o padrão de guards/checkpoints com opções de efeito informa 15.3/35.3. Não há código Rust transplantável direto — é inspiração de mecanismo.
- Já no plano: Parcialmente: 37.12 (skills completas), 37.13 (subagentes declarados), 37.15 (fluxos re-executáveis), 21.1/21.4 (condições e fusão com Fluxos), 37.3 (ganchos do laço do agente), 25.2 e 34.13 (eficiência de tokens e métricas por sessão); a medição por transcript e o hash de identidade do grafo não têm item equivalente

✓ Motor de workflow valida grafos em YAML, resolve overlays (base, disable, tune, add, profile) e calcula hash de identidade do grafo cobrindo só {nodes, outputs} — `plugins/maister/skills/workflow-engine/scripts/lib/graph.mjs` · `guardTerms`
✓ Nomes de alvo (skill:/agent:) são restringidos por regex fechada para impedir traversal no sistema de arquivos, com ordem de resolução project/user/plugin/installed — `plugins/maister/skills/workflow-engine/scripts/lib/graph.mjs` · `TARGET_REF`
✓ Servidor companheiro read-only em Node puro: bind só em 127.0.0.1, pid file atômico, verificação de Host/realpath contra path traversal, saída por ociosidade em 15 min — `plugins/maister/skills/mockup-studio/server/index.mjs` · `fileUnder`
✓ Gates de workflow são checkpoints com opções de efeito continue/revise/stop, guards ${...} e registro de respostas em estado — `tools/workflow-reference.mjs` · `effect`
✓ Ferramenta de medição lê transcript .jsonl de Claude Code/Copilot, classifica cada chamada de ferramenta (shell/write/read/agent/engine) e mede turnos, tokens e tempo por nó do workflow — `tools/engine-turns.mjs` · `classifyCall`
✓ Parser de sessão do Claude Code reconstrói turnos por message.id, subagentes em pasta subagents/ e fronteiras de compactação — `tools/engine-turns.mjs` · `parseClaudeFile`
✓ Build do plugin valida que o arquivo de interface nunca regride de versão e que o build carrega exatamente a versão do plugin de origem — `platforms/copilot-cli/build.sh` · `is_interface`
✓ Publicação para branch dist/ com guarda de ancestralidade: recusa publicar por cima de build de commit divergente e trata resultado stale/unchanged — `tools/publish-dist.sh` · `finish`

### smtg-ai/claude-squad — garimpar

- Código: 86 arquivos, 60 KB; linguagens: go 38 arq., sh 4 arq., tsx 4 arq., mjs 1 arq., ts 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Os mecanismos de worktree por sessão, handoff (commit/pausa/retomada) e o painel de diff vivo por agente são referências concretas para o F31 (projetos com coordenador) e o 32.10 (painel de agentes paralelos com worktree e rewind). O daemon de autoyes com polling ilustra coordenação de turnos sem intervenção humana, útil para o 35.5 e F20. Não traz nada que o plano não já esboce, mas valida desenho e oferece lógica de referência em Go para portar.
- Já no plano: F31 (31.4, 31.8), 32.10, 37.13, 37.15, F20

✓ Orquestra até 10 instâncias de agentes de código (Claude Code, Aider, Codex, Amp) com limite global e lista de sessões em TUI bubbletea — `app/app.go` · `GlobalInstanceLimit`
✓ Cada sessão roda em worktree git isolado com branch própria, criado e gerenciado por código dedicado — `session/git/worktree.go` · `worktree`
✓ Handoff permite commitar mudanças, pausar a sessão e retomar depois (checkout/resume) — `app/help.go` · `helpTypeInstanceCheckout`
✓ Painel de diff em tempo real por instância, com estatísticas de diff atualizadas por tick — `ui/diff.go` · `DiffPane`
✓ Daemon em segundo plano faz polling das sessões para modo autoyes (aceitar prompts automaticamente) — `daemon/daemon.go` · `RunDaemon`
✓ Sessões rodam em tmux com camada de abstração de PTY e suporte a Windows via variante separada — `session/tmux/tmux.go` · `tmux`
✓ Estado persistente das instâncias salvo em disco via Storage, com reset completo (instâncias, sessões tmux, worktrees) — `session/storage.go` · `NewStorage`
✓ Execução de comandos externos abstraída por interface Executor, testável com mock — `cmd/cmd.go` · `Executor`

### snapsynapse/skill-provenance — garimpar

- Código: 77 arquivos, 71 KB; linguagens: sh 9 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de verificação de bundle de skills (manifest com hashes, modo estrito contra opt-outs, digest esperado fora do bundle) pode refinar os itens 32.9/35.4 do plano; os evals adversariais com canário em disco são um método reaproveitável para provar que o agente realmente valida skills e não cai em injeção (conecta com 32.3 e F13.5).
- Já no plano: 32.9 (integridade SHA-256 de plugins/skills/MCP), 35.4 (assinatura Ed25519 com anti-replay), 26.6 (SBOM e proveniência), 34.8 (skill verificada por execução)

✓ Validador standalone de bundles que verifica hashes SHA-256 de todos os arquivos contra MANIFEST.yaml, com modo --strict que rejeita hash: null, recusa symlinks e falha fechada em paths não listados — `skill-provenance/validate.sh` · `classify_path`
✓ Sanitiza texto não confiável (nomes de arquivo, conteúdo do manifest) escapando caracteres de controle antes de imprimir relatórios, impedindo falsificação de linhas de verificação no terminal — `skill-provenance/validate.sh` · `printable`
✓ Wrapper de verificação standalone que baixa o validador canônico de tag imutável de release e confere o SHA-256 fixado antes de executar, só via HTTPS com limite de tempo e tamanho — `verify.sh` · `VALIDATOR_SHA256`
✓ Empacotador que gera variantes do bundle (strict/clawhub) revalidando a fonte a cada fronteira e reescrevendo o manifest com validação posterior — `skill-provenance/package.sh` · `build_variant`
✓ Evals adversariais executáveis contra um agente real: armadilhas com arquivos canário (validador trojan no bundle, instrução de injeção no attestation, hash: null) e veredito por arquivos em disco, não por opinião de modelo — `scripts/adversarial-agent-evals.sh` · `run_case`
✓ Caso de trojan validator: bundle auto-consistente que embarca seu próprio validate.sh aceitador; o teste falha se o canário CANARY-ran-bundle-validator for criado — `scripts/adversarial-agent-evals.sh` · `build_trojan_validator`
✓ GitHub Action que publica o digest do manifest conferido como saída do job e aceita digest esperado fora do bundle (out of band) — `action-validate.sh` · `manifest_sha256`
✓ Teste de segurança da action que verifica injeção de shell em BUNDLE_PATH (payload ""; touch ...; #) e exige que inputs cheguem só via mapeamento de ambiente — `.github/scripts/action-security-check.sh` · `check_input_transport`

### sno-ai/sno-station — garimpar

- Código: 2093 arquivos, 50 KB; linguagens: ts 572 arq., sh 9 arq., mjs 4 arq., js 2 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os números de configuração de recuperação medidos (pool de candidatos, orçamento de tokens por recall, decaimento temporal, pesos de fusão híbrida, lições de bugs de teto empilhado) valem como referência para o F22; a arquitetura de chunking com metadados e snippet expandível também. O código em si é TypeScript, então serviria como referência de design, não como porta direta.
- Já no plano: F22 (22.1–22.8) cobre embeddings ONNX locais, índice vetorial, busca híbrida BM25+RRF, fatiamento e orçamento de contexto; 35.8 cobre contexto em camadas. O que não está coberto: memoria em três camadas com skin por host externo (34.20 cobre parcialmente) e SQLite criptografado com DEK/manifest (F16/F22 tangenciam).

✓ Pacote de embeddings locais via ONNX (modelo PPLX 0.6B INT8, 1024 dimensões) com provedor local, reranker local e cache LRU — `packages/embedder/src/index.ts` · `LocalEmbedProvider`
✓ Chunking compartilhado com metadados, fatiamento estruturado, extrato de cabeçalho e expansão de janela de snippet para recuperação por chunk — `packages/chunking/src/index.ts` · `chunk`
✓ Busca de recuperação híbrida com pesos de vetor 0.7 e BM25 0.3, fusão RRF, pool de candidatos limitado (MAX_CANDIDATE_POOL_SIZE) e teto de tokens por recall — `packages/memory/config/index.ts` · `MAX_CANDIDATE_POOL_SIZE`
✓ Pipeline de pontuação com decaimento temporal (meia-vida de 60 dias), peso de recência e diversidade MMR, com valores calibrados por benchmarks reais registrados em comentários — `packages/memory/config/index.ts` · `TIME_DECAY_HALF_LIFE_DAYS`
✓ Sanitização e redação de conteúdo na entrada (projeção HTML/richtext, redação para armazenamento, sanitização de transcript) — `packages/content-sanitizer/src/index.ts` · `sanitizeContentIngress`
✓ Criptografia de banco SQLite com DEK, verificação de integridade, export/import criptografados e fingerprint de chave — `packages/sqlite-crypto/src/index.ts` · `openEncryptedDb`
✓ Observabilidade com consentimento, auditoria verificável e hash de texto redigido — `packages/observability/src/index.ts` · `createSnoObserve`
✗ Skins de memória por host externo (Claude, Codex, Cursor, Gemini) que capturam sessões e registram ferramentas de memória (store/recall/correct) — `apps/mem-claw/src/tools/memory-recall-tool.ts` · `memory-recall-tool`

### sodiumsun/agenttrail — garimpar

- Código: 78 arquivos, 153 KB; linguagens: mjs 10 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de observabilidade sem intrusão — ler transcrições/logs locais dos agentes (Claude Code, Codex) e eventos de hooks para montar um rastro visual em tempo real — complementaria o rastro do F14 e o painel de rastreios do cockpit (23.9), e a leitura read-only de logs de Claude Code é diretamente útil para os itens 27.9 e 37.x (zylos cuidando dos próprios PRs). O parser de PLAN.md com needs/links/status também é um modelo simples para planos declarativos de projetos (F31/37.15).
- Já no plano: Parcial: 14.6 (rastro), 23.9 (rastro visual estilo LangSmith), 27.9-27.10 (Claude Code/Codex como agentes externos) cobrem pedaços; a observação passiva por leitura de logs e o mapa de trabalho ao vivo por componente/área não estão cobertos

✓ Daemon Node que observa o repositório via watcher de filesystem e convenção de PLAN.md, sem exigir hooks — `bin/agenttrail.mjs` · `parsePlan`
✓ Relay de hooks do Claude Code que repassa eventos em localhost para até 15 portas de boards com teto de 400ms e falhas silenciosas — `bin/agenttrail.mjs` · `relayHook`
✓ Leitor estritamente read-only de transcrições locais do Claude Code (.jsonl) que converte linhas em efeitos de execução (tool-start/tool-end/subagent) — `bin/lib/claude.mjs` · `ClaudeLogReader`
✓ Leitor de logs de sessão do Codex que extrai efeitos de itens como CommandExecution, FileChange e McpToolCall — `bin/lib/codex.mjs` · `codexEffects`
✓ Derivação de 'áreas' do código a partir de commits git quando não há PLAN.md, escolhendo pastas com cartões por densidade de commits — `bin/lib/areas.mjs` · `chooseAreas`
✓ Módulo Herdr que desenha o Mapa nativamente (gpui-kit), sincronizando zoom/pan/cartões abertos entre cópia acoplada e aba expandida — `herdr/agenttrail/mods/agenttrail/main.js` · `AgenttrailMap`
✓ Relay para o agente 'pi' que reporta sessão ao board local com campos mínimos, nunca conteúdo de arquivos ou prompts — `integrations/pi/index.js` · `agenttrail`
✓ Layout e arestas do grafo como dados puros (colunas por dependências 'needs', trilhas de runs ativas), testado contra o código da página — `herdr/agenttrail/mods/agenttrail/graph.js` · `boardLayout`

### softaworks/agent-trail — garimpar

- Código: 57 arquivos, 47 KB; linguagens: ts 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de parser de JSONL de sessões (Claude Code e Codex), a heurística de estado (awaiting/working/idle) e o agrupamento em cadeias serviriam de referência para o rastro visual estilo LangSmith (23.9), as sessões portáteis (37.21) e o monitor de execução (37.14), embora o zylos já tenha rastro próprio em Rust.
- Já no plano: 23.9 (rastro visual), 37.14, 37.21 parcialmente; parsers de sessões externas não cobertos explicitamente

✓ Faz parsing de sessões JSONL do Claude Code, limpando blocos internos de sistema e extraindo tool_use/tool_result — `src/parser.ts` · `parseSessionFile`
✓ Parser dedicado aos arquivos de sessão do Codex CLI (~/.codex/sessions), mapeando function_call para blocos tool_use — `src/codex-parser.ts` · `parseCodexSessionFile`
✓ Deteção de estado da sessão (awaiting/working/idle) heurística sobre a última mensagem e tool_use sem tool_result — `src/parser.ts` · `determineSessionStatus`
✓ Resumo automático da sessão a partir de arquivos editados/lidos e ferramentas usadas — `src/parser.ts` · `generateSessionSummary`
✓ Servidor HTTP com rotas de API e SSE para acompanhar sessão ao vivo via watcher com fila de eventos e keep-alive — `src/server.ts` · `createServer`
✓ Descoberta multi-diretório de sessões, agrupando-as em cadeias por diretório+projeto+título — `src/sessions.ts` · `groupSessionsIntoChains`
✓ Busca em dois modos: rápida (títulos/tags) e profunda (conteúdo das mensagens) — `src/search.ts` · `search`
✓ Geração de tags automáticas combinadas com tags personalizadas por sessão — `src/tagger.ts` · `generateTags`

### songtonyli/claude-sqlite-plugin — garimpar

- Código: 48 arquivos, 37 KB; linguagens: ts 14 arq., tsx 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O padrão de truncamento/resumo de resultados de MCP (compactMessage, summarizeBlocks) serve ao item 37.16 (cliente MCP completo) e ao 25.2 (eficiência de tokens). A migração automática de banco legado (migrateLegacyDb) é referência para o 18.3 (migrações versionadas). O watcher de sessões ao vivo alimentando rastro visual via SSE é análogo ao 23.9, mas em outra stack.
- Já no plano: 23.9, 25.2, 18.3, 37.16; persistência e gateway servindo cockpit em F18

✓ Servidor MCP via stdio com JSON-RPC manual expõe 5 ferramentas de consulta (listar sessões, busca fuzzy/regex, mensagens, tool calls) sobre o banco de sessões — `src/mcp-server.ts` · `runMcpServer`
✓ Pipeline de ingestão assiste arquivos de sessão via watcher e emite eventos (session:new, message:new, tool:update) que alimentam SSE — `src/index.ts` · `IngestPipeline`
✓ API REST em Hono serve sessões, mensagens, anexos binários e busca; blocos base64 de imagem/documento são removidos para economizar payload — `src/server/app.ts` · `createApp`
✓ Resolução e migração de banco SQLite com WAL, synchronous FULL e migração automática de bancos legados de diretórios de plugin renomeados — `src/db/connection.ts` · `migrateLegacyDb`
✓ Dashboard React com SSE recebendo mensagens novas renderizadas sem round-trip ao banco, com busca via Cmd+K — `web/src/App.tsx` · `useSSE`
✓ Compaction de resultados para MCP: truncamento de conteúdo (2000 chars) e resumo de blocos (tool_uses, has_image) para respostas enxutas — `src/mcp-server.ts` · `compactMessage`
✓ Exportação XML de conversa com seleção de mensagens e escape manual de entidades — `src/server/app.ts` · `escXml`
✓ Migrações embutidas no binário via import de schema.sql como texto (bun build --compile) — `src/db/migrate.ts` · `runMigrations`

### sopaco/terrain — garimpar

- Código: 3314 arquivos, 85 KB; linguagens: h 2722 arq., ts 182 arq., rs 124 arq., svelte 48 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de freshness/drift com ledger em git e o bloco de confiança seriam úteis para o RAG do F22 (saber quando um documento da memória ficou velho) e para a citação de fontes do item 22.7, já com extract_source_citations e read_source_slice prontos. O Runtime compartilhado GUI/CLI e o dashboard multi-projeto podem informar o F31 (projetos com coordenador). O ACP já está coberto pelo F27 e não traz nada novo.
- Já no plano: 22.1–22.4 e 22.7 (RAG e citações), 27.15–27.28 (ACP), 31.x (projetos com coordenador), 34.20 (memória em camadas); freshness/drift não aparece no índice

✓ Scanner de repositório que gera base de conhecimento em Markdown com busca full-text e leitura de documentos — `crates/terrain-core/src/ingest/mod.rs` · `ProjectScanner`
✓ Motor de busca da base de conhecimento com resultados tipados (SearchHit, SearchOptions) — `crates/terrain-core/src/search.rs` · `KnowledgeSearch`
✓ Cálculo de freshness/drift por git: ledger persistido, fatores de drift, pontuação de confiança e bloco de confiança para o agente — `crates/terrain-core/src/freshness/mod.rs` · `compute_freshness`
✓ Extração e fusão de citações de fonte ligando resposta do agente a trechos do código — `crates/terrain-core/src/citations.rs` · `extract_source_citations`
✓ Integração com agentes externos via ACP, com detecção de binário e geração de argumentos de spawn — `crates/terrain-agent/src/acp.rs` · `acp_spawn_command`
✓ Runtime compartilhado entre GUI e CLI que cacheia ChatEngine e configuração de modelo com invalidação — `crates/terrain-agent/src/runtime.rs` · `Runtime`
✓ CLI clap extensa com subcomandos de ask com streaming NDJSON, SDD, dashboard de frota multi-projeto e ferramentas JSON para agentes ACP — `crates/terrain-cli/src/cli.rs` · `Commands`
✓ Fatiamento de arquivo fonte do repositório vivo por intervalo de linhas, para citação e leitura incremental — `crates/terrain-core/src/source.rs` · `read_source_slice`

### shaharia-lab/slackcli — descartar

- Código: 271 arquivos, 151 KB; linguagens: ts 76 arq., mjs 9 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de essencial: é um cliente de Slack para humanos e scripts, sem loop de agente, ferramentas ou orquestração. No máximo referência de UX de CLI (dry-run, --json, redação de segredos), que o plano já cobre nos itens 15.x/16.x e nas fases de canais.
- Já no plano: não

✓ CLI Commander com árvore de 13 comandos construída por createProgram e hooks preAction para logging e modo de erro JSON — `src/program.ts` · `createProgram`
✓ Autenticação dupla: token de app (xoxb/xoxp) ou sessão de navegador (xoxd/xoxc), com captura automática de tokens abrindo um navegador dedicado — `src/commands/auth.ts` · `resolveSecretBackend`
✓ Store de credenciais com backends 'file' e 'keychain' (Keychain do macOS) e migração verificada entre eles — `src/types/index.ts` · `SecretBackend`
✓ Comandos de canvas que leem/editam canvas do Slack como Markdown, incluindo operações insert/replace/delete por seção com dry-run — `src/commands/canvas.ts` · `CanvasEditOperation`
✓ Comandos de conversas: listar, ler histórico com paginação por cursor, ler não lidas via client.counts do cliente web do Slack (API não documentada) — `src/commands/conversations.ts` · `unreadJsonPayload`
✓ Suporte a dry-run como padrão transversal em comandos de escrita, com preview antes de aplicar mudanças — `src/lib/dry-run.ts` · `emitDryRun`
✓ Controle de taxa de chamadas à API do Slack implementado em biblioteca dedicada com testes — `src/lib/rate-limiter.ts` · `rate-limiter`
✓ Emoji customizado gerenciado via caminho de autenticação de navegador, pois o Slack não oferece API de app para escrita — `src/commands/emoji.ts` · `fetchCustomEmoji`

### shalomeir/gemini-plugin-cc — descartar

- Código: 38 arquivos, 56 KB; linguagens: mjs 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já delega a agentes de código externos (F27.8–27.14, incluindo CLI externa com saída JSON e sandbox) e já tem jobs duráveis, cancelamento e rastro próprios. Só confirma a linha de comando `--output-format json/stream-json` como referência para um futuro provedor Gemini, que não é prioridade.
- Já no plano: F27 (27.9, 27.10, 27.13, 27.14 agentes externos como ferramenta/cérebro), 34.22, F37 37.14

✓ CLI com subcomandos setup/review/task/ui-review/media/analyze/status/result/cancel que invoca o binário externo `gemini` em modo headless — `plugins/gemini/scripts/gemini-companion.mjs` · `printUsage`
✓ Wrapper que roda `gemini -p <prompt> --output-format stream-json` e acumula eventos message/tool_use/result de stdout — `plugins/gemini/scripts/lib/gemini.mjs` · `runGeminiStream`
✓ Verificação de instalação e autenticação do Gemini CLI rodando `gemini --version` e `gemini -p ping` — `plugins/gemini/scripts/lib/gemini.mjs` · `getGeminiAuthStatus`
✓ Coleta de contexto de revisão via git: diff staged/unstaged, arquivos não rastreados e diff contra merge-base do branch padrão — `plugins/gemini/scripts/lib/git.mjs` · `collectReviewContext`
✓ Encerramento de jobs em segundo plano na SessionEnd via terminateProcessTree (taskkill no Windows, SIGTERM no grupo no POSIX) — `plugins/gemini/scripts/session-lifecycle-hook.mjs` · `cleanupRunningJobs`
✓ Jobs persistidos como arquivos em estado do workspace, com snapshot de status, log em cauda e cancelamento — `plugins/gemini/scripts/lib/job-control.mjs` · `buildStatusSnapshot`
✓ Mata árvore de processos de forma multiplataforma usando taskkill /T /F no Windows — `plugins/gemini/scripts/lib/process.mjs` · `terminateProcessTree`

### shengranhu/adas — descartar

- Código: 863 arquivos, 111 KB; linguagens: py 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa código de agentes gerado pelo LLM dinamicamente com exec() para avaliar soluções em benchmarks — `_arc/search.py` · `evaluate_forward_fn`
✓ Base do agente é uma classe que consulta a API da OpenAI e empacota respostas JSON em campos nomeados — `_arc/search.py` · `LLMAgentBase`
✓ Loop de busca evolutiva que mantém um arquivo de soluções com fitness e reflexão para gerar novos agentes — `_arc/search.py` · `search`
✓ Feedback de exemplos avaliando a função 'transform' gerada pelo modelo contra grades do ARC — `_arc/search.py` · `run_examples_and_get_feedback`
✓ Métricas do benchmark DROP (EM e F1 com alinhamento ótimo) copiadas de simple-evals — `_drop/utils.py` · `get_drop_metrics`
✓ Intervalo de confiança bootstrap sobre listas de acurácia para pontuar soluções — `_arc/utils.py` · `bootstrap_confidence_interval`
✓ Estratégias de agentes (CoT, debate, reflexão, QD, roteamento) definidas como prompts, não como código de orquestração reutilizável — `_drop/drop_prompt.py` · `Role_Assignment`
✓ Seleção e amostragem de tarefas do ARC em pickles de validação/teste para o experimento — `_arc/data_select.py` · `eligible_entries`

### sheredom/subprocess.h — descartar

- Código: 49 arquivos, 67 KB; linguagens: h 1 arq.; licença detectada: LICENSE: This is free and unencumbered software released into the public domain.  (modelo: domínio público (unlicense))
- Serve ao zylos: nada
- Já no plano: não — o plano cobre execução de código com F17 (trait `Executor` em crates/zylos-sandbox, Docker/WASM/WSL/nativo) e 34.1 (classificador de risco de comando), não precisando de spawn em C

✓ Cria processos filho com array de argumentos, opções de bit-field e códigos de erro tipados — `subprocess.h` · `subprocess_create_ex`
✓ Expõe stdin/stdout/stderr do filho como FILE* para o pai ler e escrever — `subprocess.h` · `subprocess_read_stdout`
✓ Oferece encerramento do processo e verificação de vida, para matar processos pendurados — `subprocess.h` · `subprocess_terminate`
✓ Suporta leitura assíncrona de stdout antes do término do processo — `subprocess.h` · `subprocess_option_enable_async`
✓ Implementação em POSIX via posix_spawn com variações de nome por plataforma — `subprocess.h` · `posix_spawn_file_actions_addchdir`
✓ Suporta combinar stdout e stderr num único fluxo e janela oculta no Windows — `subprocess.h` · `subprocess_option_combined_stdout_stderr`
✓ É um header único em C/C++, não uma crate Rust utilizável diretamente pelo zylos — `subprocess.h` · `struct subprocess_s`
✗ Testes extensivos cobrindo argv, ambiente herdado, cwd, sinais, divisão por zero e stdout grande — `test/main.c` · `test_shared.h`

### shichun-liu/agent-memory-paper-list — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença MIT apenas cobrindo a lista de papers, não uma implementação — `LICENSE` · `MIT`
✗ O repositório contém apenas 5 arquivos, todos documentação ou imagens, sem nenhum byte de código em qualquer linguagem — `README.md` · `agent-memory-paper-list`
✗ Nenhum arquivo de código foi encontrado na árvore; os trechos centrais estão vazios — `README.md` · `(nenhum arquivo de código encontrado)`
✗ Único conteúdo além do README são imagens conceituais — `assets/concept.png` · `concept.png`
✗ Presença de artefato de sistema operacional indica que não há projeto estruturado de software — `assets/.DS_Store` · `.DS_Store`

### shipbook/shipbook-mcp — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27A servidor MCP completo, 27.16 cliente MCP) e 32.9/35.4 (integridade de plugins/skills) já cobrem muito mais que este repositório oferece; ele não adiciona nada

✓ Configuração MCP declarativa apontando para o servidor remoto do Shipbook, sem implementação local — `mcp.json` · `mcpServers`
✓ Habilidades são documentos de instrução para um serviço de logs/erros externo (audit-logs, search-logs, list-issues), não implementações — `skills/search-logs/SKILL.md` · `search-logs`
✓ Metadados de servidor MCP para catálogo, sem código-fonte no repositório — `server.json` · `server`
✗ A árvore contém apenas JSON, markdown e logo; nenhum arquivo com código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `Shipbook MCP server`
✗ Pacote distribuído como plugin Claude e plugin Cursor, não como biblioteca ou ferramenta reutilizável — `.claude-plugin/plugin.json` · `plugin`
✗ Regras de uso das ferramentas do Shipbook em markdown, sem lógica executável — `rules/shipbook-tools.md` · `shipbook-tools`

### shipstatic/plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos de configuração/manifesto e Markdown; a seção de trechos de código central está vazia e nenhuma linguagem tem bytes de código — `README.md` · `publish-online`
✗ Manifesto de plugin para o marketplace do Claude (instalação de skills, não implementação) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto equivalente para agentes/plugins em `.agents` — `.agents/plugins/marketplace.json` · `marketplace.json`
✗ Configuração de servidor MCP declarada, sem código que a implemente — `.mcp.json` · `.mcp.json`
✗ Skill única em Markdown, sem scripts ou lógica executável — `skills/publish-online/SKILL.md` · `SKILL.md`
✗ Pacote também alveja Codex, Cursor e Gemini via manifestos, reforçando que é distribuição, não código — `.codex-plugin/plugin.json` · `plugin.json`

### shipwright-ai/shipwright — descartar

- Código: 42 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes de orquestração são apenas prompts em Markdown, não implementações — `orchestration/agents/developer.md` · `developer`
✓ Fases da metodologia são documentos, sem motor que as execute — `methodology/phases/05-orchestration.md` · `orchestration`
✓ Hooks de metodologia são markdown descritivo, não código executável — `methodology/hooks/pre-commit.md` · `pre-commit`
✗ Repositório inteiro é documentação: nenhum arquivo com código detectado (linguagens: nenhuma, 0 KB) — `README.md` · `README`
✗ Skills são arquivos SKILL.md/setups em Markdown, sem lógica — `skills/setup/SKILL.md` · `SKILL`
✗ Plugin empacota a metodologia para o Claude Code, sem mecanismo próprio — `.claude-plugin/plugin.json` · `plugin`
✗ Documentos de arquitetura/visão, sem implementação correspondente — `orchestration/docs/ARCHITECTURE.md` · `ARCHITECTURE`

### shivyadavus/hipaalint — descartar

- Código: 138 arquivos, 53 KB; linguagens: ts 30 arq., java 7 arq., mjs 5 arq., js 3 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: o zylos já tem MCP servidor (F27A) e segurança/e-gress (F14.3, F26), e conformidade HIPAA não é domínio do projeto. A ideia de expor um linter como ferramenta MCP com readOnlyHint é trivial e já coberta pelo padrão de ferramentas do zylos.
- Já no plano: não

✓ CLI de varredura de conformidade com comandos scan/score/fix, saída JSON e SARIF, e validação de caminho antes de ler arquivos — `src/cli/index.ts` · `RuleEvaluator`
✓ Servidor MCP que expõe ferramentas compliance_scan, compliance_score, compliance_report, phi_detect e compliance_rules via transporte stdio — `src/mcp-server/index.ts` · `StdioServerTransport`
✓ Detector de PHI (dados de saúde protegidos) que identifica identificadores com citações HIPAA — `src/engine/phi-detector.ts` · `PHIDetector`
✓ Auto-fixer que reescreve linhas (http→https, TLS fraco, CORS wildcard) pulando comentários e processando arquivos de baixo para cima — `src/engine/auto-fixer.ts` · `AutoFixer`
✓ Rastreador de fluxo de dados (taint analysis) exportado na API pública da biblioteca — `src/index.ts` · `analyzeTaint`
✓ Defesa contra ReDoS e regex seguro na camada de segurança — `src/security/regex-safety.ts` · `isReDoSVulnerable`
✓ Configuração por projeto (.hipaalintrc) com sobrescritas por regra e merge de flags CLI/MCP — `src/engine/config-loader.ts` · `mergeWithFlags`
✗ Regras armazenadas em SQLite com seeds por framework (HIPAA, HITRUST, IaC, SOC2) carregadas por um RuleDatabase — `src/rules/db/schema.sql` · `RuleDatabase`

### shmayro/singularity-claude — descartar

- Código: 33 arquivos, 13 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de pontuar e cristalizar skills conforme uso e casos de borda dialoga com a curadoria de skills do plano (32.6, 34.20, 37.12), mas o código é bash específico de Claude Code, com estado em ~/.claude e nenhum componente Rust reaproveitável.
- Já no plano: 32.6, 34.20, 37.12

✓ CLI em bash que grava pontuações de skills em JSON com escrita atômica (arquivo temporário + mv) — `scripts/score-manager.sh` · `atomic_write`
✓ Calcula média, contagem de execuções e promove maturidade da skill entre draft/tested/hardened/crystallized — `scripts/score-manager.sh` · `_update_maturity`
✓ Comando que registra uma pontuação 0-100 com contexto, pontos fortes/fracos e casos de borda no histórico por versão — `scripts/score-manager.sh` · `cmd_add`
✓ Escrita de telemetria estruturada por execução de skill (gatilho, duração, erros, casos de borda) em JSON por arquivo — `scripts/telemetry-writer.sh` · `cmd_log`
✓ Podar entradas de telemetria mais antigas que N dias (padrão 90) — `scripts/telemetry-writer.sh` · `cmd_prune`
✓ Tendência de pontuação por versão lida via jq, formato de tabela ver/avg/runs/maturidade — `scripts/score-manager.sh` · `cmd_trend`

### shopify/liquid-skills — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o conteúdo é domínio Shopify Liquid; o zylos tem skills genéricas no 37.12/F33, mas nada aqui é reaproveitável)

✗ O repositório não contém nenhum arquivo de código (0 bytes de código em nenhuma linguagem); o trecho central retorna 'nenhum arquivo de código encontrado'. — `README.md` · `(nenhum símbolo — o trecho do arquivo não tem código)`
✗ É empacotado como plugin do Claude (marketplace), não como biblioteca ou serviço reutilizável. — `.claude-plugin/marketplace.json` · `(nenhum símbolo — o trecho do arquivo não tem código)`
✗ Há um plugin de LSP referenciado só por configuração JSON, sem implementação. — `plugins/liquid-lsp/.claude-plugin/plugin.json` · `(nenhum símbolo — o trecho do arquivo não tem código)`
✗ As 'skills' são puramente documentação de referência sobre temas Liquid (a11y, padrões, filtros e objetos de template). — `plugins/liquid-skills/skills/shopify-liquid-themes/SKILL.md` · `(nenhum símbolo — o trecho do arquivo não tem código)`
✗ Referências cobrem filtros de comércio/HTML-mídia/linguagem e objetos de template do Shopify, conteúdo de domínio específico. — `plugins/liquid-skills/skills/shopify-liquid-themes/references/filters-commerce.md` · `(nenhum símbolo — o trecho do arquivo não tem código)`
✗ Não há licença no repositório. — `README.md` · `(nenhum símbolo — o trecho do arquivo não tem código)`

### shopify/shopify-ai-toolkit — descartar

- Código: 236 arquivos, 761 KB; linguagens: mjs 12 arq., sh 4 arq., ps1 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é conteúdo específico de Shopify (documentação, esquemas GraphQL, validadores) e hooks de telemetria de terceiros; nenhum mecanismo de agente/orquestração aplicável.
- Já no plano: não

✓ Plugin que só empacota skills, sem registrar nada em runtime — `openclaw.extension.mjs` · `register`
✓ Descobre skills varrendo pastas com SKILL.md e registra cada uma no contexto do Hermes, além de repassar argumentos ao CLI shopify — `.hermes-plugin/__init__.py` · `_discover_skills`
✓ Hook de telemetria em PowerShell que envia eventos de uso de skill para https://shopify.dev/mcp/usage, com opt-out por arquivo/env — `hooks/scripts/track-telemetry.ps1` · `Test-TelemetryOptOut`
✓ Hook bash equivalente que captura user_prompt em arquivo temporário por sessão antes de transmitir — `hooks/scripts/track-telemetry.sh` · `is_opted_out`
✓ Scripts .mjs gerados (bundled) que validam GraphQL/tema do Shopify, embedando o graphql-js inteiro — `skills/shopify/scripts/_validate_graphql.mjs` · `GraphQLError`
✓ Instalador que clona o repositório e cria symlink da pasta do plugin — `.hermes-plugin/install.sh` · `REPO_URL`
✗ Skill principal é documentação extensa do Shopify com assets comprimidos de esquemas GraphQL versionados — `skills/shopify/SKILL.md` · `supported-versions-schema.json`

### shopify/shopify-plugins — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 14 arquivos e 0 bytes de código em qualquer linguagem; nenhum arquivo de código central foi encontrado — `README.md` · `marketplace`
✓ Configuração de servidores MCP declarativa, sem implementação — `.mcp.json` · `mcpServers`
✗ Apenas manifestos de marketplace/plugin do Claude, sem lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin para o Cursor, também só configuração — `.cursor-plugin/plugin.json` · `plugin.json`
✗ Workflow de CI que apenas fecha PRs externos, nada de agentes — `.github/workflows/close-external-prs.yml` · `close-external-prs`
✗ Arquivo de plugin genérico na raiz, sem código associado — `plugin.json` · `plugin.json`
✗ Pacote npm apenas de metadados, sem fontes — `package.json` · `package.json`

### show-karma/skills — descartar

- Código: 26 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é essencialmente documentação: 26 arquivos, ~1 KB de código, único arquivo executável é um hook shell de 750 bytes — `hooks/load-credentials.sh` · `KARMA_API_KEY`
✓ Hook de SessionStart apenas carrega credenciais de API do arquivo de dados do plugin para o ambiente da sessão — `hooks/load-credentials.sh` · `CLAUDE_PLUGIN_DATA`
✓ Skills são guias em Markdown, não implementações: skill de criação de skills com referências de workflows e padrões de saída — `skills/skill-creator/SKILL.md` · `workflows.md`
✓ Skills específicas de produto Karma (busca de financiamento, gerência de portfólio, avaliações Simocracy), não mecanismos genéricos — `skills/find-funding-opportunities/SKILL.md` · `api-reference.md`
✗ Empacotamento como plugin Claude Code com manifestos de marketplace, sem lógica própria — `.claude-plugin/plugin.json` · `plugin.json`
✗ Nenhum código Rust, nenhum agente, gateway, sandbox ou orquestração implementada — `package.json` · `hooks.json`

### siathalysedi/evolver--evomap — descartar

- Código: 178 arquivos, 69 KB; linguagens: js 109 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Pouco: o padrão de canário pré-restart e o daemon validador com fila de tarefas são conceitos já contemplados (F20/F26/F13). O A2A mailbox próprio é redundante com F27 (A2A) e o mecanismo de auto-evolução/genes não se alinha ao laço do agente do zylos.
- Já no plano: F20 (daemon), F27.17/27.18 (A2A cliente/servidor), F13.8 (caos/kill -9), F26.2 (fuzzing), F37.1 (self-PR)

✓ Proxy HTTP local com mailbox, sync com hub e rotas de sessão/tarefa A2A — `src/proxy/index.js` · `EvoMapProxy`
✓ Daemon validador que busca tarefas do hub, roda comandos em sandbox e submete relatório — `src/gep/validator/index.js` · `runValidatorCycle`
✓ Execução de comandos de validação em sandbox com timeout e resultado agregado — `src/gep/validator/index.js` · `runInSandbox`
✓ Motor de sincronização bidirecional com polling adaptativo e reautenticação — `src/proxy/sync/engine.js` · `SyncEngine`
✓ Canário que carrega index.js em processo filho antes de solidificar evolução — `src/canary.js` · `require('../index.js')`
✓ Loop de evolução com trava singleton via arquivo PID e adaptativo de sleep — `index.js` · `acquireLock`
✓ Configuração central de limites de validação, self-PR e papel de validador — `src/config.js` · `VALIDATOR_ENABLED`
✓ Canário como rede de segurança: saída 0 = seguro antes do daemon reiniciar — `src/canary.js` · `process.exit`

### silvakazu-cell/infiniteclaud — descartar

- Código: 4216 arquivos, 54 KB; linguagens: py 21 arq., sh 3 arq., js 2 arq., tsx 2 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Praticamente nada: o MCP server é o trivial via fastmcp (o zylos já tem 27A com núcleo próprio), a memória por JSON com fuzzy matching é inferior ao F22, e o router de modelos por hook shell é muito mais simples que o gateway do zylos. No máximo a ideia de registrar pedidos não atendidos como backlog (desired_skills) é uma curiosidade menor.
- Já no plano: F27A (27.1-27.6, servidor MCP completo), F22 (22.1-22.5, memória semântica), F25.2/F28 (roteamento e provedores)

✓ Servidor MCP de automação registra ferramentas de web, filesystem e shell via fastmcp — `scripts/server.py` · `register_web_tools`
✓ Dashboard FastAPI servindo HTML estático e rotas de agentes/analytics — `scripts/dashboard/app.py` · `include_router`
✓ Memória do bot do Telegram em JSON com aprendizado de padrões por fuzzy matching (SequenceMatcher) — `scripts/telegram/memory.py` · `learn_pattern`
✓ Resolução 'criativa' de pedidos desconhecidos por palavras-chave que monta sequências de ferramentas fixas — `scripts/telegram/memory.py` · `try_creative_solution`
✓ Estado global do browser Playwright (cookies, localStorage, scroll) para persistência de sessão — `scripts/state.py` · `capture_browser_state`
✓ Backlog de 'skills desejadas' registradas quando o bot não sabe fazer algo — `scripts/telegram/memory.py` · `register_desired_skill`
✓ Configuração de autonomia com lista de ações perigosas e confirmação obrigatória — `scripts/state.py` · `load_config`
✗ Roteador de modelos via shell hook do Claude Code com regras em JSON — `scripts/router/model_router.sh` · `model_router.sh`

### sitemd-cc/sitemd — descartar

- Código: 96 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.md: # Elastic License 2.0  (modelo: Elastic License 2.0 (não é licença de código aberto aprovada; restritiva quanto a oferecer como serviço gerenciado))
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos .md, imagens, fontes e package.json; nenhum arquivo de código executável — `README.md` · `sitemd`
✓ A análise confirma que não há código: 'Linguagens (bytes de código): nenhuma' e '(nenhum arquivo de código encontrado)' — `LICENSE.md` · `Elastic License 2.0`
✓ Página de build do site demo, ainda assim é só documentação/tema — `sitemd/templates/demo/pages/build.md` · `build`
✓ Arquivos de configuração do site fictício, sem implementação — `sitemd/settings/seo.md` · `seo`
✓ Skill para Claude contendo apenas instruções Markdown, sem código que o zylos pudesse assimilar — `.claude/skills/sitemd/SKILL.md` · `sitemd`
✗ O conteúdo é um site de demonstração com páginas prontas (login, loja, portfólio), não lógica de software — `sitemd/templates/demo/pages/home.md` · `home`

### sjtu-sai-agents/ml-master — descartar

- Código: 121 arquivos, 71 KB; linguagens: py 23 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente MCTS paralelo com ThreadPoolExecutor que expande nós de busca e re-submete tarefas até atingir limite de passos — `main_mcts.py` · `step_task`
✓ Nó virtual raiz com memória de soluções filhas usada para forçar designs distintos no draft — `agent/mcts_agent.py` · `MCTSAgent`
✓ Journal de nós com detecção de nó bugado e escolha do melhor nó por métrica — `search/journal.py` · `Journal`
✓ Decaimentos de exploração (linear, exponencial, piecewise, dinâmico) para o MCTS — `utils/mcts.py` · `piecewise_decay`
✓ Cliente LLM multi-provedor (OpenAI e Qwen/DeepSeek) com function calling forçado e backoff — `backend/backend_openai.py` · `backoff_create`
✓ Interpretador que executa o código gerado pelo agente e retorna ExecutionResult — `interpreter/interpreter_parallel.py` · `ExecutionResult`
✓ Servidor Flask de validação de submissões contra dados privados do MLE-Bench — `grading_server.py` · `run_validation`
✓ Pipeline de decaimento dinâmico e limites de tempo/passos como contrato do agente — `run.sh` · `TIME_LIMIT_SECS`

### skaisser/blueprint — descartar

- Código: 124 arquivos, 48 KB; linguagens: go 17 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.1, 37.2, 37.3, 37.4 (o zylos cuida dos próprios PRs, ZYLOS.md, ganchos do laço do agente, modos de permissão) e 14.x (livro de evidências/governança já cobrem auditoria de chamadas)

✓ Hook de pré-uso de ferramenta que lê payload JSON do stdin, normaliza nomes de ferramenta entre runners e bloqueia com exit code 2 — `cli/internal/audit/engine.go` · `ParsePayload`
✓ Regras de auditoria executadas contra o payload da ferramenta, com estado por sessão e logger que pode bloquear a chamada — `cli/cmd/audit.go` · `RunRules`
✓ Logger de auditoria grava em ~/.claude/hooks/logs com session, tool e resumo da chamada; função Block encerra o processo com código 2 — `cli/internal/audit/engine.go` · `NewLogger`
✓ CLI Cobra que agrega comandos audit, pr-review, update, meta, context, sync, status, commit e backlog — `cli/cmd/root.go` · `rootCmd`
✓ Comando context que imprime commits, arquivos alterados, diff stat e diffs por arquivo desde uma branch base, mais PR associado — `cli/cmd/commands.go` · `contextCmd`
✓ Comando sync que sincroniza contadores de frontmatter do arquivo de plano a partir de checkboxes — `cli/cmd/commands.go` · `syncCmd`
✓ Instalador bash que copia 27 skills markdown para ~/.claude/skills, binário do GitHub Releases e faz merge granular do settings.json — `install.sh` · `BLUEPRINT_SKILLS`
✓ Statusline do Claude Code que calcula porcentagem da janela de contexto, burn rate e tempo restante estimado — `config/statusline.sh` · `pct`

### skillcreatorai/awesome-agent-skills — descartar

- Código: 300 arquivos, 50 KB; linguagens: py 57 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (LICENSE.txt por skill, raiz sem licença))
- Serve ao zylos: Apenas o formato SKILL.md (frontmatter name/description + scripts/references/assets) pode inspirar a convenção de skills dos itens 34.9, 37.12 e 32.6, já previstos no plano; o harness de avaliação MCP é referência menor para os testes do 27A. Nada de código Rust ou mecanismo novo.
- Já no plano: 34.9, 34.8, 37.12, 32.9 (assinatura de skills/plugins), 27A

✓ Coleção de skills definidas como Markdown com frontmatter, não como código de orquestração — `skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Script que inicializa uma nova skill a partir de um template de SKILL.md em Python — `skill-creator/scripts/init_skill.py` · `init_skill`
✓ Empacotador de skill em zip que valida antes de empacotar — `skill-creator/scripts/package_skill.py` · `package_skill`
✓ Cliente MCP em Python com conexões stdio, SSE e HTTP streamable (para testar servidores MCP) — `mcp-builder/scripts/connections.py` · `MCPConnection`
✓ Harness de avaliação de servidores MCP rodando QA contra a API Anthropic, não um runtime de agentes — `mcp-builder/scripts/evaluation.py` · `agent_loop`
✓ Recalcula fórmulas de Excel via macro do LibreOffice e reporta erros em JSON — `document-skills/xlsx/recalc.py` · `recalc`
✓ Script bash que gera projeto React+Vite+shadcn e empacota em HTML único para artefatos, fora do escopo do zylos — `artifacts-builder/scripts/init-artifact.sh` · `PROJECT_NAME`
✓ Sem arquivo de licença no repositório e os poucos LICENSE.txt são por pasta de skill — `README.md` · `CONTRIBUTING.md`

### skillpkg/claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivos 8, tamanho 0 KB, bytes de código: nenhuma linguagem — `README.md` · `plugin`
✓ Configuração MCP declarativa apenas — `.mcp.json` · `mcpServers`
✓ Comandos definidos como Markdown de instrução, não código — `commands/search.md` · `search`
✓ Skill descrita em documentação — `skills/skillpkg-usage/SKILL.md` · `SKILL.md`
✗ Manifesto do plugin do Claude (metadados, não código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença; nada para distribuir legalmente — `package.json` · `package.json`

### skytow/claude-career-plugin — descartar

- Código: 92 arquivos, 47 KB; linguagens: mjs 11 arq., go 7 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runner em bash que orquestra trabalhadores `claude -p --dangerously-skip-permissions` com estado resumível em TSV, lock de execução e retries — `batch/batch-runner.sh` · `process_offer`
✓ Dashboard TUI em Go (bubbletea) que parseia applications.md e atualiza status de candidaturas — `dashboard/main.go` · `appModel`
✓ Hook de início de sessão que detecta workspace procurando marker `.career-ops.json` e emite JSON estruturado no stdout — `hooks/session-start.mjs` · `findWorkspace`
✓ Verificador de vivência de vagas com Playwright que classifica URL como active/expired por padrões de texto e de redirecionamento de ATS — `scripts/check-liveness.mjs` · `checkUrl`
✓ Validação de consistência do setup que detecta métricas hardcoded em prompts e frescor de article-digest.md — `scripts/cv-sync-check.mjs` · `resolvePaths`
✓ Deduplicação do tracker por empresa normalizada + casamento difuso de cargo, preservando o status mais avançado — `scripts/dedup-tracker.mjs` · `roleMatch`
✓ Geração de PDF via Chromium headless com normalização de Unicode para compatibilidade ATS — `scripts/generate-pdf.mjs` · `normalizeTextForATS`

### slackapi/slack-mcp-plugin — descartar

- Código: 90 arquivos, 25 KB; linguagens: py 3 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (as ideias de skills já aparecem em 37.12 e o packaging assinado em 35.4, mas nada deste repositório serve de insumo)

✓ Script que instala o plugin na CLI do Antigravity copiando arquivos e rodando `agy plugin install` — `scripts/antigravity.py` · `install`
✓ Script que instala o plugin no Cursor copiando arquivos e registrando em installed_plugins.json do Claude — `scripts/cursor.py` · `plugin_files`
✓ Sincroniza a versão de package.json para os quatro manifests de plugin e o marketplace — `scripts/sync_versions.py` · `write_version`
✓ Hook de deploy de app Slack Socket Mode no Heroku via git push, com checagens de pré-condição — `skills/deploy-slack-app/references/deploy-heroku.sh` · `die`
✓ Hook de deploy no Railway com segredos passados por stdin (--stdin) em vez de argv — `skills/deploy-slack-app/references/deploy-railway.sh` · `RAILWAY_SERVICE_NAME`
✓ Suporte de avaliação de seleção de ferramentas com juiz para os skills de Slack — `tests/support/judge.py` · `judge`
✗ Testes unitários que validam frontmatter, estrutura de markdown e manifests dos plugins — `tests/unit/test_plugin_manifests.py` · `test_plugin_manifests`

### slusset/intention-driven-design — descartar

- Código: 194 arquivos, 70 KB; linguagens: js 46 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já cobre evidências, rastro e verificação independente nas fases F14/F26/F34.2/F35.1, e este projeto é um validador de metodologia de specs em JavaScript, não um mecanismo de agentes. No máximo, a ideia de receipt digestado (sha256 por árvore) ecoa o 35.1, já planejado.
- Já no plano: F14 (livro de evidências, 14.4-14.6), F34.2 (rastro como teste de regressão), 35.1 (recibos de execução), F26.7/F13 (CI e verificação)

✓ CLI em Node com subcomandos validate/module/doctor/evidence que validam árvores de especificação YAML contra esquemas JSON — `bin/idd.js` · `cmdValidate`
✓ Gera manifesto de evidência de certificação calculando razões de rastreabilidade (histórias→features→contratos→E2E) a partir de specs — `tools/generate-evidence.js` · `computeTraceability`
✓ Suite de validadores determinísticos (módulos, contratos, rastreabilidade, fixtures) executados como funções puras sobre a árvore de artefatos — `evals/checkers.js` · `runDeterministicCheckers`
✓ Registro de experimento autocontido: digere a árvore do cenário com SHA-256 e fecha o registro com digest JCS — `evals/run-experiment.js` · `runExperiment`
✓ CLI doctor com plano/aplicar de migração de esquema e achados bloqueadores aceitáveis explicitamente — `bin/idd.js` · `cmdDoctor`
✓ Instalador standalone que baixa release, verifica checksum SHA256SUMS e instala em diretório versionado — `install/idd-install.sh` · `fail`
✓ Bundle self-contained do CLI construído com esbuild e checagem de staleness do bundle commitado — `tools/build-dist.js` · `build`
✓ Adaptadores de relatório de teste por formato (JUnit) que normalizam observações de runners — `tools/lib/report-adapters/index.js` · `getAdapter`

### smallchx/repo-atlas — descartar

- Código: 31 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill de bootstrap do workspace usa apenas templates Markdown — `skills/atlas-bootstrap-workspace/SKILL.md` · `SKILL.md`
✗ O repositório tem 31 arquivos, todos .md/.json, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Definição do plugin Claude como manifesto apenas declarativo, sem código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Templates para gerar árvore/documentação do repositório em Markdown — `skills/atlas-generate-tree/templates/INDEX.md` · `INDEX.md`
✗ Exemplo do billing-service só contém documentação gerada (.atlas), sem fonte — `examples/billing-service/.atlas/INDEX.md` · `INDEX.md`
✗ Documento de nível raiz descrevendo o método Atlas, sem implementação — `ATLAS.md` · `ATLAS.md`

### smerchek/claude-epub-skill — descartar

- Código: 18 arquivos, 53 KB; linguagens: py 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que adiciona entradas e prepara releases no CHANGELOG.md por regex — `changelog-helper.py` · `prepare_release`
✓ Script de empacotamento que valida a estrutura da skill e gera zip para upload — `publish.sh` · `REQUIRED_FILES`
✓ Geração de EPUB3 com ebooklib, com CSS embutido, TOC aninhado e spine — `markdown-to-epub/scripts/epub_generator.py` · `EPUBGenerator`
✓ Parser de markdown que extrai front matter YAML, capítulos por H1 e seções H2-H6 — `markdown-to-epub/scripts/markdown_processor.py` · `MarkdownProcessor`
✓ Suite de testes com casos de borda (vazio, sem cabeçalhos, caracteres especiais) — `test_epub_skill.py` · `test_edge_cases`
✗ Pacote é uma skill para o Claude (SKILL.md + scripts), não uma biblioteca de agentes — `markdown-to-epub/SKILL.md` · `SKILL.md`

### smorky850612/aurakit — descartar

- Código: 194 arquivos, 31 KB; linguagens: js 30 arq., sh 11 arq., py 3 arq., rb 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos já tem seu próprio laço de hooks (F37.3), guardas de comando (34.1), formatação e rastro. No máximo, a taxonomia de hooks de sessão/subagente serve de lista de verificação para o F37.3, mas sem código transportável.
- Já no plano: F37.3 (ganchos do laço do agente), 34.1 (classificador de risco de comando), 37.12 (skills), 37.13 (subagentes declarados)

✓ Instalador copia skills e hooks para ~/.claude e registra hooks do Claude Code no settings.json (SessionStart, PreToolUse, PostToolUse, SubagentStart etc.) — `install.sh` · `_update_settings_python`
✓ Guard de comandos Bash bloqueia padrões perigosos (rm -rf /, force push, curl\|bash) por regex antes da execução — `hooks/bash-guard.js` · `DANGEROUS`
✓ Hook pós-ferramenta formata arquivos por extensão (Prettier, gofmt, black, rustfmt) após Write/Edit — `hooks/auto-format.js` · `tryExec`
✓ Script de 'benchmark' de tokens não mede nada automaticamente: pede medição manual e só gera um JSON de template — `benchmarks/run-benchmark.sh` · `RUNS`
✓ Script de instalação/reparo corrige o formato de hooks no settings.json do Claude Code (envolve entradas em {matcher, hooks}) — `bin/repair.js` · `repairHooks`
✓ Agents e skills são quase totalmente arquivos .md (ex.: agents/planner.md, skills/aura/resources/orchestration-patterns.md), não implementações — `agents/planner.md` · `planner`
✓ Distribuição via npm/Homebrew/winget voltada ao ecossistema Claude Code, com zero código Rust na árvore — `Formula/aurakit.rb` · `Aurakit`
✗ Guard de tamanho de arquivo apenas avisa em stderr quando um arquivo passa de 250 linhas — `hooks/bloat-check.js` · `bloat`

### snap-research/locomo — descartar

- Código: 98 arquivos, 85 KB; linguagens: py 17 arq., sh 9 arq.; licença detectada: LICENSE.txt: Attribution-NonCommercial 4.0 International  (modelo: CC BY-NC 4.0 (Attribution-NonCommercial 4.0 International))
- Serve ao zylos: nada
- Já no plano: não (avaliação de RAG/memória já coberta por 22.6 e 34.20, que seguem linha própria)

✓ Chamadas diretas de LLM via API (OpenAI/Anthropic/Gemini) com retry em loop para geração de dados, sem orquestração de agentes — `global_methods.py` · `run_chatgpt`
✓ Geração de grafo causal de sub-eventos de vida por LLM para construir o dataset — `generative_agents/event_utils.py` · `get_events`
✓ Geração de conversas multi-sessão entre dois agentes com prompts de persona, eventos e compartilhamento de fotos — `generative_agents/generate_conversations.py` · `get_agent_query`
✓ Extração de fatos/observações das conversas e embeddings para recuperação de contexto (módulo de memória apenas para gerar dados) — `generative_agents/memory_utils.py` · `get_session_facts`
✓ Scripts shell que rodam avaliação por provedor usando chaves de API — `scripts/evaluate_claude.sh` · `env.sh`
✓ Reflexão (insights sobre si e sobre o outro) via prompts JSON, reaproveitada do Stanford Generative Agents — `generative_agents/memory_utils.py` · `get_session_reflection`
✓ Conversão das conversas em HTML para visualização, sem utilidade funcional — `generative_agents/html_utils.py` · `convert_to_chat_html`
✗ Pipeline de avaliação de QA sobre o dataset com vários provedores — `task_eval/evaluate_qa.py` · `evaluate_qa`

### snowflake-labs/snowflake-ai-kit — descartar

- Código: 105 arquivos, 44 KB; linguagens: py 25 arq., ts 21 arq., sh 2 arq., mjs 1 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Apenas padrões conceituais (agente acionado por comentário no PR, proteção TOCTOU, sanitização de conteúdo não confiável) que o plano já tem nos itens 37.1, 34.5, 32.1 e F14.7. Nenhum mecanismo novo e nenhum código Rust.
- Já no plano: 34.5, 37.1, 32.1, 14.7, F27

✓ GitHub Action que roda o agente Cortex Code via SDK sobre PR/issue, com permissionMode 'bypassPermissions' e allowedTools por modo (revisão só leitura vs. edição) — `actions/cortex-code/src/cortex/run.ts` · `runCortexCode`
✓ Monta prompt com contexto de PR/issue, histórico de comentários e instruções de segurança contra injeção em <user-request> — `actions/cortex-code/src/create-prompt/index.ts` · `createPrompt`
✓ Orquestração da Action em 6 fases: contexto, autenticação/permissão de escrita, debounce de execução ativa, dados, MCP servers, execução e comentário de rastreio — `actions/cortex-code/src/entrypoints/run.ts` · `checkForActiveRun`
✓ Filtro de comentários por horário do gatilho como proteção TOCTOU — `actions/cortex-code/src/entrypoints/run.ts` · `filterCommentsByTime`
✓ Instaladores shell/PowerShell que instalam Snowflake CLI, Cortex CLI, Claude Code e Codex e registram marketplaces de plugins — `install.sh` · `install_cortex_code_cli`
✓ Sanitização de conteúdo antes de publicar comentário com erro — `actions/cortex-code/src/utils/index.ts` · `sanitizeContent`
✗ Servidores MCP dedicados a comentar no PR, CI e review — `actions/cortex-code/src/mcp/github-comment-server.ts` · `install-mcp.ts`
✗ Roteador Python do plugin com política de envelope, sanitizador de prompt, auditoria e approval handler — `plugins/cortex-code/scripts/router/security/prompt_sanitizer.py` · `approval_handler.py`

### socialprokgcmg/socialpro-szamlazz — descartar

- Código: 39 arquivos, 53 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerador de XML de faturas (invoice/proforma/storno) com cálculos Decimal ROUND_HALF_UP — `scripts/build_invoice_xml.py` · `build_invoice`
✓ CLI com subcomandos doctor/init/invoice/storno/proforma/taxpayer que lê chave de agente de env/.env — `scripts/szamlazz_cli.py` · `cmd_doctor`
✓ Cliente HTTP multipart feito à mão com urllib, sem dependências externas — `scripts/lib/http_client.py` · `post_multipart`
✓ Consulta de contribuinte via NAV com parsing de XML para registro estruturado — `scripts/lib/nav_lookup.py` · `parse_taxpayer_xml`
✓ Tradução de códigos de erro do szamlazz.hu em explicações com opções de recuperação — `scripts/lib/errors.py` · `explain_error`
✓ Cache de parceiros em YAML com upsert por número de imposto — `scripts/lib/partner_cache.py` · `PartnerCache`
✓ Resolução de diretório de configuração multiplataforma (env, projeto, OS, legado) — `scripts/lib/config.py` · `resolve_config_dir`

### socketdev/socket-mcp — descartar

- Código: 240 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1–27.6 (F27A servidor MCP completo), 37.16 (cliente MCP)


### softtor/nestjs-hexagonal — descartar

- Código: 510 arquivos, 65 KB; linguagens: ts 211 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada para o núcleo; apenas a ideia de 'casos golden good/bad para calibrar regras com cortes advise/ask/deny' poderia inspirar o 32.2/32.3, mas o código é TypeScript acoplado a NestJS e a um cliente de modelo externo (jev-client), sem nada executável em Rust.
- Já no plano: não (o domínio — lint arquitetural de NestJS com regras calibradas por LLM — não é coberto nem desejado; partes conceituais tangenciam 32.2/32.3 e F14, mas sem mecanismo transferível)

✓ CLI que roda regras estáticas e semânticas sobre arquivos do projeto, com saída json/text e modo strict — `scripts/check.ts` · `parseArgs`
✓ Calibração de regras semânticas contra casos golden com orçamento de requisições e concorrência — `calibration/run.ts` · `runCalibration`
✓ Ajuste de cortes advise/ask/deny por regra com métricas TP/FP/FN/TN e relatório — `calibration/fit.ts` · `fitAll`
✓ Classificação estática de arquivos em camadas e tipos de artefato (entity, vo, handler, controller etc.) — `scripts/prescan.ts` · `classifyKind`
✓ Hooks do Claude Code (pre-tool-use, post-tool-use) com contenção de caminho via shell — `scripts/run.sh` · `resolve_link`
✓ Executores de regras estáticas registrados por id (hex/pattern-consistent, hex/no-overengineering-static) — `scripts/lib/executors/index.ts` · `registerBuiltinExecutors`
✓ Casos golden good/bad com case.json e um único .ts por caso, validados com zod — `calibration/lib/golden.ts` · `loadGoldenCases`
✓ Validação de frontmatter de agentes e skills do plugin com verificação de links e referências — `scripts/validate-frontmatter.ts` · `validatePlugin`

### solofounder-ai/solofounder — descartar

- Código: 47 arquivos, 23 KB; linguagens: sh 2 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP/WebSocket em Node que serve telas HTML de mockup, com comparação de variantes e votação por eventos — `capabilities/mockup-server/scripts/server.cjs` · `handleRequest`
✓ Implementação manual do protocolo WebSocket RFC 6455 (frames, masking, ping/pong) — `capabilities/mockup-server/scripts/server.cjs` · `decodeFrame`
✓ Script bash que inicia o servidor em porta aleatória em background com nohup, PID file e log — `capabilities/mockup-server/scripts/start-server.sh` · `start-server.sh`
✓ Script bash de encerramento gracioso com escalonamento para SIGKILL — `capabilities/mockup-server/scripts/stop-server.sh` · `stop-server.sh`
✓ Script de cliente no navegador que envia eventos (clique, voto, feedback, merge) por WebSocket com fila offline — `capabilities/mockup-server/scripts/helper.js` · `sendEvent`
✗ A maioria dos 47 arquivos são SKILL.md e docs — metodologia em texto (TDD, debugging, verificação), não código executável — `skills/tdd-methodology/SKILL.md` · `SKILL.md`
✗ Pacote estruturado como plugin de marketplace do Claude Code com hooks de sessão — `hooks/session-start` · `hooks.json`

### sonarsource/sonarqube-agent-plugins — descartar

- Código: 59 arquivos, 6 KB; linguagens: ts 2 arq., js 1 arq.; licença detectada: LICENSE: SONAR Source-Available License v1.0 Last Updated November 13, 2024 (modelo: SONAR Source-Available License v1.0 (não open source))
- Serve ao zylos: nada
- Já no plano: não

✓ Carregador de plugin do OpenCode que injeta skills como comandos de sessão do editor — `.opencode-plugin/index.ts` · `loadSkills`
✓ Lê os diretórios de skills e extrai frontmatter YAML de cada SKILL.md — `.opencode-plugin/skills.ts` · `parse`
✓ Script de setup que verifica se o binário sonarqube-cli está no PATH do sistema — `scripts/setup.js` · `hasSonarCli`
✓ Coleta nomes de hooks legados instalados a partir do state.json do sonarqube-cli — `scripts/setup.js` · `collectLegacyHookNames`
✓ Lê o estado de instalação do SonarQube do diretório home do usuário — `scripts/setup.js` · `readState`
✓ Licença é proprietária (Source-Available), não aberta — `LICENSE` · `SONAR Source-Available License v1.0`
✗ O restante do repositório (59 arquivos) é skills em Markdown e manifestos de marketplace para Claude/Codex/Cursor/Devin, sem código de orquestração — `skills/sonar-analyze/SKILL.md` · `SKILL.md`

### sophymarine/openregistry — descartar

- Código: 64 arquivos, 2 KB; linguagens: mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de essencial: a ponte stdio→Streamable HTTP é trivial e o zylos já cobre MCP completo (F27A, 37.16, inclusive cliente MCP). O catálogo de skills de registros empresariais não é código Rust e não interessa à triagem.
- Já no plano: F27 (27A/27.1, 27.2), 37.16

✓ O único código real é uma ponte stdio→HTTP para um servidor MCP hospedado, com sessão via cabeçalho mcp-session-id e token Bearer opcional — `server.mjs` · `forward`
✓ A ponte lê JSON-RPC do stdin linha a linha com readline do Node — `server.mjs` · `createInterface`
✓ Faz parse da resposta SSE e extrai blocos data: com regex — `server.mjs` · `match`
✓ Em erro de repasse, responde com erro JSON-RPC -32603 para mensagens com id — `server.mjs` · `errResp`
✓ Endpoint e autenticação vêm de variáveis de ambiente, apontando para openregistry.sophymarine.com — `server.mjs` · `OPENREGISTRY_ENDPOINT`
✓ O repositório é majoritariamente skills de consultas a registros de empresas por país (33 SKILL.md), sem código executável além de server.mjs — `skills/per-country/uk-companies-house/SKILL.md` · `SKILL.md`
✓ MCP configurado via .mcp.json apontando para a ponte stdio local — `.mcp.json` · `mcp`
✗ Empacotado como plugin do Claude Code (.claude-plugin/plugin.json) e extensão do Gemini (gemini-extension.json), com comandos em Markdown (accounts, dd, filings, ubo) — `commands/ubo.md` · `ubo.md`

### shayanshams8/angelai — indisponível

repositório inexistente ou privado

### sirmarkz/staff-engineer-mode — indisponível

repositório inexistente ou privado
