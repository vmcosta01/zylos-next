# Catálogo — lote 018

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 10 · descartar 38 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [camtrik/agent-trail](https://github.com/camtrik/agent-trail) | garimpar | Código TypeScript real e maduro de ingestão/localização/replay de sessões de agentes (Claude Code, Codex, etc.) em SQLite com FTS5 e cursores incrementais — mecanismo de observabilidade de rastro que o plano cobre só parcialmente no rastro interno (14.6, 23.9, 34.2), não como ingestão de sessões de agentes externos. |
| 2 | [cap-js/mcp-server](https://github.com/cap-js/mcp-server) | garimpar | Servidor MCP de documentação em JavaScript com busca híbrida (semântica + BM25 via RRF ponderada) e chunker por estrutura em pipeline de estágios — mecanismos de RAG reais e testados, mas é Node/CDS e o plano do zylos já cobre a maior parte; vale só garimpar detalhes. |
| 3 | [chan4lk/specclaw](https://github.com/chan4lk/specclaw) | garimpar | Tem código real (servidor MCP em Python, hooks TypeScript do Claude Code, shell de provisionamento de frota) com dois mecanismos concretos que valem olhar: memória de lições de revisão consultada por orçamento de tokens e aprovação humana de regras aprendidas; o restante já é coberto pelo plano. |
| 4 | [chanjoongx/reflect](https://github.com/chanjoongx/reflect) | garimpar | Código real e bem testado em TypeScript, mas focado em auto-reflexão do Claude Code; mecanismos de gatilho, orçamento e redação são reaproveitáveis, o resto está coberto pelo plano. |
| 5 | [chardigio/pappardelle](https://github.com/chardigio/pappardelle) | garimpar | Orquestrador TUI real (Bun/OpenTUI + tmux/herdr) que gerencia worktrees com agentes Claude Code/Codex e detecta estado dos agentes;Overlap grande com o plano, mas tem mecanismos concretos garimpáveis. |
| 6 | [chopratejas/headroom](https://github.com/chopratejas/headroom) | garimpar | Código Rust real e testado de compressão de contexto com cache-recuperação (CCR) e proxy de modelos; mecanismos concretos que apoiam eficiência de tokens do zylos, sem substituir o gateway |
| 7 | [cisco-ai-defense/defenseclaw](https://github.com/cisco-ai-defense/defenseclaw) | garimpar | Código Go real e maduro de guarda de hooks de agentes (julgamento de tool call, transporte per-user, detecção de outage) que complementa as fases de governança e hooks do zylos, apesar de ACP e benchmarks já estarem cobertos. |
| 8 | [citrolabs/ego-lite](https://github.com/citrolabs/ego-lite) | garimpar | Código real e bem testado de automação de navegador com snapshots por refs e skills por site, mas em TypeScript e com os mecanismos-chave já antecipados nos itens 34.24, 37.12 e 32.6 do plano; só vale garimpar as ideias, não adotar o código. |
| 9 | [civitas-cerebrum/jarvis-plugin](https://github.com/civitas-cerebrum/jarvis-plugin) | garimpar | Código TypeScript real e funcional de pipeline de voz local (VAD, STT, TTS, verificação de locutor sobre sherpa-onnx) exposto como servidor MCP stdio; não é tema do plano, mas é mecanismo concreto para referência. |
| 10 | [claude-code-best/claude-code](https://github.com/claude-code-best/claude-code) | garimpar | Código real e extenso de um harness de agentes em TypeScript (CLI, daemon, ACP, permissões, swarm), mas é TS/React/Ink e não Rust, e o plano já tem fase inteira de paridade (F37) — serve mais como referência de design do que para assimilar código. |
| 11 | [caiopizzol/brand.md](https://github.com/caiopizzol/brand.md) | descartar | Repositório sem código real: é uma especificação/skill de documentação de marca (Markdown e site estático), sem qualquer mecanismo executável útil ao zylos. |
| 12 | [camilooscargbaptista/cto-toolkit](https://github.com/camilooscargbaptista/cto-toolkit) | descartar | Coleção de skills em Markdown para revisão/governança de engenharia com scripts shell auxiliares; nenhum código Rust de agentes e nada mecanicamente reaproveitável ao núcleo do zylos. |
| 13 | [canoo/agent-nexus](https://github.com/canoo/agent-nexus) | descartar | Projeto Go/JS de roteamento de prompts para Ollama e instalação de arquivos de persona em CLIs de terceiros; mecanismos já cobertos (e superados) pelo plano em Rust, sem nada reaproveitável. |
| 14 | [canva-sdks/canva-skills](https://github.com/canva-sdks/canva-skills) | descartar | Não há código real: 47 arquivos, todos Markdown/JSON de configuração de plugins (marketplace.json, SKILL.md, mcp.json), zero bytes de código em qualquer linguagem. |
| 15 | [carboneio/carbone-skill](https://github.com/carboneio/carbone-skill) | descartar | É um pacote de distribuição de skill/plugin MCP (docs + scripts Node de empacotamento/validação) para a API Carbone, sem mecanismo de agente reutilizável em Rust para o zylos. |
| 16 | [carolinacherry/github-talent-mcp](https://github.com/carolinacherry/github-talent-mcp) | descartar | Servidor MCP Python de recrutamento (busca/ranking de candidatos no GitHub), domínio de RH sem mecanismo reaproveitável para o zylos. |
| 17 | [carta/plugins](https://github.com/carta/plugins) | descartar | Pacote de plugins/skills do Claude para aplicações financeiras da Carta (cap table, CRM, fundos), com dashboards React servidos localmente e scripts Python de apoio; nada de orquestração de agentes, gateway, sandbox, MCP server ou memória reaproveitável pelo zylos. |
| 18 | [cashflow-tech/plugin](https://github.com/cashflow-tech/plugin) | descartar | Não há código real: é só um plugin de skills em Markdown para finanças pessoais no Claude Code, sem Rust, sem agentes, sem mecânica reaproveitável. |
| 19 | [cellcog/cellcog-plugin](https://github.com/cellcog/cellcog-plugin) | descartar | Repositório sem nenhum código: são só arquivos Markdown de skills/commands de plugin Claude, que remetem a uma API externa; nada de mecanismo real. |
| 20 | [cemde/scientific-coding-skill](https://github.com/cemde/scientific-coding-skill) | descartar | Não há código nenhum: é só um pacote de skill em Markdown para o Claude Code (SKILL.md e exemplos), sem mecanismo executável. |
| 21 | [ceramicteam/ceramic-claude-code-plugins](https://github.com/ceramicteam/ceramic-claude-code-plugins) | descartar | Não há nenhum código real: 6 arquivos de metadados/Markdown (manifests de plugin, workflow de CI e um SKILL.md), sem bytes de código em nenhuma linguagem. |
| 22 | [cfirz/agent-advisor](https://github.com/cfirz/agent-advisor) | descartar | Plugin Node.js/JavaScript acoplado ao ecossistema Claude Code (hooks HTTP, settings em ~/.claude), sem mecanismo reaproveitável que o plano já não cubra melhor em Rust. |
| 23 | [chaingpt-org/chaingpt-claude-skill](https://github.com/chaingpt-org/chaingpt-claude-skill) | descartar | Servidor MCP em TypeScript de ferramentas Web3/crypto da ChainGPT (chat, NFT, DEX, wallets Solana/Tron) com domínio e pilha (Node/Express) alheios ao zylos em Rust; código real, mas nada mecanicamente reaproveitável que o plano já não cubra. |
| 24 | [chanjoongx/mdbrain](https://github.com/chanjoongx/mdbrain) | descartar | Estrutura de prompts/markdown para Claude Code (agentes, comandos e hooks em .md/.ps1/.sh) com só um instalador Node; sem motor de agentes, orquestração ou mecanismo Rust reaproveitável. |
| 25 | [chanjoongx/stetkeep](https://github.com/chanjoongx/stetkeep) | descartar | É um instalador de arquivos Markdown de protocolo para Claude Code (JS + scripts hook), sem mecanismo de agente/orquestração reaproveitável em Rust para o zylos. |
| 26 | [charlesjones-dev/claude-code-plugins-dev](https://github.com/charlesjones-dev/claude-code-plugins-dev) | descartar | Repositório de plugins Claude Code em Markdown (SKILL.md, YAML de política) com poucos scripts Python de teste utilitário; nada em Rust nem mecanismo reaproveitável para o zylos. |
| 27 | [chatlab/chatlab](https://github.com/chatlab/chatlab) | descartar | ChatLab é um app Electron/Vue de análise de histórico de conversas (QQ/WeChat/Discord) com IA assistiva sobre chats importados; nada de orquestração de agentes, gateway de modelos ou MCP/ACP reutilizável, e o Rust se limita a um parser NAPI. |
| 28 | [chikeka/csitrep-generator](https://github.com/chikeka/csitrep-generator) | descartar | Plugin de prompts/skills para Claude Code que gera relatórios de situação de obras via shell scripts e Markdown; sem código Rust nem mecanismo reaproveitável ao zylos. |
| 29 | [chikeka/mmpm-cos](https://github.com/chikeka/mmpm-cos) | descartar | Não há código algum: 52 arquivos, todos Markdown (prompts de agentes e docs), 0 bytes de código e sem licença. |
| 30 | [chikeka/ubc-plugin](https://github.com/chikeka/ubc-plugin) | descartar | Plugin Claude Code/MCP em TypeScript para catalogar free tiers e guardar credenciais de SaaS; mecanismo concreto mas fora do escopo do zylos e já coberto pelo plano. |
| 31 | [chipkorvyn/strategy-consultant](https://github.com/chipkorvyn/strategy-consultant) | descartar | Repositório sem nenhum código real: só arquivos Markdown de prompts/skills e configs; bytes de código = 0, nada reaproveitável ao zylos. |
| 32 | [christianpasinrey/bulk-image-generation-skill](https://github.com/christianpasinrey/bulk-image-generation-skill) | descartar | Script Python único e autônomo para gerar imagens em lote no Pollinations.ai, sem relação com agentes, gateway, sandbox ou qualquer subsistema do zylos. |
| 33 | [christinezhang5/project-manager-nuggieai-vibes-skill](https://github.com/christinezhang5/project-manager-nuggieai-vibes-skill) | descartar | Sem código real: é apenas um script de instalação de 1 KB que baixa um SKILL.md de marketing para um serviço externo (nuggieai) — nenhum mecanismo utilizável. |
| 34 | [christopherkahler/seed](https://github.com/christopherkahler/seed) | descartar | Não há código de agentes: é um pacote de arquivos Markdown de prompts para Claude Code com um único script Node que só copia esses arquivos para o diretório de comandos do Claude; nada executável é reaproveitável ao zylos. |
| 35 | [chromedevtools/chrome-devtools-mcp](https://github.com/chromedevtools/chrome-devtools-mcp) | descartar | É um servidor MCP maduro em TypeScript para automação de Chrome (Puppeteer/CDP), domínio fora do escopo do plano do zylos e com itens equivalentes (MCP, skills, código-modo) já planejados em fases próprias. |
| 36 | [chronograph-pe/chronograph-gp-claude-plugin](https://github.com/chronograph-pe/chronograph-gp-claude-plugin) | descartar | Não há código real: 0 bytes de código em 18 arquivos, apenas Markdown de agents/skills para plugin Claude em fundos de private equity, sem nenhum mecanismo executável. |
| 37 | [chronograph-pe/chronograph-lp-claude-plugin](https://github.com/chronograph-pe/chronograph-lp-claude-plugin) | descartar | Não há código real: é só um pacote de prompts Markdown (skills/agents .md para plugin Claude) para análise de fundos LP, sem qualquer mecanismo executável reaproveitável. |
| 38 | [cipherandrow/claude-hive-plugin](https://github.com/cipherandrow/claude-hive-plugin) | descartar | Não há código algum: só JSONs de marketplace, README e arquivos SKILL.md de skills em Markdown, sem nenhum byte de código executável. |
| 39 | [circlefin/skills](https://github.com/circlefin/skills) | descartar | Pacote de skills documentais de pagamentos cripto da Circle; quase só Markdown, com 3 scripts Node pontuais de recuperação de fundos, sem mecanismo geral reaproveitável ao zylos. |
| 40 | [civicteam/civic-mcp-gateway](https://github.com/civicteam/civic-mcp-gateway) | descartar | Repositório sem nenhum código real: só docs, configs de cliente MCP e exemplos, nada aproveitável ao zylos. |
| 41 | [civillizard/claude-lean-skill](https://github.com/civillizard/claude-lean-skill) | descartar | Hook Python específico do Claude Code para sugerir modelo mais barato em subagentes, mais um script de monitoramento de listings de diretórios; nada reaproveitável ao núcleo Rust do zylos. |
| 42 | [ckeditor/skills](https://github.com/ckeditor/skills) | descartar | É apenas infraestrutura de release e skills em Markdown para CKEditor 5, sem mecanismo de agentes reaproveitável ao zylos. |
| 43 | [clamp-sh/analytics-skills](https://github.com/clamp-sh/analytics-skills) | descartar | Repositório sem nenhum código real: são apenas arquivos SKILL.md (documentação/markdown de skills para Claude/Codex), sem Rust ou qualquer mecanismo executável. |
| 44 | [clawnify/ateam](https://github.com/clawnify/ateam) | descartar | Orquestração em TypeScript/Electron com licença GPL; os mecanismos aproveitáveis (ganchos de ciclo do agente, fila de merge, worktrees, coordenador/Lead) já estão cobertos pelo plano e o código não é Rust |
| 45 | [clawpage/clawpage-skill](https://github.com/clawpage/clawpage-skill) | descartar | Repositório sem código real: é um pacote de skills em Markdown para Claude/Codex/Gemini (criar páginas no serviço Clawpage), com apenas um script de empacotamento em shell; nada é Rust nem reaproveitável como mecanismo. |
| 46 | [clawsouls/soul-change-claude-plugin](https://github.com/clawsouls/soul-change-claude-plugin) | descartar | Sem nenhum código: apenas plugin.json, .mcp.json e SKILL.md markdown; nada executável ou reaproveitável. |
| 47 | [clawvisor/cowork-plugins](https://github.com/clawvisor/cowork-plugins) | descartar | Não há nenhum código real: 11 arquivos, zero bytes de código, só Markdown/JSON de empacotamento de plugin Claude (marketplace.json, plugin.json, .mcp.json, SKILL.md) — é propaganda/documentação, não mecânica aproveitável. |
| 48 | [clawwork-ai/clawwork](https://github.com/clawwork-ai/clawwork) | descartar | Cliente desktop/PWA em TypeScript/React/Electron para gateways externos (estilo OpenClaw); é casca de UI sobre gateway de terceiros, sem mecanismo de agentes reaproveitável em Rust que o plano não cubra. |
| 49 | [chaingpt-org/agenticos](https://github.com/chaingpt-org/agenticos) | indisponível | repositório inexistente ou privado |
| 50 | [channyzf6/sessions-dashboard](https://github.com/channyzf6/sessions-dashboard) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### camtrik/agent-trail — garimpar

- Código: 719 arquivos, 177 KB; linguagens: ts 120 arq., tsx 62 arq., mjs 3 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de ingestão incremental de transcrições JSONL/SQLite de agentes externos (cursores com inode/mtime, fallbacks tipados, cache por file_hash) seria referência para os itens 34.2 (rastro vira teste de regressão) e 23.9/37.14 (rastro visual e monitor de execuções), além de inspirar a leitura de sessões de Claude Code/Codex que o F27 já delega. O rollup diário de tokens com atribuição serve ao 16.7/25.2 (cotas e eficiência de custo). Não reimplementar: é TypeScript/Next.js, extrair só o desenho dos cursores e do esquema.
- Já no plano: parcial: 14.6, 23.9, 34.2, 37.14 cobrem rastro/replay interno; ingestão de sessões de agentes externos não está coberta

✓ Serviço de ingest HTTP (Hono) com health/version, descoberta e sincronização de fontes de transcrição de agentes (openclaw, claude-code, codex, commandcode, opencode, qoder) com warmup limitado e sincronização em fundo — `ingest/index.ts` · `initializeSourcesAndSync`
✓ Camada SQLite (better-sqlite3, WAL) com schema verificado (sessions, messages, tool_calls, tool_result_events, subagent_links, turns, session_token_daily, ingest_file_cursors) e migrações versionadas por PRAGMA user_version — `ingest/db/index.ts` · `runMigrations`
✓ Índice FTS5 de conteúdo de mensagens com triggers de sincronização INSERT/DELETE/UPDATE e rebuild — busca textual local sobre sessões — `ingest/db/index.ts` · `fts_messages_content`
✓ Cursores de ingestão incrementais por arquivo com snapshot de identidade (size, mtime, inode, device) e decisões skip_unchanged/incremental_append/full_reparse com motivos de fallback — `ingest/sync/index.ts` · `CursorDecision`
✓ Parser incremental de JSONL com métricas (arquivos analisados, fallbacks, lote SQLite) expostas em rota de debug — `ingest/index.ts` · `getDebugStatus`
✓ Atribuição de uso de tokens por sessão/dia com rollup diário e reconciliação incremental (soma/subtração de totais) — `ingest/sync/index.ts` · `addDailyTokenRollup`
✓ Ligação de subagentes às sessões pai (tabela subagent_links com relação spawned/attached e backfill de linhagem) — `ingest/db/index.ts` · `subagent_links`
✓ Sistema de registro tipado de ferramentas de agente por fonte com gate de capacidade para a UI — `lib/agent-tools/index.ts` · `CapabilityGate`

### cap-js/mcp-server — garimpar

- Código: 122 arquivos, 27 KB; linguagens: js 29 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O desenho da busca híbrida com RRF ponderado e o pipeline de chunking por estrutura são referências concretas para a F22 (busca híbrida BM25+vetor já prevista no item 22.3, mas aqui há implementação testada com fallback quando FTS5 não existe). A validação de corrupção no cache de embeddings (.json + .bin) e a autorização por workspace roots no MCP (parecida com 27.6) também são detalhes aproveitáveis. É JavaScript/CDS, então seria reimplementação em Rust, não dependência.
- Já no plano: 22.2, 22.3, 22.4 (F22); 27.1, 27.6 (F27A); 34.21

✓ Servidor MCP real (SDK oficial) com registro de ferramentas e transporte stdio, nome 'cds-mcp' — `lib/run.js` · `registerTools`
✓ Busca híbrida que funde similaridade de cosseno com BM25 (FTS5) por Reciprocal Rank Fusion ponderado (0.8/0.2) — `lib/embeddings.js` · `hybridSearch`
✓ Fallback de BM25 em JS puro quando FTS5 não está compilado no node:sqlite, com probe no startup — `lib/embeddings.js` · `fullTextSearch`
✓ Embeddings persistidos como Float32Array binário com metadados JSON, validação de corrupção (tamanho, NaN) e limpeza automática — `lib/embeddings.js` · `loadChunks`
✓ Resolução de project path restrita a workspace roots anunciados pelo cliente MCP, com autorização por raiz — `lib/projectPath.js` · `authorizeProjectPath`
✓ Compilação do modelo CDS em worker thread para não bloquear o servidor — `lib/compileModelWorker.js` · `compileModel`
✓ Busca de símbolos do modelo CDS com filtro fuzzy por Levenshtein modificado — `lib/fuzzyTopN.js` · `fuzzyTopN`
✗ Chunker em pipeline de 9 estágios (parse, sectionize, merge, pack, filter, validate) para gerar embeddings de documentação — `lib/capireEmbeddings/chunker/pipeline.js` · `createCapireEmbeddings`

### chan4lk/specclaw — garimpar

- Código: 1376 arquivos, 32 KB; linguagens: sh 41 arq., ts 17 arq., py 4 arq., tsx 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A memória de lições de revisão com consulta por orçamento de tokens, decaimento e compactação, e a proposta de regras aprendidas com aprovação humana, enriquecem o laço de governança (F14) e o curador de memória (32.6). O portão de dry-run antes de gastar plano/empurrar branch reforça o 37.1 (zylos cuidando dos próprios PRs), e o padrão de servidor MCP stdio que reusa o núcleo da CLI serve de referência para o 27A. A verificação GPG+sha256 do binário do agente é útil ao 32.9/35.4.
- Já no plano: 27A/27.2 (servidor MCP stdio), 37.1, 37.3, 37.12, 37.13, 32.6, 34.20, 35.4

✓ Servidor MCP completo por stdio com JSON-RPC 2.0 (initialize, ping, tools/list, tools/call) que expõe o mesmo núcleo da CLI, sem rede — `plugins/specclaw-review/mcp/server.py` · `handle`
✓ Consulta de memória de revisão limitada por orçamento de tokens, apresentada como a única porta de leitura das lições — `plugins/specclaw-review/mcp/server.py` · `memory_query`
✓ Proposição seca de regras recorrentes aprendidas, exigindo aprovação humana antes de aplicar — `plugins/specclaw-review/mcp/server.py` · `learn_propose`
✓ Veredito de revisão só é ok quando limpo com uma passada final na HEAD, com registro de prova de correção (fix_proof) — `plugins/specclaw-review/mcp/server.py` · `review_verdict`
✓ Comandos do painel rodam exclusivamente via ferramenta Bash para que as regras de permissão da sessão decidam; comando negado vai para o prompt do humano — `plugins/specclaw-dash/hooks/act.ts` · `run`
✓ Lançamento da frota com portão de dry-run seguido de confirmação explícita que limpa o plano antes de executar — `plugins/specclaw-dash/hooks/register.tsx` · `launch`
✓ Painel lê transcrições de sessão e subagentes dos últimos 7 dias (com teto de 4 MiB por arquivo) para resumir uso de tokens — `plugins/specclaw-dash/hooks/read.ts` · `readTokens`
✓ Provisionamento da frota verifica binário do agente por assinatura GPG do manifest e checksum sha256 antes de instalar — `plugins/specclaw-fleet/image/claude-fetch.sh` · `verify_manifest`

### chanjoongx/reflect — garimpar

- Código: 174 arquivos, 59 KB; linguagens: ts 57 arq., tsx 34 arq., mjs 5 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de política de disparo por acumulador de pushbacks e a orientação com expiração em turnos servem ao F37.3 (ganchos do laço do agente) e ao item 34.11/37.9 (conselho/juiz consultados só quando vale). O teto de gasto por sessão com cobrança conservadora reforça o 35.2 (gasto aprovado e contabilizado). O redator de PII é uma referência para o 35.7 (filtro de dados sensíveis antes do provedor), embora o zylos já tenha egress no F14.3.
- Já no plano: 35.2, 35.7, F14.3, F37.3, 37.9

✓ Hooks do Claude Code em seis modos (session-start, prompt, judge, tool, tool-failed, stop) que nunca bloqueiam nem falham o turno do desenvolvedor, sempre exit 0, registrando eventos por sessão — `src/hook/run.ts` · `runHook`
✓ Política de disparo configurável por acumulador de pushbacks (janela de turnos, ex. 2 pushbacks em 6 turnos) que decide quando acionar a reflexão — `src/trigger/accumulator.ts` · `Accumulator`
✓ Juiz assíncrono que classifica o turno (pushback vs. não) com modelo barato, iniciando a reflexão em worker destacado que sobrevive ao hook — `src/hook/run.ts` · `spawnWorker`
✓ Teto de gasto por sessão em USD com cobrança conservadora: modelo desconhecido é cobrado ao preço mais caro da tabela para não furar o cap — `src/pricing.ts` · `capCostUSD`
✓ Redator de PII por regex (chaves Anthropic/GitHub/Slack/AWS, e-mails, telefones, caminhos) aplicado a tudo que é armazenado ou enviado à API — `src/redact.ts` · `redactString`
✓ Orientação entregue ao agente tem validade em turnos e re-entrega após compactação/retomada de sessão — `src/hook/run.ts` · `activeGuidance`
✓ Truncamento seguro de UTF-16 que não quebra surrogate pairs, evitando erro 'no low surrogate' da API em mensagens truncadas — `src/redact.ts` · `safeTruncate`
✓ CLI de diagnóstico e controle (status, manual, doctor, init, off/on) que inspeciona o estado por sessão e escreve/removes hooks no settings.local.json — `src/cli/cli.ts` · `cmdDoctor`

### chardigio/pappardelle — garimpar

- Código: 882 arquivos, 177 KB; linguagens: ts 293 arq., sh 39 arq., py 29 arq., tsx 24 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de porta TerminalBackend/TerminalRuntime com lease de envio (HC_SEND_LEASE_MS) e a classificação de estado do agente (idle/working/done/blocked/error com bloqueio permission/question/auth) servem de referência para o F37.14 (monitor de processo longo), o F31 (presença/estado do coordenador) e o 32.10 (painel de agentes paralelos com worktree).
- Já no plano: F31 (31.6, 31.7), F37 37.14, 32.10, 35.5

✓ TUI em React/OpenTUI gerencia uma lista de espaços (worktrees tmux) com agentes, relatórios de status e polling de status dos espaços — `source/app.tsx` · `useRailStatusPolling`
✓ CLI com subcomandos que inclui instalação de servidor MCP e verbo de supervisão de agentes — `source/cli.tsx` · `installMcpServer`
✓ Abstração de runtime de terminal (tmux ou herdr-core) com envio de texto/teclas ao agente, lease de envio contra envio órfão e fatos do agente (cwd, saída, geração) — `source/herdr/runtime.ts` · `herdrRuntime`
✓ Classifica estado do programa do agente (idle/working/done/blocked/error) e tipo de bloqueio (permission, question, auth) a partir do status do terminal — `source/herdr/runtime.ts` · `BLOCKING_KINDS`
✓ Fábrica singleton de provedores de tracker de issues (Linear, Jira, Beads) e host de VCS (GitHub, GitLab) com cache por chave de config — `source/providers/index.ts` · `createIssueTracker`
✓ Guarda títulos de issues lidos por espaço, escrevendo só os que mudaram para não sobrescrever estado ilegível — `source/providers/index.ts` · `recordIssueTitles`
✓ Remoção automática de espaços concluídos com diálogo de confirmação em lote para kill de espaços done — `source/app.tsx` · `findSpacesToAutoRemove`
✓ Porta de backend desacoplando a TUI dos multiplexadores de terminal (LayoutSession, TerminalBackend, TerminalRuntime) — `source/herdr/runtime.ts` · `TerminalRuntime`

### chopratejas/headroom — garimpar

- Código: 2927 arquivos, 121 KB; linguagens: py 682 arq., rs 161 arq., ts 42 arq., sh 17 arq., mjs 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão CCR (comprimir na resposta, guardar original por hash e servir via ferramenta de recuperação) e os esmagadores de JSON/diff/log do smart_crusher servem ao item 25.2 (eficiência de tokens) e ao 35.8 (poda de contexto em camadas). O módulo de estabilização de cache do proxy (cache_stabilization) pode informar o 37.7 (cache de prompt nos provedores). O harness de paridade com fixtures é um bom modelo para o detector de simulação e testes de regressão herméticos (13.5, 34.2).
- Já no plano: 25.2, 35.8, 37.7, 13.5, 34.2

✓ Store CCR de compressão com put/get por hash, backends em memória, SQLite e Redis, TTL de 30 min com janela deslizante de vida máxima — `crates/headroom-core/src/ccr/mod.rs` · `CcrStore`
✓ Chave canônica CCR via BLAKE3 truncada a 24 hex, com marcador <<ccr:HASH>> injetado no conteúdo comprimido para recuperação posterior — `crates/headroom-core/src/ccr/mod.rs` · `compute_key`
✓ Harness de paridade que compara a porta Rust contra fixtures JSON gravados do Python, com comparadores reais por transformação — `crates/headroom-parity/src/lib.rs` · `TransformComparator`
✓ Proxy reverso transparente com política de bind que exige token ou reconhecimento explícito para escuta não-loopback — `crates/headroom-proxy/src/main.rs` · `check_bind_policy`
✓ Aquecimento em segundo plano dos compressores live-zone para não carregar sessão ONNX de ~261 MB no caminho da requisição — `crates/headroom-proxy/src/main.rs` · `warm_live_zone_compressors`
✓ Bindings PyO3 exportam SmartCrusher, DiffCompressor e DocumentCompactor com resultados de compressão e hash CCR — `crates/headroom-py/src/lib.rs` · `RustSmartCrusher`
✓ Módulo crate raiz sem unsafe, exportando o contador de blocos congelados de cache usado pelo dispatcher live-zone — `crates/headroom-core/src/lib.rs` · `compute_frozen_count`
✓ Compactor de documentos com pipeline de classificação/compactação/formatador no smart_crusher — `crates/headroom-py/src/lib.rs` · `DocumentCompactor`

### cisco-ai-defense/defenseclaw — garimpar

- Código: 18281 arquivos, 100 KB; linguagens: go 4674 arq., py 691 arq., sh 189 arq., tsx 127 arq., ts 102 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de guard de hook (interceptar tool call do Claude Code/Codex, consultar um juiz de política com prazo, detectar reinício/outage do gateway) é o par concreto do item 37.3 e do laço de governança do F14, com detalhes de transporte e diagnóstico que valem consulta. O padrão de erro inicial legível via JSON-RPC no guard ACP também é útil ao zylos-acp do 27.15. O resto (ciclo de vida empresarial Windows, enterprise setup, benchmarks de detecção S7) não se aplica.
- Já no plano: 37.3, F14, 27.15/27.16 (ACP), F26 (segurança), F22 (avaliação); o guard de hook com juiz e o transporte per-user não têm item equivalente

✓ Guarda ACP que age como proxy entre editor e agente, respondendo a primeira requisição JSON-RPC com erro legível quando não consegue iniciar (firstRequestWait/startupLinger) — `cmd/defenseclaw-acp/main.go` · `answerFirstRequest`
✓ Decide o avaliador do gateway por tipo de deployment (Secure Client vs standalone gerenciado) antes de enviar o challenge — `cmd/defenseclaw-acp/main.go` · `guardDeployment`
✓ Launcher-guard do Windows que interpola hooks do Claude Code, Codex, Devin e Cowork, despachando por modo de invocação — `cmd/defenseclaw-hook-guard/main.go` · `ParseInvocationMode`
✓ Transporte POSIX de hook per-user que envia requisição emoldurada ao gateway com limite de entrada e cabeçalho de prazo para o juiz de tool call responder dentro do timeout — `cmd/defenseclaw-hook-post/main.go` · `PostPerUserHook`
✓ Detecção de outage de reinício do gateway durante a chamada: amostra o lock de start e prova que o peer mudou antes do deadline — `cmd/defenseclaw-hook-post/main.go` · `observeGatewayStartDuringCall`
✓ Fallback no Unix que só usa o hook nativo quando o guard companion não responde à checagem de capability, evitando decisão dupla — `cmd/defenseclaw-hook-user/main.go` · `runFallbackGuardAt`
✓ Setup empresarial com payload assinado lido como trailer do EXE em tempo de execução, com pinos SHA-256 por flavor — `cmd/defenseclaw-enterprise-setup/main.go` · `standalonePayloadBinding`

### citrolabs/ego-lite — garimpar

- Código: 297 arquivos, 48 KB; linguagens: mjs 73 arq., ts 45 arq., js 18 arq., sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de snapshot com refs persistentes (@e1) e os workflows de retomada (upload, diálogo, falha) servem de referência de design para o item 34.24 (página como árvore de acessibilidade com refs). O conceito de learnings por site com manifest de ferramentas valida o modelo de skills do 37.12/32.6. O laço do linear-autofix (worktree + revisão em loop + kill switch) é referência menor para o 37.1/37.15.
- Já no plano: 34.24, 37.12, 37.15, 37.1, 32.6, 35.9

✓ SDK embutido que instala helpers assíncronos no host, com guard contra dupla instalação via Symbol.for e descarte de callbacks nativos — `package/ego-browser/src/index.ts` · `installEgoSdk`
✓ CLI que executa script JS do agente via AsyncFunction, com buffer de saída descartável em hard stop e recuperação de localização de erro de sintaxe usando acorn — `package/ego-browser/src/run.ts` · `runMain`
✓ Carregamento de 'learnings' por domínio: notas, ferramentas node e browser declaradas em manifest, com execução dinâmica de tool por callable e validação de caminho relativo seguro — `package/ego-browser/src/learning/index.ts` · `loadLearnedContext`
✓ Registro de refs (@e1) de página que preserva identidade de elemento entre snapshots parciais, com workflows de preparo/retomada para diálogo, falha de ação e upload — `package/ego-browser/scripts/real-browser-e2e/cases/index.mjs` · `pageRefIdentityCase`
✓ Suite E2E de navegador real com ~80 casos (popups, OOPIF, workers, downloads retomáveis, wheel trap, Playwright selector compatibility) — `package/ego-browser/scripts/real-browser-e2e/cases/index.mjs` · `e2eCases`
✓ Plugin multi-host (OpenCode 1/2, Claude/Codex/Cursor) que registra a skill a partir do frontmatter do SKILL.md — `plugins/ego/index.js` · `setup`
✓ Ferramenta separada de laço autônomo de tickets: triagem → implementação em worktree → PR → loop de revisão, com kill switch e pausa por limite de uso — `tools/linear-autofix/src/cli.mjs` · `daemon`

### civitas-cerebrum/jarvis-plugin — garimpar

- Código: 50 arquivos, 40 KB; linguagens: ts 22 arq., js 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Serve como referência de pipeline de voz local (VAD→verificação de locutor→STT→fila→TTS com interrupção) exposto via MCP stdio, algo que o plano não cobre em nenhuma fase (F22 é memória/RAG, não voz). O código é TypeScript/SoX, então o valor é de desenho e escolha de modelos (sherpa-onnx, Kokoro, silero, wespeaker) para uma futura ferramenta de voz do zylos em Rust, não de cópia direta.
- Já no plano: não

✓ Pipeline de voz completo via sherpa-onnx-node: VAD silero, STT whisper tiny.en, TTS Kokoro com fallback para Piper VITS, denoiser GTCRN opcional — `src/pipeline/orchestrator.ts` · `createOrchestrator`
✓ Verificação de locutor por embedding (wespeaker resnet34) com limite de rejeições consecutivas e refino passivo do perfil de voz — `src/pipeline/orchestrator.ts` · `isVerifiedSpeaker`
✓ Captura de áudio quebrando subprocess SoX (rec) em chunks Float32 de 512 amostras a 16 kHz com buffer de resto entre leituras — `src/audio/capture.ts` · `createAudioCapture`
✓ Reprodução de PCM 16-bit via SoX play usando arquivo temporário para evitar truncamento em pipes, com interrupção e retorno { interrupted } — `src/audio/playback.ts` · `createAudioPlayback`
✓ Servidor MCP sobre JSON-RPC implementado à mão com readline no stdin (initialize, tools/list, tools/call), protocolo 2024-11-05 — `src/mcp/entry.ts` · `initMcpServer`
✓ Enrollment de perfil de voz por frases com embeddings acumulados e armazenamento/recuperação de perfil em disco — `src/profile/enrollment.ts` · `createEnrollmentSession`
✓ Fila de transcrição com modos (push-to-talk/pausa), profundidade máxima e notificação de atividade de fala para evitar corte durante latência do STT — `src/pipeline/queue.ts` · `createTranscriptionQueue`
✓ Logger em anel com escopos, níveis e filtro por contagem/escopo/nível, reutilizável como padrão de log in-process — `src/logging/logger.ts` · `createLogger`

### claude-code-best/claude-code — garimpar

- Código: 3563 arquivos, 277 KB; linguagens: ts 2068 arq., tsx 691 arq., js 12 arq., sh 3 arq., ps1 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Referência de design para itens do F37: supervisor do daemon com backoff e estacionamento de workers (F20), modos de permissão nomeados (37.4), modo proativo/agenda (32.7/35.5) e gate de features em build. A ponte ACP WebSocket→agente filho (acp-link) tem mecanismo concreto para o 27.15/27.25. Não há código Rust reaproveitável diretamente — só lições e contratos de protocolo.
- Já no plano: F20 (daemon/supervisor), F37 (37.3, 37.4, 37.13, 37.20), F27 (27.15–27.28, ACP), 32.7/35.5 (proatividade)

✓ Daemon com supervisor que spawna workers filho, reinicia em crash com backoff exponencial (2s a 120s), estaciona worker após falhas rápidas e trata código 78 como erro permanente — `src/daemon/main.ts` · `runSupervisor`
✓ Modo proativo dirigido por ticks: máquina de estados inactive/active/paused, injeção de prompts <tick> quando o usuário está ocioso, bloqueio de ticks em erro de API para evitar laço runaway — `src/proactive/index.ts` · `shouldTick`
✓ Modo agente ACP via stdio com fast-path na CLI, gated por feature flag de build (dead code elimination) — `src/entrypoints/cli.tsx` · `runAcpAgent`
✓ Servidor proxy ACP que faz ponte entre clientes WebSocket/JSON-RPC 2.0 e um processo agente ACP filho, com envelope legado {type,payload} e resolução de permission mode — `packages/acp-link/src/server.ts` · `startServer`
✓ Modo assistente (KAIROS) que pré-cria um time em processo para spawnar teammates sem TeamCreate, com arquivo de time, cor por agente e reset de lista de tarefas — `src/assistant/index.ts` · `initializeAssistantTeam`
✓ Setup de inicialização com prefetch paralelo (keychain macOS, MDM via plutil/reg query) e profiler de checkpoint para reduzir tempo de startup — `src/main.tsx` · `startKeychainPrefetch`
✓ Permissões com modos nomeados e preparação em camadas: parse de lista de ferramentas, remoção de permissões perigosas e verificação de acesso para modo automático — `src/main.tsx` · `initializeToolPermissionContext`
✓ Modo bridge/controle remoto com checagem de política organizacional antes de habilitar e validação de versão mínima — `src/entrypoints/cli.tsx` · `bridgeMain`

### caiopizzol/brand.md — descartar

- Código: 27 arquivos, 0 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exemplos são apenas documentos de design em Markdown — `examples/marginalia/BRAND.md` · `BRAND.md`
✗ Único arquivo de código é um servidor TypeScript mínimo do site — `site/server.ts` · `server`
✗ Distribuição como plugin/skill do Claude, não como biblioteca Rust — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Núcleo é uma especificação escrita, não implementação — `spec/brand-md.md` · `brand-md.md`
✗ Skill em Markdown puro, sem lógica executável — `skills/brand/SKILL.md` · `SKILL.md`
✗ Site estático em HTML/CSS sem lógica de domínio — `site/index.html` · `index.html`

### camilooscargbaptista/cto-toolkit — descartar

- Código: 130 arquivos, 29 KB; linguagens: sh 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código: os scripts shell são wrappers frágeis sobre grep/git voltados a projetos TypeScript/Java, e as skills são prosa de processo de engenharia. No máximo, inspiração de checklist já coberta pelas fases de qualidade do plano.
- Já no plano: F26 (qualidade e segurança), 13.9 (cargo deny/auditoria), 37.12 (skills) já cobrem os temas; nada do mecanismo concreto é necessário

✓ Todo o conteúdo são documentos SKILL.md de revisão por linguagem (Rust, Go, Python, Swift, Flutter, C#), sem implementação em Rust no repositório — `rust-review/SKILL.md` · `SKILL.md`
✓ Script que compara especificações OpenAPI atual e anterior via git/diff para detectar endpoints removidos como breaking changes — `scripts/api-breaking-changes.sh` · `REMOVED`
✓ Lint de arquitetura por grep que valida fronteiras de camadas (domain não importa infrastructure/controller) e acesso direto a banco — `scripts/architecture-lint.sh` · `DOMAIN_TO_INFRA`
✓ Scan de conformidade que procura PII (CPF/CNPJ) em logs, segredos hardcoded e chaves AWS (AKIA) no código — `scripts/compliance-scan.sh` · `AWS_KEYS`
✓ Coletor de métricas DORA que deriva frequência de deploy e lead time do histórico git — `scripts/dora-collect.sh` · `TOTAL_DEPLOYS`
✓ Verificador de migrações que aponta DROP TABLE, CREATE INDEX sem CONCURRENTLY e ausência de rollback — `scripts/migration-check.sh` · `MIGRATION_FILES`
✓ Script que copia SKILL.md para a pasta de skills de outros agentes (.claude/skills, .gemini/antigravity/skills) — `scripts/sync-skills.sh` · `TARGET_SKILLS`
✗ Coleção é empacotada como plugin/marketplace do Claude, não como crate ou binário — `.claude-plugin/marketplace.json` · `plugin.json`

### canoo/agent-nexus — descartar

- Código: 158 arquivos, 66 KB; linguagens: go 26 arq., mjs 9 arq., sh 8 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada estrutural: é ecossistema Bash/Go/Node acoplado a CLIs específicos (Claude, Kiro, Gemini, 'agy'). A ideia de fast-path determinístico para tarefas triviais já tem análogo melhor no 25.2/34.22 do plano.
- Já no plano: F27 (27A servidor MCP, 27.8-27.13 agentes externos como ferramentas e cérebro), F28A (28.1-28.6 provedores locais/Ollama), 34.22 (modelo forte planeja, barato executa)

✓ Servidor MCP em Node que expõe ferramentas de delegação a Ollama local (commit-msg, boilerplate, lint-fix) com health check e telemetria em SQLite — `tools/mcp/server.mjs` · `callOllama`
✓ Roteador por palavras-chave que classifica o prompt em simples/média/complexa e despacha para rota local (script bash) ou agente em nuvem ('agy') — `tools/tui/router.go` · `classifyPrompt`
✓ Atalhos determinísticos que geram mensagem de commit sem inferência (rename, bump de versão, lockfile, deleção) — `tools/mcp/server.mjs` · `fastPathCommitMsg`
✓ TUI em Go (bubbletea) com telas de instalação, configuração, saúde, log de tarefas e painel de uso — `tools/tui/main.go` · `initialModel`
✓ Memória de projeto como arquivos Markdown em disco, navegáveis pela TUI com busca por substring — `tools/tui/memory.go` · `loadMemoryEntries`
✓ Escrita idempotente e fail-closed de configuração mcpServers de terceiros (Kiro, Gemini, Claude Code) — `scripts/mcp-merge.js` · `writeConfig`
✓ Instalador que baixa binário, verifica checksum e clona o repositório, além de criar symlinks de personas/CLAUDE.md nos diretórios dos CLIs — `install.sh` · `download_binary`
✗ Migrações SQL do armazenamento de observabilidade do MCP — `tools/mcp/migrations/001_observability.sql` · `001_observability`

### canva-sdks/canva-skills — descartar

- Código: 47 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um pacote de plugins/skills documentais para Canva, sem nenhum arquivo de código (bytes de código: nenhuma) — `README.md` · `não se aplica (arquivo sem símbolos de código)`
✗ Catálogo de distribuição de plugin para o marketplace do Claude — `.claude-plugin/marketplace.json` · `não se aplica (JSON de metadados, sem código)`
✗ Configuração MCP que aponta para o serviço MCP do Canva, não implementa servidor próprio — `plugins/canva/.mcp.json` · `não se aplica (JSON de configuração)`
✗ Skills são apenas instruções em Markdown (ex.: canva-cli, canva-bulk-create) sem implementação executável no repositório — `plugins/canva/skills/canva-cli/SKILL.md` · `não se aplica (documento Markdown)`
✗ Plugin declarado só por JSON de metadados, sem fonte — `plugins/canva/plugin.json` · `não se aplica (JSON de metadados)`
✗ Há skills desativadas em pasta separada, todas também só Markdown — `plugins/canva/inactive-skills/generate-deck/SKILL.md` · `não se aplica (documento Markdown)`

### carboneio/carbone-skill — descartar

- Código: 61 arquivos, 47 KB; linguagens: mjs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida manifestos JSON contra esquemas Agent Plugins 1.0.0 com Ajv e recusa chaves 'extensions' no mcp.json do repositório — `scripts/validate.mjs` · `check`
✓ Constrói um branch dedicado ao diretório de plugins do Claude copiando blobs do git e validando regras de extensão de arquivo e campos de servidor MCP permitidos — `scripts/build-claude-branch.mjs` · `build-claude-branch`
✓ Empacota a pasta skills/carbone em carbone.skill e um ZIP para ChatGPT, injetando bloco de auth OpenAI no mcp.json somente no artefato — `scripts/build-zips.mjs` · `withOpenAiAuth`
✓ Edita a versão compartilhada de forma cirúrgica em múltiplos manifestos e no front matter do SKILL.md, verificando que nenhum outro byte mudou — `scripts/bump-version.mjs` · `parseFrontMatter`
✓ Faz parsing do front matter YAML do SKILL.md com checagem de chaves duplicadas e lista arquivos rastreados pelo git — `scripts/lib.mjs` · `listRepoFiles`
✓ Conteúdo do skill é apenas documentação de referência (formatters, templates docx/xlsx/pdf etc.), sem código executável de agente — `skills/carbone/SKILL.md` · `metadata`
✓ A única integração com provedores é apontar mcpServers.carbone para a URL remota https://mcp.carbone.io em quatro formatos de manifesto — `scripts/validate.mjs` · `MCP_URL`

### carolinacherry/github-talent-mcp — descartar

- Código: 58 arquivos, 52 KB; linguagens: py 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um produto de recrutamento em Python. Apenas padrões triviais (cache com TTL, backoff de rate limit) já são corriqueiros e cobertos pelo plano.
- Já no plano: 27.1-27.6 e 37.16 (servidor/cliente MCP completos) já cobrem a infraestrutura MCP; F34/F35 cobrem integração com GitHub muito além disso

✓ Servidor FastMCP que expõe 9 ferramentas de sourcing de desenvolvedores via transporte stdio — `src/github_talent_mcp/server.py` · `plan_search`
✓ Cálculo de score de atividade 0-205 com piso de reputação por seguidores/estrelas — `src/github_talent_mcp/scoring.py` · `compute_activity_score`
✓ Score de JD por dimensões (tech, senioridade, OSS, liderança) com lacunas e perguntas de entrevista — `src/github_talent_mcp/scoring.py` · `score_jd_dimensions`
✓ Oferta condicional de dashboard embutida no resultado da ferramenta via bloco next_action — `src/github_talent_mcp/tools/_offer.py` · `_attach_offer`
✓ Pontuação em lote (até 100 usuários) com estimativa de chamadas de API e saída markdown/CSV — `src/github_talent_mcp/tools/bulk.py` · `bulk_score`
✓ Comparação de 2-5 candidatos com vencedores por dimensão e recomendação — `src/github_talent_mcp/tools/compare.py` · `compare_candidates`
✓ Contagem real de commits/PRs via Search API em vez de Events API — `src/github_talent_mcp/github_client.py` · `search_commit_count`
✗ Cliente GitHub com cache em memória (TTL 300 s) e backoff respeitando Retry-After/X-RateLimit-Reset com teto de espera — `src/github_talent_mcp/github_client.py` · `GitHubClient._get`

### carta/plugins — descartar

- Código: 1092 arquivos, 130 KB; linguagens: js 243 arq., jsx 201 arq., py 153 arq., sh 4 arq., mjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ App React de compensação com abas controladas por flags de dados e por um flag de staff gravado no snapshot (o próprio comentário admite que não é checagem de segurança) — `plugins/carta-cap-table/skills/carta-compensation-app/app/src/App.jsx` · `staffPreviewEnabled`
✓ Funções puras de visibilidade e identidade exportadas só para testes de integração do plano de grants — `plugins/carta-cap-table/skills/carta-compensation-app/app/src/App.jsx` · `plannerVisible`
✓ Dashboard de relatórios com rota por caminho de URL e fechamento de sessão de chat via POST /api/chat/close — `plugins/carta-investors/skills/carta-manco-reporting/app/src/App.jsx` · `resetChat`
✓ Aplicação de modelagem de fundos roda em iframe e se comunica com o shell externo por postMessage (rota e título) — `plugins/carta-investors/skills/carta-fund-modeling/app/src/App.jsx` · `postToOuter`
✓ Routing de abas com useSyncExternalStore sobre histórico de navegação do navegador — `plugins/carta-investors/skills/carta-fund-modeling/app/src/App.jsx` · `useTabRoute`
✓ Scripts Python de exportação/persistência de relatórios Excel ligados às skills — `plugins/carta-cap-table/skills/carta-reporting-excel/scripts/excel_exporter.py` · `excel_exporter`
✗ main.jsx que resolve token por lançamento (?t=), persiste em localStorage e injeta cabeçalho X-Dash-Token em todos os fetches /api — `plugins/carta-investors/skills/carta-portfolio-analytics-app/app/src/main.jsx` · `installApiAuth`
✗ Maioria do repositório é SKILL.md e referências em Markdown (instruções em prosa para o Claude), não biblioteca de código — `plugins/carta-cap-table/skills/carta-reporting/SKILL.md` · `SKILL.md`

### cashflow-tech/plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório inteiro são arquivos .md/.json de configuração e skills; 0 bytes de código e nenhuma linguagem detectada — `README.md` · `marketplace`
✓ Configuração de plugin do Claude Code com manifesto de marketplace, não um projeto de agentes próprio — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração MCP apenas apontando servidores externos, sem implementação de servidor/cliente MCP — `.mcp.json` · `mcpServers`
✓ Skill de detecção de vazamentos financeiros só com texto de instrução e referências — `skills/leaks/SKILL.md` · `leaks`
✓ Avaliação da skill de vazamentos é um JSON de casos de teste, não código executável — `skills/leaks/evals/evals.json` · `evals`
✓ Formato de skills empacotadas para marketplace do Claude Code, sem executor, memória, sandbox ou orquestração — `.claude-plugin/marketplace.json` · `owner`
✗ Skills de domínio financeiro (benefícios, cartões, dívidas, impostos) em Markdown puro — `skills/taxes/SKILL.md` · `SKILL`

### cellcog/cellcog-plugin — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É apenas empacotamento de prompts para uma API externa de geração multimídia; nenhum mecanismo, algoritmo ou integração aproveitável.
- Já no plano: não

✓ O repositório é um plugin para Claude/Agent Skills cujo conteúdo inteiro são 29 arquivos, todos Markdown/JSON de configuração e documentação, com 0 bytes de código em qualquer linguagem — `README.md` · `cellcog`
✗ A árvore não contém nenhum arquivo .rs, .py, .ts ou similar; os únicos arquivos executáveis são definições declarativas de skills — `.claude-plugin/plugin.json` · `plugin.json`
✗ Cada 'skill' é um SKILL.md que descreve capacidades (imagem, vídeo, música, PDF) de uma API externa chamada cellcog, sem implementação — `skills/cellcog/SKILL.md` · `SKILL.md`
✗ Não há trechos de código central: o resumo explicitlya '(nenhum arquivo de código encontrado)' — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Os arquivos de comando e regras são prompts em Markdown (setup e roteamento), não lógica programável — `commands/cellcog-setup.md` · `cellcog-setup.md`
✗ Licença MIT presente, mas sem código a que ela se aplique — `LICENSE` · `LICENSE`

### cemde/scientific-coding-skill — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 9 arquivos, todos JSON de metadados, LICENSE, README, SKILL.md e exemplos em Markdown; nenhuma linguagem de código (0 bytes) — `README.md` · `README`
✓ Plugin empacotado para marketplace do Claude Code, não biblioteca nem ferramenta — `.claude-plugin/plugin.json` · `plugin`
✗ A skill é só texto instrucional em Markdown para análise científica — `skills/scientific-coding/SKILL.md` · `SKILL.md`
✗ Exemplos de uso em prosa (erros comuns e análise completa), não testes nem código — `skills/scientific-coding/examples/common-mistakes.md` · `common-mistakes.md`
✗ Metadados de citação acadêmica, sem relevância executável — `CITATION.cff` · `CITATION.cff`
✗ Sem fonte Rust/TS/Python: nada de função, struct ou mecanismo para reaproveitar — `skills/scientific-coding/examples/full-analysis.md` · `full-analysis.md`

### ceramicteam/ceramic-claude-code-plugins — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um marketplace de plugins do Claude Code, definido só por JSON de manifesto, sem código fonte — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Existe apenas um plugin chamado 'search', declarado por manifesto, sem implementação — `plugins/search/.claude-plugin/plugin.json` · `plugin.json`
✗ O plugin depende de um servidor MCP externo via configuração, não traz servidor próprio — `plugins/search/.mcp.json` · `.mcp.json`
✗ A funcionalidade do plugin é uma skill em Markdown puro (instruções para o modelo), não código executável — `plugins/search/skills/search/SKILL.md` · `SKILL.md`
✗ Há um workflow de CI, mas sem código para testar/buildar no repositório — `.github/workflows/ci.yml` · `ci.yml`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### cfirz/agent-advisor — descartar

- Código: 31 arquivos, 64 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é um dashboard de observação de subagentes do Claude Code em JS puro, dependente dos hooks do Claude Code. As ideias (métricas por agente, log de atividade, worktrees agrupadas) já estão cobertas pelo rastro do F14, painel de agentes paralelos (32.10), monitor de processo longo (37.14) e rastro visual estilo LangSmith (23.9).
- Já no plano: F14 (14.4, 14.6, 14.8), 23.9, 32.10, 37.13, 37.14

✓ Servidor HTTP zero-dependency que recebe eventos de hooks do Claude Code via POST e empurra atualizações a navegadores via WebSocket implementado à mão — `server/server.mjs` · `broadcast`
✓ Estado isolado por projeto (workspace) com registro de projetos em projects.json e normalização de caminhos — `server/server.mjs` · `ProjectState`
✓ Métricas por tipo de agente (execuções, erros, tokens, frequência de ferramentas) persistidas em JSON com gravação debounced — `server/server.mjs` · `recordAgentRun`
✓ Escrita de arquivos de sugestão com validação de caminho contra traversal e gravação atômica via rename de .tmp — `server/server.mjs` · `validateSuggestionPath`
✓ Instalador que registra marketplace/plugin e injeta hooks HTTP (PreToolUse, SubagentStart etc.) no settings.json do Claude Code — `scripts/install.mjs` · `hookDefs`
✓ Agrupa execuções de worktrees (.claude/worktrees/) no projeto pai por resolução de caminho — `server/server.mjs` · `resolveWorktreeParentCwd`

### chaingpt-org/chaingpt-claude-skill — descartar

- Código: 386 arquivos, 47 KB; linguagens: ts 83 arq., mjs 7 arq., py 2 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um pacote de ferramentas Web3 em TypeScript para Claude Code, domínio que o zylos não planeja cobrir. A única ideia afim (camada determinística de confirmação fora do modelo e launcher fail-closed) já está coberta pela governança do F14 e pela segurança do F26/F35.
- Já no plano: F14 (governança/perfil de ferramenta), 34.1 (classificador determinístico de risco), F26 (segurança), 35.1 (recibos de execução)

✓ Servidor MCP com roteamento de ~40 módulos de ferramentas por prefixo de nome (chaingpt_chat, chaingpt_dex, chaingpt_tron etc.) sobre o SDK oficial do MCP em stdio — `mcp-server/src/index.ts` · `handleChatTool`
✓ Validador de argumentos de ferramenta gerado a partir dos esquemas declarados na lista TOOLS, aplicado antes do roteamento — `mcp-server/src/index.ts` · `toolArgsValidator`
✓ Gancho PreToolUse fora do modelo que força confirmação humana ('ask') para ações que movem fundos reais (sign_and_send, userOp, ordens assinadas), falhando em 'deny' se o próprio gancho quebrar — `hooks/mainnet-guard.js` · `hookSpecificOutput`
✓ Launcher fail-closed que bloqueia a inicialização do servidor MCP se dependências revisadas não estiverem instaladas, sem jamais invocar npm/npx automaticamente — `mcp-server/launch.mjs` · `manifest`
✓ Script de CI que gera e verifica catálogo de ferramentas/skills e confere se README e marketplace.json estão em sincronia com a contagem real — `scripts/check-catalog.mjs` · `toolsByModule`
✓ Script que extrai e compila todos os blocos Solidity de patterns/*.md com solc, falando o CI se algum snippet de referência não compilar — `scripts/check-patterns.mjs` · `extractSolidityBlocks`
✓ Mock server Express que simula a API da ChainGPT (chat SSE, NFT, créditos) apenas para testes, não é produto — `mock-server/src/index.ts` · `logRequest`

### chanjoongx/mdbrain — descartar

- Código: 59 arquivos, 39 KB; linguagens: js 4 arq., ps1 3 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O 'código' central é um instalador Node que apenas copia arquivos de protocolo (.md) e faz append de um snippet no CLAUDE.md — não há motor de agentes nem lógica de execução — `lib/install.js` · `install`
✓ Comando de varredura só lista e classifica arquivos .md como protocolos/memória/legado, de forma somente leitura — `lib/scan.js` · `scan`
✓ CLI do pacote é só entrada de argumentos para install/scan --version/--help — `bin/stetkeep.js` · `main`
✓ Hook de segurança em shell que nega edição de caminhos protegidos e comandos destrutivos via regex grep, dependente do ecossistema Claude Code — `hooks/safety-net.sh` · `emit_decision`
✓ Validador PowerShell que apenas testa existência de arquivos e frontmatter de agentes/comandos .md — `validators/validate-protocol.ps1` · `Section`
✓ Agente 'brain-router' e comandos como craft-audit são arquivos Markdown de prompt, não código — `.claude/agents/brain-router.md` · `brain-router`
✓ Todo o repositório (59 arquivos, 39 KB) é JS/PS1/SH de suporte a documentação e hooks; nenhum código Rust e nenhuma arquitetura de orquestração executável — `package.json` · `stetkeep`

### chanjoongx/stetkeep — descartar

- Código: 59 arquivos, 39 KB; linguagens: js 4 arq., ps1 3 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A única ideia com valor é o hook de proteção de caminhos com decisão allow/ask/deny antes de Edit/Write/Bash, conceitualmente próximo do item 37.3 do plano (ganchos do laço do agente) e do F14 — mas implementado em shell/PowerShell, não portável direto. O resto é empacotamento de prompts.
- Já no plano: 37.3 (ganchos do laço do agente), 14.2/14.3 (perfil da ferramenta e egress), 32.8 (política declarativa)

✓ CLI em Node com dois comandos (install/scan) que só copia e lista arquivos Markdown, sem lógica de agentes — `bin/stetkeep.js` · `main`
✓ Instalador que copia arquivos de protocolo e anexa snippet de bootstrap ao CLAUDE.md, com modos coexist/merge/fresh — `lib/install.js` · `install`
✓ Varredura read-only que classifica .md em protocols/memory/legacy e checa existência de arquivos do Safety Net — `lib/scan.js` · `scan`
✓ Hook PreToolUse em shell que bloqueia edição em caminhos protegidos (.craftignore/.perfignore) e comandos Bash destrutivos, emitindo decisão JSON allow/ask/deny — `hooks/safety-net.sh` · `emit_decision`
✓ Versão PowerShell do mesmo hook, com detecção de bypass via redirecionamento e tee em zonas protegidas — `hooks/safety-net.ps1` · `Send-Decision`
✓ Validador que verifica instalação do protocolo (arquivos, subagentes, comandos, hook, settings) e testa invocação do hook — `validators/validate-protocol.sh` · `section`
✗ Regras anti-padrão e disciplina de performance vivem como documentos Markdown, não como código executável — `.claude/rules/craft-rules.md` · `craft-rules`

### charlesjones-dev/claude-code-plugins-dev — descartar

- Código: 274 arquivos, 76 KB; linguagens: py 9 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de CI que valida consistência entre catálogos de marketplace e manifests de plugin, não é runtime de agente — `scripts/check-manifests.py` · `check_root_manifest`
✓ Teste em Python do helper de regras que renderiza templates com Mustache e verifica sha256 do catálogo — `scripts/test-rules-library.py` · `check_renders`
✓ Teste que roda crawl_facts.py contra amostras de robots.txt, páginas e sitemaps para auditoria SEO — `scripts/test-seo-crawl.py` · `png`
✓ Teste que extrai templates Bash/PowerShell embutidos em um SKILL.md e os valida com payloads JSON de statusline — `scripts/test-statusline.py` · `extract`
✓ Hooks de sessão são shell/PowerShell que apenas imprimem um texto de instrução de auto-capture se configurado — `plugins/ai-knowledge/hooks/session-start.ps1` · `$kbSetting`
✓ Política de invocação para o Codex é apenas um YAML de duas linhas, sem lógica — `plugins/ai-security/skills/security-audit/agents/openai.yaml` · `allow_implicit_invocation`
✓ Não há nenhum arquivo Rust na árvore; o único código real são 9 scripts Python de teste/validação — `scripts/check-manifests.py` · `frontmatter`
✗ Maioria do repositório é documentação de skills (prompts) sem código executável de orquestração — `plugins/ai-workflow/skills/workflow-babysit/SKILL.md` · `SKILL.md`

### chatlab/chatlab — descartar

- Código: 1808 arquivos, 87 KB; linguagens: ts 851 arq., vue 231 arq., mjs 24 arq., rs 11 arq., js 4 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada de essencial: o problema (analisar histórico de mensageiros) e a stack (Electron/Vue/TS com Rust só como parser nativo) não se encaixam no zylos. No máximo a ideia de memória escopada por contato/grupo já é coberta pela F22/F35.6.
- Já no plano: não

✓ O backend desktop importa e consulta histórico de chats de plataformas de mensagem (QQ, WeChat, Discord, WhatsApp) via worker com SQLite nativo — `apps/desktop/main/runtime/native-sqlite.ts` · `native-sqlite`
✓ Tipos centrais definem mensagens, contatos e sessões de chat, não agentes ou ferramentas de execução — `packages/shared-types/index.ts` · `ParsedMessage`
✓ O núcleo Rust do repositório é apenas um binding NAPI-RS de parser de histórico com carregamento multiplataforma — `packages/parser-native/index.js` · `requireNative`
✓ Há um agente de IA simples no CLI com adaptação de ferramentas e streaming, focado em perguntas sobre o histórico — `apps/cli/src/ai/agent.ts` · `agent`
✓ Sistema de plugins com registro de contribuições e descarte seguro, no frontend, para extensões de UI — `src/plugins/core.ts` · `PluginHost`
✓ Memória de IA escopada (global/contato/grupo) ligada a mensagens do chat importado — `packages/shared-types/index.ts` · `AIMemoryEntry`
✓ Módulo MCP do CLI existe apenas como ponto de entrada de integração de chat, sem servidor MCP completo — `apps/cli/src/mcp.ts` · `mcp`
✗ Importação em streaming de arquivos de histórico de conversas é o fluxo principal do app — `apps/cli/src/import/stream-import.ts` · `stream-import`

### chikeka/csitrep-generator — descartar

- Código: 82 arquivos, 10 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Conversão de planilhas Excel para CSV via pandas antes da análise do agente — `scripts/preprocess.sh` · `convert_xlsx`
✓ Conversão de documentos Word para texto com pandoc ou python-docx — `scripts/preprocess.sh` · `convert_docx`
✓ Arquivamento de dados em snapshot diário com manifest antes de gerar relatório — `scripts/archive-data.sh` · `manifest`
✓ Carga de dados de exemplo por tipo de projeto copiando pastas — `sample-data/load-sample.sh` · `load-sample`
✓ Agentes declarados como documentos Markdown por domínio (custo, cronograma, segurança) — `agents/construction-cost.md` · `construction-cost`
✗ Definição de skills como arquivos Markdown (ex.: gerar relatório, dashboard, validação) — `skills/generate/SKILL.md` · `SKILL`
✗ Registro de dados de amostra em CSV (RFI, submittals, orçamento) — `data/contracts/rfi-log.csv` · `rfi-log`

### chikeka/mmpm-cos — descartar

- Código: 52 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos são definições em Markdown para um plugin de prompt, não funções — `commands/analyst.md` · `analyst`
✓ Especificação de arquitetura é documento, sem implementação — `Formal Architecture Specification.md` · `Formal Architecture Specification`
✗ Árvore contém apenas arquivos .md e um plugin.json, sem nenhum código-fonte — `README.md` · `Multi-Agent Cognitive Architecture`
✗ Arquivos de agentes são cartões de prompt em Markdown, não implementações — `agents/red-team-agent.md` · `red-team-agent`
✗ Regras de roteamento são documento em Markdown — `configs/routing/routing-rules.md` · `routing-rules`
✗ Testes são arquivos .md de verificação manual de saída — `tests/test-analyst-output.md` · `test-analyst-output`
✗ Contratos de saída são templates em Markdown — `configs/output-contracts/domain-assessment-contract.md` · `domain-assessment-contract`
✗ Manifesto do plugin é JSON de configuração sem lógica — `.claude-plugin/plugin.json` · `plugin`

### chikeka/ubc-plugin — descartar

- Código: 53 arquivos, 62 KB; linguagens: ts 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript específico de Claude Code, focado em provisioning de SaaS gratuitos. As únicas ideias genéricas (validação por regex de credencial e staleness de verificação de recursos) já têm equivalentes melhores no plano.
- Já no plano: não (o que se aproxima: 16.5 cofre por tenant, 28.9 Composio, 32.9 integridade de plugins/MCP)

✓ Servidor MCP com ferramentas ubc_domains, ubc_catalog, ubc_store_access etc. que expõe catálogo de recursos e armazenamento de tokens via stdio — `tools/src/index.ts` · `McpServer`
✓ Armazenamento local de credenciais criptografado com AES-256-GCM e chave derivada por scrypt, admitindo que qualquer agente conectado vê tokens em plaintext com reveal=true — `tools/src/access.ts` · `getEncryptionKey`
✓ Fila FIFO por domínio para serializar store/get de acesso e evitar corrida entre chamadas MCP paralelas — `tools/src/access.ts` · `storeAccessSerialized`
✓ Catálogo em dois níveis (guias detalhados + catálogo em massa) validado com Zod na carga, pulando entradas inválidas — `tools/src/catalog.ts` · `loadAllResources`
✓ Classificação de durabilidade de free tier (cac_funded, public_good, cross_subsidy, trial) com decaimento por staleness de 90/180 dias — `tools/src/schemas.ts` · `stalenessLevel`
✓ Scaffold de novos domínios com trust_level=user_scaffolded por padrão para distinguir conteúdo não revisado — `tools/src/domains.ts` · `scaffoldDomain`
✓ Estado de provisionamento persistido em .ubc/state.json com migração do formato antigo plano para domínios — `tools/src/state.ts` · `migrateState`
✓ Padrões de montagem (combinações conhecidas de recursos) carregados de YAML com normalização do campo legado services — `tools/src/patterns.ts` · `loadAllPatterns`

### chipkorvyn/strategy-consultant — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; o resumo indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `strategy-consultant`
✓ Os 'agentes' são apenas definições em Markdown de papéis de consultoria, não código de orquestração — `agents/analyst-alpha.md` · `analyst-alpha`
✓ Comandos do plugin são prompts em Markdown, não implementação de ferramentas — `commands/define-problem.md` · `define-problem`
✓ Skills são documentos de método (relatório, síntese, sense-check) sem lógica executável — `skills/synthesis/SKILL.md` · `synthesis`
✓ Referências são notas de pesquisa e guias textuais, sem código — `references/research-notes-and-traceability.md` · `traceability`
✓ Há apenas arquivos de configuração de plugin/MCP, sem servidor ou cliente MCP implementado — `.mcp.json` · `mcpServers`
✗ Página web estática solta na raiz, sem build ou aplicação associada — `index.html` · `index.html`

### christianpasinrey/bulk-image-generation-skill — descartar

- Código: 5 arquivos, 29 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera imagens em lote chamando o endpoint público do Pollinations.ai e faz polling em falhas transitórias (HTTP 429, 500, timeout) — `skills/bulk-image-generation/generate.py` · `process_one`
✓ Constrói a URL do Pollinations com encode compatível com encodeURIComponent para casar cache com o gerador HTML — `skills/bulk-image-generation/generate.py` · `build_url`
✓ Baixa e valida a resposta (content-type image/, corpo >= 500 bytes, tratamento de JSON de erro) — `skills/bulk-image-generation/generate.py` · `fetch_image`
✓ Sobe um servidor HTTP local em porta livre para o usuário colar o token do Pollinations, persiste e encerra sozinho — `skills/bulk-image-generation/generate.py` · `run_token_server`
✓ Persiste o token em ~/.bulk-image-generation/config.json com chmod 0o600 — `skills/bulk-image-generation/generate.py` · `save_config`
✓ Emite eventos JSON-lines no stdout para consumo por um 'Monitor tool' externo — `skills/bulk-image-generation/generate.py` · `emit`
✓ Mantém um dashboard HTML local que se atualiza a cada 2 s durante a execução — `skills/bulk-image-generation/generate.py` · `write_dashboard`

### christinezhang5/project-manager-nuggieai-vibes-skill — descartar

- Código: 7 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash de instalação sem funções definidas, apenas cria ~/.claude/skills/pm e baixa SKILL.md via curl de um repo externo — `install.sh` · `mkdir`
✓ Aponta o usuário para obter token em nuggieai.com/dashboard, indicando dependência de serviço externo fechado — `install.sh` · `curl`
✓ Instrui colar um token no CLAUDE.md do projeto (skill_token: nvsk_...) — `install.sh` · `echo`
✓ Verifica só a existência do arquivo baixado, sem validação de integridade (sem checksum/assinatura) — `install.sh` · `if`
✓ Repositório sem nenhum arquivo Rust: única linguagem é sh (1 arquivo, ~1 KB) — `install.sh` · `bash`
✗ Demais arquivos (plugin.json, README, SKILLS.txt, SKILL.md) não têm trechos de código exibidos no resumo — `SKILLS.txt` · `SKILLS.txt`
✗ Sem arquivo de licença no repositório — `.gitignore` · `.gitignore`

### christopherkahler/seed — descartar

- Código: 33 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código real do repositório é um instalador em Node que copia arquivos Markdown para o diretório de comandos do Claude (~/.claude/commands/seed), sem lógica de agentes ou orquestração — `bin/install.js` · `copyDir`
✓ O instalador apenas expande '~' no caminho de destino e copia arquivos estáticos; nenhum mecanismo de runtime de agente — `bin/install.js` · `expandTilde`
✓ A aceitação de argumentos se resume a parsing de flags de instalação (--local, --config-dir), sem qualquer funcionalidade de execução de agentes — `bin/install.js` · `parseConfigDirArg`
✓ A única outra função de código conta arquivos por extensão para exibição no log de instalação — `bin/install.js` · `countFiles`
✓ O projeto declara-se como conjunto de comandos de planejamento para Claude Code (entrada /seed), sem API, banco, sandbox ou gateway — `README.md` · `README.md`
✗ Os arquivos de tarefas e templates são Markdown estático de prompts, sem trechos de código executável nos arquivos centrais — `seed.md` · `seed.md`
✗ Arquivos de configuração por tipo de projeto são documentos de texto, não código — `data/workflow/config.md` · `config.md`

### chromedevtools/chrome-devtools-mcp — descartar

- Código: 428 arquivos, 122 KB; linguagens: ts 139 arq., js 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é código TS de automação de Chrome, não Rust, e o zylos já cobre MCP servidor/cliente (27A/37.16), skills (37.12) e navegador no F19/F32.14. Só serviria como referência de design de gate por categoria de ferramenta e filas por página, já coberto pelo plano.
- Já no plano: 27.1-27.6 (MCP servidor), 37.12 (skills), 37.16 (cliente MCP), 32.14/F19 (navegador do desktop)

✓ Servidor MCP construído sobre SDK próprio com registro dinâmico de ferramentas e recarga de configuração a quê via watcher de arquivo — `src/index.ts` · `McpServer`
✓ Gerencia o ciclo de vida do navegador Chrome (lançar/conectar com Puppeteer, retry de conexão transiente, abandono de tentativa pendente) — `src/BrowserManager.ts` · `BrowserManager`
✓ Ferramentas de análise de heap snapshot paginadas (resumo, agregados, retainers, arestas) — `src/tools/memory.ts` · `getHeapSnapshotDetails`
✓ Logpoints via BreakpointManager do DevTools com validação de expressão e resolução por source map — `src/LogpointManager.ts` · `LogpointManager`
✓ Contexto com filas de tarefas por página, contextos isolados por nome e portões de capacidade por categoria de ferramenta — `src/McpContext.ts` · `McpContext`
✓ Processo watchdog de telemetria separado que detecta morte do pai via stdin e envia eventos Clearcut — `src/telemetry/watchdog/main.ts` · `parseWatchdogArgs`
✗ Skills em Markdown para agentes (a11y, cookie, memory-leak) empacotadas como plugin de múltiplos clientes (Claude, Codex, Cursor, Gemini) — `skills/memory-leak-debugging/SKILL.md` · `SKILL.md`

### chronograph-pe/chronograph-gp-claude-plugin — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes são apenas definições em Markdown (prompts), não implementações — `agents/chronograph-gp-analyst.md` · `chronograph-gp-analyst`
✓ Domínio é análise financeira de fundos GP/LP (variance, TVPI, markup), sem relação com orquestração de agentes — `agents/chronograph-tvpi-attribution-by-company.md` · `chronograph-tvpi-attribution-by-company`
✗ Repositório sem bytes de código em nenhuma linguagem (18 arquivos, todos .md/.json) — `README.md` · `README`
✗ Plugin de Claude com manifesto de marketplace e plugin, sem binários ou fontes — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills com .gitkeep, indicando estrutura vazia ou só documental — `skills/.gitkeep` · `.gitkeep`
✗ Skill composta só de Markdown com referências em texto — `skills/chronograph-portfolio-company-one-pager/references/rendering.md` · `rendering`
✗ Nenhum arquivo .rs, .py, .ts ou de build detectado na árvore — `.claude-plugin/marketplace.json` · `marketplace.json`

### chronograph-pe/chronograph-lp-claude-plugin — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin do Claude composto apenas por definições de agentes em Markdown, sem código-fonte em nenhuma linguagem — `agents/chronograph-lp-analyst.md` · `chronograph-lp-analyst`
✗ As skills são documentos SKILL.md com metodologia e bancos de perguntas, não implementações — `skills/chronograph-gp-meeting-prep/SKILL.md` · `SKILL.md`
✗ Há referências a um MCP externo do Chronograph apenas como documentação de mapeamento — `skills/chronograph-cashflow-forecast/references/chronograph-mcp-map.md` · `chronograph-mcp-map`
✗ Manifestos do plugin apenas registram o pacote no marketplace do Claude, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ O índice de skills está vazio (apenas .gitkeep) em um dos diretórios — `skills/.gitkeep` · `.gitkeep`
✗ Nenhum trecho de código central foi encontrado no resumo (seção vazia) — `README.md` · `README.md`

### cipherandrow/claude-hive-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (coordenação de agentes já coberta por F31, 34.3 e F37 37.13/37.15, mas este repo nada agrega por falta de código)

✗ Arquivos: 7 e 'Linguagens (bytes de código): nenhuma', confirmando que não existe código real no repositório — `README.md` · `(nenhum símbolo — o repositório não tem código)`
✗ O núcleo são três skills em Markdown para Claude ('hive', 'hiverev', 'hivesim'), sem implementação — `skills/hive/SKILL.md` · `(nenhum símbolo — arquivo de documentação de skill)`
✗ Empacotado como plugin do Claude Code via manifestos de marketplace, não como biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `(nenhum símbolo — JSON de manifesto)`
✗ Sem src/, Cargo.toml, testes ou qualquer mecanismo executável; a coordenação que sugere o nome é apenas instrução textual para o Claude — `.claude-plugin/marketplace.json` · `(nenhum símbolo — JSON de manifesto)`

### circlefin/skills — descartar

- Código: 139 arquivos, 46 KB; linguagens: mjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (temas próximos já cobertos: idempotência de ações externas 32.4 e redação de segredos F14.3/F35.7)

✓ Apenas 3 arquivos .mjs de código em todo o repositório (46 KB), todos na skill recover-eco-funds — `plugins/circle/skills/recover-eco-funds/scripts/_shared.mjs` · `parseArgs`
✓ Script de refund é leitura onchain via JSON-RPC (eth_chainId, eth_getTransactionReceipt) e só imprime comandos do CLI da Circle; não submete nada — `plugins/circle/skills/recover-eco-funds/scripts/eco-self-refund.mjs` · `requireRpcUrl`
✓ Sanitizador recursivo que redige segredos (tokens, chaves privadas, cookies) em saídas JSON — mecanismo pequeno mas já coberto pelo egress do zylos — `plugins/circle/skills/recover-eco-funds/scripts/_shared.mjs` · `sanitize`
✓ Idempotência de submissão por chave UUID salva em diretório de evidências, recusando chaves conflitantes em re-execução — `plugins/circle/skills/recover-eco-funds/scripts/_shared.mjs` · `savedIdempotencyKey`
✓ Assinatura de autorização ERC-3009 via API de Agent Wallets com verificação de signer antes de imprimir comando de submissão — `plugins/circle/skills/recover-eco-funds/scripts/sign-eoa-authorization.mjs` · `approveChallenge`
✓ Escrita de evidências em arquivo com modo 0o700/0o600 e payload sanitizado — `plugins/circle/skills/recover-eco-funds/scripts/_shared.mjs` · `writeEvidence`
✗ Repositório é um plugin de skills para agentes (Claude/Codex/Cursor) com catálogo em marketplace.json e skills como SKILL.md + referências em Markdown, não código de agente — `plugins/circle/.claude-plugin/plugin.json` · `plugin.json`

### civicteam/civic-mcp-gateway — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (MCP já coberto por F27/37.16; guardrails por F14/F15, mas este repo não traz implementação)

✓ Árvore não contém nenhum arquivo de código-fonte (16 arquivos, 0 bytes de código) — `README.md` · `civic-mcp-gateway`
✓ Arquivos são apenas configurações de clientes MCP para apps de terceiros (Claude, Cursor, Windsurf) — `examples/claude-desktop-config.json` · `mcpServers`
✓ Instalação descrita como plugin do Claude, não biblioteca nem serviço — `.claude-plugin/plugin.json` · `civic-mcp-gateway`
✓ Configuração de servidor MCP declarativa sem implementação — `server.json` · `server`
✗ Casos de uso documentados como guardrails para serviços externos (Gmail, Calendar, PostgreSQL) — `examples/use-cases/gmail-guardrails.md` · `gmail-guardrails`
✗ Descrição de skill/método em vez de código — `SKILL.md` · `SKILL.md`

### civillizard/claude-lean-skill — descartar

- Código: 14 arquivos, 13 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de rotear subagentes para modelos mais baratos por classificação heurística já é coberta pelos itens 34.22 e 37.9 (modelo forte planeja, barato executa; conselheiro). O resto é monitoramento de marketing do próprio repo, sem valor técnico.
- Já no plano: 34.22, 37.9 (roteamento/conselheiro por custo); 35.4 cobre assinatura de plugins/skills

✓ Hook PreToolUse que classifica a tarefa do subagente por regex e sugere um tier de modelo mais barato, sem bloquear — `hooks/task-model-guard.py` · `classify_task`
✓ Classificação por bancos de padrões de exploração/geração de código/complexidade com pontuação por regex — `hooks/task-model-guard.py` · `EXPLORE_PATTERNS`
✓ Detecção de tarefa multi-etapa para sugerir planejamento, condicionada à existência de .lean-plan.md — `hooks/task-model-guard.py` · `detect_lean_opportunity`
✓ Leitura do tier da sessão via variável de ambiente LEAN_SESSION_MODEL para só sugerir tiers estritamente mais baratos — `hooks/task-model-guard.py` · `session_tier`
✓ Script bash que monitora status de PRs/issues em repositórios de listagem via gh e curl, comparando com arquivo de estado e enviando e-mail — `scripts/check-listings.sh` · `STATUS`
✓ Verificação de saúde do próprio plugin (repo acessível, SKILL.md e hook acessíveis, marketplace.json JSON válido) — `scripts/check-listings.sh` · `HEALTH_ISSUES`
✗ Skill é documentação Markdown, não código executável — `skills/lean/SKILL.md` · `SKILL.md`

### ckeditor/skills — descartar

- Código: 75 arquivos, 14 KB; linguagens: js 19 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: ao máximo, a ideia de validar skills (blocos de código e URLs) como teste de CI, mas o plano já cobre skills e integridade de plugins em 37.12 e 32.9.
- Já no plano: 37.12 (skills completas), 32.9 (integridade de skills/plugins), F33 trilha de skills

✓ Scripts são de pipeline de release (changelog, versionamento, publicação em S3/CloudFront e GitHub Release), não de agentes — `scripts/release/publishpackages.js` · `uploadDiscoveryArtifacts`
✓ CI decide se há release pendente comparando changelog com releases do GitHub via Octokit — `scripts/ci/is-project-ready-to-release.js` · `isGithubVersionAvailable`
✓ Script que copia templates de regras de rastreamento de documentação para dentro de cada skill — `scripts/skills/updatedocstracking.js` · `findDocsTrackingUpdates`
✓ Scripts de verificação de skill checam blocos de código e URLs de documentação nos Markdowns, via testes vitest — `tests/skills/codeblocks.js` · `vitest`
✓ Artefatos de descoberta de skills são gerados e publicados em ckeditor.com/.well-known/agent-skills — `scripts/release/utils/discoveryartifacts.js` · `prepareDiscoveryArtifacts`
✓ Constantes do repositório definem apenas diretórios de skills e release, sem lógica de agentes — `scripts/constants.js` · `SKILLS_DIRECTORY`
✗ Skill é conteúdo estático em Markdown (SKILL.md com referências), não código de orquestração — `skills/ckeditor/SKILL.md` · `SKILL.md`

### clamp-sh/analytics-skills — descartar

- Código: 28 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código (.rs, .py, .ts etc.), só Markdown, JSON de plugins e LICENSE; o resumo declara 'Linguagens (bytes de código): nenhuma' — `README.md` · `analytics-diagnostic-method`
✓ Skills são definidas apenas como SKILL.md de instruções, não como código executável — `skills/causal-dag-builder/SKILL.md` · `causal-dag-builder`
✓ Cobertura de habilidades de diagnóstico de dados (séries temporais, experimentos, funis) como texto de prompt, sem implementação — `skills/anomaly-detection-time-series/SKILL.md` · `anomaly-detection-time-series`
✗ Existe empacotamento como plugin do Claude (manifestos de marketplace), não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Empacotamento análogo para o Codex, reforçando que o artefato é documentação de skills — `.codex-plugin/plugin.json` · `plugin.json`
✗ Mapas de ferramentas de analytics são só documentação em Markdown de plataformas externas (GA4, Mixpanel, PostHog, Amplitude) — `tool-maps/capability-matrix.md` · `capability-matrix`
✗ Nenhum código de execução, agente, gateway, sandbox, memória ou MCP server que o zylos pudesse reaproveitar — `CONTRIBUTING.md` · `CONTRIBUTING`

### clawnify/ateam — descartar

- Código: 825 arquivos, 208 KB; linguagens: ts 306 arq., tsx 109 arq., sh 10 arq., swift 10 arq., js 4 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada direto em código: é TypeScript sob GPL, e as ideias centrais (ganchos de ciclo do agente, modos de permissão, subagentes com worktree, fila de merge, coordenador) já constam no plano como 37.1, 37.3, 37.4, 37.13, 37.15, 32.10 e F31. No máximo, referência de desenho para a técnica de shim não invasivo por worktree (37.3).
- Já no plano: 37.1, 37.3, 37.4, 37.13, 37.15, 31.1-31.7, 32.10, 34.3, F27 (ACP/agentes externos)

✓ Registro de agentes CLI que detecta binários e roda agentes headless (Claude Code, Codex etc.) com sondagem de disponibilidade — `packages/agents/src/index.ts` · `probeAgentBinary`
✓ Motor que orquestra agentes em PTYs sobre uma máquina de estados de quadro kanban, com eventos abstratos independentes de transporte — `packages/server/src/engine.ts` · `createEngine`
✓ Ganchos não invasivos por sessão: escreve script de notificação e ganchos em .claude/settings.local.json de cada worktree, lendo ATEAM_* do ambiente do PTY — `packages/server/src/agent-setup/index.ts` · `NOTIFY_SCRIPT`
✓ Shim de gh no PATH dos agentes que intercepta gh pr merge e o roteia para uma fila de merges serializada do motor — `packages/server/src/agent-setup/index.ts` · `GH_SHIM`
✓ Ponte de permissões: o gancho PermissionRequest do Claude Code envia o pedido ao motor e espera a decisão de um cliente — `packages/server/src/agent-setup/index.ts` · `PERMISSION_SCRIPT`
✓ Contrato de rede versionado (DTOs e canais) com hand-shake de versão e gates por funcionalidade para clientes/servidores desencontrados — `packages/protocol/src/index.ts` · `FEATURE_MIN_VERSION`
✓ Daemon persistente com socket unix e relay sem estado para SSH (attach --stdio), com pareamento de dispositivos e links entre caixas — `packages/server/src/cli.ts` · `runDaemon`
✓ Pacote de operações git para tarefas: worktrees, sincronização com a base, merge via PR e caminhos de worktree seguros — `packages/git-core/src/index.ts` · `safeResolveWorktreePath`

### clawpage/clawpage-skill — descartar

- Código: 31 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único script executável é um empacotador tar.gz/zip que lista arquivos rastreados pelo git e monta um artefato de distribuição — `pack_skill.sh` · `file_list`
✓ Skills são instruções em Markdown para chamar a API do Clawpage (páginas, templates, blobs, dados, links), não implementações — `skills/manage-data/SKILL.md` · `manage-data`
✓ CI é apenas lint de frontmatter dos Markdowns — `.github/workflows/lint-frontmatter.yml` · `lint-frontmatter`
✗ Define comandos de slash como arquivos Markdown (init, publish, stats), sem lógica de código — `commands/clawpage-publish.md` · `clawpage-publish`
✗ Metadados de plugin para marketplaces (Claude plugin, Codex plugin, extensão Gemini), sem biblioteca nem runtime — `.claude-plugin/plugin.json` · `plugin.json`
✗ Referências são guias de API e prompts, não código — `references/api-quickref.md` · `api-quickref`

### clawsouls/soul-change-claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de manifesto de plugin do Claude, não código executável — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração de servidor MCP declarada, sem implementação no repositório — `.mcp.json` · `mcpServers`
✗ Árvore tem só 5 arquivos, todos JSON/markdown/licença, sem nenhum arquivo de código (0 KB de código) — `README.md` · `README`
✗ Único conteúdo de skill é um SKILL.md (instruções em markdown) — `skills/soul-change/SKILL.md` · `SKILL`
✗ Licença MIT no topo da árvore — `LICENSE` · `LICENSE`

### clawvisor/cowork-plugins — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o formato de skills declarativas já é coberto por 37.12 e o empacotamento por 35.4, mas este repo não tem código para reaproveitar)

✓ Skill definida só como documento Markdown de instruções, sem código executável — `plugins/clawvisor/skills/clawvisor/SKILL.md` · `SKILL.md`
✓ Segunda cópia do mesmo plugin com sufixo "local", reforçando que o conteúdo é texto e não mecanismo — `plugins/clawvisor-local/skills/clawvisor/SKILL.md` · `SKILL.md`
✗ O repositório é um plugin/empacotamento para Claude sem nenhum arquivo de código; a análise indica explicitamente "nenhum arquivo de código encontrado" e zero bytes de código — `README.md` · `README`
✗ Define apenas metadados de marketplace do Claude Code, não lógica de execução — `.claude-plugin/marketplace.json` · `marketplace`
✗ Declaração de plugin que aponta para skills em Markdown, sem implementação — `plugins/clawvisor/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidores MCP declarativos apenas; não há cliente nem servidor MCP implementado — `plugins/clawvisor/.mcp.json` · `.mcp.json`

### clawwork-ai/clawwork — descartar

- Código: 618 arquivos, 53 KB; linguagens: ts 186 arq., tsx 129 arq., vue 18 arq., mjs 12 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: o zylos já tem cockpit próprio em Leptos (F23), app desktop Tauri (F19) e celular (25.3). Só ideias de UX como a guarda SSRF ou acesso remoto a gateway pelo celular, ambas já cobertas (32.12, 26.4).
- Já no plano: F19, F23, 25.3, 32.12

✓ Desktop Electron que conecta a múltiplos gateways via WebSocket e registra dezenas de handlers IPC de chat, sessões, agentes, skills e atualização — `packages/desktop/src/main/index.ts` · `registerWsHandlers`
✓ Camada de cliente de gateway com transporte/plugabilidade tipada (portas de persistência, transporte, configurações) — `packages/core/src/ports/gateway-transport.ts` · `GatewayTransportPort`
✓ Normalização de histórico de mensagens e extração de blocos de conteúdo/ferramenta — `packages/core/src/protocol/normalize-history.ts` · `normalizeAssistantTurns`
✓ PWA de pareamento/acesso pelo celular que verifica pareamento e conecta a gateways — `packages/pwa/src/App.tsx` · `useGatewayBootstrap`
✓ Índice e busca de arquivos locais no desktop com FTS no SQLite — `packages/desktop/src/main/db/fts.ts` · `fts`
✓ Parser de equipes/agentes em Markdown e skills.json com instalador de equipe — `packages/core/src/services/team-parser.ts` · `parseTeamMd`
✓ Preload expõe API de skills (busca, instalação, atualização) delegadas ao gateway remoto, sem implementá-las localmente — `packages/desktop/src/preload/index.ts` · `installSkill`
✗ Guarda SSRF no fetch do desktop — `packages/desktop/src/main/net/ssrf-guard.ts` · `ssrf-guard`

### chaingpt-org/agenticos — indisponível

repositório inexistente ou privado

### channyzf6/sessions-dashboard — indisponível

repositório inexistente ou privado
