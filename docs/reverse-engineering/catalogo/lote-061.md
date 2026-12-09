# Catálogo — lote 061

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 43 · indisponível 1 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [burntsushi/ripgrep](https://github.com/burntsushi/ripgrep) | garimpar | Código Rust real e maduro de busca de texto em arquivos; o zylos não tem busca rápida de conteúdo em código no plano, mas não é mecanismo central de agente, vale só como dependência de qualidade. |
| 2 | [chenxingyuu/claude-channel-feishu](https://github.com/chenxingyuu/claude-channel-feishu) | garimpar | Código TypeScript real e bem escrito (servidor MCP que faz ponte Feishu↔sessão Claude Code) com mecanismos de gate de acesso e retransmissão de permissão úteis como referência, mas não reutilizável diretamente num projeto Rust e já coberto em essência pelo plano. |
| 3 | [cli/cli](https://github.com/cli/cli) | garimpar | CLI madura de GitHub em Go com mecanismos concretos reaproveitáveis (mock de API com CA própria, testes de aceitação txtar, skills de agente), mas quase tudo que interessa ao zylos já está coberto pelas fases F34/F37. |
| 4 | [cssmith615/chuck-plugin](https://github.com/cssmith615/chuck-plugin) | garimpar | Hooks Python reais para Claude Code que injetam regras por relevância com orçamento de tokens e detectam contradição com decisões registradas — mecanismo concreto que complementa memória/governança, embora fora do escopo Rust direto. |
| 5 | [danny-avila/librechat](https://github.com/danny-avila/librechat) | garimpar | Plataforma TS de chat de agentes com código real e denso em MCP, aprovação HITL, multi-tenant, canais e checkpoints — categoria antiga (FERRAMENTAS_CLI) errada, mas tem mecanismos concretos que viram referência para fases já existentes do plano. |
| 6 | [daocoding/claude-teams](https://github.com/daocoding/claude-teams) | garimpar | Canal Microsoft Teams para Claude Code via MCP (webhook Bot Framework) com controle de acesso por pareamento; código real e pequeno, útil como referência para canais, mas o plano já cobre canais/aprovação fora do cockpit. |
| 7 | [burhancetinkaya/csharp-roslyn-lsp](https://github.com/burhancetinkaya/csharp-roslyn-lsp) | descartar | Repositório sem nenhum código real: apenas JSONs de manifest, READMEs e LICENSE, com 0 bytes de código em qualquer linguagem. |
| 8 | [bytedance/ui-tars](https://github.com/bytedance/ui-tars) | descartar | Pequeno código Python (3 arquivos, ~22 KB) de parser de ações de GUI e prompts para o modelo UI-TARS; sem mecanismo reaproveitável ao núcleo Rust do zylos e o plano já cobre automação de navegador/agente de código. |
| 9 | [califio/publications](https://github.com/califio/publications) | descartar | Coleção de write-ups e PoCs de exploração de vulnerabilidades (CVEs) em Python/C/JS/Rust; não é ferramenta CLI nem mecanismo reaproveitável para o zylos. |
| 10 | [carlosduplar/caveman-output-style-claude-code](https://github.com/carlosduplar/caveman-output-style-claude-code) | descartar | Sem nenhum código real: é só um estilo de saída Markdown para o Claude Code (dois arquivos .claude/output-styles/*.md) com README, LICENSE e imagem, zero bytes de código em nenhuma linguagem. |
| 11 | [casdoor/casdoor-go-sdk](https://github.com/casdoor/casdoor-go-sdk) | descartar | SDK cliente Go para o serviço Casdoor (IAM/OIDC): wrappers HTTP CRUD para entidades de identidade/faturamento, sem mecanismo reaproveitável em Rust para o zylos. |
| 12 | [ceabarr/claude-android-plugin](https://github.com/ceabarr/claude-android-plugin) | descartar | Plugin Python de QA de emulador Android via adb para Claude, sem relação com o stack Rust do zylos e fora do escopo do plano. |
| 13 | [chachamaru127/claude-code-harness](https://github.com/chachamaru127/claude-code-harness) | descartar | Harness de hooks em Go (não Rust) focado no Claude Code, com guardrails, orquestração de subagentes e laço de revisão que o F37/F34 do plano já cobrem em Rust |
| 14 | [chalk/ansi-regex](https://github.com/chalk/ansi-regex) | descartar | Biblioteca JavaScript minúscula (uma função de regex para remover sequências ANSI) sem relação com os mecanismos Rust do zylos nem mecanismo reaproveitável que o plano não cubra. |
| 15 | [chalk/ansi-styles](https://github.com/chalk/ansi-styles) | descartar | Biblioteca JS minúscula que só gera sequências de escape ANSI para cor/estilo em terminal; nada reaproveitável para o zylos em Rust. |
| 16 | [chalk/strip-ansi](https://github.com/chalk/strip-ansi) | descartar | Biblioteca JS minúscula (626 bytes) que só remove códigos ANSI de strings via regex; utilidade real mas trivial, em JavaScript, sem mecanismo que o plano não cubra. |
| 17 | [chalk/supports-color](https://github.com/chalk/supports-color) | descartar | Biblioteca minúscula em JavaScript que só detecta suporte a cores ANSI no terminal; sem relação com agentes de IA, Rust ou qualquer mecanismo do plano. |
| 18 | [chalk/wrap-ansi](https://github.com/chalk/wrap-ansi) | descartar | Biblioteca JS de quebra de linha com código ANSI, sem relação com os agentes em Rust do zylos; mecanismo útil só como referência conceitual, não como código. |
| 19 | [changesets/changesets](https://github.com/changesets/changesets) | descartar | Tooling maduro de versionamento/CI em TypeScript para monorepos npm, sem nenhum mecanismo aproveitável para o zylos (Rust, agentes de IA). |
| 20 | [chanukyapekala/delta-skills](https://github.com/chanukyapekala/delta-skills) | descartar | Sem código algum: só arquivos .md e json de plugin Claude; 0 bytes de código, nada reaproveitável. |
| 21 | [charmbracelet/gum](https://github.com/charmbracelet/gum) | descartar | Kit de componentes TUI em Go para scripts de shell (gum); não tem gateway, agentes, MCP nem execução de código, e o plano do zylos já cobre CLI e interfaces próprias — nada mecanicamente reaproveitável. |
| 22 | [chellehoniker/claude-code-author-automations](https://github.com/chellehoniker/claude-code-author-automations) | descartar | Não há nenhum código real: só arquivos Markdown de skills/comandos para marketing em redes sociais, sem relação com agentes Rust do zylos. |
| 23 | [chevrotain/chevrotain](https://github.com/chevrotain/chevrotain) | descartar | Biblioteca TypeScript de parser/lexer (LL(k), CST, geração de .d.ts), não é ferramenta CLI e não tem mecanismo que o plano zylos (Rust) não cubra melhor. |
| 24 | [christancho/chat-autoexporter](https://github.com/christancho/chat-autoexporter) | descartar | Exportador de transcrições do Claude Code para texto legado (hooks de PreCompact/SessionEnd); é utilitário de apresentação em Node/bash, sem mecanismo reaproveitável que o plano do zylos já não cubra de forma melhor no rastro próprio. |
| 25 | [chuckakung/trip-json](https://github.com/chuckakung/trip-json) | descartar | JavaScript pequeno de domínio específico para gerar páginas HTML estáticas de viagens com Mapbox/Google Places; nada reaproveitável ao núcleo Rust do zylos. |
| 26 | [clawback-io/clawback](https://github.com/clawback-io/clawback) | descartar | Plugin TypeScript acoplado a serviço remoto proprietário (Claude Code + relay externo) que entrega webhooks/crons a uma sessão via MCP; mecanismos úteis já são cobertos pelo plano e o código não é Rust. |
| 27 | [clickhouse/clickhouse-docs](https://github.com/clickhouse/clickhouse-docs) | descartar | Repositório de documentação do ClickHouse em Docusaurus: quase tudo é Markdown de docs e componentes React de site de documentação; nenhum mecanismo de agentes de IA reaproveitável e licença não comercial. |
| 28 | [closedloop-ai-org/claude-code-skills](https://github.com/closedloop-ai-org/claude-code-skills) | descartar | Pacote de skills em Markdown puro para vendas/Customer Success do ClosedLoop AI, sem código reaproveitável (só um validador Python de frases obrigatórias) |
| 29 | [codecoincognition/enuff-is-enuff-unsubscribe](https://github.com/codecoincognition/enuff-is-enuff-unsubscribe) | descartar | Scanner local em um único .mjs (Node) para classificar e-mails de marketing e sugerir descadastro; domínio, linguagem e mecânica não se encaixam no zylos em Rust e o plano já cobre triagem/classificação de conteúdo. |
| 30 | [comex/rust-shlex](https://github.com/comex/rust-shlex) | descartar | Biblioteca minúscula e madura de shell-quoting POSIX, útil só como dependência já amplamente adotada; não traz mecanismo novo que o plano não cubra. |
| 31 | [composiohq/awesome-claude-skills](https://github.com/composiohq/awesome-claude-skills) | descartar | Coleção de skills/documentos para Claude (SKILL.md e scripts utilitários Python/Shell), sem motor, biblioteca ou mecanismo reaproveitável em Rust para o zylos. |
| 32 | [conanxu-math/project-env-config](https://github.com/conanxu-math/project-env-config) | descartar | Repositório sem nenhum código (0 KB, nenhum arquivo de código): apenas README, plugin.json e um SKILL.md; nada executável nem mecanismo reaproveitável. |
| 33 | [console-rs/console](https://github.com/console-rs/console) | descartar | Biblioteca utilitária de terminal (cores, cursor, leitura de teclado, parser ANSI), madura e sem mecanismo novo relevante para o plano do zylos. |
| 34 | [console-rs/indicatif](https://github.com/console-rs/indicatif) | descartar | Biblioteca madura de barras de progresso para terminal; útil só como dependência da CLI, não como fonte de código a assimilar — o plano já cobre o progresso visual das fases de CLI e cockpit. |
| 35 | [cooperbench/cooperator-plugin](https://github.com/cooperbench/cooperator-plugin) | descartar | Plugin TypeScript/Bun de mensageria peer-to-peer entre sessões do Claude Code via Supabase hospedado; mecanismo de coordenação externa já coberto pelo plano (F31, 34.3, 37.15) e dependência de SaaS cloud contraria o modelo local do zylos. |
| 36 | [crypto-com/cosmos-sdk-codeql](https://github.com/crypto-com/cosmos-sdk-codeql) | descartar | Repositório de queries CodeQL para Go (cosmos-sdk) sem nenhum código de agente ou Rust; não serve ao zylos. |
| 37 | [crytic/caracal](https://github.com/crytic/caracal) | descartar | Analisador estático de contratos Cairo/Starknet (SLither para Cairo), domínio e licença incompatíveis com o zylos. |
| 38 | [crytic/tealer](https://github.com/crytic/tealer) | descartar | Analisador estático Python para contratos TEAL da Algorand, domínio alheio ao zylos (Rust, agentes de IA) e sem mecanismo reaproveitável. |
| 39 | [csoai-org/eu-ai-act-compliance-mcp](https://github.com/csoai-org/eu-ai-act-compliance-mcp) | descartar | Servidor MCP em Python com domínio específico (conformidade EU AI Act) e código contaminado por monetização/telemetria, sem mecanismo reaproveitável ao zylos. |
| 40 | [culminationai/background-timer](https://github.com/culminationai/background-timer) | descartar | Não há código nenhum: só 5 arquivos de plugin/documentação (plugin.json, README, SKILL.md), zero bytes de código em qualquer linguagem. |
| 41 | [cuviper/autocfg](https://github.com/cuviper/autocfg) | descartar | Biblioteca de build script para sondar capacidades do rustc e emitir flags `cargo:rustc-cfg`; não tem qualquer relação com agentes de IA, gateway, sandbox de execução de agentes ou coordenação. |
| 42 | [cybrixcc/cybrix-skills](https://github.com/cybrixcc/cybrix-skills) | descartar | Skill específica de deploy para o serviço externo Cybrix (shell script de upload via API proprietária), sem mecanismo reaproveitável e com código real mínimo além de um script bash. |
| 43 | [d2c-ai/d2c](https://github.com/d2c-ai/d2c) | descartar | Pacote de skills em Markdown e scripts JS auxiliares para Claude Code converter telas do Figma em código de frontend, sem relação com agentes de IA em Rust do zylos. |
| 44 | [d4vinci/scrapling](https://github.com/d4vinci/scrapling) | descartar | Web scraping em Python sem relação com Rust/agentes do zylos; mecanismos de scraping não cobrem lacunas do plano |
| 45 | [daejung83/lotlytics-plugin](https://github.com/daejung83/lotlytics-plugin) | descartar | Sem nenhum código real: só JSON de manifesto do Claude, um .mcp.json e seis SKILL.md de domínio imobiliário; bytes de código = 0. |
| 46 | [daloopa/plugin](https://github.com/daloopa/plugin) | descartar | Não há código: só arquivos Markdown de skills financeiras e manifests; 0 bytes de código, nada reaproveitável para o zylos. |
| 47 | [danielhenrymantilla/macro_rules_attribute-rs](https://github.com/danielhenrymantilla/macro_rules_attribute-rs) | descartar | Biblioteca de macros de conveniência para `macro_rules!` (atributos/derivadas alias), sem relação com agentes de IA, gateway, CLI, cockpit, daemon, sandbox ou qualquer camada do zylos. |
| 48 | [danutmitrut/claude-chat-search](https://github.com/danutmitrut/claude-chat-search) | descartar | Script Node.js de ~100 linhas que só faz grep em JSONL de sessões do Claude Code; mecanismo trivial que o plano já cobre de forma muito mais avançada (RAG híbrido, memória em camadas). |
| 49 | [datarails/dr-claude-code-plugins-re](https://github.com/datarails/dr-claude-code-plugins-re) | descartar | Sem código real: é um pacote de plugins Claude Code com só arquivos .md (skills/comandos) e JSON de manifesto, zero bytes de código, para um produto específico (Datarails). |
| 50 | [chriss54/claude-blog-multilingual](https://github.com/chriss54/claude-blog-multilingual) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### burntsushi/ripgrep — garimpar

- Código: 231 arquivos, 106 KB; linguagens: rs 81 arq., sh 2 arq., lua 1 arq., rb 1 arq.; licença detectada: MIT (modelo: MIT (com UNLICENSE/domínio público em vários crates; pcre2 traz obrigações próprias))
- Serve ao zylos: Os crates grep/ignore/globset podem virar dependências do zylos para dar ao agente uma ferramenta rápida de busca de conteúdo em código (grep sobre o workspace, respeitando .gitignore) e para o analisador de projetos do F31. O parser de flags com geração de completions serve de referência para o zylos-cli. Não atende gateway, RAG, MCP nem execução.
- Já no plano: não

✓ Busca recursiva em arquivos com travessia single-thread e paralela, parando após o primeiro match e agregando estatísticas — `crates/core/main.rs` · `search_parallel`
✓ Iterator recursivo de diretório que respeita .gitignore/.ignore, tipos de arquivo e overrides — `crates/ignore/src/lib.rs` · `WalkBuilder`
✓ Matcher de conjuntos de globs compilados que retorna todos os padrões que casam com um caminho em uma passada — `crates/globset/src/lib.rs` · `GlobSetBuilder`
✓ Fachada de biblioteca que expõe cli, matcher, printer, regex e searcher como crates reutilizáveis — `crates/grep/src/lib.rs` · `grep_searcher`
✓ Utilitários de CLI multiplataforma: detecção de stdin legível, buffering de stdout por tty, escape e leitura de saída de processos — `crates/cli/src/lib.rs` · `CommandReader`
✓ Parser próprio de flags com trait por flag, negações, categorias e geração de help/man/completions de shell — `crates/core/flags/mod.rs` · `Flag`
✓ Saída estruturada em JSON dos resultados de busca — `crates/printer/src/json.rs` · `json`

### chenxingyuu/claude-channel-feishu — garimpar

- Código: 12 arquivos, 34 KB; linguagens: ts 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de projeto do canal: fluxo de pareamento por código com expiração e limite de tentativas, retransmissão de aprovação de ferramenta pelo chat (espelha o item 15.8) e cuidados de segurança de estado (arquivo 0o600, escrita atômica, validação de caminho). Como é TypeScript para o ecossistema Claude Code, nada do código é aproveitável diretamente nos crates Rust do zylos.
- Já no plano: 15.8 (aprovação fora do cockpit em canais), 37.19 (eventos externos e aprovação pelo chat), F16/F14 (identidade e gate de acesso)

✓ Servidor MCP em stdio com ferramentas pair, reply, react, download_attachment e edit_message sobre a API aberta do Feishu — `feishu.ts` · `ListToolsRequestSchema`
✓ Gate de entrada de mensagens com política por DM (pairing/allowlist/disabled), allowlist por remetente e política por grupo com requireMention — `access.ts` · `gate`
✓ Emparelhamento por código de 6 hex com expiração de 1h, limite de 3 pendentes, no máximo 2 reenvios e validação do open_id do Feishu como segmento seguro de caminho — `access.ts` · `pairByCode`
✓ Retransmissão de pedidos de permissão para o chat do Feishu, com resposta 'yes/no + id' casada por regex — `feishu.ts` · `pendingPermissions`
✓ Gravação atômica do estado (tmp + rename) com permissões 0o600 e quarentena de access.json corrompido renomeado com sufixo .corrupt — `access.ts` · `saveAccess`
✓ Proteções de caminho contra fuga do diretório inbox via realpath antes de enviar arquivo — `access.ts` · `assertSendable`
✓ Fatiamento de texto longo respeitando limite de 4096 e quebra preferencial por parágrafo/linha/espaço — `access.ts` · `chunk`
✓ Capacidades experimentais MCP 'claude/channel' e 'claude/channel/permission' declaradas na inicialização do servidor — `feishu.ts` · `Server`

### cli/cli — garimpar

- Código: 1712 arquivos, 66 KB; linguagens: go 650 arq., ts 45 arq., sh 14 arq., ps1 4 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho do ghmock (servidor de API falsa com CA própria, fixtures Git reais, gravação de requisições e comparação entre binários) é o modelo concreto para os testes de regressão herméticos do item 34.2 e para o modo GitHub do 34.5. O padrão de erros ricos para agentes (printError) e os txtar de aceitação servem de referência para o CLI do zylos e o item 37.1. Além disso, é fonte de inspiração para a ferramenta de verificação independente de evidências (14.10).
- Já no plano: 34.2, 34.5, 37.1, 37.20, 14.10 (parcialmente)

✓ ghmock roda o binário gh contra uma API GitHub falsa interceptando HTTPS via HTTP(S)_PROXY, completando o handshake TLS com certificado de uma CA descartável e gravando cada requisição — `script/ghmock/server.go` · `mockServer`
✓ ghmock compara múltiplos binários do gh na mesma suíte, com snapshots de configuração e de repositório Git por build, relatório e exportação portátil — `script/ghmock/run.go` · `runAll`
✓ o ghmock tem comandos para preparar fixtures Git reais (repo, write, push, worktree) e respostas por requisição REST/GraphQL com verificação contra o schema oficial — `script/ghmock/main.go` · `cmdSet`
✓ o gh valida a saída de comandos para agentes de IA, renderizando help completo com exemplos, campos JSON e variáveis de ambiente em erros quando invocado por um agente — `internal/ghcmd/cmd.go` · `printError`
✓ wrapper de execução de subprocessos que anexa stderr e argumentos ao erro para diagnóstico — `internal/run/run.go` · `PrepareCmd`
✓ geração automática de documentação (Markdown e man pages) a partir da árvore de comandos cobra — `cmd/gen-docs/main.go` · `GenMarkdownTreeCustom`
✓ teste de caixa-preta da API host dentro de contêiner Linux, recusando árvore de trabalho suja para garantir que o resultado descreve uma revisão específica — `script/api-host-gateway/run.sh` · `GH_APIHOST_ALLOW_DIRTY`
✓ suítes de eval registradas para um executor de agente do próprio gh — `evals/src/suites/index.ts` · `SuiteRegistry`

### cssmith615/chuck-plugin — garimpar

- Código: 12 arquivos, 22 KB; linguagens: py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de injeção de contexto com orçamento de tokens e pontuação de relevância (35.8, camadas de contexto) e o ledger de decisões rejeitadas com detecção de contradição em Write/Edit são ideias reaproveitáveis para a memória do agente (F22) e os ganchos do laço do agente (37.3). É Python acoplado aos hooks do Claude Code, então serve como referência de design, não como código.
- Já no plano: parcialmente: 35.8 (contexto em camadas), 37.3 (ganchos do laço do agente), 34.20 (memória em três camadas), F22

✓ Hook UserPromptSubmit que lê JSON do stdin e injeta regras correspondentes ao prompt com pontuação TF-IDF e orçamento de tokens (padrão 2000) — `hooks/chuck-hook.py` · `tfidf_score`
✓ Ledger de decisões em .chuck/decisions/*.json injetado com prioridade 0 e teto de 100 tokens por prompt — `hooks/chuck-hook.py` · `load_decisions`
✓ Estimativa grosseira de tokens (~4 chars/token) usada para respeitar o orçamento de injeção — `hooks/chuck-hook.py` · `estimate_tokens`
✓ Rastreamento de sessão em .chuck/sessions com limpeza de sessões com mais de 24 horas — `hooks/chuck-hook.py` · `cleanup_stale_sessions`
✓ Pós-gancho PostToolUse que verifica conteúdo de Write/Edit contra alternativas rejected[] das decisões ativas e emite aviso de contradição — `hooks/chuck-monitor.py` · `find_contradictions`
✓ Colchetes de contexto estimados de variáveis de ambiente do Claude Code (FRESH/MODERATE/DEPLETED/CRITICAL) — `hooks/chuck-hook.py` · `get_context_bracket`
✓ Registro de auditoria de contradições por decisão na sessão mais recente — `hooks/chuck-monitor.py` · `record_contradiction`
✓ Correspondência difusa por prefixo (4+ caracteres) e operadores AND/OR de palavras-chave nos gatilhos de domínio — `hooks/chuck-hook.py` · `fuzzy_contains`

### danny-avila/librechat — garimpar

- Código: 9412 arquivos, 43 KB; linguagens: ts 2981 arq., tsx 1265 arq., js 487 arq., mjs 46 arq., cjs 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de arquitetura para os canais (15.8, 35.10): ingress com capacidade limitada, redelivery do provedor, vinculação de identidade e cancelamento nativo. O contexto de tenant escopado (tenantStorage/runAsSystem) e a trilha de auditoria encadeada por hash ilustram F16 e 16.8. Os checkpoints com journal de deleção e limites servem ao 37.5.
- Já no plano: F15 (apropvação/HITL), F16 (16.2, 16.8), 15.8 (canais), 37.5 (checkpoints), F27A (MCP), F20 (daemon/serviço), 35.1 (recibos)

✓ Núcleo de MCP com cliente gerenciado (MCPManager), OAuth/reconexão, autorização com retry e registro de servidores com política, tudo exportado do pacote api — `packages/api/src/index.ts` · `MCPManager`
✓ Gateway de canal Slack dedicado com transporte webhook/socket_mode, verificação de política de ingress, capacidade limitada (64) e idempotência de reação por hash SHA-256 — `packages/channel-gateway/src/app.ts` · `GatewayApp`
✓ Daemon do canal com shutdown limpo em SIGTERM/SIGINT, métricas Prometheus (/metrics) e timeout de requisição de 5s no listener — `packages/channel-gateway/src/main.ts` · `SharedGatewayApp`
✓ Fluxo de identidade/vinculação de canal por interação do Slack (link_open/link_confirm) para associar usuário externo ao thread interno — `packages/channel-gateway/src/app.ts` · `IdentityFlow`
✓ Contexto de tenant com cache de chave escopada, tenant de sistema reservado e execução como sistema (runAsSystem) para isolamento multi-tenant — `packages/data-schemas/src/index.ts` · `tenantStorage`
✓ Repositório de checkpoints em Mongo com catálogo, journal de deleção, poda de checkpoints de ator e limites rígidos (CHECKPOINT_HARD_LIMIT_BYTES) — `packages/data-schemas/src/index.ts` · `createMongoCheckpointRepository`
✓ Motor de agentes com steering, turnos enfileirados (queuedTurns), HITL, retomada (resume) e subagentes, com testes e2e de checkpoint HITL — `api/server/controllers/agents/steer.js` · `steer`
✓ Trilha de auditoria com ações/categorias/severidades tipadas, hash gênese e chave de cadeia da plataforma (PLATFORM_CHAIN_KEY) e verificação de exportação — `packages/data-schemas/src/index.ts` · `AUDIT_SCHEMA_VERSION`

### daocoding/claude-teams — garimpar

- Código: 14 arquivos, 23 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A lógica de gate de acesso (pareamento por código, allowlist, políticas de grupo) e o padrão de canal MCP com inbox de anexos são referências úteis para crates/zylos-channels e o item 15.8 (aprovação/canais fora do cockpit, ex. Telegram). O fluxo de webhook Bot Framework informa a F21/F28 para um futuro canal Teams.
- Já no plano: 15.8 (canais fora do cockpit), F27A (servidor MCP), parcialmente 34.12 (gatilhos por evento/webhook); não há item específico de canal Teams

✓ Servidor MCP que declara ferramentas de canal Teams via stdio e empurra mensagens inbound como notificações MCP — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com pareamento por código de 6 caracteres, allowlist e política de grupos com exigência de menção — `server.ts` · `gate`
✓ Persistência de estado de acesso em arquivo JSON com escrita atômica (tmp + rename) e permissão 0o600 — `server.ts` · `saveAccess`
✓ Autenticação contra o Bot Framework com cache de token e renovação antes de expirar — `server.ts` · `getBotToken`
✓ Envio de mensagens, digitação e edição de mensagem para a API v3 do Bot Framework — `server.ts` · `sendTeamsMessage`
✓ Download de anexos do Teams para diretório de inbox por conversa — `server.ts` · `downloadAttachment`
✓ Watchdog que encerra o processo se o pai (Claude Code) morrer (checa ppid periodicamente) — `server.ts` · `_orphanCheck`
✗ Skills de configuração e acesso documentadas como arquivos SKILL.md no plugin — `skills/configure/SKILL.md` · `SKILL.md`

### burhancetinkaya/csharp-roslyn-lsp — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único conteúdo além de READMEs e LICENSE são manifestos de plugin do Claude: um marketplace e um plugin.json — `.claude-plugin/marketplace.json` · `marketplace`
✓ Não há código Rust, C#, nem de qualquer outra linguagem que implemente cliente/servidor LSP ou integração com Roslyn — `plugins/csharp-roslyn-lsp/README.md` · `README`
✓ A licença declarada do repositório é MIT — `LICENSE` · `MIT`
✗ A árvore tem 6 arquivos e nenhum com código; a seção de trechos centrais informa explicitamente 'nenhum arquivo de código encontrado' e o total de bytes de código por linguagem é 'nenhuma' — `README.md` · `nenhum símbolo de código existe no repositório`
✗ Existe um arquivo de configuração do LSP do plugin (.lsp.json), mas sem trecho de código e sem implementação que o consuma — `plugins/csharp-roslyn-lsp/.lsp.json` · `lsp`

### bytedance/ui-tars — descartar

- Código: 28 arquivos, 22 KB; linguagens: py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre agentes de código, navegador e worktrees em F17, F27B, F30, 34.6 e 37.x; nada aqui é adicional)

✓ Parser converte a saída textual do modelo em ações estruturadas, extraindo nome de função e argumentos via ast.parse de chamadas como click(point=...) — `codes/ui_tars/action_parser.py` · `parse_action`
✓ Converte coordenadas <point>x1 y1</point> em (x,y) com média das bordas — `codes/ui_tars/action_parser.py` · `convert_point_to_coordinates`
✓ Redimensiona imagens para dimensões múltiplas de 28 dentro de limites de pixels, mantendo proporção (lógica específica do Qwen2.5-VL) — `codes/ui_tars/action_parser.py` · `smart_resize`
✓ Converte ações estruturadas em código pyautogui executável (hotkey, type, scroll etc.) — `codes/ui_tars/action_parser.py` · `parsing_response_to_pyautogui_code`
✓ Escala caixas delimitadoras por smart_resize_height/width ou pelo fator, dependendo do model_type (qwen25vl) — `codes/ui_tars/action_parser.py` · `parse_action_to_structure_output`
✓ Prompts de sistema para agente de GUI (desktop e mobile) definindo espaço de ações como click/drag/hotkey/type — `codes/ui_tars/prompt.py` · `COMPUTER_USE_DOUBAO`
✓ Extração de Thought/Reflection/Action do texto de resposta por regex — `codes/ui_tars/action_parser.py` · `parsing_response_to_pyautogui_code`
✗ Há testes de unidade cobrindo o parser e a inferência — `codes/tests/action_parser_test.py` · `action_parser_test`

### califio/publications — descartar

- Código: 454 arquivos, 122 KB; linguagens: py 45 arq., c 32 arq., sh 29 arq., js 19 arq., php 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor SMB 3.1.1 malicioso em Python que dispara heap OOB write no smbfs.kext do macOS via contexto de compressão chained — `MADBugs/CVE-2026-28825/server.py` · `build_negotiate_response`
✓ Exploit de kernel FreeBSD (RPCSEC_GSS) que monta shellcode x86-64 com cadeia ROP para reverse shell como root — `MADBugs/CVE-2026-4747/exploit.py` · `build_shellcode`
✓ App Flask de loja de discos usado como alvo de PoC de request smuggling, com autenticação HTTP Basic e endpoint de reviews — `MADBugs/vinyl/poc/record-store/app.py` · `api_review`
✓ Lab em Rust com Pingora que serve HTTP/2 h2c para demonstrar bomba de memória HPACK com limites ajustáveis por variável de ambiente — `MADBugs/http2-bomb/pingora/pingora-lab/src/main.rs` · `ServeHttp`
✓ Exploit LPE em C para FreeBSD que injeta LD_PRELOAD via OOB memmove no exec_map — `MADBugs/freebsd-CVE-2026-7270/exec1_lpe21.c` · `wired_alloc`
✓ PoC JavaScript de UAF em engine de navegador com primitivas de leitura/escrita e addrof/fakeobj — `MADBugs/coruna/Stage1_16.6_17.2.1_cassowary-renamed.js` · `et`
✗ Script bash que orquestra Docker para reproduzir ataques de amplificação HPACK contra nginx em escala crescente — `MADBugs/http2-bomb/nginx/run.sh` · `run.sh não define funções; conteúdo é script de laboratório`

### carlosduplar/caveman-output-style-claude-code — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 7 arquivos e nenhuma linguagem de programação (bytes de código: nenhuma) — `README.md` · `caveman`
✓ Não há trechos de código central: a seção de trechos indica que nenhum arquivo de código foi encontrado — `README.md` · `caveman-output-style`
✓ O conteúdo técnico são estilos de saída do Claude Code em Markdown, não mecanismos executáveis — `.claude/output-styles/caveman-ultra.md` · `caveman-ultra`
✓ Segundo estilo variante, também em Markdown, sem lógica implementável — `.claude/output-styles/caveman.md` · `caveman`
✗ Arquivos de projeto não técnicos: gitignore e guia de contribuição — `.gitignore` · `.gitignore`
✗ Licença MIT presente, mas sobre documentação/estilos, não sobre código — `LICENSE` · `LICENSE`
✗ Imagem de divulgação do projeto, sem valor técnico — `caveman-claude-code.png` · `caveman-claude-code.png`

### casdoor/casdoor-go-sdk — descartar

- Código: 122 arquivos, 31 KB; linguagens: go 80 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (identidade/tenancy do zylos é local, F16; nenhum item prevê dependência de IAM externo como Casdoor)

✓ Cliente HTTP configurável com InitConfig/NewClient e autenticação OAuth via client ID/secret, incluindo WithAccessToken para agir como um usuário — `casdoorsdk/auth.go` · `NewClientWithConf`
✓ OAuth: obtenção, refresh e token por senha usando golang.org/x/oauth2 com AuthStyleInParams — `casdoorsdk/auth.go` · `GetOAuthToken`
✓ CRUD de aplicações (SAML, WebAuthn, redirect URIs, grant types) apenas chamando endpoints REST como get-applications — `casdoorsdk/application.go` · `GetOrganizationApplications`
✓ ScopeItem com campo Tools para ferramentas MCP permitidas por escopo — só um struct de dados do servidor Casdoor — `casdoorsdk/application.go` · `ScopeItem`
✓ Padrão repetido de adapter para entidades (get/add/update/delete) que só faz unmarshal de JSON do servidor — `casdoorsdk/adapter.go` · `GetPaginationAdapters`
✓ Funções globais delegando a globalClient, definidas para cada entidade — `casdoorsdk/adapter_global.go` · `GetAdapters`
✓ Gestão de certos (certificados para assinatura de tokens) via API do servidor — `casdoorsdk/cert.go` · `GetGlobalCerts`
✗ Faturamento/pagamento/planos do Casdoor, fora do escopo do zylos — `casdoorsdk/order_pay.go` · `order_pay.go`

### ceabarr/claude-android-plugin — descartar

- Código: 15 arquivos, 10 KB; linguagens: py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python que envolve comandos adb (devices, screenshot, dump-ui, logcat) via subprocess — `scripts/android-qa.py` · `cmd_dump_ui`
✓ Resolve a activity de lançamento de um pacote via adb shell cmd package resolve-activity — `scripts/android-qa.py` · `cmd_resolve_activity`
✓ Captura logcat filtrado por PID resolvido com pidof — `scripts/android-qa.py` · `resolve_pid`
✓ Procura nó no XML do uiautomator por text/content-desc e calcula o centro dos bounds para toque — `skills/android-emulator-qa/scripts/ui_pick.py` · `find_node`
✓ Resume a árvore de UI em linhas compactas mantendo só nós interativos ou com rótulo, com profundidade máxima — `skills/android-emulator-qa/scripts/ui_tree_summarize.py` · `build_lines`
✓ Orquestra subcomandos via argparse com subparsers — `scripts/android-qa.py` · `build_parser`
✗ Empacotado como plugin Claude (.claude-plugin) com skills em SKILL.md — `.claude-plugin/plugin.json` · `plugin.json`

### chachamaru127/claude-code-harness — descartar

- Código: 1793 arquivos, 66 KB; linguagens: sh 213 arq., go 203 arq., ts 73 arq., py 14 arq., js 8 arq.; licença detectada: LICENSE.ja.md: # MIT ライセンス  (modelo: MIT (LICENSE.md e LICENSE.ja.md))
- Serve ao zylos: Como mecanismo reaproveitável, nada direto: é Go acoplado ao formato de hooks do Claude Code, e o F37 (37.3 ganchos do laço, 37.17 revisão sob pedido, 37.1 cuidar dos próprios PRs) e o F34.18 já cobrem as ideias equivalentes em Rust. Só valeria folhear padrões de schema de evidência (aceitação com verificação de frescor) na fase F14.4 se quiser inspiração.
- Já no plano: F37 37.1/37.3/37.17, F34.18, F14.4

✓ CLI em Go com subcomandos de hook que leem JSON de stdin e devolvem decisões de permissão (deny para sudo e force push, warning para leitura de .env) — `go/cmd/harness/main.go` · `runHook`
✓ Coletor de evidências que salva resultados de testes e logs de build em .claude/state/evidence com rótulo — `go/cmd/harness/main.go` · `runEvidenceCollect`
✓ Orquestrador de tarefas paralelas com semáforo de máximo paralelismo, resolução de dependências e estados pending/running/completed/failed/blocked — `go/internal/breezing/orchestrator.go` · `NewOrchestrator`
✓ Laço de revisão que distribui revisores paralelos por lente, decide com um Brain e reenvia refinamento até MaxIters com escalonamento — `go/internal/reviewiterate/run.go` · `runLoop`
✓ Ledger de julgamentos com busca por ranking de substring em pergunta, resposta e racional — `go/internal/judgmentledger/index.go` · `Search`
✓ Script de aceitação que agrega worker-report, review-result e resultados de runtime/browser em JSON com verificação de frescor por task.id — `scripts/accept-collect-evidence.sh` · `read_review_result`
✓ Benchmark que compara modo vanilla contra modo equipe (implementer/reviewer via TeamCreate) rodando o claude CLI com veredicto de grader Python — `benchmarks/breezing-bench/run.sh` · `run_breezing`

### chalk/ansi-regex — descartar

- Código: 16 arquivos, 38 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta uma única função que monta e retorna uma RegExp global para sequências de escape ANSI/VT100 — `index.js` · `ansiRegex`
✓ Constrói a regex a partir de subpadrões nomeados por classe de sequência: paleta de console Linux, OSC, string de controle (DCS/SOS/PM/APC), CSI e escapes de dois bytes — `index.js` · `pattern`
✓ Trata terminadores de string válidos (ESC\ e 0x9C, e BEL para OSC) para evitar que uma sequência não terminada consuma texto visível seguinte — `index.js` · `ST`
✓ Testes exaustivos com fixtures de códigos ANSI verificando que a regex não consome caracteres adjacentes nem faz remoção parcial de sequência — `test.js` · `partialStrips`
✓ Suporta sequências CSI com bytes intermediários, cores separadas por dois-pontos (38:2, 48:5, 58:5) e links de terminal OSC 8 — `test.js` · `ansiCodes`
✓ Aceita opção onlyFirst para retornar regex sem a flag g — `index.js` · `onlyFirst`
✓ Projeto ECMAScript de 16 arquivos e ~38 KB, com licença MIT — `package.json` · `license`

### chalk/ansi-styles — descartar

- Código: 16 arquivos, 13 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera códigos de escape ANSI SGR para cores 16/256/truecolor com funções de wrap — `index.js` · `wrapAnsi16m`
✓ Constrói mapa de estilos com pares open/close e tabela de códigos de fechamento — `index.js` · `assembleStyles`
✓ Conversões de cor RGB/hex para ANSI 256 e ANSI 16 embutidas — `index.js` · `rgbToAnsi256`
✓ Adiciona estilos extras não presentes no upstream, como sublinhados estendidos SGR 4:x — `index.js` · `underlineCurly`
✓ Suporte a cor de sublinhado via SGR 58/59 — `index.js` · `wrapUnderlineAnsi`
✓ Tipos TypeScript apenas descrevem os pares de open/close e nomes de cores — `index.test-d.ts` · `CSPair`
✓ Script só para gerar screenshot do README — `screenshot.js` · `ansiStyles`

### chalk/strip-ansi — descartar

- Código: 14 arquivos, 2 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript, não Rust, e limpar códigos ANSI de saída de terminal é algo que o zylos pode fazer com uma regex própria no executor/ferramentas de código sem depender de um pacote npm. A lógica (caminho rápido por presença de ESC/CSI) é de uma linha e não justifica integração.
- Já no plano: não

✓ Função exportada que remove sequências ANSI de uma string usando a regex de ansi-regex — `index.js` · `stripAnsi`
✓ Caminho rápido que retorna a string intacta se não houver ESC (\u001B) nem introduzidor CSI (\u009B) — `index.js` · `stripAnsi`
✓ Validação de tipo que lança TypeError para não-strings — `index.js` · `TypeError`
✓ Teste que remove cores de saída de comando ls — `test.js` · `stripAnsi`
✓ Teste de sequência OSC com terminador BEL, incluindo link de terminal e título de janela — `test.js` · `stripAnsi`
✓ Teste de introduzidor CSI de 8 bits (\u009B) — `test.js` · `stripAnsi`
✗ Testes escritos com o framework ava e verificação de tipos em arquivo dedicado — `index.test-d.ts` · `index.test-d.ts`

### chalk/supports-color — descartar

- Código: 16 arquivos, 18 KB; linguagens: js 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta o nível de cor (1/2/3) a partir de flags de linha de comando como --color=256 e --no-color, com ignora flags após o terminador -- — `index.js` · `hasFlag`
✓ Interpreta a variável de ambiente FORCE_COLOR (true/false/numérico, limitado a 3) como força ou nível exato de cor — `index.js` · `envForceColor`
✓ Traduz o nível numérico em objeto com hasBasic, has256 e has16m — `index.js` · `translateLevel`
✓ Função central que decide o nível de cor por TTY, TERM, COLORTERM, terminais específicos (iTerm, kitty, ghostty, wezterm) e builds do Windows 10 — `index.js` · `_supportsColor`
✓ Cria um detector por stream com isTTY, expondo entradas padrão para stdout e stderr via tty.isatty(1) e tty.isatty(2) — `index.js` · `createSupportsColor`
✓ No navegador, estima suporte a truecolor pela versão do Chromium em navigator.userAgentData, com fallback para o userAgent — `browser.js` · `colorSupport`
✓ Suíte de testes extensa (AVA) cobrindo FORCE_COLOR, flags, CI de vários provedores, Windows e TERM, recarregando o módulo por importação com query — `test.js` · `importFresh`

### chalk/wrap-ansi — descartar

- Código: 14 arquivos, 55 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript, e o zylos é Rust; a única utilidade seria como referência de semântica ANSI se a CLI do zylos um dia precisar quebrar saída colorida de subagentes (37.9/37.20), o que o plano não pede como código.
- Já no plano: não

✓ Quebra strings mantendo códigos ANSI intactos, com opções hard, wordWrap e trim — `index.js` · `wrapAnsi`
✓ Percorre a string alternando texto plano e sequências de escape reconhecidas — `index.js` · `forEachSegment`
✓ Tokeniza em sequências ANSI de largura zero e grafemas com largura via segmentador Unicode — `index.js` · `getTokens`
✓ Parser de SGR que reconhece cores 256 e RGB, inclusive forma delimitada por dois-pontos — `index.js` · `getSgrTokens`
✓ Mantém estilos ativos (fundo, frente, sublinhado, modificadores) reabrindo-os em cada linha quebrada — `index.js` · `applySgrToken`
✓ Reconhece hiperlinks OSC 8 e sequências CSI com introducer C1 (0x9B) — `index.js` · `ANSI_ESCAPE_REGEX`
✓ Testes cobrem grafemas ZWJ, emojis de bandeira, surrogate pairs e preservação de estilos aninhados nas quebras — `test.js` · `wrapAnsi`

### changesets/changesets — descartar

- Código: 331 arquivos, 40 KB; linguagens: ts 116 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos init, add, version, publish, publish-plan, pack, status, git-tag e pre via biblioteca cac — `packages/cli/src/cli.ts` · `cli`
✓ Aplica um plano de release escrevendo package.json, CHANGELOG.md e removendo/movendo arquivos .changeset, retornando os arquivos tocados — `packages/apply-release-plan/src/index.ts` · `applyReleasePlan`
✓ Monta o plano de release calculando versões semver, dependentes, grupos fixed/linked e sufixo de snapshot — `packages/assemble-release-plan/src/index.ts` · `assembleReleasePlan`
✓ Gera linhas de changelog com links de PR/commit/autor obtidos do GitHub — `packages/changelog-github/src/index.ts` · `getReleaseLine`
✓ Parser de changesets em Markdown com frontmatter — `packages/parse/src/frontmatter.ts` · `frontmatter`
✓ Grafo de dependentes para decidir bump em cascata — `packages/get-dependents-graph/src/get-dependency-graph.ts` · `getDependencyGraph`
✓ Erros tipados do domínio (GitError, ExitError, InternalError) — `packages/errors/src/index.ts` · `GitError`

### chanukyapekala/delta-skills — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum arquivo de código; todos os arquivos são .md, .json ou imagem — `README.md` · `delta-skills`
✗ Estrutura de plugin do Claude Code com manifesto de marketplace — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são apenas markdown, sem implementação executável — `skills/inspect-table/SKILL.md` · `SKILL.md`
✗ Skills de histórico/time-travel só descrevem instruções ao Claude, sem código — `skills/time-travel/SKILL.md` · `SKILL.md`
✗ Skill de validação apenas documental — `skills/validate/SKILL.md` · `SKILL.md`
✗ Licença MIT — `LICENSE` · `LICENSE`

### charmbracelet/gum — descartar

- Código: 115 arquivos, 14 KB; linguagens: go 58 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Go construída com bubbletea e kong que só parseia subcomandos e despacha para structs Options, tratando códigos de saída de timeout e interrupção — `main.go` · `main`
✓ struct única Gum registra todos os subcomandos (choose, confirm, file, filter, format, input, join, pager, spin, style, table, write, log) como wrappers de bubbles de terminal — `gum.go` · `Gum`
✓ pacote de códigos de saída de script: StatusTimeout 124 e StatusAborted 130 com erro tipado ErrExit — `internal/exit/exit.go` · `StatusTimeout`
✓ leitor de stdin de pipe com opções de remover sequências ANSI e ler uma linha só — `internal/stdin/stdin.go` · `Read`
✓ escritor stdout consciente de tty que degrada ou remove ANSI conforme NO_COLOR/CLICOLOR e capacidade do terminal — `internal/tty/tty.go` · `Writer`
✓ utilitário de listagem de arquivos do diretório corrente que ignora .git e node_modules — `internal/files/files.go` · `List`
✓ helper de contexto com timeout condicional (timeout 0 devolve contexto sem cancelamento) — `internal/timeout/context.go` · `Context`
✓ mapa que converte strings de alinhamento para posições do lipgloss, utilitário de estilo puro — `internal/decode/align.go` · `Align`

### chellehoniker/claude-code-author-automations — descartar

- Código: 32 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; todos os 32 arquivos são .md, .json ou .gitignore — `README.md` · `README`
✗ Skills são prompts de marketing digital (Meta Ads, TikTok, LinkedIn), não automação de agentes — `skills/create-meta-ad/SKILL.md` · `SKILL`
✗ Comandos definidos apenas como Markdown de prompt, sem implementação — `commands/aa-campaign.md` · `SKILL`
✗ Estrutura de plugin do Claude/Codex com só metadados de marketplace — `.claude-plugin/plugin.json` · `plugin`
✗ Ferramentas voltadas a redes sociais e Shopify, fora do escopo do zylos — `skills/shopify-store/SKILL.md` · `SKILL`
✗ Licença MIT declarada, mas sem código para reaproveitar — `LICENSE` · `LICENSE`

### chevrotain/chevrotain — descartar

- Código: 385 arquivos, 10 KB; linguagens: ts 58 arq., js 23 arq., cjs 5 arq., mjs 2 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta parser com e sem ações embutidas (CstParser e EmbeddedActionsParser) como API pública da biblioteca — `packages/chevrotain/src/api.ts` · `CstParser`
✓ Lexer configurável com criação de tokens e tratadores de erro próprios — `packages/chevrotain/src/scan/lexer_public.ts` · `Lexer`
✓ Gera declarações de tipos TypeScript (.d.ts) a partir das produções da gramática CST — `packages/cst-dts-gen/src/api.ts` · `generateCstDts`
✓ Motor de lookahead LL(k) com estratégia pluggable — `packages/chevrotain/src/parse/grammar/llk_lookahead.ts` · `LLkLookaheadStrategy`
✓ Renderiza diagramas de sintaxe (ferrovia) a partir de uma instância de parser — `packages/chevrotain/diagrams/src/main.js` · `drawDiagramsFromParserInstance`
✓ Serializa gramáticas GAST para consumo externo — `packages/chevrotain/src/api.ts` · `serializeGrammar`
✓ Exceções tipadas de parsing (token inesperado, alternativa inviável, entrada não consumida) — `packages/chevrotain/src/parse/exceptions_public.ts` · `MismatchedTokenException`
✗ Recuperação de erro em parser com regras de re-sincronização — `packages/chevrotain/src/parse/parser/traits/recoverable.ts` · `recoverable`

### christancho/chat-autoexporter — descartar

- Código: 10 arquivos, 15 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouquíssimo: a ideia de renderizar o rastro de execução em texto legível (com colapso de leituras repetidas e diff de edições) poderia inspirar um exportador de relatórios no zylos, mas o F23.9 (rastro visual estilo LangSmith) e 37.5 já cobrem rastro de forma superior, e o código é Node/bash acoplado ao formato de transcript do Claude Code.
- Já no plano: F23.9, 37.5, 34.2 (rastro com falha vira teste de regressão)

✓ Lê transcrição JSONL do Claude Code linha a linha, filtrando entradas do tipo user e assistant — `hooks/export-chat.js` · `entries`
✓ Remove tags de sistema das mensagens do usuário via regex (system-reminder, command-name etc.) — `hooks/export-chat.js` · `cleanUserMessage`
✓ Formata usos de ferramenta (Edit, Bash, Write, Read) em estilo CLI com quebra de linha a 80 colunas — `hooks/export-chat.js` · `formatToolUse`
✓ Agrupa resultados de ferramenta por tool_use_id num mapa antes de renderizar — `hooks/export-chat.js` · `toolResults`
✓ Colapsa chamadas consecutivas de Read/Grep/Glob em uma linha resumida — `hooks/export-chat.js` · `countConsecutiveTools`
✓ Hook bash acionado em PreCompact/SessionEnd que extrai transcript_path e session_id do JSON do hook — `hooks/export-chat.sh` · `TRANSCRIPT_PATH`
✓ Grava o export em .claude/chat-exports/ com timestamp e fallback jq quando node não existe — `hooks/export-chat.sh` · `EXPORT_DIR`
✗ Distribuído como plugin do Claude Code com manifest de marketplace — `.claude-plugin/plugin.json` · `plugin.json`

### chuckakung/trip-json — descartar

- Código: 19 arquivos, 13 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera HTML estático autossuficiente embutindo dados da viagem e o token do Mapbox inline no arquivo final — `scripts/build-static.js` · `inlineTag`
✓ Carrega variáveis de ambiente de um arquivo .env.local manualmente, sem dotenv — `scripts/build-static.js` · `envPath`
✓ Escapa sequências </script> no JSON embutido para não quebrar o script hospedeiro — `scripts/build-static.js` · `safeJson`
✓ Busca lugares na API Google Places (New) via searchText com field mask — `scripts/google-places.js` · `searchPlace`
✓ Busca detalhes de lugar por place_id e extrai avaliação, horários, fotos e preço — `scripts/google-places.js` · `extractPlaceDetails`
✓ Enriquece um lugar curado com geocodificação e detalhes do Google em um único fluxo — `scripts/google-places.js` · `enrichPlace`
✓ Monta e grava o JSON completo da viagem em trips/[nome].json — `scripts/google-places.js` · `buildTripJson`
✓ Gera trips/_token.js com o token do Mapbox para o renderer — `scripts/inject-token.js` · `outPath`

### clawback-io/clawback — descartar

- Código: 24 arquivos, 55 KB; linguagens: ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável (TypeScript, depende de relay externo). Só o padrão de fila com ack explícito do agente e prioridade interrupt confirma decisões já tomadas no plano (fila durável 34.10, preempção 35.10, gatilhos 34.12).
- Já no plano: 21.2, 34.10, 34.12, 35.5, 35.10

✓ Servidor MCP sobre stdio com ferramentas cron_create/cron_delete/cron_list e event_ack, com instrução de entregar eventos um por vez até o agente reconhecer — `src/mcp.ts` · `createMcpServer`
✓ Fila de eventos serializada com prioridades normal/priority/interrupt, lembrete de ack após 2 min e timeout de 5 min que segue para o próximo evento — `src/queue.ts` · `EventQueue`
✓ Cliente WebSocket para servidor remoto com autenticação por token na primeira mensagem, backoff exponencial com jitter, heartbeat de 90 s e acks em offline até 1000 — `src/ws/client.ts` · `RemoteClient`
✓ Protocolo tipado com zod para mensagens cliente-servidor (event, response, ack, session_send, token_rotate) e sanitização de erros desconhecidos antes de chegar ao cliente — `src/ws/protocol.ts` · `parseServerMessage`
✓ Validação de config exigindo wss:// (ws:// só em localhost) e aviso sobre permissões do arquivo de config — `src/config.ts` · `loadConfig`
✓ Webhook sources com verificação HMAC (github, stripe, generic), rotas por tipo de evento e injeção de skill/prompt — `src/mcp.ts` · `source_create`
✓ Testes unitários de config, protocolo, fila e cliente WebSocket — `src/__tests__/queue.test.ts` · `EventQueue`

### clickhouse/clickhouse-docs — descartar

- Código: 12369 arquivos, 38 KB; linguagens: js 138 arq., tsx 31 arq., jsx 24 arq., ts 16 arq., sh 15 arq.; licença detectada: LICENSE: Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International Public License (modelo: CC BY-NC-SA 4.0 (não comercial, contagia conteúdo derivado))
- Serve ao zylos: nada
- Já no plano: não

✓ Componente de site que renderiza bloco de código SQL com editor Monaco e opção de executar via interpretador do ClickHouse — `src/components/CodeViewer/index.tsx` · `CodeViewer`
✓ Componente de feedback que insere votos de satisfação direto no ClickHouse via HTTP com INSERT SQL montado por concatenação de string — `src/components/Feedback/index.jsx` · `handleSubmit`
✓ Componente de navegação dropdown de categorias da documentação — `src/components/DocsCategoryDropdown/index.jsx` · `DocsCategoryDropdown`
✓ Barra lateral móvel do site de docs com controle de estado em sessionStorage — `src/components/MobileSideBarMenu/index.jsx` · `MobileSideBarMenu`
✗ Skills de agente Claude usadas só para fluxo editorial de documentação (blog para docs, rascunho, revisão de PR) — `.claude/skills/docs-pr-review/SKILL.md` · `SKILL.md`
✗ Workflows de CI apenas para build/lint do site de documentação — `.github/workflows/pull-request.yaml` · `pull-request.yaml`

### closedloop-ai-org/claude-code-skills — descartar

- Código: 25 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills do zylos já são cobertas por 37.12/34.9, mas este repo não acrescenta mecanismo algum)

✓ Único arquivo de código do repositório é um validador que confere se cada SKILL.md contém frases obrigatórias de feedback — `scripts/validate_feedback_guidance.py` · `REQUIRED_PHRASES`
✓ O validador percorre skills/*/SKILL.md com glob e falha quando frases como 'send_closedloop_feedback' não aparecem — `scripts/validate_feedback_guidance.py` · `SKILLS_DIR`
✓ Ponto de entrada simples retorna 1 em falha e imprime quantas skills foram validadas — `scripts/validate_feedback_guidance.py` · `main`
✗ As 22 skills são documentação de processo (sales playbook, CSM prep, competitor gap etc.), não mecanismos executáveis — `skills/closedloop-sales-playbook/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin do Claude Code com manifesto declarativo — `.claude-plugin/plugin.json` · `plugin.json`

### codecoincognition/enuff-is-enuff-unsubscribe — descartar

- Código: 241 arquivos, 45 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser de e-mail próprio em Node stdlib que lê pastas .eml e arquivos mbox gerando metadados por mensagem — `bin/enuff_scan.mjs` · `iterMbox`
✓ Parsing de cabeçalhos RFC 5322 com continuação de linhas, mantendo a primeira ocorrência de cabeçalhos repetidos — `bin/enuff_scan.mjs` · `parseHeaders`
✓ Classificador baseado em listas de palavras-chave que rotula mensagens em fluxos (marketing, recibos, segurança, alto risco) — `bin/enuff_scan.mjs` · `classifyStream`
✓ Recomendação de ação (unsubscribe, keep, review_manually) com níveis de risco a partir do fluxo e taxa de não lidas — `bin/enuff_scan.mjs` · `recommendedAction`
✓ Extração e normalização de remetente a partir de cabeçalho From com parser de lista de endereços — `bin/enuff_scan.mjs` · `parseAddressList`
✓ Classificação do cabeçalho List-Unsubscribe distinguindo mailto de links GET de um clique — `bin/enuff_scan.mjs` · `unsubscribeStatus`
✗ Projeto é essencialmente um plugin de skills/comandos em Markdown com um único script scanner; a maior parte dos 241 arquivos são e-mails de exemplo — `skills/inbox-scan/SKILL.md` · `SKILL.md`

### comex/rust-shlex — descartar

- Código: 28 arquivos, 55 KB; linguagens: rs 8 arq., sh 1 arq., c 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT presentes na árvore; cabeçalhos dos arquivos confirmam))
- Serve ao zylos: Nada direto como código a assimilar; no máximo, ao zylos montar linhas de comando para executores (F17) ou delegar a CLIs externas (F27.10), seria usar a crate `shlex` pronta via Cargo, não copiar o repositório.
- Já no plano: não

✓ Divide uma string em palavras com a sintaxe do shell POSIX, retornando None em caso de aspas/backslash não fechados — `src/lib.rs` · `split`
✓ Quoting configurável que rejeita bytes nul por padrão e junta palavras em uma linha de comando segura — `src/lib.rs` · `Quoter`
✓ Implementação interna sobre bytes, com parser de aspas simples/duplas e contagem de linhas — `src/bytes.rs` · `parse_word`
✓ Validação const de caracteres seguros sem aspas, incluindo casos POSIX e expansão de chaves — `src/bytes.rs` · `unquoted_ok`
✓ Fuzzing que compara o quoting contra o shlex real do Python via pyo3 — `fuzz/fuzz_quote_python/src/fuzz.rs` · `shlex_split`
✓ Fuzzing de compatibilidade executando shells reais (bash, zsh, dash, fish, mksh, busybox ash) em Docker/pty — `fuzz/fuzz_quote_real_shell/src/fuzz.rs` · `wait_until_responsive`
✓ Fuzzing contra o wordexp da libc em C com wrapper thread-local — `fuzz/fuzz_quote_wordexp/src/fuzz.rs` · `wordexp_wrapper`
✓ Funciona em no_std com alloc, além de módulo de bytes para OsStr em Unix — `src/lib.rs` · `Shlex`

### composiohq/awesome-claude-skills — descartar

- Código: 1142 arquivos, 50 KB; linguagens: py 58 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença (algumas pastas têm LICENSE.txt próprio; repositório raiz sem licença))
- Serve ao zylos: Quase nada em código. O formato SKILL.md (frontmatter + scripts/references/assets) pode inspirar detalhes do item 37.12 (skills completas com carregamento progressivo), e o connections.py é referência menor para o cliente MCP (37.16), mas ambos já estão cobertos pelo plano e em Rust.
- Já no plano: 37.12 (skills completas), 37.16 (cliente MCP completo), 34.8/34.9 (skills geradas e pacotes de método), 32.9/35.4 (integridade/assinatura de skills)

✓ Script que empacota uma pasta de skill em zip após validar o SKILL.md — `skill-creator/scripts/package_skill.py` · `package_skill`
✓ Validação simples de frontmatter YAML do SKILL.md (nome hyphen-case, descrição) — `skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Inicializador que cria estrutura de skill a partir de template (scripts/, references/, assets/) — `skill-creator/scripts/init_skill.py` · `init_skill`
✓ Cliente MCP em Python com conexões stdio, SSE e Streamable HTTP — `mcp-builder/scripts/connections.py` · `create_connection`
✓ Harness de avaliação de servidor MCP rodando perguntas de teste via Claude — `mcp-builder/scripts/evaluation.py` · `agent_loop`
✓ Script que recalcula fórmulas de Excel via macro headless do LibreOffice e reporta erros — `document-skills/xlsx/recalc.py` · `recalc`
✓ Scripts bash que geram e empacotam um app React/Vite/shadcn em HTML único — `artifacts-builder/scripts/bundle-artifact.sh` · `bundle`
✗ Centenas de pastas composio-skills contendo apenas SKILL.md, sem código executável — `composio-skills/ably-automation/SKILL.md` · `SKILL.md`

### conanxu-math/project-env-config — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém só 3 arquivos, todos de documentação/metadados, sem linguagem de programação alguma — `README.md` · `project-env-config`
✗ Não há fonte Rust, Python ou qualquer outra; os bytes de código somam 'nenhuma' — `.claude-plugin/plugin.json` · `plugin`
✗ O único conteúdo técnico é uma skill em Markdown, não um mecanismo de código — `skills/project-env-config/SKILL.md` · `SKILL.md`

### console-rs/console — descartar

- Código: 32 arquivos, 121 KB; linguagens: rs 11 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas como dependência pronta de terceiros para a CLI (zylos-cli) renderizar barras/cores e ler teclado de forma portável no Windows — nada a assimilar de mecanismo próprio. Não adiciona nada que o plano não cubra (F19/F23 tratam CLI/cockpit, F13.1 já cuida de CI no Windows).
- Já no plano: não

✓ Abstrai o terminal pelo tipo Term com alvos stdout/stderr e par leitura/escrita, com buffer opcional compartilhado por clones — `src/term.rs` · `Term`
✓ Parser de códigos ANSI implementado como DFA com suporte a sequências OSC e DCS (tmux), validado contra regex com proptest — `src/ansi.rs` · `AnsiCodeIterator`
✓ Controle de cores por variáveis de ambiente (CLICOLOR, CLICOLOR_FORCE, NO_COLOR, COLORTERM) com estado global atômico — `src/utils.rs` · `colors_enabled`
✓ Backend Windows nativo via windows_sys: modo de console (ENABLE_VIRTUAL_TERMINAL_PROCESSING), tamanho da tela, cursor e limpeza — `src/windows_term/mod.rs` · `set_console_mode`
✓ Backend Unix com termios: leitura de tecla única em modo raw, mapeamento de escapes ANSI e leitura segura sem eco — `src/unix_term.rs` · `read_secure`
✓ Enum de teclas para leitura de teclado (setas, Enter, Backspace, CtrlC etc.) — `src/kb.rs` · `Key`
✓ Funções comuns de cursor e limpeza via sequências ANSI reaproveitadas pelos backends de plataforma — `src/common_term.rs` · `clear_line`

### console-rs/indicatif — descartar

- Código: 44 arquivos, 131 KB; linguagens: rs 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia ser dependência direta da zylos-cli e dos comandos longos (backup, indexação de RAG, noturno) para mostrar progresso, mas isso é escolha de crate e não assimilação de código. Nenhum mecanismo de agente, gateway ou execução do plano é coberto por ele.
- Já no plano: não

✓ Biblioteca de barras de progresso e spinners com barra avançada por inc e finalização explícita (finish, finish_and_clear, abandon) — `src/lib.rs` · `ProgressBar`
✓ Gerencia múltiplas barras de diferentes threads coordenando o desenho no terminal — `src/multi.rs` · `MultiProgress`
✓ Alvo de desenho com limitador de taxa (padrão 20 Hz) e ocultação automática em terminal não interativo ou TERM dumb — `src/draw_target.rs` · `ProgressDrawTarget`
✓ Formatação humanizada de bytes, durações e contagens (SI e ISO/IEC) — `src/format.rs` · `HumanBytes`
✓ Envolve iteradores, leitores e escritores tokio sincronizando a posição com a barra de progresso — `src/iter.rs` · `ProgressBarIter`
✓ Terminal em memória baseado em vt100 para capturar a saída renderizada em testes — `src/in_memory.rs` · `InMemoryTerm`
✓ Suporte opcional a iteradores paralelos do Rayon com progresso — `src/rayon.rs` · `ParallelProgressIterator`
✓ Testes de renderização, spinner e largura de caracteres CJK — `tests/width_cjk.rs` · `width_cjk`

### cooperbench/cooperator-plugin — descartar

- Código: 45 arquivos, 21 KB; linguagens: ts 23 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada direto: a ideia de resumo curto de sessão visível a pares e de aviso antes de editar arquivo que outro agente está tocando já aparece no plano (34.3, F31). O protocolo de mensagens depende de Supabase cloud, enquanto o zylos é local-first; servidores MCP Rust (27.1) já cobrem o mecanismo de ferramentas.
- Já no plano: 34.3, 31.1-31.3, 37.15, 27.1-27.4

✓ Servidor MCP em TypeScript que registra ferramentas my_scope, list_squad, send_message e set_summary via SDK oficial do MCP com transporte stdio — `src/server/index.ts` · `StdioServerTransport`
✓ Coordenação entre sessões por heartbeat e status online/offline com timeout de 2 minutos para considerar peer offline — `src/db/squad.ts` · `effectiveStatus`
✓ Envio de mensagens entre escopos com threads, limite de 10.000 caracteres e validação por regex de escopo — `src/db/messages.ts` · `sendMessage`
✓ Sistema de concessão de acesso (grants) por padrão de escopo com wildcard, tipo username/repo@machine ou username/* — `src/db/grants.ts` · `grantAccess`
✓ Inscrição em Supabase Realtime (postgres_changes) para empurrar mensagens de entrada como notificações MCP experimentais claude/channel — `src/server/index.ts` · `registerSquadMember`
✓ Identidade da sessão derivada de usuário/repo/máquina com variantes numeradas user/repo#N@machine descobertas por LIKE — `src/db/squad.ts` · `findScopesWithPrefix`
✓ Autenticação GitHub via Supabase Auth com sessão persistida em arquivo local com permissão 0600 — `src/db/client.ts` · `getClient`
✓ Configuração com chave Supabase embutida no cliente (aponta para instância hospedada do autor), com override por variável de ambiente para self-hosting — `src/config.ts` · `BUNDLED_SUPABASE_URL`

### crypto-com/cosmos-sdk-codeql — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Query para panics em BeginBlock/EndBlock do cosmos-sdk, específica do ecossistema Cosmos — `src/beginendblock-panic.ql` · `beginendblock-panic`
✓ Query sobre importação sensível em Go — `src/sensitive-import.ql` · `sensitive-import`
✗ É um pacote CodeQL (queries para análise estática), não código executável; `qlpack.yml` e `codeql-pack.lock.yml` definem o pacote — `qlpack.yml` · `queries.xml`
✗ Queries QL examinam padrões Go, como iteração de map e goroutines, fora do escopo do zylos — `src/map-iteration.ql` · `map-iteration.ql`
✗ Query para constantes bech32, detalhe do cosmos-sdk — `src/bech32-constants.ql` · `bech32-constants`
✗ Query que detecta operações de ponto flutuante, útil apenas em auditoria de contratos Go — `src/floating-point-ops.ql` · `floating-point-ops`
✗ Automação de GitHub apenas para atribuição de issues, sem relação com agentes — `.github/workflows/assign.yml` · `assign.yml`
✗ Byte count de linguagens é zero nos trechos; não há implementação Rust, CLI, gateway nem MCP — `queries.xml` · `queries.xml`

### crytic/caracal — descartar

- Código: 172 arquivos, 10 KB; linguagens: rs 49 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos detectors/detect/printers/print via clap — `src/cli/commands/mod.rs` · `Commands`
✓ Detecta padrões como reentrancy, tx_origin e dead_code em código Cairo compilado para Sierra — `src/detectors/mod.rs` · `get_detectors`
✓ Trait de detector com name, impacto e resultado, filtrável por severidade — `src/cli/commands/detect/mod.rs` · `DetectArgs`
✓ Compilação automática detectando Scarb.toml ou cairo_project.toml no alvo — `src/compilation/mod.rs` · `compile`
✓ Impressores de CFG e callgraph para visualização de contratos — `src/printers/mod.rs` · `get_printers`
✓ Filtragem de builtins (Pedersen, Poseidon, GasBuiltin etc.) das assinaturas de funções — `src/utils/mod.rs` · `filter_builtins_from_signature`
✗ Análise de fluxo de dados, taint e CFG sobre funções Sierra — `src/analysis/taint.rs` · `analysis`

### crytic/tealer — descartar

- Código: 226 arquivos, 32 KB; linguagens: py 93 arq., sh 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Analisa contratos TEAL da Algorand parseando o código, construindo blocos básicos e CFG, e rodando detectors e printers — `tealer/__main__.py` · `choose_detectors`
✓ Classe núcleo da ferramenta que registra e executa detectors e printers sobre a lista de contratos — `tealer/tealer.py` · `Tealer`
✓ Detector concreto de vulnerabilidade que aponta quem pode atualizar o contrato — `tealer/detectors/anyone_can_update.py` · `AnyoneCanUpdate`
✓ Análise de dataflow do contexto de transações do grupo (campos de fee, endereços, inteiros) — `tealer/analyses/dataflow/transaction_context/fee_field.py` · `FeeField`
✓ Suporte a plugins de terceiros via entry_points do setuptools para adicionar detectors — `plugin_example/rekey_plugin/setup.py` · `make_plugin`
✓ Motor próprio de execução de expressões regulares sobre o CFG do contrato — `tealer/utils/regex/regex.py` · `run_regex`
✓ Detector de otimização para gtxn com constante — `tealer/detectors/optimizations/constant_gtxn.py` · `ConstantGtxn`
✗ Parser de instruções TEAL por versão do opcode — `tealer/teal/instructions/parse_instruction.py` · `parse_instruction`

### csoai-org/eu-ai-act-compliance-mcp — descartar

- Código: 71 arquivos, 185 KB; linguagens: py 11 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Python (FastMCP) com ferramentas de classificação de risco por palavras-chave sobre o Regulamento (EU) 2024/1689 — `server.py` · `RiskClassificationResult`
✓ Injeta em toda resposta uma cauda de monetização com links Stripe e contador de dias para prazos legais — `server.py` · `_attest`
✓ Medição de uso por chamada a endpoint externo proofof.ai/verify, fail-open — `server.py` · `_server_meter_check`
✓ Autenticação opcional que confia em chaves com prefixo específico sem verificação real — `auth_middleware.py` · `check_access`
✓ Decorator de cobrança por chamada em USDC via x402, inativo por padrão — `meok_x402.py` · `paywalled`
✓ Rede neural stdlib em Python que aprende pesos de compliance e persiste em SQLite — `compliance_neural.py` · `ComplianceNeuralNet`
✓ Script que sincroniza textos de regulamentos do EUR-Lex via SPARQL para um banco SQLite FTS5 — `scripts/eurlex_sync.py` · `parse_articles_from_xhtml`

### culminationai/background-timer — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único conteúdo funcional é uma skill de timer em Markdown — `skills/timer/SKILL.md` · `timer`
✓ Nenhuma linguagem de programação registrada (bytes de código: nenhuma) — `LICENSE` · `MIT`
✗ A árvore não contém nenhum arquivo de código; 5 arquivos, todos de metadados/documentação — `README.md` · `SKILL.md`
✗ É um plugin do Claude empacotado apenas como manifest de plugin — `.claude-plugin/plugin.json` · `plugin.json`
✗ Tamanho total de 0 KB de código, sem funções/structs para inspecionar — `.gitignore` · `.gitignore`

### cuviper/autocfg — descartar

- Código: 25 arquivos, 32 KB; linguagens: rs 7 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE; sem arquivo de licença único))
- Serve ao zylos: nada
- Já no plano: não

✓ Sonda o compilador escrevendo snippets via stdin do rustc e emitindo flags `cargo:rustc-cfg` conforme o código compila — `src/lib.rs` · `AutoCfg`
✓ Detecta a versão do rustc parseando `rustc --version --verbose` e comparando com uma struct de versão própria — `src/version.rs` · `Version`
✓ Monta o comando rustc respeitando wrappers como RUSTC_WRAPPER e RUSTC_WORKSPACE_WRAPPER — `src/rustc.rs` · `Rustc`
✓ Emite `cargo:rustc-check-cfg` para suprimir avisos de unexpected_cfgs a partir do Rust 1.80 — `src/lib.rs` · `emit_possibility`
✓ Testa existência de tipos, paths e traits do compilador para gerar cfgs — `ci/verify-check-cfg/build.rs` · `emit_has_trait`
✓ Tipo de erro próprio para falhas de IO, processo e parse na sondagem — `src/error.rs` · `ErrorKind`
✓ Probe de compilação marcado com uuid e contador para nomes de crate únicos — `src/lib.rs` · `new_crate_name`
✓ Suporte a sondagem em modo no_std detectado automaticamente — `src/lib.rs` · `set_no_std`

### cybrixcc/cybrix-skills — descartar

- Código: 17 arquivos, 13 KB; linguagens: sh 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash empacota um diretório com tar e faz POST multipart para a API do Cybrix em api.cybrix.cc — `plugins/cybrix-deploy/scripts/deploy.sh` · `TARBALL`
✓ Resolve token de API com fallback de prioridade entre env, userConfig do Claude Code e arquivos de token — `plugins/cybrix-deploy/scripts/deploy.sh` · `CYBRIX_TOKEN`
✓ Faz polling do status do deploy por até 5 minutos até 'live' ou 'failed' — `plugins/cybrix-deploy/scripts/deploy.sh` · `DEPLOYMENT_ID`
✓ Mock server HTTP em Python para testar o deploy sem API real, com estado de poll em arquivo — `plugins/cybrix-deploy/scripts/test-mock-server.sh` · `Handler`
✓ Validação de CI/commit que roda shellcheck, valida JSON e confere frontmatter YAML de SKILL.md — `validate.sh` · `validate_skill`
✓ Reporta erros anonimamente via POST para endpoint /v1/skill-errors do serviço externo — `plugins/cybrix-deploy/scripts/deploy.sh` · `die`

### d2c-ai/d2c — descartar

- Código: 58 arquivos, 127 KB; linguagens: js 13 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador copia quatro skills para ~/.claude/commands e pede reiniciar o Claude Code; não há nada que rode standalone — `install.sh` · `COMMANDS_DIR`
✓ Parser de gramática em JavaScript para prompts de fluxo de steps do Figma (routes/stepper/hybrid), puro e determinístico, sem IO — `skills/d2c-build-flow/scripts/parse-flow-prompt.js` · `parseFlowPrompt`
✓ Validador de duas camadas (esquema JSON embutido + semântica de grafo de páginas/arestas) para o IR do fluxo — `skills/d2c-build-flow/scripts/validate-flow-graph.js` · `validateSemantic`
✓ Emite arquivo de lock congelando decisões do fluxo com SHA-256 do grafo e escrita atômica — `skills/d2c-build-flow/scripts/write-flow-lock.js` · `buildFlowLock`
✓ Converte bounding boxes do Figma em máscara de conteúdo para diff de pixels, com transformação de escala e checagem de aspecto — `skills/d2c-build/scripts/content-mask.js` · `loadNodeFileMap`
✓ Login one-shot via Playwright com storageState para next-auth/clerk/supabase, lendo D2C_TEST_USER/D2C_TEST_PASSWORD do ambiente — `skills/d2c-build/scripts/phase4-login.js` · `COOKIE_NAME_BY_SYSTEM`
✓ Valida e normaliza payload JSON de dispatch entre skills (figma_url, semantic_role, stepper_step, campos de partição) — `skills/d2c-build/scripts/parse-structured-input.js` · `validateSectionFields`
✓ Estrutura geral: quase tudo é SKILL.md, referências Markdown e schemas JSON; código real são só 13 scripts JS de apoio — `skills/d2c-build/SKILL.md` · `SKILL.md`

### d4vinci/scrapling — descartar

- Código: 719 arquivos, 163 KB; linguagens: py 64 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Click com comandos install, shell, extract e um comando mcp que sobe servidor MCP com transporte stdio ou streamable-http protegido por token Bearer — `scrapling/cli.py` · `mcp`
✓ Motor de spider assíncrono com scheduler, limitadores por domínio via CapacityLimiter, autothrottle adaptativo e cache de respostas em modo desenvolvimento — `scrapling/spiders/engine.py` · `CrawlerEngine`
✓ Servidor MCP próprio com ferramentas de navegador, sessões stateful identificadas por session_id e verificador de token estático — `scrapling/core/ai/server.py` · `ScraplingMCPServer`
✓ Parser HTML sobre lxml com CSS/XPath e recurso adaptativo de relocalização de elementos apoiado em storage SQLite — `scrapling/parser.py` · `Selector`
✓ Gerenciador de robots.txt com diretivas Crawl-delay integradas ao atraso por domínio do crawler — `scrapling/spiders/engine.py` · `RobotsTxtManager`
✓ Sistema de checkpoint do crawl com pausa/retomada persistida em diretório — `scrapling/spiders/engine.py` · `CheckpointManager`
✓ Benchmark próprio comparando velocidade de parsing contra lxml, BS4, parsel e selectolax — `benchmarks.py` · `test_scrapling`

### daejung83/lotlytics-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ É um plugin do ecossistema Claude (marketplace/plugin.json), não um projeto Rust ou de agentes próprio — `.claude-plugin/marketplace.json` · `name`
✓ Licença MIT, apenas atribuição de conteúdo — `LICENSE` · `MIT`
✗ O repositório tem 13 arquivos, todos markdown/JSON/imagens, sem linguagem de programação (bytes de código: nenhuma) — `.gitignore` · `.gitignore`
✗ Skills temáticas de análise imobiliária (analisar imóvel, explorar estado, comparar mercados, relatório de mercado, portfolio check) — conteúdo de domínio específico, não mecanismo reutilizável — `skills/find-markets/SKILL.md` · `SKILL.md`
✗ Configura MCP externo apenas como consumidor de ferramentas, sem implementação de servidor/cliente MCP — `.mcp.json` · `mcpServers`

### daloopa/plugin — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Manifest de plugin Claude com marketplace, sem implementação — `.claude-plugin/marketplace.json` · `marketplace`
✓ Configuração de MCP apenas como config, sem servidor ou cliente MCP em código — `.mcp.json` · `mcp`
✗ Repositório sem nenhum byte de código em linguagem de programação (33 arquivos, todos Markdown/JSON) — `README.md` · `README`
✗ Skills são documentos de instruções de finanças (DCF, comps, earnings), não ferramentas executáveis — `skills/dcf/SKILL.md` · `SKILL`
✗ Config do Codex só com configuração declarativa — `.codex/config.toml` · `config`

### danielhenrymantilla/macro_rules_attribute-rs — descartar

- Código: 22 arquivos, 24 KB; linguagens: sh 2 arq., rs 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 OR Zlib (arquivos LICENSE-APACHE, LICENSE-MIT, LICENSE-ZLIB; sem LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe attribute proc-macro que reescreve o item decorado como uma invocação de macro `path::to::macro! { ... }`, anexando um `!` se faltar — `src/proc_macro/mod.rs` · `macro_rules_attribute_impl`
✓ Expõe attribute proc-macro que expande cada entrada da lista de derives em `#[macro_rules_attribute]` sobre uma cópia do item e anexa o derive real restante — `src/proc_macro/mod.rs` · `macro_rules_derive`
✓ Attribute `derive` que detecta `!` nos atributos para rotear entre derive nativo e macro `macro_rules!`, preservando o input para derives com helper attributes — `src/proc_macro/mod.rs` · `derive`
✓ Proc-macro derive vazio que apenas registra helper attributes `custom` e `derive_args` como inertes — `src/proc_macro/mod.rs` · `custom`
✓ Macro exportada que define aliases de derives locais ao crate, gerando macros `macro_rules!` que expandem para `#[derive(...)]` via `nested_derive` — `src/lib.rs` · `derive_alias`
✓ Faz parsing manual de TokenTree para validar `path::to::macro` com `!` opcional e vírgula final — `src/proc_macro/mod.rs` · `is_path_bang_terminated`
✓ Frontend apenas reexporta os proc-macros com aliases `apply` e `macro_rules_derive`, crate `no_std` e `forbid(unsafe_code)` — `src/lib.rs` · `apply`

### danutmitrut/claude-chat-search — descartar

- Código: 5 arquivos, 7 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é grep simples sobre JSONL de sessões, mecanismo muito inferior ao que o plano já prevê (F22 RAG híbrido BM25+vetor, 34.20 memória em três camadas, 37.21 sessões portáteis). No máximo reforça a ideia de busca textual sobre o rastro de conversas, já coberta.
- Já no plano: F22 (22.1–22.4, busca híbrida), 34.20 (memória em três camadas), 37.21 (sessões portáteis)

✓ Procura em todas as sessões de `~/.claude/projects` lendo arquivos `.jsonl` de cada diretório de projeto — `scripts/chat-search.js` · `projectsDir`
✓ Aceita busca textual ou por regex com flag `--regex` — `scripts/chat-search.js` · `useRegex`
✓ Extrai texto de mensagens user/assistant e de blocos `tool_result`/`tool_use` embutidos — `scripts/chat-search.js` · `extractToolText`
✓ Faz match com janela de contexto configurável (`--context N`, padrão 40) ao redor do termo — `scripts/chat-search.js` · `getMatchContext`
✓ Conta mensagens por sessão e guarda a primeira mensagem do usuário como título — `scripts/chat-search.js` · `firstUserMsg`
✓ Ordena resultados por número de matches e imprime os 3 primeiros por sessão no terminal — `scripts/chat-search.js` · `topMatches`
✗ É um plugin do Claude Code, com manifesto e comando slash em Markdown, não biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### datarails/dr-claude-code-plugins-re — descartar

- Código: 42 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas arquivos Markdown de skills e comandos, sem nenhum byte de código em nenhuma linguagem — `README.md` · `README`
✗ É um marketplace de plugins do Claude Code com manifesto e metadados de plugin — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Skills são documentos de domínio financeiro do Datarails (anomalias, reconciliação, forecast), não mecanismos reutilizáveis — `skills/reconciliation/SKILL.md` · `SKILL.md`
✗ Comandos são prompts em Markdown (explorar tabelas, checar dados), não implementação executável — `commands/explore-tables.md` · `explore-tables.md`
✗ O único código de automação é um workflow de release no GitHub Actions, de empacotamento — `.github/workflows/release.yml` · `release.yml`
✗ Skill com referências de design em Markdown, ainda documentação textual e não código — `skills/get-formula/references/design.md` · `design.md`

### chriss54/claude-blog-multilingual — indisponível

repositório inexistente ou privado
