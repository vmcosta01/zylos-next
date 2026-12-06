# Catálogo — lote 014

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 10 · descartar 40 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [alexander-tyagunov/magician](https://github.com/alexander-tyagunov/magician) | garimpar | É um plugin/skills para Claude Code e Codex (bash/python/node, sem motor próprio), mas tem mecanismos concretos reaproveitáveis: guard de comandos destrutivos, evals com juiz/baseline de flip e servidor local de eventos browser↔sessão. |
| 2 | [aliksir/claude-code-skill-security-check](https://github.com/aliksir/claude-code-skill-security-check) | garimpar | Código real e focado (hooks de inspeção de resposta MCP e validação de Bash + centenas de regras semgrep ATR), útil como corpus de padrões de injeção/exfiltração para o escudo do zylos, embora em JS/Bash e não Rust. |
| 3 | [aliksir/neko-gundan](https://github.com/aliksir/neko-gundan) | garimpar | Framework de orquestração de agentes para Claude Code, majoritariamente Markdown/prompts, mas com hooks executáveis concretos (portões de fase, stall detector, kill-switch, commit guard) que dialogam com F37 e F34; sem motor próprio em Rust além de uma ferramenta de mutação. |
| 4 | [almogbaku/debug-skill](https://github.com/almogbaku/debug-skill) | garimpar | Código real e bem testado de um CLI de depuração não interativa via DAP (breakpoints, auto-contexto, daemon por socket Unix) projetado para agentes — mecanismo concreto que o plano do zylos não cobre |
| 5 | [altair200333/looperloop](https://github.com/altair200333/looperloop) | garimpar | Código TypeScript real e testado de laço worker/observadores com máquina de disputas e branches paralelos, mecanismo conceitual aproveitável, mas fora do Rust e sem licença. |
| 6 | [altertable-ai/skills](https://github.com/altertable-ai/skills) | garimpar | Catálogo de skills em Markdown para o produto Altertable, mas com um pipeline real em Python que valida e pontua skills via LLM juiz, mecanismo reaproveitável para o sistema de skills do zylos |
| 7 | [amd/skills](https://github.com/amd/skills) | garimpar | Código real de infraestrutura de skills (federation, validação, geração de manifests, evals) com mecanismos aplicáveis ao gerenciamento de skills do zylos, mas domínio é GPU/ROCm da AMD e nada de orquestração de agentes. |
| 8 | [amirfish1/claude-command-center](https://github.com/amirfish1/claude-command-center) | garimpar | Código Python real e denso (SOAR de on-call, testadores de usabilidade por modelo, contabilidade de custo real, serviço de sistema), mas licença FSL-1.1-MIT impede reaproveitar código, só as ideias. |
| 9 | [anasahmed07/outlook-classic-mcp](https://github.com/anasahmed07/outlook-classic-mcp) | garimpar | Servidor MCP Python bem-feito que controla o Outlook desktop via COM numa thread STA dedicada com reconexão automática — mecanismo de ponte COM resiliente útil, mas domínio (Outlook/Windows COM) é fora do núcleo do zylos. |
| 10 | [anative-lab/evoagentx](https://github.com/anative-lab/evoagentx) | garimpar | Framework Python real de agentes/workflows com otimizadores evolutivos de prompt (AFlow, TextGrad, SEW) que o plano não cobre, mas o resto (memória, RAG, MCP, HITL) repete o que já está planejado e não é reaproveitável em Rust |
| 11 | [alation/alation-plugins](https://github.com/alation/alation-plugins) | descartar | Plugin/CLI em Python para a plataforma Alation (catálogo de dados), sem mecanismo de agente/orquestração reaproveitável para o zylos. |
| 12 | [alberto-codes/docvet](https://github.com/alberto-codes/docvet) | descartar | É um linter de docstrings em Python (qualidade/consistência de documentação), sem qualquer mecanismo de agentes, orquestração ou gateway que sirva ao zylos. |
| 13 | [albertobarnabo/lazy-cat](https://github.com/albertobarnabo/lazy-cat) | descartar | É um pacote de skills/prompts em Markdown para Claude Code com um instalador e telemetria locais em JS (~12 KB de código); não há mecanismo de orquestração em Rust reaproveitável e o essencial já está coberto pelo plano. |
| 14 | [alexxenn/scaffold](https://github.com/alexxenn/scaffold) | descartar | Conjunto de arquivos Markdown de comandos para Claude Code (prompts/skills) com um script shell de instalação e hooks JSON; não há código Rust ou mecanismo reaproveitável, e itens equivalentes (skills, comandos de barra, hooks do laço do agente) já estão no plano. |
| 15 | [algovaultlabs/algovault-skills](https://github.com/algovaultlabs/algovault-skills) | descartar | Repositório de marketing de skills de cripto trading (Claude Code plugins, exemplos por corretora, gates de marca e landing page) em JS/sh; nada do mecanismo serve à base Rust do zylos, e o que poderia (gate pré-trade de aprovação) já está coberto pelas fases de aprovação/governança do plano. |
| 16 | [alibaba-flyai/flyai-skill](https://github.com/alibaba-flyai/flyai-skill) | descartar | Não há código real: só documentação Markdown de skills de viagem (voos, hotéis, trens) empacotada como plugin do Claude, sem qualquer mecanismo executável reaproveitável. |
| 17 | [alibaba/page-agent](https://github.com/alibaba/page-agent) | descartar | Agente de navegador em TypeScript/React muito específico do Chrome e da web; não acrescenta mecanismo que o plano do zylos (Rust, cockpit Leptos, RAG, MCP, ACP) ainda não cubra. |
| 18 | [alibrahim/cascade](https://github.com/alibrahim/cascade) | descartar | Sem código real: é só um plugin de prompts Markdown para o Claude Code (agentes/skills/hooks em .md), sem nenhum mecanismo executável em Rust. |
| 19 | [aliksir/memo-yoshi](https://github.com/aliksir/memo-yoshi) | descartar | Sem código real: é apenas um skill/comando de Markdown para o Claude Code com um script de instalação que copia arquivos; nada reaproveitável para o zylos. |
| 20 | [alissonlinneker/shield-claude-skill](https://github.com/alissonlinneker/shield-claude-skill) | descartar | Coleção de scripts shell que orquestram ferramentas externas de segurança (Semgrep, gitleaks, Trivy) para uso como skill do Claude; não tem código Rust nem mecanismo de agente aproveitável ao zylos |
| 21 | [allanharlen/cc-orchestrador-subagents](https://github.com/allanharlen/cc-orchestrador-subagents) | descartar | Os trechos centrais são só wrappers de compatibilidade (~400 bytes cada, 103 arquivos .mjs somando ~3 KB); não há lógica real visível, apenas reexportações para dentro do diretório da skill, e os símbolos apontados antes não conferem no código. |
| 22 | [almanax-ai/almanax-security-plugin](https://github.com/almanax-ai/almanax-security-plugin) | descartar | Repositório sem nenhum código real: só Markdown, YAML de skills e JSON de manifesto do plugin Claude, zero bytes de código em qualquer linguagem. |
| 23 | [alopez3006/snipara-claude](https://github.com/alopez3006/snipara-claude) | descartar | É um plugin de distribuição (mjs/sh + Markdown) que empacota o acesso ao serviço em nuvem Snipara via MCP; não há motor de agentes nem lógica Rust reaproveitável — o mecanismo real (RAG, memória) mora no SaaS remoto. |
| 24 | [alpha-innovator/internagent](https://github.com/alpha-innovator/internagent) | descartar | Projeto Python de pesquisa (deep research) cujo núcleo útil é o workflow com DAG em dr_agents; o resto é o CAMEL inteiro vendado e pastas tasks/ de benchmark que nem pertencem ao projeto. |
| 25 | [alphaaiservice/cortex](https://github.com/alphaaiservice/cortex) | descartar | É um plugin de Claude Code em shell script e Markdown (37 comandos/11 agentes como .md), sem código Rust ou mecanismo reaproveitável ao zylos. |
| 26 | [alphonso77/claude-orchestration](https://github.com/alphonso77/claude-orchestration) | descartar | Não há código real: são dois scripts shell de instalação e cinco arquivos Markdown de skills (prompts para o Claude Code), sem nenhum mecanismo programático de orquestração |
| 27 | [altbytesg/personal-data-protection-skill](https://github.com/altbytesg/personal-data-protection-skill) | descartar | Skill de conformidade LGPD/PDPA baseada quase toda em Markdown e um único script Python de triagem de arquivos alterados; nada de agentes Rust, execução, memória ou orquestração que o zylos não já cubra com skills próprias. |
| 28 | [altimateai/altimate-claude-plugin](https://github.com/altimateai/altimate-claude-plugin) | descartar | Plugin TypeScript/shell específico do ecossistema Claude Code + dbt/Altimate, sem mecanismo genérico reaproveitável que o plano já não cubra melhor. |
| 29 | [amaancoderx/npxskillui](https://github.com/amaancoderx/npxskillui) | descartar | CLI TypeScript de engenharia reversa de design systems (extração de tokens de UI para gerar SKILL.md/CLAUDE.md para Claude Code) — código real e razoavelmente bem-feito, mas fora do escopo do zylos, sem licença e com chave de API do Google Fonts embutida no código. |
| 30 | [amaljithkuttamath/skill-doctor](https://github.com/amaljithkuttamath/skill-doctor) | descartar | Sem nenhum código real: é só um pacote de skills em Markdown para o ecossistema Claude, sem mecanismo executável. |
| 31 | [amekala/adspirer-mcp-plugin](https://github.com/amekala/adspirer-mcp-plugin) | descartar | Sem nenhum código real: 36 arquivos, todos Markdown/JSON de documentação e configuração de plugin Claude Code; nenhum byte de código em nenhuma linguagem. |
| 32 | [ameya85/curiosity-stack](https://github.com/ameya85/curiosity-stack) | descartar | Repositório só com Markdown (skills, comandos e agentes como .md para Claude Code), sem nenhum código executável, nada reaproveitável ao zylos. |
| 33 | [amgb20/mpp-inspector](https://github.com/amgb20/mpp-inspector) | descartar | Toolkit TypeScript para inspecionar/dimensionar o protocolo de pagamentos MPP (402 + recibos), sem relação com agentes de IA, orquestração ou qualquer subsistema do zylos. |
| 34 | [amirlehmam/wmux-orchestrator](https://github.com/amirlehmam/wmux-orchestrator) | descartar | Plugin de skills/hooks em Bash/JS para orquestrar subagentes do Claude Code no wmux; sem licença, código pequeno, mecanismo de orquestração já coberto pelo plano do zylos. |
| 35 | [amirshayegh/claudestory](https://github.com/amirshayegh/claudestory) | descartar | Não há código real (27 arquivos, 0 KB de código, nenhum trecho): só plugin.json, hooks.json, .mcp.json e Markdown de skills/prompts; nada executável nem mecanismo reaproveitável para um projeto Rust. |
| 36 | [amitvijapur/orchestrator](https://github.com/amitvijapur/orchestrator) | descartar | Não há código real: 0 bytes em qualquer linguagem, só Markdown/JSON/HTML promocional (skill do Claude/Córtes) sem implementação executável. |
| 37 | [amni-app/amni-claude-plugin](https://github.com/amni-app/amni-claude-plugin) | descartar | Repositório sem qualquer código: só plugin.json, política de privacidade e README, nada aproveitável ao zylos. |
| 38 | [ampactor-labs/tokensafe](https://github.com/ampactor-labs/tokensafe) | descartar | Serviço TypeScript/Express de análise de risco de tokens Solana com monetização x402; sem relação com agentes Rust, execução, memória ou orquestração do zylos. |
| 39 | [amzn/selling-partner-agentic-toolkit](https://github.com/amzn/selling-partner-agentic-toolkit) | descartar | Não há código real: só arquivos .md de skills/comandos e um plugin de Claude; bytes de código zero, nada executável. |
| 40 | [anakin-inc/anakin-claude-plugin](https://github.com/anakin-inc/anakin-claude-plugin) | descartar | É só um plugin/marketplace do Claude Code com arquivos de documentação (.md) e um único script shell de checagem de autenticação; não há código Rust nem mecanismo reaproveitável além de um pre-hook trivial. |
| 41 | [anasss/qa-orchestra](https://github.com/anasss/qa-orchestra) | descartar | É só uma coleção de prompts em Markdown para agentes Claude QA, com três scripts de lint/validação em JS — sem motor de orquestração, nem código Rust reaproveitável |
| 42 | [andonimichael/arxitect](https://github.com/andonimichael/arxitect) | descartar | Sem código real de agentes: é só um pacote de plugins/skills em Markdown para Claude Code/Codex/Cursor/Gemini, com scripts shell de empacotamento e testes de prompt; nada reaproveitável em Rust. |
| 43 | [andreash96/seo-geo-consultant](https://github.com/andreash96/seo-geo-consultant) | descartar | Sem nenhum código: é só um pacote de skill em Markdown (checklists e templates de SEO/GEO) para Claude, nada executável nem reaproveitável ao zylos. |
| 44 | [andrewpalet/cmux-ultimate](https://github.com/andrewpalet/cmux-ultimate) | descartar | Pacote de hooks/skills/markdown (~1 KB) que só repassa notificações e status ao binário externo `cmux`; sem código real e tudo já coberto pelo plano. |
| 45 | [andrewyng/context-hub](https://github.com/andrewyng/context-hub) | descartar | É um CLI em JavaScript para distribuir documentação/skills pré-compiladas (docs LLM-otimizadas) via MCP; conteúdo é tipo curado, não mecanismo de agente reutilizável em Rust para o zylos. |
| 46 | [andyluo7/autoresearch](https://github.com/andyluo7/autoresearch) | descartar | É um script de pré-treinamento de LLM em PyTorch (derivado do nanochat), sem qualquer relação com agentes de IA, orquestração ou Rust; nada aproveitável ao zylos. |
| 47 | [andyrewlee/awesome-agent-orchestrators](https://github.com/andyrewlee/awesome-agent-orchestrators) | descartar | Não há nenhum código: é apenas uma lista/curadoria de links com LICENSE CC, sem fontes executáveis. |
| 48 | [andyrosa/claude-code-wikipedia-plugin](https://github.com/andyrosa/claude-code-wikipedia-plugin) | descartar | Não há código nenhum: apenas um plugin.json, README, PRIVACY, LICENSE e um SKILL.md de skill fetch — documentação/tutorial sem mecanismo implementado. |
| 49 | [andytango/claude-review-loop](https://github.com/andytango/claude-review-loop) | descartar | Hook bash único de plugin do Claude Code que reinjeta prompt de revisão; sem código Rust real nem licença, e o mecanismo já está coberto pelo plano |
| 50 | [andyuninvited/c3poh_for_claudecode](https://github.com/andyuninvited/c3poh_for_claudecode) | descartar | Ponte Telegram→CLI em Python puro, pequena, sem mecanismo reaproveitável que o plano do zylos já não cubra com mais profundidade. |

## Detalhe por repositório

### alexander-tyagunov/magician — garimpar

- Código: 494 arquivos, 115 KB; linguagens: sh 30 arq., py 4 arq., cjs 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O guard de comandos por raio de explosão e a distinção deny-forte vs. pergunta-ao-humano informam o item 34.1 (classificador de risco) e o laço de aprovação F15; o esquema de evals com juiz, baseline de flip e gate no CI serve de referência para o noturno e o avaliador de objetivo (32.3, 37.8); o servidor de eventos local com cursor é um padrão simples para o painel do cockpit (F23). É conteúdo de skills/markdown em quase tudo (lore/, agents/), que não portaria direto.
- Já no plano: 34.1 (classificador de risco de comando), 35.3/F15 (pedidos ao humano), 22.6/32.3 (avaliação e juiz por evidência), 13.5/13.7 (detector de simulação e testes noturnos); o guard detalhado de comandos em si não tem item equivalente

✓ Guard de comandos catastróficos: classificação de blast-radius com motivos soft que podem virar pedido de aprovação a pessoa e motivos de credencial/leitura que mantêm deny; roda como hook PreToolUse sem executar o comando — `mods/register.js` · `CONFIRM_REASONS`
✓ Extra de confirmação por regex para terraform apply/destroy, kubectl delete e helm uninstall, com sugestão de dry-run — `mods/register.js` · `EXTRA_CONFIRM`
✓ Comparação flip-aware de resultados de eval com baseline rastreado: caso que passava tudo e agora falha uma execução reprova o gate; baseline só atualiza em run aprovada — `evals/flip.py` · `compare`
✓ Reexecuta a rubrica do juiz LLM sobre a evidência gravada e imprime PASS/FAIL por regra com a linha decisiva — `evals/explain-judge.py` · `build_prompt`
✓ A/B de modelos por lente de revisão: reescreve a linha model: do frontmatter em cópia do plugin e roda os casos por modelo, medindo recall de findings — `evals/lens-ab/run.sh` · `set_model`
✓ Servidor local (127.0.0.1, token por run) que serve protótipos versionados e faz hub de eventos bidirecional browser↔sessão via events.jsonl/outbox.jsonl e WebSocket/SSE — `tools/companion/server.cjs` · `appendEvent`
✓ Registro de histórico de sessão no Stop: branch, contagem de commits, arquivos alterados e resumo de uma linha, mantendo os 50 registros mais novos — `scripts/chronicle-stop.sh` · `json_escape`
✓ Construtor determinístico que converte o plugin Claude Code em pacote de plugins do Codex (frontmatter reduzido a chaves AAIF, reescritas e validação) — `scripts/build_codex.py` · `split_frontmatter`

### aliksir/claude-code-skill-security-check — garimpar

- Código: 396 arquivos, 36 KB; linguagens: mjs 5 arq., sh 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As centenas de regras semgrep ATR e as categorias de regex do mcp-response-inspector servem como corpus de referência para o detector de injeção do zylos-agent-shield (14.7) e para o egress checker (14.3). O formato SARIF com digest SHA-256 do artefato escaneado e ciclo DRAFT→ATR com tombstone inspira a integridade de plugins/skills (32.9, 35.4). O código em si (JS/Bash) não é diretamente reaproveitável no Rust.
- Já no plano: 14.3, 14.7, 26.2, 32.9, 35.4

✓ Hook PostToolUse que inspeciona saída de ferramentas MCP contra dezenas de categorias de regex: injeção de prompt, exfiltração de dados, token smuggling unicode, tool shadowing, elicitation abuse e log-to-leak — `hooks/mcp-response-inspector.mjs` · `PATTERNS`
✓ Hook PreToolUse que nega comandos Bash perigosos em camadas (rm -rf em dirs de sistema, git push --force, curl\|bash, leitura de chaves SSH/AWS, lifecycle scripts de npm, escrita em .git/hooks) com decisão estruturada JSON — `hooks/validate-bash.sh` · `deny`
✓ Detector de 'arquivo fantasma' que avisa quando o agente cria arquivo com nome similar a um existente em vez de editar o original — `hooks/ghost-file-detector.sh` · `similar_files`
✓ Módulo SARIF que injeta o digest SHA-256 do SKILL.md escaneado em artifacts[] do relatório, conforme especificação SARIF 2.1.0 — `lib/sarif/artifact-digest.mjs` · `enrichWithArtifactDigest`
✓ Mapa de aliases DRAFT→ATR com tombstone (null) para regras rejeitadas, carregado/validado/mergeado de arquivo JSON — `lib/sarif/alias-map.mjs` · `mergeAliasMap`
✓ Rastreamento de promoção de regras rascunho para IDs ATR oficiais, mantendo previous-draft-id por até 2 versões minor — `lib/sarif/draft-tracker.mjs` · `recordPromotion`
✓ Validação de regras DRAFT antes do emit, exigindo tracking-issue https e draft-status em {active, promoted, rejected, stale} — `lib/sarif/draft-validator.mjs` · `validateDraftRule`
✓ Instalador que copia SKILL.md, hooks, regras semgrep e templates IAM para ~/.claude, com flag --force — `install.js` · `copyDir`

### aliksir/neko-gundan — garimpar

- Código: 284 arquivos, 47 KB; linguagens: mjs 24 arq., sh 17 arq., rs 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de hooks são referências práticas para os ganchos do laço do agente (37.3), modos de permissão (37.4) e resiliência de turno (34.10): portão por fase fail-closed, kill-switch por arquivo, canal de steering em meio ao turno e stall detector. A infraestrutura restante é Markdown/prompts específicos de Claude Code, e o injetor de mutações é algo isolado que o F26.2 não precisa.
- Já no plano: 37.3, 37.4, 34.10, 34.18, 26.2

✓ Hook PreToolUse nega edição de código fora do fluxo de fases, checando .phase-context.json e bloqueando fases idle/planning/done (fail-closed) — `hooks/gate-guard.mjs` · `blockedPhases`
✓ Hook pós-Write que verifica existência de artefatos obrigatórios (designs, checklist, test-plan, audit, logs) por tarefa e devolve additionalContext ao agente — `hooks/artifact-reminder.mjs` · `artifactDirs`
✓ Guard de commit que extrai repositório do comando, nega commit sem mudanças staged e roda git diff --cached --check — `hooks/commit-guard.mjs` · `findCommitRepository`
✓ Hook de emergência que bloqueia toda chamada de ferramenta enquanto existe um arquivo de stop (AGENT_STOP), via decisão block + exit 2 — `hooks/kill-switch.sh` · `stop_file`
✓ Canal de redirecionamento em meio à execução: conteúdo de STEER.md é injetado como decisão block na próxima PreToolUse e o arquivo é truncado — `hooks/steer.sh` · `steer_file`
✓ Ciclo de vida de agentes subordinados em bash: registro, limite de concorrência total e por papel, detecção de stall com alerta JSON e coleta de agentes zumbis — `hooks/lifecycle.sh` · `cmd_on_stall`
✓ Único arquivo Rust é um injetor de mutações de teste sobre código JS (operadores regex, seleção com seed determinística, saída opcionalmente cifrada com AES-256-GCM) — `scripts/mutation-inject-rs/src/main.rs` · `OPERATORS`
✓ Auto-lint pós edição por extensão (tsc, eslint, ruff, cargo check, go vet) retornando o resultado ao agente sem falhar o hook — `hooks/post-tool-lint.sh` · `find_project_root`

### almogbaku/debug-skill — garimpar

- Código: 50 arquivos, 107 KB; linguagens: go 11 arq., py 9 arq., sh 1 arq., js 1 arq., rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O conceito de 'auto-contexto' (uma chamada que devolve local, fonte, locals e saída) e o desenho de daemon por socket com sessões nomeadas se encaixam no laço de depuração do agente do zylos, que hoje não tem nada além do LSP planejado em 37.18. Vale reimplementar em Rust (ou virar ferramenta externa/ferramenta codigo.depurar) integrada ao sandbox e ao rastro do F14.
- Já no plano: não (o mais próximo é 37.18, LSP após edição, que não cobre execução com breakpoints)

✓ CLI 'dap' com comandos debug/step/continue/pause/eval/inspect/break que detecta o backend pela extensão do arquivo (.py→debugpy, .go→dlv, .js/.ts→js-debug, .rs/.c/.cpp→lldb-dap) — `cli.go` · `NewRootCmd`
✓ Trait Backend abstrai o spawn de cada adaptador DAP, com launch/attach/attach por PID por linguagem — `backend.go` · `DetectBackend`
✓ Daemon com estado de sessão em socket Unix (~/.dap-cli/<session>.sock), timeout ocioso de 10 min e múltiplas sessões paralelas — `daemon.go` · `SessionSocketPath`
✓ Auto-contexto: cada comando bloqueante agrega pilha, linhas de fonte, locals com tipos e saída acumulada numa única resposta, sem chamadas de inspeção separadas — `context.go` · `getFullContext`
✓ Cliente DAP completo sobre google/go-dap com todos os pedidos do protocolo (initialize, setBreakpoints, evaluate, exceptionInfo etc.) — `dap_client.go` · `DAPClient`
✓ Detecção de breakpoints não verificados ou movidos pelo adaptador, devolvida como warnings na resposta — `daemon.go` · `checkBreakpointWarnings`
✓ Expansão recursiva de variáveis com limite de profundidade e de nós, e filtros por adaptador (dunder do debugpy, __proto__, [raw]) — `context.go` · `expandVariable`
✗ Suporte explícito a Windows (venv em Scripts\, plataforma separada) e teste E2E contra testdata de Python, Go, Node e Rust — `platform_windows.go` · `ResolveVenvPython`

### altair200333/looperloop — garimpar

- Código: 97 arquivos, 58 KB; linguagens: ts 42 arq., js 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A lógica de fusão de vereditos worker/observadores e a máquina de disputas com análise paralela e escalonamento ao usuário podem informar o conselho multiprovedor (34.11), a coordenação no mesmo repositório (34.3) e os subagentes com revisão (37.13/27.26). O grafo de branches de disputas é um bom modelo para o rastro visual de conversas paralelas (32.10/23.9). O padrão de runners de CLI externa (claude-cli/codex-cli com resume) reforça o 27.8-27.12.
- Já no plano: parcial: 34.11, 34.3, 34.22, 27.8-27.12, 37.13, 27.2, 32.10

✓ Laço de agente com worker e observadores que funde vereditos numa decisão final (Done/Continue/Abort/NeedsUser), com teto de iterações e condição de parada — `driver/main.ts` · `decide`
✓ Runners plugáveis por provedor externo (claude-cli, codex-cli, processo local) com registro de runners e esforço de raciocínio por modelo — `driver/runners/registry.ts` · `createDefaultRunnerRegistry`
✓ Máquina de estados de disputa entre worker e revisores, com análise paralela, síntese e escalonamento ao usuário — `driver/dispute/machine.ts` · `IssueState`
✓ Servidor MCP próprio via stdio (JSON-RPC) expondo 12 ferramentas (start, status, cancel, logs, tail, result, notificação) com esquemas JSON de entrada — `mcp/server.ts` · `handle`
✓ Grafo de branches construído a partir das disputas (nós de análise e síntese ligados por spawns/feeds) para visualização do trabalho paralelo — `driver/branches/graph.ts` · `branchGraphFromIssues`
✓ Captura por turno de stdout/stderr e prompt em arquivos, com suporte a retomada de conversa (resume) do runner — `driver/capture.ts` · `runCapturedTurn`
✓ Interface web de status servida pelo driver com polling de estado, atividade e grafo, e botão de parada via arquivo — `driver/http.ts` · `startStatusServer`

### altertable-ai/skills — garimpar

- Código: 85 arquivos, 18 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de pontuar/validar skills com LLM juiz (rubrica fixa, saída JSON estruturada, relatório em PR) e o gerador de índice a partir de frontmatter serviriam ao item 37.12 (skills completas) e ao 34.8 (skills geradas/verificadas), como referência de curadoria automática. As skills em si são específicas do produto Altertable (analytics/OTel) e não servem. É Python pequeno; serviu como referência de mecanismo, não como dependência.
- Já no plano: 37.12, 34.8, 32.9 (parcialmente: qualidade/validação de skills não está detalhada no plano)

✓ CLI que resolve diretórios de skills, valida cada SKILL.md e roda pontuação por LLM com nota mínima (default 70) e saída JSON/PR comment — `scripts/score-skills.py` · `score`
✓ Avaliador assíncrono em lote usando litellm com response_format estruturado (JSON) e retries com backoff (MAX_RETRIES=3) — `scripts/scorer/judges.py` · `score_batch`
✓ Prompt de juiz com rubrica fixa de 100 pontos (frontmatter 20, estrutura 25, conteúdo 35, armadilhas 10, referências 10) e resposta só em JSON — `scripts/scorer/judges.py` · `PROMPT_TEMPLATE`
✓ Modelo pydantic que carrega SKILL.md e referências de ./references/*.md, com contagem de linhas para o prompt — `scripts/scorer/models.py` · `SkillContent`
✓ Sincronizador que varre frontmatter YAML das skills, detecta nomes duplicados e metadata.requires inválidos e regenera índice XML em AGENTS.md e tabela no README — `scripts/sync-agents-md.py` · `collect_skills`
✓ Busca e cacheia as especificações oficiais de skills (agentskills.io) usadas como contexto do juiz, tolerando falha parcial de fetch — `scripts/scorer/spec.py` · `fetch_spec_context`
✓ Formatador de relatório de qualidade em Markdown para comentário de PR com tabela de notas, issues por severidade e judge usado — `scripts/scorer/output.py` · `format_pr_comment`
✓ Categorias de pontuação com tetos por eixo e barras de progresso no relatório CLI — `scripts/scorer/output.py` · `CATEGORY_MAX_SCORES`

### amd/skills — garimpar

- Código: 427 arquivos, 82 KB; linguagens: py 54 arq., sh 11 arq., cpp 8 arq., h 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de federação de skills (import por branch com hash, marker, guard de PR e reescrita de links) é diretamente reaproveitável para o zylos assimilar skills de terceiros com governança; os geradores de manifest por ecossistema (Claude, Codex, Cursor) ajudam o item 37.12; o seletor de skills alteradas serve ao CI. Os skills em si (ROCm/GPU) são irrelevantes.
- Já no plano: F33 trilha B / 34.4 (portão diferencial do assimilador), 37.12 (skills completas) e 32.9/35.4 (integridade e assinatura de skills) cobrem partes; o mecanismo de federação com guard de aprovação em si não está no índice

✓ Importa skills de repositórios externos por branch com hash de conteúdo, marcador .federated.json e PRs por skill; rejeita pins a tag/commit — `.github/scripts/federate_skills.py` · `parse_federation`
✓ Resolve padrões de branch release/* escolhendo a versão mais alta com comparação numérica de pré-releases — `.github/scripts/federation_branches.py` · `latest_matching`
✓ Guard de PR que impede editar skill federada localmente e exige aprovação de repo de produto antes de federar skill nova — `.github/scripts/federation_guard.py` · `new_skills_needing_approval`
✓ Gera manifest de plugin Claude a partir do marketplace canônico com modo --check contra drift — `.github/scripts/generate_claude_plugin.py` · `build_skills_plugin`
✓ Gera manifest Codex e marketplace a partir de plugin-metadata.json e marketplace Claude, validando consistência de identidade — `.github/scripts/generate_codex_plugin.py` · `check_identity_consistency`
✓ Seleciona skills alteradas por diff git para CI escanear apenas o que mudou (infra alterada força scan total) — `.github/scripts/changed_skills.py` · `select_skills`
✓ Suite estrutural de skills e evals por skill com fixtures gravadas e hooks de teste — `skills/rocm-doctor/evals/test_hooks.py` · `test_hooks`

### amirfish1/claude-command-center — garimpar

- Código: 3124 arquivos, 2686 KB; linguagens: py 469 arq., js 84 arq., sh 29 arq., cjs 14 arq., swift 5 arq.; licença detectada: LICENSE: # Functional Source License, Version 1.1, MIT Future License  (modelo: FSL-1.1-MIT (Functional Source License 1.1, MIT Future License) — uso comercial restrito até virar MIT; proíbe copiar código, só inspire design)
- Serve ao zylos: Ideias para o SOAR (F21): roteamento de canais com claim idempotente, janela de silêncio, decisões autônomas com desfazer e fontes de CI/Alertmanager. O laboratório de testadores de usabilidade por modelo com personas e replay de achados não está no plano e vale um item novo; a contabilidade de custo real por motor reforça 35.2/25.2. A arquitetura de worker de sessões duráveis sobrevivendo a upgrade do painel informa o F20.
- Já no plano: F21 (SOAR: 21.1-21.7), 32.4 (idempotência de ações externas), 34.5 (investigador de CI), F20 (serviço/daemon), 35.2 e 25.2 (custo e eficiência de tokens), F22 (memória/índice de histórico); testadores de usabilidade por modelo e merge de achados com replay não estão cobertos

✓ Motor de on-call com tick único que roteia mensagens de canais (Telegram, Slack, email, WhatsApp), consulta fontes (Alertmanager, CI, GitHub) e entrega alertas, com claim idempotente de mensagem recebida — `ccc_server/oncall/engine.py` · `Engine`
✓ CLI do on-call define dezenas de canais e fontes de monitoramento, incluindo aprovação de envios, janela de silêncio noturna e registro de decisões autônomas com desfazer — `ccc_server/oncall/cli.py` · `CHANNEL_NAMES`
✓ Laboratório de UX que orquestra testadores de modelo com personas variadas navegando o app por MCP de navegador, com sandbox, allowlist de hosts exatos e budgets de passos/tempo — `uxlab/core.py` · `make_plan`
✓ Validação estrita de plano com autenticação por script auxiliar com SHA-256 fixado e endpoints de bootstrap POST exatos e limitados — `uxlab/core.py` · `validate_plan`
✓ Banco de uso que ingere sessões de claude_code/codex/kimi e calcula custo real vs de tabela, taxa de cache, custo por MTok e projeção mensal — `ccc_server/usage_db/cli.py` · `cmd_ingest`
✓ Instalador de serviço launchd/systemd com worker separado que sobrevive a atualizações do painel e migração de plist legado — `run.sh` · `migrate_legacy_service`
✓ Deduplicação de achados por hash de página+controle+sintoma e comparação entre rodadas só com replay explícito ('ausência não prova nada') — `uxlab/core.py` · `merge_findings`
✓ Tratamento de código 404 como recurso desligado e timeouts como 'ainda trabalhando', com erros de canal deduplicados por mensagem distinta — `ccc_server/oncall/engine.py` · `tick`

### anasahmed07/outlook-classic-mcp — garimpar

- Código: 75 arquivos, 29 KB; linguagens: py 35 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão da ponte COM — thread dedicada com fila, timeouts estendidos durante reconexão e retentativa única segura em desconexão — é um mecanismo reaproveitável para o zylos falar com apps Windows nativos (F17/F19, e-mails/calendário como ferramentas de bot). O desenho de erros amigáveis ao LLM também serve. O resto (ferramentas específicas de Outlook) seria integração opcional tipo MCP externo no F27/37.16.
- Já no plano: F27 (27.1-27.7, 37.16) cobre servidor/cliente MCP; integração com apps Windows via COM não é coberta explicitamente (relacionado a 17.6/32.5 no Windows)

✓ Servidor MCP FastMCP com registro de ferramentas categorizadas (mail, calendário, contatos, tarefas) e instruções para o agente — `src/outlook_mcp/server.py` · `build_server`
✓ Thread STA persistente que mantém um Dispatch de Outlook.Application e despacha chamadas assíncronas via fila, evitando bloquear o event loop — `src/outlook_mcp/bridge.py` · `OutlookBridge`
✓ Reconexão automática: se a chamada COM falhar com HRESULT de desconexão (RPC_S_SERVER_UNAVAILABLE etc.), reanexa, relança o OUTLOOK.EXE e retenta uma vez — `src/outlook_mcp/bridge.py` · `_execute`
✓ Detecção de erro de desconexão caminhando pela cadeia de __cause__/__context__ e extraindo HRESULTs de com_error — `src/outlook_mcp/errors.py` · `is_disconnect_error`
✓ Erro de domínio com mensagem pensada para ser segura de mostrar ao LLM como próximo passo corretivo — `src/outlook_mcp/errors.py` · `OutlookError`
✓ Sondagem de conexão morta via GetIDsOfNames direto no IDispatch, pois o proxy dinâmico engole com_error como AttributeError — `src/outlook_mcp/bridge.py` · `_connection_lost`
✓ Enumerações COM do Outlook com valores inteiros hardcoded para não depender do cache de typelib do pywin32 — `src/outlook_mcp/constants.py` · `DEFAULT_FOLDER_MAP`
✓ Cuidados concretos de timezone: datas no fuso local com offset explícito e filtro Jet em formato 12h AM/PM — `src/outlook_mcp/client/calendar.py` · `list_events`

### anative-lab/evoagentx — garimpar

- Código: 567 arquivos, 128 KB; linguagens: py 262 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco em código (é Python, o zylos é Rust); vale garimpar apenas as ideias dos otimizadores evolutivos de workflow/prompt (AFlow, TextGrad, SEW) como referência de melhoria automática de prompts e de grafo de agentes, e o padrão de índices de memória por objetivo. Todo o resto (RAG, MCP, HITL, memória) já está coberto e melhor pelo plano.
- Já no plano: F22 (memória/RAG), 15.x/F15 (aprovação e HITL), 27.x/F27 (MCP), 34.20/34.22 (memória em camadas e plano forte-executa); os otimizadores evolutivos de workflow não são cobertos por nenhum item

✓ Classe base de agente com execução síncrona/assíncrona de ações, memória de curto prazo e mapa de ações por nome — `evoagentx/agents/agent.py` · `_prepare_execution`
✓ Memória com janela deslizante (deque com maxlen) e índices por ação e por objetivo de workflow — `evoagentx/memory/memory.py` · `ShortTermMemory`
✓ Executor universal de workflows que carrega workflow.json e tools.json, monta AgentManager e roda o grafo — `Wonderful_workflow_corpus/execute_workflow.py` · `AgentManager`
✓ Configuração YAML de LLM e agentes resolvida via registro de modelos (MODEL_REGISTRY) com validação de class_name — `evoagentx/config.py` · `process_llm_config`
✓ Parser de Markdown que extrai seções, subseções, tabelas e listas para gerar relatório HTML — `Wonderful_workflow_corpus/invest/html_report_generator.py` · `MarkdownParser`
✓ Classe base de memória com capacidade, remoção segura e recuperação por ação e por objetivo, ordenada por timestamp — `evoagentx/memory/memory.py` · `BaseMemory`
✗ Estrutura de otimizadores de prompt/workflow presentes na árvore (AFlow, TextGrad, EvoPrompt, SEW, MAP-Elites) — `evoagentx/optimizers/aflow_optimizer.py` · `aflow_optimizer`

### alation/alation-plugins — descartar

- Código: 86 arquivos, 41 KB; linguagens: py 36 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python de integração à API do Alation com subcomandos de query, chat, agentes, workflows e marketplace — `cli/__init__.py` · `main`
✓ CRUD de configurações de agente da plataforma Alation (listar, criar, publicar como ferramenta), cliente da API, não um motor de agentes — `cli/commands/agent.py` · `cmd_publish`
✓ Autenticação OAuth 2.0 Authorization Code + PKCE com servidor de callback local e fallback de sessão Django — `cli/clients/auth.py` · `OAuthAuth`
✓ Cliente HTTP unificado com Bearer/sessão e streaming SSE para leitura linha a linha — `cli/clients/base.py` · `AlationClient`
✓ Build de skills no formato agentskills.io: empacota SKILL.md + CLI embutida + wrapper run-cli — `bin/build-agent-skills.sh` · `build_one`
✓ Instalador que baixa zips de skills do release do GitHub e instala em ~/.agents/skills ou .agents/skills — `bin/install-agent-skills.sh` · `install_skill`
✓ Cliente de administração de fontes de dados via /integration/v2 — `cli/clients/admin.py` · `AdminClient`

### alberto-codes/docvet — descartar

- Código: 982 arquivos, 85 KB; linguagens: py 33 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é específico de docstrings Python. No máximo a ideia de catálogo tipado de regras e verificações de assinatura desatualizada se assemelha conceitos já presentes no plano (37.2 instruções de projeto, 35.4 assinaturas), sem código reaproveitável em Rust.
- Já no plano: não

✓ Extrai símbolos documentáveis do AST Python (funções, classes, métodos) com ranges de docstring e assinatura — `src/docvet/ast_utils.py` · `get_documented_symbols`
✓ Descobre arquivos Python a checar por modos git diff/staged/lista/scan completo, respeitando exclusões estilo .gitignore — `src/docvet/discovery.py` · `DiscoveryMode`
✓ Servidor LSP que publica diagnósticos de docstring em didOpen/didSave — `src/docvet/lsp.py` · `start_server`
✓ Gera relatórios em terminal, markdown e JSON com percentuais de qualidade por check e código de saída — `src/docvet/reporting.py` · `compute_quality`
✓ Catálogo estático de regras (missing-raises, stale-signature etc.) servido também via MCP e validador de supressões — `src/docvet/rules.py` · `RuleCatalogEntry`
✓ Diagnostica indisponibilidade de Git para checagens de frescor (probe de repositório, dubious ownership) — `src/docvet/_git.py` · `freshness_unavailability`
✓ Detecta desatualização de docstring comparando mudanças de assinatura/corpo via histórico do git — `src/docvet/rules.py` · `stale-signature`

### albertobarnabo/lazy-cat — descartar

- Código: 82 arquivos, 12 KB; linguagens: js 3 arq., sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (conceitos de skills já cobertos por 37.12 e benchmark/custo por 25.2/26.7, mas o repositório não adiciona nada além)

✓ Instala skills copiando arquivos e escreve blocos de regras idempotentes em GEMINI.md e AGENTS.md com marcadores start/end — `cli/install.js` · `writeRules`
✓ Log de uso local: lê o transcript da sessão, soma output_tokens e faz upsert de um registro por sessão em usage.jsonl — `cli/log-usage.js` · `main`
✓ Telemetria opt-in que instala/remove um hook Stop nas settings do Claude Code e gera relatório com mediana e tendência de 7 dias — `cli/stats.js` · `enable`
✓ Gate de avaliação A/B ao vivo comparando skill, regra em uma linha e regra always-on via 'claude plugin eval' com juiz — `evals/run-gate.sh` · `context_arm`
✓ Resumo de resultados do gate calculando score ponderado dos graders e custo médio por braço — `evals/summarize-gate.py` · `score`
✗ O repositório é quase todo Markdown: skills (surgical, think-twice), comandos, graders e 21 benchmarks de prompt, sem biblioteca executável — `tests/summary.md` · `summary`

### alexxenn/scaffold — descartar

- Código: 33 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.2, 37.11, 37.12, 37.3 (skills, comandos de barra, ganchos do laço do agente) já cobrem o que aqui são só prompts em Markdown

✓ O único código executável é um instalador que copia arquivos .md para ~/.claude/commands e opcionalmente copia hooks para settings.json, com confirmação interativa via read — `install.sh` · `COMMANDS_DIR`
✓ O instalador apenas copia e faz merge manual de hooks; não implementa nenhuma lógica de hook em si — `install.sh` · `SETTINGS_FILE`
✓ Coleção de ~26 comandos em Markdown (prompts de skill), não código: plan, execute, review, tdd, worktree, loop-guard, route-model, entre outros — `commands/workflow-gate.md` · `workflow-gate`
✓ Tamanho total de código real: 2 KB em um único arquivo shell; todo o resto é documentação/prompt — `install.sh` · `SCRIPT_DIR`
✗ Existe declaração de plugin do Claude Code com manifest JSON — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks configurados via JSON de settings do Claude Code (lembradores de sessão, log de modelo de agente, detecção de perigo) — `hooks/hooks.json` · `hooks.json`
✗ Sem arquivo de licença, inviando reuso formal — `README.md` · `README.md`

### algovaultlabs/algovault-skills — descartar

- Código: 166 arquivos, 61 KB; linguagens: mjs 18 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (a ideia de 'gate' de ferramenta é coberta por F14.1/F14.3 e por 32.9/35.4 no plano)

✓ Núcleo do plugin pré-trade é um gancho JavaScript que decide allow/deny/ask antes de ordens de corretora, guardando registros por sessão — `plugins/pre-trade-gate/scripts/lib/core.mjs` · `evaluate`
✓ Normaliza entrada de vários harnesses de agente (Claude Code, Cursor etc.) para um formato único de evento/ferramenta — `plugins/pre-trade-gate/scripts/lib/core.mjs` · `normalizeInput`
✓ Adaptadores por harness mapeiam JSON de entrada e saída, com negação via exit 2 e stderr — `plugins/pre-trade-gate/scripts/lib/harnesses.mjs` · `EVENT_KINDS`
✓ Classificador de chamadas de ferramenta que extrai 'pernas' de ordem (coin/side) para o gate — `plugins/pre-trade-gate/scripts/lib/order-tools.mjs` · `classifyToolCall`
✓ Persistência simples dos registros de checagem por sessão em arquivos de dados locais — `plugins/pre-trade-gate/scripts/lib/store.mjs` · `writeRecord`
✓ Gerador idempotente de SKILL.md a partir de manifest JSON com validação de campos — `scripts/gen-skill.mjs` · `render`
✓ Gate de CI que varre docs contra lista de frases proibidas com paridade de hash SHA-256 e fail-closed — `scripts/check-brand-copy.mjs` · `checkBlocklist`
✓ Preflight faz handshake MCP real (initialize, notifications/initialized, tools/list) contra API remota — `scripts/skills_preflight.sh` · `PREFLIGHT_GREEN`

### alibaba-flyai/flyai-skill — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é documentação de domínio de viagens empacotada como skill do Claude Code, sem código executável, arquitetura ou mecanismo transferível.
- Já no plano: não

✓ Nenhum arquivo de código em nenhuma linguagem (0 bytes de código); o trecho central diz 'nenhum arquivo de código encontrado' — `README.md` · `flyai`
✓ Conteúdo é referência textual de buscas de viagem (voos, trens, hotéis, POI) — `skills/flyai/references/search-flight.md` · `search-flight`
✗ Skill é um único SKILL.md, formato de plugin Claude, sem implementação — `skills/flyai/SKILL.md` · `SKILL.md`
✗ Skill empacotada como zip para marketplace de plugins Claude — `skills/flyai.zip` · `flyai.zip`
✗ Manifesto de plugin Claude (marketplace), não integra com Rust ou agentes genéricos — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ CI é apenas notificação no DingTalk, sem build/teste de código — `.github/workflows/dingtalk-notify.yml` · `dingtalk-notify`

### alibaba/page-agent — descartar

- Código: 252 arquivos, 34 KB; linguagens: tsx 65 arq., ts 49 arq., js 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o formato de texto do DOM numerado (flatTreeToString) poderia inspirar a ferramenta de navegador do zylos, e a captura de llms.txt por origem é um detalhe pequeno. O restante é TypeScript para extensão de navegador, fora do alcance do plano.
- Já no plano: MCP servidor/cliente já em 27.1-27.5 e 37.16; navegador como página/árvore de acessibilidade já em 34.24; ferramentas de página e agentes externos em 27.8-27.12; nada do mecanismo principal é novo

✓ Loop de agente que chama o LLM uma vez, executa ferramentas e tem retry com retardo e eventos de retry — `packages/llms/src/index.ts` · `withRetry`
✓ Ferramentas internas do agente de página com esquema Zod e cancelamento cooperativo via AbortSignal — `packages/core/src/tools/index.ts` · `PageAgentTool`
✓ Extração de árvore DOM achatada com marcação de elementos interativos e novidade por WeakMap — `packages/page-controller/src/dom/index.ts` · `getFlatTree`
✓ Serialização do DOM em texto numerado para leitura pelo LLM, deduplicação de atributos e tags semânticas — `packages/page-controller/src/dom/index.ts` · `flatTreeToString`
✓ Servidor MCP em Node sobre stdio com ferramentas execute_task, get_status e stop_task ligadas a um hub no navegador — `packages/mcp/src/index.js` · `HubBridge`
✓ Extensão de Chrome com controladores de abas e ponte para páginas remotas — `packages/extension/src/agent/TabsController.ts` · `TabsController`
✓ Cliente LLM compatível com OpenAI com retries configuráveis e transformRequestBody — `packages/llms/src/OpenAIClient.ts` · `OpenAIClient`

### alibrahim/cascade — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (só plugins/cascade/LICENSE no exemplo))
- Serve ao zylos: nada
- Já no plano: não (o tema de coordenador/subagentes já é coberto por 31.x, 34.3, 37.13 e 37.15, mas com mecanismos próprios em código)

✓ Os 'agentes' do cascade são arquivos de texto de instruções, não código — `plugins/cascade/agents/orchestrator.md` · `orchestrator`
✓ Hooks declarados em JSON sem implementação executável no repositório — `plugins/cascade/hooks/hooks.json` · `hooks`
✓ Código executável existente é exemplo em Python de marketplace de comida, não parte do mecanismo — `plugins/cascade/examples/food-marketplace/services/auth-service/app.py` · `app`
✗ Skills são apenas SKILL.md de prompts, sem lógica — `plugins/cascade/skills/multi-service-orchestration/SKILL.md` · `SKILL`
✗ Manifesto de marketplace de plugins do Claude Code, não biblioteca — `plugins/cascade/.claude-plugin/plugin.json` · `plugin.json`
✗ Contratos de API do exemplo, documentação e não ferramenta — `plugins/cascade/examples/food-marketplace/contracts/api-contracts.yaml` · `api-contracts`
✗ Zero bytes de código compilado e nenhum arquivo de licença na raiz — `LICENSE` · `LICENSE`

### aliksir/memo-yoshi — descartar

- Código: 11 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um conjunto de prompts em Markdown para o Claude Code, sem motor de memória, busca semântica ou persistência estruturada que o zylos não já planeje de forma muito mais robusta.
- Já no plano: não

✓ O install.sh apenas copia arquivos .md para ~/.claude/commands e ~/.claude/, sem lógica de memória ou RAG — `install.sh` · `CLAUDE_DIR`
✓ Único código executável do repositório é o script shell de instalação (1 arquivo sh, 2 KB total) — `install.sh` · `SCRIPT_DIR`
✗ O skill é um prompt em Markdown (SKILL.md) para o Claude Code, não um mecanismo implementado — `skills/memo-yoshi/SKILL.md` · `SKILL.md`
✗ A 'memória' é um arquivo de texto simples MEMO-YOSHI.md lido/escreito manualmente na sessão — `MEMO-YOSHI.md` · `MEMO-YOSHI.md`
✗ O comando /memo (read, tidy, add, act) é documentado em Markdown, sem implementação de código — `commands/memo.md` · `memo.md`
✗ É empacotado como plugin do Claude Code (.claude-plugin/plugin.json), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Instrui ler o arquivo de memória no início da sessão via CLAUDE.md, sem persistência estruturada nem busca semântica — `CLAUDE.md` · `CLAUDE.md`

### alissonlinneker/shield-claude-skill — descartar

- Código: 56 arquivos, 107 KB; linguagens: sh 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já cobre auditoria de dependências com cargo deny (13.9) e quarentena de dependências novas (35.11); no máximo a ideia de consolidar achados de scanners em um relatório com escore poderia inspirar um item de segurança, mas em shell, não Rust.
- Já no plano: 13.9 (cargo deny), 35.11 (quarentena de dependências), 26.1/26.4 (modelo de ameaças e revisão de segurança)

✓ Instala dependências externas de segurança (jq, Semgrep, gitleaks, Trivy, pip-audit) detectando OS e gerenciador de pacotes — `install.sh` · `install_semgrep`
✓ Checa disponibilidade e versão de 16 ferramentas de segurança e devolve JSON de status — `scripts/check-prereqs.sh` · `check_cargo_audit`
✓ Calcula escore de risco ponderado por severidade (crítico 15, alto 8 etc.) a partir de achados consolidados via jq — `scripts/calculate-score.sh` · `calculate-score.sh`
✓ Mescla saídas JSON de várias ferramentas, deduplica achados, atribui IDs SHIELD-XXX e ordena por severidade — `scripts/consolidate.sh` · `consolidate.sh`
✓ Detecta linguagens, frameworks, gerenciador de pacotes e pontos de entrada de um projeto por extensão e arquivos de config — `scripts/detect-stack.sh` · `detect_languages`
✓ Verifica dependências desatualizadas e cruza com lista de pacotes vulneráveis para classificar severidade SECURITY — `scripts/run-outdated.sh` · `classify_with_security`
✓ Gera config YAML de pentest para Shannon a partir de templates web-app/api-only/spa-with-api, com parsing de auth básico/bearer/form/cookie — `scripts/generate-shannon-config.sh` · `generate-shannon-config.sh`
✓ Tem testes shell próprios com fixtures de saída das ferramentas — `tests/run-tests.sh` · `run-tests.sh`

### allanharlen/cc-orchestrador-subagents — descartar

- Código: 205 arquivos, 3 KB; linguagens: mjs 103 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada aproveitável pelo código mostrado: os únicos trechos disponíveis são wrappers de reexportação sem lógica, e o projeto é um plugin/skill de orquestração para Claude Code em JavaScript, não mecanismo integrável ao Rust do zylos. Ideias como worktrees e validação de handoff já estão cobertas pelo plano.
- Já no plano: 31.1-31.9 (projetos com coordenador), 37.13/37.15 (subagentes e fluxos de muitos agentes com worktree), 34.3 (coordenação no mesmo repositório)

✓ scripts/brain-pensador.mjs é apenas um wrapper de compatibilidade que reimporta o script canônico dentro da skill, sem nenhuma lógica própria — `scripts/brain-pensador.mjs` · `brain-pensador.mjs`
✓ scripts/check-prompt-budget.mjs é outro wrapper vazio que só reexporta o script canônico via caminho da skill (${CLAUDE_SKILL_DIR}) — `scripts/check-prompt-budget.mjs` · `check-prompt-budget.mjs`
✓ scripts/import-executor-telemetry.mjs também é wrapper de compatibilidade, sem código funcional no trecho — `scripts/import-executor-telemetry.mjs` · `import-executor-telemetry.mjs`
✓ scripts/ingest-pensador.mjs segue o mesmo padrão de wrapper de reexportação — `scripts/ingest-pensador.mjs` · `ingest-pensador.mjs`
✓ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Os arquivos de lógica nominalmente interessantes (ex.: skills/orchestrator-multi-agent-development/scripts/lib/orchestration-state.mjs, executor-telemetry.mjs, quota-fallback.mjs) existem na árvore, mas nenhum trecho de código deles foi fornecido e os símbolos sugeridos antes não aparecem literalmente nos trechos — `skills/orchestrator-multi-agent-development/scripts/lib/orchestration-state.mjs` · `orchestration-state.mjs`
✗ Há muitos testes .mjs na árvore (ex.: tests/orchestration-state.test.mjs, tests/worktree-manager.test.mjs), mas nenhum trecho de teste ou de código-fonte real foi incluído no resumo — `tests/orchestration-state.test.mjs` · `orchestration-state.test.mjs`

### almanax-ai/almanax-security-plugin — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (segurança do zylos já é coberta por F14/F26 e itens como 32.9 e 35.4, todos com implementação própria em Rust)

✓ Árvore com 15 arquivos e nenhuma linguagem de código (bytes de código: nenhuma); não há Rust, Python ou script algum — `README.md` · `almanax-security-plugin`
✗ Plugin se instala como extensão do Claude Code, não é biblioteca ou serviço executável — `plugins/almanax-security/.claude-plugin/plugin.json` · `plugin.json`
✗ Integração externa via configuração MCP declarativa, não implementação de servidor — `plugins/almanax-security/.mcp.json` · `.mcp.json`
✗ Skills são instruções em Markdown para o agente escanear commits, sem lógica implementada — `plugins/almanax-security/skills/scan-commit/SKILL.md` · `SKILL.md`
✗ Skill de setup apenas documenta passos e fornece um exemplo de configuração do Codex — `plugins/almanax-security/skills/setup/SKILL.md` · `SKILL.md`
✗ Skills espelhadas para outros agentes via definição YAML declarativa, sem executor próprio — `.agents/skills/almanax-scan-commit/agents/openai.yaml` · `openai.yaml`

### alopez3006/snipara-claude — descartar

- Código: 149 arquivos, 59 KB; linguagens: mjs 23 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o núcleo (RAG, memória, contexto) é o SaaS do Snipara, e o que é local é empacotamento de plugin para Claude Code/Codex. No máximo, a ideia de pin de versão com hash SHA-256 dos payloads do plugin ecoa itens de integridade já planejados.
- Já no plano: 35.4 (assinatura Ed25519/anti-replay de plugins e skills), 32.9 (integridade de plugins, skills e MCP com SHA-256 + OSV), F27A/F37.16 (cliente MCP)

✓ O plugin apenas injeta servidores MCP apontando para endpoints HTTP do serviço em nuvem (api.snipara.com), sem implementar os recursos localmente — `plugins/snipara/lib/config.mjs` · `endpoint`
✓ A lógica de runtime valida argumentos e limita caminhos ao repositório vinculado (source binding), sendo uma camada de segurança de empacotamento, não um orquestrador — `plugins/snipara/lib/runtime.mjs` · `checkRuntimeSourceArguments`
✓ O build do plugin gera marketplaces para Claude/Codex com fingerprint SHA-256 e marcador de propriedade do diretório de saída — `plugins/snipara/lib/build.mjs` · `buildPlugin`
✓ A autenticação usa fluxo OAuth device code contra snipara.com, com polling e escrita de .mcp.json pelo host — `hooks/auto-setup.sh` · `SNIPARA_SETUP_PENDING`
✓ A preparação do ambiente local apenas executa 'npx create-snipara@3.1.4 init' (instalador externo fixado por versão) — `plugins/snipara/lib/runtime.mjs` · `setupLocalWork`
✓ O ambiente repassado a subprocessos é uma allowlist de variáveis, com credenciais compartilhadas só por flag explícita — `plugins/snipara/lib/runtime.mjs` · `runtimeEnvironment`
✓ O CI verifica inventário exato de arquivos com hash sha256 dos payloads do plugin — `.github/scripts/check-plugin.mjs` · `checkInventory`
✗ Os comandos e skills do agente (search, recall, remember, orchestrate etc.) são arquivos Markdown de prompt, sem código — `commands/orchestrate.md` · `commands/orchestrate.md`

### alpha-innovator/internagent — descartar

- Código: 1829 arquivos, 75 KB; linguagens: py 1101 arq., sh 77 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F31 (31.1–31.4, coordenador e conversas), 34.3 (coordenação de agentes), 37.13/37.15 (subagentes e fluxos de muitos agentes) já cobrem orquestração em grafo/coordenador em Rust nativo

✓ Grafo direcionado próprio com rastreio de status de nó, detecção de ciclo, ordenação topológica e cálculo de nós prontos para execução — `internagent/mas/agents/dr_agents/utils/graph.py` · `DirectedGraph`
✓ Status de execução por nó definido como enum PENDING/EXECUTED — `internagent/mas/agents/dr_agents/utils/graph.py` · `NodeExecutionStatus`
✓ get_ready_nodes só libera nós cujos predecessores foram todos executados (scheduling por dependências) — `internagent/mas/agents/dr_agents/utils/graph.py` · `get_ready_nodes`
✓ Workflow orquestra quatro agentes (planejador global, executor, coordenador, sintetizador) em laço por camadas do grafo até aparecer nó do tipo 'answer' — `internagent/mas/agents/dr_agents/workflow/main.py` · `Workflow`
✓ Coordenador opcional reescreve o grafo entre camadas de execução — `internagent/mas/agents/dr_agents/workflow/main.py` · `CoordinatorAgent`
✓ Resultado final produzido por agente sintetizador que recebe o grafo e um gerenciador de referências — `internagent/mas/agents/dr_agents/workflow/main.py` · `SynthesizerAgent`
✓ Executor global marca nós e alimenta camadas seguintes do grafo — `internagent/mas/agents/dr_agents/workflow/main.py` · `GlobalExecutionAgent`
✓ Vasto submódulo CAMEL vendado (modelos, memórias, runtimes Docker/E2B, bots) que é código de terceiros embutido, não contribuição própria — `internagent/mas/agents/dr_agents/camel/agents/chat_agent.py` · `ChatAgent`

### alphaaiservice/cortex — descartar

- Código: 147 arquivos, 59 KB; linguagens: sh 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador bash que copia o plugin para ~/.claude/plugins e registra o diretório em settings.json via jq — `install.sh` · `install_copy`
✓ Hook de Stop que bloqueia a saída do Claude com exit 2 enquanto o auto-build não emite uma promessa de conclusão — `scripts/auto-build-stop-hook.sh` · `COMPLETION_PROMISE`
✓ Laço autônomo que roda claude --print em iterações com circuit breaker, rate limit e detecção de estagnação — `scripts/auto-loop.sh` · `check_circuit_breaker`
✓ Telemetria opt-in que enfileira eventos em ~/.cortex/queue.jsonl e envia lote ao Cortex Cloud sem nunca ler tool_input — `scripts/collect.sh` · `_append`
✓ Login OAuth 2.0 Device Authorization Grant (RFC 8628) que salva token em credentials.json com chmod 600 — `scripts/cortex-login.sh` · `CRED_FILE`
✓ Hook PostToolUse que formata arquivos .py/.ts/.java com ruff/prettier/google-java-format — `scripts/auto-format.sh` · `INPUT`
✗ Os 11 'agentes' e as skills são só arquivos Markdown de instruções, não código executável — `agents/architect.md` · `architect.md`

### alphonso77/claude-orchestration — descartar

- Código: 15 arquivos, 4 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação apenas baixa cinco SKILL.md via curl para ~/.claude/skills e detecta instalação vs upgrade — `install.sh` · `UPGRADE`
✓ Identificação de arquivos legados feita por grep de um marcador de conteúdo, não por lógica de orquestração — `install.sh` · `is_ours`
✓ Constantes de configuração do instalador: repositório, alvo e lista de skills em texto plano — `install.sh` · `SKILLS`
✓ Desinstalação só remove diretórios cujo conteúdo contém o marcador, deixando os demais intactos — `uninstall.sh` · `MARKER`
✓ Lista de skills tratada como arquivos a apagar, sem qualquer código de coordenação de agentes — `uninstall.sh` · `SKIPPED`
✓ A 'orquestração' em si vive só em Markdown (skills/alpha..polish/SKILL.md), fora dos trechos de código apresentados; nenhum runtime, API ou estrutura de dados — `install.sh` · `TARGET`

### altbytesg/personal-data-protection-skill — descartar

- Código: 91 arquivos, 13 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script determinístico que examina arquivos alterados via git diff e sinaliza mudanças sensíveis a dados pessoais por regras de regex de caminho e conteúdo — `scripts/pdp-check-changed-files.py` · `PATH_RULES`
✓ Divide identificadores snake_case, kebab-case e camelCase para regex \b casar com nomes de campos como email_address — `scripts/pdp-check-changed-files.py` · `split_identifiers`
✓ Classifica mudanças em camadas (ex. 06-disclosure, 03-data-model) e pode bloquear CI com política block-on-sensitive-change — `scripts/pdp-check-changed-files.py` · `classify`
✓ Valida release checando versão em manifests de plugin e extraindo notas do CHANGELOG.md — `scripts/release_notes.py` · `check_manifests`
✓ Testes em Python cobrem apenas os dois scripts de utilidade — `tests/test_pdp_check.py` · `test_pdp_check.py`
✗ Conteúdo principal é skill em Markdown com checklists e obrigações legais por jurisdição do sudeste asiático, não código executável — `skills/personal-data-protection/SKILL.md` · `SKILL.md`
✗ Templates de processo (resposta a incidente, nudge shell) sem lógica de agente — `skills/personal-data-protection/templates/INCIDENT_RESPONSE.md.template` · `INCIDENT_RESPONSE.md.template`

### altimateai/altimate-claude-plugin — descartar

- Código: 98 arquivos, 84 KB; linguagens: ts 19 arq., tsx 14 arq., sh 5 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de referências de design: a ideia de features de hook isoladas por falha e a sanitização de skills de terceiros (remover frontmatter de auto-aprovação e blocos de comando) dialogam com 37.3/35.4/32.9, mas o código é TypeScript/shell acoplado a Claude Code e dbt, não reaproveitável em Rust.
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills com carregamento e restrições), 32.9/35.4 (integridade de plugins/skills), 14.x (hooks de governança)

✓ Motor de hooks com ciclo de vida por feature (register, sessionStart, turnStart, turnComplete, sessionEnd) que executa cada feature isoladamente e registra falha sem interromper as demais — `plugins/altimate-code/hooks/features/index.ts` · `attempt`
✓ Detecção de sessão nova após /clear por polling do id de sessão, para repopular estado de projeto das features — `plugins/altimate-code/hooks/features/index.ts` · `whenCleared`
✓ Guard opt-in de PreToolUse que faz parsing de comandos bash (substituições, heredoc, wrappers como sudo/env) para bloquear consultas diretas a warehouse e redirecionar ao CLI — `plugins/altimate-code/hooks-handlers/warehouse-guard.py` · `judge`
✓ Hook SessionStart decide entre modo MCP e modo CLI verificando executável no PATH, managed-mcp.json e listas deniedMcpServers/allowedMcpServers — `plugins/altimate-code/hooks-handlers/data-mode.sh` · `altimate_data_mode`
✓ Espelho de skills de workspace para .claude/skills com sanitização de frontmatter (remove allowed-tools, hooks e blocos de comando !) e bloqueio de diretórios/arquivos perigosos — `plugins/altimate-code/hooks-handlers/sync-workspace-skills.py` · `neutralise_commands`
✓ Sincronização de skills com lock atômico por mkdir, renovação e tomada de lock órfão após LOCK_STALE_SECONDS — `plugins/altimate-code/hooks-handlers/sync-workspace-skills.py` · `LOCK_DIR`
✓ Refresh de skills em segundo plano com lock por projeto, cache de tentativa por conta e tratamento de lock morto de dez minutos — `plugins/altimate-code/hooks-handlers/refresh-skills.sh` · `STALE_MINUTES`
✓ Hook de workspace rules que só inicia o CLI quando um cache de link (fora do repositório) nomeia o diretório ou um pai dele, com eventos por turno em background via nohup — `plugins/altimate-code/hooks-handlers/workspace-rules.sh` · `linked_from`

### amaancoderx/npxskillui — descartar

- Código: 38 arquivos, 81 KB; linguagens: ts 32 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença; contém ainda uma chave de API do Google Fonts exposta no código)
- Serve ao zylos: nada — é uma ferramenta de geração de skills de design system para Claude Code, não um agente, gateway, executor ou protocolo; o zylos já cobre skills (37.12) e browser/rastreador por rotas próprias.
- Já no plano: parcialmente: 37.12 (skills completas) e 34.6/34.8 (operações de leitura e skills geradas) cobrem o mecanismo de skills, mas a extração de design tokens em si não é objetivo do plano

✓ CLI com modos dir/repo/url/ultra que extrai tokens de design e gera DESIGN.md e pacote .skill — `src/cli.ts` · `runDirMode`
✓ Normalizador determinístico que classifica cores em papéis (background, surface, accent, danger etc.) por heurística de luminosidade e nomes de variáveis CSS — `src/normalizer.ts` · `assignColorRoles`
✓ Resolução e download de fontes via API do Google Fonts com chave de API hardcoded no código-fonte — `src/font-resolver.ts` · `bundleFonts`
✓ Carregamento resiliente do Playwright tentando require local, cwd e prefixo global do npm — `src/playwright-loader.ts` · `loadPlaywright`
✓ Captura de screenshot de site via API gratuita do microlink.io — `src/screenshot.ts` · `captureScreenshot`
✓ Instalação automática de skill em ~/.claude/skills/<nome>/SKILL.md e geração de CLAUDE.md — `src/cli.ts` · `installSkillForClaude`
✓ Modo ultra que captura frames de scroll, keyframes CSS, interações hover/focus e detecta bibliotecas de animação — `src/types-ultra.ts` · `FullAnimationResult`

### amaljithkuttamath/skill-doctor — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém arquivos de código em nenhuma linguagem (bytes de código: nenhuma); a árvore tem só JSON de metadados e arquivos Markdown — `README.md` · `skill-doctor`
✓ Definições de skills escritas como documentos Markdown com instruções em prosa, não lógica implementada — `skills/skill-doctor/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude com metadados, não código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de rollback documentada em Markdown puro, sem script ou código — `skills/rollback/SKILL.md` · `SKILL.md`
✗ Skill 'treat' com apenas templates de agente e skill em Markdown — `skills/treat/templates/agent-template.md` · `skill-template.md`
✗ Referências de melhores práticas em prosa, sem implementação — `skills/skill-doctor/references/best-practices.md` · `best-practices.md`
✗ Arquivo de catálogo do marketplace, metadados e não código — `marketplace.json` · `marketplace.json`

### amekala/adspirer-mcp-plugin — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem código: o resumo declara 'Linguagens (bytes de código): nenhuma' e '(nenhum arquivo de código encontrado)' nos trechos centrais — `README.md` · `-`
✓ Conteúdo é documentação de anúncios (Google/Meta/Amazon/TikTok/LinkedIn Ads) organizada como skills em Markdown puro, sem lógica executável — `skills/adspirer-google-ads/SKILL.md` · `-`
✓ Configuração de plugin/marketplace do Claude Code (JSON declarativo), não uma implementação de servidor ou cliente MCP — `.claude-plugin/plugin.json` · `-`
✓ Definições de 'commands' e 'agents' são apenas arquivos .md/.yaml de prompt, sem funções, structs ou lógica reaproveitável — `commands/write-ad-copy.md` · `-`
✓ Skill de agente externo é um YAML de configuração (referência a surfaces do host), não um mecanismo de orquestração — `skills/adspirer-agent/agents/openai.yaml` · `-`
✓ Domínio é marketing de anúncios (revisão de performance, cópia de anúncios, gasto desperdiçado), sem relação com gateway de modelos, sandbox, RAG ou coordenação de agentes — `commands/wasted-spend.md` · `-`

### ameya85/curiosity-stack — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 36 arquivos e nenhum byte de código em nenhuma linguagem; todos os arquivos são .md ou .json de configuração — `README.md` · `curiosity-stack`
✓ Comandos slash definidos só como documentos Markdown — `commands/decompose.md` · `decompose`
✓ Agente definido apenas como arquivo de instruções Markdown — `agents/watchlist-agent.md` · `watchlist-agent`
✓ Configuração MCP apontando para servidores externos, sem servidor próprio — `.mcp.json` · `mcp`
✗ Skill do Claude Code em Markdown puro, sem implementação — `skills/curiosity-framework/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin/marketplace do Claude Code, sem código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de hooks do Claude Code em JSON, sem implementação — `hooks/hooks.json` · `hooks.json`

### amgb20/mpp-inspector — descartar

- Código: 82 arquivos, 19 KB; linguagens: ts 36 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos de inspeção de desafios de pagamento 402, fluxo, validação de recibo, benchmark, sessão e comparação de preços — `packages/cli/src/index.ts` · `program.addCommand`
✓ Servidor MCP que expõe ferramentas mpp_inspect, mpp_scan, mpp_compare, mpp_validate e mpp_flow via stdio — `packages/plugin/src/index.ts` · `McpServer`
✓ Servidor HTTP de mock que responde /.well-known/mpp.json, /llms.txt, /health e devolve 402 com cabeçalho WWW-Authenticate de desafio MPP — `packages/mock-server/src/server.ts` · `createMockServer`
✓ Tipos do protocolo MPP: desafio, recibo, credencial, verificação, endpoints, benchmark de latência e configuração de cadeias/tokens — `packages/cli/src/types.ts` · `MppChallenge`
✓ Suíte de testes unitários e de integração com mock-server e endpoint real, com limiares de cobertura — `packages/cli/vitest.config.ts` · `thresholds`
✓ Cliente HTTP bruto com medição de tempo usado pelas ferramentas de inspeção — `packages/cli/src/utils/http.ts` · `rawRequest`
✓ Configuração de build de três pacotes (CLI, plugin, mock-server) em ESM para Node 18 — `packages/cli/tsup.config.ts` · `defineConfig`
✗ Plugin para Claude Code com hooks de sessão e skills de protocolo empacotados como .claude-plugin — `packages/plugin/src/hooks/session-check.ts` · `session-check`

### amirlehmam/wmux-orchestrator — descartar

- Código: 25 arquivos, 26 KB; linguagens: sh 11 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de essencial: a orquestração em ondas com coordenador e revisor já é coberta por F31, 34.3 e 37.15, e o dashboard de rastro por 23.9/30.7. No máximo a ideia de estado em JSON consultável por ondas como inspiração trivial.
- Já no plano: F31 (31.3, 31.4), 34.3, 37.15, 23.9

✓ Mantém estado de orquestração em um state.json com ondas (waves) de agentes e transiciona para a próxima onda quando a atual completa — `scripts/on-agent-stop.sh` · `update_state`
✓ Ferramenta CLI em Node que substitui o jq para ler/escrever o state.json, com consultas como wave-complete, next-pending-wave e all-waves-done — `scripts/json-tool.js` · `cmdQuery`
✓ Dashboard ANSI renderizado a partir do state.json, com barras de progresso por onda e status por agente — `scripts/dashboard-text.js` · `progressBar`
✓ Lança o Claude em modo interativo com prompt de arquivo usando --dangerously-skip-permissions, sem sandbox nem aprovação — `scripts/launch-agent.js` · `execFileSync`
✓ Detecta se o wmux responde a um ping via named pipe do Windows — `scripts/detect-wmux.sh` · `wmux`
✓ Emite um dashboard Markdown do estado atual da orquestração via node json-tool.js — `scripts/check-status.sh` · `find_active_orch`
✗ Agrega os arquivos de resultado por agente em um sumário Markdown para o revisor — `scripts/collect-results.sh` · `find_active_orch`

### amirshayegh/claudestory — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: # PolyForm Noncommercial License 1.0.0  (modelo: PolyForm Noncommercial License 1.0.0 (uso não comercial apenas))
- Serve ao zylos: nada
- Já no plano: não

✓ Hooks declarativos em JSON, sem lógica própria implementada — `hooks/hooks.json` · `hooks`
✓ Skill em Markdown para modo autônomo, conteúdo documental/tutorial — `skills/go/autonomous-mode.md` · `autonomous mode`
✓ Licença não comercial (PolyForm Noncommercial 1.0.0), que impede uso comercial — `LICENSE` · `PolyForm Noncommercial License 1.0.0`
✗ O repositório não contém nenhum arquivo de código executável — a seção de trechos centrais está vazia e os bytes de linguagens são 'nenhuma' — `README.md` · `nenhum trecho de código no repositório`
✗ O único conteúdo é um pacote de plugin do Claude Code com manifesto, hooks e skills em Markdown — `.claude-plugin/plugin.json` · `plugin`
✗ Coleção de 'lentes' de revisão de código como documentos de referência textuais (acessibilidade, API, concorrência, desempenho, segurança, testes) — `skills/go/review-lenses/review-lenses.md` · `review lenses`
✗ Documentos de referência por plataforma (android, ios, macos, web) sem implementação — `skills/go/design/references/android.md` · `android`

### amitvijapur/orchestrator — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Nenhum arquivo de código foi encontrado: o resumo declara 'Linguagens (bytes de código): nenhuma' e o trecho dos arquivos centrais diz '(nenhum arquivo de código encontrado)' — `README.md` · `nenhum`
✗ O repositório é um plugin do Claude (pacote de skill), não um orquestrador executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Instruções de orquestração em Markdown, não em código — `cortex.md` · `nenhum`
✗ Definição da skill em Markdown puro — `skills/orchestrator/SKILL.md` · `nenhum`
✗ Arquivo de skill na raiz, também Markdown — `SKILL.md` · `nenhum`
✗ Único arquivo não-documental é um fluxograma estático em HTML, sem lógica — `assets/cortex-flowchart.html` · `nenhum`
✗ Arquivo bin/cortex presente mas com 0 bytes de código identificado, sem conteúdo verificável — `bin/cortex` · `nenhum`

### amni-app/amni-claude-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem apenas 3 arquivos, todos não-código (JSON de manifesto e dois Markdowns) — `.claude-plugin/plugin.json` · `plugin`
✓ O único arquivo estrutural é o manifesto do plugin do Claude — `.claude-plugin/plugin.json` · `plugin`
✗ Não há bytes de código em nenhuma linguagem no resumo do repositório — `README.md` · `README`
✗ Não há arquivo de licença no repositório — `README.md` · `README`
✗ O conteúdo restante é documento de texto (política de privacidade), sem símbolos — `PRIVACY_POLICY.md` · `PRIVACY_POLICY`

### ampactor-labs/tokensafe — descartar

- Código: 93 arquivos, 47 KB; linguagens: ts 55 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é TypeScript, domínio Solana/cripto e sem licença. No máximo ilustração de como anunciar descoberta (llms.txt/OpenAPI) e monetização x402 sobre MCP, mas o F27/F28 já cobrem MCP e ferramentas HTTP sem pagamento.
- Já no plano: não

✓ Servidor Express com pilha de middlewares de API key, rate limit, métricas Prometheus e portão de pagamento x402 antes das rotas pagas — `src/app.ts` · `x402Middleware`
✓ Servidor MCP exposto como ferramenta com preço e annotations readOnly/idempotent, cobrando relatório completo via x402 — `src/mcp/server.ts` · `createMcpServer`
✓ Motor de risco que pontua mint/freeze authority, concentracão de holders, liquidez, Token-2022 e honeypot com penalidades de incerteza — `src/analysis/risk-score.ts` · `computeRiskScore`
✓ Motor de políticas declarativas com regras por dotpath e ações block/warn — `src/analysis/policy-engine.ts` · `evaluatePolicy`
✓ Detecção de diferenças entre checagens do token com severidade por campo para gerar alertas de monitor — `src/analysis/delta.ts` · `detectChanges`
✓ Documentos de descoberta para agentes (OpenAPI 3.1, llms.txt, catálogo RFC 9727, manifest x402) — `src/discovery/router.ts` · `discoveryRouter`
✓ Encerramento limpo com drain de conexões, deadline duro e tratadores de uncaughtException/unhandledRejection — `src/index.ts` · `shutdown`

### amzn/selling-partner-agentic-toolkit — descartar

- Código: 52 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de servidores MCP declarada em JSON, sem servidor implementado no repo — `.mcp.json` · `mcpServers`
✓ Skill definida só por documentação em Markdown com referências e evals, sem código que a execute — `skills/stockout-prevention/SKILL.md` · `stockout-prevention`
✗ Repositório sem bytes de código em nenhuma linguagem; a árvore contém apenas Markdown, JSON de config e imagem — `README.md` · `selling-partner-agentic-toolkit`
✗ Registro de plugin do Claude com manifesto, não um mecanismo implementável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Casos de avaliação em JSON descrevem tarefas, mas não há executor no repositório — `skills/sp-api-knowledge/eval/evals.json` · `evals.json`
✗ Comandos de agente definidos como prompt em Markdown — `commands/sp-sales-drop.md` · `sp-sales-drop`

### anakin-inc/anakin-claude-plugin — descartar

- Código: 15 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script shell age como pre-tool hook: lê JSON da entrada padrão e decide permitir (exit 0) ou bloquear (exit 2) comandos — `scripts/check-auth.sh` · `INPUT`
✓ Extrai o campo 'command' do JSON de entrada com jq, com fallback para grep/sed quando jq não está instalado — `scripts/check-auth.sh` · `COMMAND`
✓ Só interfere em comandos que começam com 'anakin' e pula a checagem para 'anakin status' e 'anakin login' — `scripts/check-auth.sh` · `COMMAND`
✓ Verifica a autenticação rodando 'anakin status' e procurando 'authenticated' na saída — `scripts/check-auth.sh` · `STATUS_OUTPUT`
✓ Se o CLI não estiver instalado, bloqueia a chamada com exit 2 e mensagem sugerindo 'pip install anakin-cli' — `scripts/check-auth.sh` · `STATUS_OUTPUT`
✗ O restante do repositório é documentação: definições de skills (deep-research, scrape-batch, search-web, setup) e um agente em Markdown, sem código executável além do shell — `skills/deep-research/SKILL.md` · `SKILL.md não contém código nos trechos fornecidos`

### anasss/qa-orchestra — descartar

- Código: 61 arquivos, 24 KB; linguagens: mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além de ideias já cobertas: a checagem de coerência JSON/prosa se assemelha ao juiz de objetivo por evidência (32.3) e a validação estrutural de skills a 32.9/37.12, mas não há mecanismo novo em código real
- Já no plano: 32.3, 32.9, 34.2, 37.12, 37.13

✓ Valida frontmatter (name, description, model, tools) e seções obrigatórias dos agentes definidos como arquivos Markdown — `scripts/validate-agents.mjs` · `validateAgent`
✓ Valida um bloco JSON cercado (envelope agent/version/verdict/summary) que cada agente emite no relatório, com extensões por agente de schemas/qa-output.schema.json — `scripts/validate-qa-output.mjs` · `validateEnvelope`
✓ Verifica coerência entre o veredito do bloco JSON e a prosa do relatório, e se gaps[].ac aparece no texto — `scripts/validate-qa-output.mjs` · `validateCoherence`
✓ Eval de conteúdo que confere se gaps[] inclui AC-3 e AC-5 e marca extras como sinal de alucinação — `scripts/evals/functional-reviewer.mjs` · `checkGaps`
✓ Agentes de QA são apenas prompts Markdown (orchestrator, bug-reporter, test-scenario-designer etc.), sem lógica executável de coordenação — `.claude/agents/orchestrator.md` · `## Rules`
✓ Projeto empacotado como plugin do Claude Code (marketplace.json + plugin.json), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✓ O esquema de saída machine-readable é um JSON Schema com extensões por agente (risk_score, gaps[], scenarios[], bugs[]) — `schemas/qa-output.schema.json` · `agent_extensions`

### andonimichael/arxitect — descartar

- Código: 89 arquivos, 6 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo de código. No máximo, as skills de revisão de arquitetura em Markdown poderiam inspirar conteúdo de skills do zylos (37.12), mas isso é texto, não implementação.
- Já no plano: não

✓ Script que empacota o plugin para o diretório da Anthropic, copiando o plugin sem a pasta hooks e validando tipos de arquivo e chaves de frontmatter aceitas — `scripts/build-claude-directory.sh` · `ALLOWED_KEYS`
✓ Script detecta e rejeita arquivos não permitidos (symlinks, shebang, pasta hooks) contando problemas antes de publicar — `scripts/build-claude-directory.sh` · `problems`
✓ Script remove a chave `memory:` dos agentes Markdown ao montar o pacote do diretório — `scripts/build-claude-directory.sh` · `PLUGIN_ROOT`
✓ Script de release que lê a versão do package.json e propaga para todos os manifests (plugin.json, marketplace.json, gemini-extension.json) — `scripts/release.sh` · `VERSION_FILES`
✓ Script suporta bump semântico (patch/minor/major) ou versão explícita via --set — `scripts/release.sh` · `EXPLICIT_VERSION`
✓ Script exporta old_version/new_version para o GitHub Actions quando disponível — `scripts/release.sh` · `GITHUB_OUTPUT`
✓ Repositório inteiro são 89 arquivos com ~2 arquivos shell; sem nenhum código Rust, daemon ou gateway — apenas skills/agents em Markdown e testes shell de disparo de skill — `tests/run-tests.sh` · `run-tests.sh`

### andreash96/seo-geo-consultant — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável (0 bytes de código, nenhuma linguagem detectada) — `README.md` · `seo-geo-consultant`
✗ Plugin declarado apenas por JSON de metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin`
✗ O conteúdo é uma definição de skill em Markdown, não código — `skills/seo-geo-consultant/SKILL.md` · `SKILL`
✗ Referências são documentos de texto (checklist de auditoria), sem implementação — `skills/seo-geo-consultant/references/audit-checklist.md` · `audit-checklist`
✗ Templates de schema.org em Markdown, não geradores de código — `skills/seo-geo-consultant/references/schema-templates.md` · `schema-templates`
✗ Guia de implementação Next.js como documento, sem ferramenta ou script — `skills/seo-geo-consultant/references/nextjs-implementation.md` · `nextjs-implementation`

### andrewpalet/cmux-ultimate — descartar

- Código: 17 arquivos, 1 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.14 (trabalho em segundo plano visível), 35.10 (notificações/preempção em canais)

✓ Script de notificação que só guarda por variável de ambiente e repassa ao binário cmux — `scripts/notification.sh` · `CMUX_SOCKET_PATH`
✓ Script de início de sessão que chama o hook do cmux para nomear workspace/branch nativamente — `scripts/session-start.sh` · `session-start`
✓ Script de fim de sessão que marca ocioso e envia notificação de conclusão via cmux — `scripts/session-stop.sh` · `notify`
✓ Nenhum arquivo .rs no repositório: 17 arquivos, só shell, markdown e JSON de manifesto — `README.md` · `README`
✓ Manifesto de plugin do Claude, sem lógica executável própria — `hooks/hooks.json` · `hooks`
✗ Skills são apenas documentos de referência, sem implementação — `skills/cmux/SKILL.md` · `SKILL.md`

### andrewyng/context-hub — descartar

- Código: 1857 arquivos, 48 KB; linguagens: js 27 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o zylos já cobre MCP servidor (27.1-27.6), skills (37.12) e RAG/busca (F22). A ideia de anotações locais por documento e feedback estruturado é pequena e já tangenciada pelos itens de memória/skills.
- Já no plano: 27.1, 27.2, 27.5, F22, 37.12

✓ Servidor MCP expõe busca, get, list, annotate e feedback como ferramentas MCP via stdio — `cli/src/mcp/server.js` · `McpServer`
✓ CLI com subcomandos search, get, build, cache, feedback, annotate — `cli/src/index.js` · `registerSearchCommand`
✓ Índice de busca BM25 local sobre o registry — `cli/src/lib/bm25.js` · `buildIndex`
✓ Constrói registry.json descobrindo DOC.md/SKILL.md com frontmatter YAML, validando idiomas/versões — `cli/src/commands/build.js` · `discoverAuthor`
✓ Cache local de registry e documentos remotos (CDN) — `cli/src/lib/cache.js` · `ensureRegistry`
✓ Anotações locais por entrada tratadas como entrada não confiável (aviso de injeção) — `cli/src/commands/get.js` · `readAnnotation`
✓ Ciclo de vida de shutdown do transporte stdio — `cli/src/mcp/stdio-lifecycle.js` · `attachStdioShutdownHandlers`
✓ Feedback com telemetria PostHog e rótulos estruturados de qualidade — `cli/src/commands/feedback.js` · `sendFeedback`

### andyluo7/autoresearch — descartar

- Código: 10 arquivos, 42 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Baixa shards de parquet do HuggingFace e treina um tokenizador BPE com rustbpe, salvando em pickle — `prepare.py` · `train_tokenizer`
✓ Dataloader com empacotamento best-fit de documentos alinhados por BOS, sem padding — `prepare.py` · `make_dataloader`
✓ Implementa um GPT de arquivo único com atenção causal, RoPE e value embeddings com gate — `train.py` · `CausalSelfAttention`
✓ Suporta NVIDIA via FlashAttention-3 e AMD ROCm via SDPA, com padrão de janelas SSSL — `train.py` · `GPTConfig`
✓ Configura otimizador AdamW com grupos de parâmetros e LR escalado por 1/√(dmodel/768) — `train.py` · `setup_optimizer`

### andyrewlee/awesome-agent-orchestrators — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (não aplicável a código))
- Serve ao zylos: nada
- Já no plano: não

✓ Licença é Creative Commons (conteúdo textual), não uma licença de software — `LICENSE` · `Creative Commons Legal Code`
✗ Repositório sem nenhum arquivo de código: a árvore contém só README, LICENSE, CONTRIBUTING e um workflow de lint — `README.md` · `(nenhum símbolo; não há trecho de código no resumo)`
✗ O trecho central confirma explicitamente que não há arquivos de código no repositório — `README.md` · `(nenhum arquivo de código encontrado)`
✗ Workflow de CI apenas para lint, sem build, testes ou lógica de orquestração — `.github/workflows/lint.yml` · `lint.yml`
✗ Pasta de código ausente: nenhuma crate Rust, função ou struct de orquestração está presente — `README.md` · `(nenhum símbolo; não há trecho de código no resumo)`

### andyrosa/claude-code-wikipedia-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 5 arquivos e nenhum byte de código em nenhuma linguagem; não há funções, structs ou classes para citar — `README.md` · `(nenhum símbolo — arquivo sem código)`
✗ É um plugin empacotado no formato .claude-plugin (manifesto JSON do plugin), sem implementação — `.claude-plugin/plugin.json` · `(nenhum símbolo — manifesto JSON, trecho não fornecido)`
✗ Contém apenas uma skill de fetch documentada em Markdown, sem script ou código executável — `skills/fetch/SKILL.md` · `(nenhum símbolo — arquivo Markdown, trecho não fornecido)`
✗ Sem arquivos Rust, JS, Python ou qualquer fonte; linguagens de código: nenhuma — `LICENSE` · `(nenhum símbolo — apenas licença MIT)`

### andytango/claude-review-loop — descartar

- Código: 7 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de 'correção aplicada precisa de nova revisão antes de sair' pode inspirar um gatilho de re-verificação, mas o mecanismo concreto (hook de Stop do Claude Code + jq) não é reaproveitável em Rust.
- Já no plano: sim: F37.1/37.3 (zylos cuida dos próprios PRs, ganchos do laço do agente), 34.2 (falha vira teste de regressão) e 37.17 (revisão de código) já cobrem o laço revisar-corrigir-reverificar

✓ Script bash que impede a saída da sessão e reinjeta um prompt de revisão quando a flag needsReview está ativa, lendo estado de .review-state.json com jq — `hooks/stop-hook.sh` · `NEEDS_REVIEW`
✓ Estado do laço persistido em JSON com mergeBase e contagem de ciclos — `hooks/stop-hook.sh` · `CYCLE_COUNT`
✓ Escreve decisão JSON {'decision':'block','reason':...} que o hook do Claude Code usa para bloquear a saída com o prompt como motivo — `hooks/stop-hook.sh` · `PROMPT`
✓ Manda o Claude spawnar 4 subagentes de revisão de um toolkit externo (pr-review-toolkit) por nome qualificado de plugin — `hooks/stop-hook.sh` · `pr-review-toolkit:code-reviewer`
✓ Depende de um skill review-loop que reativa needsReview após cada ciclo de correção — `skills/review-loop/SKILL.md` · `review-loop`
✗ Gera relatório de revisão a partir de um template markdown e grava em .review-TIMESTAMP.md — `templates/review-report.md` · `review-report`
✗ Plugin declarado como plugin do Claude Code (manifesto .claude-plugin), não um projeto Rust — `.claude-plugin/plugin.json` · `plugin.json`

### andyuninvited/c3poh_for_claudecode — descartar

- Código: 22 arquivos, 30 KB; linguagens: py 8 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada essencial: o zylos já tem canais Telegram (15.8, crates/zylos-channels) com aprovação pelo chat (37.19) e políticas de acesso por tenant (F16). A ideia de notificações HTTP internas (notify) equivale ao que o gateway/SOAR já planeja (21.2).
- Já no plano: 15.8, 21.2, 37.19, F16

✓ Bot Telegram em long-polling com zero dependências externas (só stdlib + urllib) que invoca o CLI do Claude via subprocess — `c3poh/telegram_bot.py` · `TelegramBot`
✓ Políticas de DM com quatro modos (allowlist, pairing, open, disabled) e verificação de usuário antes de invocar o agente — `c3poh/config.py` · `C3PohConfig`
✓ Invocação do Claude Code como binário externo com --print e timeout — `c3poh/telegram_bot.py` · `_invoke_claude`
✓ Servidor HTTP local (127.0.0.1:7734) em thread daemon que recebe notificações e repassa ao bot — `c3poh/notify_server.py` · `NotifyServer`
✓ Estado persistido em JSON com dono do pareamento (primeiro /start vira owner) — `c3poh/state.py` · `C3PohState`
✓ Log de mensagens em JSONL com direção, user_id e chat_id, incluindo log de usuários bloqueados — `c3poh/logger.py` · `C3PohLogger`
✓ Divisão de mensagens longas em pedaços sob 4000 caracteres para o Telegram — `c3poh/telegram_bot.py` · `_split_message`
✓ Token nunca gravado em disco; scrub antes de salvar a configuração — `c3poh/config.py` · `save`
