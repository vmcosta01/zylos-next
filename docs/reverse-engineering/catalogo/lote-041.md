# Catálogo — lote 041

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 10 · descartar 40 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [this-hw/claude-code-kit](https://github.com/this-hw/claude-code-kit) | garimpar | Kit Python/Markdown de prompts e hooks para Claude Code (não Rust), mas tem um executor de evals de comportamento de agente com baselines e portões anti-falso-verde que complementa o F37/F34 do plano |
| 2 | [topoteretes/cognee-integrations](https://github.com/topoteretes/cognee-integrations) | garimpar | Coleção de integrações Python/TS (não Rust) que conectam o backend Cognee a vários agentes; o mecanismo de skills auto-aprimoradas (observe/inspect/amendify/rollback) é ideia concreta que o plano só tangencia em 32.6/37.12. |
| 3 | [tracinehq/guard](https://github.com/tracinehq/guard) | garimpar | Código Python real e testado de hooks de segurança PreToolUse para Claude Code (lexer de bash fiel, I/O seguro, redação de segredos, corpus de bypass); não é Rust e o plano já cobre o laço de governança, mas mecanismos concretos são portáveis. |
| 4 | [trailofbits/skills](https://github.com/trailofbits/skills) | garimpar | Coleção real e testada de skills/plugins de auditoria e avaliação de agentes para Claude Code/Codex; não é código de runtime Rust, mas os mecanismos de eval e validação são reaproveitáveis e o plano não cobre avaliação de skills. |
| 5 | [trailofbits/skills-curated](https://github.com/trailofbits/skills-curated) | garimpar | Catálogo de skills para Claude Code em Markdown, mas com código Python real e reaproveitável — em especial o scanner determinístico de segurança de plugins/skills, mecanismo que o plano só cobre parcialmente com integridade por hash. |
| 6 | [triggerdotdev/trigger.dev](https://github.com/triggerdotdev/trigger.dev) | garimpar | Plataforma madura de jobs/agentes em TypeScript com mecanismos concretos e reaproveitáveis por referência de desenho (conectores de canal com verificação HMAC de webhook, aprovação de ferramenta pendente via botão no chat, espelho de plano), embora nada reaproveitável como código direto para Rust. |
| 7 | [truong170201/work-unit-roadmap](https://github.com/truong170201/work-unit-roadmap) | garimpar | Scripts Python reais e testados que extraem, validam e consultam um grafo tipado de documentos Markdown (fases, dependências, wikilinks); é metodologia Claude Code, não runtime de agentes, mas o mecanismo de grafo/wiki versionado é reaproveitável e o plano só cobre memória/RAG, não grafo de conhecimento de roadmap. |
| 8 | [tw93/waza](https://github.com/tw93/waza) | garimpar | Não é orquestração de agentes em Rust: é um pacote de skills em Markdown com scripts Python/shell de validação, empacotamento e geração de metadados (Claude Code/Codex), com código real e testado — útil só como referência de governança de skills/plugins, mecanismo que o plano já cobre em grande parte. |
| 9 | [tykisgod/quick-question](https://github.com/tykisgod/quick-question) | garimpar | Kit de ponte MCP/HTTP para editores de engines (Unity/Godot/Unreal/s&box) com código real e mecanismos aproveitáveis (registro tipado de comandos, batch com refs, porta determinística), embora voltado a game engines e não ao núcleo de agentes do zylos. |
| 10 | [ukgovernmentbeis/inspect_ai](https://github.com/ukgovernmentbeis/inspect_ai) | garimpar | Framework Python de avaliação de agentes com código real e denso (servidor de controle embutido, ACP server, política de aprovação, pausa/retomada, checkpoints) cujos mecanismos podem inspirar o zylos, apesar de já cobertos em grande parte pelo plano e de não ser Rust. |
| 11 | [thinkany-ai/termany](https://github.com/thinkany-ai/termany) | descartar | Terminal desktop com PTY sobre WebSocket e casca de agentes externos em TypeScript (só 3 arquivos Rust), sem mecanismo de orquestração reaproveitável para o núcleo Rust do zylos e sob AGPL. |
| 12 | [tiga-labs/tiga-gtm](https://github.com/tiga-labs/tiga-gtm) | descartar | Repositório de skills em Markdown e scripts bash para vendas/Go-To-Market na API SaaS do Tiga; nada de Rust, agentes ou orquestração. |
| 13 | [tigrisdata/tigris-agents-plugins](https://github.com/tigrisdata/tigris-agents-plugins) | descartar | Não há código real nenhum: 15 arquivos, zero bytes de código, apenas JSON/Markdown de plugins Claude/Cursor, skills documentais e regras — nada reaproveitável para o zylos. |
| 14 | [timbenniks/contentstack-vibe-docs](https://github.com/timbenniks/contentstack-vibe-docs) | descartar | É apenas documentação/skill de referência da API do Contentstack (Markdown e JSON), sem nenhum código executável, mecanismo ou lógica reaproveitável para o zylos. |
| 15 | [tinyfish-io/tinyfish-cookbook](https://github.com/tinyfish-io/tinyfish-cookbook) | descartar | Cookbook de exemplos/demos para o SDK TinyFish (TypeScript/Python, hackathon samples), sem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 16 | [togethercomputer/skills](https://github.com/togethercomputer/skills) | descartar | É um pacote de skill/documentação da API Together AI (SKILL.md + scripts de exemplo em Python/TS) para Claude/Cursor, não um mecanismo de agentes reaproveitável em Rust. |
| 17 | [tombelieber/claude-backup](https://github.com/tombelieber/claude-backup) | descartar | CLI bash de backup/restauração de sessões e config do Claude Code, específica de macOS/launchd; mecanismos triviais (rsync-like, git, plist) e fora do escopo dos agentes do zylos. |
| 18 | [tomyan/claude-skill-hubcap](https://github.com/tomyan/claude-skill-hubcap) | descartar | Sem nenhum código: só um manifest de plugin, README e um SKILL.md em Markdown; nada executável para reaproveitar. |
| 19 | [tonypk/boss-ai-agent-claude-plugin](https://github.com/tonypk/boss-ai-agent-claude-plugin) | descartar | Sem código real: só Markdown de comandos/skills/agentes e arquivos de configuração JSON para o Claude Code, sem licença e sem mecanismo reaproveitável ao zylos. |
| 20 | [tootallnate/node-agent-base](https://github.com/tootallnate/node-agent-base) | descartar | Não há código real: o repositório contém apenas um README.md, sem nenhum arquivo de código nem licença. |
| 21 | [tootallnate/node-http-proxy-agent](https://github.com/tootallnate/node-http-proxy-agent) | descartar | Sem nenhum arquivo de código no repositório (só README.md, 0 KB de código), não há mecanismo real para julgar ou aproveitar. |
| 22 | [tootallnate/node-https-proxy-agent](https://github.com/tootallnate/node-https-proxy-agent) | descartar | Monorepo TypeScript/Node de agentes de proxy HTTP/HTTPS/SOCKS/PAC (biblioteca de rede de propósito geral), sem relação com agentes de IA em Rust nem mecanismo reaproveitável pelo zylos. |
| 23 | [tootallnate/node-pac-proxy-agent](https://github.com/tootallnate/node-pac-proxy-agent) | descartar | Não há código algum: o repositório contém apenas um README.md, sem arquivos de código, sem licença e sem símbolos para examinar. |
| 24 | [tootallnate/node-socks-proxy-agent](https://github.com/tootallnate/node-socks-proxy-agent) | descartar | O repositório não contém código nenhum: só um README, sem arquivos de código, sem licença e sem símbolos para citar. |
| 25 | [topoteretes/cognee-community](https://github.com/topoteretes/cognee-community) | descartar | Coleção de conectores/adaptadores Python para o ecossistema cognee (ingestão de SaaS em grafo de conhecimento), sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 26 | [tornikegomareli/uikit-agent-skill](https://github.com/tornikegomareli/uikit-agent-skill) | descartar | Não há código: é um plugin de skill/documentação para UIKit/Swift (referências em Markdown), sem linguagem de programação e sem mecanismo reaproveitável. |
| 27 | [trackian/claude-plugin](https://github.com/trackian/claude-plugin) | descartar | Sem código real: 37 arquivos são todos Markdown/JSON de prompts (comandos e skills de marketing para Claude), nenhum byte de código executável |
| 28 | [trailofbits/buttercup](https://github.com/trailofbits/buttercup) | descartar | CRS de fuzzing para achar vulnerabilidades em Python sobre Redis/K8s/Docker, domínio e stack (AGPL) sem sobreposição com o zylos em Rust |
| 29 | [trailofbits/claude-code-config](https://github.com/trailofbits/claude-code-config) | descartar | É só uma coleção de configs/docs do Claude Code (3 scripts shell pequenos e arquivos markdown); sem biblioteca nem mecanismo em Rust reaproveitável. |
| 30 | [tray-tecnologia/tray-api-claude-plugin](https://github.com/tray-tecnologia/tray-api-claude-plugin) | descartar | Plugin de skills/schemas específico da API Tray (e-commerce) em JavaScript; o código real é só um servidor MCP fino e utilitários de lint/busca, nada reaproveitável para o núcleo Rust do zylos. |
| 31 | [trivial-corp/agents](https://github.com/trivial-corp/agents) | descartar | Repositório sem nenhum código real: 14 arquivos, 0 bytes de código, apenas JSONs de configuração de plugin/servidor e um único SKILL.md de exemplo (reserva de hotel). |
| 32 | [tronmongoose/agent.carryall_plugin](https://github.com/tronmongoose/agent.carryall_plugin) | descartar | Não há implementação real na árvore: o único código é um demo que importa `authority_runtime`, módulo inexistente no repositório; o resto é manifesto de plugin Claude e documentação. |
| 33 | [truenorth-lj/adaptive-agent-skill](https://github.com/truenorth-lj/adaptive-agent-skill) | descartar | Repositório sem nenhum código: são só arquivos de documentação/markdown de skills para o Claude Code (SKILL.md e templates), sem mecanismo executável aproveitável. |
| 34 | [truongpx396/learn-harness-engineering-by-building-mini-claude-code](https://github.com/truongpx396/learn-harness-engineering-by-building-mini-claude-code) | descartar | Repositório didático (mini-curso em 12 sessões Python) que reimplementa padrões básicos de harness já cobertos pelo plano do zylos, sem mecanismo novo ou reaproveitável. |
| 35 | [tryflint/claude-code-plugin](https://github.com/tryflint/claude-code-plugin) | descartar | Não há nenhum código real: 21 arquivos são apenas JSONs de manifesto/configuração de marketplace, Markdown e assets, com zero bytes de código em qualquer linguagem. |
| 36 | [tsedmandc/voila-api-skill](https://github.com/tsedmandc/voila-api-skill) | descartar | Skill de documentação de API de logística específica (Voila) com 4 scripts de exemplo em JS/Python que chamam endpoints fixos; nada genérico ou reaproveitável ao zylos. |
| 37 | [tsilly07/ironclad-v3](https://github.com/tsilly07/ironclad-v3) | descartar | Repositório sem nenhum código executável: são só arquivos Markdown de skills/prompts e manifests de plugin, nada reaproveitável como mecanismo para o zylos. |
| 38 | [tstockham96/engram-plugin](https://github.com/tstockham96/engram-plugin) | descartar | Não há nenhum código real: 11 arquivos de configuração/Markdown de skill, 0 bytes de código e sem licença. |
| 39 | [tugberkgoc/open-tax](https://github.com/tugberkgoc/open-tax) | descartar | Coleção de skills/scripts Python para cálculo de imposto de renda dos EUA (domínio fiscal), sem mecanismo de agentes/orquestração aproveitável e fora do escopo do zylos. |
| 40 | [tuo-lei/vibe-replay](https://github.com/tuo-lei/vibe-replay) | descartar | Ferramenta TypeScript de replay/visualização de sessões de outros agentes (Claude Code, Cursor, Codex etc.), não orquestração nem mecanismo de agente, e o que aproveitaria (rastro visual, métricas de sessão) já está no plano |
| 41 | [turtini/claude-code-plugin](https://github.com/turtini/claude-code-plugin) | descartar | Não há código real: repositório só com JSON de manifesto, READMEs e um SKILL.md em Markdown, sem nenhum arquivo executável ou lógica reaproveitável. |
| 42 | [tw93/kami](https://github.com/tw93/kami) | descartar | É um plugin/skill de diagramação de documentos (currículos, slides, PDFs via HTML/WeasyPrint) para Claude Code, sem nada de orquestração de agentes, gateway, MCP cliente ou runtime de agentes; é Python/Shell, não Rust. |
| 43 | [twilio/ai](https://github.com/twilio/ai) | descartar | Repositório sem nenhum código executável: é só um catálogo de skills em Markdown (SKILL.md) e YAML de configuração para plugins de assistentes (Claude/Codex/Cursor), especificidade da Twilio/SendGrid, sem mecanismo reaproveitável em Rust para o zylos. |
| 44 | [ui5/plugins-coding-agents](https://github.com/ui5/plugins-coding-agents) | descartar | Código real existe (scripts Node de análise estática), mas é tudo específico do domínio SAP UI5/Fiori e o formato do repo é plugin de skills em Markdown para agentes de codificação — sem mecanismo de orquestração reaproveitável que o plano do zylos não cubra. |
| 45 | [uk-agents/uk-legal-plugins](https://github.com/uk-agents/uk-legal-plugins) | descartar | Coleção de plugins de prompts (SKILL.md, agents .md, hooks.json) para Claude Code de domínio jurídico do Reino Unido; o único código real é um runner de avaliação em Python, sem mecanismo reaproveitável que o plano não cubra. |
| 46 | [ulissesflores/anticipating-shadow-points](https://github.com/ulissesflores/anticipating-shadow-points) | descartar | Repositório de estudo científico em Python sobre um plugin do Claude Code (benchmark de recusas silenciosas e pré-mortem de risco), sem qualquer código de agentes/orquestração reaproveitável para o zylos. |
| 47 | [umiteknoloji/my-claude-lang](https://github.com/umiteknoloji/my-claude-lang) | descartar | Python puro como plugin/hooks do Claude Code com pipeline de 22 fases em Markdown; não é Rust e tudo que tem de concreto (governança por portão, aprovação, snapshots de compaction, subagentes, skills em arquivo) já está coberto pelo plano do zylos nas fases F14/F15/F27/F34/F37. |
| 48 | [unites-lab/goa](https://github.com/unites-lab/goa) | descartar | Pipeline de pesquisa em Python para benchmarks acadêmicos (MMLU/HumanEval) sem licença, sem relação com agentes de IA produtivos em Rust; mecanismo de roteamento por confiança já coberto pelo plano. |
| 49 | [unity-technologies/unity-agent-plugin](https://github.com/unity-technologies/unity-agent-plugin) | descartar | Pacote de skills e documentação para agentes usarem a Unity (game dev), sem qualquer mecanismo de orquestração, gateway, sandbox ou MCP; quase tudo é Markdown de referência + scripts shell de setup Unity, irrelevante ao zylos. |
| 50 | [upstash/context7](https://github.com/upstash/context7) | descartar | Context7 é um serviço TS de servir documentação via MCP (mais docs/site que código), sem nada de orquestração de agentes em Rust que o plano não cubra. |

## Detalhe por repositório

### this-hw/claude-code-kit — garimpar

- Código: 409 arquivos, 114 KB; linguagens: py 17 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O método de eval de comportamento de agente (cenários com fixture + expect determinística + baseline versionado + portões de cobertura) pode inspirar o aceite do F37 e o item 34.2; os hooks do laço do agente e o contrato 'describe' fail-closed conversam com 37.3 e 27A. O código em si é Python/bash, então o valor é metodológico, não de dependência.
- Já no plano: parcial: 34.2 (teste de regressão de rastro), 34.8 (skill verificada por execução), 37.3 (ganchos do laço), 32.9 (integridade de plugins/skills); evals com baseline por comportamento não está coberto explicitamente

✓ Executor de evals que roda cenários (task.md + fixture + expect.json) contra um harness acoplável via Protocol, com pontuação determinística, judge opcional por LLM, baselines datados em JSON e exit codes disciplinados (0/1/2, SKIPPED não finge verde) — `evals/run.py` · `ClaudeCodeHarness`
✓ Contrato de harness desacoplado do CLI (run_scenario_cmd, judge_cmd, is_available) para não prender o runner ao Claude Code — `evals/run.py` · `Harness`
✓ Portão de cobertura de evals que compara bidirecionalmente cenários vs baseline por (agent, scenario) e rejeita 'zero alvos = aprovação' como falso verde, com tiers controlados por policy.json — `scripts/check_eval_coverage.py` · `validate_policy_schema`
✓ Geração determinística de manifestos para múltiplos harnesses (Claude/Codex/Antigravity) a partir de um SSOT único, com --check por comparação de bytes e bloqueio de escape de caminho resolvido uma vez (anti-TOCTOU) — `scripts/build-targets.py` · `_resolve_in_repo`
✓ Proobe de conformidade de um protocolo 'describe' de registro externo: fail-closed (efeito não declarado vira write), rejeita url (exec-only), detecta padrão de 'commit de boot' por histórico acumulado — `scripts/check_registry_describe.py` · `detect_boot_commit_pattern`
✓ Guarda de drift entre contagens declaradas em docs (README/CLAUDE/site) e a contagem real de agents/skills/rules derivada do SSOT, com anti-self-disable (linha ausente = falha) — `scripts/check_doc_counts.py` · `check_included_table`
✓ Script de bump de versão que atualiza o SSOT, regenera artefatos e se autoverifica com --check, encerrando o padrão de 'esqueceu de regenerar' — `scripts/bump-version.sh` · `bump-version.sh`
✗ Hooks Python do plugin: protetor de dados sensíveis, ledger de feedback, validador de parada e guarda de git para subprocessos, com testes próprios — `plugins/common/hooks/protect-sensitive.py` · `hooks.json`

### topoteretes/cognee-integrations — garimpar

- Código: 1339 arquivos, 80 KB; linguagens: py 287 arq., ts 115 arq., sh 57 arq., js 4 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O ciclo observe→inspect→amendify→rollback de skills com pontuação de qualidade é um mecanismo concreto que complementa o 37.12 (skills completas) e o 32.6 (curador de skills), e o padrão de ledger/orçamento de injeção de memória conversa com o 35.8 (contexto em camadas). O resto é código de colagem Python/TS para o Cognee, sem valor direto para uma base Rust que já tem seu próprio RAG (F22).
- Já no plano: F22 (22.1-22.8) já cobre o motor de memória/RAG local; 28.9 cobre integrações de terceiros; 37.12 e 32.6 cobrem skills e aprendizado — o que falta no plano é só o laço de auto-emenda de skills com avaliação/rollback (ideia para 37.12).

✓ Plugin Mastra exporta cliente HTTP com circuit breaker e fábricas de ferramentas de busca/lembrete/esquecimento de memória — `integrations/mastra/index.ts` · `CircuitBreaker`
✓ Plugin de skills do OpenClaw implementa ciclo completo de observação de execuções, inspeção de falhas, geração de emenda de skill com preview e rollback — `integrations/openclaw-skills/index.ts` · `CogneeSkillsClient`
✓ Plugin OpenClaw faz sincronização de arquivos de memória por escopo com índice de sync persistido e migração de índice legado — `integrations/openclaw/index.ts` · `syncFiles`
✓ Servidor do plugin OpenClaw instala e sobe o backend cognee num venv auto-gerenciado, com lock de instalação, marcador de pronto e leitura do motivo de falha de boot — `integrations/openclaw/src/server.ts` · `readBootError`
✓ CLI do plugin opencode usa caixa de saída (outbox) persistente com hash de configuração para captura offline de memória — `integrations/opencode/src/cli.ts` · `Outbox`
✓ CLI do plugin Hermes indexa repositórios em grafo de código determinístico com polling de status e registra para recall posterior — `integrations/hermes-agent/cognee_integration_hermes/cli.py` · `_run_index_repo`
✓ Integração de memória de chat tem módulos separados de consentimento, sanitizador e escopo de dataset — `integrations/chat-memory/cognee_integration_chat_memory/sanitizer.py` · `sanitizer`
✗ Plugin Claude Code tem livro-razão de injeção de contexto além do orçamento, para controlar quanto do contexto vem da memória — `integrations/claude-code/scripts/_injection_ledger.py` · `_injection_ledger`

### tracinehq/guard — garimpar

- Código: 172 arquivos, 127 KB; linguagens: py 23 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia do lexer fiel de bash para classificar risco de comando (34.1) e o mecanismo de corpus de bypass como teste de regressão hermético (34.2) são diretamente portáveis para o Rust do zylos, assim como as primitivas de leitura segura (F14.3 egress, 35.7 filtro de dados sensíveis). O formato de log de decisões versionado reforça o livro de evidências do F14.4. Não serve como código: é Python acoplado a hooks do Claude Code.
- Já no plano: 34.1, 34.2, 14.3, 14.4, 14.7, 35.7, 37.3 (conceitos cobertos; os mecanismos específicos — lexer bash e corpus — não)

✓ Lexer que lê comandos bash como o bash lê: estado de aspas, comentários, separadores, heredocs, substituições e expansão de palavras para caminhos, sem decidir nada (só fornece fatos aos hooks). — `src/guard/_bash_lex.py` · `_split_segments`
✓ Primitivas de leitura segura de caminhos fornecidos pelo usuário: detecção de streams/fifos, escopo cwd/temp, denylist de alvos sensíveis (~/.ssh, /etc, segredos de k8s) e open com O_NOFOLLOW + teto de bytes anti-TOCTOU. — `src/guard/_safe_io.py` · `safe_read_text_capped`
✓ Redação de segredos em tudo que vai para o log de decisões (chaves AWS, Anthropic, OpenAI, GitHub PAT, Stripe, JWT, PEM), tratando o próprio log como canal de vazamento. — `src/guard/_utils.py` · `_redact_secrets`
✓ Motor de corpus de fixtures JSONL que adjudica todo comando através de decide() em um processo só; bypass ou falso positivo novo vira linha permanente de regressão, com conflito de classificação rejeitado. — `src/guard/_corpus.py` · `append_row`
✓ Log de decisões JSONL com envelope schema-v1 versionado, leitor tolerante a linhas corrompidas e quarentena de registros com versão futura de schema. — `src/guard/cli.py` · `JsonlReader`
✓ Validador de comandos bash com decision log, registry de hooks (bash_command_validator, credential_check, protected_files, subagent_scope, agent_output_guard) instalável como plugin de Claude Code. — `src/guard/hooks/_registry.py` · `all_hook_ids`
✓ CLI somente-stdlib com subcomandos de observabilidade do próprio guard: status, healthcheck sintetizando payloads known-deny, noisy/silent por regra e trace por sessão. — `src/guard/cli.py` · `parse_since`
✗ Bateria extensa de testes adversariais reais (bypass de heredoc, red team de flags de admin, simetria de force-push, taxa de falsos positivos do corpus). — `tests/integration/test_heredoc_bypass.py` · `test_heredoc_bypass`

### trailofbits/skills — garimpar

- Código: 1660 arquivos, 97 KB; linguagens: py 141 arq., sh 53 arq., js 12 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike 4.0 International))
- Serve ao zylos: Os padrões de eval de skills (braço com/sem skill, canário de descoberta, taxas de disparo, contaminação) e a validação determinística de revisão de PR com cobertura partição do diff enriquecem os itens 37.12, 37.17 e 30.8 (skill avaliada no noturno). O modelo de evidência hashed do coordinator (runtime.py) reforça 35.1/32.3. As skills de auditoria de GitHub Actions (injeção via env, wildcard allowlists) alimentam o modelo de ameaças 26.1/32.9. Não há código Rust a copiar; é conteúdo e método.
- Já no plano: parcialmente: 37.12/37.17/30.8 cobrem skills e revisão verificada, mas não há nada sobre eval de taxa de disparo de skills nem sobre os vetores de injeção em CI (32.9 toca integridade)

✓ Runner de eval mede taxa de disparo de skills em sessões reais do Claude Code, com detector de chamada Skill, ordem deliberada de detecção antes da escada de status de saída, teto de turnos e artefatos de stdout/stderr preservados — `plugins/property-based-testing/evals-extra/run.sh` · `skill_invoked`
✓ Validador de runtime exige observações do host em diretório runtime/ próprio do coordenador, com hashes das evidências brutas e verificação de que agente lançado não herdou conversa (fork_turns == 'none') — `plugins/regression-hunt/scripts/runtime.py` · `agent_launch`
✓ Suite de eval compara braço com e sem skill (uplift), com canário que pergunta ao CLI quais skills ele enxerga, para não confundir isolamento quebrado com ausência de ganho — `plugins/writing-lean-proofs/evals/run.sh` · `check_skill_discovery`
✓ Ablação com/sem versão antiga do plugin, com graft neutro de casos para evitar contaminação por nomes de graders e scorecard final — `plugins/code-improver/evals/ablation/run.sh` · `scorecard`
✓ Script de CI valida que o marketplace inteiro instala e carrega no Claude Code, comparando plugins instalados e servidores MCP esperados vs. carregados — `.github/scripts/check_claude_loadability.py` · `expected_mcp_servers`
✓ Validação de carregamento dos mesmos plugins via app-server do Codex em JSON-RPC (initialize, plugin/list, plugin/read) conferindo skills e MCP — `.github/scripts/check_codex_loadability.py` · `read_rpc_message`
✓ Validação determinística (sem chamadas de modelo) do resultado de revisão de PR: cobertura partição completa do diff, severidades P1-P4, veredito consistente com findings — `.github/scripts/codex_review.py` · `validate`
✓ Analyzer real de constante-tempo multi-linguagem com testes sobre amostras vulneráveis em 13 linguagens — `plugins/constant-time-analysis/ct_analyzer/analyzer.py` · `analyzer`

### trailofbits/skills-curated — garimpar

- Código: 614 arquivos, 79 KB; linguagens: py 36 arq., java 6 arq., sh 5 arq., swift 3 arq., js 1 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC-BY-SA-4.0 (Attribution-ShareAlike 4.0 International) — viral para conteúdo; o reuso de código exige atribuição e licença equivalente)
- Serve ao zylos: O scanner scan_plugin.py é o ganho concreto: a lógica de detectar injeção/ofuscação/credenciais em skills e plugins importados complementa os itens 32.9 e 35.4 (que cobrem apenas assinatura/hash, não análise de conteúdo). O padrão de validação em CI (.github/workflows/validate.yml) também serve de referência para quarentena de skills (35.11). O restante é catálogo de skills específico de Claude Code, útil só como texto de referência.
- Já no plano: 32.9 (integridade de plugins/skills com SHA-256+OSV), 35.4 (assinatura Ed25519), 35.11 (quarentena de dependências no CI), 37.12 (skills completas) — mas a análise de conteúdo do scanner não está coberta

✓ Scanner determinístico que analisa arquivos de plugin em busca de truques de Unicode (bidi, zero-width, homóglifos), acesso a rede, comandos destrutivos, execução de código e payload ofuscado, com níveis BLOCK/WARN e códigos de saída 0/2/3 — `scripts/scan_plugin.py` · `check_unicode`
✓ Conversor que busca skills do catálogo openai/skills via gh CLI, aplica transformações de texto e gera plugins no formato Claude Code com frontmatter e plugin.json — `scripts/convert_openai_skills.py` · `transform_skill_md`
✓ Script que baixa árvores de diretórios do GitHub com proteção contra path traversal, rate limit e limites de profundidade/arquivos, emitindo manifesto JSON — `scripts/fetch_github_tree.py` · `write_tree`
✓ Skill de pesquisa nos últimos 30 dias com pipeline real Reddit+X, busca paralela com ThreadPoolExecutor, enriquecimento e fallbacks por entidade extraída — `plugins/last30days/scripts/last30days.py` · `_run_supplemental`
✓ Cache local em disco com chave SHA-256, TTL por mtime e cache separado de seleção de modelo por provedor — `plugins/last30days/scripts/lib/cache.py` · `load_cache_with_age`
✓ Hook de fim de turno que verifica conclusão de fases em task_plan.md (formato **Status:** ou [complete]) e reporta progresso — `plugins/planning-with-files/scripts/check-complete.sh` · `TOTAL`
✓ Catálogo curado de skills em Markdown (ffuf, ghidra-headless, humanizer) com scripts utilitários em shell e Java para exportação de Ghidra headless — `plugins/ghidra-headless/skills/ghidra-headless/scripts/ghidra-analyze.sh` · `ghidra-analyze.sh`

### triggerdotdev/trigger.dev — garimpar

- Código: 9286 arquivos, 152 KB; linguagens: ts 3187 arq., tsx 815 arq., mjs 25 arq., sh 20 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências de desenho para o zylos-channels (F15.8/35.10): verificação HMAC de webhook por provedor, deduplicação de entrega, sessão por thread, espelho de plano e aprovação de ferramenta pendente via botão no chat (casa com 37.19). O schemaToJsonSchema é um modelo para gerar esquemas de ferramentas a partir de tipos (30.5). Nada portável como código, pois é TypeScript/SaaS.
- Já no plano: 15.8, 27.2/27.16, 34.12, 37.19 cobrem canais, MCP e eventos externos; o mecanismo de espelho de plano/HITL por botão não tem item próprio

✓ Conector de canal Slack que verifica assinatura HMAC-SHA256 do webhook, faz handshake url_verification, deduplica por header de entrega e deriva uma sessão de agente por thread com template de chave — `packages/slack/src/index.ts` · `SLACK_VERIFIER`
✓ Conector Linear com verificação HMAC, guard de eventos de sessão de agente e chave de sessão por agentSession.id — `packages/linear/src/index.ts` · `LINEAR_VERIFIER`
✓ Ferramenta que o modelo chama para atualizar um plano/checklist renderizado na sessão do canal, substituída inteiramente a cada chamada — `packages/linear/src/index.ts` · `linearPlanTool`
✓ Renderização de interação para chamada de ferramenta pendente: botão Block Kit cujo clique resolve a chamada com o output, para HITL dentro do chat — `packages/slack/src/index.ts` · `SlackInteractionRenderer`
✓ Guardas de filtro declarativos sobre eventos de webhook para evitar laço do bot (bot_id == null) e admitir só eventos de sessão — `packages/slack/src/index.ts` · `SELF_MESSAGE_GUARD`
✓ Pacote de execução de Python que propaga contexto OTEL (TRACEPARENT) para subprocessos e registra spans com exitCode — `packages/python/src/index.ts` · `python`
✓ Conversão unificada de esquemas (Zod 3/4, Yup, ArkType, TypeBox, Effect) para JSON Schema Draft 7, para ferramentas de agente — `packages/schema-to-json/src/index.ts` · `schemaToJsonSchema`
✓ CLI com subcomandos mcp e install-mcp, além de skills, para servir e instalar MCP — `packages/cli-v3/src/cli/index.ts` · `configureMcpCommand`

### truong170201/work-unit-roadmap — garimpar

- Código: 55 arquivos, 113 KB; linguagens: py 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O mecanismo de extração/validação de grafo tipado de documentos Markdown (frontmatter + wikilinks, dependências entre fases, detecção de órfãs e de artefatos obsoletos) pode alimentar a memória wiki em três camadas (34.20) e o rastro visual/árvore de dependências do plano, e as regras de contrato com aprovação explícita de status ecoam o modelo de aprovação do F15. É Python e não Rust, então seria portado, não plugado.
- Já no plano: parcialmente: 34.20 (memória wiki), 22.x (RAG/fatiamento) e 37.12 (skills) cobrem memória e skills, mas nenhum item cobre grafo tipado de roadmap/documentos; os contratos de WU se aproximam de 37.13/31.x sem cobrir a validação

✓ Gera e atualiza arquivos de contrato de execução com unidades de trabalho (WorkUnit) parseadas de tabelas Markdown de fase, com regras não negociáveis e template de relatório — `skills/wur-guidelines/scripts/wur_contract.py` · `WorkUnit`
✓ Extrai grafo tipado (nodes/edges em JSONL, SQLite e GraphML) de páginas Markdown via frontmatter e wikilinks, com arestas depends_on/verifies/informs/parent — `skills/wur-guidelines/scripts/wur_graph_extract.py` · `build_edges`
✓ Linter de páginas do grafo: frontmatter obrigatório, tipos/estados válidos, wikilinks quebrados, páginas órfãs, artefatos de grafo obsoletos e limite de tamanho — `skills/wur-guidelines/scripts/wur_graph_lint.py` · `check_wikilinks`
✓ Consulta o grafo por BFS/vizinhos/arestas a partir de graph.sqlite com fallback para JSONL — `skills/wur-guidelines/scripts/wur_graph_query.py` · `GraphBackend`
✓ Verificador de consistência entre docs, comandos e scripts, com frases proibidas e trechos obrigatórios — `skills/wur-guidelines/scripts/wur_meta_consistency.py` · `run_checks`
✓ Estatísticas do wiki (contagem por tipo/estado, saúde de navegação, frescor do grafo) em formato humano ou JSON — `skills/wur-guidelines/scripts/wur_wiki_stats.py` · `wur_wiki_stats`
✗ Tem suíte de testes própria cobrindo contrato, ganchos git e scripts de grafo com fixtures — `tests/test_wur_graph_scripts.py` · `test_wur_graph_synthetic_comparison`

### tw93/waza — garimpar

- Código: 282 arquivos, 83 KB; linguagens: py 46 arq., sh 20 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As técnicas de governança de skills são reaproveitáveis nos itens 37.12 (skills completas) e 32.9/35.4 (integridade de plugins e skills): contrato de descrição com gatilhos aterrados, espelho byte-exato validado nas duas direções, geração de manifests de fonte única e bloqueio de 'curl \| sh' em docs. Não traz nada de runtime de agentes, gateway, MCP ou orquestração em si.
- Já no plano: 37.12, 37.13, 32.9, 35.4, 34.9

✓ Gera manifests de plugin/marketplace a partir de uma fonte única (VERSION + frontmatter dos SKILL.md) e valida com modo --check que compara bytes gerados vs. commitados — `scripts/build_metadata.py` · `build_marketplace`
✓ Valida descrições de skills com contrato acionável: comprimento entre 40 e 500, frase 'Use when', cláusula 'Not for', sem CJK na descrição pública — `scripts/checks_content.py` · `check_description_conformance`
✓ Detecta instruções adversariais literais (ex.: 'ignore prior instructions') em Markdown que entra no contexto do modelo, para não disparar classificadores do provedor — `scripts/checks_content.py` · `check_context_classifier_literals`
✓ Compara espelho de plugin (plugins/waza/skills) byte a byte com a origem, nas duas direções, marcando arquivo extra sem contraparte como obsoleto — `scripts/checks_distribution.py` · `check_codex_plugin_mirror`
✓ Valida que frases de gatilho entre aspas na tabela de roteamento existem no campo when_to_use do skill correspondente (gatilhos aterrados) — `scripts/checks_routing.py` · `check_waza_routing_triggers`
✓ Rejeita em Markdown público exemplos de curl baixado direto para shell, reutilizando o detector pipes_download_to_shell — `scripts/check_safe_install_docs.py` · `unsafe_examples`
✓ Checagem anti-drift que garante que RESOLVER.md e o dispatcher referenciam exatamente o mesmo conjunto de skills existentes em skills/*/SKILL.md — `scripts/check_routing_drift.py` · `skill_ref_diff`
✓ Empacota skills em zip com allowlist padrão-negado (packaging.allowlist) e validação pós-empacotamento do arquivo — `scripts/package-skill.sh` · `validate_package.py`

### tykisgod/quick-question — garimpar

- Código: 326 arquivos, 80 KB; linguagens: sh 65 arq., py 51 arq., cs 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias valem para o F27A/F30: registro de ferramentas com CommandDescriptor (esquema JSON + isWrite + exemplos) alimentando 'describe-commands'/enriquecimento de esquema MCP; batch com referências '$N' a resultados anteriores (mesma essência do code mode); descoberta de servidor via porta determinística por hash do projeto gravada em arquivo, útil para o daemon/gateway encontrarem serviços. O fluxo de compile gate com status em arquivo (F37.18) também é referência.
- Já no plano: 27.1, 27.2, 27.4, 27.24, 30.4, 37.18

✓ Registro estático de comandos com esquemas JSON por comando e endpoint 'describe-commands' que enriquece o esquema MCP — `packages/com.tyk.tykit/Editor/CommandRegistry.cs` · `CommandDescriptor`
✓ Despacho de comandos via JSON com tratamento de erro e resposta uniforme {success,data,error} — `packages/com.tyk.tykit/Editor/CommandRegistry.cs` · `Execute`
✓ Execução em lote de comandos com substituição de referências '$N' para instanceIds retornados por comandos anteriores — `packages/com.tyk.tykit/Editor/CommandRegistry.cs` · `ExecuteBatch`
✓ Servidor HTTP dentro do editor Unity com porta determinística por hash FNV-1a do caminho do projeto (faixa 8090-8153) gravada em Temp/tykit.json para descoberta pelo cliente MCP — `packages/com.tyk.tykit/Editor/TykitServer.cs` · `GetPreferredPort`
✓ Fila de requisições processada no main thread do editor com heartbeat e diagnóstico de main thread bloqueado no /health — `packages/com.tyk.tykit/Editor/TykitServer.cs` · `ProcessQueue`
✓ Monitor de compilação que escreve estado (compiling/success/failed + erros do console) em Temp/compile_status.json e aceita gatilho de refresh por arquivo — `packages/com.tyk.tykit/Editor/CompileWatcher.cs` · `WriteStatus`
✓ Substituição de Input do Unity para simulação remota de eixo/teclas controlada por comandos HTTP, com limpeza por frame — `packages/com.tyk.tykit/Runtime/SimulatedInput.cs` · `SetAxis`
✓ Bootstrap que registra os comandos de 11 categorias do editor (hierarquia, assets, testes, screenshots etc.) — `packages/com.tyk.tykit/Editor/TykitBootstrap.cs` · `EnsureCommandsRegistered`

### ukgovernmentbeis/inspect_ai — garimpar

- Código: 2501 arquivos, 425 KB; linguagens: py 964 arq., sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho para o servidor de controle do daemon/gateway (pausa por modelo, cancelamento de chamada de ferramenta, keep-alive com latch), para a autenticação de socket local por UID do par e para a semântica de retentativa que semeia o log da tentativa anterior. Os itens ACP e aprovação do plano já cobrem o restante.
- Já no plano: 27.15-27.28 (ACP), 14.1-14.9 (governança), 15.x (aprovação), 17.x (sandbox), 37.5 (checkpoints)

✓ Servidor de controle HTTP embutido no processo de avaliação, com sockets AF_UNIX, verificação de UID do par (SO_PEERCRED) e endpoints de cancelamento, requeue, scoring provisório e pausa/retomada por tarefa/modelo/processo — `src/inspect_ai/_control/server.py` · `CtlServerConfig`
✓ Lógica de keep-alive com latch last-write-wins que permite estacionar o processo após o fim da avaliação via POST /keep e POST /release — `src/inspect_ai/_control/server.py` · `request_keep_alive`
✓ Servidor de transporte ACP (JSON-RPC 2.0) com bind em socket UNIX ou TCP loopback, arquivo de descoberta por PID e desligamento gracioso por conexão — `src/inspect_ai/agent/_acp/server.py` · `AcpServer`
✓ Execução de avaliação com fila de tarefas, dispatcher, sandbox gerenciado incrementalmente por tentativa e políticas de aprovação/revisão configuráveis — `src/inspect_ai/_eval/run.py` · `eval_run`
✓ Mecânica de retentativa de amostras que semeia o log novo a partir do log anterior, classificando registros como limpos, com erro ou invalidados, e retomada por checkpoints — `src/inspect_ai/_eval/task/run.py` · `SeedSource`
✓ TUI em Textual com abas de tarefas, amostras em execução, console e scan, com suspensão compartilhada do terminal durante blocos — `src/inspect_ai/_display/textual/app.py` · `TaskScreenApp`
✓ CLI com subcomandos que incluem acp, ctl, sandbox, score, view e trace, ligados ao mesmo binário inspect — `src/inspect_ai/_cli/main.py` · `acp_command`

### thinkany-ai/termany — descartar

- Código: 638 arquivos, 220 KB; linguagens: ts 230 arq., tsx 60 arq., mjs 6 arq., rs 3 arq., sh 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Pouco: o zylos é Rust e já cobre ACP como agente/cliente (27.15-27.28), agentes externos CLI (27.8-27.14) e desktop Tauri (F19). A única ideia tangencial é o rastreamento de cwd via OSC 7 no Windows e o guard de versão entre app e backend, ambos detalhes operacionais pequenos.
- Já no plano: F19 (app desktop Tauri), 27.8-27.16/27.20-27.28 (agentes externos e ACP), 37.13 (subagentes), 20.x (daemon/serviço)

✓ Servidor PTY em Node: uma conexão WebSocket por sessão de shell, spawn de terminal via node-pty, com hook OSC 7 no PowerShell do Windows para rastrear o cwd — `apps/server/src/index.ts` · `trackOscCwd`
✓ App Tauri que lança e monitora o servidor Node embutido como processo filho, com limite de reinícios e verificação de versão/build-id do servidor antes de reusar — `apps/desktop/src-tauri/src/lib.rs` · `existing_server_matches`
✓ Runtime ACP que gerencia sessões de agentes externos (prompt, permissões, encerramento de runtimes) — `apps/server/src/acpRuntime.ts` · `promptAcpRuntime`
✓ Pontes P2P/relay (nex) com SDK isomórfico para browser e Node: identidade por chave pública, pareamento, encaminhamento TCP — `packages/nex-sdk/src/node/index.ts` · `NexHost`
✓ Cloud que só faz proxy: login OAuth com proteção CSRF de estado e rejeição de requisições cross-site, tunelando HTTP/WebSocket para o dispositivo do usuário — `apps/cloud/src/index.ts` · `SessionSealer`
✓ Catálogo de agentes CLI externos (claude, codex, cursor etc.) com detecção de executável e retomada de sessões gravadas — `apps/server/src/agentCatalog.ts` · `agentForProcess`
✓ Handoff de agente: digitar prompt no PTY quando o agente ficar pronto, briefing escrito em arquivo, planejamento de handoff entre agentes — `apps/server/src/agentHandoff.ts` · `planHandoff`
✓ Frontend web em React com abas, splits de painéis e navegação direcional por geometria renderizada — `apps/web/src/App.tsx` · `paneInDirection`

### tiga-labs/tiga-gtm — descartar

- Código: 44 arquivos, 21 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que monta um fluxo de vendas via API REST do Tiga com curl e Python, criando sequência com passos de enriquecimento e sinais — `skills/flow-builder/scripts/build_agent_flow.sh` · `add_step`
✓ Script bash que importa reatores de post do LinkedIn via endpoint assíncrono e faz polling da contagem da lista até estabilizar — `skills/list-building/scripts/import_post_reactors.sh` · `submit`
✓ Script bash que consulta métricas de engajamento (open, click, reply) paginadas e exporta CSV, opcionalmente criando lista de pessoas — `skills/sequence-runner/scripts/engaged_people.sh` · `person_ids`
✓ Autenticação feita por cabeçalho X-Tiga-Auth com chave de API; integração com HubSpot via proxy OAuth do serviço — `skills/flow-builder/scripts/build_agent_flow.sh` · `api`
✗ Skills são documentos Markdown com referências de API, sem código executável — `skills/signals/references/api-reference.md` · `api-reference.md`
✗ Empacotado como plugin do Claude Code (marketplace), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`

### tigrisdata/tigris-agents-plugins — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código (linguagens: nenhuma); é só documentação e manifestos de plugin — `README.md` · `tigris-sdk-patterns.mdc`
✗ Skills são arquivos Markdown documentais sobre a plataforma Tigris (buckets, objetos, IAM, chaves de acesso, autenticação), não implementação — `skills/tigris-authentication/SKILL.md` · `skills/tigris-objects`
✗ Contém apenas um agente declarativo em Markdown para a Tigris, sem lógica executável — `agents/tigris-storage-agent.md` · `agents/tigris-storage-agent.md`
✗ Regras de padrões do SDK e de segurança da Tigris em formato .mdc (cursor rules), sem mecanismo — `rules/tigris-sdk-patterns.mdc` · `rules/tigris-security.mdc`
✗ Manifestos de distribuição como plugin para Claude Code e Cursor, sem motor nem runtime próprios — `assets/logo.svg` · `.claude-plugin/marketplace.json`

### timbenniks/contentstack-vibe-docs — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é só documentação: 29 arquivos, todos Markdown/JSON, com zero bytes de código em qualquer linguagem de programação — `README.md` · `contentstack-vibe-docs`
✓ Regras são instruções para o cursor de agente, não código de runtime — `rules/contentstack.mdc` · `contentstack`
✓ Sem arquivo de licença e sem código-fonte — nada a assimilar tecnicamente — `AGENTS.md` · `agents`
✗ Define um plugin/skill de documentação para agentes Claude, com arquivos de plugin em três formatos de editor — `.claude-plugin/plugin.json` · `plugin`
✗ Skill empacotada como SKILL.md com referências estáticas de API, sem qualquer lógica de execução — `skills/contentstack-vibe-docs/SKILL.md` · `contentstack-vibe-docs`
✗ Referências são notas de API de um CMS específico (Contentstack), não mecanismos de agente/orquestração — `references/api/content-management-api.md` · `content-management-api`
✗ Cobre SDKs e frameworks de terceiros (Next.js, Gatsby, Nuxt) apenas como documentação de integração de CMS — `references/frameworks/nextjs.md` · `nextjs`

### tinyfish-io/tinyfish-cookbook — descartar

- Código: 1449 arquivos, 32 KB; linguagens: tsx 519 arq., ts 319 arq., mjs 38 arq., js 37 arq., py 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend FastAPI que só roteia chamadas à API do TinyFish e OpenAI, com handlers de exceção e SSE de pipeline — `AABW_Vietnam_Hackathon_Samples/finsight/api/index.py` · `query_intelligence_stream`
✓ Orquestrador TypeScript que lança um agente TinyFish por resultado de busca via SDK @tiny-fish/sdk — `code-reference-finder/src/lib/orchestrator.ts` · `runPipeline`
✓ Tipos de domínio de demo de QA com navegador, sem lógica de agente no repositório — `fast-qa/types/index.ts` · `TestRun`
✓ Tipos para demo de comparação de preços de concorrentes (scraping, SSE) — `competitor-analysis/types/index.ts` · `CompetitorPricing`
✓ Demo de geração de skills de documentação scrapada, persistindo em localStorage — `tinyskills/types/index.ts` · `GeneratedSkill`
✓ Demos Python com cliente TinyFish e pipeline de análise — `AABW_Vietnam_Hackathon_Samples/finsight/api/services/tinyfish_client.py` · `tinyfish_client`
✓ Demo de caça a menor preço por varejista usando agente de navegador do TinyFish — `lego-hunter/types/index.ts` · `RetailerStatus`
✗ Aplicações Next.js de hackathon com agentes em lib/orchestrate.ts dedicados a cada vertical — `AABW_Vietnam_Hackathon_Samples/fareguard/lib/orchestrate.ts` · `orchestrate`

### togethercomputer/skills — descartar

- Código: 110 arquivos, 40 KB; linguagens: py 34 arq., ts 14 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada. É conteúdo de skill específico da API de um provedor (Together AI) com tooling de empacotamento para Claude/Cursor; o formato SKILL.md + frontmatter já é ideia conhecida e o item 37.12 do plano cobre skills completas, e o 34.8 cobre skill gerada a partir de --help.
- Já no plano: 37.12 (skills completas), 34.8 (skill gerada de CLI), 32.9/35.4 (integridade de skills/plugins)

✓ Gera AGENTS.md e a tabela de skills do README a partir do frontmatter YAML dos SKILL.md, com modo --check para CI — `scripts/generate_agents.py` · `collect_skills`
✓ Valida estrutura de diretórios de skill: frontmatter, kebab-case, links de markdown que apontem para arquivos existentes em references/ e scripts/ — `scripts/quick_validate.py` · `validate_skill`
✓ Checagens de qualidade: limite de linhas de SKILL.md/references, drift de contagem de linhas nos menus dos guias de domínio, conjunto de evals de gatilho com positivos e negativos — `scripts/quality_check.py` · `validate_domain_menus`
✓ Orquestra a geração de artefatos derivados (AGENTS.md, manifests do Cursor) e roda validação e quality check em CI — `scripts/publish.sh` · `CHECK_FLAG`
✓ Gera o manifest do plugin Cursor a partir do plugin.json do Claude adicionando apenas skills_directory — `scripts/generate_cursor_plugin.py` · `generate`
✓ Exemplo de STT em tempo real que abre WebSocket para a API da Together e envia chunks de PCM em base64 — `skills/together-ai/scripts/audio/stt_realtime.py` · `stream_audio`
✓ Exemplos de transcrição/tradução/diarização com o SDK together — `skills/together-ai/scripts/audio/stt_transcribe.py` · `diarize`
✗ Conteúdo é essencialmente documentação de domínio (Markdown de APIs) para o roteador da skill — `skills/together-ai/domains/sandboxes.md` · `não aplicável`

### tombelieber/claude-backup — descartar

- Código: 12 arquivos, 65 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um utilitário pessoal de backup de sessões do Claude Code em bash, macOS-only, sem mecanismo reaproveitável para gateway, agentes, memória ou cockpit do zylos; conceitos como sessões portáteis/export já estão cobertos pelo item 37.21.
- Já no plano: parcialmente coberto por 37.21 (sessões portáteis, exportar, retomar em outra máquina); backup/restauração de dados já em 18.4

✓ CLI bash com subcomandos init/sync/status/restore/export-config/import-config que faz backup de ~/.claude/projects e config para um repositório git (local, git ou GitHub via gh) — `cli.sh` · `cmd_init`
✓ Sincroniza itens de configuração definidos (settings.json, CLAUDE.md, agents, hooks, skills, rules) e retorna contagem de arquivos — `cli.sh` · `sync_config`
✓ Exclui padrões sensíveis hardcoded (.credentials.json, .encryption_key) do backup — `cli.sh` · `SENSITIVE_PATTERNS`
✓ Agendamento de backup no macOS gerando plist de launchd com frequências daily/6h/hourly via launchctl bootstrap — `cli.sh` · `schedule_launchd`
✓ Gera o XML do plist com StartCalendarInterval/StartInterval conforme a frequência escolhida — `cli.sh` · `generate_plist`
✓ Saída estruturada em JSON opcional (flag --json) para scripts/agentes, com escape de strings via python3 — `cli.sh` · `json_escape`
✓ Estrutura de backup com diretórios por máquina (machines/<slug>/projects) para restauração multi-dispositivo — `cli.sh` · `machine_slug`
✓ Teste de shell para sincronização de skills — `test/skill-sync.sh` · `skill-sync`

### tomyan/claude-skill-hubcap — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 4 arquivos, todos documentação ou manifest, sem bytes de código em nenhuma linguagem — `README.md` · `hubcap`
✓ Único conteúdo funcional é a definição de uma skill em Markdown — `skills/hubcap/SKILL.md` · `hubcap`
✗ Empacotado como plugin do Claude Code, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`

### tonypk/boss-ai-agent-claude-plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em linguagem de programação; todos os 21 arquivos são Markdown ou JSON de configuração — `README.md` · `boss-ai-agent`
✓ Declaração do plugin do Claude Code com metadados e lista de comandos, sem implementação executável — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração MCP que aponta o agente como servidor externo, apenas ponto de entrada declarado — `.mcp.json` · `mcpServers`
✓ Hooks declarados em JSON que disparam comandos do plugin, sem lógica própria — `hooks/hooks.json` · `hooks`
✓ Definições de subagentes do Claude Code em Markdown puro (scanner do GitHub, análise de sentimento), sem implementação — `agents/github-scanner.md` · `github-scanner`
✓ Comandos de prompt em Markdown (briefing, chase, mentor, patrol), sem código que possa ser integrado — `commands/briefing.md` · `briefing`
✗ Skill em Markdown descrevendo comportamento de agente de gestão (briefing, 1on1, patrol), conteúdo textual apenas — `skills/boss-ai-agent/SKILL.md` · `SKILL`
✗ Sem arquivo de licença em todo o repositório — `settings.json` · `settings`

### tootallnate/node-agent-base — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório lista um único arquivo, README.md, sem qualquer diretório ou código-fonte — `README.md` · `README.md`
✗ O resumo indica 0 KB de código e nenhuma linguagem com bytes de código, confirmando ausência de implementação — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório, impossibilitando avaliação de uso legal — `README.md` · `README.md`

### tootallnate/node-http-proxy-agent — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore do repositório contém apenas o arquivo README.md, sem nenhum fonte — `README.md` · `(nenhum símbolo de código presente no trecho)`
✗ Resumo indica 1 arquivo, 0 KB de tamanho e nenhuma linguagem com bytes de código — `README.md` · `(nenhum símbolo de código presente no trecho)`
✗ Não há trechos de arquivos centrais nem funções/estruturas identificáveis — `README.md` · `(nenhum símbolo de código presente no trecho)`
✗ Não há arquivo de licença no repositório conforme o resumo — `README.md` · `(nenhum símbolo de código presente no trecho)`

### tootallnate/node-https-proxy-agent — descartar

- Código: 204 arquivos, 40 KB; linguagens: ts 44 arq., mjs 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (subpacotes têm LICENSE próprio))
- Serve ao zylos: nada — é código Node/TypeScript para clientes HTTP atrás de proxies corporativos; o zylos é Rust e não tem lacuna de saída HTTP por proxy no plano.
- Já no plano: não (28.7 http.requisitar cobre ferramenta HTTP simples; nada de proxy CONNECT/PAC)

✓ Classe abstrata que estende http.Agent e conecta via callback assíncrono retornando um Duplex/socket — `packages/agent-base/src/index.ts` · `Agent`
✓ Agente que faz túnel CONNECT para proxy HTTPS, incluindo retry de autenticação após resposta 407 — `packages/https-proxy-agent/src/index.ts` · `HttpsProxyAgent`
✓ Agente de proxy HTTP que injeta Proxy-Authorization e reescreve req.path para URL absoluta — `packages/http-proxy-agent/src/index.ts` · `HttpProxyAgent`
✓ Agente que resolve arquivo PAC (FindProxyForURL) com QuickJS em WASM e escolhe SOCKS/HTTP/DIRECT — `packages/pac-proxy-agent/src/index.ts` · `PacProxyAgent`
✓ Compilador que transforma código JS de PAC em função assíncrona com sandbox de funções permitidas — `packages/pac-resolver/src/index.ts` · `createPacResolver`
✓ Autenticação Negotiate/SPNEGO em proxy delegada ao pacote opcional 'kerberos' — `packages/negotiate/src/index.ts` · `createNegotiateAuth`
✓ Função que busca conteúdo de URI por protocolo (data, file, ftp, http, https) retornando stream — `packages/get-uri/src/index.ts` · `getUri`
✓ Parser da resposta CONNECT do proxy que retorna statusCode, headers e bytes excedentes em buffer — `packages/https-proxy-agent/src/parse-proxy-response.ts` · `parseProxyResponse`

### tootallnate/node-pac-proxy-agent — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório tem um único arquivo, README.md, e nenhuma linguagem de programação com bytes de código — `README.md` · `nenhum`
✗ O resumo indica explicitamente que nenhum arquivo de código foi encontrado, sem trechos centrais para análise — `README.md` · `nenhum`
✗ Não há arquivo de licença no repositório — `README.md` · `nenhum`

### tootallnate/node-socks-proxy-agent — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore de arquivos contém apenas o README.md, nenhum arquivo de código — `README.md` · `README`
✗ O resumo declara tamanho de 0 KB e nenhuma linguagem em bytes de código — `README.md` · `README`
✗ A seção de trechos dos arquivos centrais diz que não há arquivo de código encontrado, então não é possível citar função, struct ou classe literal — `README.md` · `README`
✗ Não há arquivo de licença no repositório, impedindo qualquer uso com segurança jurídica — `README.md` · `README`
✗ Não há mecanismo concreto (conexão SOCKS, agente HTTP, túnel) demonstrado em código, apenas documentação — `README.md` · `README`

### topoteretes/cognee-community — descartar

- Código: 869 arquivos, 28 KB; linguagens: py 222 arq., js 6 arq., ts 2 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é código Python acoplado às interfaces do cognee (GraphDBInterface/VectorDBInterface). O único padrão com valor conceitual é a suíte de contratos que testa adaptadores offline contra as formas de chamada do núcleo, mas o zylos já define suas próprias traits (Executor, AgenteExterno).
- Já no plano: não (RAG/adaptadores de banco já cobertos por F22 itens 22.1-22.3; contratos de adaptador não se aplicam ao plano)

✓ Pacotes de conector para dezenas de serviços SaaS (Apollo, Asana, Notion, Gmail, Dropbox etc.), cada um com testes próprios — `packages/connector/evernote/tests/test_evernote_ingestion.py` · `test_evernote_ingestion`
✓ Suíte de contratos offline que valida adaptadores de grafo contra as assinaturas que o cognee chama — `packages/shared/contract_suite/graph_contract.py` · `assert_graph_contract`
✓ Suíte de contratos offline para adaptadores de vetor, verificando métodos obrigatórios e kwargs de fábrica — `packages/shared/contract_suite/vector_contract.py` · `assert_vector_contract`
✓ Fake de motor de embedding determinístico (SHA-256) para testes sem rede — `packages/shared/contract_suite/fakes.py` · `FakeEmbeddingEngine`
✓ Adaptador de grafo NetworkX registrado como plugin do cognee — `packages/graph/networkx/example.py` · `register`
✓ Demo experimental com frontend React chamando APIs de preview/aprovação/visualização de grafo — `experimental/dlt_demo/frontend/app.js` · `approvePreview`
✓ Script de teste do adaptador TurboPuffer com modos contract/integration/e2e — `packages/graph/turbopuffer/run_tests.sh` · `run_tests.sh`

### tornikegomareli/uikit-agent-skill — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É documentação de UIKit/Swift para agentes de UI em iOS, sem relação com Rust, gateway, sandbox, MCP ou orquestração do zylos.
- Já no plano: não

✓ Repositório sem bytes de código: 18 arquivos, todos Markdown, YAML e JSON, nenhuma linguagem de programação detectada — `README.md` · `uikit-agent-skill`
✓ Skill única de UI Kit com instruções em Markdown para agentes — `uikit-max/SKILL.md` · `uikit-max`
✗ Estrutura de plugin do Claude Code apenas com manifesto, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de agente OpenAI em YAML, sem código executável — `uikit-max/agents/openai.yaml` · `openai.yaml`
✗ Arquivos de referência só de documentação sobre UIKit (views, navegação, desempenho etc.) — `uikit-max/references/views.md` · `views.md`
✗ Licença MIT presente, mas não mitiga a ausência de código — `LICENSE` · `LICENSE`

### trackian/claude-plugin — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição de agente em Markdown puro, não implementação — `agents/marketing-analyst.md` · `marketing-analyst`
✓ Comandos são prompts de análise de anúncios (auditoria, funil, keywords), nada de orquestração de agentes — `commands/ads-audit.md` · `ads-audit`
✓ Configuração MCP apenas como apontamento no JSON, sem servidor implementado — `.mcp.json` · `mcpServers`
✗ O repositório é um plugin de marketplace do Claude composto apenas por arquivos .md de comandos de marketing, sem código em nenhuma linguagem — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skills em SKILL.md são instruções textuais, sem mecanismo reaproveitável — `skills/trackian/SKILL.md` · `SKILL`

### trailofbits/buttercup — descartar

- Código: 667 arquivos, 84 KB; linguagens: py 185 arq., sh 26 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada — é um sistema monolítico de fuzzing orientado a encontrar e corrigir vulnerabilidades em C, com infraestrutura própria de Redis/Kubernetes; não oferece mecanismo de agentes, gateway, MCP ou memória que o plano não cubra melhor
- Já no plano: não

✓ Orquestrador de fuzzing consome fila Redis de builds e empurra harnesses ponderados via ReliableQueue/HarnessWeights — `fuzzer/src/buttercup/fuzzing_infra/orchestrator.py` · `HarnessWeights`
✓ Servidor de tarefas FastAPI com auth HTTP Basic e tokens com hash Argon2id — `orchestrator/src/buttercup/orchestrator/task_server/server.py` · `check_auth`
✓ API de competição salva artefatos (patches, POVs, SARIF) em diretórios por tarefa — `orchestrator/src/buttercup/orchestrator/ui/competition_api/main.py` · `save_artifact`
✓ Store de SARIF apoiada em Redis para broadcast de resultados de análise — `common/src/buttercup/common/sarif_store.py` · `SARIFStore`
✓ Fila confiável sobre Redis com grupos de consumidores e ack de itens — `common/src/buttercup/common/queues.py` · `ReliableQueue`
✓ Runner do fuzzer reproduz crashes em ambiente temporário controlado — `fuzzer_runner/src/buttercup/fuzzer_runner/runner.py` · `runner`
✓ Coordenação de deploy é Kubernetes/Helm/Terraform (AKS/minikube), não biblioteca reaproveitável — `deployment/crs-architecture.sh` · `up`
✗ Bot de cobertura monitora corpus e builds dos alvos de fuzzing — `fuzzer/src/buttercup/fuzzing_infra/coverage_bot.py` · `coverage_bot`

### trailofbits/claude-code-config — descartar

- Código: 17 arquivos, 8 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: os ganchos de antes/depois de ferramenta e auditoria de mutações já são cobertos de forma mais profunda pelos itens 37.3 e 14.4/14.6 (livro de evidências e rastro) do plano; o statusline é cosmético e o restante é documentação de prompts.
- Já no plano: 37.3 (ganchos do laço do agente), 14.4/14.6 (evidências e rastro), 37.4 (modos de permissão), 37.22 (barra de status)

✓ Hook PreToolUse que bloqueia `npm` quando o projeto usa pnpm, lendo o comando via jq do stdin — `hooks/enforce-package-manager.sh` · `CMD`
✓ Hook PostToolUse que registra operações de escrita do GAM em JSONL, filtrando verbos de leitura por regex — `hooks/log-gam.sh` · `WRITE_PATTERN`
✓ Statusline de duas linhas com barra de progresso de contexto, custo e duração, lendo JSON do stdin do Claude Code — `scripts/statusline.sh` · `progress_bar`
✓ Apenas 3 arquivos shell em ~17 arquivos, total de 8 KB; não há crate, testes nem Cargo.toml — `settings.json` · `settings.json`
✗ Repositório é predominantemente documentação de configuração (comandos slash, regras por linguagem), não código de runtime — `rules/rust.md` · `rules/rust.md`

### tray-tecnologia/tray-api-claude-plugin — descartar

- Código: 521 arquivos, 56 KB; linguagens: mjs 23 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (temas afins já cobertos: servidor MCP 27.1-27.6, skills completas 37.12, busca BM25/FTS5 22.3, integridade de skills/plugins 32.9/35.4)

✓ Servidor MCP em Node que expõe duas ferramentas (tray.search_docs e tray.validate) via stdio usando o SDK oficial @modelcontextprotocol — `mcp/server.mjs` · `createServer`
✓ Descoberta e carga em memória dos schemas JSON das skills, com erro explícito em colisão de nomes — `mcp/lib/load-schemas.mjs` · `findAllSchemas`
✓ Ferramenta MCP de busca BM25 na documentação da Tray, com índice memoizado, cache com TTL e modo offline com erro OFFLINE_NO_CACHE — `mcp/tools/search-docs.mjs` · `handleSearchDocs`
✓ Linter que restringe schemas de skills a um subset de keywords JSON Schema (rejeita oneOf, $ref, items etc.) — `scripts/lint-schemas.mjs` · `lintSchema`
✓ Linter de SKILL.md que valida bloco MANDATORY único, ordem de seções e literais obrigatórios por regras R1-R7 — `scripts/lint-skills.mjs` · `lintSkill`
✓ Smoke test de ~14 seções que valida manifests JSON, frontmatter de skills/agents/commands e payloads válidos/inválidos dos validadores — `scripts/smoke-test.js` · `getFrontmatter`
✓ Script de desinstalação do plugin que limpa registros do Claude/Codex, caches, clones e submódulos com proteção de caminho preservado — `scripts/cleanup-plugin-installations.sh` · `safe_rm`

### trivial-corp/agents — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore só contém configs de plugin/agentes e docs; nenhuma linguagem com bytes de código é reportada — `plugin.json` · `plugin.json não é código; o sumário lista 'Linguagens (bytes de código): nenhuma'`
✗ Arquivo de skill em Markdown, não implementação — `skills/hotel-booking/SKILL.md` · `SKILL.md`
✗ Configs de marketplace/servidor para Catálogo do Claude e Glama, conteúdo declarativo — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Config MCP apontando para servidor externo, sem implementação no repo — `.mcp.json` · `.mcp.json`
✗ Manifest de instalação para instaladores de agentes, sem código — `llms-install.md` · `llms-install.md`
✗ Único workflow é release/publicação, sem lógica de agentes — `.github/workflows/release.yml` · `release.yml`

### tronmongoose/agent.carryall_plugin — descartar

- Código: 10 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia (envelope assinado Ed25519 com escopos mínimos e TTL para autoridade de agente) já é coberta pelo item 35.4 do plano; não há código reaproveitável, apenas uma demo cuja implementação não está no repositório.
- Já no plano: 35.4 (assinatura Ed25519 de plugins/skills, anti-replay), conceito relacionado a F15/F16 (aprovação e isolamento por tenant)

✓ Demo importa os mecanismos de um módulo `authority_runtime` que não existe na árvore do repositório (nenhum fonte de implementação presente) — `demo.py` · `authority_runtime`
✓ Gera pares de chaves Ed25519 para ligar envelopes de autorização à identidade do agente — `demo.py` · `generate_key_pair`
✓ Ponto de decisão de política determinístico (sem LLM) que concede escopos mínimos a partir de atributos de intenção — `demo.py` · `PolicyDecisionPoint`
✓ Cria envelope assinado com escopos, recursos, TTL e assinatura Ed25519 — `demo.py` · `create_simple_envelope`
✓ Backend em memória que valida acesso por escopo e sensibilidade do documento, com decisão allow/deny e motivo — `demo.py` · `MemoryBackend`
✗ O artefato é um plugin/skill de marketplace do Claude com SKILL.md e manifestos, não uma biblioteca utilizável — `skills/carryall-policy/SKILL.md` · `SKILL.md`

### truenorth-lj/adaptive-agent-skill — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre skills com mais profundidade em 37.12 e 32.6, tornando este repositório redundante)

✗ Árvore contém apenas 9 arquivos, todos JSON, markdown e um template; bytes de código de linguagem: nenhuma — `meta.json` · `não há símbolos de código (nenhum arquivo de código encontrado no resumo)`
✗ É um plugin do Claude Code, definido por manifesto de plugin, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json (arquivo de manifesto, sem código)`
✗ Definições de skills em markdown (build-user-profile e skill-review), ou seja, prompts/documentos, não implementações — `skills/build-user-profile/SKILL.md` · `SKILL.md (documento, sem função/struct)`
✗ Template de documento de saída (perfil de usuário) em markdown, conteúdo estático — `templates/user_profile.md` · `user_profile.md (template textual)`
✗ Instruções em CLAUDE.md e README.md apenas, sem fonte Rust/Python/JS em nenhum caminho — `README.md` · `não há funções/structs; só documentação`

### truongpx396/learn-harness-engineering-by-building-mini-claude-code — descartar

- Código: 143 arquivos, 39 KB; linguagens: tsx 42 arq., py 19 arq., ts 10 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.1-37.4 (laço/harness), 37.12 (skills progressivas), 37.13 (subagentes), 35.8 (contexto/compactação), 34.19 (protocolo de sessão), 34.22 (planejador/executador), F30 (code mode)

✓ Laço de agente didático: while com tool_use, executa ferramenta bash via subprocess e devolve tool_result ao modelo — `agents/s01_agent_loop.py` · `agent_loop`
✓ Mapa de despacho de ferramentas bash/read_file/write_file/edit_file com bloqueio ingênuo de comandos perigosos por lista de strings — `agents/s02_tool_use.py` · `TOOL_HANDLERS`
✓ Gerenciador de todos com validação (um único in_progress) e lembrete injetado no histórico após 3 rodadas sem atualização — `agents/s03_todo_write.py` · `TodoManager`
✓ Subagente com contexto novo (messages=[]) que retorna só o resumo final ao pai, com teto de 30 iterações — `agents/s04_subagent.py` · `run_subagent`
✓ Carregamento de skills em duas camadas: nomes/descrições no system prompt e corpo completo via ferramenta load_skill lendo SKILL.md com frontmatter YAML — `agents/s05_skill_loading.py` · `SkillLoader`
✓ Logger JSONL por sessão de cada turno do LLM com lock de thread e métricas de tokens — `agents/chat_logger.py` · `ChatLogger`
✓ Site Next.js de visualização das lições (simulador do laço, diagramas, i18n en/ja/zh), não é produto — `web/src/components/visualizations/index.tsx` · `SessionVisualization`
✓ Bloqueio de comandos perigosos por substring ("rm -rf /", "sudo") e caminho confinado ao diretório de trabalho com is_relative_to — `agents/s02_tool_use.py` · `safe_path`

### tryflint/claude-code-plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código fonte; a seção de trechos diz 'nenhum arquivo de código encontrado' — `README.md` · `(não há símbolos — ausência de código)`
✗ Único arquivo de conteúdo além de docs é uma skill em Markdown, sem implementação — `skills/edit-site/SKILL.md` · `SKILL.md`
✗ Manifestos de plugin duplicados para vários clientes (Claude, Cursor, Antigravity, Grok) sem lógica associada — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configurações MCP são apenas arquivos de configuração JSON, não servidor/cliente MCP implementado — `mcp.json` · `mcp.json`
✗ Automação de release via release-please apenas, sem código a ser versionado — `release-please-config.json` · `release-please-config.json`
✗ Licença MIT presente, mas sem licenciamento de código relevante — `LICENSE` · `(sem símbolos)`

### tsedmandc/voila-api-skill — descartar

- Código: 18 arquivos, 3 KB; linguagens: js 2 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts Node que fazem requisição HTTPS simples a endpoint fixo de couriers da API Voila — `skills/voila-api/scripts/list-couriers.js` · `https.request`
✓ Script Python equivalente usando urllib para o mesmo endpoint de listagem de couriers — `skills/voila-api/scripts/list-couriers.py` · `urllib.request`
✓ Script que consulta courier-specifics de uma transportadora passada por argv — `skills/voila-api/scripts/get-courier-specifics.py` · `json.loads`
✓ Versão JS do mesmo script de courier-specifics com parsing de JSON e impressão formatada — `skills/voila-api/scripts/get-courier-specifics.js` · `JSON.parse`
✓ Credenciais de API de playground embutadas em texto puro no código (token 'vtkpuslqfrdhwbio' e usuário 'VoilaPlayground') — `skills/voila-api/scripts/get-courier-specifics.js` · `API_TOKEN`
✗ Repositório é essencialmente documentação de endpoints em Markdown (autenticação, labeling, tracking, webhooks etc.) para virar skill do Claude — `skills/voila-api/SKILL.md` · `SKILL.md`
✗ Manifest de plugin do Claude sem lógica de código — `.claude-plugin/plugin.json` · `plugin.json`

### tsilly07/ironclad-v3 — descartar

- Código: 46 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código; a linguagem de código reportada é 'nenhuma' e não há trechos de código nos arquivos centrais — `package.json` · `package.json`
✗ Conjunto de skills definidas apenas como Markdown para plataformas de agentes externas (Claude Code, Codex, Cursor, Gemini, Qwen, OpenCode), sem implementação — `skills/swarm/SKILL.md` · `SKILL.md`
✗ Manifestos de plugin para IDEs/editor, indicando distribuição como pack de prompts e não como biblioteca ou serviço — `.claude-plugin/manifest.json` · `manifest.json`
✗ Perfis por plataforma em Markdown, ou seja, instruções textuais de comportamento, não mecanismos de execução — `platform-profiles/claude-code.md` · `claude-code.md`
✗ Não há snippets de código extraídos de nenhum arquivo (seção 'trechos dos arquivos centrais' vazia), confirmando que não há lógica implementada — `README.md` · `README.md`

### tstockham96/engram-plugin — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG já coberto por F22; skills por 37.12; nada deste repositório agrega)

✓ Comandos definidos apenas como documentos de skill (brief, recall, remember, stats), sem implementação — `commands/remember/SKILL.md` · `remember`
✓ Expõe um servidor MCP externo via .mcp.json, sem servidor próprio no repositório — `.mcp.json` · `mcpServers`
✗ A árvore contém só plugin.json, .mcp.json, README e SKILL.md; nenhum arquivo de código em nenhuma linguagem — `README.md` · `engram-plugin`
✗ Skills de memória (memory-recall, memory-remember, memory-consolidate, memory-brief) são só Markdown — `skills/memory-recall/SKILL.md` · `memory-recall`
✗ Manifesto de plugin do Claude, sem código Rust/TypeScript que o suporte — `.claude-plugin/plugin.json` · `plugin`
✗ Tamanho total de código é 0 KB e não há arquivo de licença — `.claude-plugin/plugin.json` · `plugin`

### tugberkgoc/open-tax — descartar

- Código: 51 arquivos, 58 KB; linguagens: py 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de cálculo federal que mescla arquivos JSON parseados em um perfil de imposto e aplica tabelas de 2025 — `skills/tax-calculator/scripts/compute_tax.py` · `compute_tax_liability`
✓ Cálculo de ganhos de capital de curto/longo prazo com limite de prejuízo de $3.000 e carryover — `skills/tax-calculator/scripts/compute_cap_gains.py` · `compute_capital_gains`
✓ Cálculo de imposto de autônomo (Schedule SE) com fator 92,35% e teto da Previdência Social — `skills/tax-calculator/scripts/compute_se_tax.py` · `compute_se_tax`
✓ Aplicação de créditos com fase-out por AGI e resumo final reembolso/devido — `skills/tax-calculator/scripts/compute_credits.py` · `compute_child_tax_credit`
✓ Emparelhamento FIFO de lotes de cripto para custo base e ganho/perda por alienação — `skills/tax-crypto/scripts/lot_matching.py` · `fifo_match`
✓ Detecção de wash sales com janela de 30 dias antes/depois da venda com prejuízo — `skills/tax-crypto/scripts/wash_sale_detector.py` · `detect_wash_sales`
✓ Parser de variantes de formulário 1099 (NEC/MISC/INT/DIV/B/DA) via regex para o esquema JSON canônico — `skills/tax-data-ingest/scripts/parse_1099.py` · `parse_1099_b`
✓ Classificação de renda cripto (staking, airdrop, mineração, lending) em schedules fiscais — `skills/tax-crypto/scripts/income_classifier.py` · `SCHEDULE_MAP`

### tuo-lei/vibe-replay — descartar

- Código: 848 arquivos, 164 KB; linguagens: ts 225 arq., tsx 51 arq., mjs 8 arq., py 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de conceitos apenas: visualização de rastro estilo replay (comparável ao 23.9), métricas de decomposição de contexto e leitura tolerante de SQLite/WAL de terceiros. Como é TypeScript e o zylos é Rust, nenhum código é reaproveitável diretamente.
- Já no plano: 23.9 (rastro visual estilo LangSmith), 14.6/14.8 (rastro e livro de evidências), 23.1/23.4 (inventário e testes de abas do cockpit) — as ideias afins já estão cobertas

✓ CLI em TypeScript que descobre e parseia sessões de múltiplos provedores de agentes (claude-code, cursor, codex, grok-bot, hermes, muse, opencode, pi) via interface Provider com discover/parse — `packages/providers-default/src/index.ts` · `getAllProviders`
✓ Contrato tipado de provedor que define descoberta leve de sessões (SessionInfo) e parsing completo (ProviderParseResult) de transcripts JSONL/SQLite alheios — `packages/provider-contract/src/index.ts` · `SessionInfo`
✓ Deduplicação de sessões entre provedores por sessionId com ordem de prioridade explícita (claude-cowork > desktop > claude-code > cursor...) — `packages/providers-default/src/index.ts` · `deduplicateSessionsByProvider`
✓ Exporta replay como GIF/SVG animado e markdown para GitHub, com relatório de redação de segredos (scanForSecrets sobre o markdown final) — `packages/cli/src/index.ts` · `runGitHubExport`
✓ Servidor local embutido com dashboard, rotas de sessões/fontes/insights e guarda de mutação same-origin/loopback — `packages/cli/src/server.ts` · `startServer`
✓ Modelo de cena do replay com tipos user-prompt, tool-call, thinking, compaction-summary e métricas de token/contexto privacy-safe (ContextBreakdown, TokenUsageMetrics) — `packages/types/src/index.ts` · `ContextBreakdown`
✓ Viewer web em React (tsx) com Player de replay, Dashboard e Quick Share com presença de espectadores — `packages/viewer/src/App.tsx` · `ViewerQuickShareBadge`
✗ Testes e2e extensivos cobrindo leitura de bancos SQLite alheios (WAL, rollback journal, cópia de database do Cursor) — `e2e/sqlite-wal-readonly.test.ts` · `helpers`

### turtini/claude-code-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 5 arquivos e nenhuma linguagem de código detectada (0 bytes de código) — `.claude-plugin/plugin.json` · `plugin`
✓ Documentação de sincronização em vez de código — `SYNC.md` · `SYNC.md`
✗ Único conteúdo funcional é um skill em Markdown para o Claude Code, sem implementação — `skills/turtini/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença — `README.md` · `README`
✗ Sem crates Rust, funções ou structs — nada a analisar pelo código — `.gitignore` · `.gitignore`

### tw93/kami — descartar

- Código: 499 arquivos, 83 KB; linguagens: py 52 arq., sh 7 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada no núcleo: é tipografia de documentos para Claude Code, não infraestrutura de agentes. No máximo, o padrão de gates determinísticos de eval (score.py) e o portão fail-closed de release com comparação de payloads de artefato são inspirações pontuais.
- Já no plano: não

✓ CLI 'kami build' que renderiza PDFs e aplica portões determinísticos (placeholders, órfãos, densidade, equilíbrio de currículo) — `skills/kami/scripts/build.py` · `render_pdf`
✓ Avaliador determinístico de execuções de plugin com contratos por caso, portões booleanos e detecção de números inventados — `evals/score.py` · `score_run`
✓ Servidor MCP que expõe as ferramentas do skill via protocolo MCP (declarado em constantes TOOLS e PROTOCOL_VERSION) — `skills/kami/scripts/mcp_server.py` · `PROTOCOL_VERSION`
✓ Portão de release fail-closed que valida identidade tag/VERSION, alcance na main e compara payloads SHA-256 de arquivos ZIP — `scripts/release_gate.py` · `archive_payload_issues`
✓ Gerador de metadados que extrai a superfície MCP do servidor lendo a AST em vez de importá-lo — `scripts/build_metadata.py` · `read_mcp_surface`
✓ Empacotador do skill com auditoria de entradas proibidas/obrigatórias e teto de tamanho — `scripts/package-skill.sh` · `PACKAGE_REQUIRED_ENTRIES`
✓ Extrator de perfil de marca de site público (cores, fontes, logos) só com stdlib, com garantia de contraste WCAG — `skills/kami/scripts/brand_extract.py` · `ensure_contrast`
✗ Skill empacotada como plugin do Claude Code com templates HTML de documentos e scripts Python de build/verificação, não um runtime de agentes — `plugins/kami/.claude-plugin/plugin.json` · `CLAUDE_PLUGIN_DESCRIPTION`

### twilio/ai — descartar

- Código: 236 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Resumo confirma 'nenhum arquivo de código encontrado' e zero bytes de código nas linguagens — `README.md` · `README.md`
✗ A árvore contém apenas SKILL.md, agents/openai.yaml, ícones e READMEs; não há arquivo de código em nenhuma linguagem — `skills/twilio/twilio-send-message/SKILL.md` · `SKILL.md`
✗ Plugin empacotado para o Claude Code via manifesto de marketplace, não biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills direcionadas a outros assistentes via manifestos OpenAI/Codex e Cursor, sem código comum — `.codex-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP declarativa apontando para servidores externos, sem implementação de servidor/cliente MCP — `mcp.json` · `mcp.json`
✗ Skills são documentos de instruções por produto Twilio (SMS, Voice, Verify, SendGrid), dependentes da API de um fornecedor — `skills/twilio/twilio-ai-agent-architect/SKILL.md` · `SKILL.md`

### ui5/plugins-coding-agents — descartar

- Código: 208 arquivos, 70 KB; linguagens: js 21 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada de direto: os scripts são verificadores estáticos de padrões SAP UI5 (globais, ciclos de módulo sap.ui.define, this-bind de formatadores XML), sem valor para o núcleo Rust do zylos. O único padrão transferível — 'gate script determinístico que valida o resultado de uma correção do agente com JSON pass/fail' — já está coberto pelo plano (34.1, 34.2, 37.17) e o formato de skills em Markdown com eval.json poderia inspirar 37.12, mas não há mecanismo novo.
- Já no plano: 34.1, 34.2, 35.1, 37.12, 37.17

✓ Scripts de gate que verificam se uma modernização foi feita corretamente, emitindo JSON com {pass, findings} e código de saída 0/1/2 — `plugins/ui5-modernization/skills/fix-component-async/scripts/verify-component.js` · `verifyComponent`
✓ Constrói grafo de dependências de módulos sap.ui.define e detecta ciclos de 2 nós e SCCs de 3+ nós com o algoritmo de Tarjan — `plugins/ui5-modernization/skills/fix-cyclic-deps/scripts/detect-cycles.js` · `tarjanSCC`
✓ Verificação pós-correção: detecta sap.ui.require("M") lazy cujo alvo não é alcançável estaticamente a partir dos pontos de entrada descobertos no manifest.json — `plugins/ui5-modernization/skills/fix-cyclic-deps/scripts/detect-unsafe-lazy.js` · `discoverEntryPoints`
✓ Scanner em nível de caractere com máquina de estados (código/string/comentário) que encontra acessos globais de namespace que o linter oficial não reporta — `plugins/ui5-modernization/skills/fix-linter-blind-spots/scripts/detect-blind-spots.js` · `scanNamespaceOccurrences`
✓ Analisa corpos de função (com remoção de comentários, strings e corpos de funções aninhadas) para decidir se usa `this` e, portanto, precisa de .bind no referência de formatador XML — `plugins/ui5-modernization/skills/fix-xml-globals/scripts/verify-this-bind.js` · `detectThis`
✓ Verifica que toda entrada declarada em testsuite.qunit.js resolve para um arquivo .qunit.js real, com varredura balanceada de chaves consciente de strings e comentários — `plugins/ui5-modernization/skills/modernize-test-starter/scripts/check-dangling-entries.js` · `checkDanglingEntries`
✓ A maior parte do repositório não é código: skills são arquivos SKILL.md com references/ em Markdown e fixtures XML/JS de exemplo, empacotadas como plugins com plugin.json e .mcp.json para agentes de codificação externos — `plugins/ui5/plugin.json` · `plugin`
✗ Cada skill tem avaliação declarativa com fixtures gap/ok para testar o comportamento do agente, mas isso é dado de avaliação, não motor executável — `plugins/ui5/skills/ui5-best-practices-accessibility/tests/eval.json` · `eval`

### uk-agents/uk-legal-plugins — descartar

- Código: 299 arquivos, 8 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código: os skills/agents/hooks são prompts específicos de direito britânico para o ecossistema Claude Code. A única ideia tangível — eval de journey com HOME sandboxed e asserções sobre arquivos e transcrição — já é coberta com mais profundidade pelos itens 34.2 (fixtures gravadas, testes de regressão herméticos) e 22.6 (conjunto de avaliação).
- Já no plano: 34.2, 22.6

✓ Runner de eval multi-turno que roda `claude -p` headless contra home sandboxed com credenciais linkadas — `evals/journey/run_journey.py` · `run_turn`
✓ Sandbox do eval cria HOME temporário e faz symlink das credenciais reais do usuário — `evals/journey/run_journey.py` · `make_sandbox`
✓ Asserções de efeito colateral em arquivos (file_exists, file_contains, placeholder_count_below, file_unchanged_since) — `evals/journey/run_journey.py` · `check_fs`
✓ Asserções heurísticas sobre o texto da transcrição do agente — `evals/journey/run_journey.py` · `check_transcript`
✓ Snapshots por turno para verificar que um plugin leu o perfil compartilhado em vez de re-perguntar — `evals/journey/run_journey.py` · `main`
✗ Repositório inteiro é conteúdo de prompt: ~290 dos 299 arquivos são SKILL.md, agents .md, hooks.json e templates; só 1 arquivo Python — `docs/SPEC.md` · `SPEC.md`
✗ Manifest de evals declarado apenas como JSON de conteúdo, sem executor próprio no repositório além do runner de journey — `evals/manifest.json` · `manifest.json`
✗ Hooks dos plugins são configurações declarativas de Claude Code, não código executável — `commercial-legal-uk/hooks/hooks.json` · `hooks.json`

### ulissesflores/anticipating-shadow-points — descartar

- Código: 3187 arquivos, 84 KB; linguagens: py 43 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Roda sessões não interativas do Claude Code (`claude -p`) com `--output-format stream-json` e `--permission-mode plan`, capturando envelopes como evidência de estudo — `benchmark/study-2026-11/run.py` · `run_trial`
✓ Gera condições RED/GREEN apenas variando o prefixo do prompt, com ordem de ensaio embaralhada por semente fixa — `benchmark/study-2026-11b/run.py` · `trials`
✓ Executa benchmark reproduzível em modo mock ou real com cadeia de hashes SHA-256 verificável sobre o diretório do run — `benchmark/src/asp_benchmark/cli.py` · `_cmd_verify`
✓ Sela código, testes, dados e resultados sob um hash de cadeia SHA-256 com verificação por recomputação — `make_provenance.py` · `build`
✓ Pipeline único que rederiva resultados, figuras, testes e proveniência sem rede nem chamadas a modelo — `run_all.py` · `main`
✓ Extrai registros redigidos (e-mails, caminhos locais) de envelopes brutos do CLI para publicação — `analysis/extract_spike.py` · `redact`
✓ Calcula intervalo de Wilson 95% e taxas de recusa silenciosa a partir de dados congelados no repositório — `analysis/results.py` · `wilson_95`
✓ Gera figuras PNG/SVG por reivindicação a partir de results.json com rótulos em múltiplos idiomas — `analysis/make_figures.py` · `fig1`

### umiteknoloji/my-claude-lang — descartar

- Código: 132 arquivos, 151 KB; linguagens: py 32 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: portão de ferramentas e injeção de contexto (14.1, 32.1, 37.3), aprovação única e classificação de intenção (15.x, 35.3), snapshots de compaction (37.6), subagentes declarados em arquivo com skills (37.12, 37.13), detecção de spec/MUST (34.22, 37.2)

✓ Orquestração multiagente sequencial via subagente Task: lê skill da fase, monta prompt com contrato de saída e faz parse de 'complete/skipped/pending/error' do texto do subagente — `hooks/lib/orchestrator.py` · `parse_phase_output`
✓ Portão determinístico PreToolUse que nega ferramentas mutantes sem spec aprovado, bloqueia mutação de estado via Bash e protege arquivos .mycl/state.json e audit.log — `hooks/pre_tool.py` · `_deny`
✓ Motor de avanço de fase no evento Stop: detecta spec no transcript (hash + lista de MUST), classifica intenção de aprovação e roda laço de completude gate.advance — `hooks/stop.py` · `_run_completeness_loop`
✓ Snapshot de estado e redefinição de contexto antes da compaction (.mycl/wip_snapshot.json + reminder reinjetado em additionalContext) — `hooks/pre_compact.py` · `_capture_snapshot`
✓ Pós-ferramenta reativo: detecta test runner (pytest, cargo test etc.), ativa/limpa regression_block_active e pontua conformidade TDD apenas na fase 9 — `hooks/post_tool.py` · `_maybe_clear_regression_block`
✓ Bloqueio mutante baseado em regex de comandos Bash (rm/mv/git commit/pip install, redirecionamento e tee) com escada de 5 strikes até escalation audit — `hooks/pre_tool.py` · `_is_bash_mutating`
✓ Ativação por sessão opt-in: só com gatilho /mycl o hook passa a agir; caso contrário no-op completo — `hooks/activate.py` · `is_session_active`

### unites-lab/goa — descartar

- Código: 24 arquivos, 78 KB; linguagens: py 5 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (roteamento de provedores/modelos já coberto por 28.5/28.3/34.22 e conselho multiprovedor por 34.11)

✓ Roteamento de modelos por grafo: amostra top-K modelos via cartões de modelo, gera respostas com confiança e faz message passing entre nós — `main.py` · `process_fn`
✓ Substitui modelos com confiança abaixo de limite (CONFIDENCE_THRESHOLD=0.1) por um modelo geral — `modules.py` · `maybe_replace_with_general`
✓ Seleção de modelos por prompt de LLM com validação por regex e fallback dos primeiros top_k — `modules.py` · `node_sampling_model_card`
✓ Modelos pontuam respostas uns dos outros formando arestas com pesos normalizados — `modules.py` · `edge_sampling`
✓ Biblioteca de endpoints hardcoded em localhost para 6 modelos vLLM (Qwen, Mathstral, Llama especializados) — `endpoint.py` · `model_endpoint_dict`
✓ Parser de resposta JSON com confiança e extração de resposta por regex (MCQ, matemática, HumanEval) — `utils.py` · `parse_confidence_response`
✓ Utiliza evaluate_functional_correctness do HumanEval, ou seja, avaliação acadêmica e não gateway de produção — `main.py` · `evaluate_functional_correctness`

### unity-technologies/unity-agent-plugin — descartar

- Código: 379 arquivos, 22 KB; linguagens: cs 59 arq., sh 25 arq., mjs 1 arq.; licença detectada: LICENSE.md: Unity Agent Plugin © 2026 Unity Technologies  (modelo: Licença proprietária customizada: 'Unity Agent Plugin © 2026 Unity Technologies' (LICENSE.md), não é licença open source padrão)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de frontmatter YAML das skills: exige name igual à pasta, description não vazia, sem colchetes angulares, e README raiz com no mínimo 40 palavras; é ferramenta de CI de conteúdo, não código de agente — `scripts/check-skill-frontmatter.mjs` · `checkSkillFile`
✓ Layout de plugin 'índice': um único skill using-unity cujo SKILL.md lista cada skill em references/<nome>/<nome>.md, para agentes não registrarem cada referência como skill própria — `scripts/check-skill-frontmatter.mjs` · `indexSkill`
✓ Script C# de exemplo da skill de pixel perfect: configura PixelPerfectCamera para câmera em Built-in Render Pipeline — `skills/using-unity/references/configure-2d-pixel-perfect/references/camera-setup-builtin.cs` · `CameraSetupBuiltIn`
✓ Detecção de render pipeline (BuiltIn/URP/HDRP/Custom) via GraphicsSettings.currentRenderPipeline eFullName, com diagnóstico de componente errado na câmera — `skills/using-unity/references/configure-2d-pixel-perfect/references/pipeline-detection.cs` · `DetectPipeline`
✓ Script de editor que gera RuleTile a partir de sprites da textura selecionada, com slider de matchThreshold — `skills/using-unity/references/create-tile-palette-or-rule-tiles/scripts/RuleTileGenerator.cs` · `RuleTileGenerator`
✓ Manifestos do mesmo plugin sincronizados para vários harnesses (Claude, Codex, Antigravity) via CI de validação — distribuição de skills, não execução de agentes — `.claude-plugin/plugin.json` · `plugin`
✓ Skill de migração BiRP→URP é documentação de workflow em Markdown com gates e troubleshooting, sem código executável de agente no trecho — `skills/using-unity/references/migrate-birp-to-urp/references/migration-workflow.md` · `migration`
✗ Scripts shell por versão de dependência (ex.: com.unity.pipeline/0.10.sh, 1.0.sh, FALLBACK) usados nas skills de XR/setup — automação de ambiente Unity, não de agentes — `skills/using-unity/references/create-xr/scripts/dependency/com.unity.pipeline/1.0.sh` · `FALLBACK`

### upstash/context7 — descartar

- Código: 660 arquivos, 85 KB; linguagens: ts 134 arq., js 8 arq., tsx 8 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais já cobertas ou adaptáveis: cercar dados de terceiros com marcador de não confiança (32.1 já faz melhor, com nonce por chamada), truncamento/teto de saída de ferramenta (30.4) e códigos de erro com dica de próximo passo. Nenhum mecanismo em Rust é aproveitável diretamente; o valor real do contexto7 seria como fonte de documentação consumida, não como código.
- Já no plano: 32.1 (marcador de conteúdo não confiável), 30.4 (teto de saída), 27A/F37.16 (servidor e cliente MCP próprios); além disso é TypeScript, não Rust

✓ Servidor MCP de documentação com transporte stdio e HTTP, ferramentas de busca de bibliotecas e consulta de docs — `packages/mcp/src/index.ts` · `createMcpServer`
✓ Ferramenta que marca dados de terceiros como não confiáveis, cercando-os em tag com UUID aleatório e aviso para não seguir instruções internas — `packages/admin-mcp/src/server.ts` · `formatResult`
✓ Truncamento de resultado de ferramenta em 80.000 caracteres (~20 mil tokens) para economizar tokens do modelo — `packages/admin-mcp/src/server.ts` · `truncate`
✓ Mapeamento de códigos de erro da API para dicas acionáveis ao modelo (ex.: 401, 403, 429, write_access_required) — `packages/admin-mcp/src/server.ts` · `nextStep`
✓ CLI em TypeScript que configura clientes (Cursor, Claude etc.) para usar o MCP e faz buscas de documentação — `packages/cli/src/index.ts` · `registerSetupCommand`
✓ SDK com tipos de erro estruturados (código, status, requestId, metadados de rate limit, retryable) — `packages/sdk/src/error/index.ts` · `Context7Error`
✓ Plugin para OpenCode que injeta configuração de servidor MCP remoto e skills a partir de SKILL.md — `packages/opencode/src/index.ts` · `applyContext7Config`
✓ Tratamento de cancelamentos JSON-RPC em lote removendo pares request/cancel autocancelados — `packages/mcp/src/index.ts` · `filterBatchSelfCancellations`
