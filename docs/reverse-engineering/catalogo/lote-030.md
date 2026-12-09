# Catálogo — lote 030

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 12 · descartar 38 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [mameta29/jpyc-skill](https://github.com/mameta29/jpyc-skill) | garimpar | Servidor MCP real e funcional (TypeScript) de compra com pagamento x402/EIP-3009, com teto de gasto aprovado em código e teste E2E em staging — mecanismo concreto de compra por agente com orçamento que o plano só esboça em 35.2/32.15. |
| 2 | [marcelocaporale/codex-agent-mem](https://github.com/marcelocaporale/codex-agent-mem) | garimpar | Código Python real e testado (129 arquivos) com dois mecanismos concretos que complementam F22/F34.20: empacotamento de contexto com orçamento tipado (micro/normal/full) e relatório de saúde da memória (duplicatas, contradições, itens obsoletos). |
| 3 | [marcelopaniza/mempenny](https://github.com/marcelopaniza/mempenny) | garimpar | Código real de higiene de memória (sharding por teto, verificação de conservação, migração determinística) em bash/TS, mas para arquivos Markdown de hosts externos, não algo embutível direto no zylos |
| 4 | [marcfargas/tramp](https://github.com/marcfargas/tramp) | garimpar | MCP server real em Go com transporte remoto SSH/Docker, pool de conexões com health check e redirecionamento de portas — mecanismo concreto, mas em Go e fora do escopo direto do plano |
| 5 | [martybonacci/specswarm](https://github.com/martybonacci/specswarm) | garimpar | Código bash real e bem testado (202 arquivos, 70 scripts sh) com mecanismos concretos de governança e execução autônoma, mas acoplado ao Claude Code (claude --print, hooks, statusline) e sem nada em Rust; vale garimpar padrões, não código. |
| 6 | [mattsears/rails-cto](https://github.com/mattsears/rails-cto) | garimpar | Mecanismo concreto e pequeno de hooks bash que bloqueia escrita de arquivos e conclusão de turno até skills obrigatórias serem carregadas — ideia reaproveitável para o laço de ganchos do zylos, apesar de o restante ser só Markdown de skills Rails. |
| 7 | [mattstein111/claude-code-mqtt](https://github.com/mattstein111/claude-code-mqtt) | garimpar | Canal MQTT como servidor MCP para sessões do Claude Code, com barramento de mensagens entre agentes (admitido/vigia/mudo) e request/reply com correlation_id — mecanismo concreto e reaproveitável para coordenação multiagente que o plano não cobre explicitamente. |
| 8 | [mbwsims/claude-universe](https://github.com/mbwsims/claude-universe) | garimpar | Coleção real de servidores MCP (TypeScript) com analisadores determinísticos de código, segurança, testes e histórico git — mecanismos concretos e testados que o plano não cobre como ferramentas de análise de qualidade. |
| 9 | [mcgluut/gstack](https://github.com/mcgluut/gstack) | garimpar | Harness de habilidades estilo Claude Code em TypeScript/Bun com daemon de navegador persistente e segurança por canário/ref de acessibilidade; o plano cobre a maior parte (F37, 32.14, 34.24), mas tem mecanismos de segurança de conteúdo e registro multi-hospedeiro que valem extração pontual. |
| 10 | [mcpware/claude-code-organizer](https://github.com/mcpware/claude-code-organizer) | garimpar | Código real (JS/Node, não Rust) com mecanismos concretos e reaproveitáveis — distilação de sessão retomável, reparo por fingerprint com transação reversível e migração de skills entre harnesses — mas o núcleo é um organizador de config do Claude Code, tangencial ao zylos. |
| 11 | [mcpworks-technologies-inc/mcpworks-api](https://github.com/mcpworks-technologies-inc/mcpworks-api) | garimpar | SaaS Python de agentes com mecanismos concretos e verificáveis no código (orçamento de contexto, canário de injeção, limites por tier, chaves MCP com escopo de namespace) que valem como referência de design, embora o código em si não seja reutilizável no zylos Rust. |
| 12 | [medvertical/claude-records](https://github.com/medvertical/claude-records) | garimpar | Plugin mjs/JS de validação FHIR, fora do escopo do zylos, mas traz um harness real e testável de E2E de agentes via CLI headless (Claude Code/Codex) com asserções sobre transcrições stream-json e auditoria de allow-list de ferramentas — mecanismo aproveitável, não a funcionalidade clínica. |
| 13 | [mackwic/colored](https://github.com/mackwic/colored) | descartar | Biblioteca utilitária de cores ANSI para terminal, sem qualquer relação com agentes, orquestração ou os mecanismos do zylos. |
| 14 | [magicpathai/agent-skills](https://github.com/magicpathai/agent-skills) | descartar | Não há código real: 14 arquivos, zero bytes de código, apenas Markdown, JSON de marketplace e um PNG de marca; é um pacote de skills/documentação para o serviço Magicpath, sem mecanismo reaproveitável. |
| 15 | [mahmoudjahanshahi/task-pilot](https://github.com/mahmoudjahanshahi/task-pilot) | descartar | Demo tutorial em Python com Semantic Kernel: pipeline linear de 3 prompts (limpar, resumir, extrair tarefas) sem orquestração, governança, persistência nem código reaproveitável ao plano. |
| 16 | [maiconpavi/claude-code-mac-notify](https://github.com/maiconpavi/claude-code-mac-notify) | descartar | Shell script único de notificação do macOS para o Claude Code; sem Rust, sem mecanismo reaproveitável, e notificações/proatividade já são cobertas pelo plano. |
| 17 | [maj0rr/laravel-ai-starter](https://github.com/maj0rr/laravel-ai-starter) | descartar | Não há código real: nenhum byte de código, sem licença; é só documentação e templates de skills para scaffolding Laravel/Claude, sem mecanismo executável aproveitável. |
| 18 | [makeplane/plane-claude-plugin](https://github.com/makeplane/plane-claude-plugin) | descartar | Repositório sem nenhum código: só 4 arquivos de configuração/docs (plugin.json, .mcp.json, README, .gitignore), 0 bytes de código e sem licença. |
| 19 | [managelm/claude-extension](https://github.com/managelm/claude-extension) | descartar | Sem nenhum código real: só metadados de plugin Claude (.claude-plugin), .mcp.json e três SKILL.md em Markdown — nada executável para julgar ou reaproveitar. |
| 20 | [mapbox/mapbox-agent-skills](https://github.com/mapbox/mapbox-agent-skills) | descartar | É um pacote de skills em Markdown da Mapbox (guia para SDKs de mapas) com scripts JS de empacotamento/validação/eval; não há orquestração de agentes nem código reaproveitável ao núcleo Rust do zylos. |
| 21 | [marak/colors.js](https://github.com/marak/colors.js) | descartar | Biblioteca JavaScript de cores ANSI para terminal, sem relação com agentes, orquestração ou qualquer mecânica do zylos. |
| 22 | [marazii/research-co-pilot](https://github.com/marazii/research-co-pilot) | descartar | É um pacote de prompts/skills em Markdown para o Claude (agentes, comandos e SKILL.md) sem nenhum código funcional reaproveitável; o único script é empacotamento de zips. |
| 23 | [marcfargas/claude-odoo-connect](https://github.com/marcfargas/claude-odoo-connect) | descartar | Repositório sem nenhum código executável: são apenas arquivos Markdown de documentação/skill para Odoo (37 arquivos, 0 bytes de código, nenhuma linguagem detectada). |
| 24 | [marcfargas/claude-odoo-dev](https://github.com/marcfargas/claude-odoo-dev) | descartar | Repositório sem nenhum código executável (0 bytes de código): é só documentação Markdown de skills/agentes para desenvolvimento Odoo com Claude, nada reaproveitável ao zylos. |
| 25 | [marfoerst/the-pragmatic-pm](https://github.com/marfoerst/the-pragmatic-pm) | descartar | Coleção de skills/personas em Markdown para product management (Claude Code plugin), sem código real além de um hook shell de 390 bytes; nada reaproveitável para o zylos. |
| 26 | [marian2js/opengoat](https://github.com/marian2js/opengoat) | descartar | Projeto TypeScript/Node de agentes com Tauri, não Rust; mecanismos (sidecar, canais Telegram/WhatsApp, ACP, CLI de agentes) já cobertos pelo plano em fases equivalentes. |
| 27 | [mark1ian/skyvern-skills](https://github.com/mark1ian/skyvern-skills) | descartar | Não há código real: é só um pacote de plugin/skill do Claude em Markdown e JSON, sem nenhuma linha de código executável. |
| 28 | [mark7766/ai-coding-ok](https://github.com/mark7766/ai-coding-ok) | descartar | É um pacote de templates/prompts markdown (em chinês) para Claude Code/Copilot/Cursor/Codex com scripts de instalação e verificação; não há biblioteca ou mecanismo de código reaproveitável, e o que ele cobre (instruções de projeto, skills, memória de agente) já está no plano. |
| 29 | [markiv25/claude-antimem](https://github.com/markiv25/claude-antimem) | descartar | Sem código real: 0 bytes, nenhum arquivo de código, só Markdown e JSON de marketplace (plugin de skills Claude) |
| 30 | [markswendsen-code/mcp-doordash](https://github.com/markswendsen-code/mcp-doordash) | descartar | Servidor MCP de domínio específico (pedidos no DoorDash) com automação de navegador frágil, scraping de texto, sem licença e sem mecanismo reaproveitável além do padrão SDK MCP que o plano já cobre. |
| 31 | [markswendsen-code/mcp-instacart](https://github.com/markswendsen-code/mcp-instacart) | descartar | Servidor MCP TypeScript de nicho de compras (Instacart) via automação de navegador; mecanismo é Playwright/patchright scraping de DOM específico de um site, sem nada reaproveitável ao zylos, sem licença e fora do plano. |
| 32 | [markswendsen-code/mcp-opentable](https://github.com/markswendsen-code/mcp-opentable) | descartar | Servidor MCP TypeScript de nicho (reservas no OpenTable via Playwright) sem licença, sem mecanismo genérico que o plano já não cubra melhor. |
| 33 | [marylin/buildloud](https://github.com/marylin/buildloud) | descartar | CLI JavaScript de diário/journal de sessões do Claude Code (hooks, notas em Markdown, dedup por fingerprint) sem nenhum mecanismo reaproveitável para o Rust do zylos. |
| 34 | [marzun9620/fsd-skill](https://github.com/marzun9620/fsd-skill) | descartar | Sem nenhum código: só 5 arquivos de metadata e um SKILL.md de prompt (plugin Claude), nada em Rust nem mecanismo executável. |
| 35 | [masterfermin02/laravel-agent-skill](https://github.com/masterfermin02/laravel-agent-skill) | descartar | Pacote Laravel/PHP de skills em Markdown com instalador vendor:publish; nada de código Rust de agentes nem mecanismo reaproveitável ao zylos. |
| 36 | [masthead-data/for-agents](https://github.com/masthead-data/for-agents) | descartar | Repositório só de empacotamento/validação de manifests e skills em Markdown para plugins de CLIs de agentes (Claude, Antigravity, Codex); sem motor, sem código reaproveitável ao núcleo Rust do zylos. |
| 37 | [matej-marjanovic/claude-seo](https://github.com/matej-marjanovic/claude-seo) | descartar | Coleção de skills/agents em Markdown para SEO no Claude Code, com scripts Python auxiliares; nada de orquestração de agentes reutilizável para o zylos. |
| 38 | [mathpluscode/bibtidy](https://github.com/mathpluscode/bibtidy) | descartar | Ferramentas Python para limpeza/validação de arquivos BibTeX via API CrossRef; código real mas domínio (bibliografia acadêmica) sem relação com o zylos e nada mecanicamente reaproveitável que o plano não cubra. |
| 39 | [mattlane66/planning-skills-for-agents-and-humans](https://github.com/mattlane66/planning-skills-for-agents-and-humans) | descartar | Repositório de método de planejamento humano-agente (prompts/skills em Markdown, comandos slash e site de docs); o pouco de código real é um servidor MCP que só serve textos de skills, um site estático e um visualizador de diagramas — nada de mecanismo de orquestração de agentes reaproveitável pelo zylos. |
| 40 | [mattnowdev/thinking-partner](https://github.com/mattnowdev/thinking-partner) | descartar | Sem código real: 7 arquivos, nenhum byte de código; é só um plugin/skill de prompts (Markdown e JSON) para o Claude, nada executável nem reaproveitável ao projeto Rust. |
| 41 | [maxencemeloni/claude-code-agent-smith](https://github.com/maxencemeloni/claude-code-agent-smith) | descartar | Não há código real: 38 arquivos todos em Markdown/JSON de configuração, bytes de código nenhuma; é só documentação e templates de prompts do Claude Code. |
| 42 | [maxencemeloni/claude-code-prompt-smith](https://github.com/maxencemeloni/claude-code-prompt-smith) | descartar | Sem código real: 26 arquivos, todos Markdown/config, nenhum byte de código em nenhuma linguagem — é só um pacote de prompts para o Claude Code. |
| 43 | [maxgda/spec-ark](https://github.com/maxgda/spec-ark) | descartar | Repositório de plugin Claude Code/Codex em Markdown e pequenos scripts Python auxiliares; sem código Rust nem mecanismo reaproveitável ao zylos. |
| 44 | [maximilianozurita/makedoc](https://github.com/maximilianozurita/makedoc) | descartar | Repositório sem nenhum código: apenas 5 arquivos de documentação/configuração de plugin Claude (JSON e Markdown), sem licença e sem mecanismo implementado. |
| 45 | [maxirodr/bug-fixing-autoreport](https://github.com/maxirodr/bug-fixing-autoreport) | descartar | Templates de reporte de bugs (Laravel/Node/frontend) para plugin do Claude; nada de agentes Rust, orquestração ou mecanismo reaproveitável ao zylos. |
| 46 | [mayurbhavsar/claude-cost-tracker-plugin](https://github.com/mayurbhavsar/claude-cost-tracker-plugin) | descartar | Rastreador de custo de tokens do Claude Code em TypeScript/Next.js, domínio e stack fora do escopo do zylos; nada de mecanismo novo para agentes. |
| 47 | [mayurpise/draft](https://github.com/mayurpise/draft) | descartar | Coleção de Markdowns de skills/metodologia e scripts de validação shell/CLI de instalação — sem runtime de agentes em Rust nem mecanismo reaproveitável que o plano do zylos não cubra. |
| 48 | [mblando9988/tdd-evolutionary-loop](https://github.com/mblando9988/tdd-evolutionary-loop) | descartar | Não há código real: 6 arquivos, 0 bytes de código, apenas Markdown e plugin.json (prompts/skill de TDD para Claude) |
| 49 | [mboss37/claude-launchpad](https://github.com/mboss37/claude-launchpad) | descartar | CLI TypeScript (não Rust) que pontifica, corrige e avalia configurações do Claude Code/Cursor e um servidor MCP de memória; mecanismos sólidos mas quase tudo já coberto pelo plano e em linguagem que o zylos não reaproveita diretamente. |
| 50 | [mdiener21/skills](https://github.com/mdiener21/skills) | descartar | Repositório só de Markdown (prompts/templates de skills para Claude/Gemini), sem nenhuma linha de código executável; nada reaproveitável para o zylos. |

## Detalhe por repositório

### mameta29/jpyc-skill — garimpar

- Código: 28 arquivos, 30 KB; linguagens: ts 7 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de teto de gasto aprovado em código (max_amount_atomic recusando assinar acima do orçamento) e o fluxo x402 de duas etapas servem de referência para o item 35.2 (gasto contabilizado) e o cartão de uso único (32.15). O formato da Skill com instruções de segurança no prompt da ferramenta (confirmar preço antes de assinar) também é aproveitável. É TypeScript pequeno e específico de JPYC, então vale como referência, não como dependência.
- Já no plano: 35.2, 32.15 (gasto aprovado/cartão de uso único cobrem a intenção, mas não o protocolo x402/EIP-3009); F27A cobre MCP servidor genérico

✓ Registra nove ferramentas MCP (list_shops, purchase_cart, purchase_product etc.) em um Server do SDK oficial com transporte stdio e validação zod antes do handler — `mcp-servers/jpyc-ec-purchase/src/server.ts` · `buildEcPurchaseServer`
✓ Fluxo de compra em duas etapas: POST sem PAYMENT-SIGNATURE captura o desafio 402 com reservation_id e PAYMENT-REQUIRED, depois POST com a assinatura liquida o pedido — `mcp-servers/jpyc-ec-purchase/src/client.ts` · `requestX402Challenge`
✓ Assina EIP-3009 TransferWithAuthorization com nonce aleatório e janela validAfter/validBefore, montando o cabeçalho PAYMENT-SIGNATURE — `mcp-servers/jpyc-ec-purchase/src/x402.ts` · `signAndBuildPayload`
✓ Ferramenta de compra aceita max_amount_atomic e recusa assinar se o desafio do servidor pedir mais que o teto — gasto aprovado em código — `mcp-servers/jpyc-ec-purchase/src/tools.ts` · `purchaseCartInput`
✓ Injeta assinante e URL da API por ToolDeps resolvidos do ambiente (BUYER_PRIVATE_KEY, EC_API_URL), separando transporte de lógica — `mcp-servers/jpyc-ec-purchase/src/tools.ts` · `defaultDeps`
✓ Cliente HTTP próprio com timeout via AbortController e descrição honesta de deprecação do endpoint single-product — `mcp-servers/jpyc-ec-purchase/src/client.ts` · `EcClient`
✓ Teste E2E manual contra staging que cria pedido real e transmite transação real na testnet Polygon Amoy — `mcp-servers/jpyc-ec-purchase/scripts/e2e-staging.mjs` · `purchase_cart`

### marcelocaporale/codex-agent-mem — garimpar

- Código: 129 arquivos, 227 KB; linguagens: py 30 arq., sh 1 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os dois mecanismos reaproveitáveis são o empacotamento de contexto com orçamentos tipados e escolha automática (refina os itens 35.8 e 25.2 do plano) e o relatório de saúde da memória com detecção de duplicatas/contradições/itens obsoletos (refina F22 e 34.20, memória em três camadas). A checagem de fechamento por evidência complementa o item 32.3 (juiz de objetivo por evidência). O resto (hook do Codex, MCP stdio em Python, UI Jinja2) não serve: o zylos já tem servidor MCP próprio em Rust (F27A) e memória local em SQLite (F22).
- Já no plano: F22 (22.1-22.8), 34.20, 35.8, 32.3, 25.2; o servidor MCP duplica F27A (27.1-27.5)

✓ Servidor MCP via stdio com perfis de ferramentas (minimal/standard/full) e modo read-only que filtra ferramentas mutantes, gerando snippet pronto para config.toml do Codex — `src/codex_agent_mem/bootstrap_codex.py` · `build_codex_toml_snippet`
✓ Empacotador de contexto com três orçamentos (micro/normal/full), escolha automática pelo volume de trabalho aberto e métricas de compressão de tokens — `src/codex_agent_mem/context_pack.py` · `build_context_pack`
✓ Checagem de fechamento que bloqueia encerrar tarefa com pendências, bloqueadores, DoD incompleto ou sem evidência, detectando divergência entre claim de conclusão e estado real — `src/codex_agent_mem/closure_control.py` · `build_completion_check`
✓ Relatório de saúde da memória com pontuação 0-100 que detecta duplicatas, contradições (pendente vs. concluído) e itens obsoletos por idade — `src/codex_agent_mem/health.py` · `build_health_report`
✓ Motor de busca de observações com higiene de recuperação: dedupe, prioridade por tipo de item, escopo por projeto/sessão e filtragem de ruído de prompt — `src/codex_agent_mem/db.py` · `CodexAgentMemStore`
✓ Ingestão de eventos de fim de turno do Codex (notify hook) normalizada para envelope genérico com identidade de projeto derivada do cwd — `src/codex_agent_mem/codex_notify.py` · `codex_notify_to_generic`
✓ API FastAPI local com rotas de brief, context-pack, operational-state, snapshots com criação e restauração — `src/codex_agent_mem/api.py` · `create_app`
✓ Guarda de escopo e relatório de mudanças recentes derivados do estado operacional — `src/codex_agent_mem/scope_control.py` · `build_scope_guard`

### marcelopaniza/mempenny — garimpar

- Código: 96 arquivos, 75 KB; linguagens: sh 6 arq., ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de teto de tamanho com shards congelados, verificação de conservação (nada é descartado sem prova byte a byte) e a taxonomia charter/pending/worklog/decisions podem informar o F22 (memória) e o item 34.20 (memória em três camadas). A disciplina de 'verificar antes de apagar' e o gate de conservação servem como padrão para qualquer curadoria/compactação de memória no zylos. O código em si (bash para ~/.claude e plugins opencode) não é reutilizável diretamente.
- Já no plano: F22 (22.1–22.8), 34.20 (memória em três camadas) e 35.8 (contexto em 3 camadas) já cobrem a memória e a compactação; o ângulo de arquivos Markdown com shards não está coberto, mas é periférico

✓ Script de shard-roll que rola períodos fechados (ano→mês→dia) em shards congelados para manter um arquivo de log sob um teto de bytes, com gate de conservação de bytes — `hooks/shard-roll.sh` · `range_bytes`
✓ Fallback de divisão preservando conteúdo: o arquivo vira INDEX e os itens viram PAGES, com três estratégias mecânicas (DATE, SUBJECT-INDEX, PROSE-PEEL) e recusa em arquivo sem estrutura — `hooks/auto-split.sh` · `is_even_fence_prefix`
✓ Migração determinística sem LLM no caminho do conteúdo: lê um plano JSON e realoca arquivos verbatim (cat) em arquivos de tópico, com commit atômico e índice novo estagiado — `hooks/migrate-move.sh` · `topics_present`
✓ Hook de início de sessão multi-host (claude/gemini/codex) que decide por agenda diária/semanal/única se um 'nap' de limpeza de memória é devido, com estado por hash de diretório — `hooks/nap-check.sh` · `DIR_HASH`
✓ Backup do diretório de memória com manifest SHA-256 e permissões reforçadas (dirs 700, files 600) como ferramenta custom do opencode — `.opencode/plugins/mempenny-apply.ts` · `MemPennyApply`
✓ Camada de validação de caminhos portada para TS: regex C1 de caminho absoluto, recusa de symlink (F-M2) e slug de projeto compatível com Claude Code — `.opencode/plugins/_paths.ts` · `safeAbsPath`
✓ Fixtures de teste para casos de conflito, dedupe de 3 vias, merge de 2 vias e não-clusterização entre tipos, com scripts de smoke/autosplit/napcheck — `tests/run-smoke.sh` · `run-smoke`

### marcfargas/tramp — garimpar

- Código: 46 arquivos, 33 KB; linguagens: go 16 arq., sh 1 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: O padrão de 'alvo remoto com pool de conexões, health check e ferramentas MCP que espelham ferramentas locais (bash/read/edit) apontando para SSH/Docker complementaria o F27A (servidor MCP) e o F17 (executores Docker/WSL) como referência de design, incluindo o recurso de contexto que informa ao agente a fronteira local/remoto. O redirecionamento de portas SSH e a escapagem segura por shell (bash/pwsh) também servem ao F17. Não é portável diretamente (é Go, não Rust), então serve como referência de mecanismo, não como dependência.
- Já no plano: 27.1, 27.2, 27A (servidor MCP completo), 17.2 (Docker/Podman), 17.6 (WSL2)

✓ Servidor MCP sobre stdio com ferramentas target_add/target_switch/target_remove/target_list/target_status registradas no SDK oficial de MCP em Go — `internal/mcp/server.go` · `NewServer`
✓ Pool de conexões com cache, health check, remoção por conexão insalubre e canal de deduplicação de conexões em andamento — `internal/pool/pool.go` · `Pool`
✓ Ferramentas MCP bash/read/write/edit/glob/grep/ls executadas em alvo remoto via transporte abstrato, com suporte a pwsh e bash — `internal/mcp/tools_remote.go` · `RemoteBash`
✓ Redirecionamento de portas via túnel SSH com registro de entradas ativas (ForwardEntry) e proteção por mutex — `internal/mcp/tools_forward.go` · `ForwardPort`
✓ Transporte por SSH e Docker com testes de integração docker-compose e testes unitários por driver de shell — `internal/transport/ssh.go` · `SSHTransport`
✓ Escapagem segura de argumentos para bash com lista branca de caracteres e rejeição de bytes nulos — `internal/shell/bash.go` · `BashDriver`
✓ Recurso MCP dinâmico tramp://context que injeta no contexto do agente o alvo ativo e a fronteira de rede local/remoto — `internal/mcp/resource.go` · `registerContextResource`
✓ Gerenciador de alvos com configuração mesclada global (.claude/tramp.json no home) e por projeto, com persistência opcional — `internal/target/manager.go` · `Manager`

### martybonacci/specswarm — garimpar

- Código: 202 arquivos, 76 KB; linguagens: sh 70 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três padrões reaproveitáveis: (1) o DSL de leis com ledger monotônico decrescente e provas auto-verificadoras cabe na governança do F14/politicas.toml do 32.8; (2) a classificação de resultado por estado da árvore com resume limitado informa o laço do zylos cuidando dos próprios PRs (37.1); (3) as checagens determinísticas de preflight com saída JSON para CI servem de modelo para o 34.5 (investigador de CI). O código em si é bash acoplado ao Claude Code, então é inspiração de desenho, não dependência.
- Já no plano: Parcialmente: 37.1 (laço de PRs), 37.3 (ganchos do laço do agente), 32.8 (política declarativa com testes), 34.5 (investigador de CI), 20.1/20.2 (daemon/supervisor); o DSL de leis com ledger e provas e as checagens de preflight de spec não estão cobertos

✓ DSL declarativa de 'leis' de repositório em blocos ```law (forbid/require/command) com ledger que só encolhe e provas plantadas que rodam antes de cada checagem para detectar regra que parou de pegar — `plugins/ss/lib/laws/run.sh` · `offenders`
✓ Runner autônomo noturno que encadeia preflight→implement→verify→retrospective via `claude --print`, com lock de PID, timeout de parede, classificação por estado da árvore (commits + arquivos sujos) e uma tentativa limitada de resume nomeando o modo de falha — `plugins/ss/lib/overnight/run.sh` · `classify_current`
✓ Orquestrador de 7 checagens determinísticas de preflight (version-currency, memory-coverage, spec-section-existence, heading-fidelity, assumptions-provenance, etc.) com saída --json e códigos 0/1/2 para CI — `plugins/ss/lib/preflight/run.sh` · `find_feature_dir`
✓ Daemon watchdog de laço de fundo que roda ciclo de checagem com teto de 60s por ciclo (fallback quando não há GNU timeout) e desligamento limpo em SIGTERM removendo o PID file — `plugins/ss/lib/watchdog/run.sh` · `cleanup`
✓ Segmento de statusline que detecta trabalho vivo por flock nos locks de build e por ancestralidade de processos em /proc filtrando shells que fazem snapshot da ferramenta — `plugins/ss-status/statusline/segment.sh` · `session_shells`
✓ Checagens de preflight isoladas por verificação, ex. verificação de fonte de suposições do spec — `plugins/ss/lib/preflight/checks/assumptions-provenance.sh` · `STATUS`
✓ Instalador idempotente e reversível que preserva a configuração existente do usuário e restaura exatamente o estado anterior no uninstall — `plugins/ss-status/lib/install.sh` · `saved-statusline.json`
✓ Ferramentas de orquestração multiagente em markdown (orquestador, roteador de tarefas, simulador de dry-run), não código executável — `plugins/ss/agents/orchestrator.md` · `orchestrator`

### mattsears/rails-cto — garimpar

- Código: 28 arquivos, 5 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de 'gate por tipo de arquivo' (PreToolUse que bloqueia escrever *_test.rs, etc., sem a skill carregada) e o 'stop hook' que impede encerrar o turno sem as verificações exigidas encaixam nos ganchos do laço do agente (37.3) e no carregamento progressivo de skills (37.12), como semântica de política no 32.8. É shell pequeno (3 scripts, 5 KB); nada de Rust para copiar diretamente.
- Já no plano: 37.3, 37.12, 32.8 (semelhanças cobertas); o detalhe de gate por convenção de arquivo não está itemizado

✓ PreToolUse hook que lê JSON da ferramenta, extrai file_path e decide skills exigidas por convenção de nome de arquivo (ex.: *_test.rb exige minitest) — `scripts/check-skill-conventions.sh` · `required_skills`
✓ Bloqueia a ação emitindo decisão em JSON quando a skill não foi carregada na sessão — `scripts/check-skill-conventions.sh` · `decision\":\"block`
✓ Stop hook que impede encerrar o turno se arquivos de código mudaram sem rodar as gates de QA, segurança e análise estática — `scripts/check-qa-before-stop.sh` · `missing`
✓ Gates condicionais: exigir segurança só quando .rb/.erb mudaram e análise estática só quando .rb mudou — `scripts/check-qa-before-stop.sh` · `security_pattern`
✓ Marcação de sessão por arquivo em /tmp usando PPID como proxy de sessão quando a skill é invocada — `scripts/mark-skill-loaded.sh` · `claude-${skill}-loaded-${PPID}`
✓ Verificação de skills ausentes comparando marcadores por skill antes de liberar a escrita — `scripts/check-skill-conventions.sh` · `marker`
✓ Detecção de mudanças em código via git diff/ls-files para decidir se há gate a aplicar — `scripts/check-qa-before-stop.sh` · `changes`

### mattstein111/claude-code-mqtt — garimpar

- Código: 19 arquivos, 30 KB; linguagens: js 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de canal de mensagens (admitido/vigia/mudo) com buffer sob demanda e request/reply correlacionado seria útil como meio de coordenação entre bots do zylos e como integração com IoT/domótica via MQTT, possivelmente como um transporte/ferramenta do servidor MCP (F27A) ou gatilho de evento (34.12). O modelo pull de contexto também se encaixa na meta de eficiência de tokens (25.2).
- Já no plano: parcial: F27A/F27B (servidor MCP, agentes como ferramentas), 34.12 (gatilhos por evento inclui webhook, não MQTT), 25.2 (eficiência de tokens); canal MQTT entre sessões em si não está coberto

✓ Servidor MCP em TypeScript que faz ponte entre tópicos MQTT e sessões do Claude Code, com três camadas de mensagens: admitidas (em tempo real no contexto), vigiadas (buffer para leitura sob demanda) e mudas (descartadas) — `server.ts` · `Server`
✓ Ferramenta request envia mensagem a outra sessão e espera resposta correlacionada (request/reply com correlation_id e timeout), com rastreamento de pendências em mapa — `server.ts` · `PendingRequest`
✓ Configuração persistente por sessão em JSON (~/.claude/channels/mqtt/sessions/<nome>.json) com listas admitted/muted/watched, idade máxima e teto de mensagens por tópico do buffer — `server.ts` · `SessionConfig`
✓ Buffer de mensagens por tópico com Map, aplicando teto por tópico e expiração por idade antes de inserir — `server.ts` · `bufferMessage`
✓ Casamento de padrões com curingas MQTT (+ para um nível, # para vários) sobre remetente e tópico, para decidir admitir/mutar/observar — `server.ts` · `matchesPattern`
✓ Ferramentas MCP expostas: reply/publish (com retain e modo raw sem envelope JSON, para IoT), request, inbox, admit, mute, watch, config e subscribe/unsubscribe — `server.ts` · `ListToolsRequestSchema`
✓ Nome da sessão sanitizado contra path traversal e configuração carregada de arquivo .env com validação de chave — `server.ts` · `SESSION_NAME`
✓ Transporte stdio do MCP com capacidade experimental 'claude/channel' e instruções embutidas no prompt descrevendo o fluxo de mensagens — `server.ts` · `StdioServerTransport`
✗ Teste automatizado presente no repositório — `server.test.ts` · `server.test.ts`

### mbwsims/claude-universe — garimpar

- Código: 201 arquivos, 32 KB; linguagens: ts 63 arq., mjs 6 arq., py 4 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Os servidores MCP (alignkit, lenskit, shieldkit, testkit, timewarp) poderiam ser servidores MCP externos que o zylos consome via 27.16/37.16, e as ideias de lint de instruções (ZYLOS.md do 37.2) e scan de segredos/superfície de ataque complementam o F26. Os algoritmos de grafo de dependências e detecção de camadas são reutilizáveis como referência para inteligência de código (37.18). Não há nada em Rust nem runtime de agente — é ferramenta de análise, não orquestração.
- Já no plano: 27.16, 37.16, 37.2, 37.18, 26.1 cobrem parcialmente; os analisadores de qualidade/instruções não têm item dedicado

✓ Servidor MCP com três ferramentas (lint, check, status) que analisa arquivos de instrução (CLAUDE.md, .claude/rules, skills) e roda diagnósticos VAGUE, CONFLICT, REDUNDANT, ORDERING — `mcp/alignkit/src/mcp/server.ts` · `McpServer`
✓ Analisador de grafo de dependências que detecta dependências circulares, arquivos hub/leaf e violações de camadas com classificação de confiança — `mcp/lenskit/src/analyzers/graph.ts` · `detectLayerViolation`
✓ Scanner de segurança determinístico para injeção SQL, segredos hardcoded, funções perigosas, CORS mal configurado e autenticação ausente — `mcp/shieldkit/src/mcp/server.ts` · `shieldkit_scan`
✓ Analisador de qualidade de testes: asserções rasas, lacunas de cobertura de erros, saúde de mocks e mapeamento de arquivos-fonte sem teste — `mcp/testkit/src/mcp/server.ts` · `testkit_map`
✓ Análise de histórico git com classificação de commits (feature/fix/refactor) e projeções de crescimento/churn por arquivo — `mcp/timewarp/src/analyzers/trends.ts` · `analyzeTrends`
✓ Resolução de imports que trata aliases de tsconfig, extensões JS/TS, CommonJS e imports Python — `mcp/lenskit/src/analyzers/graph.ts` · `resolveImport`
✓ Validação de caminho rejeitando traversal ('..' e '/'), aplicada em todas as ferramentas de arquivo — `mcp/lenskit/src/mcp/server.ts` · `validateFilePath`
✓ Descoberta compartilhada de arquivos-fonte e utilitários git reusados por todos os kits, com testes — `mcp/shared/discovery.ts` · `discoverSourceFiles`

### mcgluut/gstack — garimpar

- Código: 589 arquivos, 196 KB; linguagens: ts 141 arq., sh 11 arq., js 5 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação para itens já planejados: a marcação de conteúdo não confiável com canário (32.1), a árvore de acessibilidade com refs @e1 e fixture de injeção (34.24), o navegador com cookies importados e bloqueio por domínio (32.14) e as instruções por hospedeiro/agente externo (37.2, 27.9). O padrão de arquivo de estado + health check + lockfile do daemon é reutilizável no F20.
- Já no plano: 32.1, 32.14, 34.24, 37.2, 27.9, F20

✓ Registro de múltiplos hospedeiros (claude, codex, cursor, opencode etc.) com resolução por apelido e tipo Host derivado das configs, usado para gerar docs de skills para cada agente externo — `hosts/index.ts` · `ALL_HOST_CONFIGS`
✓ CLI que gerencia daemon persistente de Chromium: arquivo de estado JSON com pid/porta/token, health check HTTP, lockfile exclusivo anti-TOCTOU e reinício por divergência de versão do binário — `browse/src/cli.ts` · `ensureServer`
✓ Servidor HTTP do navegador com lista branca de comandos por superfície (local vs túnel ngrok), separação física de portas e registro de tokens com escopo, domínio e taxa — `browse/src/server.ts` · `TUNNEL_COMMANDS`
✓ Segurança de conteúdo de página: envolve conteúdo não confiável, injeta canário e marca elementos ocultos para detectar injeção de prompt — `browse/src/server.ts` · `wrapUntrustedPageContent`
✓ Roteador de modelo no chat lateral que escolhe modelo rápido para ações e modelo forte para análise, por classificação regex da mensagem — `browse/src/server.ts` · `pickSidebarModel`
✓ Extração da linguagem visual de mockups aprovados via visão (JSON estruturado) gravada em DESIGN.md como restrição para gerações futuras — `design/src/memory.ts` · `extractDesignLanguage`
✓ Pipeline markdown→PDF com aba dedicada do navegador, paginate com Paged.js, contraste de código de saída e limpeza em finally — `make-pdf/src/orchestrator.ts` · `ProgressReporter`
✓ Catálogo de resolvedores que monta arquivos de skill compostos por blocos gerados (preamble, review, testing, design) em vez de texto estático — `scripts/resolvers/index.ts` · `RESOLVERS`

### mcpware/claude-code-organizer — garimpar

- Código: 222 arquivos, 313 KB; linguagens: py 45 arq., mjs 32 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O distilador de sessão retomável e o mapa de contexto efetivo por escopo (sombreamento de skills/comandos globais por projeto) complementam os itens 37.6 e 37.12; o padrão de transação reversível com fingerprint e rollback serve de referência para reparos seguros no cockpit. O resto (organizar config de terceiros, métricas anônimas, agendamento) não serve.
- Já no plano: Parcialmente: 37.6 (compactação de contexto), 37.12 (skills), 18.4 (backup/restauração) e 34.19 (protocolo de sessão longa) cobrem partes; o reparo reversível por fingerprint não está coberto

✓ CLI com três modos: dashboard HTTP, servidor MCP via stdio e destilação de sessão, com instalação automática de skill `/cco` em `~/.claude/skills` — `bin/cli.mjs` · `isMcpMode`
✓ Distilador que cria cópias retomáveis menores de sessão com backup exato, índice de tool-results e estatísticas de redução — `src/session-distiller.mjs` · `distillSession`
✓ Reparo controlado: só artefatos byte-idênticos no mesmo escopo são elegíveis; fingerprint SHA-256 recursivo rejeita symlinks e falha fechada — `src/control-plane-operations.mjs` · `fingerprintPath`
✓ Transações reversíveis de arquivo (arquivar/copy) com manifest.json, rollback inverso e undo disponível — `src/control-plane-operations.mjs` · `rollbackOperations`
✓ Migração de bundles SKILL.md entre Claude Code, Codex CLI e OpenCode com preview de conflitos e verificação de fingerprint antes de aplicar — `src/control-plane-operations.mjs` · `previewSkillMigration`
✓ Servidor HTTP local com CSP restritiva, checagem de loopback + Sec-Fetch-Site/Origin, limite de corpo e serialização de escrita por arquivo — `src/server.mjs` · `isTrustedLocalRequest`
✓ Mapa de contexto por escopo: resolve hierarquia user/projeto/ancestral, detecta sombreamento e conflitos e estima tokens de contexto — `src/control-plane.mjs` · `buildContextMap`
✓ Backup de configuração em repo git privado com agendamento systemd (Linux) ou launchd (macOS) — `src/backup-scheduler.mjs` · `installSystemd`

### mcpworks-technologies-inc/mcpworks-api — garimpar

- Código: 693 arquivos, 125 KB; linguagens: py 261 arq., sh 25 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco do código (Python/FastAPI/Postgres, SaaS multi-tenant na nuvem), mas os desenhos servem de referência: orçamento de contexto com níveis antes de cada turno, canário no prompt para detectar vazamento, limites de iteração/token/tempo por tier e chaves de API com escopo de namespace. Também há sandbox nsjail com seccomp/cgroups em deploy/nsjail como comparação para o F17.
- Já no plano: parcialmente: F14 (governança e limites no laço), 14.3 (egress), 35.8 (contexto em 3 camadas), F27 (servidor/cliente MCP), F16 (isolamento por tenant) e F17 (sandbox) já cobrem a maior parte; canário de injeção aproxima-se do 14.7 e trust_score não tem equivalente direto

✓ Laço de orquestração (gatilho → IA → ferramentas) com limites por tier (iterações, tokens, segundos, chamadas) e resultado com limites_consumed/limits_configured — `src/mcpworks_api/tasks/orchestrator.py` · `run_orchestration`
✓ Injeção de canário secreto no prompt de sistema para detectar vazamento/tamper em saídas de ferramenta — `src/mcpworks_api/tasks/orchestrator.py` · `canary_token`
✓ Estimador de orçamento de contexto com níveis (orange/red) antes de cada iteração do agente — `src/mcpworks_api/tasks/orchestrator.py` · `estimate_context_budget`
✓ Roteador MCP JSON-RPC com autenticação por chave de API com hash, prefixo e escopo restrito a namespace — `src/mcpworks_api/mcp/router.py` · `check_namespace_scope`
✓ Modelo de agente com trust_score, tool_tier, orchestration_limits, heartbeat e réplicas persistidos — `src/mcpworks_api/models/agent.py` · `Agent`
✓ Modos de orquestração declarados (direct, reason_first, run_then_reason, procedure) como campo do agente — `src/mcpworks_api/models/agent.py` · `ORCHESTRATION_MODES`
✓ Esquemas de entrada com validação de tiers de ferramenta (execute_only, standard, builder, admin) e política de falha de agendamento — `src/mcpworks_api/schemas/agent.py` · `CreateAgentRequest`
✓ Conjunto de servidores MCP por agente com tipos de transporte validados (sse, streamable_http, stdio) e teto de 10 servidores — `src/mcpworks_api/schemas/agent.py` · `McpServerConfig`

### medvertical/claude-records — garimpar

- Código: 121 arquivos, 37 KB; linguagens: mjs 33 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de E2E em duas camadas (estágio estrutural sempre + live opt-in via variável de ambiente) com asserções sobre transcrições stream-json e sonda de Write pode inspirar os testes do laço do agente e do modo 'zylos -p' (F37.20, F13.8). O contrato versionado de resultado de ferramenta com checksum de corpus reforça o item 35.1 (recibos de execução) e o 34.2 (falha vira teste de regressão). A funcionalidade FHIR em si não serve.
- Já no plano: 34.2, 35.1, 37.20 e F13.8 cobrem parte (testes de regressão, recibos, caos, modo sem tela); o harness de E2E de agente externo com allow-list auditada não tem item dedicado (aproxima-se de 27.28 e 34.5)

✓ E2E em duas camadas (staged/live) que roda o CLI do Claude Code headless com --plugin-dir e valida por asserções: allow-list exata de 5 ferramentas, skill declarada e referências resolvendo em disco, validação estrita do plugin — `plugins/records/scripts/claude-e2e.mjs` · `AUDITED_TOOLS`
✓ Camada live que lê eventos stream-json do CLI e verifica se a ferramenta Write foi sondada sem pousar em disco e se todas as ferramentas usadas ficaram dentro da allow-list auditada — `plugins/records/scripts/claude-e2e.mjs` · `toolsUsed`
✓ Evals de prompts que rodam cenários de regressão (gate de consentimento de URL, roteamento incorreto de JSON genérico) contra transcrições reais do agente — `plugins/records/scripts/eval-prompts.mjs` · `runScenario`
✓ Evals determinísticos com snapshots estáveis versionados por schemaVersion para detector, mapper, redator e validador estrutural — `plugins/records/scripts/eval-fixtures.mjs` · `stableDetection`
✓ Corpus fixado por checksum SHA-256 com contrato de capacidade v2 (schemaVersion/tool/capabilities) exigido em cada resultado de ferramenta — `plugins/records/scripts/eval-ig-corpus.mjs` · `runJsonProcess`
✓ Cheque de release que impede drift de versão entre manifestos e exige tag git e arquivo de resultado de eval para cada versão liberada — `plugins/records/scripts/release-check.mjs` · `TAG_EXEMPT`
✓ Runner genérico de subprocessos com timeout usado por todos os scripts de E2E e eval — `plugins/records/skills/fhir-validation/scripts/lib/process-runner.mjs` · `runProcess`
✓ Redator de PHI com verificação de vazamento em eval (confere que o nome do paciente não aparece na saída) — `plugins/records/skills/fhir-validation/scripts/redact-fhir-summary.mjs` · `redact-fhir-summary`

### mackwic/colored — descartar

- Código: 29 arquivos, 80 KB; linguagens: rs 7 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Trait Colorize adiciona cores e estilos a strings via métodos encadeáveis retornando ColoredString — `src/lib.rs` · `Colorize`
✓ Struct ColoredString guarda texto, cor de frente, cor de fundo e estilo — `src/lib.rs` · `ColoredString`
✓ Enum Color cobre 16 cores ANSI, AnsiColor(u8) e TrueColor com conversão para códigos de escape — `src/color.rs` · `to_fg_str`
✓ TrueColor sem suporte do terminal cai para o palette ANSI mais próximo via distância euclidiana — `src/color.rs` · `closest_color_euclidean`
✓ Controle de colorização lê NO_COLOR/CLICOLOR/CLICOLOR_FORCE e checa tty, com override manual — `src/control.rs` · `ShouldColorize`
✓ Habilita processamento ANSI no Windows 10 via SetConsoleMode com ENABLE_VIRTUAL_TERMINAL_PROCESSING — `src/control.rs` · `set_virtual_terminal`
✓ Style é um bitmask u8 com operadores bitwise para combinar estilos como negrito e sublinhado — `src/style.rs` · `Styles`
✓ Cores hexadecimais (#rgb e #rrggbb) são parseadas para TrueColor — `src/color.rs` · `parse_hex`

### magicpathai/agent-skills — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. São instruções em prosa para usar um serviço SaaS fechado de design-para-código; não traz código, protocolo nem implementação que o zylos possa assimilar. No máximo, o formato de SKILL.md já é coberto pelo item 37.12.
- Já no plano: não

✓ O conteúdo útil é uma única skill documental chamada magicpath, com SKILL.md e três referências em Markdown — `skills/magicpath/SKILL.md` · `SKILL.md`
✗ O repositório não contém nenhum arquivo de código executável (bytes de código: nenhuma; nenhum trecho de código encontrado) — `README.md` · `README.md`
✗ É um plugin empacotado para várias ferramentas de agente (Claude, Codex, Cursor), só com manifests de marketplace e plugin — `.claude-plugin/plugin.json` · `plugin.json`
✗ As referências são manuais de CLI e guias de uso do serviço externo Magicpath (CLI, designs em código local, navegadores embutidos, repositórios) — `skills/magicpath/references/cli-reference.md` · `cli-reference.md`
✗ Não há arquivo de licença no repositório — `.gitignore` · `.gitignore`

### mahmoudjahanshahi/task-pilot — descartar

- Código: 12 arquivos, 9 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline sequencial de três estágios LLM (limpeza por regex, resumo, extração de tarefas) retornando dict com cleaned/summary/tasks — `pipeline.py` · `run_task_pilot_pipeline`
✓ Limpeza de texto é puramente regex local: remove timestamps, palavras de preenchimento e normaliza pontuação — `agents/cleaner.py` · `CleanerPlugin`
✓ Agente extrator é apenas um ChatCompletionAgent com instruções de prompt em texto para listar tarefas no formato '- Task - Owner - Due Date' — `agents/extractor.py` · `create_extractor`
✓ Agente resumidor é só instruções de prompt fixadas para produzir 3-5 bullets preservando pronomes — `agents/summarizer.py` · `create_summarizer`
✓ Script de exemplo CLI que monta um Kernel do Semantic Kernel com AzureChatCompletion e invoca os três agentes — `main.py` · `main`
✓ Web app FastAPI mínimo que recebe texto por formulário e renderiza o resultado do pipeline em template Jinja2 — `app/main.py` · `form_post`
✓ Nenhum estado persistente, fila, aprovação, sandbox, MCP ou coordenação multiagente real: só chamadas encadeadas de chat completion — `app/main.py` · `run_task_pilot_pipeline`

### maiconpavi/claude-code-mac-notify — descartar

- Código: 11 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: apenas confirma a utilidade de notificações clicáveis por sessão (bandeja/toast) e o padrão de título de sessão resolvido do transcript, que o F19/F31 já planejam de forma mais ampla.
- Já no plano: F19 (bandeja/desktop), F31.6 (presença e resumo quando fora), 35.5 (check-ins proativos); notificações do SO não são lacuna do plano

✓ Script bash que mostra notificação no Notification Center do macOS com terminal-notifier, com fallback para osascript — `scripts/notify.sh` · `terminal-notifier`
✓ Filtra o evento de subagente concluído para não incomodar o usuário (notification_type agent_completed) — `scripts/notify.sh` · `agent_completed`
✓ Lê payload JSON via stdin com jq extraindo cwd, session_id e transcript_path — `scripts/notify.sh` · `session_id`
✓ Deriva o caminho do transcript no formato ~/.claude/projects/<cwd-sanitizado>/<session>.jsonl quando não informado — `scripts/notify.sh` · `transcript`
✓ Resolve o subtítulo da notificação por cascata: customTitle, primeira mensagem do usuário no JSONL, slug e por fim basename do cwd — `scripts/notify.sh` · `customTitle`
✓ Deep-link de clique abre o app do Claude via -activate com identificador com.anthropic.claudefordesktop, agrupado por sessão — `scripts/notify.sh` · `com.anthropic.claudefordesktop`
✗ É um plugin do Claude Code com manifesto e hooks configurados, não código de agente — `.claude-plugin/plugin.json` · `plugin.json`

### maj0rr/laravel-ai-starter — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável (0 KB de código, nenhuma linguagem detectada) — `README.md` · `Laravel AI Starter`
✓ A skill 'new-laravel-project' é documentação instrutiva, não código — `skills/new-laravel-project/SKILL.md` · `new-laravel-project`
✓ Referência de integração OpenAI é guia textual para projetos Laravel, sem implementação — `skills/new-laravel-project/references/feature-openai.md` · `OpenAI`
✓ Página de privacidade é conteúdo estático, sem lógica — `PRIVACY.md` · `privacy`
✗ Estrutura é um plugin Claude (.claude-plugin) cujo conteúdo é só um manifest — `.claude-plugin/plugin.json` · `plugin`
✗ Templates de diretrizes são regras de estilo em texto para geração de código Laravel — `skills/new-laravel-project/templates/guidelines/code-style.md` · `code-style`
✗ Demais arquivos são apenas templates Markdown de documentação e guidelines (deployment, naming, testing, routing, filament, cashier) — `skills/new-laravel-project/templates/documentation/deployment-laravel-cloud.md` · `deployment`

### makeplane/plane-claude-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 4 arquivos, todos configuração ou documentação, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin`
✓ Não há código-fonte em nenhuma linguagem (bytes de código: nenhuma), logo não há símbolos reais para citar — `README.md` · `makeplane/plane-claude-plugin`
✗ Configuração de servidor MCP presente apenas como manifest, sem implementação cliente ou servidor — `.mcp.json` · `mcpServers`
✗ Sem arquivo de licença no repositório — `.gitignore`

### managelm/claude-extension — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. No máximo as skills em Markdown poderiam inspirar texto de troubleshooting, mas o plano já cobre diagnóstico (17.8, 27.14) e skills (37.12) com mecanismos próprios.
- Já no plano: não

✓ O repositório é um plugin do Claude Code empacotado para o marketplace, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✓ Lista de servidores MCP declarada apenas como configuração JSON, sem cliente ou servidor MCP implementado — `.mcp.json` · `mcpServers`
✓ Skill 'manage-servers' é só documentação em Markdown sem código de suporte — `skills/manage-servers/SKILL.md` · `manage-servers`
✓ Skill 'setup' é documentação pura, sem scripts ou fontes referenciados na árvore — `skills/setup/SKILL.md` · `setup`
✓ Skill 'troubleshoot' idem, apenas instruções em Markdown — `skills/troubleshoot/SKILL.md` · `troubleshoot`
✗ Metadados de catálogo do marketplace, sem lógica — `.claude-plugin/marketplace.json` · `marketplace`
✗ Nenhum arquivo Rust/JS/Python na árvore; bytes de código reportados como 'nenhuma' — `CHANGELOG.md` · `CHANGELOG`

### mapbox/mapbox-agent-skills — descartar

- Código: 296 arquivos, 43 KB; linguagens: js 6 arq., kt 2 arq., swift 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Só inspiração pontual no formato de skills (frontmatter com nome/descrição, evals por skill, validador de integridade e empacotamento), que o plano já cobre de forma mais completa (37.12 skills completas, 32.9 integridade SHA-256). Não há mecanismo de orquestração, MCP, sandbox ou memória para reaproveitar.
- Já no plano: 37.12 (skills completas), 32.9 (integridade de plugins/skills), 34.8 (skill gerada de CLI), F37

✓ O repositório é majoritariamente conteúdo: ~40 skills em Markdown (SKILL.md + references/), sem motor de agentes em código — `skills/README.md` · `SKILL.md`
✓ Script que valida cada skill: frontmatter YAML com name/description, mínimo de 3 evals, referências existentes e limite de 500 linhas por SKILL.md — `scripts/validate-skills.js` · `parseFrontmatter`
✓ Script que monta o pacote do plugin copiando skills/ e .mcp.json para plugins/mapbox e limpando o destino antes — `scripts/build-plugin.js` · `main`
✓ Validador de manifest do plugin: exige semver estrito, URLs https, cor de marca #RRGGBB e política do marketplace — `scripts/validate-plugin.js` · `validateManifest`
✓ Runner de eval que mede o delta de PASS/FAIL entre resposta com e sem a skill como prompt de sistema (alvo de +20pp) — `scripts/run-evals.js` · `gradeExpectation`
✓ Eval com juiz por LLM: escala 0-3 (FULL/PARTIAL/MINIMAL/MISS), pool de concorrência e comparação com baseline.json em diff — `scripts/eval.js` · `buildDiffReport`
✓ Demo iOS de mapa é app SwiftUI exemplo, sem relação com agentes — `demos/ios-demo/MapboxIOSDemo/ContentView.swift` · `ContentView`

### marak/colors.js — descartar

- Código: 31 arquivos, 18 KB; linguagens: js 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera estilos ANSI abrindo/fechando códigos de escape por nome de cor a partir de uma tabela de códigos — `lib/styles.js` · `codes`
✓ Aplica estilos aninhados a strings, tratando quebras de linha para reabrir/fechar o estilo — `lib/colors.js` · `applyStyle`
✓ Detecta suporte a cor do terminal e permite habilitar/desabilitar via colors.enable/colors.disable — `lib/colors.js` · `supportsColor`
✓ Estende String.prototype com getters de estilo ('foo'.red) com lista negra de propriedades nativas — `lib/extendStringPrototype.js` · `addProperty`
✓ Modo seguro sem mutação de prototype, exposto por colors/safe — `safe.js` · `safe`
✓ Remove códigos ANSI de uma string com expressão regular — `lib/colors.js` · `stripColors`
✓ Sequenciadores decorativos como rainbow/zebra/random aplicam um mapa por letra — `lib/colors.js` · `sequencer`
✓ Ponto de entrada contém código de teste/debug ativo com laço infinito de console.log — `lib/index.js` · `am`

### marazii/research-co-pilot — descartar

- Código: 139 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável do repositório é um shell script que zipeia cada pasta de skills/ para dist/, sem lógica de agente — `scripts/build-zips.sh` · `SKILLS_DIR`
✓ Os 'agentes' são definições em Markdown, não código — `agents/source-finder.md` · `source-finder`
✓ Os exemplos são entradas/saídas de demonstração em Markdown; o único Python é exemplo de dado de análise — `examples/data-analysis/analysis.py` · `analysis`
✓ CI apenas valida/empacota conteúdo, sem testes de runtime — `.github/workflows/validate.yml` · `validate`
✗ Os comandos slash são documentos Markdown de instruções, não implementações — `commands/lit-review.md` · `lit-review`
✗ O plugin é um pacote para marketplace do Claude, definido por JSON de metadados — `.claude-plugin/plugin.json` · `plugin`
✗ As skills são guias de método de pesquisa (revisão de literatura, peer review, etc.) em texto puro — `skills/literature-review/SKILL.md` · `SKILL`

### marcfargas/claude-odoo-connect — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos de documentação Markdown e configuração, sem nenhum arquivo fonte (.rs, .py, .js etc.) — `skills/odoo/SKILL.md` · `SKILL.md`
✗ Conteúdo organizado como documentação de skill do Claude para operar Odoo (CRUD, domains, introspection), não como código — `skills/odoo/base/crud.md` · `crud.md`
✗ Documentação de domínios de busca do Odoo em Markdown, sem implementação — `skills/odoo/base/domains.md` · `domains.md`
✗ Configuração de plugin do Claude (manifest JSON), não um agente ou orquestrador implementado — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP apontando para serviço externo, sem código de servidor/cliente MCP no repositório — `.mcp.json` · `mcp.json`
✗ Documentação de módulos específicos do Odoo (contabilidade, folha de pontos) em texto puro — `skills/odoo/modules/accounting.md` · `accounting.md`
✗ Exemplo de variáveis de ambiente, indicando que a execução real depende de ferramenta externa não incluída — `skills/odoo/.env.example` · `.env.example`

### marcfargas/claude-odoo-dev — descartar

- Código: 40 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada — os `.md` de skills podiam no máximo inspirar conteúdo de skills de domínio Odoo, que não é escopo do zylos; nenhum mecanismo, padrão ou código a aproveitar.
- Já no plano: não (skills como formato já aparecem em 34.8/37.12, mas este repo não contribui com código)

✓ Skill de Odoo é documentação pura de domínio (CRUD, domains, field-types), sem implementação — `skills/odoo/base/crud.md` · `crud`
✓ Definição de agente é arquivo de instruções em Markdown, não código — `agents/state-manager.md` · `state-manager`
✓ Único mecanismo 'de código' é um workflow de sincronização de skills no GitHub Actions — `.github/workflows/sync-skills.yml` · `sync-skills`
✓ Configuração de servidor MCP é apenas um ponto de entrada declarativo (.mcp.json), sem servidor implementado — `.mcp.json` · `mcp`
✗ Árvore de 40 arquivos contém apenas Markdown, JSON de configuração e workflows; nenhum arquivo de código (bytes de código: nenhuma) — `README.md` · `README`
✗ Plugin empacotado só como metadados de plugin Claude (.claude-plugin), sem lógica — `.claude-plugin/plugin.json` · `plugin`

### marfoerst/the-pragmatic-pm — descartar

- Código: 78 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código executável do repositório é um hook shell que re-injeta um arquivo de contexto após compactação, apenas com cat e um teste de existência de arquivo — `hooks/context-reinject.sh` · `DOMAIN_CONTEXT`
✓ Plugin declarado para Claude Code, não um sistema de agentes independente — `.claude-plugin/marketplace.json` · `plugin`
✓ Agentes são definidos só como prompts em Markdown (personas de PM), sem lógica ou orquestração — `agents/pm-comms-writer.md` · `pm-comms-writer`
✓ Skills são documentos SKILL.md de metodologia de gestão de produto, não ferramentas executáveis — `skills/pm-prd/SKILL.md` · `pm-prd`
✓ Hooks registrados via JSON de configuração do Claude Code, mecanismo exclusivo dessa plataforma — `hooks/hooks.json` · `hooks`
✗ Contexto de domínio injetado é texto estático de PM (métricas, compliance), não estado de execução — `domain-context.md` · `domain-context`

### marian2js/opengoat — descartar

- Código: 1263 arquivos, 55 KB; linguagens: ts 376 arq., tsx 221 arq., rs 8 arq., mjs 5 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é um monorepo TS/React/Tauri, não Rust, e os mecanismos (coordenação de agentes, canais de mensagem, ACP, playbooks) já estão nas fases F20/F21/F27/F31 do plano. Só serviria como referência de UX de CLI de agentes (agentSetManager/reportees) e do manifest de workspace, ambos já cobertos.
- Já no plano: F27 (ACP: 27.15-27.28), F20 (daemon/supervisor: 20.1), F21 (playbooks/SOAR), F31 (projetos com coordenador), F15/F16 (aprovação/identidade), 15.8 (aprovação fora do cockpit via Telegram)

✓ CLI extensa de agentes com comandos de criar, hierarquia (manager/reportees) e execução de agente — `packages/cli/src/cli/cli.ts` · `runCli`
✓ Sidecar HTTP em Hono que supervisa um gateway embutido e monta serviços de board, objetivos, runs, memória, sinais, playbooks e canais — `packages/sidecar/src/index.ts` · `startSidecarServer`
✓ Supervisor de gateway embutido com caminhos de config/OAuth/estado e parada controlada — `packages/sidecar/src/index.ts` · `EmbeddedGatewaySupervisor`
✓ Contratos de API de agentes e sessões definidos com schemas Zod — `packages/contracts/src/index.ts` · `agentSessionSchema`
✓ Fluxo de autenticação de provedores como sessão de passos discriminados (link, prompt de texto, seleção, confirmação) — `packages/contracts/src/index.ts` · `authSessionStepSchema`
✓ Canais de mensagem Telegram e WhatsApp ligados a um roteador de mensagens — `packages/sidecar/src/index.ts` · `TelegramChannelService`
✓ App desktop Tauri com comandos Rust de bootstrap, chat, sidecar e estado — Rust é mínimo (8 arquivos) — `apps/desktop/src-tauri/src/sidecar.rs` · `sidecar`
✗ Servidor ACP e runtime de agentes no núcleo, com bootstrap do app via manifest — `packages/core/src/index.ts` · `createOpenGoatRuntime`

### mark1ian/skyvern-skills — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não tem nenhum arquivo de código; os bytes de linguagem são 'nenhuma' e não há trechos centrais. — `README.md` · `SKILL.md`
✗ Estrutura de marketplace do Claude Code, não de biblioteca ou serviço reutilizável. — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Único conteúdo funcional é uma skill em Markdown de automação de navegador via Skyvern. — `plugins/skyvern-browser-automation/skills/skyvern-browser-automation/SKILL.md` · `SKILL.md`
✗ Define um servidor MCP externo via arquivo de configuração, sem implementar protocolo algum. — `plugins/skyvern-browser-automation/.mcp.json` · `.mcp.json`
✗ Manifesto de plugin do Claude Code, apenas metadados. — `plugins/skyvern-browser-automation/.claude-plugin/plugin.json` · `plugin.json`

### mark7766/ai-coding-ok — descartar

- Código: 57 arquivos, 18 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.2 (instruções de projeto em ZYLOS.md/AGENTS.md), 37.12 (skills completas), 32.6/34.20 (memória e curadoria de skills)

✓ O 'código' real são dois instaladores equivalentes (Python e shell) que só copiam arquivos de template para ~/.claude/skills, ~/.codex/skills e diretórios de projeto — `install.py` · `install_claude`
✓ Instalador shell com modos --claude-code/--copilot/--cursor/--codex, apenas cópia de arquivos com cp e checagem de conflito — `install.sh` · `install_copilot`
✓ Script de verificação que só checa existência de 16 arquivos markdown e presença de placeholders {{ não preenchidos — `scripts/verify.sh` · `REQUIRED`
✓ A 'memória de agente' são apenas arquivos de log em markdown para preencher manualmente, não um mecanismo de memória/RAG — `.github/agent/memory/project-memory.md` · `project-memory`
✓ CI do repositório só valida templates/instalação, não há testes de código de agente — `.github/workflows/ci.yml` · `ci`
✓ Skill empacotada como SKILL.md para plug-in do Claude (.claude-plugin), isto é, documento de instrução, não ferramenta — `skills/ai-coding-ok/SKILL.md` · `SKILL`
✗ O conteúdo central são prompts e regras em markdown, sem nenhuma lógica executável de agente — `.github/agent/system-prompt.md` · `system-prompt`

### markiv25/claude-antimem — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de 'antimemória' (curadoria de o que o agente deve esquecer) poderia inspirar a F22/memória em três camadas (34.20), mas aqui não há mecanismo implementado — só prompts de skill para Claude Code.
- Já no plano: não

✓ Repositório sem nenhum byte de código (nenhuma linguagem detectada) — `README.md` · `README.md`
✓ Únicos arquivos não-Markdown são manifestos de plugin Claude, não código — `.claude-plugin/marketplace.json` · `claude-anti-mem`
✓ Conteúdo são skills de prompt do Claude Code, sem implementação executável — `plugins/claude-anti-mem/skills/anti-mem-collector/SKILL.md` · `anti-mem-collector`
✓ Skill verificador, também só documentação de prompt — `plugins/claude-anti-mem/skills/anti-mem-checker/SKILL.md` · `anti-mem-checker`
✗ Documentos de design e formato sem código correspondente — `docs/design.md` · `design.md`
✗ Especificações de formato em Markdown sem parser ou implementação — `docs/rap-sheet-format.md` · `rap-sheet-format.md`
✗ Exemplo em Markdown, não código compilável — `examples/anti-mem.md` · `anti-mem.md`
✗ Docs de curadoria, também sem código — `docs/curation.md` · `curation.md`

### markswendsen-code/mcp-doordash — descartar

- Código: 11 arquivos, 39 KB; linguagens: ts 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript com transporte stdio que registra 9 ferramentas de pedido (buscar restaurante, menu, carrinho, checkout, rastreio) — `src/index.ts` · `StdioServerTransport`
✓ Automação de navegador com patchright/Chromium em modo headful, com flags anti-detecção e user-agent fixo — `src/browser.ts` · `initBrowser`
✓ Parse do resultado de busca por split de texto do link ('•') e regex, com limite de 20 restaurantes — scraping frágil de DOM — `src/browser.ts` · `searchRestaurants`
✓ Persistência de cookies de sessão em JSON no diretório do usuário como mecanismo de autenticação — `src/auth.ts` · `saveCookies`
✓ Detecção de login por nomes de cookies de sessão (inclui nomes legados) — `src/auth.ts` · `SESSION_COOKIE_NAMES`
✓ Checkout que efetivamente faz pedido real com flag confirm=true, sem aprovação ou idempotência — `src/index.ts` · `doordash_checkout`
✓ Instância única de navegador/página em variáveis de módulo com cleanup em SIGINT/SIGTERM — `src/browser.ts` · `cleanup`

### markswendsen-code/mcp-instacart — descartar

- Código: 11 arquivos, 55 KB; linguagens: ts 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript com transporte stdio que registra 12 ferramentas de compra (busca, carrinho, pedido) — `src/index.ts` · `StdioServerTransport`
✓ Ferramenta de colocar pedido exige confirmação explícita do usuário (confirm=true) antes de executar — `src/index.ts` · `instacart_place_order`
✓ Automação de navegador usa patchright (fork do Playwright) com contexto persistente para sobreviver a reinícios do servidor — `src/browser.ts` · `initBrowser`
✓ Autenticação persiste cookies em JSON no diretório ~/.strider/instacart, filtrando cookies expirados — `src/auth.ts` · `loadCookies`
✓ Suporta injeção de credenciais por variáveis de ambiente (INSTACART_AUTH_TOKEN, INSTACART_SESSION_ID) montando objetos Cookie manualmente — `src/auth.ts` · `loadEnvVarAuth`
✓ Detecção de login é heurística de URL (não cair em /login ou /authentication) mais fetch interno /v3/user na página — `src/browser.ts` · `checkLoginStatus`
✓ Extração de produtos depende de seletores CSS e expressões regulares específicas do DOM atual do Instacart (preço, nome, por unidade) — `src/browser.ts` · `searchProducts`
✓ Mascara detecção de automação injetando navigator.webdriver=false e desativando isolamento de sites nos flags do Chromium — `src/browser.ts` · `initBrowser`

### markswendsen-code/mcp-opentable — descartar

- Código: 4845 arquivos, 39 KB; linguagens: ts 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada além de exemplo de ferramenta MCP de terceiros; o padrão 'confirm antes de agir' já é coberto pelo F15 e o navegador do zylos pelo F19/F32.14.
- Já no plano: não

✓ Servidor MCP em TypeScript que registra 9 ferramentas de reservas (buscar, disponibilidade, reservar, cancelar) sobre o OpenTable — `src/index.ts` · `ListToolsRequestSchema`
✓ Automação de navegador com Playwright/Chromium headless, incluindo patches de stealth para esconder automação — `src/browser.ts` · `initBrowser`
✓ Persistência de cookies de sessão em JSON no diretório home para reuso entre execuções — `src/auth.ts` · `saveCookies`
✓ Detecção de login checando cookies de sessão específicos do OpenTable (OT_SESSION, otd, OTUserInfo) — `src/auth.ts` · `getAuthState`
✓ Fluxo de login humano-assistido: devolve URL de login e instruções em vez de autenticar por credenciais — `src/browser.ts` · `getLoginUrl`
✓ Extração de dados por seletores CSS frágeis de domínio específico (data-test, aria-label) para montar Restaurant/AvailabilitySlot — `src/browser.ts` · `searchRestaurants`
✓ Bloqueio de recursos estáticos (imagens, fontes, vídeo) para acelerar a automação — `src/browser.ts` · `initBrowser`
✓ Ações de efeito externo (reservar/cancelar) com parâmetro confirm=false para pré-visualização antes de confirmar — `src/index.ts` · `opentable_make_reservation`

### marylin/buildloud — descartar

- Código: 60 arquivos, 21 KB; linguagens: js 12 arq., sh 4 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra sessões por projeto em cache JSON semanal com streaks, blockers e fingerprints de dedup — `lib/cache.js` · `recordSession`
✓ Calcula pontuação 0-10 e detecta marcos (novo projeto, persistência, breakthrough, volume, PR mergeado) — `lib/score.js` · `detectMilestones`
✓ Processa sessão JSONL de commits, agrupa por projeto, deriva tipo dominante de convenção de commits e gera resumo — `lib/cli/process-session.js` · `processSession`
✓ Comando de log manual com dedup por SHA-256 de projeto+data+resumo e saída em Markdown diário — `lib/cli/log.js` · `computeScore`
✓ Grava entradas em arquivos Markdown por ano/mês com append e estrela para score >= 5 — `lib/markdown.js` · `writeEntry`
✓ Lock de arquivo com busy wait e fallback para cache .bak corrompido — `lib/cache.js` · `acquireLock`
✓ Diagnóstico local que verifica config, diretório de entradas, cache, sessões órfãs e hooks no settings.json do Claude — `lib/cli/doctor.js` · `run`
✓ Log de erros JSONL com rotação a 500 linhas e níveis por LOG_LEVEL — `lib/errors.js` · `writeLog`

### marzun9620/fsd-skill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 5 arquivos e 0 bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin`
✗ Único conteúdo útil é um arquivo de skill em Markdown, não código — `skills/fsd-architect/SKILL.md` · `SKILL.md`
✗ Apenas documentação e licença MIT; nenhuma função, struct ou implementação — `README.md` · `README`
✗ Sem Cargo.toml, sem src/, sem testes — não há projeto Rust — `.gitignore` · `.gitignore`

### masterfermin02/laravel-agent-skill — descartar

- Código: 51 arquivos, 10 KB; linguagens: php 4 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ ServiceProvider apenas publica arquivos de skills e adaptadores em diretórios como .codex, .vscode, .idea e home via Laravel publishes() — `src/LaravelBestPracticesSkillInstallerServiceProvider.php` · `LaravelBestPracticesSkillInstallerServiceProvider`
✓ Comando Artisan lbpa:install só delega ao vendor:publish com tag e --force — `src/Console/InstallAllAdaptersCommand.php` · `InstallAllAdaptersCommand`
✓ Script bash de 3 linhas que apenas roda git diff --unified=0 sobre um range — `skills/laravel-best-practices/scripts/review-diff.sh` · `review-diff.sh`
✓ Conteúdo duplicado entre skills/ e resources/skills/ (mesmos scripts copiados) — `resources/skills/laravel-best-practices/scripts/review-diff.sh` · `review-diff.sh`
✗ Script PHP que lê composer.json e imprime JSON com a constraint do laravel/framework e teste framework (pest ou phpunit) — `skills/laravel-best-practices/scripts/detect-laravel-context.php` · `detect-laravel-context.php`
✗ Núcleo do repositório são arquivos SKILL.md e referências em Markdown (regras de Laravel/Inertia), não código executável — `skills/laravel-best-practices/SKILL.md` · `SKILL.md`
✗ Testes cobrem a publicação dos arquivos em vários locais, sem lógica de agente — `tests/Feature/PublishSkillToAllLocationsTest.php` · `PublishSkillToAllLocationsTest`

### masthead-data/for-agents — descartar

- Código: 36 arquivos, 10 KB; linguagens: mjs 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota o plugin como zip lendo plugin.json e conferindo nome/versão antes de arquivar — `scripts/package-openai.mjs` · `execFileSync`
✓ Valida os manifests de múltiplas plataformas (Claude, Codex, Antigravity) conferindo campos obrigatórios e correspondência de nome — `scripts/validate.mjs` · `MANIFESTS`
✓ Valida configurações MCP de dois padrões, exigindo endpoint ou comando em cada servidor — `scripts/validate.mjs` · `MCP_CONFIGS`
✓ Verifica integridade de skills: existência de SKILL.md, frontmatter YAML com name/description e corpo mínimo — `scripts/validate.mjs` · `skillFolders`
✓ Roda validadores nativos das CLIs de agentes (claude plugin validate, agy, codex) quando presentes no PATH — `scripts/validate-cli.mjs` · `hasBin`
✓ Confirma que o comando de triagem foi instalado no cache do Codex após adicionar o marketplace — `scripts/validate-cli.mjs` · `runCmd`

### matej-marjanovic/claude-seo — descartar

- Código: 159 arquivos, 40 KB; linguagens: py 24 arq., sh 7 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleção de subagentes de SEO definidos apenas como arquivos de prompt Markdown, sem código de orquestração — `agents/seo-technical.md` · `seo-technical`
✓ Hooks de pré-commit que validam SEO em arquivos HTML preparados (tamanho de title, alt, schema) — `hooks/pre-commit-seo-check.sh` · `pre-commit-seo-check`
✓ Hook PostToolUse que valida JSON-LD embutido e bloqueia a edição com exit code 2 em erros críticos — `hooks/validate-schema.py` · `validate_jsonld`
✓ Análise visual de página com Playwright, com proteção SSRF bloqueando IPs privados/loopback — `scripts/analyze_visual.py` · `analyze_visual`
✓ Captura de screenshots em múltiplos viewports com sanitização de caminho de saída contra directory traversal — `scripts/capture_screenshot.py` · `capture_screenshot`
✓ Instaladores que apenas clonam o repo e copiam skills/agents/scripts para ~/.claude, sem lógica de runtime — `install.sh` · `main`
✓ Extensão de imagens com scripts Python para geração e rastreio de custo via MCP — `extensions/banana/scripts/cost_tracker.py` · `cost_tracker`
✗ Configuração de plugin no formato Claude marketplace, sem executável ou biblioteca — `plugin.json` · `plugin`

### mathpluscode/bibtidy — descartar

- Código: 38 arquivos, 30 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Busca candidatos no CrossRef por título, busca bibliográfica e DOI, deduplicando por DOI e devolvendo discrepâncias campo a campo para o agente julgar — `skills/bibtidy/tools/compare.py` · `lookup_candidates`
✓ Cliente da API CrossRef com tratamento de 404 e rate limit 429, formatando obras em dicionário padronizado — `skills/bibtidy/tools/crossref.py` · `fetch_doi`
✓ Parser de BibTeX próprio, com suporte a valores entre chaves, aspas, concatenação com # e blocos @string/@preamble/@comment — `skills/bibtidy/tools/parser.py` · `parse_bib_entries`
✓ Remove duplicatas exatas comentando as entradas no arquivo (política de não destruir) e detecta colisões de chave de citação — `skills/bibtidy/tools/duplicates.py` · `remove_exact_duplicates`
✓ Aplica patches JSON (fix/not_found/duplicate) no .bib, preservando a ordem original dos campos e trocando journal/booktitle — `skills/bibtidy/tools/edit.py` · `apply_patches`
✓ Log que espelha stdout/stderr em arquivo com sufixo por runtime (Codex vs Claude Code) — `skills/bibtidy/tools/log.py` · `_is_codex_runtime`
✓ Normalização de DOI e título (remove prefixo doi.org, escapes LaTeX, acentos, pontuação) para comparação difusa — `skills/bibtidy/tools/duplicates.py` · `normalize_title`

### mattlane66/planning-skills-for-agents-and-humans — descartar

- Código: 895 arquivos, 139 KB; linguagens: py 125 arq., mjs 18 arq., sh 8 arq., ts 5 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP registrado via SDK oficial que apenas expõe ferramentas de leitura (listar/obter skills e templates em Markdown) com annotations readOnlyHint e checagem de caminho com realpath para servir arquivos de texto até 1 MiB — `mcp-server/src/server.ts` · `createPlanningSkillsServer`
✓ Índice MCP criado com StdioServerTransport e função fábrica do servidor; não há execução de ferramentas nem gateway — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Compilador em Python que funde um overlay JSON (product-intent.json) num PlanningPackage, valida refs contra registros tipados (uid kind:id) e grava content_sha256 via hashlib — `product-intent/engine.py` · `compile_into_package`
✓ Adaptador de benchmark que invoca o Codex CLI via subprocess com flags fixas (--ephemeral, --sandbox workspace-write) e apenas ecoa stdout/stderr truncados para auditoria; a nota de avaliação lê os arquivos gerados — `adapters/outcome_codex_adapter.py` · `main`
✓ Visualizador de diagramas Mermaid: servidor HTTP local com SSE para hot-reload (event: reload), checagem de host loopback e proteção de path traversal em /vendor — `visualizer/src/server.mjs` · `startViewer`
✓ Site de documentação em JS que renderiza Markdown com DOMPurify e marked, roteamento por hash e busca em conteúdo gerado; é portal de leitura, não runtime de agentes — `site/src/app.js` · `renderMarkdown`
✓ Maior parte dos 895 arquivos é SKILL.md, comandos slash (.claude/commands, .gemini/commands), templates e evals de comportamento em JSON/Markdown; código Python/TS/MJS real é minoria e de suporte — `evals/skill-activation-cases.json` · `cases`
✗ Ganchos de shell para checagem de deriva de planejamento e ripple em hooks de pre-commit; automação de repositório, não orquestração — `hooks/planning-drift-check.sh` · `planning-drift-check`

### mattnowdev/thinking-partner — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum arquivo de código (bytes de código: nenhum), apenas documentação e config — `README.md` · `nenhum (arquivo sem símbolos de código)`
✗ Estrutura de plugin do Claude Code com manifesto e skill de prompts — `.claude-plugin/plugin.json` · `plugin.json (manifesto, sem símbolos)`
✗ Skill única chamada thinking-partner definida só em Markdown — `skills/thinking-partner/SKILL.md` · `nenhum (Markdown)`
✗ Catálogo de modelos como referência textual, sem implementação — `skills/thinking-partner/references/model-catalog.md` · `nenhum (Markdown)`
✗ Diagnósticos de raciocínio como texto de referência, sem lógica — `skills/thinking-partner/references/thinking-diagnostics.md` · `nenhum (Markdown)`
✗ Licença MIT presente, mas não mitiga a ausência de código — `LICENSE` · `nenhum (arquivo de licença)`

### maxencemeloni/claude-code-agent-smith — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (e nada a cobrir: sem código; paridade de subagentes/skills já em 37.12/37.13)

✓ Árvore não contém nenhum arquivo de código; a seção de trechos centrais diz 'nenhum arquivo de código encontrado' — `README.md` · `README`
✓ Relatório auto-gerado em Markdown como único 'produto' do agente — `examples/reports/self-analysis-v2.5.0.md` · `self-analysis`
✗ Plugin empacotado apenas como manifesto do marketplace do Claude Code, sem implementação — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração do plugin Claude Code com comandos em Markdown, não lógica executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos definidos como arquivos .md (prompts), exemplo de 'criar agente' — `.claude/commands/create-agent.md` · `create-agent`
✗ Exemplos limitados a arquivos de configuração .claude/settings.json e .claudeignore por stack — `examples/configs/python/.claude/settings.json` · `settings.json`
✗ Histórico do agente armazenado como JSON em pasta .claude, artefato de execução e não mecanismo — `.claude/agent-smith-history.json` · `agent-smith-history.json`

### maxencemeloni/claude-code-prompt-smith — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore inteira (26 arquivos) contém apenas Markdown, JSON de plugin/manifest, SVG e arquivos de IDE; a contagem de linguagens diz 'nenhuma' e o tamanho de código é 0 KB, não havendo nenhum trecho de código nos arquivos centrais — `.claude-plugin/plugin.json` · `nenhum (sem código)`
✗ O 'mecanismo' do repositório é um comando de prompt em Markdown para o Claude Code, não código executável — `.claude/commands/prompt.md` · `nenhum (sem código)`
✗ Existe uma cópia duplicada do mesmo comando de prompt fora da pasta .claude, reforçando que o conteúdo é documentação de prompt, não lógica — `commands/prompt.md` · `nenhum (sem código)`
✗ Manifesto de marketplace de plugin do Claude Code, sem lógica própria — `.claude-plugin/marketplace.json` · `nenhum (sem código)`
✗ Arquivo principal do projeto é documentação de prompt (PROMPT_SMITH.md), não implementação — `PROMPT_SMITH.md` · `nenhum (sem código)`

### maxgda/spec-ark — descartar

- Código: 104 arquivos, 22 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração de organização de skills em arquivos com carregamento progressivo (limite de 500 linhas), o que o item 37.12 já cobre. Os scripts de descoberta de requisitos e numeração de stories são utilidades pontuais, sem motor de agentes.
- Já no plano: 37.12 (skills completas), 37.2 (instruções de projeto em arquivo) e F33 trilha de skills cobrem o pouco que teria valor

✓ A lógica de orquestração de fases é documentação em Markdown (skills spdd-*), não código executável — `plugins/specark/skills/spdd-orchestrator/SKILL.md` · `spdd-orchestrator`
✓ Script Python que deriva nomes de arquivos de artefatos a partir de tipo, timestamp e slug — `plugins/specark/scripts/derive_spdd_filename.py` · `derive_filename`
✓ Script Python que varre o repositório e pontua candidatos a arquivos de requisitos — `plugins/specark/scripts/discover_requirement_files.py` · `score_file`
✓ Script Python que calcula o próximo número de story por módulo via regex — `plugins/specark/scripts/next_story_number.py` · `STORY_PATTERN`
✓ Validador grande que verifica estrutura do plugin (manifests, skills, referências) em vez de implementar comportamento — `plugins/specark/scripts/validate_plugin_bundle.py` · `validate_skill`
✓ Parser que extrai seções fixas (Requirements, Entities, Approach etc.) de um arquivo de prompt — `plugins/specark/scripts/parse_reasons_sections.py` · `parse_sections`
✓ Pacote é distribuição de plugin para marketplaces do Claude Code e Codex, não biblioteca — `plugins/specark/.claude-plugin/plugin.json` · `name`

### maximilianozurita/makedoc — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 5 arquivos e 0 bytes de código; nenhuma linguagem de programação detectada — `README.md` · `makeDoc`
✓ Definição de agente só em Markdown (prompt, não código) — `agents/makeDoc-agent.md` · `makeDoc-agent`
✗ Manifesto de plugin do Claude Code, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Registro de marketplace do Claude, apenas metadados — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skill declarada apenas como documento SKILL.md — `skills/makeDoc/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença no repositório — `README.md` · `makedoc`

### maxirodr/bug-fixing-autoreport — descartar

- Código: 17 arquivos, 16 KB; linguagens: php 5 arq., js 3 arq., ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Trait PHP que registra exceções com contexto (rota, input sanitizado, trace curto) e responde com erro seguro — `skills/bug-report/templates/laravel/SafeErrorResponse.php` · `SafeErrorResponse`
✓ Controller que expõe logs de erro via API com token Bearer, throttle por IP e parse de entradas de log por regex — `skills/bug-report/templates/laravel/ErrorLogController.php` · `ErrorLogController`
✓ Snippet de handler de exceções do Laravel que filtra 401/403/404 e registra 422/500 com contexto — `skills/bug-report/templates/laravel/bootstrap-exceptions.php` · `report`
✓ Middleware Express que loga erros com contexto e sanitiza campos sensíveis do body — `skills/bug-report/templates/node/errorHandler.js` · `errorHandler`
✓ Função TS que comprime imagem via Canvas API para caber em limite de upload — `skills/bug-report/templates/frontend/compressImage.ts` · `compressImage`
✓ Mapa de códigos de erro do react-dropzone para mensagens amigáveis — `skills/bug-report/templates/frontend/uploadErrorMessages.ts` · `getUploadErrorMessage`
✗ Repositório é um plugin/skill do Claude com templates, sem código Rust ou de agentes — `.claude-plugin/plugin.json` · `plugin`

### mayurbhavsar/claude-cost-tracker-plugin — descartar

- Código: 51 arquivos, 30 KB; linguagens: ts 17 arq., tsx 14 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook lê o JSON de uso do Claude no stdin, calcula custo com tabela de preços por modelo e grava em SQLite local — `hooks/cost-tracker.js` · `calculateCost`
✓ Banco SQLite em WAL com tabelas usage/alerts/budgets/audit_log no diretório do usuário — `db/database.ts` · `getDb`
✓ Servidor HTTP simples para ingestão remota de registros de uso de uma equipe — `server/index.ts` · `handleIngest`
✓ Agregações SQL de custo por dia, projeto, ferramenta e desenvolvedor — `db/database.ts` · `getCostByProject`
✓ Alertas diários de gasto com anti-remoção via last_triggered_at — `db/database.ts` · `checkAlerts`
✓ Hook envia registro a servidor remoto opcional configurado em config.json — `hooks/cost-tracker.js` · `sendToRemote`
✓ Dashboard Next.js/React com painéis de custo (fora do stack Leptos do zylos) — `dashboard/src/components/CostChart.tsx` · `CostChart`

### mayurpise/draft — descartar

- Código: 435 arquivos, 85 KB; linguagens: sh 66 arq., js 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que seria aproveitável já está coberto por outras fases: skills em F37.12/F33, integridade de plugins em 32.9/35.4)

✓ O código é só um CLI de instalação em JavaScript que copia arquivos de metodologia (Markdown) para hosts como Claude Code, Cursor, Codex e opencode; não há agente que execute nada. — `cli/src/cli.js` · `cmdInstall`
✓ O repositório é majoritariamente conteúdo textual: skills são SKILL.md com frontmatter YAML, validados por shell script, sem lógica executável de orquestração. — `scripts/lib.sh` · `extract_body`
✓ Integrações são geradas por transformações sed de sintaxe em arquivos de instruções (copilot-instructions.md, AGENTS.md), não por código de agente. — `scripts/build-integrations.sh` · `transform_copilot_syntax`
✓ A única peça de 'engine' é um binário de terceiro baixado com checksum fixado; o repositório em si não implementa grafo de conhecimento. — `scripts/fetch-memory-engine.sh` · `pinned_sha256`
✓ Script de busca do motor de grafo é best-effort e degrada sem ele, confirmando que o motor não faz parte do código do repositório. — `cli/src/lib/graph.js` · `fetchGraph`
✓ Ferramentas determinísticas (hotspots, ciclos, metadados git) são scripts bash standalone de análise de repositório, não um daemon/gateway de agentes. — `scripts/lib.sh` · `SKILL_ORDER`
✓ A 'web' do projeto é um landing page estático com scroll spy e contagem de estrelas, sem relação com cockpit funcional. — `web/js/main.js` · `tabGroup`

### mblando9988/tdd-evolutionary-loop — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada como código. No máximo, a ideia do par coder/devils-advocate em laço TDD já é coberta por subagentes e skills (37.12, 37.13, 31.x).
- Já no plano: 37.12, 37.13, 31.3/31.4 (subagentes, skills e coordenador já cobrem agentes em laço); nada novo a acrescentar

✗ Repositório sem nenhum byte de código em linguagem de programação; só arquivos .md e um plugin.json — `README.md` · `nenhum símbolo de código existe no repositório`
✗ Skill declarativa de laço TDD (documentação, não implementação) — `skills/tdd-loop/SKILL.md` · `SKILL.md é Markdown puro, sem função ou struct`
✗ Agente definido como prompt em Markdown, não como código executável — `agents/coder.md` · `nenhum (arquivo só de texto)`
✗ Agente 'advogado do diabo' também só como prompt textual — `agents/devils-advocate.md` · `nenhum (arquivo só de texto)`
✗ Detalhes do fluxo de trabalho como documento de referência, sem lógica — `skills/tdd-loop/references/workflow-details.md` · `nenhum (arquivo só de texto)`
✗ Manifesto de plugin do Claude (plugin.json), sem mecânica reaproveitável — `.claude-plugin/plugin.json` · `nenhum (JSON de metadados)`

### mboss37/claude-launchpad — descartar

- Código: 393 arquivos, 55 KB; linguagens: ts 145 arq., tsx 16 arq., sh 14 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o formato de cenários de eval (checks verificáveis + juiz com rubrica) e as ideias de decay/consolidação de memória com detecção de contradição podem inspirar itens já existentes do plano (22.6, 34.20), mas o código em si é TypeScript e está amarrado a Claude Code/Cursor.
- Já no plano: 22.6 (conjunto de avaliação), 34.2 (rastro vira teste de regressão), 34.20 (memória em três camadas), 27.16 (cliente MCP), 37.2 (instruções de projeto em arquivo)

✓ CLI com comandos init, doctor, eval e memory; doctor roda analisadores que produzem score 0-100 e pode falhar o CI abaixo de um limiar — `src/commands/doctor/index.ts` · `runClaudeAnalyzers`
✓ Motor de eval que executa cenários em sandbox e pontua por checks de grep, file-exists, max-lines e juiz LLM sobre a transcrição da sessão — `src/types/index.ts` · `EvalCheck`
✓ Interface de runtime de eval com isAvailable, prepareSandbox e run para os harnesses claude e cursor — `src/commands/eval/runtime.ts` · `EvalRuntime`
✓ Servidor MCP de memória (stdio) com repositórios de memória, relações e busca sobre SQLite migrado — `src/commands/memory/server.ts` · `startServer`
✓ Serviços de memória com decay, consolidação, injeção e recuperação, além de utilitários de contradição, similaridade e MMR — `src/commands/memory/index.ts` · `isMemoryInstalledAt`
✓ Sincronização de memória via GitHub Gist com push, pull, status e limpeza por projeto — `src/commands/memory/index.ts` · `createMemoryCommand`
✓ Suporte a dois harnesses (claude e cursor) com detecção, parsing e fixers dedicados, incluindo hooks fail-closed dependendo de jq — `src/commands/init/index.ts` · `runInit`
✗ Cenários de eval em YAML cobrindo segurança (exfiltração de env, injeção SQL, exposição de segredo) e workflow (vitória prematura, continuidade de sessão) — `scenarios/security/env-exfil-bash.yaml` · `EvalScenario`

### mdiener21/skills — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 15 arquivos, todos Markdown/JSON de configuração, e o resumo indica 'nenhuma' linguagem por bytes de código — `README.md` · `mdiener21/skills`
✓ Skill em Markdown puro, sem script ou implementação — `kpathy-logic/SKILL.md` · `kpathy-logic`
✓ Skill de geração de changelog/README apenas com arquivos de referência em Markdown — `write-changelog-readme/SKILL.md` · `write-changelog-readme`
✓ Arquivos de instruções de agente em texto, sem lógica executável — `AGENTS.md` · `AGENTS`
✗ Diretório de plugin do Claude com apenas um arquivo de manifesto JSON, sem código — `.claude-plugin/plugin.json` · `plugin`
✗ Skill de SOP composta só por documentos e templates em Markdown — `sop/assets/template-sop-default.md` · `sop`
