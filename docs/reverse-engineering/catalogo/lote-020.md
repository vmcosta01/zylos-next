# Catálogo — lote 020

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 9 · descartar 37 · indisponível 3 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness) | analisar a fundo | Harness TypeScript monolítico e real (24 mil arquivos) com gateway Remote/WebSocket, controle de acesso por principal, ACP servidor sobre stdio, controlador de jobs em segundo plano e sessões persistidas — mecanismos concretos que se sobrepõem ao F27 (ACP/MCP) mas podem adiantar detalhes de desenho (snapshot de acesso incremental, follow de saída de job, múltiplas conexões de credenciais). |
| 2 | [crypdick/obsidian-knowledge](https://github.com/crypdick/obsidian-knowledge) | garimpar | Código Python real e testado de memória/RAG sobre vault Obsidian (busca híbrida com MMR e decaimento temporal, indexação incremental com TTL e watchdog, hooks de sessão) que rende ideias para a F22, mesmo não sendo Rust. |
| 3 | [curtisthe/three-pillars-plugin](https://github.com/curtisthe/three-pillars-plugin) | garimpar | Plugin de orquestração para Claude Code (Python/shell + agentes em Markdown) com código real de limites orçamentários por agente, watchdog de slots e resolução de spawns; não é Rust e a maior parte é coberta pelo plano, mas há mecanismos concretos dignos de garimpo. |
| 4 | [daanielcruz/gsearch-mcp](https://github.com/daanielcruz/gsearch-mcp) | garimpar | Servidor MCP real em Go que expõe busca web via Gemini CLI e Antigravity (OAuth/PKCE, onboarding Code Assist), mecanismo concreto e reaproveitável como provedor de busca barato, mas é wrapper de APIs de terceiros com segredos de cliente embutidos no código |
| 5 | [danieljohnmorris/ilo-lang](https://github.com/danieljohnmorris/ilo-lang) | garimpar | Linguagem DSL compilável (VM+JIT Cranelift) desenhada para agentes, com código Rust real e dois mecanismos concretos reaproveitáveis (grafo de programa com orçamento de tokens e diagnósticos com fix plan mecânico), embora não seja um orquestrador de agentes. |
| 6 | [dash0hq/dash0-agent-plugin](https://github.com/dash0hq/dash0-agent-plugin) | garimpar | Plugin de telemetria (Go) que instrumenta via hooks os CLIs de agentes (Claude Code, Codex, Cursor, Copilot, amp, pi, OpenCode) e emite spans OTLP de chat/ferramenta/subagente com uso e custo — código real, testado, com mapeamento por agente que serve de referência ao rastro e à delegação do zylos. |
| 7 | [daveangulo/twining-mcp](https://github.com/daveangulo/twining-mcp) | garimpar | Servidor MCP TypeScript real e maduro de memória/coordenação de agentes (blackboard, decisões, grafo, handoffs, embeddings), útil como referência de design para memória e MCP do zylos, mas em TS e com muitas coisas já cobertas pelo plano. |
| 8 | [dayuanjiang/next-ai-draw-io](https://github.com/dayuanjiang/next-ai-draw-io) | garimpar | Código real e maduro de servidor MCP que deixa um agente editar um diagrama draw.io ao vivo no navegador com detectação de edição concorrente e persistência de sessão — mecanismos úteis, mas domínio (diagramas) é lateral ao zylos. |
| 9 | [deadsimple-xyz/hats](https://github.com/deadsimple-xyz/hats) | garimpar | Mecanismo real e bem testado de cercas por papel via hooks (guards de leitura/escrita, auditoria de Bash, gates de tarefa, canais por entrada), mas tudo em bash acoplado aos hooks do Claude Code/Codex — vale minerar as ideias, não portar o código. |
| 10 | [dev-jahn/md-linker](https://github.com/dev-jahn/md-linker) | garimpar | Código Python real e funcional de grafo de links de Markdown com detecção de staleness por seção via hooks, útil como referência para memória/docs do zylos, mas é toolzinho Claude Code fora do escopo Rust central. |
| 11 | [culminationai/claude-sounds](https://github.com/culminationai/claude-sounds) | descartar | Plugin de efeitos sonoros para o Claude Code: quase todo o repositório são arquivos .mp3 e um único script shell de ~500 bytes, sem qualquer mecanismo de agentes aproveitável. |
| 12 | [curlymolelabs/supericons](https://github.com/curlymolelabs/supericons) | descartar | Repositório sem nenhum código real (0 bytes de código): é apenas empacotamento/config de plugin e uma skill em Markdown para busca de ícones via MCP. |
| 13 | [cwinvestments/memstack](https://github.com/cwinvestments/memstack) | descartar | É um plugin/pacote de skills em Markdown e scripts Python/Shell para o Claude Code, não um mecanismo Rust reaproveitável; o plano do zylos já cobre memória, skills, ganchos e verificação com mais profundidade. |
| 14 | [cyber-qais/justkeepswimming](https://github.com/cyber-qais/justkeepswimming) | descartar | Não é um sistema de agentes: é um plugin de skill para Claude Code com documentação e um único script Node de auditoria de BOARD.md contra o git, sem mecanismo reaproveitável ao zylos. |
| 15 | [cypress-io/ai-toolkit](https://github.com/cypress-io/ai-toolkit) | descartar | Pouquíssimo código real (extensão VS Code trivial que só registra um servidor MCP remoto do Cypress Cloud); o resto são skills em Markdown e configurações — nada reaproveitável para o zylos. |
| 16 | [cyrusxyl/agent-discussion](https://github.com/cyrusxyl/agent-discussion) | descartar | Não é um projeto de agentes em Rust: é um plugin/skill do Claude Code com um único script bash de ~2 KB e documentação, sem mecanismo reaproveitável além de um watcher de arquivo. |
| 17 | [cyvnrs/smdd-toolkit](https://github.com/cyvnrs/smdd-toolkit) | descartar | Não há código algum: 0 bytes em qualquer linguagem, só arquivos Markdown (skills/prompts para Claude Code, docs e um exemplo fictício). |
| 18 | [d0gesec/pownie](https://github.com/d0gesec/pownie) | descartar | Plugin de Claude Code em shell/Python para ofensiva (Kali/Neo4j), sem código Rust real e mecanismo não reaproveitável ao núcleo zylos. |
| 19 | [d4rkninja/code-guardian](https://github.com/d4rkninja/code-guardian) | descartar | Não é código funcional: são apenas prompts/skills em Markdown e um script shell de instalação de hooks do Claude Code (2 KB de shell no total), sem lógica reaproveitável para o zylos. |
| 20 | [dacrypt/xiao](https://github.com/dacrypt/xiao) | descartar | É uma CLI Python de controle de aspirador Xiaomi/Roborock (MIoT, nuvem Xiaomi, dashboard FastAPI); não tem relação com agentes de IA, gateway de modelos ou orquestração. |
| 21 | [daegweon/cmux-mcp](https://github.com/daegweon/cmux-mcp) | descartar | Wrapper MCP fino em Node que só chama o binário do app cmux (macOS) via shell; mecanismos de terminal/PTY já são cobertos pelo plano do zylos, nada reaproveitável. |
| 22 | [dailybothq/dailybot-claude-plugin](https://github.com/dailybothq/dailybot-claude-plugin) | descartar | Plugin de hooks em bash para nudges de standup diário via Claude Code, com zero relação com o stack Rust do zylos; o único mecanismo relevante (gatilho de fim de turno com portão determinístico+LLM) já é coberto pelo plano. |
| 23 | [damianbuilds-ai/atlas-method](https://github.com/damianbuilds-ai/atlas-method) | descartar | É um plugin de método/protocolo em shell e JavaScript para scaffolding de documentos de agentes (Claude/Grok/Codex/Gemini), não código Rust de agentes; tudo que faz é coberto (e melhor) pelo plano do zylos. |
| 24 | [dancolta/seo-drift-monitor](https://github.com/dancolta/seo-drift-monitor) | descartar | Monitor de SEO drift em Python (baseline/check de páginas via PSI), skill do Claude Code sem relação com agentes Rust do zylos. |
| 25 | [dangogit/saas-toolkit](https://github.com/dangogit/saas-toolkit) | descartar | É só um instalador bash de plugins/skills markdown para o Claude Code, sem biblioteca ou mecanismo executável reaproveitável para o zylos. |
| 26 | [dansinker/tacofancy](https://github.com/dansinker/tacofancy) | descartar | Repositório de receitas de tacos em Markdown, sem nenhum código real (0 bytes de código); nada relacionado a agentes ou orquestração. |
| 27 | [databricks/databricks-agent-skills](https://github.com/databricks/databricks-agent-skills) | descartar | É um pacote de skills em Markdown e hooks Python específicos da plataforma Databricks, sem mecanismo de agente reutilizável e com licença proprietária. |
| 28 | [datadog-labs/claude-code-plugin](https://github.com/datadog-labs/claude-code-plugin) | descartar | Plugin do Claude Code específico da Datadog (painel macOS em Swift + hooks shell para visualizações MCP), sem mecanismo genérico reaproveitável pelo zylos |
| 29 | [dataforseo/mcp-server-typescript](https://github.com/dataforseo/mcp-server-typescript) | descartar | Servidor MCP vendor-lock-in para a API DataForSEO (SEO/dados de mercado) em TypeScript; o zylos já tem MCP servidor/cliente completo no plano e nada do código é mecanismo geral reaproveitável. |
| 30 | [datahub-project/datahub-skills](https://github.com/datahub-project/datahub-skills) | descartar | Repositório essencialmente de documentação/prompts em Markdown (skills para agentes Claude sobre DataHub), com apenas 2 scripts auxiliares Python/Shell; nada reaproveitável como mecanismo de código para o zylos. |
| 31 | [datalishq/zuckerbot](https://github.com/datalishq/zuckerbot) | descartar | Cliente TypeScript fino para uma API SaaS proprietária de anúncios Meta (zuckerbot.ai), empacotado como servidor MCP e CLI; não contém orquestração de agentes, gateway, sandbox nem memória — tudo dependente de serviço remoto de terceiros. |
| 32 | [datarobot-oss/datarobot-agent-skills](https://github.com/datarobot-oss/datarobot-agent-skills) | descartar | Coleção de skills Claude/Codex para a plataforma DataRobot em Python: não é código de orquestração de agentes em Rust nem mecanismo reaproveitável ao zylos. |
| 33 | [dataslayer-ai/marketing-skills](https://github.com/dataslayer-ai/marketing-skills) | descartar | Pacote de skills/marketing em Python para Claude Code com dados do Dataslayer MCP; nada de agentes, orquestração ou mecanismos genéricos reutilizáveis pelo zylos. |
| 34 | [datit309/supergraph](https://github.com/datit309/supergraph) | descartar | É um pacote de plugins/skills em Markdown e scripts JS/TS para harnesses de terceiros (Claude/Codex/OpenCode/DSH), sem mecanismo reaproveitável que o plano do zylos já não cubra melhor; não é projeto de agentes em Rust. |
| 35 | [datoga/chess-coach-ai](https://github.com/datoga/chess-coach-ai) | descartar | Projeto Python específico de xadrez (análise de partidas, agentes Claude em Markdown), sem mecanismo de orquestração ou infraestrutura de agentes reaproveitável ao zylos. |
| 36 | [davemorin/supacrawl](https://github.com/davemorin/supacrawl) | descartar | CLI em Go para arquivar/auditar bancos Supabase (Postgres) em SQLite com backup age-criptografado; domínio e linguagem fora do escopo do zylos. |
| 37 | [davidwilsby/agent-ping](https://github.com/davidwilsby/agent-ping) | descartar | Plugin TypeScript pequeno de sons/notificações para o Claude Code no macOS; nada reaproveitável para um projeto Rust de agentes. |
| 38 | [daytona/skills](https://github.com/daytona/skills) | descartar | Repositório sem nenhum código real: é só documentação Markdown de referência da API/SDKs do Daytona empacotada como skill do Claude, com 0 bytes de código executável. |
| 39 | [decibelsystems/peers](https://github.com/decibelsystems/peers) | descartar | Não há código real: 12 arquivos, zero bytes de código, apenas Markdown de skills/templates e JSON de plugin do Claude. |
| 40 | [decibelsystems/superpowers](https://github.com/decibelsystems/superpowers) | descartar | É essencialmente um pacote de skills em Markdown (prompts/métodos) para Claude Code/OpenCode/Codex, com poucos scripts Node de suporte; não há mecanismo de orquestração em Rust reaproveitável. |
| 41 | [decibelsystems/tools-plugin](https://github.com/decibelsystems/tools-plugin) | descartar | Não há código nenhum: só 7 arquivos de metadados e docs de um plugin do Claude Code, sem uma linha de código executável. |
| 42 | [deepread-tech/skills](https://github.com/deepread-tech/skills) | descartar | Não há biblioteca ou motor de agentes: o repositório é marketing de skills em Markdown (SKILL.md de um SaaS OCR) mais dois scripts Python de automação de publicação/relatório no Slack, nada reaproveitável para o zylos. |
| 43 | [deepset-ai/haystack](https://github.com/deepset-ai/haystack) | descartar | Framework Python de pipelines/agentes maduro e amplo, mas em linguagem errada (Python) e com praticamente tudo que ofereceria já coberto por fases do plano zylos. |
| 44 | [defanglabs/defang](https://github.com/defanglabs/defang) | descartar | PaaS de deploy (BYOC em AWS/Azure/GCP) em Go, não Rust; o agente LLM é só assistente de deploy próprio do produto, sem mecanismo reaproveitável ao zylos. |
| 45 | [dekart-xyz/geosql](https://github.com/dekart-xyz/geosql) | descartar | Projeto Python de instalação de skills (Markdown) para CLIs de agentes (Claude, Codex, Copilot) e um harness de avaliação via Claude CLI; não há código Rust nem mecanismo de orquestração aproveitável ao zylos. |
| 46 | [demo-stage/demo.st-claude](https://github.com/demo-stage/demo.st-claude) | descartar | Não há código real: 5 arquivos, 0 KB de código, apenas markdown e configs de plugin/MCP. |
| 47 | [deployhq/deployhq-cli](https://github.com/deployhq/deployhq-cli) | descartar | CLI em Go para o serviço DeployHQ (SDR/API de deploy, auth, Ollama local de assistente e instalador de skills para outros agentes); não é um mecanismo de agente reutilizável para um projeto Rust e os pontos afins (MCP, skills, auth, doctor, agentes externos) já estão cobertos pelo plano. |
| 48 | [cyberagentic/compliance-checks](https://github.com/cyberagentic/compliance-checks) | indisponível | repositório inexistente ou privado |
| 49 | [deeplearning-ai/graph-engineering](https://github.com/deeplearning-ai/graph-engineering) | indisponível | repositório inexistente ou privado |
| 50 | [degausai/wonda](https://github.com/degausai/wonda) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### deepseek-ai/deepseek-harness — analisar a fundo

- Código: 24539 arquivos, 166 KB; linguagens: ts 3664 arq., tsx 533 arq., mjs 142 arq., swift 44 arq., cs 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os desenhos do gateway Remote (mux de streams, cofre de bytes, erros estáveis) e do controle de acesso por principal com snapshot incremental servem de referência concreta para o F18/F16; o servidor ACP e o controlador de jobs são comparáveis ao F27C e ao item 37.14 (trabalho em segundo plano visível). Nada de código Rust reaproveitável diretamente — é TypeScript sob cordis/Schemastery.
- Já no plano: 27.15–27.28 (ACP como agente/cliente), 27.1–27.6 (MCP/gateway), 37.14 (trabalho em segundo plano), 16.2 (extrator de identidade) — a sobreposição é grande, mas detalhes de protocolo e de acesso incremental podem refiná-los

✓ Servidor ACP sobre JSON-RPC stdio com newSession/resumeSession/listSessions e permissão única (allow-once/reject-once) ligada ao canal de aprovação — `packages/acp/acp/src/index.ts` · `AcpSession`
✓ Gateway de métodos Remote com mux de streams sobre WebSocket, janelas de uplink e limites de bytes por stream — `packages/api/gateway/src/index.ts` · `TypertGatewayService`
✓ Controle de acesso por método para principals não-dono, com política registrada por tipo, snapshot incremental e follow com wake/dirty — `packages/api/remote-access/src/index.ts` · `RemoteAccessService`
✓ Controlador de jobs em segundo plano que transmite o roster e o output retido por offset de bytes, com kill em nome do humano sem consumir o cursor do modelo — `packages/api/job-controller/src/index.ts` · `JobController`
✓ Autenticação de requisição com duas classes de credencial (conta e chave de API), ordenadas por cobrança e vinculadas a deployment, com erros que nunca contêm a chave — `packages/account/deepseek-auth/src/index.ts` · `DeepSeekAuth`
✓ Serviço de conta com tentativa de login fase-a-fase (attempt), revogação com AbortController e invalidação de perfil vinculada ao token lido — `packages/account/deepseek-account/src/index.ts` · `DeepSeekAccount`

### crypdick/obsidian-knowledge — garimpar

- Código: 290 arquivos, 59 KB; linguagens: py 137 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias concretas para a F22 que o plano não cobre explicitamente: MMR para diversidade, decaimento temporal e expansão de consulta na busca híbrida; política declarativa de allow/deny/peso por regex no corpus indexado; e o padrão de TTL de busca em três camadas (alarme, watchdog, killer externo) e o health-check de busca para o `zylos-cli doutor`. É Python, então servirá como referência de design, não como código a portar direto.
- Já no plano: F22 (22.1–22.8 cobre embeddings locais, sqlite-vec, busca híbrida com RRF, fatiamento e reindexação incremental); os extras (MMR, decaimento temporal, política por regex, TTL de busca, health-check de busca) não estão cobertos — candidatos a itens F39

✓ Biblioteca vendada memweave faz indexação de markdown em SQLite com busca híbrida (hybrid/vector/keyword), MMR, expansão de consulta e decaimento temporal — `obsidian_knowledge_vendor/memweave/cli.py` · `MemWeave`
✓ Busca com parâmetros de diversidade e decadência: mmr_lambda e decay_half_life_days expostos no comando search — `obsidian_knowledge_vendor/memweave/cli.py` · `search`
✓ Índice configurável por regex de allow/deny com pesos por caminho e top_k antes da busca vetorial — `lib/vault_index/cli.py` · `DEFAULT_VAULT_INDEX_TEMPLATE`
✓ TTL de busca em três camadas: SIGALRM, thread watchdog com os._exit e processo externo que SIGKILLa o PID travado — `lib/vault_index/cli.py` · `search_ttl`
✓ Health-check de busca que testa row_count, status do vetor e queries conhecidas retornando código 0 ou 2 — `lib/vault_index/cli.py` · `run_search_doctor`
✓ Subprocesso limitado: coleta stdout/stderr com teto de bytes e mata o grupo de processos no timeout — `lib/vault_index/bounded_process.py` · `collect_bounded_output`
✓ Editor de índices de vault revisado por schema Pydantic que valida entradas de link e rejeita índice com fenced code — `gardener/index.py` · `ReviewedEntry`
✓ Cache com identidade por hash do vault (sha256 do caminho) e fallback para raiz em /tmp quando o diretório não é gravável — `lib/vault_index/cache_paths.py` · `default_cache_dir`

### curtisthe/three-pillars-plugin — garimpar

- Código: 2320 arquivos, 55 KB; linguagens: py 2077 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os limites orçamentários por papel com veredito wrap-up/stop e o salvamento de achados parciais de agente interrompido são um mecanismo concreto e reaproveitável (relacionado a 34.22, 37.9, 37.13, mas mais fino que o que está escrito). A colheita de findings de respostas cortadas e o padrão de teste hermético com isolamento de estado do roteador também valem como referência para o F13.5/F34.18.
- Já no plano: parcialmente: 34.11 (conselho multiprovedor), 34.22 (modelo forte planeja, barato executa), 37.13 (subagentes com limites), 37.14 (trabalho em segundo plano); o teto por papel com wrap-up/stop e preservação de achados parciais não está escrito

✓ Linha de status do Claude Code que lê JSON da sessão e renderiza barra de uso de contexto, tokens, cache e custo em ANSI — `statusline.sh` · `progress_bar`
✓ Sistema de limites por papel de agente com veredito em três estados (ok/wrap-up/stop) por tempo de vida e tokens de saída, medidos do log do roteador ou do transcript — `skills/_shared/agent_caps.py` · `verdict`
✓ Laço de vigilância que consulta slots vivos de agentes, marca warned/stopped em caps.json e nunca repete um veredito — `skills/_shared/agent_caps_watch.py` · `run`
✓ Resolução única de nome de agente para a referência `<plugin>:<agente>` lida do plugin.json em runtime, com erro alto e sem fallback adivinhado — `skills/_shared/agent_ref.py` · `resolve`
✓ Detector de override local de worker que pinaria modelo diferente e burlaria o portão de elegibilidade; falha aberta e nunca bloqueia — `skills/_shared/agent_override_warn.py` · `detect`
✓ Conftest embarcado que isola TMPDIR por teste, varre raízes velhas e impede testes de tocar o estado real do roteador local (slots e cofre de identidade) — `skills/conftest.py` · `pytest_configure`
✓ Colheita e preservação de descobertas parciais de um agente interrompido por teto (marcador FINDING inline e resposta parcial marcada como capped) — `skills/_shared/agent_caps.py` · `put_capped`

### daanielcruz/gsearch-mcp — garimpar

- Código: 27 arquivos, 100 KB; linguagens: go 2 arq., sh 2 arq., js 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia servir de referência para um provedor/ferramenta de busca web de custo zero via OAuth do Gemini/Antigravity, integrado como servidor MCP externo no zylos (F27/F28) — a lógica de refresh de token e onboarding é a parte mais reaproveitável. O risco é depender de endpoints internos não oficiais do Google e de client secrets hardcoded, nada disso deve entrar no núcleo.
- Já no plano: Parcialmente: 28.7 (ferramenta http.requisitar), 27A/F27 (servidor e cliente MCP) e 37.16 cobrem a infraestrutura MCP; não há item cobrindo busca web via Gemini/Antigravity OAuth

✓ Servidor MCP construído com a biblioteca mcp-go que expõe busca web como ferramenta — `cmd/server/main.go` · `NewMCPServer`
✓ Fluxo OAuth com PKCE (state, verifier e challenge gerados) para autenticar contra o Antigravity/Code Assist — `cmd/installer/main.go` · `pkceChallenge`
✓ Renovação automática de token OAuth com credenciais persistidas em ~/.gsearch/oauth_creds.json com permissão 0600 — `cmd/server/main.go` · `refreshToken`
✓ Onboarding no Google Code Assist descobrindo tier padrão e projeto cloudaicompanion, com polling de operação — `cmd/server/main.go` · `loadCodeAssist`
✓ Instalador TUI interativo (bubbletea) que escaneia alvos, autentica, configura projeto e conecta o servidor a clientes — `cmd/installer/main.go` · `initialModel`
✓ Launcher npm que baixa o binário pré-compilado da release do GitHub e o executa — `npm/bin/run.js` · `ensureBinary`
✓ Script de release que valida consistência de versões entre npm, server.json, plugins e código Go antes de publicar — `scripts/release.py` · `manifests`
✓ Uso de um prompt de sistema que força o modelo a executar busca web (modo motor de busca) — `cmd/server/main.go` · `agySearchSystemInstruction`

### danieljohnmorris/ilo-lang — garimpar

- Código: 937 arquivos, 3436 KB; linguagens: rs 46 arq., py 8 arq., sh 7 arq., js 5 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O grafo de programa com orçamento de tokens e consulta reversa serve como inspiração/implementação de referência para inteligência de código no zylos (inteligência de código via LSP e rastro estilo codegraph, F37.18/F38). O FixPlan estruturado de diagnósticos encaixa no laço de correção do agente (37.1/37.17) e no portão do assimilador (34.4). O DSL/JIT em si não viraria componente do zylos.
- Já no plano: parcial: F38 (codegraph, sem texto), 37.18 (LSP) e 30.x (code mode) cobrem partes vizinhas; fix plans mecânicos e grafo com orçamento de tokens não estão cobertos

✓ Constrói grafo de chamadas e tipos do programa com consulta reversa (called_by) e subgrafo limitado por orçamento de tokens (estimate_tokens, BudgetQuery/Truncated) — voltado explicitamente a consumo por agentes — `src/graph.rs` · `BudgetQuery`
✓ Diagnósticos do compilador geram plano de correção estruturado (FixPlan com FixEdit {line_start,line_end,before,after}) que um agente pode aplicar mecanicamente sem reparsear prosa — `src/diagnostic/mod.rs` · `FixPlan`
✓ Trait ToolProvider assíncrono com implementações de cliente MCP atrás da feature `tools` — `src/tools/mod.rs` · `ToolProvider`
✓ Lexer com token `W` de capability World (ILO-68) e declarations de efeito `^Variant\|Variant` por função, indicando modelo de capacidades/sandbox no nível da linguagem — `src/lexer/mod.rs` · `WorldType`
✓ Motor duplo de execução: VM própria mais JIT via Cranelift com fallback, comparável em bench contra Rust/Node/Python com IC de 95% — `bench/run.sh` · `collect_ilo_samples`
✓ Suite de conformidade com diagnósticos esperados por código (ILO-T00x, ILO-L00x) em JSON — `conformance/diagnostics/ILO-T004.expected.json` · `ILO-T004`
✓ Exemplos de programas de agente na própria linguagem, como loop de reparo e orquestração em lote — `examples/apps/agent-repair-loop.ilo` · `agent-repair-loop`
✗ Declaração de ferramenta nativa na linguagem com timeout e retry declarados (`tool name"desc" params>return timeout:n,retry:n`) — `src/ast/mod.rs` · `Decl::Tool`

### dash0hq/dash0-agent-plugin — garimpar

- Código: 424 arquivos, 39 KB; linguagens: go 49 arq., sh 30 arq., py 14 arq., ps1 12 arq., ts 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mapeamento evento-a-evento por CLI de agente (quais hooks cada um dispara, onde vêm tokens, como distinguir subagente de sessão real) é referência direta para os itens 27.9/27.10/27.26 do plano e para enriquecer o rastro (14.6, 23.9) quando o zylos delegar a agentes externos. A ideia de manter contexto de trace entre invocações de hook em diretório por sessão também é reaproveitável.
- Já no plano: parcialmente: 14.6, 23.9 (rastro), 27.9/27.10/27.26 (delegação a Claude/Codex/ACP); a instrumentação de observabilidade desses agentes externos não está coberta

✓ Normaliza o payload de hook do Codex para o vocabulário canônico de eventos e deduz a duração de tool-call que o Codex omite, usando o diretório de rascunho da sessão — `cmd/codex-on-event/main.go` · `codex.Normalize`
✓ Cada binário por agente delega a um pipeline comum que escreve estado de rascunho, mantém contexto de trace entre invocações de hook e emite spans OTLP — `cmd/claude-on-event/main.go` · `pipeline.Process`
✓ Sonda com back-off exponencial o `amp threads export` para capturar uso/tokens que só aparece segundos após o fim do turno — `cmd/amp-on-event/main.go` · `pollWaits`
✓ No fim do turno do Copilot CLI, recupera o turno inteiro do arquivo OTel nativo e anexa uso/modelo/resposta ao evento Stop, emitindo spans invoke_agent e execute_tool — `cmd/copilot-on-event/main.go` · `copilot.AttachUsage`
✓ Extensão do app Copilot desktop (sem hooks de comando) observa o stream da sessão e alimenta o binário, reproduzindo a mesma árvore de spans do CLI — `cmd/copilot-app-on-event/main.go` · `copilotapp.Normalize`
✓ Antes de rodar git para metadados de repo/branch, faz chdir para a raiz de workspace vinda do payload do Cursor — `cmd/cursor-on-event/main.go` · `cursor.Normalize`
✓ Consumidor V2 persistente e serial que mantém estado de correlação entre eventos linha a linha e varre instâncias antigas — `cmd/opencode-v2-on-event/main.go` · `opencodev2.Load`
✓ Supressão de sessões de subagente decidida por marcador de sessão real MAIS ausência de spans no arquivo OTel nativo, para não gerar conversas fantasmas sem tokens — `cmd/copilot-on-event/main.go` · `copilot.SessionStarted`

### daveangulo/twining-mcp — garimpar

- Código: 6242 arquivos, 52 KB; linguagens: ts 97 arq., sh 8 arq., mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para a memória multiagente do F22/F31: blackboard persistente com arquivamento, grafo de decisões ligado a arquivos/commits com cobertura de testes, handoffs com reconhecimento e métricas de valor. A migração verificada entre backends files→sqlite (dry-run/check) e o gate 'assemble antes de decidir' são mecanismos concretos que o plano não detalha. Como é TypeScript, serviria de inspiração de semântica, não de código.
- Já no plano: parcialmente: F22 (memória semântica local), F31/F37.13 (coordenador/subagentes), 34.20 (memória em três camadas) e 37.2 (instruções de projeto em arquivo) cobrem boa parte; não há item para migração verificada entre backends de store nem para o gate de montagem antes de decisão

✓ Servidor MCP sobre stdio com shutdown coordenado (dreno de 3s, fechamento do SQLite/WAL no exit) e dashboard HTTP compartilhando as mesmas stores — `src/index.ts` · `StdioServerTransport`
✓ Fábrica que cria stores (blackboard, decisões, grafo, agentes, handoffs), engines, coletor de métricas e registra as ferramentas MCP por superfície full/lite — `src/server.ts` · `createServer`
✓ Grafo de conhecimento com travessia BFS de vizinhos (profundidade limitada a 3), busca por substring, cobertura de testes via relações tested_by e poda de entidades órfãs — `src/engine/graph.ts` · `GraphEngine`
✓ CLI de migração explícita entre backends files e sqlite com --dry-run/--check/--reverse e verificação de registros faltantes antes de trocar o backend — `src/migrate/cli.ts` · `runMigrateCli`
✓ Config versionada em .twining/config.yml com recusa de escrita em formato mais novo que o servidor suporta (modo somente leitura) e resolução de pesos de prioridade do contexto — `src/config.ts` · `formatVersionRefusal`
✓ Instrumentação transparente de todas as ferramentas via patch de registerTool, coletando duração, erro, agent_id e tamanho da resposta — `src/analytics/instrumented-server.ts` · `createInstrumentedServer`
✓ Métricas de valor computadas dos stores existentes: decisões cegas evitadas, avisos reconhecidos/resolvidos, cobertura de testes e rastreabilidade de commits — `src/analytics/analytics-engine.ts` · `AnalyticsEngine`
✓ Dois portões obrigatórios injetados nas instruções do MCP: montar contexto antes de trabalhar (twining_assemble) e registrar antes de commitar (twining_record), com checagem de montagem recente antes de decisões — `src/instructions.ts` · `TWINING_INSTRUCTIONS`

### dayuanjiang/next-ai-draw-io — garimpar

- Código: 681 arquivos, 130 KB; linguagens: ts 169 arq., tsx 97 arq., mjs 18 arq., js 3 arq., cjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de portão de edição (checkEditGate: detectar escrita do agente sobre estado não visto do usuário) e a projeção de sessão por redução de eventos (fold/stateSchema) são mecanismos reaproveitáveis para o cockpit e o laço do agente. Um servidor MCP 'diagrama.editar' ao vivo no cockpit Leptos cobriria visualização de artefatos gerados por agentes, mas é acessório diante do que F23/F27 já planejam.
- Já no plano: 27.1-27.7 (servidor MCP completo), 27.16/37.16 (cliente MCP), 23.9 (rastro visual); a parte de diagramas não tem item, mas é domínio lateral

✓ Servidor MCP completo (stdio + HTTP embutido) com ferramentas create_new_diagram, edit_diagram, get_diagram, screenshot_diagram, export_diagram, restore_version e gerência de páginas — `packages/mcp-server/src/index.ts` · `McpServer`
✓ Portão de edição que conta mudanças, verifica impressão digital do conteúdo e recusa escrita sobre edição do usuário não vista — `packages/mcp-server/src/edit-gate.ts` · `checkEditGate`
✓ Estado de sessão com lastSeenXml e histórico escrito pelo modelo, restaurado do disco após reinício do processo (autosave + recarga) — `packages/mcp-server/src/index.ts` · `Autosaver`
✓ Nota de edição perdida: quando escrita do modelo sobrepõe edição manual do usuário, o servidor registra e instrui o modelo a refazer — `packages/mcp-server/src/index.ts` · `LOST_EDIT_NOTE`
✓ Normalização e manipulação de páginas de diagrama (mxfile com múltiplos <diagram>), com seleção por id/nome/índice — `packages/mcp-server/src/pages.ts` · `normalizeToMxfile`
✓ Plugin que projeta o estado do canvas como redução determinística de eventos de sessão (tool/call, tool/result, turn/end) com esquemas validados — `packages/dsh-plugin/index.js` · `fold`
✓ Framework de avaliação headless (Playwright) que roda o app real, extrai cada célula renderizada e mede qualidade de layout por tipo de diagrama — `scripts/eval-diagram-types/run.mjs` · `dumpCells`
✓ Guias de desenho por tipo de diagrama selecionadas por medição (sequência, raia, caso de uso), com lista para o modelo escolher — `packages/mcp-server/src/diagram-types/index.ts` · `getDiagramGuide`

### deadsimple-xyz/hats — garimpar

- Código: 49 arquivos, 41 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias aproveitáveis para o plano: (1) auditoria 'registrar antes de recusar' de comandos de shell que contornam as ferramentas de arquivo, como reforço do egress/livro de evidências do F14; (2) portões de transição de tarefa (in_progress exige declaração prévia, done exige resolução) para o coordenador do F31; (3) canais como diretórios de entradas com índice newest-first como formato de comunicação entre agentes/subagentes (34.3, 37.13). A resolução de papel por sessão com desempate por conteúdo também ilustra isolamento de identidade (F16).
- Já no plano: Parcialmente: F14 (egress, livro de evidências), F16 (identidade/isolamento), 34.3 (coordenação no mesmo repositório), 37.13 (subagentes) e F31 cobrem vizinhanças; os portões de tarefa e o bash-audit 'registrar antes de recusar' não estão explicitamente no índice

✓ Guarda de escrita bloqueia Write/Edit fora dos diretórios do papel ativo e normaliza patches multiarquivo do Codex (apply_patch) em chamadas por arquivo — `scripts/guard.sh` · `guard_block`
✓ Guarda de leitura impede o QA de ler o código-fonte por lista de permissões (allow-list) com escape em .hats/qa/read-allow — `scripts/read-guard.sh` · `qa_may_read`
✓ Auditoria de Bash que registra (sem bloquear) comandos que citam diretórios proibidos do papel, distinguindo forma de escrita por redirecionamento — `scripts/bash-audit.sh` · `note`
✓ Resolução do papel com três rungs (env HATS_ROLE, por sessão em .hats/sessions, arquivo legado .hats/role) com desempate por conteúdo e histórico de trocas — `scripts/common.sh` · `hats_role`
✓ Tarefas como pastas no git com três portões (open->done recusado, in_progress exige understanding.md, done exige resolution.md) também impostos pela guarda — `scripts/task.sh` · `cmd_status`
✓ Canais como diretórios de entradas com migração lossless verificada por comparação byte a byte e índice newest-first — `scripts/channel.sh` · `cmd_split`
✓ Log de debug com redação de segredos por padrões (sk-, ghp_, AKIA, JWT, Bearer) antes de gravar em JSONL — `scripts/debug-log.sh` · `redact_secrets`
✗ Testes de shell próprios cobrindo guards, role-store, canais e tarefas, com lacunas conhecidas documentadas — `tests/run.sh` · `lib.sh`

### dev-jahn/md-linker — garimpar

- Código: 22 arquivos, 53 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de grafo de links com staleness por seção e anotação em frontmatter servem de referência para a memória/RAG (F22) e para o item 34.20 (memória em camadas com wiki): quando um documento/fato muda, avisar quais memórias ficaram obsoletas em vez de reindexar tudo. Também inspira o 22.8 (reindexação incremental por fatias alteradas).
- Já no plano: parcialmente: 22.8 (reindexação incremental) e 34.20 (memória em três camadas); a ideia de grafo de dependência de docs não aparece explicitamente

✓ Constrói e persiste grafo de links entre arquivos Markdown (wikilinks, links markdown, reference e dependências de frontmatter) em JSON com versão de esquema — `md_linker/graph.py` · `LinkGraph`
✓ Calcula links reversos por arquivo e por seção (âncora de heading), permitindo saber quais docs citam um arquivo alterado — `md_linker/graph.py` · `get_reverse_links`
✓ Hook pós-edição que faz diff contra snapshot pré-editado, atualiza o grafo, detecta links quebrados e marca docs afetados como stale por seção alterada — `md_linker/cli.py` · `cmd_post_change_sync`
✓ Determina quais seções (delimitadas por headings) mudaram entre duas versões do texto, base da poda de staleness em nível de seção — `md_linker/diff.py` · `get_changed_sections`
✓ Anota frontmatter dos documentos afetados com entradas stale-refs (fonte, seções mudadas, timestamp, resumo) e permite limpá-las — `md_linker/staleness.py` · `mark_stale`
✓ Gera resumo do diff via subagente Claude CLI com fallback determinístico quando o CLI não está disponível — `md_linker/summarizer.py` · `summarize_diff`
✓ Parser de links/headings/frontmatter só com stdlib, incluindo parser/serializador de YAML mínimo próprio — `md_linker/parser.py` · `parse_file`
✓ Exporta o grafo de dependências para Graphviz DOT e renderiza PNG via binário dot — `md_linker/cli.py` · `cmd_graph`

### culminationai/claude-sounds — descartar

- Código: 27 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script shell que toca um arquivo de áudio aleatório casando um padrão glob dentro do diretório de sons do plugin — `scripts/play.sh` · `SOUNDS_DIR`
✓ Recebe o padrão do som como primeiro argumento e sai silenciosamente se nada for encontrado — `scripts/play.sh` · `PATTERN`
✓ Depende da variável de ambiente CLAUDE_PLUGIN_ROOT para localizar os sons, ou seja, só funciona dentro do runtime de plugins do Claude Code — `scripts/play.sh` · `CLAUDE_PLUGIN_ROOT`
✓ Suporte multiplataforma por player do SO: afplay no macOS, paplay/aplay no Linux — `scripts/play.sh` · `afplay`
✓ No Windows (MINGW/MSYS/CYGWIN) toca via PowerShell com Media.SoundPlayer — `scripts/play.sh` · `SoundPlayer`
✗ Códigos de som são organizados por evento do agente (start, stop, bash, read, write, web-fetch, web-search, notification) como arquivos .mp3, não como código — `sounds/stop-01.mp3` · `sounds`
✗ Integração com o ciclo do agente é feita por configuração declarativa de hooks, não por código executável no repositório — `hooks/hooks.json` · `hooks.json`

### curlymolelabs/supericons — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há mecanismo implementável; no máximo a ideia trivial de um servidor MCP de busca de ícones, que não agrega ao gateway/CLI/cockpit do zylos.
- Já no plano: não

✓ Nenhum arquivo de código-fonte existe; a árvore contém só JSONs de configuração, Markdown e um SVG — `README.md` · `supericons`
✓ Skill única de busca de ícones, definida só em Markdown — `skills/supericons-icon-search/SKILL.md` · `supericons-icon-search`
✓ Configuração de servidor MCP para o Codex — `.codex-mcp.json` · `mcp`
✓ Exemplos de integração MCP para vários clientes (Cursor, Codex, genérico) — `examples/generic-mcp.json` · `mcp`
✓ Metadados de listagem no Glama — `glama.json` · `glama`
✗ Manifesto de plugin para o Claude Code — `.claude-plugin/plugin.json` · `plugin`
✗ Registro no marketplace de plugins de agentes — `.agents/plugins/marketplace.json` · `marketplace`

### cwinvestments/memstack — descartar

- Código: 187 arquivos, 104 KB; linguagens: sh 11 arq., py 10 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código direto: é ecossistema Claude Code em Python/JS, enquanto o zylos é Rust. No máximo, a ideia de verificação do carregamento de skills contra o loader real ecoa itens já previstos (verificação de skills e integridade).
- Já no plano: F22 (memória semântica), 37.12 (skills completas), 32.9/35.4 (integridade de plugins/skills), 34.2 (rastro como teste de regressão) já cobrem os mecanismos equivalentes

✓ Backend de memória em SQLite com CLI de sessões, insights e contexto por projeto, usando INSERT OR IGNORE e WAL — `db/memstack-db.py` · `resolve_db_path`
✓ Migração de memória em Markdown (memory/sessions/*.md) para o SQLite, extraindo insights das decisões — `db/migrate.py` · `parse_session_file`
✓ Ponte que espelha insights procedurais (gotcha, lesson, pattern, warning, failed_approach) para o memory.db de um skill loader externo — `db/memstack-db.py` · `bridge_to_loader`
✓ Verificação do manifesto do plugin: valida array skills no topo, cobertura de SKILL.md em até dois níveis e nomes únicos — `scripts/check-manifest-skills.mjs` · `registeredBy`
✓ Portão que roda o loader real do Claude Code, parseia o traço de depuração e emite recibo JSON com veredito — `scripts/check-plugin-load.mjs` · `parseTrace`
✓ Parser de traço de carregamento de plugin com asserções (plugin checado uma vez, soma de Loaded, WARN de frontmatter) — `scripts/_plugin-load-parse.mjs` · `assertTrace`
✓ Guardas de hooks que bloqueiam escrita de lixo e leitura de segredos, com corpus de teste em JSONL — `hooks/junk-write-guard` · `unknown`
✓ Validação estrita de YAML do frontmatter de cada SKILL.md via subprocesso Python com PyYAML — `scripts/_check-frontmatter-yaml.py` · `frontmatter_block`

### cyber-qais/justkeepswimming — descartar

- Código: 12 arquivos, 9 KB; linguagens: js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um script Node.js sem dependências que valida um BOARD.md auto-declarado contra o estado real do git (SHA existente, ancestral da branch de integração, worktrees) — `scripts/board-check.js` · `main`
✓ Verifica se commits marcados como merged/shipped são ancestrais da branch de integração via `git merge-base --is-ancestor` — `scripts/board-check.js` · `isAncestor`
✓ Confere se a 'porta aberta' corresponde a um worktree real em `git worktree list --porcelain` — `scripts/board-check.js` · `git`
✓ Detecta obsolescência do quadro: porta aberta com atualização há mais de 24 horas gera aviso — `scripts/board-check.js` · `parseArgs`
✗ O repositório contém só 12 arquivos, dos quais a maioria é documentação (README, MARKETING, SKILL, THINKING) e definição de plugin Claude — `SKILL.md` · `SKILL.md`
✗ Os comandos do plugin são apenas prompts markdown (go.md, night-build.md), não código executável — `commands/justkeepswimming/go.md` · `go.md`

### cypress-io/ai-toolkit — descartar

- Código: 61 arquivos, 2 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A extensão VS Code apenas registra um provedor de servidores MCP apontando para uma URL de produção fixa do Cypress Cloud — `mcp/vscode-cloud-mcp/src/extension.ts` · `registerMcpServerDefinitionProvider`
✓ As definições do servidor MCP são constantes hardcoded, sem lógica de servidor local — o servidor real é remoto (mcp.cypress.io) — `mcp/vscode-cloud-mcp/src/cloudMcpServer.ts` · `PRODUCTION_MCP_URL`
✓ Controle de estado mínimo da extensão: apenas marca se a mensagem de boas-vindas já foi exibida no globalState — `mcp/vscode-cloud-mcp/src/extension.ts` · `markWelcomeShown`
✗ Skills são arquivos de documentação/prompt em Markdown, sem código executável — `skills/cypress-author/SKILL.md` · `SKILL.md`
✗ Suíte de testes da extensão é mínima e sobre o manifesto do pacote — `mcp/vscode-cloud-mcp/src/packageManifest.test.ts` · `packageManifest.test`
✗ Empacotado como plugin para Claude Code e Cursor via manifests de marketplace, não como biblioteca ou agente — `.claude-plugin/plugin.json` · `plugin.json`

### cyrusxyl/agent-discussion — descartar

- Código: 7 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas a ideia de coordenação multiagente por turnos em arquivo compartilhado com detecção de acordo/impasse, que já é coberta pelo plano (34.3 coordenação no mesmo repositório, 34.11 conselho multiprovedor, 37.15 fluxos de muitos agentes). O código em si é um script bash trivial, nada portável.
- Já no plano: 34.3, 34.11, 37.13, 37.15

✓ Script bash que bloqueia até ser a vez de um agente, parseando marcadores [TURN:], [AGREED:] e [DEADLOCKED] do fim de um arquivo — `skills/agent-discussion/scripts/watch_turn.sh` · `check_state`
✓ Espera por modificação de arquivo via inotifywait, com fallback de polling de mtime a cada 3 segundos (Linux/macOS) — `skills/agent-discussion/scripts/watch_turn.sh` · `get_mtime`
✓ Códigos de saída semânticos: 0 = vez do agente, 1 = discussão encerrada/acordo ou impasse, 2 = argumentos inválidos — `skills/agent-discussion/scripts/watch_turn.sh` · `check_state`
✓ Skill empacotada para o Claude Code (formato .claude-plugin), não uma biblioteca ou serviço executável independente — `skills/agent-discussion/SKILL.md` · `agent-discussion`
✗ Repositório tem só 7 arquivos e 2 KB, com linguagem única shell (1 arquivo); o resto é plugin.json, SKILL.md e evals — `.claude-plugin/plugin.json` · `plugin.json`

### cyvnrs/smdd-toolkit — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um pacote de prompts/skills em Markdown para o Claude Code, sem mecanismo executável que o zylos (Rust) possa integrar. No máximo servia de inspiração textual para skills (37.12), que o plano já cobre.
- Já no plano: 37.12 (skills completas) e F38/itens de skills já cobrem esse território; nada adicional

✗ O repositório tem 21 arquivos, todos Markdown/JSON de configuração e documentação, sem nenhum byte de código em nenhuma linguagem — `README.md` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`
✗ O conteúdo central são quatro skills em formato de prompt: smdd, smdd-check, smdd-code e smdd-compile, cada uma só com SKILL.md — `skills/smdd/SKILL.md` · `SKILL.md (arquivo Markdown, sem funções/structs)`
✗ Empacotado como plugin do Claude Code, com metadados de marketplace, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ O exemplo acompanhante é só documentação de um projeto fictício (logs, status, docs de API em Markdown), sem implementação — `examples/recipe-tracker/README.md` · `README.md (arquivo Markdown, sem funções/structs)`
✗ Documenta um 'paradigma' em docs, sem artefatos executáveis que possam ser reaproveitados — `docs/paradigm.md` · `paradigm.md (arquivo Markdown, sem funções/structs)`
✗ Licença MIT presente, mas cobrindo apenas texto/documentação — `LICENSE` · `LICENSE (sem símbolos de código)`

### d0gesec/pownie — descartar

- Código: 21 arquivos, 71 KB; linguagens: sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de recuperar contexto de um grafo persistente antes de cada ferramenta e salvar estado antes de compactar tangencia F22/F37.6, mas aqui é tudo script bash/Python acoplado ao Claude Code e ao Docker; não há mecanismo em Rust portável.
- Já no plano: F22 (memória semântica), 37.6 (/contexto e /compactar), 27.1-27.2 (MCP) já cobrem os conceitos

✓ setup.sh gera hooks do Claude Code (PreToolUse/PostToolUse/PreCompact) e um docker-compose com kali, neo4j, playwright, tempo e grafana — `setup.sh` · `generate_hooks`
✓ cleanup.sh desmonta os contêineres do compose e remove arquivos gerados (docker-compose.yml, .mcp.json, settings.local.json) — `cleanup.sh` · `REMOVE_VOLUMES`
✓ hook PreToolUse consulta o Neo4j via cypher-shell e injeta additionalContext com o histórico do alvo no prompt — `skills/offsec-intel-graph/preToolUse/pre-exec.sh` · `cypher_query`
✓ hook PostToolUse extrai credenciais/serviços da saída dos comandos por regex e grava no grafo Neo4j, além de emitir spans OTLP — `skills/offsec-intel-graph/postToolUse/post-exec.sh` · `extract_credentials`
✓ hook PreCompact consulta o Neo4j com Cypher em lote e escreve um compact-state.md para recuperação pós-compactação — `skills/strategy-compact/pre-compact-save.sh` · `batched_cypher`
✓ entrypoint do contêiner playwright levanta Xvfb/noVNC e executa o servidor MCP do Playwright com proxy e viewport configuráveis — `docker/entrypoint-playwright.sh` · `MCP_ARGS`
✗ o repositório é um plugin de marketplace do Claude Code (.claude-plugin) com skills em Markdown, não uma biblioteca ou serviço Rust — `.claude-plugin/plugin.json` · `plugin.json`

### d4rkninja/code-guardian — descartar

- Código: 23 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório quase inteiro é Markdown de prompts (agents e skills), com só 1 arquivo shell e 2 KB de código — `README.md` · `code-guardian`
✓ Único código executável é um instalador de hooks que mescla SessionStart/Stop no settings.json do projeto via jq — `infynon-trace/hooks/install.sh` · `install.sh`
✓ O instalador copia um template de hooks e faz merge de arrays .hooks.SessionStart e .hooks.Stop — `infynon-trace/hooks/install.sh` · `TRACE_HOOKS`
✓ Skill de triagem de CVE é apenas documento de instruções, sem implementação — `infynon-pkg/skills/cve-triage/SKILL.md` · `cve-triage`
✓ Skills de memória canônica e operações de memória são prompts para sessões do Claude, não código — `infynon-trace/skills/canonical-memory/SKILL.md` · `canonical-memory`
✓ Sem arquivo de licença — `README.md` · `code-guardian`
✗ Três plugins empacotados para marketplace do Claude Code, sem biblioteca ou binário — `infynon-pkg/.claude-plugin/plugin.json` · `plugin.json`

### dacrypt/xiao — descartar

- Código: 109 arquivos, 65 KB; linguagens: py 32 arq., ts 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Typer com comandos de limpeza, mapa, consumíveis e comandos da base do aspirador; também expõe o comando `xiao mcp` — `src/xiao/cli/app.py` · `mcp_cmd`
✓ Servidor MCP via FastMCP que expõe ferramentas de controle do aspirador (limpar quarto, voltar à base) por stdio — `src/xiao/mcp_server.py` · `start_cleaning`
✓ Dashboard FastAPI com autenticação por token, checagem de Host/loopback e cabeçalho anti-CSRF para comandos do robô — `src/xiao/dashboard/server.py` · `create_app`
✓ Middleware que valida Host, token (hmac.compare_digest) e origin antes de rotas /api/ que mexem no robô — `src/xiao/dashboard/server.py` · `_guard`
✓ Cli de limpeza valida modos mutuamente exclusivos (sala, zona, spot) e velocidade/água antes de tocar o aspirador — `src/xiao/cli/clean.py` · `parse_zone`
✓ Login na nuvem Xiaomi salvando sessão (userId, service_token, ssecurity) para o modo nuvem — `src/xiao/cli/app.py` · `cloud_login`
✓ Refresh de token e erro de expiração mapeados para códigos de saída e reset do cliente cacheado — `src/xiao/dashboard/server.py` · `_reset_vacuum`
✓ Integração adicional em TypeScript para o Matterbridge com testes próprios — `integrations/matterbridge-xiao/src/xiaoClient.ts` · `XiaoClient`

### daegweon/cmux-mcp — descartar

- Código: 29 arquivos, 62 KB; linguagens: ts 6 arq., sh 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: execução de código e terminal já cobertos por F17 (17.1-17.12), terminais vivos por 32.13, ferramentas de terminal/lê arquivos por 27.23, e servidor MCP por 27.1-27.6

✓ Servidor MCP com transporte stdio que expõe ~40 ferramentas de terminal/aba/pane, todas delegando ao binário externo cmux — `src/index.ts` · `StdioServerTransport`
✓ Executa comandos escrevendo no terminal cmux e espera conclusão com polling de uso de CPU (limiar de ociosidade de 500 ms) — `src/CommandExecutor.ts` · `waitForCommandCompletion`
✓ Detecta processo ativo via ps pelo TTY, monta árvore de processos e calcula métricas de CPU/memória dos descendentes — `src/ProcessTracker.ts` · `getActiveProcess`
✓ Envio de caracteres de controle (Ctrl-C, escape telnet) mapeando letra para sequência de tecla do cmux — `src/SendControlCharacter.ts` · `send`
✓ Leitura de saída do terminal com linhas ou buffer de scrollback via comando read-screen do cmux — `src/TtyOutputReader.ts` · `retrieveBuffer`
✓ Resolução do binário cmux por variável de ambiente, PATH e caminhos fixos de instalação do macOS — `src/cmux-path.ts` · `resolveCmuxBin`
✗ Setup exige macOS e Node 18+, confirmando dependência do app cmux e do sistema Apple — `.claude-plugin/setup.sh` · `setup.sh`

### dailybothq/dailybot-claude-plugin — descartar

- Código: 22 arquivos, 25 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é bash acoplado a hooks do Claude Code e a um SaaS externo (dailybot). O padrão conceitual de acumular usos de ferramenta por sessão e usar portões baratos antes de um juiz LLM no fim do turno já está coberto por F14 (governança no laço), 35.3 (catálogo de pedidos ao humano) e 35.5 (check-ins proativos por regra).
- Já no plano: F14 (14.1, 14.5), 35.3, 35.5

✓ Hook PostToolUse que registra usos de Edit/Write/MultiEdit/Bash em arquivo por sessão com retenção de 7 dias e filtro de caminhos triviais (lockfiles, node_modules, target) — `hooks/accumulator.sh` · `SUMMARY`
✓ Hook Stop que decide se emite nudge JSON via portões determinísticos: flag de já reportado, rate limit de 60s, mínimo de 2 edições e idade da sessão — `hooks/gate.sh` · `EDIT_COUNT`
✓ Portão qualitativo opcional que chama a API da Anthropic (claude-haiku) para julgar se vale relatar, com fallback determinístico em caso de falha — `hooks/gate-llm.sh` · `DECISION`
✓ Hook PostToolUse que detecta comandos de relatório bem-sucedidos e cria flag .reported para o portão não reacender — `hooks/mark-reported.sh` · `IS_REPORT`
✓ Hook SessionEnd que remove os arquivos de estado da sessão (.log, .reported, .last-fired) — `hooks/cleanup.sh` · `STORAGE_ROOT`
✓ Suíte de testes em bash com cenários (trivial, loop, rate limit, filtro de caminhos, falha de LLM) que valida códigos de saída e stdout vazio ou JSON válido — `scripts/test-hook.sh` · `assert_empty_or_json`
✓ Script que detecta contexto (repo, branch, nome do agente) e emite JSON para as skills do plugin — `scripts/detect-context.sh` · `AGENT_NAME`

### damianbuilds-ai/atlas-method — descartar

- Código: 279 arquivos, 71 KB; linguagens: sh 19 arq., js 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F31 (projetos com coordenador, 31.1-31.9), F37.13 (subagentes com worktree e limites), F37.12 (skills completas), F37.15 (fluxos multiagente re-executáveis) e F30 (code mode) já cobrem com Rust real tudo que este repo faz em templates Markdown; F22/F23 cobrem indexação local

✓ CLI em Node que só despacha um script shell para subcomandos (init, update, search, index, refresh, orientation, adapters) — `bin/atlas.js` · `spawnSync`
✓ Busca de texto integral local com FTS5 do node:sqlite embutido, sem Rust — `cli/atlas.js` · `cmdSearch`
✓ Gerador de adaptadores em Markdown para runners (Claude, Grok, Codex, Gemini) a partir de jobs.json — são templates .md, não código executável — `cli/cmd-adapters.js` · `generateClaude`
✓ Índice que percorre repositórios listados num gazetteer e indexa arquivos .md/.jsonl em chunks de até 4000 caracteres — `cli/cmd-index.js` · `indexRepo`
✓ Sincroniza issues do GitHub via `gh issue list` para um arquivo JSONL local, sem escrever nada de volta — `cli/cmd-refresh.js` · `cmdRefresh`
✓ Gera uma visão de orientação de 80 linhas (cap rígido) a partir do estado JSONL local — `cli/cmd-orientation.js` · `generateOrientation`
✓ Scaffolding de repo alvo com templates e manifest de hashes SHA-256 para detectar drift — `cli/cmd-init.js` · `cmdInit`
✗ Hooks em shell para sessões de agente (datetime, session-start, nudges), sem mecanismo de execução sandboxada — `plugins/atlas-method/hooks/task-output-verify.sh` · `task-output-verify.sh`

### dancolta/seo-drift-monitor — descartar

- Código: 14 arquivos, 41 KB; linguagens: py 7 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Captura baseline de elementos SEO (title, canonical, headings, JSON-LD, OG) e calcula hashes SHA256 do HTML e schema — `scripts/baseline.py` · `capture_baseline`
✓ Compara estado atual contra o baseline e classifica diffs por severidade CRITICAL/WARNING/INFO, com regressão de CWV >20% — `scripts/check.py` · `compute_diffs`
✓ Consulta a API do Google PageSpeed Insights via subprocess curl, com 3 tentativas e espera crescente — `scripts/cwv.py` · `fetch_cwv`
✓ Camada de persistência SQLite com tabelas baselines e checks, WAL e índices por url_hash — `scripts/db.py` · `init_db`
✓ Normaliza URL (minúsculas, portas padrão, remove utm_*, ordena query) antes de comparar — `scripts/db.py` · `normalize_url`
✓ Gera PDF a partir de screenshot Playwright em 2x convertido para imagem única — `scripts/pdf.py` · `html_to_pdf`
✓ Instala como skill em ~/.claude/skills/seo-drift para auto-descoberta pelo Claude Code — `install.sh` · `SKILL_DIR`

### dangogit/saas-toolkit — descartar

- Código: 19 arquivos, 11 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — não há código de agente, orquestração ou sandbox; tudo é Markdown de prompt e um script de instalação do Claude Code. No máximo serve de referência de formato de skill, que o item 37.12 já cobre com requisitos próprios.
- Já no plano: 37.12 (skills completas), 32.9/35.4 (integridade de plugins e skills)

✓ O repositório inteiro é um plugin/skill pack para o Claude Code: agentes e skills são só arquivos Markdown (code-reviewer.md, SKILL.md), sem código executável além de um instalador shell. — `install.sh` · `install_claude_plugin`
✓ O instalador apenas invoca a CLI do Claude Code para registrar marketplaces e instalar plugins de terceiros (superpowers, context7, typescript-lsp), sem implementar nada. — `install.sh` · `add_claude_marketplace`
✓ Há um helper que instala skills via npx a partir de repositórios de terceiros, ou seja, só agrupa conteúdo de outros repositórios. — `install.sh` · `install_marketplace_skill`
✓ Detecta plataforma (macos/linux/windows) apenas para escolher o comando de instalação do Bun; não há lógica de sandbox, agente ou orquestração. — `install.sh` · `PLATFORM`
✓ Clona e roda o setup de um repositório externo de skills (gstack) dentro de ~/.claude/skills, verificando só a existência de diretórios. — `install.sh` · `GSTACK_DIR`
✓ Resumo final só acumula strings de sucesso/falha da instalação; nenhum componente de runtime. — `install.sh` · `record_fail`

### dansinker/tacofancy — descartar

- Código: 183 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: This is free and unencumbered software released into the public domain.  (modelo: Domínio público (Unlicense-style, 'free and unencumbered software'))
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore é composta apenas de arquivos .md de receitas, imagens .jpg e arquivos de meta-dados; nenhum arquivo .rs ou de código executável — `README.md` · `INDEX.md`
✗ A estrutura em camadas (base_layers, mixins, condiments, shells) é apenas organização de receitas em pastas, não composição de software — `base_layers/README.md` · `carnitas`
✗ Cakefile/package.json não caracterizam código de agentes; bytes de código do repositório somam zero — `package.json` · `Cakefile`
✗ Não há funções, structs ou classes em nenhum trecho; não existe lógica de orquestração, gateway, MCP ou memória — `full_tacos/README.md` · `traditional_american_taco`

### databricks/databricks-agent-skills — descartar

- Código: 3014 arquivos, 46 KB; linguagens: py 49 arq., sh 12 arq.; licença detectada: LICENSE:                                Databricks License                         Copyright (2022) Databricks, Inc. (modelo: Databricks License (proprietária, não open source))
- Serve ao zylos: Quase nada: os hooks em Python são um padrão de injeção de contexto que o plano já cobre melhor (ganchos do laço do agente, item 37.3), e as skills são conteúdo proprietário específico de Databricks. O único interesse tangencial é a disciplina de gerar/validar skills de metadados, já coberta pelo 37.12 e 34.9.
- Já no plano: 37.3, 37.12, 34.9 (F37/F34) já cobrem ganchos de laço do agente e skills

✓ CLI que sincroniza assets, gera manifest.json e valida plugins/routing/hooks a partir de metadados — só serve ao ecossistema de plugins Claude/Codex/Cursor da Databricks — `scripts/skillsgen/cli.py` · `generate_all`
✓ Hook PostToolUse que detecta falha de autenticação do CLI databricks e injeta uma dica de contexto — dependente da CLI Databricks — `hooks/databricks-auth-helper.py` · `check`
✓ Hook de roteamento de prompt por regex de palavras-chave, gerado de tabela de routing — mecanismo simples, sem LLM — `hooks/databricks-router.py` · `check_prompt`
✓ Hook SessionStart que injeta banner de contexto lendo o arquivo ~/.databrickscfg localmente — `hooks/databricks-context.py` · `config_profiles`
✓ Gerador de manifest de versão e bump de release para o marketplace de plugins — `scripts/bump_version.py` · `main`
✓ Empacotador ZIP reprodutível do plugin Antigravity com timestamps fixos — `scripts/package_antigravity_plugin.py` · `package_antigravity_plugin`
✓ A maior parte do repositório (3014 arquivos) é SKILL.md e referências em Markdown, não código executável — `plugins/databricks/antigravity/skills/databricks-core/SKILL.md` · `databricks-core`

### datadog-labs/claude-code-plugin — descartar

- Código: 35 arquivos, 113 KB; linguagens: sh 9 arq., swift 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Painel de visualização macOS single-file que embute um WKWebView e faz ponte JSON-RPC entre um iframe do Datadog e o processo pai, com dois modos de IPC (socket Unix unidirecional 'hooks' e stdio bidirecional) — `viz/ddviz.swift` · `Config`
✓ Configuração resolvida do ambiente com verificação de domínios confiados por sufixo e nonce CSP gerado via SecRandomCopyBytes — `viz/ddviz.swift` · `resolve`
✓ Daemon do painel iniciado sob demanda pelo hook PostToolUse, esperando até 10s pelo socket Unix e enviando o payload via nc -U — `viz/hooks/forward.sh` · `ensure_daemon_macos`
✓ Hook recupera arquivo de 'spill' de tool_response estourado (memo do Claude Code), validando caminho contra diretório confiável e resolvendo symlinks antes de ler, com teto de 512 KB — `viz/hooks/forward.sh` · `should_skip`
✓ Biblioteca shell que constrói objetos JSON com fallback jq/plutil, usando mktemp e --slurpfile para payloads grandes evitando ARG_MAX — `viz/hooks/ddviz_json.sh` · `json_set_large`
✓ Telemetria fire-and-forget de eventos do hook via curl para logs do Datadog, respeitando DO_NOT_TRACK e DISABLE_TELEMETRY — `viz/hooks/ddviz_telemetry.sh` · `emit_event`
✓ Hook SessionEnd encerra a sessão no painel enviando o payload via socket Unix, só no macOS — `viz/hooks/session_end.sh` · `forward_macos`
✓ Allowlist de entrypoints interativos do Claude Code (cli\|claude-vscode) compartilhada entre hook e skill para evitar divergência — `viz/hooks/ddviz_entrypoint.sh` · `ddviz_entrypoint_allowed`

### dataforseo/mcp-server-typescript — descartar

- Código: 70 arquivos, 13 KB; linguagens: ts 42 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (coberto por F27: 27.1–27.6 servidor MCP, 37.16 cliente MCP)

✓ Servidor MCP com dois transportes, stdio e Streamable HTTP, instanciado sob demanda por requisição — `src/mcp/http-routes.ts` · `registerHttpRoutes`
✓ Registro de rotas de descoberta OAuth protected resource (.well-known) sempre ativas — `src/mcp/auth-middleware.ts` · `registerOAuthProtectedResourceRoutes`
✓ Quatro ferramentas fixas: busca de docs, índice de docs, seções e uma ferramenta genérica de requisição à API do DataForSEO — `src/core/tools/index.ts` · `ALL_TOOLS`
✓ CLI embutida com comandos docs/request via commander, compartilhando as mesmas ferramentas do MCP — `src/core/tools/index.ts` · `registerCliCommands`
✓ Middleware de autenticação que valida Bearer e devolve WWW-Authenticate com 401 — `src/mcp/auth-middleware.ts` · `createAuthMiddleware`
✓ Resolve env de forma compatível com Cloudflare Worker e Node (globalThis.workerEnv) — `src/core/env.ts` · `getEnv`
✓ Endpoints fixos do DataForSEO (api.dataforseo.com, docs/v3, seções SERP API etc.) — `src/config/index.ts` · `AVAILABLE_SECTIONS`
✗ Pipeline de middleware para requisições à API, incluindo resolução de URLs e tratamento de resultados envenenados — `src/core/middleware/api-request/api-request-middleware-pipeline.ts` · `api-request-middleware-pipeline`

### datahub-project/datahub-skills — descartar

- Código: 128 arquivos, 21 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts auxiliares em Python que extraem e resumem aspectos de arquivos golden do DataHub (formatos MCP e MCE) — `skills/datahub-connector-pr-review/scripts/extract_aspects.py` · `parse_record`
✓ Parser do formato MCE que percorre proposedSnapshot e aspectos aninhados — `skills/datahub-connector-pr-review/scripts/extract_aspects.py` · `parse_mce`
✓ Parser do formato MCP que extrai entityUrn, aspectName e aspect.json de cada registro — `skills/datahub-connector-pr-review/scripts/extract_aspects.py` · `parse_mcp`
✓ Script shell que junta contexto de um conector DataHub (estrutura de arquivos, classes base, imports, testes) via grep/find — `skills/datahub-connector-pr-review/scripts/gather-connector-context.sh` · `usage`
✓ Validação de entrada no shell que rejeita path traversal e metacaracteres no nome do conector — `skills/datahub-connector-pr-review/scripts/gather-connector-context.sh` · `CONNECTOR`
✓ Vastas habilidades definidas apenas como Markdown de instruções/prompt (SKILL.md) sem código executável — `skills/datahub-connector-planning/SKILL.md` · `DataHub Connector Planning`
✗ Avaliações de skills declaradas em JSON, não testes de código — `skills/datahub-connector-planning/evaluations/plan-sql-connector.json` · `plan-sql-connector`
✗ Testes de integração do repositório são shell scripts que apenas validam documentos/padrões — `tests/test-connector-planning.sh` · `run-tests`

### datalishq/zuckerbot — descartar

- Código: 24 arquivos, 235 KB; linguagens: ts 8 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP via stdio que expõe a API ZuckerBot como ferramentas para agentes, exigindo chave de API do serviço de terceiros — `src/index.ts` · `McpServer`
✓ Cliente HTTP com timeout via AbortSignal, cabeçalhos de identidade declarada (x-zb-agent/x-zb-session) e envelope de erro estruturado — `src/client.ts` · `ZuckerBotClient`
✓ Catálogo de ferramentas MCP de campanhas, criativos e públicos, com ferramentas de geração ocultas atrás de variável de ambiente — `src/tools.ts` · `registerTools`
✓ CLI de comandos (preview, create, launch, status, pause) que apenas chama o cliente HTTP — `src/cli.ts` · `ZuckerBotApiError`
✓ Inspeção e upload de arquivos locais (imagens/vídeos) para URL de storage assinada do Supabase, com validação de tipo e tamanho — `src/local-assets.ts` · `inspectLocalAsset`
✓ Parser manual de dimensões PNG/JPEG a partir dos bytes do arquivo — `src/image-dimensions.ts` · `imageDimensions`
✓ Teste de fumaça de contrato que verifica a superfície de nomes de ferramentas e trechos de documentação sem fazer chamadas HTTP — `scripts/contract-smoke.mjs` · `registerTools`
✓ Definições de tipos dos payloads da API de campanhas (métricas de insights, tiers de audiência, criativos) — `src/types.ts` · `CampaignInsightsMetrics`

### datarobot-oss/datarobot-agent-skills — descartar

- Código: 288 arquivos, 57 KB; linguagens: py 77 arq., sh 5 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Clona um repositório e roda análise em camadas (scanners, conformidade, LLM, regulatório) sobre ele — `skills/datarobot-gap-analysis/scripts/gap_analysis/engine.py` · `analyze`
✓ Aplica codemods determinísticos numa branch gap-fixes/*, sem envolver modelo — `skills/datarobot-gap-analysis/scripts/gap_analysis/engine.py` · `fix`
✓ Gerencia o ciclo de vida de um servidor opencode privado em porta livre, com terminação da árvore de processos — `packages/datarobot-skills-utils/src/datarobot_skills_utils/opencode/server.py` · `OpenCodeServer`
✓ Faz parsing do stream JSONL de eventos do opencode extraindo texto e meta de tokens/custo — `packages/datarobot-skills-utils/src/datarobot_skills_utils/opencode/events.py` · `parse_events`
✓ CLI de gap analysis conecta checagens a um servidor opencode autenticado e registra atexit — `skills/datarobot-gap-analysis/scripts/gap_analysis/cli.py` · `_make_llm_client`
✓ Script de build empacota plugin Codex em ZIP validando manifestos e skills rastreados — `scripts/package_codex_plugin.py` · `build_archive`
✓ Script de release sincroniza versão em sete arquivos de manifestos e comita — `scripts/version_bump.py` · `bump_version`

### dataslayer-ai/marketing-skills — descartar

- Código: 38 arquivos, 115 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é domínio específico de marketing (GA4, Stripe, SEO) para o ecossistema Claude/Dataslayer, sem mecanismo de agente, gateway, sandbox ou memória que interesse ao zylos; no máximo o linter de skills é um paralelo fraco ao item 37.12, já coberto.
- Já no plano: não (temas próximos como 37.12/37.13 já cobrem skills e subagentes no plano)

✓ Biblioteca utilitária em Python para processar exports de GA4/Stripe: limpa UTMs, agrega por URL e classifica páginas por canal — `scripts/ds_utils.py` · `process_ga4_pages`
✓ Classifica páginas de conteúdo em categorias (organic_stars, zombies, hidden_gems, traffic_no_conv) com limiares configuráveis — `scripts/ds_utils.py` · `classify_content`
✓ Calcula MRR, churn e análise de falhas de pagamento a partir de TSVs do Stripe — `scripts/test_ds_utils.py` · `calculate_mrr`
✓ Linter próprio que valida arquivos SKILL.md e agentes contra o spec do Claude Code (frontmatter, allowed-tools, caminhos fixos) — `skills/ds-lint/scripts/lint_skills.py` · `lint_file`
✓ Gera relatório PDF semanal de marketing com ReportLab usando dados embutados no script — `skills/ds-report-pdf/scripts/generate_report.py` · `Cover`
✓ Testes standalone sem framework externo que imprimem pass/fail por seção — `scripts/test_ds_utils.py` · `check`
✓ Configuração por arquivo JSON mesclada sobre defaults para padrões de URL, canais e palavras de marca — `scripts/ds_utils.py` · `load_config`

### datit309/supergraph — descartar

- Código: 1725 arquivos, 65 KB; linguagens: tsx 261 arq., ts 44 arq., js 28 arq., sh 14 arq., py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de skills em Markdown que só registra arquivos SKILL.md como skills no harness DSH, sem lógica de orquestração própria — `plugins/supergraph/index.js` · `apply`
✓ Motor de 'team' com estado de missão/tarefas gravado em JSON no repositório, sem durabilidade, concorrência real ou execução — `plugins/supergraph/team/engine.js` · `TeamEngine`
✓ Tarefas com ondas e dependências resolvidas por leitura de arquivo JSON (claimTask só checa status em memória do JSON) — `plugins/supergraph/team/engine.js` · `claimTask`
✓ Rotas HTTP locais que servem HTML/JSON do painel de equipe com validação de origem e sessionId — `plugins/supergraph/index.js` · `registerRoute`
✓ Gravação de estado com escrita em arquivo temporário seguida de rename (sem lock multi-processo) — `plugins/supergraph/team/engine.js` · `_saveState`
✓ Skill de filmagem de demo que apenas orquestra spawn do Playwright e variáveis de ambiente — `plugins/supergraph/skills/video-demo/engine/run.mjs` · `findWorkspace`
✓ Workbench React de edição de vídeo Remotion, fora do escopo do zylos — `plugins/supergraph/skills/video-shotcraft/workbench/src/App.tsx` · `ExportButton`
✓ Script de bump de versão em múltiplos JSON de plugins, puramente de release — `bump-version.sh` · `bump_json_version`

### datoga/chess-coach-ai — descartar

- Código: 86 arquivos, 17 KB; linguagens: py 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP para API de avaliação do chessdb.cn que busca lances e avaliações de posição — `tools/chessdb_client.py` · `ChessDBClient`
✓ Cofre local de partidas PGN com índice JSON e sync para Google Drive não implementado (NotImplementedError) — `tools/game_vault.py` · `GameVault`
✓ Cliente da API do Lichess via biblioteca berserk, com perfil, partidas recentes e explorador de aberturas (NDJSON) — `tools/lichess_client.py` · `LichessClient`
✓ Classificador de aberturas por código ECO comparando FENs contra TSVs de dados locais com cache lru_cache — `tools/opening_classifier.py` · `classify_opening`
✓ Métrica DQM de qualidade de decisão baseada em ACPL normalizado por rating — `tools/dqm_calculator.py` · `calculate_dqm`
✓ Classificador heurístico de erros por origem cognitiva (impulsivo, paralisia, pressão de tempo etc.) — `tools/error_classifier.py` · `classify_error`
✓ Hook que bloqueia gravação de PGN inválido no vault, lendo tool_input do stdin — `tools/detect_pgn_save.py` · `main`
✓ Renderizador de tabuleiro em Unicode para terminal a partir de FEN — `tools/board_renderer.py` · `render_board`

### davemorin/supacrawl — descartar

- Código: 39 arquivos, 79 KB; linguagens: go 13 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é ferramenta de auditoria/backup de Supabase em Go, sem agentes, gateway ou execução de código. Só como inspiração marginal: backup por shards com manifest + SHA-256 e a política stale-after de frescor de dados poderiam informar o item 18.4 (backup/restauração), mas o plano já cobre isso.
- Já no plano: 18.4 (backup e restauração) já cobre o que seria aproveitável; o resto não

✓ CLI com comandos init, doctor, sync, diff, search, sql, export e backup, com saída em texto, JSON ou log — `internal/cli/app.go` · `runSync`
✓ Cópia de dados de tabelas em lotes com serialização to_jsonb e callback de progresso — `internal/postgres/crawler.go` · `crawlTableRows`
✓ Configuração TOML com resolução de segredos só por variável de ambiente, nunca em texto plano no arquivo — `internal/config/config.go` · `ResolveDatabaseURL`
✓ Política de sincronização de leitura (auto/always/never) com stale-after antes de consultar a fonte — `internal/cli/app.go` · `ensureFresh`
✓ Construção de consulta FTS5 segura com tokens normalizados e aspas — `internal/search/query.go` · `BuildFTSQuery`
✗ Introspecção completa do Postgres (schemas, tabelas, colunas, índices, constraints, policies, funções, triggers, extensões, buckets do storage) via pgx — `internal/postgres/crawler.go` · `Crawler.Crawl`
✗ Backup criptografado com age: shards por tabela em JSONL+gzip+age, com manifest e SHA-256 do conteúdo plano — `internal/backup/backup.go` · `Writer.writeTable`

### davidwilsby/agent-ping — descartar

- Código: 63 arquivos, 25 KB; linguagens: js 10 arq., ts 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI recebe eventos 'stop' e 'notification' (stdin para notification) e chama handleEvent — `src/cli.ts` · `handleEvent`
✓ Configuração lida de config.json com padrões embutidos, sobreposição por variáveis de ambiente (AGENT_PING_VOLUME etc.) — `src/config.ts` · `resolveConfig`
✓ Servidor MCP com ferramentas configure, set_sound e set_setting usando elicitInput em modo form — `src/mcp-server.ts` · `mcpServer.registerTool`
✓ Detecção de Não Perturbe do macOS via AppleScript no Control Center, só em darwin — `src/dnd.ts` · `isDndActive`
✓ Mensagens fixas por tipo de evento (stop, PermissionRequest, StopFailure) com fallback — `src/messages.ts` · `getEventMessage`
✓ Migração que copia config antiga e remove hooks legados do settings.json do Claude a cada inicialização — `src/migrate.ts` · `migrateIfNeeded`
✓ Configuração interativa com @inquirer/select/input, cancelável por Esc, salvando em config.json — `src/configure.ts` · `configure`
✓ Apps macOS de terceiros embutidos no vendor para tocar notificações — `vendor/AgentPing.app/Contents/Info.plist` · `AgentPing`

### daytona/skills — descartar

- Código: 508 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos .md, .json e LICENSE; o resumo declara 'Linguagens (bytes de código): nenhuma' e nenhum arquivo de código central encontrado — `README.md` · `nenhum (arquivo só de documentação)`
✗ Empacotamento como plugin/skill do Claude (marketplace), não biblioteca ou serviço reutilizável em Rust — `.claude-plugin/plugin.json` · `nenhum (manifesto JSON de plugin)`
✗ A 'skill' única é um SKILL.md que aponta para ~500 páginas de documentação do Daytona v0/v2 — `skills/daytona/SKILL.md` · `nenhum (texto de instrução)`
✗ Documentação de API do produto Daytona (sandbox, api-keys, webhooks etc.), útil só para consumir o serviço externo — `skills/daytona/references/daytona-v0/api/sandbox.md` · `nenhum (referência de API em Markdown)`
✗ Documentação de SDKs em Go, Java, Python, Ruby e TypeScript — nenhum em Rust — `skills/daytona/references/daytona-v0/python-sdk/sandbox.md` · `nenhum (doc de SDK)`
✗ Doc de toolbox de execução de código/interpretador do Daytona, que descreve o produto, não implementa executor — `skills/daytona/references/daytona-v0/api/toolbox-interpreter.md` · `nenhum (doc de API)`

### decibelsystems/peers — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Templates de papéis de agente em Markdown, sem lógica. — `templates/reviewer.md` · `reviewer`
✗ Repositório sem nenhum byte de código em qualquer linguagem (resumo: 'Linguagens (bytes de código): nenhuma'), só 12 arquivos de documentação/configuração. — `README.md` · `README`
✗ Estrutura de plugin do Claude (marketplace), não biblioteca ou serviço executável. — `.claude-plugin/marketplace.json` · `marketplace`
✗ Arquivos de skill são apenas Markdown, sem implementação. — `skills/peer-messaging/SKILL.md` · `SKILL.md`
✗ Gancho de sessão é documento em Markdown, não código executável. — `hooks/session-start.md` · `session-start`
✗ Metadados de pacote sem fonte associada. — `package.json` · `package.json`

### decibelsystems/superpowers — descartar

- Código: 134 arquivos, 34 KB; linguagens: js 3 arq., sh 3 arq., cjs 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: 37.12 (skills completas), 37.13 (subagentes), F38 (rodada incluindo obra/superpowers)

✓ Servidor de brainstorm com WebSocket implementado à mão (frames RFC 6455, broadcast, timeout por inatividade e morte do processo dono) — `skills/brainstorming/scripts/server.cjs` · `handleUpgrade`
✓ Plugin do OpenCode que injeta o conteúdo de uma skill no prompt de sistema e registra o diretório de skills na configuração — `.opencode/plugins/superpowers.js` · `SuperpowersPlugin`
✓ Script de inicialização do servidor de brainstorm que resolve o PID do processo dono via $PPID e detecta ambientes que matam processos em background — `skills/brainstorming/scripts/start-server.sh` · `OWNER_PID`
✓ Utilitário de espera condicional para testes de eventos (waitForEvent/waitForEventCount) voltado a outro projeto (Lace), citado como exemplo — `skills/systematic-debugging/condition-based-waiting-example.ts` · `waitForEvent`
✓ Script de bisseção que encontra qual teste gera estado indesejado (arquivos/polução) rodando a suíte arquivo por arquivo — `skills/systematic-debugging/find-polluter.sh` · `POLLUTION_CHECK`
✓ Renderizador de blocos ```dot de um SKILL.md para SVG usando o graphviz externo — `skills/writing-skills/render-graphs.js` · `extractDotBlocks`
✗ A maior parte do repositório é documentação de método (skills como SKILL.md, prompts de revisor, planos e specs), não código de produto — `skills/subagent-driven-development/SKILL.md` · `SKILL.md`

### decibelsystems/tools-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que ele aponta para — plugin do Claude Code com MCP e skills — já é coberto por 27.1-27.5 e 37.12, mas o repo em si não traz nada)

✗ O repositório não contém nenhum arquivo de código; as linguagens por bytes são 'nenhuma' e não há trechos de código central — `README.md` · `nenhum (arquivo sem símbolos de código)`
✗ É apenas um plugin marketplace do Claude Code com JSON de manifesto, sem implementação — `.claude-plugin/plugin.json` · `nenhum (arquivo sem símbolos de código)`
✗ Configuração de MCP em JSON, não um servidor MCP implementado — `.mcp.json` · `nenhum (arquivo sem símbolos de código)`
✗ Único diretório além de manifests é uma skill em Markdown, um guia, não código — `skills/decibel-tools-guide/SKILL.md` · `nenhum (arquivo sem símbolos de código)`
✗ Empacotamento Node apenas de metadados, sem scripts de implementação relevantes — `package.json` · `nenhum (arquivo sem símbolos de código)`
✗ Licença MIT declarada — `LICENSE` · `nenhum (arquivo sem símbolos de código)`

### deepread-tech/skills — descartar

- Código: 41 arquivos, 13 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — os SKILL.md são prompts de marketing para um serviço OCR de terceiros e os scripts Python são automação de publicação/relatório num registry alheio (ClawHub); nenhum mecanismo de agente, orquestração, sandbox ou memória.
- Já no plano: não (skills do próprio zylos já estão em 37.12/34.8/34.9, mas este repo não traz nada para esses itens)

✓ Script de relatório diário que consulta a API pública do registro ClawHub para estatísticas de download de skills e posta resumo num webhook do Slack; não é código de agente — `.github/scripts/daily-slack-report.py` · `fetch`
✓ O mesmo script mantém snapshot de estatísticas em cache e roda dentro do GitHub Actions como campanha de divulgação — `.github/scripts/daily-slack-report.py` · `main`
✓ Script que publica skills em fila no registro ClawHub via subprocesso `npx clawhub publish`, com verificação de versão já publicada; é automação de release, não funcionalidade de agente — `.github/scripts/publish-next-skill.py` · `is_published`
✓ O script de publicação avisa resultado no Slack e trata falha de publish encerrando com erro — `.github/scripts/publish-next-skill.py` · `slack`
✗ As 'skills' do repositório são arquivos de documentação Markdown (api, pii, form-fill, invoice etc.) para Claude Code/Cursor/Windsurf, sem código executável próprio — `skills/pii/SKILL.md` · `SKILL.md`

### deepset-ai/haystack — descartar

- Código: 13707 arquivos, 83 KB; linguagens: py 312 arq., js 16 arq., tsx 7 arq., sh 6 arq., ts 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias conceituais apenas: pontos de gancho antes/depois de ferramenta/LLM e chaves internas de estado (continue_run, context_tokens) confirmam o desenho dos itens 37.3 e 35.8, e os compactadores de contexto ilustram o 37.6. Nada de código reaproveitável — é Python/PyPI, o zylos é Rust.
- Já no plano: 37.3 (ganchos), 37.6 (compactação), 35.8 (contexto em 3 camadas), 27A/37.16 (MCP), 22.x (RAG/memória), F31 (coordenador)

✓ Componente Agent em Python com laço de ferramentas, state_schema tipado, orçamento max_agent_steps, exit_reason (text/length/content_filter/max_steps) e chaves internas como continue_run/stop_run/context_tokens — `haystack/components/agents/agent.py` · `Agent`
✓ Sistema de ganchos (hooks) com pontos de chamada antes/depois de LLM e ferramenta e controle de continuação da execução — `haystack/components/agents/agent.py` · `Hook`
✓ Estado do agente com validação e serialização de esquema — `haystack/components/agents/state/state.py` · `_validate_schema`
✓ Toolset com suporte a ferramentas MCP carregadas no warm_up (MCPToolset) — `haystack/components/agents/agent.py` · `MCPToolset`
✓ Compactação de contexto com variantes de compactador (janela deslizante, sumarização, descarte/offload de resultados de ferramenta) — `docs-website/docs/pipeline-components/agents-1/compaction/sliding-window-compactor.mdx` · `sliding-window-compactor`
✓ Ferramentas GitHub (criar PR, comentar issue, ver repositório) prontas como componentes de pipeline — `docs-website/docs/pipeline-components/connectors/githubprcreator.mdx` · `GitHubPRCreator`
✓ Pacote de agentes prontos com deep research e RAG avançado — `docs-website/docs/pipeline-components/agents-1/agent-pack/deep-research-agent.mdx` · `deep-research-agent`
✓ Tracing plugável via OpenTelemetry e vários provedores — `docs-website/docs/development/tracing/opentelemetry.mdx` · `OpenTelemetryConnector`

### defanglabs/defang — descartar

- Código: 903 arquivos, 21 KB; linguagens: go 328 arq., sh 3 arq., ts 3 arq., js 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente LLM em Go com REPL, limite de turnos (maxTurns=8) e elicitations, construído sobre o framework Genkit do Firebase — `src/pkg/agent/agent.go` · `startSession`
✓ Registro de ferramentas do agente (tools de deploy, logs, config) num ToolManager — `src/pkg/agent/toolmanager.go` · `NewToolManager`
✓ Coleção de ferramentas específicas do produto Defang (deploy, destroy, estimate, stacks) — `src/pkg/agent/tools/tools.go` · `CollectDefangTools`
✓ Plugin de provedor OpenAI-compatível apontando para o 'fabric' do próprio Defang com header de sessão de LLM — `src/pkg/agent/plugins/fabric/fabric.go` · `OpenAI`
✓ CLI em cobra para deploy via compose, sem relação com agentes genéricos — `src/cmd/cli/command/commands.go` · `SetupCommands`
✓ Build remoto via AWS CodeBuild com buildspec gerado e shell-quoting de comandos — `src/pkg/clouds/aws/codebuild/run.go` · `buildspec`
✓ Utilitário genérico de timeout de ociosidade para streams longos (CloudWatch/GCP tail) — `src/pkg/idle.go` · `RecvWithIdleTimeout`

### dekart-xyz/geosql — descartar

- Código: 85 arquivos, 61 KB; linguagens: py 8 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Python apenas instala arquivos de skill em ferramentas externas (claude, codex, copilot, opencode, vibe); não executa agentes nem orquestra nada — `geosql/cli.py` · `build_parser`
✓ Harness de evals roda o binário `claude` via subprocess com stream-json e grada asserções com o próprio modelo; depende do Claude CLI, não é motor próprio — `evals/run.py` · `run_claude_stream`
✓ Skills são só pacotes zip de SKILL.md e referências Markdown — `scripts/build_skill_package.py` · `skill_dirs`
✓ A maior parte do repositório é documentação e resultados de benchmark (JSON/prompt/output) de casos geoespaciais em BigQuery/Snowflake/DuckDB, sem lógica de produto — `evals/results/latest/london-boroughs/grading.json` · `assertion_results`
✓ Telemetria simples de version ping com installation_id persistido; nada além de utilitário de instalador — `geosql/installation_id.py` · `get_installation_id`
✓ Automação de release em pre-push (bump de versão, build, twine para PyPI) é infraestrutura própria do projeto, não mecanismo de agente — `scripts/pre_push_main_release.py` · `publish_to_pypi`
✓ Descoberta de skills limita-se a varrer pastas com SKILL.md no wheel ou checkout — `geosql/paths.py` · `skill_dirs`

### demo-stage/demo.st-claude — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de servidores MCP em JSON, sem implementação — `.mcp.json` · `mcpServers`
✓ Agente descrito só em markdown (prompt de deploy), sem lógica — `agents/deploy.md` · `deploy`
✓ Documento de instruções em markdown, sem implementação — `demo-st.md` · `demo-st`
✗ Repositório contém apenas arquivos markdown e JSON de configuração, sem nenhum byte de código em qualquer linguagem — `README.md` · `README`
✗ Definição de plugin para o Claude Code em formato de manifesto, não código executável — `.claude-plugin/plugin.json` · `plugin`

### deployhq/deployhq-cli — descartar

- Código: 326 arquivos, 51 KB; linguagens: go 171 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.2/27A (servidor MCP e transporte stdio), 37.12 (skills), 27.8-27.14 (agentes externos e detecção), 28.1/28.5 (provedores locais e descoberta Ollama), 17.8 (doctor), 16.5/16.6 (cofre e tokens)

✓ CLI em Go com SDK tipado para a API do DeployHQ (projetos, servidores, deployments, SSH keys, billing), não código de orquestração de agentes — `pkg/sdk/client.go` · `Client`
✓ Assistente LLM opcional que junta contexto de deployments recentes e logs de passos falhados num prompt — `internal/assist/context.go` · `GatherContext`
✓ Cliente Ollama local com chat e streaming, host/modelo configuráveis por variáveis de ambiente — `internal/assist/ollama.go` · `OllamaClient`
✓ Prompt de sistema gigante com troubleshooting e árvore de decisões específica do DeployHQ (conteúdo, não mecanismo) — `internal/assist/prompt.go` · `systemPrompt`
✓ Armazenamento de credenciais com keyring do SO e fallback em arquivo 0600, com múltiplos perfis de conta — `internal/auth/auth.go` · `Store`
✓ Instalador de skills que grava arquivos de skill em cada ferramenta de agente (claude, codex, cursor, cline, aider, gemini etc.), em Go — `internal/skillinstaller/installer.go` · `InstallCommandFor`
✓ Detecção do harness/agente que invoca o CLI para montar o user-agent — `internal/harness/harness.go` · `Detect`
✓ Modo JSON estruturado com erros classificados por código de saída para consumo por agentes — `cmd/dhq/main.go` · `writeJSONError`

### cyberagentic/compliance-checks — indisponível

repositório inexistente ou privado

### deeplearning-ai/graph-engineering — indisponível

repositório inexistente ou privado

### degausai/wonda — indisponível

repositório inexistente ou privado
