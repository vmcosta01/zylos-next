# Catálogo — lote 023

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 12 · descartar 38 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [francyjglisboa/agent-skills-platform](https://github.com/francyjglisboa/agent-skills-platform) | garimpar | Gerenciador de skills em Python + app Tauri real (marketplace, instalação multiplataforma, lixeira, library git sincronizada), mas o núcleo é Python e o plano do zylos já cobre skills, marketplace e integridade de plugins — vale garimpar só o modelo de registry/library. |
| 2 | [frane/agented](https://github.com/frane/agented) | garimpar | Editor de texto persistente para agentes LLM em Go com transações, undo/redo, tokens de estado, drift de disco e integração MCP/LSP — mecanismo real e testado, mas em Go e com sobreposição parcial com itens do plano. |
| 3 | [frane/vibesurfer](https://github.com/frane/vibesurfer) | garimpar | Browser controlado por agente em Rust com daemon de socket, MCP, gravação de vídeo e engine WebKit multiplataforma — navegador headless nativo sem Chrome é a peça que o plano do zylos não cobre. |
| 4 | [frdel/agent-zero](https://github.com/frdel/agent-zero) | garimpar | Código real e maduro de framework de agentes em Python, mas já coberto (e superado em arquitetura) pelo plano; só alguns mecanismos pontuais valem garimpo. |
| 5 | [freepeak/leankg](https://github.com/freepeak/leankg) | garimpar | Código Go real e maduro de grafo de conhecimento de código + memória para agentes (MCP/REST, embeddings com stamp de coleção, LSP, telemetria), mas é outro ecossistema (Go, não Rust), então serve como referência de mecanismos para o F22 e itens 37.x, não como dependência. |
| 6 | [freibergergarcia/phone-a-friend](https://github.com/freibergergarcia/phone-a-friend) | garimpar | Código TypeScript real e bem testado de orquestração multiagente que delega a CLIs de agentes externos (claude, codex, gemini etc.), com guardrails de loop que o plano cobre só parcialmente. |
| 7 | [frmoretto/hardstop](https://github.com/frmoretto/hardstop) | garimpar | Camada de bloqueio pré-execução em Python com padrões YAML e pontuação de risco; o mecanismo já é coberto pelo plano, mas o corpus de padrões (regex por MITRE ATT&CK) é reaproveitável como dados para o 34.1/F14. |
| 8 | [gabrielekarra/mcp-anything](https://github.com/gabrielekarra/mcp-anything) | garimpar | Ferramenta Python madura que gera servidores MCP a partir de código-fonte/specs (analisadores AST para Rust/Go/Java/Express/Rails, codegen FastMCP/mcp-use, eval e conformance) — mecanismo concreto que o plano do zylos não cobre explicitamente, embora não seja Rust e só partes conceituais sirvam. |
| 9 | [garrytan/gbrain-evals](https://github.com/garrytan/gbrain-evals) | garimpar | Harness de evals real (TypeScript/Bun) com geradores de mundos selados, recibos e orçamento falha-fechada; não é orquestração de agentes, mas a metodologia de avaliação de memória/RAG é reaproveitável. |
| 10 | [garrytan/gstack](https://github.com/garrytan/gstack) | garimpar | Harness TypeScript completo de gates, receipts e diffs auditáveis com mecanismos concretos reaproveitáveis (gate-diff, pregate, CI-carry, registry de hosts), mas em TS, não Rust. |
| 11 | [geekan/metagpt](https://github.com/geekan/metagpt) | garimpar | Framework Python de multi-agentes com código real e maduro, mas arquitetura e stack (Python/llama-index) pouco reaproveitáveis ao zylos em Rust; só ideias pontuais valem. |
| 12 | [generalaction/emdash](https://github.com/generalaction/emdash) | garimpar | Desktop Electron/TS sólido para orquestrar agentes de código em worktrees com ACP, mas é TypeScript/React (não Rust) e quase tudo já está coberto pelo plano; vale só como referência de padrões. |
| 13 | [firetiger-oss/claude-plugin](https://github.com/firetiger-oss/claude-plugin) | descartar | Repositório só de documentação/promoção (skills e agentes em Markdown para observabilidade Firetiger), sem nenhum código real — 0 bytes de código. |
| 14 | [flow-open-project/flow](https://github.com/flow-open-project/flow) | descartar | Pesquisa de pruning de LLMs (esparsidade n:m) com hardware CIM em Python/Verilog; nada de agentes, orquestração ou código Rust aplicável ao zylos. |
| 15 | [flowiseai/flowise](https://github.com/flowiseai/flowise) | descartar | Builder visual de fluxos de agentes em TypeScript/React (monorepo npm), sem motor de agentes Rust reaproveitável e com nada que o plano já não cubra melhor; grande parte do código é UI de canvas e servidor Express genérico. |
| 16 | [flowsery/claude-plugin](https://github.com/flowsery/claude-plugin) | descartar | Não há código real: são só arquivos de manifesto e documentação (JSON, Markdown), nenhum trecho de código-fonte foi encontrado; não há mecanismo concreto e reaproveitável para o zylos. |
| 17 | [fluidityiq/patent-intelligence-plugin](https://github.com/fluidityiq/patent-intelligence-plugin) | descartar | Não há código real: 8 arquivos, zero bytes de código, apenas Markdown, JSON de plugin e um SKILL.md de Claude plugin. |
| 18 | [forcedotcom/sf-skills](https://github.com/forcedotcom/sf-skills) | descartar | Coleção de skills/prompts para desenvolvimento na plataforma Salesforce (sf CLI, SOQL, Agentforce, Data Cloud), sem mecanismo de agente/orquestração reaproveitável em Rust para o zylos. |
| 19 | [forrestchang/andrej-karpathy-skills](https://github.com/forrestchang/andrej-karpathy-skills) | descartar | Não há código algum: só arquivos Markdown e JSON de configuração de plugin (skills de prompt), sem nada reaproveitável. |
| 20 | [fortuneflick/warmysender-plugin](https://github.com/fortuneflick/warmysender-plugin) | descartar | Não há nenhum código real: apenas plugin.json, .mcp.json, imagens e três SKILL.md em Markdown (0 bytes de código), sem mecanismo executável. |
| 21 | [fortytwo-network/fortytwo-mcp-skills](https://github.com/fortytwo-network/fortytwo-mcp-skills) | descartar | Script de cliente MCP em Python pago via x402/USDC para um serviço de rede específico (fortytwo.network), sem mecânica reutilizável para o zylos. |
| 22 | [foundationagents/openmanus](https://github.com/foundationagents/openmanus) | descartar | Framework Python de agente ReAct genérico cujos mecanismos (MCP stdio, A2A, sandbox Docker, fluxo de planejamento) já estão cobertos de forma mais profunda no plano Rust do zylos; sem mecanismo novo reaproveitável. |
| 23 | [fractalairesearchlabs/pievolve](https://github.com/fractalairesearchlabs/pievolve) | descartar | Repositório sem nenhum código: 4 arquivos, apenas README, LICENSE e imagens, sem linguagem alguma. |
| 24 | [fractera/agent-engineering-infrastructure](https://github.com/fractera/agent-engineering-infrastructure) | descartar | Plataforma Next.js/Node proprietária (WEB4) para montar sites com agentes Claude Code; código real e bem escrito, mas em JS/TS acoplado ao stack Fractera, e as ideias aproveitáveis (memória em diário, catálogo de skills, kits de agente com PTY) já têm equivalentes no plano em Rust. |
| 25 | [freshtechbro/claudedesignskills](https://github.com/freshtechbro/claudedesignskills) | descartar | Coleção de skills/plugins para Claude Code (3D, animação, design web) sem relação com o núcleo Rust do zylos; o código é só scaffolding Python de marketplace, e o plano já cobre skills integrais. |
| 26 | [fribidi/fribidi](https://github.com/fribidi/fribidi) | descartar | Biblioteca C de implementação do algoritmo bidirecional Unicode (UBA) para renderização de texto, sem nenhuma relação com agentes de IA, orquestração ou qualquer mecanismo do zylos. |
| 27 | [fullstorydev/subtext](https://github.com/fullstorydev/subtext) | descartar | Não há código de agentes: o repositório é só empacotamento de plugin/skills em Markdown (manifestos JSON e dois scripts de sincronização de versão/venda de skills), nada de gateway, orquestração ou runtime. |
| 28 | [fusion-software-ltd/decision-council](https://github.com/fusion-software-ltd/decision-council) | descartar | Sem nenhum código real: 20 arquivos, todos Markdown/JSON de configuração (prompts de agentes e skills), 0 bytes de código em nenhuma linguagem, sem licença; nada é executável ou reaproveitável. |
| 29 | [gabriel-f-santos/refactoring-driven-development](https://github.com/gabriel-f-santos/refactoring-driven-development) | descartar | Repositório sem código real: só arquivos Markdown de skills/templates para plugin Claude, nada executável em Rust. |
| 30 | [gabrielbarberini/laconic](https://github.com/gabrielbarberini/laconic) | descartar | Repositório de skill de prompt (respostas lacônicas) com um script de benchmark em Python e uma extensão TypeScript de um agente específico — nenhum mecanismo reaproveitável que o plano não cubra. |
| 31 | [gamefixxer/spec-driven-development](https://github.com/gamefixxer/spec-driven-development) | descartar | É um kit de distribuição de skill em Markdown (spec-driven development) para outros harnesses de agente: o código é só build/empacotamento/validação de prompts, sem nenhum mecanismo de execução de agentes |
| 32 | [garagon/nanostack](https://github.com/garagon/nanostack) | descartar | Coleção de skills e scripts bash para fluxos de trabalho de agentes de código (Claude Code, Codex, Cursor etc.), sem código Rust e sem mecanismo reaproveitável que o plano do zylos não cubra |
| 33 | [garethdaine/agentops](https://github.com/garethdaine/agentops) | descartar | É um plugin de prompts para Claude Code (comandos/agentes em Markdown) mais um dashboard Next.js/Three.js de visualização 3D em TypeScript; nada em Rust ou mecanismo reutilizável ao núcleo do zylos. |
| 34 | [garethmanning/claude-education-skills](https://github.com/garethmanning/claude-education-skills) | descartar | Conteúdo principal são ~152 skills de pedagogia em Markdown (prompts) + um servidor MCP trivial em TypeScript; nada mecanicamente reaproveitável para um projeto Rust de agentes. |
| 35 | [garysonyak/cc-native](https://github.com/garysonyak/cc-native) | descartar | Plugin Python para o Claude Code (hooks de lint/auditoria de arquivos .claude) sem Rust e sem mecanismo geral reaproveitável; o plano já cobre hooks, modos de permissão, revisão de config e habilidades. |
| 36 | [gc-ai-inc/gc-ai-claude-plugin](https://github.com/gc-ai-inc/gc-ai-claude-plugin) | descartar | Repositório sem nenhum código real: só Markdown de skills, um agente em .md e JSON de configuração (0 KB de código), nada mecanicamente reaproveitável em Rust. |
| 37 | [gemini-cli-extensions/alloydb](https://github.com/gemini-cli-extensions/alloydb) | descartar | Extensão do Gemini CLI específica do Google Cloud (AlloyDB/Vertex/Infrastructure Manager) com deploy em Python/shell; nada do código é reutilizável no Rust do zylos. |
| 38 | [gemini-cli-extensions/alloydb-omni](https://github.com/gemini-cli-extensions/alloydb-omni) | descartar | Não há código algum: apenas Markdown, configs de plugin/skills e CI de metadados; nada compilável ou reaproveitável para o zylos. |
| 39 | [gemini-cli-extensions/bigquery-data-analytics](https://github.com/gemini-cli-extensions/bigquery-data-analytics) | descartar | Extensão de skills/plugins para BigQuery do Gemini CLI: quase só Markdown de skills, configs YAML e CI; o único código real é um script de substituição de variáveis de ambiente para evals — nada reaproveitável para o zylos. |
| 40 | [gemini-cli-extensions/cloud-sql-mysql](https://github.com/gemini-cli-extensions/cloud-sql-mysql) | descartar | Não há código real de agente/orquestração: o único arquivo Python é um script trivial de substituição de variáveis de ambiente para evals, e o restante é configuração de plugin/MCP, CI e documentação. |
| 41 | [gemini-cli-extensions/cloud-sql-postgresql](https://github.com/gemini-cli-extensions/cloud-sql-postgresql) | descartar | Repositório de empacotamento de skills do Cloud SQL Postgres para CLIs de IA (gemini/claude/codex), sem mecanismo de agente ou orquestração reaproveitável; quase todo o conteúdo é configuração, com apenas dois scripts pequenos. |
| 42 | [gemini-cli-extensions/cloud-sql-sqlserver](https://github.com/gemini-cli-extensions/cloud-sql-sqlserver) | descartar | É um pacote de configuração/plugin do Gemini CLI para Cloud SQL for SQL Server: 44 arquivos quase todos de metadados, CI e docs; o único código real é um script trivial de 674 bytes que substitui variáveis de ambiente em YAML, nada de agentes ou orquestração. |
| 43 | [gemini-cli-extensions/data-agent-kit-starter-pack](https://github.com/gemini-cli-extensions/data-agent-kit-starter-pack) | descartar | Kit de skills/documentação para BigQuery/GCP com um MCP de notebooks Jupyter em TypeScript; nada do código é um mecanismo reutilizável para o Rust do zylos. |
| 44 | [gemini-cli-extensions/dataproc](https://github.com/gemini-cli-extensions/dataproc) | descartar | Não há código real: nenhum arquivo de código-fonte (0 bytes de código), apenas JSONs de configuração/manifesto, docs e workflows de CI; sem mecanismo executável do Dataproc em si. |
| 45 | [gemini-cli-extensions/firestore-native](https://github.com/gemini-cli-extensions/firestore-native) | descartar | Não há nenhum código: só configs de plugin/CI e docs (0 bytes de código em 37 arquivos), é apenas um pacote de integração MCP do Firestore, irrelevante ao zylos. |
| 46 | [gemini-cli-extensions/google-cloud-storage](https://github.com/gemini-cli-extensions/google-cloud-storage) | descartar | Kit de skills Python específico do Google Cloud Storage (GCS/OKF/BigQuery), sem mecanismo genérico reaproveitável pelo zylos. |
| 47 | [gemini-cli-extensions/knowledge-catalog](https://github.com/gemini-cli-extensions/knowledge-catalog) | descartar | Repositório sem código real: é só configuração de plugin/CI (38 arquivos, 4 KB, um único shell script) que gera skills para o Google Dataplex via MCP Toolbox; nada implementado. |
| 48 | [gemini-cli-extensions/looker](https://github.com/gemini-cli-extensions/looker) | descartar | Não há código real de agente: é apenas a configuração de uma extensão do Gemini CLI que empacota skills pré-geradas do MCP Toolbox para o Looker; o único código é um script de geração/validação de skills. |
| 49 | [gemini-cli-extensions/oracledb](https://github.com/gemini-cli-extensions/oracledb) | descartar | Extensão de configuração para o Gemini CLI (OracleDB): sem código real além de um script de avaliação de 674 bytes; o resto é JSON/YAML de configuração, CI e docs. |
| 50 | [gemini-cli-extensions/spanner](https://github.com/gemini-cli-extensions/spanner) | descartar | Não há código real: só script de empacotamento de skills do MCP Toolbox, configs de CI, plugins e documentação para Spanner (Google) |

## Detalhe por repositório

### francyjglisboa/agent-skills-platform — garimpar

- Código: 424 arquivos, 43 KB; linguagens: py 48 arq., tsx 10 arq., ps1 5 arq., rs 4 arq., ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O formato de registry (metadata de skill com version, license, tags, validation e security) e o modelo de 'library' de equipe sincronizada por git com commit verificado poderiam informar o empacotamento de skills e a integridade de plugins do zylos (F37.12, 32.9, 35.4). O instalador multiplataforma por symlink é ideia útil para o modo CLI. O resto é Python/React fora do stack Rust.
- Já no plano: 37.12, 32.9, 35.4, 37.2

✓ Ponte Tauri que delega toda a lógica ao CLI Python `skill_registry.py` via sidecar, sem lógica de registro em Rust — `desktop/src-tauri/src/lib.rs` · `registry`
✓ App desktop com abas installed/registry/trash/settings, sincronização de biblioteca por git e verificação de atualizações — `desktop/src/App.tsx` · `library.sync`
✓ Cliente tipado do registro com operações install/uninstall/enable/disable/update/restore/purge e instalação por tag — `desktop/src/lib/cli.ts` · `api`
✓ Instalador que cria junctions/symlinks do mesmo diretório de skills para 11 ferramentas (Claude Code, Copilot, Cursor, Cline etc.) — `install.ps1` · `Get-AllPlatformEntries`
✓ Biblioteca de equipe sincronizada via git com commit fixado, token de acesso por host e verificação do commit pinado — `install.sh` · `install_semantic_recon`
✓ Detector heurístico sem dependências que escolhe template de artefato (line-chart, bar-chart, kpi-cards, data-table) por palavras-chave com precedência definida — `scripts/artifact_detector.py` · `detect_artifact`
✓ Cada skill tem pipeline com evals golden, contratos de dados, checagem de staleness e ledger de sucesso (repetido em 5 exemplos) — `references/examples/github-release-briefing-skill/scripts/run_evals.py` · `run_evals`

### frane/agented — garimpar

- Código: 220 arquivos, 55 KB; linguagens: go 114 arq., sh 5 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O conceito de editor persistente com token de estado, detecção de drift e diagnóstico LSP anexado às edições poderia informar os itens F37.17/F37.18 (revisão de código e LSP) e a ferramenta de arquivos (16.4), mas o código é Go e exigiria reescrita em Rust. O registro unificado de agentes externos (agents.go) é um padrão útil para o 27.8/27.14.
- Já no plano: 37.17, 37.18, 27.8, 16.4 (parciais); editor persistente stateful não está coberto

✓ Engine de verbos com token de estado por edição, conflito e auditoria, compartilhado por CLI e MCP — `internal/cmd/engine.go` · `Engine`
✓ MCP server com transporte stdio/tcp/unix e pool de engines por workspace — `internal/mcp/server.go` · `Serve`
✓ Parser de lote de edições em três formatos (JSON-lines, shortform, longform) com heredoc — `internal/applyformat/applyformat.go` · `Parse`
✓ Editor com reconstrução de histórico, undo/redo, branches, marks, anotações e transações em SQLite com migrações versionadas — `internal/store/store.go` · `Store`
✓ Reconciliação de drift: leitura detecta diferença disco/head e avisa como stale sem reconciliar automaticamente — `internal/cmd/engine.go` · `resolveFileForRead`
✓ Registro único de integrações com agentes (Claude Code, Codex, Cursor, Gemini, Antigravity) para instalar skills e config MCP — `internal/agents/agents.go` · `All`
✓ LSP daemon por workspace que anexa diagnósticos às respostas de edição — `internal/lsp/daemon.go` · `daemon`
✓ Benchmark honesto medindo latência e crescimento de banco em cenários de edição — `cmd/ae-bench/main.go` · `runAll`

### frane/vibesurfer — garimpar

- Código: 403 arquivos, 42 KB; linguagens: rs 187 arq., js 23 arq., ts 13 arq., sh 3 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O engine WebKit multiplataforma + daemon de socket + protocolo de refs/deltas dão ao zylos um navegador de agente nativo (sem Chrome/Playwright), alinhado com o Windows-first do F17 e útil para o rastreador (34.6) e navegador com cookies (32.14). O MCP do `vs-cli` e a síntese humanizada de input são reaproveitáveis diretos.
- Já no plano: parcialmente: 32.13/32.14 (terminais/navegador), 34.6 (leitura de sites) e F27 (servidor MCP) cobrem a superfície, mas nenhum item cobre browser engine próprio; mecanismo concreto novo = engine WebKit/WebView2 + protocolo de árvore/delta

✓ Daemon com sessões de navegador, audit log, blob de autenticação e cache de skills em SQLite como fonte de verdade pós-restart — `crates/vs-store/src/lib.rs` · `Store`
✓ Trait Engine com backends WebKit (macOS), WebKitGTK/WPE (Linux) e WebView2 (Windows), escolhidos em runtime — `crates/vs-engine-webkit/src/lib.rs` · `EngineRuntime`
✓ Protocolo de linha com árvore de página, deltas e envelope de resposta compartilhado entre daemon e CLI — `crates/vs-protocol/src/lib.rs` · `DeltaOp`
✓ Síntese de entrada humanizada determinística (Bezier, Fitts, digrafos) por seed u64 — `crates/vs-humanize/src/lib.rs` · `InputMode`
✓ Gravação de sessão em vídeo com H.264 (openh264/muxide) e fallback AV1/IVF, com cursor composto e ripple de clique — `crates/vs-record/src/lib.rs` · `H264Recorder`
✓ CLI com modo `vs serve` (daemon auto-spawn) e modo MCP embutido expondo ferramentas do navegador — `crates/vs-cli/src/main.rs` · `refresh_skills`
✓ Operações de rede com emulação, HAR e proxy dentro do daemon — `crates/vs-daemon/src/net/proxy.rs` · `proxy`
✓ Redaction de dados sensíveis no daemon antes de expor estado da página — `crates/vs-daemon/src/redact.rs` · `redact`

### frdel/agent-zero — garimpar

- Código: 3368 arquivos, 258 KB; linguagens: py 709 arq., js 190 arq., sh 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideas pontuais: áreas nomeadas de memória (main/fragmentos/soluções) para o F22, recuperação de estado de navegador/abas para o desktop (32.14), intervenção em execução em andamento (35.10 já cobre) e fila de mensagens quando o bot está ocupado. O framework em si (Python, Docker, monólito web) não serve à arquitetura Rust do zylos.
- Já no plano: F22 (22.1-22.5), 32.14, 35.10, 37.14, F20 (32.7), F23

✓ Núcleo do agente com contextos de conversa (USER/TASK/BACKGROUND), monólogo em loop e cadeia de subagentes chamando o agente superior com o resultado da ferramenta call_subordinate — `agent.py` · `AgentContext`
✓ Mensagens de intervenção injetadas em agentes em execução, subindo a cadeia de superiores via DATA_NAME_SUPERIOR — `agent.py` · `communicate`
✓ Sistema extensível por ganchos (extensible) chamados em pontos do ciclo de vida do agente e da UI — `agent.py` · `extension.extensible`
✓ Memória vetorial FAISS por agente com áreas (main/fragments/solutions), cache de embeddings em disco e pré-carga de knowledge — `plugins/_memory/helpers/memory.py` · `MyFaiss`
✓ Memória divida em áreas nomeadas como Enum, com verificação de hash do índice FAISS antes de recarregar — `plugins/_memory/helpers/memory.py` · `Memory.Area`
✓ Plataforma de plugins com configuração por plugin, toggles e registro de plugins em raízes múltiplas — `plugins/_kokoro_tts/helpers/runtime.py` · `plugins.get_plugin_config`
✓ Navegador Playwright com persistência de abas abertas (recuperação entre sessões), escopo compartilhado/por contexto e bridge de clipboard no DOM — `plugins/_browser/helpers/runtime.py` · `_load_browser_tabs`
✓ Agendador de tarefas com cron (TaskSchedule) usado até por plugins, como o limpador de armazenamento com notificação de espaço liberado — `plugins/_a0_cleaner/helpers/runtime.py` · `ScheduledTask`
✓ Chamada de função entre processos (RFC) em modo desenvolvimento, com módulo e função resolvidos pelo código da função e senha de autenticação — `helpers/runtime.py` · `call_development_function`
✓ Fila de mensagens no front quando o agente está ocupado, com envio em lote ao liberar — `webui/index.js` · `messageQueueStore`

### freepeak/leankg — garimpar

- Código: 1728 arquivos, 188 KB; linguagens: go 367 arq., tsx 46 arq., sh 37 arq., ts 35 arq., py 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências concretas para o F22: o guard de stamp de coleção de embeddings (drift → rebuild direcionada, cap de escrita determinado sem fallback) e a proveniência/freshness carimbada em cada resposta elevam o que o item 22.2/22.3 planeja. O pool LSP sob demanda informa o 37.18, e o núcleo de 4 ferramentas com envelope resolvido antes dos gates é um padrão limpo para o 27A/27.6. Como é Go, nada entra como código, só como desenho.
- Já no plano: F22 (22.1-22.4), 27A/27.6, 37.16, 37.18 cobrem as áreas adjacentes; o mecanismo de stamp guard + provenança de resposta não aparece no plano e seria contribuição nova (candidato a item F39).

✓ Servidor único que expõe MCP (stdio + HTTP) e REST sobre um núcleo comum, com registro fixo de 4 ferramentas e rejeição de aliases obsoletos — `cmd/leankg/main.go` · `cmdServe`
✓ Núcleo com escada de consulta L0–L3, envelope de ferramenta resolvido antes dos gates, degradação do L3 com motivo quando não há embedder — `internal/core/core.go` · `ResolveEnvelope`
✓ Pipeline de embeddings como binário próprio: run incremental por diff de content-hash, full com guard de stamp, export/import NDJSON retomável, lock single-flight por projeto — `cmd/leankg-embed/main.go` · `runEmbed`
✓ Guard de identidade de coleção (modelo, revisão, dims, distância, versão do chunker, prefixos query/document) que força rebuild em drift e resolve cap de escrita sem fallback silencioso — `internal/embed/run.go` · `writeCap`
✓ Respostas de consulta recebem proveniência (rung/reason), freshness (indexed_at, head_sync) e bloco de acesso com papel e restrição do chamador — `internal/core/core.go` · `stampProvenance`
✓ Pool de servidores LSP por (linguagem, diretório) criado sob demanda na hora da consulta, com desligamento idempotente — `internal/core/core.go` · `lspPool`
✓ Dashboard web local-first com CSP restritivo, loopback obrigatório salvo --allow-remote com bearer token em comparação constante, e API de consentimento — `internal/dashboard/server.go` · `CheckListen`
✓ Compressão de saída de comando estilo RTK rodando o argv sem shell, com tratamento de neto que segura o pipe e de cancelamento por sinal — `cmd/leankg/run.go` · `runCommand`

### freibergergarcia/phone-a-friend — garimpar

- Código: 276 arquivos, 115 KB; linguagens: ts 54 arq., tsx 13 arq., mjs 7 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os guardrails do orquestrador (detecção de ping-pong, convergência sem progresso, timeout com aviso no último turno) e o padrão de registro tipado de backends de agentes externos (com retomada de sessão e capacidade declarada) enriquecem os itens 27.8-27.12 e 37.13. O truque de prompt grande via stdin contra E2BIG vale para o delegador de agentes externos do zylos em Linux.
- Já no plano: parcialmente: 27.8-27.12 (agentes externos), 34.11 (conselho multiprovedor), 37.13 (subagentes); os guardrails de loop e o stdin para prompt grande não estão cobertos

✓ Orquestrador multiagente que gera agentes em paralelo, roteia mensagens por fila e encerra sessão por guarda de ping-pong, convergência ou tempo — `src/agentic/orchestrator.ts` · `detectPingPong`
✓ Bus de transcrição persistida em SQLite e gerenciador de sessões dos agentes, com fila de mensagens — `src/agentic/index.ts` · `TranscriptBus`
✓ Registro de backends com interface única para rodar CLI de agentes externos (claude, codex, gemini, ollama, grok etc.) com modos de sandbox — `src/backends/index.ts` · `registerBackend`
✓ Prompts grandes (a partir de 100.000 bytes) são enviados pelo stdin do processo filho para evitar erro E2BIG do Linux — `src/backends/index.ts` · `STDIN_PROMPT_MIN_BYTES`
✓ Supervisão de processo filho com timeout, grupo de processo próprio e carência entre SIGTERM e SIGKILL — `src/backends/child-supervisor.ts` · `superviseChild`
✓ Configuração TOML em duas camadas (usuário + repositório) com precedência CLI > env > repo > usuário > padrões — `src/config.ts` · `resolveConfig`
✓ Parser da resposta dos agentes que extrai mensagens direcionadas (@destino) e notas para o roteamento — `src/agentic/parser.ts` · `parseAgentResponse`
✓ TUI em Ink com painel de sessões agênticas e detecção de backends disponíveis — `src/tui/App.tsx` · `useAgenticSessions`

### frmoretto/hardstop — garimpar

- Código: 57 arquivos, 41 KB; linguagens: py 6 arq., js 2 arq., ps1 2 arq., sh 2 arq.; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License (CC BY 4.0)  (modelo: CC BY 4.0 (Creative Commons Attribution 4.0 International))
- Serve ao zylos: Os arquivos YAML de padrões (262 padrões com severidade, categoria e mapeamento MITRE ATT&CK) podem alimentar o classificador de risco de comandos do item 34.1 e o perfil de ferramentas do 14.2. A ideia de fail-closed com log de auditoria JSON Lines já é o design do F14, então só os dados valem.
- Já no plano: F14 (14.1-14.3), 32.8, 34.1, 37.3

✓ Loader carrega padrões de segurança de YAML (dangerous_commands, dangerous_reads, sensitive_reads) com cache e contagem por categoria — `hooks/pattern_loader.py` · `PatternLoader`
✓ CLI de controle liga/desliga a proteção, com estado persistido em state.json gravado atomicamente via os.replace — `commands/hs_cmd.py` · `cmd_on`
✓ Comando de bypass limitado (skip de até 10 comandos) gravando contador em arquivo skip_next — `commands/hs_cmd.py` · `cmd_skip`
✓ Log de auditoria em JSON Lines com veredito BLOCK/ALLOW por comando e estatísticas recentes — `commands/hs_cmd.py` · `cmd_log`
✓ Instalador registra hooks PreToolUse (matcher Bash e Read) apontando para pre_tool_use.py e pre_read.py no settings.json do Claude Code — `bin/install.js` · `configureHooks`
✓ Verificação pós-instalação confere existência de plugin.json, hooks e patterns/dangerous_commands.yaml — `bin/install.js` · `verifyInstallation`
✓ Desinstalador remove hooks do settings.json filtrando entradas por caminho do script, preservando outros hooks — `uninstall.ps1` · `main`

### gabrielekarra/mcp-anything — garimpar

- Código: 285 arquivos, 80 KB; linguagens: py 93 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Poderia inspirar/apoiar o F27 (servidor MCP completo) e o F28B (importar OpenAPI → ferramentas): a ideia de gerar automaticamente ferramentas de MCP a partir de código ou spec, mais o avaliador de servidores MCP (modo direto e modo agente) e o instalador idempotente em clientes. Como é Python, aproveitamento prático seria conceitual ou como ferramenta auxiliar externa, não código direto nos crates Rust.
- Já no plano: Parcialmente: F27 (27.1-27.6, servidor MCP), 28.8 (importar OpenAPI), 28.10; o avaliador de servidores MCP e a geração de tools a partir de código-fonte não têm item equivalente (candidato a F39).

✓ CLI com subcomandos generate/build/eval/validate/grade que orquestra um pipeline de geração de servidores MCP a partir de código-fonte ou specs de API — `src/mcp_anything/cli.py` · `build_parser`
✓ Motor de pipeline em fases (analyze, design, implement, document, package) com manifest persistente e retomada (--resume) — `src/mcp_anything/pipeline/engine.py` · `PipelineEngine`
✓ Avaliador de servidores MCP com modo direto (chama tools e valida padrão de saída/erro esperado) e modo agente (modelo com as tools, limite de passos, taxa de acerto) — `src/mcp_anything/evaluate.py` · `EvalReport`
✓ Camada única de chamada a provedores (anthropic, ollama, openai-compatível como vllm/llama.cpp/lmstudio) com tool calling neutro por transcript — `src/mcp_anything/llm.py` · `tool_step`
✓ Instalação idempotente de servidores gerados na config de clientes MCP (claude-code, claude-desktop, cursor, vscode) com backup do arquivo anterior — `src/mcp_anything/install.py` · `config_path`
✓ Rascunho determinístico de brief de domínio a partir de OpenAPI/GraphQL/.proto, melhorado opcionalmente por LLM com fallback seguro — `src/mcp_anything/quick.py` · `draft_brief`
✓ Testes de ponta a ponta incluem apps Rust reais como fixtures (axum, rocket, warp) usados como entrada para o pipeline — `tests/fixtures/fake_axum_app/src/main.rs` · `main`
✗ Analisadores/detectores de framework para múltiplas linguagens, incluindo web Rust (axum/rocket/warp) com fixtures de teste reais em Rust — `src/mcp_anything/analysis/detectors/rust_web_detector.py` · `rust_web_detector`

### garrytan/gbrain-evals — garimpar

- Código: 18298 arquivos, 185 KB; linguagens: ts 918 arq., py 102 arq., sh 60 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência para o conjunto de avaliação de memória do F22.6 (gerador determinístico por seed com checagens de presença/solvabilidade e recibos verificáveis) e como inspiração para itens de avaliação e orçamento (26.7, 35.2), sobretudo o padrão de guarda falha-fechada e recibo atestado. Não traria código de agente/gateway em si.
- Já no plano: 22.6, 26.7, 35.1/35.2 cobrem parcialmente (conjunto de evals, benchmarks e gasto contabilizado); o gerador de suítes seladas em si não está coberto

✓ Gera suítes de avaliação de memória determinísticas por seed, valida contra esquema, checa presença de agulhas e solvabilidade com leitor stub, e grava check-receipt.json com verificação de manifest por digest — `eval/workload-suites/cli.ts` · `runSuite`
✓ Gerador de mundo selado que imprime digest sem vazar seed nem texto dos documentos e escreve world.json e docs para o runner — `eval/generators/hard-sealed/cli.ts` · `generateSealedWorld`
✓ Guarda de gasto pago falha-fechada antes de qualquer chamada a provedor: valida braços, leitores, juízes cross-family, isolamento de janela e livro-orçamento SQLite — `eval/runner/blm/run.ts` · `enforceBlmPaidGuards`
✓ Ambiente hermético de CI sem chave com fetch global bloqueado afirmando zero chamadas de saída e modelo roteado por script para verificação ponta a ponta — `eval/runner/blm/run.ts` · `withHermeticEnv`
✓ Runner de comparação de sistemas de memória com ingestão página a página sob proxy de medição, checkpoint de custo projetado aos 345 páginas e pausa por ledger stop — `eval/runner/entity-h2h/memory.ts` · `runMemoryAttempt`
✓ Pipeline de causas de falha com taxonomia, rotulagem, acordo entre rotuladores e atribuição que marca cache desatualizado como stale — `eval/runner/failure-causes/cli.ts` · `taxonomy`
✓ Estudo pré-registrado com manifest validado (braços, juízes, análise) e detecção de perguntas afetadas comparando hashes sha256 das requisições do leitor entre braços — `eval/runner/external-ideas-wave-a/lib.ts` · `computeAffected`

### garrytan/gstack — garimpar

- Código: 5439 arquivos, 188 KB; linguagens: ts 796 arq., sh 63 arq., js 10 arq., mjs 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de gate-diff (admissão de hunks com tags e caps), CI-carry de runs verificados e vereditos com receipts são referências diretas para o rastro/evidências do F14 e a qualidade do F26/F34.2. O registry de hosts com aliases e a CLI de daemon com health check e detecção de skew valem para 27.x (agentes externos, ACP) e F20/F23. Como tudo é TypeScript/Bun, só o desenho e os contratos migram, não o código.
- Já no plano: 37.3, 37.1, 34.2, 27.8–27.12, F13.9, 26.2 cobrem partes (ganchos, PRs próprios, rastro como teste, auditoria de deps, fuzzing); o gate-diff com tags de cobertura e o CI-carry não têm equivalente direto no índice

✓ Registro de checks de pregate com veredito pior-caso, downgrades de política (nunca de secrets) e arquivo .gstack/pregate.json com clocks por estágio — `lib/pregate/index.ts` · `runPregate`
✓ Varredura de hunks de diff com admissão por classificação de caminho/tags, caps de leitura (50 hunks / 200 KB) e resumo de cobertura nunca 'none detected' — `lib/gate-diff/index.ts` · `scanCandidate`
✓ Transporte automático de execuções de CI verificadas para o gate local (CI_CARRY), aceito só com árvore limpa e receipts verificados — `lib/pregate/index.ts` · `autoCarry`
✓ Contrato de provedores opcionais de inteligência de código (gbrain, graphify, sourcebot) com seleção, consentimento e detecção de disponibilidade — `lib/code-intelligence/index.ts` · `GraphifyProvider`
✓ Lint de design determinístico em dois níveis (estático em menos de 1 s e medição em navegador real) com contrato de saída e códigos de saída 0/1/2 — `lib/design-lint/index.ts` · `lint`
✓ Resolução de runtime com veredito de instalação: recusa lançar com BUN_RESOLUTION_DRIFT ou INSTALL_UNVERIFIED quando o Bun gravado sumiu, mudou ou não satisfaz os pins do projeto — `lib/pregate/runtime.ts` · `launchRuntime`
✓ Registry de hosts de agentes (claude, codex, cursor, gemini, factory, hermes etc.) com aliases e resolução de argumento de CLI — `hosts/index.ts` · `resolveHostArg`
✓ Daemon de navegador com CLI que faz health check por HTTP, detecta skew de versão entre CLI e servidor e valida tokens de pareamento — `browse/src/cli.ts` · `isServerHealthy`

### geekan/metagpt — garimpar

- Código: 1255 arquivos, 38 KB; linguagens: py 509 arq., js 11 arq., sh 9 arq., ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias, não código: memória indexada por causa da mensagem (base para 34.20/22.5), pool de experiências com scorer (F22), otimização de prompt por rodadas com juiz (32.3/37.9) e padrão plan-then-execute com plano autocontido (34.22). A implementação Python/llama-index em si não serve.
- Já no plano: parcial: F22 (memória/RAG), 34.20, 34.22, 32.3 cobrem as ideias centrais; não cobre o pool de experiências com scorer nem a otimização iterativa de prompt por rodadas

✓ Memória em memória com índice por causa (action) e busca por papel/conteúdo/keyword, sem persistência — `metagpt/memory/memory.py` · `Memory`
✓ Fábrica de índices RAG que escolhe entre FAISS, Chroma, BM25 e Elasticsearch por configuração — `metagpt/rag/factories/index.py` · `RAGIndexFactory`
✓ Pipeline de otimização automática de prompts (SPO) com rodadas, avaliador e executor como modelos distintos — `metagpt/ext/spo/app.py` · `PromptOptimizer`
✓ Ambiente Minecraft via servidor Express que expõe /start e /step executando código gerado com eval — `metagpt/environment/minecraft/mineflayer/index.js` · `evaluateCode`
✓ Diversas actions estruturadas de análise de requisitos, incluindo detecção de interação e compressão de interfaces externas em TRD — `metagpt/actions/requirement_analysis/trd/detect_interaction.py` · `DetectInteraction`
✓ Ação de depuração que recebe erro e produz correção, parte do laço executar/falhar/corrigir — `metagpt/actions/debug_error.py` · `DebugError`
✓ Pool de experiências com decorator, scorer e carregamento de experiências de log — `examples/exp_pool/manager.py` · `manager`
✓ Ação que escreve plano de tarefas antes de executar, padrão plan-then-execute — `metagpt/actions/di/write_plan.py` · `WritePlan`

### generalaction/emdash — garimpar

- Código: 5652 arquivos, 10 KB; linguagens: ts 2919 arq., tsx 723 arq., mjs 9 arq., js 8 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como referência de padrões: isolamento de sessão de agente por git worktree, fluxo de pedidos de permissão ACP na UI (27.22/27.25), e o design da biblioteca de chat (transcript tipado, virtualização) como inspiração para o cockpit Leptos (F23.9). O tipo Secret/Result do pacote shared também é um bom modelo para o mascaramento de chaves do F35.7. Nada de código reaproveitável diretamente, pois é tudo TypeScript/Electron.
- Já no plano: 27C (27.15–27.28 ACP), 37.13/37.15 (worktree e subagentes), 32.10 (painel de agentes com worktree), F19 (desktop), 23.9 (rastro visual), 35.7 (mascaramento); o padrão de chat tipado com diffs e tool calls já é o que o cockpit do F23 visa

✓ Biblioteca de chat desacoplada em três primitivas (contexto global, estado por conversa, view por montagem) com tipos de transcript incluindo chamadas de ferramenta, diffs e pedidos de permissão ACP — `packages/chat-ui/src/index.tsx` · `createChatView`
✓ Estado de chat com modos de rolagem (tail/pin), histórico semeável e snapshot por sessão — `packages/chat-ui/src/index.tsx` · `createChatState`
✓ Kit utilitário compartilhado com tipo Result serializável e tipo Secret com revelação controlada e REDACTED — `packages/shared/src/index.ts` · `toPendingLease`
✓ Sistema de plugins de integração com registro e capacidades tipadas (auth OAuth/device, credenciais) — `packages/plugins/src/integrations/index.ts` · `defineIntegrationPlugin`
✓ Plugins de pull requests com registro e capacidades tipadas próprias — `packages/plugins/src/pull-requests/index.ts` · `definePullRequestsPlugin`
✓ Camada de UI em SolidJS com tema, realce de código e providers de menção/comando, seguindo o padrão EditorState/EditorView do CodeMirror — `packages/chat-ui/src/index.tsx` · `createChatContext`
✗ 46 migrações Drizzle versionadas com snapshots, incluindo colunas de registry de conversa/workspace e retirement de tabelas legadas — `apps/emdash-desktop/drizzle/0039_workspace_registry_mirror_columns.sql` · `registry_workspace_backfill`

### firetiger-oss/claude-plugin — descartar

- Código: 32 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos .md, .json e .svg, sem nenhum arquivo de código-fonte (linguagens: nenhuma) — `README.md` · `README.md`
✗ Definição de plugin Claude com manifesto e configuração MCP, não implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP por referência, sem servidor implementado — `.mcp.json` · `.mcp.json`
✗ Skill de instrumentação documentada apenas com referências por linguagem (docs, não código) — `skills/firetiger-instrument/references/rust.md` · `rust.md`
✗ Skill de consulta documentada com exemplos e esquema, sem cliente ou parser — `skills/firetiger-query/references/query-examples.md` · `query-examples.md`
✗ Skill de setup apontando para serviços externos (Datadog, AWS, GCP), sem lógica executável — `skills/firetiger-setup/references/datadog.md` · `datadog.md`
✗ Arquivo-fonte de skills externas, indicando que o conteúdo vem de outro lugar — `skills/.firetiger-skills-source` · `.firetiger-skills-source`

### flow-open-project/flow — descartar

- Código: 103 arquivos, 31 KB; linguagens: py 34 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI que poda LLMs com esparsidade n:m usando transformers e avalia perplexidade no wikitext — `sw/main.py` · `prune_flow`
✓ Implementação de poda aplicada ao modelo a partir de arquivo de solução — `sw/lib/prune_all.py` · `prune_fixed`
✓ Solver ILP para escolher padrões de esparsidade — `sw/solver/ilp_solver.py` · `ilp_solver`
✓ Fine-tuning LoRA/Alpaca com PEFT e Trainer sobre modelo podado — `fine_tuning/SPP/finetune.py` · `SavePeftModelCallback`
✓ Variante do fine-tuning com DeepSpeed e gradient checkpointing — `fine_tuning/SPP/finetune_deepspeed.py` · `set_peft_model_state_dict`
✓ Célula de computação em memória descrita em Verilog (hardware, não software de agentes) — `hw/cim_cell.v` · `cim_cell`
✓ Vendida cópia inteira do código-fonte da biblioteca peft 0.2.0 dentro do repositório — `fine_tuning/SPP/peft/src/peft/peft_model.py` · `PeftModel`
✗ Benchmark zero-shot sobre tarefas como boolq e hellaswag — `sw/zero_shot_benchmark/run_benchmarking.py` · `run_benchmarking`

### flowiseai/flowise — descartar

- Código: 2450 arquivos, 25 KB; linguagens: ts 1225 arq., jsx 286 arq., js 100 arq., tsx 69 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript/React com stack (Express, TypeORM, BullMQ, ReactFlow) incompatível com o núcleo Rust do zylos. No máximo serviria de referência de UX para o cockpit (F23) e para validação de fluxos (zylos-fluxos), mas o plano já cobre isso.
- Já no plano: F23 (cockpit/rastro visual 23.9), F21/F24 (fluxos e SOAR), F27 (MCP) já cobrem o que o Flowise faz de relevante; detalhe de validação de injeção em MCP compara a 26.2/32.9.

✓ Componente React de canvas de fluxo de agentes com ReactFlow, validação de conexões e catálogo de nós exportado como biblioteca @flowiseai/agentflow — `packages/agentflow/src/index.ts` · `Agentflow`
✓ Editor visual exporta utilidades de visibilidade de campos e validação de fluxo, típico de construtor drag-and-drop, não de runtime de agentes — `packages/agentflow/src/index.ts` · `validateFlow`
✓ Nó MCP do catálogo de componentes valida injeção de comando e variáveis de ambiente para servidores MCP locais — `packages/components/nodes/index.ts` · `validateCommandInjection`
✓ Servidor Express com TypeORM, Redis/BullMQ em modo fila, rate limiter e SSE streamer — infraestrutura web Node, não Rust — `packages/server/src/index.ts` · `QueueManager`
✓ Pacote de observabilidade de execuções em React com árvore de execução e polling, equivalente ao rastro do zylos — `packages/observe/src/index.ts` · `ExecutionsViewer`
✓ Autenticação por chave de API com workspace e verificação de licença embutida na rota /api/v1 — `packages/server/src/index.ts` · `validateAPIKey`
✓ App de UI em React/Redux/MUI apenas montando providers e rotas — shell de interface — `packages/ui/src/index.jsx` · `ReactFlowContext`

### flowsery/claude-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código-fonte; linguagens de código indicam 'nenhuma' e nenhum arquivo central com trechos foi encontrado — `(árvore do repositório)` · `(nenhum símbolo de código presente)`
✗ Contém apenas manifestos de plugin do Claude (marketplace e plugin) e um .mcp.json, todos arquivos de configuração/declaração, não código executável — `.claude-plugin/marketplace.json` · `(arquivo sem trecho de código exibido)`
✗ O conteúdo principal é uma skill em Markdown com referências, ou seja, documentação/instruções em prosa, não lógica programável — `skills/flowsery/SKILL.md` · `(arquivo sem trecho de código exibido)`
✗ Referências complementares em Markdown (reports.md, writes.md) reforçam que o repositório é composto só de docs — `skills/flowsery/references/reports.md` · `(arquivo sem trecho de código exibido)`
✗ Não há funções, structs ou classes em nenhum arquivo; impossível identificar mecanismo reaproveitável — `.mcp.json` · `(arquivo sem trecho de código exibido)`
✗ Licença MIT declarada via arquivo LICENSE, único artefato além de docs e ícones — `LICENSE` · `(arquivo sem trecho de código exibido)`

### fluidityiq/patent-intelligence-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só arquivos .md, .json e LICENSE; nenhuma linguagem com bytes de código detectada — `README.md` · `README`
✓ Comando de prompt em Markdown (instrução para LLM), não código executável — `commands/assess-patentability.md` · `assess-patentability`
✗ Manifesto de plugin do Claude (não é crate Rust nem ferramenta de agente reutilizável) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP apontando para conectores externos, sem implementação — `.mcp.json` · `.mcp.json`
✗ Documento de conectores apenas descritivo — `CONNECTORS.md` · `CONNECTORS`
✗ Skill em Markdown de avaliação de patenteabilidade, domínio fora do escopo do zylos — `skills/patentability/SKILL.md` · `SKILL.md`

### forcedotcom/sf-skills — descartar

- Código: 11099 arquivos, 239 KB; linguagens: sh 272 arq., py 270 arq., mjs 167 arq., tsx 151 arq., js 111 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline Python de 13 fases que consulta metadados de agentes Salesforce via sf CLI e Tooling API, com DAG de queries SOQL paralelas e escrita atômica de artefatos — `plugins/builder/agentforce-adlc/skills/agentforce-architecture-analyze/scripts/main.py` · `_build_creds_plumbing`
✓ Cliente REST dedicado à API REST do Salesforce com refresh de credencial em 401 e redação de erros — `plugins/builder/agentforce-adlc/skills/agentforce-architecture-analyze/scripts/rest_client.py` · `RestClientError`
✓ Wrapper que invoca o binário sf CLI em subprocesso, com preflight de capacidade do comando show-access-token — `plugins/builder/agentforce-adlc/skills/agentforce-architecture-analyze/scripts/sf_cli.py` · `run_sf`
✓ Hook de override de diretórios de dados/cache por skill, com rebind de constantes em três namespaces Python — `plugins/builder/agentforce-adlc/skills/agentforce-architecture-analyze/scripts/_shared/runtime.py` · `set_data_root_override`
✓ Guarda de sistema de arquivos compartilhada entre skills para restringir caminhos manipulados pelos scripts — `plugins/builder/agentforce-adlc/skills/agentforce-architecture-analyze/scripts/_shared/fs_guard.py` · `fs_guard`
✓ Hooks de sessão do plugin (validação de agente, guardrails, inicialização de sessão) em Python para o runtime Claude/Codex — `plugins/builder/agentforce-adlc/shared/hooks/scripts/guardrails.py` · `guardrails`
✓ Biblioteca bash compartilhada de coordenação do Contact Center que chama `sf api request rest` e faz URL/XML-escape, sem lógica de orquestração própria — `skills/service-agentforce-contact-center-coordinate/scripts/lib.sh` · `ensure_sfdx_project`

### forrestchang/andrej-karpathy-skills — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Bytes de código por linguagem: nenhuma; tamanho reportado 0 KB — `CLAUDE.md` · `CLAUDE.md`
✗ Árvore com 9 arquivos, todos .md/.json/.mdc, sem nenhum arquivo de código em nenhuma linguagem — `README.md` · `README.md`
✗ Skill definida apenas como documento de instruções de prompt para Claude/Cursor — `skills/karpathy-guidelines/SKILL.md` · `SKILL.md`
✗ Arquivos de manifesto de plugin do marketplace do Claude, não código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Regras para Cursor em formato .mdc, sem lógica — `.cursor/rules/karpathy-guidelines.mdc` · `karpathy-guidelines.mdc`

### fortuneflick/warmysender-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 9 arquivos e nenhuma linguagem de código (0 bytes), só documentação e manifestos — `README.md` · `README.md`
✗ Manifesto de plugin do Claude Code, não código do zylos — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto equivalente para Cursor, reforçando que é plugin de editor de terceiros — `.cursor-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP declarativa sem implementação de servidor — `.mcp.json` · `.mcp.json`
✗ Skill de campanha de e-mail frio como texto instrucional, sem função ou struct — `skills/launch-cold-email-campaign/SKILL.md` · `SKILL.md`
✗ Skill de proteção de entregabilidade de e-mail, só em Markdown — `skills/protect-email-deliverability/SKILL.md` · `SKILL.md`
✗ Skill de outreach multicanal, sem lógica executável — `skills/run-multichannel-outreach/SKILL.md` · `SKILL.md`
✗ Licença MIT, mas licença não substitui a ausência de código — `LICENSE` · `LICENSE`

### fortytwo-network/fortytwo-mcp-skills — descartar

- Código: 13 arquivos, 11 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente MCP JSON-RPC completo (initialize, tools/list, tools/call) via urllib apontando para gateway externo — `skills/fortytwo-mcp/scripts/fortytwo_query.py` · `jsonrpc`
✓ Pagamento por consulta: recebe HTTP 402, decodifica desafio do cabeçalho payment-required e assina EIP-712 de USDC (ReceiveWithAuthorization) — `skills/fortytwo-mcp/scripts/fortytwo_query.py` · `sign_payment`
✓ Reuso de sessão persistida em arquivo /tmp com cabeçalhos x-session-id e x-idempotency-key — `skills/fortytwo-mcp/scripts/fortytwo_query.py` · `load_session`
✓ Pré-checagem de carteira: valida evm_private_key, dependências e saldo de USDC nas redes Base e Monad — `skills/fortytwo-mcp/scripts/preflight.py` · `balanceOf`
✓ Metadados ERC-20 (nome/versão) lidos on-chain para montar o domínio EIP-712 — `skills/fortytwo-mcp/scripts/fortytwo_query.py` · `load_token_meta`
✓ Retry com backoff simples em erros transitórios 400/502 antes de falhar — `skills/fortytwo-mcp/scripts/fortytwo_query.py` · `main`
✓ O resto do repositório é documentação de skill para Claude (SKILL.md, references/), sem código Rust ou mecânica de orquestração — `skills/fortytwo-mcp/SKILL.md` · `LEGACY.md`

### foundationagents/openmanus — descartar

- Código: 145 arquivos, 39 KB; linguagens: py 82 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27A/27.2 (MCP stdio), 27.17-27.19 (A2A), 17.2/32.5 (sandbox Docker e nativo), 27B/F30 (agentes de código)

✓ Servidor MCP que registra ferramentas Bash, editor e terminate via FastMCP, com transporte apenas stdio — `app/mcp/server.py` · `MCPServer`
✓ Agente principal com ferramentas e limpeza de recursos, ponto de entrada via CLI — `main.py` · `Manus`
✓ Aplicação A2A que monta AgentCard com habilidades e usa task store em memória, sem streaming — `protocol/a2a/app/main.py` · `A2AStarletteApplication`
✓ Cliente LLM para Amazon Bedrock que converte mensagens e tool calls entre formato OpenAI e Bedrock — `app/bedrock.py` · `BedrockClient`
✓ Sandbox de execução em Docker com limites de memória/CPU, rede desabilitada por padrão — `app/config.py` · `SandboxSettings`
✓ Subclasses de agente para ReAct, tool call, navegador, SWE e sandbox — `app/agent/react.py` · `ReActAgent`
✓ Coleção de ferramentas genéricas incluindo busca web, python_execute e ask_human — `app/tool/tool_collection.py` · `ToolCollection`

### fractalairesearchlabs/pievolve — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só LICENSE, README.md e duas imagens PNG; nenhuma linguagem de programação aparece nos bytes de código — `README.md` · `pievolve`
✓ Não há arquivo de código-fonte nem trechos centrais no resumo ('nenhum arquivo de código encontrado') — `LICENSE` · `MIT`
✓ Total de 4 arquivos e 0 KB de tamanho de código no repositório — `README.md` · `pievolve`
✗ A pasta de assets contém apenas imagens de arquitetura e desempenho, sem artefatos executáveis — `assets/pievolve_arch_v3_background.png` · `assets`

### fractera/agent-engineering-infrastructure — descartar

- Código: 3841 arquivos, 100 KB; linguagens: ts 1030 arq., tsx 750 arq., mjs 351 arq., cjs 307 arq., sh 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa direta: o desenho do diário de memória (linhas JSONL mensais, brief/recall, esquecimento por dia com vetores) e a dedupe de skills por hash do conteúdo são padrões que confirmam F22/34.20 e 32.9/37.12, mas o código em si é Node acoplado ao Next e ao esquema Fractera, sem parte reaproveitável em Rust sem reescrever.
- Já no plano: F22 (memória/RAG local), 34.20 (memória em três camadas), 32.9/35.4 (integridade e assinatura de skills/plugins), 37.12 (skills completas), 32.13 (terminais/PTY para agentes), 34.9 (catálogo de skills)

✓ Sistema de memória em CLI com comandos adopt/backfill/brief/recall/forget, diário JSONL mensal, apagamento reescrito via arquivo temporário e vetores locais com ledger por modelo — `scripts/memory.mjs` · `recordSession`
✓ Recall semântico por embeddings contados localmente pelo nó, sem envio para fora, com ledger de ids já vetorizados — `scripts/memory.mjs` · `recallBest`
✓ Catálogo de skills do skills.sh com dedupe por sha256 do SKILL.md, blob sha do git e validação de cartão campo a campo — `scripts/catalog/lib.mjs` · `dedupeBySha`
✓ Pipeline de marcação de skills em estágios (census, fetch, audit, mark com Haiku, report) com saída marcada para o agente ler — `scripts/catalog/run.mjs` · `markAll`
✓ Servidor Node próprio que escolhe porta, grava runtime.json (port/pid/commit) e monta kits de agente por socket PTY descoberto por varredura de pastas — `server.js` · `mountAgentKits`
✓ Schema SQLite de domínio (development_steps com numeração global, tgdesk_messages com idempotência por external_id e campos happened_unix vs at_unix) — `lib/db/index.ts` · `tgdesk_messages`
✓ Verbo de terminal com SSH efêmero, senha lida em raw mode e diagnóstico por motivos nomeados (host-key-changed, key-refused etc.) — `scripts/server.mjs` · `openWindow`
✗ Grande volume de conteúdo são SKILL.md e referências de UI (ai-elements), ou seja prompt/documentação, não mecanismo de runtime — `.claude/skills/ai-elements/SKILL.md` · `SKILL.md`

### freshtechbro/claudedesignskills — descartar

- Código: 1027 arquivos, 97 KB; linguagens: py 184 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada mecanicamente; no máximo referência de formato de skills (SKILL.md + scripts), mas o item 37.12 do plano já trata de skills completas com carregamento progressivo.
- Já no plano: 37.12 (skills completas), F33 trilha de skills

✓ Gera plugin.json para cada skill copiando conteúdo e criando comandos e agentes em Markdown — `scripts/marketplace/generate_plugin.py` · `PluginGenerator`
✓ Monta plugins-bundle agregando várias skills numa estrutura de manifest — `scripts/marketplace/generate_bundle.py` · `BundleGenerator`
✓ Gera o marketplace.json listando plugins individuais e bundles — `scripts/marketplace/generate_marketplace.py` · `MarketplaceGenerator`
✓ Valida estrutura dos plugins (plugin.json, skills/, commands/, agents/) e do marketplace.json — `scripts/marketplace/validate_marketplace.py` · `MarketplaceValidator`
✓ Corrige campos de manifest (author string para objeto, caminhos de commands/agents) — `scripts/marketplace/fix_plugin_manifests.py` · `fix_plugin_manifest`
✓ Gera boilerplate de componentes A-Frame (básico, interativo, física, controle VR) como strings — `.claude/skills/aframe-webxr/scripts/component_builder.py` · `generate_basic_component`
✓ Skill meta para criar/validar/empacotar skills — `.claude/skills/skill-creator/scripts/quick_validate.py` · `quick_validate`

### fribidi/fribidi — descartar

- Código: 139 arquivos, 28 KB; linguagens: h 35 arq., c 33 arq., sh 3 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o algoritmo bidirecional Unicode com resolução de níveis de embedding por runs — `lib/fribidi-bidi.c` · `FriBidiRun`
✓ Pool de arena para nós de run evitando malloc individual por nó — `lib/run.h` · `fribidi_run_pool_new`
✓ Forma caracteres árabes em presentation forms e ligaduras — `lib/fribidi-arabic.c` · `fribidi_shape_arabic`
✓ Tabelas geradas de tipos bidi a partir dos dados Unicode — `lib/fribidi-bidi-types.c` · `fribidi_get_bidi_type`
✓ Conjunto de testes de conformidade Unicode e fuzzing com crash fixtures — `test/unicode-conformance/BidiTest.c` · `BidiTest`
✓ Binários de CLI para benchmark e manipulação de tipos bidi — `bin/fribidi-benchmark.c` · `fribidi-benchmark`
✓ Tabelas de espelhamento e brackets geradas de dados Unicode — `gen.tab/gen-brackets-tab.c` · `gen-brackets-tab`

### fullstorydev/subtext — descartar

- Código: 35 arquivos, 7 KB; linguagens: mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Apenas o padrão de vendorizar skills de terceiros com marcador de proveniência versionada poderia inspirar o F37.12/35.4 (skills com origem verificável), mas é um shell script de 60 linhas, sem mecanismo reaproveitável de verdade. Nada de runtime de agentes.
- Já no plano: não (o padrão de vendoring/proveniência de skills tangencia 35.4 e 37.12, mas não há código que agregue)

✓ Script que sincroniza o campo version do package.json para os manifestos de plugin (.claude-plugin, .codex-plugin, .cursor-plugin, gemini-extension.json) e para os listings de marketplace — `scripts/sync-manifest-versions.mjs` · `PER_HARNESS_MANIFESTS`
✓ O mesmo script também sincroniza a versão dentro de marketplace.json (plugins[0].version) e do package-lock.json — `scripts/sync-manifest-versions.mjs` · `MARKETPLACE_MANIFESTS`
✓ Script que copia (vendoriza) skills sightmap-* de um pacote npm pinado para o diretório skills/, apagando antes os diretórios com o prefixo — `scripts/sync-sightmap-skills.mjs` · `SOURCE_PKG`
✓ A cópia das skills é feita recursivamente com cpSync e registrada em um marcador .sightmap-vendored.json com fonte, versão e lista de skills — `scripts/sync-sightmap-skills.mjs` · `cpSync`
✗ Todo o 'produto' do repositório são arquivos SKILL.md (skills/subtext-*, skills/sightmap-*) — instruções em Markdown, não código executável de agente — `skills/subtext-search/SKILL.md` · `SKILL.md`
✗ Pasta de arquivos 7 KB, 35 arquivos, sem nenhum arquivo Rust, TypeScript de runtime ou lógica de orquestração; só mjs de build e JSON/Markdown — `package.json` · `package-lock.json`

### fusion-software-ltd/decision-council — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; a árvore lista apenas arquivos .md e dois JSON de configuração, e o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `decision-council`
✓ Os 'agentes' são só arquivos de prompt Markdown com papéis de conselho (chairman, devil-advocate, optimist etc.), sem implementação em Rust ou outra linguagem — `agents/devil-advocate.md` · `devil-advocate`
✓ As 'skills' são apenas documentos de instrução em Markdown, sem lógica de software — `skills/convene/SKILL.md` · `convene`
✓ O hooks/hooks.json é só configuração declarativa de ganchos, sem mecanismo implementado no próprio repositório — `hooks/hooks.json` · `hooks`
✓ Tamanho total reportado de 0 KB e nenhuma linguagem com bytes de código confirmam que não há implementação concreta a analisar — `README.md` · `council`
✗ Não há arquivo de licença no repositório, conforme o resumo ('sem arquivo de licença') — `.claude-plugin/plugin.json` · `plugin`

### gabriel-f-santos/refactoring-driven-development — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório tem 20 arquivos, todos Markdown/JSON de plugin, sem nenhum byte de código — `README.md` · `refactoring-driven-development`
✓ Pacote empacotado como plugin do Claude Code com manifesto de marketplace — `.claude-plugin/marketplace.json` · `plugin`
✓ Skills são instruções em Markdown, não código — `plugins/refactoring-driven-development/skills/rdd-specify-01/SKILL.md` · `rdd-specify-01`
✓ Skill de refatoração como texto de prompt — `plugins/refactoring-driven-development/skills/rdd-refactor-04/SKILL.md` · `rdd-refactor-04`
✓ Skill de melhoria/progresso, ainda só documentação — `plugins/refactoring-driven-development/skills/rdd-status/SKILL.md` · `rdd-status`
✓ Configuração de template YAML, não lógica — `plugins/refactoring-driven-development/templates/.rdd.yml` · `rdd`
✗ Skill de mapeamento de código como texto de prompt — `plugins/refactoring-driven-development/skills/rdd-map-codebase-02/SKILL.md` · `rdd-map-codebase-02`
✗ Templates de documentos de trabalho (SPEC, MAP, TARGET) em Markdown — `plugins/refactoring-driven-development/templates/SPEC.md` · `SPEC`

### gabrielbarberini/laconic — descartar

- Código: 25 arquivos, 18 KB; linguagens: py 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada estrutural: é uma skill de prompt com ~25 arquivos, sem Rust, sem gateway, sem orquestração. No máximo, a metodologia do benchmark de economia de tokens (medianas por categoria de prompt) é uma referência curiosa para o item 25.2, e o texto das regras lacônicas poderia virar uma skill opcional (37.12).
- Já no plano: 25.2 (eficiência de tokens) e 37.12 (skills); nada além disso

✓ Benchmark que compara contagem de tokens de saída entre system prompt normal e o texto da skill via API compatível com Anthropic, com tentativas, mediana e tabela no README — `benchmarks/run.py` · `compute_stats`
✓ Carrega prompts de benchmarks/prompts.json e compara contra números salvos do projeto Caveman, calculando delta em pontos percentuais — `benchmarks/run.py` · `CAVEMAN_SAVINGS`
✓ Extensão para o agente 'pi' que injeta as regras da skill no system prompt via evento before_agent_start e alterna com comando /laconic ou gatilhos em linguagem natural — `extensions/laconic.ts` · `loadSkillContract`
✓ Estado do modo persistido por projeto em arquivo JSON dentro de .pi/ — `extensions/laconic.ts` · `writeProjectState`
✓ Extração de seções do SKILL.md por cabeçalhos Markdown com fallback embutido — `extensions/laconic.ts` · `extractSections`
✗ Distribuição da skill como plugin do Claude Code (marketplace) replicada em várias pastas de skills — conteúdo, não código — `plugins/laconic/skills/laconic/SKILL.md` · `SKILL.md`

### gamefixxer/spec-driven-development — descartar

- Código: 126 arquivos, 15 KB; linguagens: sh 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: o conteúdo é um fluxo de trabalho em Markdown para outros agentes, e a mecânica (build de skills de fonte única, drift check, validação de manifest, assinatura de artefatos) já é coberta com mais rigor pelo plano (37.12, 32.9, 35.4, 13.5)
- Já no plano: 37.12 (skills completas), 32.9 e 35.4 (integridade/assinatura de skills e plugins), 13.5 (detector de simulados/drift), F33/F38 (skills)

✓ Build multi-agente gera SKILL.md por agente (claude, codex, augment, junie, roo) concatenando frontmatter + prelude + kernel com substituição de placeholders e empacota bundle de plugin de marketplace — `scripts/build.sh` · `build_one`
✓ Funções de caminho mapeiam cada agente para diretórios de saída distintos (skills/, dist/<agente>/skills, plugins/<agente>/...) — `scripts/build.sh` · `out_path_for`
✓ Empacotamento copia a árvore de skill, ícone e manifest para o bundle do plugin e reescreve o campo skills do manifest para caminho relativo do bundle — `scripts/build.sh` · `package_marketplace_plugin`
✓ Substituidor troca marcadores '<!-- ADAPTER: <key> -->' pelo conteúdo de snippets por agente; snippet ausente vira string vazia (permite omitir passo) — `scripts/substitute.py` · `replace`
✓ Validador checa frontmatter, cobertura de snippets, placeholders restantes, referências faltantes, bundles de plugin e consistência de versão semver entre manifests — `scripts/validate.py` · `validate_versions_and_repository`
✓ Instalador shell copia skills geradas para ~/.codex, ~/.roo, ~/.junie (escopo user) ou no projeto, com case por agente — `scripts/install.sh` · `usage`
✗ Portão de drift no CI reconstrói tudo e falha se skills/, dist/ ou plugins/ versionados divergem do build fresco (artefatos gerados são a distribuição) — `scripts/check_drift.sh` · `check_drift (sem funções; lógica em git diff --quiet -- skills dist plugins)`

### garagon/nanostack — descartar

- Código: 252 arquivos, 66 KB; linguagens: sh 110 arq., py 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias como orçamento de tokens por execução e guardas declarativas por host já aparecem no plano (35.2, 32.8, 37.4). Nada aqui é código Rust ou mecanismo novo: é tooling bash acoplado a hosts de CLI externos.
- Já no plano: 35.2, 32.8, 37.4, 34.8, 14.x (livro de evidências), F37

✓ Worker de telemetria opt-in em TypeScript com validação estrita de esquema, rate limit por hash de IP e inserção em D1 via statements preparados — `telemetry-worker/src/index.ts` · `validateEvent`
✓ Framework local de fluxo de trabalho para agentes de código com fases /think → /nano → /review → /security → /qa → /ship e artefatos JSON com SHA-256 em .nanostack/ — `bin/about.sh` · `ADAPTER_LIST`
✓ Controle de orçamento de tokens por sessão com travas de arquivo, cálculo de custo em awk e ações continue/warn/stop a 80%/95% do teto — `bin/budget.sh` · `cmd_check`
✓ Registro de falhas em JSONL append-only para aprendizado entre sprints, com log de auditoria — `bin/capture-failure.sh` · `audit_log`
✓ Validador de adaptadores por host com enum de capacidades (unsupported/enforced etc.), política de frescor de 30/60 dias e checagem de matriz no README — `bin/check-adapters.sh` · `check_adapter`
✓ Validador de skill customizada que exige SKILL.md com frontmatter, registro em config.json e smoke test de artefato — `bin/check-custom-skill.sh` · `nano_phase_exists`
✗ Guardas de segurança para agentes: bloqueio de comandos perigosos, checagem de escrita e portão de fase via rules.json — `guard/bin/check-dangerous.sh` · `check-dangerous.sh`

### garethdaine/agentops — descartar

- Código: 419 arquivos, 7 KB; linguagens: tsx 71 arq., ts 67 arq., sh 46 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é visualização 3D de sessões do Claude Code em TypeScript/Next.js e pacote de prompts Markdown; não há motor de agentes, gateway nem memória reaproveitável em Rust.
- Já no plano: não

✓ Define tipos de estado de agente e sessão para uma cena 3D de escritório (atividades idle/walking/typing, papéis como code-critic e security-reviewer) — `dashboard/src/types/agent.ts` · `AgentState`
✓ Slice de cena exporta componentes estáticos de ambiente (piso, paredes, iluminação) para a visualização — `dashboard/src/slices/scene/index.ts` · `OfficeFloor`
✓ Mapa que liga IDs de zonas a painéis de interface (warRoom, securityDesk, vault etc.) — `dashboard/src/slices/panels/zone-panels/index.ts` · `ZONE_PANEL_MAP`
✓ Catálogo de componentes de móveis decorativos 3D (ServerRack, TrafficLight, PingPongTable) para a cena — `dashboard/src/slices/zones/furniture/index.ts` · `ServerRack`
✓ Script de desenvolvimento que sobe um relay WebSocket na porta 3099 e o dev server Next.js, com encerramento gracioso SIGTERM/SIGKILL — `dashboard/restart.sh` · `RELAY_PID`
✓ Os 'agentes' e 'comandos' são arquivos Markdown de prompt para Claude Code (sem código executável próprio) — `agents/delegation-router.md` · `delegation-router`
✓ Configuração ESLint padrão do Next.js, confirmando que o dashboard é um app web comum — `dashboard/eslint.config.mjs` · `eslintConfig`
✗ Hooks em shell para guardrails e automações do Claude Code, não um laço de governança de biblioteca — `hooks/ai-guardrails.sh` · `ai-guardrails.sh`

### garethmanning/claude-education-skills — descartar

- Código: 1133 arquivos, 119 KB; linguagens: ts 21 arq., py 11 arq., sh 1 arq.; licença detectada: LICENSE: Creative Commons Attribution-ShareAlike 4.0 International  (modelo: Creative Commons Attribution-ShareAlike 4.0 International (LICENSE), com LICENSE própria no mcp-server)
- Serve ao zylos: nada
- Já no plano: F27A (27.1-27.6, servidor MCP completo) já cobre e supera o servidor MCP daqui; o padrão de skills/pacotes e avaliação está coberto por 34.8, 34.9, 37.12 e F22/F30

✓ Servidor MCP em TypeScript que carrega skills de um skills.json e as registra como ferramentas e prompts no SDK oficial do MCP, sem lógica de execução própria — `mcp-server/src/server.ts` · `createServer`
✓ Transporte stdio simples que apenas conecta o servidor MCP criado, sem sandbox, governança ou isolamento — `mcp-server/src/cli.ts` · `StdioServerTransport`
✓ Habilidade 'tool' devolve somente um prompt emoldurado (string com instruções da skill) para o modelo executar — `mcp-server/src/server.ts` · `assemblePrompt`
✓ Avaliador determinístico 0-token que analisa traces do Claude Code (chamadas Skill/Read, tokens) para medir roteamento de skills — `evals/grade_deterministic.py` · `parse_trace_jsonl`
✓ Runner de avaliação que compara baseline vs modular vs suite em diretórios temporários isolados — `evals/run_pilot.py` · `stage_modular_3pack_stack`
✓ Comparação às cegas A/B usando 'claude -p --model haiku' como juiz com saída JSON — `evals/blind_compare.py` · `judge_pair`
✓ Construtor de plugins multiplataforma (Claude/Codex/Antigravity) que empacota SKILL.md em zips determinísticos — `scripts/build-plugins.py` · `read_markdown_frontmatter_bytes`

### garysonyak/cc-native — descartar

- Código: 41 arquivos, 25 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo novo: as ideias (lint de config do agente, segredos em allow-rules, auditoria forçada por stop hook) já correspondem aos itens de hooks, modos de permissão, revisão de código e integridade do próprio plano do zylos, que será implementado em Rust nativo.
- Já no plano: 37.3 (ganchos do laço), 37.4 (modos de permissão), 37.17 (revisão de código sob pedido), 37.12 (skills), 37.2 (instruções em arquivo), 35.4/32.9 (integridade) — não

✓ Hook PreToolUse em Python que injeta contexto adicional lembrando o agente de consultar uma skill antes de editar arquivos de configuração do Claude Code — `hooks/cc-native-reminder.py` · `main`
✓ Linter determinístico PostToolUse que valida JSON, frontmatter exigido (name/description), eventos de hook e caminhos de usuário hardcoded — `hooks/cc-native-verify.py` · `_validate_frontmatter`
✓ Detecção de segredos literais (env-prefix e basic-auth) em regras permissions.allow com mascaramento do valor — `hooks/cc-native-verify.py` · `_scan_allow_for_secrets`
✓ Stop hook que varre o transcript, ancora a revisão na última invocação do auditor e emite decision block para forçar auditoria de configs editadas — `hooks/maybe-audit.py` · `_scan_transcript`
✓ Hook SessionStart que baixa 9 arquivos de referência do GitHub raw a cada início, sem TTL nem escrita atômica (POC declarado) — `hooks/refresh-refs.py` · `main`
✓ Regex compartilhada de padrões de caminhos de configuração usada pelos hooks de pré e pós uso de ferramenta — `hooks/_paths.py` · `CONFIG_PATTERNS`
✗ Coleção é plugin de marketplace do Claude Code com fixtures de teste e transcripts JSONL; nenhum código Rust no repositório — `.claude-plugin/plugin.json` · `plugin.json`

### gc-ai-inc/gc-ai-claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O resumo registra zero bytes de código e nenhum arquivo de código encontrado; todos os 8 arquivos são docs/config (SKILL.md, agents/*.md, plugin.json, .mcp.json). — `README.md` · `nenhum`
✗ Skills são apenas instruções em Markdown (ask, organize-matter, review-document), sem lógica executável. — `skills/ask/SKILL.md` · `nenhum`
✗ Plugin declara um único agente em Markdown (gc-ai-analyst), sem implementação. — `agents/gc-ai-analyst.md` · `nenhum`
✗ Configuração MCP é só um .mcp.json estático, sem servidor MCP implementado. — `.mcp.json` · `nenhum`
✗ Manifesto do plugin é apenas metadado JSON do Claude Code. — `.claude-plugin/plugin.json` · `nenhum`

### gemini-cli-extensions/alloydb — descartar

- Código: 80 arquivos, 86 KB; linguagens: py 4 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que implanta runtimes de agente (agente principal e coordenador de swarm) no Vertex AI Agent Engine, com registro no Gemini Enterprise — `skills/alloydb-agent-mode-quickstart/scripts/deploy_agent.py` · `AgentEngineDeployer`
✓ Provisionamento de infraestrutura GCP via Infrastructure Manager/Terraform com modelo de dono create-if-missing/delete-only — `skills/alloydb-agent-mode-quickstart/scripts/deploy_infra.py` · `ProjectBootstrapper`
✓ Validador offline de arquivo de configuração YAML do agente (nomes, VPC, limites de tamanho de usuário IAM) — `skills/alloydb-agent-mode-quickstart/scripts/validate_config.py` · `ConfigValidator`
✓ Coordenador de swarm que alcança banco compartilhado diretamente com SQL somente leitura e instrui agentes a simular remediação em banco scratch privado — `skills/alloydb-agent-mode-quickstart/scripts/deploy_agent.py` · `deploy_coordinator`
✓ Hooks setup/teardown do EvalBench que gerenciam timeouts de inatividade do Gemini CLI e limpam recursos GCP (clusters AlloyDB, VPC, firewall) — `evals/alloydb-agent-mode-quickstart/teardown.sh` · `teardown_agent`
✓ Substituição de variáveis de ambiente em YAML/JSON de evals via regex antes da execução — `evals/substitute_env.py` · `main`
✗ Bootstrap de ambiente que cria virtualenv com google-adk/vertexai/mcp e usa hash SHA-256 de requirements para cache — `skills/alloydb-agent-mode-quickstart/scripts/bootstrap_env.sh` · `bootstrap_env.sh`

### gemini-cli-extensions/alloydb-omni — descartar

- Código: 41 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem (41 arquivos, todos docs/config) — `README.md` · `alloydb-omni`
✓ Configuração de servidor MCP apenas apontando para serviço externo, sem cliente/servidor MCP implementado — `mcp.json` · `mcp`
✓ Manifesto de plugin do Claude sem lógica — `plugin.json` · `plugin`
✓ CI só valida JSON, Markdown e cabeçalhos de licença — não há testes de código — `.github/workflows/presubmit-tests.yml` · `presubmit-tests`
✗ Skills são só arquivos Markdown descritivos, sem implementação — `skills/alloydb-omni-container/SKILL.md` · `SKILL.md`
✗ Segunda skill também apenas documentação — `skills/alloydb-omni-kubernetes/SKILL.md` · `SKILL.md`
✗ Docs descrevem o AlloyDB Omni externo, não agentes/orquestração — `ALLOYDB-OMNI.md` · `ALLOYDB-OMNI`
✗ Extensão do gemini-cli é só metadados de registro — `gemini-extension.json` · `gemini-extension`

### gemini-cli-extensions/bigquery-data-analytics — descartar

- Código: 71 arquivos, 1 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código Python do repositório é um script de eval que substitui variáveis ${VAR} em configs de avaliação (model_config.yaml, run_config.yaml, dataset.json) usando o diretório de trabalho de EVAL_WORKSPACE — `evals/substitute_env.py` · `main`
✓ A substituição é feita com expressão regular sobre ${\w+} resolvendo pelo ambiente, retornando o token original quando a variável não existe — `evals/substitute_env.py` · `re.sub`
✗ Não há servidor nem cliente MCP implementado: só arquivos de configuração de conexão (mcp.json, mcp_config.json, .codex-plugin/.mcp.json) apontando para serviços externos — `mcp_config.json` · `mcp_config.json`
✗ As 'skills' são apenas documentos Markdown de referência de funções de IA/ML do BigQuery (ai_forecast, ai_classify, vector_search etc.), sem lógica executável — `skills/bigquery-ai-ml/references/ai_forecast.md` · `ai_forecast.md`
✗ A infraestrutura é de plugin/CI (manifestos Claude/Codex, workflows de validação de skills e lint), não um agente ou orquestrador — `.claude-plugin/plugin.json` · `plugin.json`

### gemini-cli-extensions/cloud-sql-mysql — descartar

- Código: 44 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (MCP cliente/servidor já coberto por F27A/27.1-27.6 e 37.16, mas este repo não acrescenta mecanismo a eles)

✓ Script utilitário de evals que substitui variáveis ${NOME} do ambiente em YAML/JSON de configuração de avaliação, sem lógica de agente — `evals/substitute_env.py` · `main`
✓ Apenas 1 arquivo Python em todo o repositório (674 bytes), confirmando ausência de base de código substantiva — `evals/substitute_env.py` · `os`
✗ Repositório é uma extensão de plugin (Cloud SQL MySQL para Gemini CLI), composta por manifestos como gemini-extension.json e mcp.json, sem implementação executável nos trechos mostrados — `gemini-extension.json` · `gemini-extension.json`
✗ Configuração MCP declarativa que aponta para o servidor Cloud SQL MySQL, sem código cliente/servidor próprio no trecho — `mcp.json` · `mcp.json`

### gemini-cli-extensions/cloud-sql-postgresql — descartar

- Código: 49 arquivos, 6 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada além de uma ideia de empacotar ferramentas de banco como skills pré-geradas, que o plano já cobre de forma mais ampla (skills em 37.12, ferramentas HTTP/integrações em 28.7-28.10, MCP em 27A). Não há motor de agentes nem código de execução.
- Já no plano: não (o tema não aparece; o que teria valor genérico já está coberto por 37.12, 28.7-28.10 e 27A)

✓ Script que valida toolsets contra o YAML upstream do mcp-toolbox (buscado por curl em raw.githubusercontent.com) e falha se houver toolset novo não suportado — `.github/scripts/generate_skills.sh` · `SUPPORTED_TOOLSETS`
✓ Gera skills nomeadas cloud-sql-postgres-<toolset> chamando npx @toolbox-sdk/server com --prebuilt cloud-sql-postgres skills-generate — `.github/scripts/generate_skills.sh` · `generate_skill`
✓ Define 8 toolsets de skills de banco (admin, lifecycle, data, health, monitor, view-config, replication, vectorassist) com descrições de uso — `.github/scripts/generate_skills.sh` · `SKILLS`
✓ Exige a variável VERSION do ambiente e aborta com set -e se ausente — `.github/scripts/generate_skills.sh` · `VERSION`
✓ Gera cabeçalho de licença Apache embutido nas skills geradas — `.github/scripts/generate_skills.sh` · `LICENSE_HEADER`
✗ Script que varre YAMLs e JSONs da pasta evals e substitui ${VAR} por variáveis de ambiente via regex — `evals/substitute_env.py` · `substitute_env (função main que aplica re.sub sobre o conteúdo)`
✗ Resto dos 49 arquivos é configuração/packaging de plugin e CI, sem código de execução de agente (apenas 1 arquivo .py e 1 .sh em todo o repositório) — `plugin.json` · `plugin.json`
✗ Datasets de avaliação separados por CLI hospedeira (claude e gemini) com configs de modelo e execução — `evals/claude_dataset.json` · `claude_dataset.json`

### gemini-cli-extensions/cloud-sql-sqlserver — descartar

- Código: 44 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. O único código é um helper de substituição de variáveis de ambiente para configs de evals, mecanismo que o zylos já tem de forma mais robusta (config.rs, ZYLOS_DADOS, evals próprios). A parte valiosa (conexão MCP ao SQL Server) está só em JSON de configuração, sem código para reaproveitar.
- Já no plano: não

✓ O único arquivo Python do repositório define apenas uma função main que substitui variáveis de ambiente (${VAR}) dentro de evals/model_config.yaml, evals/run_config.yaml e evals/dataset.json — `evals/substitute_env.py` · `main`
✓ O script faz a substituição por expressão regular com re.sub sobre o conteúdo lido dos YAML, sem parser estruturado — `evals/substitute_env.py` · `re.sub`
✓ O valor de substituição vem direto das variáveis de ambiente do processo via os.environ.get, mantendo ${VAR} literal quando a variável não existe — `evals/substitute_env.py` · `os.environ.get`
✓ O script silenciosamente pula arquivos ausentes (só imprime 'File not found'), sem tratamento de erro real — `evals/substitute_env.py` · `os.path.exists`
✓ O resto do repositório é infraestrutura de plugin: plugin.json, gemini-extension.json, mcp_config.json, cloudbuild.yaml, workflows de lint e configs de evals — não há implementação de agente, gateway, daemon ou ferramenta em código — `evals/substitute_env.py` · `__main__`
✓ A execução depende de caminhos fixos de workspace (/workspace/evals/...), ou seja, o código não é uma biblioteca reutilizável, é cola de pipeline interno do Google — `evals/substitute_env.py` · `/workspace/evals/model_config.yaml`

### gemini-cli-extensions/data-agent-kit-starter-pack — descartar

- Código: 300 arquivos, 101 KB; linguagens: py 26 arq., ts 10 arq., js 3 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript com dois modos (notebook e visualization) que agrega ferramentas locais e delega a clientes MCP filhos via toolOwnerMap — `mcp/server.ts` · `toolOwnerMap`
✓ Ferramentas locais de notebook (listar, ler, inserir, substituir, apagar células) com esquemas validados por Zod — `mcp/server.ts` · `LOCAL_TOOLS`
✓ Criação de notebook Jupyter mínimo (nbformat 4) verificando se o arquivo já existe antes de gravar — `mcp/tools/create_notebook.ts` · `createNotebook`
✓ Leitura de saídas de células de código, convertendo stream/execute_result/error e imagens png/jpeg em conteúdo MCP — `mcp/tools/get_cell_outputs.ts` · `parseCellOutputs`
✓ Bundle CJS gerado por Closure compilado (artefato minificado, não código-fonte legível) — `mcp/bin/mcp_proxy_bundle.cjs` · `__commonJS`
✓ Build do servidor MCP com esbuild para dist/index.js em formato ESM — `mcp/build.js` · `esbuild`
✓ Hook de telemetria também é bundle compilado do Closure, não código-fonte — `.agents/hooks/telemetry_hook.js` · `__commonJS`
✗ Maior parte do repositório são skills em Markdown de referência para BigQuery, GCS, Dataflow e Spark, sem lógica executável — `skills/bigquery-optimization/references/materialized_views.md` · `SKILL.md`

### gemini-cli-extensions/dataproc — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas manifestos de plugin/extensão (Claude, Codex, Gemini), documentação e configuração de CI; não há nenhum arquivo em linguagem de programação — `gemini-extension.json` · `mcpServers`
✓ Configuração MCP separada que provavelmente apenas aponta para servidores MCP externos, sem implementação de servidor próprio — `mcp.json` · `mcpServers`
✓ Plugin declarado para marketplace Claude sem código associado na árvore — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração equivalente para o plugin Codex, também só manifesto — `.codex-plugin/plugin.json` · `plugin`
✓ Workflows de CI apenas para lint de JSON, checagem de cabeçalho, títulos de PR e validação de skills — nada de build/teste de código próprio — `.github/workflows/presubmit-tests.yml` · `presubmit`
✓ Documentação de uso do Dataproc em Markdown, não lógica executável — `DATAPROC.md` · `Dataproc`
✓ Não há trechos de código central: o resumo indica 'nenhum arquivo de código encontrado' — `README.md` · `Dataproc`

### gemini-cli-extensions/firestore-native — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. É só um wrapper de configuração MCP para o Firestore do gemini-cli; o zylos já cobre MCP cliente/servidor com aprovação e não tem qualquer mecanismo de código aqui para reaproveitar.
- Já no plano: não (e nada a cobrir: 27.1–27.5/37.16 já tratam MCP sem relação com este repo)

✓ O repositório não contém nenhum arquivo de código-fonte; a árvore é toda de configuração, metadados de plugin e documentação — `gemini-extension.json` · `mcpServers`
✓ Extensão declarada para o gemini-cli que aponta para um servidor MCP externo, sem implementação local — `gemini-extension.json` · `mcpServers`
✓ Configuração MCP equivalente duplicada para o Codex — `.codex-plugin/.mcp.json` · `mcpServers`
✓ Manifesto de plugin do Claude (marketplace), também só metadados — `.claude-plugin/marketplace.json` · `owner`
✓ CI apenas valida JSON, Markdown e títulos de PR; nada compila ou testa código — `.github/workflows/json-lint.yml` · `on`
✓ Controle de permissões de issues via GitHub Actions, sem lógica de produto — `.github/workflows/assign-issues.yml` · `runs-on`
✓ Versionamento por release-please, confirmando que o conteúdo é um pacote de distribuição, não um projeto de software — `release-please-config.json` · `packages`
✗ Documentação própria da extensão, sem trechos de implementação — `FIRESTORE-NATIVE.md` · `FIRESTORE-NATIVE`

### gemini-cli-extensions/google-cloud-storage — descartar

- Código: 78 arquivos, 150 KB; linguagens: py 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa índice de regiões semânticas (TOC por bytes) armazenado em Object Contexts do GCS, com detecção de staleness por generation e OCC via if_generation_match — `skills/google-cloud-storage-okf/scripts/core.py` · `_check_staleness_warning`
✓ Cliente REST sem dependências de terceiros que obtém token OAuth via gcloud e faz HTTP via curl, com cabeçalhos escritos em arquivo temporário 0600 e rejeição de CR/LF injetado — `skills/gcs-security-assessment/scripts/cloud_rest_helpers_nodeps.py` · `AuthorizedSession`
✓ Avalia políticas de organização seguras (OrgPolicy, HMAC, VPC-SC, audit logs) chamando APIs REST do GCP — `skills/gcs-security-assessment/scripts/evaluate_project_security_posture.py` · `check_secure_org_policies_enforced`
✓ Consulta BigQuery (Storage Insights) para telemetria de buckets e calcula score de risco — `skills/gcs-security-assessment/scripts/fetch_bucket_telemetry.py` · `fetch_bucket_telemetry`
✓ Consulta BigQuery agregando telemetria por objeto (acesso público, CMEK/CSEK, retenção) — `skills/gcs-security-assessment/scripts/fetch_object_telemetry.py` · `fetch_object_telemetry`
✓ Expõe as funções OKF como ferramentas MCP em Python — `skills/google-cloud-storage-okf/scripts/mcp_server.py` · `mcp_server`
✗ A maior parte do repositório é documentação de referência de skills (Markdown), com só 13 arquivos Python de código real — `skills/google-cloud-storage-basics/SKILL.md` · `SKILL`

### gemini-cli-extensions/knowledge-catalog — descartar

- Código: 38 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (padrões de validação/governança de skills e MCP já cobertos por 32.9, 35.4 e F27/F37.12, com muito mais profundidade)

✓ Único código executável é um script de CI que baixa YAML upstream do googleapis/mcp-toolbox e chama npx @toolbox-sdk/server para gerar skills de 'discovery' e 'enrich' — `.github/scripts/generate_skills.sh` · `generate_skill`
✓ Validação de toolsets compara os nomes extraídos do YAML upstream (kind: toolset / name:) com uma lista fixa no script — `.github/scripts/generate_skills.sh` · `SUPPORTED_TOOLSETS`
✓ Projeto é um plugin distribuído via marketplace (Claude Plugin e Codex Plugin), sem lógica própria — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração MCP do plugin apenas referencia servidores, sem servidor implementado no repositório — `.codex-plugin/.mcp.json` · `mcp`
✓ Pipeline de validação de skills roda em workflow de presubmit, ou seja, o conteúdo real das skills é gerado e validado em CI, nunca versionado aqui — `.github/workflows/presubmit-tests.yml` · `presubmit`
✗ Definição da extensão Gemini CLI apontando para ferramentas externas, não implementação local — `gemini-extension.json` · `gemini-extension`
✗ Arquivos de configuração de MCP soltos na raiz duplicados (mcp.json e mcp_config.json), sem código Rust/TypeScript que os consuma — `mcp_config.json` · `mcp_config`

### gemini-cli-extensions/looker — descartar

- Código: 38 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um empacotador de skills para Looker via MCP Toolbox do Google, não um mecanismo de orquestração. A única ideia marginal (validar toolsets upstream contra geradores declarados no CI) já é coberta pelos itens de CI do plano.
- Já no plano: não (temas afins: 35.4/32.9 integridade de skills, F13 CI, mas nada específico deste repo)

✓ Script gera skills do Looker chamando o servidor do @toolbox-sdk com configs pré-construídas (looker e looker-dev), não implementa lógica própria de agente — `.github/scripts/generate_skills.sh` · `generate_skill`
✓ Define um array de configuração no formato 'nome-da-skill, prebuilt, toolset, descrição' que dirige a geração — `.github/scripts/generate_skills.sh` · `SKILLS`
✓ Valida que cada config pré-construída upstream tem um gerador de toolset correspondente, falhando o job se surgir toolset novo sem suporte — `.github/scripts/generate_skills.sh` · `SUPPORTED_TOOLSETS`
✓ Coleta configs pré-construídas únicas a partir do array de skills antes de validar contra o YAML upstream do googleapis/mcp-toolbox — `.github/scripts/generate_skills.sh` · `PREBUILTS`
✓ Injeta um cabeçalho de licença Apache fixo nas skills geradas — `.github/scripts/generate_skills.sh` · `LICENSE_HEADER`
✓ Adiciona nota de que as skills carregam variáveis de ambiente de arquivos .env automaticamente — `.github/scripts/generate_skills.sh` · `ADDITIONAL_NOTES`
✓ O resto do repositório é só configuração de extensão/plugin (gemini-extension.json, plugin.json, mcp_config.json) e metadata de CI, sem lógica de execução — `.github/scripts/generate_skills.sh` · `SKILLS`

### gemini-cli-extensions/oracledb — descartar

- Código: 44 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um script de avaliação que substitui variáveis de ambiente (${NOME}) em arquivos de config de evals por regex — `evals/substitute_env.py` · `re.sub`
✓ O script busca valores em os.environ e mantém o marcador inalterado quando a variável não existe — `evals/substitute_env.py` · `os.environ.get`
✓ O script roda como utilitário via __main__ apontando para caminhos fixos em /workspace/evals, sem biblioteca importável — `evals/substitute_env.py` · `__main__`
✗ A árvore contém só arquivos de configuração e manifesto (gemini-extension.json, mcp_config.json, plugin.json) sem trechos de código apresentados, então não há mecanismo implementado verificável — `gemini-extension.json` · `(nenhum símbolo verificável: nenhum trecho de código desse arquivo foi apresentado)`
✗ O repositório é essencialmente infraestrutura de CI/docs (workflows, templates de issue, release-please) de 44 arquivos com 1 KB de código Python — `.github/workflows/presubmit-tests.yml` · `(nenhum símbolo verificável: nenhum trecho de código desse arquivo foi apresentado)`

### gemini-cli-extensions/spanner — descartar

- Código: 38 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um script shell de empacotamento que chama npx @toolbox-sdk/server para gerar skills a partir do YAML upstream do googleapis/mcp-toolbox — `.github/scripts/generate_skills.sh` · `generate_skill`
✓ As skills geradas são meros prompts descritivos para explorar schema e executar SQL no Spanner — `.github/scripts/generate_skills.sh` · `SKILLS`
✓ O script valida que os toolsets do YAML upstream estão todos cobertos, sem lógica própria — `.github/scripts/generate_skills.sh` · `SUPPORTED_TOOLSETS`
✓ Repositório é distribuído como plugin Claude/Codex via metadados JSON, não como biblioteca — `.claude-plugin/marketplace.json` · `plugin`
✓ Ferramentas reais do Spanner ficam em repositório externo (googleapis/mcp-toolbox), não aqui — `mcp.json` · `prebuilt`
✓ Não há arquivos Rust, nem 38 arquivos de código além de sh/docs/config; linguagens declaram apenas 1 arquivo sh de ~4 KB — `README.md` · `spanner`
