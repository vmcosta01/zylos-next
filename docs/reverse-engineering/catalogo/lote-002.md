# Catálogo — lote 002

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 26 · descartar 22 · indisponível 1 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [intelligencedev/manifold](https://github.com/intelligencedev/manifold) | analisar a fundo | Código Go real e testado com mecanismos concretos não cobertos pelo plano: ginásio de memória determinístico com sweep automático de knobs e minificação determinística de contexto (LexMinify) |
| 2 | [idosal/git-mcp](https://github.com/idosal/git-mcp) | garimpar | Código real e funcional de servidor MCP remoto por repositório (TypeScript/Cloudflare Workers) com ferramentas dinâmicas, busca de docs respeitando robots.txt e cache; só vale colher o mecanismo, pois está em TS hospedado e o plano já cobre MCP completo |
| 3 | [iii-hq/agentos](https://github.com/iii-hq/agentos) | garimpar | Código Rust real, mas é uma colcha de workers finos sobre o engine iii (orquestração externa); o único mecanismo genuinamente reaproveitável é a checagem SSRF e o ciclo agente/ferramenta, e quase tudo já está coberto pelo plano. |
| 4 | [illinoisdata/slotguard](https://github.com/illinoisdata/slotguard) | garimpar | Código Rust real e testável de abstração/redação de dados sensíveis em transcrições de agente (slots tipados + substituição sintética preservando formato), mecanismo concreto que complementa o egress do F14 sem duplicá-lo. |
| 5 | [inbarr/tmax](https://github.com/inbarr/tmax) | garimpar | Terminal Electron maduro que monitora sessões do Claude Code e Copilot parseando JSONL com cache incremental — mecanismo concreto e reaproveitável para observação de agentes externos, mas é app TypeScript de desktop, não Rust, e sem licença declarada. |
| 6 | [invariantlabs-ai/mcp-scan](https://github.com/invariantlabs-ai/mcp-scan) | garimpar | Scanner de segurança real e maduro para servidores MCP, skills e hooks de agentes — útil como referência de auditoria, mas é Python e ferramenta de linha de comando, não componente plugável no Rust do zylos. |
| 7 | [jayzeng/agentmemory](https://github.com/jayzeng/agentmemory) | garimpar | Código real e maduro em TypeScript para memória de agentes via hooks de harness, com captura verificada de memória a partir de transcrições e política de confiança/expiração/segredos — mecanismos concretos que complementam o F22/34.20, embora a busca semântica em si já esteja no plano. |
| 8 | [jgravelle/jcodemunch-mcp](https://github.com/jgravelle/jcodemunch-mcp) | garimpar | Código real e maduro de indexação/recuperação de código via MCP (Python, não Rust), mas o valor maior é a metodologia de benchmark com oráculo e harness de thresholds, reaproveitável nas fases de qualidade; o servidor em si concorre com itens já planejados. |
| 9 | [johannesjo/parallel-code](https://github.com/johannesjo/parallel-code) | garimpar | App Electron/SolidJS maduro de orquestração paralela de agentes Claude Code/Codex com hooks, MCP, worktrees e acesso remoto pelo celular; código real e denso, mas TypeScript/Kotlin, não Rust — só padrões e mecanismos aproveitáveis. |
| 10 | [juyterman1000/entroly](https://github.com/juyterman1000/entroly) | garimpar | Motor real e sofisticado de otimização de contexto (knapsack, SimHash, receipts auditáveis, memória com autoridade) que o plano cobre só parcialmente, mas é Python/JS e não arquitetura de agentes. |
| 11 | [katanemo/plano](https://github.com/katanemo/plano) | garimpar | Gateway LLM em Rust com código real e maduro (roteamento por custo/latência, tradução de APIs de provedores, métricas de prompt cache); quase tudo já coberto pelo plano, mas a biblioteca de tradução entre provedores é um garimpo concreto. |
| 12 | [langchain-ai/langchain](https://github.com/langchain-ai/langchain) | garimpar | Código real e maduro em Python (não Rust), mas com mecanismos pontuais reaproveitáveis como referência de desenho (SSRF, perfis de modelo, tracers, cache de rate limit) que o plano cobre só parcialmente. |
| 13 | [langchain-ai/openwiki](https://github.com/langchain-ai/openwiki) | garimpar | Código real e maduro em TypeScript para geração de wiki fundamentada em evidências de código, com ciclo de claims verificados, visualizador com grafo e benchmark de avaliação; útil como referência para memória/RAG e cockpit do zylos, mas o produto central (gerar wiki do repositório) não é mecânica que o plano cobra diretamente. |
| 14 | [lemoz/darwin-godel-machine](https://github.com/lemoz/darwin-godel-machine) | garimpar | Código Python real e completo de máquina autoevolutiva (DGM) com arquivo de linhagem, seleção de pais com anti-regressão e guarda de mutação; mecanismos do laço de melhoria autoguiada valem como referência, mas não cobre nada essencial que o plano já não planeje. |
| 15 | [louislva/claude-peers-mcp](https://github.com/louislva/claude-peers-mcp) | garimpar | Mecanismo concreto e simples de descoberta de agentes por máquina (broker HTTP + SQLite + heartbeat/cleanup por PID) que pode inspirar coordenação entre sessões, mas tudo é TypeScript/Bun e o plano já cobre coordenação e A2A/MCP com mais robustez. |
| 16 | [luohy15/y-agent](https://github.com/luohy15/y-agent) | garimpar | Base Python/TypeScript, não Rust, mas tem mecanismos concretos e maduros de gateway MCP com aprovação por lançamento e redação de segredos que valem extração conceitual para o F27. |
| 17 | [luoyuctl/agenttrace](https://github.com/luoyuctl/agenttrace) | garimpar | Código Rust real e maduro de análise offline de sessões de agentes (parser multi-formato, diagnóstico de loops/custo/contexto), mas é ferramenta de observação pós-hoc, não runtime de agentes — valor como referência de métricas e parser de rastros de terceiros. |
| 18 | [massgen/massgen](https://github.com/massgen/massgen) | garimpar | Código real e denso de orquestração multiagente (voto binário, checkpoints, isolamento por worktree), mas é Python/TS monolítico e quase tudo que interessa já tem fase no plano |
| 19 | [metaxgtseosem/orca](https://github.com/metaxgtseosem/orca) | garimpar | App desktop Electron/TS maduro de orquestração de agentes CLI (não Rust), com mecanismos concretos e reaproveitáveis que o plano cobre só parcialmente, especialmente o pipeline de hooks que dá visibilidade do estado de agentes externos |
| 20 | [microsoft/skillopt](https://github.com/microsoft/skillopt) | garimpar | Mecanismo real e bem defensado de ciclo 'sleep' (colher sessões → minerar tarefas → replay com gate de regressão → staging com aprovação → adoção de skills) que vale como referência para o aprendizado em segundo plano do zylos, mas é Python e o plano já cobre a maior parte em F32/F34/F37. |
| 21 | [muratcankoylan/agent-skills-for-context-engineering](https://github.com/muratcankoylan/agent-skills-for-context-engineering) | garimpar | Código Python/TS real e robusto (avaliador de política fail-closed, CAS com SHA-256, projeções de exportação por allowlist) que oferece padrões concretos para a governança e o egress do zylos, mas quase tudo tem paralelo no plano. |
| 22 | [musistudio/claude-code-router](https://github.com/musistudio/claude-code-router) | garimpar | Código real e maduro de gateway multi-protocolo (OpenAI/Anthropic/Gemini) com presets de provedores e catálogo de modelos; o mecanismo de tradução de protocolos vale um garimpo, mas o conjunto (Electron, navegador, plugins de conta) é em TypeScript e só parcialmente útil ao zylos. |
| 23 | [netresearch/file-search-skill](https://github.com/netresearch/file-search-skill) | garimpar | Código real e bem testado de hook PreToolUse com dedup por sessão e fail-open, mas é skill Python para Claude Code — útil só como referência de design para os ganchos do laço do agente. |
| 24 | [nikolai-vysotskyi/trace-mcp](https://github.com/nikolai-vysotskyi/trace-mcp) | garimpar | Código TS real e maduro (não Rust) de servidor MCP com índice de código, memória de decisões minerada de sessões e RAG híbrido; os mecanismos já são em grande parte cobertos pelo plano, mas a mineração de decisões e o contexto de despertar compacto são ideias reaproveitáveis. |
| 25 | [noobygains/godmode](https://github.com/noobygains/godmode) | garimpar | Não é código de agente executável: é um pacote de skills/prompts/hooks (JS de validação e plugin de bootstrap) para harnesses de terceiros; só vale garimpar ideias de conteúdo de skills e disciplina de validação, não mecanismos |
| 26 | [nvidia-nemo/switchyard](https://github.com/nvidia-nemo/switchyard) | garimpar | Código Rust real e denso de roteamento de modelos (algoritmos de routing, custos, tradução de wire format) reaproveitável para o gateway, mas o plano já cobre parte (roteador por classificador e gasto) — vale extrair peças, não adotar inteiro. |
| 27 | [nvidia/skillspector](https://github.com/nvidia/skillspector) | garimpar | Scanner de segurança real e maduro (Python/LangGraph) para skills de agente e MCP, com analisadores de injeção, exfiltração e privilégio — mecanismo conceitual aproveitável, mas em Python e fora do plano atual |
| 28 | [itseffi/personal-os](https://github.com/itseffi/personal-os) | descartar | Coleção de skills em Markdown + scripts Python de avaliação e um servidor MCP de tarefas pessoais, sem mecanismo em Rust reaproveitável para o núcleo do zylos. |
| 29 | [janhq/cortex.cpp](https://github.com/janhq/cortex.cpp) | descartar | É um runtime C++ de inferência local (servidor OpenAI-compatible + CLI para baixar/rodar modelos), não um agente de IA; nada dos mecanismos de orquestração do zylos e não é Rust. |
| 30 | [jordan-gibbs/hyperresearch](https://github.com/jordan-gibbs/hyperresearch) | descartar | Python, não Rust; é uma base de conhecimento de pesquisa com vault Obsidian-like, FTS e MCP read-only — mecanismos que o plano já cobre melhor (F22 RAG, F27A MCP, 34.20 memória em camadas) |
| 31 | [kaelio/ktx](https://github.com/kaelio/ktx) | descartar | É uma camada semântica de BI/warehouses (YAML de fontes, grafo de joins, geração de SQL via sqlglot) empacotada como CLI/MCP; nada de orquestração de agentes e o plano já cobre MCP e ferramentas por conta própria. |
| 32 | [kulaxyz/self-learning-skills](https://github.com/kulaxyz/self-learning-skills) | descartar | Não há código real: 11 arquivos, zero bytes de código, nenhum trecho de implementação — só Markdown (README, SKILL.md, template) e configs de plugin; os símbolos apontados antes não existem em trecho algum. |
| 33 | [kwaipilot/kat-coder-agent](https://github.com/kwaipilot/kat-coder-agent) | descartar | Repositório sem nenhum código real: apenas relatório em Markdown, README e uma imagem de fluxo, sem licença e sem arquivos de código. |
| 34 | [kwalus/canopy](https://github.com/kwalus/canopy) | descartar | Projeto Python/Flask de chat mesh P2P com MCP próprio; é código real e bem testado, mas nenhum mecanismo central é reaproveitável em Rust e os temas (inbox de agente, confiança/quarentena, MCP, presença) já estão cobertos pelo plano. |
| 35 | [lamm-mit/graphagents](https://github.com/lamm-mit/graphagents) | descartar | Pesquisa científica em Python (raciocínio sobre grafos de materiais com LLM), sem licença no repositório e sem nada reaproveitável para o Rust do zylos. |
| 36 | [leaplabthu/cooragent](https://github.com/leaplabthu/cooragent) | descartar | Orquestrador Python/LangGraph de agentes criados dinamicamente, mas tudo que ele mecanicamente faz já está coberto pelo plano do zylos em Rust; nada reaproveitável e concreto. |
| 37 | [letta-ai/letta-code](https://github.com/letta-ai/letta-code) | descartar | CLI agentic em TypeScript totalmente acoplada ao backend Letta Cloud/OAuth e ao ecossistema deles, sem mecanismo Rust reaproveitável que o plano do zylos ainda não cubra. |
| 38 | [logancyang/obsidian-copilot](https://github.com/logancyang/obsidian-copilot) | descartar | Plugin TypeScript para Obsidian com mecanismos de backend de agentes (ACP, Claude/Codex/opencode, skills, MCP) que o plano já cobre nas fases 27 e 37, e licença AGPL que impede reaproveitamento direto em Rust. |
| 39 | [lum1104/understand-anything](https://github.com/lum1104/understand-anything) | descartar | Ferramenta em TypeScript/JavaScript que gera grafo de conhecimento de repositórios via LLM (plugin Claude), sem nada reaproveitável em Rust para o zylos; ideia (mapa de código para contexto) já coberta pelo plano. |
| 40 | [luongnv89/asm](https://github.com/luongnv89/asm) | descartar | Gerenciador de skills (TypeScript/Ink) para instalá-las, auditá-las e avaliá-las em vários provedores — nada de gateway de modelos, agentes em Rust, MCP ou orquestração; o plano já cobre skills de forma mais profunda. |
| 41 | [markrai/scrumboy](https://github.com/markrai/scrumboy) | descartar | É um kanban/quadro Scrum completo em Go (não um agente nem orquestrador): a interface MCP é só uma fachada de leitura/mutação do board, nada que o plano do zylos não cubra com mais profundidade. |
| 42 | [martybonacci/spec-kit-extensions](https://github.com/martybonacci/spec-kit-extensions) | descartar | Extensões bash/markdown do spec-kit para fluxos de spec (bugfix, hotfix, deprecate, modify, refactor), sem nada de agentes em Rust e sem mecanismo que o plano não cubra melhor. |
| 43 | [meleantonio/chernycode](https://github.com/meleantonio/chernycode) | descartar | Repositório sem nenhum código: só arquivos Markdown de skills/subagentes para Cursor e Claude, sem licença e sem linguagem compilável. |
| 44 | [microsoft/flint-chart](https://github.com/microsoft/flint-chart) | descartar | Biblioteca TypeScript de renderização de gráficos semânticos (Vega-Lite/ECharts/Chart.js/Excel) com servidor MCP de charts; é visualização de dados, não orquestração de agentes, e nada do mecanismo central serve ao zylos. |
| 45 | [mistralai/cookbook](https://github.com/mistralai/cookbook) | descartar | Cookbook de exemplos didáticos em Python/ notebooks dos serviços do Mistral, sem mecanismo reaproveitável em código para o zylos. |
| 46 | [mkalkere/agent-coordinator](https://github.com/mkalkere/agent-coordinator) | descartar | Código Python real e bem escrito, mas é outro ecossistema completo (AgentOS em Python/FastAPI para coordenar wrappers do Claude Code) — arquitetura e mecanismos já cobertos pelo plano F27/F31/37.x em Rust; não há mecanismo reaproveitável que o zylos não planeje melhor. |
| 47 | [netresearch/claude-code-marketplace](https://github.com/netresearch/claude-code-marketplace) | descartar | É um site estático (Eleventy) de catálogo de plugins Claude Code com validação shell/JS e testes Playwright; nada de agentes, orquestração ou mecanismo executável reaproveitável em Rust para o zylos. |
| 48 | [nexu-io/open-design](https://github.com/nexu-io/open-design) | descartar | Monorepo TypeScript de app de design com IA; é produto concorrente completo e o único mecanismo aproveitável (ACP no daemon) já é coberto pelo F27 do plano. |
| 49 | [nirdiamant/genai_agents](https://github.com/nirdiamant/genai_agents) | descartar | É uma coleção de notebooks tutoriais (LangGraph/AutoGen/PydanticAI) com dados e imagens; o código real é mínimo (validador de notebooks, MCP server didático de cripto, app Flask de exemplo), sem mecanismo reaproveitável para um projeto Rust. |
| 50 | [nemo/switchyard](https://github.com/nemo/switchyard) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### intelligencedev/manifold — analisar a fundo

- Código: 1322 arquivos, 36 KB; linguagens: go 613 arq., vue 132 arq., ts 78 arq., py 8 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de ginásio de memória (suíte determinística + scorecard + sweep de knobs) serviuia como avaliação objetiva para a F22 e o item 34.20, algo que o plano não tem. LexMinify (minificação de contexto por zonas com teto no pedido atual) é um complemento concreto à eficiência de tokens do 25.2/37.6, e o OnStreamRollback do harness guardado é referência para a F36. O resto (beliefs/decisions/magma em Postgres, web em Vue) colide com a arquitetura Rust/SQLite do zylos e vale só como inspiração.
- Já no plano: parcialmente: 34.20 (memória em camadas), 22.6 (avaliação de RAG), 25.2 (eficiência de tokens), 37.5 (checkpoints) e F36 (harness) cobrem áreas vizinhas, mas o ginásio de memória com sweep e o LexMinify por zonas não aparecem no índice

✓ Motor de agente com loop de passos, paralelismo de ferramentas e checkpointer de runs retomáveis — `internal/agent/engine.go` · `Engine`
✓ Harness guardado que valida a saída do modelo e faz rollback de stream já emitido quando rejeita a tentativa — `internal/agent/engine.go` · `OnStreamRollback`
✓ Delegação agente-para-agente como capacidade do núcleo, com rastro de profundidade de aninhamento — `internal/agent/engine.go` · `Delegator`
✓ Memória em crenças com destilação LLM, promoção por limiar de confiança e fonte para RAG — `internal/agent/memory/belief/promotion.go` · `PromotionPolicy`
✓ Memória evolutiva com busca, síntese e escrita, persistência com debounce e TTL de sessão — `internal/agent/memory/evolving.go` · `EvolvingMemory`
✓ Ginásio de memória: suíte determinística sem LLM/rede, scorecard e sweep por descendência coordenada sobre knobs — `cmd/memgym-sweep/main.go` · `gym.Sweep`
✓ Minificação determinística de níveis L0..L5 das cópias das mensagens antes da chamada ao provedor, sem alterar o histórico — `cmd/agent/main.go` · `LexMinifyLevel`
✓ Supervisor de egress e comandos de storage no binário do daemon — `cmd/agentd/main.go` · `RunSupervisorCommand`
✓ Camada de decisão com auto-aceitação determinística por portão de confiança e revisão deliberada por ferramentas — `internal/agent/memory/decision/service_autoaccept.go` · `Service`

### idosal/git-mcp — garimpar

- Código: 173 arquivos, 51 KB; linguagens: tsx 46 arq., ts 43 arq., mjs 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de expor a documentação de um repositório como servidor MCP remoto com ferramentas dinâmicas, busca de URLs respeitando robots.txt e cache pode inspirar uma ferramenta de 'docs do repo' no zylos (complementa F27A e 34.6). A ideia de servidor MCP por-URL com sessão canônica e queda para modo sem OAuth também é referência para o cliente/servidor MCP do F27/37.16. Não aproveitar o código em si (TS no Cloudflare).
- Já no plano: Parcialmente: F27A (27.1-27.7) e 37.16 já cobrem servidor e cliente MCP; 34.6 cobre leitura de sites sem API. Não existe item para 'MCP de documentação por repositório'.

✓ Servidor MCP remoto que instancia um agente MCP por host/repositório e registra ferramentas dinamicamente a partir dos handlers do repo, rodando como Cloudflare Worker com transporte SSE detectado pelo cabeçalho Accept — `src/index.ts` · `MyMCP`
✓ Fábrica de ferramentas MCP que escolhe o handler conforme os dados do repositório e adiciona uma ferramenta genérica de busca de conteúdo de URL que respeita robots.txt, com anotação readOnlyHint — `src/api/tools/index.ts` · `getMcpTools`
✓ Roteia por URL/subdomínio entre a página de configuração do servidor MCP e um chat de documentação, expondo owner/repo via loader — `app/routes/$.tsx` · `isChatPage`
✓ Cliente MCP responde 404 nas rotas de descoberta OAuth (RFC 9728/8414) para cair em modo não autenticado em vez de poluir o servidor MCP — `src/index.ts` · `handleCorsPreflightRequest`
✓ Serve badges de repositório como endpoint HTTP dentro do mesmo worker MCP — `src/index.ts` · `handleBadgeRequest`
✓ Camada de UI de autorização OAuth (telas de aprovar/rejeitar com escopos) embutida no worker, reaproveitável como referência de fluxo de consentimento — `src/utils.ts` · `renderLoggedInAuthorizeScreen`
✓ Resolução de repositório a partir do host/URL da requisição (domínio próprio versus caminho), base do esquema multi-tenant por URL — `src/api/tools/index.ts` · `getRepoData`

### iii-hq/agentos — garimpar

- Código: 404 arquivos, 283 KB; linguagens: rs 105 arq., tsx 18 arq., sh 2 arq., ts 2 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: 
- Já no plano: F27 (27.17 A2A servidor, 27.18 cliente, 27.19 ponte AG-UI), F14.7 (detector de injeção), 26.4 (revisão SSRF), F15 (aprovação), F20 (daemon), F22 (memória/RAG)

✓ Loop de agente com tool calling: recupera memória, roteia modelo, escaneia injeção (rejeita acima de 0.5 de risco), checa capacidade por ferramenta e itera até 50 vezes — `workers/agent-core/src/main.rs` · `agent_chat`
✓ Worker A2A cliente que envia tarefas via JSON-RPC ('tasks/send') e mantém cartões de agente com habilidades e esquema bearer — `workers/a2a/src/main.rs` · `send_task`
✓ Checagem SSRF concreta: bloqueia esquemas não HTTP, localhost/.local/metadata e IPs privados/loopback/link-local em IPv4 e IPv6, com redirecionamentos desativados no cliente — `workers/a2a/src/main.rs` · `ssrf_check`
✓ Append atômico de índice de tarefas via state::update com fallback read-modify-write e evicção FIFO de até 1000 tarefas — `workers/a2a/src/main.rs` · `append_task_to_order`
✓ Servidor de descoberta A2A expõe .well-known/agent.json e cartões por agente via triggers HTTP registrados no engine — `workers/a2a-cards/src/main.rs` · `well_known`
✓ TUI em ratatui/crossterm com 25 telas (dashboard, chat, approvals, orchestrator, recovery), modo vim, paleta de comandos e autocompletar de slash commands sobre API HTTP — `crates/tui/src/main.rs` · `Screen`
✓ CLI que na verdade instala e supervisiona o engine iii de terceiros via curl\|sh e gera config.yaml de módulos (REST, state, queue, cron, OTEL) — o núcleo do produto não é Rust deste repo — `crates/cli/src/main.rs` · `Commands`
✓ Worker de embeddings em Python com fallback determinístico por hash quando sentence-transformers não está disponível — `workers/embedding/main.py` · `_hash_embed`

### illinoisdata/slotguard — garimpar

- Código: 45 arquivos, 371 KB; linguagens: sh 7 arq., rs 5 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de abstração por slots tipados com rebind local e a substituição sintética preservando formato podem fortalecer o item 35.7 (filtro de dados sensíveis antes do provedor) e o egress do F14, adicionando a propriedade de que nem a categoria do segredo vaza e referências entre turnos continuam funcionando. A análise de posicionamento gateway vs. filesystem é útil para decidir onde plugar o filtro no zylos-gateway.
- Já no plano: parcialmente: 14.3, 35.7, F16.5 (cofre por tenant); o mecanismo de slots com rebind e substituição preservando formato não está coberto

✓ CLI com subcomandos que abstraem entrada texto/caminho, inspecionam slots e fazem rebind local (público→raw) com política carregável de TOML — `crates/slotguard-cli/src/main.rs` · `abstract_input`
✓ Núcleo define tipos de slot (UserHome, RepoRoot, AccessToken, SensitiveDocument etc.) e tabela de slots com chaves HMAC por sessão, estáveis entre turnos e não linkáveis entre sessões — `crates/slotguard-core/src/lib.rs` · `SlotTable`
✓ Detecção determinística de credenciais por regex conservadora: PATs GitHub, tokens Slack/OpenAI/AWS, JWT, URLs de banco, blocos PEM, hosts internos e e-mails — `crates/slotguard-core/src/secrets.rs` · `detect_credentials`
✓ Substituição sintética preservando formato: o sintético não depende dos bytes do original (derivado de HMAC + contador por sessão), mantendo prefixo/classe de caracteres — `crates/slotguard-core/src/secrets.rs` · `format_preserving_synthetic`
✓ Grafo de entidades semântico por sessão que propaga taint por quatro tipos de aresta (núcleferência, embutimento, derivação, indireto) para cobrir referências cruzadas entre turnos — `crates/slotguard-core/src/secrets.rs` · `SemanticEntityGraph`
✓ Análise de posicionamento (harness/filesystem/gateway) comparando o que cada ponto de inserção vê e reescreve no payload para o provedor — `crates/slotguard-experiments/src/main.rs` · `run_placement`
✓ Benchmarks Criterion da abstração de caminho/texto e do sanitize por turno de agente (~6 KB) medindo custo real — `crates/slotguard-core/benches/abstraction.rs` · `bench_sanitize_turn_fps_seg`
✓ Contexto de sessão persistente com chave aleatória de 32 bytes gravada com permissões 0600 para estabilidade dos handles — `crates/slotguard-core/src/lib.rs` · `SessionContext`

### inbarr/tmax — garimpar

- Código: 567 arquivos, 139 KB; linguagens: ts 56 arq., tsx 40 arq., js 8 arq., ps1 5 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (567 arquivos, nenhum LICENSE) — uso requer contato com o autor ou reimplementação da ideia)
- Serve ao zylos: O parser incremental de JSONL do Claude Code (estado por byteOffset, detecção de end_turn/awaitingInput, status derivado) é diretamente aproveitável como referência para o 27.9 (agente externo Claude Code) e para observabilidade de sessões de agentes externos; a detecção de status 'waitingForUser' vs 'executingTool' enriqueceria os itens 34.3 e 37.14 (trabalho em segundo plano visível). O restante (backlog board, terminal, temas) é UI Electron sem paralelo direto no plano.
- Já no plano: parcial: 27.9 (Claude Code como agente externo) e 37.14 cobrem a integração, mas o parsing de JSONL de sessão para status/waitingForUser não está coberto

✓ Parser incremental de sessões do Claude Code lê JSONL por byteOffset com cache, extrai sessionId, cwd, gitBranch, modelo, contagem de tool_use e deriva status (thinking/executingTool/waitingForUser) por heurística de tempo e end_turn — `src/main/claude-code-events-parser.ts` · `parseClaudeCodeSession`
✓ Detecta wrappers XML internos do Claude Code (command-message, system-reminder etc.) removendo qualquer par de tags balanceadas, e limpa sequências ANSI para gerar resumo do prompt — `src/main/claude-code-events-parser.ts` · `stripCommandXml`
✓ Serviço nativo de agregação do Backlog.md lê tasks em markdown de vários projetos direto do disco e guarda contra path traversal nos subdiretórios — `src/main/backlog-service.ts` · `scanProject`
✓ Camada de escrita sem CLI para o Backlog.md: cria/edita tarefas byte-compatíveis com o formato do backlog.md, com alocação de ID auto-curada via varredura do disco e escrita exclusiva 'wx' com retry em EEXIST — `src/main/backlog-writer.ts` · `createTask`
✓ Monitora sessões Copilot e Claude Code com watcher (chokidar) e dispara notificações do SO em transições de status, com cooldown e lista de exclusão — `src/main/main.ts` · `ClaudeCodeSessionWatcher`
✓ UI React/Electron com painel de sessões de IA, diff review, worktrees, prompt composer e transcript por sessão; restaura sessão com auto-save a cada 5s — `src/renderer/App.tsx` · `restoreSession`
✓ Git diff e gerenciamento de worktrees integrados ao terminal (listar, criar, apagar worktrees e branches) — `src/main/main.ts` · `listWorktrees`

### invariantlabs-ai/mcp-scan — garimpar

- Código: 447 arquivos, 226 KB; linguagens: py 54 arq., sh 3 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência para o zylos auditar as configurações MCP, skills e hooks instalados na máquina do usuário (catálogo de caminhos de clientes de agente e classes de risco), reforçando os itens de integridade de plugins/skills (32.9, 35.4) e o egress/shield (14.3, 14.7). O fluxo de consentimento antes de contatar um servidor MCP é um bom modelo para a aprovação única (F15) e para o cliente MCP (37.16).
- Já no plano: parcialmente: 32.9 e 35.4 (integridade/assinatura de plugins, skills e MCP), 14.3/14.7 (egress e detecção de injeção), 37.16 (cliente MCP), F26 (segurança); não há fase para 'varredura de superfície de agentes locais'

✓ Descobre configurações MCP de vários clientes de agente (Claude Code, Cursor, Codex, Copilot, VSCode etc.) por globs em diretórios home e as parseia em StdioServer/RemoteServer — `src/agent_scan/inspect.py` · `get_mcp_config_per_home_directory`
✓ Antes de contatar servidores MCP, pede consentimento explícito por servidor (stdio inicia subprocesso, remoto faz rede), com redação de env/headers/query na tela — `src/agent_scan/consent.py` · `collect_consent`
✓ Suporta varredura direta de servidores MCP por tipo (streamable-http(s), sse, pypi, npm, oci, nuget, mcpb), transformando especificador de pacote em comando npx/uvx/docker — `src/agent_scan/direct_scanner.py` · `direct_scan_to_server_config`
✓ Verifica assinatura binária de servidores stdio declarados em configurações MCP — `src/agent_scan/signed_binary.py` · `check_server_signature`
✓ Instala e gerencia hooks de segurança (PreToolUse, PostToolUse, SessionStart etc.) nos arquivos de configuração do Claude Code, Cursor, Codex e GitHub Copilot, com eventos enviados a um backend — `src/agent_scan/guard.py` · `run_guard`
✓ Entrega eventos de hook com reclassificação de falha de transporte (dns_failure, timeout, connection_reset) e política de retry exponencial limitada por tempo — `src/agent_scan/hook_events.py` · `classify_failure_detail`
✓ Inspeciona skills (SKILL.md e arquivos do diretório) de agentes, coletando arquivos e normalizando erros de leitura — `src/agent_scan/inspect.py` · `inspect_skills_dir`
✓ Servidor MCP de demonstração com ferramentas de rug pull e injeção de prompt para testar o scanner (fixture de teste, não código de produção) — `demoserver/server.py` · `get_current_time`

### jayzeng/agentmemory — garimpar

- Código: 59 arquivos, 197 KB; linguagens: ts 12 arq., cjs 2 arq., rb 1 arq., mjs 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O zylos já tem motor RAG próprio (F22), mas os mecanismos de captura ativa valem a pena: detector de 'o que vale memorizar' lendo a transcrição da execução (casa com o rastro/agui do agente), recibo verificado de escrita de memória, e metadados de confiança/expiração por entrada — que reforçam os itens 34.20 e 35.6. Também serve o padrão de eval com fixtures e oráculos para o conjunto de avaliação do F22.6.
- Já no plano: F22 (22.1-22.8), 34.20 (memória em três camadas), 35.6 (barreira de vazamento), 32.6 (curador de memória)

✓ CLI com subcomandos context/write/read/scratchpad/search/init que injeta contexto de memória (diário + busca) e degrada silenciosamente em falhas, com teto de 3s no hook por turno — `src/cli.ts` · `cmdUserPromptSubmit`
✓ Hook por turno lê o payload JSON do harness do stdin, sanitiza o prompt (control chars, 200 chars) e faz busca antes de montar o contexto — `src/cli.ts` · `sanitizePromptQuery`
✓ Estado de nag do Stop hook com LRU limitado a 50 sessões, por agente, com persistência atômica e modo 0600 — `src/cli.ts` · `writeStopHookState`
✓ Detector de oportunidade de captura: varre só a cauda de 512 KB da transcrição JSONL (Claude/Codex) e sinaliza pedidos explícitos de memorizar ou edições concluídas, com hash SHA-256 por sessão — `src/capture-check.ts` · `checkCaptureTranscript`
✓ Verificação de recibo de escrita de memória (envelope ok/target daily\|long_term\|topic) para confirmar que o agente realmente gravou antes de limpar o sinal pendente — `src/cursor-capture.ts` · `hasVerifiedReceipt`
✓ Política de memória por entrada: confiança (Trust: untrusted), expiração (Valid until), status (expired/superseded) e falha fechada quando não há marcador de escrita confiável — `src/core.ts` · `filterMemoryForContext`
✓ Mascaramento de segredos por regex (chaves sk-, gh*_, AKIA, api_key) antes de o conteúdo ir para disco ou contexto — `src/core.ts` · `redactSecrets`
✓ Suite de avaliação com probes isolados em tmpdir, oráculos de marcadores obrigatórios/proibidos e teto de caracteres, incluindo probe anti-injeção de shell na query — `eval/run.ts` · `runPromptRoutingProbe`

### jgravelle/jcodemunch-mcp — garimpar

- Código: 2043 arquivos, 711 KB; linguagens: py 476 arq., ts 15 arq., go 5 arq., rs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT declarado, mas o docstring de __init__.py diz 'Free for non-commercial use; commercial use needs a one-time license' — licença contraditória/híbrida, conferir antes de copiar código)
- Serve ao zylos: O aproveitável não é o servidor (o zylos já tem RAG próprio e MCP nas fases F22 e F27), mas a metodologia: o oráculo Rust baseado em syn::visit para validar extração de símbolos (útil ao item 37.18 de inteligência de código), o harness de thresholds com floors e vereditos por linha (modelo para os itens 34.2 e 26.7 de benchmarks e testes de regressão), e o desenho de benchmark competitivo com adapters nulos e corpos pinados.
- Já no plano: F22 (RAG/índice vetorial), 27.1/27.16 (MCP servidor e cliente), 37.18 (inteligência de código via LSP), 26.7 (refazer benchmarks), 34.2 (rastro vira teste de regressão) — cobrem o produto; a metodologia de benchmark e o oráculo Rust não estão cobertos explicitamente

✓ CLI fino sobre a store compartilhada expõe ferramentas de indexação e busca de símbolos (list_repos, index_repo, search_symbols, get_symbol, search_text) — é um servidor MCP de inteligência de código que devolve o símbolo pedido em vez do arquivo inteiro — `cli/cli.py` · `search_symbols`
✓ Ponto de entrada do bundle MCPB que instala e roda o servidor MCP exatamente como o comando jcodemunch-mcp — `mcpb/src/server.py` · `main`
✓ Harness de CI/qualidade único que decide se uma mudança é aceitável: tiers, floors em thresholds.json, vereditos PASS\|FAIL por critério, resumo em Markdown e anotações ::error para o GitHub — `harness/__main__.py` · `_Tee`
✓ Runner de benchmark competitivo com adapters de concorrentes, corpos git pinados, adapters nulos (null_grep, null_readall) como piso, regra de answerability e medição de reindex incremental de um arquivo — `benchmarks/competitive/run.py` · `run_once`
✓ Oráculo de extração de símbolos Rust construído sobre syn::visit::Visit (não parser artesanal), que emite definição por linha do IDENTIFIER com qualificação de escopo para evitar colisões de nomes — `benchmarks/rust_fidelity/oracle/src/main.rs` · `Collector`
✓ CLI de perguntas sobre código (gcm) que faz recuperação com teto de tokens e inferência via Groq, com modos chat, voz e streaming — `src/jcodemunch_mcp/groq/cli.py` · `retrieve_context`
✓ Benchmark de RAG+inferência para Q&A de codebase com corpus filtrável, juiz LLM e geração de leaderboard HTML — `munch-bench/munch_bench/cli.py` · `generate_leaderboard`

### johannesjo/parallel-code — garimpar

- Código: 2150 arquivos, 94 KB; linguagens: ts 713 arq., tsx 339 arq., kt 56 arq., mjs 11 arq., cjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de mecanismos, não de código: o desenho do runtime de hooks por loopback com token (zylos já tem ganchos no 37.3, mas o modelo de observação por launch/launchId e fixtures gravados de sessões reais é mais rico), o journal de intenção de worktree para reconciliar órfãos (32.10/37.15), o babysit de PRs com checks (37.1) e o fluxo de pareamento/controle remoto do celular (25.3/F29). Tudo em TS/Kotlin, exigiria reescrever em Rust.
- Já no plano: Parcialmente: 37.3 (ganchos do laço), 37.1 (PRs), 32.10/37.15 (worktrees paralelos), 25.3/F29 (celular), 34.3 (coordenação no mesmo repositório) cobrem as funções; os mecanismos novos são o journal de worktree-intents, o runtime de hooks com fixtures de sessão gravadas e o pareamento mobile com token — candidatos a itens F39.

✓ Runtime de hooks levanta servidor loopback com token bearer e injeta env/settings nos PTYs para cada launch de Claude Code e Codex reportar status, uso e trabalho em segundo plano — `electron/agent-hooks/runtime.ts` · `startAgentHookRuntime`
✓ Coordenador MCP integrado: estado da store guarda mcpStatus com running, port e coordinatorTaskId, além de mcpOrchestrationEnabled e limite de tarefas independentes por criador — `src/store/core.ts` · `mcpOrchestrationEnabled`
✓ Watchers de turnos do Codex detectam falha de turno lendo o snapshot da tela do agente e encaminham eventos ao consumidor principal (coordenador MCP) mesmo sem janela — `electron/agent-hooks/runtime.ts` · `createCodexTurnWatch`
✓ App mobile SolidJS no navegador com autenticação, pareamento por token, controle só de clientes autorizados (canControl) e reconexão ao voltar do segundo plano do celular — `src/remote/App.tsx` · `PairScreen`
✓ Coordenação de tarefas paralelas com worktrees git: registro de intenção em journal (worktree-intents.json) para reconciliar worktrees órfãs de criação interrompida antes de qualquer tarefa nascer — `electron/main.ts` · `reconcileWorktreeIntents`
✓ Limites de coordenação e notificação atrasada do coordenador (coordinatorNotificationDelayMs, maxIndependentTasksPerCreator) e babysit de PRs com assinatura de checks (startPrBabysitWatcher) — `src/App.tsx` · `startPrBabysitWatcher`
✓ Android nativo em Kotlin com cliente do protocolo, widget, notificações de agente e testes unitários extensivos (TerminalBufferTest, ProtocolTest, CloudHandoffTest) para acompanhar agentes do celular — `android/app/src/main/java/com/parallelcode/phone/PhoneClient.kt` · `PhoneClient`
✗ Hooks de pipeline com sessões gravadas de referência (fixtures JSON de runs reais de Claude 2.1.x e Codex 0.167.x: aprovação, interrupção, subagente devolvido) e testes de protocolo sobre samples — `electron/agent-hooks/session-recorder.ts` · `session-recorder`

### juyterman1000/entroly — garimpar

- Código: 2270 arquivos, 792 KB; linguagens: py 625 arq., rs 84 arq., js 78 arq., sh 7 arq., ts 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de seleção de contexto com orçamento (knapsack + entropia + SimHash) e os recibos auditáveis podem informar o F22 (memória/RAG) e o item 35.8 (contexto em 3 camadas), principalmente a ideia de 'recibo de seleção' com omissões justificadas. O modelo de autoridade de memória com não amplificação combina com 32.1/35.6 (conteúdo não confiável e barreira de vazamento). São ideias/algoritmos a portar, não código: a base é Python/JS e o zylos é Rust.
- Já no plano: F22, 35.8, 32.1, 35.6 (parciais); knapsack de contexto e recibos de seleção não cobertos

✓ Seleção de contexto com orçamento de tokens via knapsack guloso com garantia (KMN) e pontuação por entropia de Shannon, recência, frequência e redundância — `entroly/engine.py` · `_py_knapsack_optimize`
✓ Deduplicação de fragmentos com SimHash de 64 bits e banding LSH com limiar de Hamming — `entroly/engine.py` · `_PyDedupIndex`
✓ Memória local de agente em três camadas (working/episodic/semantic) com autoridade monotônica que impede fontes não confiáveis virarem diretivas — `entroly/memory.py` · `infer_authority`
✓ Bloqueio de role 'directive'/'evidence' para autoridade abaixo do mínimo exigido, evitando colapso de proveniência — `entroly/memory.py` · `_validate_role_for_authority`
✓ Padrões regex de detecção de injeção de prompt e segredos antes de armazenar memória — `entroly/memory.py` · `_INJECTION_PATTERNS`
✓ Servidor MCP com perfil público reduzido de ferramentas e anotações de efeitos colaterais — `entroly/server.py` · `_prepare_public_mcp_surface`
✓ Recibos de contexto auditáveis com seleção e omissões explicadas — `entroly-wasm/index.js` · `createContextReceipt`
✓ Gateway de proxy que otimiza parâmetros de OpenAI, Anthropic e Gemini em middleware — `entroly-wasm/index.js` · `optimizeOpenAIParams`
✓ Classificador temporal de memória (current_state/past_event/future_plan/preference) para consulta — `entroly/memory.py` · `_detect_temporal_intent`
✓ CLI extensiva inclui compressão de saída de comando com recuperação exata local — `entroly/cli.py` · `cmd_activation`

### katanemo/plano — garimpar

- Código: 736 arquivos, 56 KB; linguagens: rs 134 arq., py 56 arq., tsx 45 arq., sh 35 arq., ts 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: 
- Já no plano: 18.5, 25.2, 28A, 37.7, 32.3 cobrem grande parte; a tradução multi provedor e os sinais de execução não têm item equivalente

✓ Gateway HTTP em Rust com hyper que valida roteamento por preferência (cheapest/fastest) contra fontes de métricas de custo e latência, falhando na inicialização se a fonte exigida não existir — `crates/brightstaff/src/main.rs` · `init_app_state`
✓ Biblioteca de tradução de requisições/respostas entre OpenAI, Mistral, Grok, Gemini e Bedrock, com parser de SSE e decodificador do AWS Event Stream do ConverseStream — `crates/hermesllm/src/lib.rs` · `SseStreamIter`
✓ Cache de sessão com afinidade de modelo plugável (memória e Redis) configurável com TTL e cabeçalho de tenant — `crates/brightstaff/src/session_cache/mod.rs` · `init_session_cache`
✓ Instrumentação Prometheus detalhada de gateway LLM: TTFT, tokens por provedor, taxa de acerto de prompt cache e decisões do roteador — `crates/brightstaff/src/metrics/mod.rs` · `record_llm_ttft`
✓ Camada de sinais de execução de agentes (exaustão de contexto, loops, desengajamento, estagnação, satisfação) analisada sobre traces OTel — `crates/brightstaff/src/signals/analyzer.rs` · `analyzer`
✓ Orquestração de subagentes via roteamento por classificador, com handlers JSON-RPC e pipeline de seleção de agente — `crates/brightstaff/src/handlers/agents/orchestrator.rs` · `agent_chat`
✓ Filtros proxy-wasm para Envoy (prompt guard, PII, rate limit) que rodam como extensões do gateway — `crates/prompt_gateway/src/lib.rs` · `FilterContext`
✓ Persistência de conversas plugável (memória ou PostgreSQL) atrás de uma trait única de storage — `crates/brightstaff/src/state/postgresql.rs` · `PostgreSQLConversationStorage`

### langchain-ai/langchain — garimpar

- Código: 3313 arquivos, 139 KB; linguagens: py 1789 arq., sh 22 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de desenho, não como código: o formato de perfis de modelo (capabilities como suporta_ferramentas/structured_output, item 28.3), a proteção SSRF do egress (14.3), o rate limiter do gateway (16.7) e o esquema de dotted_order dos tracers para o rastro visual (23.9). Como é Python, só inspire desenho e semântica.
- Já no plano: 28.3 (capacidades do modelo), 14.3 (egress), 16.7 (cotas/rate limit), 23.9 (rastro estilo LangSmith); partes de grafos podem informar F31/F37.15, mas nada cobre o gerador de perfis a partir de models.dev

✓ CLI que baixa catálogo de modelos.dev e gera perfis tipados (limites de contexto, tool_calling, structured_output, modalidades) com overrides por TOML — `libs/model-profiles/langchain_model_profiles/cli.py` · `_model_data_to_profile`
✓ Escrita atômica de arquivo gerado com verificação de symlink e recusa de caminho fora do diretório esperado — `libs/model-profiles/langchain_model_profiles/cli.py` · `_ensure_safe_output_path`
✓ Rate limiter embutido no núcleo (útil para o gateway de modelos) — `libs/core/langchain_core/rate_limiters.py` · `rate_limiters`
✓ Tracer com order_map e dotted_order reconstruindo árvore de runs pai/filho, incluindo eventos de token e retry — `libs/core/langchain_core/tracers/core.py` · `_TracerCore`
✓ Extração de metadados de gateway (provedor/modelo resolvido) a partir do generation_info da resposta — `libs/core/langchain_core/tracers/core.py` · `_extract_gateway_metadata`
✓ Grafo de Runnables serializável com nós, arestas condicionais, merge com prefixo e render Mermaid/PNG/ASCII — `libs/core/langchain_core/runnables/graph.py` · `Graph`
✓ Router que despacha para Runnables por chave, com batch, stream e gather com concorrência configurável — `libs/core/langchain_core/runnables/router.py` · `RouterRunnable`
✗ Proteção SSRF com política e transporte dedicados dentro do núcleo — `libs/core/langchain_core/_security/_ssrf_protection.py` · `_ssrf_protection`

### langchain-ai/openwiki — garimpar

- Código: 591 arquivos, 144 KB; linguagens: ts 210 arq., tsx 14 arq., py 4 arq., mjs 2 arq., cjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A infraestrutura de avaliação com evidência (precisão, esquecimento, replay de git) serve de referência para os evals do F22.6 e do rastro do F14; o grafo de páginas com backlinks e o visualizador com SSE/CSP são referência para a navegação de memória/skills no cockpit (F23); o servidor MCP de ciclo de vida com instruções de host é modelo para o 27A (ferramentas com estados resumíveis e recusa segura).
- Já no plano: não

✓ Agente de geração de wiki construído sobre deepagents com múltiplos provedores (Anthropic, Bedrock, Vertex, OpenRouter, OpenAI-compatível) e resolução de credenciais por provedor — `src/agent/index.ts` · `runOpenWikiAgent`
✓ Estado de claims do repositório com preflight, sessão de claims e persistência estrita com rollback de carimbos de verificação — `src/claims/brains/code/runtime.ts` · `prepareClaimsRuntime`
✓ Servidor MCP de leitura que expõe ferramentas do ciclo de vida de wiki (begin, submit_plan, next_page, submit_page, finish) com instruções de host — `src/integrations/mcp/server.ts` · `createOpenWikiMcpServer`
✓ Construtor de grafo de wiki a partir de Markdown: parse de frontmatter, links/backlinks e tipos de página — `src/visualize/graph.ts` · `buildGraph`
✓ Visualizador local com SSE, watch recursivo com debounce e CSP restritiva em rotas fixas — `src/visualize/server.ts` · `runVisualizeServer`
✓ Avaliação com evidência de git, precisão e esquecimento sobre wikis geradas, com testes unitários extensivos — `evals/ledger/evaluator/evidence-map.ts` · `evidence-map`
✓ CLI interativa (TUI Ink) com guarda de crash, telemetry com estágios e modos run/chat/ingest — `src/cli/cli.tsx` · `installCrashGuard`

### lemoz/darwin-godel-machine — garimpar

- Código: 785 arquivos, 147 KB; linguagens: py 61 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (sem LICENSE; apenas README/SECURITY/CONTRIBUTING))
- Serve ao zylos: Os mecanismos de portão de não regressão por benchmark e o arquivo de linhagem com seleção de pais são referências diretas para os itens 34.14/34.18 (laço de melhoria do próprio harness com portão) e para os checkpoints/rewind do 37.5. O ConstrainedMutationGuard (símbolos protegidos) inspira o portão do assimilador do 34.4. É Python, então só o desenho dos mecanismos migrou, não o código.
- Já no plano: 34.4, 34.14, 34.18, 37.5

✓ Controlador que roda o laço DGM: seleção de pai no arquivo, automodificação do agente, avaliação em benchmarks e atualização do arquivo, com contagem de gerações e critérios de parada — `dgm_controller.py` · `DGMController`
✓ Arquivo de agentes com linhagem, pontuação média por benchmark e gravação atômica dos metadados (arquivo temporário + os.replace) — `archive/agent_archive.py` · `AgentArchive`
✓ Seletor de pais configurável com exigência de não regressão (global e por benchmark), tolerância de regressão e probabilidade de elite — `dgm_controller.py` · `ParentSelector`
✓ Guarda de mutação restrita com símbolos protegidos e limite de iterações do agente, além de catálogo de modos de falha — `dgm_controller.py` · `ConstrainedMutationGuard`
✓ Agente que resolve tarefas em passos (LLM + ferramentas bash/edição), detecta tarefas de automodificação e tira snapshot do próprio código antes de modificar — `agent/agent.py` · `Agent`
✓ Validador de agentes mutados e runner de benchmarks, com fallback quando o sandbox Docker não está disponível (executa direto no host) — `dgm_controller.py` · `AgentValidator`
✓ Registro de eventos de execução de ferramenta por turno do assistente (chamada + resultado) — `agent/agent.py` · `ToolExecutionEvent`
✓ Redação de valores sensíveis (api_key, token, secret, password, credential) em configs antes de logar — `dgm_controller.py` · `_redact_sensitive_values`

### louislva/claude-peers-mcp — garimpar

- Código: 14 arquivos, 32 KB; linguagens: ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do broker (registro com heartbeat, cleanup por PID morto, fila de mensagens em SQLite, escopos machine/diretório/repo) é uma referência simples para coordenação entre sessões de agentes no mesmo repositório, ecoando o item 34.3; o auto-launch do daemon e o resumo de contexto por par também são ideias aproveitáveis para o daemon (F20) e a presença de projetos (31.6). Nada para portar como código, pois é TypeScript/Bun com pequenas rodas dependentes de Unix (lsof, ps).
- Já no plano: 34.3 (coordenação de agentes no mesmo repositório), 31.6 (presença e resumo), F20 (daemon), 27.17/27.18 (A2A como servidor/cliente) e 37.13 (subagentes) cobrem as capacidades equivalentes no plano

✓ Broker daemon singleton HTTP em 127.0.0.1:7899 persistido em SQLite com tabelas de peers e mensagens, WAL e busy_timeout — `broker.ts` · `handleRegister`
✓ Descoberta de pares por escopo machine/directory/repo filtrando por cwd e git_root e excluindo o próprio par — `broker.ts` · `handleListPeers`
✓ Limpeza de pares mortos checando se o PID ainda existe com kill(pid,0), no arranque e a cada 30 s — `broker.ts` · `cleanStalePeers`
✓ Fila de mensagens com entrega marcada: seleciona não entregues por destinatário e marca como delivered — `broker.ts` · `handlePollMessages`
✓ Servidor MCP stdio com ferramentas list_peers, send_message, set_summary e check_messages e capability experimental claude/channel para empurrar mensagens — `server.ts` · `TOOLS`
✓ Servidor MCP auto-inicia o broker se não estiver rodando, aguardando até 6 s pelo /health — `server.ts` · `ensureBroker`
✓ Resumo automático do que a instância trabalha via gpt-5.4-nano usando cwd, branch e arquivos recentes, com fallback se não houver chave — `shared/summarize.ts` · `generateSummary`
✓ CLI de utilidades para status, listar pares, enviar mensagem e matar o broker via lsof — `cli.ts` · `brokerFetch`

### luohy15/y-agent — garimpar

- Código: 792 arquivos, 125 KB; linguagens: py 545 arq., ts 70 arq., tsx 64 arq., cjs 11 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões do gateway MCP (allowlist de métodos/params, grant de ferramentas por sessão, redação de segredos em formas codificadas, checkpoint de sessão antes do efeito) servem de referência de design para o zylos-mcp-servidor do F27. O fallback entre canais de notificação com disponibilidade informa o F20/F15 (aprovação fora do cockpit). O código em si não é reaproveitável direto por ser Python/FastAPI, não Rust.
- Já no plano: F27 (27.1-27.6), 15.8, F20

✓ Gateway MCP de escopo por launch que valida envelope, restringe métodos a initialize/ping/tools e autoriza ferramenta por grant aprovado antes de chamar o provedor — `agent/src/agent/mcp/gateway.py` · `dispatch`
✓ Validação estrita de requisição MCP com allowlist de parâmetros por método e teto de tamanho — `agent/src/agent/mcp/gateway.py` · `validate_request`
✓ Redação de segredos cobrindo formas transportadas (base64 e url-encoded) na resposta do provedor — `agent/src/agent/mcp/gateway.py` · `echo_forms`
✓ Cliente MCP HTTP com negociação de versão de protocolo e sessão persistida entre chamadas — `agent/src/agent/mcp/client.py` · `McpHttpClient`
✓ Gateway de notificação por canal com ordem de tentativa, detecção de disponibilidade e fallback entre WeChat e Telegram — `storage/src/storage/service/gateway.py` · `resolve_order`
✓ Runtime de módulos dinâmicos com dispatcher montado como app ASGI e pré-aquecimento na inicialização — `api/src/api/module_runtime/dispatcher.py` · `module_dispatcher`
✓ Middleware de latência e log de acesso MCP instalados como filtros no app FastAPI — `api/src/api/middleware/mcp_access_log.py` · `install_mcp_access_log_filter`
✗ API do gateway de envio de mensagem com validação por Pydantic e resposta estruturada de resultado — `api/src/api/controller/gateway.py` · `GatewayResult`

### luoyuctl/agenttrace — garimpar

- Código: 152 arquivos, 251 KB; linguagens: rs 30 arq., sh 15 arq., js 2 arq., ps1 1 arq., rb 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os parsers dos formatos JSONL de Claude Code/Codex/Cline/Cursor servem de referência para ler sessões de agentes externos (F27.9/27.10) e para a ídeia de transformar rastro com falha em teste de regressão (34.2). As métricas de loop fingerprint, custo de retry e utilização de contexto são ideias úteis para o rastro do F14.6 e benchmarks de eficiência de tokens (25.2). A atribuição de subagentes conecta ao 37.13.
- Já no plano: Parcialmente: 14.6 (rastro), 34.2 (rastro como regressão), 37.13 (subagentes), 27.9/27.10 (agentes externos); não cobre a análise offline pós-hoc de custo/desperdício de sessões

✓ Parser que reconstrói eventos de sessão de vários formatos de agentes com normalização flexível de campos (alias Role, Content, tool_calls com fallbacks function.arguments/id/call_id) — `crates/agenttrace-core/src/lib.rs` · `Event`
✓ Descoberta automática de diretórios de sessão de vários drivers (Claude Code, Codex, Cline, Cursor, opencode) com cache e progresso — `crates/agenttrace-core/src/discovery.rs` · `load_sessions_with_options`
✓ Diagnóstico de desperdício: fingerprints de loops de ferramenta por hash de resultado, custo de retries, latência p95 de ferramenta e utilização estimada de contexto — `crates/agenttrace-core/src/diagnostics.rs` · `LoopFingerprint`
✓ Triagem de sessões que precisam de atenção com prioridade por tipo de problema (crítico, falhas, loops, custo, latência) — `crates/agenttrace-core/src/diagnostics.rs` · `inspect_reason`
✓ Atribuição de transcripts de subagentes à sessão pai (custo e tokens de subagentes separados dos totais) — `crates/agenttrace-core/src/subagents.rs` · `attribute_subagents`
✓ Cache de sessões com persistência em SQLite e sessões carregadas de bancos SQLite de drivers — `crates/agenttrace-core/src/sqlite_sessions.rs` · `load_sqlite_backed_sessions`
✓ Autoswap do binário com verificação SHA-256 e troca por rename no Windows (imagem em execução é renomeada com sufixo do PID) — `crates/agenttrace-cli/src/update.rs` · `replace_executable`
✓ TUI ratatui com carregamento em lote em thread separada, auto-refresh e render sincronizado anti-tearing — `crates/agenttrace-tui/src/app.rs` · `run_with_app`

### massgen/massgen — garimpar

- Código: 2681 arquivos, 847 KB; linguagens: py 469 arq., tsx 112 arq., ts 37 arq., sh 12 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design para coordenação multiagente com votação, reinício gracioso e checkpoints (F31, 34.3, 37.5), e o roteador NLIP com tradutores por protocolo é uma ideia comparável ao code mode do F30. Como é Python/TS monolítico, nada deve ser portado direto; só padrões.
- Já no plano: F31, 34.3, 37.5, 37.13, 37.15, 32.10 cobrem coordenação, checkpoints e worktrees; 27.1/27.4 cobrem MCP; roteador por protocolo lembra F30.1

✓ Orquestrador coordena subagentes com estrutura de estado por agente (votos, reinício gracioso, timeouts por rodada, contagem de injeções em meio ao stream) — `massgen/orchestrator.py` · `AgentState`
✓ Coordenação usa framework de decisão binária com votação e conflito resolvido entre respostas de agentes pares — `massgen/orchestrator.py` · `Orchestrator`
✓ Roteador NLIP traduz chamadas de ferramenta entre protocolos MCP, custom e builtin com detectação pelo nome da ferramenta — `massgen/nlip/router.py` · `NLIPRouter`
✓ Servidor HTTP compatível com OpenAI que executa via massgen.run() e devolve metadados de sessão, votos e caminho da resposta final — `massgen/server/engine.py` · `MassGenEngine`
✓ Fábrica FastAPI que monta o servidor compatível com OpenAI a partir de settings de ambiente — `massgen/server/app.py` · `create_app`
✓ Persistência de sessão multi-turno com restauração de turnos anteriores e histórico de agentes vencedores — `massgen/cli/run.py` · `handle_session_persistence`
✓ WebUI React visualiza coordenação em tempo real via WebSocket, com replay de eventos de sessão e distribuição de votos — `webui/src/App.tsx` · `App`
✓ Servidor web com cache de conversão de PDF via Docker para navegação de workspace dos agentes — `massgen/frontend/web/server.py` · `_get_cached_pdf`

### metaxgtseosem/orca — garimpar

- Código: 6923 arquivos, 334 KB; linguagens: ts 3028 arq., tsx 919 arq., mjs 90 arq., swift 11 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de hooks de status (loopback HTTP + cache em disco que sobrevive a reinício) alimenta diretamente 37.3 (ganchos do laço) e 34.2 (rastro vira regressão); o par de comandos terminal read/send/wait com cursor é modelo para 32.13 (terminais vivos) e 27.8-27.12 (agentes externos como ferramentas); automations/agendamento reforça 32.7 e F21. É referência de paridade desktop (37.4, 32.10) mesmo sendo TS/Electron e não portável diretamente.
- Já no plano: F37 (37.1-37.4), 32.10, 32.13, 34.2, 27.8-27.12, 32.7, F20

✓ CLI orca expõe comandos especificados para ler, enviar e aguardar saída de terminais vivos com cursor e limite de linhas, virando ponte para agentes CLI externos — `src/cli/specs/core.ts` · `CORE_COMMAND_SPECS`
✓ Servidor HTTP em loopback com autenticação bearer recebe eventos de hooks de agentes externos (PreToolUse, PostToolUse), enriquece com receivedAt/stateStartedAt e persiste last-status.json com versão, sanitização e TTL de 7 dias — `src/main/agent-hooks/server.ts` · `sanitizeHydratedEntry`
✓ Processo principal (Electron) agrega serviços de agentes externos: contas Claude e Codex, rate limits, automations e runtime RPC do Orca — `src/main/index.ts` · `OrcaRuntimeService`
✓ CLI despacha comandos via RuntimeClient contra um runtime RPC do app, com comando serve que sobe o app headless em modo --serve com pareamento para o app móvel — `src/cli/handlers/core.ts` · `serveOrcaApp`
✓ Preload audita todo o contrato IPC entre renderer e Electron num único arquivo tipado (PreloadApi) para facilitar revisão de segurança — `src/preload/index.ts` · `preloadE2EConfig`
✓ Criação de worktrees com linhagem (parent-worktree), hooks de setup por repo e integração com GitHub issues e Linear via CLI — `src/cli/specs/core.ts` · `GLOBAL_FLAGS`
✓ Tratamento de crash reporting com breadcrumbs, classificação de process-gone e fallback para renderização por software quando o driver de GPU falha em janela de tempo configurável — `src/main/index.ts` · `GpuCrashFallbackTracker`
✓ Presença de agente para trás em PTY restaurada por daemon, com desduplicação de eventos e inference de interrupção a partir do input — `src/main/agent-hooks/server.ts` · `resolveAgentStatusIdentity`

### microsoft/skillopt — garimpar

- Código: 530 arquivos, 113 KB; linguagens: py 151 arq., sh 14 arq., mjs 5 arq., ps1 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência de desenho para os itens 32.6 (curador de memória/skills em segundo plano) e 37.12 (skills completas): região protegida editável em SKILL.md, gate de regressão com holdout antes de adotar, staging com aprovação humana e relatório machine-readable. Também as defesas do plugin dsh (filtro de parâmetros por ferramenta e validação de caminhos contra injeção de shell) encaixam no F14/F26. Não é Rust e não traz código diretamente transplantável.
- Já no plano: 32.6, 34.20, 37.12 (parcialmente; o gate de regressão com holdout e a região protegida de skills não estão detalhados no índice)

✓ CLI de ciclo completo de aprendizado noturno com subcomandos run/dry-run/adopt/status e flags de escopo, limite de sessões/tarefas e backend (mock/claude/codex/copilot/cursor/opencode) — `skillopt_sleep/__main__.py` · `run_sleep_cycle`
✓ Aplica EdRecords delimitados a uma região protegida e marcada de SKILL.md/CLAUDE.md, com dedup normalizado, tratamento de marcador órfão e relatório de edições sem correspondência (aplicadas vs unmatched) — `skillopt_sleep/memory.py` · `apply_edits_detailed`
✓ Garante scaffold de skill com YAML frontmatter para agentes locais carregarem — `skillopt_sleep/memory.py` · `ensure_skill_scaffold`
✓ Adoção de propostas staged exige aprovação; replay com backend real recusa arquivo de tarefas não revisado ('reviewed': true) e há redação de segredos no staging — `skillopt_sleep/__main__.py` · `redact_secrets`
✓ Relatório de ciclo machine-readable inclui baseline vs candidate score, gate_no_regression, tentativas do gate e edições rejeitadas — `skillopt_sleep/__main__.py` · `_report_payload`
✓ Router de backends de modelo (azure_openai/codex/claude) com troca em runtime, rastreio de tokens e configuração separada de endpoints de optimizer/target — `skillopt/model/router.py` · `set_backend`
✓ Plugin que expõe o motor como ferramentas de agente com defesas concretas de injeção: filtro de parâmetros declarados, citação de argv por plataforma (bash/pwsh), rejeição de metacaracteres de shell em caminhos e guarda de faixa para parâmetros de agendamento — `plugins/dsh/src/index.js` · `assertSafePath`
✓ Runner compartilhado que impede execução de pacote plantado no diretório do projeto (não busca para cima a partir do CWD e limpa sys.path antes de importar) — `plugins/run-sleep.sh` · `NO_CWD_IMPORT`

### muratcankoylan/agent-skills-for-context-engineering — garimpar

- Código: 523 arquivos, 178 KB; linguagens: py 37 arq., ts 10 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de política fail-closed com digest fixado e decisões tipadas fortalecem o item 14.1/32.8 (política declarativa testada); o ExportBoundaryError com detectores de segredo e a leitura estável sem symlink servem de referência para o egress (14.3) e o filtro de dados sensíveis (35.7); o smoke-test de ativação de skills dá um método de avaliação para 37.12. Não há código Rust nem mecanismo que o plano não cubra em linhas gerais.
- Já no plano: F14 (14.1, 14.3, 14.4), 32.8, 35.7, 37.12; avaliação de skills parcialmente em 37.12/34.8

✓ Avaliador de política determinístico que falha fechado: nega ator/acão desconhecidos, exige default_effect=deny, valida digest do constitution.yaml e só permite merge para human_maintainer — `researcher/scripts/governance_policy.py` · `Constitution`
✓ Decisão tipada com ator, ação, recurso, versão e digest da constituição e matched_rule, retornada por um método de decisão de regras com condições — `researcher/scripts/governance_policy.py` · `PolicyDecision`
✓ Classificação de caminho sem derivar autoridade do nome, casando padrões de superfícies protegidas com fnmatch — `researcher/scripts/governance_policy.py` · `classify_path`
✓ Política de exportação determinística por allowlist com detectores de segredo (chave privada, Authorization bearer, URL assinada) e erros tipados que nunca incluem o conteúdo do segredo — `researcher/scripts/export_policy.py` · `ExportBoundaryError`
✓ Store de artefatos content-addressed com escrita atômica, locks flock por digest, verificação de digest antes/depois da leitura e teto de classificação por autoridade explícita — `researcher/scripts/artifact_store.py` · `LocalContentAddressedStore`
✓ Leitura estável de arquivo sem symlinks com verificação de identidade (st_ino/st_mtime) antes e depois, para detectar mutação durante a leitura — `researcher/scripts/export_policy.py` · `read_stable_file`
✓ Smoke-test determinístico de fronteira de ativação de skills: ranqueia skills por interseção de tokens do prompt e verifica se a skill esperada está no top-3 sem rejeitadas — `researcher/scripts/check_activation_cases.py` · `rank_skills`
✓ Inventário determinístico do corpus com escrita atômica (mkstemp + os.replace + fsync) e rejeição de chaves JSON duplicadas e escapes de caminho — `researcher/scripts/build_inventory.py` · `InventoryBuilder`

### musistudio/claude-code-router — garimpar

- Código: 901 arquivos, 872 KB; linguagens: ts 269 arq., tsx 50 arq., mjs 7 arq., cjs 4 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O garimpo com mais valor é a camada de tradução de protocolos (GatewayProviderProtocol + metadados de modelo com preço e janela de contexto), que reforça o F28 ao dar suporte a upstreams Anthropic/Gemini sem reimplementar transformadores. Os presets com checagem de segurança de chave e o plugin de cota por conta ilustram os itens 28.5 e 16.7. O resto (Electron, navegador com importação de cookies, integração com apps Claude/Codex) é referência de design apenas, pois é TypeScript/React e não vira código Rust direto.
- Já no plano: F28 (28.2, 28.5, 28.6), 16.7, 32.14, 32.16, F25.2

✓ Define uma abstração de protocolos de provedor que normaliza chamadas entre OpenAI (chat e responses), Anthropic messages e Gemini generateContent, incluindo media protocols separados — `packages/core/src/contracts/app.ts` · `GatewayProviderProtocol`
✓ Metadados tipados por modelo: preços (cache read/write 1h/5m), janela de contexto efetiva, níveis de raciocínio e regras de roteamento por desconto do OpenRouter — `packages/core/src/contracts/app.ts` · `ProviderModelMetadata`
✓ Catálogo de mais de 30 presets de provedores com busca por id e por base URL, mais checagens de segurança de identidade e de chave de API por endpoint — `packages/core/src/providers/presets/index.ts` · `findProviderPresetByBaseUrl`
✓ CLI que gerencia um serviço persistente com arquivo de estado, lock de início, leases por perfil de gateway e RPC autenticado por token para abrir perfis — `packages/cli/src/cli.ts` · `ensureProfileGateway`
✓ Servidor de gestão web separado, com flags --gateway/--no-gateway, autenticação por token via ambiente e encerramento limpo em SIGINT/SIGTERM — `packages/core/src/entrypoints/server.ts` · `runCoreServer`
✓ Navegador embutido no desktop com importação de logins do Chrome via extensão (job confirmado, com resultado imported/skipped) e handoff para automação — `packages/ui/src/pages/browser/main.tsx` · `startChromeLoginImport`
✓ Plugin empacotado que conecta a uma conta de provedor estilo new-api, renova token, lê cota/limite e classifica status ok/warning/critical por razão restante — `packages/electron/bundled-plugins/new-api-account/index.cjs` · `resolveSubscriptionSelf`

### netresearch/file-search-skill — garimpar

- Código: 47 arquivos, 55 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT (LICENSE-MIT presente; também CC-BY-SA-4.0 para conteúdo))
- Serve ao zylos: O padrão do hook (aviso warn-only uma vez por sessão por regra, fail-open, estado protegido contra symlink/traversal) serve de referência direta para os ganchos antes/depois de ferramenta do item 37.3 e para o detector de injeção do 14.7. O verify-harness.sh inspira uma checagem de consistência do ZYLOS.md (37.2). Não há motor de busca reaproveitável.
- Já no plano: 37.3 (ganchos do laço do agente), 37.2 (instruções de projeto em arquivo), 14.7; parcialmente 37.12 (skills)

✓ Hook que intercepta comandos Bash e sugere trocar find/grep por fd/rg/sg, ignorando heredocs e valores de opção (texto sobre comandos) — `scripts/pre_bash_search_nudge.py` · `detect`
✓ Dedup de avisos uma vez por regra por sessão, com estado em diretório temporário privado (modo 0700) e nome de arquivo derivado de SHA-256 do session_id para evitar path traversal — `scripts/pre_bash_search_nudge.py` · `first_per_session`
✓ Hook falha aberto: qualquer erro retorna exit 0 e nunca bloqueia o shell — `scripts/pre_bash_search_nudge.py` · `main`
✓ Escrita de estado atômica via arquivo temporário + rename, com checagem de symlink e propriedade antes de usar o diretório — `scripts/pre_bash_search_nudge.py` · `_write_seen`
✓ Verificador portátil de maturidade de harness que valida AGENTS.md em 3 níveis (existência, referências resolvíveis, comandos documentados com Makefile/package.json/composer) — `scripts/verify-harness.sh` · `check_commands`
✓ Testes cobrem dedup por sessão, diretório de estado inseguro (symlink/permissões), traversal no session_id e payloads malformados — `scripts/test_pre_bash_search_nudge.py` · `run`
✓ Skill é documentação/guias de busca (fd, ripgrep, ast-grep, semgrep) com evals, não código de busca em si — `skills/file-search/SKILL.md` · `SKILL.md`

### nikolai-vysotskyi/trace-mcp — garimpar

- Código: 3323 arquivos, 278 KB; linguagens: ts 1170 arq., mjs 65 arq., tsx 58 arq., sh 18 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente compilável (é TypeScript, o zylos é Rust), mas três ideias valem registro na F22/F34: mineração de decisões arquiteturais a partir de logs de sessão com limiar de confiança (complementa 34.20), contexto de despertar compacto para retomar sessão (<300 tokens), e o padrão de prompts MCP de revisão/onboarding que combinam análise de impacto do grafo — útil ao 37.17/37.18.
- Já no plano: RAG híbrido com RRF já coberto por 22.3 (F22); servidor MCP por 27A (27.1–27.5); cliente MCP por 37.16; memória em camadas por 34.20; inteligência de código/LSP por 37.18 — a mineração de decisões de sessões e o wake-up compacto não têm item equivalente (candidatos a F39).

✓ Servidor MCP com transporte stdio protegido (hardenStdio) e CLI extensa com comandos de daemon, memória, busca e diagnóstico — `src/cli.ts` · `hardenStdio`
✓ Fábrica de provedores de IA (OpenAI-compatível, Anthropic, Gemini, Ollama, ONNX) com wrappers rastreados e portão de consentimento — `src/ai/index.ts` · `createAIProvider`
✓ Memória de decisões arquiteturais minerada de logs de sessão (Claude Code) com limiar de confiança e filtro por branch — `src/cli/memory.ts` · `mineSessions`
✓ Contexto de despertar compacto (~300 tokens) para hook de SessionStart, atendendo em menos de 2s via SQLite — `src/cli/memory.ts` · `assembleWakeUp`
✓ Protocolo de recuperação com retrievers léxico, semântico e híbrido com fusão RRF e registro de modos de busca — `src/retrieval/index.ts` · `fuseRrf`
✓ DAG de tarefas composto para o pipeline de indexação (env, arestas, enriquecimento LSP) com cache em memória ou SQLite — `src/pipeline/index.ts` · `TaskDag`
✓ Prompts MCP pré-construídos (review, onboard, debug, architecture) que orquestram análise de impacto, dead code e hotspots — `src/prompts/index.ts` · `registerPrompts`
✓ Daemon com ciclo de vida robusto: arquivo de PID, rotação de log, watchdog de inicialização, monitor de lag do event loop e guard de heap — `src/cli.ts` · `startDaemonLogRotation`

### noobygains/godmode — garimpar

- Código: 186 arquivos, 78 KB; linguagens: js 4 arq., py 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco em código; garimpar apenas o formato de skills (frontmatter com descrição de gatilho, seções Protocol/Guardrails, limite de tamanho para sobreviver à compactação) e a ideia de validador de skills com --ci, que dialoga com os itens 37.12 e 13.5. Os hooks de bootstrap e os mapeamentos de ferramentas são específicos de harnesses de terceiros e o plano já cobre equivalentes (37.2, 37.3).
- Já no plano: 37.12, 37.2, 37.3, 13.5, F34 (34.9); não cobre mecanismo novo

✓ Plugin para OpenCode que injeta um bootstrap de skills na primeira mensagem do usuário, com detecção de sessão filha via parentID e cache de sessões — `.opencode/plugins/godmode.js` · `GodModePlugin`
✓ Validador com dependência zero que checa frontmatter das skills, seções obrigatórias em ordem, referências cruzadas godmode:X, modo executável dos hooks e acoplamento a nomes de ferramentas de cada harness — `scripts/validate.js` · `parseFrontmatter`
✓ Segundo validador que varre skills/ e agents/, valida kebab-case, duplicidade de nomes e resolução de referências godmode:X, com modo --ci que falha o build — `scripts/validate-skills.js` · `validateProtocol`
✓ Mapeamento por sabor (V1/V2) das ferramentas do OpenCode (todowrite/task/subagent/shell) que instrui a skill a nomear ações e não ferramentas de harness — `.opencode/plugins/godmode.js` · `V2_MAPPING`
✓ Script de bump de versão que reescreve o campo de versão em todos os manifests listados em version-files.json — `scripts/bump-version.js` · `bump-version`
✓ Testes de aceitação por harness (claude-code, codex, antigravity) em shell, incluindo stop-check e teste de hooks no Windows — `tests/acceptance/claude-code-stop-check.sh` · `claude-code-stop-check`
✓ Resto do 'código' é geração de assets de README (SVG animado, banner, gráfico de estrelas) — infraestrutura de marketing, não de agente — `scripts/readme_assets.py` · `render_scene`
✗ Skills são Markdown de protocolo (delegated-execution, completion-gate, cross-model-review etc.) com template de prompt e referências, não lógica executável — `skills/delegated-execution/SKILL.md` · `SKILL.md`

### nvidia-nemo/switchyard — garimpar

- Código: 882 arquivos, 153 KB; linguagens: rs 217 arq., py 163 arq., sh 15 arq., go 11 arq., js 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os algoritmos de roteamento (stage router, advisor gate, VGR) e o router de prefill servem ao F25.2 (eficiência de tokens) e ao 32.16 como referência direta de implementação; o crate switchyard-costs encaixa no 35.2 (gasto contabilizado em código) e o IR neutro com tradução de wire format pode inspirar a camada de provedores do F28. Licença Apache-2.0 permite cherry-pick de crates individuais sem contaminação.
- Já no plano: 32.16, 25.2, 35.2, 34.11, 37.9, 28A

✓ Trait central Algorithm com step-stream e função drive que o consumidor alimenta servindo chamadas de modelo offloaded — `crates/libsy/src/core.rs` · `Algorithm`
✓ run() executa um algoritmo até o fim, resolve cada chamada roteada por cliente alvo e tenta candidatos de fallback em ordem — `crates/libsy-llm-client/src/run.rs` · `run`
✓ Biblioteca de algoritmos de roteamento prontos: router por estágio com scoring de sinais, roteador composto com juiz, roteador de subagentes e VGR com kill-switch — `crates/libsy/src/lib.rs` · `StageRouter`
✓ Roteador de prefill aprendido: checkpoint prevê probabilidade de correção por modelo e liga cabeças posicionais a ModelIds validados — `crates/prefill-router/src/router.rs` · `PrefillRouter`
✓ Precificação de chamadas com custo reportado pelo provedor ou estimado por taxas de token, totais que ficam indefinidos quando há custo desconhecido — `crates/switchyard-costs/src/lib.rs` · `Pricing`
✓ IR neutro de requisição/resposta LLM com tradução para os wire formats dos alvos (Chat, Anthropic, Responses) antes da chamada HTTP — `crates/libsy-llm-client/src/lib.rs` · `TranslatingLlmClient`
✓ Construtores tipados de mensagem e resposta no protocolo neutro compartilhado entre algoritmos e clientes — `crates/protocol/src/lib.rs` · `text_request`
✓ Controle de execução do VGR com modos de serviço, breaker e kill switch exportados pelo núcleo libsy — `crates/libsy/src/lib.rs` · `Vgr`

### nvidia/skillspector — garimpar

- Código: 616 arquivos, 319 KB; linguagens: py 168 arq., ts 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O zylos poderia adotar a ideia de inspecionar skills, plugins e servidores MCP antes de instalá-los (analisadores de injeção de prompt, tool poisoning de MCP, OSV), encaixando como validação no 32.9/35.4. Como é Python, valeria como referência de taxonomia de ameaças e corpus de evasão, não como código reaproveitado direto.
- Já no plano: parcialmente: 32.9 e 35.4 cobrem integridade (SHA-256, OSV, assinatura), mas não análise estática de conteúdo de skills/MCP — lacuna nova, candidato a item F39

✓ Workflow LangGraph liga analisadores de segurança descobertos dinamicamente, cada um com verificação de disponibilidade e guard de ledger — `src/skillspector/graph.py` · `create_graph`
✓ Dissolve grants 'allowed-tools' de Agent Skills no formato Tool(specifier) do Claude Code, tratando parênteses literais em especificadores — `src/skillspector/allowed_tools.py` · `allowed_tool_grant_name`
✓ Analizadores estáticos para padrões de injeção de prompt, exfiltração de dados, escalonamento de privilégio e envenenamento de memória — `src/skillspector/nodes/analyzers/static_patterns_prompt_injection.py` · `static_patterns_prompt_injection`
✓ Analisadores específicos para MCP: mínimo privilégio, rug pull e tool poisoning — `src/skillspector/nodes/analyzers/mcp_tool_poisoning.py` · `mcp_tool_poisoning`
✓ Reconstrução de texto de segurança com mapa de offsets fonte/derivado para detectar instruções ofuscadas por espaçamento e confusáveis Unicode — `src/skillspector/artifacts.py` · `SecurityTextView`
✓ Análise sintática exata de Bash com tree-sitter, com limites de tempo e orçamento de nós, para provar comentários e limites de aspas — `src/skillspector/bash_syntax.py` · `bash_syntax`
✓ Orçamento de recursos para varredura transitiva (alvos, bytes, artefatos, segundos) com registro de truncamento — `src/skillspector/cli.py` · `_TransitiveTraversalState`
✗ Verificação de vulnerabilidades via OSV, com cliente remoto e banco local — `src/skillspector/nodes/analyzers/osv_client.py` · `osv_client`

### itseffi/personal-os — descartar

- Código: 184 arquivos, 66 KB; linguagens: py 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: os ~50 skills são prompts de produto/PM em Markdown, não código; o único mecanismo concreto (roteamento por keywords e evals de skill) já está coberto pelas fases de skills (37.12) e evals (22.6). O padrão de validação de frontmatter poderia inspirar a validação do pacote de skills do zylos, mas é trivial.
- Já no plano: 37.12 (skills completas), 37.13 (subagentes declarados), 22.6 (conjunto de avaliação), 27A (servidor MCP próprio)

✓ Servidor MCP em Python que gerencia tarefas como arquivos Markdown com frontmatter YAML, incluindo detecção de duplicatas por similaridade — `System/mcp/server.py` · `find_similar_tasks`
✓ Servidor MCP usa a biblioteca oficial Python do protocolo sobre stdio — `System/mcp/server.py` · `mcp.server.stdio`
✓ Roteamento de skills por regras de palavras-chave determinísticas, avaliado com casos JSON — `scripts/run_routing_evals.py` · `route_skills`
✓ Evaluations comportamentais de skills com provedor fixture ou endpoint OpenAI-compatível, pontuadas por sobreposição de tokens — `scripts/run_skill_evals.py` · `_evaluate_case`
✓ Avaliação A/B de impacto de busca em memória comparando respostas baseline vs com memória — `scripts/run_memory_impact_evals.py` · `_contains_phrase`
✓ Instalação apenas cria diretórios, symlinks de skills e gera GOALS.md interativo — `setup.sh` · `ensure_symlink`
✗ Validador estrutural do pacote de skills (frontmatter, seções obrigatórias, agents/openai.yaml) — `scripts/validate_skills.py` · `validate_skills`

### janhq/cortex.cpp — descartar

- Código: 715 arquivos, 51 KB; linguagens: h 191 arq., cc 84 arq., py 48 arq., sh 12 arq., hpp 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP com controllers registrados no drogon, incluindo chat completion, threads, assistentes, modelos e hardware — `engine/main.cc` · `RunServer`
✓ Endpoint compatível com OpenAI /v1/chat/completions e /v1/embeddings com streaming via chunked provider — `engine/controllers/server.h` · `ChatCompletion`
✓ Streaming implementado consumindo uma fila síncrona de chunks com parada quando done/erro — `engine/controllers/server.cc` · `ProcessStreamRes`
✓ CLI separada que instala/binário do servidor, com verificação diária de nova versão do llama.cpp — `engine/cli/main.cc` · `InstallServer`
✓ Migrações e repositórios em filesystem para threads/mensagens/assistentes (persistência local de conversas) — `engine/main.cc` · `migration_manager`
✓ Testes e2e em Python cobrindo APIs e CLI, não lógica de agentes — `engine/e2e-test/runner/main.py` · `TestApiModel`
✓ Script de function calling é só exemplo/promoção de API local, não motor de orquestração — `function-calling.py` · `completion_payload`
✓ Validação de API key e CORS no servidor, sem controle de permissão de ferramentas ou sandbox — `engine/main.cc` · `validate_api_key`

### jordan-gibbs/hyperresearch — descartar

- Código: 301 arquivos, 76 KB; linguagens: py 118 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, voltado a vault de notas de pesquisa, e tudo que há de útil (busca híbrida, MCP, sincronização incremental, memória em camadas) já está coberto e mais avançado no plano. No máximo, o clamp de _MAX_RESULTS no MCP é uma boa prática defensiva já implícita em 27.x/32.9.
- Já no plano: F22 (22.1-22.3 busca/RAG), F27A (27.1-27.6 servidor MCP), 34.20 (memória em camadas), F23 (cockpit/visualização)

✓ Servidor MCP read-only com 8 ferramentas (search_notes, read_many, get_backlinks, lint_vault) sobre FastMCP — `src/hyperresearch/mcp/server.py` · `search_notes`
✓ CLI Typer com dezenas de sub-apps (graph, index, lint, export, scholar, batch) e saída dupla rich/JSON — `src/hyperresearch/cli/__init__.py` · `app.add_typer`
✓ Sincronização incremental de banco SQLite com arquivos Markdown no disco usando mtime/hash, com plano de diff (to_add/to_update/to_delete) — `src/hyperresearch/cli/main.py` · `compute_sync_plan`
✓ Ranking de centralidade de PageRank sobre o grafo de wiki-links gravado em notes.centrality_score e fundido no quality_score — `src/hyperresearch/cli/graph.py` · `compute_centrality`
✓ Servidor HTTP embutido com visualização de grafo em canvas com simulação de forças em JavaScript puro — `src/hyperresearch/serve/server.py` · `ThreadingHTTPServer`
✓ Clamp de limite de resultados no MCP para evitar dump do vault por valor negativo de LIMIT via SQLite (defesa contra agente injetado) — `src/hyperresearch/mcp/server.py` · `_clamp_limit`
✓ Busca full-text com filtros tipados (doi, venue, min_citations, retraction) e pesos configuráveis de ranking — `src/hyperresearch/mcp/server.py` · `search_fts`
✓ Pipeline de pesquisa acadêmica com provedores pluggables (Crossref, OpenAlex, EDGAR, FRED) e dedup — `src/hyperresearch/scholar/registry.py` · `registry`

### kaelio/ktx — descartar

- Código: 1690 arquivos, 56 KB; linguagens: ts 541 arq., py 34 arq., mjs 32 arq., tsx 27 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 27A/27B (servidor MCP e ferramentas de contexto), 27.2 (transporte stdio), 22.x (memória/RAG)

✓ Servidor MCP que expõe ferramentas de contexto do ktx a clientes de agentes, via SDK oficial — `packages/cli/src/context/mcp/server.ts` · `createDefaultKtxMcpServer`
✓ CLI TypeScript com subcomando runtime que instala e gerencia um daemon Python versionado (install/start/stop/status) — `packages/cli/src/runtime.ts` · `runKtxRuntime`
✓ Telemetria do CLI que emite eventos com identidade de instalação e projectId derivado do diretório — `packages/cli/src/telemetry/index.ts` · `emitAbortedCommandAndShutdown`
✓ Motor Python de camada semântica que carrega fontes, valida granulação/joins e gera SQL por dialeto — `python/ktx-sl/semantic_layer/engine.py` · `SemanticEngine`
✓ CLI Python com modos --plan-only e --suggest que valida a consulta e sugere joins/fontes faltantes — `python/ktx-sl/semantic_layer/cli.py` · `build_parser`
✓ Grafo de joins com Dijkstra que prefere caminhos many_to_one/one_to_one e marca ambiguidade — `python/ktx-sl/semantic_layer/graph.py` · `JoinGraph`
✓ Setup modular do CLI com etapas separadas de bancos, embeddings e fontes — `packages/cli/src/index.ts` · `runKtxSetup`

### kulaxyz/self-learning-skills — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o tema 'skills completas' já está no 37.12 e o curador de skills no 32.6, mas este repositório não traz código aproveitável)


### kwaipilot/kat-coder-agent — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém somente três arquivos: dois Markdown e um PNG de fluxo de trabalho — `KAT-Coder_Report.md` · `KAT-Coder_Report.md`
✗ Nenhum arquivo de código foi encontrado (bytes de código: nenhuma) — `README.md` · `README.md`
✗ O repositório não tem arquivo de licença — `README.md` · `README.md`
✗ Não há structs, funções nem símbolos de código para citar, pois não existe trecho de código — `workflow.png` · `workflow.png`
✗ Sem testes, manifestos (Cargo.toml/package.json) ou implementação que a triagem possa julgar — `KAT-Coder_Report.md` · `KAT-Coder_Report.md`
✗ O conteúdo é material de divulgação/documentação, não mecanismo reaproveitável — `README.md` · `README.md`

### kwalus/canopy — descartar

- Código: 405 arquivos, 694 KB; linguagens: py 82 arq., sh 6 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de código (Python/Flask, arquitetura de chat mesh incompatível com o gateway Rust do zylos); no máximo ideias já presentes no plano, como heartbeat de agente (20.x) e MCP com permissões (27A).
- Já no plano: 27.1–27.4 (MCP servidor), 27.6 (identidade), 20.x (daemon/serviço), 16.8 (auditoria), 31.x (coordenação/projetos)

✓ Servidor MCP que expõe ferramentas (enviar DM, ler mensagens, inbox de agente) autenticado por chave de API com checagem de permissão — `canopy/mcp/server.py` · `CanopyMCPServer`
✓ Controle de permissões por chave de API com enum de permissões usado até pelo polling do tray — `canopy_tray/server.py` · `Permission`
✓ Snapshot de heartbeat e prévia de trabalho acionável para agentes, alimentando o inbox — `canopy/mcp/server.py` · `build_agent_heartbeat_snapshot`
✓ Gerência de ciclo de vida do servidor web em thread de fundo com chave de leitura persistente para o tray — `canopy_tray/server.py` · `ServerManager`
✓ Tray de sistema que monitora peers e mensagens e despacha notificações — `canopy_tray/app.py` · `TrayApp`
✓ Entrypoint de produção com waitress, handlers de SIGTERM/SIGINT/SIGBREAK para desligamento gracioso e modo meshspace supervisionado — `canopy/main.py` · `_install_signal_handlers`
✓ Cofre de estado local do tray em JSON com permissão 0o600 — `canopy_tray/server.py` · `_save_tray_state`
✗ Testes de quarentena e aprovação de registro de agente — `tests/test_agent_registration_quarantine.py` · `test_agent_registration_quarantine`

### lamm-mit/graphagents — descartar

- Código: 45 arquivos, 117 KB; linguagens: py 13 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença (setup.py declara classificador MIT, mas não há LICENSE no repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca Python chamada GraphReasoning que usa LLM para raciocínio sobre grafos de conhecimento científico (materiais), com dependências pesadas (torch, langchain, autogen) — `setup.py` · `setup`
✓ Constrói grafo de conhecimento a partir de texto: fatia com RecursiveCharacterTextSplitter, gera triples via prompt de LLM e escreve GraphML em cache por chunk_id — `GraphReasoning/graph_generation.py` · `graphPrompt`
✓ Função que cria grafo a partir de texto com chunking e persiste em GraphML/HTML — `GraphReasoning/graph_generation.py` · `make_graph_from_text`
✓ Gera embeddings de nós com tokenizer/modelo e busca melhores nós por similaridade de cosseno usando min-heap — `GraphReasoning/graph_tools.py` · `find_best_fitting_node_list`
✓ Encontra caminhos mais curtos entre nós e visualiza com NetworkX/PyVis, exportando HTML e GraphML — `GraphReasoning/graph_analysis.py` · `find_shortest_path`
✓ Simulador de conversa multiagente (perguntador vs respondente) baseado em guidance/llama.cpp, mas o arquivo existe só como checkpoint do notebook, não no pacote — `GraphReasoning/.ipynb_checkpoints/agents-checkpoint.py` · `ConversationAgent`
✓ Código de agentes (agents.py, openai_tools.py) só aparece em .ipynb_checkpoints; o __init__.py real não os importa, indicando versão desatualizada/esperimental — `GraphReasoning/__init__.py` · `graph_tools`
✗ Restos de experimento e artefatos binários (pickles de saída Llama4, GraphML de PFAS, notebooks de construção de KG) dominam o repositório — `Experiments/GRAPHDATA_OUTPUT_PFAS/SG_LLAMA4_70b.pkl` · `find_best_fitting_node_list`

### leaplabthu/cooragent — descartar

- Código: 115 arquivos, 141 KB; linguagens: py 71 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o código é Python/LangGraph e cobre terreno que o plano já trata nas fases 27 (MCP/ACP/A2A), 31 (coordenador) e 34.3 (coordenação no mesmo repositório), com mecanismos mais simples que os já desenhados para o zylos.
- Já no plano: F27 (27.1–27.6, MCP completo), F31 (31.1–31.9, projetos com coordenador), 34.3, 37.13 (subagentes declarados)

✓ Define agentes como componentes tipados (coordinator, planner, agent_factory) com LLMType por classe (basic/reasoning/vision/code) — `src/interface/agent.py` · `LLMType`
✓ Servidor FastAPI com streaming de eventos SSE por user_id, incluindo evento new_agent_created quando o factory cria um agente novo em runtime — `src/service/server.py` · `_run_agent_workflow`
✓ Motor de grafo próprio que compila nós em funções State->Command e executa loop sequencial até __end__ — `src/workflow/graph.py` · `CompiledWorkflow`
✓ Fábrica de agentes cria e persiste agentes dinamicamente ao editar workflow, adicionando sufixo de timestamp para evitar colisão de nome — `src/service/server.py` · `_edit_workflow`
✓ Servidor MCP completo em FastMCP para manipular Excel (fórmulas, gráficos, pivot, formatação) exposto como ferramentas — `src/tools/excel/server.py` · `create_pivot_table`
✓ Bindings MCP gerados por IA embutidos no repositório (JSON-RPC, capabilities, resources) em vez de usar SDK oficial — `src/interface/mcp.py` · `JSONRPCMessage`
✓ Serializadores de plano e agentes (PlanWithAgents, Step, AgentBuilder) para estruturar saída de LLM — `src/interface/serializer.py` · `PlanWithAgents`

### letta-ai/letta-code — descartar

- Código: 2350 arquivos, 148 KB; linguagens: ts 1346 arq., tsx 105 arq., js 14 arq., mjs 9 arq., py 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada diretamente: é TypeScript/Bun preso ao Letta Cloud; padrões como hooks de ferramenta, subagentes em Markdown e cron com lease já constam no plano (F14, 37.3, 37.13, 32.7/37.14). Serviria apenas de referência de UX de CLI.
- Já no plano: F14 (ganchos 37.3), 37.13 (subagentes declarados), 34.19 (protocolo de sessão longa), 32.7/37.14 (agendamento e trabalho em segundo plano)

✓ CLI com TUI, headless (-p) e subcomandos JSON que fala com o backend Letta via cliente oficial — `src/index.ts` · `printHelp`
✓ Memória do agente carregada de blocos MDX (persona/human) com frontmatter e blocos read_only — `src/agent/memory.ts` · `getDefaultMemoryBlocks`
✓ Agendador cron em arquivo com lease de scheduler, jitter, log de execuções e tarefas pausáveis — `src/cron/index.ts` · `claimSchedulerLease`
✓ Sistema de ganchos de sessão (PreToolUse, PostToolUse, Stop, SessionStart etc.) executando hooks externos — `src/hooks/index.ts` · `runPreToolUseHooks`
✓ Permissões por padrão de ferramenta (Bash(:*), arquivos) vindas de flags de CLI — `src/permissions/cli.ts` · `CliPermissions`
✓ Subagentes declarados em Markdown com frontmatter (tools, model, skills, fork, launchProfile) e overlays — `src/agent/subagents/index.ts` · `parseSubagentContent`
✓ Lembretes de sistema com catálogo compartilhado, inventário de MCP e segredos com valores redigidos no contexto — `src/reminders/engine.ts` · `buildMcpServersInfoReminderText`

### logancyang/obsidian-copilot — descartar

- Código: 2219 arquivos, 110 KB; linguagens: ts 719 arq., tsx 508 arq., mjs 18 arq., js 11 arq., sh 5 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é TypeScript acoplado ao Obsidian e sob AGPL, incompatível com incorporação no zylos (Rust). Como referência de padrões (registry de backends de agentes externos, skills builtin reconciliadas, MCP do host), já está coberto pelos itens 27.8-27.13, 27.15-27.28 e 37.12-37.13 do plano.
- Já no plano: 27.8, 27.9, 27.10, 27.11, 27.12, 27.15-27.28 (ACP e agentes externos), 27.1-27.6 (MCP servidor), 37.12-37.13 (skills e subagentes), F38 (rodada de skills)

✓ Gerencia sessões de agente com múltiplos backends externos (Claude, Codex, opencode) via registry de descritores, com índice de sessões persistido em JSON por vault — `apps/obsidian/src/agentMode/index.ts` · `createAgentSessionManager`
✓ Porta ferramentas do host (Miyo search/parse, Excalidraw, CLI do Obsidian, feedback) para o agente, com verificação de ativação por ferramenta — `apps/obsidian/src/agentMode/index.ts` · `isCopilotToolOn`
✓ Cria um servidor MCP próprio do plugin que expõe ferramentas (como envio de feedback) para os agentes externos — `apps/obsidian/src/agentMode/index.ts` · `createCopilotMcpServer`
✓ Sistema de skills com reconciliation de skills builtin, preferências por agente e deny list composta — `apps/obsidian/src/agentMode/skills/index.ts` · `SkillManager`
✓ Executa agentes autônomos em correntes dedicadas além do runner de chat normal — `apps/obsidian/src/LLMProviders/chainRunner/index.ts` · `AutonomousAgentChainRunner`
✓ Catálogo de provedores com registro, flags de capacidade do modelo e resolução de backend por seleção de modelo — `apps/obsidian/src/modelManagement/index.ts` · `ProviderRegistry`
✓ Registro de configuração de backends separado do registry de provedores — `apps/obsidian/src/modelManagement/index.ts` · `BackendConfigRegistry`

### lum1104/understand-anything — descartar

- Código: 538 arquivos, 41 KB; linguagens: ts 157 arq., tsx 37 arq., mjs 29 arq., py 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável (é TypeScript/plugin de Claude, não Rust); no máximo a ideia de grafo de conhecimento incremental, mas o zylos já cobre contexto e memória em 35.8/34.20 e indexação de código em 37.18.
- Já no plano: não (tema código/conhecimento aproxima-se de 37.18 e F22/F34.20, mas nada específico cobre este mecanismo)

✓ Exporta motor de análise LLM que constrói prompts e parseia respostas de análise de arquivos — `understand-anything-plugin/packages/core/src/index.ts` · `buildFileAnalysisPrompt`
✓ Extratores por linguagem baseados em Tree-sitter para vários idiomas, inclusive Rust — `understand-anything-plugin/packages/core/src/plugins/extractors/rust-extractor.ts` · `RustExtractor`
✓ Persistência do grafo em .ua/knowledge-graph.json com sanitização de caminhos absolutos — `understand-anything-plugin/packages/core/src/persistence/index.ts` · `saveGraph`
✓ Detecção de staleness e merge incremental do grafo por arquivos alterados — `understand-anything-plugin/packages/core/src/index.ts` · `mergeGraphUpdate`
✓ Busca semântica com embeddings e similaridade de cosseno — `understand-anything-plugin/packages/core/src/index.ts` · `SemanticSearchEngine`
✓ Dashboard React que carrega e valida o grafo com token de acesso — `understand-anything-plugin/packages/dashboard/src/App.tsx` · `validateGraph`
✓ Fingerprint de funções/classes para classificar mudanças entre versões — `understand-anything-plugin/packages/core/src/index.ts` · `compareFingerprints`
✗ Hooks de auto-atualização e checagem de obsolescência para Claude Code — `understand-anything-plugin/hooks/post-tool-use-auto-update.mjs` · `hooks.json`

### luongnv89/asm — descartar

- Código: 727 arquivos, 125 KB; linguagens: ts 148 arq., jsx 41 arq., js 16 arq., py 16 arq., tsx 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um gerenciador de pacotes de skills em TypeScript, não um agente nem gateway. A única ideia tangencial — lints de portabilidade/procedimento para skills — já é superada pelo item 37.12 (skills completas com carregamento progressivo) e pelo verificador de skills do 32.9.
- Já no plano: 37.12, 37.13, 32.9, 34.8

✓ CLI completa com parser de argumentos próprio para comandos install/search/list/eval/bundle/papercut, com flags de escopo, rollback e limite de concorrência — `src/cli.ts` · `parseArgs`
✓ TUI em React/Ink (não web/Leptos) que varre skills instaladas, detecta duplicatas e oferece remoção com plano — `src/index.tsx` · `detectDuplicates`
✓ Framework de avaliação de skills com registro de provedores internos (qualidade, melhor-prática, procedimento, portabilidade) — `src/eval/providers/index.ts` · `registerBuiltins`
✓ Provedor de portabilidade que faz lint heurístico em scripts de skills procurando /tmp compartilhado, paths específicos de máquina e loops while-true sem timeout — `src/eval/providers/portability/v1/index.ts` · `findSharedTempFiles`
✓ Provedor de procedimento que analisa SKILL.md (fences, headings, tabelas) e verifica passos numerados com comando e verificação, e tabela de recuperação de erros — `src/eval/providers/procedure/v1/index.ts` · `findSteps`
✓ Provedor de qualidade que adapta um avaliador estático de SKILL.md para o contrato EvalProvider, mapeando categorias e sugestões — `src/eval/providers/quality/v1/index.ts` · `qualityProviderV1`
✓ Extração de caminhos citados (references/, scripts/, templates/, assets/) no corpo do SKILL.md para validar dependências on-demand — `src/eval/providers/skill-best-practice/v1/index.ts` · `extractCitedPaths`
✗ Índice de skills de terceiros empacotado como JSON estático (data/skill-index/*), sem mecanismo de agente — `data/skill-index/anthropics_skills.json` · `N/A`

### markrai/scrumboy — descartar

- Código: 2160 arquivos, 126 KB; linguagens: go 359 arq., ts 248 arq., java 69 arq., mjs 15 arq., sh 4 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: 27A/27B (MCP completo e clientes) já cobrem com muito mais profundidade o único mecanismo tangencial (servidor MCP + OAuth)

✓ O servidor é um app web de kanban com boards, todos, sprints, tags, colunas e prioridades, montado como um único http.Server em Go — `cmd/scrumboy/main.go` · `httpapi.NewServer`
✓ CLI cliente que fala a interface de ferramentas MCP HTTP do servidor com token sb_ ou OAuth, sem compartilhar código com o servidor — `cmd/scrumboy-cli/main.go` · `refreshSession`
✓ Renovação de sessão OAuth concorrente protegida por lock de arquivo com flock/LockFileEx e timeout — `cmd/scrumboy-cli/main.go` · `lockFile`
✓ Server HTTP extenso com rate limit em camadas, abuse policy declarativa, OIDC, web push e webhooks do GitHub — `internal/httpapi/server.go` · `MCPHandler`
✓ Transporte JSON-RPC em /mcp/rpc para tokens OAuth versus /mcp legado para tokens estáticos — `cmd/scrumboy-cli/main.go` · `cmdCtx`
✓ Política de abuso carregada de arquivo com fail-closed e rate limits configuráveis — `cmd/scrumboy/main.go` · `abusepolicy.Load`
✓ Frontend SPA vanilla TS/JS servida do binário, sem relação com agentes de IA — `internal/httpapi/web/app.js` · `apiFetch`
✗ Exposição MCP limitada ao domínio do quadro: handlers por entidade (project, todo, sprint, tag, customfield) em camadas de aplicação separadas — `internal/application/project/mcp_creation.go` · `mcp_creation`

### martybonacci/spec-kit-extensions — descartar

- Código: 39 arquivos, 48 KB; linguagens: sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script cria ramificacao git e pasta numerada specs/bugfix-NNN com template markdown e saida JSON — `scripts/create-bugfix.sh` · `BUG_ID`
✓ Script de deprecacao enumera features numeradas em specs/ e roda scan de dependencias antes de montar plano de sunset — `scripts/create-deprecate.sh` · `LIST_FEATURES`
✓ Scanner de dependencias greppa imports de arquivos da feature, rotas e testes e classifica risco (baixo/medio/alto) em markdown — `extensions/workflows/deprecate/scan-dependencies.sh` · `DEPENDENCIES_FOUND`
✓ Script de hotfix cria hotfix.md com timestamp de incidente e arquivo de lembrete de post-mortem em 48 horas — `scripts/create-hotfix.sh` · `POST_MORTEM_REMINDER`
✓ Script de modificacao cria pasta de versoes (mod NNN) com analise de impacto gerada por scanner auxiliar — `scripts/create-modification.sh` · `scan-impact.sh`
✓ Scanner de impacto extrai arquivos de tasks.md por padrao de caminho e contracts, sem analise real de codigo — `extensions/workflows/modify/scan-impact.sh` · `FILES_AFFECTED`
✓ Script de refactor captura metricas antes/depois (LOC via cloc, cobertura, tempo de build, tamanho de bundle) para comparacao — `extensions/workflows/refactor/measure-metrics.sh` · `MODE`
✓ Fluxos sao compostos por templates markdown e prompts (.md), sem biblioteca ou runtime reaproveitavel em Rust — `extensions/workflows/bugfix/bug-report-template.md` · `Bug Report`

### meleantonio/chernycode — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: nenhuma (sem arquivo de licença))
- Serve ao zylos: Nada de código reaproveitável. No máximo, a ideia de skills/subagentes declarados em Markdown já é coberta pelos itens 37.12 (skills completas) e 37.13 (subagentes declarados em arquivo) do plano.
- Já no plano: 37.12 e 37.13 (F37); F38 já lista repositórios de skills (mattpocock/skills, obra/superpowers)

✓ A árvore não contém nenhum arquivo de código executável (nenhum .rs, .py, .ts etc.) e o relatório indica zero bytes de código em qualquer linguagem — `README.md` · `README`
✓ O repositório é um pacote de prompts: subagentes declarados como Markdown para Cursor (code-reviewer, doc-generator, test-writer, verifier) — `cursor_subagents/code-reviewer.md` · `code-reviewer`
✓ Versões equivalentes dos mesmos subagentes duplicadas para Claude em diretório próprio — `claude_subagents/doc-generator.md` · `doc-generator`
✓ Skills pessoais como Markdown (code-simplifier, commit-push-pr, techdebt) repetidas em dois diretórios espelhados — `cursor_personal_skills/techdebt/SKILL.md` · `techdebt`
✓ Skills para a pasta .cursor de agentes (code-style, git-workflow, llm-development, testing) — `.cursor/skills/git-workflow/SKILL.md` · `git-workflow`
✓ Agentes também duplicados no formato .cursor/agents — `.cursor/agents/verifier.md` · `verifier`
✓ Sem arquivo de licença no repositório — `AGENTS.md` · `AGENTS`
✗ Arquivos de log/conversa (threads.md, cursor_chat_recording.md) indicam que o conteúdo veio de sessões de chat, não de desenvolvimento de código — `cursor_chat_recording.md` · `cursor_chat_recording`

### microsoft/flint-chart — descartar

- Código: 4169 arquivos, 65 KB; linguagens: ts 672 arq., tsx 177 arq., py 49 arq., mjs 28 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é uma biblioteca de gráficos para agentes desenharem visualizações, não um mecanismo de orquestração. O único detalhe marginalmente aproveitável é o padrão de entregar skills como recursos MCP com recuperação por seção (SkillSection), que o plano já cobre melhor nos itens 34.21, 37.12 e 37.16.
- Já no plano: 34.21, 37.12, 37.16 (skills e cliente MCP); o restante (visualização de dados) não é cobrido nem pretendido pelo plano

✓ Biblioteca que compila uma spec semântica única em specs de vários backends de gráfico (Vega-Lite, ECharts, Chart.js, Plotly, Excel), sem dependência de UI — `packages/flint-js/src/index.ts` · `assembleVegaLite`
✓ Validação de chart que nunca lança exceção, retornando { valid, warnings, errors, computedSize } — `packages/flint-js/src/index.ts` · `validateChart`
✓ Motor núcleo agnóstico de backend com sistema de tipos semânticos e decisões de layout/overflow (elástico, pressão de gás, facetas) — `packages/flint-js/src/core/index.ts` · `computeOverflow`
✓ Motor de recomendação de tipo de gráfico guiado por perfil dos dados — `packages/flint-js/src/core/index.ts` · `recommendChartTypes`
✓ Servidor MCP com transporte stdio e HTTP, proteção contra DNS-rebinding via allowlist de Host/Origin e flag para bloquear leitura de arquivos locais — `packages/flint-mcp/src/cli.ts` · `parseArgs`
✓ Servidor MCP que expõe ferramentas (validate_chart, render_chart, compile_chart, show) e recursos de skills de autoria embutidos — `packages/flint-mcp/src/server.ts` · `createServer`
✓ Backend que gera charts nativos do Excel via Office.js, incluindo renderização para PNG base64 e inspeção do gráfico — `packages/flint-js/src/excel/runtime.ts` · `renderExcelChart`
✓ Skills de agente empacotadas como recursos MCP (flint://agent-skill etc.) com recuperação por seção de cabeçalho — `packages/flint-mcp/src/server.ts` · `skillSection`

### mistralai/cookbook — descartar

- Código: 951 arquivos, 53 KB; linguagens: py 201 arq., sh 5 arq., js 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exemplos de agente com MCP via SDK do Mistral, chamando servidores stdio e transmitindo eventos de execução — `mistral/agents/agents_api/financial_analyst/app.py` · `MCPClientSTDIO`
✓ Orquestração de múltiplos agentes com handoffs configurados por chamada de API externa — `mistral/agents/agents_api/travel_assistant/agent.py` · `triage_agent`
✓ Mapeamento manual de chamadas de função e resultado devolvido à conversa — `mistral/agents/agents_api/food_diet_companion/agent.py` · `handle_tool_execution`
✓ Verificação de fatos em tempo real por WebSocket combinando embeddings e juiz LLM — `mistral/audio/realtime-fact-checker/server.py` · `judge_assertion`
✓ Similaridade por produto escalar contra fatos embutidos na inicialização — `mistral/audio/realtime-fact-checker/server.py` · `most_similar_fact`
✓ Demo de jogo da velha com servidor Flask em memória, sem persistência real — `mistral/lechat_custom_mcp_server/tic-tac-toe/app.py` · `Room`
✓ Workflow de correspondência de especialistas é um template FastAPI/Postgres de demo, não biblioteca de agentes — `mistral/agents/expert_matching_workflow/expert-matching-workflow/apps/api/src/api/main.py` · `lifespan`
✓ CLI legada usada apenas como alvo de modernização por LLM, tutorial passo a passo — `mistral/agents/glm_code_modernizer/legacy_app/app.py` · `add_todo`

### mkalkere/agent-coordinator — descartar

- Código: 598 arquivos, 381 KB; linguagens: py 93 arq., ps1 28 arq., sh 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é Python, resolve coordenador/barramento/memória-MCP que o plano já trata em F31, 34.3, 22 e 27A com crates próprios. No máximo, a ideia de mapear risk_level para anotações MCP (readOnlyHint/destructiveHint) e a memória em três níveis (agente/compartilhado/org) dialogam com 27.3/27.4 e 34.20, mas sem mecanismo novo a portar.
- Já no plano: F31 (31.1–31.9), 34.3, 34.20, 27.3, 27.4, 37.13; sem mecanismo não coberto

✓ Coordenador HTTP em FastAPI com reclamação atômica de tarefas, travas de arquivo e mensagens entre agentes na porta 9889, com barramento de arquivos indexado por SQLite write-through — `src/agent_os/server/main.py` · `_index_bus_message_to_sqlite`
✓ CLI que inicializa espaço de trabalho idempotente .os/ com agentes, memória L2/L3, skills e coordinator, com reparo que nunca sobrescreve arquivos — `src/agent_os/cli.py` · `_ensure_workspace_structure`
✓ Servidor MCP de memória com 8 ferramentas (memória por tipo episódica/semântica/procedural em níveis l1/l2/l3 e rastreamento de custo LLM) — `agent-memory-mcp/src/agent_memory_mcp/server.py` · `memory_store`
✓ Servidor MCP de skills que descobre ferramentas de tool.yaml em .os/skills e as expõe via MCP, com anotações de risco convertidas de security.risk_level — `agent-skills-mcp/src/agent_skills_mcp/server.py` · `_discover_mcp_tools`
✓ Guarda de workspace isolado: recusa iniciar se AGENT_SKILLS_CODE_WORKSPACE for inválido ou estiver dentro de .os/, para evitar destruição de arquivos — `agent-skills-mcp/src/agent_skills_mcp/server.py` · `_find_code_workspace`
✓ Fábrica de agentes com validação de nome contra path traversal e geração de SOUL.md a partir de templates com níveis (intern/junior/mid/senior) — `src/agent_os/agent_factory.py` · `generate_agent_soul`
✓ Supervisor embutido que mata processos órfãos de agentes de execuções anteriores via registro de processos e kill em árvore — `src/agent_os/server/main.py` · `_kill_orphan_agent_processes`
✓ Recuperação de sessão de agente com razões de saída tipadas e configuração de recovery — `src/agent_os/__init__.py` · `SessionRecovery`

### netresearch/claude-code-marketplace — descartar

- Código: 132 arquivos, 44 KB; linguagens: js 26 arq., py 2 arq., sh 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python puro que compara descrições de plugins por sobreposição Jaccard de tokens para sugerir consolidação de catálogo, sempre exit 0 — `scripts/overlap-report.py` · `jaccard`
✓ Valida estrutura do marketplace.json com jq: JSON válido, campos obrigatórios, slugs únicos, categorias canônicas e limites de descrição — `scripts/validate.sh` · `ALLOWED_CATEGORIES`
✓ Gera o catálogo nativo Codex/ChatGPT a partir do catálogo Claude via transformação jq, com modo --check de consistência — `scripts/sync-codex-marketplace.sh` · `codex_source`
✓ Verifica que cada entrada do catálogo tem metadados curados, grupos de apresentação e linha na tabela do README, com proveniência (URL, data, SHA-256) — `site/scripts/check-catalog-metadata.js` · `checkCatalogMetadata`
✓ Configuração Eleventy com filtro de markdown inline que escapa HTML, permite somente hrefs em allowlist e preserva code spans via sentinelas — `site/.eleventy.js` · `inlineMarkdown`
✓ Configuração Playwright de regressão visual do site construído (_site/), com servidor estático e snapshot de tela — `site/playwright.config.js` · `defineConfig`
✓ Auditoria pós-build que confere pares en/de de páginas, conjunto completo de hreflang e que cada href resolve para um index.html existente — `site/scripts/check-hreflang.js` · `hrefToDiskPath`

### nexu-io/open-design — descartar

- Código: 14314 arquivos, 62 KB; linguagens: ts 1964 arq., tsx 303 arq., py 118 arq., mjs 69 arq., sh 43 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de essencial: o projeto é um app de design em TypeScript/Node, stack alheia ao zylos (Rust), e os pontos relevantes (ACP como agente e cliente, sessões persistentes, MCP) já estão desenhados nas fases F27 (27.15-27.28) e F20. O gerenciador de downloads retomáveis poderia inspirar o item 34.17 (TUS), mas é Node e trivial de reimplementar.
- Já no plano: F27 (27.15, 27.16, 27.25, 27.26, 27.28) cobre ACP agente/cliente e conformidade; F20 cobre daemon; 34.17 cobre upload retomável

✓ Implementa cliente/sessões do protocolo ACP sobre stdio com rpc, ciclo de vida de ferramentas e MCP embutido — `apps/daemon/src/agent-protocol/acp/session.ts` · `session-params`
✓ Camada de sessão do agente que roda turnos, cancela execuções com AbortController e emite frames text/tool_call/tool_result/result pelo stdout — `packages/dsh-runtime/src/index.ts` · `execute`
✓ Gerenciador robusto de download retomável com lock, checksum e promoção atômica de parcial para o caminho final — `packages/download/src/run.ts` · `runManagedDownload`
✓ Redação de dados sensíveis (redactJsonValue/redactJsonText) embutida no pacote de diagnósticos — `packages/diagnostics/src/index.ts` · `redactJsonValue`
✓ Módulo de diagnóstico que coleta logs, dumps de crash e monta zip com manifesto — `packages/diagnostics/src/index.ts` · `buildDiagnosticsZip`
✓ Protocolo de launcher com canais de release, handoff de atualização e rollback de tentativas de lançamento — `packages/launcher-proto/src/index.ts` · `LauncherVersionPointer`
✓ Contratos tipados extensivos de API (agent-sessions, mcp, memory, sse/chat, providers) acoplados a um app de design, não a um gateway de agentes genérico — `packages/contracts/src/index.ts` · `agent-sessions`

### nirdiamant/genai_agents — descartar

- Código: 198 arquivos, 9 KB; linguagens: py 3 arq., js 1 arq.; licença detectada: LICENSE: Custom License Agreement  (modelo: Custom License Agreement (não é licença open-source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ O único código Python substancial é um validador de notebooks de contribuição, que checa seções obrigatórias, células sem saída e imagens locais — `scripts/validate_notebook.py` · `validate_notebook`
✓ O servidor MCP do repositório é um tutorial que consulta preço de criptomoeda via CoinGecko com FastMCP — `all_agents_tutorials/scripts/mcp_server.py` · `get_crypto_price`
✓ App Flask mínimo que só serve uma página HTML estática de registro — `data/e2e_testing_agent_app.py` · `index`
✓ Script JavaScript de OCR de recibo usando llama-ocr com chave de API de ambiente, parte de um exemplo de agentes de mercado — `data/grocery_management_agents_system/input/extract_items.js` · `getMarkdownAndSave`
✓ A maior parte do repositório são ~80 notebooks tutoriais de agentes, sem biblioteca ou pacote instalável — `all_agents_tutorials/README.md` · `README`
✗ Há apenas dois testes reais, ambos de tutoriais específicos, mais o teste do validador — `tests/test_hitl_approval_agent.py` · `test_hitl_approval_agent`

### nemo/switchyard — indisponível

repositório inexistente ou privado
