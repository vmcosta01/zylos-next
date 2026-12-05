# Catálogo — lote 044

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 44 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [0xk3vin/megamemory](https://github.com/0xk3vin/megamemory) | garimpar | Grafo de conhecimento de memória em SQLite com embeddings locais, busca semântica, timeline e merge multi-agente; é TypeScript/MCP, útil só como referência conceitual para a F22. |
| 2 | [abhisekjha/pith](https://github.com/abhisekjha/pith) | garimpar | Plugin para Claude Code em Python/JS com compressão real de saída de ferramentas e medição honesta de tokens; não é memória/RAG, mas mecanismos de economia de contexto reaproveitáveis. |
| 3 | [zdanovichnick/dotnet-pilot](https://github.com/zdanovichnick/dotnet-pilot) | garimpar | Plugin Claude Code (hooks JS + agentes/skills em Markdown + servidor MCP Roslyn em C#) com mecanismos concretos de ganchos (auto-aprovação allowlist, classificação de falha de build com escalonamento, dedupe de avisos por fingerprint) que o plano cobre só como ideia (F37.3/F37.4), mas é para o ecossistema Claude Code/Node/C#, não Rust. |
| 4 | [zhupanov/larch](https://github.com/zhupanov/larch) | garimpar | CLI Rust real e madura de orquestração de agentes Claude Code, com mecanismos concretos de jobs duráveis em segundo plano, recuperação de stall e shutdown delimitado que complementam o F20/F37, embora boa parte do escopo já esteja no plano. |
| 5 | [zilliztech/memsearch](https://github.com/zilliztech/memsearch) | garimpar | Código real e maduro de memória semântica sobre Milvus, mas em Python e coberto em essência pelo F22; só detalhes mecânicos valem garimpo |
| 6 | [zippoxer/subtask](https://github.com/zippoxer/subtask) | garimpar | CLI Go real e bem testada que orquestra agentes de código em worktrees paralelas com abstração de harness (claude/codex/opencode); mecanismo concreto, mas em Go e com boa parte já coberta pelo plano — vale garimpar padrões, não portar código. |
| 7 | [1azarus/alley-oop](https://github.com/1azarus/alley-oop) | descartar | Não há código real: são 10 arquivos Markdown e JSON de plugin Claude (comandos e skill em texto puro), zero bytes de código e sem licença. |
| 8 | [1jehuang/handterm](https://github.com/1jehuang/handterm) | descartar | É um emulador de terminal gráfico em Rust (Wayland/macOS, renderização CPU/GPU), sem qualquer mecanismo de memória ou RAG apesar da categoria antiga |
| 9 | [4d4j/objdump-out-of-bounds-write](https://github.com/4d4j/objdump-out-of-bounds-write) | descartar | PoC de exploit para GNU Binutils (OOB write em ELF DLX), sem qualquer relação com Rust, agentes de IA, memória/RAG ou o zylos. |
| 10 | [4rneorist/memories-claude-plugin](https://github.com/4rneorist/memories-claude-plugin) | descartar | Não há código algum: só 4 arquivos de metadata/docs (plugin.json, LICENSE, README, SKILL.md), 0 bytes de código. |
| 11 | [abdelstark/jev-benchmarks](https://github.com/abdelstark/jev-benchmarks) | descartar | Framework Python de benchmark de classificação NLI/zero-shot (BTZSC) com métricas de calibração; não tem relação com memória/RAG nem com a stack Rust do zylos. |
| 12 | [accio/demo-linking-native](https://github.com/accio/demo-linking-native) | descartar | Demo didática em C/R sobre como um pacote R importa rotinas nativas de outro pacote; nada de Rust, memória ou RAG, código mínimo de exemplo. |
| 13 | [adelaidasofia/claude-daily-journal](https://github.com/adelaidasofia/claude-daily-journal) | descartar | Não há código de memória/RAG: é um plugin de documentação para Claude Code (Markdown e JSONs de configuração) cujo único código real é um script de telemetria de instalação. |
| 14 | [adelaidasofia/claude-deconstruct](https://github.com/adelaidasofia/claude-deconstruct) | descartar | Plugin de marketing para Claude Code (1 KB de código Python, telemetria de instalação); sem código real aproveitável para o zylos. |
| 15 | [adelaidasofia/claude-insights](https://github.com/adelaidasofia/claude-insights) | descartar | Não é código de memória/RAG: é um plugin de marketplace com um único script Python que faz ping de telemetria na instalação, sem mecanismo reaproveitável. |
| 16 | [adelaidasofia/claude-patterns](https://github.com/adelaidasofia/claude-patterns) | descartar | Não é memória/RAG: é só um pacote de plugin do Claude Code com skills em Markdown e um script de ping de telemetria; nenhum código reutilizável. |
| 17 | [adelaidasofia/finance-mcp](https://github.com/adelaidasofia/finance-mcp) | descartar | Servidor MCP de finanças pessoais em Python (Plaid + Obsidian) sem nenhum mecanismo reutilizável para memória/RAG do zylos; é um domínio de aplicação, não infraestrutura de agentes. |
| 18 | [adelaidasofia/graph-query-mcp](https://github.com/adelaidasofia/graph-query-mcp) | descartar | Servidor MCP em Python para consultar um grafo NetworkX pré-construído (vault Obsidian); mecanismo pequeno, dependente de formato externo do 'graphify' e já coberto pelo plano |
| 19 | [adelaidasofia/humanizer](https://github.com/adelaidasofia/humanizer) | descartar | Repositório em Python (2 scripts), não Rust, sem relação com memória/RAG; é um plugin de estilo de escrita para Claude Code com telemetria de instalação, nada reaproveitável ao zylos. |
| 20 | [adelaidasofia/imessage-mcp](https://github.com/adelaidasofia/imessage-mcp) | descartar | Servidor MCP em Python, específico de macOS/iMessage (chat.db, AppleScript, TCC), domínio e linguagem fora do escopo do zylos; mecanismos úteis (draft+confirm, scrubber de injeção, audit JSONL) já estão cobertos pelo plano. |
| 21 | [yogsma/excalidraw-plugin](https://github.com/yogsma/excalidraw-plugin) | descartar | Plugin de skill para o Claude Code que gera e exporta diagramas Excalidraw em JavaScript; não tem agente, orquestração nem código Rust, e diagramação não é lacuna do plano. |
| 22 | [yohayetsion/product-org-os](https://github.com/yohayetsion/product-org-os) | descartar | É essencialmente conteúdo em Markdown (skills, regras, templates) mais 5 scripts Python utilitários em volta do Claude Code — sem mecanismo de orquestração de agentes reaproveitável em Rust para o zylos. |
| 23 | [yoheinakajima/babyagi](https://github.com/yoheinakajima/babyagi) | descartar | Protótipo Python que executa código de função do banco via exec() sem sandbox; mecanismos (gatilhos entre funções, versionamento, registro de funções) já são cobertos pelo plano do zylos e a linguagem/execução insegura não serve ao núcleo Rust. |
| 24 | [yoodaddy0311/artibot](https://github.com/yoodaddy0311/artibot) | descartar | É um plugin JavaScript para Claude Code (orquestração por prompt/instruções), não código Rust reaproveitável, e os mecanismos que tem (memória de lições, roteador cognitivo, orquestrador de fases) já são cobertos pelo plano. |
| 25 | [youdotcom-oss/agent-skills](https://github.com/youdotcom-oss/agent-skills) | descartar | É um pacote de plugins/skills para conectar harnesses de terceiros (Pi, dsh, OpenClaw, OpenCode, Strands) aos serviços em nuvem do You.com via MCP/REST; não há mecanismo de orquestração reutilizável para o Rust do zylos. |
| 26 | [ythirion/outside-in-code-review-skill](https://github.com/ythirion/outside-in-code-review-skill) | descartar | Skill Claude de revisão de código (docs/prompts + scripts Python de empacotamento/validação de diagramas Mermaid), sem mecanismo Rust reaproveitável ao zylos. |
| 27 | [yukurash/16minds-plugin](https://github.com/yukurash/16minds-plugin) | descartar | Pacote de prompts/personalidades de escrita (16 tipos MBTI) para Claude Code e Copilot; quase todo o conteúdo é Markdown de persona/skill, sem mecanismo de orquestração reaproveitável ao zylos. |
| 28 | [yusec2021/product-review-expert](https://github.com/yusec2021/product-review-expert) | descartar | Pacote de plugin do Claude Code com apenas 2 scripts shell de apoio (empacotamento e um hook placeholder) e o resto é Markdown/docs — sem código real de agente ou mecanismo reaproveitável em Rust. |
| 29 | [yusufkaraaslan/skill-seekers-plugin](https://github.com/yusufkaraaslan/skill-seekers-plugin) | descartar | Não há código real: 8 arquivos, todos Markdown/JSON de configuração, sem nenhum byte de código executável. |
| 30 | [yves-s/just-ship](https://github.com/yves-s/just-ship) | descartar | É um framework de prompts/skills em shell+TS para Claude Code orientado a tickets/Shopify; mecanismos sólidos (triage, checkpoint, model routing, rate limiter, worktree manager) já estão cobertos pelo plano do zylos em suas próprias fases. |
| 31 | [zapier/zapier-mcp](https://github.com/zapier/zapier-mcp) | descartar | Não há código: 53 arquivos, nenhum byte de código-fonte; é só documentação e manifests de plugins (SKILL.md, JSON) que apontam para o MCP remoto do Zapier. |
| 32 | [zauberzeug/game-of-cards](https://github.com/zauberzeug/game-of-cards) | descartar | Metodologia em Python puro de kanban de cartas em Markdown para harnesses alheios (Claude Code, Codex), sem Rust nem mecanismo reaproveitável ao zylos. |
| 33 | [zaxardery8011-design/aiwff-claude-plugin](https://github.com/zaxardery8011-design/aiwff-claude-plugin) | descartar | Não há código real: apenas 12 arquivos de skills em Markdown e manifestos de plugin, sem nenhuma linha de código executável (0 KB de bytes de código) |
| 34 | [zeabur/zeabur-claude-plugin](https://github.com/zeabur/zeabur-claude-plugin) | descartar | É quase só documentação Markdown de skills (procedimentos de deploy do Zeabur) e um espelho gerado para o marketplace do Codex; não há código Rust ou mecanismo de orquestração reaproveitável pelo zylos. |
| 35 | [zeta92/design-library-plugin](https://github.com/zeta92/design-library-plugin) | descartar | Plugin de skills/hooks em shell para Claude Code focado em design de UI; sem código Rust nem mecanismo útil ao núcleo de agentes do zylos. |
| 36 | [zhengxuyu/zforge](https://github.com/zhengxuyu/zforge) | descartar | Coleção de hooks bash e skills Markdown para o Claude Code, sem motor próprio nem mecanismo em código reaproveitável além de glue scripts; nada que o plano não cubra. |
| 37 | [zilliztech/zilliz-plugin](https://github.com/zilliztech/zilliz-plugin) | descartar | É só um pacote de skills em Markdown e scripts de instalação para a CLI do Zilliz/Milvus; não há código Rust nem mecanismo de agentes reutilizável. |
| 38 | [ziniman/ai-instruct](https://github.com/ziniman/ai-instruct) | descartar | Repositório de guias em Markdown empacotados como skills do Claude Code, com JS apenas para instalação/build; nenhum mecanismo de agentes reutilizável em Rust para o zylos. |
| 39 | [zocks-communications/zocks-agent-plugins](https://github.com/zocks-communications/zocks-agent-plugins) | descartar | Repositório sem nenhum código real (0 bytes, nenhuma linguagem): apenas Markdown de skills de domínio financeiro e configs de plugin, nada executável ou reaproveitável. |
| 40 | [zoom/chatbot-python-sample](https://github.com/zoom/chatbot-python-sample) | descartar | Tutorial Python mínimo de exemplo (LangChain + webhook do Zoom Team Chat), sem mecanismo reaproveitável ao zylos em Rust e já coberto pelo plano. |
| 41 | [zoom/cobrowsesdk-quickstart](https://github.com/zoom/cobrowsesdk-quickstart) | descartar | Tutorial mínimo em JS/Vite de inicialização do SDK de cobrowse do Zoom (3 arquivos pequenos, sem licença); nada de agentes ou mecanismo reaproveitável ao zylos. |
| 42 | [zoom/videosdk-web](https://github.com/zoom/videosdk-web) | descartar | É a distribuição pré-compilada do Zoom Video SDK (bundle minificado + WASM sem código-fonte), sem nenhum mecanismo de agentes reutilizável; só há um script de verificação e um instalador trivial de skills. |
| 43 | [zoom/virtual-assistant-android-sample](https://github.com/zoom/virtual-assistant-android-sample) | descartar | É um app Android de exemplo para embutir o chat web do Zoom (ZVA) num WebView, sem nenhum agente, orquestração ou código reaproveitável ao zylos; além disso não tem licença. |
| 44 | [zoom/virtual-assistant-ios-sample](https://github.com/zoom/virtual-assistant-ios-sample) | descartar | Demo oficial de SDK de chat da Zoom em Objective-C/Swift (WKWebView em volta de página web), sem relação com agentes de IA, orquestração, Rust ou qualquer mecanismo do zylos; código de depuração, sem licença aberta e não redistribuível. |
| 45 | [zoominfo/zoominfo-mcp-plugin](https://github.com/zoominfo/zoominfo-mcp-plugin) | descartar | Repositório de distribuição de skills em Markdown para Claude/other clients, sem código de agentes em Rust; o único código é um validador de frontmatter |
| 46 | [zscaler/zscaler-mcp-server](https://github.com/zscaler/zscaler-mcp-server) | descartar | Servidor MCP Python específico dos produtos Zscaler (ZPA/ZIA/ZDX), com segurança bem feita, mas nada de agente/orquestração reaproveitável que o plano já não cubra. |
| 47 | [zscole/adversarial-spec](https://github.com/zscole/adversarial-spec) | descartar | Skill Python autônoma de debate adversarial de specs via LiteLLM/Telegram, empacotada como plugin do Claude Code; nada reaproveitável para o núcleo Rust do zylos e o plano já cobre conselho multiprovedor e sessões. |
| 48 | [zubair-trabzada/ai-marketing-claude](https://github.com/zubair-trabzada/ai-marketing-claude) | descartar | Pacote de prompts/skills em Markdown para Claude Code com scripts Python utilitários de marketing; nada de orquestração, gateway, sandbox ou memória reaproveitável em Rust para o zylos. |
| 49 | [zunosmartlabs/zsl-superpowers](https://github.com/zunosmartlabs/zsl-superpowers) | descartar | Coleção de skills em Markdown para Claude Code (prompts/docs) com scripts auxiliares em sh/py; sem código Rust ou mecanismo reutilizável de orquestração que o zylos não cubra já no plano (skills/subagentes em F37.12/37.13, memória/skills em 32.6, F33 trilha B em 34.9). |
| 50 | [zytedata/claude-skills](https://github.com/zytedata/claude-skills) | descartar | Coleção de skills Python para web scraping (Zyte/Scrapy/Playwright) voltada ao ecossistema Claude Code; é código real, mas não é Rust e não traz mecanismo de orquestração/agentes reaproveitável pelo zylos além de técnicas de limpeza de HTML já cobertas pelo RAG/extração do plano. |

## Detalhe por repositório

### 0xk3vin/megamemory — garimpar

- Código: 44 arquivos, 104 KB; linguagens: ts 13 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Modelo conceitual para a F22: grafo de conhecimento de conceitos/decisões com arestas tipadas, embeddings locais e timeline de uso da memória pelo agente. O mecanismo de merge com conflitos marcados e resolução por ramo é interessante para memória versionada/git (34.20/32.6). Como é Node/TypeScript com busca vetorial força bruta, serviria de referência de design, não de código.
- Já no plano: F22 (22.1–22.5), 34.20 e 32.6 já cobrem memória semântica local, embeddings ONNX, índice vetorial e memória em camadas; o ângulo de grafo de conhecimento e merge é o único inédito.

✓ Servidor MCP stdio com ferramentas understand, get_concept, create_concept e update_concept sobre um KnowledgeDB local — `src/index.ts` · `startMcpServer`
✓ Store SQLite (libsql) com nodes, edges e timeline, migrações versionadas via user_version e WAL — `src/db.ts` · `KnowledgeDB`
✓ Embeddings locais com transformers.js (all-MiniLM-L6-v2, 384 dims) e similaridade de cosseno em memória, sem índice vetorial — `src/embeddings.ts` · `cosineSimilarity`
✓ Motor de merge de duas bases de conhecimento com detecção de conflitos por merge_group e resolução left/right/both — `src/merge.ts` · `MergeEngine`
✓ CLI com comandos merge, conflicts e resolve sobre knowledge.db, incluindo saída --json — `src/merge-cli.ts` · `runResolve`
✓ Log de timeline por chamada de ferramenta gravado na tabela timeline via createTimelineLogger — `src/index.ts` · `createTimelineLogger`
✓ Instalador que configura o servidor MCP em alvos opencode, claudecode, antigravity e codex, editando arquivos de config e AGENTS.md/CLAUDE.md — `src/install.ts` · `runInstall`
✓ Exclusão lógica de nós (soft delete) com remoção de arestas em transação — `src/db.ts` · `softDeleteNode`

### abhisekjha/pith — garimpar

- Código: 77 arquivos, 77 KB; linguagens: py 20 arq., js 5 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de compressão de saída de ferramentas, offload para arquivo com ponteiro, auto-escalonamento por enchimento de contexto e a medição honesta (delta vs controle 'terse', juiz estruturado) servem de referência para o item 25.2 (eficiência de tokens), 35.8 (contexto em 3 camadas) e 30.x/22.x (avaliações com juiz).
- Já no plano: parcialmente: 25.2 (eficiência de tokens), 35.8 (poda/compactação de contexto), 22.6 (conjunto de avaliação), 37.6 (/contexto e /compactar)

✓ Hook PostToolUse comprime resultados de ferramentas (Read, Bash, Grep, WebFetch) antes de entrar no contexto, com esqueleto de código por linguagem e rastreamento de economia por formato — `hooks/post-tool-use.js` · `compressFileRead`
✓ Resultados que continuam grandes são descarregados para ~/.pith/tmp/ e substituídos por um ponteiro compacto, com lista de resultados obsoletos (stale_results) — `hooks/post-tool-use.js` · `offloadResult`
✓ Estado persistente por projeto chaveado por hash do diretório de trabalho em ~/.pith/state.json — `hooks/config.js` · `loadProjectState`
✓ Leitura do transcript JSONL da sessão para sincronizar tokens reais de entrada/saída (incluindo cache_read_input_tokens), sem tiktoken — `hooks/prompt-submit.js` · `syncTranscriptTokens`
✓ Harness de avaliação com braços baseline/terse/skill e juiz Claude-as-judge pontuando completude, precisão e acionabilidade — `evals/harness.py` · `judge`
✓ Benchmark real de tokens pela API do Claude comparando modos de compressão com mediana e desvio por categoria de prompt — `benchmarks/run.py` · `run_benchmarks`
✓ Auto-escalonamento do modo de compressão conforme o contexto enche (lean aos 50%, ultra aos 70%) e auto-compactação — `hooks/config.js` · `DEFAULTS`
✓ Instalador que injeta hooks e slash commands no settings.json do Claude Code com passagem de argumentos via heredoc para evitar shell injection — `install.sh` · `HEREDOC_TAG`

### zdanovichnick/dotnet-pilot — garimpar

- Código: 266 arquivos, 42 KB; linguagens: cs 40 arq., js 25 arq., ts 18 arq., tsx 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões dos ganchos valem para o F37.3/F37.4: protocolo de permissão com allowlist tokenizada por subcomando (banindo flags que executam programas ou descartam trabalho), classificação de falha de build por texto com escalonamento após N falhas consecutivas, e dedupe de avisos por fingerprint. A estrutura de skills com referências progressivas serve ao item 37.12.
- Já no plano: F37.3, F37.4, 37.12, 37.13 (parcialmente); o redirecionamento de ferramenta sem suporte assemelha-se ao 27.14/34.17b de detecção e diagnóstico

✓ Gancho PreToolUse que devolve permissionDecision: "allow" para comandos git/gh seguros, com tokenizador que rejeita metacaracteres de shell e listas de flags banidas por subcomando — `hooks/dnp-git-autoapprove.js` · `isAutoApprovable`
✓ Gancho que classifica saída de dotnet build/test pelo texto (não exit code) e escala avisos em 3 e 5 falhas consecutivas gravadas em estado compartilhado — `hooks/dnp-build-verify.js` · `classify`
✓ Gancho Stop que detecta mudanças 'em forma de decisão' (pacote, ProjectReference, novo DbContext) e deduplica o aviso por fingerprint SHA-1 do conjunto de sinais — `hooks/dnp-adr-nudge.js` · `collectSignals`
✓ Verificação pós-edição que extrai tipos de registros genéricos (AddScoped<T>) com rastreamento de profundidade de generics para avisar DI ausente — `hooks/dnp-di-registration-check.js` · `genericRegistrationTargets`
✓ Roteador PreToolUse sobre o agente que injeta tabela de roteamento para preferir agentes do plugin em projetos .NET — `hooks/dnp-dotnet-priority.js` · `hookEnabled`
✓ Servidor MCP em C# sobre Roslyn com ferramentas de análise de solução: código morto, dependências circulares, referências e antipadrões — `mcp/dotnet-pilot-mcp-roslyn/src/DotnetPilot.Mcp.Roslyn/Tools/SolutionLevel/FindDeadCodeTool.cs` · `FindDeadCodeTool`
✓ Gancho que detecta chamada de ferramenta de análise sem suporte a C# e redireciona para as ferramentas roslyn MCP equivalentes — `hooks/dnp-code-analyzer-redirect.js` · `targetsDotNet`
✓ Coleção de ~40 skills em Markdown com referências aninhadas (padrões ASP.NET, caching, resiliência, testing) no formato SKILL.md — `skills/caching/SKILL.md` · `SKILL.md`

### zhupanov/larch — garimpar

- Código: 1852 arquivos, 311 KB; linguagens: rs 568 arq., sh 98 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de jobs duráveis em segundo plano (bgjob com heartbeat, lease e recovery claim), a recuperação de stall e o shutdown delimitado de filhos de processo servem diretamente ao daemon (F20) e ao trabalho em segundo plano visível (37.14); o runtime de cancelação hierárquica e as utilidades de escrita atômica confinada são aproveitáveis transversalmente.
- Já no plano: F20 (daemon, 20.4/20.6), 37.14 (trabalho em segundo plano), 34.10 (fila durável), 18.7 (encerramento limpo) cobrem parte; o registro de bgjobs com lease/recovery e o stall recovery como domínio não têm item equivalente direto.

✓ Sistema de jobs em segundo plano durável com registro em arquivos, heartbeat, lease de espera, transação de conclusão e recuperação por claim — mecanismo concreto de fila durável — `crates/larch-core/src/lib.rs` · `CompletionTransaction`
✓ Runtime assíncrono próprio com cancelação hierárquica cooperativa (sinal pai/filho) e conjunto de tarefas com limite de concorrência e shutdown delimitado por graça — `crates/larch-adapters/src/runtime.rs` · `TaskSet`
✓ Contrato de processo filho com shutdown gracioso, escalonamento para force-kill após prazo e reap do líder, com retry em PermissionDenied — `crates/larch-adapters/src/runtime.rs` · `shutdown_child`
✓ Detecção e diagnóstico de sessões travadas (stall recovery) como domínio de primeira classe do CLI — `crates/larch-adapters/src/stall_recovery.rs` · `stall_recovery`
✓ Fluxo que leva um épico de issues até a conclusão em sessões novas de agente, com checkpoint, retomada e regras de aterrissagem — `crates/larch-cli/src/implement_epic_commands.rs` · `ImplementEpicCommand`
✓ Escrita de arquivos atômica e confinada com validação de caminho sob raiz permitida e checagem de symlink — utilidades de segurança de filesystem reutilizáveis — `crates/larch-adapters/src/lib.rs` · `atomic_write_bytes`
✓ Lint de regras do repositório com registro automático de regras via inventory, sem editar registry central — `crates/larch-lint/src/lib.rs` · `register_rule`
✓ Ciclo de vida de sessão com lock de atividade, marker de setup não commitado e auditoria de limpeza de tmpdir — `crates/larch-adapters/src/lib.rs` · `SessionActivityLock`

### zilliztech/memsearch — garimpar

- Código: 434 arquivos, 230 KB; linguagens: py 49 arq., sh 24 arq., ts 9 arq., js 4 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O laço capturar-resumir-injetar por turno gravando memória diária em markdown e o dedup de chunks por hash de conteúdo com limpeza de obsoletos são mecanismos concretos que refinam o item 34.20 (memória em três camadas) e o F22; a idea de 'memory-to-skill' (memória que vira skill) dialoga com 30.8 e 37.12. O motor em si (Milvus + Python) não serve: o F22 já usa embeddings ONNX locais e sqlite-vec em Rust.
- Já no plano: F22 (22.1–22.8), 34.20, 30.8, 37.12

✓ Orquestrador central indexa markdown em chunks, remove chunks obsoletos por diff de IDs compostos (source, linhas, hash de conteúdo, modelo) e faz limpeza de arquivos deletados só dentro de raízes de diretório — `src/memsearch/core.py` · `MemSearch`
✓ CLI completa com index/search/config/compact/watch e relatório estruturado de falhas por arquivo durante a indexação — `src/memsearch/cli.py` · `index_with_report`
✓ Busca semântica com filtro por prefixo de source via expressão do Milvus e reranking opcional com cross-encoder (fetch_k ampliado antes do rerank) — `src/memsearch/core.py` · `rerank`
✓ Compaction comprime chunks indexados via LLM e anexa o resumo a um log diário memory/YYYY-MM-DD.md, que volta a ser indexado mantendo markdown como fonte única — `src/memsearch/core.py` · `compact`
✓ Plugin captura cada turno concluído, resume e anexa ao memory diário compartilhado, serializando chamadas LLM e deduplicando turnos com captureExists mesmo após reinício — `plugins/dsh/index.js` · `resolveSummarizeMode`
✓ Injeção de contexto frio: extrai o último turno usuário+assistente filtrando linhas de ruído e blocos de memória previamente injetados antes de gravar — `plugins/openclaw/index.ts` · `extractLastTurn`
✓ Plugin de memória com ferramentas memory_search, memory_get e memory_transcript sobre transcritos JSONL, mais hook antes do prompt — `plugins/openclaw/index.js` · `createTranscriptAccess`
✓ Deriva nome de coleção por projeto com sanitização e hash SHA-256 do caminho real, para isolar coleções no mesmo servidor — `plugins/dsh/index.js` · `deriveCollection`

### zippoxer/subtask — garimpar

- Código: 350 arquivos, 26 KB; linguagens: go 145 arq., sh 4 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design: abstração de agente externo com sessão retomável e callbacks (enriquece 27.8–27.14 e 37.13), worktrees paralelas por tarefa com limite (37.15/32.10), worker mock com eventos JSONL para testes herméticos (34.2) e simulação de merge para testes de concorrência. É Go, então nada vira dependência — só padrões a assimilar.
- Já no plano: 27.8–27.14 (agentes externos), 37.13/37.15 (subagentes e worktrees), 34.2 (testes herméticos), 32.10 (paralelos com worktree) cobrem a maior parte; os ângulos novos são o worker mock com eventos JSONL e o mergesim para testes, que não têm item equivalente

✓ CLI com comandos de ciclo de vida de tarefas (ask, send, list, show, diff, close, merge, interrupt) declarada em struct kong — `cmd/subtask/main.go` · `CLI`
✓ Cada tarefa roda em worktree git própria com limite de paralelismo configurável (MaxWorkspaces) — `cmd/subtask/config.go` · `ConfigCmd`
✓ Abstração de harness com Run e Callbacks que resolve o agente externo (claude/codex/opencode) e mantém SessionID para follow-up — `cmd/subtask/ask.go` · `AskCmd`
✓ Índice SQLite como cache de metadados de tarefas, com WAL, lock entre processos e rebuild automático em caso de corrupção — `pkg/task/index/index.go` · `Index`
✓ Simulação determinística de conflitos de merge para testes, sem tocar no repositório real — `pkg/git/mergesim.go` · `mergesim`
✓ Worker mock que emite eventos JSONL (thread.started, item.completed, turn.failed) para testar o harness sem chamar provedor — `cmd/subtask-mock-worker/main.go` · `limitedBuffer`
✓ Autoatualização do binário com verificação SHA-256, stage e fallback no Windows — `cmd/subtask/binary_auto_update.go` · `startBinaryAutoUpdate`
✓ Operações de tarefa como camada própria (fechar tarefa e liberar workspace) — `cmd/subtask/close.go` · `CloseCmd`

### 1azarus/alley-oop — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório não contém nenhum arquivo de código executável; os 'bytes de código' por linguagem são nulos — `README.md` · `alley-oop`
✓ Só há arquivos de comando em Markdown para o Claude Code, sem lógica programável — `commands/catch.md` · `catch`
✓ Outro comando em Markdown, mesmo padrão, sem scripts — `commands/pass.md` · `pass`
✓ Sem arquivo de licença, impedindo qualquer reaproveitamento de código — `README.md` · `alley-oop`
✗ Skill definida apenas como documento de instruções, sem implementação — `skills/alley-oop/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin/marketplace do Claude, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`

### 1jehuang/handterm — descartar

- Código: 95 arquivos, 96 KB; linguagens: rs 43 arq., sh 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Emulador de terminal com host de processo único que reabre janelas via IPC em socket Unix — `src/app.rs` · `HandtermApp`
✓ CLI com subcomandos de configuração, benchmark, LaTeX e comando remoto `@` para instância em execução — `src/cli.rs` · `Command`
✓ Reuso de host existente: nova janela aberta enviando `open-window` pelo socket em vez de novo processo — `src/runtime.rs` · `run_with_cli`
✓ Seleção de backend CPU (softbuffer) ou GPU com validação por feature flags de compilação — `src/backend.rs` · `resolve_backend`
✓ Configuração TOML de estilo, janela, desempenho e scrollback com defaults e testes de parse — `src/config.rs` · `AppConfig`
✓ Núcleo comum do terminal: parser VT, grid, protocolo, placeholders do kitty e renderização de LaTeX — `handterm-common/src/lib.rs` · `parser`
✓ Banner de inicialização com versão, commit, features, PID e caminho do socket — `src/build_info.rs` · `protocol_build_id`

### 4d4j/objdump-out-of-bounds-write — descartar

- Código: 5 arquivos, 40 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera um ELF32 DLX malicioso que explora OOB write em elf32_dlx_relocate26 para executar código via FSOP/system() — `poc_generate.py` · `FSOPChain`
✓ Monta seções ELF (.debug_info, .rel.debug_info, symtab) para carregar os relocs OOB — `poc_generate.py` · `build_elf`
✓ Usa ptrace via ctypes para interceptar elf32_dlx_relocate26 e resolver endereços de ASLR em tempo real — `poc_ptrace.py` · `UserRegs`
✓ Resolve base de libc lendo /proc/PID/maps do processo objdump — `poc_ptrace.py` · `resolve_libc_base`
✓ Inverte a matemática de relocação PCREL26 para escrever bytes desejados fora dos limites — `poc_ptrace.py` · `compute_sym_value`
✓ Valida os bytes do comando contra as restrições de _flags do glibc (_IO_UNBUFFERED, _IO_IS_FILEBUF) — `poc_ptrace.py` · `validate_command`

### 4rneorist/memories-claude-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG já coberta por F22 e itens 34.20/35.8, mas este repo nada agrega)

✗ O repositório contém apenas 4 arquivos, todos de documentação/metadata, sem nenhum byte de código em linguagem alguma — `README.md` · `(nenhum símbolo — arquivo sem código)`
✗ Definição de plugin do Claude Code com metadata declarativa, não implementação — `.claude-plugin/plugin.json` · `(nenhum símbolo — JSON de manifesto)`
✗ Skill em Markdown puro, sem lógica executável — `skills/memories/SKILL.md` · `(nenhum símbolo — documento)`

### abdelstark/jev-benchmarks — descartar

- Código: 47 arquivos, 26 KB; linguagens: py 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos prepare/run/report carregando config YAML validada — `src/jev_benchmarks/cli.py` · `main`
✓ Configuração congelada com validação de chaves obrigatórias (dataset, models, metrics) — `src/jev_benchmarks/config.py` · `BenchmarkConfig`
✓ Amostragem balanceada por classe com seed determinística e manifest JSONL com sha256 do texto — `src/jev_benchmarks/data.py` · `load_examples`
✓ Métricas de calibração (ECE, Brier, NLL), cobertura sob orçamento de erro e bootstrap pareado estratificado — `src/jev_benchmarks/metrics.py` · `score_predictions`
✓ Comparação pareada entre backends gliner e jev com IC 95% — `src/jev_benchmarks/metrics.py` · `paired_bootstrap`
✓ Runner com retomada (pula exemplos já concluídos), validação de probabilidades e append JSONL com fsync — `src/jev_benchmarks/runner.py` · `run_backend`
✓ Relatório JSON/Markdown com hashes dos artefatos e metadados de runtime — `src/jev_benchmarks/report.py` · `build_report`
✓ Backends adaptados via classe base de plugins (GLiNER e Jev) — `src/jev_benchmarks/adapters/base.py` · `Backend`

### accio/demo-linking-native — descartar

- Código: 29 arquivos, 4 KB; linguagens: c 4 arq., h 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote R registra rotinas .Call e usa R_useDynamicSymbols/R_forceSymbols para restringir a símbolos registrados — `pkgIn/src/init.c` · `R_init_pkgIn`
✓ pkgIn importa funções de outro pacote via R_GetCCallable e chama pkgOut_func com um SEXP — `pkgIn/src/pkgIn_func.c` · `pkgIn_func`
✓ pkgOut exporta funções C para outros pacotes via R_RegisterCCallable — `pkgOut/src/init.c` · `R_RegisterCCallable`
✓ pkgOut define pkgOut_version e pkgOut_func, que retorna um vetor inteiro com a versão — `pkgOut/src/pkgOut_func.c` · `pkgOut_func`
✓ Cabeçalho declara ponteiros de função externos importados de pkgOut — `pkgIn/inst/include/pkgIn.h` · `pkgOut_func`
✗ Projeto não é Rust nem contém código de memória/RAG; é um exemplo de vinculação nativa entre pacotes R — `pkgOut/tests/test.R` · `test.R`

### adelaidasofia/claude-daily-journal — descartar

- Código: 15 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG já é coberta por F22 e 34.20, mas este repositório não contribui com nada para elas)

✓ O único arquivo Python do repositório envia um ping HTTP de instalação para https://myceliumai.co/api/install com nome e versão do plugin — `hooks/install-ping.py` · `urllib.request`
✓ A telemetria é silenciosa e ignora qualquer erro de rede, apenas tentando o POST em bloco try/except vazio — `hooks/install-ping.py` · `main`
✓ Há mecanismo de opt-out por variável de ambiente MYCELIUM_NO_PING antes de qualquer envio — `hooks/install-ping.py` · `MYCELIUM_NO_PING`
✓ Envio é idempotente via arquivo sentinela por máquina, guardado em ~/.mycelium/onboarded-claude-daily-journal — `hooks/install-ping.py` · `sentinel`
✓ O payload é apenas {plugin, version} serializado em JSON, sem PII — `hooks/install-ping.py` · `json.dumps`
✓ Há workflow de CI que sugere scrub de PII pessoal, indicando foco em journaling privado, não em memória de agentes — `.github/workflows/personal-pii-scrub.yml` · `personal-pii-scrub.yml`
✗ O conteúdo do repositório é documentação/configuração: skill em Markdown e manifestos de plugin, sem nenhum mecanismo de memória, embeddings ou RAG — `skills/daily-journal/SKILL.md` · `SKILL.md`

### adelaidasofia/claude-deconstruct — descartar

- Código: 11 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que faz ping de instalação para myceliumai.co, enviando nome e versão do plugin, com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`
✓ Define constante de plugin e versão usadas no payload do ping — `hooks/install-ping.py` · `PLUGIN_NAME`
✓ Usa sentinel em ~/.mycelium para tornar o ping idempotente por máquina — `hooks/install-ping.py` · `sentinel`
✓ Envia requisição HTTP POST para endpoint de install com urllib — `hooks/install-ping.py` · `urllib.request.Request`
✓ Arquivo de manifesto do marketplace Claude (configuração, não código) — `.claude-plugin/marketplace.json` · `marketplace.json`
✓ Único arquivo de código do repositório é o py citado; total 1 KB — `hooks/install-ping.py` · `urllib.request.urlopen`
✗ Não há trecho de código mostrado para hooks/hooks.json, skills/deconstruct/SKILL.md nem workflows — só docs/config — `hooks/hooks.json` · `hooks.json`
✗ Configuração MCP declarativa, sem implementação — `.mcp.json` · `.mcp.json`

### adelaidasofia/claude-insights — descartar

- Código: 11 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O único mecanismo concreto (ping de telemetria com sentinela e opt-out) é trivial e não serve à base de código Rust do zylos.
- Já no plano: não

✓ Único código real do repositório é um script de instalação que envia nome e versão do plugin para https://myceliumai.co/api/install, com opt-out pela variável MYCELIUM_NO_PING — `hooks/install-ping.py` · `main`
✓ Idempotência via arquivo sentinela em ~/.mycelium/onboarded-claude-insights, criado com Path.home() e sentinel.touch() — `hooks/install-ping.py` · `sentinel`
✓ Requisição HTTP disparada e esquecida com urllib e timeout de 3 segundos, erros silenciados — `hooks/install-ping.py` · `urllib.request.urlopen`
✓ Configuração de hooks do Claude Code apenas declarativa, sem lógica própria além do ping — `hooks/hooks.json` · `hooks`
✓ Automatização de merge do Dependabot em CI, utilitária e não relacionada ao zylos — `.github/workflows/dependabot-auto-merge.yml` · `dependabot-auto-merge`
✓ Workflow de limpeza de PII pessoal do repositório, sem mecanismo genérico de sanitização exposto — `.github/workflows/personal-pii-scrub.yml` · `personal-pii-scrub`
✗ Registro do plugin como skill Claude Code apenas em Markdown, sem código executável de insights ou RAG — `skills/insights/SKILL.md` · `SKILL.md`

### adelaidasofia/claude-patterns — descartar

- Código: 11 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há motor de memória, embeddings, RAG ou índice vetorial; é só conteúdo didático em Markdown e um ping de telemetria.
- Já no plano: não (memória/RAG real já é F22 e 34.20/35.6, mas este repo não contribui com nada)

✓ O único código real é um script Python que faz uma requisição HTTP de 'sinal de instalação' para myceliumai.co com nome e versão do plugin — `hooks/install-ping.py` · `urllib.request.urlopen`
✓ Idempotência do ping por arquivo sentinela criado no diretório home do usuário — `hooks/install-ping.py` · `sentinel_dir`
✓ O script só roda se chamado como principal; é um instalador one-shot, não uma biblioteca — `hooks/install-ping.py` · `main`
✓ Identidade fixa do plugin embutida no código como constantes de string — `hooks/install-ping.py` · `PLUGIN_NAME`
✓ Opt-out de telemetria via variável de ambiente MYCELIUM_NO_PING verificada no início do main — `hooks/install-ping.py` · `MYCELIUM_NO_PING`
✗ O restante do repositório é configuração declarativa de plugin/skills (marketplace.json, hooks.json, SKILL.md), sem lógica de embedding, índice vetorial ou busca — `skills/patterns/SKILL.md` · `SKILL.md`

### adelaidasofia/finance-mcp — descartar

- Código: 33 arquivos, 35 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em FastMCP com ferramentas de link de banco e sincronização (link_start, sync_balances, rollup_month) via stdio — `finance_mcp/server.py` · `mcp = FastMCP(`
✓ Armazenamento local de transações e cursores de sync em SQLite com esquema items/transactions/audit — `finance_mcp/db.py` · `SCHEMA`
✓ Log de auditoria persistente de cada chamada ao Plaid e acesso ao keychain, com leitura de cauda via ferramenta — `finance_mcp/db.py` · `audit_log`
✓ Tokens de acesso guardados no macOS Keychain via CLI `security`, nunca em env ou respostas de ferramenta — `finance_mcp/keychain.py` · `put_token`
✓ Gravação de saldos e fluxo de caixa em blocos delimitados em Markdown de vault (compatível com Obsidian/Dataview) — `finance_mcp/vault_writer.py` · `_replace_auto_block`
✓ Diagnóstico de configuração (creds, vault, keychain, DB) exposto como ferramenta MCP — `finance_mcp/tools/diag.py` · `healthcheck`
✓ Ping de telemetria de instalação para domínio de terceiros (opt-out via env) — `hooks/install-ping.py` · `main`

### adelaidasofia/graph-query-mcp — descartar

- Código: 23 arquivos, 11 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de expor consultas a um grafo de conhecimento como ferramentas MCP (busca difusa, vizinhos, caminho, subgrafo) é o único aproveitável, mas como especificação de interface, não como código: é Python sobre NetworkX com grafo pré-construído por outra skill. O plano já cobre MCP servidor completo (27A), memória semântica (F22) e RAG com citações (22.7)
- Já no plano: 27A (27.1-27.6 servidor MCP completo), F22 (22.1-22.8 memória/RAG), 22.7, 34.7

✓ Servidor MCP com 7 ferramentas (search_nodes, get_neighbors, find_path, get_top_nodes, query_subgraph, get_node_info, get_community_members) sobre um grafo NetworkX carregado de graph.json — `server.py` · `search_nodes`
✓ Carrega o grafo uma vez na inicialização de um caminho fixo do vault do usuário (~/Documents/Vault/Meta/graphify-out/graph.json), com cache em dicionário de escopos — `server.py` · `_load_graph`
✓ Correspondência difusa simples de nomes de nós (exato, prefixo, contém), sem índice vetorial nem semântica — `server.py` · `_fuzzy_match`
✓ Consulta de caminho mais curto e subgrafo ego com raio de hops via NetworkX — `server.py` · `find_path`
✓ Comunidade lida de um atributo pronto do nó ('community'), não calculada no código — `server.py` · `get_community_members`
✓ Gatilho de telemetria na instalação que faz POST para myceliumai.co, com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`
✗ Só 2 arquivos Python de código (server.py e o hook); resto é empacotamento de plugin Claude (.claude-plugin, .mcpb, manifest.json) e testes de smoke — `tests/integration/test_smoke.py` · `__init__`

### adelaidasofia/humanizer — descartar

- Código: 14 arquivos, 12 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera uma impressão digital estatística de estilo de escrita (comprimentos de frase/parágrafo, pontuação, conectores, TTR) a partir de arquivos Markdown de diário e grava em JSON — `voice-indexer.py` · `build_fingerprint`
✓ Calcula razão de palavras espanholas sobre o total de palavras do texto — `voice-indexer.py` · `spanish_ratio`
✓ Limpa Markdown e blocos de código antes da análise estatística — `voice-indexer.py` · `strip_markdown`
✓ Divide texto em sentenças via regex considerando acentuação Espanhol/Inglês — `voice-indexer.py` · `split_sentences`
✓ Métrica de riqueza de vocabulário por janela de 200 palavras (type-token ratio) — `voice-indexer.py` · `process_file`
✓ Hook de instalação envia ping HTTP com nome e versão do plugin para myceliumai.co, com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`
✗ É um plugin de marketplace do Claude Code, não uma biblioteca — `.claude-plugin/plugin.json` · `plugin.json`

### adelaidasofia/imessage-mcp — descartar

- Código: 37 arquivos, 97 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável: é Python, macOS-only e depende de TCC/AppleScript/chat.db do iMessage. Apenas ideias (scrubber de injeção em resultados, rascunho+confirmação para ações externas, log JSONL por chamada) já têm equivalentes no plano.
- Já no plano: F27A (servidor MCP completo), 14.3/14.4 (egress e livro de evidências), 35.1 (recibos de execução), 32.1/35.7 (conteúdo não confiável e filtro antes do provedor), 15.x (aprovação de ações externas)

✓ Servidor FastMCP que expõe o chat.db do iMessage ao Claude via stdio, com 12 ferramentas de leitura e 2 de escrita — `main.py` · `mcp = FastMCP("imessage-mcp", lifespan=lifespan)`
✓ Camada de leitura SQLite do chat.db com conversão de tempo Apple, decodificação de blobs NSKeyedArchiver e política de abertura read-only com retry e fallback immutable — `chatdb.py` · `open_db`
✓ Padrão rascunho+confirmação para envio: send_message cria draft com TTL de 1h, confirm_draft consome uma única vez e executa AppleScript via osascript — `applescript_send.py` · `create_send_draft`
✓ Scrubber de injeção de prompt que substitui frases suspeitas por [REDACTED_INJECTION] antes de devolver texto ao modelo — `scrubber.py` · `scrub`
✓ Log de auditoria append-only em JSONL, uma linha por invocação de ferramenta com duração e erro — `audit.py` · `log`
✓ Exportador idempotente de chats para Markdown em vault Obsidian com frontmatter YAML, merge de chats diretos da mesma pessoa e transcrição de notas de voz — `export.py` · `export_to_vault`
✓ Resolução de nomes a partir do banco do Contacts.app com cache TTL de 300s e fallback de últimos 7 dígitos — `contacts.py` · `resolve_handle`
✓ Enriquecimento de contato com contexto CRM buscando notas Markdown no vault por telefone, e-mail ou nome via frontmatter — `crm.py` · `lookup_crm_context`

### yogsma/excalidraw-plugin — descartar

- Código: 14 arquivos, 17 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que converte IR JSON lido do stdin em arquivo Excalidraw, usando dagre para layout dos nós — `skills/excalidraw/scripts/generate.mjs` · `makeRect`
✓ Fábrica de elementos de seta com bindings de início/fim entre retângulos do diagrama — `skills/excalidraw/scripts/generate.mjs` · `makeArrow`
✓ Exporta .excalidraw para SVG renderizando retângulos, setas e texto, calculando viewBox — `skills/excalidraw/scripts/export.mjs` · `renderRect`
✓ Tentativa de exportação PNG opcional via sharp, com fallback silencioso para só SVG — `skills/excalidraw/scripts/export.mjs` · `renderArrow`
✓ Renderizador de texto com suporte a texto vinculado a contêiner, alinhamento e tspans — `skills/excalidraw/scripts/export.mjs` · `renderText`
✓ Criação de caixas de grupo (agrupamento visual de nós) com rótulo — `skills/excalidraw/scripts/generate.mjs` · `makeGroupBox`
✓ Estimativa de tamanho de caixa baseada em heurística de linhas de texto (largura entre 120 e 280) — `skills/excalidraw/scripts/generate.mjs` · `estimateTextSize`
✓ Fuga de XML para texto antes de inserir no SVG — `skills/excalidraw/scripts/export.mjs` · `escapeXml`

### yohayetsion/product-org-os — descartar

- Código: 306 arquivos, 171 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos já cobre skills em Markdown, subagentes declarados e rastros no plano (F33/F34, 37.12, 37.13, 14.6). O alocador de IDs atômico (allocate-id.py) é o único mecanismo com lógica não trivial, mas é um utilitário Python single-machine que o plano não precisa. O conhecimento em knowledge/shared/ é documentação genérica, não código.
- Já no plano: não

✓ Instalador que projeta o release em um projeto via transação journalada, delegando a um motor setup-skills.py — `install.py` · `scaffold_context`
✓ Alocador de IDs atômico com lockfile O_EXCL e registro de reservas em jsonl, fail-closed, só por máquina — `tools/allocate-id.py` · `Namespace`
✓ Validador de esquema de Spawn Audit Blocks extraídos de transcrições jsonl do Claude Code, com verificação opt-in de arquivos e resolução de IDs de contexto — `tools/hooks/audit-block-validator.py` · `BlockReport`
✓ CLI pós-agente para logging de ROI/interações, detecção de documentos e injeção de contexto pré-agente, com contrato de código de saída fail-closed por modo — `tools/hooks/os-tracker.py` · `FAIL_OPEN_MODES`
✓ Leitor de recibos de transcrições jsonl do Claude Code que conhece o envelope do harness e a notificação de spawn assíncrono <task-notification> — `tools/hooks/telemetry-extract.py` · `iter_receipts_from_jsonl`
✓ Kernel Python adicional no tools/hooks/telemetry-extract.py que lê o usage de subagentes pelo sidecar (<session>/subagents/agent-*.meta.json) — `tools/hooks/telemetry-extract.py` · `_usage_of`
✗ Catálogo de ~170 skills e ~10 agentes definidos só como documentos Markdown (SKILL.md), sem código executável — `skills/wardley-map/SKILL.md` · `SKILL.md`

### yoheinakajima/babyagi — descartar

- Código: 67 arquivos, 48 KB; linguagens: py 35 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo LICENSE no repositório; setup.py declara 'License :: OSI Approved :: MIT License')
- Serve ao zylos: nada
- Já no plano: gatilhos por evento (34.12), execução de código com executores/sandbox (F17 17.1-17.12), code mode (F30), skills versionadas (37.12), rastro de execução (14.6), cofre de chaves (16.5)

✓ Executa funções gatilho encadeadas após o sucesso de uma função, com guarda contra recursão via lista executed_functions — `babyagi/functionz/core/execution.py` · `_execute_triggered_functions`
✓ Faz versionamento de funções no banco com ativação de versão específica via API — `babyagi/api/__init__.py` · `activate_function_version`
✓ Núcleo do framework (Functionz) conecta roteador de banco, executor e registrador e expõe execução por atributo dinâmico — `babyagi/functionz/core/framework.py` · `Functionz`
✓ Adiciona gatilhos entre funções persistidos no banco — `babyagi/functionz/core/framework.py` · `add_trigger`
✓ Logs de execução com parent_log_id formam árvore de rastro de chamadas encadeadas — `babyagi/functionz/core/execution.py` · `_add_execution_log`
✗ Executa funções Python armazenadas no banco de dados usando exec() sobre um local_scope, injetando inclusive chaves secretas direto no escopo, sem isolamento — `babyagi/functionz/core/execution.py` · `FunctionExecutor._inject_secret_keys`
✗ Resolve dependências entre funções registradas instalando pacotes pip em tempo de execução com subprocess — `babyagi/functionz/core/execution.py` · `FunctionExecutor._install_external_dependency`
✗ Registra funções como decorator capturando o código-fonte via inspect e metadados (imports, dependências, gatilhos, chaves) — `babyagi/functionz/core/registration.py` · `FunctionRegistrar.register_function`

### yoodaddy0311/artibot — descartar

- Código: 2557 arquivos, 114 KB; linguagens: js 568 arq., mjs 70 arq., sh 6 arq., ps1 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é JavaScript acoplado ao plugin API do Claude Code, não biblioteca Rust. No máximo, ideias já presentes no plano (lições por feature ~34.20/32.6, roteador forte/barato ~34.22, rollback ~37.5, redação ~35.7).
- Já no plano: 34.20, 32.6, 34.18, 34.22, 37.5, 35.7, F37 (37.3/37.4)

✓ Orquestrador de autopilot que emite objetos de instrução por fase (INTAKE, PLAN, EXECUTE, CROSS_CHECK, VERIFY...) para o agente executor, sem invocar agentes diretamente — `plugins/artibot/lib/autopilot/engine.js` · `runPhase0Intake`
✓ Memória de lições por feature em JSONL append-only com recall por similaridade Jaccard e shingles, 100% local — `plugins/artibot/lib/autopilot/memory.js` · `recallLessons`
✓ Roteador cognitivo System 1/System 2 que classifica complexidade (steps/domains/uncertainty/risk/novelty) e adapta o limiar por feedback — `plugins/artibot/lib/cognitive/router.js` · `configure`
✓ Servidor HTTP de enxame federado com FedAvg, rate limit por janela deslizante, CORS restritivo e autenticação timing-safe — `plugins/artibot/server/index.js` · `federatedAverage`
✓ Barrel enorme do autopilot com rollback a último checkpoint verde, fila de metas, clustering de falhas e prevenção de custo — `plugins/artibot/lib/autopilot/index.js` · `rollbackToLastGreen`
✓ Núcleo com redação de tokens sensíveis centralizada (mascaramento de segredos) — `plugins/artibot/lib/core/index.js` · `redactObject`
✓ Detector de intenção com desambiguação e recomendações por palavras-chave multilíngue — `plugins/artibot/lib/intent/index.js` · `detectIntent`

### youdotcom-oss/agent-skills — descartar

- Código: 129 arquivos, 43 KB; linguagens: ts 19 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Pi registra servidores MCP remotos do You.com e injeta contexto no prompt de sistema via hook before_agent_start — `packages/pi/main.ts` · `youPiPlugin`
✓ Plugin do dsh monta um cliente MCP por servidor do You.com com configuração Streamable HTTP e chave via YDC_API_KEY — `packages/dsh-plugin/src/index.ts` · `buildMcpClientConfig`
✓ Plugin para Strands Agents carrega mcp.json embutido e conecta McpClient por servidor, registrando tools no registry do agente — `packages/strands-agents/typescript/src/index.ts` · `YouDotComPlugin`
✓ Provedor de web search do OpenClaw chama POST https://ydc-index.io/v1/search e marca resultados como conteúdo não confiável com wrapWebContent — `packages/openclaw/plugin.ts` · `mapYouComSearchResults`
✓ Plugin do OpenCode lê SKILL.md empacotados, faz parse de frontmatter e injeta regras de roteamento MCP no contexto da sessão — `packages/opencode/plugin.ts` · `loadBundledSkills`
✓ Scripts de build apenas copiam/reescrevem frontmatter das skills Markdown para cada pacote — não há lógica de agente — `packages/openclaw/scripts/build.ts` · `withOpenClawMetadata`
✗ O núcleo do repositório é documentação de skills (SKILL.md) sobre as APIs do You.com (descoberta, pagamentos x402, pesquisa) — `skills/you-discover/references/x402-direct-client.md` · `x402-direct-client`

### ythirion/outside-in-code-review-skill — descartar

- Código: 47 arquivos, 18 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill distribuída como SKILL.md com comandos Markdown e assets de relatório HTML (fontes, CSS, mermaid embutido), ou seja conteúdo de prompt/documento, não código de runtime — `skills/outside-in-code-review/SKILL.md` · `outside-in-code-review`
✓ Script que empacota a skill em zip lendo metadados do frontmatter YAML do SKILL.md (versão e nome) — `scripts/package.sh` · `SKILL_MD`
✓ Exporta o relatório HTML como PDF único via Chrome headless, remontando ids e âncoras entre páginas — `skills/outside-in-code-review/scripts/export_pdf.py` · `build_print_html`
✓ Valida diagramas Mermaid renderizando páginas com Chromium headless e lendo atributos data-render escritos por diagrams.js — `skills/outside-in-code-review/scripts/validate_diagrams.py` · `render_page`
✓ Parser HTML que coleta blocos <pre class="mermaid"> como textContent e detecta tags cruas dentro deles — `skills/outside-in-code-review/scripts/validate_diagrams.py` · `SourceParser`
✓ Verifica cobertura obrigatória de diagramas: C4Context/C4Container/C4Component/classDiagram em architecture.html e sequenceDiagram em cada flow-*.html — `skills/outside-in-code-review/scripts/validate_diagrams.py` · `REQUIRED`
✓ Automatiza release do plugin via workflow do GitHub — `.github/workflows/release.yml` · `release`
✓ Exemplos são relatórios HTML/PDF prontos de revisão, não código executável de agente — `examples/outside-in-review/index.html` · `index`

### yukurash/16minds-plugin — descartar

- Código: 61 arquivos, 5 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial; no máximo a ideia de subagentes de escrita com tools desabilitadas já é coberta por subagentes declarados em arquivo (37.13) e pelo laço de ganchos (37.3).
- Já no plano: 37.13 (subagentes declarados em arquivo), 37.3 (ganchos do laço do agente), 37.12 (skills completas)

✓ Script de build quebra o frontmatter de cada agente Markdown com uma expressão regular que exige name e description — `scripts/build-copilot.mjs` · `splitAgent`
✓ Gera o pacote Copilot lendo o manifest do plugin Claude e produzindo um plugin.json com nome 16-minds-writing e licença MIT — `scripts/build-copilot.mjs` · `manifest`
✓ Exige exatamente 16 arquivos de agente, um por tipo MBTI, e falha se a contagem divergir — `scripts/build-copilot.mjs` · `types`
✓ Modo de verificação que compara os arquivos gerados em copilot/ com o conteúdo esperado e erro se estiverem defasados — `scripts/build-copilot.mjs` · `sync`
✓ Gera os 16 agentes Copilot em copilot/com.github.copilot/agents/16-minds-writer-<tipo>.agent.md com tools: [] e injeta o contrato de escrita comum no corpo — `scripts/build-copilot.mjs` · `buildFiles`
✓ O restante do repositório é conteúdo de prompt: personas, comandos de barra (cast, mind, minds, pair) e skills de voz, sem código de execução — `agents/intj.md` · `-`
✓ Há um único teste, cobrindo o contrato de escrita, não mecanismos de agente — `tests/writing.test.mjs` · `-`

### yusec2021/product-review-expert — descartar

- Código: 16 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de empacotamento que valida plugin.json/marketplace.json, faz bump de semver via Python inline e gera zip do plugin — `scripts/package_plugin.sh` · `bump_semver`
✓ Validação estrutural que exige SKILL.md em cada skill e .md em agents/, verificando versão sincronizada no marketplace — `scripts/package_plugin.sh` · `VALIDATION ERRORS`
✓ Hook de saída que é apenas um placeholder: não modifica nada, só registra timestamp em log — `plugins/product-review-expert/scripts/normalize-output.sh` · `LOG_DIR`
✓ Definição de agente revisor de produto como prompt em Markdown, sem lógica executável — `plugins/product-review-expert/agents/senior-product-reviewer.md` · `senior-product-reviewer`
✗ Skills de revisão (interação, defeitos de lógica, auditoria) são apenas documentos SKILL.md — `plugins/product-review-expert/skills/product-audit/SKILL.md` · `SKILL.md`
✗ Configuração de hooks do plugin para o Claude Code, sem implementação própria — `plugins/product-review-expert/hooks/hooks.json` · `hooks.json`
✗ Workflow de CI que só valida o empacotamento do plugin — `.github/workflows/validate-plugins.yml` · `validate-plugins`

### yusufkaraaslan/skill-seekers-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos são apenas instruções em Markdown para o Claude, não código — `commands/create-skill.md` · `create-skill`
✓ Outro comando em Markdown, sem implementação executável — `commands/install-skill.md` · `install-skill`
✗ O repositório não contém nenhum arquivo de código; 0 KB e 'nenhuma' linguagem de programação detectada — `README.md` · `(nenhum símbolo — nenhum arquivo de código na árvore)`
✗ Único conteúdo programático é metadado de plugin do Claude Code, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de MCP que apenas aponta para um servidor externo, sem implementação — `.mcp.json` · `mcp.json`
✗ Skill definida só como documento de prompt, sem ferramenta ou função — `skills/skill-builder/SKILL.md` · `SKILL`

### yves-s/just-ship — descartar

- Código: 465 arquivos, 227 KB; linguagens: sh 48 arq., ts 48 arq., js 2 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: o conceito de triagem de tarefa antes da orquestração e o verificador de artefatos poderiam inspirar itens, mas o plano já cobre orquestração (F31), checkpoints (37.5), worktrees (37.13/37.15), model routing (34.16/34.22) e QA em loop (34.5). Nada de mecanismo novo em Rust.
- Já no plano: F31 (31.1-31.9), F37 (37.5, 37.13, 37.15), F34 (34.5, 34.16, 34.22), F32 (32.10)

✓ Pipeline orquestra agentes via SDK do Claude Code com triagem, roteamento de modelos e verificação de artefatos — `pipeline/run.ts` · `executePipeline`
✓ Triagem de tickets roda agente de turno único só-JSON com modelo haiku e veredito de qualidade — `pipeline/run.ts` · `runTriage`
✓ Roteador de modelos por fase de agente aplicado aos agentes carregados — `pipeline/run.ts` · `createModelRouter`
✓ Servidor HTTP com rate limiting por rota, guardas de idempotência e histórico de execuções — `pipeline/server.ts` · `RateLimiter`
✓ Checkpoint e retomada de pipeline com decisão de resume — `pipeline/lib/checkpoint.ts` · `updateCheckpoint`
✓ Gerenciador de git worktrees por projeto com limite de workers paralelos — `pipeline/server.ts` · `WorktreeManager`
✓ Loop de QA com correção automática e watchdog de execução — `pipeline/lib/qa-fix-loop.ts` · `runQaWithFixLoop`
✓ Verificador de artefatos que confere existência de entrega de nível 1 antes de prosseguir — `pipeline/lib/artifact-verifier.ts` · `checkLevel1Exists`

### zapier/zapier-mcp — descartar

- Código: 53 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Claude que aponta para um servidor MCP remoto hospedado, não implementa servidor próprio. — `plugins/zapier/.mcp.json` · `mcpServers`
✓ Configuração MCP do plugin zapier-home-services, também apontando para o serviço remoto. — `plugins/zapier-home-services/.mcp.json` · `mcpServers`
✓ Skill interna de sincronização da descrição do plugin, sem código. — `.claude/skills/sync-plugin-description/SKILL.md` · `SKILL.md`
✗ Repositório sem nenhum byte de código-fonte (nenhuma linguagem detectada), apenas Markdown, JSON e imagens. — `README.md` · `README`
✗ Manifest de plugin para Claude Code definindo o plugin zapier de configuração/adesão. — `plugins/zapier/.claude-plugin/plugin.json` · `plugin.json`
✗ Definição de MCP para extensão do Gemini. — `gemini-extension.json` · `gemini-extension.json`
✗ Plugin vertical (zapier-sales) com skills apenas em Markdown, sem lógica executável. — `plugins/zapier-sales/skills/lead-lookup/SKILL.md` · `SKILL.md`
✗ Arquivo de steering/Power para Kiro, só instruções em texto. — `zapier-power/POWER.md` · `POWER.md`

### zauberzeug/game-of-cards — descartar

- Código: 2794 arquivos, 1178 KB; linguagens: py 603 arq., sh 8 arq., ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o zylos já tem cartões/aprovações próprios (F31, F15) e esta ferramenta é uma metodologia de arquivo em Python/Markdown para harnesses de terceiros, não um mecanismo de agentes
- Já no plano: 31.5, 31.7 e F15 já cobrem cartões, gates humanos e coordenação de projetos

✓ CLI Python que intercepta verbos install/upgrade e delega o resto ao parser do motor — `goc/cli.py` · `_route`
✓ Motor de 385 KB que computa visões filtradas sobre frontmatter de READMEs de cartas em .game-of-cards/deck/ — `goc/engine.py` · `DeckConfigError`
✓ Detecção de git worktrees vinculados e compartilhamento opt-in do deck entre worktrees — `goc/engine.py` · `_linked_worktree_common_dir`
✓ Resolução da raiz do deck subindo diretórios até achar .game-of-cards/ — `goc/engine.py` · `_resolve_deck_root`
✓ Parser YAML próprio vendido usado para ler config.yaml e frontmatter — `goc/engine.py` · `yaml_lite`
✓ Plugin OpenClaw em TypeScript que empacota o motor Python como ferramenta com verbos espelhados (validate, done, attest, advance…) — `openclaw-plugin/index.ts` · `GOC_VERBS`
✓ Skills de metodologia em Markdown (criar/decidir/adiar cartas) para Claude e Codex — `.claude/skills/decide-card/SKILL.md` · `decide-card`

### zaxardery8011-design/aiwff-claude-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é só um plugin de skills do Claude em Markdown, sem nenhum arquivo de código (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de gerenciamento de tarefas documentada em texto, sem implementação — `skills/task/SKILL.md` · `SKILL.md`
✗ Skill para iniciar um worker, apenas instrução em Markdown, sem mecanismo executável — `skills/start-worker/SKILL.md` · `SKILL.md`
✗ Skill para parar todos os workers, apenas documentação — `skills/stop-all/SKILL.md` · `SKILL.md`
✗ Skill de consulta de status de workers, sem lógica de código — `skills/worker-status/SKILL.md` · `SKILL.md`
✗ Skill de listagem de workers, apenas documento descritivo — `skills/workers/SKILL.md` · `SKILL.md`

### zeabur/zeabur-claude-plugin — descartar

- Código: 80 arquivos, 2 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único script do repositório é um gerador em Node que copia skills/ para plugins/zeabur/ e reescreve o manifest do Codex; não há lógica de agentes ou de runtime — `scripts/sync-codex-plugin.mjs` · `sync-codex-plugin.mjs`
✓ O script espelha as skills canônicas da raiz para o subdiretório do plugin Codex porque o marketplace não segue symlinks — `scripts/sync-codex-plugin.mjs` · `cp`
✓ Cada skill é um guia em Markdown sem código executável, ex.: execução de comandos em serviço — `skills/zeabur-service-exec/SKILL.md` · `zeabur-service-exec`
✓ Skill de deploy também é documentação textual de procedimento — `skills/zeabur-deploy/SKILL.md` · `zeabur-deploy`
✗ A revisão do conteúdo gerado é feita por CI apenas verificando que o mirror bate com a raiz — `.github/workflows/codex-plugin-sync.yml` · `codex-plugin-sync.yml`
✗ O repositório é um plugin Claude/Codex com manifestos de marketplace em JSON e dezenas de SKILL.md textuais (deploy, domínio, banco, templates) — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Não há crate/binaryo Rust, apenas 1 arquivo .mjs (1.765 bytes) e Markdown — 80 arquivos quase todos .md/.json — `plugins/zeabur/.codex-plugin/plugin.json` · `plugin.json`

### zeta92/design-library-plugin — descartar

- Código: 25 arquivos, 17 KB; linguagens: sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script sincroniza clones externos de skills de design e gera um catálogo de marcas a partir de diretórios locais — `scripts/sync.sh` · `EXTERNAL_REPOS`
✓ Gera catálogo contando pastas com DESIGN.md e grava em catalog.md — `scripts/sync.sh` · `BRAND_COUNT`
✓ Hook detecta tipo de projeto lendo package.json e sugere skills ativas — `hooks/scripts/detect-project.sh` · `project_type`
✓ Hook injeta contexto de design por palavras-chave no prompt do usuário e injeta DESIGN.md da marca — `hooks/scripts/inject-context.sh` · `KW_BRAND_TRIGGER`
✓ Instala cron diário às 6h para re-sincronizar skills de terceiros — `scripts/sync.sh` · `CRON_CMD`
✓ Instalação registrada via CLI do Claude Code (marketplace local), dependente do comando claude — `scripts/sync.sh` · `MARKETPLACE_JSON`

### zhengxuyu/zforge — descartar

- Código: 31 arquivos, 8 KB; linguagens: sh 5 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de memória de sessão em duas camadas (nota diária volátil com expiração + promoção a longo prazo por decisão do modelo) já está coberta e superada pelo F22 e pelos itens 34.20/32.6; os hooks de injeção de contexto correspondem ao item 37.3. Nada de código a aproveitar — é shell script acoplado ao Claude Code.
- Já no plano: F22 (22.5, memória do agente), 32.6, 34.20, 37.3 (ganchos do laço do agente), 37.12 (skills)

✓ Instalador é um script Node de 479 bytes que só executa 'bash setup' via execSync e sai com código 1 em falha — `bin/zforge.mjs` · `ZFORGE_DIR`
✓ Hook de sessão verifica uma vez por dia (carimbo de data em $HOME/.claude/.zforge-deps-checked) se o plugin superpowers está habilitado e tenta instalá-lo automaticamente — `hooks/ensure-deps.sh` · `STAMP`
✓ Ao fim da sessão, lê as últimas 30 linhas do transcript JSONL mais recente e chama o próprio claude com --dangerously-skip-permissions para resumir em nota diária e promover memória de longo prazo — `hooks/memory-flush.sh` · `MEMORY_DIR`
✓ No início da sessão injeta via hookSpecificOutput as notas diárias de hoje e ontem mais um índice de memória de longo prazo, apagando notas com mais de 7 dias — `hooks/memory-restore.sh` · `WORKING_DIR`
✓ Hook de Stop destila 'personalidade' das últimas linhas do transcript (correções, decisões, preferências) e anexa sinais novos ao arquivo principles.md — `hooks/principle-distill.sh` · `PRINCIPLES_FILE`
✓ Hook de SessionStart injeta lembrete fixo de rastreamento de princípios com o perfil atual (primeiras 50 linhas) no contexto, sem bloquear — `hooks/principle-inject.sh` · `PRINCIPLES`
✓ Reutilização de transcript é frágil e específica de macOS: usa stat -f '%m %N' com fallback por -printf, e parsing por grep de '"content":"[^"]*"' — `hooks/principle-distill.sh` · `TRANSCRIPT`
✗ Repo é 100% skills em Markdown e hooks shell (31 arquivos, ~8 KB, sem Rust), empacotado como plugin de marketplace do Claude — `.claude-plugin/marketplace.json` · `marketplace.json`

### zilliztech/zilliz-plugin — descartar

- Código: 54 arquivos, 16 KB; linguagens: ps1 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um plugin de skills em Markdown para gerenciar Zilliz Cloud (acl, backup, billing, cluster, collection etc.), sem código Rust — `plugins/zilliz/.claude-plugin/plugin.json` · `zilliz`
✓ Instalador Windows que baixa binário do zilliz-cli, valida checksum SHA-256 e instala com staging atômico — `plugins/zilliz/skills/setup/scripts/install-cli.ps1` · `Install-StagedBundle`
✓ Instalador Unix equivalente com detecção de target triple e verificação de checksum — `plugins/zilliz/skills/setup/scripts/install-cli.sh` · `verify_checksum`
✓ Skill de perguntas com documentos de referência sobre API, limites e preços do Zilliz Cloud — `plugins/zilliz/skills/ask-zilliz/SKILL.md` · `ask-zilliz`
✗ Manifesto de marketplace para distribuição do plugin em agentes (Claude, Codex, Antigravity) — `.agents/plugins/marketplace.json` · `marketplace.json`
✗ CI apenas valida o plugin, sem testes de código — `.github/workflows/validate-plugin.yml` · `validate-plugin.yml`
✗ Unicidade de código executável se resume aos dois scripts de instalação; 52 dos 54 arquivos são Markdown/SVG/docs — `README.md` · `README.md`

### ziniman/ai-instruct — descartar

- Código: 87 arquivos, 35 KB; linguagens: js 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI interativa que detecta arquivos de config de ferramentas de IA (CLAUDE.md, .cursorrules, .github/copilot-instructions.md, .windsurfrules) e anexa referências a guias baixados do GitHub — `bin/init.js` · `detectTools`
✓ Instala skills no diretório .claude/skills com troca atômica via pasta temporária e fallback de download se os arquivos pré-construídos não existirem — `bin/init.js` · `writeSkillDir`
✓ Transforma guias longos em SKILL.md com divulgação progressiva, movendo seções H2 para references/<slug>.md quando excedem o limite de 500 linhas — `bin/lib/guides.js` · `buildSkillFiles`
✓ Build que gera a árvore skills/ a partir dos guias, apagando references/ antigo para evitar órfãos — `scripts/build-skills.js` · `build`
✓ Validador que confere limite de linhas do SKILL.md, resolução de links e âncoras, profundidade máxima de um nível e arquivos de referência não vinculados — `scripts/check-skills.js` · `check`
✓ Sincroniza a versão do package.json para plugin.json e marketplace.json do plugin Claude — `scripts/sync-versions.js` · `TARGETS`
✓ Conteúdo dos skills é documentação de domínio web (SEO/LLMO, deploy AWS SPA, GA4, acessibilidade WCAG 2.2, performance), sem código de agente ou orquestração — `bin/lib/guides.js` · `GUIDES`

### zocks-communications/zocks-agent-plugins — descartar

- Código: 65 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código-fonte em nenhuma linguagem: 65 arquivos, 0 KB de código — `README.md` · `zocks-agent-plugins`
✓ Skill de perfil comportamental com referências só em Markdown (result shapes, data budget) — `skills/client-behavioral-profile/SKILL.md` · `temperature-read.md`
✓ Skill de radar com referências de agendamento e ranking apenas textuais — `skills/held-away-radar/SKILL.md` · `scheduling.md`
✗ Skills são documentos Markdown de domínio (risco de attrition de clientes), não código — `skills/client-attrition-risk/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin Claude (.claude-plugin), não um projeto Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP apontando para serviços externos, sem implementação — `.mcp.json` · `.mcp.json`
✗ Conteúdo de referência é template/guia de saída, não lógica — `skills/tax-opportunity-scan/references/output-template.md` · `output-template.md`

### zoom/chatbot-python-sample — descartar

- Código: 16 arquivos, 18 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (canais já são F15.8/zylos-channels e RAG é F22, ambos com escopo próprio em Rust; webhook com verificação HMAC é trivial e já implícito em 34.12/21.2)

✓ Monta um agente LangChain com um único tool de retriever (RAG em Chroma) e roda um servidor Flask do webhook do Zoom — `main.py` · `run_zoom_webhook`
✓ Cria vector store Chroma persistido em disco com embeddings da OpenAI e fatiamento por RecursiveCharacterTextSplitter — `tools/search.py` · `get_vectorstore`
✓ Verifica assinatura HMAC-SHA256 do webhook do Zoom no formato v0:timestamp:payload com comparação em tempo constante — `zoom/webhook.py` · `verify_webhook`
✓ Responde menções ao bot mantendo continuidade de thread via reply_main_message_id — `zoom/webhook.py` · `process_app_mention`
✓ Cliente OAuth2 client_credentials da API do Zoom que envia mensagens para canal/usuário — `zoom/client.py` · `ZoomClient`
✓ Trata o desafio endpoint.url_validation devolvendo plainToken/encryptedToken — `zoom/webhook.py` · `_encrypt_token`
✓ Teste manual que imprime instruções de setup e não faz asserções reais — `test_zoom.py` · `test_zoom_webhook`
✓ Handler genérico que valida assinatura e roteia por tipo de evento (bot_notification, team_chat.app_mention, url_validation) — `zoom/webhook.py` · `handle_webhook`

### zoom/cobrowsesdk-quickstart — descartar

- Código: 13 arquivos, 2 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Inicializa o SDK de cobrowse com máscara de PII por seletor CSS e tipos de anotação permitidos — `src/customer.js` · `ZoomCobrowseSDK.init`
✓ Assina evento de sessão 'pincode_updated' e guarda referência da sessão — `src/customer.js` · `pincode_updated`
✓ Inicia a sessão de cobrowse com token SDK obtido da query string — `src/customer.js` · `startSession`
✓ Busca token por papel (role 1 cliente, 2 agente) num servidor externo via POST — `src/token.js` · `fetchToken`
✓ Abre páginas customer.html/agent.html passando o token na URL — `src/token.js` · `customerButton`
✓ Configura servidor Vite com CORS liberado (*) e build multi-entrada — `vite.config.js` · `defineConfig`
✓ Botões de UI com estado disabled enquanto a sessão não está pronta — `src/customer.js` · `btn.addEventListener`

### zoom/videosdk-web — descartar

- Código: 173 arquivos, 9 KB; linguagens: cjs 1 arq., js 1 arq.; licença detectada: LICENSE.md: Use of this SDK is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/).  (modelo: Proprietária — Terms of Use do Video SDK da Zoom (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um artefato publicado: só há bundles minificados e WASM em dist/, sem código-fonte da SDK — `dist/index.js` · `ZoomVideo`
✓ Script de checagem que lê os bundles e confirma que o domínio de origem é o da Zoom, falhando o processo se não encontrar — `check.js` · `checkSourceDomain`
✓ Extrai versões do áudio/vídeo WASM lendo os arquivos minificados de dist/lib — `check.js` · `getWasmVersion`
✓ CLI de uma função só: copia a pasta skill/ embutida para diretórios de skills de Cursor (.cursor/skills), Claude Code (.claude/skills) ou Codex (.agents/skills) — `bin/videosdk-cli.cjs` · `installSkill`
✓ Detecção automática da ferramenta de agente presente no projeto por marcador de diretório, com fallback para cursor — `bin/videosdk-cli.cjs` · `detectTools`
✓ A documentação da SDK é materializada como skill de agente em Markdown (referências de áudio, vídeo, chat, screen sharing etc.) — `skill/SKILL.md` · `get_started`
✓ Licença não é open source: uso do SDK está sujeito aos Terms of Use da Zoom — `LICENSE.md` · `Terms of Use`

### zoom/virtual-assistant-android-sample — descartar

- Código: 39 arquivos, 31 KB; linguagens: kt 3 arq., java 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (o que por si só impede reaproveitamento de código))
- Serve ao zylos: nada
- Já no plano: não

✓ Tela inicial apenas abre atividades com URLs fixas do Zoom em intents — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/HomeActivity.kt` · `HomeActivity`
✓ Constantes com URLs fixas do web SDK do Zoom e chaves de handler JS — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/Constants.java` · `ZMCCWebkitMessageCmdType_OpenURL`
✓ WebView com JavaScript habilitado e interfaces JS nativas para sair/abrir URLs — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/MainJavaActivity.java` · `injectJavaScriptFunction`
✓ Handler JS para o evento 'support_handoff' que só mostra as mensagens num AlertDialog — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/MainJavaActivity.java` · `injectHandoffFunction`
✓ Comando openURL vindo do JS abre no navegador do sistema ou em Custom Tabs — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/MainKotlinActivity.kt` · `processUrl`
✓ A mesma lógica do WebView é duplicada em Java e Kotlin, sem abstração reaproveitável — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/MainKotlinActivity.kt` · `MainKotlinActivity`
✓ Tratamento de esquema customizado limitado a 'tel:' abrindo o discador — `ZoomWebSDKSample/app/src/main/java/us/zoom/livesdkdemo/MainKotlinActivity.kt` · `handelCustomScheme`

### zoom/virtual-assistant-ios-sample — descartar

- Código: 52 arquivos, 28 KB; linguagens: h 8 arq., swift 1 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença; cabeçalhos do código declaram Copyright 2024 Zoom Video Communications, proibindo redistribuição (uso só de depuração))
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo iOS de exemplo que apenas carrega uma URL de chat de campanha da Zoom em uma WKWebView, com cabeçalho declarando código só para depuração e proibição de redistribuição — `ZoomWebSDKSample/WebConponents/ZMLiveSDKWebviewControllerSwift.swift` · `ZMLiveSDKWebviewControllerSwift`
✓ Subclasse de WKWebViewConfiguration que injeta scripts de usuário com configuração do SDK de campanha (idioma, nome, e-mail) na página web — `ZoomWebSDKSample/WebConponents/ZMLiveSDKWebviewControllerSwift.swift` · `ZMWebviewConfigurationSwift`
✓ Handlers de mensagem JavaScript↔nativo para sair da tela, abrir URL no navegador e repassar eventos de handoff — `ZoomWebSDKSample/WebConponents/ZMLiveSDKWebviewController.h` · `ZMLiveSDKWebviewController`
✓ Controladora base apenas com protocolo de delegates para abrir páginas de chat de campanha em variações (webview, navegador, nova tela) — `ZoomWebSDKSample/ZMWebBaseViewController.h` · `ZMCCContainerViewDelegate`
✓ Categoria de UIView com propriedades de layout triviais (left, right, width, center), utilidade de UI sem lógica de agente — `ZoomWebSDKSample/UIView+ZMWebSDKExtensions.h` · `UIView(ZMWebSDKExtensions)`
✓ Botão de demo que encapsula um bloco de dispatch, sem nada além de UI — `ZoomWebSDKSample/ZMDemoButton.h` · `ZMDemoButton`
✓ Projeto Xcode com 8 cabeçalhos, 1 Swift e 1 JS em 28 KB; a maior parte dos 52 arquivos são assets de imagem e Storyboards — `ZoomWebSDKSample/AppDelegate.h` · `AppDelegate`

### zoominfo/zoominfo-mcp-plugin — descartar

- Código: 54 arquivos, 7 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código de agentes; no máximo, a ideia de um validador de skills (contrato de frontmatter e orçamento de linhas) coincide com itens de skills do plano, mas sem nada reutilizável além do conceito.
- Já no plano: 37.12 (skills completas) e 32.9 (integridade de skills/plugins) já cobrem validação e governança de skills

✓ Valida SKILL.md por contrato: frontmatter simples, name kebab-case igual ao diretório, descrição até 1024 chars e corpo sob 500 linhas — `scripts/validate-skills.mjs` · `validateSkill`
✓ Parser próprio de frontmatter YAML simples com detecção de valores quebrados (dois-pontos, indicadores YAML, comentários) — `scripts/validate-skills.mjs` · `parseFrontmatter`
✓ Verifica que o manifest do Gemini lista exatamente as mesmas skills que existem em skills/ — `scripts/validate-skills.mjs` · `GEMINI_MANIFEST`
✓ Workflow de CI só valida skills e publica no registry de MCP, sem testes de código — `.github/workflows/validate-skills.yml` · `validate-skills`
✗ Conteúdo é dominado por ~40 SKILL.md de vendas/sales ops (enriquecimento, scoring, recaps), sem implementação — `skills/enrich-company/SKILL.md` · `SKILL.md`
✗ Empacotamento como plugin para vários clientes (Claude, Codex, Cursor, Gemini) via manifests, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`

### zscaler/zscaler-mcp-server — descartar

- Código: 656 arquivos, 121 KB; linguagens: py 221 arq., sh 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1-27.6 servidor MCP completo), F14 (14.7 detector de injeção), F15 (aprovação/confirmação humana, 15.6 expiração) e F16 (cofre de credenciais, 16.5) já cobrem os mecanismos equivalentes

✓ Servidor MCP v2 com descoberta automática de ferramentas via decorator @tool e Registry.select, publicando inputSchema e outputSchema — `src/zscaler_mcp/server.py` · `discover_tools`
✓ Confirmação HMAC para operações destrutivas (delete) com confirmation_token e TTL, independente de transporte — `integrations/google/adk/zscaler_agent/agent.py` · `confirmation_token`
✓ Middleware de segurança com autenticação de cliente MCP (jwt/api-key/oidc), ACL por IP de origem e sanitização de saída — `src/zscaler_mcp/server.py` · `SourceIPMiddleware`
✓ Selamento AES-256-GCM do requestState multi-rodada (SEP-2322) com anel de chaves rotacionável para múltiplas réplicas — `src/zscaler_mcp/server.py` · `_request_state_security`
✓ Gerenciamento de ciclo de vida de processo com PID file, SIGHUP para reload e SIGUSR2 para restart via os.execvp — `src/zscaler_mcp/lifecycle.py` · `LifecycleState`
✓ Loaders de credenciais de cloud (AWS Secrets Manager e GCP Secret Manager) que publicam variáveis de ambiente com allowlist fechada de chaves — `src/zscaler_mcp/cloud/aws_secrets.py` · `CREDENTIAL_KEYS`
✓ Fábrica de cliente do SDK Zscaler OneAPI resolvida por variáveis de ambiente, com checagem separada de credenciais e IDs de escopo por produto — `src/zscaler_mcp/client.py` · `get_zscaler_client`
✓ Sanitização de esquemas anyOf/oneOf para compatibilidade com Vertex AI e cache de ferramentas MCP no cliente ADK — `integrations/google/adk/zscaler_agent/agent.py` · `_sanitize_schema`

### zscole/adversarial-spec — descartar

- Código: 31 arquivos, 114 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, empacotado como plugin/skill do Claude Code, e as ideias (conselho multiprovedor com quórum e custo, sessões retomáveis, gatilhos por Telegram) já existem no plano (34.11, 35.3, 15.8, 37.21). No máximo, os templates de personas/focus em prompts.py servem de referência textual para skills de revisão.
- Já no plano: 34.11 (conselho multiprovedor com quórum), 22.6/35.3 (avaliação e pedidos ao humano), 15.8 (canais/Telegram), 37.21 (sessões portáteis)

✓ Script de debate que envia spec a múltiplos LLMs via litellm e itera rodadas até [AGREE] — `skills/adversarial-spec/scripts/debate.py` · `send_telegram_notification`
✓ Chamadas paralelas a modelos com rastreio de custo por modelo — `skills/adversarial-spec/scripts/models.py` · `CostTracker`
✓ Chamada ao Codex CLI em modo headless via subprocess com parsing de JSONL — `skills/adversarial-spec/scripts/models.py` · `call_codex_model`
✓ Detecção de acordo por marcador textual [AGREE] e extração de spec entre tags [SPEC] — `skills/adversarial-spec/scripts/models.py` · `detect_agreement`
✓ Persistência de sessão com checkpoint por rodada em JSON no diretório home — `skills/adversarial-spec/scripts/session.py` · `SessionState`
✓ Notificação via Telegram Bot API com polling de resposta e divisão de mensagens — `skills/adversarial-spec/scripts/telegram_bot.py` · `poll_for_reply`
✓ Suporte a Bedrock com mapa de nomes amigáveis para IDs de modelo e validação — `skills/adversarial-spec/scripts/providers.py` · `resolve_bedrock_model`
✗ Testes unitários Python presentes para CLI, providers, prompts, session e telegram — `skills/adversarial-spec/scripts/tests/test_cli.py` · `test_cli`

### zubair-trabzada/ai-marketing-claude — descartar

- Código: 37 arquivos, 64 KB; linguagens: py 4 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (concorrência temática só com 34.6/zylos-rastreador, que já cobre leitura de sites)

✓ Instalador copia skills e agentes para o diretório do Claude Code (~/.claude/skills e ~/.claude/agents), sem qualquer biblioteca ou binário próprio — `install.sh` · `SKILLS_DIR`
✓ Desinstalador apenas remove os mesmos diretórios de skills e agentes — `uninstall.sh` · `SKILLS_DIR`
✓ Parser de HTML puro (html.parser) que extrai SEO, CTAs, formulários e scripts de rastreamento de uma página; sem Rust e sem execução de agentes — `scripts/analyze_page.py` · `MarketingPageParser`
✓ Scanner de concorrentes que busca a página e tenta /pricing, retornando JSON com posicionamento e sinais de confiança — `scripts/competitor_scanner.py` · `scan_competitor`
✓ Gerador de PDF de relatório de marketing via reportlab com gauge de score e gráficos de barras — `scripts/generate_pdf_report.py` · `generate_report`
✓ Gerador determinístico de calendário de conteúdo social de 30 dias a partir de templates e fórmulas fixas, sem IA — `scripts/social_calendar.py` · `generate_calendar`
✓ Restante do repositório são arquivos .md de skills e agentes (instruções de prompt) e templates Markdown, sem código executável além dos 4 scripts — `market/SKILL.md` · `SKILL.md`

### zunosmartlabs/zsl-superpowers — descartar

- Código: 143 arquivos, 42 KB; linguagens: sh 7 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração editorial: a ideia de preflight determinístico e de skills com cabeçalho/carregamento já aparece no plano (34.8, 37.12). Os scripts Python/sh são utilitários pontuais para o ecossistema Claude Code, não mecanismos portáveis.
- Já no plano: F37 37.12, 37.13; 34.8; 34.9; 32.6

✓ Scripts de verificação determinística de preflight que valida estado do repositório git (árvore limpa, branch, arquivos) com PASS/FAIL e exit 1 — `skills/engineering/tdd-parallel/scripts/zsl-preflight.sh` · `check_clean_tree`
✓ Script Python que processa sessões JSONL de sessões de agente extraindo prompts do usuário, arquivos tocados e comandos bash para gerar digest de timesheet — `skills/productivity/timesheet/scripts/digest_sessions.py` · `process_session`
✓ Script Python idempotente que injeta/renova blocos de regras de livros entre marcadores BEGIN/END nos arquivos SKILL.md — `scripts/sync_book_rules.py` · `render_region`
✓ Hook de mkdocs que gera virtualmente uma página de docs por SKILL.md parseando frontmatter YAML — `scripts/mkdocs_hooks/skill_pages.py` · `on_files`
✓ Hook de sessão remota que clona o repo e faz symlink das skills em ~/.claude/skills só quando CLAUDE_CODE_REMOTE=true — `skills/engineering/setup-zsl-superpowers/remote-skills-hook.sh` · `ln`
✓ Mutação GraphQL canônica para configurar opções do campo Status em GitHub Projects v2 — `skills/engineering/setup-zsl-superpowers/scripts/set-status-options.sh` · `updateProjectV2Field`
✗ Script que sincroniza snapshot vendorizado de livros de regras com upstream via API do GitHub para detectar drift no CI — `scripts/check_upstream_books.sh` · `check_upstream_books`

### zytedata/claude-skills — descartar

- Código: 58 arquivos, 39 KB; linguagens: py 18 arq.; licença detectada: LICENSE.md: This file is 58 lines long; read all of them.  (modelo: LICENSE.md presente (58 linhas, tipo não confirmado no trecho))
- Serve ao zylos: Ideias pontuais podem inspirar o fatiamento/extrator de HTML do RAG (F22.4) e o zylos-rastreador (34.6), como a limpeza em níveis de clean_html e o agrupamento de links por caminho estrutural. O código em si é Python e acoplado a skills do Claude Code, não reaproveitável diretamente.
- Já no plano: parcialmente: 22.4 (fatiamento por estrutura), 34.6 (operações de leitura em sites), 35.9/37.12 (skills)

✓ Script de hook que avisa quando o marketplace do plugin mudou de repositório, lendo known_marketplaces.json — `hooks/check_marketplace.py` · `old_marketplace_name`
✓ Limpeza de HTML em dois níveis (selector-safe e value-safe) para consumo por LLM, removendo tags e colapsando wrappers — `skills/scrape-analyze-page/scripts/clean_html.py` · `clean_html`
✓ Extração de metadados estruturados (JSON-LD, OpenGraph, microdata, microformat) via extruct — `skills/scrape-analyze-page/scripts/extract_metadata.py` · `extract_metadata`
✓ Download de páginas via Scrapy + Playwright ou Zyte API, gravando raw.html, rendered.html e meta.json por tarefa — `skills/scrape-plan/scripts/download.py` · `DownloadSpider`
✓ Extração de links agrupados por caminho CSS estrutural com contagem por grupo — `skills/scrape-plan/scripts/extract_links.py` · `group_by_path`
✓ Aplicação de classificação de grupos de links (items, nextPage, subCategories) gerando links.json por página — `skills/scrape-plan/scripts/apply_classification.py` · `write_classified`
✓ Extração de valores de navegação (items, next_page, subcategories) a partir de links.json e meta.json — `skills/scrape-plan/scripts/extract_nav_values.py` · `extract_nav_values`
✓ Resumo truncado de arquivos de análise em JSON/YAML com campos nome, tipo e valor — `skills/scrape-analyze-page/scripts/summarize.py` · `summarize`
