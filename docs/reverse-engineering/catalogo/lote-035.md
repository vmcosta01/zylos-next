# Catálogo — lote 035

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 42 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [pixeltable/pixeltable-skill](https://github.com/pixeltable/pixeltable-skill) | garimpar | Código Python real (ganchos de sessão e de pós-edição que detectam anti-padrões de API por regex com gates e extração de payload de hook) é mecanismo reaproveitável para o laço do agente do zylos, embora o conteúdo seja específico do Pixeltable. |
| 2 | [postmanlabs/postman-plugin](https://github.com/postmanlabs/postman-plugin) | garimpar | Código real de instalador multi-host (TypeScript testado) que distribui skills e config MCP para 9 agentes de código — mecanismo de empacotamento/distribuição reutilizável, embora o conteúdo seja propaganda do Postman |
| 3 | [ppgranger/token-saver](https://github.com/ppgranger/token-saver) | garimpar | Código Python real e bem testado que comprime deterministicamente a saída de ferramentas (hooks do Claude Code) para economizar tokens — mecanismo concreto e reaproveitável na camada de ferramentas do zylos. |
| 4 | [pratham-mishra04/trail](https://github.com/pratham-mishra04/trail) | garimpar | Código Go real e bem feito de captura de stdout/stderr de processos filhos com store JSONL e servidor MCP somente leitura; pequeno, mas tem mecanismos concretos reaproveitáveis como referência. |
| 5 | [prismer-ai/signet](https://github.com/prismer-ai/signet) | garimpar | Código Rust real e maduro de recibos criptográficos Ed25519 com hash-chain de auditoria, delegação e revogação — mecanismo concreto que o plano do zylos só esboça nos itens de recibos (35.1) e assinatura (35.4). |
| 6 | [promptfoo/promptfoo](https://github.com/promptfoo/promptfoo) | garimpar | Framework TypeScript de avaliação/red teaming de LLMs com código real e denso (assertions, grader, tracing, agendador), mas é camada de avaliação, não de orquestração de agentes; serve como referência de ideias para os evals do zylos, não para assimilar código. |
| 7 | [qdrant/skills](https://github.com/qdrant/skills) | garimpar | Código real (scripts Python/sh de geração de índice de skills, evals com juiz LLM e infraestrutura de scoring em CI) útil como referência para skills e avaliação de agentes, mas o conteúdo das skills é específico do Qdrant. |
| 8 | [qodo-ai/qodo-skills](https://github.com/qodo-ai/qodo-skills) | garimpar | Código Python/JS real e robusto para revisão de sessões de agente com memória aprendida, mas é ecossistema de skills/plugins em torno do produto Qodo, não mecanismo central reaproveitável em Rust. |
| 9 | [piomin/claude-ai-spring-boot](https://github.com/piomin/claude-ai-spring-boot) | descartar | É um pacote de conteúdo (skills e agentes em Markdown) para Claude Code/OpenCode, sem código executável além de um script de validação de frontmatter; não traz mecanismo reaproveitável para o zylos. |
| 10 | [piotrlason/video-to-code-skill](https://github.com/piotrlason/video-to-code-skill) | descartar | Repositório-tutorial de skill para Claude: um único script Python de 20 KB (OpenCV + Whisper) que gera Markdown de vídeo, sem mecanismo reaproveitável que o plano não cubra com esforço trivial. |
| 11 | [pipecat-ai/pipecat](https://github.com/pipecat-ai/pipecat) | descartar | Framework Python de agentes de voz em tempo real (WebRTC/telefonia/TTS/STT); código real e bem feito, mas sem sobreposição mecânica com o plano Rust do zylos. |
| 12 | [pipecat-ai/tail](https://github.com/pipecat-ai/tail) | descartar | Dashboard TUI em Python (Textual) para sessões de voz do Pipecat, acoplado ao RTVI/pipecat; não tem mecanismo reaproveitável que o plano do zylos não cubra. |
| 13 | [pipecat-ai/whisker](https://github.com/pipecat-ai/whisker) | descartar | Debugger visual (Python/TypeScript) específico do ecossistema Pipecat de pipelines de voz — nenhum mecanismo de agente, orquestração ou Rust aproveitável ao zylos. |
| 14 | [pitimon/8-habit-ai-dev](https://github.com/pitimon/8-habit-ai-dev) | descartar | É um pacote de skills em Markdown/docs para Claude Code e Codex, sem código executável de agentes que sirva ao núcleo Rust do zylos; a correção confirma que as âncoras de scripts anteriores não correspondem a mecanismos reais. |
| 15 | [pjhoberman/autoresearch](https://github.com/pjhoberman/autoresearch) | descartar | É quase só documentação/modelos com TODOs: o único arquivo Python é um gabarito de avaliação com corpo vazio, sem lógica de orquestração real. |
| 16 | [plausibleba/ba-skills](https://github.com/plausibleba/ba-skills) | descartar | Repositório sem código (0 KB de código, nenhum arquivo executável): apenas Markdown de skills de análise de negócios e planilhas/xlsx, nada reaproveitável para o zylos. |
| 17 | [pleaseprompto/domain-check-skill](https://github.com/pleaseprompto/domain-check-skill) | descartar | Skill Python de verificação de disponibilidade de domínios (RDAP/WHOIS/DNS/TLS), sem relação com agentes de IA, orquestração ou qualquer subsistema do zylos. |
| 18 | [pleaseprompto/notebooklm-mcp](https://github.com/pleaseprompto/notebooklm-mcp) | descartar | Código TypeScript real, porém é um wrapper frágil de automação de navegador (Patchright/stealth) sobre o NotebookLM, sem mecanismo reaproveitável que o plano do zylos (MCP 27A/37.16, RAG F22, marcação de conteúdo não confiável 32.1) já não cubra. |
| 19 | [plex-ui/docs](https://github.com/plex-ui/docs) | descartar | Biblioteca de componentes de UI (React/Vue/React Native) com site de documentação; nada relacionado a agentes, orquestração ou infraestrutura de IA, e sem licença. |
| 20 | [pmprompt/claude-plugin-product-management](https://github.com/pmprompt/claude-plugin-product-management) | descartar | Pacote de skills/commands em Markdown para plugins Claude de gestão de produto, sem mecanismo de código reaproveitável ao núcleo Rust do zylos (só um validador de casos de eval em Python). |
| 21 | [pogzyb/tourist](https://github.com/pogzyb/tourist) | descartar | Projeto Python (FastAPI/Playwright) de scraping web e busca SERP, sem relação com agentes Rust do zylos e já coberto pelo plano de RAG/rastreador/navegador. |
| 22 | [post-bridge-hq/agent-mode](https://github.com/post-bridge-hq/agent-mode) | descartar | Plugin TypeScript/JS para agendar posts em redes sociais via API SaaS do Post Bridge, sem mecanismo de agentes/orquestração reaproveitável para o zylos em Rust. |
| 23 | [postman-devrel/postman-claude-code-plugin](https://github.com/postman-devrel/postman-claude-code-plugin) | descartar | É um plugin de skills/documentação para Claude Code+Postman (markdown e 4 scripts Python de validação de lint), sem qualquer código de agente ou mecanismo executável reaproveitável. |
| 24 | [poulrohan23/mypowers](https://github.com/poulrohan23/mypowers) | descartar | Coleção de skills/hooks em shell e Markdown para Claude Code (segurança/postura), sem código Rust nem mecanismo orquestrável que o plano do zylos não cubra melhor. |
| 25 | [ppak10/rocketsmith](https://github.com/ppak10/rocketsmith) | descartar | Projeto Python/React específico de modelagem de foguetes com servidores MCP de domínio (OpenRocket, PrusaSlicer); sem mecanismo genérico de orquestração de agentes que o plano do zylos ainda não cubra. |
| 26 | [prajhan26/sculpture-plugin](https://github.com/prajhan26/sculpture-plugin) | descartar | Plugin Python/Anthropic para 'esculpir' capacidades removendo ferramentas e interceptando respostas de um único provedor; mecanismo redundante com o perfil de ferramentas e o laço de governança já planejados para o zylos. |
| 27 | [prajyotbankade/flow](https://github.com/prajyotbankade/flow) | descartar | É um gerenciador de backlog/kanban em Python para fluxos de trabalho estilo Claude Code, sem gateway de modelos, agentes Rust, sandbox, MCP ou qualquer mecanismo do núcleo do zylos |
| 28 | [pranavtotla/heimdall](https://github.com/pranavtotla/heimdall) | descartar | Plugin Claude Code para assistir vídeo (ffmpeg/whisper-cpp) em shell/Python; nada do domínio do zylos e sem Rust. |
| 29 | [praneybehl/llm-wiki-plugin](https://github.com/praneybehl/llm-wiki-plugin) | descartar | Plugin TypeScript/Python para wiki hospedada no Cloudflare (Durable Objects + MCP server próprio); é conhecimento em Markdown com grafo e RAG, não orquestração de agentes, e o plano já cobre memória/RAG e MCP com projetos próprios em Rust. |
| 30 | [prematzerosoft/forgestack](https://github.com/prematzerosoft/forgestack) | descartar | Conjunto de scripts Python que só gravam/lêem JSON de sessão em .forgestack/sessions e geram Markdown — metodologia de prompt para agentes externos (Claude/etc.), sem mecanismo Rust reaproveitável e duplicado pelo F31/F37. |
| 31 | [preset-io/agent-skills](https://github.com/preset-io/agent-skills) | descartar | É um pacote de skills/documentação para APIs do Preset/Superset (SKILL.md e referências em Markdown) com scripts de empacotamento Node; não há mecanismo de agente reutilizável em Rust e nada que o plano não cubra. |
| 32 | [pressio/rom-tools-and-workflows](https://github.com/pressio/rom-tools-and-workflows) | descartar | Biblioteca científica de redução de modelos (ROM) em Python/Sandia, sem qualquer relação com agentes de IA, orquestração ou o domínio do zylos. |
| 33 | [printagram/skill-dev-tracker](https://github.com/printagram/skill-dev-tracker) | descartar | Repositório sem nenhum código real (0 bytes, nenhuma linguagem): é só documentação/markdown de um plugin Claude (SKILL.md, exemplos e templates). |
| 34 | [product-on-purpose/pm-skills](https://github.com/product-on-purpose/pm-skills) | descartar | Coleção de skills/prompts de gerenciamento de produto (Markdown) e scripts de empacotamento/validação Node/PowerShell; sem mecanismo de agente ou orquestração reaproveitável em Rust para o zylos. |
| 35 | [prog-jacob/habit](https://github.com/prog-jacob/habit) | descartar | Plugin em shell (bash/jq) de captura e destilação de hábitos para Claude Code/Cursor, sem Rust e sem mecanismo além do que o plano já cobre (memória em camadas, skills, hooks e ZYLOS.md em F37/F34). |
| 36 | [program247365/awesome-github-copilot](https://github.com/program247365/awesome-github-copilot) | descartar | Não há código algum: só 4 arquivos de metadados (readme, contributing, code-of-conduct, .gitattributes), sem licença e sem bytes de código. |
| 37 | [promptarc/promptarc-plugin](https://github.com/promptarc/promptarc-plugin) | descartar | Não há código real: só plugin.json, hooks.json e SKILL.md em Markdown, 0 bytes de código, sem licença — é documentação/instruções de plugin Claude, não mecanismo reaproveitável. |
| 38 | [prowlo-com/prowlo-plugin](https://github.com/prowlo-com/prowlo-plugin) | descartar | Não há nenhum código real: é só um plugin de prompts/markdown do Claude com configurações JSON, sem licença na raiz e sem nada reutilizável para o zylos. |
| 39 | [publicala/bake-claude-md-files](https://github.com/publicala/bake-claude-md-files) | descartar | Repositório sem código funcional: é só configuração de formatação, plugin metadata, templates e docs markdown — nenhum mecanismo aproveitável ao zylos. |
| 40 | [pupfish-llc/qlik-agents](https://github.com/pupfish-llc/qlik-agents) | descartar | Pacote de prompts/hooks específico do Qlik (markdown e 1 script bash), sem código Rust ou mecanismo generalizável para o zylos. |
| 41 | [pydantic/pydantic](https://github.com/pydantic/pydantic) | descartar | É a biblioteca de validação/serialização Pydantic (Python + núcleo Rust via pyo3), sem qualquer mecanismo de agentes, orquestração ou gateway; nada no plano a cobre porque não é escopo do zylos. |
| 42 | [pydantic/skills](https://github.com/pydantic/skills) | descartar | Agregator de skills/documentação Markdown para ecossistema Pydantic, sem código reaproveitável em Rust para o zylos. |
| 43 | [pyvista/pyvista-manifold](https://github.com/pyvista/pyvista-manifold) | descartar | Biblioteca Python de geometria 3D (booleanas em malhas via manifold3d) sem qualquer relação com agentes de IA, orquestração ou o escopo do zylos. |
| 44 | [qhuang20/shazam](https://github.com/qhuang20/shazam) | descartar | Coleção de skills em Markdown para Claude Code sem código Rust ou mecanismo reaproveitável; o plano já cobre o que há de útil. |
| 45 | [qhuang20/skill-picker](https://github.com/qhuang20/skill-picker) | descartar | Repositório sem nenhum código: só manifests de plugin Claude (.claude-plugin) e um SKILL.md em Markdown; não há linguagens nem licença. |
| 46 | [qibin0506/llm_trainer](https://github.com/qibin0506/llm_trainer) | descartar | É um treinador de LLMs em Python (pretrain/SFT/DPO/GRPO/PPO com DeepSpeed), não orquestração de agentes; nada do escopo do zylos (gateway, CLI, cockpit, daemon, MCP, sandbox, SOAR) e sem licença. |
| 47 | [quarkusio/quarkus-agent-mcp](https://github.com/quarkusio/quarkus-agent-mcp) | descartar | Servidor MCP Java específico do ecossistema Quarkus (criar/rodar apps Quarkus, docs e skills do Quarkus); zylos já cobre MCP servidor/cliente, ACP, RAG e skills no plano, e o código é Java/Quarkus não reaproveitável em Rust. |
| 48 | [quartzunit/markgrab-plugin](https://github.com/quartzunit/markgrab-plugin) | descartar | Não há nenhum código real (0 KB, sem linguagens detectadas): apenas manifestos de plugin Claude, skills em Markdown e docs; nada executável para avaliar. |
| 49 | [qwerfunch/harness-boot](https://github.com/qwerfunch/harness-boot) | descartar | É um plugin/CLI TypeScript para orquestrar sessões do Claude Code com spec/gates/drift em YAML — código real, mas conceito, linguagem e escopo já cobertos pelo plano e sem mecanismo reaproveitável direto ao zylos. |
| 50 | [qwize-br/wize-development-kit](https://github.com/qwize-br/wize-development-kit) | descartar | Kit de prompts/agents em Markdown e CLI npm em JavaScript para metodologia de desenvolvimento (BMAD-like) e pentest; nada em Rust, nenhum mecanismo de agentes/orquestração reaproveitável pelo zylos. |

## Detalhe por repositório

### pixeltable/pixeltable-skill — garimpar

- Código: 300 arquivos, 52 KB; linguagens: py 54 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de gancho de pós-edição com verificações (regex + gate + severidade) e detecção de projeto por dependência serve de referência para os ganchos do laço do agente (37.3) e para o detector de conteúdo/injeção (14.7, 32.1). O protocolo de avaliação skill-vs-baseline com isolamento e sondas de falso positivo é modelo para o eval de skills (37.12) e para o noturno (13.7). O conteúdo específico do Pixeltable não serve.
- Já no plano: F37 37.3 (ganchos do laço do agente), 14.7/32.1 (detector no resultado), 37.12 (skills com carregamento progressivo), 13.7 (testes noturnos); parte do protocolo de eval também conversa com 22.6 e 30.10

✓ Gancho SessionStart injeta contexto de orientação somente se o projeto usar o Pixeltable, detectado por dependências declaradas ou import em arquivos .py; silencioso em projetos não relacionados — `hooks/session_orientation.py` · `uses_pixeltable`
✓ Gancho PostToolUse lê o payload do Claude Code, extrai conteúdo escrito/editado (Write/Edit/MultiEdit/apply_patch) e retorna orientação não bloqueante via hookSpecificOutput.additionalContext — `hooks/validate_antipatterns.py` · `extract_python_content`
✓ Tabela de verificações anti-padrão com (regex, severidade, mensagem, gate) onde o gate é uma segunda regex que precisa casar antes do check disparar, e severidades error/recommended — `hooks/validate_antipatterns.py` · `CHECKS`
✓ Limpa comentários e strings via tokenize antes do casamento de regex, para evitar falsos positivos em código Python — `hooks/validate_antipatterns.py` · `code_only`
✓ Função pura findings_for é testada com sondas de falso positivo (comentário, string, classe não relacionada) e falso negativo (import multiline) — `reports/pixeltable-eval-2026-09-06/evidence/hook-probes.py` · `findings_for`
✓ Validador de plugin em stdlib que confere manifests JSON, sincronia de versões, frontmatter de SKILL.md e existência de comandos/agentes listados; roda em CI/pre-commit — `scripts/validate_plugin.py` · `check_single_line_description`
✓ Avaliação empírica do valor da skill: 48 testes isolados do Codex (skill vs get-started vs llms.txt) em 8 cenários, com limite de 240s e 24 chamadas, ambientes com PIXELTABLE_HOME isolado e segredos removidos — `reports/pixeltable-eval-2026-09-06/run_trials.py` · `run_trial`
✓ Smoke test de runtime que executa o exemplo da skill contra o Pixeltable real (HTTP via TestClient, embedding local determinístico, recomputação errors_only, splitters de áudio/vídeo/documento) — `reports/pixeltable-eval-2026-09-06/runtime_smoke.py` · `errors_only_recompute`

### postmanlabs/postman-plugin — garimpar

- Código: 257 arquivos, 44 KB; linguagens: ts 24 arq., js 12 arq., mjs 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de distribuição — manifest com hash, rotas por agente host, hooks de session-start e instalador com verificação pós-instalação — serviria para empacotar e distribuir skills do zylos (37.12) para agentes externos como Claude Code/Codex/Cursor, complementando o 27.x. O conteúdo das skills é específico do Postman e não serve.
- Já no plano: 37.12, 37.13, 27.8-27.14 cobrem skills e agentes externos; o mecanismo de distribuição/manifest não está coberto

✓ CLI npx com comandos install/status/remove que detecta agentes de código na máquina e instala o plugin em cada um — `installer/src/cli.ts` · `main`
✓ Orquestra detecção e execução por host, confirmando com o usuário, verificando após instalar que o status mudou de verdade — `installer/src/run.ts` · `execute`
✓ Registro de 9 hosts adaptados (claude-code, codex, copilot, cursor, factory, kimi, opencode, pi, antigravity) — `installer/src/hosts/index.ts` · `HOSTS`
✓ Plugin OpenCode que injeta skills, servidor MCP remoto e contexto de sessão na configuração existente sem sobrescrever nada do usuário — `opencode/src/index.ts` · `applyPostmanConfig`
✓ Gera manifest.json com sha256 e tamanho de cada arquivo de skill, e espelha skills/hooks para rotas alternativas; CI falha com --check se ficarem velhos — `scripts/build-manifest.js` · `build`
✓ Calcula bump de versão por rota a partir de conventional commits e recusa versão que regrida — `scripts/route-versions.js` · `withState`
✓ Declarativo: cada rota de plugin declara chaves de MCP config, arquivos que possui e se atualiza por versão ou commit — `scripts/routes.js` · `MANIFEST_ROUTES`
✗ Pacote de ~25 skills em Markdown com frontmatter (api-testing, mcp-testing, ci-integration etc.) mais contexto de sessão injetado por hooks — `skills/api-testing/SKILL.md` · `SKILL.md`

### ppgranger/token-saver — garimpar

- Código: 226 arquivos, 77 KB; linguagens: py 82 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria de referência direta para o item 25.2 (eficiência de tokens): compressão determinística da saída de ferramentas antes de chegar ao modelo, com redação de segredos, recuperação de linhas de erro críticas e política de comandos destrutivos. Os padrões de exclusão (streaming, REPL, sudo, recursão do wrapper) e a guarda de config não confiável por projeto são portáveis para o Rust, valendo também para o code mode (F30) e para o laço de ferramentas do F14.
- Já no plano: 25.2 (eficiência de tokens); complementa 14.2/14.3 e 32.1/35.7, mas a compressão de saída de ferramenta em si não está detalhada no plano

✓ Motor de compressão roteia por prioridade entre 36+ processadores especializados, com fallback genérico e passada de limpeza ANSI/dedupe — `src/engine.py` · `CompressionEngine`
✓ Política de elegibilidade por texto do comando, com lista explícita de comandos destrutivos que nunca podem ser reescritos para não burlar a aprovação humana — `src/command_policy.py` · `is_destructive`
✓ Rede de segurança que re-anexa linhas de erro que um processador descartou, com teto configurável — `src/engine.py` · `_recover_critical`
✓ Recorte consciente de cadeias de shell (&&, ;) respeitando aspas, com extração do comando primário não silencioso — `src/chain_utils.py` · `extract_primary_command`
✓ Configuração em camadas com chaves proibidas em arquivo de projeto não confiável (evita execução de código e desligamento da redação por repo clonado) — `src/config.py` · `_PROJECT_FORBIDDEN_KEYS`
✓ Núcleo de compressão independente do host, com passthrough em falha e metadados sem conteúdo (sem capturar saída ou comando) — `src/core.py` · `CompressResult`
✓ CLI de diagnóstico que explica roteamento, padrões correspondidos e exclusões de um comando — `src/cli.py` · `cmd_explain`
✓ Guarda de exclusão para comandos de streaming (--follow, watch, tail -f) que nunca terminariam sob o wrapper — `src/command_policy.py` · `_STREAMING_EXCLUDED_PATTERNS`

### pratham-mishra04/trail — garimpar

- Código: 60 arquivos, 23 KB; linguagens: go 25 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de capturar logs de processos longos e expô-los ao agente via MCP serve de referência para o monitor de processo longo (37.14), terminais vivos (32.13) e o rastro de execuções. O servidor MCP somente leitura e a disciplina de manter stdout limpo são um bom exemplo para o 27A/37.16. O encaminhamento de sinais à árvore inteira é útil para o encerramento limpo do gateway (18.7) e o supervisor do daemon (20.1).
- Já no plano: 27A, 37.14, 37.16, 32.13, 18.7, 20.1

✓ Executa um comando filho, captura stdout e stderr linha a linha, encaminha SIGINT/SIGTERM/SIGHUP para toda a árvore de processos (BFS com pgrep -P) e devolve o código de saída no padrão shell (128+sinal) — `internal/capture/exec.go` · `forwardSignal`
✓ Pipeline que transforma fluxo bruto em LogEntry com nível detectado por parser, truncando linhas a 4000 bytes para manter escrita atômica, com passthrough opcional ao terminal — `internal/capture/capture.go` · `Pipeline`
✓ Servidor MCP stdio somente leitura com duas ferramentas, list_sessions e get_logs, construído sobre mcp-go, com cuidado explícito de não poluir o transporte JSON-RPC no stdout — `internal/mcp/server.go` · `New`
✓ Cli com subcomandos run, docker, sessions, logs, mcp e contexto de sinal via NotifyContext para interrupção limpa — `internal/cli/cli.go` · `signalCtx`
✓ Wrapper `trail run -- comando` com flags name, ephemeral e no-passthrough; sessão efêmera é apagada se o filho sai limpo — `internal/cli/run.go` · `RunCmd`
✓ Integrações como plugin para Claude Code e Codex com skill debug-with-trail em Markdown e .mcp.json apontando para o servidor MCP — `integrations/claude-code/.mcp.json` · `trail`
✗ Persistência em arquivos JSONL por sessão sob ~/.config/trail/sessions com cabeçalho de metadados (MetaHeader) e suporte a leitura reversa — `internal/store/jsonl.go` · `NewJSONL`

### prismer-ai/signet — garimpar

- Código: 317 arquivos, 63 KB; linguagens: rs 51 arq., py 16 arq., ts 16 arq., cjs 6 arq., tsx 6 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença LICENSE-APACHE e LICENSE-MIT (Apache-2.0/MIT) na raiz)
- Serve ao zylos: O mecanismo de recibo assinado por execução de ferramenta com hash-chain e verificação independente serve de referência direta para os itens 35.1 e 35.4 do plano (recibos HMAC/Ed25519 e assinatura de plugins/skills com anti-replay), e o modelo de delegação com escopo estreitado complementa a F14/F15 de governança e aprovação. A parte MCP assinado poderia blindar o zylos-mcp-servidor (27A).
- Já no plano: 35.1, 35.4, parcialmente F14 (14.4–14.6) e F26 (26.6)

✓ Núcleo Rust expõe assinatura/verificação Ed25519 de recibos de ação, recibos bilaterais e compostos, com checagem de nonce contra replay — `crates/signet-core/src/lib.rs` · `BilateralReceipt`
✓ Delegação com cadeia de tokens, estreitamento de escopo e verificação da cadeia até a raiz confiável — `crates/signet-core/src/lib.rs` · `verify_delegation_chain`
✓ Motor de política com hash canônico, avaliação com estado de rate limit e carga de YAML/JSON — `crates/signet-core/src/lib.rs` · `evaluate_policy`
✓ Revogação de artefatos com registro assinado e verificação de status — `crates/signet-core/src/lib.rs` · `RevocationRecord`
✓ Registro de auditoria encadeado por hash com consulta, exportação e verificação de confiança via CLI — `packages/signet-node/src/index.ts` · `auditVerify`
✓ Servidor MCP que verifica requisições e assina respostas com cache de nonce em arquivo — `packages/signet-mcp-server/src/index.ts` · `FileNonceCache`
✓ Plugin que assina cada chamada de ferramenta antes da execução e bloqueia (fail-closed) quando a identidade não abre — `packages/signet-openclaw-plugin/src/index.ts` · `handleBeforeToolCall`
✗ Âncora off-host do log de auditoria com fixtures OpenTimestamps (.ots/.tsr) e CLI dedicada — `signet-cli/src/anchor_net.rs` · `cmd_audit.rs`

### promptfoo/promptfoo — garimpar

- Código: 6095 arquivos, 211 KB; linguagens: ts 1177 arq., tsx 400 arq., mjs 8 arq., py 7 arq., js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias diretas para o conjunto de avaliação do zylos: catálogo de assertions com handlers nomeados (22.6), assertions de trajetória de agente (tool-sequence, goal-success, tool-call-f1) para o F31/F37.9, e assertions sobre spans de trace para validar o rastro do F14.6. Também inspira a robustez de SQLite do F18 (WAL, retry de lock) e a sanitização de segredos antes de exportar resultados.
- Já no plano: 22.6 (conjunto de avaliação de 200 perguntas), 26.7 (benchmarks), 14.6 (rastro), 18.2/18.3 (SQLite e migrações); a ideia de assertions de trajetória e trace não está coberta explicitamente

✓ Biblioteca publica API programática com evaluate, provedores carregáveis, guardrails, cache e módulo redteam com plugins/strategies/graders — `src/index.ts` · `evaluate`
✓ CLI com comandos de eval, redteam, code-scans, modelScan, mcp e otimização, com migrações de banco antes de parsear argumentos — `src/main.ts` · `codeScansCommand`
✓ Catálogo extenso de ~70 tipos de assertion com tabela de handlers, incluindo trajectory:tool-sequence, trace-span-duration, tool-call-f1 e context-faithfulness — `src/assertions/index.ts` · `ASSERTION_HANDLERS`
✓ Assertions conscientes de tracing: buscam a TraceData do eval com retry e detecção de estabilidade do número de spans — `src/assertions/index.ts` · `loadTraceData`
✓ Camada de armazenamento de blobs com dedup por hash, registro de referências em banco e autorização de compartilhamento por proveniência do eval — `src/blobs/index.ts` · `getShareAuthorizedBlob`
✓ Cliente SQLite/libsql robusto: WAL, busy_timeout, detecção de erro transiente de lock por cadeia de cause, serialização de operações e recuperação reconectando — `src/database/index.ts` · `isTransientDatabaseLockError`
✓ Motor de avaliação com concorrência por provedor, métricas nomeadas, uso de tokens por assertion e agrupamento de grading model-graded por provedor — `src/evaluator/engine.ts` · `accumulateAssertionTokenUsage`
✓ Schemas tipados (Zod) de configuração por provedor, incluindo MCP com auth e parsing validado — `src/contracts/index.ts` · `McpAuthSchema`

### qdrant/skills — garimpar

- Código: 160 arquivos, 22 KB; linguagens: sh 16 arq., py 13 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de descoberta/serviço de skills (índice agent-skills com digest SHA-256, llms.txt gerado do filesystem, breadcrumbs) e o pipeline de avaliação de skills (claude -p + juiz LLM por assertions, matrix de eval, A/B e scoring em CI) servem de referência direta para os itens 37.12 (skills completas), 32.9 (integridade por SHA-256) e 34.8 (skills verificadas por execução); o conteúdo Qdrant em si não serve.
- Já no plano: parcialmente: 37.12, 32.9, 34.8, 32.6 cobrem skills e avaliação; a parte de publicação/descoberta (índice agent-skills, llms.txt, breadcrumbs) não está coberta

✓ Gera índice de descoberta de skills em .well-known/agent-skills/index.json seguindo o draft Agent Skills Discovery (schema 0.2.0), com digest SHA-256 de cada SKILL.md e validação de nome/descrição — `scripts/generate_agent_skills_index.py` · `collect`
✓ Gera mapa llms.txt (convenção llmstxt.org) a partir do filesystem, aninhando sub-skills pela profundidade de diretórios que também são skills — `scripts/generate_llms_txt.py` · `collect_skills`
✓ Injeta breadcrumb de navegação em cada SKILL.md aninhado, ligando folha aos hubs ancestrais até o llms.txt raiz — `scripts/generate_breadcrumbs.py` · `build_breadcrumb`
✓ Converte links relativos de Markdown em URLs absolutas, resolvendo a URL base do ambiente Netlify (CONTEXT/URL/DEPLOY_PRIME_URL) — `scripts/make_links_absolute.py` · `make_absolute`
✓ Roda evals de skills com `claude -p` e faz grading por assertions com um juiz LLM, escrevendo eval-results.json e falhando abaixo de 80% de acerto — `scripts/run_eval.py` · `grade_response`
✓ Sincroniza o SKILL.md do plugin com a fonte meta/qdrant-advisor, com modo --check que falha se a cópia estiver desatualizada — `scripts/sync_advisor_plugin.py` · `main`
✓ Gera sitemap.xml percorrendo os .md publicados, resolvendo a URL base entre produção e preview de deploy — `scripts/generate_sitemap.sh` · `BASE_URL`
✗ Container de teste de skills que roda Claude e Codex via prompt e sessão, com renderizadores de stdout em JS — `skill-test/container/run-claude-prompt.sh` · `run-claude-prompt`

### qodo-ai/qodo-skills — garimpar

- Código: 3647 arquivos, 315 KB; linguagens: py 305 arq., js 70 arq., mjs 43 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O modelo de memória AMR (bullets com regra + contador de evidência com threshold) e a destilação de sessão em memória/skills são conceitos diretamente aplicáveis às fases de memória (F22) e skills/subagentes (37.12, 37.13) do zylos. O log de eventos derivando todo o estado do painel também serve ao rastro visual do F23.9. O código em si é Python/JS acoplado ao produto Qodo, então serve como referência de design, não para portar direto.
- Já no plano: Parcialmente: 32.6, 34.20, 37.12 e 37.13 cobrem memória em camadas e skills aprendidas; o contador de evidência com threshold e o painel derivado de log de eventos (F23.9) são detalhes ainda não explícitos

✓ Servidor HTTP local (só 127.0.0.1) que serves a app de revisão, com eventos em JSONL append-only por sessão e cookie/header para fixar o pacote de trabalho — `skills/qodo-agent-session-review/runtime/cockpit/server.py` · `append_events`
✓ CLI `python3 -m cockpit` com comandos review/serve/enrich/note/mark/finish/plan/refresh/export/dream/validate para revisar PRs e destilar memória — `skills/qodo-agent-session-review/runtime/cockpit/__main__.py` · `main`
✓ App front-end vanilla JS cujo estado inteiro é derivado do log de eventos do servidor (marks, notes, verdicts), com modo snapshot embutido em HTML exportado sem servidor — `skills/qodo-agent-session-review/runtime/app/app.js` · `snapshotApi`
✓ Regras aprendidas aplicadas no UI com guardrail: findings de severidade critical/high nunca são escondidos por preferência — `skills/qodo-agent-session-review/runtime/app/app.js` · `collapseRule`
✓ Revisão local pré-PR: guarda resultado de `qodo review --json` do autor com repo/branch/commit e marca findings que já existiam antes do PR — `skills/qodo-agent-session-review/runtime/cockpit/__main__.py` · `lsub`
✓ Segurança concreta: validação de id de sessão por regex e contenção de path, teto de corpo de requisição (2 MB), e cookie de boot que invalida picks de execuções anteriores do servidor — `skills/qodo-agent-session-review/runtime/cockpit/server.py` · `session_named`
✗ Memória em duas camadas: AMR (bullets com metadados `rule:` e contador de `evidence` que ativa regras ao atingir threshold) e OKF (conceitos .md com frontmatter, tiers human-reviewed/machine-confirmed, log e validação) — `skills/qodo-agent-session-review/runtime/cockpit/memory.py` · `AMR.active_rules`

### piomin/claude-ai-spring-boot — descartar

- Código: 46 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o formato de skills já é coberto por 34.8/37.12, mas este repo não oferece implementação)

✓ Todo o repositório é composto de arquivos Markdown de skills e agentes, sem código Rust ou de qualquer linguagem de programação além de um shell script — `README.md` · `skills`
✓ Script valida apenas frontmatter de skills/agents (campos name e description) e igualdade de versão entre dois plugin.json — `.github/scripts/validate.sh` · `fm`
✓ Exige que agentes tenham mode igual a 'subagent' (formato do OpenCode) — `.github/scripts/validate.sh` · `subagent`
✓ Agentes definidos como documentos de prompt, não implementações — `agents/architect.md` · `architect`
✓ Skills são referências textuais de domínio Java/Spring (JPA, Kafka, CQRS), alheias à stack Rust do zylos — `skills/spring-boot/references/ai.md` · `spring-boot`
✗ Workflow de CI só publica/valida o pacote de skills, sem testes de código — `.github/workflows/publish-skills.yml` · `publish-skills`
✗ Empacotamento como plugin para Claude Code e Codex via manifestos JSON — `.claude-plugin/plugin.json` · `plugin.json`

### piotrlason/video-to-code-skill — descartar

- Código: 12 arquivos, 20 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o item 34.7 de RAG multimodal cobre ingestão de figuras/tabelas, mas não justifica trazer este script)

✓ Script CLI que extrai keyframes por diferença de frames em tons de cinza (threshold 1-10, intervalo mínimo) e escreve PNGs com timestamp — `scripts/video-to-code-skill-processor.py` · `VideoAnalyzer`
✓ Transcreve áudio com Whisper ou mlx_whisper (aceleração Metal no Apple Silicon) com timestamps por palavra — `scripts/video-to-code-skill-processor.py` · `_sync_keyframes_transcript`
✓ Gera saídas analysis.json, transcript.json e analysis.md sincronizando keyframes com a transcrição — `scripts/video-to-code-skill-processor.py` · `_generate_markdown`
✓ Dependências verificadas na importação (opencv-python, numpy, openai-whisper/mlx-whisper) com saída e mensagem de erro — `scripts/video-to-code-skill-processor.py` · `missing_deps`
✗ Empacotado como plugin de Claude com skills em Markdown (setup, run, show-help), não como biblioteca — `skills/run-video-to-code-skill/SKILL.md` · `SKILL.md`
✗ Registro de marketplace do plugin, apenas metadados JSON sem código — `.claude-plugin/marketplace.json` · `marketplace.json`

### pipecat-ai/pipecat — descartar

- Código: 2349 arquivos, 168 KB; linguagens: py 832 arq., tsx 54 arq., ts 10 arq., sh 6 arq., mjs 3 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Typer com carregamento tardio de plugins via entry points e stub que sugere instalação quando o extra não está presente — `src/pipecat/cli/main.py` · `_build_app`
✓ Runner de desenvolvimento FastAPI que cria salas/tokens e despacha o bot conforme o campo 'transport' (webrtc, daily, livekit, twilio, sip, moq) — `src/pipecat/runner/run.py` · `_start_bot_session`
✓ Serviço de memória integrando Mem0 (nativo ou nuvem) que enriquece o contexto do LLM com memórias recuperadas por busca — `src/pipecat/services/mem0/memory.py` · `Mem0MemoryService`
✓ Serviço de gateway de agente externo via WebSocket com run/steer/abort e eventos streamados como frames — `src/pipecat/services/openclaw/gateway.py` · `OpenClawGatewayService`
✓ Transporte WebSocket servidor com cliente único, verificação de origens permitidas e drenagem graciosa por contagem de referências — `src/pipecat/transports/websocket/server.py` · `SingleClientWebsocketServerInputTransport`
✓ Proxy de mensagens de barramento entre worker local e cliente remoto sobre WebSocket (Starlette) — `src/pipecat/workers/proxy/websocket/server.py` · `WebSocketProxyServer`
✓ Suíte de evals com cenários YAML de delegação, interrupção e conclusão de turno, com juízes e classificadores — `evals/llm-with-backend/README.md` · `scenarios`

### pipecat-ai/tail — descartar

- Código: 65 arquivos, 65 KB; linguagens: py 33 arq.; licença detectada: BSD (modelo: BSD-2-Clause)
- Serve ao zylos: A ideia de rastro visual em tempo real e o delta de contexto (enviar só mensagens novas) já são cobertos pelo rastro do agente (14.6, 23.9, 35.8). O dedupe de replay websocket é trivial. Nada concreto a importar.
- Já no plano: F14 14.6, F23 23.9, 35.8

✓ App Textual com cinco visões (live, latência, pipeline, métricas, logs) que recebe mensagens por handle_message e atualiza widgets — `src/pipecat_tail/app.py` · `TailApp`
✓ Cliente websocket com reconexão automática por backoff exponencial e dedupe de replay por run/seq — `src/pipecat_tail/client.py` · `TailClient`
✓ Rastreia o contexto enviado ao LLM e envia só as mensagens que mudaram desde o último turno (fingerprint + changed_from) — `src/pipecat_tail/context.py` · `ContextTracker`
✓ Dashboard embutido: o bot serve mensagens num TailWebSocketServer local e abre o app em processo separado, redirecionando stdout/stderr — `src/pipecat_tail/dashboard.py` · `_Dashboard`
✓ Camada de compatibilidade que detecta por reflexão as features da versão do Pipecat (WorkerRunner, observers, RTVI params) — `src/pipecat_tail/compat.py` · `capabilities`
✓ CLI standalone com modos --demo, --json (JSON lines) e --report (relatório Markdown da sessão) — `src/pipecat_tail/cli.py` · `PipecatTail`
✓ Observer/setup que conecta o Tail aos pipelines do Pipecat — `src/pipecat_tail/observer.py` · `TailObserver`

### pipecat-ai/whisker — descartar

- Código: 83 arquivos, 46 KB; linguagens: tsx 34 arq., py 6 arq., ts 6 arq., js 2 arq.; licença detectada: BSD (modelo: BSD (BSD 2-Clause))
- Serve ao zylos: nada
- Já no plano: não — o cockpit do zylos (F23) é Leptos/Rust e já cobre rastro visual estilo LangSmith (23.9) sem depender disso

✓ Servidor WebSocket que transmite eventos de frames de pipeline via msgpack, com buffer pré-conexão e batching de envio — `pipecat/src/pipecat_whisker/server.py` · `WhiskerServer`
✓ Observer que captura frames dos workers do pipecat para o debugger — `pipecat/src/pipecat_whisker/observer.py` · `observer`
✓ Sink grava a sessão em arquivo para replay posterior — `pipecat/src/pipecat_whisker/file.py` · `WhiskerFile`
✓ UI React com inspetor de frames, árvore de workers e grafo de pipeline via Cytoscape — `ui/src/App.tsx` · `FrameInspector`
✓ Decodifica mensagens msgpack (snapshot, worker_added, frame, bus_message) e alimenta a store zustand — `ui/src/hooks.useWhisker.ts` · `loadMessages`
✓ Store central com modelo de workers, runners, frames e jobs derivados de mensagens do barramento — `ui/src/state.store.ts` · `applySnapshot`
✓ Filtro por tipo de frame com exclusão configurável de frames de barramento — `pipecat/src/pipecat_whisker/sink.py` · `DEFAULT_EXCLUDE_BUS_FRAMES`

### pitimon/8-habit-ai-dev — descartar

- Código: 450 arquivos, 46 KB; linguagens: sh 8 arq., js 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. No máximo referência conceitual para convenções de empacotamento de skills em Markdown e calibração de verbosidade por perfil de usuário, que o plano já cobre por conta própria (37.12, 37.2).
- Já no plano: 37.12, 37.2, 37.13, 34.9

✓ O repositório é quase todo Markdown (skills, habits, guias, wiki, ADRs); os únicos arquivos executáveis são 8 scripts shell, 2 JS e 2 PowerShell, sem nenhum código Rust ou de runtime de agentes — `scripts/generate-skill-catalog.js` · `readSkills`
✓ Script que gera catálogo JSON lendo apenas frontmatter de skills/*/SKILL.md, sem lógica de execução de agentes — `scripts/generate-skill-catalog.js` · `parseFrontmatter`
✓ Hook de sessão que injeta um lembrete de contexto (≤300 tokens) com detecção de runtime Codex via variáveis de ambiente e verificação de artefatos do fluxo — `hooks/session-start.sh` · `is_codex_hook_runtime`
✓ Script que gera log de desenvolvimento assistido por IA a partir de trailers Co-Authored-By do git, para evidência de auditoria humana — `scripts/generate-ai-dev-log.sh` · `AI_PATTERN`
✓ Script de sincronização byte a byte do conteúdo raiz no espelho plugin/ para o marketplace Codex — `scripts/sync-mirror.sh` · `sync-mirror`
✓ Preflight do Windows que só verifica dependências (codex, git, node, Git Bash) e imprime comandos de validação — `scripts/windows-preflight.ps1` · `Convert-ToGitBashPath`
✓ Não existe scripts/gen-habits-reference com símbolo 'gen-habits-reference'; o arquivo real scripts/gen-habits-reference.sh apenas concatena Markdown com echo/sed, sem função com esse nome — `scripts/gen-habits-reference.sh` · `SRC_DIR`
✗ docs/adr/ADR-010-flat-skill-dispatcher.md é apenas documentação de decisão, sem símbolo de código executável no trecho — `docs/adr/ADR-010-flat-skill-dispatcher.md` · `ADR-010-flat-skill-dispatcher`

### pjhoberman/autoresearch — descartar

- Código: 11 arquivos, 8 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Pouco além de inspiração: o padrão de linha `SCORE:`/`GUARD:` com métrica-guarda para avaliação iterativa poderia informar os benchmarks do F26.7 e a avaliação de RAG do item 22.6, mas nada é código reaproveitável.
- Já no plano: 22.6 (conjunto de avaliação de RAG) e 26.7 (benchmarks) já cobrem a ideia de avaliação com métrica e critério de aceite

✓ Template de eval com métricas de recuperação implementadas (precision_at_k, hit_rate, reciprocal_rank), mas a chamada da função-alvo é um placeholder vazio (`retrieved = []` com TODO) — `skills/autoresearch/templates/eval_template.py` · `precision_at_k`
✓ Cache em disco é só esqueleto: build_cache percorre os casos mas não faz chamada alguma, tudo comentado com TODO — `skills/autoresearch/templates/eval_template.py` · `build_cache`
✓ Agregação e saída de SCORE/MRR implementadas em run_eval, úteis como padrão de relatório de benchmark — `skills/autoresearch/templates/eval_template.py` · `run_eval`
✓ Pass_rate para casos booleanos disponível como métrica alternativa — `skills/autoresearch/templates/eval_template.py` · `pass_rate`
✓ Suporte a Django management command existe apenas como bloco comentado, não como código ativo — `skills/autoresearch/templates/eval_template.py` · `Command`
✗ O restante do repositório são arquivos Markdown (SKILL.md, lessons.md, launch_prompt.md, PRIVACY.md, README.md) e JSON de marketplace de plugin, sem biblioteca executável — `skills/autoresearch/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença, o que impede reuso de código com segurança — `README.md` · `README.md`

### plausibleba/ba-skills — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas SKILL.md, JSON de metadados, xlsx e LICENSE; bytes de código informados como 'nenhuma' — `skills/ba-plausibleba/SKILL.md` · `SKILL.md`
✓ Skills são documentos de método de BA (mapeamento de capacidades, taxonomia), sem ferramentas, prompts executáveis ou código — `skills/ba-capability-mapping/SKILL.md` · `SKILL.md`
✓ Templates de documentos (transcrição de descoberta, documento de contexto), não lógica — `skills/ba-opmodel-context/templates/discovery-transcript.md` · `discovery-transcript.md`
✗ Empacotado como plugin do Claude Code (marketplace), não uma biblioteca Rust ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Exemplo de bundle de skills em JSON schema, conteúdo documental, não mecanismo de execução — `examples/ba-skills-bundle.schema.json` · `ba-skills-bundle.schema.json`
✗ Artefatos de análise de negócio em planilhas (mapa de capacidade, modelo conceitual, value stream), sem relação com agentes de IA — `examples/portfolioprop_capability_map_v2.xlsx` · `portfolioprop_capability_map_v2.xlsx`

### pleaseprompto/domain-check-skill — descartar

- Código: 19 arquivos, 60 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestrador assíncrono que roda RDAP, WHOIS, DNS, web e TLS em paralelo e monta relatório com veredito — `skills/domain-check/scripts/_lib/orchestrator.py` · `check_domain`
✓ Resolver DNS UDP próprio em formato de fio RFC 1035 contra servidores NS de registro, como desempate para TLDs com WHOIS oculto por GDPR — `skills/domain-check/scripts/_lib/auth_dns.py` · `query`
✓ Árvore de decisão por classe de TLD (GTLD_FULL, CCTLD_DSGVO, CCTLD_OPEN) combinando evidências com força e confiança — `skills/domain-check/scripts/_lib/verdict.py` · `decide`
✓ Lookup RDAP com bootstrap da IANA e cache de 24h em diretório temporário — `skills/domain-check/scripts/_lib/rdap.py` · `lookup`
✓ Inspeção de certificado TLS em duas etapas (contexto verificado e fallback não verificado com parser de PEM) — `skills/domain-check/scripts/_lib/presence.py` · `check_tls`
✓ Gerador e pontuação heurística de nomes de domínio (sílabas, plosivas, typosquat) com matriz de TLDs por caso de uso — `skills/domain-check/scripts/_lib/naming.py` · `generate_candidates`
✓ CLI com subcomandos check/bulk/ssl/resolve/score/sort e saída NDJSON/JSON/tabela — `skills/domain-check/scripts/domain_check.py` · `build_parser`
✓ Classificador de TLD com conjuntos gtld/ccTLD e extração de TLD de dois rótulos como co.uk — `skills/domain-check/scripts/_lib/tld_classifier.py` · `classify`

### pleaseprompto/notebooklm-mcp — descartar

- Código: 50 arquivos, 78 KB; linguagens: ts 36 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript, não encaixa nos crates Rust do zylos, e dependeria de um serviço externo (Google NotebookLM via automação de browser). A única ideia aproveitável em espírito — o envelope _provenance marcando resposta de LLM como conteúdo não confiável — já tem análogo no item 32.1 do plano.
- Já no plano: 27A/27.1-27.5 (servidor MCP completo, recursos e prompts), 37.16 (cliente MCP completo), F22 (memória/RAG local), 32.1 (marcação de conteúdo não confiável)

✓ Servidor MCP completo em TypeScript com stdio e HTTP, capacidades de tools, resources, prompts, completions e logging, roteando ~20 ferramentas por switch no manipulador de chamadas — `src/index.ts` · `NotebookLMMCPServer`
✓ Autenticação do Google feita por login interativo no navegador com persistência de cookies e validação de expiração de cookies críticos (SID, __Secure-1PSID etc.) — `src/auth/auth-manager.ts` · `AuthManager`
✓ Cada resposta carrega um envelope de proveniência marcando o texto como síntese de LLM sobre documentos possivelmente manipuláveis pelo atacante — `src/types.ts` · `AskQuestionResult`
✓ Sessões de chat com contexto conversacional persistente, limite de sessões concorrentes e timeout de 15 minutos — `src/session/session-manager.ts` · `SessionManager`
✓ Citações estruturadas extraídas da resposta do NotebookLM (marcador, número, nome e trecho da fonte) conforme o formato pedido (inline/footnotes/json) — `src/notebooklm/citations.ts` · `citations`
✓ Watchdog que detecta página de navegador morta/zumbi com evaluate de tempo limitado e classificação de erros recuperáveis para reconstruir o contexto — `src/browser/watchdog.ts` · `pageIsAlive`
✓ Fallback de canal do navegador que troca Chrome do sistema pelo Chromium embutido quando o lançamento falha em padrões conhecidos — `src/browser/chromium-fallback.ts` · `isChannelFailure`
✓ Multi-conta por perfis isolados de Chrome em subpastas de dados, com slug normalizado por flag --account ou variável de ambiente — `src/auth/account-switcher.ts` · `applyAccountToConfig`

### plex-ui/docs — descartar

- Código: 16178 arquivos, 51 KB; linguagens: ts 1062 arq., tsx 1054 arq., mjs 38 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP que expõe apenas ferramentas de consulta de documentação de componentes UI (listar, buscar, detalhar) via stdio — `packages/mcp/src/index.ts` · `McpServer`
✓ Componente visual de badge com variantes de cor e tamanho, sem lógica de agentes — `packages/ui/src/components/Badge/index.tsx` · `Badge`
✓ Biblioteca de componentes para React Native com tema, toolbars e tab bars — `packages/react-native/src/index.ts` · `ThemeProvider`
✓ Motor de refração óptica para efeito de vidro em CSS/SVG (displacement map com feDisplacementMap) — `packages/styles/src/glass/index.ts` · `refractionFilter`
✓ Resolvedor de design tokens gerado de arquivos CSS por script de build — `packages/styles/src/tokens/index.ts` · `createTokenResolver`
✓ Plugin Vite que fixa configurações de CSS (transformer postcss, minify esbuild) e injeta declaração @layer — `packages/styles/src/vite/index.ts` · `plexui`
✓ Site de documentação Next.js com demos, comparativos e landing page — `app/(home)/page.tsx` · `Hero`

### pmprompt/claude-plugin-product-management — descartar

- Código: 55 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo Python do repositório é um verificador de integridade do cases.jsonl: valida campos exatos, IDs duplicados e se cada skill de skills/ tem ao menos um caso de eval — `evals/product-management/check_cases.py` · `FIELDS`
✓ Os IDs dos casos de eval devem seguir o formato <skill>:<case> e apontar para skills existentes — `evals/product-management/check_cases.py` · `counts`
✗ As skills são 30+ arquivos SKILL.md puramente descritivos de métodos de produto (JTBD, Shape Up, OKRs, PRD etc.), sem código executável — `skills/prd-writer/SKILL.md` · `SKILL.md`
✗ Os commands são arquivos Markdown de slash-commands para o plugin Claude (write-prd, competitive-intel, pricing etc.) — `commands/write-prd.md` · `write-prd.md`
✗ O repositório é um plugin empacotado para marketplace do Claude, com manifestos .claude-plugin/plugin.json e .claude-plugin/marketplace.json — `.claude-plugin/plugin.json` · `plugin.json`

### pogzyb/tourist — descartar

- Código: 57 arquivos, 23 KB; linguagens: py 20 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: as listas de seletores de leitura (READABLE_CONTAINER_SELECTORS/JUNK_SELECTORS) e a tabela de gerenciadores de cookies poderiam inspirar o fatiamento do RAG (22.4) e o navegador do desktop (32.14), mas em Python e sem mecanismo novo. Não é Rust nem orquestração de agentes.
- Já no plano: 22.4, 22.7, 32.14 e 34.6 já cobrem fatiamento, citações, navegador com cookies e leitura de sites sem API

✓ Serviço FastAPI que expõe endpoints /v1 de scraping via fábrica de app — `src/tourist/app/__init__.py` · `create_app`
✓ Motor de scraping headless com Chromium (patchright) que simula comportamento humano e aceita banners de cookies — `src/tourist/service/driver.py` · `get_serp_results`
✓ Extração de candidatos SERP do Brave/DuckDuckGo com dedupe e exclusão de hosts — `src/tourist/service/utils.py` · `extract_serp_candidates`
✓ Conversão de HTML para Markdown com poda de lixo (modais, cookies, anúncios) — `src/tourist/service/utils.py` · `to_markdown`
✓ Servidor MCP (fastmcp) com ferramenta web_search e middleware de autenticação por header X-API-KEY — `src/tourist/mcp/__init__.py` · `create_mcp`
✓ Cliente Python do serviço com round-robin entre múltiplas URLs de função e chaves sync/async — `src/tourist/client/client.py` · `TouristScraper`
✓ Exemplos de ferramentas para LangChain e LlamaIndex, só como integração de terceiros — `examples/langchain_tools/main.py` · `main`

### post-bridge-hq/agent-mode — descartar

- Código: 22 arquivos, 25 KB; linguagens: ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin OpenClaw que registra 5 ferramentas de publicação (listar contas, publicar/agendar, resultados por conta, upload de mídia, listar posts) que chamam a API REST do Post Bridge via fetch com Bearer token — `openclaw/src/index.ts` · `definePluginEntry`
✓ Upload local em duas etapas: pede URL pré-assinada em /v1/media/create-upload-url e faz PUT direto do arquivo para o storage — `openclaw/src/index.ts` · `uploadLocalFile`
✓ Configuração da chave de API lida do config de plugins do host, com erro claro se ausente — `openclaw/src/index.ts` · `readConfig`
✓ CLI Node.js sem dependências com comandos JSON-in/JSON-out (setup, accounts, post, posts, upload, analytics, results, media) — `skills/post-bridge/scripts/post-bridge.js` · `COMMANDS`
✓ Salva a chave de API em arquivo com permissão restrita 0o600/0o700 (chmod explícito para arquivos existentes) — `skills/post-bridge/scripts/post-bridge.js` · `saveApiKey`
✓ Prompt guidelines embutidos para evitar comportamento de spam (variar caption por conta, preferir agendamento) — `openclaw/src/index.ts` · `promptGuidelines`
✗ Repositório é principalmente manifesto de plugin, skills em Markdown e logo; só 2 arquivos de código real (1 ts, 1 js) — `plugin.json` · `COMMANDS`

### postman-devrel/postman-claude-code-plugin — descartar

- Código: 47 arquivos, 11 KB; linguagens: py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — a única ideia tangível (validador de integridade de skills/plugins por estrutura e frontmatter) já é coberta e superada pelos itens 32.9 (SHA-256 + OSV) e 35.4 (assinatura Ed25519) do plano.
- Já no plano: 32.9 (F32), 35.4 (F35), 37.12

✓ Script que valida links internos de arquivos Markdown percorrendo o repositório com rglob — `.github/scripts/check-internal-links.py` · `check_file_links`
✓ Parser manual de frontmatter YAML que valida campos obrigatórios (name, description) de skills — `.github/scripts/validate-frontmatter.py` · `validate_skills`
✓ Validação de allowed-tools contra ferramentas conhecidas e padrão mcp__postman__* — `.github/scripts/validate-frontmatter.py` · `MCP_TOOL_RE`
✓ Validação de plugin.json exigindo name/version/description e semver de 3 partes — `.github/scripts/validate-json.py` · `validate_plugin_json`
✓ Validação de .mcp.json exigindo mcpServers com type e url — `.github/scripts/validate-json.py` · `validate_mcp_json`
✓ Validação estrutural cruzada do plugin: exigência de SKILL.md com frontmatter em cada diretório de skills — `.github/scripts/validate-structure.py` · `has_frontmatter`
✗ O conteúdo do repositório é majoritariamente SKILL.md e arquivos de referência em Markdown (44 dos 47 arquivos), não código executável de agentes — `skills/postman-mcp-server/SKILL.md` · `SKILL.md`

### poulrohan23/mypowers — descartar

- Código: 68 arquivos, 33 KB; linguagens: sh 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas a ideia de atestação Merkle de artefatos e de verificação de integridade antes de importar skills/plugins poderia inspirar os itens 32.9 e 35.4 do plano, mas a implementação é shell POSIX dependente do ecossistema Claude, não reaproveitável em Rust. Nada do código em si serve ao zylos.
- Já no plano: 32.9 (integridade de plugins/skills/MCP com SHA-256 + OSV) e 35.4 (assinatura Ed25519 com anti-replay) já cobrem com mais rigor o que o repositório faz

✓ Atesta arquivos gerando raiz Merkle com SHA-256 (folhas de arquivo, postura, modo e raiz anterior) e escreve manifest JSON no cofre — `scripts/attest.sh` · `merkle_root`
✓ Ponto de entrada de importação de artefato que valida checksum SHA-256, calcula raiz Merkle e rejeita padrões de injeção (curl\|sh, rm -rf, $(, backticks) — `scripts/bridge-import.sh` · `integrity_error`
✓ Detector de segredos codificados por linha (OpenAI, AWS, GitHub, Slack, Stripe, chave privada) com indireção de variável de ambiente e placeholders — `scripts/scan.sh` · `scan_secret_line`
✓ Calcula postura de segurança (BASIC/PARTIAL/FULL) detectando ferramentas locais trivy/grype/syft/semgrep/cosign/rekor e normaliza modo de permissão do Claude — `scripts/posture.sh` · `normalize_claude_permission_mode`
✓ Parser JSON escrito em awk puro que extrai tool_input de eventos de hook do Claude — `scripts/lib.sh` · `extract_json_string`
✓ Verifica presença de bundle de skills Superpowers (brainstorming, writing-plans, test-driven-development) em raízes ~/.claude e ~/.codex — `scripts/check-superpowers.sh` · `has_required_skill_bundle`
✗ Hooks de segurança pré-edição e commit-gate implementados como shell script chamado pelo ciclo de hooks do Claude — `hooks/pre-edit-security/claude-hook.sh` · `claude-hook.sh`

### ppak10/rocketsmith — descartar

- Código: 217 arquivos, 15567 KB; linguagens: py 67 arq., tsx 36 arq., ts 14 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o padrão de registro de ferramentas MCP e o push de eventos por WebSocket já são cobertos pelo plano (F27A, 27.2, 23.x/cockpit); o domínio é aeromodelismo/ impressão 3D, sem motor de agentes genérico.
- Já no plano: 27.1, 27.2, 22.x, 23.x

✓ Servidor MCP via stdio com FastMCP que registra ferramentas de múltiplos módulos de domínio (openrocket, prusaslicer, cadsmith, gui, rag) — `src/rocketsmith/mcp/__main__.py` · `FastMCP`
✓ Servidor GUI leve com arquivos estáticos, API REST e push por WebSocket para clientes conectados — `src/rocketsmith/gui/server.py` · `_build_app`
✓ Ferramenta MCP que gerencia ciclo de vida do servidor GUI (start/dev/stop) com arquivos de PID e detecção de portas — `src/rocketsmith/gui/mcp/server.py` · `gui_server`
✓ Indexação de datasets do HuggingFace em coleções ChromaDB com upsert em lotes de 500 — `src/rocketsmith/rag/index.py` · `index_dataset`
✓ Frontend React que consome eventos via WebSocket e renderiza painéis de voo, montagem e peças — `src/rocketsmith/gui/web/src/App.tsx` · `App`
✓ Módulo cliente offline que embute arquivos (texto e STL em base64) num bundle data.js para uso via file:// — `src/rocketsmith/gui/web/src/lib/server.ts` · `updateOfflineFile`
✓ Definições e renderização ASCII de componentes de foguete (noses, tubes, fins) — `src/rocketsmith/openrocket/ascii/core.py` · `get_default_width`

### prajhan26/sculpture-plugin — descartar

- Código: 27 arquivos, 23 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Apenas a ideia conceitual de declarar capacidades removidas num spec e registrar tentativas violadas já existe no plano como Perfil de ferramenta, egress, detector de injeção (14.2/14.3/14.7) e política declarativa (32.8). O código em si é Python acoplado ao SDK Anthropic, sem valor de reimplementação.
- Já no plano: 14.2 (Perfil da ferramenta), 14.3 (egress), 14.7 (detector de injeção), 32.8 (politicas.toml)

✓ Filtra da requisição as ferramentas bloqueadas antes de chamar a API (Wall 1) — `tools/enforce.py` · `filter_tools`
✓ Intercepta a resposta e remove blocos tool_use alucinados de capacidades removidas (Wall 2) — `tools/enforce.py` · `intercept_response`
✓ Injeta no system prompt as capacidades removidas, tópicos bloqueados/permitidos e regras comportamentais (Wall 3) — `tools/enforce.py` · `build_system_prompt`
✓ Cliente wrapper que aplica as três paredes em cada chamada de messages.create — `tools/enforce.py` · `SculptedClient`
✓ Gera relatório de conformidade legível a partir de sculpture.yaml e do log de violações — `tools/audit.py` · `generate_report`
✓ Registra violações em JSONL com timestamp, ferramenta e capacidade — `tools/enforce.py` · `log_violation`
✓ Mostra pontuação de segurança e economia de tokens estimada das capacidades removidas — `tools/status.py` · `security_score`
✓ O kernel é um spec YAML declarativo (remove/keep/constraints) carregado por todos os scripts — `tools/enforce.py` · `load_spec`

### prajyotbankade/flow — descartar

- Código: 77 arquivos, 311 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial; o zylos já cobre priorização, gates de revisão e contexto via F31 (projetos com coordenador), 34.20/35.8 (memória e contexto em camadas) e F34.5 (playbooks). No máximo, a ideia de slicer de contexto por intenção com orçamento de tokens é redundante com 35.8.
- Já no plano: F31 (31.1-31.9), 34.20, 35.8, F34.5

✓ CLI Typer que gerencia backlog.json com resolução de arquivo por flag/env e códigos de saída para conflito e gate — `skills/backlog-manager/backlog/cli.py` · `_require_store`
✓ Store com travas de lane, watermark gate_from e escrita atômica, toda a lógica de negócio do backlog — `skills/backlog-manager/backlog/core.py` · `BacklogStore`
✓ Servidor HTTP (http.server) com rotas /api/scores, /api/recommend, /api/graph, /api/policies sobre o backlog — `skills/backlog-manager/backlog/server.py` · `compute_item_readiness`
✓ Exceções de domínio mapeadas para códigos de saída e status HTTP — `skills/backlog-manager/backlog/exceptions.py` · `GateViolationError`
✓ Slicer de contexto que detecta intenção da consulta e corta payload JSON por orçamento de tokens antes do LLM — `skills/backlog-manager/evals/context_slicer.py` · `slice_scores`
✓ Parsing de perfis de agente de arquivos .claude/agents/*.md com frontmatter YAML simples — `skills/backlog-manager/backlog/server.py` · `parse_agent_files`
✓ Evals que chamam LLM via OpenAI ou Ollama com contagem de tokens por prompt/completion — `skills/backlog-manager/evals/eval_flow_skill.py` · `run_flow_tribunal`

### pranavtotla/heimdall — descartar

- Código: 40 arquivos, 45 KB; linguagens: sh 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Verifica dependências ffmpeg e whisper-cpp e devolve JSON de contexto para hook SessionStart, sempre com exit 0 (consultivo) — `scripts/check-deps.sh` · `missing_json`
✓ Baixa modelo GGML do Whisper com verificação de checksum sha256 e retomada de download — `scripts/download-model.sh` · `sha256_of`
✓ CLI standalone que extrai frames e transcrição de vídeo via ffmpeg/ffprobe, com estratégias interval, scene e keyframe e cache por hash do arquivo — `scripts/extract.py` · `detect_scenes`
✓ Escreve manifest canônico frames.json com timestamp e scene_score por frame — `scripts/extract.py` · `write_frames_manifest`
✓ Instalador de dependências por SO (macOS via brew, Linux/WSL via apt ou build de whisper.cpp) — `scripts/install-deps.sh` · `install_whisper_from_source`
✓ Gera vídeo de teste sintético com corte de cena em timestamp conhecido para os testes — `scripts/generate-fixture.sh` · `VARIANT`
✗ Suite de testes pytest cobrindo pipeline, extração de cena, transcrição e resolução de modelo — `tests/test_pipeline.py` · `conftest`

### praneybehl/llm-wiki-plugin — descartar

- Código: 252 arquivos, 81 KB; linguagens: ts 32 arq., py 29 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho apenas: o formato de perguntas/respostas estruturadas do 'System One' para gates de relevância/evidência/injeção (falha aberta) dialoga com 22.3, 22.6, 14.7 e 32.3. Nada reaproveitável diretamente, pois é TS/Cloudflare e o plano já define motor RAG e MCP próprios em Rust.
- Já no plano: não

✓ Servidor MCP completo com ferramentas wiki_overview, wiki_read, wiki_search, wiki_commit e wiki_graph registradas via registerTool sobre @modelcontextprotocol/server — `server/src/mcp/server.ts` · `buildMcpServer`
✓ Camada de grafo de conhecimento que extrai nós tipados e arestas (mentions, sourced_from, summarizes_raw) do frontmatter YAML de páginas Markdown — `server/src/core/graph.ts` · `buildGraph`
✓ Camada opcional de decisões tipadas que envia requisições 'System One' a quatro backends (Workers AI, TypeSafe, OpenRouter, Liquid) e sempre falha aberto — `server/src/decisions/index.ts` · `decide`
✓ Entrada Cloudflare Worker com OAuth provider, escopos wiki:read/wiki:write e fallback para bearer token em /mcp — `server/src/index.ts` · `principalFromProps`
✓ Backend falso determinístico offline que avalia os checks D1 (relevância de busca), D2 (evidência), D3 (relação) e D5 (injeção) por sobreposição de tokens — `eval/decisions/fake_backend.py` · `answer_question`
✓ Runner de avaliação que ajusta limiar maximizando F1 em split tune/teste para as checagens de decisão — `eval/decisions/run_eval.py` · `fit_threshold`
✓ Scripts Python locais para ingestão, busca, grafo e lint da wiki que acompanham o plugin como skills — `skills/llm-wiki/scripts/wiki_search.py` · `wiki_search`
✓ Deploy alvo é Cloudflare Workers (wrangler.jsonc) com testes via vitest e miniflare, não Rust nem executável local — `server/vitest.config.ts` · `cloudflareTest`

### prematzerosoft/forgestack — descartar

- Código: 34 arquivos, 30 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: os scripts são metodologia de prompt para agentes externos; a ideia de portão de pré-requisitos por fase e slicing de contexto já está coberta pela governança (F14), memória em camadas (34.20/35.8) e coordenador de projetos (F31).
- Já no plano: F31 (31.1, 31.3), 34.20, 35.8, 37.2 e 37.12 cobrem sessão/checklist de projeto, memória em camadas, slicing de contexto e skills

✓ Cria sessão de projeto como JSON em .forgestack/sessions/<uuid>.json com campos name, status, backlog, tech_stack — `.agents/skills/forgestack/scripts/init_project.py` · `slugify`
✓ Divide tarefas do backlog com story_points > 3 em subtarefas de até 3 pontos, marcando a original como meta — `.agents/skills/forgestack/scripts/micro_plan.py` · `micro_plan`
✓ Gera resumo compacto de contexto com fatiamento lazy (context_only, backlog_pending, task_only) para economizar tokens — `.agents/skills/forgestack/scripts/sync_context.py` · `slice_context_only`
✓ Portão duro de pré-requisitos por fase (spec, architecture, planning, implementation) que sai com código 1 e dica de correção — `.agents/skills/forgestack/scripts/validate_phase.py` · `PREREQUISITES`
✓ Exporta documentos de fase (requirements.md, spec.md, architecture.md, backlog.md) como Markdown para a pasta output/<slug>/docs — `.agents/skills/forgestack/scripts/write_phase_doc.py` · `write_backlog`
✓ Atualiza um campo arbitrário da sessão por CLI (--field, valor JSON) e grava updated_at — `.agents/skills/forgestack/scripts/save_session.py` · `main`
✓ Resto do repositório é apenas documentação e arquivos de agente/prompt (SKILL.md, agent.md, prompt.md, AGENTS.md), sem executor de agentes nem runtime — `.agents/skills/forgestack/SKILL.md` · `forgestack`

### preset-io/agent-skills — descartar

- Código: 217 arquivos, 116 KB; linguagens: mjs 8 arq., sh 2 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada além de inspiração menor: o formato SKILL.md + references + validação de empacotamento poderia informar o item 37.12 (skills com carregamento progressivo), mas isso já está previsto e não há código Rust ou mecanismo novo. O sincronismo de config MCP a partir de uma fonte única é trivial e o F27 já cobre MCP completo.
- Já no plano: 37.12 (skills completas), 27.1-27.7 (MCP servidor/cliente), 32.9 (integridade de plugins/skills)

✓ Empacota skills em ZIPs compatíveis com upload no Claude web/Desktop, embutindo references/ e examples/ num único SKILL.md e validando estrutura do ZIP — `scripts/build-claude-web-skills.mjs` · `buildSkill`
✓ Gera e valida o ZIP de plugin para o portal OpenAI, com checagens de semver, limites de campos e contraste de cor — `scripts/build-openai-plugin-zip.mjs` · `checkPackage`
✓ Verifica por drift textual se as políticas de segurança (gate policy) das skills repetem o documento canônico, com sentinelas de linguagem antiga — `scripts/check-gate-policy.mjs` · `CANONICAL_SENTENCES`
✓ Escaneia docs com regex para detectar afirmações desatualizadas sobre a fonte de verdade das ferramentas MCP do gateway — `scripts/check-mcp-gateway-claims.mjs` · `findStaleClaims`
✓ Sincroniza configs de conexão MCP de vários clientes (claude-code, cursor, vscode, codex) a partir de um único gateway.json — `scripts/sync-mcp-config.mjs` · `generatedFiles`
✓ Sincroniza a versão do arquivo VERSION em todos os manifests de plugin (.claude-plugin, .codex-plugin, .cursor-plugin) — `scripts/sync-version.mjs` · `parseVersion`
✓ Testa parsers documentados de conversão Tableau→Preset executando os snippets de produção contra fixtures XML — `scripts/test-tableau-parsers.py` · `TableauParsers`
✓ Suíte de smoke test que valida manifests de marketplace, links de markdown e builds de ZIPs por plugin — `scripts/smoke-test.sh` · `check_markdown_links`

### pressio/rom-tools-and-workflows — descartar

- Código: 1178 arquivos, 17 KB; linguagens: py 113 arq., sh 6 arq.; licença detectada: BSD (modelo: BSD-3-Clause)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca Python para construção de espaços vetoriais e ROMs (reduced-basis, POD, greedy), não um sistema de agentes — `romtools/__init__.py` · `vector_space`
✓ Classe que combina espaços vetoriais compostos com bases e vetores de deslocamento — `romtools/composite_vector_space/__init__.py` · `CompositeVectorSpace`
✓ Módulo HPC com dispatchers local/remoto para rodar workflows de avaliação de modelos via SSH — `romtools/hpc/__init__.py` · `RemoteDispatcher`
✓ Scripts auxiliares de manutenção de licença e checagem de marcadores MPI no pytest — `helper_scripts/check-mpi-size.py` · `parse_diff_output`
✓ Licença BSD-3-Clause de NTESS (Sandia), com contatos de pessoa no cabeçalho dos arquivos — `romtools/__init__.py` · `__all__`
✗ Grande parte do repositório é documentação/notebooks com dados de demos, não código reutilizável — `docs/source/demos/notebooks/greedy_example/fom/run_0/params.dat` · `params`

### printagram/skill-dev-tracker — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore com 24 arquivos, todos markdown/JSON/YAML, sem nenhum arquivo de código-fonte (resumo indica 'Linguagens: nenhuma' e 'nenhum arquivo de código encontrado') — `plugins/dev-tracker/SKILL.md` · `SKILL.md`
✗ Conteúdo central é uma skill em formato de documentação com exemplos de arquivos CLAUDE/DECISIONS/DEVLOG, não mecanismo executável — `plugins/dev-tracker/examples/DEVLOG.example.md` · `DEVLOG.example.md`
✗ Heurísticas de auditoria são texto de referência, não implementação — `plugins/dev-tracker/references/audit-heuristics.md` · `audit-heuristics.md`
✗ Registro de projetos é um JSON de exemplo, não um serviço ou store de código — `plugins/dev-tracker/references/project-registry.example.json` · `project-registry.example.json`
✗ Evals são apenas README e JSON de definição, sem runner ou código — `plugins/dev-tracker/evals/evals.json` · `evals.json`
✗ Empacotamento é plugin de marketplace do Claude, sem Rust nem biblioteca reaproveitável — `plugins/dev-tracker/.claude-plugin/plugin.json` · `plugin.json`

### product-on-purpose/pm-skills — descartar

- Código: 1460 arquivos, 42 KB; linguagens: mjs 45 arq., ps1 24 arq., sh 24 arq., js 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um pacote de skills de PM para Claude/Codex, não código de agentes em Rust. A única ideia tangencial (rotear contexto por fase do projeto em um hook SessionStart) já é coberta de forma mais ampla pelo F14 (governança no laço do agente) e F37.3 (ganchos do laço).
- Já no plano: F14.1/F14.7, F37.3 (ganchos do laço do agente); skills: F37.12

✓ Hook PreToolUse que avalia regras de casa (em-dash, placeholder, métrica fabricada) via evaluateGuardrail e falha aberta em erro — `hooks/guardrails.mjs` · `evaluateGuardrail`
✓ Roteador de fase no SessionStart que resolve fase declarada/branch/artefatos e injeta skills relevantes — `hooks/phase-router.mjs` · `route`
✓ Validador bash que assegura sincronia entre comandos/ e tabela de comandos do AGENTS.md — `scripts/check-agents-md-command-sync.sh` · `check-agents-md-command-sync.sh`
✓ Verificador estrutural de artefatos de briefing que confere 'Draws on' contra IDs de claims mestres — `scripts/check-briefings-trace.mjs` · `checkText`
✓ Detector de contagens desatualizadas em docs que conta skills/commands/workflows e varre arquivos rastreados — `scripts/check-count-consistency.mjs` · `countResources`
✓ Grande volume de documentação interna de esforços/auditorias (1460 arquivos, 42 KB de código), sem biblioteca Rust — `docs/internal/efforts/README.md` · `README`
✗ Empacotador de release em PowerShell que valida sample library e manifest e gera SHA256 — `scripts/build-release.ps1` · `build-release`

### prog-jacob/habit — descartar

- Código: 48 arquivos, 20 KB; linguagens: sh 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.2 (instruções de projeto em arquivo), 34.20/22.x (memória em camadas e RAG), 37.3 (ganchos do laço do agente) e 37.12 (skills) já cobrem as ideias

✓ Captura prompts de hooks em JSONL com redação de segredos e teto de tamanho — `bin/lib/capture.sh` · `cmd_capture`
✓ Índice derivado do frontmatter de arquivos *.md em uma passada de awk, com sombra de projeto sobre global — `bin/lib/index.sh` · `_frontmatter_rows`
✓ CRUD de hábitos em escopo global/projeto com escrita atômica e validação de corpo de regra — `bin/lib/habit.sh` · `cmd_write_habit`
✓ Fluxo de destilação com claim de inbox, snapshot e undo re-executável — `bin/lib/inbox.sh` · `cmd_undo`
✓ Dispatcher de hooks que roteia session-start/capture/pre-compact sem nunca bloquear a sessão — `hooks/habit-hook.sh` · `EVENT`
✓ Leitura de arquivos de instrução existentes (CLAUDE.md, AGENTS.md, MEMORY.md) para deduplicar candidatos — `bin/lib/context.sh` · `cmd_context_files`
✓ Escritura atômica via temp oculto com rename no mesmo filesystem — `bin/lib/common.sh` · `atomic_write_file`
✓ CLI mecanica de comandos cmd_* declarando que toda inteligência é do modelo — `bin/habit-tools.sh` · `require_jq`

### program247365/awesome-github-copilot — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas 4 arquivos, todos de documentação/metadados de repositório, sem nenhum diretório de código — `readme.md` · `readme`
✗ Nenhum arquivo de código foi encontrado (bytes de código: nenhuma) e não há trechos centrais para analisar — `contributing.md` · `contributing`
✗ Não existe arquivo de licença no repositório — `code-of-conduct.md` · `code-of-conduct`
✗ Não há mecanismo, função ou struct aproveitável — o resumo indica explicitamente 'nenhum arquivo de código encontrado' — `.gitattributes` · `.gitattributes`

### promptarc/promptarc-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; a árvore lista só JSON e arquivos SKILL.md em Markdown, com 0 KB de código — `README.md` · `promptarc-plugin`
✓ Configuração declarativa de ganchos em JSON, sem implementação — `hooks/hooks.json` · `hooks`
✓ Skill em Markdown de contexto, conteúdo documental sem código — `skills/context/SKILL.md` · `context`
✓ Skill em Markdown de PR, conteúdo documental sem código — `skills/pr/SKILL.md` · `pr`
✓ Skill em Markdown de busca, conteúdo documental sem código — `skills/search/SKILL.md` · `search`
✓ Skill em Markdown de compartilhamento, conteúdo documental sem código — `skills/share/SKILL.md` · `share`
✗ Arquivo de manifesto do plugin Claude (ponto de entrada declarativo, não lógica) — `.claude-plugin/plugin.json` · `plugin`

### prowlo-com/prowlo-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem licença na raiz (apenas um LICENSE dentro de prowlo/, tipo não especificado))
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 14 arquivos, 0 KB de código e nenhuma linguagem detectada, sem arquivo de licença na raiz — `.gitignore` · `não há símbolos de código no repositório`
✗ Estrutura de plugin do Claude Code (manifesto de marketplace) sem implementação — `.claude-plugin/marketplace.json` · `não há símbolos de código no arquivo`
✗ Manifesto de plugin com arquivos .mcp.json apenas de configuração — `prowlo/.claude-plugin/plugin.json` · `não há símbolos de código no arquivo`
✗ Comandos são arquivos de texto markdown, não funções — `prowlo/commands/prowlo-digest.md` · `não há símbolos de código no arquivo`
✗ Skills são documentação markdown de monitoramento de marca/menções/digest, sem lógica executável — `prowlo/skills/social-research/SKILL.md` · `não há símbolos de código no arquivo`

### publicala/bake-claude-md-files — descartar

- Código: 11 arquivos, 0 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração do Prettier com proseWrap 'never' e overrides para arquivos markdown — `prettier.config.mjs` · `proseWrap`
✓ Desliga formatação de linguagem embutida em arquivos .md e .mdx via overrides — `prettier.config.mjs` · `embeddedLanguageFormatting`
✓ Define uma lista de overrides por padrão de arquivo na config — `prettier.config.mjs` · `overrides`
✓ Preserva quebra de linha em arquivos YAML pela config de formatação — `prettier.config.mjs` · `yaml`
✓ Único arquivo de código executável do repositório é uma config de 321 bytes; skills/evals/CI são só markdown e templates — `prettier.config.mjs` · `Config`

### pupfish-llc/qlik-agents — descartar

- Código: 52 arquivos, 10 KB; linguagens: sh 1 arq.; licença detectada: LICENSE: Copyright (c) 2026 Pupfish, LLC. All rights reserved.  (modelo: Copyright (c) 2026 Pupfish, LLC. All rights reserved. (proprietária, sem licença aberta))
- Serve ao zylos: nada
- Já no plano: não

✓ Único código executável do repositório é um hook bash que valida sintaxe de scripts .qvs do Qlik (construções SQL em contexto LOAD, balanceamento de blocos IF/SUB/FOR) — `hooks/validate-qvs-syntax.sh` · `process_file`
✓ Hook integra-se ao Claude Code via PostToolUse, lendo tool_input.file_path do stdin como JSON — `hooks/hooks.json` · `hooks`
✓ Regras de validação embutidas: detecta HAVING, Count(*), BETWEEN, CASE WHEN, LIMIT e IN em contexto LOAD, com exclusão de blocos SQL pass-through — `hooks/validate-qvs-syntax.sh` · `add_finding`
✓ Agentes são apenas arquivos de instruções em markdown (orquestrador, arquiteto de dados, desenvolvedor de script, etc.), sem implementação — `agents/orchestrator.md` · `orchestrator`
✗ Skills são documentação de domínio Qlik (modelagem estrela, set analysis, carga incremental) em markdown, não código — `skills/qlik-data-modeling/star-schema-patterns.md` · `star-schema-patterns`
✗ Templates de script Qlik (.qvs) como calendário mestre e tratamento de erros — `skills/qlik-load-script/script-templates/master-calendar.qvs` · `master-calendar`
✗ Licença é copyright reservado da empresa, sem licença open source permissiva — `LICENSE` · `LICENSE`

### pydantic/pydantic — descartar

- Código: 3591 arquivos, 150 KB; linguagens: rs 144 arq., py 63 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo em Rust exposto ao Python via pyo3: pymodule `_pydantic_core` exporta `SchemaValidator` e `SchemaSerializer` — `pydantic-core/src/lib.rs` · `_pydantic_core`
✓ Validador de esquema em Rust que valida entrada Python/JSON/strings com modo estrito e guarda de recursão — `pydantic-core/src/validators/mod.rs` · `SchemaValidator`
✓ Serializador que converte valores para Python ou JSON com filtros include/exclude e modo round_trip — `pydantic-core/src/serializers/mod.rs` · `to_json`
✓ Metaclass que constrói modelos, valida atribuição e usa handlers de setattr memoizados por desempenho — `pydantic/main.py` · `BaseModel`
✓ Benchmarks de validação (int/list/dict, erros) medindo `validate_json` e `validate_python` — `pydantic-core/benches/main.rs` · `build_schema_validator`
✓ Motor de parse JSON próprio (jiter) com cache de strings e modo parcial usado por `from_json` — `pydantic-core/src/lib.rs` · `from_json`
✓ Sistema de tipos de erro estruturados com localização (LocItem/Location) e lista de todos os erros — `pydantic-core/src/errors/mod.rs` · `ValLineError`

### pydantic/skills — descartar

- Código: 271 arquivos, 70 KB; linguagens: py 4 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código: é quase tudo Markdown (skills de migração para pydantic-ai) e scripts de sincronização/agregação específicos do ecossistema Claude/Codex/Logfire. No máximo, o modelo de sincronização de skills upstream com verificação de byte-idêntica inspiraria a parte de distribuição de skills (37.12), mas isso é ideia, não mecanismo reaproveitável.
- Já no plano: 37.12 e 32.9 (skills, integridade de plugins) já cobrem o que seria aproveitável

✓ Script que sincroniza conteúdo de skills de repositórios upstream via git clone e rsync --delete — `scripts/sync-from-upstream.sh` · `sync_skill`
✓ Verificador de que cópias standalone de skills são byte-idênticas às dos plugins — `scripts/check-skill-sync.sh` · `check_dir_sync`
✓ Validador Python do manifesto de donos de skills com checagem de caminhos seguros — `scripts/logfire_skill_sources.py` · `parse_sources`
✓ Hook Codex que captura turnos e exporta spans OTLP para o Logfire sem SDK OpenTelemetry — `plugins/logfire-exporter/scripts/codex_logfire_hook.py` · `build_otlp_request`
✓ Wrapper shell que sonda intérpretes Python com watchdog para evitar hooks travados — `plugins/logfire-exporter/scripts/run_codex_logfire_hook.sh` · `probe`
✓ Script que instala/gerencia CLI de telemetria nativa via uv tool — `plugins/logfire/scripts/agent_runtime.py` · `prepare`
✓ Cliente JSON-RPC que liga/desliga servidor MCP do plugin via app-server do Codex — `plugins/logfire/scripts/codex_mcp_policy.py` · `set_policy`

### pyvista/pyvista-manifold — descartar

- Código: 35 arquivos, 46 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra um acessor 'manifold' em pyvista.PolyData via sistema de entry-points para expor operações de geometria — `pyvista_manifold/__init__.py` · `ManifoldAccessor`
✓ Implementa operações booleanas (união, diferença, interseção) entre malhas carregando arrays de células de entrada — `pyvista_manifold/_accessor.py` · `_boolean`
✓ Valida que a malha é um sólido fechado e orientado antes das operações — `pyvista_manifold/_accessor.py` · `_invalid_reason`
✓ Converte PolyData para Manifold com limpeza de vértices duplicados e empacotamento de dados por vértice — `pyvista_manifold/_conversion.py` · `to_manifold`
✓ Gera iso-superfícies de campos escalares e extrusão/revolução de polígonos 2D — `pyvista_manifold/_factory.py` · `level_set`
✓ Cache de conversão invalidado pelo tempo de modificação da malha (VTK MTime) — `pyvista_manifold/_accessor.py` · `_mesh_mtime`
✓ Cria sólidos a partir de nuvens de pontos via casco convexo — `pyvista_manifold/_factory.py` · `hull_points`
✗ Testes de regressão de imagem com cache de renders (ci.yml roda pytest) — `tests/test_image_regression.py` · `test_image_regression`

### qhuang20/shazam — descartar

- Código: 28 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Praticamente nada: as skills são instruções para o Claude Code, e o zylos já prevê skills completas (37.12), ganchos do laço do agente (37.3) e triagem de PR/issue (34.5, 37.17). O padrão de bloquear comandos git perigosos poderia inspirar perfis de ferramenta, mas o 14.2 e o 34.1 já cobrem isso com abordagem mais forte.
- Já no plano: 37.3, 37.12, 37.17, 34.5, 14.2, 34.1

✓ O único script executável do repositório é um hook bash que bloqueia comandos git perigosos por padrões regex — `skills/git-guardrails-claude-code/scripts/block-dangerous-git.sh` · `DANGEROUS_PATTERNS`
✓ O repositório se empacota como plugin do Claude Code via manifestos de marketplace, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✓ Skill de guarda de git define instruções para o agente, sem mecanismo próprio — `skills/git-guardrails-claude-code/SKILL.md` · `guardrails`
✓ Skill de hub agrega as demais, de novo só prosa — `skills/shazam-hub/SKILL.md` · `hub`
✗ Cada skill é apenas documentação em Markdown sem implementação executável — `skills/github-triage/SKILL.md` · `SKILL`
✗ Skill de triagem de issues delimita escopo em arquivo separado, ainda como texto — `skills/github-triage/OUT-OF-SCOPE.md` · `OUT`

### qhuang20/skill-picker — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 5 arquivos, todos JSON/Markdown/ignore, sem bytes de código em nenhuma linguagem — `README.md` · `skill-picker`
✓ Arquivo de skill em Markdown é o único conteúdo funcional declarado, sem implementação — `skills/skill-picker/SKILL.md` · `skill-picker`
✗ Manifest de marketplace de plugin Claude, não de runtime de agentes — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifest de plugin Claude Code, configurativo — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença e tamanho total 0 KB de código — `.gitignore` · `.gitignore`

### qibin0506/llm_trainer — descartar

- Código: 50 arquivos, 60 KB; linguagens: py 33 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (repositório sem LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa treinadores de RLHF (GRPO e PPO) com DeepSpeed ZeRO-2/3, incluindo modo RL multi-turno com serviço de geração — `demo/run_grpo.py` · `GRPOTrainer`
✓ Tem treinador DPO/SimPO com modelo de referência e log_probs em blocos (chunked) — `demo/run_dpo.py` · `DPOTrainer`
✓ Função de regra de recompensa baseada em palavras-chave e máscara de geração para RL multi-turno, só para o demo Shakespeare — `demo/common.py` · `demo_reward_func`
✓ Serviço de geração para RL multi-turno com callback de ambiente (is_done, feedback) — `demo/common.py` · `MultiTurnRLGenerationService`
✓ Script de runner unificado por estágio (--stage pretrain/sft/dpo/grpo/ppo) apenas para o demo — `demo/main.py` · `main`
✓ Matriz de verificação de 28 combinações de treinamento via torchrun — `demo/run_all_tests.sh` · `run_multi_gpu.sh`
✓ Avaliação comparando checkpoints por estágio com perplexidade e recompensa média — `demo/eval.py` · `compare_all_checkpoints`
✓ Preparação de dados e tokenizer de caracteres a partir do tiny_shakespeare, incluindo pares preferenciais para DPO — `demo/prepare_data.py` · `build_dpo_data`

### quarkusio/quarkus-agent-mcp — descartar

- Código: 113 arquivos, 39 KB; linguagens: java 25 arq., ts 4 arq., sh 3 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Java/Quarkus e específico do ecossistema Quarkus. Como inspiração, apenas o padrão de proxy de ferramentas com busca (listar sob demanda em vez de despejar todas no contexto) já aparece no item 34.21 do plano.
- Já no plano: 27A/27.1 (servidor MCP completo), 37.16 (cliente MCP), 34.21 (índice de ferramentas sob demanda), F22 (RAG/embeddings ONNX), F33/37.12 (skills)

✓ Servidor MCP sobre stdio feito para ser lançado por agentes de código (Claude Code etc.), com main Quarkus que aceita --help e --version — `src/main/java/io/quarkus/agent/mcp/Main.java` · `main`
✓ Ferramentas MCP de ciclo de vida do Quarkus: criar, iniciar, anexar e parar apps, gerenciando o processo do quarkus dev — `src/main/java/io/quarkus/agent/mcp/LifecycleTools.java` · `LifecycleTools`
✓ Proxy de ferramentas do Dev MCP dentro do app, com busca e chamada para não inundar o contexto do agente — `src/main/java/io/quarkus/agent/mcp/DevMcpProxyTools.java` · `DevMcpProxyTools`
✓ Gerenciador de containers (Docker/Podman) usado pelas ferramentas do servidor — `src/main/java/io/quarkus/agent/mcp/ContainerManager.java` · `ContainerManager`
✓ Leitor de SQL para RAG de documentação, com testes de streaming e recarga do índice — `src/main/java/io/quarkus/agent/mcp/RagSqlLoader.java` · `RagSqlLoader`
✓ Leitor de skills com teste de fronteira de escrita (limite de onde a skill pode ser gravada) — `src/main/java/io/quarkus/agent/mcp/SkillReader.java` · `SkillReader`
✓ Servidor de embeddings ONNX local em Python (tokenizers + onnxruntime, saída normalizada) dentro do container de RAG — `container/embed_server.py` · `EmbedHandler`
✓ Filtro de ferramentas de navegador com teste dedicado — `src/main/java/io/quarkus/agent/mcp/BrowserToolFilter.java` · `BrowserToolFilter`
✓ Extensão do VS Code que registra o servidor MCP via McpServerDefinitionProvider e resolve/downloada o binário — `plugins/vscode/src/extension.ts` · `activate`

### quartzunit/markgrab-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código-fonte; só 8 arquivos de configuração e documentação — `README.md` · `markgrab`
✓ Configuração de servidor MCP apontando para plugin externo, sem implementação no repositório — `.mcp.json` · `mcpServers`
✓ Skill em Markdown de extração de arquivos, apenas instruções em texto — `skills/extract-file/SKILL.md` · `extract-file`
✓ Skill em Markdown de extração de URLs, sem lógica executável — `skills/extract-url/SKILL.md` · `extract-url`
✓ Skill em Markdown de extração em lote, só documentação — `skills/batch-extract/SKILL.md` · `batch-extract`
✓ Documentos llms.txt e llms-full.txt, sem código que os consuma — `llms.txt` · `llms`
✗ Manifesto de plugin do ecossistema Claude, não do zylos — `.claude-plugin/plugin.json` · `plugin.json`

### qwerfunch/harness-boot — descartar

- Código: 668 arquivos, 137 KB; linguagens: ts 57 arq., sh 5 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o padrão de eventos append-only com rotação e métricas de gate/lead-time poderia inspirar o livro de evidências e rastros (F14), e a ideia de 'blocking drift kinds' antes de complete() lembra o portão de aceitação dos itens 37.1/34.4. Mas tudo é TypeScript acoplado a spec.yaml/CLAUDE.md do Claude Code, não portável de forma direta.
- Já no plano: F14 (14.4, 14.5, 14.6), F37 37.1/37.8, 34.2

✓ Detecta 13 tipos de drift entre spec.yaml e harness.yaml comparando hashes SHA-256 de arquivos derivados (edit-wins detection) — `src/check.ts` · `checkDerived`
✓ Orquestra ciclo de trabalho de quatro verbos (activate → record_gate → add_evidence → complete) com Iron Law exigindo gates passados, evidência mínima e árvore limpa — `src/work.ts` · `complete`
✓ Agrega events.log em métricas de throughput, lead time, gate pass_rate e uso de tokens por modelo — `src/metrics.ts` · `aggregate`
✓ Sync valida spec.yaml com ajv, expande $include, calcula hashes canônicos/Merkle e renderiza domain.md e architecture.yaml — `src/sync.ts` · `run`
✓ Gera relatório somente leitura de status com contagens de features, gates e último sync — `src/status.ts` · `buildReport`
✓ Cerimônia de design review gera template de revisão com revisores fixos e inserção opcional de audio-designer — `src/ceremonies/designReview.ts` · `reviewersFor`
✓ Filtros de eventos (kind/feature/since) para o comando /harness:events — `src/events.ts` · `filterEvents`

### qwize-br/wize-development-kit — descartar

- Código: 767 arquivos, 42 KB; linguagens: js 76 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node apenas scaffalda arquivos agent.yaml/persona.md e valida contra esquema, sem orquestrar execução — `tools/installer/commands/agent.js` · `cmdAgentCreate`
✓ Overlay de segurança filtra argumentos por allowlist antes de chamar executáveis externos via child_process — `src/security-overlay/_shared/allowlist.js` · `filterArgs`
✓ Orquestrador de pentest roda fases como subprocessos Node com timeout e sem shell — `src/security-overlay/_shared/invoke-phase.js` · `invokePhase`
✓ Calculadora CVSS v3.1 sem dependências para pontuar findings — `src/security-overlay/_shared/cvss.js` · `compute`
✓ Converte findings de segurança em backlog de epics/stories em Markdown, não executa nada — `src/security-overlay/_shared/backlog.js` · `buildBacklog`
✓ Detector de ferramentas externas no PATH com cache em arquivo JSON — `src/security-overlay/_shared/detect.js` · `detectTools`
✗ Repositório é quase todo Markdown de definições de agentes/comandos/skills para IDEs (Cursor, Kimi, opencode), sem código de runtime de agentes — `.wize/agents/wize-orchestrator.md` · `wize-orchestrator`
