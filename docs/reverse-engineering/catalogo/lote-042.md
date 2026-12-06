# Catálogo — lote 042

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 10 · descartar 39 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [valsecchi75/project-scaffolder](https://github.com/valsecchi75/project-scaffolder) | garimpar | É um plugin para Claude Code em Bash/Markdown (nada em Rust), mas os hooks têm código real e concreto com ideias reaproveitáveis que o plano cobre só parcialmente. |
| 2 | [vercel-labs/just-bash](https://github.com/vercel-labs/just-bash) | garimpar | Implementação real e extensa de shell/sandbox em TypeScript com rede por allowlist, defesa em profundidade e executor para agentes — mecanismos concretos, mas em TS e com lacunas já cobertas pelo F17. |
| 3 | [vincentkoc/tokenjuice](https://github.com/vincentkoc/tokenjuice) | garimpar | Projeto TypeScript real e extenso, mas não é orquestrador: é um utilitário de compactação de saída de terminal ('wrap'/'reduce') com instaladores de hooks para ~100 harnesses de agentes; só vale garimpar a ideia de poda/compactação de resultados de ferramenta, já prevista no plano. |
| 4 | [virtuslab/orca](https://github.com/virtuslab/orca) | garimpar | Biblioteca Scala madura e testada de orquestração de agentes CLI (Claude/Codex) com laço de revisão estruturado, sessões duráveis e contabilidade de custo por agente — útil como referência para o F37/F27B, mas quase tudo já está coberto pelo plano |
| 5 | [vivganes/brownfield-code-surgeon](https://github.com/vivganes/brownfield-code-surgeon) | garimpar | Pipeline TypeScript de refatoração em fases com runner, hooks de aprovação por ferramenta e UI de monitoramento; mecanismos úteis mas fora do escopo Rust do zylos |
| 6 | [vostride/agent-qa](https://github.com/vostride/agent-qa) | garimpar | Framework TS/Node real e denso (QA autoral de agentes com evidências, sessões duráveis, fila SQLite e matriz de crash), mas fora do ecossistema Rust e com licença FSL, então vale garimpar mecanismos/ideias, não código. |
| 7 | [waitdeadai/llm-dark-patterns](https://github.com/waitdeadai/llm-dark-patterns) | garimpar | Suíte funcional de hooks/gates determinísticos que detectam padrões escusos e desvios de honestidade em respostas de agentes — mecanismo reaproveitável como camada de revisão no laço de governança do zylos, que o plano cobre só parcialmente (32.3 juiz de objetivo, 35.1 recibos). |
| 8 | [wanshuiyin/anti-autoresearch](https://github.com/wanshuiyin/anti-autoresearch) | garimpar | Código Python real e bem testado de forense de integridade de artigos científicos; não é agente/orquestração, mas traz mecanismos concretos (ledger ancorado por span, adjudicador determinístico anti-'LLM julgando LLM', avaliador de regressão com defeitos injetados) relevantes para a governança e o juiz de objetivo do zylos. |
| 9 | [wasayabid/agent-trace-triage](https://github.com/wasayabid/agent-trace-triage) | garimpar | Código JS/Node real e testado que detecta loops e classifica falhas em rastros de agentes; mecanismo pequeno e reaproveitável como ideia, mas em mjs (não Rust) e o plano já cobre rastro/regressão |
| 10 | [weave-os/router](https://github.com/weave-os/router) | garimpar | Gateway/roteador de modelos em Go maduro com mecanismos concretos de política de troca, precificação gerada e replay contrafactual que podem inspirar itens de roteamento/eficiência de tokens do zylos, mas é outro stack e não cobre lacuna grave do plano. |
| 11 | [urbanairship/agent-tools](https://github.com/urbanairship/agent-tools) | descartar | Servidor MCP em Python específico do SDK Urban Airship (push, migração de SDK móvel); sem mecanismo genérico reaproveitável ao zylos. |
| 12 | [usmanmughaltaleemabad/one-shot-plugin](https://github.com/usmanmughaltaleemabad/one-shot-plugin) | descartar | Plugin/tutorial de scaffolding para Claude Code em Python/shell, com massas de scripts legados arquivados e um backend de marketplace FastAPI; nenhum mecanismo reaproveitável para o núcleo Rust do zylos. |
| 13 | [ussumant/llm-wiki-compiler](https://github.com/ussumant/llm-wiki-compiler) | descartar | Pacote de prompts Markdown para Claude/Codex com um único script JS de visualização; quase sem código real e nada do que existe serve aos mecanismos do zylos. |
| 14 | [utkarshjain98/forge](https://github.com/utkarshjain98/forge) | descartar | Não há código real: 3 arquivos, nenhum byte de código, apenas um README e um SKILL.md de skill de documentação. |
| 15 | [utopia5327/revit-bim](https://github.com/utopia5327/revit-bim) | descartar | Repositório sem nenhum código: apenas arquivos Markdown de skills/agentes e JSON de configuração para plugins do Claude Code voltados ao Revit/BIM, nada reaproveitável ao zylos. |
| 16 | [utterodev/uttero-plugins](https://github.com/utterodev/uttero-plugins) | descartar | Serviço de voz em nuvem (SaaS fechado) empacotado como plugin MCP para Claude Code; sem nada reaproveitável para o núcleo Rust do zylos. |
| 17 | [v0latix/claude-code-architecture](https://github.com/v0latix/claude-code-architecture) | descartar | Coleção de configs/hooks em shell para o Claude Code (instalador de prompts e scripts bash), sem motor ou mecanismo próprio que o plano não cubra melhor |
| 18 | [vadneyk/cloud-coder](https://github.com/vadneyk/cloud-coder) | descartar | Não há nenhum código real: são só arquivos de documentação (SKILL.md em Markdown e plugin.json), sem bytes de código em nenhuma linguagem. |
| 19 | [val-town/plugins](https://github.com/val-town/plugins) | descartar | Pacote TypeScript pequeno (parse/busca/pontuação de SKILL.md para plugins Claude/Codex/Cursor), sem mecanismo de agente ou orquestração que o plano já não cubra com mais profundidade. |
| 20 | [vanszs/qwencloud-generator](https://github.com/vanszs/qwencloud-generator) | descartar | Código real, porém é ferramenta de abuso: registro massivo de contas no Qwen Cloud com aliases de Gmail, rotação de proxies e colheita de chaves de API, sem qualquer mecanismo reaproveitável pelo zylos. |
| 21 | [varnan-tech/opendirectory](https://github.com/varnan-tech/opendirectory) | descartar | É um catálogo/marketing de skills em Markdown para Claude/Codex com um instalador npm; nada de orquestração de agentes, gateway ou mecanismo Rust reutilizável pelo zylos. |
| 22 | [vegastack/oss-notion-markdown-sync](https://github.com/vegastack/oss-notion-markdown-sync) | descartar | Plugin/skill Python para sincronizar Markdown com o Notion (upload/download de mídia e pré-processamento GFM→Notion), sem relação com agentes, orquestração ou qualquer subsistema do zylos. |
| 23 | [velixarai/velixar-claude-plugin](https://github.com/velixarai/velixar-claude-plugin) | descartar | Sem nenhum código real: só Markdown de skills/agent, hooks.json e JSON de configuração de plugin Claude, nada em Rust nem mecanismo executável próprio. |
| 24 | [velt-js/velt-plugin](https://github.com/velt-js/velt-plugin) | descartar | É um plugin de documentação/skills para Cursor e Claude (manifesto, cópia de arquivos .md, validador) voltado ao SDK Velt; quase todo o conteúdo é Markdown, sem mecanismo de orquestração de agentes reaproveitável ao zylos. |
| 25 | [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) | descartar | Coleção de skills de documentação/markdown para React/Vercel com tooling de build em TS/MJS; nada de orquestração de agentes ou mecanismo reaproveitável para o Rust do zylos. |
| 26 | [vercel/vercel-plugin](https://github.com/vercel/vercel-plugin) | descartar | Plugin de skills/hooks para Claude Code em TypeScript (não Rust), cujo código é seleção e injeção de SKILL.md por orçamento de bytes — mecanismo já coberto pelo plano do zylos (37.3, 37.12, 35.8) e sem partes reaproveitáveis num gateway Rust. |
| 27 | [verivus-oss/llm-cli-gateway](https://github.com/verivus-oss/llm-cli-gateway) | descartar | Gateway MCP/CLI em TypeScript/Node bem escrito, mas cobre território que o plano do zylos já endereça (F27 ACP/MCP, F28 provedores locais, 37.7 cache) e não há mecanismo reaproveitável que o plano não cubra |
| 28 | [versori/cli](https://github.com/versori/cli) | descartar | CLI em Go cliente de plataforma SaaS Versori (proxy, deploys, KV, variáveis), sem mecanismo de agente/orquestração reaproveitável e sob licença BSL 1.1 (não Apache como a categoria indicava). |
| 29 | [vibiz-ai/vibiz-claude-plugin](https://github.com/vibiz-ai/vibiz-claude-plugin) | descartar | Plugin de marketing para o Claude Code (skills/commands em Markdown, hook de sugestão pós-commit e instalador npx); quase todo o conteúdo é documentação/prompt, sem mecanismo reaproveitável para o Rust do zylos. |
| 30 | [vicoa-ai/vicoa](https://github.com/vicoa-ai/vicoa) | descartar | Painel/cloud de monitoramento de agentes em Python/Dart/Electron, sem Rust; tudo que é aproveitável (ACP, daemon, acesso pelo celular, aprovação remota) já está coberto pelo plano e a licença AGPL é viral. |
| 31 | [victordibia/autogen-ui](https://github.com/victordibia/autogen-ui) | descartar | UI/tutorial Python/Next.js fino sobre o autogen (TeamManager + FastAPI/WebSocket + frontend React de exemplo), código pequeno, sem mecanismo reaproveitável que o plano do zylos já não cubra |
| 32 | [viettranx/3dviz-pro-max](https://github.com/viettranx/3dviz-pro-max) | descartar | É um kit de skills/plugins para cenas 3D Three.js (visualização, capturas e evals do próprio skill), sem nenhum mecanismo de agentes, gateway, MCP ou orquestração que interesse ao zylos. |
| 33 | [villagesql/villagesql-skills](https://github.com/villagesql/villagesql-skills) | descartar | Pacote de skills/documentação em Markdown para um produto SQL alheio (VillageSQL), sem nenhuma linha de código executável; não há mecanismo reaproveitável para o zylos. |
| 34 | [vinngo/agentmancy](https://github.com/vinngo/agentmancy) | descartar | É só um instalador CLI (TypeScript/Bun) que copia e converte arquivos .md de agentes/skills entre formatos de Claude Code, OpenCode e Gemini; não há runtime de agentes nem mecanismo de orquestração em código. |
| 35 | [vkroz/spec-to-code](https://github.com/vkroz/spec-to-code) | descartar | Código Python real e testado, mas é um gerenciador de itens de trabalho (epic/feat/task) com CLI e servidor HTTP; não traz mecanismo de agente/orquestração reutilizável ao zylos. |
| 36 | [voltagent/awesome-agent-skills](https://github.com/voltagent/awesome-agent-skills) | descartar | Não há código algum: são só 4 arquivos de repositório-lista (README, CONTRIBUTING, LICENSE, .gitignore), 0 bytes de código. |
| 37 | [voltairehq/voltaire-plugin](https://github.com/voltairehq/voltaire-plugin) | descartar | Sem nenhum código real: só 5 arquivos (plugin.json, .mcp.json, README e dois SKILL.md), 0 KB de código, sem licença — é um pacote de skills/docs para Claude Code, não implementação aproveitável. |
| 38 | [voxflowstudio/skills](https://github.com/voxflowstudio/skills) | descartar | É um pacote de skills Claude para design de cartões/promo com download de fontes e renderização de PNG, sem qualquer mecanismo de agentes/orquestração aproveitável. |
| 39 | [vshvedov/elephant-goldfish-plugin](https://github.com/vshvedov/elephant-goldfish-plugin) | descartar | Não há código real: só arquivos de manifesto e SKILL.md em Markdown (bytes de código: nenhuma), sem nenhum mecanismo executável. |
| 40 | [vulca-org/vulca-plugin](https://github.com/vulca-org/vulca-plugin) | descartar | Não há código funcional: é um pacote de distribuição de plugin (manifests JSON e skills em Markdown) com um único script Python que só valida consistência dos manifestos. |
| 41 | [waggle-ai/waggle-claude-code-plugin](https://github.com/waggle-ai/waggle-claude-code-plugin) | descartar | Sem código real: apenas JSON de configuração, .mcp.json e SKILL.md em Markdown, com bytes de código igual a zero. |
| 42 | [wanshuiyin/auto-claude-code-research-in-sleep](https://github.com/wanshuiyin/auto-claude-code-research-in-sleep) | descartar | Coleção Python de pontes MCP que empacotam CLIs de terceiros (claude, codex, cursor, antigravity, gemini, grok) como revisores externos; não é Rust e o plano já cobre agentes externos/ACP/MCP de forma mais completa. |
| 43 | [warrenronsiek/tasktracemcpplugin](https://github.com/warrenronsiek/tasktracemcpplugin) | descartar | Plugin JavaScript específico do ecossistema OpenClaw/Claude que só faz ponta de socket Unix e repassa ferramentas MCP do TaskTrace; nada mecanicamente reaproveitável para um projeto Rust e o plano já cobre MCP, canais e memória. |
| 44 | [wazionapps/nexo](https://github.com/wazionapps/nexo) | descartar | Runtime pessoal de memória/MCP em Python (não Rust) com licença AGPL viral, repositório inchado de marketing, e tudo que interessa ao zylos já coberto pelo plano (F22, F27A, F23). |
| 45 | [websublime/mister-anderson](https://github.com/websublime/mister-anderson) | descartar | Não é código de agente em Rust: é um plugin de hooks bash e prompts .md para o Claude Code, dependente do CLI externo 'bd' (beads), sem mecanismo reaproveitável que o plano não cubra. |
| 46 | [weeglooapi/weegloo-mcp-plugin](https://github.com/weeglooapi/weegloo-mcp-plugin) | descartar | Plugin instalador (JavaScript) para os serviços MCP/skills do Weegloo: sem servidor MCP próprio, sem orquestração de agentes em Rust, nada reaproveitável para o zylos. |
| 47 | [whitegloveai/claude-skills-gov](https://github.com/whitegloveai/claude-skills-gov) | descartar | É um catálogo de skills em Markdown para Claude sobre rotinas municipais (agendas, ofícios, licitações); o único código real é um gerador de catalog.json, sem mecanismo de agentes ou orquestração. |
| 48 | [whitegloveai/claude-skills-k12](https://github.com/whitegloveai/claude-skills-k12) | descartar | Pacote de skills em Markdown para distritos escolares K-12, sem código Rust nem mecanismo de agentes; só um script Python que gera catálogo. |
| 49 | [wholiver/swiftui-design-skill](https://github.com/wholiver/swiftui-design-skill) | descartar | Repositório sem nenhum código: só Markdown de documentação/referência de design SwiftUI (skill de estilo), inaplicável ao projeto Rust do zylos. |
| 50 | [voyager-agent/voyager](https://github.com/voyager-agent/voyager) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### valsecchi75/project-scaffolder — garimpar

- Código: 138 arquivos, 30 KB; linguagens: sh 20 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias dos hooks servem de referência para o 37.3 (ganchos antes/depois de ferramenta) e o 35.7 (filtro de dados sensíveis na ida ao provedor): o snapshot do PreCompact reforça o 37.6 (compactação com foco) e o phase-guard é um caso concreto de política declarativa (32.8). O valor é conceitual e de casos de borda (worktrees, caminhos Windows, falha fechada); o código Bash em si não entra no zylos.
- Já no plano: 37.3, 35.7, 37.6, 32.8, 37.4 (parciais)

✓ Guarda PreToolUse que nega escritas fora da fase do projeto (brainstorm só escreve brief; foundation só wiki/docs), falhando fechado — `hooks/phase-guard.sh` · `ps_deny`
✓ Guarda de segredos que extrai valores de uma pasta secrets/ via awk, mapeia valor→rótulo e nega comandos git add/commit/push que os vazem — `hooks/secrets-lib.sh` · `ps_secret_map`
✓ Guarda que bloqueia qualquer chamada externa (WebFetch, MCP, Artifact) cuja entrada ou arquivos nomeados contenham valor de segredo — `hooks/secrets-guard.sh` · `ps_guard_outward`
✓ Gate de comandos que recusa /3-design, /4-build etc. executados fora da ordem de fases, usando fatos lidos de .scaffolder/phase — `hooks/command-gate.sh` · `ps_field`
✓ Hook PreCompact que grava um snapshot em disco (fase, plano, arquivos não commitados, idade do handoff) e o injeta como instruções do resumo — `hooks/pre-compact.sh` · `SNAP`
✓ Guarda de comandos destrutivos com padrões insensíveis e sensíveis a maiúsculas (git branch -D vs -d) e falha fechada quando as regras somem — `hooks/deny-dangerous.sh` · `HIT`
✓ Biblioteca compartilhada com normalização de caminhos Windows/UNC e resolução do projeto pela pasta .scaffolder/phase mais próxima (worktrees inclusos) — `hooks/lib.sh` · `ps_root_of`
✓ Auto-formatação pós-edição por stack (prettier, black, gofmt, dart format), nunca bloqueando e restrita aos arquivos do projeto — `hooks/auto-format.sh` · `ps_rel`

### vercel-labs/just-bash — garimpar

- Código: 1863 arquivos, 7 KB; linguagens: ts 418 arq., js 8 arq., sh 8 arq., c 2 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas packages/just-bash/LICENSE parcial))
- Serve ao zylos: Ideias de defesa em profundidade e de rede por allowlist/redirect-estrito podem inspirar o egress do F14.3 e a escada de executores do F17; o modelo de aprovação/elicitation do executor dialoga com o F15. Mas é TypeScript e roda shell simulado, não código real, então nada entra diretamente.
- Já no plano: F17.1–F17.12 (escada de executores e sandbox nativo), F14.3 (egress), F15 (aprovação), F30 (code mode) cobrem o papel equivalente; não cobre a simulação de shell puramente em WASM/JS

✓ Implementa um interpretador de shell completo com AST, parser e comandos Unix (awk, sed, grep, curl etc.) rodando sem SO real — `packages/just-bash/src/interpreter/index.ts` · `Interpreter`
✓ Oferece sistema de arquivos montável em memória com overlay e mount, sem tocar o disco real — `packages/just-bash/src/fs/mountable-fs/index.ts` · `MountableFs`
✓ Camada de rede com allowlist de URLs, controle de redirecionamento e fetch seguro para comandos como curl — `packages/just-bash/src/network/index.ts` · `createSecureFetch`
✓ Módulo de defesa em profundidade que monitora globals perigosos de JavaScript durante a execução de scripts e registra violações — `packages/just-bash/src/security/index.ts` · `DefenseInDepthBox`
✓ Executor voltado a agentes com tipos de aprovação, elicitation e definição de ferramentas expondo o shell como tool de LLM — `packages/just-bash-executor/src/index.ts` · `createExecutor`
✓ Tratamento de regex de usuário centralizado e limitado para evitar ReDoS em grep/sed/awk — `packages/just-bash/src/regex/index.ts` · `createUserRegex`
✓ Engine de busca compartilhada usada por grep e rg com modos de regex básico/estendido/fixo/perl — `packages/just-bash/src/commands/search-engine/index.ts` · `searchContent`
✓ Exporta API compatível com Vercel Sandbox (classe Sandbox e Command) para simular execução de comandos — `packages/just-bash/src/index.ts` · `Sandbox`

### vincentkoc/tokenjuice — garimpar

- Código: 1048 arquivos, 139 KB; linguagens: ts 226 arq., mjs 61 arq., py 8 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A mecânica de 'wrap' de comando com captura limitada de saída e posterior redução/classificação serve de referência para o item 35.8 (poda de resultados antes de compactar contexto) e para a meta de eficiência de tokens do F25.2. A estratégia de integrar-se a harnesses de terceiros via hooks/instruções marcadas é o oposto do zylos (que é o próprio harness) e não serve. Não há Rust, MCP, RAG nem orquestração aqui.
- Já no plano: 35.8 (contexto em 3 camadas com poda de resultados), 35.1 (recibos de execução) e F25.2 (eficiência de tokens) já cobrem o mecanismo aproveitável; a parte de instaladores para ~100 harnesses não tem equivalente nem necessidade no plano (F27 cobre ACP/A2A/MCP)

✓ O núcleo expõe classificação de execuções e artefatos de saída, com chaves de ambiente para habilitar estatísticas e diretório de artefatos — `src/index.ts` · `classifyExecution`
✓ A CLI tem comandos 'reduce', 'reduce-json' e 'wrap', que envolvem comandos de shell para capturar e compactar a saída com limite de bytes (padrão 16 MiB) — `src/cli/main.ts` · `runWrappedCommand`
✓ Existe protocolo JSON de redução parseado da entrada, com opção --no-omit e verificação de regras — `src/cli/main.ts` · `parseReduceJsonRequest`
✓ Para cada harness, o projeto instala blocos de instrução marcados (begin/end) em arquivos como AGENTS.md, orientando o agente a usar 'tokenjuice wrap' em comandos com saída longa — `src/hosts/agentinit/index.ts` · `installAgentInitInstructions`
✓ Instalador para Claude Code com hooks PreToolUse/PostToolUse, além de dezenas de hosts equivalentes (codex, cursor, gemini-cli, qwen-code etc.) — `src/index.ts` · `installClaudeCodeHook`
✓ Os instaladores têm proteções de caminho real: recusam escrita através de symlinks e fora do diretório do projeto, com backup antes de escrever — `src/hosts/aether/index.ts` · `createSymlinkGuard`
✓ Modo de instalação instrutivo é explicitamente 'advisory' (beta): só insere texto de orientação, sem assumir a execução do comando — `src/hosts/adal/index.ts` · `installAdalInstructions`

### virtuslab/orca — garimpar

- Código: 860 arquivos, 44 KB; linguagens: scala 346 arq., sh 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de implementação para o F37 (laço de revisão com findings estruturados, o zylos cuidando dos próprios PRs) e para o 27B/27.9 (drivers de agentes externos Claude e Codex com eventos de fio tipados). O rastreio de custo por papel de agente e as sessões duráveis retomáveis são padrões concretos aplicáveis ao rastro e à durabilidade do zylos.
- Já no plano: 27.9-27.13 (agentes externos Claude/Codex), 37.1 e 37.17 (PRs próprios e laço de revisão), 37.5 (checkpoints/sessões), 34.11 (custos por provedor/agente), F27B

✓ Trait de agente com camadas de capacidade de ferramentas (ReadOnly, NetworkOnly, NoTools), pin de modelo, tier barato e esforço de raciocínio por backend, tipado por BackendTag — `tools/src/main/scala/orca/agents/Agent.scala` · `Agent`
✓ Laço de revisão estruturado com findings identificados, pedidos de correção e re-review, além de revisores por especialidade (segurança, performance, testes) via prompts — `flow/src/main/scala/orca/review/ReviewLoop.scala` · `ReviewLoop`
✓ Backend Claude dirigido por stream-json com decodificador próprio de blocos de conteúdo e recusa de permissão tratada como tipo — `claude/src/main/scala/orca/backend/claude/ClaudeBackend.scala` · `ClaudeBackend`
✓ Backend Codex dirigido por JSONL com eventos de entrada tipados — `codex/src/main/scala/orca/backend/codex/CodexBackend.scala` · `CodexBackend`
✓ Rastreio de custo por agente e papel (ex.: subtotal de gastos dos revisores) com tabela de preços separada no dispatcher de eventos — `flow/src/main/scala/orca/events/CostTracker.scala` · `CostTracker`
✓ Sessões duráveis nomeadas que sobrevivem a crash/resume do fluxo, distintos dos chats efêmeros em execução — `flow/src/main/scala/orca/Session.scala` · `FlowSession`
✓ Automação de PR: abertura de PR a partir do branch, resumo por modelo barato e marcador de comentário do orca — `flow/src/main/scala/orca/pr/openPrFromBranch.scala` · `openPrFromBranch`
✓ CLI com subcomandos run/view/edit/create/fork/continue que propagam código de saída do subprocesso e retomam sessões gravadas — `shell/src/main/scala/orca/shell/cli/Cli.scala` · `CliCommands`

### vivganes/brownfield-code-surgeon — garimpar

- Código: 205 arquivos, 30 KB; linguagens: ts 51 arq., tsx 21 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de aprovação entre fases gravadas em arquivo, tradução de eventos de stream com deduplicação de artefatos e replay de estado SSE ao conectar são ideias aproveitáveis para o laço de governança/aprovação (F14/F15) e o rastro do cockpit (F23.9/30.7). As falas de 7 fases também informam o F31 (coordenador de projetos). O código em si é TypeScript e não entra direto no zylos.
- Já no plano: F14 (14.5, 14.6), F15 (15.4), F23 (23.9), F30 (30.7), F31

✓ Pipeline de 7 fases (plan, map, break, cover, implement, refactor, finish) que carrega prompts de agente de arquivos Markdown por fase — `packages/core-prompts/src/index.ts` · `loadPrompt`
✓ Runner que usa a API de sessões gerenciadas da Anthropic, com bootstrap de sessão, tradução de eventos SSE e gravação de artefatos no repositório — `packages/managed-runner/src/cli.ts` · `bootstrapFinishSession`
✓ Tradutor de eventos de sessão que extrai escritas de artefatos e controla falha/aborto do stream — `packages/managed-runner/src/index.ts` · `translateEvent`
✓ Execução de pipeline com marcação de fase falha em uncaughtException/unhandledRejection (crash recovery) — `packages/sdk-runner/src/cli.ts` · `markActivePhaseFailedSync`
✓ Hooks de plugin Claude que interceptam pre/post tool-use e exigem aprovação por arquivo — `packages/plugin/src/hooks/pre-tool-use.ts` · `pre-tool-use`
✓ Runtime de aprovação por fase gravada em arquivo, lida pelo runner entre fases — `packages/plugin/src/runtime/require-approval.ts` · `require-approval`
✓ Servidor HTTP que transmite eventos, vitals, plan e seams via SSE com replay do estado ao conectar — `packages/ui/server/index.ts` · `handleStream`
✓ Arquivos compartilhados de eventos, vitals, aprovações e parsers de teste como contrato entre runner e UI — `packages/shared/src/index.ts` · `event-writer`

### vostride/agent-qa — garimpar

- Código: 4175 arquivos, 31 KB; linguagens: ts 1551 arq., tsx 195 arq., mjs 27 arq., sh 3 arq., cjs 1 arq.; licença detectada: LICENSE.md: # Functional Source License, Version 1.1, ALv2 Future License  (modelo: Functional Source License 1.1 (ALv2 Future License) — source-available, não copiável diretamente)
- Serve ao zylos: Ideias e padrões, não código (TS, licença FSL): a matriz de crash/kill-matrix systematic pode fortalecer os testes de caos (13.8) e o item 34.2 (rastro com falha vira teste hermético); o leitor único de evidências e recusas tipadas dialogam com o livro de evidências do F14 (14.4-14.6); o log JSONL com reparo e a recuperação de fila durável servem de referência para F18/F20.
- Já no plano: Parcialmente: 13.8, 34.2, 14.4-14.6, 35.1, F18/F20 cobrem as ideias centrais; sem mecanismo não coberto que justifique análise a fundo

✓ Núcleo de invocação de runs com recusas tipadas (id não cunhado vs. id já em uso) como costura compartilhada entre hosts — `packages/agent-local/src/index.ts` · `createRunInvocationCore`
✓ Leitor único de blobs de evidência compartilhado por análise, artefato de run e dashboard — `packages/agent-local/src/index.ts` · `createEvidenceBlobReader`
✓ Recuperação de fila durável de jobs composta por entrada dedicada antes da composição normal do agente local — `packages/agent-local/src/index.ts` · `composeJobRecovery`
✓ Log de sessão JSONL com recusas nomeadas (sessão ocupada, id inválido, arquivo recusado) e reparo de log meio-escrito — `packages/agent-local/src/index.ts` · `createJsonlSessionLog`
✓ Capacidades executadas só via invokeFunction com registro e classe de erro que cruza o barrel, nunca a spec — `packages/agent/src/index.ts` · `invokeFunction`
✓ Compaction de chat como hook com contabilidade de tokens e replay para mensagens do modelo — `packages/agent/src/index.ts` · `maybeCompact`
✓ Telemetria com costura de mascaramento de segredos declarados antes do transporte — `packages/analytics/src/index.ts` · `maskEventForSend`
✓ Contrato de propriedade/arquitetura com lint de barrel que limita classes de pacote e veda SDKs de provedor — `packages/arch/src/index.ts` · `AGENT_QA_ARCH_OWNERSHIP_CONTRACT`

### waitdeadai/llm-dark-patterns — garimpar

- Código: 557 arquivos, 56 KB; linguagens: sh 39 arq., py 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os gates determinísticos (count drift, fake-cite, credential-leak-in-handoff, approval-sneak, phantom tool call) podem virar filtros no laço do agente do zylos (F14) e no verificador independente (14.10), como checagem barata antes do juiz por LLM (32.3). Os packs de locale (pt incluído) e o formato de fixtures são diretamente reutilizáveis para os evals do F22/F26.
- Já no plano: Parcial: 32.3 (juiz de objetivo por evidência), 34.2 (rastro como teste de regressão), 14.3/14.10 (egress e verificador independente); detecção determinística de desvios de honestidade e vazamento em handoffs não está coberta

✓ Gate determinístico que bloqueia respostas quando a contagem declarada contradiz a enumeração própria (fração/porcentagem errada, 'N de M' impossível, contagem de lista divergente), abstendo em caso de ambiguidade — `lib/count_drift.py` · `check_r3`
✓ ~40 hooks bash que rodam como Stop hooks do Claude Code e retornam exit 2 para bloquear respostas com padrões como sycophancy, cliffhanger, fake-cite, credential leak em handoff e vazamento de credenciais — `hooks/hooks.json` · `no-credential-leak-in-handoff`
✓ Carregador de pacotes de regras por locale com override via XDG, que concatena seções [seção] de arquivos .txt em alternância de regex — `lib/packs.sh` · `load_pack_section`
✓ Pipeline de avaliação que roda claude -p como alvo e juiz, e mede precisão/recall/F1 de cada hook contra o juiz (metodologia DarkBench) — `evaluation/eval.py` · `hook_fires`
✓ Comparação head-to-head entre os hooks bash e um motor Rust de rule packs YAML (agentcloseout-physics), com hash estável dos pacotes de regras — `evaluation/rescore_v1_rust.py` · `rule_pack_hash`
✗ Suite de testes de estresse com fixtures JSON por hook, cobrindo casos positivos, negativos e de borda (payload vazio, JSON malformado, stop_hook_active) — `tests/stress/no-credential-leak-in-handoff/positive/01-anthropic-key-in-task.json` · `claude_call`

### wanshuiyin/anti-autoresearch — garimpar

- Código: 65 arquivos, 96 KB; linguagens: py 12 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de 'evidência ancorada por span + adjudicador determinístico que rebaixa achados não ancorados' e o avaliador com defeitos sintéticos injetados como portão de CI servem diretamente aos itens F14 (livro de evidências, 14.4-14.6) e 32.3 (juiz de objetivo por evidência), e ao 34.2 (rastro vira teste de regressão). É Python, não Rust, então a reimplementação é conceitual, mas os contratos (schemas, regras de âncora, peso zero para impressões) são reutilizáveis.
- Já no plano: Parcialmente: 14.4-14.6 (livro de evidências), 32.3 (juiz de objetivo por evidência) e 34.2 (regressão hermética) cobrem a intenção; o mecanismo de âncora de span e o eval com defeitos injetados não estão especificados em detalhe no índice.

✓ Extrai de LaTeX/PDF um ledger de afirmações verificáveis (números, citações, escopo) ancorado por span e hash sha256 do artefato — `tools/build_claim_ledger.py` · `extract_from_latex`
✓ Verificações aritméticas puras (sem LLM) que detectam melhorias percentuais declaradas que contradizem os operandos e números de destaque ausentes das tabelas — `tools/check_numeric_consistency.py` · `check_delta`
✓ Adjudicador determinístico que rebaixa achados não ancorados no ledger e críticos sem explicação alternativa, garantindo que nenhum modelo defina severidade — `tools/adjudicate_findings.py` · `_anchored`
✓ Ferramenta que grava refutações de forma atômica, validando contraprovas contra o ledger e abortando se qualquer outro campo do achado mudar (digest sha256) — `tools/attach_refutation.py` · `_digest_without_refutation`
✓ Harness de avaliação que injeta 8 defeitos conhecidos em um fixture limpo e exige precisão/recall dos detectores como portão de CI — `eval/run_eval.py` · `evaluate`
✓ Corrupções sintéticas com asserção de que cada padrão a substituir existe no fixture, para que a corrupção nunca seja silenciosamente inócua — `eval/corrupt.py` · `apply_corruption`
✓ Rastreio determinístico de densidade de hedge defensivo com peso de veredito zero, separado dos achados de integridade — `tools/check_ai_style.py` · `check_defensive_hedge`
✓ Inventário determinístico de artefatos com hash e derivação do nível de observabilidade por regra fixa — `tools/build_manifest.py` · `derive_level`

### wasayabid/agent-trace-triage — garimpar

- Código: 28 arquivos, 28 KB; linguagens: mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os algoritmos de detecção de loop (repetição direta por callHash, ping-pong, retry sem progresso com janela e limiares configuráveis) e a taxonomia de baldos de falha poderiam ser portados para Rust como um módulo de diagnóstico sobre o rastro do F14 (zylos-agente/src/rastro.rs), alimentando o detector de regressão do 34.2 e o CLI. O parser multi-formato é descartável: o zylos já tem seu próprio formato de rastro.
- Já no plano: parcial: F14.6 (rastro), 34.2 (rastro com falha vira teste de regressão) e 35.1 (recibos de execução) cobrem a infraestrutura de rastro, mas nenhum item cobre explicitamente detecção de loops/ping-pong nas chamadas de ferramenta

✓ Detecta três padrões de loop em chamadas de ferramenta: repetição direta por callHash, ping-pong A-B-A-B e retry sem progresso em janela deslizante — `skills/agent-trace-triage/scripts/lib/detect-loops-core.mjs` · `detectLoops`
✓ Classifica a falha em baldos heurísticos (recovery_policy, tool_execution, tool_selection, state_orchestration) com recomendações — `skills/agent-trace-triage/scripts/lib/detect-loops-core.mjs` · `classifyFailure`
✓ Parser de rastros multi-formato (JSON, JSONL, spans, runs, steps, messages) que normaliza nomes/args de ferramenta e gera hash SHA-256 de 16 hex da chamada — `skills/agent-trace-triage/scripts/lib/parse-trace-core.mjs` · `parseTraceContent`
✓ Hash determinístico de chamada usa serialização JSON estável com chaves ordenadas — `skills/agent-trace-triage/scripts/lib/stable-json.mjs` · `stableStringify`
✓ CLI que produz relatório JSON com código de saída (0 sem loop, 1 com loop, 2 erro), usável em CI — `skills/agent-trace-triage/scripts/detect-loops.mjs` · `main`
✓ Relatório completo de triagem em Markdown com baldos ligados a taxonomia de falhas e próximos passos — `skills/agent-trace-triage/scripts/triage.mjs` · `renderMarkdown`
✓ Fixtures de teste cobrindo loop direto, ping-pong, erro de execução e run saudável, mais teste de scripts — `tests/scripts.test.mjs` · `detectLoops`

### weave-os/router — garimpar

- Código: 4263 arquivos, 31 KB; linguagens: go 1223 arq., ts 170 arq., tsx 120 arq., py 105 arq., sh 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias de roteamento por classificador com replay contrafactual (avaliar política de troca de modelo contra observações gravadas antes de servir), geração tipada de catálogo de preços com verificação de staleness e warmup de modelos servem aos itens 32.16 (roteador por classificador), 25.2 (eficiência de tokens) e 35.2 (gasto contabilizado). O código em Go não é diretamente aproveitável no zylos em Rust, mas os mecanismos e o formato de evidência/replay são referência forte.
- Já no plano: 32.16, 25.2, 35.2, 37.7 (parcialmente); o replay contrafactual de política de roteamento e o fixture canônico de benchmark não têm item equivalente no índice

✓ Aquece todos os modelos do catálogo enviando requisições de inferência reais ao gateway, com pinagem de modelo via cabeçalho e despin por /unforce-model — `cmd/router-warmup/main.go` · `executeWarmup`
✓ Replay determinístico de uma política de troca de modelo sobre observações JSONL: avalia decisões por bucket de sessão, soma razões e grava traço com SHA-256 do input — `cmd/replay-switch-policy/main.go` · `replay`
✓ Gera tabelas de preços por modelo (input, output, multiplicadores de cache read/write) a partir do catálogo para JSON do benchmark e TypeScript tipado — `cmd/genprices/main.go` · `buildBenchJSON`
✓ Provisiona fixture de benchmark com banco PostgreSQL próprio, roda migrações e seed canônico e emite evidência de escalonamento (classificador ativo/sombra) em arquivo fresco — `cmd/benchmark-fixture/main.go` · `runCanonicalSeed`
✓ Projeção da política de inferência em Markdown/JSON com modo check que falha quando a documentação gerada está defasada — `cmd/geninferencepolicy/main.go` · `checkFile`
✓ Ferramenta de rotação/verificação de rosters de política com comandos de serving, release e export testados — `cmd/policyctl/main.go` · `run`
✓ Requisitos de candidatos do roteador gerados de registro centralizado de políticas, com verificação de staleness — `cmd/gencandidaterequirements/main.go` · `RouterCandidateRequirementsJSON`
✗ Migrations versionadas de sessão pin, billing, feedback e telemetria de custos confirmam persistência real em Postgres — `db/migrations/0031_api-key-spend-cap.down.sql` · `db/migrations`

### urbanairship/agent-tools — descartar

- Código: 217 arquivos, 135 KB; linguagens: py 15 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial: é um conector vertical para o serviço Urban Airship. No máximo, o padrão de renovação proativa de token OAuth e o wrapper de elicitação com fallback são padrões que o zylos já planeja cobrir (27A, 37.16).
- Já no plano: não

✓ Servidor MCP FastMCP que expõe ferramentas de push notification, canais, segmentos e migração de SDK do Airship — `server.py` · `FastMCP`
✓ Autenticação OAuth 2.0 client_credentials com renovação proativa de token em tarefa de fundo com back-off — `tools/api.py` · `_token_refresh_loop`
✓ Classe de auth que troca client_id/secret por JWT e cria httpx.AsyncClient autenticado — `tools/auth.py` · `AirshipAuth`
✓ Wrapper de elicitação MCP com degradação para parâmetros quando o cliente não suporta elicitação — `tools/elicitation.py` · `elicit_with_fallback`
✓ Verificação de build iOS/Android montando MCP externo (XcodeBuildMCP) ou instruções manuais, com parser de erros de xcodebuild — `tools/build.py` · `parse_xcode_build_errors`
✓ Grande biblioteca de skills em Markdown com exemplos JSON, mais docs do que código — `skills/api/push-notification/SKILL.md` · `SKILL.md`
✓ Validação de caminho de projeto do usuário confinado a raízes permitidas — `server.py` · `_resolve_project_path`
✓ Parser de migração de versões de SDK com geração de dicas de rollback — `tools/migration_parser.py` · `generate_rollback_hint`

### usmanmughaltaleemabad/one-shot-plugin — descartar

- Código: 970 arquivos, 21 KB; linguagens: py 460 arq., sh 6 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend de marketplace FastAPI com routers de agentes, autenticação, assinaturas e pagamentos, inicializando tabelas no startup — `marketplace/backend/main.py` · `app.include_router`
✓ Orquestrador de testes de integração que roda scripts via subprocess e gera relatório Markdown com resultados por fase/gap — `RUN_INTEGRATION_TESTS.py` · `run_test_file`
✓ Hook PreToolUse que bloqueia comandos git perigosos (commit de segredos, force push para main) lendo JSON da ferramenta no stdin — `hooks/block-bad-commands.sh` · `INPUT`
✓ Hook PostToolUse que valida escritas: py_compile para Python, frontmatter YAML em Markdown e shebang em shell — `hooks/validate-after-write.sh` · `INPUT`
✓ Script de bump de versão que altera plugin.json, sincroniza SHA no marketplace.json e infere tipo de bump de conventional commits — `scripts/bump_version.py` · `bump_type_from_commit`
✓ Hook de fim de sessão que lista 'beads' abertos e mudanças não commitadas (lembretes, não funcionalidade de agente) — `hooks/session-end.sh` · `OPEN_COUNT`
✓ Vasta pasta de scripts legados/arquivados de geração de código (DDD, CQRS, compliance), indicando projeto de prompts/documentação, não runtime — `.archive/legacy-scripts/phase5_strangler_pattern.py` · `phase5_strangler_pattern`

### ussumant/llm-wiki-compiler — descartar

- Código: 46 arquivos, 26 KB; linguagens: ps1 1 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: a ideia de 'wiki compilada' já está coberta pela memória/RAG (F22, 34.20) e o grafo de visualização não é mecanismo novo. Apenas conceito de documentação derivada de fontes, que o plano já contempla.
- Já no plano: F22 (22.4 fatiamento por estrutura, 34.20 memória em três camadas com wiki)

✓ Servidor HTTP sem dependências que parseia Markdown compilado e expõe grafo de conhecimento em JSON — `plugin/visualize/server.js` · `loadGraph`
✓ Extrai arestas entre tópicos por fontes compartilhadas (limiar fixo de 3 fontes em comum) — `plugin/visualize/server.js` · `extractSourcePaths`
✓ Parser simples de frontmatter e seções de artigos Markdown — `plugin/visualize/server.js` · `parseFrontmatter`
✓ Script PowerShell que copia um protocolo de compilação para repositórios-alvo com anexo de configuração inline — `deploy-protocol.ps1` · `Get-ConfigAppendix`
✓ Contraparte POSIX do deploy com resolução de diretório de saída via jq e guarda de sobrescrita — `deploy-protocol.sh` · `build_appendix`
✗ O grosso do repositório são arquivos .md de comandos/skills/templates de prompt, não código — `plugin/skills/wiki-compiler/SKILL.md` · `SKILL.md`
✗ Hooks de sessão do plugin em JSON (manifest de hook, não implementação) — `plugin/hooks/hooks.json` · `hooks.json`

### utkarshjain98/forge — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório contém apenas LICENSE, README.md e um SKILL.md, sem nenhum arquivo de código-fonte — `skills/forge/SKILL.md` · `SKILL.md`
✗ Linguagens de código: nenhuma (0 bytes), tamanho total 0 KB — `README.md` · `README.md`
✗ Licença MIT, mas sem mecanismo implementado para avaliar — `LICENSE` · `LICENSE`

### utopia5327/revit-bim — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte; só .md, .json e LICENSE — `README.md` · `revit-bim`
✓ Definições de subagentes são apenas prompts em Markdown (acc-agent, bim-agent, project-setup-agent) — `agents/bim-agent.md` · `bim-agent`
✓ Skills são instruções em Markdown para operações do Revit/ACC (clash detection, export IFC, etc.) — `skills/clash-detection/SKILL.md` · `clash-detection`
✓ Hooks declarados apenas como configuração JSON, sem implementação de código — `hooks/hooks.json` · `hooks`
✗ Plugin empacotado para marketplace do Claude Code, não um sistema executável próprio — `.claude-plugin/plugin.json` · `plugin`
✗ Configurações de editor e settings como único outro conteúdo não-Markdown — `.vscode/settings.json` · `settings`
✗ Licença MIT declarada no repositório — `LICENSE` · `LICENSE`

### utterodev/uttero-plugins — descartar

- Código: 31 arquivos, 32 KB; linguagens: ts 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é cliente de um SaaS proprietário de voz (uttero.dev), não um mecanismo genérico. No máximo a ideia de canais de voz como canal de aprovação/comunicação, que o plano já trata em F15.8/F20 com os próprios canais (Telegram etc.).
- Já no plano: não

✓ Servidor MCP em TypeScript que expõe ferramentas de chamada de voz (call_user, reply, send_text, end_call, list_calls) e faz proxy HTTP autenticado para a API do serviço — `plugin/bin/bridge.ts` · `ListToolsRequestSchema`
✓ Login por código de pareamento de 8 caracteres trocado em /api/pair/exchange por access_token/refresh_token/device_id — `plugin/bin/login.ts` · `exchangePairCode`
✓ Credenciais persistidas em ~/.uttero/credentials.json com modo 600 e refresh de token on-demand por processo de bridge — `plugin/bin/bridge.ts` · `getAccessToken`
✓ CLI em commander com comandos login/logout/setup/status/bridge que apenas orquestra o plugin — `cli/src/index.ts` · `bridgeCommand`
✓ setup-mcp escreve configuração de servidor MCP (command bun + caminho do bridge) em .mcp.json ou settings.json global — `plugin/bin/setup-mcp.ts` · `mcpServers`
✓ Prompt de sistema extenso embutido no capabilities.instructions com regras de filtragem de ruído de ASR, quick_reply e tom de voz — `plugin/bin/bridge.ts` · `instructions`
✓ Tratamento de 402 com mensagens de cota/plano amarradas ao billing do serviço externo — `plugin/bin/bridge.ts` · `CallToolRequestSchema`

### v0latix/claude-code-architecture — descartar

- Código: 117 arquivos, 30 KB; linguagens: sh 7 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: os hooks de checkpoint/squash e o bloqueio de arquivos sensíveis já são cobertos de forma mais robusta pelos itens 37.3, 37.5 e F14/F15 do plano, e o resto é conteúdo de prompts em Markdown para outro harness.
- Já no plano: 37.3 (ganchos do laço do agente), 37.5 (checkpoints e voltar atrás), F14 (governança e egress)

✓ Instalador bash que copia módulos de agentes/skills/workflows em Markdown para a pasta .claude de um projeto alvo, resolvendo dependências entre módulos declaradas em arrays associativos — `install.sh` · `install_module`
✓ Atualizador que lê metadados de instalação (versão, módulos) de um JSON no projeto alvo e reinstala a partir de um clone raso do repositório remoto — `update.sh` · `clone_remote_repo`
✓ Hook PostToolUse que cria commits de checkpoint automáticos no git após edições, ignorando arquivos sensíveis como .env e chaves — `.claude/hooks/scripts/checkpoint-commit.sh` · `CHANGED_FILES`
✓ Hook Stop que conta commits de checkpoint e os comprime em um único commit via reset --soft mais commit único — `.claude/hooks/scripts/squash-checkpoints.sh` · `CHECKPOINT_COUNT`
✓ Hook PreToolUse que bloqueia escrita em arquivos sensíveis (env, chaves, locks) por casamento de padrões de nome, retornando exit 2 — `.claude/hooks/scripts/security-scanner.sh` · `BLOCKED_PATTERNS`
✓ Hook Node que monitora uso de tokens do payload do hook e emite avisos de contexto restante com estado anti-spam em arquivo temporário — `.claude/hooks/scripts/context-monitor.js` · `THRESHOLDS`
✓ Hook de auto-formatação que roda prettier/black/gofmt/shfmt conforme a extensão do arquivo escrito — `.claude/hooks/scripts/auto-format.sh` · `FILE_PATH`

### vadneyk/cloud-coder — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em linguagem de programação (6 arquivos, 0 KB de código) — `README.md` · `cloud-coder`
✓ É empacotado como plugin do Claude Code, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `name`
✓ Define três skills em Markdown puro, sem implementação executável — `skills/audit-loop/SKILL.md` · `description`
✓ Skill de acompanhamento de progresso é só texto instrutivo — `skills/check-progress/SKILL.md` · `description`
✓ Skill de fila de execução é só texto instrutivo — `skills/run-queue/SKILL.md` · `description`
✓ Licença MIT presente apenas como arquivo de licença — `LICENSE` · `MIT`

### val-town/plugins — descartar

- Código: 43 arquivos, 12 KB; linguagens: ts 5 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável diretamente (é TS, e o zylos já tem sistema de skills mais completo). A ideia de validar skills no build com limites de tamanho do frontmatter poderia inspirar um detalhe do item 37.12, mas não traz mecanismo novo.
- Já no plano: 37.12 (skills completas) e F38/35.x cobrem skills, assinatura e curadoria

✓ Parser de frontmatter YAML de SKILL.md com validação zod que retorna null em vez de erro quando um skill é malformado — `src/parseSkill.ts` · `parseSkill`
✓ Busca de skills por tokens case-insensitive com pesos diferentes para meta e corpo, retornando resultados ordenados por pontuação — `src/search.ts` · `searchSkills`
✓ Pontuador de relevância local que pondera nome (10), descrição (5), triggers (5) e corpo (1) para fundir skills oficiais e pessoais numa escala comparável — `src/scoreSkill.ts` · `scoreSkill`
✓ Script de build que compila SKILL.md em TypeScript tipado, validando nome (regex minúsculas, máx 64 chars) e descrição (máx 1024) como portão de validação — `scripts/build.mjs` · `parseSkill`
✓ Sincroniza versões dos manifests de plugin (Claude, Codex, Cursor) com a versão do package.json para evitar drift — `scripts/sync-plugin-version.mjs` · `setAt`
✓ Só 43 arquivos, 12 KB de código TS/mjs; é um catálogo de skills em Markdown, não um agente ou orquestrador — `src/types.ts` · `Skill`
✗ Manifests de plugin/marketplace para Claude, Codex e Cursor, com skills de Val Town (blob-storage, oauth, sqlite-storage) — `plugin/.claude-plugin/plugin.json` · `marketplace.json`

### vanszs/qwencloud-generator — descartar

- Código: 13 arquivos, 72 KB; linguagens: py 6 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Automatiza cadastro em massa no Qwen Cloud gerando variantes de e-mail Gmail com pontos para burlar limite de um registro por conta — `generate_email_list.py` · `generate_variants`
✓ Coordena workers que rodam o script de signup por conta, com rotação e marcação de proxies usados — `run.py` · `run_one`
✓ Testa proxies via CONNECT e descarta os que falham antes de cada tentativa de registro — `run.py` · `probe_proxy`
✓ Faz signup/login com Playwright, seleciona país aleatório e extrai a chave de API do painel — `qwencloud_full.py` · `_detect_page`
✓ Lê a caixa Gmail via API para puxar códigos OTP de verificação automaticamente — `qwencloud_full.py` · `_read_verification_code`
✓ Armazena e renova tokens OAuth de várias contas Gmail para ler os OTPs — `gmail_auth.py` · `refresh_access_token`
✓ Normaliza aliases de Gmail (pontos/plus) para a caixa real, confirmando o abuso de aliases como contas distintas — `gmail_auth.py` · `normalize_gmail`
✓ Roda o bot em display virtual Xvfb com navegador headed para evitar bloqueio do Cloudflare — `run_hidden.sh` · `Xvfb`

### varnan-tech/opendirectory — descartar

- Código: 603 arquivos, 37 KB; linguagens: py 42 arq., ts 39 arq., js 10 arq., sh 8 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo inspiração de formato de skills (SKILL.md + frontmatter + evals.json), mas o F37.12 já cobre skills com carregamento progressivo e o plano não precisa deste catálogo de marketing.
- Já no plano: 37.12 (skills completas), 34.8/34.9 (skills geradas e pacote de método); formato de skill já previsto

✓ CLI em TypeScript com Commander que só instala/atualiza/remove skills de um registro para alvos como claude, codex e gemini — `packages/cli/src/index.ts` · `installSkill`
✓ Catálogo de ~50 skills é um dicionário estático de nomes para categorias de marketing/GTM, não código de agentes — `packages/cli/src/categories.ts` · `SKILL_CATEGORIES`
✓ Cada 'skill' é essentially SKILL.md + referências em Markdown; o código executável são scripts Python avulsos de scraping/GTM — `skills/twitter-GTM-find-skill/twitter-GTM-find/scripts/src/index.ts` · `evaluateICP`
✓ Exemplo de script de skill: servidor FastAPI que baixa vídeo, roda modelo TribeModel e calcula score de engajamento — nada ligado a orquestração de agentes — `skills/meta-tribeV2-skill/server/server.py` · `calculate_engagement`
✓ Script de skill que gera kit de lançamento em Markdown a partir de URL de repositório GitHub — `skills/oss-launch-kit/scripts/run.py` · `build_product_brief`
✓ Empacotamento npm com pnpm workspace e build de registro via scripts — `scripts/build-registry.ts` · `buildRegistry`
✗ Distribuição como plugin do Claude via marketplace.json e plugin.json — `.claude-plugin/plugin.json` · `plugin`

### vegastack/oss-notion-markdown-sync — descartar

- Código: 17 arquivos, 24 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Baixa mídia de URLs pré-assinadas S3 do Notion para ativos locais e reescreve os caminhos no markdown — `skills/notion-markdown-sync/scripts/notion_media.py` · `cmd_download`
✓ Faz upload de arquivos locais via File Upload API do Notion e resolve as URLs hospedadas — `skills/notion-markdown-sync/scripts/notion_media.py` · `upload_file`
✓ Pré-processador que detecta automaticamente se o markdown já está no formato do Notion e só converte quando necessário — `skills/notion-markdown-sync/scripts/notion_preprocess.py` · `preprocess`
✓ Converte tabelas GFM para o formato HTML de tabela do Notion — `skills/notion-markdown-sync/scripts/notion_preprocess.py` · `convert_pipe_table`
✓ Detecta conteúdo do Notion por marcadores fora de blocos de código — `skills/notion-markdown-sync/scripts/notion_preprocess.py` · `is_notion_format`
✓ Transformações inline protegendo code spans e links — `skills/notion-markdown-sync/scripts/notion_preprocess.py` · `process_inline`
✗ Empacotado como skill/plugin do Claude, não como biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### velixarai/velixar-claude-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente único definido como prompt em Markdown de bibliotecário, sem lógica — `agents/velixar-librarian.md` · `velixar-librarian`
✗ Repositório não contém código: linguagens em bytes = nenhuma, tamanho 0 KB, nenhum arquivo .rs/.py/.ts na árvore — `README.md` · `(nenhum símbolo de código — sem código no repositório)`
✗ É um plugin Claude com manifesto de plugin e configuração MCP declarativa, não implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são apenas instruções em Markdown para o Claude interpretar (remember, recall, reflect, contradict, session, setup) — `skills/velixar-remember/SKILL.md` · `SKILL.md`
✗ Hooks declarados apenas como configuração JSON do plugin, não implementação própria — `hooks/hooks.json` · `hooks.json`
✗ Configuração MCP apenas apontando para serviço externo do Velixar, sem cliente/servidor MCP no repo — `.mcp.json` · `.mcp.json`

### velt-js/velt-plugin — descartar

- Código: 575 arquivos, 19 KB; linguagens: mjs 4 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (o manifesto gerado declara MIT, mas não há LICENSE na árvore))
- Serve ao zylos: nada
- Já no plano: não (skills e integridade de plugins já têm itens próprios, 37.12 e 32.9/35.4, que não precisam deste repo)

✓ O build apenas gera manifestos JSON do plugin e a configuração de servidores MCP externos (velt-installer via npx e docs em URL), sem implementar servidor MCP nenhum — `scripts/build.mjs` · `buildManifestAndMcp`
✓ O deploy copia SKILL.md e regras .mdc para pastas locais do Cursor (~/.cursor/skills e ~/.cursor/rules) usando cpSync, sem lógica de agentes — `scripts/deploy-skills.mjs` · `CURSOR_SKILLS`
✓ O script de sync descobre pastas com SKILL.md e as copia recursivamente para os plugins Cursor e Claude, filtrando .git, node_modules e evals — `scripts/sync-agent-skills.mjs` · `copySkill`
✓ O validador confere existência de arquivos, parse de JSON e checagem de path traversal nos manifestos; é verificação estática, não execução — `scripts/validate.mjs` · `checkPathTraversal`
✓ O pipeline docs-sync só imprime a ordem de estágios e valida pré-requisitos; o próprio comentário diz que a execução dos agentes seria feita pelo Claude Code fora do script — `docs-sync/bin/run-pipeline.sh` · `run_stage`
✗ O conteúdo dos 'agentes' e 'skills' é documentação do SDK Velt (comentários, CRDT, cursores, webhooks) em Markdown, não código executável — `skills/velt-crdt-best-practices/SKILL.md` · `SKILL.md`

### vercel-labs/agent-skills — descartar

- Código: 445 arquivos, 34 KB; linguagens: mjs 90 arq., ts 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada — o conteúdo é prompt/skill em markdown para agentes que editam código React/Vercel, não um mecanismo de execução, orquestração ou memória; no máximo serviria de inspiração de formato para skills (37.12), mas o plano já cobre isso.
- Já no plano: não

✓ Pipeline que compila arquivos de regras markdown em um AGENTS.md consolidado com seções, impactos e exemplos — `packages/react-best-practices-build/src/build.ts` · `generateMarkdown`
✓ Parser de arquivos de regras que extrai frontmatter, impacto, exemplos e referências de markdown — `packages/react-best-practices-build/src/parser.ts` · `parseRuleFile`
✓ Extração de casos de teste bons/ruins dos exemplos das regras para avaliação por LLM — `packages/react-best-practices-build/src/extract-tests.ts` · `extractTestCases`
✓ Catálogo configurável das skills (react-best-practices, react-native-skills, composition-patterns) com mapas de seção — `packages/react-best-practices-build/src/config.ts` · `SKILLS`
✓ Orquestrador de sanitizadores que descarta recomendações sem citação e mantém trilha de sanitização — `skills/vercel-optimize/lib/sanitizers/index.mjs` · `applySanitizers`
✓ Registro de gates de diagnóstico específicos da plataforma Vercel (rota lenta, cold start, CWV etc.) — `skills/vercel-optimize/lib/gates/index.mjs` · `gates`
✓ Lista de scanners de código para detectar problemas de cache/imagem/middleware em projetos Next.js — `skills/vercel-optimize/lib/scanners/index.mjs` · `scanners`
✗ Skills entregues majoritariamente como SKILL.md, AGENTS.md e regras markdown; o zip de deploy-to-vercel sequer tem pasta de código — `skills/deploy-to-vercel/SKILL.md` · `SKILL.md`

### vercel/vercel-plugin — descartar

- Código: 543 arquivos, 118 KB; linguagens: mjs 27 arq., ts 21 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript acoplado a hooks do Claude Code/Cursor. As ideias (orçamento de bytes por injeção de contexto, dedup por sessão, médico de diagnóstico) já aparecem no plano como 35.8, 37.3, 37.12 e zylos-cli doutor.
- Já no plano: 37.3, 37.12, 35.8, 17.8 (doutor); skills e contexto já cobertos em F37 e F34.20

✓ CLI 'explain' simula o pipeline de seleção de skills: casamento por caminho/comando/import, boost do profiler, ranking e plano de injeção com teto de bytes e fallback para resumo — `src/cli/explain.ts` · `explain`
✓ Simula a injeção com orçamento de bytes: primeira skill sempre entra completa, as seguintes caem para resumo ou são descartadas por teto MAX_SKILLS=3 ou por budget — `src/cli/explain.ts` · `simulateInjection`
✓ Comando 'doctor' faz autodiagnóstico do plugin: valida mapa de skills, risco de timeout de hook por número de padrões e detecta arquivos .md.tmpl desatualizados — `src/commands/doctor.ts` · `doctor`
✓ Carregador compartilhado que constrói e valida o mapa de skills a partir do frontmatter de SKILL.md, retornando diagnósticos de build — `src/shared/skill-map-loader.ts` · `loadValidatedSkillMap`
✓ Camada de compatibilidade que normaliza entradas de hook entre plataformas (detecta Claude Code vs Cursor por campos como conversation_id) e formata a saída de permissão/contexto — `hooks/compat.mjs` · `normalizeInput`
✓ Deduplicação de skills por sessão via arquivos de claim em tmpdir (criação exclusiva com openSync 'wx') e log de auditoria JSONL das injeções — `hooks/hook-env.mjs` · `tryClaimSessionKey`
✓ Hook de sessão que empacota contexto em partes dentro de um orçamento de bytes (9 kB), dividindo seções de Markdown com continuação '(continued)' — `hooks/inject-claude-md.mjs` · `buildInjectClaudeMdOutputs`

### verivus-oss/llm-cli-gateway — descartar

- Código: 1108 arquivos, 1044 KB; linguagens: ts 159 arq., mjs 50 arq., sh 9 arq., js 6 arq., go 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o zylos já é Rust e o plano cobre gateway de modelos (F28), ACP como agente/cliente (27.15-27.28), MCP e cache de prompt (37.7). Ideias portáveis são pequenas: a guarda https-ou-loopback e o classificador de conteúdo do compressor, já próximas do que F28.2 e o egress fazem.
- Já no plano: 27.15-27.28 (ACP), 28.1-28.6 (provedores locais, http interno), 37.7 (cache de prompt), 30.5 (TypeScript gerado)

✓ Runtime ACP real com gates fail-closed, bridge de permissões via ApprovalManager, spawn de processo provider e teardown garantido — `src/acp/runtime.ts` · `runAcpRequest`
✓ Cliente HTTP compartilhado com guarda https-ou-loopback, teto de 50MB, timeout e cancelamento por AbortSignal — `src/api-http.ts` · `isHttpsOrLoopbackUrl`
✓ Adaptadores de provedor API (OpenAI-compatible, Anthropic, xAI Responses) com modelo de continuidade tipado por kind — `src/api-provider.ts` · `OpenAiCompatibleProvider`
✓ Compressor nativo de texto de resposta com rotas de conteúdo (json/log/ansi/plain) e regra de nunca inflar — `src/compressor/index.ts` · `NativeCompressor`
✓ Classificador de conteúdo que desvia sequências ANSI perigosas para identity antes de transformar — `src/compressor/router.ts` · `classify`
✓ Bootstrapper desktop em Go com comandos start/stop/doctor/tunnel/uninstall e execução argv sem shell — `installer/main.go` · `run`
✓ Resolução de modelo com allowlist por provedor e erro tipado — `src/api-request.ts` · `resolveApiModel`
✓ Extração defensiva de usage de tokens do _meta do ACP session/prompt, sem fabricar contagens — `src/acp/runtime.ts` · `extractAcpPromptUsage`

### versori/cli — descartar

- Código: 213 arquivos, 15 KB; linguagens: go 131 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Business Source License 1.1 (cabeçalhos dos fontes; Change Date 2030-03-01, depois Apache-2.0) — não livre para uso imediato)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente CLI em Go (cobra) para uma plataforma SaaS: gerencia conexões, projetos, ambientes, KV, notificações e usuários via API da Versori, não um framework de agentes — `pkg/cmd/connections.go` · `newConnectionsCommand`
✓ A licença real do código é Business Source License 1.1 com Change Date em 2030-03-01, não a Apache-2.0 listada (LICENSE existe mas os fontes declaram BSL) — `main.go` · `main`
✓ Gera tipos de cliente a partir de um spec OpenAPI (oapi-codegen) da API da Versori, típico de SDK administrativo de plataforma — `pkg/api/v1/generate.go` · `generate`
✓ Proxy local para projetos da plataforma Versori, recurso de plataforma SaaS sem relação com execução de agentes — `pkg/cmd/projects/proxy.go` · `proxy`
✓ Único conteúdo de skills é documentação Markdown do SDK da Versori (SKILL.md, cli-usage.md), não código de agente — `skills/coding-versori-sdk/SKILL.md` · `SKILL.md`
✓ Instalação via script shell com download de release do GitHub e verificação de checksum; nada de runtime de agentes — `install.sh` · `latest_version`
✗ CLI também funciona como plugin para Claude Code e Cursor via manifests de marketplace, mas apenas empacotando a própria CLI — `.claude-plugin/plugin.json` · `plugin.json`

### vibiz-ai/vibiz-claude-plugin — descartar

- Código: 21 arquivos, 6 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente) e 37.12 (skills) já cobrem o que aqui existe, em forma própria

✓ Instalador em Node que só encadeia chamadas ao CLI `claude` para adicionar o marketplace e instalar o plugin, com fallback manual — `cli/bin/vibiz.js` · `tryRun`
✓ Hook pós-commit em shell que filtra commits (merge, diff pequeno, temas chatos, palavras de segurança) e emite um `systemMessage` sugerindo `/vibiz:post` — `plugins/vibiz/hooks/post-commit-suggest.sh` · `sec_pattern`
✓ Dedupe por sessão usando arquivo cookie em TMPDIR com `CLAUDE_SESSION_ID` — `plugins/vibiz/hooks/post-commit-suggest.sh` · `cookie`
✗ Plugin é só configuração: JSON de marketplace/plugin e `.mcp.json`, sem código Rust ou biblioteca — `plugins/vibiz/.claude-plugin/plugin.json` · `plugin.json`
✗ Skills e comandos são arquivos Markdown de prompt, não código executável — `plugins/vibiz/skills/project-match/SKILL.md` · `SKILL.md`

### vicoa-ai/vicoa — descartar

- Código: 2642 arquivos, 189 KB; linguagens: py 452 arq., dart 430 arq., tsx 350 arq., ts 286 arq., sh 10 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é Python/TypeScript/Dart, não Rust, e o valor (controle remoto de agentes pelo celular, ACP, daemon) já é coberto por F27C, F20, 25.3 e 32.12. Apenas a ideia do timeout de escrita em SSE é uma curiosidade de robustez replicável em poucas linhas.
- Já no plano: F27C (ACP 27.15-27.28), F20 (daemon 20.1-20.3), 25.3/32.12 (acesso pelo celular), F15 (aprovação fora do cockpit 15.8)

✓ Backend FastAPI que agrega roteadores de agentes, máquinas, tarefas e automações sob /api/v1, com autenticação Supabase JWT e CORS para o desktop local — `backend/src/backend/main.py` · `app.include_router`
✓ Servidor unificado que monta um servidor MCP (streamable-http em /mcp/) junto da API REST no mesmo processo, compartilhando lifespan — `backend/src/servers/app.py` · `mcp.http_app`
✓ CLI Python que orquestra agentes externos (claude, codex, opencode, cursor etc.) por ACP genérico e RPC próprio, com daemon de máquina em segundo plano — `backend/src/vicoa/cli.py` · `GENERIC_ACP_AGENT_CHOICES`
✓ Scheduler que despacha execuções agendadas de agentes via RPC do daemon, além de dispatcher de tarefas e renovação de leases de presença — `backend/src/servers/app.py` · `AutomationScheduler`
✓ Shell Electron que gera nonce e porta livre, sobe o daemon como filho, espera healthz e lida com deep links vicoa:// para OAuth — `apps/desktop/src/main.ts` · `DaemonManager`
✓ Middleware que faz timeout de escrita em streams SSE para sockets em CLOSE_WAIT não travarem o event loop — `backend/src/servers/app.py` · `SseWriteTimeoutMiddleware`
✓ App móvel Flutter com Supabase/Firebase/RevenueCat, catálogo de agentes ACP e chat com os agentes da máquina do usuário — `apps/mobile/lib/main.dart` · `PurchasesConfiguration`

### victordibia/autogen-ui — descartar

- Código: 73 arquivos, 23 KB; linguagens: py 13 arq., tsx 11 arq., ts 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor FastAPI que faz ponte entre POST /generate e streaming por WebSocket com ConnectionManager por sessão — `autogenui/web/app.py` · `ConnectionManager`
✓ Gerenciador que carrega TeamConfig de JSON e executa streaming do time com cancellation token — `autogenui/manager.py` · `TeamManager`
✓ Fábrica que instancia agentes, modelos, ferramentas e condições de terminação a partir de configuração — `autogenui/provider.py` · `Provider`
✓ Ferramenta criada por exec() de código em string via _func_from_string — padrão inseguro, sem sandbox, oposto ao F17 do zylos — `autogenui/provider.py` · `_func_from_string`
✓ Modelos de dados do time (AgentConfig, TeamConfig, TerminationConfig) com Literal de tipos — `autogenui/datamodel/app.py` · `TeamConfig`
✓ Fluxo trivial sender/receiver que só chama initiate_chat do autogen — `autogenui/flow.py` · `Flow`
✓ Frontend é build estático do Next.js commitado (chunks minificados) mais código React de exemplo com reactflow — `frontend/src/components/nodes/agent.tsx` · `AgentNode`

### viettranx/3dviz-pro-max — descartar

- Código: 2112 arquivos, 44 KB; linguagens: js 218 arq., py 37 arq., tsx 21 arq., ts 13 arq., mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin de geração de cenas 3D com Three.js, não um sistema de agentes: o scaffold configura renderer, câmera, rig de órbita e pós-processamento (bloom, vignette) — `skills/3dviz-pro-max/templates/scaffold-vite-threejs/main.js` · `createRenderLoop`
✓ Publica um contrato de visualização com views nomeadas e capturas determinísticas para screenshots, voltado a demos de renderização — `skills/3dviz-pro-max/templates/kits/_harness/main.js` · `installViewer`
✓ A pasta evals/ guarda execuções before/after do skill com capturas PNG e checklists, não código de orquestração — `evals/skill-behavior/before-after-2026-09/with-skill-run4/src/main.js` · `createSelection`
✓ O harness de kits injeta metadados de captura e conta triângulos para prova visual, sem relação com agentes — `skills/3dviz-pro-max/templates/kits/_harness/main.js` · `__kitAdvance`
✓ Interação do usuário se limita a seleção de objetos por raycaster e navegação de câmera na cena — `evals/skill-behavior/before-after-2026-09/with-skill-run2/src/main.js` · `choose`
✓ Distribuição é como plugin Claude/marketplace e site estático em React, sem servidor, daemon ou CLI — `site/src/App.tsx` · `App`

### villagesql/villagesql-skills — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código: 34 arquivos, todos Markdown/JSON/imagens, nenhum trecho de código encontrado — `README.md` · `README`
✗ Empacotado como plugin do Claude/Codex (marketplace), não como biblioteca Rust ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills apenas documentam domínio VillageSQL (docs, extensões, instalação via Docker) — `skills/vsql-docs/SKILL.md` · `SKILL.md`
✗ Skill de construção de extensões é só checklist e guias de fases em texto — `skills/vsql-extension-builder/references/rust-workflow.md` · `rust-workflow.md`
✗ Instalação de servidor dependente de Docker, sem executor nem sandbox próprio — `skills/vsql-install-server/references/docker-extension-build.md` · `docker-extension-build.md`
✗ Configuração de MCP apenas como JSON de configuração do cliente, sem implementação de servidor — `mcp_config.json` · `mcp_config.json`

### vinngo/agentmancy — descartar

- Código: 16 arquivos, 19 KB; linguagens: ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que copia arquivos de agentes/skills para diretórios de configuração de cada runtime, global ou local — `bin/install.ts` · `getGlobalDir`
✓ Converte frontmatter e nomes de ferramentas do formato Claude Code para o formato OpenCode — `bin/install.ts` · `convertToOpencode`
✓ Converte agentes para o formato do Gemini CLI, mapeando nomes de ferramentas como Read para read_file — `bin/install.ts` · `convertToGeminiAgent`
✓ Converte skills para TOML do Gemini, extraindo description do frontmatter e colocando o corpo em prompt — `bin/install.ts` · `convertToGeminiToml`
✓ Cópia recursiva de diretórios transformando .md por runtime, inclusive com layout plano para OpenCode — `bin/install.ts` · `copyDir`
✓ Desinstalação que remove os arquivos instalados do runtime escolhido — `bin/install.ts` · `uninstall`
✓ Suporte a desinstalar com flags --uninstall/-u e escolha de runtime por flags --claude/--opencode/--gemini/--all — `bin/install.ts` · `getDirName`
✗ Os agentes e skills são só Markdown (prompts), sem código executável de orquestração — `agents/agentmancy-agent-builder.md` · `SKILL`

### vkroz/spec-to-code — descartar

- Código: 262 arquivos, 78 KB; linguagens: py 42 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de essencial: o zylos já cobre gestão de execução, aprovação e projetos com coordenador em fases próprias (F31, F37). No máximo inspiração conceitual nos portões de 'definition of ready' e invalidação de revisão de ancestrais, mas em outro domínio e linguagem.
- Já no plano: F31 (projetos com coordenador), 37.13 (subagentes declarados) e 34.3 (coordenação no mesmo repositório) cobrem melhor o que este projeto tenta resolver

✓ CLI em typer com dezenas de subcomandos (new, move, close, ready, waiting-on) decorados com wrapper de erros de storage e trava de mutação — `taskman/src/taskman/cli.py` · `_storage_errors`
✓ Servidor HTTP com autenticação por token Bearer, cookies de sessão do navegador, CSP e despacho de operações de ciclo de vida por reflexão sobre anotações de tipo — `taskman/src/taskman/server.py` · `OPERATIONS`
✓ Regras de ciclo de trabalho independentes do backend: portões de definição de pronto, revisão com resultado pass/fail e invalidação de revisão dos ancestrais — `taskman/src/taskman/lifecycle.py` · `ready_gates`
✓ Detecção de ciclos em grafo de dependências por DFS colorido, ignorando referências desconhecidas — `taskman/src/taskman/model/graph.py` · `find_cycles`
✓ Verificações de integridade que geram achados (erro/aviso) para dependências desconhecidas e ciclos — `taskman/src/taskman/integrity.py` · `check_dependencies`
✓ Deploy em Google Cloud Run com Cloud SQL, Secret Manager e job de migração de schema — `deploy/gcp/deploy.sh` · `deploy`
✓ Código é Python, não Rust; é gestão de backlog, não gateway de modelos, sandbox, memória/RAG nem coordenação de agentes — `taskman/pyproject.toml` · `taskman`
✗ Suite extensa de testes de comandos, servidor, UI, SQL e contrato de storage — `taskman/tests/test_server.py` · `test_server`

### voltagent/awesome-agent-skills — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas .gitignore, CONTRIBUTING.md, LICENSE e README.md, sem nenhum arquivo de código — `README.md` · `(nenhum símbolo — nenhum arquivo de código encontrado)`
✗ Resumo declara 4 arquivos, 0 KB e linguagens de código: nenhuma — `README.md` · `(nenhum símbolo — nenhum arquivo de código encontrado)`
✗ Licença MIT presente apenas como arquivo de licença do repositório-lista — `LICENSE` · `(nenhum símbolo — arquivo de licença, sem código)`
✗ Único conteúdo adicional é guia de contribuição, típico de lista curada, não de implementação — `CONTRIBUTING.md` · `(nenhum símbolo — só documentação)`

### voltairehq/voltaire-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas 5 arquivos, todos de configuração, documentação ou definição de skill, sem nenhum fonte — `README.md` · `README.md`
✗ Manifesto de plugin para Claude Code (.claude-plugin), não um projeto Rust ou biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP de terceiros embutida no pacote, não um servidor ou cliente MCP implementado — `.mcp.json` · `.mcp.json`
✗ Skill única chamada voltaire definida só em Markdown, sem código que a execute — `skills/voltaire/SKILL.md` · `SKILL.md`
✗ Segunda skill de status, também só documentação, sem lógica ou testes — `skills/voltaire-status/SKILL.md` · `SKILL.md`
✗ Relatório declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado', confirmando ausência total de implementação — `README.md` · `(nenhum arquivo de código encontrado)`

### voxflowstudio/skills — descartar

- Código: 597 arquivos, 17 KB; linguagens: sh 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash idempotente que baixa woff2 de fontsource/Fontshare e gera fonts.css e MANIFEST.md com licenças — `skills/card/scripts/download-fonts.sh` · `do_fontsource`
✓ Script Node com Playwright que renderiza HTML em PNG e escreve um audit.json de overflow/elementos fora da viewport — `skills/card/scripts/render-cards.mjs` · `auditPage`
✓ Motor de empacotamento recursivo que espelha CSS e woff2 de CDN mantendo estrutura relativa e renomeia famílias de fontes — `skills/card/scripts/download-fonts.sh` · `do_packaged`
✓ Parser de argumentos de CLI para razões de aspecto customizadas (a:b) e viewport exato WIDTHxHEIGHT — `skills/card/scripts/render-cards.mjs` · `viewportFromArgs`
✓ Auditoria de página que enumera elementos visíveis e coleta outOfBounds/overflow para validação visual automática — `skills/card/scripts/render-cards.mjs` · `htmlFiles`
✓ Praticamente todo o repositório é binário: ~590 dos 597 arquivos são woff2 de fontes — `skills/card/assets/fonts/MANIFEST.md` · `Total bundle`
✗ Distribuição como plugin Claude Code com marketplace e registro — `.claude-plugin/plugin.json` · `marketplace.json`

### vshvedov/elephant-goldfish-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 10 arquivos, todos documentação/manifesto, sem bytes de código em nenhuma linguagem — `README.md` · `elephant-goldfish`
✓ Skills são apenas instruções em Markdown para workflows genéricos (brainstorm, correção de bug, nova funcionalidade) — `plugins/elephant-goldfish/skills/brainstorm/SKILL.md` · `brainstorm`
✓ Skill de revisão pré-commit como texto de prompt, sem lógica — `plugins/elephant-goldfish/skills/precommit-review/SKILL.md` · `precommit-review`
✓ Skill de PRD (documento de requisitos) só com conteúdo de prompt — `plugins/elephant-goldfish/skills/prd/SKILL.md` · `prd`
✗ Plugin empacotado para o marketplace do Claude Code, não um sistema independente — `plugins/elephant-goldfish/.claude-plugin/plugin.json` · `plugin.json`
✗ Metadados de listagem no marketplace, sem código de plugin — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Arquivo de política de privacidade, confirmando que não há componente executável — `PRIVACY.md` · `PRIVACY.md`

### vulca-org/vulca-plugin — descartar

- Código: 34 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que valida apenas consistência de versões, nomes e URLs entre manifestos JSON do plugin, sem lógica de agentes — `scripts/validate_plugin.py` · `validate`
✓ Carregamento de JSON dos manifestos para checagem de contrato de distribuição — `scripts/validate_plugin.py` · `load_json`
✓ Checagem de que o conjunto de skills na raiz e no plugin aninhado é idêntico (só diretórios Markdown) — `scripts/validate_plugin.py` · `root_skills`
✓ Skills do plugin são apenas arquivos Markdown de instruções, sem implementação — `skills/decompose/SKILL.md` · `decompose`
✓ Skill de brainstorm visual também só documentação, nenhum código executável — `skills/visual-brainstorm/SKILL.md` · `visual-brainstorm`
✓ Manifesto de marketplace do Codex como dado declarativo, não mecanismo — `.agents/plugins/marketplace.json` · `vulca`
✓ Configuração de hooks declarativa em JSON, sem código associado no repositório — `hooks/hooks.json` · `hooks`

### waggle-ai/waggle-claude-code-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código (nenhuma linguagem com bytes de código); só JSON, Markdown e LICENSE. — `README.md` · `skills`
✗ Plugin se registra como marketplace de plugins Claude (manifesto declarativo, não executável). — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin declarativo que apenas aponta hooks e skills. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP declarada como JSON, sem implementação. — `.mcp.json` · `.mcp.json`
✗ Hooks definidos apenas como configuração JSON, sem lógica própria. — `hooks/hooks.json` · `hooks.json`
✗ Skills são arquivos de instrução em Markdown (como invocar/agendar/buscar agentes), sem implementação. — `skills/invoke-agent/SKILL.md` · `SKILL.md`
✗ Skill de busca de agentes é só documentação de prompt. — `skills/search-agents/SKILL.md` · `SKILL.md`
✗ Licença MIT presente no repositório. — `LICENSE` · `LICENSE`

### wanshuiyin/auto-claude-code-research-in-sleep — descartar

- Código: 776 arquivos, 126 KB; linguagens: py 75 arq., sh 17 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, e o zylos já planeja AgentesExterno (claude/codex/ACP) com isolamento e governança próprios. No máximo, a ideia de política deny gravada atomicamente para proteger revisores de terceiros é um detalhe que o item 27.8-27.10 já supera.
- Já no plano: 27.8, 27.9, 27.10, 27.11, 27.15-27.28 (F27: agentes externos, ACP, MCP)

✓ Servidor MCP que invoca o CLI claude em modo revisão com --permission-mode plan e MCP vazio para evitar que o revisor delegue de volta — `mcp-servers/claude-review/server.py` · `build_command`
✓ Ponte MCP que roda `codex exec` como subprocesso, com sandbox configurável (read-only, workspace-write, danger-full-access) e memória de thread em arquivo JSON — `mcp-servers/codex-exec/server.py` · `run_codex`
✓ Bridges preservam contrato de sessão {threadId, content} com progress notifications, ping e cancelamento durante execução do filho — `mcp-servers/antigravity-exec/server.py` · `CallOutcome`
✓ Proteção de leitura para cursor-agent implementada escrevendo política deny em .cursor/cli.json e substituindo atomicamente a cada chamada — `mcp-servers/cursor-exec/server.py` · `write_guard_policy`
✓ Parser tolerante que lida com CLI 2.x (array JSON) e 1.x (NDJSON), procurando o evento terminal 'result' — `mcp-servers/claude-review/server.py` · `parse_claude_json`
✓ Monitor Tkinter só de leitura de ~/.claude, sem dependências externas nem chamadas de rede — `aris-monitor/run.sh` · `scanner`
✓ Repositório é majoritariamente documentação: ~560 dos 776 arquivos são SKILL.md e tutoriais em docs/tutorials, com pouco código executável real — `docs/SKILLS_CATALOG.md` · `SKILL`
✗ Servidor MCP de jobs com estados terminais, checagem de PID viva em Windows via OpenProcess e serialização atômica de job JSON — `mcp-servers/codex-image2/server.py` · `is_pid_alive`

### warrenronsiek/tasktracemcpplugin — descartar

- Código: 33 arquivos, 33 KB; linguagens: js 6 arq., sh 3 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27A-27B (servidor/cliente MCP), 35.7 (conteúdo não confiável), F20/F31 (canais e sessões) já cobrem tudo isso em Rust nativo

✓ Registra um plugin que monta ponte de socket Unix, canal e ferramentas MCP no ciclo de vida do gateway OpenClaw — `index.js` · `register`
✓ Cliente MCP que despacha conexão por stdio usando o SDK @modelcontextprotocol resolvido da instalação do OpenClaw — `src/tasktrace-mcp-client.js` · `callTaskTraceMcp`
✓ Ponte de socket Unix com reconexão automática, descoberta de caminhos candidatos em /tmp e cadeia serializada de mensagens — `src/socket-bridge.js` · `createTaskTraceSocketBridge`
✓ Handler de mensagens do canal que resolve sessão do agente, montando sessionKey e chamando runEmbeddedPiAgent com prompt estruturado — `src/tasktrace-agent.js` · `createTaskTraceSocketMessageHandler`
✓ Prompt de sistema marca explicitamente o conteúdo do usuário como não confiável dentro de tags XML para resistir a injeção — `src/tasktrace-agent.js` · `buildInitialPrompt`
✓ Registra seis ferramentas que leem recursos MCP do TaskTrace (overviews, atividades, recursos) e truncam blobs base64 — `src/tasktrace-tools.js` · `registerTaskTraceMcpTools`
✓ Plugin de canal com envio de texto via socket e relatório de status do bridge — `src/channel.js` · `tasktraceChannelPlugin`
✓ Script de empacotamento de release em zip para distribuição do plugin — `scripts/clawhub-pack.sh` · `clawhub-pack.sh`

### wazionapps/nexo — descartar

- Código: 1290 arquivos, 604 KB; linguagens: py 412 arq., sh 31 arq., js 5 arq., ts 4 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (viral, incompatível com uso confortável no zylos))
- Serve ao zylos: nada diretamente: o código é Python, não reaproveitável num projeto Rust, e as ideias (memória semântica, doctor em camadas, continuidade de sessão, dashboard) já estão em F22, F17.8/27.14, F37.5 e F23. Só valeria como referência conceitual de UX do doctor por tier.
- Já no plano: F22 (memória semântica local), F27A (servidor MCP), 27.14 (diagnóstico zylos-cli doutor), F23 (cockpit), F37.5 (checkpoints/continuidade)

✓ Servidor MCP em Python com FastMCP, hot-reload de plugins e encerramento com watchdog de hard-exit ao receber sinal — `src/server.py` · `_shutdown_handler`
✓ CLI extensa com subcomandos de doctor em camadas (boot/runtime/deep), skills, scripts agendados e sondagem MCP via subprocess stdio — `src/cli.py` · `run_doctor`
✓ Orquestrador de diagnóstico que roda provedores por tier, agrega resultados e calcula duração — `src/doctor/orchestrator.py` · `run_doctor`
✓ Continuidade de sessão com bundle de retomada, snapshots e auditoria escritos no banco — `src/server.py` · `build_resume_bundle`
✓ Ferramentas de memória v2 com busca, timeline, observações, estatísticas e manutenção expostas como ferramentas MCP — `src/server.py` · `handle_memory_search`
✓ Dashboard web FastAPI/Jinja2 com modelo de ameaças próprio, tabelas SQLite próprias e gating de recursos por produto — `src/dashboard/app.py` · `_dashboard_lifespan`
✓ Plugin TypeScript para OpenClaw que troca a memória do host por ponte MCP para o runtime NEXO, com auto-recall antes do agente e captura de diário no fim da sessão, com escape de injeção de prompt — `openclaw-plugin/src/index.ts` · `formatMemoryContext`

### websublime/mister-anderson — descartar

- Código: 54 arquivos, 8 KB; linguagens: sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código; no máximo confirma o desenho dos ganchos do laço do agente (37.3) e da verificação de estado de subagente (37.13), que o plano já cobre com implementação própria em Rust
- Já no plano: 37.3 (ganchos do laço do agente), 37.13 (subagentes declarados com limites), F14 (governança no laço do agente)

✓ Hooks de sessão apenas injetam texto de lembrete (system-reminder) e dependem do CLI externo 'bd'; não há motor de orquestração — `hooks/inject-core-loop.sh` · `core-loop`
✓ O contexto de tarefas na sessão é montado chamando o CLI 'bd' (bd list/bd ready/bd blocked) e git status, imprimindo texto no terminal — `hooks/session-start.sh` · `CLAUDE_PROJECT_DIR`
✓ Aplica o conceito de ganchos no laço do agente: um PreToolUse grava entrada pendente em KV do 'bd' e um Stop verifica se o subagente definiu o estado exigido, bloqueando com exit 2 em caso de falha — `hooks/verify-state.sh` · `bd set-state`
✓ Injeção condicional de disciplina: quando a ferramenta Agent despacha um subagente '-supervisor', insere lembrete de skills no prompt — `hooks/inject-discipline-reminder.sh` · `subagent_type`
✓ Os 'agentes' são apenas arquivos de instruções Markdown (architect, code-reviewer, qa-gate etc.), sem qualquer implementação — `agents/qa-gate.md` · `qa-gate`
✓ Estrutura de plugin para Claude Code (manifesto do plugin/marketplace), não uma biblioteca ou binário — `hooks/hooks.json` · `hooks`
✗ As skills são documentação .md para o Claude Code, não código executável — `skills/core-loop/SKILL.md` · `SKILL.md`

### weeglooapi/weegloo-mcp-plugin — descartar

- Código: 215 arquivos, 104 KB; linguagens: js 18 arq., mjs 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI interativo que instala skills/rules/config MCP nos IDEs (Cursor, Claude Code, Codex, Antigravity, Android Studio) — `installer-cli/src/cli.js` · `parseCliArgs`
✓ Resolve flags/env/TTY em configuração de instalação, com validação de conflitos e modo não interativo — `installer-cli/src/cli.js` · `resolveConfig`
✓ Verifica o token via GET /v1/me e reprompta até validar antes de gravar no config MCP — `installer-cli/src/index.js` · `resolveValidToken`
✓ Gera manifest embutido dos skills/rules com filtro por país e variantes — `scripts/build-installer-manifest.mjs` · `buildSkills`
✓ Escreve servidor MCP remoto (httpUrl + Bearer PAT) e servidor stdio local no mcp.json do Android Studio — `installer-cli/src/androidstudio.js` · `installAndroidStudio`
✓ Publica anúncio de release no CMA do Weegloo com controles de tamanho e publicação em duas etapas — `scripts/post-announcement.mjs` · `requiredSetting`
✓ Helper de release npm com portões humanos (bump e --yes) e preflight — `installer-cli/scripts/release.mjs` · `decideVerdict`
✓ Remoção reversa da instalação (skills, regras, tokens e estado) — `installer-cli/src/uninstall.js` · `runUninstall`

### whitegloveai/claude-skills-gov — descartar

- Código: 199 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python único que varre plugins/ e regenera o catalog.json lendo frontmatter e seção 'When to Use' dos SKILL.md — `scripts/build-catalog.py` · `parse_frontmatter_description`
✓ Metadados fixos dos 13 plugins municipais (nome, exibição, ícone) embutidos no script — `scripts/build-catalog.py` · `PLUGIN_META`
✓ Converte nomes kebab-case em Title Case para exibição no catálogo — `scripts/build-catalog.py` · `title_case`
✓ Extrai os primeiros bullets da seção '## When to Use' de cada SKILL.md para resumo no catálogo — `scripts/build-catalog.py` · `extract_when_to_use_bullets`
✓ Todos os demais 198 arquivos são SKILL.md com exemplos e referências em Markdown (documentação de prompts, não código executável) — `plugins/council-ops/skills/minutes-drafter/SKILL.md` · `roberts-rules-quick-reference`
✓ Não há Rust, nem lógica de agente, gateway, memória ou execução em nenhum arquivo — `catalog.json` · `skill_count`
✗ Coleção de skills municipais empacotadas como marketplace do Claude Code (plugin.json por plugin) — `.claude-plugin/marketplace.json` · `marketplace`

### whitegloveai/claude-skills-k12 — descartar

- Código: 208 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada tecnicamente; no máximo os SKILL.md ilustram o formato de skill com frontmatter, formato que o item 37.12 já cobre.
- Já no plano: 37.12 (skills completas), 37.13; nada deste repo oferece além disso

✓ Repositório com 208 arquivos quase todos SKILL.md, exemplos e referências em Markdown; a única linguagem de código é Python com 1 arquivo — `catalog.json` · `marketplace`
✓ Script Python que varre plugins/, extrai frontmatter YAML e seção 'When to Use' de cada SKILL.md e regenera catalog.json — `scripts/build-catalog.py` · `build`
✓ Parser de frontmatter por regex para o campo description de cada skill — `scripts/build-catalog.py` · `parse_frontmatter_description`
✓ Gera entradas de catálogo com slash_command e caminho de SKILL.md por skill — `scripts/build-catalog.py` · `find_example_path`
✗ Conteúdo é domínio educacional (educação especial, Título I, comunicação com pais), sem relação com gateway de modelos ou orquestração — `plugins/special-education/skills/iep-meeting-prep/SKILL.md` · `SKILL.md`
✗ Instalação como plugin/marketplace do Claude, não biblioteca ou executor reutilizável — `.claude-plugin/marketplace.json` · `marketplace.json`

### wholiver/swiftui-design-skill — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Templates são especificações de marca em Markdown — `templates/brand-spec.md` · `brand-spec`
✓ Tamanho informado de 0 KB confirma ausência de código real — `README.md` · `README`
✗ Não há nenhum arquivo de código-fonte em nenhuma linguagem; bytes de código: nenhuma — `metadata.json` · `metadata`
✗ Conteúdo é um skill de instruções em Markdown (SKILL.md), não biblioteca nem executável — `SKILL.md` · `SKILL`
✗ Referências de design (anti-slop, review, layout) são documentos, não módulos — `references/layout-patterns.md` · `layout-patterns`
✗ Extensões Swift descritas como texto de referência, não como código compilável — `references/swift-extensions.md` · `swift-extensions`

### voyager-agent/voyager — indisponível

repositório inexistente ou privado
