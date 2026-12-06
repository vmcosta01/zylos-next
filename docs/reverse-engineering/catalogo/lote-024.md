# Catálogo — lote 024

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 43 · indisponível 1 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [getsentry/skills](https://github.com/getsentry/skills) | garimpar | Tem código Python real e reaproveitável (varredura de skills por injeção de prompt, resolução de política de segurança, monitoramento de CI de PR), mas o grosso é SKILL.md em Markdown específico do Sentry. |
| 2 | [gigsmart/haiku-method](https://github.com/gigsmart/haiku-method) | garimpar | Orquestrador TypeScript real sobre MCP (motor de workflow por intents/stages, DAG de units e gate-review por SPA) com mecanismos concretos, mas grande parte já coberta pelas fases 31/34/37 do plano. |
| 3 | [gohyperdev/hdcd-telegram](https://github.com/gohyperdev/hdcd-telegram) | garimpar | Canal Telegram para agentes como servidor MCP com modo router que multiplexa várias sessões por tópicos de fórum via IPC de arquivos — mecanismo concreto e reaproveitável que o plano só cobre parcialmente (15.8 é aprovação, não canal multi-sessão). |
| 4 | [grainulation/grainulator](https://github.com/grainulation/grainulator) | garimpar | Runtime Rust de verificação de claims/verdicts com hashes de entrada e portão de oráculo é pequeno mas concreto; o grosso é TypeScript/Markdown de plugin para Claude Code, longe do núcleo Rust do zylos |
| 5 | [greensheep01201/claw-empire](https://github.com/greensheep01201/claw-empire) | garimpar | Código TypeScript real e bem estruturado de coordenação de múltiplos agentes sobre CLIs (claude/codex/gemini), mas arquitetura incompatível com o Rust do zylos; vale só como referência de mecanismos, não de código. |
| 6 | [gtapps/claude-code-hermit](https://github.com/gtapps/claude-code-hermit) | garimpar | Coleção real de plugins/skills para Claude Code em TS/Bun, com mecanismos concretos (conector de canal via MCP stdio sobre socket Unix, gates de segurança com corpus de fixtures, hooks de guarda de git, runtime.json com escrita atômica) que servem de referência ao harness F37, mas não é Rust nem traz mecanismo ausente do plano. |
| 7 | [genieincodebottle/aiml-companion](https://github.com/genieincodebottle/aiml-companion) | descartar | É um compêndio educacional de projetos Python/Streamlit (LangGraph pipelines com provedor Gemini); nada é Rust nem componente de infraestrutura de agentes reutilizável pelo zylos. |
| 8 | [get-convex/convex-backend-skill](https://github.com/get-convex/convex-backend-skill) | descartar | Plugin Claude Code em JavaScript para backend Convex: hooks de lint/typecheck e skills específicos de Convex, sem mecanismo genérico reaproveitável pelo zylos (Rust) e coberto pelo plano. |
| 9 | [get-convex/real-time-backend](https://github.com/get-convex/real-time-backend) | descartar | Não há código real: só 3 arquivos de documentação/plugin sem bytes de código e sem licença. |
| 10 | [getbindu/awesome-claude-code-and-skills](https://github.com/getbindu/awesome-claude-code-and-skills) | descartar | Não há código algum: apenas um readme, LICENSE, .gitignore e um workflow de GitHub Actions; é uma lista/curadoria de links, sem mecanismo executável. |
| 11 | [getclawe/clawe](https://github.com/getclawe/clawe) | descartar | TypeScript/Next.js/Convex, sem Rust; é SaaS multi-tenant de kanban e notificações por Telegram, nada mecanicamente reaproveitável ao plano. |
| 12 | [getlark/skills](https://github.com/getlark/skills) | descartar | Repositório é apenas um plugin de skills/docs para Claude Code (13 dos 14 arquivos são Markdown) com um único script bash de hook acoplado a um CLI proprietário; nada reaproveitável para o zylos. |
| 13 | [getty/briefing](https://github.com/getty/briefing) | descartar | Não há código real: só Markdown, JSON de configuração de plugin Claude e hooks, sem bytes de código em nenhuma linguagem. |
| 14 | [getumbrel/umbrel-apps](https://github.com/getumbrel/umbrel-apps) | descartar | É um catálogo de pacotes de apps (docker-compose.yml + umbrel-app.yml) para o umbrelOS, sem código de orquestração de agentes; o único código real é um linter de manifestos em JavaScript. |
| 15 | [getwiq/wiq-claude-plugin](https://github.com/getwiq/wiq-claude-plugin) | descartar | Não há código real: o repositório é só JSON de manifesto/plugins, arquivos .mcp e SKILL.md em Markdown, sem nenhuma linguagem de código nem trechos de código disponíveis para verificar símbolos |
| 16 | [gg-mo/repo-hygiene](https://github.com/gg-mo/repo-hygiene) | descartar | Coleção de skills em Markdown + plugins que injetam prompts por CLI de agente (OpenCode), com um único arquivo JS real; sem mecanismo reaproveitável para o zylos em Rust. |
| 17 | [ggml-org/llama.vim](https://github.com/ggml-org/llama.vim) | descartar | O trecho real do código contém apenas scripts de release em bash (checagem de tag, changelog e bump de versão); nada de agente, FIM, ou mecânica reutilizável para o zylos, e o código central (autoload/llama.vim) não foi incluído no trecho. |
| 18 | [giggsoinc/andie](https://github.com/giggsoinc/andie) | descartar | Não há código funcional: é apenas um empacotador de prompts em Markdown (build.sh concatena arquivos de texto; install.js copia skill) sem qualquer mecanismo de agente reaproveitável. |
| 19 | [giggsoinc/raven-guard](https://github.com/giggsoinc/raven-guard) | descartar | Coleção de scripts de instalação em shell e arquivos Markdown de definição de agentes/skills para o Claude Code, sem código Rust nem mecanismo executável reaproveitável; o que existe é prompt-pack e gerador de configuração JSON. |
| 20 | [giovanisp/everything-claude-code](https://github.com/giovanisp/everything-claude-code) | descartar | Massa de skills/configs/docs para Claude Code e afins, sem mecanismo Rust reaproveitável que o plano não cubra; só ecc2 (TUI Rust de orquestração) tem código real e nada além do que F31/F37/F13/F14 já cobrem. |
| 21 | [giskard-ai/giskard-skills](https://github.com/giskard-ai/giskard-skills) | descartar | Repositório de skills/integrações em Python para o ecossistema Giskard/Collibra (avaliação e governança de LLMs), sem código Rust nem mecanismos de agente/orquestração reaproveitáveis pelo zylos. |
| 22 | [gitcloned/senior-developer](https://github.com/gitcloned/senior-developer) | descartar | Repositório minúsculo (18 arquivos, ~4 KB) que é só um plugin de skill em Markdown para o Claude Code com um runner de evals em shell; não há código Rust nem mecanismo reaproveitável além de um script de avaliação. |
| 23 | [githits-com/githits-cli](https://github.com/githits-com/githits-cli) | descartar | CLI/MCP em TypeScript para consultar documentação, código-fonte e vulnerabilidades de pacotes em registries (npm etc.) — ferramenta de pesquisa de dependências, sem mecanismo de agentes orquestração reaproveitável ao zylos em Rust. |
| 24 | [gitkb/gitkb-claude-plugin](https://github.com/gitkb/gitkb-claude-plugin) | descartar | É apenas um plugin de hooks em bash que injeta texto de bootstrap sobre o CLI externo `git-kb` em sessões do Claude Code; sem mecanismo novo ou reaproveitável para o zylos. |
| 25 | [gitkraken/claude-plugin](https://github.com/gitkraken/claude-plugin) | descartar | Não há código: 5 arquivos, zero bytes de código, apenas plugin.json, mcp.json, LICENSE, NOTICE e README (config de plugin do GitKraken para o Claude Code). |
| 26 | [gitroomhq/postiz-agent](https://github.com/gitroomhq/postiz-agent) | descartar | CLI/servidor de auth em TypeScript para agendar posts em redes sociais via API do Postiz — domínio de agenciamento de social media, sem mecanismo de agente reutilizável para o zylos |
| 27 | [gitroomhq/postiz-app](https://github.com/gitroomhq/postiz-app) | descartar | Postiz é um agendador de posts para redes sociais em TypeScript/NestJS, não um agente de IA nem orquestrador; nada do mecanismo do zylos é coberto pelo código apresentado. |
| 28 | [giuseppe-trisciuoglio/developer-kit](https://github.com/giuseppe-trisciuoglio/developer-kit) | descartar | Repositório de plugins/marketing para Claude Code (skills e agents em Markdown) com um validador Python; não há código Rust nem mecanismos de agente reutilizáveis pelo zylos. |
| 29 | [gizele1/harness-init](https://github.com/gizele1/harness-init) | descartar | Projeto só de documentação/templates para plugin Claude (31 arquivos, sem código de agente além de dois scripts bash de checagem de consistência de docs); nada de mecanismo executável reaproveitável para o zylos. |
| 30 | [global-slice/claude-plugin](https://github.com/global-slice/claude-plugin) | descartar | Repositório de empacotamento (scripts shell de zip + manifests JSON + skills em Markdown) sem nenhum código executável de agentes; nada reaproveitável ao zylos. |
| 31 | [golpo-ai/golpo-claude-skill](https://github.com/golpo-ai/golpo-claude-skill) | descartar | Cliente CLI em Python para a API de geração de vídeo do Golpo, empacotado como skill do Claude; é integração de SaaS externo de vídeo, sem mecanismo de agente/orquestração reutilizável e sem relação com o escopo Rust do zylos. |
| 32 | [gomboc-ai/gomboc-community-skills](https://github.com/gomboc-ai/gomboc-community-skills) | descartar | Repositório de skills/plugins de remediação IaC para uma API SaaS comercial (Gomboc), quase todo material é regra .orl + fixtures de teste; o único código real é um wrapper de GraphQL que só consulta o serviço externo |
| 33 | [google/tunix](https://github.com/google/tunix) | descartar | Biblioteca Python/JAX de treino RL distribuído (GRPO/PPO/SFT) em TPU/GPU; sem relação com gateway de modelos, agentes, MCP, ACP ou cockpit Rust do zylos. |
| 34 | [googlechrome/modern-web-guidance](https://github.com/googlechrome/modern-web-guidance) | descartar | Repositório 100% documental (skills/guias em Markdown para desenvolvedores web), zero bytes de código, nada de Rust ou mecanismo executável. |
| 35 | [googlecloudplatform/agent-starter-pack](https://github.com/googlecloudplatform/agent-starter-pack) | descartar | O repositório é só documentação e metadados de projeto (site VitePress + pyproject.toml), sem nenhum código real para aproveitar. |
| 36 | [googleworkspace/cli](https://github.com/googleworkspace/cli) | descartar | CLI Rust competente para Google Workspace com CLI gerada de Discovery Documents, OAuth e skills, mas é um cliente de API específico do Google, sem mecanismo de agente/orquestração reaproveitável que o plano não cubra. |
| 37 | [gooseworks-ai/gooseworks](https://github.com/gooseworks-ai/gooseworks) | descartar | CLI/kit em TypeScript de um serviço SaaS fechado de criação de vídeos/anúncios, sem relação com agentes em Rust do zylos |
| 38 | [gopigment/ai-plugins](https://github.com/gopigment/ai-plugins) | descartar | Não há código algum: é um pacote de skills em Markdown para a plataforma Pigment (planejamento empresarial), sem relação com agentes Rust/orquestração do zylos. |
| 39 | [gortexhq/claude-plugin](https://github.com/gortexhq/claude-plugin) | descartar | É só um wrapper de plugin do marketplace Claude Code: 1 script shell de 646 bytes e 30+ arquivos SKILL.md/agentes em Markdown que delegam tudo a um binário externo (`gortex`) não incluído; quase nenhum código real a analisar. |
| 40 | [goshippo/ai](https://github.com/goshippo/ai) | descartar | Repositório de conteúdo e distribuição de skills/plugins/MCP do serviço de envios Shippo (TypeScript/JS/markdown), sem mecanismo de agente ou orquestração reaproveitável para o zylos. |
| 41 | [goshippo/shippo-claude-plugin](https://github.com/goshippo/shippo-claude-plugin) | descartar | Não há nenhum código: é só um pacote de skills em Markdown (docs/prompts) para o plugin Claude da Shippo, sem mecanismo reaproveitável. |
| 42 | [gpsandhu23/daily_productivity_plugin](https://github.com/gpsandhu23/daily_productivity_plugin) | descartar | Repositório sem nenhum código real: 12 arquivos, todos Markdown/config (prompts e skills para o Claude), zero bytes de código e sem licença. |
| 43 | [greenflash-ai/agent-skills](https://github.com/greenflash-ai/agent-skills) | descartar | Não há código real: é só um pacote de skills em Markdown para o plugin do Claude do Greenflash, sem licença e sem nenhum byte de código. |
| 44 | [greensock/gsap-skills](https://github.com/greensock/gsap-skills) | descartar | Não há nenhum código: é só um pacote de skills/documentação (SKILL.md) para animação GSAP em front-end web, sem relação com agentes/orquestração Rust. |
| 45 | [gritive/grits-agent](https://github.com/gritive/grits-agent) | descartar | Sem nenhum código: só arquivos Markdown de skills e JSON de marketplace de plugins, nada aproveitável para o zylos. |
| 46 | [growthbook/skills](https://github.com/growthbook/skills) | descartar | É essencialmente documentação em Markdown de skills para a API do GrowthBook; o único código real é um script de ~1 KB que copia um arquivo entre pastas, sem mecanismo aproveitável ao zylos. |
| 47 | [growthxai/output](https://github.com/growthxai/output) | descartar | Plataforma TS/Node de workflows sobre Temporal com CLI/API/S3 — mecanismos equivalentes já cobertos pelas fases do plano e base tecnológica incompatível (não Rust). |
| 48 | [gunjangrunge/tylor](https://github.com/gunjangrunge/tylor) | descartar | Plugin Python/JS que orquestra clientes Claude (MCP stdio, hooks, threads, storage AWS) — fora do nicho Rust do zylos e sem mecanismo que o plano não cubra. |
| 49 | [guohaonan-shy/excalidrawer](https://github.com/guohaonan-shy/excalidrawer) | descartar | Biblioteca JavaScript/Node de geração programática de diagramas Excalidraw (SVG/PNG) com CLI e servidor MCP; código real e testado, mas domínio (desenho de diagramas) não serve à orquestração de agentes do zylos. |
| 50 | [grok-bot-app/grok-bot](https://github.com/grok-bot-app/grok-bot) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### getsentry/skills — garimpar

- Código: 170 arquivos, 95 KB; linguagens: py 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O scan_skill.py (padrões de injeção de prompt e permissões excessivas) serve como inspiração concreta para os itens 32.9 (integridade de plugins/skills/MCP) e 35.4 (assinatura/quarentena de skills); o resolvedor de SECURITY_MODEL.md por escopo é útil para o 37.2 (instruções de projeto hierárquicas); os scripts de monitor de PR alimentam o 37.1 (zylos cuida dos próprios PRs). O restante (SKILL.md de escrita, apresentação, Django) não serve.
- Já no plano: Parcialmente: 37.1 (fila de PRs), 37.2 (instruções de projeto), 37.12 (skills), 32.9 e 35.4 (integridade/assinatura de skills) já cobrem as ideias; o mecanismo de scanner estático de skills e a cadeia de política por escopo não estão detalhados no índice.

✓ Scanner estático de skills de agente que detecta injeção de prompt, ofuscação, código perigoso, segredos e permissões excessivas, emitindo achados estruturados em JSON — `skills/skill-scanner/scripts/scan_skill.py` · `PROMPT_INJECTION_PATTERNS`
✓ Resolve a cadeia de políticas SECURITY_MODEL.md por diretório (raiz até folha) a partir do git ou da árvore de trabalho, com detecção de caracteres ocultos/bidi e verificação de referências obsoletas — `skills/security-model/scripts/resolve_security_model.py` · `hidden_report`
✓ Testes de sistema do resolvedor de política cobrindo symlink escape, ref pinada no commit base e política só de espaços em branco — `skills/security-model/scripts/selftest_resolve_security_model.py` · `test_symlink_escape_ignored`
✓ Extrato de falhas de CI de PR que classifica checagens pendentes como portão humano versus acionáveis, com trecho de log ao redor do primeiro ponto de falha — `skills/iterate-pr/scripts/fetch_pr_checks.py` · `extract_failure_snippet`
✓ Classificação de comentários de revisão de PR em alta/média/baixa pela escala LOGAF, distinguindo bots de revisão acionáveis de bots informativos a pular — `skills/iterate-pr/scripts/fetch_pr_feedback.py` · `detect_logaf`
✓ Monitor de checagens de PR que faz polling até estado terminal e relata estados distintos como ALL_CHECKS_PASSED e CHECKS_BLOCKED_BY_REVIEW_GATE — `skills/iterate-pr/scripts/monitor_pr_checks.py` · `is_human_gate_check`
✓ Resposta a múltiplos threads de revisão numa única mutação GraphQL em lote, com detecção de falha por alias — `skills/iterate-pr/scripts/reply_to_thread.py` · `reply_to_threads`
✓ Script de listagem de pedidos de revisão pendentes por equipe, filtrando PRs mesclados/fechados via gh api — `skills/gh-review-requests/scripts/fetch_review_requests.py` · `main`

### gigsmart/haiku-method — garimpar

- Código: 3463 arquivos, 39 KB; linguagens: ts 431 arq., tsx 198 arq., mjs 31 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviriam três mecanismos: o despacho de prompts com backing em arquivo (contexto enxuto no turno, similar ao 37.6/35.8 mas com ângulo diferente), o agendamento de units por ondas de DAG para coordenar subagentes (31.4/37.15), e a sessão de gate-review por URL/SPA com decisão bloqueante (35.3/27.15). O restante é metodologia em Markdown específica de Claude Code, sem valor direto.
- Já no plano: parcialmente: 31.3/31.4 (coordenador), 34.3, 35.3, 37.13/37.15 cobrem coordenação e pedidos ao humano; despacho de prompts em arquivo e DAG de ondas não têm item direto (candidatos a F39)

✓ Motor de workflow com tick loop, handlers por estado e ações do orquestrador reexportadas para uso via ferramentas MCP — `packages/haiku/src/orchestrator.ts` · `dispatchOrchestratorAction`
✓ Despacho de prompts com backing em arquivo: escreve o corpo da instrução em tmpfile e carimba prompt_file na ação, evitando inflar o contexto do agente — `packages/haiku/src/orchestrator.ts` · `writeActionPromptFile`
✓ DAG de units com ordenação topológica, cálculo de ondas e unidades prontas para execução paralela — `packages/haiku/src/index.ts` · `computeWaves`
✓ Servidor MCP (stdio) com filtragem de ferramentas por capacidades do harness e teto de ferramentas para hosts limitados — `packages/haiku/src/server.ts` · `getCapabilities`
✓ Callbacks de gate-review em duas etapas: prepara sessão de revisão com URL para o agente postar e aguarda decisão do usuário com timeout — `packages/haiku/src/orchestrator.ts` · `setGateReviewHandlers`
✓ Validadores de qualidade do estágio (cobertura de inputs, liveness de outputs, gates de qualidade) executados antes de avançar fase — `packages/haiku/src/orchestrator.ts` · `runQualityGates`
✓ Derivação pura de estado de estágio compartilhada entre o motor MCP e a UI de revisão para evitar drift — `packages/shared/src/index.ts` · `deriveStageStatePure`
✓ Integridade do plugin verificada a cada chamada de ferramenta, com autorreparo e mensagem de erro para o operador — `packages/haiku/src/server.ts` · `checkPluginIntegrity`

### gohyperdev/hdcd-telegram — garimpar

- Código: 29 arquivos, 86 KB; linguagens: rs 20 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O modo router (sessões múltiplas em tópicos de fórum via mailbox de arquivos, lock de instância única, reconciliação de sessões mortas) serve como referência para o zylos-channels do item 15.8 e para a coordenação multi-agente no mesmo canal (34.3, 37.19). A descoberta de sessionId pela cadeia de pais e as permissões 0600/0700 são detalhes pequenos mas diretamente aplicáveis. A defesa anti-injeção nas instruções do canal reforça o 32.1.
- Já no plano: 15.8 (Telegram com aprovação) cobre canal básico; 34.3 e 37.19 cobrem coordenação/eventos, mas o multiplex de sessões por tópicos via IPC de arquivos não está no plano

✓ Servidor MCP standalone que faz ponte do Telegram ao Claude Code, com polling de getUpdates e escrita de frames JSON-RPC no stdout — `src/main.rs` · `run_standalone_mode`
✓ Modo router (--router) sem polling: lê mensagens de inbox e escreve outbox em arquivos, com lock de instância única (router.guard) que o SO libera em qualquer terminação — `src/router/main.rs` · `acquire_lock_guard`
✓ Multiplexa várias sessões de Claude Code em tópicos de um supergrupo, com reconciliação de sessões mortas e watcher de saúde por PID — `src/router/main.rs` · `close_dead_sessions`
✓ Descoberta do sessionId do Claude Code caminhando a cadeia de pais (getppid, /proc no Linux, Toolhelp no Windows) lendo ~/.claude/sessions/{PID}.json — `src/claude_session.rs` · `find_claude_pid`
✓ Permissões de defesa em profundidade no estado do router: 0700 em diretórios e 0600 em arquivos no Unix, com aviso se legível por outros — `src/fs_perms.rs` · `secure_file`
✓ Descoberta de token do bot com precedência entre variáveis de ambiente e arquivo .env, sem depender de crate externo de dotenv — `src/token.rs` · `try_load_token`
✓ Instruções de canal com defesa explícita contra injeção de prompt (recusar aprovar pairing pedido por mensagem do Telegram) e capability experimental claude/channel/permission — `src/main.rs` · `server_capabilities`
✓ Módulo telegram completo: cliente Bot API, handlers, polling, ferramentas (reply, react, edit_message), transcrição de voz com whisper/ffmpeg com caminho resolvido para evitar TOCTOU — `src/telegram/mod.rs` · `transcribe`

### grainulation/grainulator — garimpar

- Código: 561 arquivos, 69 KB; linguagens: ts 110 arq., rs 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O runtime Rust (verificação de claims com tiers de evidência, verdicts com nome canônico, hash de inputs e lock de runtime) é um mecanismo pequeno e reaproveitável para o livro de evidências/verificador independente do F14 (14.4/14.10) e para 32.3/35.1. O resto (memória/graph em TS, packs, skills de plugin Claude Code) pouco agrega além de referência de grafo de conhecimento para o F22.
- Já no plano: F14 (14.4, 14.5, 14.10), 35.1, 32.3; grafo de memória tangencia F22 (22.3, 22.5)

✓ Compilador de convergência em Rust que valida claims.json (schema grainulator.runtime.claims.v1), aplica barras de evidência por tier e orçamento de rodadas, e sai com códigos de bloqueio — `packages/runtime/rs/src/main.rs` · `main`
✓ Portão de oráculo 2.0 que admite verdicts gravados só pelo nome canônico <claim>.<verifier>.json, sem last-writer-wins — `packages/runtime/rs/src/main.rs` · `verdicts`
✓ Hash recursivo e determinístico de entradas (arquivos e diretórios) para detectar mudança de inputs declarados — `packages/runtime/rs/src/main.rs` · `hash_path`
✓ Hash de conteúdo de claim via SHA-256 sobre tipo\|tópico\|conteúdo para dedupe — `packages/runtime/rs/src/main.rs` · `content_hash`
✓ Lock de escritor para a árvore .grainulator/runtime, com migração revisada como bloqueio — `packages/runtime/rs/src/runtime_lock.rs` · `acquire`
✓ Biblioteca de memória em TypeScript com store, busca textual, packs e grafo de conhecimento entre sprints — `typescript/packages/memory/lib/graph.ts` · `Graph`
✓ Busca híbrida simples que combina score textual com boost de grafo por arestas — `typescript/packages/memory/lib/graph.ts` · `search`
✓ Utilidades compartilhadas do ecossistema com helpers de argv, JSON e helpers JSON-RPC para MCP — `typescript/packages/shared/lib/cli.ts` · `parseFlags`

### greensheep01201/claw-empire — garimpar

- Código: 663 arquivos, 89 KB; linguagens: ts 250 arq., tsx 84 arq., mjs 33 arq., ps1 3 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de design para itens do plano que já existem: coordenação de agentes em projeto (F31), revisão de plano com rodadas e conselhos (35.5, 32.3), worktrees por conversa (37.13/37.15) e watchdog de execuções órfãs (34.10). Os mecanismos de guardrail de rodadas de revisão e o watchdog de tarefas órfãs são os detalhes mais aproveitáveis como inspiração de especificação; o código em si (TypeScript/React sobre CLIs) não é reaproveitável no Rust.
- Já no plano: F31 (31.1–31.9), 37.13, 37.15, 35.5, 34.10, 32.3

✓ Cada agente guarda cli_provider de um conjunto de CLIs (claude, codex, gemini, opencode, kimi, copilot, antigravity) com modelo, nível de raciocínio e sub-modelo para subagentes — `src/types/index.ts` · `CliProvider`
✓ Execução de tarefa gerencia worktree git por tarefa com criação, merge, rollback e limpeza — `server/modules/routes/core.ts` · `createWorktree`
✓ Reuniões de planejamento/aprovação com presença por assento, fases kickoff/review e decisão de revisão — `src/types/index.ts` · `MeetingPresence`
✓ Guardrails de revisão configuráveis: limite de rodadas, sinais de revisão por departamento/rodada, cap de itens de memorando — `server/db/runtime.ts` · `REVIEW_MAX_ROUNDS`
✓ Watchdog varre tarefas in_progress órfãs com janela de carência e intervalo de varredura — `server/db/runtime.ts` · `IN_PROGRESS_ORPHAN_SWEEP_MS`
✓ Cliente HTTP com chave de idempotência, retry com backoff exponencial e rebootstrap de sessão em 401 — `src/api/core.ts` · `postWithIdempotency`
✓ Delegação de subtarefas com despacho em lote e varredura periódica de estado — `server/db/runtime.ts` · `SUBTASK_DELEGATION_SWEEP_MS`
✓ Recebedores de mensagens para Telegram e Discord com roteamento sessão→agente e criptografia de token — `server/messenger/telegram-receiver.ts` · `getTelegramReceiverStatus`

### gtapps/claude-code-hermit — garimpar

- Código: 1831 arquivos, 127 KB; linguagens: ts 351 arq., sh 272 arq., php 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de padrões para F37 (37.2 instruções em arquivo AGENTS.md/CLAUDE.md, 37.3 ganchos de laço, 37.12 skills, 37.13 subagentes declarados) e para a estrutura de evals por corpus do F22/F34. O conector de canal (MCP stdio + socket + reply tool) ilumina o 15.8/37.19 de aprovação e mensagens pelo chat. Nada copiável diretamente: é TypeScript/Bun acoplado ao Claude Code.
- Já no plano: F37 (37.2, 37.3, 37.12, 37.13), 15.8, 34.2

✓ Servidor MCP stdio que transforma mensagens de um canal externo em eventos do agente e expõe uma ferramenta `reply`, com long poll em socket Unix (`GET /events?after=` e `POST /replies`) — `plugins/hermitd-connector/server.ts` · `REPLY_TOOL`
✓ Gate de segurança para chamadas curl/MCP com corpus de fixtures de teste (allow/passthrough/error por caso, incluindo homoglyph de domínio) — `plugins/hermitd-homeassistant/hooks/curl-host-gate.ts` · `curl-host-gate`
✓ Estado de ciclo de vida do daemon residente em runtime.json com escrita atômica por processo e leitura tri-estado (ok/missing/invalid) — `plugins/hermitd/scripts/lib/runtime.ts` · `readRuntimeState`
✓ Guardas de git para o agente: bloqueio de push e verificação de limite de worktree, com testes — `plugins/hermitd-dev/scripts/git-push-guard.ts` · `git-push-guard`
✓ Contrato CLI de linha de veredito (stdout síncrono, tokens snake_case, JSON de erro) compartilhado pelos scripts do plugin — `plugins/hermitd/scripts/lib/cli.ts` · `emitJson`
✓ Geradores de casos de avaliação (case.yaml + scaffold.sh) com relógio congelado, usados para evitar drift entre evals e prompts reais — `plugins/hermitd/evals/_generators/lib.ts` · `withInstall`
✓ Subagentes e skills declarados como agentes em Markdown com frontmatter, avaliados por corpus (fitness, homeassistant, feed) — `plugins/hermitd-fitness/agents/strava-data-cruncher.md` · `strava-data-cruncher`

### genieincodebottle/aiml-companion — descartar

- Código: 3688 arquivos, 68 KB; linguagens: py 1442 arq., jsx 91 arq., sh 45 arq., js 32 arq., mjs 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ UI Streamlit de pipeline de pesquisa com 8 agentes que monta grafo LangGraph e faz stream dos nós — `projects/agentic-ai/ai-agents-project/app.py` · `build_graph`
✓ Entrada CLI que roda o grafo offline com substituto determinístico (motor de regras, não modelo) — `projects/agentic-ai/ai-agents-project/run.py` · `_run_graph`
✓ Pipeline de moderação de conteúdo com 6 agentes, camada de palavras-chave e gatilho HITL para contas verificadas — `projects/agentic-ai/content-moderation-project/run.py` · `create_moderation_workflow`
✓ CLI de exploração com política escrita por LLM e comparação de braços fixed vs dream — `projects/agentic-ai/dream-rsi-explorer/run.py` · `run_arm`
✓ Agente de due diligence com gerenciador de guardrails e rastreamento de custo/tokens — `projects/agentic-ai/due-diligence-agent/app.py` · `GuardrailManager`
✓ Checagem de chave de API consciente de placeholders antes de rodar o pipeline — `projects/agentic-ai/due-diligence-agent/main.py` · `_has_real_key`
✗ Grande parte do repositório é material de curso: notebooks Kaggle e células de treinamento (LoRA, DPO, SFT, RL) — `courses/llm-training/kaggle/cells_qlora.py` · `cells_qlora`

### get-convex/convex-backend-skill — descartar

- Código: 33 arquivos, 76 KB; linguagens: mjs 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas skills/design/LICENSE.txt interno))
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PreToolUse que projeta o conteúdo de Write/Edit e nega gravação em convex/*.ts com 15 regras de anti-padrões via permissionDecision deny — `hooks/convex-lint.mjs` · `deny`
✓ Stop hook que verifica o backend ao fim do turno rodando convex codegen, tsc --noEmit e convex dev --once (com consentimento), com orçamento de 90s — `hooks/convex-typecheck.mjs` · `main`
✓ main exportado com dependências injetáveis (exec/fs/clock) para testes falsificarem a fronteira do processo — `hooks/convex-typecheck.mjs` · `realExec`
✓ Resolve o binário convex do projeto direto em node_modules/convex/bin/main.js em vez de npx/.bin para funcionar no Windows sem shell — `lib/convex-cli.mjs` · `convexCommand`
✓ MCP server que apenas repassa stdin/stdout ao comando convex mcp start do pacote instalado no projeto — `mcp/convex-mcp.mjs` · `convexCommand`
✓ Monitor que roda convex insights a cada 10 minutos e imprime só linhas novas (conflitos OCC, limites de leitura) contra um baseline em memória — `monitors/convex-occ-insights.mjs` · `poll`
✓ Monitor que faz streaming de convex logs filtrando linhas de erro por regex e reconecta a cada 30s — `monitors/convex-runtime-errors.mjs` · `streamLogs`
✓ Exports de convex/server derivados ao vivo do .d.ts do projeto com fallback snapshot convex@1.42.1 para evitar falso positivo na regra 6 — `hooks/convex-lint.mjs` · `collectServerExports`

### get-convex/real-time-backend — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Documento de skill em Markdown, sem implementação — `SKILL.md` · `skill`
✗ A árvore contém apenas três arquivos de documentação e manifesto, sem nenhum arquivo de código — `README.md` · `real-time-backend`
✗ Arquivo de manifesto de plugin do Claude, sem código executável — `.claude-plugin/plugin.json` · `plugin`
✗ Nenhuma linguagem de programação detectada (bytes de código: nenhuma) — `README.md` · `real-time-backend`
✗ Sem arquivo de licença — `README.md` · `real-time-backend`

### getbindu/awesome-claude-code-and-skills — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 4 arquivos, sem nenhum byte de código em linguagem de programação — `readme.md` · `awesome-claude-code-and-skills`
✓ O único arquivo não-documental é um workflow de GitHub Actions para controlar PRs — `.github/workflows/pr-star-gate.yml` · `pr-star-gate`
✗ Sem trechos de código central: a seção de trechos informa 'nenhum arquivo de código encontrado' — `readme.md` · `readme`
✗ Conteúdo é um índice de skills e recursos do Claude Code em formato lista, não um mecanismo reutilizável — `readme.md` · `LICENSE`

### getclawe/clawe — descartar

- Código: 461 arquivos, 29 KB; linguagens: tsx 116 arq., ts 115 arq., js 9 arq., mjs 6 arq., sh 5 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada direto: é um produto SaaS em TypeScript sobre Convex com provisionamento multi-tenant e UI web; o zylos já cobre gateway, daemon, multi-tenant (F16) e coordenação de agentes (F31/37.13/37.15) em Rust com arquitetura própria.
- Já no plano: não

✓ CLI de coordenação multi-agente com tarefas, subtarefas, entregáveis e notificações sobre backend Convex — `packages/cli/src/index.ts` · `taskPlan`
✓ Watcher em Node que faz polling de notificações não entregues e rotinas vencidas por tenant — `apps/watcher/src/index.ts` · `checkRoutinesForTenant`
✓ Janela de tolerância de 1 hora para disparo de rotinas agendadas — `apps/watcher/src/index.ts` · `getDueRoutines`
✓ Derivação de status online/offline por heartbeat com limiar de 20 minutos — `packages/shared/src/agents/index.ts` · `deriveStatus`
✓ Cliente de gateway com frames tipados (request/response/event) e eventos SSE para chat — `packages/shared/src/squadhub/index.ts` · `GatewayClient`
✓ Interfaces de plugin de provisionamento e ciclo de vida de squadhub — `packages/plugins/src/interfaces/index.ts` · `SquadhubProvisioner`
✓ Front-end Next.js com app router para chat, kanban e configurações — `apps/web/src/app/(dashboard)/layout.tsx` · `dashboard`
✓ Muito do repositório são templates de prompts e skills em Markdown, não código — `docker/squadhub/templates/workspaces/clawe/HEARTBEAT.md` · `HEARTBEAT`

### getlark/skills — descartar

- Código: 14 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — a ideia de hook pós-commit que invoca validações já está coberta pelos ganchos do laço do agente (37.3) e pela investigação de CI (34.5); o mecanismo é shell script específico do ecossistema Claude/getlark.
- Já no plano: 37.3 (ganchos do laço do agente), 34.5 (investigador de CI), 37.12 (skills)

✓ O único código real do repositório é um hook bash PostToolUse que roda workflows do CLI `getlark` após `git commit`/`git push`, com no-op silencioso quando o CLI não está no PATH — `hooks/scripts/validate-branch.sh` · `tool_name`
✓ O hook lê configuração de frontmatter YAML de `.claude/getlark.local.md` (campos `enabled`, `workflow_group_id`, `poll_timeout_seconds`) — `hooks/scripts/validate-branch.sh` · `get_field`
✓ Polling de workflows com timeout configurável e saída de erro bloqueante (exit 2) quando o workflow falha — `hooks/scripts/validate-branch.sh` · `poll_timeout`
✓ Seleção de workflows por IDs, por grupo ou todos, via subcomando `getlark workflows invoke --wait` — `hooks/scripts/validate-branch.sh` · `workflow_group_id`
✗ Resto do repositório é só documentação de skills em Markdown (create-workflow, manage, setup, validate-branch etc.) e JSON de marketplace, sem lógica executável — `skills/create-workflow/SKILL.md` · `não aplicável (arquivo sem código no trecho)`
✗ Não há arquivo de licença no repositório — `README.md` · `não aplicável (arquivo sem código no trecho)`

### getty/briefing — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: 		       The Artistic License 2.0  (modelo: Artistic License 2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição de agentes do Claude Code como arquivos de prompt, não implementação — `.claude/agents/briefing-worker.md` · `briefing-worker`
✓ Skill em Markdown puro (documentação de instrução, sem código) — `.claude/skills/briefing-core/SKILL.md` · `briefing-core`
✓ Hooks declarados em JSON apontando para comandos externos, sem lógica própria no repo — `hooks/hooks.json` · `hooks`
✗ Árvore só contém .md, .json e .gitignore; resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `nenhum símbolo de código existe no repositório`
✗ Plugin empacotado para o marketplace do Claude Code, não biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin`
✗ Regras de comportamento em Markdown, não mecanismo executável — `.claude/rules/briefing-rules.md` · `briefing-rules`

### getumbrel/umbrel-apps — descartar

- Código: 1956 arquivos, 73 KB; linguagens: sh 109 arq., js 5 arq., py 4 arq., mjs 1 arq., rb 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código substantivo é um linter em JavaScript que valida manifestos YAML de apps (campos obrigatórios, kebab-case do id, categorias e permissões válidas) — `.tools/lint-apps.mjs` · `AppLinter`
✓ O linter valida os campos obrigatórios do manifesto umbrel-app.yml (manifestVersion, id, category, port, submission etc.) — `.tools/lint-apps.mjs` · `REQUIRED_MANIFEST_FIELDS`
✓ O linter percorre os diretórios de apps e valida cada manifesto e compose (lintApp chama lintManifest, lintCompose, lintExports, lintHooks) — `.tools/lint-apps.mjs` · `lintApp`
✓ Há controle de conflito de portas reservadas entre apps via índice de portas — `.tools/lint-apps.mjs` · `buildPortIndex`
✓ Descoberta dos diretórios de apps pelo linter, com separação entre apps ativos e desabilitados — `.tools/lint-apps.mjs` · `discoverAppDirs`
✗ O repositório é um catálogo de ~1956 arquivos de empacotamento de apps, onde cada app é definido apenas por umbrel-app.yml e docker-compose.yml (ex.: agent-zero, anything-llm), sem implementação própria — `agent-zero/docker-compose.yml` · `umbrel-app.yml`

### getwiq/wiq-claude-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore lista 13 arquivos e nenhum trecho de código foi extraído, com a seção de trechos indicando explicitamente que não há código para examinar — `README.md` · `(nenhum trecho disponível)`
✗ O repositório não possui nenhum código-fonte em nenhuma linguagem de programação, apenas arquivos de configuração JSON, Markdown e .gitignore — `.gitignore` · `(nenhum trecho disponível)`
✗ Não há nenhum arquivo Rust, TypeScript, Python ou de qualquer outra linguagem de programação na árvore de arquivos — `CHANGELOG.md` · `(nenhum trecho disponível)`
✗ O repositório é um plugin/coleção de skills em Markdown, sem lógica implementada que possa ser reaproveitada — `wiq/.claude-plugin/plugin.json` · `(nenhum trecho disponível)`
✗ Não há licença de software definida no repositório — `README.md` · `(nenhum trecho disponível)`

### gg-mo/repo-hygiene — descartar

- Código: 27 arquivos, 3 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin exporta RepoHygienePlugin que recebe client/directory e retorna ganchos de configuração e transformação de mensagens — `.opencode/plugins/repo-hygiene.js` · `RepoHygienePlugin`
✓ O plugin injeta o conteúdo de skills/using-repo-hygiene/SKILL.md na primeira mensagem do usuário, com cache em _bootstrapCache — `.opencode/plugins/repo-hygiene.js` · `getBootstrapContent`
✓ Extrai e descarta frontmatter do Markdown do skill antes de injetar — `.opencode/plugins/repo-hygiene.js` · `extractAndStripFrontmatter`
✓ Registra o diretório de skills na config do OpenCode (config.skills.paths) em vez de symlinks — `.opencode/plugins/repo-hygiene.js` · `config`
✓ Usa o gancho experimental.chat.messages.transform para fazer prefixo no texto da primeira mensagem do usuário — `.opencode/plugins/repo-hygiene.js` · `experimental.chat.messages.transform`
✓ Mapeia ferramentas de Claude (TodoWrite, Skill, Read/Write/Edit/Bash) para equivalentes do OpenCode por substituição textual no prompt — `.opencode/plugins/repo-hygiene.js` · `toolMapping`
✓ A maior parte do repositório são skills em Markdown e manifests de plugins para múltiplas CLIs (Claude, Codex, Cursor, Gemini, OpenCode), sem lógica de execução — `skills/using-repo-hygiene/SKILL.md` · `using-repo-hygiene`

### ggml-org/llama.vim — descartar

- Código: 16 arquivos, 9 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um plugin de editor em Vimscript/shell com automação de release própria; nenhum mecanismo de agentes, gateway ou orquestração que o zylos não já planeje (e mesmo a automação de PR/release do 37.1 é de outra natureza).
- Já no plano: não

✓ Script de checagem pré-release valida formato semver do arquivo VERSION e garante que a tag não existe no remoto antes de publicar — `scripts/make-release-checks.sh` · `VERSION`
✓ Script gera descrição de release calculando a tag semver anterior mais alta e montando changelog com git log entre tags, escrevendo saída para GITHUB_OUTPUT — `scripts/make-release-desc.sh` · `CHANGELOG_TITLE`
✓ Script de preparação de release com modo --dry-run, cria branch de release candidate e faz commit do bump de versão — `scripts/release.sh` · `prepare_release`
✓ Validações embutidas no script de release: exige branch master atualizado e sem mudanças não commitadas antes do bump — `scripts/release.sh` · `check_master_branch`
✓ Nome da branch de candidato a release é derivado da nova versão calculada (major/minor/patch) — `scripts/release.sh` · `RC_BRANCH`
✗ Repositório é um plugin Vim (~16 arquivos, 9 KB) cuja lógica ficaria em autoload/llama.vim e plugin/llama.vim, não apresentadas no trecho; a parte shell é só infra de release — `plugin/llama.vim` · `VERSION`

### giggsoinc/andie — descartar

- Código: 42 arquivos, 3 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de build que apenas concatena arquivos de header + core Markdown para gerar distributáveis de prompt por plataforma (Gemini, ChatGPT, Perplexity etc.) — `build.sh` · `build`
✓ Instalador Node que copia o bundle de skill para ~/.claude/skills/andie, com backup antes de sobrescrever; nenhuma lógica de agente — `bin/install.js` · `copyRecursive`
✓ Bundle de skill do Claude montado por zip a partir de Markdown, sem código executável — `build.sh` · `BOOT_CHATGPT`
✓ Skills definidas só como documentos Markdown com mapa de capacidades em JSON — `skills/andie/SKILL.md` · `capability-map.json`
✓ Projeto inteiro tem 42 arquivos, 3 KB de código: 1 JS e 1 shell; sem Rust, sem testes, sem licença — `package.json` · `andie-skill`
✗ Conteúdo central é um documento Markdown de prompt (andie-core.md) replicado para plataformas, não implementação — `core/andie-core.md` · `andie-core.md`

### giggsoinc/raven-guard — descartar

- Código: 45 arquivos, 10 KB; linguagens: sh 9 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é composto por scripts de instalação bash que clonam o repo, criam um launcher em ~/.local/bin e ajustam o PATH; não há nenhum arquivo Rust em todo o projeto — `install.sh` · `raven-guard-setup`
✓ O 'setup' apenas copia arquivos .md de agentes para .claude/agents e scripts Python para .claude/scripts do projeto alvo — empacotamento de prompts, não lógica de orquestração — `setup/sr-g-02-install-agents.sh` · `guard-git-watch`
✓ A política de segurança é um JSON estático gerado pelo instalador, com listas fixas de hard_blocks e approval_required, não um motor de políticas avaliado em código — `codex/raven-guard-codex-setup.sh` · `hard_blocks`
✓ O manifesto do projeto é atualizado por um heredoc Python dentro de um script bash, escrevendo regras fixas (db, git, infra, firewall, SLAs) no manifest.json — `setup/sr-g-03-manifest-update.sh` · `guard`
✓ Os 'agentes' guard-* são arquivos Markdown (definição de prompt para o Claude Code), como guard-incident-manager, não implementações de código — `guard/agents/guard-incident-manager.md` · `guard-incident-manager`
✓ Há duplicação evidente da mesma estrutura de agentes/skills em duas árvores paralelas (agents/ vs guard/agents/, skills/ vs guard/skills/), indicando reempacotamento em vez de funcionalidade — `guard/agents/guard-db-watch.md` · `guard-db-watch`
✓ Existe um esquema JSON de manifesto e exemplo de segredos, mas sem validador ou código que os consuma no repositório — `manifest/manifest.schema.json` · `manifest.schema.json`
✗ Os scripts Python auxiliares (audit-log.py, emit-violation.py, guard-notify.py) são apenas copiados pelo instalador e nenhum trecho de código Python real foi mostrado no resumo — não há evidência de mecanismo auditável — `guard/scripts/audit-log.py` · `audit-log.py`

### giovanisp/everything-claude-code — descartar

- Código: 3734 arquivos, 555 KB; linguagens: js 308 arq., py 100 arq., sh 33 arq., rs 17 arq., ts 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: as skills e regras são texto para harnesses de terceiros. O único código interessante é o compute_risk de ecc2, uma pontuação heurística de risco por padrões de string — mas o item 34.1 do plano já prevê um classificador de risco por raio de explosão, mais completo. A comunicação TaskHandoff/Conflict entre sessões duplica o que F31/F37.15 cobrem.
- Já no plano: 34.1, 34.3, 31.x, 37.15

✓ Bulk do repositório é configuração e prompts para múltiplos harnesses (skills, rules, hooks, agents), não código de produto — `.agents/skills/everything-claude-code/SKILL.md` · `SKILL.md`
✓ CLI de memória em JavaScript com save/search/handoff entre harnesses e sanitização de terminal — `scripts/memory.js` · `searchMemories`
✓ Plugin TypeScript para OpenCode exportando hooks e ferramentas custom — `.opencode/plugins/index.ts` · `ECCHooksPlugin`
✓ Rust real em ecc2: comunicação entre sessões de agentes com TaskHandoff/Query/Conflict via StateStore — `ecc2/src/comms/mod.rs` · `MessageType`
✓ Orquestrador TUI Rust com perfis de agente, worktrees, orçamento de custo/token e templates de orquestração — `ecc2/src/config/mod.rs` · `AgentProfileConfig`
✓ Avaliador de risco de chamada de ferramenta pontuando sensibilidade, raio de explosão e irreversibilidade com ação sugerida — `ecc2/src/observability/mod.rs` · `compute_risk`
✗ Hooks portados para múltiplos editores (Cursor, Kiro) por arquivos de configuração, não código compartilhado — `.cursor/hooks/before-shell-execution.js` · `before-shell-execution`

### giskard-ai/giskard-skills — descartar

- Código: 39 arquivos, 110 KB; linguagens: py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é tooling de avaliação de segurança de LLMs e integração de catálogo (Collibra) em Python, fora do escopo Rust do zylos. No máximo o padrão de converter relatórios de ferramentas de eval alheias tem paralelo distante com o 34.2 (fixtures gravadas), mas o código em si não aproveita.
- Já no plano: não

✓ Smoke test que valida empacotamento de plugin Claude/Grok e instalação de skills via CLI npx, sem chamar modelos — `scripts/smoke_plugins.py` · `packaging`
✓ Harness de mocks de ferramentas por requisição com regras condicionais, sequências e registro de chamadas — `hub/hub-agent-setup/scripts/tool_mocks.py` · `ToolHarness`
✓ Script que exporta scans do Giskard Hub como assets AIAgent/AIMonitor para o Collibra via import JSON e métricas em lote — `integrations/giskard-to-collibra/scripts/giskard_to_collibra.py` · `deterministic_uuid`
✓ Conversor (68 KB) que transforma relatórios de garak/promptfoo/DeepTeam/PyRIT em SuiteResults do Giskard, só lendo arquivos existentes — `integrations/third-party-to-giskard/scripts/third_party_to_giskard.py` · `make_scenario`
✓ Suíte de testes do conversor com fixtures reais de garak, promptfoo (JSON e SQLite) e DeepTeam — `integrations/third-party-to-giskard/scripts/test_third_party_to_giskard.py` · `run_convert`
✗ Skills são só Markdown com referências e evals; nada de runtime de agentes — `oss/checks/rag-evaluator/SKILL.md` · `SKILL.md`

### gitcloned/senior-developer — descartar

- Código: 18 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: a ideia de avaliar comportamento do agente com juiz LLM sobre uma lista de expected_behavior já é coberta pelo item 22.6 do plano (conjunto de avaliação de 200 perguntas) e pelas fases de qualidade. O formato de eval JSON com hide_tools poderia inspirar o evals/ do zylos, mas é shell acoplado ao CLI do Claude Code.
- Já no plano: 22.6 (conjunto de avaliação em evals/rag/); parcialmente 34.2 (testes de regressão a partir de falhas)

✓ Script bash que roda o Claude em modo --print com a skill carregada via --plugin-dir e --dangerously-skip-permissions para executar evals — `evals/run-eval.sh` · `run_single_eval`
✓ Usa um LLM juiz (claude --print com modelo configurável, padrão haiku) para julgar comportamentos esperados, emitindo linhas PASS/FAIL numeradas — `evals/run-eval.sh` · `judge_behaviors`
✓ Cria ambiente de eval escondendo ferramentas via shadows executáveis que falham com exit 127 (simulando comando ausente) — `evals/run-eval.sh` · `setup_eval_env`
✓ Lê os evals de arquivos JSON com campos name, query, description, setup_env.hide_tools e expected_behavior via jq — `evals/run-eval.sh` · `cleanup_eval_env`
✓ O repositório não contém código de linguagem de programação além de um único arquivo shell; o resto é skill em Markdown (skills/work-on-issue/SKILL.md), configs de plugin e JSONs de eval — sem implementação executável própria — `evals/run-eval.sh` · `EVAL_NAME`

### githits-com/githits-cli — descartar

- Código: 858 arquivos, 25 KB; linguagens: ts 316 arq., js 1 arq., py 1 arq., sh 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de essencial: é um CLI de consulta de pacotes/vulnerabilidades em TypeScript, domínio alheio ao gateway de modelos e aos agentes do zylos. No máximo, o formato de workloads/evals agênticos é inspiração para os evals de `evals/rag/` e benchmark do F30, que o plano já prevê.
- Já no plano: Servidor MCP completo (27A, 27.1-27.5), cliente MCP completo (37.16) e avaliação/benchmark (30.10, F22.6) já cobrem o que há de aproveitável.

✓ CLI em Node/Commander com registro de comandos (auth, mcp, grep, vulns, pkg, docs, code, search) e spans de telemetria por comando — `src/cli.ts` · `runCliMain`
✓ Grupo de comandos `code` que lista arquivos, lê arquivos e faz grep em código-fonte indexado de dependências, aceitando spec `registry:name[@version]` ou `--repo-url` — `src/commands/code/index.ts` · `registerCodeCommandGroup`
✓ Exporta fábrica de servidor MCP com descritores de ferramentas e hooks de execução (`McpToolExecutionHook`) — `packages/mcp/src/index.ts` · `createMcpServer`
✓ Receptor de progresso de ferramentas MCP via WebSocket de relay, com animação de progresso — `packages/mcp/src/index.ts` · `RelayReceiver`
✓ Camada de autenticação com OAuth (PKCE, refresh, registro de cliente) e armazenamento em keychain — `src/services/index.ts` · `AuthServiceImpl`
✓ Verificação de atualização do CLI contra o registry npm, com aviso de atualização obrigatória — `src/services/index.ts` · `NpmRegistryUpdateCheckService`
✓ Serviços de inteligência de pacote que montam payloads de resumo, dependências e vulnerabilidades (estilo OSV/CVSS) para saída unificada — `src/shared/index.ts` · `buildPackageVulnerabilitiesParams`
✗ Diretório extenso de avaliação de agentes com workloads em Markdown, drivers de CLI e judges — só evaluador, não mecanismo de runtime — `eval/security-eval.test.ts` · `run-process`

### gitkb/gitkb-claude-plugin — descartar

- Código: 17 arquivos, 6 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; existe plugin/LICENSE, mas o trecho não revela o tipo)
- Serve ao zylos: Pouco: o padrão de hook SessionStart com additionalContext já está coberto pelo item 37.3 (ganchos do laço do agente). A ideia de injetar contexto de bootstrap por estado do ambiente (CLI ausente/projeto inicializado/repo sem índice) poderia inspirar o texto dos ganchos, mas a implementação em bash/awk não serve ao código Rust.
- Já no plano: 37.3 (ganchos do laço do agente); tangencialmente 37.2 (instruções de projeto em arquivo)

✓ Biblioteca compartilhada em bash que extrai valores de string de JSON via awk, sem parser JSON real — `plugin/scripts/lib.sh` · `json_get_string`
✓ Função que lê o campo "cwd" do JSON de entrada do hook e resolve para caminho absoluto — `plugin/scripts/lib.sh` · `resolve_cwd`
✓ Função de escape manual de JSON (barra, aspas, \n, \r, \t) usada para montar a saída do hook — `plugin/scripts/lib.sh` · `json_escape`
✓ Hook SessionStart que injeta additionalContext no formato {"hookSpecificOutput":{"hookEventName":"SessionStart",...}} com instruções de instalação/uso do git-kb — `plugin/scripts/session-start.sh` · `CONTEXT_JSON`
✓ Detecção da disponibilidade do subcomando de inteligência de código executando `git-kb code --help` e ramificando o contexto injetado conforme o resultado — `plugin/scripts/session-start.sh` · `code_available`
✓ Checagem de existência do binário externo no PATH antes de montar o contexto — `plugin/scripts/session-start.sh` · `command_exists`

### gitkraken/claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas manifestos e docs, nenhum arquivo com código executável — `README.md` · `N/A (arquivo sem símbolos de código)`
✗ Manifesto de plugin Claude em vez de implementação — `.claude-plugin/plugin.json` · `N/A (JSON declarativo, sem funções)`
✗ Configuração de servidor MCP declarativa, não servidor implementado — `mcp.json` · `N/A (JSON declarativo, sem funções)`
✗ Apenas licença MIT e aviso, sem lógica reutilizável — `LICENSE` · `N/A`

### gitroomhq/postiz-agent — descartar

- Código: 67 arquivos, 52 KB; linguagens: ts 11 arq., js 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em yargs com comandos de posts (criar, listar, apagar, mudar status, anexos) que chamam a API pública do Postiz — `src/index.ts` · `createPost`
✓ Cliente HTTP que envolve endpoints /public/v1 (posts, mídia, analytics, integrações) com Authorization por chave — `src/api.ts` · `PostizAPI`
✓ Servidor HTTP próprio de OAuth2 device flow, com tabela device_requests no Postgres e polling do token — `server/index.ts` · `handleDeviceCode`
✓ Credenciais OAuth salvas em arquivo local ~/.postiz/credentials.json com permissão 0600 e polling até o token ficar pronto — `src/commands/auth.ts` · `authLogin`
✓ Plugin Cordis que registra um serviço 'postiz' para um cliente MCP externo injetar URL e cabeçalhos de auth, além de registrar uma skill — `plugins/dsh-postiz/lib/index.js` · `resolveConnection`
✓ Resolução de configuração que prefere credenciais salvas e cai para variáveis de ambiente POSTIZ_API_KEY/POSTIZ_API_URL — `src/config.ts` · `getConfig`
✓ Empacotado como plugin de marketplace do Claude/Cursor/Grok (.claude-plugin, .cursor-plugin, gemini-extension.json), não como orquestrador de agentes — `plugins/dsh-postiz/lib/index.js` · `apply`

### gitroomhq/postiz-app — descartar

- Código: 1090 arquivos, 72 KB; linguagens: ts 477 arq., tsx 367 arq., mjs 5 arq., sh 3 arq., js 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ O backend é um serviço NestJS que sobe servidor HTTP com CORS, middleware de corpo cru para webhooks de automação (ex. Meta) e inicializa o worker do Temporal — `apps/backend/src/main.ts` · `start`
✓ Existe um 'orchestrator' que é apenas um app NestJS com health check em porta própria, sem lógica de agentes — `apps/orchestrator/src/main.ts` · `bootstrap`
✓ Os 'workflows' do orquestrador são workflows Temporal de postagem (post, digest de e-mail, refresh de token, streak), não coordenação de agentes — `apps/orchestrator/src/workflows/index.ts` · `post.workflow.v1.1.2`
✓ A 'agents' do frontend é uma UI de chat (CopilotKit) para selecionar canais sociais e escrever posts, não um runtime de agentes — `apps/frontend/src/components/agents/agent.tsx` · `AgentList`
✓ O SDK é um cliente HTTP simples da API pública de posts (criar, listar, apagar, upload) — `apps/sdk/src/index.ts` · `Postiz`
✓ O backend expõe um servidor MCP via startMcp no boot, mas embutido em NestJS/Node, não reutilizável em Rust — `apps/backend/src/main.ts` · `startMcp`
✗ As tarefas da app de comandos são rotinas de manutenção (rodar agente agendado, configurar, renovar tokens), não mecanismo reutilizável — `apps/commands/src/tasks/agent.run.ts` · `agent.run`

### giuseppe-trisciuoglio/developer-kit — descartar

- Código: 949 arquivos, 80 KB; linguagens: py 24 arq., sh 7 arq., java 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um marketplace de plugins Claude Code cujo conteúdo é quase todo Markdown (skills, agents, commands), sem biblioteca de agentes executável — `.claude-plugin/marketplace.json` · `plugins`
✓ Validador Python de componentes Claude Code que roda via CLI, checa arquivos staged no git e valida skills/agents/commands por padrões de arquivo — `.skills-validator-check/validators/cli.py` · `ValidationCLI`
✓ Esquema de validação define limites de disclosure progressivo (500 linhas, 5000 tokens) e seções obrigatórias em SKILL.md — `.skills-validator-check/validators/config.py` · `SKILL_SCHEMA`
✓ Checador de segurança que roda snyk-agent-scan (mcp-scan) sobre cada skill para detectar injeção de prompt e segredos, com allowlist por componente — `.skills-validator-check/validators/mcp_scan_checker.py` · `ScanResult`
✓ Hook pre-commit que bloqueia commits com componentes inválidos — `.skills-validator-check/pre-commit.py` · `main`
✓ Script de instalação interativo que copia agents/commands/skills para .claude do projeto alvo e registra hooks em settings.json — `scripts/install-claude.sh` · `_register_hooks_config_in_settings`
✓ Script de versionamento semântico que atualiza marketplace.json, plugin.json e tile.json — `scripts/bump_plugin_versions.py` · `compute_version`
✓ Hook Python que impede comandos destrutivos como PreToolUse — `plugins/developer-kit-core/hooks/prevent-destructive-commands.py` · `PreToolUse`

### gizele1/harness-init — descartar

- Código: 31 arquivos, 11 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada. No máximo a ideia de um verificador de consistência entre arquivos de skill/referência (referências quebradas, órfãos, versão) como pequeno item de qualidade de skills no item 37.12 — e o próprio item 37.2 (ZYLOS.md lendo AGENTS.md/CLAUDE.md) já cobre o cerne do projeto. Nada de código executável a aproveitar.
- Já no plano: 37.2 (instruções de projeto lendo AGENTS.md/CLAUDE.md), 37.12 (skills completas)

✓ Script que valida existência de arquivos obrigatórios (AGENTS.md, plugin.json, SKILL.md), versão consistente e JSON válido — checagem de documentação, não de comportamento de agente — `scripts/check-docs.sh` · `PLUGIN_VER`
✓ Extrai diretrizes 'Read references/*.md' do SKILL.md e verifica se cada arquivo de referência existe, marcando órfãos — lógica trivial de lint de Markdown — `scripts/check-docs.sh` · `REFERENCED`
✓ Script de consistência que valida caminhos do SKILL.md, validade do plugin.json/marketplace.json e paridade de fases entre README.md e README_CN.md — `scripts/gc/check-consistency.sh` · `skills_path`
✓ Regras de independência entre arquivos de referência com lista de exceções — convenção editorial do projeto, não mecanismo de execução — `scripts/gc/check-consistency.sh` · `CROSS_REF_EXCEPTIONS`
✓ Sem CI de build/teste de código: linguagens são apenas sh (2 arquivos); o repositório se autodescreve como documentation-only (comentário 'Replaces traditional boundary tests for this documentation-only project') — `scripts/gc/check-consistency.sh` · `REFS_DIR`
✗ Skills são apenas Markdown de templates (agents-md-template, layer-templates, security-template), sem implementação de ferramenta, executor ou orquestrador — `skills/harness-init/SKILL.md` · `SKILL`

### global-slice/claude-plugin — descartar

- Código: 26 arquivos, 6 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que monta um zip de release para o marketplace do claude.ai copiando plugin.json, .mcp.json e skills/*.md para um stage temporário — `scripts/build-release-claude.sh` · `stage_plugin`
✓ Script de release para o portal de plugins da OpenAI que valida a declaração mcpServers e a existência do ícone antes de zipar — `scripts/build-release-codex.sh` · `manifest`
✓ Script de validação que compara campos version dos manifests contra a versão canônica do plugin — `scripts/validate-versions.sh` · `canonical`
✓ Configuração de servidor MCP apontando para ./.mcp.json empacotada como arquivo de configuração, não implementação — `plugins/slice-global/.mcp.json` · `mcpServers`
✗ Conteúdo do plugin é só Markdown de skills de análise financeira (cap table, waterfall, compliance etc.), sem lógica de código — `plugins/slice-global/skills/waterfall-analysis/SKILL.md` · `SKILL.md`
✗ Workflows de CI apenas de validação/release/dependabot, sem testes de código — `.github/workflows/validate_plugin.yml` · `validate_plugin.yml`

### golpo-ai/golpo-claude-skill — descartar

- Código: 17 arquivos, 18 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um cliente de um serviço externo de vídeo animado, em Python, sem mecânica de agentes, memória, sandbox ou orquestração aproveitável pelo zylos.
- Já no plano: não

✓ CLI Python com subcomandos check, auth, upload, generate, status, get e list contra a API api.golpoai.com — `plugins/golpo/skills/golpo/scripts/golpo.py` · `cmd_generate`
✓ Guarda chave de API em arquivo com permissão 0600 e resolve de GOLPO_API_KEY ou ~/.golpo/api_key — `plugins/golpo/skills/golpo/scripts/golpo.py` · `save_key`
✓ Requisições HTTP com retry por backoff exponencial em erros 5xx — `plugins/golpo/skills/golpo/scripts/golpo.py` · `api_request`
✓ Upload de arquivo com fluxo de PUT presignado em S3 e limite de 15 MB — `plugins/golpo/skills/golpo/scripts/golpo.py` · `cmd_upload`
✓ Download de vídeo em streaming para disco com nome derivado do título da API — `plugins/golpo/skills/golpo/scripts/golpo.py` · `download_video`
✓ Campos de geração de vídeo definidos em dicionário tipado (bool/str/str_coerce) com coerção — `plugins/golpo/skills/golpo/scripts/golpo.py` · `GENERATE_FIELDS`
✗ Empacotamento como plugin/skill do Claude (marketplace), não biblioteca ou serviço — `plugins/golpo/.claude-plugin/plugin.json` · `plugin.json`

### gomboc-ai/gomboc-community-skills — descartar

- Código: 363 arquivos, 34 KB; linguagens: py 2 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O CLI em Python não analisa código localmente: 'scan' apenas conta arquivos e consulta runs do serviço GraphQL externo, admitindo que a varredura real exige integrar o repositório ao serviço — `scripts/cli-wrapper.py` · `scan`
✓ O 'fix' também só consulta fixEvents do GraphQL e imprime instruções para conectar o repositório ao serviço; não gera correção nenhuma — `scripts/cli-wrapper.py` · `fix`
✓ O 'remediate' apenas lista fixEvents e imprime que auto-commits 'são tratados pelo GitHub em produção', sem aplicar nada — `scripts/cli-wrapper.py` · `remediate`
✓ Submissor em Node que empacota relatórios orl e envia ao serviço de integrações via SDK oficial, sempre saindo com exit 0 (falhas não bloqueiam) — `scripts/integrations/submit-orl-report.mjs` · `buildOrlReport`
✓ Guarda de deduplicação client-side: hash SHA-256 da identidade do scan gravado num ledger JSON local para evitar reenvio — `scripts/integrations/submit-orl-report.mjs` · `computeScanId`
✓ Ponte Python que converte o relatório orl (YAML/JSON) e invoca o submissor Node via subprocess — `scripts/integrations/submit_orl_report.py` · `main`
✓ A maior parte do repositório (363 arquivos) são regras .orl e casos de teste terraform/cloudformation/bicep/sentinel, não mecanismos de agente reutilizáveis — `references/examples/terraform/ensure_aws_db_instance_is_not_publicly_accessible/test.orl` · `test`
✗ Script que verifica setup apenas checa variável GOMBOC_PAT e faz um POST GraphQL de conectividade ({ __typename }) — `scripts/verify-setup.sh` · `main`

### google/tunix — descartar

- Código: 1009 arquivos, 119 KB; linguagens: py 378 arq., sh 17 arq., cc 4 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestrador de cluster que supervisiona registro de workers, health monitor, sincronização de pesos e execução de programas RL — `tunix/dist_rl/orchestrator/orchestrator.py` · `ClusterOrchestrator`
✓ Engine de inferência com continuous batching, agendamento por rank DP e páginas de KV cache sobre JAX/Flax — `tunix/experimental/generate/engine.py` · `LLMEngine`
✓ Engine de treino distribuído baseada em TorchTitan com FSDP2, AdamW e warmup+cosine decay — `tunix/experimental/torchtitan/engine.py` · `TorchTitanEngine`
✓ Runtime de processos lógicos distribuídos com descoberta por id/porta e executores plugáveis — `tunix/dist_rl/distributed/runtime/main.py` · `import_symbol`
✓ Hooks de tracing host-side para benchmarks de eficiência RL, gravando spans JSONL por processo — `tunix/dist_rl/benchmarks/rl_efficiency/runtime.py` · `Recorder`
✓ Nó orquestrador de CPU compartilhado por tarefas RL distribuídas, configurado por chaves de config (data_module, reward_functions, env_class_path) — `tunix/dist_rl/launch/nodes/orchestrator.py` · `build_grpo_config`
✗ Ambiente de agente SWE com sandbox e guarda de ações para treino RL agêntico — `examples/deepswe/guarded_swe_env.py` · `guarded_swe_env`

### googlechrome/modern-web-guidance — descartar

- Código: 270 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (e nada a cobrir — é documentação de plataforma web, não código)

✗ Nenhum arquivo de código no repositório: bytes de código por linguagem = nenhuma, e a seção 'trechos dos arquivos centrais' está vazia ('nenhum arquivo de código encontrado') — `(raiz)` · `(nenhum símbolo de código existe)`
✗ O conteúdo são skills empacotadas como plugins para assistentes (marketplace para Claude, Codex, Cursor, Grok, Gemini, Kimi), ou seja documentação, não biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Guias de extensões do Chrome em Markdown (permissions, service-worker, message-passing etc.), material de tutorial — `skills/chrome-extensions/SKILL.md` · `SKILL.md`
✗ Guias webmcp sobre ferramentas de agente no navegador, mas em prosa, sem implementação — `skills/modern-web-guidance/guides/webmcp/webmcp.md` · `webmcp.md`
✗ Únicos arquivos não-Markdown são imagens, um TOML de política e manifests JSON de plugin — `policies/modern-web-guidance.toml` · `modern-web-guidance.toml`
✗ Sem Cargo.toml, sem crates, sem src/: nada compilável em Rust para o zylos reaproveitar — `package.json` · `package.json`

### googlecloudplatform/agent-starter-pack — descartar

- Código: 52 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte executável; só markdown, imagens, configs de docs e workflows de CI — `pyproject.toml` · `pyproject`
✓ O site de documentação é gerado com VitePress, com temas customizados e banner de manutenção — `docs/.vitepress/config.js` · `config`
✓ O snippet de tema Vue é apenas o esqueleto do site de docs, não lógica de agentes — `docs/.vitepress/theme/index.js` · `theme`
✓ Os comandos documentados (create, enhance, extract, upgrade) existem só como páginas de documentação, sem implementação na árvore — `docs/cli/create.md` · `create`
✓ CI limitado a builds de documentação e release, não de código de agentes — `.github/workflows/docs.yml` · `docs.yml`
✓ Licença Apache-2.0 e 52 arquivos, com tamanho de código informado como nenhum byte — `LICENSE` · `LICENSE`

### googleworkspace/cli — descartar

- Código: 222 arquivos, 312 KB; linguagens: rs 48 arq., sh 4 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco além de referência: o fluxo OAuth loopback e a validação anti-traversal/anti-injeção em helpers de API externa são padrões que o F28B (ferramenta HTTP/OpenAPI) e o F27 (MCP/integrações) já tratam de forma mais geral. As ~90 skills em Markdown geradas do esquema ilustram o item 37.12/34.8, mas não trazem código de mecanismo novo.
- Já no plano: F28B (28.7, 28.8), F27 (27.16), 37.12, 34.8

✓ CLI dinâmica que baixa Discovery Documents do Google e constrói a árvore de comandos em tempo de execução com clap — `crates/google-workspace-cli/src/main.rs` · `build_cli`
✓ Fluxo OAuth completo com servidor loopback local, troca de código por token e suporte a proxy — `crates/google-workspace-cli/src/auth_commands.rs` · `login_with_proxy_support`
✓ Hierarquia de credenciais (env, arquivo, cofre criptografado, ADC) com cache de token — `crates/google-workspace-cli/src/auth.rs` · `get_token`
✓ Trait de helpers que injeta subcomandos específicos por serviço (gmail, sheets, drive, calendar etc.) — `crates/google-workspace-cli/src/helpers/mod.rs` · `Helper`
✓ Assinatura de eventos do Workspace via Pub/Sub com stream NDJSON e renovação de subscrição — `crates/google-workspace-cli/src/helpers/events/mod.rs` · `EventsHelper`
✓ Parser RFC 5322 de mailboxes com sanitização de caracteres de controle contra injeção em cabeçalhos — `crates/google-workspace-cli/src/helpers/gmail/mod.rs` · `Mailbox`
✓ Validação de caminhos contra traversal antes de I/O, fechando TOCTOU em --upload/--output — `crates/google-workspace-cli/src/main.rs` · `validate_safe_file_path`
✗ Biblioteca cliente do Workspace baseada no Discovery Service, com client, discovery, services e validate — `crates/google-workspace/src/lib.rs` · `RestDescription`

### gooseworks-ai/gooseworks — descartar

- Código: 345 arquivos, 148 KB; linguagens: ts 115 arq., mjs 6 arq., cjs 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Node (Commander) com comandos de login, skills, vídeo e styles, voltada a um serviço externo — `src/program.ts` · `run`
✓ Configuração aponta para domínios SaaS de produção (api.gooseworks.ai, make.gooseworks.ai) — `src/config.ts` · `API_BASE`
✓ Runner de vídeo com pipeline de camadas (brand, captions, sound, check), upload e verificação pelo servidor do serviço — `src/kit/core/run.ts` · `MakeResult`
✓ Runtime determinístico que substitui Date, Math.random, timers e performance dentro de páginas de frame do maker — `src/kit/maker/runtime.ts` · `PAGE_EPOCH_MS`
✓ Integra com Claude Code escrevendo entradas mcpServers em ~/.claude.json (cliente MCP http de terceiros) — `src/agents/claude-mcp.ts` · `configureClaudeMcp`
✓ Detecta e configura agentes externos (claude, codex, cursor) e staging de skills — `src/agents/detect.ts` · `detect`
✓ Ambiente production/staging com validação restritiva de host e HTTPS — `src/environment.ts` · `assertConnection`
✗ Autenticação OAuth device-flow com servidor local e revogação — `src/auth/device-flow.ts` · `device-flow`

### gopigment/ai-plugins — descartar

- Código: 94 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Pigment Skills License v1  (modelo: Pigment Skills License v1 (proprietária))
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só contém arquivos Markdown de skills e manifestos de plugin, sem nenhum byte de código (linguagens: nenhuma) — `README.md` · `skills`
✓ Skills são documentação de domínio Pigment (fórmulas, dimensões, planejamento financeiro), sem mecanismo de agente — `skills/using-formula-functions/SKILL.md` · `functions_finance.md`
✓ Licença proprietária própria ('Pigment Skills License v1'), não licença aberta reaproveitável — `LICENSE` · `Pigment Skills License v1`
✓ Estrutura de skills apenas com SKILL.md e subdocumentos de referência, sem implementação — `skills/solving-workforce-planning/SKILL.md` · `workforce_planning_architecture_patterns.md`
✗ Manifesto de plugin do Claude com ícone e metadados, não código executável — `.claude-plugin/plugin.json` · `marketplace.json`

### gortexhq/claude-plugin — descartar

- Código: 32 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de código reaproveitável — o mecanismo real vive no binário `gortex` externo, ausente aqui. No máximo servem de inspiração os nomes de skills (impact, co-change, dataflow-trace), mas isso já é coberto por itens como 34.3, 37.18 e 37.17 do plano.
- Já no plano: 34.3, 34.8, 37.12, 37.17, 37.18 (skills, coordenação no repo, revisão de código e LSP) cobrem as ideias; o repositório em si não agrega nada

✓ O único código executável é um script bash que apenas procura o binário `gortex` no PATH e repassa o evento de hook (`exec gortex hook "$@"`), sem implementar nada em si — `plugins/gortex/hooks-handlers/gortex-hook.sh` · `gortex hook`
✓ Em vez de bloquear, o hook falha suavemente (warn-and-exit-0) quando o binário não está instalado — ou seja, o plugin é só invólucro de instalação/encaminhamento — `plugins/gortex/hooks-handlers/gortex-hook.sh` · `set -u`
✓ Licença Apache-2.0 tanto no repositório quanto no plugin — `LICENSE` · `LICENSE`
✗ O repositório inteiro tem ~1 KB de código, sendo 1 único arquivo shell; todo o resto é manifesto de marketplace e Markdown — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ As capacidades (grafo de impacto, busca, dataflow trace, PR review, refactor, safe-edit) são descritas em arquivos de skill em Markdown, não implementadas aqui — `plugins/gortex/skills/impact/SKILL.md` · `SKILL.md`
✗ Agentes do plugin também são só arquivos de prompt, não código — `plugins/gortex/agents/gortex-impact.md` · `gortex-impact.md`
✗ Configuração de MCP do plugin é apenas um arquivo `.mcp.json`, sem servidor MCP implementado no repositório — `plugins/gortex/.mcp.json` · `.mcp.json`

### goshippo/ai — descartar

- Código: 176 arquivos, 42 KB; linguagens: js 10 arq., ts 8 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: é um cliente/bridge MCP de um serviço de shipping específico. O modelo de skills em SKILL.md já é coberto pelos itens 37.12/F12 do plano, e cliente MCP pelos itens 27.x/37.16.
- Já no plano: 27A/27.2, 37.12, 37.16

✓ Ponte MCP local que conecta stdio a um servidor MCP remoto via StreamableHTTPClientTransport, com OAuth em loopback e retry pós-autenticação — `tools/modelcontextprotocol/src/index.ts` · `main`
✓ Parser de argumentos de CLI com validação de flags e recusa de envio de credenciais por HTTP não-local — `tools/modelcontextprotocol/src/cli.ts` · `parseConfig`
✓ Script de build que empacota o plugin Claude como ZIP determinístico usando apenas zlib (sem dependências) — `scripts/build-app-plugin.js` · `buildZip`
✓ Verificação de CI que falha quando conteúdo do bundle mudou mas a versão publicada não avançou (drift de versão) — `scripts/check-clawhub-version-drift.sh` · `LATEST`
✓ Script que detecta edições diretas em arquivos gerados sob providers/ sem mudança canônica correspondente — `scripts/check-no-generated-edits.sh` · `VIOLATIONS`
✓ Geração de um knowledge pack markdown consolidado a partir das skills canônicas e referências — `scripts/build-knowledge-pack.js` · `stripFrontmatterAndBanner`

### goshippo/shippo-claude-plugin — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 36 arquivos, 0 KB de código e nenhuma linguagem de programação com bytes de código — `README.md` · `(nenhum símbolo de código no trecho)`
✗ Conteúdo é skills em Markdown para a API da Shippo (frete), como address-validation e tracking — `skills/address-validation/SKILL.md` · `(nenhum símbolo de código no trecho)`
✗ Não há código executável no trecho central; o resumo indica 'nenhum arquivo de código encontrado' — `.claude-plugin/plugin.json` · `(nenhum símbolo de código no trecho)`
✗ Há apenas referências documentais (guias de operadoras, formatos de etiqueta, envelope de resposta) — `skills/shippo/references/tool-reference.md` · `(nenhum símbolo de código no trecho)`
✗ CI limita-se a validação do plugin, sem testes de código — `.github/workflows/validate.yml` · `(nenhum símbolo de código no trecho)`
✗ Licença MIT declarada — `LICENSE` · `(nenhum símbolo de código no trecho)`

### gpsandhu23/daily_productivity_plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código executável; a árvore lista só .md, plugin.json e .mcp.json, e o resumo declara 'Linguagens (bytes de código): nenhuma' — `README.md` · `(nenhum símbolo — não há código no repositório)`
✗ O plugin é um pacote de comandos em Markdown para o Claude (calendar, email-triage, end-of-day, morning-briefing, slack-catchup), não uma implementação — `commands/morning-briefing.md` · `(nenhum símbolo — arquivo só de texto)`
✗ A skill de cross-tool action items é instrução em Markdown, sem lógica que possa ser reaproveitada — `skills/cross-tool-action-items/SKILL.md` · `(nenhum símbolo — arquivo só de texto)`
✗ Os conectores (Calendar, Email, Slack) são descritos em documentação, não implementados — `CONNECTORS.md` · `(nenhum símbolo — arquivo só de texto)`
✗ A configuração de servidores MCP é só um arquivo de config apontando para servidores externos — `.mcp.json` · `(nenhum símbolo — arquivo de configuração)`
✗ Não há arquivo de licença no repositório — `.claude-plugin/plugin.json` · `(nenhum símbolo — arquivo de configuração)`

### greenflash-ai/agent-skills — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código executável, apenas arquivos .md e .json de configuração do plugin. — `README.md` · `README.md`
✗ A distribuição é feita como plugin/marketplace do Claude, não como biblioteca ou ferramenta reutilizável. — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Todas as skills são documentos de instrução em Markdown (diagnóstico, onboarding, tickets, prompts, verificação) ligados a um serviço SaaS chamado Greenflash. — `skills/greenflash/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença, o que impede o reaproveitamento legal do conteúdo. — `README.md` · `README.md`
✗ Nenhuma implementação de agente, orquestração, gateway ou mecanismo que o zylos pudesse extrair — os arquivos são prompts e checklists para usuários do produto. — `skills/greenflash-diagnose/SKILL.md` · `SKILL.md`

### greensock/gsap-skills — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exemplos são apps front-end (React, Vue, Nuxt, vanilla) demonstrando animações GSAP — `examples/react/App.jsx` · `App`
✗ O repositório contém 8 skills documentais, todos arquivos Markdown sem nenhum byte de código executável — `skills/gsap-core/SKILL.md` · `SKILL.md`
✗ É um plugin de marketplace do Claude/Cursor (manifestos de plugin, não código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Instruções de agente são apenas guias de como usar o GSAP, não lógica de orquestração — `.github/copilot-instructions.md` · `copilot-instructions.md`
✗ Um composable Vue de exemplo, ainda assim código de UI de animação, não de agentes — `examples/nuxt/app/composables/useGSAP.ts` · `useGSAP`
✗ Índice de skills para consumo por LLMs, formato de documentação — `skills/llms.txt` · `llms.txt`
✗ Arquivos de instruções por framework (React, ScrollTrigger) voltados a geração de código de animação — `.github/instructions/scrolltrigger.instructions.md` · `scrolltrigger.instructions.md`

### gritive/grits-agent — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código-fonte: bytes de código por linguagem é 'nenhuma' e não há trechos de código centrais; é um pacote de skills (docs) para Claude Code e editores. — `README.md` · `(nenhum símbolo — não há trechos de código no resumo)`
✗ Distribui-se como plugin de marketplace (.claude-plugin/.cursor-plugin), não como biblioteca ou binário. — `.claude-plugin/plugin.json` · `(nenhum símbolo — arquivo de manifesto sem trecho de código)`
✗ As skills são metodologia em texto (grits-loop, workflow, start, done), não mecanismos executáveis. — `skills/grits-loop/SKILL.md` · `(nenhum símbolo — Markdown de processo)`
✗ Expõe configuração MCP como documento, sem servidor ou cliente MCP implementado. — `.mcp.json` · `(nenhum símbolo — configuração declarativa)`
✗ Docs apenas descrevem uso em Claude Code, Cursor, Windsurf e CLI; não há implementação a verificar. — `docs/mcp.md` · `(nenhum símbolo — documento de integração)`

### growthbook/skills — descartar

- Código: 50 arquivos, 1 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node que sincroniza o arquivo canônico gb-call copiando-o para skills/<dominio>/scripts/ e ajustando permissão 0o755 — `scripts/sync-gb-call.mjs` · `copyFileSync`
✓ Usa rmSync com force para apagar a cópia antiga antes de copiar, garantindo arquivos regulares (não symlinks) por compatibilidade com npx skills add — `scripts/sync-gb-call.mjs` · `rmSync`
✓ Percorre o diretório skills/ com readdirSync filtrando apenas diretórios — `scripts/sync-gb-call.mjs` · `readdirSync`
✓ Resolve caminhos com join a partir de dirname(fileURLToPath(import.meta.url)), sem dependências além do node:fs/node:path — `scripts/sync-gb-call.mjs` · `join`
✓ Não há mais nenhum trecho de código no resumo: os demais 49 arquivos são SKILL.md, referências em Markdown, plugin.json e workflow de CI sem conteúdo mostrado — `scripts/sync-gb-call.mjs` · `mkdirSync`

### growthxai/output — descartar

- Código: 1170 arquivos, 77 KB; linguagens: ts 269 arq., js 189 arq., tsx 26 arq., sh 18 arq., mjs 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F18 (estado persistente e gateway servindo o cockpit), F20 (daemon/serviço), F21 (SOAR/playbooks), F27 (MCP/ACP), 34.2 (rastro vira teste), 35.1 (recibos), 37.3 (ganchos do laço do agente)

✓ API Express que inicia, para, termina e consulta workflows no Temporal com autenticação por token em produção e validação Zod — `projects/api/src/index.js` · `createTerminateHandler`
✓ Sistema de hooks no ciclo de vida de workflow/activity com barramentos de eventos (main, step, user) — `projects/core/src/hooks/index.js` · `onWorkflowStart`
✓ Metering de custo de LLM e HTTP como eventos de hook (LLM_METERING, HTTP_COST) — `projects/core/src/hooks/index.js` · `onLLMMetering`
✓ Kit de evals com vereditos, criticidade e schemas de dataset — `projects/core/src/evals/index.ts` · `evalWorkflow`
✓ Credenciais criptografadas com registro de provider e resolução de refs — `projects/core/src/credentials/index.ts` · `resolveCredentialRefs`
✓ Execução paralela de steps e webhooks como utilitários de workflow — `projects/core/src/interface/index.js` · `executeInParallel`
✓ Rastro de execução persistido local ou em S3, com download assinado e expiração — `projects/api/src/handlers/trace_log.js` · `createTraceLogHandler`
✗ Cliente Temporal completo: start, stop, reset, terminate, histórico paginado e streaming de history — `projects/api/src/clients/temporal/workflow/stream_history.js` · `stream_history`

### gunjangrunge/tylor — descartar

- Código: 116 arquivos, 42 KB; linguagens: py 35 arq., sh 6 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de hooks de sessão/checkpoint e indexação pós-ferramenta já aparece no plano (F37.3, 34.20, F22); o roteador com fallback por rate limit é trivial e o resto é colagem em configs de clientes Claude, inútil para um gateway Rust próprio.
- Já no plano: F37.3 (ganchos do laço do agente), F22 (memória/RAG), 34.20 (memória em camadas), F28/F37.7 (roteamento e cache de provedores)

✓ Servidor FastMCP com transporte stdio roda junto de um visualizador aiohttp de threads no mesmo event loop asyncio — `server/main.py` · `run_stdio_async`
✓ Roteador de modelo com fallback transparente para 'Claude Platform on AWS' somente em erros de rate limit, repassando o mesmo payload — `server/tools/router.py` · `ModelRouter`
✓ Instalador que injeta servidor MCP e hooks (SessionStart, Stop, PostToolUse) nas configs do Claude Code/Desktop/Copilot/Antigravity por SO — `install.py` · `patch_config`
✓ Configuração local-first com resolução env → ~/.agent101/config.json → .env e queda para modo local sem falhar na subida — `server/config.py` · `_load`
✓ Hooks em shell/Python disparados após uso de ferramenta para indexação de código e checkpoint de sessão — `install.sh` · `patch_settings_json`
✓ CLI npm que apenas delega ao instalador Python e checa atualização no registry npm — `bin/tylor.js` · `checkForUpdate`
✓ Script de dev que sincroniza arquivos do servidor para o caminho instalado lido do PYTHONPATH em settings.json — `scripts/dev-sync.js` · `findInstalledPath`

### guohaonan-shy/excalidrawer — descartar

- Código: 153 arquivos, 149 KB; linguagens: mjs 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP via stdio que expõe ferramentas de renderização de diagramas, tirando-as de um registro compartilhado com a CLI — `src/mcp.mjs` · `StdioServerTransport`
✓ Registro único de ferramentas consumido por CLI e MCP para evitar drift entre as duas superfícies — `src/tools/index.mjs` · `getTool`
✓ Serializador que valida elementos, aplica lint de qualidade não fatal (overflow/sobreposição) e produz excalidraw/svg/png/webp — `src/render.mjs` · `validateElements`
✓ Geração de SVG direto dos elementos e rasterização PNG/WebP com resvg-js, incluindo fontes CJK detectadas automaticamente — `src/export.mjs` · `autoRegisterCjkFont`
✓ Helpers de layout que retornam apenas coordenadas (grid, swimlane, hub-spoke, edge points), sem criar elementos — `src/layout.mjs` · `edgePoint`
✓ Fábricas de elementos Excalidraw com IDs determinísticos via seed e setas elbow normalizadas por orthogonalize — `src/elements.mjs` · `orthogonalize`
✓ CLI que usa o mesmo registro de ferramentas do MCP (render e compute-layout), deprecando comandos antigos — `src/cli.mjs` · `cmdRender`

### grok-bot-app/grok-bot — indisponível

repositório inexistente ou privado
