# Catálogo — lote 096

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 18 · indisponível 26 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [anil-matcha/open-dots](https://github.com/anil-matcha/open-dots) | garimpar | Código Python/TSX real e maduro de um 'suparagent' desktop (Electron + FastAPI) com mecanismos concretos que o zylos já planeja em outras linguagens — vale como referência de desenho, não como código reaproveitável. |
| 2 | [azaidi94/claude-mobile-bridge](https://github.com/azaidi94/claude-mobile-bridge) | garimpar | Projeto TypeScript real e testado que resolve exatamente um problema que o zylos planejou (25.3/32.12: aprovação, sessões e execução de agentes controlados pelo celular via Telegram) com mecanismos concretos reaproveitáveis como referência de desenho. |
| 3 | [continuedev/continue](https://github.com/continuedev/continue) | garimpar | Código TypeScript/Node grande e maduro de assistente de código com gateway de modelos, MCP, ferramentas e indexação, mas em outra linguagem e com escopo de IDE, útil só como referência de desenho para itens que o plano já cobre. |
| 4 | [trailhq/graft](https://github.com/trailhq/graft) | garimpar | Toolkit TS maduro de grafo de código por símbolo (tree-sitter), recuperação 'ask' sem modelo, blast radius de PR e servidor MCP stdio que o plano só toca via F38 (codegraph) e 37.18, sem cobrir o mecanismo completo |
| 5 | [tryagi/tiktoken](https://github.com/tryagi/tiktoken) | garimpar | Biblioteca C# de tokenização tiktoken madura e benchmarkada; código real, mas fora da linguagem do zylos, útil só como referência de algoritmo/formato. |
| 6 | [actyx/sync_wrapper](https://github.com/actyx/sync_wrapper) | descartar | Micro-utilitário de tipagem (wrapper Sync via &mut exclusivo), sem relação com agentes de IA nem mecanismo reaproveitável além do que o próprio Rust/std já cobre. |
| 7 | [adogdev-bacon/baconai](https://github.com/adogdev-bacon/baconai) | descartar | Framework Python de pesquisa em otimização de prompts de multiagentes (estilo AgentVerse/Optimas), fora do escopo Rust do zylos e sem mecanismo não coberto pelo plano. |
| 8 | [aio-libs/aiohttp](https://github.com/aio-libs/aiohttp) | descartar | Biblioteca HTTP cliente/servidor em Python (asyncio), sem relação com agentes de IA em Rust; não há mecanismo reaproveitável ao plano do zylos. |
| 9 | [apache/superset](https://github.com/apache/superset) | descartar | Superset é uma plataforma BI de dashboards/SQL em Python/TypeScript, sem qualquer mecanismo de agentes de IA reaproveitável pelo zylos. |
| 10 | [asgeirtj/system_prompts_leaks](https://github.com/asgeirtj/system_prompts_leaks) | descartar | Repositório de vazamento de prompts/documentação em Markdown (2283 arquivos, majoritariamente .md) sem biblioteca reaproveitável em Rust para o zylos; o pouco de código é JSX/JS de componentes de interface do produto de design da Anthropic, fora do escopo. |
| 11 | [astral-sh/ruff-vscode](https://github.com/astral-sh/ruff-vscode) | descartar | Extensão VS Code em TypeScript que apenas lança o servidor LSP do Ruff; nada de agentes, gateway, MCP, sandbox ou memória que interesse ao zylos. |
| 12 | [binwiederhier/ntfy](https://github.com/binwiederhier/ntfy) | descartar | Servidor de notificações push pub-sub em Go, fora do escopo de agentes de IA; nada de mecanismo reaproveitável que o plano não cubra. |
| 13 | [brunocasotto/vanilla-js-chat](https://github.com/brunocasotto/vanilla-js-chat) | descartar | Biblioteca JS de UI de chat (vDOM próprio + webpack), sem IA, sem backend e sem qualquer relação com agentes em Rust; nada reaproveitável para o zylos. |
| 14 | [charlykeleb/socialmedia-app](https://github.com/charlykeleb/socialmedia-app) | descartar | App Flutter de rede social (Firebase, chats, posts, stories) sem nenhuma relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 15 | [composio-community/open-dot](https://github.com/composio-community/open-dot) | descartar | App Next.js/Electron em TypeScript sem licença, com mecanismos (aprovacao com regras, executores cloud/docker/local, rotinas) que o plano do zylos ja cobre em Rust |
| 16 | [cordiverse/cordis](https://github.com/cordiverse/cordis) | descartar | Framework de plugins/componentes em TypeScript (ecossistema Koishi/cordis) com CLI, HMR, fs, http e scaffolding — nada de agentes de IA, nem código reaproveitável para as fases do zylos. |
| 17 | [d-kimuson/claude-code-viewer](https://github.com/d-kimuson/claude-code-viewer) | descartar | Visualizador web (TypeScript/React + Hono) de sessões do Claude Code, fora do escopo Rust do zylos e sem mecanismo reaproveitável que o plano não cubra |
| 18 | [danielblando/cortex](https://github.com/danielblando/cortex) | descartar | É o Cortex (banco de métricas Prometheus multitenant em Go), nada ligado a agentes de IA, MCP ou qualquer área do zylos. |
| 19 | [ge-limin/ai-native-engineering-manifesto](https://github.com/ge-limin/ai-native-engineering-manifesto) | descartar | Não há código algum: é só um livro/manifesto em Markdown (15 capítulos em inglês e chinês), sem funções, structs ou mecanismos reaproveitáveis. |
| 20 | [hassanmsthf11/unlimited-claude-ai](https://github.com/hassanmsthf11/unlimited-claude-ai) | descartar | Repositório sem nenhum código real: apenas um HTML demo, um .bat e um README, sem Rust nem mecanismo aproveitável. |
| 21 | [ionic-team/capacitor](https://github.com/ionic-team/capacitor) | descartar | Capacitor é um runtime de apps móveis (ponte JS↔WebView nativa em Java/Swift/TS); nada do código toca agentes de IA, gateway, sandbox Rust ou MCP — é ferramenta de empacotamento web-para-nativo, fora do escopo do zylos. |
| 22 | [wasp-lang/open-saas](https://github.com/wasp-lang/open-saas) | descartar | Boilerplate de SaaS em Wasp/React (auth, Stripe, landing page, blog) sem qualquer mecanismo de agente de IA aproveitável pelo zylos. |
| 23 | [xhtoken/spark-x2.5](https://github.com/xhtoken/spark-x2.5) | descartar | Repositório sem nenhum código: apenas README, FAQ, imagens de benchmarks e arquivos institucionais (0 KB de código, 12 arquivos, nenhum fonte). |
| 24 | [_private/browser](https://github.com/_private/browser) | indisponível | repositório inexistente ou privado |
| 25 | [account/settings](https://github.com/account/settings) | indisponível | repositório inexistente ou privado |
| 26 | [advisories/ghsa-2mjp-6q6p-2qxm](https://github.com/advisories/ghsa-2mjp-6q6p-2qxm) | indisponível | repositório inexistente ou privado |
| 27 | [agromarket-labs/farmtrust](https://github.com/agromarket-labs/farmtrust) | indisponível | repositório inexistente ou privado |
| 28 | [ai/atlas-method](https://github.com/ai/atlas-method) | indisponível | repositório inexistente ou privado |
| 29 | [ai/fireworks-tech-graph](https://github.com/ai/fireworks-tech-graph) | indisponível | repositório inexistente ou privado |
| 30 | [ai/onebrain](https://github.com/ai/onebrain) | indisponível | repositório inexistente ou privado |
| 31 | [alishahryar1/free-claud](https://github.com/alishahryar1/free-claud) | indisponível | repositório inexistente ou privado |
| 32 | [andresmrm/968e1e6d26ca6b328a61](https://github.com/andresmrm/968e1e6d26ca6b328a61) | indisponível | repositório inexistente ou privado |
| 33 | [anthropics/octo](https://github.com/anthropics/octo) | indisponível | repositório inexistente ou privado |
| 34 | [asu-cse478-f2025/homework-2-kaus0311](https://github.com/asu-cse478-f2025/homework-2-kaus0311) | indisponível | repositório inexistente ou privado |
| 35 | [avila/librechat](https://github.com/avila/librechat) | indisponível | repositório inexistente ou privado |
| 36 | [axoviq-ai/synthado](https://github.com/axoviq-ai/synthado) | indisponível | repositório inexistente ou privado |
| 37 | [babygoton/workdaddy](https://github.com/babygoton/workdaddy) | indisponível | repositório inexistente ou privado |
| 38 | [browseruse/browser-use](https://github.com/browseruse/browser-use) | indisponível | repositório inexistente ou privado |
| 39 | [changtimwu/48a6daaa6d8343174a5b8a2eab60a70d](https://github.com/changtimwu/48a6daaa6d8343174a5b8a2eab60a70d) | indisponível | repositório inexistente ou privado |
| 40 | [cobusgreyling/loop](https://github.com/cobusgreyling/loop) | indisponível | repositório inexistente ou privado |
| 41 | [conradcaffier03/ef914685fc9d7da91b6591947fa1ddb2](https://github.com/conradcaffier03/ef914685fc9d7da91b6591947fa1ddb2) | indisponível | repositório inexistente ou privado |
| 42 | [contact/report-abuse](https://github.com/contact/report-abuse) | indisponível | repositório inexistente ou privado |
| 43 | [crty/databasement](https://github.com/crty/databasement) | indisponível | repositório inexistente ou privado |
| 44 | [zoom/oauth-sample-app](https://github.com/zoom/oauth-sample-app) | indisponível | repositório inexistente ou privado |
| 45 | [zoom/videosdk-windows-rawdata-sample](https://github.com/zoom/videosdk-windows-rawdata-sample) | indisponível | repositório inexistente ou privado |
| 46 | [zoom/videosdk-workshop](https://github.com/zoom/videosdk-workshop) | indisponível | repositório inexistente ou privado |
| 47 | [zoom/zcc-zoom-app-advanced-sample](https://github.com/zoom/zcc-zoom-app-advanced-sample) | indisponível | repositório inexistente ou privado |
| 48 | [zoom/zoom-team-chat-shortcut-sample](https://github.com/zoom/zoom-team-chat-shortcut-sample) | indisponível | repositório inexistente ou privado |
| 49 | [zoom/zoom-webhook-verification-headers](https://github.com/zoom/zoom-webhook-verification-headers) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### anil-matcha/open-dots — garimpar

- Código: 1826 arquivos, 104 KB; linguagens: py 554 arq., tsx 276 arq., ts 182 arq., js 64 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências de desenho para F19/F20: handshake desktop↔backend com token+HMAC, lease de diretório de dados para instância única, lock de scheduler entre réplicas (F26.5) e o conjunto de testes E2E de ciclo de vida do desktop no Windows. Tudo em Python/TS, então só ideias e critérios de teste migráveis, não código.
- Já no plano: F19 (desktop), F20 (daemon/supervisor), F26.5 (réplicas/lease), F16 (auth/tenant), F23.4 (testes de navegador), 34.23; a maioria dos mecanismos já tem item próprio no plano

✓ Shell desktop Electron que gera um token de lançamento entregue ao backend via stdin e só carrega a página após o backend provar posse por HMAC; instância única e deep links suparagent:// — `desktop/main.js` · `createDeepLinkHandler`
✓ Lease de banco de dados na inicialização: um segundo backend no mesmo diretório SQLite se recusa a subir (DataDirInUse) — `backend/app/main.py` · `acquire_for_settings`
✓ Lock de scheduler (advisory no PostgreSQL) em que só o processo titular roda rotinas e recupera runs órfãos do holder anterior — `backend/app/main.py` · `SchedulerLock`
✓ Sweep periódico de turns cujo dono morreu, com lease muito mais curto que o do thread — `backend/app/main.py` · `sweep_stale`
✓ CLI de administração do dono via shell do servidor: senha, código de pareamento de dispositivo de uso único com escopo, listagem e revogação de sessões — `backend/app/auth/cli.py` · `create_pairing_code`
✓ Configuração SQLite centralizada: WAL, foreign_keys, busy_timeout, BEGIN IMMEDIATE opcional e arquivo criado com permissão 0600 — `backend/app/db/engine.py` · `configure_sqlite`
✓ Memória do agente como arquivos de tópicos .md com journal de quem criou/editou, marcação de compactação e modelo auxiliar para chamadas rápidas — `frontend/lib/memory.ts` · `topicFileName`
✓ E2E do app desktop real no Windows (janela, backend, taskkill): ciclo de vida, token ausente/forjado, hard kill e recuperação do backend órfão — `desktop/e2e/run.js` · `launchApp`

### azaidi94/claude-mobile-bridge — garimpar

- Código: 461 arquivos, 48 KB; linguagens: ts 196 arq., tsx 13 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho para o acesso pelo celular (F25.3/F29/32.12): como espelhar aprovações e perguntas do agente em canais remotos (Telegram), manter mapeamento sessão↔tópico persistente, detectar sessão morta e reaproveitar a ideia do socket de controle local para o desktop. Também serve ao 35.3 (catálogo de pedidos ao humano) como exemplo maduro de round-trip de aprovação remota.
- Já no plano: 25.3, 32.12, 35.3, 15.8 (aprovado em canais) — o que falta: padrões concretos de relay de permissão, resolução de sessão por UUID/tópico e watchdog de reconexão

✓ Bot Telegram que controla múltiplas sessões do Claude Code via grammy, com runner, gerenciamento de sessões e watchdog de ociosidade — `src/index.ts` · `pingRelayForSession`
✓ API de status de leitura via Unix socket com permissão 0600 e roteador puro caminho→JSON para um mod de desktop consumir — `src/control/server.ts` · `startControlServer`
✓ Ponte para o editor Cursor via CDP, com reconciliação de alvos, reconexão de WebSocket morto e deduplicação de nomes de sessão — `src/cursor/index.ts` · `reconcileBridges`
✓ Releia de permissões: diálogos de aprovação de ferramenta do agente espelhados no tópico do Telegram para aprovação remota — `src/handlers/permission-relay.ts` · `initPermissionRelay`
✓ Perguntas ao humano (AskUserQuestion) roteadas por registry/worker com inline keyboard no celular — `src/handlers/auq-bridge.ts` · `setBotApiForBridge`
✓ Fila de mensagens de saída com pacer, dedupe e fallback de formato (HTML/plano) para Telegram — `src/messaging/index.ts` · `createMessageBus`
✓ Automação de loops afk (ralph) rodando prompts em background com store e recuperação — `scripts/ralph-runner.sh` · `afk_tasks`
✗ Scheduler cron próprio com parser e store persistente para agendar tarefas do agente — `src/cron/scheduler.ts` · `loadTopicStore`

### continuedev/continue — garimpar

- Código: 3058 arquivos, 108 KB; linguagens: ts 1090 arq., tsx 269 arq., kt 79 arq., js 44 arq., py 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de desenho para o gateway de modelos (capacidades por provider, roles de modelo), avaliação de política de ferramentas e compactação de conversa (37.6/35.8); nada aproveitável como código direto por ser TypeScript acoplado a IDE. Alinhamento de ferramentas base (leitura, glob, terminal) já coberto por 37.x e F27.
- Já no plano: Parcial: 37.6, 35.8, 37.16/27A, 28.3, F25.2; compactação e permissões nomeadas em 37.4/37.6

✓ Núcleo orquestra providers LLM, indexação de codebase, MCP e histórico de sessões via protocolo de mensagens com abort por messageId — `core/core.ts` · `Core`
✓ Camada LLM abstrata com detecção de capacidades por provedor (FIM, imagens, prefill, completions) e adaptador OpenAI construído por provider — `core/llm/index.ts` · `BaseLLM`
✓ Definições de ferramentas base e dependentes de config, com seleção por modelo recomendado e remoto — `core/tools/index.ts` · `getConfigDependentToolDefinitions`
✓ Política de permissão de ferramenta avaliada por nome, args base e processados, via protocolo — `core/protocol/core.ts` · `tools/evaluatePolicy`
✓ Pipeline de autocomplete com filtros de stream, pós-processamento e cache LRU de arquivos abertos — `core/autocomplete/util/openedFilesLruCache.ts` · `openedFilesLruCache`
✓ Compactação de conversa exposta como handler de protocolo — `core/core.ts` · `compactConversation`
✓ Gerenciador de conexões MCP como singleton com OAuth e recarga de config ao atualizar conexões — `core/context/mcp/MCPManagerSingleton.ts` · `MCPManagerSingleton`
✓ Context providers abstratos com submenu e deprecação, incluindo provedores como repo-map, debugger e terminal — `core/context/index.ts` · `BaseContextProvider`

### trailhq/graft — garimpar

- Código: 1096 arquivos, 234 KB; linguagens: ts 383 arq., mjs 10 arq., cjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O grafo por símbolo com tree-sitter + verificação de desvio e a análise de blast radius (diff → símbolos afetados) dariam base concreta para os itens 34.3 e 37.15/37.18 do zylos; o padrão de servidor MCP stdio que só anuncia ferramentas quando há índice, e o grafo herdado por worktree via seed, valem como referência de desenho mesmo sendo TS (portar para Rust).
- Já no plano: parcialmente: F38 menciona codegraph; 37.18 (inteligência via LSP), 37.13 (worktree) e 34.3 cobrem partes, mas nenhum item cobre grafo de código commitado com checagem de desvio nem blast radius de PR

✓ Constrói grafo de código por símbolo em `.context/graph.json` usando tree-sitter (Tier-1 estrutural) com camada opcional de significado via LLM (Tier-2), e verifica desvio do grafo em relação ao código — `src/engine.ts` · `buildGraph`
✓ Consulta em linguagem natural determinística e sem custo sobre o grafo commitado, roteando perguntas estruturais para as arestas de ligação e as demais para ranking lexical sobre conceitos e símbolos — `src/engine.ts` · `ask`
✓ CLI completa (build, ask, check, viz, mcp, callers, skeleton, grep, map, init) que usa git como sincronização do grafo e federa consultas em workspaces com vários repositórios filhos — `src/cli.ts` · `Graft`
✓ Análise de blast radius: dado o diff de um PR, calcula símbolos/áreas afetadas e publica página HTML de revisão num app GitHub com webhook validado e fila de processos — `src/app/server.ts` · `reviewJobFor`
✓ Servidor MCP stdio mínimo (JSON-RPC 2.0 delimitado por linha) que anuncia ferramentas do grafo só quando há índice, delega ferramentas de workspace remoto e lista prompts — `src/mcp/server.ts` · `startMcpServer`
✓ Extração de grafo com cache de extração por fingerprint e worktree herdando o grafo do checkout pai via seed — `src/graph/seed.ts` · `mainWorktreeRoot`
✓ Sistema de 'learnings' por sessão: hooks do Claude Code capturam decisões, init lê sessões e revisões de PR passadas e a pessoa escolhe o que manter em `.trail/` — `src/init/run.ts` · `beginLookBack`
✗ Grafo multi-linguagem via WASM tree-sitter com queries .scm para ~20 linguagens (inclui rust.scm) e enriquecimento opcional de arestas por LSP — `src/graph/queries/rust.scm` · `workspace`

### tryagi/tiktoken — garimpar

- Código: 183 arquivos, 17 KB; linguagens: cs 46 arq., py 4 arq., rs 2 arq., rb 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de mecanismo, não de código: contar tokens localmente (o200k/cl100k) para orçamento de contexto, custo por tenant e compactação; os detalhes aproveitáveis são o formato binário .ttkb para carregar ranks sem parse de texto e os caminhos UTF-8/alocação zero. O zylos usaria uma crate Rust (tiktoken-rs), então só o desenho serve.
- Já no plano: parcialmente: 25.2 (eficiência de tokens) e 35.8 (gestão de contexto em 3 camadas) tocam contagem de tokens, mas nenhuma fase cobre tokenizador local explícito

✓ Expõe um Encoder com EnableCache e métodos Encode, CountTokens, Decode e Explore sobre codificações o200k/cl100k — `src/benchmarks/Tiktoken.Benchmarks.ColdPath/Benchmarks.cs` · `Encoder`
✓ Caminho rápido UTF-8: EncodeUtf8 escreve tokens num buffer via stackalloc até 1024 ou ArrayPool, evitando alocações — `src/benchmarks/Tiktoken.Benchmarks.Encode/Benchmarks.cs` · `EncodeUtf8`
✓ DecodeToUtf8 também escreve em buffer alugado com GetDecodedUtf8ByteCount como dimensionamento — `src/benchmarks/Tiktoken.Benchmarks.Decode/Benchmarks.cs` · `DecodeToUtf8`
✓ Serializa o dicionário de ranks (mergeable_ranks) para um stream binário, formato dos arquivos .ttkb embutidos por codificação — `src/benchmarks/Tiktoken.Benchmarks.Construction/Benchmarks.cs` · `EncodingLoader.WriteEncodingToBinaryStream`
✓ Implementa as codificações o200k (com suporte ao formato Harmony) e cl100k como classes com MergeableRanks — `src/benchmarks/Tiktoken.Benchmarks.Construction/Benchmarks.cs` · `O200KBase`
✓ Benchmarks comparando com SharpToken, TiktokenSharp e Microsoft.ML.Tokenizers em categorias como BpeFallback e AsciiLookup — `src/benchmarks/Tiktoken.Benchmarks.CountTokens/Benchmarks.cs` · `CountTokens`
✗ Testes de paridade com snapshots verificados por codificação (o200k/cl100k/p50k/r50k) e scripts Python de geração de planos de teste — `src/tests/Tiktoken.UnitTests/Resources/HarmonyParity.json` · `HarmonyParity`

### actyx/sync_wrapper — descartar

- Código: 5 arquivos, 8 KB; linguagens: rs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos não precisa provar Sync de futures manualmente; se algum dia um future/Sync faltar, usar a crate via Cargo é trivial e não justifica garimpo.
- Já no plano: não

✓ Fornece um wrapper #[repr(transparent)] que implementa Sync insegura mas comprovadamente segura porque só opera com acesso exclusivo ou propriedade — `src/lib.rs` · `SyncWrapper`
✓ Expõe métodos new/get_mut/get_pin_mut/into_inner como uma 'mutex estática' baseada em tipos, com #![no_std] — `src/lib.rs` · `get_pin_mut`
✓ Envolve um Future para torná-lo Sync, delegando poll com map_unchecked_mut sobre o wrapper interno — `src/lib.rs` · `SyncFuture`
✓ Com a feature 'futures', envolve um Stream para torná-lo Sync, com poll_next equivalente — `src/lib.rs` · `SyncStream`
✓ Biblioteca de ~8 KB com um único arquivo Rust, sem lógica de runtime além de conversões de referência — `src/lib.rs` · `into_inner`

### adogdev-bacon/baconai — descartar

- Código: 88 arquivos, 40 KB; linguagens: py 69 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Ambiente de time com memória compartilhada entre agentes cooperativos — `src/agents/agents/environment.py` · `Environment`
✓ Pacote de otimização de prompts/loss para treinar o pipeline de agentes — `src/agents/optimization/prompt_optimizer.py` · `prompt_optimizer`
✗ Agente Python monolítico que chama litellm/OpenAI, resolve tool_calls em loop e registra latência em dict — `src/agents/agents/agent.py` · `Agent.step`
✗ Memória de curto prazo em InMemoryKeyValueStorage com resumo via gpt-3.5-turbo fixo — `src/agents/agents/memory.py` · `ShortTermMemory.get_memory_summary`
✗ Memória de longo prazo persistida em JSON por agente (memory/{agent}.jsonl) — `src/agents/agents/memory.py` · `LongTermMemory.append_memory_from_short_term_memory`
✗ Registro de ação com token_usage, latência e prompts usados — rastro simples em dict — `src/agents/agents/action.py` · `Action.to_dict`
✗ Recuperadores vetoriais (Milvus/Qdrant) e filtro de segurança com detector de alucinação — `src/agents/utils/retrievers/vector_retriever.py` · `vector_retriever`

### aio-libs/aiohttp — descartar

- Código: 536 arquivos, 128 KB; linguagens: py 65 arq., sh 2 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP assíncrono completo com ClientSession, conectores TCP/Unix/NamedPipe e middlewares de cliente — `aiohttp/client.py` · `ClientSession`
✓ Parser HTTP acelerado em Cython sobre o llhttp vendado — `aiohttp/_http_parser.pyx` · `HttpParser`
✓ Middleware de autenticação Digest conforme RFC 7616 com múltiplos algoritmos — `aiohttp/client_middleware_digest_auth.py` · `DigestAuthChallenge`
✓ Hierarquia de exceções de cliente HTTP (conexão, SSL, payload, timeout) — `aiohttp/client_exceptions.py` · `ClientConnectorError`
✓ Helpers internos de parsing de cookies RFC 6265 com limites de segurança (máx. 50 cookies por resposta) — `aiohttp/_cookie_helpers.py` · `parse_cookie_header`
✓ Abstrações ABC para roteador, resolver DNS, cookie jar e stream writer do servidor web — `aiohttp/abc.py` · `AbstractCookieJar`
✓ Protocolo base asyncio com controle de fluxo de leitura/escrita e drain — `aiohttp/base_protocol.py` · `BaseProtocol`

### apache/superset — descartar

- Código: 12234 arquivos, 122 KB; linguagens: py 1795 arq., ts 1594 arq., tsx 1168 arq., sh 50 arq., js 38 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria uma aplicação Flask WSGI com middlewares de prefixo e inicialização via AppInitializer, nada relacionado a agentes — `superset/app.py` · `create_app`
✓ SDK embutido que incorpora dashboards do Superset em iframes com guest tokens via MessageChannel — `superset-embedded-sdk/src/index.ts` · `embedDashboard`
✓ Servidor WebSocket Node com autenticação JWT, Redis Pub/Sub e roteamento por canais para atualizações de dashboard — `superset-websocket/src/index.ts` · `SocketInstance`
✓ CLI em Click que carrega subcomandos dinamicamente e sincroniza permissões do Flask AppBuilder — `superset/cli/main.py` · `superset`
✓ Diagnóstico de capacidades de bancos SQL (time grains, impersonation, limit method) para gerar matriz de compatibilidade — `superset/db_engine_specs/lib.py` · `diagnose`
✓ Suíte de CI ampla, mas só para lint/testes do próprio BI, sem runtime de execução de código de agentes — `.github/workflows/superset-frontend.yml` · `superset-frontend`

### asgeirtj/system_prompts_leaks — descartar

- Código: 2283 arquivos, 300 KB; linguagens: py 91 arq., mjs 25 arq., js 9 arq., jsx 6 arq., sh 1 arq.; licença detectada: LICENSE:  Creative Commons Legal Code (modelo: Creative Commons (LICENSE no repositório))
- Serve ao zylos: nada como código. No máximo leitura de referência dos prompts vazados do Claude Code para inspirar itens já planejados (F37, F34.19), mas não há mecanismo implementável aqui.
- Já no plano: F37 (37.2, 37.13, 37.12) e F34.19 já cobrem as ideias observáveis dos prompts; não há item novo a extrair

✓ A esmagadora maioria da árvore é documentação markdown de prompts e skills vazados (SKILL.md, agent md), não código — `Anthropic/claude-code/agents/general-purpose.md` · `general-purpose`
✓ O código JS/JSX presente é scaffolding de componentes de interface para o produto de design (frames de dispositivo, janela de navegador), não infraestrutura de agentes — `Anthropic/claude-design/starter-components/android-frame.jsx` · `AndroidDevice`
✓ Motor de animação de composição autoral para decks/páginas, sem relação com gateway de modelos, sandbox ou RAG — `Anthropic/claude-design/starter-components/animations-v3.jsx` · `CompositionStage`
✓ Web component de palco de slides com navegação por teclado e miniaturas, focado em apresentação HTML — `Anthropic/claude-design/starter-components/deck-stage.js` · `deck-stage`
✓ Componente de slot de imagem com persistência em sidecar JSON via window.omelette.writeFile, acoplado ao runtime 'omelette' do produto, não portável — `Anthropic/claude-design/starter-components/image-slot.js` · `image-slot`
✓ Scripts Python auxiliares de skill (validação de paleta, probes de migração), utilitários pontuais sem mecanismo de agente — `Anthropic/claude-code/skills/dataviz/scripts/validate_palette.py` · `validate_palette`
✗ Licença Creative Commons legal code, que restringe redistribuição de todo o conteúdo vazado — `LICENSE` · `LICENSE`

### astral-sh/ruff-vscode — descartar

- Código: 63 arquivos, 63 KB; linguagens: ts 12 arq., py 5 arq., js 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão que inicia o language server nativo do Ruff via cliente LSP do VS Code — `src/common/server.ts` · `createServer`
✓ Descoberta do binário ruff com fallback para executável empacotado — `src/common/server.ts` · `findRuffBinaryPath`
✓ Ativação da extensão com comandos de autofix, formatação e organizar imports — `src/extension.ts` · `activate`
✓ Fachadas para as APIs das extensões Python do VS Code — `src/common/python.ts` · `EnvironmentProvider`
✓ Execução de comandos LSP no editor ativo — `src/common/commands.ts` · `executeAutofix`
✓ Resolução de variáveis e leitura de configurações do workspace — `src/common/settings.ts` · `getWorkspaceSettings`
✓ Script Python empacotado que localiza o binário ruff no ambiente — `bundled/tool/find_ruff_binary_path.py` · `find_ruff_binary_path`

### binwiederhier/ntfy — descartar

- Código: 735 arquivos, 160 KB; linguagens: go 174 arq., js 35 arq., jsx 30 arq., sh 7 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com trechos GPLv2))
- Serve ao zylos: Nada essencial: é um serviço de notificações push (Go), não um harness de agentes. O zylos já tem canais (Telegram etc.) e SSE/eventos próprios no plano; o rate limiting por visitante e o drain do servidor já são cobertos pelos itens de gateway.
- Já no plano: F15.8/crates/zylos-channels (canais e aprovação fora do cockpit), 16.9 (eventos SSE), 16.7 (cotas por tenant em rate_limit.rs)

✓ Servidor HTTP principal com struct agregando stores de mensagens, anexos, web push, ban, limites e cluster — `server/server.go` · `Server`
✓ Rate limiting por visitante decidido por um serviço dedicado — `server/server.go` · `limiter`
✓ CLI construída sobre urfave/cli com flags de log e overrides por campo — `cmd/app.go` · `initLogFunc`
✓ Streams de assinatura de longa duração em JSON/SSE/WebSocket/raw usados pelo gerador de carga — `tools/loadtest/main.go` · `streamSubscription`
✓ Migração one-off de SQLite para PostgreSQL com verificação de versão de esquema — `tools/pgimport/main.go` · `execImport`
✓ Cliente S3 próprio com URL s3:// e operações put/get/rm/ls — `tools/s3cli/main.go` · `cmdPut`
✓ Encerramento coordenado com drain de streams e leitor de tail do banco — `server/server.go` · `stopOnce`

### brunocasotto/vanilla-js-chat — descartar

- Código: 34 arquivos, 9 KB; linguagens: js 15 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo é uma classe que renderiza um widget de chat e dispara callbacks de mensagem, sem conexão com modelos ou agentes — `src/index.js` · `VanillaJsChatCore`
✓ Renderização manual de elementos a partir de objetos vDOM no navegador — `src/render/dom-core/index.js` · `createElement`
✓ Handler de DOM que monta o chat e insere mensagens recursivamente — `src/render/dom-handler/index.js` · `renderElement`
✓ Definições de vDOM puros (header, corpo, controlador, mensagem) apenas como objetos de layout — `src/render/vdoms/index.js` · `createMessageVdom`
✓ Tratamento de erros limitado a lançar strings de validação de parâmetros de UI — `src/error-handler/index.js` · `throwWrapperIdError`
✓ Build de biblioteca front-end com webpack (commonjs2 e window), sem servidor — `webpack/config.js` · `buildConfigs`
✗ Entrada única importando SCSS e módulos de render, confirmado como pacote de UI — `package.json` · `entry`

### charlykeleb/socialmedia-app — descartar

- Código: 166 arquivos, 35 KB; linguagens: dart 73 arq., swift 1 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App Flutter iniciado com Firebase Auth e roteamento entre Landing e TabScreen conforme estado de login — `lib/main.dart` · `MyApp`
✓ Chat em tempo real com StreamBuilder sobre coleção de mensagens do Firestore e indicador de 'digitando' — `lib/chats/conversation.dart` · `_ConversationState`
✓ Listagem de chats recentes via consulta Firestore com arrayContains no uid do usuário — `lib/chats/recent_chats.dart` · `userChatsStream`
✓ Bolha de chat renderizada por pacote flutter_chat_bubble com suporte a texto e imagem — `lib/components/chat_bubble.dart` · `ChatBubbleWidget`
✓ Item de lista de chats com contador de mensagens não lidas baseado no campo 'reads' do documento — `lib/components/chat_item.dart` · `buildCounter`
✓ FAB com bottom sheet para escolher entre criar post ou adicionar story — `lib/components/fab_container.dart` · `chooseUpload`
✗ Serviços de domínio (auth, chat, post, user, status) como camada de acesso ao Firebase — `lib/services/services.dart` · `services`

### composio-community/open-dot — descartar

- Código: 104 arquivos, 106 KB; linguagens: ts 46 arq., tsx 31 arq., mjs 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licenca)
- Serve ao zylos: Nada diretamente: e TypeScript, nao Rust, e sem licenca nao pode ser copiado. Como referencia de UX, o fluxo de cartao com 'sempre permitir' virando regra lembrada equivale ao item 15.5 do plano.
- Já no plano: 15.5 (regras lembradas), F17 (escada de executores cloud/docker/local), F20 (daemon/servico), 32.7 (agenda), F31 (coordenador/canais)

✓ Laco de execucao por agente com inbox, batch de mensagens e MAX_STEPS de 60 chamadas por turno — `src/server/agent/runtime.ts` · `pump`
✓ Aprovacao de cartao com escolhas approve/deny/always/answer; 'always' grava regra de permissao persistente — `src/server/agent/runtime.ts` · `resolveCard`
✓ Camada de 'computador do agente' com tres modos cloud (E2B), docker e local, escolhidos por disponibilidade — `src/server/computer/index.ts` · `defaultMode`
✓ Canais multiagente onde @mencao seleciona quais dots respondem e o lead atende por padrao — `src/server/agent/runtime.ts` · `sendToChannel`
✓ Rotinas agendadas por cron que disparam o agente em conversa propria — `src/server/agent/runtime.ts` · `runRoutine`
✓ Shell desktop Electron que espawna o servidor Next standalone com ELECTRON_RUN_AS_NODE e mantem o servidor vivo ao fechar a janela — `electron/main.mjs` · `startServer`
✓ Takeover do computador do agente pelo usuario (stream noVNC na nuvem, navegador local) com pausa e devolucao — `src/server/computer/index.ts` · `takeOver`

### cordiverse/cordis — descartar

- Código: 294 arquivos, 104 KB; linguagens: ts 82 arq., mjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de contexto/plugin em TypeScript com registro de serviços, fibras e eventos, sem qualquer conceito de agente de IA — `packages/core/src/context.ts` · `Context`
✓ CLI que define comandos e parser de argumentos para o framework (comando 'run [url]' que inicia a aplicação), não um agente — `packages/cli/src/index.ts` · `Cli`
✓ CLI do aplicativo que faz fork de um worker como daemon com heartbeat e auto-restart, sem função de agente — `packages/cli-cordis/src/index.ts` · `createWorker`
✓ Hot module replacement em tempo de execução sobre o loader interno do Node, irrelevante para agentes — `packages/hmr/src/index.ts` · `Hmr`
✓ Camada HTTP com proxies, decoders e SSE via undici — cliente HTTP genérico, não gateway de modelos — `packages/http/src/index.ts` · `Http`
✓ Carregamento/escrita de arquivos de configuração YAML/JSON com patch e journal — não é memória/RAG — `packages/include/src/index.ts` · `ConfigFileError`
✓ Scaffolding de projetos a partir de templates do npm com yarn — `packages/create/src/index.ts` · `Scaffold`

### d-kimuson/claude-code-viewer — descartar

- Código: 792 arquivos, 7 KB; linguagens: ts 297 arq., tsx 126 arq., sh 14 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código TypeScript de uma UI web dedicada a visualizar sessões do Claude Code, sem partes em Rust nem mecanismos de gateway/agentes que o zylos possa absorver. No máximo serve de referência de UX para rastros de sessão, já coberto pelo F23.9 e pela paridade do F37 (37.14).
- Já no plano: F23 (23.9 rastro visual), F37 (37.14, 37.17); itens F34.2 sobre rastro

✓ Servidor CLI em Node com opções de porta, senha de autenticação e modo API-only, iniciando o servidor via startServer — `src/server/main.ts` · `startServer`
✓ Backend HTTP construído sobre o framework Hono com userConfig injetado no contexto — `src/server/hono/app.ts` · `honoApp`
✓ Front-end SPA React com TanStack Router e service worker PWA registrados na inicialização — `src/web/main.tsx` · `registerSW`
✓ Esquema Zod que faz union de 17 tipos de entrada de conversa (usuário, assistente, resumo, modo de permissão, fila etc.) lidos dos .jsonl do Claude Code — `src/lib/conversation-schema/index.ts` · `ConversationSchema`
✓ Extração de chamadas de ferramenta e arquivos editados a partir das entradas de sessão para o visualizador — `src/lib/file-viewer/index.ts` · `extractToolCalls`
✓ Parser de intensidade de cores ANSI para renderizar a saída de terminal das sessões — `src/lib/ansi/parseAnsiIntensity.ts` · `parseAnsiIntensity`
✓ Agregação do estado de tarefas (TaskItem/TaskStates) a partir de inputs de criação/atualização tipados — `src/lib/task-viewer/index.ts` · `computeTaskStates`
✓ i18n com Lingui para ja/en/zh_CN com carregamento tardio das mensagens por locale — `src/lib/i18n/index.ts` · `activateLocale`

### danielblando/cortex — descartar

- Código: 10763 arquivos, 58 KB; linguagens: go 565 arq., sh 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada de um servidor de métricas Prometheus-like, com módulos de tracing e ring, sem qualquer agente de IA — `cmd/cortex/main.go` · `LoadConfig`
✓ Motor de consulta PromQL com fallback entre engines Prometheus e Thanos — `pkg/engine/engine.go` · `NewInstantQuery`
✓ Store-gateway com sharding por hash ring para blocos TSDB — `pkg/storegateway/gateway.go` · `NewStoreGateway`
✓ Proxy de comparação de respostas de API de leitura (query-tee) — `cmd/query-tee/main.go` · `cortexReadRoutes`
✓ Ferramenta de migração de metadados de blocos Thanos para Cortex — `cmd/thanosconvert/main.go` · `NewThanosBlockConverter`
✓ Exportador de testes de corretude de dados de séries temporais — `cmd/test-exporter/main.go` · `NewRunner`
✓ Proxy que injeta o cabeçalho de tenant X-Scope-OrgID em requisições — `tools/auth-injector/main.go` · `injectAuthHeader`
✓ Gerador de documentação/esquema JSON a partir das structs de configuração — `tools/doc-generator/main.go` · `generateJSONSchemaMain`

### ge-limin/ai-native-engineering-manifesto — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution 4.0 International  (modelo: Attribution 4.0 International (CC BY 4.0))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 35 arquivos e nenhuma linguagem de código (bytes de código: nenhuma) — `readme.md` · `readme`
✓ Licença de atribuição (CC BY 4.0) cobrindo o texto — `LICENSE` · `Attribution 4.0 International`
✗ Conteúdo é documentação em capítulos Markdown, como o capítulo sobre loop teste-código — `chapters/02-test-code-loop.md` · `test-code-loop`
✗ Capítulo sobre ferramentas e seleção de contexto, só texto — `chapters/04-tools-and-context-selection.md` · `tools-and-context-selection`
✗ Capítulo sobre SSOT como princípio raiz, apenas prosa metodológica — `chapters/14-ssot-as-the-root-principle.md` · `ssot-as-the-root-principle`
✗ Espelho completo dos capítulos em chinês, dobrando docs sem código — `chapters-zh/15-ssot-nine-layer-pyramid-model-zh.md` · `ssot-nine-layer-pyramid-model-zh`
✗ Único artefato não-texto é uma imagem de capa social — `assets/social-preview.png` · `social-preview`
✗ Sem trecho de código central: a seção de trechos retorna vazio — `readme.md` · `nenhum arquivo de código encontrado`

### hassanmsthf11/unlimited-claude-ai — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 5 arquivos e nenhum arquivo de código-fonte (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Único artefato funcional é um arquivo HTML de demonstração, não um projeto Rust — `unlimited claude/Claude.html` · `Claude.html`
✗ Script de servidor em batch do Windows, não código de agente — `unlimited claude/run_server.bat` · `run_server.bat`
✗ Apenas uma imagem de demonstração, sem implementação — `demo.gif` · `demo.gif`
✗ Licença MIT presente, mas sem código a que se aplicar — `LICENSE` · `LICENSE`

### ionic-team/capacitor — descartar

- Código: 560 arquivos, 36 KB; linguagens: ts 89 arq., java 68 arq., swift 60 arq., h 28 arq., mjs 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime JS que registra plugins e roteia chamadas para implementações web ou nativas via Proxy — `core/src/runtime.ts` · `registerPlugin`
✓ Ponte nativa Android com despacho de chamadas de plugin e resultados — `android/capacitor/src/main/java/com/getcapacitor/MessageHandler.java` · `PluginResult`
✓ CLI em TypeScript com comandos add/sync/copy/run para plataformas iOS e Android — `cli/src/index.ts` · `runProgram`
✓ Deploy de APK em dispositivo/emulador invocando gradle e native-run — `cli/src/android/run.ts` · `runAndroid`
✓ Build e deploy iOS via xcodebuild — `cli/src/ios/run.ts` · `runIOS`
✓ Heurística que classifica se uma invocação foi feita por humano, CI ou agente de código (telemetria) — `cli/src/run-context/index.ts` · `detectRunContext`
✓ Template e shell nativo para empacotar web app em WebView local — `android/capacitor/src/main/java/com/getcapacitor/WebViewLocalServer.java` · `WebViewLocalServer`

### wasp-lang/open-saas — descartar

- Código: 704 arquivos, 18 KB; linguagens: ts 91 arq., tsx 78 arq., sh 5 arq., mjs 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Template de app SaaS com roteamento, navbar e banner de cookies em React, nada de agentes — `template/app/src/client/App.tsx` · `App`
✓ Boilerplate de pagamentos Stripe com webhook de assinatura — `template/app/src/payment/stripe/webhook.ts` · `webhook`
✓ Blog institucional em Astro/Starlight, só documentação e marketing — `opensaas-sh/blog/astro.config.mjs` · `defineConfig`
✓ Ferramenta interna de diff/patch para manter o template derivado em sincronia, shell script — `tools/dope.sh` · `recreate_diff_dir`
✓ Config de lint TS/React do repositório, infraestrutura comum de dev — `eslint.config.js` · `tseslint`
✗ Seeds de banco para demo do admin, não mecanismo de execução de código — `template/app/src/server/scripts/dbSeeds.ts` · `dbSeeds`

### xhtoken/spark-x2.5 — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ FAQ e SECURITY.md são documentos, não módulos executáveis — `FAQ.md` · `FAQ`
✗ A árvore contém apenas Markdown, LICENSE, .gitignore e SVGs de benchmark; nenhum arquivo de código-fonte — `README.md` · `README`
✗ Relatório de tamanho indica zero bytes de código e nenhuma linguagem de programação detectada — `LICENSE` · `Apache-2.0`
✗ Arquivos de assets são apenas gráficos SVG de benchmarks e inferência na borda, não implementação — `assets/benchmark_spark26_4b.svg` · `benchmark_spark26_4b`

### _private/browser — indisponível

repositório inexistente ou privado

### account/settings — indisponível

repositório inexistente ou privado

### advisories/ghsa-2mjp-6q6p-2qxm — indisponível

repositório inexistente ou privado

### agromarket-labs/farmtrust — indisponível

repositório inexistente ou privado

### ai/atlas-method — indisponível

repositório inexistente ou privado

### ai/fireworks-tech-graph — indisponível

repositório inexistente ou privado

### ai/onebrain — indisponível

repositório inexistente ou privado

### alishahryar1/free-claud — indisponível

repositório inexistente ou privado

### andresmrm/968e1e6d26ca6b328a61 — indisponível

repositório inexistente ou privado

### anthropics/octo — indisponível

repositório inexistente ou privado

### asu-cse478-f2025/homework-2-kaus0311 — indisponível

repositório inexistente ou privado

### avila/librechat — indisponível

repositório inexistente ou privado

### axoviq-ai/synthado — indisponível

repositório inexistente ou privado

### babygoton/workdaddy — indisponível

repositório inexistente ou privado

### browseruse/browser-use — indisponível

repositório inexistente ou privado

### changtimwu/48a6daaa6d8343174a5b8a2eab60a70d — indisponível

repositório inexistente ou privado

### cobusgreyling/loop — indisponível

repositório inexistente ou privado

### conradcaffier03/ef914685fc9d7da91b6591947fa1ddb2 — indisponível

repositório inexistente ou privado

### contact/report-abuse — indisponível

repositório inexistente ou privado

### crty/databasement — indisponível

repositório inexistente ou privado

### zoom/oauth-sample-app — indisponível

repositório inexistente ou privado

### zoom/videosdk-windows-rawdata-sample — indisponível

repositório inexistente ou privado

### zoom/videosdk-workshop — indisponível

repositório inexistente ou privado

### zoom/zcc-zoom-app-advanced-sample — indisponível

repositório inexistente ou privado

### zoom/zoom-team-chat-shortcut-sample — indisponível

repositório inexistente ou privado

### zoom/zoom-webhook-verification-headers — indisponível

repositório inexistente ou privado
