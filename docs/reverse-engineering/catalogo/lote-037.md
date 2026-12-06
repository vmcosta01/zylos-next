# Catálogo — lote 037

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 41 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [romiluz13/cc10x](https://github.com/romiluz13/cc10x) | garimpar | Harness de orquestração em loop para Claude Code (plugin Python/TS) com código real e testado; não é Rust e o plano já cobre a paridade com o Claude Code, mas a máquina de estados declarativa de rotas, os fixtures gravados e os portões de integridade de artefato são mecanismos concretos aproveitáveis no F36 (harness2) |
| 2 | [roomi-fields/rtfm](https://github.com/roomi-fields/rtfm) | garimpar | Biblioteca de documentos local com RAG, sincronização incremental por hooks e supervisor de worker maduros em Python, com ideias úteis para o F22/F20 do zylos, mas código Python fora da pilha Rust e focado em documentos, não em agentes. |
| 3 | [rowboatlabs/rowboat](https://github.com/rowboatlabs/rowboat) | garimpar | Código real e denso em TypeScript (loop de agentes, servidor multi-face, protocolo versionado), mas quase tudo que interessa ao zylos já está coberto pelo plano — resta garimpar o modelo de grafo de espaço com pesos decadentes, mecanismo concreto que o plano não cobre. |
| 4 | [rsktash/superpowers](https://github.com/rsktash/superpowers) | garimpar | Coleção de skills/hooks em Markdown e scripts shell para harness de agentes estilo Claude Code — nada de código Rust, mas os mecanismos de hooks/gates, skills e avaliação de subagentes têm valor de referência para o F37/F33, já listado como obra/superpowers em F38. |
| 5 | [rtk-ai/rtk](https://github.com/rtk-ai/rtk) | garimpar | Código real e maduro de economia de tokens/outputs de ferramentas em Rust (filtros, proxy de LLM, parser de 3 níveis), mecanismo concreto que complementa o item 25.2 do plano, mas não é agente/orquestração em si. |
| 6 | [ruvnet/claude-flow](https://github.com/ruvnet/claude-flow) | garimpar | Código real e denso, mas quase tudo já coberto pelo plano; só o host de celular (E2EE v2, pareamento por QR, revogação ao vivo) agrega às fases de acesso móvel. |
| 7 | [sakeh0017/claude-plugins-official](https://github.com/sakeh0017/claude-plugins-official) | garimpar | Marketplace de plugins do Claude Code com código real (TS/Python): servidores MCP de canais (Discord/Telegram/iMessage) com pairing, allowlist e aprovação por código no chat; o resto é catálogo/skills em Markdown. |
| 8 | [severity1/claude-code-auto-memory](https://github.com/severity1/claude-code-auto-memory) | garimpar | Mecanismo concreto e testado de memória automática em arquivo por hooks que a memória/skills do zylos pode reaproveitar, embora o plano já cubra parte (37.2/37.3/32.6/34.20) |
| 9 | [romanobro56/opendots](https://github.com/romanobro56/opendots) | descartar | Projeto de acessibilidade (imagem → matriz 8x12/braile com pinos), sem agentes de IA, Rust, gateway ou orquestração; nada aproveitável para o zylos. |
| 10 | [roninforge/budgetclaw](https://github.com/roninforge/budgetclaw) | descartar | Ferramenta em Go (não Rust) que só lê telemetria local do Claude Code e mata o processo por estouro de orçamento; nada de agentes, gateway ou orquestração, e o plano já cobre custo/cotas. |
| 11 | [rootcx/claude-code-plugin](https://github.com/rootcx/claude-code-plugin) | descartar | Não é código de orquestração real: é um plugin de marketplace do Claude Code com 6 skills em Markdown, 2 scripts shell de sincronização/verificação e 1 template TypeScript mínimo, sem mecanismo reaproveitável para o zylos. |
| 12 | [rowbradley/searchwave](https://github.com/rowbradley/searchwave) | descartar | Não há código real: 8 arquivos, todos Markdown/JSON de manifesto, zero bytes de código em qualquer linguagem. |
| 13 | [roydigerhund/easingwizard-claude-plugin](https://github.com/roydigerhund/easingwizard-claude-plugin) | descartar | Plugin de skills/hooks em Markdown e um script shell de detecção de projeto de animação; sem código Rust e sem mecanismo reaproveitável ao zylos. |
| 14 | [rshelekhov/prisma-zod-consistency](https://github.com/rshelekhov/prisma-zod-consistency) | descartar | Linter TS/CLI para consistência Prisma+Zod em projetos web Node; sem relação com agentes, gateway, sandbox, memória ou coordenação do zylos. |
| 15 | [rsoffer/linus-level-skill](https://github.com/rsoffer/linus-level-skill) | descartar | Não há código real: é apenas um pacote de skill em Markdown (prompts/referências) com um script de empacotamento zip; nenhum mecanismo reutilizável em Rust. |
| 16 | [rubixkube-io/rubixkube-for-ai](https://github.com/rubixkube-io/rubixkube-for-ai) | descartar | Não há nenhum código real: 21 arquivos, zero bytes de código, apenas Markdown de skills/prompts, plugins de marketplace e um mcp.json de configuração. |
| 17 | [run-llama/llamaparse-agent-plugins](https://github.com/run-llama/llamaparse-agent-plugins) | descartar | Repositório de empacotamento de plugins/skills para Claude e Codex em torno do LlamaParse na nuvem: quase sem código real (scripts utilitários e um exemplo de API), nada reaproveitável para o zylos. |
| 18 | [runwayml/skills](https://github.com/runwayml/skills) | descartar | Repositório é essencialmente documentação (skills em Markdown para a API da Runway) mais um empacotador/validador de plugin TypeScript; não há mecanismo de agente reutilizável e o conteúdo das skills não apareceu nos trechos. |
| 19 | [rustamfi/agentic-teams](https://github.com/rustamfi/agentic-teams) | descartar | É essencialmente um pacote de plugins do Claude Code com definições de agentes/comandos em Markdown (63 arquivos, só 1 arquivo JS); o único código real é um servidor MCP de Reddit, mecanismo trivial que o plano do zylos já cobre. |
| 20 | [rwaltenberg/lightning-tv-solid-plugin](https://github.com/rwaltenberg/lightning-tv-solid-plugin) | descartar | Repositório sem código executável: é só um pacote de skill/documentação (arquivos .md) para a biblioteca Lightning TV Solid, sem nenhum arquivo de código real. |
| 21 | [ryanxkh/learncc](https://github.com/ryanxkh/learncc) | descartar | Repositório educacional (curso em Markdown para aprender Claude Code) sem código Rust ou mecanismo de agente reaproveitável; conteúdo coberto pelas skills/subagentes já planejadas no zylos. |
| 22 | [s27183/adi-atp-plugin](https://github.com/s27183/adi-atp-plugin) | descartar | Não há código real: 33 arquivos são apenas Markdown de skills e JSON de configuração de plugin Claude, sem nenhuma linha de código executável. |
| 23 | [sabahkemalcansu/claude-token-stats](https://github.com/sabahkemalcansu/claude-token-stats) | descartar | Script Python pequeno e específico de macOS que mostra custo/tokens do Claude Code numa bandeja via Stop hook; nada reaproveitável além do conceito trivial de contabilizar custo por modelo, já coberto pelo plano. |
| 24 | [saehwanpark/meta-harness](https://github.com/saehwanpark/meta-harness) | descartar | É um instalador Python/PowerShell de um skill de documentação (SKILL.md + markdown) para múltiplos agentes de código; código real só para planejar cópias de arquivos, nada reaproveitável ao núcleo Rust do zylos. |
| 25 | [salesforceairesearch/agentforce-adlc](https://github.com/salesforceairesearch/agentforce-adlc) | descartar | Coleção de skills/hook Claude Code para Salesforce AgentScript (Python + Apex stubs) sem Rust, sem mecanismo de orquestração próprio e licença CC BY-NC incompatível; nada reaproveitável ao plano. |
| 26 | [saltbo/agent-kanban](https://github.com/saltbo/agent-kanban) | descartar | Kanban de tarefas de agentes em TypeScript sobre Cloudflare Workers/D1 com licença FSL 1.1 (não é Rust e a licença restringe uso), e o que oferece (fila de tarefas, sessões duráveis, idempotência, presença) já está coberto pelo plano; só a regra de truncamento de partição e o contrato de eventos por offset são detalhes menores. |
| 27 | [samacs/closedrings-mcp](https://github.com/samacs/closedrings-mcp) | descartar | Repositório sem nenhum código: só Markdown, manifests JSON e imagens de marketplace de plugin Claude; 0 bytes de código em qualquer linguagem. |
| 28 | [sandgardenhq/sgai](https://github.com/sandgardenhq/sgai) | descartar | Código real (Go + React) de fábrica de software sobre o opencode, mas tudo que ele faz o plano do zylos já cobre com mais profundidade (gates, coordenador, subagentes paralelos, MCP, token stats) |
| 29 | [sanity-io/agent-toolkit](https://github.com/sanity-io/agent-toolkit) | descartar | Repositório de plugin de agentes para o Sanity CMS: quase tudo é Markdown de skills/comandos e os únicos códigos reais (2 scripts .mjs) são validadores de manifestos JSON/YAML, sem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 30 | [sankaiai/ats-optimized-resume-agent-skill](https://github.com/sankaiai/ats-optimized-resume-agent-skill) | descartar | Skill de Claude Code em Python para gerar currículos DOCX, sem relação com gateway de modelos, agentes, MCP, sandbox ou qualquer pilar do zylos |
| 31 | [sanmak/specops](https://github.com/sanmak/specops) | descartar | É um framework de prompts em Markdown gerado por scripts shell/Python para várias plataformas de coding agent (Claude Code, Cursor, Codex, Copilot, Antigravity); não há mecanismo executável reutilizável para o zylos (nada em Rust, nada além de linting de checkboxes e montagem de texto). |
| 32 | [sansin/claude-plugins](https://github.com/sansin/claude-plugins) | descartar | Marketplace de plugins/skills para Claude Code composto de Markdown e scripts de scaffold/validação; nada de mecanismo de agente em código reaproveitável ao Rust do zylos. |
| 33 | [sap/mdk-mcp-server](https://github.com/sap/mdk-mcp-server) | descartar | Servidor MCP específico do domínio SAP MDK/Cloud Foundry (TypeScript/JS); código real, mas nada mecanicamente reaproveitável para o zylos além do que o plano já cobre. |
| 34 | [sap/ui-theme-designer-plugins-for-coding-agents](https://github.com/sap/ui-theme-designer-plugins-for-coding-agents) | descartar | Sem código real: é só um pacote de skills/docs (markdown e configuração de repo), sem mecanismo executável. |
| 35 | [sapdev-ai/sap-dev](https://github.com/sapdev-ai/sap-dev) | descartar | Plugin Claude Code em PowerShell/VBS/Node para automação de SAP GUI/ABAP — sem Rust, sem orquestração de agentes reaproveitável, domínio totalmente fora do escopo do zylos. |
| 36 | [scala-digest/agent4s](https://github.com/scala-digest/agent4s) | descartar | Ferramenta de inteligência de código para Scala (indexação sem compilação, MCP por stdio, taint/bug-hunt) com código real, mas específica de Scala e coberta pelos itens MCP/LSP já planejados |
| 37 | [scala/docs.scala-lang](https://github.com/scala/docs.scala-lang) | descartar | É o site de documentação da linguagem Scala (Jekyll): quase 2.000 arquivos de Markdown traduzido e alguns plugins Ruby de Jekyll; nada de agentes, orquestração ou código Rust aplicável ao zylos. |
| 38 | [scaledown-team/slm_agent](https://github.com/scaledown-team/slm_agent) | descartar | Servidor MCP promocional em TypeScript para migrar chamadas de IA para o serviço ScaleDown; sem licença, sem Rust, sem mecanismo generalizável que o plano não cubra melhor. |
| 39 | [scandit/scandit-sdk-skills](https://github.com/scandit/scandit-sdk-skills) | descartar | Pacote de skills/documentação do SDK comercial Scandit (captura de código de barras/ID) em Markdown, sem mecanismo de agente; só 1 script Python de cálculo de PPM, irrelevante ao zylos. |
| 40 | [scandit/skills](https://github.com/scandit/skills) | descartar | É um pacote de skills/documentação (Markdown) do SDK de captura de código de barras da Scandit, sem código reaproveitável para agentes. |
| 41 | [scratchpad-ai/clearskies-cowork-plugin](https://github.com/scratchpad-ai/clearskies-cowork-plugin) | descartar | Repositório sem nenhum código executável: só arquivos Markdown (comandos/skills de vendas em texto) e JSON de manifesto; nada reaproveitável para o zylos. |
| 42 | [scylladb/agent-skills](https://github.com/scylladb/agent-skills) | descartar | É um pacote de skills/documentação (Markdown + scripts bash) específico do ScyllaDB, sem código de agente ou orquestração reaproveitável para o zylos. |
| 43 | [searchfit/searchfit-seo](https://github.com/searchfit/searchfit-seo) | descartar | Repositório sem nenhum código real: são só arquivos Markdown (prompts de agentes, skills e comandos para Claude) e JSONs de configuração, sem mecânica reaproveitável em Rust. |
| 44 | [seemseam/claude_codex_bridge](https://github.com/seemseam/claude_codex_bridge) | descartar | Ponte Python/tmux entre CLIs de agentes com daemon próprio massivamente inchado por docs e planos; licença AGPL incompatível e o plano já cobre tudo que ele faz. |
| 45 | [seongsu-kang/tycono](https://github.com/seongsu-kang/tycono) | descartar | Orquestrador 'empresa' em TypeScript (muito código só compilado em dist/) cujos mecanismos centrais — árvore organizacional com validação de autoridade de dispatch, laço de agente com runners (claude-cli/API direta), rastros de eventos via SSE e coordenador de ondas — já são cobertos pelo plano do zylos (F31, F14, 34.3, 37.13) e teriam de ser reescritos em Rust. |
| 46 | [seranking/seo-skills](https://github.com/seranking/seo-skills) | descartar | É um plugin de skills em Markdown e scripts Python de APIs de SEO (SE Ranking, GA4, GSC, CrUX, PageSpeed) para Claude Code/Codex/Cursor, sem qualquer mecanismo de agente, orquestração ou execução reaproveitável em Rust para o zylos. |
| 47 | [servicenow/sdk](https://github.com/servicenow/sdk) | descartar | Sem código real: é só um distribuidor de arquivos SKILL.md (skill de SDK do ServiceNow) para marketplaces de plugins de agentes, sem lógica reaproveitável. |
| 48 | [serxo1/planfirst-plugin](https://github.com/serxo1/planfirst-plugin) | descartar | Não há código real: é só um plugin de skills em Markdown para o Claude Code, sem nenhum executável ou mecanismo implementado. |
| 49 | [seungwoo321/clawket](https://github.com/seungwoo321/clawket) | descartar | É um plugin JavaScript de hooks para Claude Code (sem código Rust no repositório — daemon/CLI/MCP Rust vivem em repos irmãos), e seus mecanismos de evidência e classificação de comando já estão cobertos pelo plano. |
| 50 | [sebastianbreguel/engram](https://github.com/sebastianbreguel/engram) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### romiluz13/cc10x — garimpar

- Código: 302 arquivos, 246 KB; linguagens: py 32 arq., sh 9 arq., ts 3 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A tabela declarativa de rotas/agente-fase e a remediação separada podem inspirar o F36 (harness2) e os itens 34.2 (rastro vira teste de regressão) e 37.3 (ganchos do laço do agente); os fixtures gravados e os graders por caso de eval servem de modelo para o laço de melhoria do próprio harness (34.18) e o portão de integridade de artefato para a validação do livro de evidências (14.4/14.5). Nada aproveitável como código Rust direto.
- Já no plano: Parcialmente: F37 (37.3, 37.13), 34.2, 34.18; mecanismo de fixtures/evals e rotas declarativas não está coberto (F36 sem texto no plano)

✓ Tabela de rotas declarativa define, por tipo de workflow (BUILD, PLAN, DEBUG, QA, TRIAGE), a cadeia de agentes e fases, com linhas paralelas e cadeias de remediação separadas — `plugins/cc10x/hooks/loop-routes.ts` · `ROUTES`
✓ Motor de estado puro deriva os passos do loop comparando o artefato JSON do workflow com o log de eventos JSONL, com cursor de fase, fronteira de remediação e detecção de spawns vivos por índice no log — `plugins/cc10x/hooks/loop-state.ts` · `deriveSteps`
✓ Plugin registra hooks do engine (session.start, tool.call, agent.spawn, turn.complete) que relêem o workflow ao vivo e o exibem num painel de terminal, com preventiva de corrida por geração — `plugins/cc10x/hooks/register.tsx` · `register`
✓ Guarda de integridade pós-escrita valida o artefato do workflow contra um conjunto de chaves obrigatórias e fecha a lacuna de revisão (bloqueia quando o artefato alega mais revisão do que fez), com modos block/audit — `plugins/cc10x/scripts/cc10x_posttooluse_artifact_guard.py` · `review_closure_reason`
✓ Logger unificado de eventos de hook lê o relatório do subagente via ferramenta de handback a partir da cauda do transcript, para auditoria de contrato ausente/presente no subagent_stop — `plugins/cc10x/scripts/cc10x_event_logger.py` · `read_handback_report`
✓ Biblioteca de hooks resolve a raiz de estado .cc10x com precedência (checkout git, CLAUDE_PROJECT_DIR), grava eventos estruturados com versão de estado e trata artefato terminado por eventos terminais — `plugins/cc10x/scripts/cc10x_hooklib.py` · `log_event`
✓ Fixtures grandes gerados de artefatos reais (com texto livre neutralizado e varrido por asserções de cláusula) sustentam testes de regressão do painel de loop — `plugins/cc10x/hooks/loop-fixtures.ts` · `LoopFixture`

### roomi-fields/rtfm — garimpar

- Código: 265 arquivos, 192 KB; linguagens: py 94 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de sincronização incremental disparada por hooks, a reconciliação de frescor antes de responder ao agente e a deduplicação por fonte enriqueceriam o F22 (memória/RAG local). O supervisor único com registro de projetos, reinício por drift de versão e detecção de stall é referência direta para o F20 (daemon real). O MCP mínimo stdlib é menos relevante, pois o plano já tem zylos-mcp-servidor (F27A).
- Já no plano: F22 (22.1-22.8), F20 (20.1, 20.4, 20.6), F27A (27.1-27.2); mecanismos de frescor/verificação pré-resposta não estão cobertos explicitamente (aproxima 35.1, mas não igual)

✓ Servidor MCP mínimo sobre stdio, escrito à mão em stdlib, implementando initialize, tools/list e tools/call do protocolo JSON-RPC 2.0 — `rtfm/_mcp/server.py` · `FastMCP`
✓ Sincronização incremental dirigida por hooks do Claude Code: PostToolUse grava arquivos editados e o hook Stop drena a fila com sync(files=[...]) em vez de re-escanear tudo — `hooks/rtfm_stop_sync.py` · `_drain`
✓ Fila de trabalho com detecção de stall: se há jobs pendentes, nada rodando e sem progresso por stall_bail_s segundos, retorna código 2 com mensagem explícita — `rtfm/cli.py` · `_watch_jobs`
✓ Supervisor único por máquina que atende todos os projetos registrados com pool de threads limitado e um único escritor por library.db, com reinício por drift de versão — `rtfm/cli_worker.py` · `ensure_supervisor_running`
✓ Reconciliação de frescor antes de responder: resultados de busca são verificados contra o disco, arquivos STALE são re-indexados e arquivos GONE são retidos da resposta — `rtfm/cli.py` · `_repair_stale_sources`
✓ Tratamento de git worktree de agente como leitura apenas: served do índice da árvore principal, sem criar índice, CLAUDE.md ou enrolamento — `hooks/rtfm_bootstrap.py` · `worktree_main_root`
✓ Deduplicação de resultados por fonte (best chunk por book_slug) com divulgação progressiva, formato compartilhado com o servidor MCP — `rtfm/cli.py` · `_deduplicate_by_source`
✓ Bloqueio exclusivo de dreno por arquivo de lock com renomeação da fila (touched_files.*.draining) para não perder linhas em drenos concorrentes ou cortados — `hooks/rtfm_stop_sync.py` · `_claim`

### rowboatlabs/rowboat — garimpar

- Código: 2189 arquivos, 103 KB; linguagens: ts 975 arq., tsx 434 arq., mjs 8 arq., js 7 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O grafo de espaço decadente (weighGraph com meia-vida, pisos por decisão/importância) serve como referência para a memória em camadas e para o coordenador de projetos (F31/F22/34.20), dando um modelo de relevância rastreável a mensagens. O catálogo declarativo AGENT_PAIRS e o padrão de agentes como membros com dono único das chaves informam o 27.8/27.11. O resto (loop, aprovações, MCP, merge) repete o que o plano já desenha em Rust.
- Já no plano: F27 (MCP 27.1-27.6, agentes externos 27.8-27.12), F15 (aprovação), F31 (coordenador), F22/34.20 (memória); o grafo com pesos decadentes não está coberto

✓ Loop de agentes real e testado, com tipos de turno e reducers usados tanto pelo app desktop quanto pelo agente de espaço do servidor — `apps/harbor/packages/agent-runtime/src/index.ts` · `runtime`
✓ Modelo de grafo de espaço com pesos calculados na leitura, meia-vida decadente (60 dias) e pisos que impedem poda de decisões notáveis — `apps/harbor/packages/protocol/src/graph.ts` · `weighGraph`
✓ Servidor de espaços com três faces (REST, WebSocket vivo, MCP) sobre um único store Postgres/PGlite — `apps/harbor/packages/server/src/server.ts` · `startHarbor`
✓ Montagem por organização que liga serviço, conectores hospedados, grafo Jev, conexões e roteamento /mcp — `apps/harbor/packages/server/src/runtime.ts` · `buildOrgRuntime`
✓ Face MCP do servidor tratada como rota dedicada junto às faces REST e live — `apps/harbor/packages/server/src/runtime.ts` · `handleMcpRequest`
✓ Modelo de membros onde agentes são membros de primeira classe, com dono único das chaves, kind/connection tipado e instruções limitadas — `apps/harbor/packages/protocol/src/core.ts` · `Member`
✓ Catálogo declarativo de pares (kind, connection) de agentes externos, incluindo agentes locais só-pessoais (Claude Code, Codex) — `apps/harbor/packages/protocol/src/core.ts` · `AGENT_PAIRS`
✓ Super agente com intertravamento askBeforeCreate/askBeforeDelete e fixtures de merge de três vias com testes — `apps/harbor/packages/protocol/src/core.ts` · `SuperAgent`

### rsktash/superpowers — garimpar

- Código: 349 arquivos, 43 KB; linguagens: sh 7 arq., js 3 arq., cjs 1 arq., ts 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design para o F37 (ganchos do laço do agente, skills com carregamento progressivo, subagentes e revisão por wave) e para o F33/F38, não como código: são skills em Markdown e hooks shell, não biblioteca. O padrão de permissões declarativas por agente e o gate de conclusão são os pontos mais aproveitáveis.
- Já no plano: F38 (rodada com obra/superpowers), F37 (37.3, 37.12, 37.13), F34.9 (pacote de método como skills)

✓ Servidor Node sem dependências com WebSocket implementado à mão (RFC 6455, encode/decode de frames) que serve telas do agente ao usuário e grava escolhas humanas em arquivo de eventos — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ Plugin para OpenCode que injeta bootstrap de skills na primeira mensagem do usuário (mantendo o prefixo cacheável) e converte agentes com aliases de modelo e permissões declarativas — `.opencode/plugins/superpowers.js` · `syncOpencodeAgents`
✓ Hooks executáveis de portão no laço do agente: completion-gate, gate-lint, fail-streak-guard e retry-guard, com testes de shell dedicados — `hooks/hooks.json` · `completion-gate`
✓ Script de bisseção que encontra qual teste cria estado/lixo indesejado no repositório, rodando cada teste e checando a existência do artefato — `skills/systematic-debugging/find-polluter.sh` · `find-polluter.sh`
✓ Exemplo TypeScript de espera por condição em vez de timeouts arbitrários, com waitForEvent, waitForEventCount e waitForEventMatch sobre um ThreadManager — `skills/systematic-debugging/condition-based-waiting-example.ts` · `waitForEventCount`
✓ Scripts de instalação idempotente de dependências versionadas (binário bd e UI de beads) com download por OS/arquitetura e fallback npm — `scripts/install-deps.sh` · `install_bd`
✓ Ferramenta de bump de versão com detecção de drift e auditoria de arquivos não declarados via grep do repositório — `scripts/bump-version.sh` · `cmd_audit`
✓ Backfill que espelha linhas de corpo de issues como rótulos exec:<mode> para o roteador do orquestrador decidir sem ler corpos, em lote com bd batch — `scripts/backfill-exec-labels.sh` · `backfill-exec-labels.sh`

### rtk-ai/rtk — garimpar

- Código: 1009 arquivos, 279 KB; linguagens: rs 262 arq., sh 20 arq., ts 9 arq., py 2 arq., rb 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os métodos de compressão/filtragem de saída de ferramentas e o parser de três níveis (com marcador de passthrough) serviriam diretamente ao item 25.2 (eficiência de tokens) do zylos, e o proxy com regras poderia inspirar o gateway. A estrutura de hooks e o 'learn' de correções de CLI dialogam com 37.3 e 37.12, mas de forma secundária.
- Já no plano: 25.2 (eficiência de tokens), parcialmente 37.3 (ganchos do laço do agente) e 37.12 (skills/correções aprendidas); não cobre o mecanismo concreto de compressão de outputs

✓ CLI Rust que intercepta e filtra a saída de dezenas de comandos (cargo, git, pytest, npm etc.) para minimizar tokens do LLM, com reexportação de módulos de comandos por ecossistema — `src/lib.rs` · `Commands`
✓ Parser unificado de saída de ferramentas com degradação em três níveis (parse completo, parcial com avisos, passthrough truncado com marcador) para nunca devolver dado falso silenciosamente — `src/parser/mod.rs` · `ParseResult`
✓ Motor de pipelines configuráveis em TOML com métodos de compressão (truncate, dedup, minify_json, toon, base64_elide, md_slim) e condições de roteamento — `engine/src/methods/mod.rs` · `truncate`
✓ Proxy de LLM que comprime conteúdo antes de enviar ao provedor, com regras de engine e análise de contexto — `proxy/src/lib.rs` · `ccr_forward`
✓ Descoberta que escaneia sessões de agentes de código, classifica comandos suportados e mede cobertura real do hook via log de decisões (Measured vs Estimated) — `src/discover/mod.rs` · `hook_coverage`
✓ Instalação e verificação de hooks PreToolUse para vários agentes (Claude, Cursor, Cline, Windsurf), com reconhecimento robusto do comando do hook — `src/hooks/mod.rs` · `is_claude_hook_command`
✓ Aprendizado de correções repetidas de CLI: detecta erros recorrentes nas sessões e escreve arquivo de regras — `src/learn/mod.rs` · `find_corrections`
✓ Trait de parser com fallback por nível preferido e truncamento com marcador de passthrough configurável — `src/parser/mod.rs` · `OutputParser`

### ruvnet/claude-flow — garimpar

- Código: 9200 arquivos, 38 KB; linguagens: ts 2386 arq., mjs 434 arq., sh 186 arq., svelte 85 arq., tsx 79 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: 
- Já no plano: F29/32.12 (acesso remoto), F27 (MCP completo), F31 (projetos com coordenador), 37.13 (subagentes), F22 (memória)

✓ Servidor HTTP que só aceita upgrade WebSocket em /mobile, com handshake E2EE v2, autenticação por token de dispositivo, limite de conexões e checagem periódica de revogação em streams longos — `phone-host/src/server.mjs` · `startPhoneHost`
✓ Exporta pipeline de pareamento: oferta codificada, mint de pareamento com TTL, render de QR e escolha de app no celular — `phone-host/src/index.mjs` · `encodePairingOffer`
✓ Sessão E2EE do host criada a partir da mensagem hello com chave secreta do host — `phone-host/src/index.mjs` · `createHostSession`
✓ Catálogo de projetos com parsing de worktree do git e gerenciamento de daemon (iniciar/parar/parear/revogar dispositivos) — `phone-host/src/index.mjs` · `resolveProjects`
✓ Gerenciador de terminais com PTY carregado dinamicamente para uso pelo celular — `phone-host/src/index.mjs` · `createTerminalManager`
✓ Servidor MCP modular com múltiplos transportes (stdio/http/websocket/in-process), pool de conexões, registro de ferramentas e sessões — `v3/mcp/index.ts` · `createMCPServer`
✓ Roteador heurístico por palavra-chave que sugere um agente para uma tarefa (não é modelo aprendido) — `.claude/helpers/router.cjs` · `routeTask`
✓ Memória de contexto entre sessões como chave-valor em arquivo JSON local — `.claude/helpers/memory.cjs` · `loadMemory`

### sakeh0017/claude-plugins-official — garimpar

- Código: 387 arquivos, 130 KB; linguagens: py 23 arq., sh 12 arq., ts 7 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (alguns plugins têm LICENSE própria; verificar antes de copiar))
- Serve ao zylos: O contrato de canal MCP (mensagem entra como <channel source=...>, resposta só por ferramenta reply) e o esquema de aprovação por código no chat com expiração e gate de saída servem de referência concreta para o F15.8 (aprovação fora do cockpit) e para os canais do zylos, inclusive contra spoofing de remetente. O validador de frontmatter é modelo menor para o carregamento de skills/plugins do F37.12/32.9. O resto (catálogo de plugins, bump de SHAs) não serve.
- Já no plano: 15.8, 32.12 (parcial), 37.12, 32.9; contratos de canal e pairing por código não estão cobertos em detalhe

✓ Servidor MCP do Discord implementa gate de mensagens com pairing por código com expiração de 1h, cap de 3 pendentes e allowlist por DM e por canal de grupo — `external_plugins/discord/server.ts` · `gate`
✓ Aprovação por resposta no chat usa regex estrita (y/n + código de 5 letras, sem 'l', tolerante a autocorreção do celular) — `external_plugins/telegram/server.ts` · `PERMISSION_REPLY_RE`
✓ Canal Telegram tem gate de saída que só permite responder a chats allowlisted, evitando exfiltração para chats não aprovados — `external_plugins/telegram/server.ts` · `assertAllowedChat`
✓ Canal iMessage lê o chat.db SQLite local (polling por ROWID) e bloqueia SMS/RCS spoofáveis por padrão — `external_plugins/imessage/server.ts` · `qPoll`
✓ Canal de teste fakechat define o contrato de canal via notificação MCP experimental 'claude/channel' com inbox/outbox em arquivos e UI WebSocket local — `external_plugins/fakechat/server.ts` · `deliver`
✓ Servidores de canal sobrevivem a rejeições não tratadas e o Telegram mata poller órfão via PID file antes de iniciar — `external_plugins/telegram/server.ts` · `checkApprovals`
✓ Validador de frontmatter YAML classifica agentes, skills e comandos e aplica regras por tipo (ex.: skill exige description ou when_to_use) — `.github/scripts/validate-frontmatter.ts` · `validateSkill`
✓ Script que detecta plugins cujo SHA fixado ficou para trás do upstream e gera bump em lote com rotação oldest-first — `.github/scripts/discover_bumps.py` · `latest_sha`

### severity1/claude-code-auto-memory — garimpar

- Código: 30 arquivos, 23 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho de acumular arquivos alterados por turno num buffer sujo e consolidar na memória ao fim do turno (com modo por commit e anti-loop) serve como referência para os itens 32.6/34.20 (curador de memória em segundo plano) e 37.2/37.3 (arquivo de instruções e ganchos do laço do agente). É Python para hooks do Claude Code, então só o padrão de projeto (não o código) migra para os ganchos Rust do zylos.
- Já no plano: Parcialmente: 37.2, 37.3, 32.6, 34.20

✓ Hook PostToolUse em Python rastreia arquivos editados e os acumula num arquivo dirty-files para processamento em lote no fim do turno — `scripts/post-tool-use.py` · `main`
✓ Extrai caminhos de arquivos de comandos Bash destrutivos (rm, mv, git rm, unlink) por parsing com shlex — `scripts/post-tool-use.py` · `extract_files_from_bash`
✓ Hook consolidado para PreToolUse, Stop e SubagentStop: bloqueia o fim do turno quando há dirty-files, instruindo o spawn do agente memory-updater — `scripts/trigger.py` · `handle_stop`
✓ Em modo git, nega git commit enquanto houver arquivos sujos, forçando a atualização da memória antes do commit — `scripts/trigger.py` · `handle_pre_tool_use`
✓ Ao fim do subagente, faz commit e push automáticos dos arquivos de memória (CLAUDE.md/AGENTS.md) e limpa os dirty-files — `scripts/trigger.py` · `auto_commit_memory_files`
✓ Detecção de sessão por dirty-files-<session_id> com limpeza de sessões obsoletas acima de 24 h — `scripts/trigger.py` · `cleanup_stale_session_files`
✓ Opt-in explícito: o plugin fica inerte sem .claude/auto-memory/config.json, evitando loops do hook Stop — `scripts/post-tool-use.py` · `plugin_initialized`
✗ Testes unitários e de integração em Python cobrindo hooks, triggers e skills — `tests/test_trigger.py` · `tests/test_trigger.py`

### romanobro56/opendots — descartar

- Código: 211 arquivos, 12 KB; linguagens: tsx 20 arq., py 13 arq., ts 4 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Converte imagem PIL em matriz binária 8x12 por limiar de 128, após resize LANCZOS — `src/pins/matrix.py` · `image_to_matrix`
✓ Usa Gemini 2.5 Flash para identificar o sujeito da imagem e gerar ícone P&B simplificado — `src/pins/simplify.py` · `generate_simple_icon`
✓ Gera imagens de braile desenhando pontos programaticamente com PIL — `src/pins/generators/braille.py` · `_render_braille`
✓ Renderiza caracteres de fonte ajustando o tamanho por busca binária no textbbox — `src/pins/generators/common.py` · `find_best_font_size`
✓ Baixa a fonte League Spartan via requests e gera letras/dígitos/símbolos — `src/pins/generators/letters.py` · `download_font`
✓ Operações de pré-processamento de imagem (escala de cinza, contraste, recorte) — `src/pins/image_processing.py` · `trim_whitespace`
✗ Frontend Next.js com rota de API de interpretação e componentes visuais (DotGrid, ThreeScene), sem lógica de agentes — `frontend/src/app/api/interpret/route.ts` · `ThreeScene`

### roninforge/budgetclaw — descartar

- Código: 176 arquivos, 63 KB; linguagens: go 48 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de contabilizar custo por modelo e aplicar cota por tenant já está no plano (16.7 cotas por tenant, 35.2 gasto aprovado contabilizado). O mecanismo de matar processo por estouro contradiz a governança por aprovação do zylos. O esquema de tabela de preços assinada (minisign/Ed25519) é no máximo referência para 35.4, mas em Go e fora de contexto.
- Já no plano: 16.7, 25.2, 35.2, 35.4

✓ CLI em Go que vigia logs JSONL do Claude Code sob $HOME/.claude/projects e envia SIGTERM ao processo cliente ao estourar teto de gasto — `cmd/budgetclaw/main.go` · `main`
✓ Avaliador puro de regras de orçamento que recebe config, projeto/ramo e função de gasto e devolve vereditos por regra — `internal/budget/evaluator.go` · `Evaluate`
✓ Geração determinística de tabela de preços a partir de dataset vendido e verificado por sha256 contra PROVENANCE.json — `internal/pricing/gen/main.go` · `verifyVendored`
✓ Backfill idempotente que reescaneia logs JSONL e deduplica por (message_id, request_id), recusando rebuild destrutivo que perderia histórico — `internal/cli/backfill.go` · `checkRebuildSafe`
✓ Edição atômica do config TOML via tmp-file-plus-rename, com helpers para limites, ntfy e opt-ins — `internal/budget/edit.go` · `writeTOML`
✓ Integração com ntfy para alertas de gasto no celular — `internal/cli/alerts.go` · `newAlertsSetupCmd`
✗ Regras de limite [[limit]] com glob de projeto/ramo, período daily/weekly/monthly e ação warn\|kill, ordenadas por especificidade — `internal/budget/config.go` · `Rule.Matches`

### rootcx/claude-code-plugin — descartar

- Código: 23 arquivos, 3 KB; linguagens: sh 2 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o que ele superficialmente toca — skills, subagentes declarados e carregamento progressivo — já está coberto por 37.12 e 37.13, e o worker stdin/JSON remete ao code mode F30 e MCP stdio 27.2, todos já planejados)

✓ Script que verifica se as linhas substantivas de um arquivo monolítico de instruções estão presentes nas skills divididas, usando awk para normalizar e comm para comparar — `scripts/check-compliance.sh` · `norm`
✓ Script que apaga e recopia 6 skills (rootcx-manifest, rootcx-sdk-hooks, rootcx-ui, rootcx-backend-worker, rootcx-rest-api, rootcx-agent) de um diretório canônico para o diretório do plugin — `scripts/sync-skills.sh` · `DST`
✓ Template de worker TypeScript que fala JSON por stdin/stdout com mensagens discover/rpc/job/shutdown, conexão postgres e dispatch de métodos trivial (só 'ping') — `skills/rootcx-backend-worker/templates/worker.ts` · `handleRpc`
✓ Função dispatch de RPC que apenas retorna {pong:true} para 'ping' e erro para métodos desconhecidos — não há lógica real — `skills/rootcx-backend-worker/templates/worker.ts` · `dispatch`
✓ Interface de chamador com userId/username/authToken definida no template, sem validação ou uso além de passagem de parâmetro — `skills/rootcx-backend-worker/templates/worker.ts` · `Caller`
✓ Job handler que só retorna {done:true} — o worker é um esqueleto, não uma implementação — `skills/rootcx-backend-worker/templates/worker.ts` · `runJob`
✗ O restante do repositório são arquivos Markdown de skills (SKILL.md e referências como collections.md, components.md) e templates, sem lógica executável além dos 2 scripts — `skills/rootcx-rest-api/references/collections.md` · `SKILL.md`

### rowbradley/searchwave — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código; a árvore lista só README, LICENSE, .gitignore, plugin.json, comandos e skills em Markdown — `README.md` · `wave`
✓ commands/wave.md é apenas prosa de comando slash, sem função ou struct — `commands/wave.md` · `wave`
✓ skills/wave/SKILL.md é apenas instruções em texto, sem símbolos de código — `skills/wave/SKILL.md` · `wave`
✓ skills/deepwave/SKILL.md é apenas prosa, sem lógica executável — `skills/deepwave/SKILL.md` · `deepwave`
✗ commands/deepwave.md é apenas prosa, sem implementação — `commands/deepwave.md` · `deepwave`
✗ .claude-plugin/plugin.json é só manifesto JSON do plugin Claude, sem código — `.claude-plugin/plugin.json` · `plugin`
✗ Linguagens (bytes de código): nenhuma, confirmando ausência total de implementação — `.gitignore` · `target`

### roydigerhund/easingwizard-claude-plugin — descartar

- Código: 15 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook SessionStart injeta contexto JSON via variável CLAUDE_PROJECT_DIR quando o projeto é relevante para easing/animação — `scripts/detect-animation-project.sh` · `show_message`
✓ Detecção heurística de projeto por contagem de arquivos (< 5 arquivos dispara sempre) — `scripts/detect-animation-project.sh` · `file_count`
✓ Detecção de CSS/Tailwind via find por extensões (*.css, *.scss, tailwind.config.*) — `scripts/detect-animation-project.sh` · `file_count`
✓ Agente de domínio definido apenas como Markdown de instruções — `agents/animation-expert.md` · `animation-expert`
✓ Skills de easing (audit, advice, improve, recommend) são arquivos SKILL.md, não código executável — `skills/audit-easings/SKILL.md` · `audit-easings`
✗ Configuração de plugin/mercado do Claude e MCP só como manifestos JSON — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks declarados em JSON sem lógica além de chamar o script de detecção — `hooks/hooks.json` · `hooks.json`

### rshelekhov/prisma-zod-consistency — descartar

- Código: 164 arquivos, 41 KB; linguagens: ts 46 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos check e fix que roda regras de consistência Prisma↔Zod e aplica codemods seguros em dry-run ou com --apply — `packages/cli/src/index.ts` · `applyFixes`
✓ Orquestrador que carrega config, faz discovery do projeto, executa regras registradas e coleta findings — `packages/cli/src/runner.ts` · `run`
✓ Registro de 11 regras (R01 a R09d), incluindo drift de tipos, FK e defaults via snapshot do banco vivo — `packages/cli/src/rules/index.ts` · `REGISTRY`
✓ Fase de discovery que detecta provider do datasource, geradores Zod conhecidos e promove modo generated para hybrid — `packages/cli/src/discovery.ts` · `discover`
✓ Despacho de adapters por provedor (postgresql/mysql/sqlite) com import dinâmico para snapshot do banco — `packages/cli/src/db/index.ts` · `snapshotDatabase`
✓ Parser de supressões por comentário estilo ESLint (pz-disable-next-line, pz-disable, pz-enable) — `packages/cli/src/suppression.ts` · `buildSuppressionMap`
✓ Config via cosmiconfig com prefixos de nomenclatura (default ["Z"]) para casar schemas Zod com models Prisma — `packages/cli/src/config.ts` · `loadConfig`
✓ Regra R05 com adapters por framework (Hono, Next, tRPC) para detectar bypass de validação — `packages/cli/src/rules/r05-validated-bypass.ts` · `r05`

### rsoffer/linus-level-skill — descartar

- Código: 30 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código executável do repositório é um script bash que copia a pasta da skill para um diretório temporário e gera um zip — `scripts/package-skill.sh` · `repo_root`
✓ O conteúdo central é documentação em Markdown descrevendo níveis/padrões de qualidade de código, não implementação — `skills/linus-level/SKILL.md` · `linus-level`
✓ Agregadores de 30 arquivos, com 1 único arquivo de código (sh) e o resto docs/config/imagens — `README.md` · `README`
✗ O repositório distribui uma skill para Claude/agentes via manifestos de marketplace, sem lógica de runtime — `.claude-plugin/plugin.json` · `plugin`
✗ Definições de comportamento do agente ficam em arquivos de referência textuais (ladders, playbooks, padrões), não em funções — `skills/linus-level/references/security-ladder.md` · `security-ladder`
✗ Extensão para Gemini definida apenas por arquivo de configuração declarativo — `gemini-extension.json` · `gemini-extension`

### rubixkube-io/rubixkube-for-ai — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 21 arquivos sem nenhuma linguagem de código (bytes de código: nenhuma), só .md, .json, .svg e LICENSE — `README.md` · `rubixkube-for-ai`
✗ Skills são apenas arquivos Markdown de prompt, como rca, investigate, incidents e status — `skills/rca/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin de marketplace do Claude, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Registro do plugin também para Cursor, reforçando que é coleção de prompts — `.cursor-plugin/plugin.json` · `plugin.json`
✗ mcp.json é configuração declarativa de servidores MCP, sem implementação de servidor/cliente — `mcp.json` · `mcp.json`
✗ Arquivo de agente é definição textual de papel de investigador — `agents/investigator.md` · `investigator.md`
✗ Sem LICENSE de código executável relevante além de MIT e sem CHANGELOG que indique implementação — `CHANGELOG.md` · `CHANGELOG.md`

### run-llama/llamaparse-agent-plugins — descartar

- Código: 38 arquivos, 16 KB; linguagens: py 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script utilitário que apenas edita o campo version de plugin.json (manifesto Claude/Codex) via bump de semver — `scripts/bump-version.py` · `bump_plugin_version`
✓ Validador estrutural de manifestos de marketplace: checa consistência entre manifestos Claude e Codex, chaves duplicadas de servidor MCP e URLs https — `scripts/validate-marketplace.py` · `check_plugin`
✓ Busca BM25 em arquivo de texto linha a linha, com janela de expansão de contexto ao redor do trecho casado — `plugins/liteparse/skills/liteparse/scripts/search.py` · `_retrieve`
✓ Leitura assíncrona de arquivo em blocos de 64KB com TaskGroup e processamento paralelo dos blocos — `plugins/liteparse/skills/liteparse/scripts/search.py` · `read_and_process`
✓ Exemplo de cliente da API LlamaCloud: upload de arquivo e parsing em texto/markdown/JSON com opção de tier agentic — `plugins/llamaparse/skills/llamaparse/scripts/example.ts` · `parseFileMarkdown`
✓ Os plugins entregam apenas SKILL.md (docs) e .mcp.json apontando para um servidor MCP remoto; não há implementação de servidor nem de agente — `plugins/llamaparse-mcp/.mcp.json` · `mcpServers`
✓ Filtro fixo de corte por score (só resultados com score >= 0.5), sem RAG vetorial nem embeddings — `plugins/liteparse/skills/liteparse/scripts/search.py` · `process_chunk`

### runwayml/skills — descartar

- Código: 40 arquivos, 8 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada estrutural: as skills são tutoriais de uso da API de vídeo da Runway, não mecanismos de agente. O único resquício útil seria a ideia de validação rígida de pacotes de skills/plugins (zip-slip, checksums de schema), mas o plano já cobre integridade com SHA-256 + OSV e assinatura Ed25519 (32.9, 35.4).
- Já no plano: 32.9 (integridade de plugins/skills/MCP com SHA-256 + OSV), 35.4 (assinatura Ed25519 de plugins e skills), 37.12 (skills completas com carregamento progressivo)

✓ Empacota lista fixa de arquivos do plugin (plugin.json, mcp.json, skills/*/SKILL.md) rejeitando links simbólicos durante a coleta — `tooling/scripts/build-dev-plugin.ts` · `buildFiles`
✓ Escreve o arquivo .zip do plugin com AdmZip, entradas ordenadas e timestamp fixado (2026-01-01) para builds reproduzíveis — `tooling/scripts/build-dev-plugin.ts` · `writeArchive`
✓ Valida o arquivamento contra zip-slip: caminhos absolutos, barras invertidas e partes '..' ou '.' são rejeitadas — `tooling/scripts/validate-dev-plugin.ts` · `validateArchive`
✓ Valida plugin.json e mcp.json contra esquemas JSON com Ajv2020 e exige versão semântica explícita — `tooling/scripts/validate-dev-plugin.ts` · `Ajv2020`
✓ Faz parse do frontmatter YAML de cada SKILL.md exigindo name igual à pasta e description não vazia — `tooling/scripts/validate-dev-plugin.ts` · `parse`
✓ Valida imagens de marca (logo, composerIcon) pela assinatura PNG 89504e470d0a1a0a e dimensões quadradas entre 256 e 4096 — `tooling/scripts/validate-dev-plugin.ts` · `validateArchive`
✓ Constante declarando as sete skills do plugin (runway-dev, runway-dev-setup, runway-dev-models etc.), todas apenas SKILL.md — `tooling/scripts/build-dev-plugin.ts` · `SKILLS`

### rustamfi/agentic-teams — descartar

- Código: 63 arquivos, 16 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial. O servidor MCP de Reddit é um exemplo pequeno de transporte stdio/JSON-RPC e failover de API pública, mecanismo que as fases 27A/27.16 e o zylos-rastreador já cobrem com mais robustez; os plugins em Markdown são conteúdo, não mecanismo.
- Já no plano: 27.1–27.5 (servidor MCP completo), 27.16 (cliente MCP), 34.6 (operações de leitura em sites sem API), F31/F37.13 (subagentes e coordenação)

✓ Pacote de plugins do Claude Code onde agentes, comandos e skills são arquivos Markdown, não código: 62 dos 63 arquivos são .md/.json — `plugins/dev-team/agents/architect.md` · `architect`
✓ Servidor MCP implementado à mão sobre stdio com JSON-RPC (initialize, tools/list, tools/call, ping) usando só built-ins do Node — `plugins/product-exploration-team/servers/reddit-mcp/server.js` · `handleMessage`
✓ Declara três ferramentas MCP com inputSchema tipado: search_reddit, get_post_comments e reddit_status — `plugins/product-exploration-team/servers/reddit-mcp/server.js` · `handleToolsList`
✓ Cliente Reddit com token bucket de taxa, OAuth com refresh de token e failover automático para JSON público em 403 — `plugins/product-exploration-team/servers/reddit-mcp/server.js` · `fetchWithFailover`
✓ Rate limiter token bucket genérico com recarga por tempo decorrido e espera pelo déficit — `plugins/product-exploration-team/servers/reddit-mcp/server.js` · `RateLimiter`
✓ Ferramentas retornam resultado em content:[{type:'text', text: JSON.stringify(...)}] e erros viram isError:true — `plugins/product-exploration-team/servers/reddit-mcp/server.js` · `handleToolsCall`
✗ Não há código de orquestração de equipe: 'team-manager', workflows e comandos existem apenas como prompts em Markdown — `plugins/dev-team/skills/team-workflow/SKILL.md` · `SKILL.md`

### rwaltenberg/lightning-tv-solid-plugin — descartar

- Código: 190 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ As entradas documentam componentes de UI para TV (Row, Grid, Virtual, Marquee), não mecanismos de agentes — `skills/lightning-tv/entries/Row component is a horizontal navigable list with built-in flex layout and 30px gap.md` · `Row`
✗ O repositório é um plugin de skill do Claude com manifesto de marketplace, sem código fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ O conteúdo central é uma skill única em Markdown com centenas de entradas descritivas de API — `skills/lightning-tv/SKILL.md` · `SKILL.md`
✗ Não há bytes de código em nenhuma linguagem (relatório indica 'nenhuma') e nenhum arquivo central com trecho de código — `README.md` · `README.md`
✗ Nada de gateway de modelos, orquestração de agentes, MCP, sandbox ou memória/RAG — `skills/lightning-tv/notes/guardrails.md` · `guardrails.md`

### ryanxkh/learncc — descartar

- Código: 44 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F37.12 (skills completas) e F37.13 (subagentes declarados) já cobrem skills/subagentes em arquivo; nada deste repo agrega

✓ Único arquivo executável é um hook shell que emite avisos passivos sobre progresso do curso lendo um JSON em $HOME/.claude/learncc — `plugins/learncc/hooks/scripts/session-context.sh` · `PROGRESS_FILE`
✓ Todo o 'código' são 44 arquivos de documentação: módulos de curso em Markdown sob plugins/learncc/skills/learncc/references/ — `plugins/learncc/skills/learncc/SKILL.md` · `AVAILABLE PATCHES`
✓ Agente de validação do curso é definido apenas como prompt Markdown, sem implementação — `plugins/learncc/agents/learncc-validator.md` · `learncc-validator`
✓ Hook faz backup e restauração de progresso via cp, com parse jq e fallback grep — lógica de ~3 KB, nada genérico — `plugins/learncc/hooks/scripts/session-context.sh` · `BACKUP_FILE`
✗ Projeto é distribuído como plugin de marketplace do Claude Code, não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Exemplos de hooks são apenas JSON ilustrativo para o curso — `plugins/learncc/examples/example-hook.json` · `example-hook.json`

### s27183/adi-atp-plugin — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem de programação; só documentação e configuração — `README.md` · `adi-atp-plugin`
✓ Estrutura de plugin do marketplace do Claude, não uma biblioteca ou CLI reutilizável — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração MCP declarativa, não um servidor MCP implementado — `.mcp.json` · `mcp`
✗ Skill em puro Markdown, sem implementação — `skills/review-security/SKILL.md` · `review-security`
✗ Referências de relatório são templates HTML estáticos — `skills/review-security/references/report-base.html` · `report-base`
✗ Formato de relatório documentado em texto, sem gerador de código — `references/report-format.md` · `report-format`

### sabahkemalcansu/claude-token-stats — descartar

- Código: 23 arquivos, 28 KB; linguagens: py 5 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (tema custo/tokens tangencia 16.7 cotas por tenant e 35.2 gasto aprovado, mas o código em si não serve)

✓ Hook Stop do Claude Code lê o transcript JSONL, extrai usage da última mensagem do assistente e acumula tokens/custo em stats.json — `hook.py` · `extract_last_assistant`
✓ Preços por modelo fixados em tabela (opus/sonnet/haiku, versões 3 e 4) com casamento por substring — `hook.py` · `PRICING`
✓ App de bandeja macOS em rumps que exibe custo total e abre dashboard, atualizando a cada 5 s — `app.py` · `ClaudeStatsApp`
✓ Dashboard desktop em customtkinter com custo total, última prompt e quebra por modelo — `dashboard.py` · `Dashboard`
✓ Registra o hook no settings.json do Claude Code, idempotente — `_register_hook.py` · `stop_hooks`
✓ Empacotamento como .app/.dmg macOS com venv criado na primeira execução e launchd para autostart — `build_dmg.sh` · `DMG_PATH`

### saehwanpark/meta-harness — descartar

- Código: 84 arquivos, 102 KB; linguagens: py 14 arq., ps1 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O comando CLI apenas planeja e aplica cópias de arquivos de skill, com subcomandos install/audit/doctor/compile/validate/prune — `scripts/install_harness.py` · `build_parser`
✓ Audit lê o repositório-alvo de forma read-only e classifica a operação (novo harness, migração, drift repair) sem mutar nada — `scripts/audit_harness.py` · `audit_target`
✓ Núcleo do instalador é um planner puro de operações de filesystem (CREATE/UPDATE/KEEP/SKIP/REMOVE/CONFLICT) para instalar perfis em .codex/.cursor/.antigravity — `scripts/installer_core.py` · `InstallPlan`
✓ TUI sem dependências externas apenas coleta escolhas de escopo/agentes e delega ao mesmo planner — `scripts/installer_tui.py` · `run_tui`
✓ Instaladores detectam Python 3.8+ e clonam o repositório para ~/.meta-harness criando launchers no PATH — `install.sh` · `find_python`
✓ O produto instalado é markdown: skill portável e referências de adapters por agente (codex, cursor, pi, antigravity), não executa código de agente — `.agents/skills/harness/SKILL.md` · `SKILL.md`
✓ Model policies (inherit/fast/economy/balanced/strong) são apenas metadados textuais renderizados nos perfis gerados, sem roteamento real — `scripts/installer_core.py` · `MODEL_POLICIES`

### salesforceairesearch/agentforce-adlc — descartar

- Código: 175 arquivos, 116 KB; linguagens: py 27 arq., mjs 3 arq., sh 1 arq.; licença detectada: LICENSE.txt: Creative Commons Attribution-NonCommercial 4.0 International Public License (modelo: CC BY-NC 4.0 (Creative Commons Attribution-NonCommercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts Python descobrem alvos de arquivos .agent (flow://, apex://, retriever://) via sf CLI e reportam ausentes com sugestões fuzzy — `scripts/discover.py` · `DiscoveryReport`
✓ Valida que I/O declarado no .agent bate com o schema real do alvo via REST/Tooling API da org — `scripts/discover.py` · `validate_action_io`
✓ Scaffold gera stubs de metadata Salesforce (Flow XML, Apex, permission set, remote site) classificando ações por padrões de texto — `scripts/scaffold.py` · `classify_action`
✓ Geradores emitem classes Apex @InvocableMethod com Request/Response a partir de parâmetros — `scripts/generators/apex_stub.py` · `generate_apex_class`
✓ Descrição de SObjects para mapear campos a inputs/outputs de ações — `scripts/org_describe.py` · `match_fields`
✓ Hooks Python (guardrails, validação de agente) registrados como hooks do Claude Code — `shared/hooks/scripts/guardrails.py` · `stdin_utils`
✓ Instalador multi-alvo (claude/codex/cursor) copia skills, agentes e hooks para diretórios do cliente — `tools/install.py` · `get_target_dirs`
✓ Maioria do conteúdo é documentação Markdown de skills/padrões AgentScript, não código executável genérico — `skills/agentforce-generate/references/agent-script-core-language.md` · `AgentScript`

### saltbo/agent-kanban — descartar

- Código: 462 arquivos, 14 KB; linguagens: ts 118 arq., tsx 67 arq., mjs 1 arq.; licença detectada: LICENSE: # Functional Source License, Version 1.1, Apache 2.0 Future License  (modelo: Functional Source License 1.1 (Apache 2.0 Future License) — não é licença de código aberto, uso restrito)
- Serve ao zylos: Nada essencial: é TypeScript sobre Cloudflare D1/Workers, enquanto o zylos é Rust com SQLite próprio. A única ideia aproveitável — cursor de eventos por offset e teto de linhas por partição de tarefa — já é território do F31/F34 (coordenador de projetos, fila durável) e não justifica garimpo.
- Já no plano: F31 (31.1–31.9, coordenador/projeto com chat, cartões e conversas), 34.3 (coordenação de agentes no mesmo repositório), 34.10 (fila durável), 37.12/37.13 (skills e subagentes)

✓ Board kanban em React com rotas protegidas por sessão para boards, agentes e máquinas — `src/App.tsx` · `ProtectedRoute`
✓ API em Hono no Cloudflare Worker com middleware de autenticação, CSRF e versionamento de contrato v2 — `server/http/app.ts` · `v2ApiVersionMiddleware`
✓ Truncamento hard de 500 linhas por partição de tarefa para proteger o orçamento de leitura do D1 — `server/db/index.ts` · `MAX_TASK_PARTITION_ROWS`
✓ Casos de uso de despacho e recuperação de reivindicação de tarefa com sessão — `server/usecases/tasks/recoverTaskClaimSession.ts` · `recoverTaskClaimSession`
✓ Server-SSE para o board com eventos de presença de agentes — `server/adapters/stream/boardSSE.ts` · `boardSSE`
✓ Middleware de idempotência com snapshots de resposta (migração 0051) — `server/http/middleware/idempotency.ts` · `resourceServerErrorHandler`
✓ UIs de ferramentas de agente (Bash, Edit, Task, WebFetch etc.) só de renderização, acopladas a assistant-ui — `src/features/tasks/components/chat/tool-uis/index.tsx` · `ChatToolUIs`
✗ Token assinado no resource server para observação de sessão de tarefa (ADR 0008) — `server/http/resource-server/signedToken.ts` · `signedToken`

### samacs/closedrings-mcp — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código-fonte encontrado no repositório (seção de trechos vazia, bytes de código: nenhuma) — `README.md` · `closedrings`
✓ Estrutura é um plugin/skill para o marketplace do Claude, não um sistema executável — `plugins/closedrings/.claude-plugin/plugin.json` · `plugin`
✓ Habilidade em Markdown puro, sem implementação — `plugins/closedrings/skills/closedrings-track-time/SKILL.md` · `SKILL`
✓ Arquitetura descrita em Markdown, sem código que a implemente — `docs/architecture.md` · `architecture`
✓ Manifest de submissão ao marketplace Claude Desktop — `manifests/claude-desktop/submission.md` · `submission`
✗ Skill raiz também só documentação — `skill/SKILL.md` · `SKILL`

### sandgardenhq/sgai — descartar

- Código: 480 arquivos, 33 KB; linguagens: tsx 73 arq., go 58 arq., ts 16 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de gate de conclusão por script verificável (completionGateScript) e o descarte de sessão travada são padrões úteis, mas o plano já os cobre (37.8 /objetivo, 34.3, 34.18); a estatística de tokens por agente/modelo poderia inspirar métricas do F25.2. Nada de mecanismo que o plano não tenha.
- Já no plano: 37.8, 37.13, 37.15, 34.3, 34.18, 34.22, 27A, 25.2

✓ Loop do coordenador que bloqueia conclusão do workflow enquanto houver TODOs pendentes, marcando StatusWorking de volta — `cmd/sgai/agent_runtime.go` · `blockCompletionOnPendingTodos`
✓ Portão de conclusão verificável: roda um script shell (completionGateScript) e só permite status=complete se ele passar — `cmd/sgai/agent_runtime.go` · `blockCompletionOnGateScript`
✓ Executa agentes como processos filhos do opencode com grupo de processo próprio, captura de sessionID via stdout e cancelamento por contexto — `cmd/sgai/agent_process.go` · `executeAgentProcess`
✓ Exporta sessões do opencode como JSON para diretório de retrospectivas por iteração — `cmd/sgai/agent_process.go` · `exportAgentSession`
✓ Instrução de prompt que obriga o coordenador a delegar em lote a Task subagents paralelos e registrar a justificativa quando serializar — `cmd/sgai/agent_runtime.go` · `buildAgentMessage`
✓ Recuperação de loop travado: descarta a sessão do agente após 50 iterações consecutivas em working — `cmd/sgai/agent_runtime.go` · `handleWorkingLoop`
✓ Agregação de uso de tokens por agente e modelo consultando o banco SQLite do opencode em modo read-only com retry — `cmd/sgai/cmd_usage.go` · `queryTokenUsage`
✓ Servidor MCP interno próprio rodando como subcomando do binário — `cmd/sgai/main.go` · `runInternalMCP`

### sanity-io/agent-toolkit — descartar

- Código: 103 arquivos, 10 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada no núcleo; no máximo inspiração marginal para o item 32.9 (integridade/validação de manifests de plugins e skills), já coberto pelo plano. As skills são específicas do Sanity CMS.
- Já no plano: 32.9 (integridade de plugins, skills e MCP com SHA-256 + OSV); 37.12 (skills completas) cobre o formato de skills

✓ Validador de plugin busca esquemas JSON remotos (plugin.schema.json e mcp.schema.json do agent-plugins.org) e valida plugin.json e mcp.json com Ajv2020, saindo com código 1 em erro — `scripts/validate-agent-plugin.mjs` · `Ajv2020`
✓ Script percorre recursivamente diretórios com readdir/withFileTypes para coletar arquivos — `scripts/validate-cursor-plugin.mjs` · `walkFiles`
✓ Parser próprio de frontmatter YAML em Markdown: exige bloco ---\n...\n--- e extrai campos chave:valor linha a linha — `scripts/validate-cursor-plugin.mjs` · `parseFrontmatter`
✓ Valida que todo SKILL.md de skills/ tem 'name' e 'description' no frontmatter, e comandos/regras têm 'description' — `scripts/validate-cursor-plugin.mjs` · `validateComponentFrontmatter`
✓ Verifica que caminhos referenciados nos manifestos (logo, rules, skills, agents, commands, hooks, mcpServers) são relativos seguros e existem no disco — `scripts/validate-cursor-plugin.mjs` · `validateReferencedPath`
✓ Extrai valores de caminho de campos que podem ser string, array ou objeto com path/file — `scripts/validate-cursor-plugin.mjs` · `extractPathValues`
✓ Valida entrada do marketplace: nome kebab-case, owner.name obrigatório, plugins array não vazio e nomes duplicados — `scripts/validate-cursor-plugin.mjs` · `summarizeAndExit`
✗ O restante do repositório (103 arquivos) é conteúdo documental: SKILL.md e referências .md sobre Sanity/Portable Text, sem código executável além dos validadores — `skills/sanity-best-practices/SKILL.md` · `SKILL.md`

### sankaiai/ats-optimized-resume-agent-skill — descartar

- Código: 38 arquivos, 44 KB; linguagens: py 12 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI pip que valida JSON de currículo e renderiza DOCX, com subcomandos render e validate — `renderer/src/cli.py` · `TailoredResume`
✓ Geração determinística de documento Word via python-docx, com seções ordenadas por campo do JSON — `renderer/src/rendering/render_docx.py` · `ResumeRenderer`
✓ Contrato tipado em dataclasses entre o JSON do LLM e o renderizador — `renderer/src/schemas/resume_schema.py` · `TailoredResume`
✓ Configuração completa de layout (fontes, margens, bordas, ordem de seções) em dataclass — `renderer/src/rendering/config.py` · `RenderConfig`
✓ Validação de saída com relatório e código de saída não-zero em falha — `renderer/src/validation/validate_output.py` · `validate`
✓ Instalador PowerShell que copia SKILL.md para ~/.claude/skills e roda pip install — `install.ps1` · `Scope`
✓ Instalador bash equivalente com escopos user/project/local — `install.sh` · `SKILLS_DIR`
✓ Utilitários de E/S JSON e slug de nome de arquivo — `renderer/src/utils/utils.py` · `load_json`

### sanmak/specops — descartar

- Código: 390 arquivos, 99 KB; linguagens: sh 13 arq., py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código; no máximo ideias de prompt (formato de spec tasks.md/design.md, gates de revisão) que o plano já cobre com muito mais profundidade (F37.2, F37.17, F34.2). Não há mecanismo executável para reaproveitar.
- Já no plano: F37.2 (ZYLOS.md/instruções de projeto), F37.17 (revisão de código), F34.2 (rastro vira teste de regressão), 13.5 (detector de simulação) já cobrem melhor o que o specops descreve em Markdown

✓ Script de instalação apenas detecta ferramentas de coding agent instaladas e copia arquivos de prompt por plataforma, sem lógica de agente — `setup.sh` · `detect_platforms`
✓ Gerador que monta arquivos de instruções por plataforma por substituição de texto em módulos Markdown ({{ variavel }}) — `generator/generate.py` · `render_template`
✓ Validador que só confere se marcadores de texto obrigatórios aparecem nos arquivos gerados e se operações abstratas foram substituídas — `generator/validate.py` · `SAFETY_MARKERS`
✓ Linter que percorre tasks.md e falha se tarefa marcada como completed tem checkbox não marcado — `scripts/lint-spec-artifacts.py` · `lint_checkbox_staleness`
✓ Parser simples de tasks.md em Markdown com regex, sem estrutura de dados executável além de dicts — `scripts/lint-spec-artifacts.py` · `parse_tasks`
✓ Verificação de integridade que só testa existência de arquivos e validade de JSON — `verify.sh` · `check_file`
✓ Script que sobe versão nos platform.json e regenera CHECKSUMS.sha256 — `scripts/bump-version.sh` · `REGEN_CHECKSUMS`
✓ Ganchos git que rodam validação JSON, ShellCheck e markdownlint em pre-commit/pre-push — `scripts/install-hooks.sh` · `HOOKS_DIR`

### sansin/claude-plugins — descartar

- Código: 72 arquivos, 11 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (formato de skills aparece em 37.12 e assinatura de plugins em 35.4, mas este repo é só conteúdo para Claude Code, não implementa nada disso)

✓ Validador de plugins em Python que checa manifest, frontmatter de skills/agents, kebab-case, semver e padrões de segredos (AWS key, api_key) — `scripts/validate_plugin.py` · `validate_plugin`
✓ Função que faz parse de frontmatter YAML em Markdown e retorna (metadados, corpo) — `scripts/validate_plugin.py` · `parse_frontmatter`
✓ Script bash que copia templates/plugin-template para plugins/<nome> e substitui placeholders no plugin.json e README — `scripts/new_plugin.sh` · `new_plugin.sh`
✓ Script bash que empacota um plugin em dist/<nome>.plugin via zip após validação — `scripts/package_plugin.sh` · `package_plugin.sh`
✓ Validação específica de skills: frontmatter name igual ao diretório, mínimo de frases-gatilho entre aspas, limite de 3000 palavras — `scripts/validate_plugin.py` · `SECRET_PATTERNS`
✗ Conteúdo do único plugin é dbt: skills de materializations, snapshots, incremental, semantic layer — tudo documentação Markdown, sem código executável — `plugins/dbt-engineer/skills/incremental/SKILL.md` · `SKILL.md`

### sap/mdk-mcp-server — descartar

- Código: 4048 arquivos, 115 KB; linguagens: js 627 arq., ts 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa servidor MCP com transporte stdio expondo ferramentas mdk-create, mdk-gen, mdk-manage e mdk-docs para gerar artefatos MDK (páginas, ações, i18n) — `src/index.ts` · `StdioServerTransport`
✓ Detecta projetos SAP CAP verificando .cdsrc.json e dependência @sap/cds e resolve o subprojeto MDK sob app/ — `src/cap-utils.ts` · `isCapProject`
✓ Faz wrapping de @sap/artifact-management para extrair serviços CDS e EDMX, com cache por workspace canônico — `src/artifact-management-wrapper.ts` · `getServicesInfo`
✓ Autentica no Cloud Foundry lendo ~/.cf/config.json e resolve o binário cf para caminhos confiáveis contra injeção de PATH — `src/cf-auth.ts` · `getCFToken`
✓ Fatiamento de esquemas JSON para embedding com chunks por propriedade e hierarquia de pais — `src/chunker.ts` · `Chunker`
✓ Ingestão de conhecimento a partir de repositórios GitHub via Octokit, com cache em disco e banco vetorial local — `src/ingest-github-knowledge.ts` · `ingestGitHubKnowledge`
✓ Busca vetorial de exemplos de regras exposta como ferramenta (artifactType=rule) usando retrieveAndStore/search — `src/index.ts` · `searchNames`
✓ Telemetria via @sap-ux/telemetry enviando eventos de uso do servidor MCP — `src/telemetry/index.ts` · `TelemetryHelper`

### sap/ui-theme-designer-plugins-for-coding-agents — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum byte de código nas linguagens computáveis; os 35 arquivos são docs, CI e templates — `README.md` · `README`
✓ Plugin definido apenas por manifesto declarativo, sem implementação — `plugins/ui-theme-designer/plugin.json` · `plugin`
✓ Conteúdo do agente é uma skill em Markdown (instruções de design tokens), não código — `plugins/ui-theme-designer/skills/ui-theme-designer-design-tokens/SKILL.md` · `SKILL.md`
✓ Docs de desenvolvimento/guidelines, sem código — `docs/Guidelines.md` · `Guidelines`
✗ Segunda skill também só em Markdown — `plugins/ui-theme-designer/skills/ui-theme-designer-help/SKILL.md` · `SKILL.md`
✗ Área de skills contém apenas arquivos de config npm, sem fonte — `plugins/ui-theme-designer/skills/ui-theme-designer-design-tokens/package.json` · `package.json`

### sapdev-ai/sap-dev — descartar

- Código: 978 arquivos, 161 KB; linguagens: ps1 219 arq., py 6 arq., mjs 4 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Ideias marginais apenas: o padrão de ratchets de lint promovidos de WARN a ERROR e o hook que falha aberto são conceitos já cobertos pelo plano (F13.5 detector de simulação, F14 egress, F26.2 fuzzing). Nenhum código é transplantável — é tudo PowerShell/VBS específico de SAP.
- Já no plano: não

✓ Verificador de consistência do marketplace que cruza skills/agentes registrados com o disco e impõe contratos de sessão SAP em VBS (AttachSapSession) — `scripts/check-consistency.mjs` · `listVbsTemplates`
✓ Teste offline de isolamento de sessões paralelas de IA com breadcrumbs pid->id e broker que faz spawn de sessão SAP nova — `scripts/test-ai-session-isolation.ps1` · `Get-SapAiSessionId`
✓ Hook PreToolUse que bloqueia escrita de scripts gerados na raiz do temp e falha aberto, com modos block/warn/off — `scripts/run-temp-hook.mjs` · `findRootScripts`
✓ Lint determinístico offline de código ABAP gerado com regras contratuais (LIMITES de linha, MESSAGE literal, SELECT com hostvars) — `scripts/lint-abap-contract.mjs` · `checkSource`
✓ Diff esqueleto offline comparando manifest de rastreabilidade, dependências e mensagens do ABAP gerado contra fixtures em case.json — `scripts/diff-abap-skeleton.mjs` · `diffSkeleton`
✓ Setup de desenvolvedor que cifra senha com DPAPI e grava em userconfig.json via Set-SapUserSetting — `scripts/dev-setup.ps1` · `Set-SapUserSetting`
✓ Biblioteca de settings com cache e visão mesclada (settings.local.json > userconfig.json > settings.json) — `plugins/sap-dev-core/shared/scripts/sap_settings_lib.ps1` · `Get-SapSettings`

### scala-digest/agent4s — descartar

- Código: 197 arquivos, 59 KB; linguagens: scala 86 arq., sh 9 arq., rb 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código Scala analisando Scala, não reutilizável no zylos em Rust. Como referência conceitual, valida escolhas já no plano (servidor MCP por stdio no 27.1, LSP/inteligência de código no 37.18) e ideias menores como diff simbólico por hash e supressões de findings com escopo que poderiam inspirar o 34.2 e o 37.17.
- Já no plano: 27.1-27.6 (MCP por stdio), 37.18 (inteligência de código via LSP), 37.17 (revisão de código), 34.2 (rastro vira teste de regressão)

✓ Servidor MCP exposto pela CLI via modo 'mcp' que inicia McpServer sobre stdin/stdout — `src/cli.scala` · `McpServer.run`
✓ Registro declarativo de ~35 comandos de análise (call-graph, refs, hierarchy, coverage, diff) com flags de índice e filtros — `src/CommandRegistry.scala` · `CommandSpec`
✓ Detecção de mais de 40 padrões de bug com severidade, categoria (Security, Concurrency, Effect) e descrição, incluindo taint flow — `src/agent4s-model.scala` · `BugPattern`
✓ Indexação incremental com cache: arquivos inalterados reutilizam o cache e estatísticas de índice (cachedLoad, parseFailures) — `src/commands/index.scala` · `cmdIndex`
✓ Memórias de supressão de achados persistidas em JSONL com escopo global/arquivo/método e fonte (triagem LLM, manual, comunidade) — `src/commands/memory.scala` · `MemoryStore`
✓ Diferença de símbolos contra um ref do git calculando SHA-256 do corpo das declarações e rastreando owners — `src/analysis.scala` · `extractSymbolsFromSource`
✓ Filtros compartilhados de caminho/teste/pacote e coleta de membros herdados com busca em cadeia pelos pais — `src/CommandHelpers.scala` · `collectInheritedMembers`
✓ Execução em lote de múltiplas consultas num único processo com orçamento de saída por linha — `src/cli.scala` · `runBatch`

### scala/docs.scala-lang — descartar

- Código: 2001 arquivos, 19 KB; linguagens: js 14 arq., rb 8 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no resumo (na prática CC BY-SA / Apache-2.0 no upstream, mas não aparece aqui))
- Serve ao zylos: nada
- Já no plano: não

✓ Site estático Jekyll com plugins Ruby próprios de conversão e renderização de Markdown — `_plugins/mdoc_replace.rb` · `MdocConverter`
✓ Plugin Liquid que registra a tag 'tabs' e valida conjuntos de abas (versões do Scala, ferramentas de build) com erros de sintaxe dedicados — `_plugins/jekyll-tabs-lib/jekyll-tabs-4scala.rb` · `TabsBlock`
✓ Script de build que executa o mdoc para compilar/validar snippets Scala nos Markdowns via coursier (cs launch) — `scripts/run-mdoc.sh` · `mdoc`
✓ Plugin para variáveis de front matter em permalinks e redirect_from, registrado em hooks do Jekyll — `_plugins/sip_number_permalink.rb` · `UrlDrop`
✓ Tag Liquid customizada 'altDetails' que renderiza conteúdo markdown dentro de um template ERB — `_plugins/alt-details-lib/alt-details.rb` · `AltDetailsBlock`
✓ Arquivos de dados apenas com contadores de estudantes por país para um mapa-múndi no site — `resources/dat/worldmap-counts.js` · `studentData`
✗ A árvore é dominada por conteúdo documental em dezenas de idiomas (tour, overviews, cheatsheets, livros), não por código funcional — `_ba/tour/basics.md` · `basics`

### scaledown-team/slm_agent — descartar

- Código: 19 arquivos, 131 KB; linguagens: ts 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de mapear capacidades/limites de modelos num catálogo tipado ecoa o item 28.3 do plano, mas aqui é conteúdo estático vendendo a API da ScaleDown, não um mecanismo reaproveitável. Os padrões de detecção de chamadas de IA são triviais (regex grep) e sem valor para o gateway Rust do zylos.
- Já no plano: 28.3, 28.6 (capacidades e línguas compatíveis dos provedores); MCP servidor já coberto por 27.1–27.5

✓ Servidor MCP com 4 ferramentas (padrões de detecção, templates, capacidades, plano de migração) registradas sobre @modelcontextprotocol/sdk — `src/index.ts` · `createServer`
✓ Transporte Streamable HTTP stateless sem sessão, com auth Bearer timing-safe e teto de corpo de 1 MB, mais probe /healthz — `src/http.ts` · `startHttpServer`
✓ Gera relatório de migração markdown tipado com resumo, complexidade e decomposição de chamadas complexas — `src/tools/analyzer.ts` · `generateMigrationPlanMarkdown`
✓ Catálogo declarado das capacidades/limites dos modelos ScaleDown (classify, extract, summarize, toolcall, compress) — `src/tools/capabilities.ts` · `MODELS`
✓ Padrões grep -E para detectar chamadas de provedores de IA (OpenAI, Anthropic, LangChain, LlamaIndex, Cohere, Google, Vercel AI) em Python e TS/JS — `src/tools/patterns.ts` · `AI_PROVIDER_PATTERNS`
✓ Templates antes/depois de integração em Python e TypeScript com retry/backoff embutido nos snippets — `src/tools/templates.ts` · `IntegrationTemplate`
✓ Classificador aceita formas curtas (compress, classify, tool_call) e valida via zod que slm_type existe quando handler é scaledown — `src/index.ts` · `SHORT_SLM_TYPES`

### scandit/scandit-sdk-skills — descartar

- Código: 349 arquivos, 17 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código real é um script Python de diagnóstico de leitura de código de barras: calcula módulos por simbologia e PPM a partir de pixels/corners/imagem — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `ppm_calc`
✓ Função modules codifica contagem de módulos de simbologias (Code128, Code39, QR, PDF417, Codabar, Code11 etc.) com regras de start/stop e quiet zone — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `modules`
✓ Função profile estima PPM de uma imagem via numpy/Pillow amostrando linha sobre o código com interpolação bilinear — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `profile`
✓ Veredicto de qualidade de leitura em faixas fixas (BORDERLINE/ROBUST/PRODUCTION) — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `verdict`
✗ Repositório é um pacote de plugins/skills em Markdown para SDKs de captura de código de barras, ID e AR, distribuído via marketplace para editores/agentes — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configura MCP server para expor as skills como recursos de MCP — `.mcp.json` · `mcp_config.json`
✗ Skills são documentos de integração/migração por plataforma (Android, iOS, Web, Flutter, RN, Capacitor, Cordova, KMP, .NET), sem código executável — `skills/barcode-capture-android/SKILL.md` · `SKILL.md`

### scandit/skills — descartar

- Código: 349 arquivos, 17 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código real é um script Python de cálculo de pixels-per-module para diagnóstico de leitura de códigos de barras, utilitário específico do domínio Scandit. — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `ppm_calc.py`
✓ O script calcula contagem de módulos por simbologia (Code128, QR, PDF417 etc.) e dá veredito de robustez de leitura. — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `modules`
✓ O script estima PPM a partir da imagem via perfil de linha com numpy/Pillow (amostragem bilinear em 5 linhas paralelas). — `skills/scandit-linux-sdk/scripts/ppm_calc.py` · `profile`
✗ O repositório é composto quase inteiramente de arquivos SKILL.md e referências em Markdown para produtos Scandit (barcode/id/label capture, matrixscan etc.), não de código executável. — `skills/barcode-capture-android/SKILL.md` · `SKILL.md`
✗ Há empacotamento do conteúdo como plugins para múltiplas ferramentas de IA (Claude, Codex, Cursor, Antigravity) via manifests JSON, mas sem motor ou runtime próprio. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Declara um servidor MCP em mcp_config.json, mas não há implementação de servidor no repositório (só 1 arquivo Python em todo o repo). — `mcp_config.json` · `mcp_config.json`

### scratchpad-ai/clearskies-cowork-plugin — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código (extensões .rs, .ts, .py etc.); a lista de linguagens por bytes de código está vazia — `README.md` · `clearskies-cowork-plugin`
✗ São arquivos de comandos em Markdown para um plugin Claude/CRM de vendas, como pipeline-review, deal-review e meddic — conteúdo de prompt, não mecanismo — `plugins/clearskies/commands/pipeline-review.md` · `pipeline-review`
✗ O trecho central não achou nenhum código-fonte, apenas manifestos de plugin/marketplace e documentação de conectores — `plugins/clearskies/.claude-plugin/plugin.json` · `plugin.json`
✗ Não há implementação de gateway, agentes, memória/RAG, sandbox, MCP, ACP ou orquestração; só instruções em texto — `plugins/clearskies/CONNECTORS.md` · `CONNECTORS.md`

### scylladb/agent-skills — descartar

- Código: 68 arquivos, 7 KB; linguagens: sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o formato de skill (SKILL.md + referências) é de domínio específico do ScyllaDB e o zylos já tem seu próprio formato de skills (37.12, 34.8, 34.9).
- Já no plano: não

✓ CI valida estrutura das skills com uma ferramenta externa em Go (skill-validator), via script bash que faz diff de PR — `.github/scripts/validate-skills.sh` · `skill-validator`
✓ Skill de benchmark orquestra cassandra-stress em Docker em múltiplos loaders EC2 via SSH — `skills/scylladb-benchmark/scripts/cs-run.sh` · `cs-run`
✓ Script consolida latências p50/p90/p99 de logs HDR com awk e docker run — `skills/scylladb-benchmark/scripts/cs-latency.sh` · `HistogramLogProcessor`
✓ Helper define funções shell each/collect para executar comandos em paralelo via SSH e coletar resultados — `skills/scylladb-benchmark/scripts/loader-helpers.sh` · `collect`
✓ Conteúdo é documentação de modelagem de dados ScyllaDB (antipatterns, tombstones, TTL) em Markdown — `skills/scylladb-data-modeling/SKILL.md` · `SKILL.md`
✓ Suíte de testes duplica o validador de skills — `tests/validate-skills.sh` · `validate-skills`
✗ Repositório é um plugin/marketplace de skills em Markdown para Claude/Cursor, sem código de agente em Rust ou outra linguagem de runtime — `.claude-plugin/marketplace.json` · `marketplace`

### searchfit/searchfit-seo — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 30 arquivos e zero bytes de código em qualquer linguagem; nenhum arquivo .rs, .py ou .ts existe — `README.md` · `README.md`
✗ Agentes são definidos apenas por arquivos de instruções Markdown, sem implementação — `agents/seo-auditor/AGENT.md` · `AGENT.md`
✗ Skills são só documentos Markdown, não pacotes de código executável — `skills/keyword-clustering/SKILL.md` · `SKILL.md`
✗ Comandos são arquivos Markdown de prompt para uso no Claude, sem lógica — `commands/seo-check.md` · `seo-check.md`
✗ Configuração de plugin do Claude Code (marketplace), não um projeto de agentes autônomo — `.claude-plugin/plugin.json` · `plugin.json`
✗ A seção 'trechos dos arquivos centrais' está vazia: nenhum trecho de código para inspecionar — `.claude-plugin/marketplace.json` · `marketplace.json`

### seemseam/claude_codex_bridge — descartar

- Código: 4389 arquivos, 79 KB; linguagens: py 1954 arq., dart 151 arq., rs 12 arq., js 9 arq., sh 9 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: F20 (daemon/supervisor/serviço do Windows), 27.9–27.12 (Claude Code e Codex como agentes externos via Trait AgenteExterno), 37.13 (subagentes), F31 (coordenador de agentes)

✓ Daemon de projeto em Python com ciclo de vida (start/shutdown/heartbeat) e fence de startup — `lib/ccbd/app.py` · `CcbdApp`
✓ Servidor de socket do plano de controle com transporte TCP próprio no Windows e conjunto de operações mutantes — `lib/ccbd/socket_server_runtime/server.py` · `CcbdSocketServer`
✓ Serviço de runtime de agentes com attach, gerações de daemon/runtime e reconciliação de estado — `lib/ccbd/services/runtime.py` · `RuntimeService`
✓ Modelo de dados de runtime de agente com dezenas de campos de binding (tmux, pane, sessão) — `lib/agents/models_runtime/runtime_runtime/agent.py` · `AgentRuntime`
✓ CLI com comandos de fila, observador e linhagem de jobs entre agentes — `lib/cli/router.py` · `parse_start_args`
✓ CLI `ask` que só repassa para um handler de fase interna, sem lógica de ponte própria — `lib/ask_cli/main.py` · `main`
✓ Apenas 12 arquivos Rust num repositório dominado por Python (1954 arq.) e Dart, ou seja, nada diretamente aproveitável para o projeto Rust alvo — `README.md` · `ccb`

### seongsu-kang/tycono — descartar

- Código: 476 arquivos, 31 KB; linguagens: ts 78 arq., sh 15 arq., jsx 6 arq., js 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript, não Rust, e a essência (coordenador de projetos com papéis e autoridade, runner de Claude Code como agente externo, sessões órfãs, rastro visual) já aparece nas fases F31, F23.9, 27.9, 34.3 e 37.13 do plano. No máximo, a ideia de 'validador de autoridade por hierarquia de papéis' poderia inspirar detalhe do F31.
- Já no plano: F31 (31.1-31.9), F14, 34.3, 37.13, 27.9

✓ Motor com árvore organizacional que valida autoridade de dispatch/consulta/leitura/escrita entre papéis — `packages/server/src/api/src/engine/index.ts` · `validateDispatch`
✓ Laço de agente executável com provedor LLM adaptável — `packages/server/src/api/src/engine/index.ts` · `runAgentLoop`
✓ Abstração de runner com duas implementações: Claude Code CLI e API direta — `packages/server/src/api/src/engine/index.ts` · `ClaudeCliRunner`
✓ Roteira de API que monta contexto por papel e executa perguntas read-only com teto de turnos — `packages/server/src/api/src/routes/engine.ts` · `assembleContext`
✓ Servidor headless que detecta motor disponível, escolhe porta livre e grava arquivo de descoberta com PID/porta — `packages/server/bin/server.ts` · `detectEngine`
✓ Encerramento gracioso com guarda de ondas ativas (segundo Ctrl+C força) — `packages/server/bin/server.ts` · `getActiveWaveCount`
✓ Painel web em React Flow com grafo de tarefas via SSE e replay de ondas concluídas — `packages/server/src/ui/src/App.jsx` · `connectSSE`
✓ Serviço de recuperação de sessões órfãs marcadas como interrompidas na subida — `packages/server/src/api/src/server.ts` · `gracefulShutdown`

### seranking/seo-skills — descartar

- Código: 360 arquivos, 115 KB; linguagens: py 16 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de skills SEO em Markdown com manifestos de plugin para Claude Code, Codex e Cursor, que instala um servidor MCP externo da SE Ranking via OAuth — `install.sh` · `prompt_yn`
✓ Scripts Python que consultam a API do Google Analytics Data v1beta para relatórios de tráfego orgânico, com filtro de canal e cota — `scripts/ga4_report.py` · `organic_traffic_report`
✓ Script de credenciais Google que carrega config de ~/.config/seo-skills, OAuth local na porta 8085 e chaves de API por serviço (gsc, ga4, psi, crux) — `scripts/google_auth.py` · `load_config`
✓ Consultas à CrUX History API com análise de tendência de Core Web Vitals (média das 4 primeiras vs. 4 últimas semanas) — `scripts/crux_history.py` · `detect_trends`
✓ Construtor de uma 'edição directory' do plugin: aplica marcadores, substituições e regex de texto proibido (credenciais, curl\|bash, npx) e valida com testes unitários — `directory-edition/build.py` · `apply_markers`
✓ Script de administração GA4 que lista contas e propriedades visíveis via AnalyticsAdminServiceClient — `scripts/ga4_admin.py` · `list_properties`
✗ Exemplos são relatórios SEO gerados (drift, backlinks, hreflang, schema), não código de agente — `examples/seo-drift-wix-com-20260514/compare/DRIFT-REPORT.md` · `DRIFT-REPORT`

### servicenow/sdk — descartar

- Código: 19 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Explica workaround de não usar symlinks porque marketplaces git-subdir só puxam o caminho escopado — `scripts/sync-skills.sh` · `set -euo pipefail`
✗ Script bash que apenas copia o SKILL.md canônico para os diretórios de cada provedor (claude, cursor, grok, antigravity) — `scripts/sync-skills.sh` · `sync-skills.sh (cp "$canonical" "$target")`
✗ Distribuição como plugin de marketplace para múltiplos agentes, com plugin.json por provedor — `providers/claude/plugin/.claude-plugin/plugin.json` · `plugin.json`
✗ Conteúdo é documentação/tutorial da Now SDK, não código executável — `skills/now-sdk/SKILL.md` · `SKILL.md`
✗ Arquivo de steering para o agente Kiro com instruções do SDK — `providers/kiro/steering/now-sdk.md` · `now-sdk.md`

### serxo1/planfirst-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (competências de planejamento/subagentes já cobertas por 37.12, 37.13 e F31, com implementação própria)

✗ Repositório com 9 arquivos, todos documentação/configuração, sem bytes de código em nenhuma linguagem — `README.md` · `nenhum símbolo de código (não há trechos de código)`
✗ Manifesto de plugin do marketplace do Claude Code, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json (arquivo de metadados, sem código)`
✗ Skill 'planfirst' definida apenas como instruções em Markdown — `skills/planfirst/SKILL.md` · `SKILL.md (documento, sem símbolos)`
✗ Regras de extração e recomendação escritas como regras de prompt, não como lógica de programa — `skills/planfirst/extraction-rules.md` · `nenhum (Markdown puro)`
✗ Arquivo de instruções para agente (CLAUDE.md), sem implementação — `CLAUDE.md` · `nenhum`

### seungwoo321/clawket — descartar

- Código: 116 arquivos, 33 KB; linguagens: cjs 20 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O único mecanismo com substância é o recibo de execução com input_hash/report_hash em scripts/record-run.cjs, que valida a ideia do item 35.1 mas não traz código Rust reaproveitável. O classificador de comandos destrutivos e os gates de hook são shell/JS específicos de Claude Code e o plano já cobre equivalentes (34.1, 37.3, F14).
- Já no plano: 35.1, 35.5, 34.1, 37.3, F14.4/F14.5

✓ Grava execuções de verificação como evidência no daemon, enviando command, input_hash (sha256 do estado git: HEAD, status porcelana, diff binário e conteúdo de arquivos não rastreados) e depois exit_code e report_hash do stdout+stderr — `scripts/record-run.cjs` · `inputHash`
✓ Comunica-se com o daemon local lendo clawketd.port e clawketd.token de ~/.cache/clawket e autenticando via cabeçalho X-Clawket-Token — `scripts/record-run.cjs` · `daemonRequest`
✓ Launcher MCP que garante a instalação do plugin antes de spawnar o binário da CLI, chamando ensureInstalled de adapters/shared/claude-hooks.cjs e depois spawn(bin, ['mcp']) — `scripts/mcp-launch.cjs` · `cliBinPath`
✓ Validador de compatibilidade que verifica faixas SemVer em compat.json contra os pins de components.json com comparadores embutidos (sem dependências externas) — `scripts/validate-compat.cjs` · `satisfies`
✓ Script de desenvolvimento que para o daemon, remove cache do plugin e arquivos de lock (clawketd.sock/port/pid) e opcionalmente apaga dados do usuário em XDG dirs — `scripts/dev-fresh-install.cjs` · `stopDaemon`
✓ Guarda de deriva de tradução ko↔en que compara contagem de cabeçalhos, blocos de código e conjunto de URLs entre pares *.ko.md e seus irmãos em inglês, com limiares de 14/21 dias — `scripts/check-i18n-sync.sh` · `extract_urls`
✗ O build.sh está deprecated: o repositório é só um plugin shell; os binários (clawketd, clawket, clawket-mcp-rs) são empurrados por repos de origem separados via deploy-to-plugin.sh — `scripts/build.sh` · `main`

### sebastianbreguel/engram — indisponível

repositório inexistente ou privado
