# Catálogo — lote 040

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 41 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [swih/mistral-mcp](https://github.com/swih/mistral-mcp) | garimpar | Servidor MCP em TypeScript sólido e bem testado que expõe provedores OpenAI-compatíveis com perfis, observabilidade e diagnóstico — mecanismos de design reaproveitáveis, mas zylos é Rust e já tem MCP no plano. |
| 2 | [synkraai/aiox-core](https://github.com/synkraai/aiox-core) | garimpar | Código JS real de framework de agentes focado em instalador/atualizador (wizard, merger, updater, gerenciador de MCP Docker); quase tudo é cola de instalação, mas o mecanismo de merge que preserva customizações do usuário durante atualizações é concreto e reaproveitável. |
| 3 | [tacyan/zaivern-code](https://github.com/tacyan/zaivern-code) | garimpar | Harness real e maduro em Rust (editor egui + CLI + MCP + plugins) cujo código-fonte pode render mecanismos concretos — motor de contexto, propriedade por linha-região, descoberta de instância — mas a maior parte já é coberta pelo plano F37/F34. |
| 4 | [temporalio/temporal](https://github.com/temporalio/temporal) | garimpar | Servidor Go de orquestração durável (workflows/atividades) maduro e enorme; código real e sólido, mas é um motor distribuído de workflow, não código diretamente plugável em Rust no zylos — vale garimpar padrões (config dinâmica com precedência, roteamento por chave, verificação de dependências por branch), não assimilar. |
| 5 | [tencentcloud/tencentdb-agent-memory](https://github.com/tencentcloud/tencentdb-agent-memory) | garimpar | Código TypeScript real e extenso (memória em camadas L0-L3 com captura/recall por hooks e dedup), mas em Node/TS para ecossistema OpenClaw/Pi; vale garimpar ideias para a F22/34.20, não assimilar diretamente. |
| 6 | [thearchitectit/agent-guardrails-template](https://github.com/thearchitectit/agent-guardrails-template) | garimpar | Código real e robusto de guardrails para agentes (motor Go com pipeline de injeção, assinatura Ed25519 de evidências, Hooks de execução e CLI de credenciais), mas em Go/TS e com muito ruído documental; mecanismos pontuais podem ser garimpados, nada é portado direto. |
| 7 | [theglitchking/persistent-planning](https://github.com/theglitchking/persistent-planning) | garimpar | Plugin real de planejamento persistente em Markdown para Claude Code (sh/js), com mecanismos concretos (fases de fechamento obrigatórias, arquivo de planos, detecção e reparo de drift de skills), mas é metodologia/scaffolding, não motor de agentes; o plano do zylos já cobre o essencial. |
| 8 | [thewinci/local-rag](https://github.com/thewinci/local-rag) | garimpar | RAG de código local maduro em TypeScript (Bun + sqlite-vec + MCP) com mecanismos concretos além do que o F22 do plano cobre: grafo de símbolos/imports, re-rank de chunks folha, eval ContextBench e locking de índice entre processos. |
| 9 | [suxrobgm/jobpilot](https://github.com/suxrobgm/jobpilot) | descartar | Produto TypeScript/Bun/Next.js de candidatura automática a vagas (Elysia+Prisma), sem mecanismo de agente reaproveitável que o plano ainda não cubra; nada em Rust. |
| 10 | [svmnikhil/agent-discovery](https://github.com/svmnikhil/agent-discovery) | descartar | Catálogo TypeScript de descoberta/instalação de agentes prontos (awesome-copilot) para Claude Code via MCP — nicho diferente do zylos, nada do mecanismo é reaproveitável. |
| 11 | [swati-cm/codeminder-agent-plugin](https://github.com/swati-cm/codeminder-agent-plugin) | descartar | Não há código real: 3 arquivos de documentação (plugin.json, README, SKILLS.md), zero bytes de código e sem licença. |
| 12 | [swati-cm/fashion-agent-plugin](https://github.com/swati-cm/fashion-agent-plugin) | descartar | Não há nenhum código real: só arquivos Markdown de agentes/skills e um plugin.json para Claude Code, sem Rust ou lógica reaproveitável. |
| 13 | [sylphai-inc/adal-cli](https://github.com/sylphai-inc/adal-cli) | descartar | Repositório sem nenhum código real: 19 arquivos, 0 bytes de código, apenas landing pages de hackathon, assets e README. |
| 14 | [sym-bot/sym-mesh-channel](https://github.com/sym-bot/sym-mesh-channel) | descartar | Código real (JS, ~80 arquivos com testes), mas é um canal MCP/relay para malha de sessões Claude Code em Node, fora do escopo Rust do zylos; mecanismos de segurança interessantes já estão cobertos pelo plano. |
| 15 | [synkraai/aios-core](https://github.com/synkraai/aios-core) | descartar | Framework de agentes em JavaScript orientado a instalação em IDEs (wizard, installer, gates de story), sem mecanismo reaproveitável para o núcleo Rust do zylos e tudo já coberto pelo plano. |
| 16 | [synthflowai/anthropicplugin](https://github.com/synthflowai/anthropicplugin) | descartar | Sem nenhum código real: apenas arquivos de manifesto do Claude Plugin e prompts em Markdown (skills), 0 bytes de código em qualquer linguagem. |
| 17 | [syx-labs/pdf-forge](https://github.com/syx-labs/pdf-forge) | descartar | É uma ferramenta TypeScript de geração de PDF/slides com servidor MCP próprio; nada disso entra na pilha Rust de agentes do zylos e o plano já cobre MCP/skills com implementação própria. |
| 18 | [szehon-ho/spark](https://github.com/szehon-ho/spark) | descartar | É o Apache Spark (motor de processamento de dados distribuído em Scala/Java/Python), sem qualquer relação com agentes de IA, orquestração ou os mecanismos do zylos. |
| 19 | [t0mtaylor/peepshow](https://github.com/t0mtaylor/peepshow) | descartar | Não é um motor de agentes: é um plugin de statusline/ganchos para Claude Code (badge rosa e auto-invocação de slides em vídeo), com quase todo o repositório sendo documentação de integrações e o código real reduzido a 3 scripts shell/Node triviais. |
| 20 | [tabers77/claude_experiments](https://github.com/tabers77/claude_experiments) | descartar | Projeto Python/Marp de skills e hooks para Claude Code, quase todo markdown; só 12 scripts py utilitários sem mecanismo reaproveitável que o plano já não cubra melhor. |
| 21 | [takakkawembitterment327/swiftlet](https://github.com/takakkawembitterment327/swiftlet) | descartar | É um runtime de inferência em Swift/MLX para Qwen no Apple Silicon (Metal, MoE, servidor OpenAI-compatible), não orquestração de agentes e em linguagem inútil ao zylos em Rust. |
| 22 | [talkstream/ru-text](https://github.com/talkstream/ru-text) | descartar | Repositório de skills/prompts de edição de texto em russo (Markdown + shell, sem código de agentes/orquestração), sem mecanismo reaproveitável ao zylos. |
| 23 | [talktoglow/glow-plugins](https://github.com/talktoglow/glow-plugins) | descartar | Não há código real: 8 arquivos, 0 bytes de código, apenas JSONs de manifesto, um SKILL.md vazio e .gitkeep — estrutura de plugin do Claude Code sem nenhuma implementação. |
| 24 | [taosdata/agent-skills](https://github.com/taosdata/agent-skills) | descartar | Skills em Markdown e scripts Python auxiliares específicos do produto TDengine IDMP; nada mecanicamente reaproveitável para o zylos. |
| 25 | [tars23364-bit/claude-memory](https://github.com/tars23364-bit/claude-memory) | descartar | Só um hook shell trivial que injeta 5 arquivos Markdown recentes no contexto do Claude Code, sem mecanismo novo que o plano já não cubra. |
| 26 | [tarunccet/pm-skills](https://github.com/tarunccet/pm-skills) | descartar | Biblioteca de skills em Markdown para gestão de produto com um servidor MCP que só lista/serves esses textos; nenhum mecanismo de orquestração ou execução reaproveitável para o zylos. |
| 27 | [tatertot365/claude-persona-plugin](https://github.com/tatertot365/claude-persona-plugin) | descartar | Plugin de personas para Claude Code: 44 dos 49 arquivos são Markdown (personas/referências) e os 8 scripts são greps regex genéricos em Python/Bash, sem nada que o plano do zylos já não cubra; sem licença. |
| 28 | [tauseef-cmyk/supply-chain-multi-orchestrator-ai-agent-plug-ins](https://github.com/tauseef-cmyk/supply-chain-multi-orchestrator-ai-agent-plug-ins) | descartar | Scripts Python de análise de supply chain com chamadas diretas à API da Claude/Tavily, sem mecanismo de orquestração reutilizável e sem sobreposição com o código Rust do zylos. |
| 29 | [tavily-ai/skills](https://github.com/tavily-ai/skills) | descartar | Pacote de skills em Markdown específico da API Tavily com plugins de empacotamento para outros agentes; quase sem código real e nada que o plano não cubra. |
| 30 | [tbhbooks/tbh-skill](https://github.com/tbhbooks/tbh-skill) | descartar | Repositório sem nenhum código real: só Markdown de skills/comandos para Claude (livros de programação) e dois JSON de plugin, nada reaproveitável para o zylos. |
| 31 | [techknowmad-labs/techknowmad-ai-skills](https://github.com/techknowmad-labs/techknowmad-ai-skills) | descartar | Repositório de skills em Markdown para Claude Code (instalador shell que cria symlinks), sem código Rust ou mecanismo reaproveitável ao zylos. |
| 32 | [techne-labs/oneconnecter-plugin](https://github.com/techne-labs/oneconnecter-plugin) | descartar | Repositório sem nenhum código real: apenas manifestos de plugin (plugin.json, .mcp.json), LICENSE e README, 0 KB de código em qualquer linguagem. |
| 33 | [techwolf-ai/ai-first-toolkit](https://github.com/techwolf-ai/ai-first-toolkit) | descartar | É um marketplace de plugins/skills para Claude Code e Antigravity (marketing, conteúdo, gestão de pessoas), em Python/TS/shell, sem motor de agentes nem nada reaproveitável para um projeto Rust de agentes. |
| 34 | [tejpalv/auto-harness](https://github.com/tejpalv/auto-harness) | descartar | Script Python de ~6 KB com um laço de chat OpenAI e uma ferramenta bash, sem sandbox nem governança; mecanismos equivalentes e superiores já estão no plano e no código do zylos. |
| 35 | [tejpalv/god-agent](https://github.com/tejpalv/god-agent) | descartar | Um único script Python (~6 KB) de agente com loop simples e hot-reload de mods via exec(), sem licença, sem testes e sem nada que o plano do zylos (Rust) já não cubra melhor. |
| 36 | [temporalio/claude-temporal-plugin](https://github.com/temporalio/claude-temporal-plugin) | descartar | Repositório de skills/documentação para o plugin Claude Code da Temporal: quase todo o conteúdo é Markdown de referência, sem biblioteca ou serviço reaproveitável; o único código real é um script bash de provisionamento de cloud. |
| 37 | [ten-framework/ten-framework](https://github.com/ten-framework/ten-framework) | descartar | Runtime multi linguagem (C/Go/Python) para agentes de voz/áudio em tempo real com grafos declarativos; arquitetura e domínio muito distantes do Rust do zylos, sem mecanismo aproveitável que o plano não cubra. |
| 38 | [terryso/autoqa-agent](https://github.com/terryso/autoqa-agent) | descartar | Projeto TypeScript de QA automatizado de navegador (testes E2E via Claude Agent SDK + Playwright), fora do escopo de agentes de IA genéricos do zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 39 | [theforeman/foreman](https://github.com/theforeman/foreman) | descartar | Foreman é um sistema Rails de provisionamento e ciclo de vida de servidores (compute resources via Fog), sem qualquer mecanismo de agentes de IA, orquestração de LLM ou gateway de modelos no código. |
| 40 | [theglitchking/aeon-flux](https://github.com/theglitchking/aeon-flux) | descartar | Não há código Rust nem mecanismo original: é apenas um plugin de Claude Code com 8 scripts bash triviais (arquivo de sinal em /tmp, append em markdown) e documentos markdown, sem nada que o plano já não cubra de forma mais robusta. |
| 41 | [theglitchking/mind-glaive](https://github.com/theglitchking/mind-glaive) | descartar | Plugin de docs/hooks para Claude Code em shell/JS/Python, com RAG 'placeholder' sem embeddings reais; quase tudo é Markdown e scripts que o plano do zylos já cobre com mais profundidade. |
| 42 | [thegreatcbh/ccbeep](https://github.com/thegreatcbh/ccbeep) | descartar | Scripts de notificação sonora (bipe) para hooks do Claude Code em shell/PowerShell; nada de Rust nem mecanismo reaproveitável ao zylos. |
| 43 | [theqmaks/crowdcast](https://github.com/theqmaks/crowdcast) | descartar | Sem nenhum código real: só markdown de skills/prompts para o Claude, sem licença e sem mecanismo executável reaproveitável. |
| 44 | [theqtcompanyrnd/agent-skills](https://github.com/theqtcompanyrnd/agent-skills) | descartar | Coleção de skills/prompts e linters específicos de Qt/QML (C++/QML, Figma, MCP de preview Qt), sem mecanismo de orquestração de agentes reaproveitável para um projeto Rust de agentes. |
| 45 | [thestack-ai/pulser](https://github.com/thestack-ai/pulser) | descartar | CLI TypeScript (não Rust) que diagnostica e conserta SKILL.md do Claude Code; mecanismo de linter/eval/baseline já coberto pelo plano do zylos (skills, F37.12; detector de simulação, F13.5; eval de RAG, F22.6). |
| 46 | [thetawavetechnologies/claude-plugin-pushnotifi](https://github.com/thetawavetechnologies/claude-plugin-pushnotifi) | descartar | Servidor MCP TypeScript de notificações push para um serviço externo (PushNotifi); mecanismos decentes (rate limit, idempotência, ack humano) mas sem relação com agentes Rust do zylos e já cobertos pelo plano. |
| 47 | [thewhyman/prompt-engineering-in-action](https://github.com/thewhyman/prompt-engineering-in-action) | descartar | Plugin de prompts/hooks para Claude Code em TypeScript/Shell (não Rust), sem mecanismo reaproveitável que o plano não cubra. |
| 48 | [thienanblog/awesome-ai-agent-skills](https://github.com/thienanblog/awesome-ai-agent-skills) | descartar | Repositório de curadoria de skills em Markdown/manifestos com scripts de sincronização de marketplace em Node/Python/Shell; não há mecanismo de agente, orquestração ou código Rust reaproveitável pelo zylos. |
| 49 | [thierryn/fire-flow](https://github.com/thierryn/fire-flow) | descartar | Não é código de agente em Rust: é um pacote de prompts Markdown (comandos/agentes/skills) para Claude Code, com scripts shell auxiliares; nada reaproveitável como mecanismo compilável. |
| 50 | [swarm-corporation/agentos](https://github.com/swarm-corporation/agentos) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### swih/mistral-mcp — garimpar

- Código: 136 arquivos, 72 KB; linguagens: ts 25 arq., mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões de design transferíveis para o F27A (servidor MCP completo do zylos): tabela única de famílias/perfis como fonte de verdade do catálogo, instrumentação de ferramentas na costura de registro, propagação de trace do MCP ao provedor, auditoria de uma linha sem conteúdo sensível, e comando de diagnóstico --doctor (espelha o 17.8/zylos-cli doutor). O código em si é TypeScript e acoplado ao SDK da Mistral, então nada é plugável direto.
- Já no plano: F27 (27.1–27.6 servidor MCP, transporte stdio em 27.2), 17.8 (zylos-cli doutor), 22.x (RAG); os mecanismos de observabilidade/auditoria complementam F14 (14.5, 14.6) mas a técnica da costura de registro não está listada explicitamente

✓ Servidor MCP com dois transportes (stdio padrão e Streamable HTTP com auth bearer opcional) e suporte simultâneo a duas eras de protocolo MCP criadas pela mesma função createServer — `src/index.ts` · `createServer`
✓ Tabela única de famílias de ferramentas (TOOL_FAMILIES) que define perfis (core/admin/workflows/self-hosted) e oculta automaticamente endpoints proprietários ao apontar MISTRAL_BASE_URL para um endpoint OpenAI-compatível (vLLM) — `src/profile.ts` · `TOOL_FAMILIES`
✓ Instrumentação na costura de registro: instrumentTools envolve registerTool para que toda ferramenta seja cronometrada, auditada e ligada a trace sem tocar os 41 pontos de chamada — `src/observability.ts` · `instrumentTools`
✓ Propagação de W3C Trace Context do _meta do MCP até as chamadas HTTP de saída via AsyncLocalStorage e hook beforeRequest — `src/observability.ts` · `tracingHttpClient`
✓ Auditoria de uma linha JSON por chamada de ferramenta no stderr, sem conteúdo de usuário, silenciável por MISTRAL_MCP_AUDIT=off — `src/observability.ts` · `auditLog`
✓ Comando --doctor que gera relatório de configuração local sem iniciar transporte nem chamar API — `src/diagnostics.ts` · `configurationReport`
✓ Esquema de modelo como string livre em vez de enum fechado, com lista curada na descrição, para não rejeitar identificadores de endpoints self-hosted — `src/models.ts` · `modelSchema`
✓ Recursos MCP mistral://capabilities e mistral://models projetados da mesma tabela de perfis e do catálogo vivo GET /v1/models com degradação graciosa — `src/resources.ts` · `registerMistralResources`

### synkraai/aiox-core — garimpar

- Código: 3022 arquivos, 96 KB; linguagens: js 705 arq., py 25 arq., sh 19 arq., cjs 15 arq., jsx 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O merger por tipo de arquivo (env/markdown seções/YAML) que preserva customizações do usuário durante atualização serviria ao item 20.6 (atualização coordenada) e ao instalador do desktop (F19). O validador pós-instalação em fases também é um padrão aproveitável para o `zylos-cli doutor` (17.8). O resto é framework JS/Node concorrente sem valor direto para o núcleo Rust.
- Já no plano: 20.6, 17.8, F19 (assistente inicial); o mecanismo de merge preservando customizações não está coberto

✓ CLI 'edmcp' gerencia servidores MCP no Docker Gateway: verifica Docker, lista MCPs ativos, adiciona/removendo via `docker mcp server enable/disable` com fallback a contêineres — `packages/aiox-install/src/edmcp/index.js` · `addMcp`
✓ Atualizador que compara versão instalada com o registry npm, detecta breaking changes e preserva customizações do usuário comparando hashes de arquivos — `packages/installer/src/updater/index.js` · `AIOXUpdater`
✓ Módulo de merge inteligente com estratégias por extensão (.env por chave, markdown por seções com marcadores gerenciados, YAML deep-merge target-wins) para não sobrescrever arquivos do usuário — `packages/installer/src/merger/strategies/index.js` · `getMergeStrategy`
✓ Assistente interativo de instalação com i18n (en/pt/es), idempotência de perfil/idioma e escrita de preferências no settings.json do Claude Code — `packages/installer/src/wizard/index.js` · `runWizard`
✓ Validação pós-instalação em fases (estrutura de arquivos, configs, saúde de MCPs, dependências) agregando erros e warnings com status geral — `packages/installer/src/wizard/validation/index.js` · `validateInstallation`
✗ Árvore core extensa e real de orquestração em JS (master-orchestrator, wave-executor, condition-evaluator, ssrf-guard, permission-mode), mas os trechos fornecidos cobrem só o instalador — `.aiox-core/core/orchestration/master-orchestrator.js` · `ElicitationEngine`

### tacyan/zaivern-code — garimpar

- Código: 540 arquivos, 418 KB; linguagens: rs 315 arq., sh 28 arq., ps1 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de contexto (src/context) é o achado mais aproveitável: podagem determinística de leitura/grep/JSON antes do provedor, complementando o item 35.8 com mecânica pronta. O CleanupTracker do chat_bridge e o par instance.json+X-Token (descoberta e controle da instância viva pelo CLI) são padrões pequenos e reutilizáveis; os subcomandos region/mesh/negotiate valem leitura para o 34.3.
- Já no plano: F37 (37.1, 37.4, 37.13, 37.15, 37.16, 37.21), 34.3, 34.10, 34.11, 32.10, 35.8, 27B/27A; o motor de contexto e o par CLI→instância viva não estão cobertos diretamente

✓ Motor de contexto que reduz informação antes de passar ao agente, com modos auto/slim/outline/raw, podagem de JSON/JSONC, contagem de tokens e estatísticas de redução — tudo em código local, sem rede — `src/context/cli.rs` · `ContextEngine`
✓ CLI que fala HTTP/1.1 cru por TCP com a instância GUI em execução, autenticada por cabeçalho X-Token, usando ~/.zaivern/instance.json para descoberta e verificação de pid vivo — `src/cli.rs` · `read_instance_file_in`
✓ Servidor MCP de ponte com Docker que executa tarefas em contêiner com rastreio de limpeza: CleanupTracker registra/rejeita/remove recursos e a saída falha se a limpeza não foi confirmada — `src/chat_bridge/mod.rs` · `CleanupTracker`
✓ Setup gerenciado de túnel MCP seguro (ChatGPT bridge) com doctor/preflight, verificação de identidade de imagem por digest, cofre de segredo runtime e travas de operação — `src/chatgpt/mod.rs` · `preflight`
✓ Subcomandos de coordenação de agentes: mesh estilo Erlang, negociação de responsabilidades, merge-driver do git, merge train (train/split) e prova de conflito-zero (czero) — `src/cli.rs` · `is_cli_subcommand`
✓ Painel de problemas LSP com filtragem/agrupamento por pure functions (filter_problems, group_problems), ícones por severidade e quick-fix — `src/app/mod.rs` · `group_problems`
✓ Multiplexação CLI/GUI: zai só vira CLI se o primeiro argumento for subcomando conhecido; senão trata como workspace e abre o editor egui, com gerenciador de multiworkspaces na inicialização — `src/main.rs` · `try_run_cli`
✗ Sistema de plugins como scripts de shell + plugin.toml (worktrees paralelos, diff-review, tasks de PR/issue, remote-host, element-capture), carregados pelo comando zai plugin — `assets/plugins/worktrees/plugin.toml` · `plugin.toml`

### temporalio/temporal — garimpar

- Código: 4373 arquivos, 68 KB; linguagens: go 2061 arq., sh 27 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria pouco como código (Go, escala de datacenter, MIT). As ideias aproveitáveis: config dinâmica com precedência por escopo (encaixa no F16 cotas/tenant e no F14), verificação de política de dependências por branch (reforça F13.9/F35.11) e a ideia de chave de roteamento/idempotência derivada de anotações de request (relacionada ao 35.1/32.4).
- Já no plano: parcial: durabilidade de execução já coberta por zylos-task-durability e F26.5; orchestration por fluxos já em F21/F31; não há fase cobrindo um motor de workflow distribuído dedicado (nem deveria)

✓ CLI do servidor sobe serviços selecionáveis (frontend, history, matching) com flags de config, autorizador e claim/audience mapper — `cmd/server/main.go` · `buildCLI`
✓ Política de dependências por tipo de branch (release/* exige semver tagged; cloud/* aceita pseudo-versão apontando para tag; main exige commit no branch padrão), verificada via git ls-remote — `cmd/tools/check-dependencies/main.go` · `validateCloudBranch`
✓ Geração de código de interceptadores gRPC que extraem workflow_id/run_id/task_token/activity_id/operation_id de mensagens de request por reflexão recursiva — `cmd/tools/genrpcserverinterceptors/main.go` · `workflowTagGetters`
✓ Geração de wrappers de cliente com balanceamento entre partições de task queue e timeouts distintos para long poll / sync de estado entre clusters — `cmd/tools/genrpcwrappers/main.go` · `loadBalancedMethod`
✓ Config dinâmica com precedência tipada (Global, Namespace, TaskQueue, ShardID, TaskType, Destination, ChasmTaskType) gerada por template de código — `cmd/tools/gendynamicconfig/main.go` · `dynamicConfigData`
✓ Extração automática de chave de roteamento (temporal-resource-id) de anotações em protos, convertendo caminho de campo em cadeia de getters Go — `cmd/tools/genroutingkeyextractor/main.go` · `methodEntryFromDescriptor`
✗ Framework CHASM interno de componentes (engine, fields, interceptors, statemachine, flowcontrol com controle de concorrência) para modelar estados de execução como componentes persistidos — `chasm/lib/flowcontrol/concurrency/component.go` · `handler`

### tencentcloud/tencentdb-agent-memory — garimpar

- Código: 1304 arquivos, 130 KB; linguagens: ts 912 arq., tsx 95 arq., sh 36 arq., py 22 arq., mjs 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para a memória em camadas do 34.20/F22: gravação bruta (L0), extração com dedup (L1), blocos temáticos (L2) e persona/resumo (L3), com recall injetado no before_prompt_build e captura condicionada a turno bem-sucedido. Também vale a ideia de bridge que injeta identidade do usuário nas chamadas de memória feitas pelo LLM e o health degradado para modo multi-réplica (F26.5).
- Já no plano: F22 (22.1-22.5, 22.8), 34.20, 35.6, 35.8, 32.6, F26 (26.5)

✓ Sistema de memória em quatro camadas (L0 gravação local de conversa em JSONL, L1 extração estruturada com dedup por LLM, L2 blocos de cena, L3 persona) exposto como plugin do OpenClaw — `MemoryCore/index.ts` · `register`
✓ Núcleo de memória host-neutro separado do plugin, com hooks de captura automática em agent_end e recall em before_prompt_build — `MemoryCore/index.ts` · `TdaiCore`
✓ Cliente do gateway de memória com isolamento obrigatório team/agent/user (com withIsolation por sessão) e ferramentas tdai_memory_search e tdai_conversation_search — `MemoryCore/openclaw-plugin/index.ts` · `MemoryClient`
✓ Hooks performRecall/performCapture que fatiam mensagens novas por cursor de timestamp e pulam captura quando o agente falhou — `MemoryCore/openclaw-plugin/index.ts` · `performCapture`
✓ Gateway de conhecimento com wiki, code-graph, auto-sync, credenciais por fonte e telemetria ClickHouse sob prefixo /v3 com Bearer fail-closed — `MemoryKnowledge/src/server.ts` · `createKnowledgeModule`
✓ Proxy LLM entre clientes e provedores com pipelines Anthropic/OpenAI/Codex, cost-guard, rate limit TPM/QPM e bridge de memória/skill que injeta identidade nas chamadas do LLM — `MemoryProxy/src/server.ts` · `runAnthropicPipeline`
✓ Encerramento gracioso que drena writes L0 pendentes antes de derrubar langfuse/clickhouse/log — `MemoryProxy/src/index.ts` · `gracefulShutdown`
✓ Health check multinode que retorna 503 e degraded=true quando o backend de storage COS degrada para storage processo-local, evitando nós escrevendo memórias em bancos diferentes — `MemoryProxy/src/server.ts` · `getEffectiveBackend`

### thearchitectit/agent-guardrails-template — garimpar

- Código: 1894 arquivos, 151 KB; linguagens: go 241 arq., py 55 arq., ts 43 arq., sh 25 arq., js 21 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: O zylos já cobre a maior parte (14.x, 32.1, 32.2, 32.8, 35.1, 35.4, 35.7). O garimpo vale para detalhes de implementação: falha fechada em config de política inutilizável no arranque, hot-reload de blocklists sem desarmar o motor, tokens canário contra injeção, e o modelo de registry de credenciais com revogação propagada em runtime (conversar com 16.5 e 35.4).
- Já no plano: F14 (14.3, 14.5, 14.7), F16 (16.5, 16.8), F35 (35.1, 35.4, 35.7), F32 (32.1, 32.8)

✓ Motor de guardrails que compõe pipeline de detecção de injeção (L1 blocos de padrões, L3 classificador semântico opcional), filtro de conteúdo e sandbox numa única entrada Evaluate — `mcp-server/internal/guardrails/engine.go` · `Engine.Evaluate`
✓ Assinatura Ed25519 de evidências por instância, com envelope canônico verificável por produto par, declarada no servidor MCP — `mcp-server/internal/mcp/server.go` · `evidenceSigner`
✓ Pipeline de injeção configurável por YAML que falha fechado no arranque quando o arquivo está inutilizável, e camada L3 ausente não passa como 'seguro' — `mcp-server/cmd/server/main.go` · `LoadInjectionConfigFromYAML`
✓ CLI de ciclo de vida de credenciais (emissão, revogação, listagem) com segredo em arquivo 0600, validade máxima de 90 dias e registro compartilhado com revogação em runtime — `mcp-server/cmd/credctl/main.go` · `runIssue`
✓ Extensão de agente TypeScript com 20+ ferramentas de guarda: leitura antes de edição, escopo, três strikes, verificação de parada, lista de permissões de comandos perigosos e tokens canário de injeção — `pi-extension/index.ts` · `CanaryTokenManager`
✓ CLI Go de gestão de equipes que delega a um script Python (team_manager.py), com comandos de fase, auditoria e backup — `cmd/team-cli/main.go` · `runTeamManager`
✓ Filtro de conteúdo com direção (entrada/saída) e modo streaming com curto-circuito em decisão de bloqueio — `mcp-server/internal/guardrails/engine.go` · `ClassifyContentStream`
✗ Hooks de execução pré/pós para Claude Code e regras preventivas em JSON (padrões, semânticas, extraídas) no diretório do repositório — `.claude/hooks/pre-execution.sh` · `pre-execution`

### theglitchking/persistent-planning — garimpar

- Código: 191 arquivos, 47 KB; linguagens: sh 14 arq., py 5 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de fases de fechamento obrigatórias (cleanup antes de validação, validação e passada de documentação como portão de conclusão) pode enriquecer o portão do item 34.18 e a criação de skills do 37.12. O padrão de detecção/reparo de drift com versionamento e anti-replay por versão complementa 35.4 e 32.9. Nada além disso: é tooling de plugin para Claude Code, não código de agente/orquestração reutilizável em Rust.
- Já no plano: 34.18, 34.19, 34.20, 35.4, 32.9, 37.2, 37.12

✓ Cria estrutura .planning/ por tarefa com task_plan.md e notes.md, e semeia regras em .claude/rules/ — `scripts/init-planning.sh` · `task_name_to_slug`
✓ Cria 'atoms' como unidades de hand-off para subagentes com sequência auto-atribuída e transições ready→in_progress→done — `scripts/init-atom.sh` · `planning_render_and_log`
✓ Scaffolfa três tarefas de fechamento obrigatórias (cleanup, validação por testes, passada de documentação) com mandatory: true que o plan-status.sh usa como portão — `scripts/init-phase.sh` · `scaffold_closer`
✓ Arquiva planos completos em .planning/.archive/, removendo do índice do git e carimbando status: archived no frontmatter — `scripts/archive-plan.sh` · `stamp_archived`
✓ Detecta modo sm/lg contando autores git distintos nos últimos 90 dias, com override persistente em workspace.json — `scripts/detect-mode.sh` · `MODE_FROM_JSON`
✓ Hook de SessionStart que avisa e repara skill directory 'driftada' (cópia v1 congelada em vez de symlink), com reparo uma vez por versão do plugin — `hooks/session-start.js` · `autoRepair`
✓ CLI commander que localiza o linker em múltiplos candidatos e recusa sair com código 0 após não-op (lição do issue #10) — `bin/persistent-planning.js` · `linkerCandidates`
✓ Intercepta a única resposta JSON do runtime de SessionStart para mesclar avisos no mesmo payload, falhando de forma aberta — `hooks/session-start.js` · `emitNoticeOnly`

### thewinci/local-rag — garimpar

- Código: 360 arquivos, 156 KB; linguagens: ts 146 arq., sh 4 arq., py 3 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de mecanismos para o F22 além do básico planejado: grafo de símbolos para busca de código e 'affected', re-rank de chunks folha com knobs medidos, guardas de compatibilidade de modelo de embedding no índice, lock de índice entre CLI e servidor, e o conjunto de métricas do ContextBench para o eval de 200 perguntas (22.6). O ast de chunking multi-linguagem e o modo MCP stdio também ilustram itens 27.2 e 37.18.
- Já no plano: F22 (22.1-22.8) cobre embeddings locais, sqlite-vec, busca híbrida/RRF e eval; F34.20 (memória em três camadas) e F27.2 (MCP stdio) tangem partes. Grafo de símbolos, re-rank leafOnly, locking de índice e ContextBench não estão cobertos — candidatos a itens F39.

✓ Busca híbrida BM25+vetor com fusão RRF e re-rank de chunks com parâmetros medidos (chunkParentBoost, chunkRelCutoff, chunkSteepSkip) e modo leafOnly que devolve chunks em nível de função a custo de token menor — `src/config/index.ts` · `RagConfigSchema`
✓ Grafo de símbolos no SQLite: tabela symbol_refs com resolução de refs para exports de outros arquivos, incluindo imports com alias e imports de namespace, com fallback FTS para refs não resolvidas — `src/db/graph.ts` · `resolveSymbolRefs`
✓ Descoberta de pontos de entrada estrutural e rastreamento de chamadas (call graph) juntando refs de chunks filhos e helpers privados do módulo — `src/db/graph.ts` · `getCalleeRefsForExport`
✓ Servidor MCP em stdio com pool de conexões de banco por diretório, eviction LRU com cap de 8 DBs e attach query-only de repositórios conectados (consulta cross-repo sem risco de corrupção do índice alheio) — `src/server/index.ts` · `getDB`
✓ Guardas de integridade do índice: SCHEMA_VERSION em PRAGMA user_version e verificação de compatibilidade de modelo/dim/pooling/dtype de embedding antes de abrir o banco, evitando busca silenciosamente errada — `src/db/index.ts` · `assertEmbeddingModelCompatible`
✓ Lock de índice entre processos (CLI vs servidor) e watchdog de morte do pai (detecta reparenting a PID 1 e solta o lock de índice órfão) — `src/server/index.ts` · `ppidWatchdog`
✓ Indexação incremental de histórico de commits do git com cursor de resume explícito gravado em meta (git_resume_head), evitando caminhos errados com rebase/clock skew — `src/db/index.ts` · `getGitResumePoint`
✓ Framework de avaliação ContextBench extenso (recall, MRR, custo, vazamento, fusão, grafo, top-k) com benchmarks reutilizáveis por conjunto de consultas — `benchmarks/contextbench/cb-score.ts` · `cb-score`

### suxrobgm/jobpilot — descartar

- Código: 1357 arquivos, 16 KB; linguagens: ts 496 arq., tsx 436 arq., cs 64 arq., js 9 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo a ideia de heartbeat/expiração de execução e de 'steer' em sessão viva, já coberta pelo plano; o código é TypeScript de produto de emprego, incompatível com o objetivo Rust do zylos.
- Já no plano: heartbeat/expiração e fila durável em 34.10; eventos de fora entrando na execução em andamento em 37.19; contabilidade de tokens por execução em 25.2/35.2

✓ API Elysia monolítica que monta dezenas de controladores de domínio de recrutamento (jobs, resumes, upwork, email), não um gateway de modelos nem orquestração de agentes — `apps/api/src/app.ts` · `pilotRunsController`
✓ Contratos Zod de 'pilot run' com outcomes done/failed/cancelled/expired, heartbeat e expiração de execução — `packages/contracts/src/pilot/run.ts` · `pilotRunSchema`
✓ Mecanismo de 'steer' que digita uma linha de texto na sessão em execução e reporta uso de tokens por modelo (input/output/cache) do host — `packages/contracts/src/pilot/run.ts` · `steerPilotRunSchema`
✓ Cliente de API tipado via Eden Treaty derivado do tipo do app Elysia, específico do ecossistema Bun/Elysia — `packages/api-client/src/index.ts` · `createApiClient`
✓ Runner de seeders com registro nomeado, --only e seeders opt-in; utilitário de banco, não de agentes — `apps/api/prisma/seed/index.ts` · `seedJobBoards`
✓ Agentes definidos como TOML (.codex/agents/job-applier.toml etc.) para o ecossistema Codex, sem código de orquestração próprio visível nos trechos — `.codex/agents/job-researcher.toml` · `job-researcher`
✗ Gerador de contratos Zod apenas reexportando módulos de domínio de pilotagem de vagas (answers, job-alerts, thread) — `packages/contracts/src/pilot/index.ts` · `pilotRunOutcomeSchema`

### svmnikhil/agent-discovery — descartar

- Código: 85 arquivos, 59 KB; linguagens: ts 18 arq., mjs 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é um diretório/catálogo de agentes de terceiros para o ecossistema Claude Code/Copilot com proposta de 'time de agentes' via Flink. O zylos já tem servidor e cliente MCP próprios (F27), skills (37.12) e subagentes declarados (37.13); a ideia de recomendar agentes prontos conflita com o modelo de skills/ferramentas do zylos.
- Já no plano: 27.1-27.28 (MCP/ACP), 37.12-37.13 (skills e subagentes) já cobrem e superam o que há aqui

✓ Servidor MCP stdio expõe ferramentas search_agents, recommend, get_agent_details, download_agent e catalog_info sobre um catálogo SQLite embutido — `src/mcp-server.ts` · `McpServer`
✓ Busca do catálogo usa tokenização e pontuação BM25-like em nível de aplicação (sem FTS5) via sql.js WASM, com deduplicação por similaridade de Jaccard — `src/catalog.ts` · `relevanceScore`
✓ Parser mínimo de apm.yml extrai dependencies.apm e preserva bloco dependencies.mcp sem depender de biblioteca YAML — `src/apm-parser.ts` · `parseApmYml`
✓ Servidor MCP HTTP com transporte Streamable HTTP, autenticação Bearer via MCP_BEARER_TOKEN e rota /healthz — `src/mcp-http-server.ts` · `requireBearer`
✓ Ferramenta propose_team_change grava artefatos de proposta (apm.yml.proposed, apm.yml.diff, AGENTS.md.proposed, summary.json) em diretório por eval_id — `src/proposals.ts` · `writeProposal`
✓ Converte agentes .agent.md do awesome-copilot para o formato nativo de subagente do Claude Code (frontmatter name/description/tools) — `src/converter.ts` · `convertToClaudeSubagent`
✓ Mapa de categorias de dor (auth, testing, security, performance, database) para pacotes de consultas de catálogo — `src/categories.ts` · `CATEGORY_QUERIES`
✓ download_agent baixa conteúdo de raw.githubusercontent.com e instala em .claude/agents, .claude/skills ou .github/instructions conforme o tipo — `src/mcp-server.ts` · `download_agent`

### swati-cm/codeminder-agent-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório contém apenas 3 arquivos, todos documentação/manifesto, sem nenhuma linguagem de programação detectada — `.claude-plugin/plugin.json` · `plugin`
✓ Estrutura é plugin de Claude (pasta .claude-plugin), não biblioteca Rust reutilizável — `.claude-plugin/plugin.json` · `plugin`
✗ Conteúdo é skill em Markdown para Claude, sem implementação executável — `skills/codeminder/SKILLS.md` · `SKILLS`
✗ README é o único documento descritivo do projeto, sem código citado — `README.md` · `README`
✗ Sem arquivo de licença no repositório — `README.md` · `README`

### swati-cm/fashion-agent-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição de agente é apenas prompt em Markdown, sem implementação — `agents/fashion-agent.md` · `fashion-agent`
✓ Skills são instruções textuais de domínio de moda (negociação), não mecanismos executáveis — `skills/negotiation.md` · `negotiation`
✗ A árvore tem 7 arquivos, todos Markdown/JSON, sem nenhum arquivo de código (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de recomendação de look é documento, não função — `skills/outfit-recommendation.md` · `outfit-recommendation`
✗ Skill de busca de produto é documento, sem integração de código — `skills/product-search.md` · `product-search`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### sylphai-inc/adal-cli — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só HTML de hackathon, assets e READMEs; nenhuma linguagem de programação com bytes de código — `README.md` · `README`
✓ Workflows de CI existem apenas para publicar páginas, não para build/teste de nenhum projeto — `.github/workflows/pages.yml` · `pages`
✗ Nenhum arquivo de código central com trechos: a seção de trechos indica explicitamente que nenhum arquivo de código foi encontrado — `hackathon/index.html` · `index.html`
✗ Segunda landing page de hackathon, também sem código fonte executável — `hackathon-moonlight/index.html` · `index.html`
✗ Assets são imagens e vídeos de divulgação, não artefatos de código — `assets/adal-text-logo.png` · `adal-text-logo`

### sym-bot/sym-mesh-channel — descartar

- Código: 80 arquivos, 168 KB; linguagens: js 20 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é JavaScript/Node acoplado ao ecossistema Claude Code e ao SDK sym de malha P2P, não um mecanismo reaproveitável em Rust. As ideias (filtro de injeção na entrada, quarentena de conteúdo de peer, allowlist por chave) já aparecem no plano (F14.7 egress/shield, F35.4/F35.7, F27 MCP).
- Já no plano: F14.7, F27.1-27.6, F35.4, F35.7

✓ Servidor MCP em Node que conecta sessões Claude Code a uma malha P2P ('SYM mesh') via SDK @modelcontextprotocol e SDK próprio sym-bot/sym, com modos node e interior — `server.js` · `buildNode`
✓ Política de entrega com padrões de prompt-injection, limite de payload, allowlist por fingerprint de chave e rate limit que decide o que chega ao modelo — `delivery-policy.js` · `createDeliveryPolicy`
✓ Guarda receptor-side que detecta termos que tripam classificadores de política e coloca entregas em quarentena mostrando só metadados — `classifier-risk.js` · `scanClassifierRisk`
✓ Host interior que submete rascunhos assinados pelo nó via socket Unix com capability por missão — `interior-host.js` · `InteriorHost`
✓ Identidade de nó com nodeId UUID pinado a chave e rejeição de nomes inválidos/reservados do Windows — `identity.js` · `nodeNameProblem`
✓ Localizador robusto do binário claude, lendo PATH do registro do Windows e detectando shims npm quebrados — `claude-bin.js` · `resolveClaude`
✓ Relatório de resultado de emissão com dedup por conteúdo e recusas de assinatura mapeadas — `channel-delivery.js` · `emitOutcome`

### synkraai/aios-core — descartar

- Código: 3022 arquivos, 96 KB; linguagens: js 705 arq., py 25 arq., sh 19 arq., cjs 15 arq., jsx 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (MCP servidor/cliente), F14/F26 (governança e guardas), F19/F20 (CLI/daemon), F31 (coordenador de agentes)

✓ CLI com comandos de gerenciamento de servidores MCP via Docker Gateway (listar/adicionar/remover com docker mcp server enable), não uma implementação MCP própria — `packages/aiox-install/src/edmcp/index.js` · `addMcp`
✓ Wizard interativo de instalação (inquirer) que escreve configs de IDE e settings.json do Claude Code, não um runtime de agentes — `packages/installer/src/wizard/index.js` · `runWizard`
✓ Sistema de atualização via npm registry com detecção de customização por hash de arquivo — `packages/installer/src/updater/index.js` · `AIOXUpdater`
✓ Merge de arquivos de configuração por estratégia (.env, .md, .yaml) durante instalação — `packages/installer/src/merger/strategies/index.js` · `getMergeStrategy`
✓ Validação pós-instalação (estrutura de arquivos, configs, saúde de MCPs, dependências) — `packages/installer/src/wizard/validation/index.js` · `validateInstallation`
✓ Orquestração de epics/stories em JS com gates e executores acoplados a workflows de documento (BMAD-style), não a um gateway de modelos — `.aiox-core/core/orchestration/master-orchestrator.js` · `master-orchestrator`
✓ Guardas de permissão com testes (path, prompt, SSRF) em JavaScript, paralelos ao que o zylos já planeja em Rust — `.aiox-core/core/permissions/ssrf-guard.js` · `ssrf-guard`

### synthflowai/anthropicplugin — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill de agente seguro descrita em Markdown, sem código que imponha qualquer controle — `plugins/synthflow/skills/safe-agent-change/SKILL.md` · `safe-agent-change`
✓ Skill de teste de regressão é documento de instruções, sem fixtures ou testes executáveis — `plugins/synthflow/skills/regression-test/SKILL.md` · `regression-test`
✗ O repositório é um plugin do marketplace do Claude com apenas JSON de manifesto, ícone e documentos Markdown; nenhuma linguagem de programação aparece nas estatísticas — `plugins/synthflow/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP apenas como arquivo de configuração declarativa, sem implementação de servidor — `plugins/synthflow/.mcp.json` · `.mcp.json`
✗ Skill de revisão de prompts composta só de referências textuais (checklists, templates), sem lógica executável — `plugins/synthflow/skills/prompt-review/references/review-checklists.md` · `review-checklists.md`
✗ Nenhum trecho de código central foi encontrado no resumo ('nenhum arquivo de código encontrado') — `README.md` · `README.md`

### syx-labs/pdf-forge — descartar

- Código: 208 arquivos, 49 KB; linguagens: ts 57 arq., sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript para gerar relatórios PDF/apresentações, não agente/orquestração. No máximo, a disciplina de validação de manifestos e o bloqueio de rede no renderer são inspirações pontuais, mas o plano já tem equivalentes (egress, skills, MCP).
- Já no plano: não (parcialmente coberto por 27.1/27A, 37.12 e 34.8, todos com implementação própria em Rust)

✓ Implementa um servidor MCP com ferramenta compose_pdf que valida manifestos com Zod e compõe PDFs — `src/mcp/server.ts` · `createServer`
✓ Renderiza HTML em PNG/PDF via navegador headless Chromium (Playwright), com guarda de overflow e bloqueio de rede — `src/core/renderer.ts` · `renderPages`
✓ Funde imagens PNG e PDFs em um único PDF com pdf-lib, preservando proporção — `src/core/merger.ts` · `mergePages`
✓ Valida componentes, formatos e temas contra um registro tipado antes de compor o documento — `src/mcp/server.ts` · `validateManifestAgainstRegistry`
✓ Registra provedores de dados (static-json, deepsql) com limites de linhas/colunas/bytes — `src/core/effective-config.ts` · `inspectEffectiveConfig`
✓ Localiza e valida a raiz do pacote via sentinelas antes de executar — `src/core/package-root.ts` · `discoverPackageRoot`
✓ Tem conjunto de regras de lint próprio contra código de baixa qualidade — `tools/oxlint/anti-slop/index.ts` · `antiSlopPlugin`
✓ Define tamanhos de slide PPTX a partir das dimensões de PNG, com presets e tolerância — `src/core/image-size.ts` · `pickPptxAspect`

### szehon-ho/spark — descartar

- Código: 27470 arquivos, 235 KB; linguagens: scala 3333 arq., java 871 arq., py 418 arq., sh 46 arq., c 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que roda pipelines declarados em YAML com spec de pipeline (nome, storage, libraries glob) para o Spark Connect — `python/pyspark/pipelines/cli.py` · `PipelineSpec`
✓ Cliente gRPC do Spark Connect com política de timeouts por RPC e canais seguros/inseguros — `python/pyspark/sql/connect/client/core.py` · `SparkConnectClient`
✓ Abstração de grafo distribuído sobre RDDs com persist/checkpoint/partitionBy — `graphx/src/main/scala/org/apache/spark/graphx/Graph.scala` · `Graph`
✓ Store KV abstrata com implementações LevelDB e RocksDB para metadados internos — `common/kvstore/src/main/java/org/apache/spark/util/kvstore/KVStore.java` · `KVStore`
✓ Plotting de DataFrame PySpark com backends (plotly) e amostragem — `python/pyspark/sql/plot/core.py` · `PySparkPlotAccessor`
✓ Lançador de processos JVM para spark-submit/spark-shell — `launcher/src/main/java/org/apache/spark/launcher/Main.java` · `Main`
✓ Motor de plot para pandas-on-Spark com cálculo de histograma distribuído via SQL — `python/pyspark/pandas/plot/core.py` · `HistogramPlotBase`

### t0mtaylor/peepshow — descartar

- Código: 221 arquivos, 7 KB; linguagens: cjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de início de sessão apenas verifica se o statusline do peepshow está configurado no settings.json do Claude Code e, se não, emite um lembrete para o modelo instalar; silencioso em caso de erro — `hooks/peepshow-session-start.cjs` · `settingsPath`
✓ Script de statusline imprime um badge colorido [PEEPSHOW] com contagem de sinks de sinks.json e status de execução lido de um arquivo, rejeitando symlinks — `hooks/peepshow-statusline.sh` · `SINK_SUFFIX`
✓ Hook de prompt do usuário detecta caminhos de vídeo/imagem animada no texto e injeta hookSpecificOutput com additionalContext pedindo ao Claude rodar /peepshow:slides — `hooks/peepshow-user-prompt.cjs` · `findMediaPaths`
✓ Conjunto de extensões de vídeo reconhecidas via ffmpeg (mp4, mov, mkv, webm etc.) e animadas (gif, apng) — `hooks/peepshow-user-prompt.cjs` · `VIDEO_EXTS`
✓ Regex para capturar caminhos de arquivo absolutos/relativos/Windows em prompts, parando em whitespace e pontuação — `hooks/peepshow-user-prompt.cjs` · `PATH_RE`
✗ O resto do repositório (221 arquivos) é catálogo de documentação: ~100 páginas de sinks (Notion, Slack, pgvector...) e GIFs de demonstração, sem implementação desses sinks no código — `docs/sinks/README.md` · `docs/sinks/README.md`

### tabers77/claude_experiments — descartar

- Código: 101 arquivos, 36 KB; linguagens: py 12 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: a ideia de cache de testes por SHA e hooks de contexto sensível poderia inspirar itens de F13/F14, mas o plano já cobre rastro, evidências e gates com mecanismo próprio; o código é Python/CLI específico do Claude Code e misturado com material de estudo.
- Já no plano: F13.5/F13.9 (detectar simulados, cargo deny), F14 (governança, livro de evidências, hooks do laço — 37.3), F37.12 (skills com carregamento progressivo) já cobrem o que há de aproveitável

✓ Plugin pytest que deseleciona testes já aprovados no mesmo commit SHA e grava resultados em JSON versionado por commit — `scripts/pytest_test_cache.py` · `TestCachePlugin`
✓ Auxiliar CLI que analisa JUnit XML, valida árvore limpa e mescla resultados por SHA no repositório alvo — `scripts/test_cache.py` · `parse_junit`
✓ Hook PreToolUse que injeta additionalContext com orientações quando o agente edita arquivos sensíveis (auth, segredos, migrações) — `scripts/sensitive-file-hook.py` · `PATTERNS`
✓ Hook UserPromptSubmit que casa o prompt do usuário contra regras em skill-rules.json e sugere skills relevantes — `scripts/skill-activation-hook.py` · `match_prompt`
✓ Action semanal que escaneia o repositório, autentica no Azure Key Vault e chama Azure OpenAI para gerar relatórios de upgrade e estratégia — `scripts/quality-action/run_analysis.py` · `scan_repo`
✓ Validação de skills no início de sessão: confere frontmatter YAML, nomes com hífen e contabiliza SKILL.md — `scripts/session-start-hook.py` · `validate_skills`
✓ A maior parte do conteúdo é documentação/templates de skills em Markdown (36 skills SKILL.md, pouquíssimo código executável) — `skills/smart-test-selection/SKILL.md` · `SKILL.md`

### takakkawembitterment327/swiftlet — descartar

- Código: 58 arquivos, 80 KB; linguagens: swift 17 arq., py 8 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Swift/MLX para Apple Silicon, enquanto o zylos é Rust multiplataforma com Windows em primeiro lugar. O conceito de servidor local OpenAI-compatible em loopback já é coberto pelo plano (F28A: Ollama, llama.cpp, vLLM) e o F27.13 já cobre modelos locais como cérebro.
- Já no plano: 28.5, 28.6, 27.13 (F28 provedores locais)

✓ Implementa runtime de inferência CPU e Metal para modelos Qwen com streaming de experts MoE via cache limitado em SSD — `Sources/SwiftletCLI/main.swift` · `QwenMetalModel`
✓ Servidor HTTP loopback compatível com OpenAI Chat Completions com streaming SSE via swift-nio, sem autenticação, restrito a 127.0.0.1 — `Sources/SwiftletServer/main.swift` · `handleChat`
✓ CLI com verificação teacher-forcing do forward contra fixtures gerados por MLX — `Sources/SwiftletCLI/main.swift` · `runVerify`
✓ Instalador streaming que baixa checkpoints do HuggingFace/R2 direto para contêiner .qpack, retomável — `Sources/SwiftletRepack/main.swift` · `StreamingInstaller`
✓ Sessão de chat multi-turno com template, cache de conversa e métricas de TTFT/tok por segundo — `Sources/SwiftletCLI/main.swift` · `SwiftletSession`
✓ Kernel Metal de atenção linear gated delta net com referência ops para validação — `references/gated_delta.py` · `gated_delta_kernel`
✗ Núcleo de testes com fixtures de modelos minúsculos cobrindo forward, decode incremental e kernels Metal — `Tests/SwiftletCoreTests/IncrementalDecodeTests.swift` · `FixtureForwardTests`

### talkstream/ru-text — descartar

- Código: 160 arquivos, 104 KB; linguagens: sh 16 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O produto é um corpus de regras editoriais em Markdown empacotado como skills para hosts de agentes, não código de agente — `skills/ru-text/SKILL.md` · `SKILL.md`
✓ Scripts shell verificam integridade do corpus contra um contrato com um serviço MCP pago, via hashes SHA-256 de seções — `tools/check-frozen.sh` · `check-frozen`
✓ Gate que impede identificadores do contorno privado no repositório público com lista de padrões regex — `tools/check-private.sh` · `check-private`
✓ Verificação de que números declarados no README batem com o corpus (catálogo de stop-words) com guarda de completude — `tools/check-dogfood.sh` · `catalog_size`
✓ Hook commit-msg que exige trailer de autoatestação usando git interpret-trailers — `tools/check-trailer.sh` · `check-trailer`
✓ Script de build de imagens sociais renderizando HTML em Chrome headless com verificação de fonte por largura de tinta — `tools/build-og.sh` · `assert_font`
✓ Build de release em zip a partir de arquivos rastreados com verificação por desempacotamento — `tools/build-release.sh` · `verify`
✓ Checagem tipográfica mecânica da própria prosa russa do projeto — `tools/check-typography.sh` · `check-typography`

### talktoglow/glow-plugins — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Nenhum arquivo de código foi encontrado; linguagens por bytes de código: nenhuma — `README.md` · `README.md`
✗ Estrutura vazia: o diretório de plugins contém só um placeholder de gitkeep — `plugins/.gitkeep` · `.gitkeep`
✗ O plugin glow tem apenas manifestos (.claude-plugin/plugin.json, .mcp.json) e um skills/.gitkeep — `plugins/glow/.claude-plugin/plugin.json` · `plugin.json`
✗ Skill declarada mas sem conteúdo implementado (SKILL.md em skills/glow, além de .gitkeep em skills/) — `plugins/glow/skills/glow/SKILL.md` · `SKILL.md`
✗ Marketplace do Claude Code presente, sem lógica associada — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Repositório com 8 arquivos e tamanho total 0 KB, sem licença — `.gitignore` · `.gitignore`

### taosdata/agent-skills — descartar

- Código: 108 arquivos, 30 KB; linguagens: py 14 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: são skills em Markdown para operar o TDengine IDMP via MCP externo, com scripts Python auxiliares. A única ideia tangencial é o padrão de estado de sessão (state.json com passos) e o de configurar clientes MCP por agente, mas o plano já cobre isso em F27A (27.1-27.6) e F37.12 (skills completas).
- Já no plano: 27.1, 27.2, 27.4, 27.5, 37.12

✓ Script que gera conteúdo de configuração MCP em formatos JSON/TOML/CLI/SSE apontando para um servidor MCP externo do IDMP — `skills/idmp-easyuse/scripts/prepare_mcp_config_content.py` · `print_toml_config`
✓ Script que obtém credencial por API Key com degradação para login por usuário/senha retornando JWT — `skills/idmp-easyuse/scripts/get_login_token.py` · `login`
✓ Script que verifica conflitos de nomes de dados de exemplo e templates via API REST e renomeia automaticamente — `skills/idmp-sample-data-generator/scripts/duplicate_check.py` · `get_unique_name`
✓ Script que extrai bancos e subtabelas de um JSON e gera resumo em Markdown — `skills/idmp-sample-data-generator/scripts/extract_tables.py` · `build_template_supertable_map`
✓ Atualização incremental de estado de sessão em state.json com lista de passos — `skills/idmp-easyuse/scripts/update_state.py` · `main`
✓ Teste unitário do empacotador verificando exclusão de arquivos de cache do arquivo gerado — `scripts/test_package_plugin.py` · `PackagePluginTest`
✗ Empacotador de plugin que cria zip só com skills e o manifesto codex ou claude, excluindo caches — `scripts/package_plugin.py` · `package_plugin`

### tars23364-bit/claude-memory — descartar

- Código: 13 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica), 32.6 e 34.20 (memória em camadas e curadoria de memória/skills) já cobrem com muito mais profundidade

✓ Hook de SessionStart injeta memórias recentes como contexto da sessão — `hooks/scripts/memory-context.sh` · `MEMORY_DIR`
✓ Deriva o diretório de memória a partir de CLAUDE_PROJECT_DIR ou do cwd, convertendo o caminho em nome de pasta seguro — `hooks/scripts/memory-context.sh` · `SAFE_PATH`
✓ Seleciona os 5 arquivos .md modificados mais recentemente, excluindo MEMORY.md — `hooks/scripts/memory-context.sh` · `RECENT`
✓ Extrai descrição e tipo do frontmatter de cada arquivo de memória para montar o contexto — `hooks/scripts/memory-context.sh` · `DESC`
✗ Skill é só documentação: definições de tipos de memória e árvore de decisão em Markdown, sem código — `skills/structured-memory/references/memory-types.md` · `memory-types`
✗ Distribuição como plugin do Claude Code via manifesto — `.claude-plugin/plugin.json` · `plugin.json`

### tarunccet/pm-skills — descartar

- Código: 233 arquivos, 36 KB; linguagens: js 7 arq., ts 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada tecnicamente: o único código executável é um servidor MCP de catálogo de textos e scripts de cópia de arquivos; os conteúdos (PRD, OKR, SWOT etc.) são metodologia de gestão de produto, não código de agentes. Como referência de formato de frontmatter de skill o plano já define o próprio padrão no item 37.12.
- Já no plano: 37.12 (skills completas) e 32.9/35.4 (integridade e assinatura de plugins/skills) já cobrem o que poderia vir daqui; o 27A cobre servidor MCP com muito mais alcance

✓ Servidor MCP em TypeScript que expõe skills e commands como ferramentas de catálogo (listar/buscar/obter conteúdo de SKILL.md e commands em Markdown) — `src/index.ts` · `McpServer`
✓ Descoberta de plugins varrendo diretórios que começam com 'pm-' e lendo SKILL.md com frontmatter simples — `src/index.ts` · `loadSkills`
✓ Ferramenta MCP que busca skills por palavra-chave e retorna descrições — `src/index.ts` · `search_skills`
✓ Validador em Python que confere manifest plugin.json, frontmatter de skills/commands, seções do README e referências cruzadas dentro do mesmo plugin — `validate_plugins.py` · `validate_plugin`
✓ Instalador npm que copia pastas de skills para ~/.claude/skills/ ou ./.agents/skills/ sem processar nada — `bin/install.js` · `copySkills`
✗ Script pós-instalação que só copia skills em instalação global, sem lógica de agente — `bin/postinstall.js` · `copySkills`

### tatertot365/claude-persona-plugin — descartar

- Código: 49 arquivos, 47 KB; linguagens: sh 5 arq., py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada essencial: os scripts bash/python duplicam o que o zylos já planeja fazer nativamente em Rust (detector de simulação F13.5, revisão de código F37.17, verificação de unwrap F26, segredos no CI). As personas em Markdown são específicas do formato de skills do Claude Code.
- Já no plano: F13.5 (detector de simulação), F37.17 (revisão de código sob pedido), F26.2/F26.3 (fuzzing e testes), F37.12 (skills completas)

✓ Calcula complexidade ciclomática por função com regex por linguagem e classifica de LOW a CRITICAL; é um script de linha de comando, não uma biblioteca — `skills/persona/scripts/count-complexity.py` · `FuncResult`
✓ Mapeia módulos Rust via grep de 'mod' e 'use crate::' em shell script, sem usar cargo ou rastreamento real — `skills/persona/scripts/dep-graph.sh` · `analyze_rust`
✓ Varre fontes com lista fixa de regexes de sinks (SQL, shell, eval, SSRF etc.) agrupando por severidade; candidatos exigem revisão humana — `skills/persona/scripts/find-injection-sinks.py` · `SINKS`
✓ Detecta erros não tratados por regras regex por linguagem, incluindo .unwrap()/.expect() em Rust pulando pastas de teste — `skills/persona/scripts/find-unhandled-errors.py` · `RULES`
✓ Procura segredos hardcoded (AWS, GitHub, Slack, chaves privadas) com grep perl recursivo e severidades — `skills/persona/scripts/scan-secrets.sh` · `CRITICAL_PATTERNS`
✓ Gera inventário estruturado de diff (arquivos, funções, símbolos públicos, TODOs, sinal de cobertura) em Bash — `skills/persona/scripts/review-diff.sh` · `NEW_EXPORTS`
✓ Diff estruturado entre ref boa e quebrada com resumo de risco (migrações, deps, auth) — `skills/persona/scripts/git-diff-working-broken.sh` · `RISK_ITEMS`
✓ O grosso do repositório são personas em Markdown e checklists de referência (OWASP, WCAG, Diátaxis), ou seja conteúdo textual, não mecanismo de código — `skills/persona/SKILL.md` · `persona`

### tauseef-cmyk/supply-chain-multi-orchestrator-ai-agent-plug-ins — descartar

- Código: 23 arquivos, 68 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um plugin vertical de supply chain em Python, com prompts monolíticos e sem mecanismo de orquestração, sandbox, governança ou interoperabilidade aplicáveis ao código Rust do zylos.
- Já no plano: não

✓ Orquestrador chama a API da Anthropic com prompts fixos por agente e apenas concatena os resultados em um relatório — `plugins/sciqlab-supply-chain/skills/multi-agent-orchestrator/orchestrator.py` · `run_demand_agent`
✓ Síntese do relatório é um único prompt que pede markdown formatado, sem estado, filas ou coordenação real entre agentes — `plugins/sciqlab-supply-chain/skills/multi-agent-orchestrator/orchestrator.py` · `synthesize_report`
✓ Análise de demanda calcula MAPE/WMAPE, viés e exceções consecutivas em CSV puro, sem LLM — `plugins/sciqlab-supply-chain/skills/demand-exception-analyzer/scripts/demand_agent.py` · `flag_consecutive_exceptions`
✓ Agente de inventário usa pandas para classificação ABC/XYZ e estoque de segurança — `plugins/sciqlab-supply-chain/skills/inventory-analyst-skill/scripts/inventory_agent.py` · `calculate_safety_stock`
✓ Pesquisa de risco de fornecedores é busca web via Tavily com rate-limit de sleep — `plugins/sciqlab-supply-chain/skills/supplier-risk-assessment/supplier_analysis.py` · `research_supplier`
✓ Geração de relatório Excel colorido com openpyxl — `plugins/sciqlab-supply-chain/skills/supplier-risk-assessment/supplier_scoring.py` · `build_summary_sheet`
✗ Distribuição como plugin do Claude Code (marketplace), não biblioteca ou serviço — `.claude-plugin/marketplace.json` · `plugin.json`

### tavily-ai/skills — descartar

- Código: 47 arquivos, 4 KB; linguagens: sh 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: skills completas estão em 37.12 e a detecção de skills/plugins em F32.9/F35.4; nada aqui acrescenta

✓ Plugin do OpenCode que lê SKILL.md dos diretórios de skills e injeta cada um via editor.add no hook ctx.skill.transform — `.opencode-plugin/index.ts` · `skillFiles`
✓ Parser de frontmatter YAML caseiro (sem dependência YAML) que extrai name/description e corpo das skills — `.opencode-plugin/index.ts` · `parseSkill`
✓ Plugin registra regras de sistema idênticas byte a byte nos hooks context/compaction/generate para preservar o cache de prompt do provedor — `.opencode-plugin/index.ts` · `setup`
✓ Build que achata skills/<categoria>/<nome>/ em skills/ plana e copia a licença antes de publicar/testar — `.opencode-plugin/build.sh` · `set -euo pipefail`
✓ Hooks que propagam TAVILY_API_KEY do ambiente para o shell do agente em shell.env e create.before — `.opencode-plugin/index.ts` · `server`
✓ O núcleo do repositório são skills em Markdown puro (tavily-search, tavily-sdk, tavily-research etc.), ou seja conteúdo documental, não mecanismo de código — `skills/core/tavily-search/SKILL.md` · `SKILL.md`

### tbhbooks/tbh-skill — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (bytes de código: nenhum); a árvore é toda de .md, .json e LICENSE — `README.md` · `tbh-skill`
✓ Registro de livros como dado estático em JSON, não mecanismo de agentes — `books/registry.json` · `registry`
✓ Skills são apenas instruções em Markdown para o Claude interpretar, sem implementação — `skills/build-chapter/SKILL.md` · `build-chapter`
✓ ComandosSlash definidos como Markdown de prompt, sem código — `commands/build-chapter.md` · `build-chapter`
✗ Package de plugin do Claude Code apenas com metadados, sem lógica executável — `.claude-plugin/plugin.json` · `plugin`
✗ Listagem no marketplace do Claude, sem servidor MCP, executor ou orquestração — `.claude-plugin/marketplace.json` · `marketplace`

### techknowmad-labs/techknowmad-ai-skills — descartar

- Código: 29 arquivos, 9 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre skills próprias nos itens 37.12, 34.8 e F33, com verificação por execução, o que supera este repo de Markdown puro)

✓ O único código executável é um script de instalação que cria symlinks de pastas com SKILL.md em ~/.claude/skills — `scripts/install-techknowmad-skills.sh` · `install_skill`
✓ O script clona 16 repositórios de skills de terceiros do GitHub e os liga por prefixo — `scripts/install-techknowmad-skills.sh` · `clone_repo`
✓ Linkagem recursiva de skills da comunidade busca SKILL.md por profundidade máxima configurável — `scripts/install-techknowmad-skills.sh` · `link_dir_skills`
✗ As skills são apenas arquivos Markdown (prompts/instruções), sem implementação — `custom-skills/self-healing-agent/SKILL.md` · `SKILL.md`
✗ Pacote formatado como plugin/marketplace do Claude Code, não biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills 'combinadas' são também só documentos de instruções em Markdown — `combination-skills/multi-agent-research-swarm/SKILL.md` · `SKILL.md`

### techne-labs/oneconnecter-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem só 4 arquivos: manifesto de plugin Claude, config MCP, licença e README; nenhum arquivo fonte — `README.md` · `nenhum símbolo — não há código`
✗ Contém apenas um manifesto de plugin do Claude Code, não uma implementação de agente — `.claude-plugin/plugin.json` · `plugin.json (arquivo de configuração, sem código)`
✗ Contém apenas uma configuração de servidores MCP, sem implementação de cliente ou servidor — `.mcp.json` · `.mcp.json (arquivo de configuração, sem código)`
✗ Zero bytes de código em qualquer linguagem relatado no resumo; os trechos dos arquivos centrais estão vazios — `LICENSE` · `nenhum símbolo — não há código`
✗ Sem funções, structs ou mecanismos concretos: impossível avaliar comportamento real — `README.md` · `nenhum símbolo — não há código`

### techwolf-ai/ai-first-toolkit — descartar

- Código: 238 arquivos, 29 KB; linguagens: py 23 arq., ts 23 arq., tsx 15 arq., sh 10 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que copia skills para ~/.codex/skills ou plugins para o Antigravity, com verificação e desinstalação por manifesto — `install.sh` · `install_plugin`
✓ Lint de release que valida markers de plugin, sincronia dos manifests de marketplace, versão no README/CHANGELOG e frontmatter de SKILL.md — `scripts/preflight.py` · `check_marketplaces`
✓ Hook de sessão que escaneia portas 3000-3010 por fingerprint e sobe o servidor em background — `plugins/content-studio/hooks/ensure-content-studio.sh` · `find_content_studio`
✓ Scripts de busca em base de conhecimento local (indexar/buscar/validar) sobre arquivos Markdown — `plugins/knowledge-base/scripts/kb-search.py` · `kb-search`
✗ Aplicação Next.js de estúdio de conteúdo com rotas CRUD de conteúdo, git (commit/push/status) e upload — `plugins/content-studio/content-studio/app/api/git/push/route.ts` · `route`
✗ Scripts de análise de sessões do Codex e inventário de tarefas, dependentes do histórico do host — `plugins/ai-adoption/skills/task-profile/scripts/codex_sessions.py` · `codex_sessions`
✗ Grande parte do repositório é SKILL.md e referências em Markdown, não código executável — `plugins/people-management/skills/meeting-prep/SKILL.md` · `SKILL.md`

### tejpalv/auto-harness — descartar

- Código: 7 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F13.5 (detector de simulação), F14 (governança/egress), F17 (executores com sandbox), F34.18/F36 (laço de melhoria do próprio harness) cobrem com muito mais robustez tudo o que este repositório esboça

✓ Agente minimalista com uma única ferramenta bash que executa comandos via subprocess com timeout de 120s, sem isolamento, controle de permissões ou verificação de saída. — `self_improving_agent.py` · `run_bash`
✓ Auto-modificação em tempo de execução: arquivos .py em ~/.god-agent/mods são reexecutados com exec() a cada turno e podem substituir funções globais como chat(). — `self_improving_agent.py` · `reload_mods`
✓ O prompt de sistema declara o próprio arquivo como fonte somente le monitorada pelo git e injeta dinamicamente o diretório de crescimento no prompt, substituindo messages[0] a cada turno. — `self_improving_agent.py` · `SYSTEM`
✓ Laço de tool calling contra a API da OpenRouter via cliente OpenAI, sem tratamento de streaming, paralelismo, memória durável ou governança de ferramentas. — `self_improving_agent.py` · `chat`
✓ Spinner de terminal em thread separada apenas como aparência de progresso, sem valor arquitetural. — `self_improving_agent.py` · `Spinner`
✓ Cliente aponta para openrouter.ai com chave via variável de ambiente e .env; nada além disso (7 arquivos, 1 de código). — `requirements.txt` · `openai`

### tejpalv/god-agent — descartar

- Código: 7 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (a ideia de mods recarregáveis/hot-swap é coberta por 32.6/34.14 e skills 37.12 de forma mais segura; loop de agente é o núcleo existente)

✓ Agente em Python que usa OpenRouter (base_url https://openrouter.ai/api/v1) com um único loop de chat e tool calling — `self_improving_agent.py` · `chat`
✓ Ferramenta única bash que roda subprocess com shell=True e timeout de 120s, sem sandbox — `self_improving_agent.py` · `run_bash`
✓ Hot-reload de mods: executa arquivos ~/.god-agent/mods/*.py em globals a cada turno, substituindo até a própria função de chat — `self_improving_agent.py` · `reload_mods`
✓ Autoproclamado self-improving: o agente pode editar o próprio arquivo-fonte (tratado como substituível) — `self_improving_agent.py` · `SELF`
✓ Spinner de terminal em thread separada como único extra de interface — `self_improving_agent.py` · `Spinner`
✓ Repositório com 7 arquivos: só docs/config e um arquivo Python; sem licença, sem testes, sem crate Rust — `README.md` · `god-agent`

### temporalio/claude-temporal-plugin — descartar

- Código: 257 arquivos, 106 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: o padrão de script determinístico com contrato de saída estruturado, redação de segredos no ponto de saída e timeout por chamada poderia inspirar ferramentas de execução do zylos (F17/F28.7), mas é bash de caso único, não componente reutilizável. As skills em Markdown não são código.
- Já no plano: não

✓ Script bash determinístico que provisiona namespace/key do Temporal Cloud e escreve TOML de configuração, com contrato de saída delimitado por '=== RESULT ===' — `skills/temporal-cloud-setup/scripts/provision.sh` · `result_open`
✓ Redação de segredos embutida: filtro que mascara atribuições de api_key e tokens JWT antes de qualquer eco em stdout/stderr/log — `skills/temporal-cloud-setup/scripts/provision.sh` · `redact`
✓ Timeout por chamada portável que prefere timeout/gtimeout e senão usa watchdog em shell puro com TERM e depois KILL, retornando 124 — `skills/temporal-cloud-setup/scripts/provision.sh` · `run_bounded`
✓ Resolução do caminho do arquivo de configuração por SO (Darwin, Linux com XDG, fallback) respeitando TEMPORAL_CONFIG_FILE — `skills/temporal-cloud-setup/scripts/provision.sh` · `config_path`
✓ Tabelas-fonte-de-verdade por SDK: URLs de template, comandos de worker/starter e fila de tarefas por linguagem (python, go, ts, java, dotnet, ruby, rust) — `skills/temporal-cloud-setup/scripts/provision.sh` · `worker_cmd_for`
✓ Matrizes de gerenciadores de pacote e versões mínimas por ferramenta, com aviso (não auto-fix) quando abaixo do mínimo — `skills/temporal-cloud-setup/scripts/provision.sh` · `managers_for`
✗ Pacote é um plugin Claude (.claude-plugin com plugin.json e marketplace.json) cujo conteúdo é documentação/skills em Markdown, com apenas 1 arquivo de código (sh) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Resto do repositório é só SKILL.md e referências de documentação por linguagem (python, go, java, typescript, rust etc.), sem código executável além do script — `skills/temporal-developer/references/rust/rust.md` · `rust.md`

### ten-framework/ten-framework — descartar

- Código: 31530 arquivos, 16 KB; linguagens: py 711 arq., h 558 arq., c 522 arq., rs 245 arq., tsx 179 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ App padrão em Go que cria e roda a aplicação TEN com OnInit/OnDeinit — `packages/core_apps/default_app_go/main.go` · `defaultApp`
✓ App padrão em Python com ciclo de vida on_init/on_deinit e app.run — `packages/core_apps/default_app_python/main.py` · `DefaultApp`
✓ Extensão Python que expõe servidor HTTP/WebSocket (aiohttp) e repassa comandos ao runtime — `packages/example_extensions/aio_http_server_python/main.py` · `HttpServerExtension`
✓ Registro de extensões via addon que cria instâncias pelo runtime — `packages/example_extensions/aio_http_server_python/main.py` · `register_addon_as_extension`
✓ Extensão Go de servidor HTTP que registra addon como extensão — `packages/example_extensions/simple_http_server_go/main.go` · `httpExtension`
✓ Extensão de servidor WebSocket Python com eco de mensagens e porta por propriedade — `packages/example_extensions/websocket_server_python/main.py` · `WebsocketServerExtension`
✓ Extensão de vídeo que processa VideoFrame com PIL e salva imagem filtrada — `packages/example_extensions/pil_demo_python/main.py` · `PilDemoExtension`
✓ App de exemplo que carrega property.json e faz profiling de heap do Go — `packages/example_apps/pprof_app_go/main.go` · `dumpHeap`

### terryso/autoqa-agent — descartar

- Código: 598 arquivos, 77 KB; linguagens: ts 68 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de registrar ações de navegador com fingerprints de elemento e redação de segredos poderia inspirar o rastro do navegador (relacionado a 34.6 e 32.14), mas o código é TypeScript acoplado ao Claude Agent SDK e Playwright, sem motor genérico para Rust. Guardrails de contagem de chamadas já estão cobertos pela governança F14.
- Já no plano: 34.6, 32.14, F14 (guardrails/governança), F27A (servidor MCP)

✓ Gera plano de testes a partir de grafo de exploração de páginas filtrado por escopo de URL, usando um agente LLM — `src/plan/orchestrator.ts` · `generateTestPlan`
✓ Serve ferramentas de navegador (navigate, snapshot, click etc.) via MCP do SDK do Claude, com screenshots de pré-ação — `src/agent/browser-tools-mcp.ts` · `createBrowserToolsMcpServer`
✓ Registra ações de navegador em IR (JSONL) com fingerprints de elementos, candidatos de locator e redação de senha — `src/ir/index.ts` · `IRRecorder`
✓ Impõe limites de guardrail: máximo de chamadas de ferramenta, erros consecutivos e tentativas por passo — `src/agent/guardrails.ts` · `checkGuardrails`
✓ CLI que descobre specs em Markdown, expande includes, renderiza variáveis de template e executa os testes — `src/cli/commands/run.ts` · `registerRunCommand`
✓ Redação de credenciais e sanitização de caminhos/URL nos logs e entradas de ferramenta — `src/logging/index.ts` · `redactToolInput`
✓ Ferramentas Playwright tipadas com códigos de erro estruturados — `src/tools/index.ts` · `assertTextPresent`
✓ Grande volume do repositório é documentação de metodologia BMAD (workflows/agentes em Markdown), não código — `_bmad/bmm/agents/dev.md` · `dev`

### theforeman/foreman — descartar

- Código: 5104 arquivos, 11 KB; linguagens: rb 1436 arq., js 28 arq., sh 3 arq., py 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Adapters Ruby que estendem objetos de servidor de provedores de nuvem (AWS via Fog), expondo tags, DNS e endereços IP de VMs — nada de agentes — `lib/fog_extensions/aws/server.rb` · `load_tags`
✓ Extensão de servidor libvirt com conversão de memória KB/bytes e seleção de NIC de rede — gerência de virtualização, não orquestração de agentes — `lib/fog_extensions/libvirt/server.rb` · `select_nic`
✓ Extensão de servidor OpenStack com start/stop/pause por estado — ciclo de vida de VM, sem relação com agentes de IA — `lib/fog_extensions/openstack/server.rb` · `flavor_with_object`
✓ Extensão de servidor vSphere com poweroff/reset forçado e log no Rails.logger — código de hypervisor — `lib/fog_extensions/vsphere/server.rb` · `scsi_controller_type`
✓ Helper de limpeza que apaga tabelas, permissões e migrações do Puppet/trends no banco ActiveRecord — manutenção de dados legados do Foreman — `lib/cleanup_helper.rb` · `clean_puppet`
✓ Conexão de identidade OpenStack com endpoints públicos/gerência customizados — autenticação de nuvem, não de modelos — `lib/fog_extensions/openstack/core.rb` · `authenticate`
✓ Plugin ESLint com regras de UI (exigir ouiaid, preferir componentes PatternFly) — frontend Rails/React, sem agentes — `script/lint/@theforeman/eslint-plugin-rules/index.js` · `preferPfComponentsRule`

### theglitchking/aeon-flux — descartar

- Código: 36 arquivos, 11 KB; linguagens: sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: os mecanismos (aborto por arquivo, checkpoints em markdown, captura de erros em log textual) são os equivalentes triviais e mais fracos de itens já planejados (ganchos do laço do agente, checkpoints/replay, memória em camadas, preservação de contexto antes de compactar).
- Já no plano: 37.3 (ganchos antes/depois de ferramenta), 37.5 (checkpoints e voltar atrás), 35.8 (contexto em camadas antes de compactar), 34.20 (memória em três camadas), 32.6 (curador de memória)

✓ Sinal de aborto implementado como simples arquivo em /tmp com hash md5 do diretório do projeto; pre-tool-use apenas checa existência do arquivo e nega a ferramenta — `plugins/aeon-flux/scripts/pre-tool-use.sh` · `SIGNAL_FILE`
✓ Pós-execução de bash grava erros (comando, código de saída, stderr truncado) apensados num arquivo markdown de memória — `plugins/aeon-flux/scripts/post-bash.sh` · `ERRORS_FILE`
✓ Pré-compactação extrai blocos <!-- ATTENTION --> do transcript com grep -Pzo e apensa em attention.md, escrevendo checkpoint.md genérico — `plugins/aeon-flux/scripts/pre-compact.sh` · `ATTENTION_CONTENT`
✓ Início de sessão limpa sinais de aborto antigos e injeta checkpoint.md e attention.md como contexto textual na conversa — `plugins/aeon-flux/scripts/session-start.sh` · `CHECKPOINT_FILE`
✓ Pós-edição apenas sugere comando de verificação por extensão (cargo check/test para .rs), sem executar nada — `plugins/aeon-flux/scripts/post-edit.sh` · `VERIFY_CMD`
✓ Portão de parada escreve um checkpoint fixo de sessão e sempre permite a parada, sem avaliar qualidade — `plugins/aeon-flux/scripts/stop-gate.sh` · `CHECKPOINT_FILE`
✓ Setup apenas cria arquivos markdown vazios de memória, chmod nos scripts e ajusta .gitignore — `plugins/aeon-flux/scripts/setup.sh` · `CLAUDE_PLUGIN_ROOT`
✓ Agentes (executor, learner, orchestrator, verifier) e skills existem só como arquivos markdown de prompts, sem implementação — `plugins/aeon-flux/agents/orchestrator.md` · `orchestrator`

### theglitchking/mind-glaive — descartar

- Código: 68 arquivos, 23 KB; linguagens: sh 5 arq., js 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica com embeddings ONNX e sqlite-vec), 22.4 (fatiamento por estrutura), F14/F15 (ganchos e contexto de sessão), 37.2 (instruções em arquivo) já cobrem isso com implementação real

✓ Servidor MCP de RAG de código chunka arquivos .py por 'def '/'class ' e a busca 'semântica' é apenas casamento de palavras-chave; o próprio código diz 'Placeholder: actual implementation would use embeddings' — `mcp-servers/codebase-rag/server.py` · `search_similar`
✓ Base de conhecimento de sessões/decisões/padrões em SQLite com busca por LIKE textual, coluna embedding BLOB nunca preenchida — `mcp-servers/project-kb/server.py` · `ProjectKB`
✓ Hook SessionEnd gera 'resumo' do Ollama como texto fixo pré-escrito (placeholder) e edita CLAUDE.md com sed/awk — `scripts/capture-session-knowledge.sh` · `log_success`
✓ Hook SessionStart injeta contexto lendo CLAUDE.md, branch git e regras via grep/sed — `scripts/inject-session-context.sh` · `log_debug`
✓ Instalador copia templates de regras e hooks para ~/.claude ou .claude/ do projeto — `install.sh` · `INSTALL_DIR`
✓ CLI npm só registra comandos de atualização e imprime aviso de deprecação; lógica real está num pacote externo — `bin/mind-glaive.js` · `registerUpdateCommands`
✓ Hook de início de sessão delega tudo ao pacote externo @theglitchking/claude-plugin-runtime — `hooks/session-start.js` · `runSessionStart`

### thegreatcbh/ccbeep — descartar

- Código: 18 arquivos, 22 KB; linguagens: sh 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Sao scripts shell/PowerShell de bipe sonoro para hooks do Claude Code, sem qualquer componente Rust, protocolo ou mecanismo relevante para gateway, agentes, sandbox ou cockpit do zylos. No maximo, a ideia trivial de alerta sonoro em eventos de aprovacao/fim de turno ja e coberta por canais (Telegram, item 15.8).
- Já no plano: não

✓ Reproduce sons por evento do Claude Code (prompt/complete/error/stop) via Console.Beep no Windows — `ccbeep.ps1` · `Play-Beep`
✓ Detecta o SO e despacha para tocadores distintos (afplay, paplay, aplay, PowerShell Beep) — `ccbeep.sh` · `detect_os`
✓ Encontra o tty ancestral que possui terminal para tocar o BEL em sessões ssh/tmux — `ccbeep.sh` · `find_bell_tty`
✓ Modo remoto/automatico por variavel CCBEEP_MODE (bell\|local\|auto) — `ccbeep.sh` · `use_bell`
✓ Silencia notificacoes por periodo com arquivo de expiracao em ~/.ccbeep_mute — `mute.sh` · `mute`
✓ Configurador interativo/nao interativo que grava o som escolhido em ~/.ccbeep.json — `configure.sh` · `save_config`
✗ Instalador que injeta hooks PermissionRequest e Stop no settings.json do Claude Code com backup — `install.sh` · `main`

### theqmaks/crowdcast — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório não contém nenhum arquivo de código executável; 12 arquivos, todos markdown/JSON, com 0 bytes de código — `README.md` · `crowdcast`
✓ Definição do plugin apenas como manifest declarativo do marketplace Claude, sem implementação — `.claude-plugin/marketplace.json` · `crowdcast`
✓ Skill descrita em markdown (instruções para o agente Claude), não em código — `skills/crowdcast/SKILL.md` · `crowdcast`
✓ Referências de fases como documentos de prompt (analyzer, profiler, simulator, reporter), sem funções ou estruturas — `skills/crowdcast/references/phase2-profiler.md` · `profiler`
✗ Dados de entrada de teste são notícias em markdown, sem código que as processe — `test_seeds/sample_news.md` · `news`
✗ Sem arquivo de licença no repositório — `.gitignore` · `gitignore`

### theqtcompanyrnd/agent-skills — descartar

- Código: 248 arquivos, 162 KB; linguagens: py 7 arq.; licença detectada: BSD (modelo: BSD / LicenseRef-Qt-Commercial OR LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only (arquivos Qt); BSD-3-Clause nos scripts de lint)
- Serve ao zylos: Nada diretamente: é conteúdo Qt/QML específico. A única ideia genérica (skills como SKILL.md com frontmatter e scripts auxiliares versionados) já é coberta pelo plano (37.12, 34.8, 32.6).
- Já no plano: 37.12, 34.8, 32.6

✓ Gera páginas MkDocs a partir dos SKILL.md, ou seja, documentação de skills, não runtime de agentes — `gen_skills.py` · `render_page`
✓ Linter de C++ Qt orientado a dados com regras em tabelas tipadas e despacho genérico, focado em revisão de código Qt — `skills/qt-cpp-review/references/lint-scripts/qt_review_lint.py` · `Rule`
✓ Integra clang-tidy/clazy e descarta regras de lint supersedidas pelas ferramentas — `skills/qt-cpp-review/references/lint-scripts/qt_analysers.py` · `SUPERSEDED_RULES`
✓ Linter de QML com rastreador de blocos por chaves e categorias de linha (imports, propriedades, handlers) — `skills/qt-qml-review/references/lint-scripts/qt_qml_lint.py` · `BlockTracker`
✓ Parser de trace .qtd do qmlprofiler que resume hotspots, memória e cache de pixmap em JSON — `skills/qt-qml-profiler/references/scripts/parse-qmlprofiler-trace.py` · `_aggregate_hotspots`
✓ Parser de relatório JUnit XML do qmltestrunner para resumo de testes — `skills/qt-qml-test-run/references/scripts/parse-qmltestrunner-output.py` · `cases`
✓ Componentes QML prontos para geração a partir do Figma, sem lógica de agente — `skills/qt-figma-component-generation/assets/qt-controls/Button.qml` · `Button`
✗ Script de manutenção que sobe a versão do plugin em metadados JSON (.claude-plugin, .cursor-plugin, gemini-extension) — `tools/bump-version.py` · `bump_version`

### thestack-ai/pulser — descartar

- Código: 56 arquivos, 39 KB; linguagens: ts 27 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é linter/eval de skills para o Claude Code em TypeScript, fora do stack Rust do zylos. A ideia de baseline de eval com detecção de regressão por hash e código de saída distinto (3=regressão) ecoa o item 34.2, mas o plano já prevê isso.
- Já no plano: 37.12 (skills completas), 34.2 (rastro vira teste de regressão), 13.5 (detector de simulação), 22.6 (conjunto de avaliação)

✓ CLI com commander que escaneia diretório de skills (~/.claude/skills), roda regras e imprime relatório em text/json/md — `src/index.ts` · `run`
✓ Regras de lint para skills (frontmatter, description, file-size, gotchas, allowed-tools, structure) com níveis core/recommended/experimental — `src/rules/index.ts` · `getActiveRules`
✓ Runner de eval que executa testes de skills via CLI do Claude Code, com asserções sobre a saída — `src/eval/index.ts` · `runEval`
✓ Baseline por hash do conteúdo da skill que detecta regressões entre execuções e só atualiza quando não há regressão — `src/eval/index.ts` · `detectRegressions`
✓ Auto-fix de SKILL.md com backup e escrita atômica, com validação de path e rollback (undo) — `src/fixer.ts` · `applyFixes`
✓ Backups versionados por timestamp em ~/.pulser/backups com manifest.json e restauração — `src/backup.ts` · `restoreBackup`
✓ Classificador heurístico ponderado do tipo de skill (analysis/research/generation/execution/reference) por sinais do frontmatter e conteúdo — `src/classifier.ts` · `classifySkill`
✓ Geração de prescrições (sugestões de correção) a partir de diagnóstico e classificação, com templates por tipo — `src/prescriber.ts` · `generatePrescriptions`

### thetawavetechnologies/claude-plugin-pushnotifi — descartar

- Código: 26 arquivos, 26 KB; linguagens: ts 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de ferramenta de notificação push com ack humano e templates de resposta poderia inspirar canais do F15.8/F31.6, mas o zylos já tem Telegram/channels e aprovação própria; o código é TypeScript acoplado a uma API externa proprietária.
- Já no plano: 15.8, 31.6, 27.2 (servidor MCP stdio), 35.3 (catálogo de pedidos ao humano)

✓ Servidor MCP com transporte stdio e 6 ferramentas registradas, incluindo envio de push e ack humano bloqueante — `mcp/src/server.ts` · `buildTools`
✓ Rate limiter token-bucket em processo para evitar paging em loop de retry do agente — `mcp/src/rate-limit.ts` · `createRateLimiter`
✓ Chave de idempotência derivada de hash canônico dos argumentos para deduplicar retries de transporte — `mcp/src/idempotency.ts` · `deriveIdempotencyKey`
✓ Cliente HTTP fino com timeout de 10s e parse de Retry-After no 429 — `mcp/src/client.ts` · `createClient`
✓ Erros tipados convertidos em payload { code, message, details } para o agente ramificar — `mcp/src/errors.ts` · `McpToolError`
✓ Templates de resposta pré-registrados (approve_deny, yes_no etc.) validados contra snapshot no servidor — `mcp/src/alert-templates.ts` · `ALERT_RESPONSE_TEMPLATES`
✓ Credenciais lidas apenas de env na inicialização, com chave nunca em argumentos de ferramenta — `mcp/src/env.ts` · `loadEnv`

### thewhyman/prompt-engineering-in-action — descartar

- Código: 135 arquivos, 116 KB; linguagens: ts 23 arq., sh 7 arq., ps1 1 arq.; licença detectada: AGPL (modelo: AGPL (com LICENSE-COMMERCIAL e LICENSE-OEM adicionais))
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills completas), 34.11 (conselho multiprovedor com quórum), 32.2/32.3 (revisor e juiz de objetivo)

✓ Instalador shell resolve fontes de skills com shadowing entre cópias bare e de plugin, escolhendo a versão mais nova no cache de plugins — `install.sh` · `plugin_skill_source`
✓ Instalador move cópias bare obsoletas de skills para quarentena com carimbo de data em vez de apagar — `install.sh` · `prune_plugin_skill_shadows`
✓ Instalador PowerShell faz overwrite completo do SKILL.md em destinos dedicados (Claude Code, Antigravity) para não duplicar frontmatter — `install.ps1` · `Install-Skill`
✓ Suíte de testes valida estrutura do plugin, consistência de versões em 4 arquivos, portabilidade de hooks.json e links relativos — `test-plugin.sh` · `pass`
✓ Bootstrap do brain-kernel migra estado local ~/.codialectic/state.json para armazenamento git-backed de forma idempotente, com nota de depreciação em sidecar — `plugins/co-dialectic/brain-kernel-bootstrap.ts` · `migrateLocalState`
✓ Pré-checagem de tarefas de agente com modelo barato (Haiku) classificando por tier T0-T4 e retornando PASS/WARN/BLOCK, falhando aberto sem API key — `plugins/co-dialectic/fish/handler.ts` · `runFish`
✓ Instalador do plugin jury copia SKILL.md e script do painel de juízes para ~/.claude/skills e ~/.gemini/antigravity/skills — `plugins/jury/install.sh` · `install_jury_skill`

### thienanblog/awesome-ai-agent-skills — descartar

- Código: 245 arquivos, 80 KB; linguagens: sh 14 arq., mjs 4 arq., py 4 arq., js 4 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (README diz MIT; LICENSE e resumo indicam Apache-2.0))
- Serve ao zylos: nada
- Já no plano: não (skills/instruções de projeto já cobertas pelos itens 37.2 e 37.12 do F37, que o plano faria internamente)

✓ Gera marketplace.json e pacotes de plugin para Claude Code e Codex a partir de plugin-groups.json, copiando skills para plugins/ — `scripts/sync-marketplace.js` · `updatePluginPackages`
✓ Validador que confere frontmatter de SKILL.md, portão de consentimento de subagente e igualdade byte a byte entre skills canônicas e empacotadas — `scripts/validate-skills.js` · `validateBundledSkill`
✓ Definição compartilhada dos formatos gerados (manifests Claude/Codex) com builders e diff de chaves para detectar edição manual — `scripts/lib/plugin-shape.js` · `buildCodexPluginManifest`
✓ Carrega e valida regras de agrupamento de plugins (nomes com sufixo, skills não duplicadas, defaultPrompts obrigatórios) — `scripts/lib/plugin-groups.js` · `loadPluginGroups`
✓ Detector determinístico somente leitura que indexa fontes de instruções de agentes (AGENTS.md, CLAUDE.md, regras de cursor/roo/kilo) e sinais de tecnologia de manifests — `skills/agents-md-generator/scripts/detect-agent-context.py` · `classify_instruction`
✓ Scripts bash de detecção de stack, checagem de portas e health-check de docker-compose para desenvolvimento local — `skills/docker-local-dev/scripts/detect-stack.sh` · `detect-stack.sh`
✓ Testes Node que exercitam os detectores e scripts com fixtures temporárias e bins mockados (lsof/nc/docker) — `scripts/test-docker-local-dev.mjs` · `expectSuccess`

### thierryn/fire-flow — descartar

- Código: 649 arquivos, 31 KB; linguagens: sh 10 arq., py 9 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. No máximo, as referências de metodologia (context engineering, verificação, subagentes) podem inspirar textos de skills, mas o plano já cobre isso (37.12, 37.13, 22.x).
- Já no plano: F37 37.12/37.13 (skills e subagentes declarados), F22 (memória semântica), 32.9 (quarentena/integridade de skills)

✓ O core 'motor de busca' é um script Python com implementação própria de BM25 sobre CSVs de guias de UI/UX, não um sistema de agentes — `skills-library/ui-ux-pro-max/scripts/core.py` · `class BM25`
✓ Injeção de contexto por hooks de sessão: lê .planning/CONSCIENCE.md e arquivos de handoff e imprime no contexto — `hooks/session-start.sh` · `WARRIOR_HANDOFFS`
✓ Consolidação de memória opcional via Qdrant e Ollama no fim da sessão, delegando a um 'npm run consolidate' externo — `hooks/session-end.sh` · `DOMINION_MEMORY_PROJECT`
✓ Importador de skills que baixa de GitHub/URL, normaliza frontmatter e tem modo quarentena — `scripts/skill-import.sh` · `normalize_skill`
✓ Geração automática de índice de skills apenas de arquivos rastreados pelo git — `scripts/generate-skills-index.sh` · `TRACKED_FILES`
✓ Cerca de 60 'comandos' e 15 'agentes' são arquivos .md de instruções, sem código executável — `commands/fire-execute-plan.md` · `fire-execute-plan`
✓ Sem nenhum arquivo Rust/Cargo no repositório; linguagens são sh (10), py (9) e js (1) — `plugin.json` · `version`

### swarm-corporation/agentos — indisponível

repositório inexistente ou privado
