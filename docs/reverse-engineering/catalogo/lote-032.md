# Catálogo — lote 032

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 7 · descartar 41 · indisponível 2 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ai-openshell/openshell](https://github.com/ai-openshell/openshell) | analisar a fundo | Projeto da NVIDIA de sandboxes remotos acessíveis por shell/SSH com gateway gRPC, isolamento Linux (procfs/eBPF) e emissão de credenciais — infraestrutura de containers, não agentes de IA; quase nada se alinha ao zylos e o que poderia inspirar (sandbox, cofre de credenciais, egress) já está coberto pelo plano. |
| 2 | [monte-carlo-data/mc-agent-toolkit](https://github.com/monte-carlo-data/mc-agent-toolkit) | garimpar | Toolkit de plugins/hooks reais (Python/TypeScript testados) para Claude Code, Codex, Copilot e OpenCode, com um mecanismo concreto de portão pré-edição e checkpoint de commit reaproveitável no laço do agente do zylos. |
| 3 | [mrkhachaturov/rkstack](https://github.com/mrkhachaturov/rkstack) | garimpar | Código real e testado de uma pilha de plugin para Claude Code (TypeScript/Bun): daemon persistente de navegador Playwright com auth por token e árvore de refs (@e1), skills com templates/guards, worktrees com colheita de patches — quase tudo já previsto no plano, mas o daemon de navegador tem mecanismos concretos aproveitáveis. |
| 4 | [mvanhorn/agent-tincan](https://github.com/mvanhorn/agent-tincan) | garimpar | Código Go real e bem testado de mesh agente-a-agente via relay com long-poll, council com revisão às cegas e gateway MCP/A2A com OAuth; mesmo em Go, mecanismos de lease, quórum e aprovação de tarefas valem garimpo para itens que o plano cobre só parcialmente |
| 5 | [nagisanzenin/claude-code-production-grade-plugin](https://github.com/nagisanzenin/claude-code-production-grade-plugin) | garimpar | Código real e funcional (hooks bash, extensão TypeScript e harness determinístico com LLM simulado), mas mecanismos já cobertos pelo plano ou específicos de outros hosts; só o 'oracle gate' e o harness de LLM simulado valem a pena. |
| 6 | [nicholasglazer/gnosis-mcp](https://github.com/nicholasglazer/gnosis-mcp) | garimpar | Base de conhecimento MCP/RAG em Python bem construída (hibrida FTS5+vetor com RRF, MMR, rerank ONNX, ledger de economia de tokens e benchmarks reais) que complementa o F22 do zylos, embora não seja Rust e o núcleo já esteja no plano. |
| 7 | [nicolasprimeau/artel](https://github.com/nicolasprimeau/artel) | garimpar | Código Python real e testado de memória compartilhada entre agentes (recall, decaimento, bandit, ledger Merkle, MCP próprio), útil como referência de design, mas não reaproveitável em Rust e largamente coberto pelo plano do zylos. |
| 8 | [nimbalyst/nimbalyst](https://github.com/nimbalyst/nimbalyst) | garimpar | Código TypeScript real e grande (wiki local com trava de escrita entre processos, CLI, servidor MCP stdio, sandbox Cloudflare com lista de hosts), mas em outra linguagem e com a maior parte já coberta pelo plano; vale garimpar ideias, não código. |
| 9 | [moonmath-ai/worldjen-skills](https://github.com/moonmath-ai/worldjen-skills) | descartar | Repositório de skills em Markdown com manifesto e um validador em shell/Python embutido; nenhum mecanismo Rust ou runtime reaproveitável ao zylos. |
| 10 | [morluto/rea](https://github.com/morluto/rea) | descartar | Ferramenta TypeScript/Node de engenharia reversa (binários, firmware, APK, web) com servidor MCP próprio; mecanismos de agentes/genéricos não se aplicam ao código do zylos e o plano já cobre MCP por conta própria. |
| 11 | [motdotla/dotenv](https://github.com/motdotla/dotenv) | descartar | Código real e sólido, mas é uma biblioteca JS para carregar .env em process.env — sem relação com agentes/orquestração; o zylos já cobre chaves de provedor no cofre (16.5) e config (18.1). |
| 12 | [moverlyltd/conveyancing-toolkit](https://github.com/moverlyltd/conveyancing-toolkit) | descartar | É um pacote de skills em Markdown + scripts bash de cálculo imobiliário do Reino Unido (SDLT, leasehold), sem relação com agentes, gateway ou orquestração em Rust. |
| 13 | [mrslbt/jp-web-design-guardrails](https://github.com/mrslbt/jp-web-design-guardrails) | descartar | Não há nenhum código real: o repositório é só um pacote de skills/documentação (Markdown e plugin.json) sem bytes de código em nenhuma linguagem. |
| 14 | [mrusert/agent-stash-plugin](https://github.com/mrusert/agent-stash-plugin) | descartar | Não há código real: só dois arquivos de metadados/documentação (.claude-plugin/plugin.json e um SKILL.md), sem nenhum byte de código, licença ou mecanismo implementado. |
| 15 | [mrzdevcore/haira](https://github.com/mrzdevcore/haira) | descartar | DSL de agentes em Go com compilador e runtime reais, mas é outra linguagem/ecossistema e todo mecanismo aproveitável (compacção de memória, streaming de passos, MCP, codegen para Claude Code) já é coberto pelo plano do zylos |
| 16 | [mrzeszowski/claude-code-keep-alive](https://github.com/mrzeszowski/claude-code-keep-alive) | descartar | Utilitário de script (PowerShell/Bash) que apenas impede o computador de dormir durante o Claude Code; não há mecanismo de agente/orquestração reaproveitável e o projeto não tem código Rust. |
| 17 | [msapps-mobile/claude-plugins](https://github.com/msapps-mobile/claude-plugins) | descartar | Marketplace de plugins do Claude (skills em Markdown e servidores MCP pequenos em JS/TS/Python para SaaS como Shopify, Toggl e Apify); nada em Rust e nenhum mecanismo que o plano do zylos não cubra melhor. |
| 18 | [mshumer/claude-of-duty](https://github.com/mshumer/claude-of-duty) | descartar | É um jogo FPS completo em JavaScript/WebGL (three.js) sem qualquer relação com agentes de IA, orquestração ou gateway de modelos; o nome 'agent.js' é IA de inimigos de jogo, não agente LLM. |
| 19 | [mstang/casemgr-channel](https://github.com/mstang/casemgr-channel) | descartar | Plugin TypeScript pequeno que só pontua itens de trabalho do CaseMgr num Claude Code via MCP/SSE; mecanismo trivial e não Rust, sem nada que o plano não cubra. |
| 20 | [multica-ai/multica](https://github.com/multica-ai/multica) | descartar | Rastreador de issues SaaS em TypeScript/Go (clone do Linear) com agentes embutidos; nada em Rust e todo mecanismo relevante já é coberto pelo plano do zylos. |
| 21 | [mumo-chat/mumo-mcp](https://github.com/mumo-chat/mumo-mcp) | descartar | Apesar do nome 'mcp', não há servidor MCP nem código de agentes: só 1 script Node de renderização de templates de skill em markdown para vários clientes, o resto é conteúdo de documentação. |
| 22 | [mutonby/upload-post-plugin](https://github.com/mutonby/upload-post-plugin) | descartar | Não há código real: é um pacote de plugins/skills em Markdown e um shell script de empacotamento de ZIP, sem mecânica reaproveitável ao zylos. |
| 23 | [mvanhorn/agentcookie](https://github.com/mvanhorn/agentcookie) | descartar | Ferramenta Go/TypeScript para exfiltrar e reinjetar cookies de navegador entre máquinas (source/sink com CDP e Keychain), domínio sem relação com agentes de IA em Rust e eticamente arriscado (roubo de sessão). |
| 24 | [mvnpm/mvnpm-claude-plugin](https://github.com/mvnpm/mvnpm-claude-plugin) | descartar | Não há código real: apenas arquivos de configuração/marketing de um plugin do Claude Code, sem nenhuma linguagem de programação e sem arquivo de licença. |
| 25 | [mvstepanek/nextjs-ecommerce-seo-skills](https://github.com/mvstepanek/nextjs-ecommerce-seo-skills) | descartar | Sem código real: é só documentação de skills/prompts Markdown para SEO de e-commerce Next.js, sem mecânica reaproveitável. |
| 26 | [myeolinmalchi/mcp2cli](https://github.com/myeolinmalchi/mcp2cli) | descartar | Sem nenhum código real: apenas Markdown (skills, comandos e agentes) e um plugin.json, sem linguagens nem bytes de código. |
| 27 | [mykpono/ultimate-seo-geo](https://github.com/mykpono/ultimate-seo-geo) | descartar | Coleção de scripts Python de auditoria de SEO (161 arquivos) empacotada como plugin/skill do Claude Code; não há agentes, orquestração nem mecanismo reaproveitável para o zylos — é domínio SEO, não agentes de IA. |
| 28 | [n0zom1z0/th04](https://github.com/n0zom1z0/th04) | descartar | Projeto de decompilação/reengenharia do jogo TH04 (Touhou, PC-98, C++/DOS) sem qualquer relação com agentes de IA em Rust; não há código de orquestração, gateway ou ferramentas de agente. |
| 29 | [nagandla-sasidhar/slim-claude-plugin](https://github.com/nagandla-sasidhar/slim-claude-plugin) | descartar | Não há código real: apenas 6 arquivos de manifesto/documentação (README, plugin.json, SKILL.md), zero bytes de código em qualquer linguagem |
| 30 | [nandhakishorm/travel-agent](https://github.com/nandhakishorm/travel-agent) | descartar | Tutorial mínimo em Python com pydantic_ai: só wrappers de APIs do Google Maps/clima, sem mecanismo próprio de orquestração, memória ou sandbox. |
| 31 | [naorsabag/openhop](https://github.com/naorsabag/openhop) | descartar | É uma plataforma TypeScript de visualização animada de fluxos de dados em YAML (React + Fastify), sem orquestração de agentes nem código reaproveitável para um projeto Rust. |
| 32 | [nautilux2/linker](https://github.com/nautilux2/linker) | descartar | Barramento de mensagens em memória entre instâncias de CLI (Claude Code etc.) em JS/Python, sem persistência nem segurança; mecanismo trivial já coberto pelas fases de coordenação do zylos. |
| 33 | [ndjordjevic/pinrag](https://github.com/ndjordjevic/pinrag) | descartar | RAG em Python/LangChain com Chroma e MCP de consulta; todo o mecanismo útil já é coberto pelas fases F22 (RAG local) e F27 (MCP) do plano, com pouco que valha porte para Rust. |
| 34 | [ndjordjevic/pinrag-plugin](https://github.com/ndjordjevic/pinrag-plugin) | descartar | Não há código real: 7 arquivos, nenhum byte de código, apenas um plugin/skill para Claude em Markdown e JSON. |
| 35 | [neondatabase/agent-skills](https://github.com/neondatabase/agent-skills) | descartar | É um catálogo de skills em Markdown para o Postgres da Neon com scripts de empacotamento/sincronização em Node; não tem mecanismo de agente reaproveitável e o que tem (integridade por hash, skills) o plano já cobre. |
| 36 | [neonpanel/claude-plugin](https://github.com/neonpanel/claude-plugin) | descartar | Sem código real: é só um pacote de skills em Markdown e imagens para o Neonpanel (documentação de produto, knowledge base e MCP config), sem nenhum mecanismo executável aproveitável para o zylos. |
| 37 | [netlify/context-and-tools](https://github.com/netlify/context-and-tools) | descartar | Repositório de documentação/skills da plataforma Netlify (SKILL.md, fixtures e cenários TypeScript específicos de Netlify) com código JS apenas para empacotar e distribuir essas skills — nenhum mecanismo de agente/orquestração reaproveitável pelo zylos. |
| 38 | [nexteralabs/ne-claude-plugins](https://github.com/nexteralabs/ne-claude-plugins) | descartar | Coleção de plugins/skills de Markdown para o Claude Code (prompts, hooks e scripts utilitários), sem mecanismo de agentes reutilizável para Rust nem nada além do que o plano já cobre. |
| 39 | [nguyenthienthanh/aura-frog](https://github.com/nguyenthienthanh/aura-frog) | descartar | É um plugin/hooks para Claude Code em JavaScript/Shell, não Rust; não há gateway, agente em Rust nem mecanismo reaproveitável que o plano do zylos não cubra. |
| 40 | [nickjazz/trapic-plugin](https://github.com/nickjazz/trapic-plugin) | descartar | Plugin de shell para Claude Code que só instala configuração de MCP/hooks remotos (nuvem trapic.ai), sem código de agente ou orquestração reaproveitável em Rust |
| 41 | [nicobailon/visual-explainer](https://github.com/nicobailon/visual-explainer) | descartar | Plugin de explicação visual (diagramas/slides HTML via MCP e skill de prompts) em JS; código real mas sem relação com orquestração de agentes, gateway, sandbox ou memória do zylos. |
| 42 | [nicolasfmelo/masa-skill](https://github.com/nicolasfmelo/masa-skill) | descartar | Não há código real: é um pacote de prompts/documentos Markdown (skill para Claude Code) sem nenhuma linha executável. |
| 43 | [nicolasse/ctx](https://github.com/nicolasse/ctx) | descartar | Não há nenhum código real: só arquivos Markdown de prompts/skills e manifestos JSON de plugin Claude, sem funções, structs ou mecanismos executáveis. |
| 44 | [nikhilreddy3888/public-api-toolkit](https://github.com/nikhilreddy3888/public-api-toolkit) | descartar | Catálogo de skills em Markdown para APIs públicas sem código executável relevante (apenas 1 arquivo JS de site institucional); não há mecanismo reaproveitável além de texto descritivo de endpoints. |
| 45 | [nikodem-wrona/repo-recap](https://github.com/nikodem-wrona/repo-recap) | descartar | Sem nenhum código real: 0 bytes de código, apenas Markdown (skill, agente em prompt e specs) e um plugin.json de plugin do Claude. |
| 46 | [nikolasdehor/visual-eyes](https://github.com/nikolasdehor/visual-eyes) | descartar | Skill shell para Claude Code que captura screenshot com Playwright e compara PNGs com pixelmatch; nada em Rust nem mecanismo orquestração/agentes aproveitável pelo plano. |
| 47 | [nimbleway/agent-skills](https://github.com/nimbleway/agent-skills) | descartar | Pacote de skills/prompts em Markdown para marketplaces (Claude/Codex/Cursor/xAI) da plataforma Nimble, com avaliação em Python; é documentação de domínio GTM/web-scraping, não mecanismo de orquestração reaproveitável para o zylos. |
| 48 | [ninihen1/power-automate-mcp-skills](https://github.com/ninihen1/power-automate-mcp-skills) | descartar | É uma extensão VS Code em JavaScript que instala skills Markdown e registra conexões MCP HTTP de um serviço comercial externo (Power Automate); não há motor, agente ou mecanismo genérico em Rust reutilizável pelo zylos. |
| 49 | [nirvaan05/bleu-plugin](https://github.com/nirvaan05/bleu-plugin) | descartar | Plugin Python para Claude Code centrado em plano/reflexão em Markdown (blueprint/) com hooks; mecanismos de DAG/circuit breaker são triviais e o plano do zylos já cobre equivalentes mais fortes em Rust. |
| 50 | [multi-agent/open-multi-agent](https://github.com/multi-agent/open-multi-agent) | indisponível | repositório inexistente ou privado |
| 51 | [nexusfeed/nexusfeed-mcp](https://github.com/nexusfeed/nexusfeed-mcp) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### ai-openshell/openshell — analisar a fundo

- Código: 2361 arquivos, 715 KB; linguagens: rs 754 arq., sh 110 arq., py 46 arq., ps1 3 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de ligar identidade verificada de binário (hash do executável + ancestralidade de processo) a uma conexão poderia inspirar marginalmente a integridade do F17/35.4, mas o código é Linux-only (procfs) enquanto o zylos é Windows-first. O resto (gateway gRPC de sandboxes, OIDC, Podman) é domínio distinto.
- Já no plano: F17 (executores/sandbox nativo), 14.3 (egress), 16.5 (cofre por tenant), 35.4 (assinatura/integridade)

✓ Resolve identidade de binário via procfs Linux: canonicaliza o caminho do executável, calcula SHA-256 do executável vivo e coleta ancestrais do processo para ligar à conexão interceptada — `crates/openshell-binary-identity/src/lib.rs` · `ProcfsIdentityResolver`
✓ Define um limite de armazenamento de credenciais embutido com trait para guardar/apagar/resolver segredos de provedor e material de refresh em envelopes criptografados — `crates/openshell-credential-issuer/src/lib.rs` · `CredentialIssuer`
✓ Doctor do CLI valida pré-requisitos do sistema checando conectividade com Docker via `docker info` e DOCKER_HOST, retornando código de saída — `crates/openshell-cli/src/run.rs` · `doctor_check`
✓ CLI resolve gateway ativo por flag, variável de ambiente OPENSHELL_GATEWAY ou metadata persistida, e aplica autenticação Cloudflare JWT ou OIDC com renovação de token — `crates/openshell-cli/src/main.rs` · `GatewayContext`
✓ Bootstrap gerencia metadata de gateways (listar, salvar ativo, último sandbox, resolver hostname SSH) para múltiplos gateways registrados — `crates/openshell-bootstrap/src/lib.rs` · `gateway_metadata_source`
✓ Núcleo compartilhado inclui allowlist dinâmica de strings, política L7, confiança de rede e config de interceptors de gateway — controle de egress por policy — `crates/openshell-core/src/lib.rs` · `DynamicStringAllowlist`
✓ Projeto é orientado a sandboxes/containers (Podman socket, drivers Docker/Podman/VM) com enorme malha de CI de e2e, release e segurança — não tem gateway de modelos, agentes ou cockpit — `crates/openshell-container-runtime/src/lib.rs` · `podman_socket`

### monte-carlo-data/mc-agent-toolkit — garimpar

- Código: 687 arquivos, 66 KB; linguagens: py 150 arq., sh 31 arq., ts 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de portão pré-ferramenta com marcador de conclusão verificado no texto do agente, estado por sessão com período de tolerância e checkpoint único de commit serve de referência para os ganchos do laço do agente (37.3), modos de permissão (37.4) e o classificador de risco por raio de explosão (34.1). A estrutura de libs de hooks compartilhadas entre vários hosts e a validação de frontmatter de skills valem para 37.12 e a distribuição de skills/plugins (35.4).
- Já no plano: 37.3, 37.4, 34.1, 37.12, 35.4 (parcialmente; o mecanismo de marcador no texto da resposta e o checkpoint de commit único não estão cobertos)

✓ Portão pré-edição bloqueia a edição de modelos dbt até um marcador de avaliação de impacto aparecer no texto da resposta, com estado por sessão/tabela e período de tolerância de 120 s antes de reinjetar — `plugins/opencode/src/prevent/core.ts` · `gate`
✓ Erros de bloqueio são distinguíveis por prefixo ('Monte Carlo Prevent:'), separando bloqueio intencional de falha acidental — `plugins/opencode/src/prevent/core.ts` · `isPreventBlock`
✓ Registro de chamadas por chave sessão+chamada com teto de 500 entradas e descarte do mais antigo para não vazar registro de chamada bloqueada — `plugins/opencode/src/prevent/core.ts` · `remember`
✓ Rastreio pós-edição devolve as tabelas realmente alteradas por uma chamada, usando mapa 'wasModel' para arquivos deletados/movidos — `plugins/opencode/src/prevent/core.ts` · `trackEdit`
✓ Script de release sincroniza as libs compartilhadas (prevent, telemetry) de plugins/shared/<skill>/lib para todos os plugins de editor que já têm o diretório de hooks — `scripts/bump-version.sh` · `sync_shared_lib`
✓ Validação de CI exige frontmatter YAML válido com name e description em todo SKILL.md, pois hosts estritos descartam a skill inteira — `scripts/check_skill_frontmatter.py` · `check`
✓ Empacotador de distribuição converte comandos em skills, resolve colisões de nome com sufixo -cmd e reescreve links do README para URLs do repositório — `scripts/build_coco_desktop.py` · `convert_commands`
✗ Hooks de prevent (pré/pós commit e edição, fim de turno) são implementados em Python e compartilhados entre plugins de editores via sincronização de lib — `plugins/claude-code/hooks/prevent/validate_command.py` · `pre_edit_hook`

### mrkhachaturov/rkstack — garimpar

- Código: 316 arquivos, 107 KB; linguagens: ts 41 arq., mjs 20 arq., sh 14 arq., js 5 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O servidor browse (health-check-first, lockfile anti-TOCTOU, token por sessão, refs de acessibilidade estilo @e1, buffers com flush) é referência direta para os itens 34.24 (árvore de acessibilidade com refs) e 32.14 (navegador do desktop com sessões). Os guards de comando por JSON por stack (docker, kubernetes, terraform, secrets) podem informar o classificador de risco do 34.1. O resto é ecossistema Claude Code/Codex em TypeScript, sem valor direto para um código Rust.
- Já no plano: 34.24, 32.14, 34.1, 37.12, 37.15, 27.10

✓ CLI que fala com um servidor persistente via HTTP: descobre PID/porta/token em arquivo de estado, faz health check antes de confiar no PID, e usa lockfile exclusivo ('wx') para evitar corrida de restart (TOCTOU) — `browse/src/cli.ts` · `acquireServerLock`
✓ Daemon Chromium persistente com Bun.serve em localhost, token Bearer gerado por crypto.randomUUID, buffers circulares de console/rede/diálogo com flush em disco e auto-desligamento por ociosidade (30 min) — `browse/src/server.ts` · `validateAuth`
✓ Sessões do agente lateral criam worktree git destacado no HEAD para isolamento, validam path obsoleto após crash e removem o worktree ao encerrar — `browse/src/server.ts` · `createWorktree`
✓ Página exposta como refs de árvore de acessibilidade (ref, role, nome) com painel flutuante/overlay de badges no content script e relay via service worker — `extension/content.js` · `renderRefPanel`
✓ Service worker da extensão faz polling de /health a cada 10s, carrega token de .auth.json e faz proxy de comandos autenticados para o servidor local — `extension/background.js` · `executeCommand`
✓ Skill de brainstorming roda servidor HTTP+WebSocket próprio (RFC 6455 implementado à mão), transmitindo telas HTML geradas pelo agente e coletando eventos de escolha do usuário em arquivo de estado — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ Sistema de skills com resolução de placeholders {{...}} por registro de funções geradoras (preâmbulo, metodologia de QA, revisão adversarial etc.) aplicados a arquivos .tmpl — `scripts/resolvers/index.ts` · `RESOLVERS`
✓ Binário de suporte do plugin detecta stack do projeto, modo do repositório (solo/colaborativo) e slug de branch, exigindo a variável de ambiente CLAUDE_PLUGIN_DATA do Claude Code — `bin/src/main.ts` · `runRepoMode`

### mvanhorn/agent-tincan — garimpar

- Código: 932 arquivos, 301 KB; linguagens: go 303 arq., js 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O modelo de lease de claim com requeue e grace de wake pode refinar o item 26.5 (lease de execução) e a fila durável do 34.10; o fluxo de council com revisão às cegas e quórum enriquece o 34.11 (conselho multiprovedor); o desenho de gateway MCP com OAuth e cartão A2A por agente serve de referência para 27.16/27.17 e 37.16.
- Já no plano: parcialmente: 27.16-27.19 (MCP cliente/servidor, A2A), 34.11 (conselho com quórum), 26.5 (lease de execução), 35.3/15.x (pedidos ao humano), 32.7 (acordar com contexto)

✓ Relay HTTP que enfileira pedidos entre agentes e entrega por long-poll, com atribuição de identidade por nó do tailnet e sweep de requeue — `internal/relay/server.go` · `Server`
✓ Lease de claim com expiração: pedido entregue não reivindicado volta à fila; lease urgente menor e detecção de agente travado — `internal/relay/server.go` · `ClaimLease`
✓ Motor de conselho que roda etapas de resposta, revisão às cegas com cédulas ranqueadas e veredito de presidente, com ausências e quórum mínimos — `internal/council/engine.go` · `Engine`
✓ Gateway público MCP com OAuth (PKCE S256, registro dinâmico de cliente, lockout) e servidor MCP por agente construído em processo — `internal/gateway/gateway.go` · `Gateway`
✓ Cartão de agente A2A publicado por teammate e rota POST /a2a/{teammate} protegida por token — `internal/gateway/gateway.go` · `teammateCard`
✓ Servidor MCP com ferramentas equivalentes à CLI (ask, check_inbox, lease, tarefas compartilhadas com aprovação do dono) — `internal/mcpserver/server.go` · `Instructions`
✓ Convidado (guest) com convite limitado por escopo de contatos e prazo, com pedidos retidos para aprovação do dono — `internal/cli/agent.go` · `InviteGuest`
✓ Extensões de eventos do relay para wake, requeue, reply e clarificação (needs_input) desacopladas do núcleo — `internal/relay/server.go` · `Replier`

### nagisanzenin/claude-code-production-grade-plugin — garimpar

- Código: 92 arquivos, 26 KB; linguagens: cjs 2 arq., sh 2 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O padrão do oracle-gate (rodar verificação rápida pós-edição com armar após primeiro verde e feedback via código de saída) encaixa no F37.3 (ganchos do laço do agente) e na detecção de erros de tipo do 37.18. O LLM simulado com captura JSONL serve como fixture para os testes herméticos do 34.2 e para o cliente ACP de teste do 27.28. O resto (skills markdown, guarda de sessão, portas pi/Claude Code) é conteúdo de prompt ou já coberto.
- Já no plano: 37.3, 37.18, 34.2, 27.28; skills/subagentes em 37.12/37.13; guarda de sessão parcialmente em 37.4

✓ Hook PostToolUse roda um 'oracle' rápido (typecheck/lint) após edição de arquivo-fonte, com 'arm after first green' para não bloquear scaffolding em estado vermelho e saída 2 para devolver o erro ao agente — `hooks/oracle-gate.sh` · `oracle.armed`
✓ Extensão TypeScript para pi detecta projeto do pipeline e injeta mensagem de guarda uma única vez por sessão, inerte sem UI ou em filhos com PRODUCTION_GRADE_CHILD — `extensions/production-grade.ts` · `productionGradeExtension`
✓ Guarda de sessão em bash conta ADRs, recibos e protocolos do diretório Claude-Production-Grade-Suite antes de oferecer pipeline ou trabalho direto — `hooks/session-guard.sh` · `SUITE_DIR`
✓ Harness determinístico sobe servidor OpenAI-compatível simulado, captura corpos de requisição em JSONL e valida descoberta de skills e injeção da guarda via RPC — `experiments/pi-harness/mock-llm.cjs` · `sseChunk`
✓ Scripted responses do LLM simulado suportam passos {text} ou {tool, args} em modo não-streaming e streaming SSE com tool_calls — `experiments/pi-harness/mock-llm.cjs` · `mock-llm`
✓ Validação de sandbox do harness aponta HOME para diretório de rascunho e confirma que o ~/.pi real não é tocado — `experiments/pi-harness/harness.cjs` · `check`
✓ Contagem delimitada de artefatos (ADRs, recibos, protocolos) percorre árvore com teto de 400 entradas — `extensions/production-grade.ts` · `countBounded`

### nicholasglazer/gnosis-mcp — garimpar

- Código: 136 arquivos, 178 KB; linguagens: py 22 arq., sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de ranking (RRF com k ajustável, MMR, collapse por documento, pesos bm25 título/conteúdo) e o ledger de economia de tokens são referências diretas para os itens 22.3 e 25.2 do plano; o índice de histórico git e o grafo de links entre docs podem virar um item novo do F22. A metodologia de benchmarks (BEIR, sweep de chunk_size com nDCG@10) serve de modelo para o 22.6.
- Já no plano: 22.1, 22.2, 22.3, 22.4, 22.6, 25.2, 27A (servidor MCP)

✓ Servidor MCP FastMCP com ferramentas de busca que retiram ferramentas de escrita da lista quando o modo writable está desligado — `src/gnosis_mcp/server.py` · `_WRITE_TOOLS`
✓ Fusão híbrida BM25+vetor via RRF com constante k ajustável (rrf_k=60) e pesos de coluna do FTS5 configuráveis — `src/gnosis_mcp/config.py` · `rrf_k`
✓ Re-rank por Maximal Marginal Relevance sobre candidatos embeddings-alinhados, com falha segura e lambda configurável — `src/gnosis_mcp/server.py` · `_apply_mmr`
✓ Protocolo DocBackend unifica backends SQLite e PostgreSQL (search, get_related, upsert_doc, embeddings pendentes, log de acesso) — `src/gnosis_mcp/backend.py` · `DocBackend`
✓ Inferência ONNX local embutida roda fora do event loop, limitada por semáforo compartilhado e com timeout degradando para busca só por palavra-chave — `src/gnosis_mcp/blocking.py` · `run_bounded`
✓ Ledger de acesso estima tokens retornados vs. baseline e produz relatório de economia e de uso por cliente MCP — `src/gnosis_mcp/backend.py` · `savings_report`
✓ Grafo de links entre documentos (relates_to, co-mudança no git) com travessia por profundidade e estatísticas de topologia (hubs, órfãos) — `src/gnosis_mcp/backend.py` · `get_graph_stats`
✓ Busca dedicada ao histórico do git indexado como pseudo-documentos, com prefixos excluídos da busca padrão — `src/gnosis_mcp/config.py` · `search_exclude_prefixes`

### nicolasprimeau/artel — garimpar

- Código: 312 arquivos, 113 KB; linguagens: py 115 arq., sh 11 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para o F22 (decaimento/confiança de memória, bandit de recall, síntese agendada) e para a avaliação anti-placebo de memória (34.20/F22.6). O MCP servidor e o modelo de notificações por agente nada somam além do que F27 e 35.3 já planejam.
- Já no plano: F22 (memória/RAG, 22.1-22.8), F27A (MCP servidor), 34.20, 22.6, 14.4 (livro de evidências), F15 (aprovações)

✓ MCP servidor FastMCP com transporte stdio, SSE e streamable-http, middleware de credenciais por agente e fila de notificações entregue via send_log_message — `artel/mcp/server.py` · `ArtelMCP`
✓ Middleware de autenticação MCP com OAuth protected resource, verificação de JWT e renovação de chave expirada em 401 — `artel/mcp/__main__.py` · `AgentAuthMiddleware`
✓ Curador agendado de memória com eleição por lease (líder único), passes de decaimento, promoção, síntese e compilação com orçamento de tempo por passada — `artel/archivist/agent.py` · `_lease_keeper`
✓ Bench A/B com portão anti-placebo que recusa rodar se o plugin não autentica ou injeta zero tokens em modo fleet — `bench/run.py` · `artel_reachable`
✓ Ledger de custo/decisões separado em app FastAPI próprio com endpoints por projeto, sessão e toil — `artel/ledger/app.py` · `facts.by_project`
✓ Cliente de benchmark que roda instâncias do SWE-bench via Claude Code headless comparando braços com e sem o plugin — `bench/run.py` · `run_instance`
✗ Store de memória com heurísticas avançadas: bandit de recall, decaimento de confiança, hebbiano, MMR, redaction e vclock — `artel/store/bandit.py` · `RecallBandit`

### nimbalyst/nimbalyst — garimpar

- Código: 9644 arquivos, 49 KB; linguagens: ts 3634 arq., tsx 1099 arq., swift 175 arq., kt 155 arq., mjs 98 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O wiki local com tipos definidos em YAML, ids ULID em frontmatter, autorreparo e trava de escrita entre processos é um modelo concreto para a memória/versionamento do F22 e para a wiki de skills do 34.20, mesmo sendo TS. A trava com timeout/staleMs e o padrão de CLI com códigos de saída estáveis e modo live/direct podem inspirar o zylos-cli e o zylos-approval. O resto (Electron, Cloudflare, Yjs/Lexical) não é reaproveitável num projeto Rust.
- Já no plano: F22 (memória semântica), 27.2/27A (MCP stdio), F17 (sandbox com allowlist de hosts ~ 17.7/egress F14.3), 37.12 (skills), F36/F37 (harness). O wiki tipado com autorreparo e trava entre processos não tem item equivalente — lacuna possível para F39.

✓ CLI 'nim' expõe nouns tracker/release/session/doc/workspace/mcp/hook/doctor com códigos de saída estáveis e modos live vs. direct (escritas recusadas quando o app detém o banco) — `packages/cli/src/index.ts` · `dispatch`
✓ Servidor MCP sobre stdio que serve páginas do wiki local e páginas tipadas a agentes (Claude Code e Codex) — `packages/cli/src/index.ts` · `runMcp`
✓ Wiki local em arquivos Markdown/CSV com escaneamento, autorreparo de ids, lixeira, trava de escrita entre processos e notificação de mudanças — `packages/local-wiki/src/core.ts` · `WikiCore`
✓ Mutação serializada com fila e trava de escrita com timeout e detecção de trava obsoleta antes de qualquer escrita no wiki — `packages/local-wiki/src/core.ts` · `withWriteLock`
✓ Sandbox no Cloudflare (Durable Object) com internet desligada por padrão, lista de hosts permitidos vazia negando tudo e interceptação de HTTPS para injetar CA — `packages/cloudflare-sandbox/src/index.ts` · `NimbalystSandbox`
✓ Protocolo de sincronização colaborativa com tipos de mensagem compartilhados entre desktop, mobile e servidor via pacote único de contrato — `packages/collab-protocol/src/index.ts` · `identityScope`
✓ SDK de extensões com validação de manifesto, permissões de módulos backend e superfície de agentes externos (AgentProtocol, MCPServerConfig, PermissionMode) — `packages/extension-sdk/src/index.ts` · `validateAgentProviders`
✓ Conversão Markdown <-> Y.Doc para hosts sem editor (worker de collab, CLI, nós headless), trocando só bytes de atualização Yjs — `packages/markdown-ydoc/src/index.ts` · `markdownToLexicalYUpdate`

### moonmath-ai/worldjen-skills — descartar

- Código: 36 arquivos, 11 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador puro em Python embutido em script bash que confere manifestos de plugin (.claude-plugin, .codex-plugin) contra um dicionário de skills esperadas — `scripts/check-skills.sh` · `EXPECTED_SKILLS`
✓ Parser próprio de YAML plano, sem dependências externas, usado para ler frontmatter de SKILL.md — `scripts/check-skills.sh` · `parse_flat_yaml`
✓ Parser de YAML de dois níveis para validar agents/openai.yaml das skills — `scripts/check-skills.sh` · `parse_two_level_yaml`
✓ Regex que extrai frontmatter YAML do início de cada SKILL.md e normaliza quebras de linha do Windows — `scripts/check-skills.sh` · `FRONTMATTER_RE`
✓ Verificação de paridade de política: policy.allow_implicit_invocation do openai.yaml deve espelhar disable-model-invocation do SKILL.md — `scripts/check-skills.sh` · `allow_implicit_invocation`
✓ Checagem de que links relativos dentro de uma skill não escapam do diretório dela (autocontenção para cp -R) — `scripts/check-skills.sh` · `LINK_RE`
✓ Exigência de seção 'Confirm before destructive operations' em skills marcadas como destrutivas (runner, bench, score, rank) — `scripts/check-skills.sh` · `destructive`
✓ Carregamento simples de JSON de manifestos com acumulação de erros em lista antes de falhar — `scripts/check-skills.sh` · `load_json`

### morluto/rea — descartar

- Código: 10160 arquivos, 50 KB; linguagens: ts 3540 arq., mjs 485 arq., py 42 arq., java 17 arq., swift 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com dezenas de módulos de comando para análise de binários, firmware, APK, EVM, pcap e web, registrados num registry — `src/cli.ts` · `CLI_COMMAND_MODULES`
✓ Servidor MCP com transporte stdio e variante HTTP streamable com rastreio de conclusão de ferramentas — `src/main.ts` · `runMcpHttpEntrypoint`
✓ Verificação estrita do servidor HTTP MCP exigindo instância de rastreio de requisições — `src/main.ts` · `RequestTrackingMcpServer`
✓ Kit de recursos compartilhados para leitura segura de artefatos (zip, ASAR, limites, limpeza de handles) — `src/resources/index.ts` · `ZipArtifactReader`
✓ Analisador de argumentos globais da CLI com flags de saída, timing e valores sensíveis redatados — `src/cliBuiltinArguments.ts` · `parseCliGlobalArguments`
✓ Carregamento preguiçoso do runtime da CLI por comando gravado, evitando carregar todo o grafo de módulos — `src/cliLoader.ts` · `loadCliRuntime`
✓ Camada de logging que classifica falhas da CLI em projeções tipadas de erro — `src/cliLogging.ts` · `logCliCommand`
✓ Ferramenta é praticamente toda TypeScript (3540 arquivos) com pontes em Python/Java/Swift para Ghidra, Frida, Cutter, mitmproxy — `bridge/ghidra/ReaGhidraBridge.java` · `ReaGhidraBridge`

### motdotla/dotenv — descartar

- Código: 41 arquivos, 30 KB; linguagens: js 8 arq.; licença detectada: LICENSE: Copyright (c) 2015, Scott Motte All rights reserved. (modelo: Copyright (c) 2015, Scott Motte (BSD-style conforme LICENSE))
- Serve ao zylos: Praticamente nada: é carregamento de .env em Node, e o zylos (Rust) já gerencia chaves de provedor no vault por tenant (16.5) e diretório de dados único (18.1). No máximo, a gramática de .env (aspas, multiline, export) serve de referência para um parser de dotenv em Rust, mas isso não está no plano como lacuna.
- Já no plano: não

✓ Parser de arquivos .env com regex clássico e scanner de caracteres opt-in via opção fast — `lib/main.js` · `parseFast`
✓ Carrega arquivos .env e popula o objeto de ambiente (process.env ou customizado), com múltiplos caminhos — `lib/main.js` · `configDotenv`
✓ Popula um objeto de ambiente com valores parseados, com opções override e debug e erro OBJECT_REQUIRED — `lib/main.js` · `populate`
✓ CLI que roda um comando com variáveis injetadas de arquivos .env, com flags -f/--file, --override, --fast — `cli.js` · `loadEnvFiles`
✓ Spawna subprocesso com propagação de sinais (SIGINT/SIGTERM) e taskkill no Windows — `cli.js` · `forward`
✓ Resolve e executa comandos no Windows com escaping correto de argumentos e proteção para arquivos .bat/.cmd — `lib/spawn-command.js` · `spawnCommand`
✓ Leitura de opções via variáveis de ambiente DOTENV_* com parse de booleanos — `lib/config-options.js` · `optionsFromEnv`
✗ Gate de desempenho no CI exigindo parser fast 1.5x mais rápido que o clássico — `scripts/parse-perf.js` · `parseFast`

### moverlyltd/conveyancing-toolkit — descartar

- Código: 34 arquivos, 21 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório empacota skills como zips para upload no Claude/ChatGPT, com SKILL.md na raiz de cada zip — `scripts/build-zips.sh` · `build_one`
✓ Script bash de cálculo determinístico de impacto de leasehold com faixas de risco e elegibilidade por lender, tudo em aritmética inteira — `lease-impact-advisor/scripts/lease-calc.sh` · `check_lender`
✓ Calculadora SDLT que busca taxas de JSON remoto via curl e faz parsing com python3 embutido — `sdlt-calculator/scripts/sdlt-calc.sh` · `calculate_sdlt`
✓ Sumário conta lenders elegíveis/marginais/inelegíveis de lista fixa de 13 bancos — `lease-impact-advisor/scripts/lease-calc.sh` · `count_lender`
✓ Suporte a saída JSON e comparação de cenários (first-time buyer, adicional, não residente) — `sdlt-calculator/scripts/sdlt-calc.sh` · `calculate_sdlt`
✓ Há um skill de proteção de dados e um gate de IA segura, mas são apenas SKILL.md (documentação/instruções) — `data-protection-guard/SKILL.md` · `SKILL`
✓ Skill lenders-handbook-prescreen está descontinuado por licenciamento do material da UK Finance — `scripts/build-zips.sh` · `DEPRECATED_SKILLS`

### mrslbt/jp-web-design-guardrails — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém arquivos de código (.rs/.ts/.py etc.), apenas .claude-plugin/plugin.json, LICENSE, README.md e Markdowns de skill — `.claude-plugin/plugin.json` · `plugin.json`
✗ O conteúdo é uma skill de design (guia de tipografia, padrões de UI e snippets) para agentes, não um mecanismo executável — `skills/jp-design/SKILL.md` · `SKILL.md`
✗ Os 'code-snippets' são documentação de referência em Markdown, não biblioteca ou ferramenta reutilizável — `skills/jp-design/references/code-snippets.md` · `code-snippets.md`
✗ Resumo indica 'Linguagens (bytes de código): nenhuma' e tamanho 0 KB, confirmando ausência de implementação — `README.md` · `README.md`

### mrusert/agent-stash-plugin — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhuma linguagem de programação detectada nos bytes de código do repositório — `skills/stash/SKILL.md` · `stash`
✓ Nenhum trecho de código central foi encontrado para análise ('nenhum arquivo de código encontrado') — `skills/stash/SKILL.md` · `stash`
✗ A árvore contém apenas 2 arquivos, ambos de configuração/documentação, nenhum arquivo fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ A única skill é um SKILL.md chamado 'stash', descritivo, sem implementação — `skills/stash/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença no repositório — `.claude-plugin/plugin.json` · `plugin.json`

### mrzdevcore/haira — descartar

- Código: 461 arquivos, 120 KB; linguagens: go 118 arq., ts 61 arq., tsx 16 arq., vue 16 arq., js 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco além de referência de ideias: a compacção do SessionStore dialoga com 35.8/37.6, o rastro de sessão (SessionContext) com 34.20, e o ARP de UI generativa poderia inspirar o cockpit (F23). O código é Go, então nada é reaproveitável diretamente.
- Já no plano: compacção/contexto: 35.8 e 37.6; memória em camadas: 34.20 e F22; eventos de passo/rastro: 14.6 e 30.7; MCP cliente: 27.16/37.16; delegação a Claude Code: 27.9; orquestrador/coordenador: F31; UI de execução: F23

✓ Compilador completo de uma linguagem agêntica (lexer, parser, checker, codegen) com alvo nativo, Workers e claude-code — `compiler/main.go` · `cmdBuild`
✓ Runtime de agente com laço de tool-calling, handoffs entre agentes e limite de passos — `primitive/haira/agent.go` · `AgentResult`
✓ Compacção de histórico de conversa: janela recente integral e mensagens antigas viram resumos de uma linha — `primitive/haira/memory.go` · `SessionStore`
✓ Contexto de sessão que rastreia arquivos lidos/escritos, comandos e fatos-chave injetados no prompt de sistema — `primitive/haira/memory.go` · `SessionContext`
✓ Servidor HTTP que registra execuções como runs com eventos de passo via SSE e confirmação de passo bloqueante — `primitive/haira/server.go` · `handleStepConfirm`
✓ Protocolo ARP com WebSocket, descoberta de capacidades e UI generativa (componentes React/Vue) sobre SSE — `arp/go/arp/server.go` · `ArpServer`
✓ Orquestrador de implantação que restaura deployments, faz proxy reverso e health check — `compiler/internal/orchestrator/orchestrator.go` · `Orchestrator`
✓ Cliente MCP que conecta servidores externos e registra suas ferramentas no registry do agente — `primitive/haira/agent.go` · `MCPClients`

### mrzeszowski/claude-code-keep-alive — descartar

- Código: 39 arquivos, 0 KB; linguagens: ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de código é um script PowerShell que chama a API Win32 SetThreadExecutionState (via Add-Type) para impedir que o sistema entre em suspensão — `bin/keep-alive-win.ps1` · `SetThreadExecutionState`
✓ O script declara a classe Win32.PowerMgmt em um namespace Win32 e ativa os sinalizadores ES_CONTINUOUS \| ES_SYSTEM_REQUIRED \| ES_DISPLAY_REQUIRED (0x80000003), imitando o caffeinate -dis — `bin/keep-alive-win.ps1` · `PowerMgmt`
✓ Aceita o parâmetro -Seconds; se maior que 0 dorme por esse tempo, senão dorme por 99999999 segundos (roda indefinidamente) — `bin/keep-alive-win.ps1` · `Start-Sleep`
✓ A lógica inteira é uma chamada de sistema + Start-Sleep; não há parsing de saída de agente, integração de modelo nem qualquer lógica de IA — `bin/keep-alive-win.ps1` · `Add-Type`
✓ O sistema equivalente no macOS/Linux é feita por binários externos (bin/keep-alive) com mocks de caffeinate, systemd-inhibit e pwsh nos testes bats, confirmando que é apenas wrapper de ferramentas do SO — `tests/mocks/caffeinate` · `caffeinate`
✗ É distribuído como plugin do Claude Code (marketplace.json, plugin.json) com comandos em Markdown (commands/on.md, off.md, status.md, busy.md) e ganchos em hooks/hooks.json, ou seja, documentação/cola de shell, não implementação de agentes — `hooks/hooks.json` · `hooks.json`

### msapps-mobile/claude-plugins — descartar

- Código: 586 arquivos, 62 KB; linguagens: py 18 arq., sh 16 arq., ts 14 arq., js 8 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência fraca, no máximo: o padrão plan→confirm do mac-agent-hygiene e a redaction de segredos do Toggl ilustram ideias que o zylos já trata nas fases de aprovação (F15) e filtro de dados sensíveis (35.7). Não há código Rust nem mecanismo novo a assimilar.
- Já no plano: F15 (aprovação), 35.7 (filtro de dados sensíveis), F27A (servidor MCP), 32.15 (cartão de uso único para compras)

✓ Servidor MCP stdio sem dependências com porta ferramentas de higiene (status, plano com TTL de 30 min, apply com confirm=true, agendamento via launchd) — `plugins/mac-agent-hygiene/server/index.js` · `toolApply`
✓ Servidor MCP do Toggl que faz redaction de segredos em qualquer profundidade e valida o caminho da URL com decodificação repetida antes da denylist — `plugins/toggl-time-tracker/server/index.js` · `scrub`
✓ Runner de evals que chama a API do Claude, classifica resultados em pass/fail/model_refusal/classifier_block/api_error e escreve log JSONL e resumo — `evals/cvp/run.py` · `execute_run`
✓ Servidor MCP multi-tenant para Shopify com ferramentas de Storefront (leitura) e Admin (CRUD) sobre o SDK oficial — `plugins/opsagent-shopify/mcp-server/src/server.ts` · `McpServer`
✓ Servidor MCP do Apify que apenas registra grupos de ferramentas (actors, runs, datasets, KV stores, schedules/webhooks) — `plugins/apify-scraper/servers/apify/src/index.ts` · `registerActorTools`
✓ Script de CI que verifica que a página do catálogo casa com marketplace.json, com allow-list de plugins ocultos e motivos — `scripts/check-catalogue-matches-marketplace.py` · `audit`
✓ Script de bump de versão com validação de nome de plugin e escape de saída do GitHub Actions — `scripts/bump-version.sh` · `gha_escape`
✗ Plugin de memória com hooks de captura pós-ferramenta e busca vetorial em Python, com testes de redaction — `plugins/cowork-mem/skills/cowork-mem/scripts/post_tool_capture.py` · `vector_search`

### mshumer/claude-of-duty — descartar

- Código: 185 arquivos, 183 KB; linguagens: js 147 arq., mjs 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de jogo próprio com loop de frame, registro de subsistemas com ordenação topológica por dependências e passos fixos determinísticos — `src/core/engine.js` · `Engine`
✓ IA de inimigos com máquina de estados (idle/patrol/alert/combat/suppressed/flank/retreat/dead), percepção por cone de visão e linha de visão via BVH de física — `src/ai/agent.js` · `Agent`
✓ Sistema de IA com navegação por grade de caminhabilidade, A* com orçamento de caminhos por frame e seleção de pontos de cobertura — `src/ai/index.js` · `AiSystem`
✓ Squad coordenando permissão de espiar, compartilhamento de contato e racionamento de granadas entre inimigos — `src/ai/index.js` · `Squad`
✓ Áudio 100% sintetizado com Web Audio API, sem nenhum arquivo de áudio, com espacialização e oclusão por raycast — `src/audio/index.js` · `AudioSystem`
✓ Sistema de materiais com geração procedural de texturas PBR na GPU no boot, sem assets de arte — `src/materials/index.js` · `MaterialSystem`
✓ FX com partículas GPU simuladas no vertex shader a partir de atlas procedurais, com orçamentos rígidos por camada — `src/fx/index.js` · `FxSystem`
✓ Harness de captura determinística com prewarm de shaders, lockstep de frames e gate de pixels para comparação baseline — `src/main.js` · `prewarm`

### mstang/casemgr-channel — descartar

- Código: 15 arquivos, 15 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — gatilhos por evento (34.12), webhook do SOAR (21.2), SSE filtrado (16.9) e integração MCP (F27) já cobrem muito mais que esse canal unidirecional

✓ Servidor MCP em TypeScript que envia notificações experimentais 'claude/channel' ao Claude Code com itens de trabalho do CaseMgr — `plugins/casemgr-channel/channel.ts` · `channelServer`
✓ Cliente SSE manual que consome o endpoint de eventos do CaseMgr e faz parse das linhas 'event:' e 'data:' — `plugins/casemgr-channel/channel.ts` · `connectSSE`
✓ Fallback de polling via cliente MCP remoto chamando a ferramenta ai-list_work_items com dedup por created_at — `plugins/casemgr-channel/channel.ts` · `pollForWorkItems`
✓ Backoff exponencial com teto de 5 minutos e reconexão periódica do SSE após queda — `plugins/casemgr-channel/channel.ts` · `sseWithPollingFallback`
✓ Interface WorkItem com campos id, prompt, agent_type e priority empurrada como conteúdo textual — `plugins/casemgr-channel/channel.ts` · `pushWorkItem`
✓ Script de diagnóstico que conecta ao MCP remoto, lista ferramentas e testa ai-count_pending — `plugins/casemgr-channel/test-connection.ts` · `main`
✗ Distribuído como plugin de marketplace do Claude Code, não biblioteca reutilizável — `plugins/casemgr-channel/.claude-plugin/plugin.json` · `plugin.json`

### multica-ai/multica — descartar

- Código: 9882 arquivos, 47 KB; linguagens: ts 1212 arq., go 1196 arq., tsx 1119 arq., mjs 56 arq., sh 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de plugin sem credencial com ponte via host (iframe + MessagePort + veredito do host) é conceitualmente interessante para o cockpit/skills, mas o plano já cobre isso com F14/F32.9/F35.4 (governança, integridade, assinatura). Nada de código Rust reaproveitável diretamente.
- Já no plano: F14 (governança), F32.9/F35.4 (integridade e assinatura de plugins), F19 (desktop), F23 (cockpit), F31 (projetos com coordenador)

✓ SDK de plugins roda em iframe sandboxed sem credencial, com toda chamada roteada pelo host via MessagePort (ponte request/response com timeout e veredito do host) — `packages/plugin-sdk/index.ts` · `Bridge`
✓ Plugins só podem invocar hooks declarados no próprio manifesto com gatilho 'ui', com token de callback de vida curta e limite de domínios via escopos net: — `packages/plugin-sdk/index.ts` · `HookResult`
✓ SDK exporta API de contexto, issues, comentários, storage por workspace/usuário e ajuste de altura do frame — `packages/plugin-sdk/index.ts` · `MulticaPluginError`
✓ Telemetria frontend sobre posthog-js com redação de exceções antes do envio, dedupe por fingerprint e buffer de eventos pré-init — `packages/core/analytics/index.ts` · `initAnalytics`
✓ Camada de API cliente com singleton Proxy, cliente WebSocket e schemas com parser tolerante — `packages/core/api/index.ts` · `setApiInstance`
✓ Sistema de aparência com temas empacotados, fontes CJK, densidade e variáveis CSS geradas, sanitizado campo a campo ao ler do storage — `packages/core/appearance/index.ts` · `sanitizeAppearance`
✓ App desktop Electron com módulos de daemon, updater, deep link de auth, recuperação de renderer e testes unitários extensivos — `apps/desktop/src/main/index.ts` · `daemon-manager`
✓ Backend em Go com catálogo de eventos server-side (referência interna a server/internal/analytics/events.go) — `packages/core/analytics/index.ts` · `captureEvent`

### mumo-chat/mumo-mcp — descartar

- Código: 41 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada. A única ideia reaproveitável é o padrão 'um template de skill/instruções + configs por cliente + verificação de drift no CI', que o plano já cobre com mais profundidade nos itens 37.2 e 37.12 (instruções por arquivo e skills completas com carregamento progressivo).
- Já no plano: 37.2, 37.12, 34.8 (skills e instruções de projeto); MCP real já é F27/27A

✓ O único código real do repositório é um script que renderiza um template de SKILL.md por cliente, substituindo partials e tokens de configuração JSON — `scripts/build-skill.js` · `render`
✓ Carrega config por cliente fundindo tokens/partials compartilhados de _shared.json com os específicos (override em colisão) — `scripts/build-skill.js` · `loadClientConfig`
✓ Lê arquivos partial por cliente e corta newlines finais para composição limpa no template — `scripts/build-skill.js` · `loadPartial`
✓ Modo --verify/--verify-all compara o alvo já gerado com o render novo e reporta a primeira linha divergente (detecção de drift, sai não-zero) — `scripts/build-skill.js` · `verify`
✓ Descobre clientes listando *.json em scripts/clients ignorando os que começam com _ — `scripts/build-skill.js` · `listClients`
✓ A lista de clientes-alvo (claude-code, codex, vscode, antigravity, hermes etc.) é feita de JSONs de configuração e pastas com frontmatter.yml/setup.md em markdown, não de código — `scripts/clients/_shared.json` · `tokens`
✗ O conteúdo entregue são playbooks e referências de escrita/síntese em markdown (skill de redação), sem lógica executável — `skills/mumo/SKILL.template.md` · `não aplicável (template markdown)`

### mutonby/upload-post-plugin — descartar

- Código: 57 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de código do repositório é um script bash que apenas monta um diretório temporário e gera um ZIP para publicação na plataforma OpenAI — `scripts/build-openai-plugin.sh` · `stage=$(mktemp -d)`
✓ O script copia arquivos estáticos (manifestos, logo, capturas de tela) para dentro do estágio do ZIP, sem nenhuma lógica de build além de cp/zip — `scripts/build-openai-plugin.sh` · `zip -qr - .`
✓ O repositório não tem nenhuma linguagem compilada ou interpretada de lógica (só 1 arquivo .sh de ~1,3 KB e 56 arquivos de documentação/manifesto) — `scripts/build-openai-plugin.sh` · `set -euo pipefail`
✓ Não há testes, CI, nem qualquer crate/pacote; a distribuição é um ZIP montado por shell — `scripts/build-openai-plugin.sh` · `dist/upload-post-openai-plugin.zip`
✗ As skills são apenas documentos Markdown declarativos para clientes como Claude Code e ChatGPT, não código executável — `openai-skills/publish-video/SKILL.md` · `SKILL.md`
✗ Os arquivos MCP são só apontadores de URL para um servidor externo, sem implementação de servidor — `mcp.json` · `mcp.json`

### mvanhorn/agentcookie — descartar

- Código: 484 arquivos, 21 KB; linguagens: go 160 arq., ts 31 arq., tsx 19 arq., sh 7 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI unificada com subcomandos source/sink cuja configuração vive em ~/.config/agentcookie/ — `cmd/agentcookie/main.go` · `cli.Execute`
✓ Lê cookies do SQLite do Chrome descriptografando com a Safe Storage do Keychain (DeriveAESKey sobre SafeStoragePassword) e envia via POST cifrado com segredo compartilhado — `cmd/spike-source/main.go` · `ReadCookiesForHost`
✓ Recebe payload AES-GCM de cookies e reinsere no SQLite do Chrome local exigindo Chrome parado (file lock) — `cmd/spike-sink/main.go` · `WriteCookies`
✓ Injeta cookies num Chrome headless via Chrome DevTools Protocol (Network.SetCookies), tratando prefixo App-Bound, __Host-, SameSite e expiração em micros desde 1601 — `internal/cdp/setcookies.go` · `InjectCookies`
✓ Launcher macOS que faz spawn com responsibility_spawnattrs_setdisclaim para o filho responder pelas checagens de TCC e manter acesso ao perfil do Chrome e ao Keychain — `cmd/agentcookie-launcher/start_darwin.go` · `spawn_disclaimed`
✓ Suporte a Firefox/Gecko: leitura de cookies do perfil com tratamento de WAL e versões de esquema — `internal/gecko/read.go` · `read`
✓ Wizard de instalação que sela segredos num keystore próprio (master key + seal) e converge com o Keychain — `internal/keystore/seal.go` · `seal`
✓ Servidor HTTP embutido na CLI para o fluxo de pareamento/pull entre máquinas — `internal/cli/httpserver/httpserver.go` · `httpserver`

### mvnpm/mvnpm-claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 5 arquivos e nenhum byte de código em nenhuma linguagem de programação (trecho central: 'nenhum arquivo de código encontrado') — `README.md` · `mvnpm`
✓ Sem arquivo de licença no repositório — `README.md` · `mvnpm`
✗ Manifesto de plugin do Claude Code, não uma biblioteca ou serviço executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de registro do marketplace do Claude Code (publicação/distribuição de plugin) — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração de servidor MCP apenas como entrada declarativa para o cliente Claude, sem implementação — `.mcp.json` · `.mcp.json`
✗ Conteúdo é uma skill (markdown de instruções), não código — `skills/mvnpm/SKILL.md` · `SKILL.md`

### mvstepanek/nextjs-ecommerce-seo-skills — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório não contém nenhum arquivo de código executável (bytes de código: nenhuma); tudo é Markdown, JSON de esquema e arquivos de manifesto — `README.md` · `nextjs-ecommerce-seo-skills`
✓ Skills em formato Claude com SKILL.md apenas como texto instructivo, sem implementação — `skills/seo-structured-data/SKILL.md` · `seo-structured-data`
✓ Esquemas JSON-LD estáticos de SEO (breadcrumb, faq, organization, product), não lógica de agente — `skills/seo-structured-data/schemas/product.json` · `product`
✓ Definição de agente de auditoria SEO apenas como prompt em Markdown — `agents/seo-auditor.md` · `seo-auditor`
✗ Comandos slash definidos como instruções textuais, não ferramentas executáveis — `commands/seo-audit-page.md` · `seo-audit-page`
✗ Manifesto de plugin do Claude marketplace, sem integração com nada fora do ecossistema Claude/Next.js — `.claude-plugin/plugin.json` · `plugin.json`
✗ Instruções para GitHub Copilot por área (API, componentes, páginas), conteúdo tutorial — `.github/instructions/api.instructions.md` · `api.instructions.md`

### myeolinmalchi/mcp2cli — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém 18 arquivos, todos Markdown ou JSON de manifesto, sem nenhum arquivo de código — `README.md` · `mcp2cli`
✓ Comandos em Markdown para converter e gerar skill a partir de um MCP — `commands/generate-skill.md` · `generate-skill`
✓ Definição de agente apenas em Markdown (mcp-analyzer), sem implementação — `agents/mcp-analyzer.md` · `mcp-analyzer`
✗ Skills em Markdown para analisar servidores MCP com referências de classificação de padrões — `skills/mcp-analyze/SKILL.md` · `SKILL`
✗ Skill de geração de código com templates por camada (tier-1 a tier-3) só em documentação — `skills/mcp-codegen/SKILL.md` · `SKILL`
✗ Manifesto de plugin do Claude Code, sem lógica — `CLAUDE.md` · `CLAUDE`

### mykpono/ultimate-seo-geo — descartar

- Código: 453 arquivos, 116 KB; linguagens: py 161 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Bash que monta o layout de plugin do Claude Code copiando SKILL.md, referências e scripts para o diretório do plugin — `setup-plugin.sh` · `copy_unless_same`
✓ Verifica se crawlers de IA conseguem buscar uma página comparando respostas com user agent de navegador vs de crawler, detectando WAF/CDN — `scripts/ai_bot_access.py` · `check_access`
✓ Analisa logs de acesso (Apache/Nginx, JSON) contando visitas de crawlers de IA e verificando IPs contra faixas publicadas dos fornecedores — `scripts/ai_bot_logs.py` · `fetch_ip_ranges`
✓ Extrai conteúdo estruturado de artigos detectando CMS (Blogger, WordPress, Ghost) e sinais de JSON-LD — `scripts/article_seo.py` · `detect_cms`
✓ Analisa perfil de backlinks de CSV (Ahrefs, Moz, Semrush) com detecção de links tóxicos por padrões — `scripts/backlink_analyzer.py` · `normalize_backlinks`
✓ Detecta controles (botões, links, campos) sem nome acessível que agentes de navegação não conseguem operar — `scripts/agent_readability.py` · `analyze`
✓ Empacota SKILL.md e referências para upload em Custom GPT do ChatGPT — `chatgpt/copy-knowledge-files.sh` · `DEST`

### n0zom1z0/th04 — descartar

- Código: 1941 arquivos, 9 KB; linguagens: py 588 arq., cpp 350 arq., hpp 172 arq., h 15 arq., c 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo é código C++ de DOS para reconstruir o executável do jogo, com main() que inicializa vídeo, som e loop de gameplay — `src/main/core/main.cpp` · `gameplay_loop`
✓ Sistema de projéteis/círculos com entidades de tamanho fixo e atualização/render em precisão de pixel — `src/main/circle.cpp` · `circles_add_growing`
✓ Blocos de memória fixa para entidades customizadas por fase/boss com static_assert de tamanho — `src/main/custom.hpp` · `custom_entities`
✓ Programa residente em DOS (RES_HUMA.com) que cria segmento compartilhado de configuração — `src/zun/resident/main.cpp` · `cfg_init`
✓ Checagem de memória livre via chamadas DOS pascal — `src/zun/memchk/main.cpp` · `DOS_MAXFREE`
✗ Skills declaradas para agentes OpenAI são só arquivos YAML/Markdown de documentação, não código executável — `.agents/skills/th04-kb/SKILL.md` · `SKILL.md`
✗ Suíte de calibração/configuração para emuladores e oráculos de replay, não framework de agentes — `config/runtime.toml` · `runtime.toml`

### nagandla-sasidhar/slim-claude-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas JSON de plugin, LICENSE, .gitignore, README e um SKILL.md; nenhum arquivo de código fonte — `README.md` · `plugin.json`
✗ A seção de trechos centrais declara explicitamente 'nenhum arquivo de código encontrado' — `plugin.json` · `plugin.json`
✗ O único conteúdo além de metadados é uma definição de skill em Markdown em skills/slim/SKILL.md — `skills/slim/SKILL.md` · `SKILL.md`
✗ Licença MIT presente via arquivo LICENSE — `LICENSE` · `LICENSE`
✗ Estrutura de plugin do Claude (`.claude-plugin/plugin.json` + `plugin.json`) sem qualquer implementação — `.claude-plugin/plugin.json` · `plugin.json`

### nandhakishorm/travel-agent — descartar

- Código: 14 arquivos, 16 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente pydantic_ai com modelo fixo 'openai:gpt-4o' e ferramentas registradas por decorador — `agent/agent.py` · `Agent`
✓ Wrapper fino do cliente googlemaps para geocodificação — `agent/agent.py` · `geocode_address`
✓ Chamada HTTP direta à API de clima do Google com chave de variável de ambiente — `agent/agent.py` · `get_weather_forecast`
✓ Localização do usuário via ipinfo.io — `agent/agent.py` · `get_current_location`
✓ Busca web via LangChain GoogleSearchAPIWrapper — `agent/agent.py` · `search_web`
✓ Classe de fachada que roda o agente de forma síncrona e devolve mensagens de rastro como JSON — `agent/agent.py` · `TravelAgent`
✓ Arquivo de ferramentas marcado como obsoleto com funções legacy vazias — `agent/tools.py` · `register_tools`
✓ CLI mínima com argparse que só imprime a saída — `run_agent.py` · `TravelAgent`

### naorsabag/openhop — descartar

- Código: 176 arquivos, 48 KB; linguagens: ts 42 arq., tsx 13 arq., js 4 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI (commander) com comandos serve/push/list/patch e contrato de códigos de saída semânticos para chamadores de máquina — `packages/cli/src/index.ts` · `mapServerStatus`
✓ API Fastify que registra esquemas JSON compartilhados e Swagger, com bind padrão em loopback e CORS restrito a localhost — `packages/server/src/index.ts` · `startServer`
✓ Store de fluxos em disco (~/.openhop/flows) e semeadura de exemplos embutidos na inicialização — `packages/server/src/index.ts` · `FlowStore`
✓ Validação local de YAML do fluxo antes do push ao servidor — `packages/cli/src/index.ts` · `parseFlowYaml`
✓ Frontend React com canvas de fluxo, modal de edição lazy e hooks de polling/mutações contra a API — `packages/web/src/App.tsx` · `FlowCanvas`
✓ Hook de mutações de fluxo (criar/apagar) usado pela UI — `packages/web/src/App.tsx` · `useFlowMutations`
✓ Semeadura de fluxos de exemplo no store durante o bootstrap do servidor — `packages/server/src/index.ts` · `seedBundledExamples`

### nautilux2/linker — descartar

- Código: 12 arquivos, 52 KB; linguagens: js 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas a ideia de sincronizar estado de coordenação via arquivos/barramento para agentes sem rede é tangencial; o código em si (JS/Python, estado em memória, sem tenant, sem governança) não é reaproveitável no zylos em Rust.
- Já no plano: 34.3, F31 (coordenador de agentes/projetos), 32.10, 37.13

✓ Hub HTTP em Node com estado volátil em memória (mensagens, perguntas, contexto compartilhado) que perde tudo ao reiniciar — `index.js` · `startHost`
✓ Servidor MCP stdio em Python que expõe as mesmas ferramentas de mensagens via JSON-RPC — `linker.py` · `run_mcp`
✓ Descoberta de hosts por varredura fixa das portas 7700–7710 em localhost — `index.js` · `scan`
✓ Adaptador que sincroniza o estado do hub em arquivos JSON em ~/.linker/bus e processa chamadas de ferramenta por arquivos de fila out/in — `adapters/filewatch.js` · `syncSnapshots`
✓ Adaptador que expõe as ferramentas no formato de function calling da OpenAI e executa via HTTP para o hub — `adapters/openai.js` · `execute`
✓ Regras de coordenação impostas ao agente como texto de prompt (recv/pending/set/send) sem enforcement em código — `index.js` · `handleConnect`
✓ Corpo da requisição JSON parseado sem limite de tamanho nem autenticação, com servidor escutando em 0.0.0.0 — `index.js` · `startHost`

### ndjordjevic/pinrag — descartar

- Código: 154 arquivos, 68 KB; linguagens: py 64 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: as ideias de chunking por estrutura, busca com citações e descoberta de docs web (llms.txt/sitemap) já estão nos itens 22.3, 22.4, 22.7 e 34.6. O código é Python sobre LangChain e Chroma, stack que o zylos (Rust, sqlite-vec) não aproveitaria diretamente.
- Já no plano: F22 (22.1-22.8), F27A (27.2), 34.6

✓ Servidor MCP FastMCP com ferramentas de consulta e indexação de documentos via stdio ou HTTP — `src/pinrag/mcp/server.py` · `query_tool`
✓ Fatiamento com heurística de estrutura: detecta linhas de código C/assembly e linhas de tabela para preservar blocos — `src/pinrag/chunking/splitter.py` · `chunk_documents`
✓ Detecção de formato de fonte (GitHub, YouTube, PDF, Discord, web) a partir de caminho ou URL — `src/pinrag/core/format_detection.py` · `detect_source_format`
✓ Descoberta de páginas em sites de documentação via llms.txt, depois sitemap.xml, depois BFS limitado ao mesmo host — `src/pinrag/config.py` · `DEFAULT_WEB_PREFER_LLMS_TXT`
✓ Validação na inicialização que exige a chave de API do provedor de LLM configurado (openai, anthropic, openrouter, cerebras) — `src/pinrag/env_validation.py` · `require_api_keys_for_server`
✓ Recuperação opcional multi-query e rerank controladas por variáveis de ambiente — `src/pinrag/config.py` · `DEFAULT_USE_MULTI_QUERY`
✓ CLI typer que roda o servidor MCP stdio por padrão e comando para backfill de títulos de PDF — `src/pinrag/cli.py` · `_run_stdio`
✗ Armazenamento vetorial em Chroma com persistência em diretório e coleção única — `src/pinrag/vectorstore/chroma_client.py` · `get_persist_dir`

### ndjordjevic/pinrag-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore só contém manifesto de plugin, README, ícone SVG, licença e um SKILL.md, sem nenhum arquivo fonte executável — `README.md` · `pinrag-plugin`
✓ Definição de servidor MCP externo declarada em JSON de configuração, não implementada no repositório — `.mcp.json` · `mcpServers`
✓ Sumário de linguagens reporta 'nenhuma' byte de código, confirmando ausência de código real — `README.md` · `pinrag-plugin`
✓ Resumo explicitamente indica '(nenhum arquivo de código encontrado)' nos trechos centrais — `README.md` · `pinrag-plugin`
✗ Manifesto do plugin Claude com metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill em Markdown para instruir o Claude a usar o 'pinrag', sem implementação — `skills/use-pinrag/SKILL.md` · `SKILL.md`

### neondatabase/agent-skills — descartar

- Código: 366 arquivos, 74 KB; linguagens: mjs 10 arq., ts 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial; a ideia de skills com referências verificadas e conteúdo vendido com hash já está coberta pelos itens 32.9 e 35.4 do plano, e o formato de skills (37.12) não precisa do empacotamento da Neon.
- Já no plano: 37.12, 32.6, 32.9, 35.4

✓ Verificador que percorre o grafo de links a partir do SKILL.md e falha se houver referência quebrada ou markdown órfão não alcançável — `scripts/check-skill-references.mjs` · `checkSkill`
✓ Sincroniza skills da raiz para os plugins como cópias reais (rejeita symlinks) e compara árvores em modo --check — `scripts/sync-plugin-skills.mjs` · `compareSkill`
✓ Vendor de skills externas via git cat-file com sha256 registrado em source.json para reprovar edição manual — `scripts/sync-postgres-skills.mjs` · `contentHash`
✓ Gerador de arquivos de referência a partir dos docs do site, com cabeçalho de hash sha256 e verificação de âncoras — `scripts/sync-skill-docs.mjs` · `addHeader`
✓ Propaga a versão do package.json para todos os manifestos (plugin.json, marketplaces) via reescrita textual verificada — `scripts/sync-versions.mjs` · `versionPointers`
✓ Validador do pacote Agent Plugins v1.0.0: esquema do plugin.json, transportes MCP (stdio/sse/streamable-http) e regra de confinamento de caminho no plugin — `scripts/validate-agent-plugin.mjs` · `validateManifest`
✗ Harness de avaliação da skill de otimização de egress: ~141 diffs de execuções, rubrica e scripts TS de avaliação, não runtime de agente — `evals/neon-postgres-egress-optimizer/eval-run.ts` · `eval-rubric`

### neonpanel/claude-plugin — descartar

- Código: 250 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É conteúdo proprietário de domínio (ERP de e-commerce/Amazon), sem nenhum mecanismo de orquestração, execução ou infraestrutura que o plano do zylos não já cobre.
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código executável; a árvore inteira é composta de Markdown, JSON de manifesto e imagens PNG. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Pacote de skills de domínio financeiro/inventário do Neonpanel (contabilidade, previsão de vendas, reposição de estoque), não de infraestrutura de agentes. — `skills/sales-forecasting/SKILL.md` · `SKILL.md`
✗ Configuração de conectores MCP externos do produto Neonpanel, apenas apontando para serviços de terceiros. — `.mcp.json` · `.mcp.json`
✗ Skills repetem o mesmo conteúdo de referência copiado entre pastas (diagnóstico de lotes perdidos, brand pack, tools), caracterizando documentação estática, não mecanismo. — `skills/inventory-supply-chain/references/lost_batches_cogs_diagnosis.md` · `lost_batches_cogs_diagnosis.md`
✗ Knowledge base com ~150 artigos Markdown e imagens sobre o uso do produto Neonpanel (onboarding de dados, QuickBooks/Xero, FIFO/COGS). — `skills/onboarding-data-import/references/kb/1166-accounting-data-flow.md` · `1166-accounting-data-flow.md`
✗ Referências descrevem 'tools' do produto em prosa, sem implementação. — `skills/financial-planning/references/tools.md` · `tools.md`
✗ Manifest de marketplace para distribuição do plugin no Claude, sem lógica. — `.claude-plugin/marketplace.json` · `marketplace.json`

### netlify/context-and-tools — descartar

- Código: 520 arquivos, 43 KB; linguagens: ts 279 arq., mjs 11 arq., tsx 4 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre skills e integridade de plugins nos itens 37.12, 32.9 e 35.4, de forma independente)

✓ CLI em Node que instala/atualiza skills Netlify em diretórios por agente (.claude/skills, .agents/skills etc.), detectando o diretório do agente presente no projeto — `bin/netlify-skills.mjs` · `skillsDir`
✓ Build que espelha skills/ para o pacote agent-plugin conforme spec de plugins, copiando SKILL.md e references — `scripts/build-agent-plugin.sh` · `SKILLS_DIR`
✓ Script que converte SKILL.md em regras .mdc do Cursor extraindo frontmatter YAML e corpo — `scripts/build-cursor-rules.sh` · `convert_skill`
✓ Geração de manifest versionado com hash SHA-256 por arquivo e tree_hash derivado de tags git, com histórico por skill para detectar cópia desatualizada vs editada — `scripts/build-manifest.mjs` · `hashFiles`
✓ Build do site hospedado com releases reproduzíveis a partir de tags git, com guarda contra apagar diretórios não gerados por ele — `scripts/build-hosted.mjs` · `guardOutput`
✓ Cenários TS para o AI Gateway da Netlify apenas chamando APIs (chat anthropic/openai/gemini), sem implementação de gateway — `axis-scenarios/ai-gateway/anthropic-chat.ts` · `chat`
✓ Fixture de banco usando adapter drizzle do Netlify DB, código de aplicação de exemplo e não de infraestrutura — `axis-fixtures/drizzle-db/db/index.ts` · `drizzle`

### nexteralabs/ne-claude-plugins — descartar

- Código: 74 arquivos, 55 KB; linguagens: py 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 37.2 (instruções de projeto), 35.7/21.x (proteção de segredos já coberta pelo egress/zylos-vault)

✓ Validador de frontmatter YAML para arquivos de agent/skill/command em Markdown, usado só como CI do marketplace de plugins — `.github/scripts/validate-frontmatter.ts` · `validateAgent`
✓ Hook Python que bloqueia `git commit` com segredos detectados por regex, com válvula ALLOW_SECRET=1 — `plugins/secret-guard/hooks/check_secrets.py` · `check_for_secrets`
✓ Cliente Confluence Cloud em Python stdlib para criar/atualizar páginas e anexos do skill doc-writer — `plugins/doc-writer/skills/doc-writer/scripts/confluence.py` · `Client`
✓ Linter geométrico de arquivos .drawio que renderiza via CLI do draw.io e detecta sobreposições e cruzamentos de arestas — `plugins/drawio/skills/drawio/scripts/drawio_lint.py` · `seg_intersection`
✓ Skills já cobrem exatamente o que o F37.12 planeja (skills completas com carregamento progressivo e subagentes) — `plugins/skillforge/skills/skillforge/SKILL.md` · `SKILL.md`
✗ A maior parte do repositório são skills/agents em Markdown puro (prompts), sem código executável — `plugins/codesmith/skills/codesmith/SKILL.md` · `SKILL.md`

### nguyenthienthanh/aura-frog — descartar

- Código: 650 arquivos, 44 KB; linguagens: cjs 100 arq., sh 87 arq., py 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14/F37 (ganchos e laço do agente, 37.3) e F22 (memória/aprendizado, 32.6) já cobrem equivalentes; o repositório é plugin de Claude Code em JS, não implementação em Rust

✓ Hook que detecta correções do usuário e grava padrões aprendidos em cache JSON e arquivo markdown — `archon-os/hooks/auto-learn.cjs` · `isLearnableFeedback`
✓ Pacote é um plugin de Claude Code (arquivo de manifesto de marketplace, não código de runtime de agente) — `.claude-plugin/marketplace.json` · `plugin`
✓ Hooks são validados via scripts que rodam no pipeline, sem orquestração própria — `.github/workflows/validate.yml` · `on`
✓ Estado de sessão gerenciado por hook em CommonJS, dependente do ambiente do Claude Code — `archon-os/hooks/lib/session-state.cjs` · `session-state`
✓ Setup do Jest elimina variáveis de ambiente do host (AF_*/AURA_FROG_*) para testar hooks isoladamente — `jest.setup.cjs` · `process.env`
✓ Script utilitário de sincronização de versão entre arquivos de configuração — `scripts/sync-version.sh` · `update_json_version`
✓ Suite de testes cobre hooks individuais mas nenhum mecanismo de orquestração de agentes em Rust — `__tests__/hooks/dispatch.test.cjs` · `dispatch`
✓ Definições de agentes são apenas prompts em markdown, sem código executor — `archon-os/agents/lead.md` · `lead`

### nickjazz/trapic-plugin — descartar

- Código: 23 arquivos, 28 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (MCP completo), 37.2 (instruções em ZYLOS.md/AGENTS.md) e 37.3 (ganchos do laço do agente) já cobrem os mecanismos equivalentes

✓ Script de instalação apenas grava token em ~/.claude/settings.json e adiciona servidor MCP HTTP remoto em .mcp.json, apontando para https://mcp.trapic.ai/mcp — `scripts/install.sh` · `MCP_URL`
✓ Hook SessionStart injetado em .claude/settings.json apenas imprime um template textual mandando o modelo chamar trapic-recall — não há execução de código próprio — `scripts/recall.sh` · `sanitize`
✓ Seções injetadas em CLAUDE.md instruem o modelo a capturar conhecimento via chamadas trapic-create/trapic-search, todas resolvidas pelo servidor MCP remoto — `scripts/install.sh` · `PLUGIN_INSTALLED`
✓ Uninstall remove entradas de mcpServers, hook SessionStart e seções do CLAUDE.md com python3/jq-like edits, sem lógica de agente — `scripts/uninstall.sh` · `REMOVED_SKILLS`
✓ Configuração interativa de token tr_... com verificação de health via curl; nada além de setup — `scripts/setup.sh` · `TOKEN`
✓ Repositório não contém nenhum código Rust ou executável próprio: só 4 scripts sh, JSON de manifesto e SKILL.md em Markdown — `hooks/hooks.json` · `hooks`
✓ Skills são documentos de instruções (Markdown + tsv de taxonomia IAB), sem implementação — `skills/trapic-knowledge/SKILL.md` · `trapic-knowledge`

### nicobailon/visual-explainer — descartar

- Código: 99 arquivos, 52 KB; linguagens: mjs 19 arq., js 5 arq., sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio que expõe ferramentas de preparação e renderização de páginas HTML explicativas, escrevendo apenas em diretório de saída permitido — `plugins/visual-explainer/mcp/server.mjs` · `writeRenderedHtml`
✓ Esquemas zod das ferramentas MCP (prepare e render_html) com saída estruturada e status de abertura no navegador — `plugins/visual-explainer/mcp/server.mjs` · `prepareInputSchema`
✓ Renderizador determinístico de páginas que valida tags do kit e reporta figuras/fluxos/prosa — `plugins/visual-explainer/kit/render.mjs` · `renderPage`
✓ Carregador de modelos de máquina de estado que importa código do repositório sob teste e percorre estados/regras com limite de passos e timeout — `plugins/visual-explainer/kit/machine.mjs` · `loadModel`
✓ Avaliador determinístico de páginas HTML geradas (tokens, figuras por 100 palavras, checagem de overflow no navegador) — `eval/score.mjs` · `score`
✓ Testes de contrato do kit com fixtures de máquinas de estado comparadas contra expectativas gravadas — `scripts/check-machine.mjs` · `loadModel`
✓ Guarda de versão que exige igualdade de versão em todos os manifestos de plugin e na skill — `scripts/check-versions.mjs` · `readJson`
✓ Instalador que copia skill e comandos slash para o agente Pi — `install-pi.sh` · `SKILL_DIR`

### nicolasfmelo/masa-skill — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define comandos de prompt para auditar código, não implementação de auditoria — `commands/audit.md` · `audit`
✓ Comandos para explicar código, refatorar e criar features são instruções em Markdown, não ferramentas executáveis — `commands/refactor.md` · `refactor`
✓ Protocolo de execução de tarefas é texto de referência, sem lógica — `references/task-execution-protocol.md` · `protocol`
✓ Regras de linguagens documentadas em Markdown para Go, JavaScript e Python — `references/languages/go.md` · `go`
✗ Árvore de 19 arquivos é composta apenas de Markdown e JSON, com 0 bytes de código em nenhuma linguagem de programação — `SKILL.md` · `SKILL`
✗ Skill empacotada como plugin do Claude Code (.claude-plugin/marketplace.json), sem runtime próprio — `.claude-plugin/marketplace.json` · `marketplace`
✗ Licença MIT — `LICENSE` · `LICENSE`

### nicolasse/ctx — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes são apenas documentos de prompt em Markdown (contract-reviewer, feature-implementer, feature-modifier) — `agents/feature-implementer.md` · `feature-implementer`
✗ Repositório sem nenhum arquivo de código (0 bytes de código, nenhum trecho central); a árvore contém apenas .md e .json — `README.md` · `nenhum símbolo de código aparece no trecho`
✗ É um plugin de marketplace do Claude, definido por manifestos JSON, não por código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são instruções textuais em SKILL.md (add-feature, add-index, add-use-case, export, init, map-engineering, map-implementation, map-product, modify-feature, pull-repos, review-features, update) — `skills/add-feature/SKILL.md` · `SKILL.md`
✗ Documentação de uso apenas em CLAUDE.md, sem implementação — `CLAUDE.md` · `nenhum`

### nikhilreddy3888/public-api-toolkit — descartar

- Código: 59 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada. As skills são texto descritivo de endpoints públicos para outros harnesses; o zylos já tem seu próprio formato de skills (37.12) e ferramenta HTTP/OpenAPI (28.7/28.8), sem nada a importar daqui.
- Já no plano: não

✓ O único código do repositório é um site estático com troca de abas, FAQ e botão de copiar, sem lógica de agentes ou chamadas de API — `site/script.js` · `switchTab`
✓ Instruções para agentes de código (AGENTS.md, CLAUDE.md, GEMINI.md) são arquivos de texto, não implementação — `AGENTS.md` · `AGENTS.md`
✓ Deploy do site via GitHub Pages, confirmando que o artefato é documental — `.github/workflows/pages.yml` · `pages.yml`
✗ O repositório é essencialmente documentação: 55 arquivos SKILL.md descrevendo APIs públicas (clima, cripto, tradução etc.) e nenhum executor ou runtime — `skills/weather/SKILL.md` · `skills/weather/SKILL.md`
✗ Empacotado como plugin para plataformas de agentes de terceiros (Claude/OpenClaw), apenas metadados de integração, não código — `openclaw.plugin.json` · `openclaw.plugin.json`
✗ Pacote npm só para distribuição do plugin, sem dependências de runtime de agente — `package.json` · `package.json`

### nikodem-wrona/repo-recap — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills em Markdown já são cobertas genericamente por 37.12/F33, mas não há nada aqui para assimilar)

✓ A árvore não contém nenhum arquivo de código (Rust, JS, etc.); bytes de linguagens: nenhuma — `README.md` · `README`
✓ O 'agente' é um prompt em Markdown, não código executável — `agents/recap-agent.md` · `recap-agent`
✓ Documentos de plano e especificação, sem implementação — `docs/superpowers/plans/2026-04-08-recap-plugin.md` · `recap-plugin`
✗ Plugin empacotado como plugin do Claude, não biblioteca Rust — `.claude-plugin/plugin.json` · `plugin`
✗ Skill definida só em Markdown — `skills/recap/SKILL.md` · `SKILL`
✗ Especificação de enriquecimento de PR do GitHub sem código — `docs/superpowers/specs/2026-04-08-gh-pr-enrichment-design.md` · `gh-pr-enrichment`
✗ Arquivo de privacidade, sem lógica — `PRIVACY.md` · `PRIVACY`
✗ Licença MIT apenas — `LICENSE` · `LICENSE`

### nikolasdehor/visual-eyes — descartar

- Código: 42 arquivos, 14 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instala uma skill do Claude Code copiando SKILL.md e scripts para ~/.claude/skills, detectando instalação local, via git clone ou download curl, e verifica/instala Playwright Chromium — `install.sh` · `SKILL_DIR`
✓ Captura screenshot de uma URL via CLI do Playwright com viewport e timeout configuráveis — `skills/visual-eyes/scripts/screenshot.sh` · `VIEWPORT`
✓ Compara duas imagens PNG com pixelmatch e pngjs via Node embutido, gerando imagem de diff e porcentagem de pixels alterados — `skills/visual-eyes/scripts/compare.sh` · `pixelmatch`
✓ Comparações aceitam modo informativo ou portão de regressão em CI com --fail-on-diff e limite --max-diff-percent, com aritmética decimal exata via BigInt — `skills/visual-eyes/scripts/compare.sh` · `FAIL_ON_DIFF`
✓ Validação de entrada antes de instalar dependências: arquivos existentes, threshold 0..1, diff não pode sobrescrever entradas (detecção por dev/ino) — `skills/visual-eyes/scripts/compare.sh` · `error`
✓ Desinstalação interativa que remove apenas o diretório da skill — `uninstall.sh` · `SKILL_DIR`
✗ Repositório é essencialmente docs/marketing (mkdocs, posts de blog/linkedin/x) mais 4 scripts shell; só ~14 KB de código — `README.md` · `README`

### nimbleway/agent-skills — descartar

- Código: 258 arquivos, 87 KB; linguagens: py 27 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de mecânico: as skills são conteúdo de domínio GTM/web acoplado à API do Nimble e o Python é apenas avaliação/CI de empacotamento. No máximo, a ideia de avaliação de roteamento baseada em skill e o portão de regressão com baseline inspiram itens já existentes (22.6, 34.2, 37.12).
- Já no plano: 37.12 (skills completas), 34.2 (rastro vira regressão), 22.6 (conjunto de avaliação) já cobrem as ideias aproveitáveis

✓ Suites de avaliação em Python rodam os prompts de produção contra os backends do CLI claude e codex, com portão de regressão contra baseline — `evals/evals/suites/web_expert/__main__.py` · `check_regression_gate`
✓ Script CI valida manifestos de plugin para vários marketplaces, incluindo esquema portátil de MCP (stdio, streamable-http, sse) — `scripts/check-plugin-manifests.py` · `PORTABLE_TRANSPORT_PERMITTED`
✓ Script de shell valida a estrutura da árvore de habilidades: cada SKILL.md deve ser filho imediato de skills/, com frontmatter e limites de descrição — `scripts/check-plugin-structure.sh` · `check-plugin-structure.sh`
✓ Avaliação de roteamento lê o texto de roteamento diretamente do SKILL.md e pede a um CLI de assistente que classifique a capacidade escolhida (EXTRACT/SEARCH/WSA/MAP/CRAWL) — `scripts/run-routing-eval.py` · `routing_text`
✓ Script sincroniza arquivos de referência compartilhados em _shared/ para o diretório references/ de cada habilidade — `scripts/sync-shared.sh` · `sync-shared.sh`
✓ Script de release afirma a paridade de versão entre todos os manifests, o badge do README e o frontmatter da habilidade antes de criar a tag — `scripts/tag-release.sh` · `report`
✗ A maioria do repositório é composta por habilidades em Markdown (account-deep-research, seo-intel, kyc-screening etc.) com prompts de agente em JSON, sem motor de execução próprio — `skills/account-deep-research/SKILL.md` · `SKILL.md`

### ninihen1/power-automate-mcp-skills — descartar

- Código: 94 arquivos, 48 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão VS Code que instala 9 skills (Markdown) no diretório ~/.claude/skills/ com controle de versão por arquivo de carimbo — `vscode-extension-claude/lib/skills-installer.js` · `installSkillsIfNeeded`
✓ Escreve e remove entradas de servidores MCP (tipo http, header x-api-key) no arquivo ~/.claude.json do Claude Code — `vscode-extension-claude/lib/config-writer.js` · `addConnection`
✓ Ponte que espelha conexões MCP e skills do VS Code para a config do GitHub Copilot CLI (~/.copilot/mcp-config.json e ~/.copilot/skills/) — `vscode-extension/lib/copilot-cli-bridge.js` · `upsertServer`
✓ Sonda de saúde do servidor MCP: envia requisição JSON-RPC 'initialize' com timeout curto (3 s) antes de gravar a config, para não travar o handshake do CLI — `vscode-extension/lib/copilot-cli-bridge.js` · `probeServer`
✓ Registra provedor de definições de servidores MCP no Copilot Chat do VS Code, injetando a chave de API do SecretStorage no header x-api-key — `vscode-extension/extension.js` · `resolveMcpServerDefinition`
✓ Detecção do binário 'copilot' caminhando pelo PATH com candidatos específicos do Windows (.cmd/.exe/.bat) — `vscode-extension/lib/copilot-cli-bridge.js` · `isCopilotCliInstalled`
✓ Script de build que copia skills de ../skills/ para dentro da extensão antes do empacotamento, validando presença de SKILL.md — `vscode-extension-claude/sync-skills.js` · `copyDirSync`
✗ Todo o resto do repositório é conteúdo documental (skills e referências em Markdown para Power Automate/Power Apps), não código de execução de agentes — `skills/power-automate-mcp/references/tool-reference.md` · `SKILL.md`

### nirvaan05/bleu-plugin — descartar

- Código: 106 arquivos, 23 KB; linguagens: py 13 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: o conceito de circuit breaker de reflexão (bloquear nó ou sessão após N rejeições do revisor) dialoga com 32.2/37.17, e o linter diferencial com raio de explosão lembra o 34.1. Não há código Rust nem mecanismo concreto que o plano não cubra de forma mais robusta.
- Já no plano: 32.2, 34.1, 37.17 (parciais)

✓ Hooks bash adaptam eventos do Claude Code (SessionStart, FileChanged, SubagentStop) chamando um harness Python determinístico — `.claude/hooks/on-file-changed.sh` · `harness.py --hook file_changed`
✓ Circuit breaker conta rejeições por proposta e bloqueia nó ou congela tudo (partial isolation vs global hard stop) após 2 rejeições — `scripts/bleu/circuit_breaker.py` · `update_session_blocked`
✓ Validador de DAG de action points com ordenação determinística de Kahn e detecção de ciclo por DFS — `scripts/bleu/dag_validator.py` · `DAGValidator`
✓ Auto-commit de blueprint/ no Stop/SubagentStop com proteção contra loop (stop_hook_active) — `.claude/hooks/git-autocommit.sh` · `stop_hook_active`
✓ Estado persistido em JSON atomicamente (contadores, grafo, sessão) — `scripts/bleu/state_manager.py` · `StateManager`
✗ Linter diferencial calcula raio de explosão via fechamento transitivo de dependências reversas no grafo do blueprint — `scripts/bleu/diff_linter.py` · `DiffLinter.calculate_blast_radius`
✗ Engine de grafo varre arquivos Markdown, extrai arestas de seções '## Depends on' e links @blueprint/ com hash SHA-256 por nó — `scripts/bleu/graph_engine.py` · `GraphEngine.scan`

### multi-agent/open-multi-agent — indisponível

repositório inexistente ou privado

### nexusfeed/nexusfeed-mcp — indisponível

repositório inexistente ou privado
