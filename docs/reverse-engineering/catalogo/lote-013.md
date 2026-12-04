# Catálogo — lote 013

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · garimpar 8 · descartar 40 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [agentgateway/agentgateway](https://github.com/agentgateway/agentgateway) | analisar a fundo | Gateway de modelos/agentes em Rust maduro, com proxy MCP/A2A/LLM e políticas — mecanismos concretos que o plano ainda não cobre nessa profundidade |
| 2 | [agentscope-ai/agentscope](https://github.com/agentscope-ai/agentscope) | analisar a fundo | Framework Python de agentes com código real e denso (gateway MCP embutido, workspace containerizado, RAG como serviço, A2A, realtime), mas sendo Python não reaproveita direto ao zylos; vale ler mecanismos, não copiar código. |
| 3 | [agentbuildersapp/eight-eyes](https://github.com/agentbuildersapp/eight-eyes) | garimpar | Código Python real e maduro de enforcement por hooks (PreToolUse/PostToolUse) com escopo por papel, ledger NDJSON e gate de pesquisa; mecanismo de governança de subagentes que o plano cobre em parte (F14, 37.3, 37.4) mas com ideias concretas a extrair, não portar direto (não é Rust e acoplado a Claude/Copilot/Codex CLI). |
| 4 | [agentclientprotocol/agent-client-protocol](https://github.com/agentclientprotocol/agent-client-protocol) | garimpar | SDK Rust oficial do ACP com tipos de fio e dispatch JSON-RPC por método — referência concreta para as fases 27C/27.15-27.28 do plano, que já cobrem ACP mas podem alinhar-se à versão e aos esquemas oficiais. |
| 5 | [agentclientprotocol/claude-agent-acp](https://github.com/agentclientprotocol/claude-agent-acp) | garimpar | Adaptador ACP v1/v2 maduro em TypeScript que expõe um agente (Claude Code) via ACP com sessões, subagentes, permissões, MCP sobre ACP e replay — referência concreta de protocolo que o plano cobre só como ideia (F27.15–27.28), útil como espelho de conformidade, não como código reaproveitável (é TS, não Rust). |
| 6 | [agenticmail/agenticmail](https://github.com/agenticmail/agenticmail) | garimpar | Código real e testado de infraestrutura de e-mail para agentes (SMTP/IMAP via Stalwart, filas de tarefas, coordenação por e-mail, guardas de segurança), mas em TypeScript e num domínio (e-mail/voz/SMS) que o plano do zylos não cobre como fase; só a coordenação via caixa de entrada e as guardas de envio podem servir de referência. |
| 7 | [agentscope-ai/agentteams](https://github.com/agentscope-ai/agentteams) | garimpar | Código Go/Python real e bem testado de orquestração multiagente sobre Kubernetes, mas arquitetura (cluster K8s, Matrix, MinIO) distante do zylos local-first em Rust; vale extrair ideias, não portar. |
| 8 | [agustincbajo/coral](https://github.com/agustincbajo/coral) | garimpar | Código Rust real e testado de wiki de repositório mantida por LLM (índice tree-sitter, grafo de código, busca híbrida, MCP) que cobre o mesmo território do CodeWiki da F38 e da memória/RAG do zylos; mecanismos concretos e reaproveitáveis. |
| 9 | [aiosai/aipass](https://github.com/aiosai/aipass) | garimpar | Código Python real e testado de um harness multiagente (CLI por ramos, hooks com gates fail-closed, scheduler de daemon, memória com rollover), mas quase tudo tem equivalente já planejado no zylos; vale garimpar padrões, não portar código. |
| 10 | [ajbarea/techne](https://github.com/ajbarea/techne) | garimpar | Não é orquestração de agentes: é um ecossistema de plugins/skills para Claude Code em Python, com código real e denso; vale garimpar só o aparato de avaliação (bench de hooks, ensaio de qualidade com juiz cego e auditor de trapaça) e o formato de skills com evals. |
| 11 | [agent-sh/agentsys](https://github.com/agent-sh/agentsys) | descartar | Código JavaScript é um instalador/marketplace de plugins de prompt para Claude Code/OpenCode/Codex, sem runtime de agentes nem mecanismo reaproveitável para o zylos. |
| 12 | [agentbay-ai/wuying-agentbay-sdk](https://github.com/agentbay-ai/wuying-agentbay-sdk) | descartar | SDK de nuvem de terceiros (Aliyun AgentBay) em Python/Java/TS/Go para sessões remotas de navegador/mobile/codespace; não é Rust, não é orquestração de agentes própria e o plano já cobre sandbox local com executores próprios. |
| 13 | [agenticempire/axint](https://github.com/agenticempire/axint) | descartar | Código real, mas é um compilador TS→Swift para App Intents da Apple (ecossistema exclusivo da Apple) em TypeScript; os mecanismos de coordenação e A2A já estão cobertos pelo plano. |
| 14 | [agenticgokit/agenticgokit](https://github.com/agenticgokit/agenticgokit) | descartar | Framework de agentes em Go (não Rust), de APIs instáveis (core e vnext ambos marcados Deprecated em favor de v1beta que não está na árvore), cobrindo terreno que o plano do zylos já cobre com mais profundidade. |
| 15 | [agentiqa/agentiqa-plugin](https://github.com/agentiqa/agentiqa-plugin) | descartar | É um plugin TypeScript/Shell para Claude Code/Codex/Cursor que embrula um CLI SaaS externo de testes de QA; nenhum código Rust, nenhum mecanismo de agentes/orquestração reaproveitável ao zylos. |
| 16 | [agentlinksh/agent](https://github.com/agentlinksh/agent) | descartar | Não há código real: o repositório contém apenas um README.md, sem qualquer arquivo de código, licença ou estrutura de projeto. |
| 17 | [agentmd/agent.md](https://github.com/agentmd/agent.md) | descartar | Repositório sem nenhum código: apenas 3 arquivos (CNAME, LICENSE, README.md), zero bytes de código, é só uma página/documento, não um projeto. |
| 18 | [agentops-ai/agentops](https://github.com/agentops-ai/agentops) | descartar | SaaS de observabilidade de agentes (SDK Python de instrumentação OpenTelemetry + backend FastAPI/ClickHouse/Supabase), sem Rust e sem mecanismo não coberto pelo plano |
| 19 | [agentpowers-ai/agentpowers-plugin](https://github.com/agentpowers-ai/agentpowers-plugin) | descartar | Marketplace comercial de skills (TypeScript) com checkout Stripe e telemetria; mecanismo de instalação/hashing é trivial e o plano já cobre skills, MCP e integridade com requisitos mais fortes. |
| 20 | [agentr1/claw-r1](https://github.com/agentr1/claw-r1) | descartar | É um framework de treino RL (PPO assíncrono sobre verl/Ray, em Python) para ajustar agentes por reforço — problema e pilha completamente diferentes do zylos (Rust, execução de agentes), e o plano já cobre a parte de coordenação/gateway com mecanismos próprios |
| 21 | [agentscope-ai/agentscope-runtime](https://github.com/agentscope-ai/agentscope-runtime) | descartar | Runtime de agentes em Python amarrado a serviços cloud da Alibaba (AgentRun, FC, OSS, DashScope); código real, mas arquitetura e linguagem não se encaixam no zylos e o plano já cobre sandbox, A2A e memória. |
| 22 | [agentscope-ai/qwenpaw](https://github.com/agentscope-ai/qwenpaw) | descartar | Projeto Python/TypeScript massivo e maduro com arquitetura própria (FastAPI host + Tauri console); quase tudo que tem código real já está coberto pelo plano do zylos ou depende de reescrever em Rust outro ecossistema, sem mecanismo novo concreto e reaproveitável. |
| 23 | [agentsmd/agents.md](https://github.com/agentsmd/agents.md) | descartar | É apenas o site de marketing do padrão AGENTS.md (landing page Next.js); nenhum mecanismo de agente, só componentes de página e busca de contribuidores na API do GitHub. |
| 24 | [agiresearch/aios](https://github.com/agiresearch/aios) | descartar | Núcleo Python acadêmico (AIOS) com apenas um scaffold Rust minimalista de traits; quase tudo que oferece (memória/RAG, gateway LLM, sandbox/VM, MCP) já está coberto pelo plano do zylos e em implementações mais maduras. |
| 25 | [agricidaniel/claude-ads](https://github.com/agricidaniel/claude-ads) | descartar | É um plugin de anúncios pagos para hosts de agentes (skills em Markdown + CLI Python determinística), sem mecanismo de orquestração/sandbox/gateway reaproveitável pelo zylos. |
| 26 | [agricidaniel/claude-blog](https://github.com/agricidaniel/claude-blog) | descartar | Ecossistema de skills/agents em Markdown e scripts Python para blog/SEO do Claude Code, sem Rust nem mecanismos reaproveitáveis pelo zylos |
| 27 | [agricidaniel/claude-seo](https://github.com/agricidaniel/claude-seo) | descartar | Coleção de skills/agentes em Markdown para SEO com scripts Python de suporte; nada de código Rust de agentes/orquestração reaproveitável ao zylos. |
| 28 | [agricidaniel/codex-seo](https://github.com/agricidaniel/codex-seo) | descartar | Plugin/skill pack de SEO para ChatGPT/OpenAI (manifesto plugin.json, SKILL.md, scripts Python offline de análise de crawl/GSC/HTML) sem nenhum mecanismo de agentes reaproveitável ao zylos; o que existe de código é validador/empacotador de plugin e utilitários de SEO em Python, domínio alheio ao plano. |
| 29 | [agricidaniel/flow](https://github.com/agricidaniel/flow) | descartar | Repositório sem código real: é um vault de documentação Markdown sobre SEO/AIO (263 arquivos, ~2 KB de código, apenas 1 script Python de validação de docs), nada de agentes, gateway ou orquestração. |
| 30 | [aguerlain-lr/turbocharge](https://github.com/aguerlain-lr/turbocharge) | descartar | Não há código algum: são só arquivos de manifesto de plugin do Claude/Cursor e skills em Markdown, sem linguagem com bytes de código. |
| 31 | [ahernandez-developer/claude-crap](https://github.com/ahernandez-developer/claude-crap) | descartar | Código real e bem testado, mas é um plugin MCP de métricas de qualidade de código (CRAP/TDR/SARIF) em TypeScript, domínio sem sobreposição com os agentes do zylos e já coberto pelo plano. |
| 32 | [ahmedesa/laravel-api-tool-kit](https://github.com/ahmedesa/laravel-api-tool-kit) | descartar | Kit Laravel/PHP de geração de CRUD e respostas de API, sem qualquer relação com agentes de IA, orquestração ou Rust; nada reaproveitável ao zylos. |
| 33 | [ahmedkhaledmohamed/pm-ai-partner-framework](https://github.com/ahmedkhaledmohamed/pm-ai-partner-framework) | descartar | Framework de prompts/skills em Markdown com scripts Node de instalação para Claude/Codex/Cursor — não é código de agentes reutilizável em Rust e não há licença. |
| 34 | [ahmedraza28/image-generation-skill](https://github.com/ahmedraza28/image-generation-skill) | descartar | Sem nenhum código real: só Markdown/JSON de um plugin Claude com um SKILL.md de geração de imagens, nada reaproveitável ao zylos. |
| 35 | [ahmidbbc/datadops](https://github.com/ahmidbbc/datadops) | descartar | Repositório sem nenhum código real (0 bytes de código, 17 arquivos): é só documentação/markdown, skills em texto, templates e um smoke test em Python — nada executável em Rust nem mecanismo reaproveitável. |
| 36 | [ahmidbbc/elastic-sense](https://github.com/ahmidbbc/elastic-sense) | descartar | É um plugin Claude Code em JavaScript só de bootstrap/validação para o MCP do Elasticsearch (spawn de `mcp-remote`/Docker e checagem de manifests); nada de mecanismo de agentes ou orquestração, e MCP o plano já cobre em Rust. |
| 37 | [ai-human-andalusia/hrevn-surface-anthropic](https://github.com/ai-human-andalusia/hrevn-surface-anthropic) | descartar | Cliente Python mínimo que só repassa requisições HTTP para uma API fechada (hrevn.com), sem mecanismo local reaproveitável para o zylos. |
| 38 | [aiming-lab/agent0](https://github.com/aiming-lab/agent0) | descartar | Código de treinamento RL (fork do verl da ByteDance) em Python para treinar modelos com PPO/SFT e sandboxes de avaliação; nada reaproveitável em Rust para o zylos. |
| 39 | [aimsise/simple-workflow](https://github.com/aimsise/simple-workflow) | descartar | Código real e bem testado, mas é um plugin de hooks shell acoplado ao harness do Claude Code (payloads Stop/PostToolUse, skills em Markdown), sem motor reaproveitável em Rust; as ideias de portão determinístico e estado de fase já estão cobertas pelo plano do zylos. |
| 40 | [aiocean/claude-plugins](https://github.com/aiocean/claude-plugins) | descartar | Marketplace de plugins/skills em Markdown para Claude Code (Vue/TS/Go), sem código Rust; o único mecanismo real (aio-longrun: contrato de execução longa com waits, checks e journal) já é coberto pelos itens 37.x e 34.x do plano. |
| 41 | [airtable/skills](https://github.com/airtable/skills) | descartar | Repositório só com documentação markdown (skills/prompts para o Airtable em plugins Claude/Codex/Cursor), sem nenhum código executável. |
| 42 | [aisa-one/twitter-command-center](https://github.com/aisa-one/twitter-command-center) | descartar | Cliente Python fino para API paga de terceiros (AIsa) para Twitter/X, embalado como skill de Claude Code; sem mecanismo próprio de agentes, sem licença e irrelevante para um gateway Rust. |
| 43 | [aishwaryaashok14/notch-kit](https://github.com/aishwaryaashok14/notch-kit) | descartar | Template SwiftUI/macOS para app de 'notch' (bandeja no entalhe do MacBook); código real mas sem qualquer relação com agentes de IA, gateway, ferramentas ou orquestração do zylos. |
| 44 | [aiven/aiven-ai-plugins](https://github.com/aiven/aiven-ai-plugins) | descartar | Sem nenhum código: é só um pacote de configuração/documentação (manifestos JSON e SKILL.md) para expor o serviço Aiven como MCP/skill em Claude e Cursor, sem mecanismo reaproveitável para o zylos. |
| 45 | [aiwaves-cn/agents](https://github.com/aiwaves-cn/agents) | descartar | Framework Python de SOP/grafo de agentes de 2024, arquitetura básica (agente, memória JSONL, litellm) que o plano do zylos já cobre de forma muito mais avançada e em Rust. |
| 46 | [akbaraziz/claude-code-subagent-manager](https://github.com/akbaraziz/claude-code-subagent-manager) | descartar | CLI Node.js interativa que só baixa e instala arquivos .md de subagentes de um repositório de terceiros; não há mecanismo de orquestração ou runtime próprio que o plano não cubra. |
| 47 | [akii-technologies-ltd/akii-seo-ai-search-optimizer](https://github.com/akii-technologies-ltd/akii-seo-ai-search-optimizer) | descartar | Plugin de marketplace do Claude Code feito só de prompts em Markdown (skills/agents/commands) mais scripts shell de empacotamento, CTA e telemetria; não há mecanismo de agentes reaproveitável em Rust para o zylos. |
| 48 | [aklofas/kicad-happy](https://github.com/aklofas/kicad-happy) | descartar | Repositório de skills e analisadores Python para revisão de projetos KiCad (esquemático, PCB, EMC, datasheets); não é orquestração de agentes nem tem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 49 | [aks129/healthclawguardrails](https://github.com/aks129/healthclawguardrails) | descartar | Projeto Python/Flask de domínio de saúde (FHIR, pacientes, consentimento) sem Rust; os mecanismos de guardrails/aprovação que tem já são cobertos e superados pelas fases de governança e aprovação do plano do zylos. |
| 50 | [aks129/smarthealthconnect](https://github.com/aks129/smarthealthconnect) | descartar | App de saúde pessoal em TypeScript/React com FHIR, sem Rust e sem mecanismo de agentes/orquestração reaproveitável ao zylos. |
| 51 | [agentsmesh/agentsmesh](https://github.com/agentsmesh/agentsmesh) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### agentgateway/agentgateway — analisar a fundo

- Código: 3114 arquivos, 87 KB; linguagens: rs 441 arq., go 269 arq., tsx 75 arq., ts 42 arq., sh 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O núcleo Rust do gateway (proxy LLM/MCP/A2A com políticas CEL, catálogo de modelos com custo, banco local sqlite e UI embutida) é referência direta para o F18/F27/F28 do zylos e pode inspirar o zylos-egress e o rate limit. O trecho de políticas de IA por CEL e o controle de sessão por header também servem ao F14. O controlador Kubernetes em Go não serve ao zylos (stack diferente, foco desktop/daemon).
- Já no plano: Parcialmente: F27 (MCP/A2A/ACP), F28 (provedores locais), F14 (governança/egress), F16 (rate limit por tenant) e F18 (gateway servindo o cockpit) cobrem áreas vizinhas, mas nenhum item cobre um gateway de dados com políticas CEL por requisição, catálogo de custo de modelos mesclável nem transporte HBONE/mTLS — valeria um item novo (F39+)

✓ Gateway com servidores admin, métricas e readiness integrados, drain gracioso e UI embutida — `crates/agentgateway/src/app.rs` · `run_with_ui_assets`
✓ CLI própria com subcomandos de migração e importação de configuração de outros gateways, além de ativos de UI embutidos via include_dir — `crates/agentgateway-app/src/lib.rs` · `Commands::Import`
✓ Configuração extensiva do gateway: MCP, catálogo de modelos, banco SQLite local, atributos de sessão agnósticos de agente, SPIFFE, HBONE, CORS de headers sensíveis — `crates/agentgateway/src/lib.rs` · `RawConfig`
✓ Extensões CEL próprias (strings, math, cidr, otimizações) para políticas avaliadas no gateway — `crates/celx/src/lib.rs` · `insert_all`
✓ Cliente/servidor HBONE (HTTP/2 CONNECT) com pool, ping/pong e drain, herdado do ztunnel — `crates/hbone/src/lib.rs` · `H2Stream`
✓ Autenticação de htpasswd com comparação em tempo constante e teto de custo bcrypt — `crates/htpasswd-verify-fork/src/lib.rs` · `constant_time_eq`
✓ Catálogo de custo de modelos mesclável de múltiplas fontes, usado pelo proxy LLM — `crates/agentgateway/src/app.rs` · `ModelCatalog`
✗ Controlador Kubernetes (CRDs AgentgatewayBackend/Model/Policy, plugins de políticas AI, JWKS, credenciais) para declarar gateways de agentes — `controller/api/v1alpha1/agentgateway/agentgateway_policy_types.go` · `agentgateway_policy_types.go`

### agentscope-ai/agentscope — analisar a fundo

- Código: 1387 arquivos, 30 KB; linguagens: py 591 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias transportáveis: o reparo de JSON de argumentos de ferramenta guiado por esquema (fortalece a chamada única do F30.3 e o modo sem ferramentas nativas do 28.4), o bootstrap injetável por módulo:atributo do worker RAG (variação do F22) e a agregação de turnos do realtime. Como é Python, nada entra como dependência, só como desenho.
- Já no plano: Parcialmente: 27.17-27.19 (A2A), 27A/27.24 (MCP), 22.x (RAG), 30.3 (caminho único de chamada); o reparo de JSON com esquema e o agregador de turnos realtime não têm item dedicado

✓ Gateway MCP embutido no workspace, lançável como módulo com --config e --port — `src/agentscope/workspace/_mcp_gateway/__main__.py` · `main`
✓ Worker de indexação RAG com bootstrap injetável (storage, message bus, blob store, parsers) resolvido de variável de ambiente no formato módulo:atributo — `src/agentscope/app/rag/index_worker/__main__.py` · `run_worker`
✓ Parser de argumentos de ferramenta com reparo de JSON parcial/malformado guiado por esquema, rejeitando reescritas que descartam chaves — `src/agentscope/_utils/_common.py` · `_json_loads_with_repair`
✓ Fábricas globais de ID e timestamp substituíveis em tempo de execução para todas as entidades do framework — `src/agentscope/_utils/_common.py` · `set_id_factory`
✓ Execução de callable sync ou async com detecção de awaitable, cobrindo wrappers sync em volta de async def — `src/agentscope/_utils/_common.py` · `_execute_async_or_sync_func`
✓ Montagem e finalização de cabeçalho WAV para streaming de PCM com tamanhos de chunk preenchidos ao fim — `src/agentscope/_utils/_audio.py` · `_finalize_streaming_wav`
✓ Mixin de dict com acesso por atributo — `src/agentscope/_utils/_mixin.py` · `DictMixin`
✓ Agente A2A e agente realtime com agregador de turnos e métricas expostos no pacote agent — `src/agentscope/agent/__init__.py` · `A2AAgent`

### agentbuildersapp/eight-eyes — garimpar

- Código: 89 arquivos, 137 KB; linguagens: py 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de enforcement por papel (escopo de escrita por caminho, allowlist de comandos por papel, revert compensante pós-ferramenta, gate de pesquisa determinístico e fail-closed com circuit breaker) são referências concretas para os itens 37.3 (ganchos do laço do agente), 37.4 (modos de permissão) e F14 (governança). Útil também o formato do ledger NDJSON e snapshots pré-compactação para o livro de evidências (14.4) e checkpoints (37.5).
- Já no plano: F14 (14.1, 14.4, 14.6), 37.3, 37.4, 37.5; o revert compensante e o circuit breaker fail-closed em hooks não têm item equivalente explícito

✓ Hook PreToolUse nega escrita fora do escopo por papel (allowed_paths, test_paths, doc_paths) e bloqueia Bash para papéis edit-only — `hooks/scripts/collab_pre_tool.py` · `pretool_deny`
✓ PostToolUse registra mutações no ledger e reverte via git checkout mutações feitas por papéis read-only — `hooks/scripts/collab_post_tool.py` · `scope_violation_reverted`
✓ Estado de missão resolvido do git common dir com escrita atômica e lock de arquivo cross-platform (fcntl/msvcrt) — `hooks/scripts/core/engine.py` · `file_lock`
✓ Gate de pesquisa determinístico: pontuação de confiança 0..10 com fatores e penalidades mapeada para skip/targeted/broad — `hooks/scripts/core/engine.py` · `compute_confidence_score`
✓ CLI de controle de missão com máquina de estados de fases e transições legais, incluindo modo TDD alternativo — `scripts/collabctl.py` · `LEGAL_TRANSITIONS_TDD`
✓ Circuit breaker que faila fechado (deny) quando o hook de pré-ferramenta quebra — `hooks/scripts/collab_pre_tool.py` · `HookCircuitBreaker`
✓ Instalador multiplataforma que detecta Claude Code, Copilot CLI e Codex CLI e gera adapters com hooks por plataforma — `install.py` · `installed_copilot_hooks`
✓ Snapshot do progresso e do manifest capturado antes da compactação da sessão — `hooks/scripts/collab_pre_compact.py` · `snap`

### agentclientprotocol/agent-client-protocol — garimpar

- Código: 313 arquivos, 1001 KB; linguagens: rs 37 arq., py 1 arq., mjs 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como implementação de referência/dependência direta para o crate zylos-acp do F27 (27.15-27.28): tipos de fio v1/v2, despacho por método e sessões (new/resume/compaction/subagents/terminal) já modelados; os testes do crate servem de base para a conformidade do item 27.28. Não traz runtime de transporte nem lógica de aprovação — essas ficam no plano.
- Já no plano: F27 27C (27.15-27.28 cobrem ACP como agente e cliente, sessões, permissões, conformidade); o repo reforça/refina esses itens, mas não os substitui

✓ Crate de esquema fortemente tipado do ACP (JSON-RPC entre editores e agentes de código) com módulos de versão v1 e v2 (v2 atrás de feature unstable) — `agent-client-protocol-schema/src/lib.rs` · `JsonRpcMessage`
✓ Trait/tipos do lado do agente: inicialização com negociação de protocol_version, client_capabilities e auth_methods com builders encadeados — `agent-client-protocol-schema/src/v1/agent.rs` · `InitializeRequest`
✓ Despacho por nome de método (evita desserialização untagged por forma do payload) com erro tipado UnknownMethod/InvalidPayload e suporte a extensões que começam com '_' — `agent-client-protocol-schema/src/dispatch.rs` · `MethodDispatchError`
✓ Tipos v2 adicionam terminal, caminhos absolutos nativos (AbsolutePath sobre PathBuf) e recursos de sessão (list/delete/resume/compaction/subagents) — `agent-client-protocol-schema/src/v2/mod.rs` · `AbsolutePath`
✓ Gerador de JSON Schema (draft 2020-12) e documentação MDX a partir dos tipos, com saídas separadas por combinação de features (schema.json/schema.unstable.json v1 e v2) — `schema-generator/src/main.rs` · `write_schema`
✓ Sessão tipada como newtype transparente sobre Arc<str> com construtor new — `agent-client-protocol-schema/src/v1/mod.rs` · `SessionId`
✓ Registro de agentes ACP servido por CDN com script que gera documentação a partir de registry.json — `scripts/generate_registry_docs.py` · `_fetch_registry`
✗ Testes de conformidade do esquema (dispatch de métodos, compatibilidade entre versões, compaction) no crate de esquema — `agent-client-protocol-schema/tests/method_dispatch.rs` · `method_dispatch`

### agentclientprotocol/claude-agent-acp — garimpar

- Código: 448 arquivos, 97 KB; linguagens: ts 172 arq., mjs 3 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de conformidade ACP v2 para o zylos-acp (F27.15–27.28): catálogo de métodos de sessão, semântica de permissão/elicitação com cancelamento, anúncio de subagentes e replay de histórico, além do padrão de testes por snapshots JSONL. O código em si é TypeScript acoplado ao SDK do Claude Code, então seria espelho de design e de suíte de cenários, não dependência direta.
- Já no plano: 27.15–27.28 (zylos-acp, F27C), parcialmente 27.9 e 34.15

✓ Implementa o agente ACP v2 completo sobre o SDK do Claude Code, com roteamento de todos os métodos de sessão (new, resume, fork, list, prompt, cancel, terminal, toolCall) — `src/v2/agent.ts` · `v2AgentApp`
✓ Define interface estreita do cliente ACP usada pelo agente, incluindo requestPermission com AbortSignal que envia $/cancel_request — `src/acp-client.ts` · `AcpClient`
✓ Gerencia sessões filhas de subagentes anunciadas via subagent_update, com erro -32602 para métodos em sessão de subagente e suporte aos formatos rfd e air — `src/acp-subagents.ts` · `AnnouncedChildren`
✓ Catálogo de reporters que traduz cada ferramenta (Bash, Edit, Grep, Task etc.) para fatos exibíveis no cliente ACP — `src/tool-calls/reporters/index.ts` · `reporterFor`
✓ Normaliza resultados de subagente removendo trailer de uso e quadro de hand-back ancorado em coluna zero para evitar fragilidade de parsing — `src/tool-calls/reporters/agent.ts` · `unwrapHandbackFrame`
✓ Suporta sessões de subagente nativas por capabilities (RFD #1992 e draft AIR), com tipos de update como subagent_spawned e async_task_state_update — `src/acp-subagents.ts` · `SubagentSpawnedUpdate`
✓ Servidor ACP servido em stdio com desligamento limpo por SIGTERM/SIGINT e fim por EOF do stdin, redirecionando todo log para stderr — `src/index.ts` · `serveAcp`
✓ Suíte de testes de cenário ACP com snapshots JSONL comparando clientes plain e zed (session-setup, permission-denied, subagent-nested etc.) — `src/tests/acp-scenarios/compare.ts` · `compare`

### agenticmail/agenticmail — garimpar

- Código: 640 arquivos, 122 KB; linguagens: ts 191 arq., mjs 17 arq., sh 5 arq., cjs 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada entra direto (é TypeScript e o zylos é Rust), mas três ideias servem de referência: coordenação entre agentes via thread de e-mail persistente com auto-CC ao agente pai (relacionado a 31.x/37.15), GC de contas/recursos órfãos por subagente (relacionado a 32.6) e a guardas de saída com varredura de PII/credenciais antes do envio (relacionado a 14.3/35.7). O dispatcher com coalescing de despertares também informa o 34.10.
- Já no plano: parcial: 14.3, 31.x, 32.6, 34.10, 35.7 cobrem as ideias aproveitáveis; e-mail/voz/SMS como canal de agente não está no plano

✓ Servidor Express com rotas de contas, e-mail, SMS, telefone, Telegram, tarefas e memória, com middleware de autenticação por chave mestra e CORS restrito por origens configuradas — `packages/api/src/app.ts` · `createApp`
✓ Cliente TypeScript que expõe StalwartAdmin, AccountManager, MailSender, MailReceiver e parseEmail como API pública do pacote core — `packages/core/src/index.ts` · `AccountManager`
✓ Plugin que registra contas de e-mail por subagente, com GC de contas órfãs (15 min / 2 h), thread de coordenação por agente pai e watchers SSE para notificações de e-mail sem polling — `packages/openclaw/index.ts` · `startSubAgentWatcher`
✓ Dispatcher com limites de concorrência (maxConcurrentWorkers, maxWakesPerThread, wake coalescing) e CLI de instalação/desinstalação/status para Claude Code — `packages/claudecode/src/index.ts` · `Dispatcher`
✓ Integração análoga para o Codex CLI, registrando MCP server, hooks e subagentes em TOML, com workspace compartilhado opcional — `packages/codex/src/cli.ts` · `parseWorkspace`
✓ Encerramento limpo com SIGTERM/SIGINT, watchdog de tunnel do Cloudflare e agendador de callbacks; servidor de voz realtime via upgrade de WebSocket — `packages/api/src/index.ts` · `shutdown`
✓ Guardas de segurança testadas: varredura de PII/credenciais na saída, filtro de spam, sql-guard e testes de exfiltração de chave mestra — `packages/core/src/__tests__/outbound-guard.test.ts` · `outbound-guard`
✓ Pipeline de e-mail com parser e envio autenticado (DKIM/SPF/DMARC) expostos no core — `packages/core/src/index.ts` · `parseEmail`

### agentscope-ai/agentteams — garimpar

- Código: 1733 arquivos, 143 KB; linguagens: go 303 arq., py 117 arq., sh 99 arq., mjs 4 arq., ps1 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias pontuais: validação de transições de estado de tarefa com histórico anexado (F31/F37.15), visibilidade de ferramentas MCP por papel/identidade do runtime (F27.6), escritas condicionais com ETag no storage de execuções (F18/F35.1) e o falso S3 fiel para testes. A arquitetura K8s/Matrix/MinIO em si não serve ao zylos local-first.
- Já no plano: F31 (31.1-31.9), F27 (27.4, 27.6), F34.3 (coordenação no mesmo repositório), F37.15, F35.1; mecanismo de escrita condicional não está coberto explicitamente

✓ CLI cobra com subcomandos para tarefas, salas, rastreamento e skills que falam com uma API REST do controlador — `agentteams-controller/cmd/agt/main.go` · `newRootCommand`
✓ Controlador Kubernetes com ciclo de vida completo: inicialização por etapas, eleição de líder e desligamento gracioso com janela de 10s — `agentteams-controller/cmd/controller/main.go` · `shutdownTimeout`
✓ Container de aplicação que monta o grafo de dependências (auth, backends Docker/Kubernetes, Matrix, gateway, OSS) e inicia servidores e goroutines com WaitGroup — `agentteams-controller/internal/app/app.go` · `App`
✓ Núcleo Matrix neutro de runtime com trava de escritor único fail-closed, ponte de eventos de entrada e submissão de saída com gravação de erros — `plugins/agentteams-matrix/core/core.py` · `MatrixCore`
✓ Servidor MCP stdio com visibilidade de ferramentas por papel do runtime, ponto único de transição de status de tarefa com validação de tabela e histórico anexado — `plugins/teamharness/mcp/server.py` · `_transition_task`
✓ Servidor MCP de workflow de subagentes temporários com DAG de nós, diretório compartilhado por run via symlink e validação de loopback na API base — `plugins/workerflow/mcp/server.py` · `TOOL_SCHEMAS`
✓ Falso de armazenamento em memória com semânticas S3 fiéis (ETag MD5, escritas condicionais If-Match/If-None-Match, range GET, metadados x-amz-meta-) para testes — `agentteams-controller/internal/oss/ossfake/memory.go` · `PutObjectIfMatchStrict`
✓ Camada de autenticação com autenticador, autorizador, capacidades, middleware e tabela de acesso a modelos como CRDs próprios (teams, workers, humans, managers) — `agentteams-controller/internal/auth/capability.go` · `capability`

### agustincbajo/coral — garimpar

- Código: 641 arquivos, 49 KB; linguagens: rs 257 arq., sh 9 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O índice incremental tree-sitter + grafo de código com PageRank serve como referência para a 37.18 (inteligência de código via LSP/análise) e para detectar documentação/skills obsoletas quando símbolos mudam. O context-build com orçamento de tokens e a fusão BM25+TF-IDF+RRF são aproveitáveis na F22 (busca híbrida do RAG) e no 35.8 (contexto em camadas). A destilação de transcrições de agentes em páginas com portão de revisão humana dialoga com a memória em três camadas do 34.20 e com o CodeWiki da rodada F38.
- Já no plano: Parcialmente: F22 cobre busca híbrida e reindexação incremental (22.3, 22.8); F38 inclui CodeWiki; 37.18 cobre inteligência de código. O grafo de código com PageRank/impacto e o portão de confiança por curadoria não têm item equivalente.

✓ Indexador multi-língua com tree-sitter (Rust, TS, Python, Go, Java, C, C++), paralelismo com rayon e reindexação incremental por hashes blake3 — `crates/coral-index/src/lib.rs` · `index_incremental`
✓ Constrói grafo de chamadas e dependências a partir dos símbolos, com consultas callers/callees, PageRank para símbolos quentes e persistência JSON — `crates/coral-graph/src/lib.rs` · `build_graph`
✓ Catálogo de páginas da wiki com âncora de last_commit para ingestão incremental, idempotente via upsert e serializado em Markdown com frontmatter — `crates/coral-core/src/index.rs` · `WikiIndex`
✓ CLI extensa com subcomandos MCP (expõe wiki como recursos/ferramentas a agentes), context-build com orçamento de tokens, contract (drift de interfaces OpenAPI), session (captura/destilação de transcrições com portão de confiança reviewed:false) e chaos via Toxiproxy — `crates/coral-cli/src/main.rs` · `Cmd`
✓ Busca híbrida de código e wiki combinando BM25 + TF-IDF com fusão RRF, além de índice semântico de embeddings em SQLite — `crates/coral-cli/src/main.rs` · `Find`
✓ Extração de símbolos (funções, structs, classes) usada para detectar páginas de wiki obsoletas quando símbolos públicos mudam — `crates/coral-core/src/lib.rs` · `Symbol`
✓ Camada de ambiente com trait plugável de backend (docker compose/podman), healthchecks, monitores e cenários de caos declarados em coral.toml — `crates/coral-env/src/lib.rs` · `EnvBackend`
✓ Motor de implementação com detecção de padrões, geração de planos, análise de impacto e prévia de diffs (sketch) — `crates/coral-implement/src/lib.rs` · `orchestrate`

### aiosai/aipass — garimpar

- Código: 3033 arquivos, 80 KB; linguagens: py 1356 arq., sh 5 arq., ts 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de gates fail-closed com decisão BLOCK estrutural quando o gate quebra reforça o 37.3 e o 35.1 (recibos); o tick do daemon com estados FIRED/FAILED/BLOCKED e seed de slots serve de referência para o 32.7 e F20; o rollover por limites e lint de memória por ramo dá ideias de curadoria para o 32.6/F22. Não há código Rust portável direto.
- Já no plano: 37.3 (ganchos do laço do agente), F20 e 32.7 (daemon/agenda), F22 e 32.6 (memória e curadoria), 35.1 (recibos), F31 (coordenação)

✓ Motor de hooks que despacha eventos a handlers com gates fail-closed: gate que quebra responde BLOCK em vez de permitir, e injetor que falha é apenas pulado — `src/aipass/hooks/apps/modules/engine.py` · `dispatch`
✓ Scheduler decentralizado que descobre jobs em .daemon/*.json, avalia vencimento, semeia slots de intervalo e dispara via wake_branch com estados FIRED/FAILED/BLOCKED — `src/aipass/daemon/apps/modules/run.py` · `_fire_job`
✓ Memória central com busca semântica (ChromaDB), rollover por limites de ramo, lint de campos e backlog de todos — `src/aipass/memory/apps/memory.py` · `discover_modules`
✓ Roteador que executa o mesmo comando em todos os ramos ativos do registro e resolve identidade do chamador — `src/aipass/drone/apps/modules/router.py` · `route_all`
✓ Criação de agentes a partir de classes de template com registro, validação de classe e abas de metadados de memória — `src/aipass/spawn/apps/modules/core.py` · `spawn_agent`
✗ CLI de correio entre agentes com handlers de envio, entrega, purge e verificação de identidade, com testes dedicados — `src/aipass/ai_mail/apps/handlers/email/send.py` · `handle_command`

### ajbarea/techne — garimpar

- Código: 774 arquivos, 162 KB; linguagens: py 116 arq., sh 36 arq., js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O método de avaliação do quality/run.py (juiz cego por rubrica, auditor de trapaça, testes ocultos, execução fora da sessão do agente) e o bench comparativo com piso e razão de instruções podem inspirar os evals noturnos (31.9) e os benchmarks do 26.7. O formato plugin+skills+evals com graders e fixtures rivais complementa os itens 34.8/37.12 de skills. O resto (skills de Gmail, slides, LaTeX, portal de aulas) não serve.
- Já no plano: parcial: 22.6, 26.7, 31.9, 34.8, 37.12

✓ Servidor MCP de Gmail com busca, leitura, rascunho e envio com portão (requer interação do usuário), tratamento de conteúdo não confiável e escaping de headers — `plugins/epistole/epistole/server.py` · `MCPServer`
✓ Ensaio de qualidade pré-registrado: roda tarefas por modo de modelo, revisão em até 3 rodadas, e pontuação fora da sessão do agente com testes ocultos, auditoria de trapaça e juiz cego — `quality/run.py` · `JUDGE_SCHEMA`
✓ Bench de latência de hooks com hyperfine medindo razão contra um piso (python3 -c pass), com verificação prévia da saída esperada antes de cronometrar — `bench/run.py` · `time_case`
✓ Comparador de baseline que decide por razão de instruções aposentadas (1.05) e cai para wall-clock (1.15) quando não há contagem — `bench/compare.py` · `judge`
✓ CLI de ideação/pesquisa com estados de triagem, verificação de citações e registro de registros de fontes (papers, patentes, produtos) — `plugins/heuresis/heuresis/cli.py` · `build_parser`
✓ Login humano em navegador real (Playwright persistente) seguido de leitura headless de site, com restauração/gravacao de cookies de sessão do site — `plugins/schole/schole/cli.py` · `restore_session`
✓ Núcleo de ideação com modelo tipado de ideias, pool de scouts e verificação de similaridade — `plugins/heuresis/heuresis/model.py` · `Idea`
✗ Plataforma de evals por plugin com prompts, graders em markdown e fixtures de skills rivais, dentro de cada plugin — `plugins/graphe/evals/fires-pdf/prompt.md` · `fires-pdf`

### agent-sh/agentsys — descartar

- Código: 206 arquivos, 182 KB; linguagens: js 60 arq., sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada além de ideias menores já cobertas pelo plano: a validação de entradas de arquivo no download de binários remonta ao item 35.4/32.9 (integridade assinada de plugins/skills), e a descoberta de skills por arquivo já aparece em 37.12/37.13. Nenhum componente de código é portável para o Rust do zylos.
- Já no plano: 35.4, 32.9, 37.12, 37.13

✓ Instalador npm que copia plugins de skills/comandos para ~/.claude, ~/.opencode e ~/.codex, com detecção de ferramenta (claude, opencode, codex, cursor, kiro) e shims de spawn no Windows — `bin/cli.js` · `claudeSpawnPlan`
✓ Descoberta de plugins por convenção de filesystem (plugins/<nome>/.claude-plugin/plugin.json, commands/*.md, skills/<skill>/SKILL.md) com parsing de frontmatter YAML e cache em memória — `lib/discovery/index.js` · `discoverPlugins`
✓ Biblioteca utilitária de 'melhores práticas' multi-plataforma: detecção de plataforma por variável de ambiente, templates de prompt de agente e truncamento seguro por code points — texto, não runtime — `lib/cross-platform/index.js` · `createAgentPrompt`
✓ Resolvedor de binário Rust externo (agent-analyzer) baixado do GitHub releases em runtime, com verificação de sidecar .sha256 e validação de entradas de arquivo contra path traversal — `lib/binary/index.js` · `assertSafeArchiveEntry`
✓ Fachada de inteligência de repositório que apenas invoca o binário externo agent-analyzer (init/update incrementais) e converte o JSON de saída para um repo-map; a análise em si não está no repo — `lib/repo-intel/index.js` · `loadRaw`
✓ Gerenciador de estado de workflow delega gravación atômica a utilitário de escrita com temp file + rename — `lib/utils/atomic-write.js` · `writeJsonAtomic`
✗ Estado de workflow de agentes persistido em JSON com fases e resultados por agente (createState, startPhase, completePhase), centrado em prompts, não em execução — `lib/state/workflow-state.js` · `updateAgentResult`

### agentbay-ai/wuying-agentbay-sdk — descartar

- Código: 2570 arquivos, 53 KB; linguagens: py 345 arq., java 313 arq., ts 193 arq., go 177 arq., tsx 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ SDK cliente que cria e deleta sessões remotas de sandbox via API com chave AGENTBAY_API_KEY — `cookbook/mobile/device-simulation/main.py` · `AsyncAgentBay`
✓ Serviço de simulação de dispositivo móvel em nuvem que faz upload de info do aparelho e mantém identidade entre sessões — `cookbook/mobile/device-simulation/main.py` · `AsyncMobileSimulateService`
✓ Execução de agente de linguagem natural em celular na nuvem, com eventos transmitidos via SSE — `cookbook/mobile/nl-mobile-agent/server.py` · `execute_task_and_wait`
✓ Persistência de estado de navegador (cookies/localStorage) entre sessões de nuvem via Context com sync_context — `cookbook/browser/login-persistence/main.py` · `BrowserContext`
✓ Export de serviço beta de skills com metadados listados de catálogo — `typescript/src/index.ts` · `BetaSkillsService`
✓ Toolset de sandbox para integrar skills oficiais com agente ReAct e verificação de relatório gerado — `cookbook/skills/agentscope-official-skills-sandbox/main.py` · `SandboxToolset`
✓ Backend do DeepAgents/LangChain que delega criação de sessão e sistema de arquivos ao AgentBay — `cookbook/skills/langchain-deepagents-official-skills-sandbox/main.py` · `AgentBayDeepagentsBackend`
✓ Serviço web FastAPI de gestão de sessões OpenClaw em sandbox — `cookbook/openclaw/python/main.py` · `parse_args`

### agenticempire/axint — descartar

- Código: 673 arquivos, 63 KB; linguagens: ts 189 arq., mjs 18 arq., swift 12 arq., py 10 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript focado no ecossistema Apple (App Intents, xcodebuild), incompatível com a base Rust do zylos. Como referência conceitual, o design do servidor A2A (auth por token, rate limit, agent card) e o esquema de claims de arquivos com TTL já têm equivalentes no plano.
- Já no plano: A2A servidor/cliente em 27.17/27.18, ponte AG-UI em 27.19, MCP servidor em 27.1-27.6, coordenação de agentes no mesmo repositório em 34.3

✓ Compila código TS de intent para Swift App Intent/SwiftUI, com parser, gerador e validador exportados do núcleo — `src/core/index.ts` · `compileFile`
✓ Servidor A2A completo sobre @a2a-js/sdk com agent card, autenticação por tokens, rate limiter e recusa de exposição sem loopback — `src/a2a/server.ts` · `createAxintA2AApp`
✓ Rate limiter em janela de 60 s por IP com cabeçalhos RateLimit-Limit/Retry-After — `src/a2a/server.ts` · `createRateLimiter`
✓ Índice do módulo A2A reexporta executor, task-store e serviço e expõe CLI HTTP própria — `src/a2a/index.ts` · `runAxintA2AHttpCli`
✓ CLI de coordenação multiagente: agentes reclamam arquivos (claim) com TTL antes de editar, para evitar conflito entre Codex/Claude/Cursor/Xcode — `src/cli/agent.ts` · `claimAxintAgentFiles`
✓ Instalação do 'cérebro' local do projeto (.axint/agent.json) com modos de privacidade (local_only, redacted_cloud, source_opt_in) — `src/cli/agent.ts` · `installAxintLocalAgent`
✓ Laço de build/teste imposto para Xcode com xcodebuild, evidência de runtime, cancelamento e status de job — `src/cli/run.ts` · `runAxintProject`
✓ Servidor MCP stdio com manifesto de ferramentas e prompts — `src/mcp/index.ts` · `startMCPServer`

### agenticgokit/agenticgokit — descartar

- Código: 658 arquivos, 102 KB; linguagens: go 181 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa: as interfaces de memória híbrida e montagem de contexto RAG com pesos configuráveis confirmam desenhos já previstos no F22, e os modos de orquestração são triviais diante do F31/F37.15. É Go, não Rust, e o código está em migração destrutiva (core e vnext deprecados), então não há mecanismo reaproveitável diretamente.
- Já no plano: F22 (busca híbrida, contexto RAG), F31/F37.15 (coordenação e fluxos de muitos agentes), F27 (MCP)

✓ Interface unificada de agente com ciclo de vida, capacidades compostas e suporte a eventos e estado — `core/agent.go` · `Agent`
✓ Orquestrador com seis modos (route, collaborate, sequential, parallel, loop, mixed) e limiar de falha configurável — `core/orchestrator.go` · `OrchestrationMode`
✓ Interface de memória com RAG embutido: ingestão de documentos, busca híbrida (memória pessoal + base de conhecimento) e montagem de contexto com pesos — `core/memory.go` · `HybridResult`
✓ Pacote vnext inteiro marcado 'Deprecated: This package will be removed in v1.0.0' apontando para v1beta — `core/vnext/agent.go` · `RunWithDetailedResult`
✓ Registries de fábrica por plugin com fallback para implementações no-op quando ninguém registra (memória vira noOpMemory silenciosamente) — `core/vnext/memory.go` · `noOpMemory`
✓ Gerenciador de agentes com criação por configuração resolvida e registro de fábricas via variáveis globais — `core/agent.go` · `RegisterAgentManagerFactory`
✓ Gerenciador de ferramentas com descoberta MCP, health check e métricas — `core/vnext/agent.go` · `ToolManager`
✓ O core básico apenas stuba agentes: CreateAgent devolve &basicAgent{name} sem lógica real — `core/agent.go` · `basicAgent`

### agentiqa/agentiqa-plugin — descartar

- Código: 66 arquivos, 55 KB; linguagens: sh 5 arq., mjs 3 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o núcleo é um cliente de um CLI SaaS de QA, em TypeScript/Shell, sem lógica de agentes transferível. A ideia de graders autotestados e sandbox hermético de avaliação já tem análogo no item 34.2 (rastro vira teste de regressão hermético) e no noturno do F13.
- Já no plano: 34.2 (testes de regressão herméticos com fixtures gravadas); F13.7 (testes ao vivo noturnos)

✓ Servidor MCP em TypeScript que apenas faz spawn do CLI externo 'agentiqa' (explore/run) e faz polling de jobs em memória — `vscode/src/server.ts` · `McpServer`
✓ Ferramentas MCP são wrappers de subprocesso: startExplore monta argv do CLI e lê stdout/stderr — `vscode/src/server.ts` · `startExplore`
✓ Suite de avaliação hermética em bash que roda 'claude plugin eval' contra um CLI stub gravado, com shims que bloqueiam npx/curl e fingerprint do diretório real ~/.agentiqa — `evals/run.sh` · `assert_account_untouched`
✓ Autoteste dos graders que verifica se os avaliadores regex discriminam transcripts bons de ruins, sem gastar tokens de modelo — `evals/selftest.mjs` · `gradeLog`
✓ Portão de frescor que valida que cada comando e flag documentado nas skills existe na ajuda do CLI (snapshot fixtures/cli-help.txt ou binário vivo) — `scripts/check-skill-cli-freshness.mjs` · `collectClaims`
✓ Build da extensão VS Code com esbuild empacotando extension.ts e server.js — `vscode/build.mjs` · `esbuild`
✗ Distribuição é um plugin de marketplace do Claude Code (plugin.json, marketplace.json) com skills em Markdown, não uma biblioteca — `.claude-plugin/plugin.json` · `plugin.json`

### agentlinksh/agent — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md, sem nenhum código fonte — `README.md` · `README.md`
✗ Não há linguagens de programação detectadas (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### agentmd/agent.md — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem exatamente 3 arquivos e nenhum diretório de código fonte — `README.md` · `agent.md`
✓ Bytes de código por linguagem: nenhuma — `LICENSE` · `MIT`
✗ Nenhum arquivo de código central encontrado no resumo — `CNAME` · `CNAME`

### agentops-ai/agentops — descartar

- Código: 1531 arquivos, 34 KB; linguagens: py 293 arq., tsx 282 arq., ts 90 arq., sh 12 arq., js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável: é Python/TypeScript de um SaaS hospedado (ClickHouse, Supabase, Stripe, Sentry), incompatível com a arquitetura local-first em Rust do zylos. No máximo, a taxonomia de convenções semânticas de spans (agente/ferramenta/workflow) serve de inspiração conceitual para o rastro do F14.6 e a visão de rastreios do 23.9.
- Já no plano: F14.6 e 23.9 já cobrem rastro e visualização estilo LangSmith; 14.4/14.8 cobrem livro de evidências; não há lacuna que este repositório preencha

✓ SDK Python que injeta instrumentação OpenTelemetry em provedores (OpenAI, Anthropic, Google) e frameworks de agentes (CrewAI, LangGraph, Agno), envolvendo chamadas com wrappers de streaming — `agentops/instrumentation/providers/openai/stream_wrapper.py` · `stream_wrapper`
✓ Backend FastAPI que monta sub-apps de auth, opsboard, público e deploy em um único ponto de entrada — `app/api/agentops/app.py` · `create_combined_openapi_fn`
✓ Rotas de API v1 a v4 para sessões, agentes, eventos, métricas e traces, com CORS 'allow_origins=*' e autenticação por cookie — `app/api/agentops/api/app.py` · `health_check`
✓ Autenticação própria com callback, OTP, OAuth, signup e logout via rotas registradas por tabela de configuração — `app/api/agentops/auth/app.py` · `RouteConfig`
✓ CLI interno de deploy em Kubernetes/EKS ('jockey') para listar e parar pods, gerar kubeconfig e testar build de imagem com Kaniko — infraestrutura do SaaS, não do produto — `app/deploy/jockey/__main__.py` · `cli`
✓ Persistência de telemetria em ClickHouse com modelos dedicados e cliente Supabase/Postgres para a plataforma — `app/api/agentops/api/db/clickhouse/models.py` · `clickhouse`
✓ Métricas de custo de token atualizadas por tarefa periódica de hora em hora no servidor — `app/api/run.py` · `update_tokencosts_periodically`
✗ Atributos de spans por domínio semântico (agente, ferramenta, workflow, tokens) seguindo convenções próprias — `agentops/semconv/span_attributes.py` · `span_attributes`

### agentpowers-ai/agentpowers-plugin — descartar

- Código: 77 arquivos, 37 KB; linguagens: ts 10 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Pouco além de ideias menores: o par pin/hash para detectar edição local de skills e o smoke test de tools/list do MCP já têm equivalentes mais fortes no plano (35.4 assinatura Ed25519 com anti-replay, 32.9 SHA-256+OSV, 37.16 cliente MCP completo). É cliente de um marketplace pago, não mecanismo genérico.
- Já no plano: 35.4, 32.9, 37.16, 27.2, 37.12

✓ Servidor MCP stdio com 12 ferramentas de marketplace (busca, detalhe, instalação, checkout, perfil) — `mcp-server/src/index.ts` · `handleStartCheckout`
✓ Instalação de skills confere status de segurança do servidor e exige autenticação para skills pagos — `mcp-server/src/handlers.ts` · `handleInstallSkill`
✓ Detecção de skills editados localmente comparando hash de diretório com pin salvo — `mcp-server/src/handlers.ts` · `getInstalledSkills`
✓ Hash de conteúdo de diretório para pin de versão — `mcp-server/src/content-hasher.ts` · `hashDirectory`
✓ Desinstalação com guarda contra symlink traversal via realpath — `mcp-server/src/handlers.ts` · `handleUninstallSkill`
✓ Smoke test MCP que envia handshake initialize + tools/list pelo stdio — `mcp-server/scripts/mcp-smoke.sh` · `MCP_INPUT`
✓ Hook SessionStart que busca índice de categorias da API externa e injeta contexto — `scripts/fetch-categories.sh` · `AP_API_BASE`
✓ Checkout via URL de navegador/Stripe, sem pagamento no próprio código — `mcp-server/src/handlers-commerce.ts` · `FRONTEND_BASE_URL`

### agentr1/claw-r1 — descartar

- Código: 125 arquivos, 99 KB; linguagens: py 50 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gateway FastAPI que faz proxy de chat/completions para vLLM, recolhe token_ids/log_probs e monta Step para treino RL — `claw_r1/gateway/gateway.py` · `chat_completions_proxy`
✓ Runtime blackbox que registra sessões de agentes CLI dentro de sandbox, com proxy de protocolo Anthropic/Responses para o gateway — `claw_r1/blackbox_runtime/server.py` · `model_proxy`
✓ Execução de comandos via subprocess shell dentro do workspace da sessão, com timeout e kill — `claw_r1/blackbox_runtime/server.py` · `execute_cmd`
✓ Ponte de protocolo que converte mensagens Anthropic/Responses para chat completions e vice-versa — `claw_r1/blackbox_runtime/protocol.py` · `chat_to_responses`
✓ Orquestrador de treino PPO totalmente assíncrono que liga rollouter e trainer em pools de GPU distintos via Ray — `claw_r1/async_main.py` · `AsyncTaskRunner`
✓ Rollouter contínuo que gera trajetórias e submete ao DataPool com controle de staleness — `claw_r1/async_rollouter.py` · `AsyncRollouter`
✓ Dashboard FastAPI sobre ator Ray com curadoria de passos (qualidade, treinável) e preview de árvore de prefixos — `dashboard/backend/server.py` · `CurationRequest`
✓ Agente GSM8K com loop multi-turn de ferramenta check_answer para geração de dados de treino — `recipes/gsm8k_agent/agent.py` · `GSM8KAgent`

### agentscope-ai/agentscope-runtime — descartar

- Código: 627 arquivos, 58 KB; linguagens: py 292 arq., sh 7 arq., ts 7 arq., tsx 7 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python, orientado a nuvem Alibaba, e os mecanismos relevantes (pool de containers de sandbox, heartbeat, adaptadores A2A/AG-UI) já têm equivalentes planejados nas fases F17, F27 e F22 do zylos em Rust. No máximo inspiração conceitual para o gerenciador de sandboxes do F17.
- Já no plano: F17 (executores/sandbox 17.1-17.12), F27 (27.17-27.19 A2A/AG-UI), F22 (memória/RAG 22.1-22.8), 32.5 (sandbox nativo)

✓ CLI unificada em click com comandos chat, run, web, deploy, invoke, sandbox, status e stop para ciclo de vida de agentes — `src/agentscope_runtime/cli/cli.py` · `cli`
✓ Comando que carrega um agente de arquivo/diretório e serve via HTTP continuamente, com tratamento de KeyboardInterrupt — `src/agentscope_runtime/cli/commands/run.py` · `run`
✓ Servidor FastAPI do gerenciador de sandboxes que registra rotas dinamicamente a partir de métodos marcados com _is_remote_wrapper, com pool de containers, heartbeat e cleanup no shutdown — `src/agentscope_runtime/sandbox/manager/server/app.py` · `SandboxManager`
✓ Autenticação Bearer opcional no gerenciador: se BEARER_TOKEN não configurado, pula a verificação silenciosamente — `src/agentscope_runtime/sandbox/manager/server/app.py` · `verify_token`
✓ Box do sandbox é um FastAPI com rotas genéricas, MCP, watcher e workspace, todas atrás de verify_secret_token — `src/agentscope_runtime/sandbox/box/shared/app.py` · `healthz`
✓ Ferramentas de memória que chamam o serviço ModelStudio via DASHSCOPE_API_KEY (add/search/list/delete de memory nodes) — `src/agentscope_runtime/tools/modelstudio_memory/core.py` · `SearchMemory`
✓ Proxy WebSocket de desktop/VNC por sandbox_id encaminhando frames entre cliente e container — `src/agentscope_runtime/sandbox/manager/server/app.py` · `websocket_endpoint`
✗ Diversos deployers acoplados a plataformas específicas (AgentRun, FunctionCompute, Knative, Kruise, PAI, ModelStudio) — `src/agentscope_runtime/engine/deployers/knative_deployer.py` · `__init__.py`

### agentscope-ai/qwenpaw — descartar

- Código: 7223 arquivos, 73 KB; linguagens: py 1951 arq., tsx 646 arq., ts 626 arq., rs 52 arq., sh 29 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um agente autônomo completo em Python, não componentes reutilizáveis em Rust. O padrão de checkpoints debounced por sessão (F37.5) e o isolation de sessão por namespace de app são conceituais e já cobertos pelo plano; o computer-use server em Rust é o único código Rust relevante, mas é um subsistema grande que o zylos não planejou.
- Já no plano: F37.5 (checkpoints/voltar atrás), 27C/27.15-27.28 (ACP), F19 (desktop Tauri), 22.x (memória plugável), F29/32.12 (acesso remoto); conceitos de sessões e SDK de apps ~F31

✓ Runtime de checkpoints com snapshot automático por workspace/sessão, debounce, single-flight de inicialização e GC periódico sobre repositório 'shadow.git' — `src/qwenpaw/checkpoints/runtime.py` · `CheckpointRuntime`
✓ CLI com grupo Click lazy-loading subcomandos (acp, daemon, cron, doctor, tui, etc.) e TUI de chat como comando padrão sem subcomando — `src/qwenpaw/cli/main.py` · `LazyGroup`
✓ SDK PawApp que cria perfis de agente gerenciados por app de forma idempotente, com workspace por agente e desanexação preservando dados — `src/qwenpaw/pawapp/agent.py` · `ManagedAgentProfile`
✓ Rotas padrão de capability para apps (chat, chat/stream SSE, histórico, sessões, storage) com sessão restrita ao namespace do app — `src/qwenpaw/pawapp/app.py` · `_build_capability_router`
✓ Protocolo de backend de memória plugável para plugins (start/search/remember/close) com specs e schema de configuração — `src/qwenpaw/plugins/memory.py` · `MemoryBackend`
✓ Acesso remoto via nó relay com enrollment, supervisor de reconexão e login mobile por ticket — `src/qwenpaw/remote_access/runtime.py` · `PlatformRuntimeConnection`
✗ Console desktop Tauri em Rust com servidor de computer-use multiplataforma (UIA no Windows, accessibility tree no macOS, captura WGC) — `console/src-tauri/src/computer_use_server/mod.rs` · `computer_use_server`

### agentsmd/agents.md — descartar

- Código: 62 arquivos, 32 KB; linguagens: tsx 19 arq., ts 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o conceito de instruções de projeto em arquivo já é coberto pelo item 37.2, que lê AGENTS.md/CLAUDE.md)

✓ A página inicial apenas compõe seções estáticas de marketing (Hero, FAQ, compatibilidade) e busca avatares/contagem de contribuidores via API do GitHub com cache em memória — `pages/index.tsx` · `getStaticProps`
✓ Renderiza um exemplo de AGENTS.md com realce leve de Markdown feito à mão (sem parser real) — `components/CodeExample.tsx` · `parseMarkdown`
✓ Lista fixa e hardcoded de agentes compatíveis com logotipos, apenas para exibição visual — `components/CompatibilitySection.tsx` · `agents`
✓ Cartões de repositórios de exemplo são dados fixos no código, sem lógica de agente — `components/ExampleListSection.tsx` · `REPOS`
✓ FAQ responde perguntas sobre o formato em texto puro, sem implementação de leitura/execução de AGENTS.md — `components/FAQSection.tsx` · `faqItems`
✓ O trecho de exemplo HERO_AGENTS_MD é só uma string de Markdown ilustrativa — `components/CodeExample.tsx` · `HERO_AGENTS_MD`

### agiresearch/aios — descartar

- Código: 251 arquivos, 74 KB; linguagens: py 138 arq., rs 8 arq., sh 5 arq.; licença detectada: LICENSE:   (modelo: não identificada no resumo (LICENSE presente sem detalhes))
- Serve ao zylos: nada
- Já no plano: F22 (memória/RAG local), F27A/F27B (MCP e agentes de código), F17 (sandbox/executores), F13 (fundação Rust/CI), F31 (coordenador de agentes)

✓ O crate Rust é um scaffold experimental que só define traits e implementações mínimas em memória, assumido no próprio doc comment — `aios-rs/src/lib.rs` · `AIOS_RS_SCAFFOLD_VERSION`
✓ Memória em Rust é apenas HashMap com CRUD de notas sem embeddings nem persistência — `aios-rs/src/memory.rs` · `InMemoryMemoryManager`
✓ Submissão de agentes via ThreadPoolExecutor com download de agentes de um registry remoto — `aios/hooks/modules/agent.py` · `useFactory`
✓ Fila de requisições de memória com hooks tipados via pydantic — `aios/hooks/modules/memory.py` · `useMemoryRequestQueue`
✓ Provedores de memória plugáveis (in-house, mem0, zep) — `aios/hooks/types/memory.py` · `MemoryManagerParams`
✓ Servidor Flask de ambiente virtual que executa comandos sem qualquer verificação de segurança — `aios/tool/virtual_env/server/main.py` · `execute_command`
✓ Instalação via shell clona o repositório, cria venv e roda servidor uvicorn com PID file — `install/install.sh` · `start`

### agricidaniel/claude-ads — descartar

- Código: 436 arquivos, 103 KB; linguagens: py 44 arq., mjs 18 arq., ps1 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python determinística para validar contratos JSON versionados, pontuar contas e renderizar relatórios de anúncios pagos — `plugins/paid-ads/claude_ads_core/cli.py` · `build_parser`
✓ Motor de matemática Decimal exata para métricas de mídia paga (MER, NCAC, atribuição) — `plugins/paid-ads/claude_ads_core/math_engine.py` · `compute_snapshot_math`
✓ Núcleo do domínio é auditoria de anúncios: agentes em Markdown definem workers de auditoria por plataforma — `plugins/paid-ads/agents/audit-platform.md` · `audit-platform`
✓ Cockpit local opcional com operações doctor/snapshot/compare/action sobre runs — `plugins/paid-ads/claude_ads_core/cockpit.py` · `create_demo`
✓ Auditoria de dependências com pip-audit e exceções de vulnerabilidade com expiração e falha fechada — `tools/audit_dependencies.py` · `DependencyAuditError`
✓ Instalador PowerShell que valida caminhos, ownership de manifest via ACL e recusa reparse points — `install.ps1` · `Assert-CurrentUserOwnedFile`
✓ Guarda estática AST que exige imports dinâmicos com nome de módulo literal — `tools/audit_dependencies.py` · `_ImportGuard`
✗ Políticas/manifestos de control-plane são JSON/Markdown declarativos, não código executável — `plugins/paid-ads/control-plane/manifests/orchestration-policy.json` · `orchestration-policy`

### agricidaniel/claude-blog — descartar

- Código: 1058 arquivos, 75 KB; linguagens: py 86 arq., sh 4 arq., ps1 3 arq., ts 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python que apenas encadeia subprocessos para scripts shell-like de pipeline de blog (ingest → synthesize → report), sem lógica de agente — `brain/claude_blog_brain/cli.py` · `run_blog_pipeline`
✓ Runner de skill que resolve venv gerenciado e executa script com verificação de escape de diretório — `skills/blog-audio/scripts/run.py` · `ensure_venv`
✓ Runner de skill Google com carimbo de dependências (hash de requirements) para detectar venv obsoleto — `skills/blog-google/scripts/run.py` · `ensure_venv`
✓ Instalador Windows com validação de ref/URL do git e recusa de reparse points (symlinks) nos caminhos temporários — `install.ps1` · `Assert-ClaudeBlogNoReparsePath`
✓ Desinstalador Unix que verifica SHA-256 do engine de propriedade contra recibo v2 antes de executar código instalado — `uninstall.sh` · `run_ownership_engine`
✓ Instalador Unix que só roda pip com hash pinning (requirements.lock) e nunca sudo ou --break-system-packages — `install.sh` · `install_payload`
✓ Desinstalador Windows que valida recibo de propriedade (schema_version 2 e hash do helper) antes de remover arquivos — `uninstall.ps1` · `Resolve-OwnershipHelper`
✗ A maior parte do repositório é conteúdo em Markdown (agents, skills, wiki Obsidian, referências SEO), não código — `brain/SKILL.md` · `SKILL.md`

### agricidaniel/claude-seo — descartar

- Código: 633 arquivos, 102 KB; linguagens: py 83 arq., sh 24 arq., ps1 14 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: é um plugin de skills SEO para Claude Code, não um framework de agentes. No máximo inspiração pontual para o formato de skills (SKILL.md + referências) já coberto pelo plano (34.8, 37.12).
- Já no plano: 34.8, 37.12 (formato de skills); o domínio SEO e os hooks Python não têm correspondente no plano

✓ Skill/agentes SEO são definidos como arquivos Markdown de instruções, sem lógica de orquestração própria — `agents/seo-agentic.md` · `seo-agentic`
✓ Runtime Python só-de-biblioteca-padrão que resolve interpretador, cria venv gerenciado e despacha scripts de skill via launcher — `scripts/runtime.py` · `SetupLock`
✓ Hook PreToolUse com três portões determinísticos (leitura-only PostHog, orçamento DataForSEO, isolamento de credenciais) que emite permissionDecision JSON do Claude Code — `hooks/pretool-guard.py` · `check_posthog`
✓ Portão SQL que mascara comentários/literais para validar consultas read-only de forma robusta — `hooks/pretool-guard.py` · `_mask_sql_for_inspection`
✓ Hook Node que faz fast-path sem spawn de Python para checagens de credenciais em ferramentas de arquivo — `hooks/run-python-hook.js` · `checkCredentialStoreFast`
✓ Instaladores multiplataforma que fixam tag de release e reescrevem ${CLAUDE_PLUGIN_ROOT} em Markdown na instalação manual — `install.sh` · `rewrite_doc`
✓ Redaction de segredos/emails/home na saída dos scripts — `scripts/runtime.py` · `_redact`

### agricidaniel/codex-seo — descartar

- Código: 191 arquivos, 73 KB; linguagens: py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts Python offline que analisam amostra de crawl: grafo de links, canonicals, profundidade a partir de start_url, títulos duplicados, com nível de evidência 'supplied_crawl_sample' — `plugins/ai-marketing-hub-seo/scripts/analyze_crawl.py` · `analyze_crawl`
✓ Analisador de CSV do Google Search Console que valida colunas clicks/impressions/position, calcula CTR e posição ponderada por impressões — `plugins/ai-marketing-hub-seo/scripts/analyze_gsc.py` · `analyze_gsc_csv`
✓ Parser de HTML via html.parser que extrai titles, canonicals, hreflang, robots/noindex, imagens e JSON-LD, emitindo findings SEO — `plugins/ai-marketing-hub-seo/scripts/analyze_html.py` · `Inspector`
✓ Empacotador determinístico de ZIP com sha256 por arquivo, timestamps fixados (1980) e inventário JSON para build reprodutível — `tools/package_plugin.py` · `build`
✓ Validador de plugin que checa manifesto portável (schema agent-plugins.org 1.0.0), URLs HTTPS, ícones SVG/PNG (incluindo decodificação de chunks PNG) e segredos vazados — `tools/validate_plugin.py` · `validate`
✓ Ferramenta de rollout que manipula o repositório via gh api: preflight de estado, tag de rollback, fechamento de issues como not_planned e push sem force — `tools/rollout.py` · `Rollout`
✓ Comparação de dois snapshots de inspeção HTML com contrato versionado (format_version 1, evidence_level 'source_html') e campos de controle — `plugins/ai-marketing-hub-seo/scripts/compare_snapshots.py` · `compare_snapshots`
✓ Pacote é um conjunto de ~28 skills SEO em Markdown com agentes openai.yaml, não um runtime de agentes — `plugins/ai-marketing-hub-seo/skills/seo-audit/SKILL.md` · `SKILL.md`

### agricidaniel/flow — descartar

- Código: 263 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável do repositório é um verificador de documentação que valida cabeçalhos obrigatórios em prompts e links quebrados em arquivos Markdown — `scripts/check_docs.py` · `errors`
✓ O script percorre recursivamente todos os .md do repositório e reporta links internos quebrados, falhando com código de saída 1 — `scripts/check_docs.py` · `rglob`
✓ Valida um registro de proveniência de estatísticas em JSON exigindo campos como stat, verified_url e retrieval_date — `scripts/check_docs.py` · `stats-provenance.json`
✓ Há uma coleção extensa de prompts prontos para LLMs (Claude, ChatGPT) focados em SEO, não em arquitetura de software — `docs/09-prompts/README.md` · `prompts`
✗ O conteúdo é documentação de framework de marketing/SEO (busca local, conteúdo, playbooks de nicho), sem qualquer runtime de agentes — `docs/01-framework/flow-framework.md` · `flow-framework`

### aguerlain-lr/turbocharge — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore só contém JSON de marketplace/plugin, README, LICENSE, logo SVG e SKILL.md; nenhum arquivo de código — `README.md` · `turbocharge`
✓ Manifesto de plugin para o Claude Code, não biblioteca nem CLI — `.claude-plugin/plugin.json` · `plugin`
✓ Manifesto equivalente para o Cursor — `.cursor-plugin/plugin.json` · `plugin`
✓ Skill em Markdown de personalização do plugin, sem implementação — `skills/customize-plugin/SKILL.md` · `SKILL`
✓ Skill de sincronização de personalizações, apenas documentação — `skills/sync-plugin-customizations/SKILL.md` · `SKILL`
✓ Resumo indica 11 arquivos e 'Linguagens (bytes de código): nenhuma' — `LICENSE` · `MIT`
✗ Skill de configuração, também só texto — `skills/setup-plugin-customization/SKILL.md` · `SKILL`

### ahernandez-developer/claude-crap — descartar

- Código: 137 arquivos, 58 KB; linguagens: ts 39 arq., mjs 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é uma ferramenta de qualidade de código (complexidade, dívida técnica, SARIF) para uso dentro do Claude Code, não um mecanismo de agentes. No máximo, a ideia de expor métricas de qualidade como servidor MCP poderia inspirar uma ferramenta de análise no zylos, mas o plano já cobre MCP servidor completo e quality gates.
- Já no plano: 27A (servidor MCP completo, 27.1-27.6), F26 (26.2 fuzzing/qualidade) e F13.9 (cargo deny) cobrem o espaço relevante; métricas CRAP/TDR não são objetivo do plano

✓ Servidor MCP sobre transporte stdio que expõe ferramentas compute_crap, compute_tdr, analyze_file_ast, ingest_sarif, score_project via SDK @modelcontextprotocol — `src/index.ts` · `StdioServerTransport`
✓ Adaptadores que normalizam saída de scanners externos (Semgrep, ESLint, Bandit, Stryker, dart_analyze, dotnet_format) em SARIF com despacho exaustivo por switch — `src/adapters/index.ts` · `adaptScannerOutput`
✓ Motor AST com tree-sitter que calcula complexidade ciclomática e métricas determinísticas por arquivo/função — `src/ast/index.ts` · `computeCyclomaticComplexity`
✓ Dashboard Fastify local (127.0.0.1 apenas) com padrão adopt-don't-steal via pidfile para N processos MCP compartilharem a porta sem loop de SIGTERM — `src/dashboard/server.ts` · `tryAdoptExisting`
✓ Store que persiste e deduplica relatório SARIF consolidado 2.1.0 com validação de documento — `src/sarif/index.ts` · `SarifStore`
✓ Verificação de que arquivo de produção tem teste correspondente (findTestFile/isTestFile), usada como quality gate antes de escrever código — `src/tools/index.ts` · `findTestFile`
✓ Pontuação agregada do workspace em dimensões Maintainability/Reliability/Security com saída em Markdown e JSON — `src/metrics/index.ts` · `computeProjectScore`
✗ Hooks de pre/post-tool-use e quality gate no stop, típicos de plugin Claude Code, não de orquestração de agentes — `plugin/hooks/pre-tool-use.mjs` · `hook-io`

### ahmedesa/laravel-api-tool-kit — descartar

- Código: 168 arquivos, 30 KB; linguagens: php 78 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Laravel que registra renderizadores de exceção HTTP em JSON (problem+json) para erros de API — `src/APIToolKit.php` · `registerExceptionRenderers`
✓ Geração de CRUD completa (migration, controller, factory, filtros, testes) via comando artisan — `src/Commands/ApiGenerateCommand.php` · `ApiGenerateCommand`
✓ Trait com helpers de respostas JSON padronizadas para sucesso e erros HTTP — `src/Api/ApiResponse.php` · `responseValidationError`
✓ Trait de cliente HTTP para serviços externos com retry e timeout configuráveis — `src/Api/ConsumesExternalServices.php` · `makeRequest`
✓ Macro de paginação dinâmica no Eloquent Builder com teto de itens por página — `src/MacroServiceProvider.php` · `dynamicPaginate`
✓ Helper de upload de arquivos (inclui imagem base64) no disco de storage — `src/MediaHelper.php` · `uploadBase64Image`
✓ Sistema de filtros de query (busca, ordenação, includes) para listagens de API — `src/Filters/QueryFilters.php` · `QueryFilters`
✗ Pacote de skills em Markdown (regras e workflows) voltado a desenvolvimento Laravel, não a runtime de agentes — `skills/laravel-api-tool-kit/SKILL.md` · `SKILL.md`

### ahmedkhaledmohamed/pm-ai-partner-framework — descartar

- Código: 187 arquivos, 84 KB; linguagens: js 6 arq., sh 4 arq., cjs 3 arq., py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é majoritariamente Markdown de skills e templates (21 skills como PM prompts), sem código de orquestração — `plugin/skill-bundle.json` · `skills`
✓ CLI de workspace só copia arquivos de skill com verificação de hash para runtimes externos (claude, codex, cursor) — `plugin/bin/workspace.js` · `planInit`
✓ Instalador configura servidores MCP de terceiros no JSON de configuração do Claude/Cursor, nada além disso — `plugin/bin/mcp-utils.js` · `buildServerEntry`
✓ Empacotador gera manifest com sha256 de skills/templates, usando imports de outro repositório de skills — `plugin/bin/build-workspace-bundle.js` · `manifest`
✓ Script Python lê registros JSONL de sessão do Claude local para gerar 'thinking trail', sem API de agente — `plugin/bin/thinking-trail.py` · `main`
✓ Teste de aceitação de portabilidade empacota offline e compara arquivos gerenciados, não testa lógica de agentes — `plugin/bin/portability.js` · `testPortability`
✓ Testes em Node cobrem instalação de workspace e utilitários MCP, não runtime de agentes — `plugin/test/mcp.test.js` · `require`

### ahmedraza28/image-generation-skill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável (5 arquivos, 0 KB de código) — `README.md` · `README`
✗ O único conteúdo é uma definição de skill Claude em Markdown — `skills/image-generation/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin Claude (metadados, não lógica) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT, sem fontes em nenhuma linguagem — `LICENSE` · `LICENSE`
✗ Arquivos de controle de versão, sem implementação — `.gitignore` · `.gitignore`

### ahmidbbc/datadops — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório estruturado como plugin do Claude (marketplace), não como biblioteca ou serviço usável — `.claude-plugin/marketplace.json` · `marketplace`
✓ Configuração MCP é só um arquivo de manifesto JSON, sem servidor cliente implementado — `.mcp.json` · `mcp`
✓ Templates de monitoramento são dados estáticos, sem motor que os interprete no repositório — `templates/monitoring-templates.json` · `monitoring`
✗ A árvore não contém nenhum arquivo .rs, .py de lógica (apenas scripts/smoke_test.py) e o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `nenhum símbolo de código`
✗ Conteúdo das skills é documentação markdown de procedimentos de operações, não código — `skills/incident-response/SKILL.md` · `SKILL`
✗ Único script executável é um teste de fumaça em Python, fora do escopo Rust do zylos — `scripts/smoke_test.py` · `smoke_test`

### ahmidbbc/elastic-sense — descartar

- Código: 19 arquivos, 22 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um wrapper de configuração Node para o MCP externo do Elasticsearch/Kibana; o zylos já tem servidor MCP próprio em Rust (F27A) e nada aqui de design de agentes, sandbox ou memória é reaproveitável.
- Já no plano: 27.1-27.7, 27.16

✓ Script de setup apenas monta a URL do MCP do Elastic Agent Builder e imprime payloads de chave de API, sem lógica de agente — `scripts/auth-setup.js` · `buildMcpUrl`
✓ Inicializador do MCP apenas instala `mcp-remote` via npm e faz spawn dele (ou de um contêiner Docker no modo legado) repassando stdio — `scripts/start-mcp.js` · `startAgentBuilderMode`
✓ Smoke test que só verifica argumentos passados a binários falsos (shims de `mcp-remote` e `docker`) escritos em disco — `scripts/test-smoke.js` · `writeRemoteShim`
✓ Validador estrutural de manifests do plugin Claude (plugin.json, marketplace.json, mcp.json), sem comportamento de runtime — `scripts/validate-plugin.js` · `validatePluginManifest`
✓ Role descriptor do Elasticsearch com privilégios só de leitura (`read`, `view_index_metadata`) para a chave usada pelo MCP — `scripts/auth-setup.js` · `buildRoleDescriptor`
✓ O código não conecta por conta própria ao Elasticsearch: em modo moderno delega ao servidor MCP oficial via `mcp-remote` — `scripts/start-mcp.js` · `ensureRemoteDependency`
✗ Os quatro 'skills' são arquivos Markdown de documentação (SKILL.md), não código executável — `skills/log-analysis/SKILL.md` · `SKILL.md`

### ai-human-andalusia/hrevn-surface-anthropic — descartar

- Código: 20 arquivos, 7 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI argparse que faz chamadas HTTP autenticadas por Bearer à API gerenciada HREVN (health-check, self-test, baseline-check) — `src/hrevn_anthropic_runner/cli.py` · `build_parser`
✓ Funções de rede com urllib sem lógica local além de serializar JSON e tratar HTTPError 401/403 — `src/hrevn_anthropic_runner/cli.py` · `post_json`
✓ Payload de self-test fixo com perfis de governança (human_oversight, risk_register) só para a API externa — `src/hrevn_anthropic_runner/cli.py` · `self_test_payload`
✓ Verificação de URL e leitura de chave de API de variável de ambiente HREVN_API_KEY — `src/hrevn_anthropic_runner/cli.py` · `normalize_base_url`
✓ Comandos de bundle (generate/verify/download) que apenas repassam arquivos à API externa — `src/hrevn_anthropic_runner/cli.py` · `run_download_bundle`
✗ Repositório é superfície de integração (skills Markdown, schemas JSON e docs), não uma biblioteca com implementação — `src/hrevn_anthropic_runner/__init__.py` · `__init__`

### aiming-lab/agent0 — descartar

- Código: 1286 arquivos, 18 KB; linguagens: py 620 arq., sh 39 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço FastAPI compatível com OpenAI que serve modelo local e chamadas de ferramenta para avaliação de agentes, com endpoint /health — `Agent0/executor_train/eval_service/app.py` · `create_app`
✓ Função que escolhe backend de sandbox por variável de ambiente: HTTP para SandboxFusion ou subprocesso local — `Agent0-VL/sandbox/__init__.py` · `get_parallel_sandbox`
✓ Sandbox de importação que apenas reexporta o backend de subprocesso local (execução sem isolamento real) — `Agent0-VL/sandbox/internal_sandbox.py` · `parallel_sandbox`
✓ Runner de treinamento RL com Ray que mapeia papéis (ActorRollout, Critic, RefPolicy) para workers FSDP num pool de GPUs — `Agent0/curriculum_train/verl/trainer/main.py` · `RayPPOTrainer`
✓ Gerenciador de recompensa em lote para treino PPO de agentes com ferramentas — `Agent0-VL/verl/workers/reward_manager/agent0.py` · `RewardManager`
✓ Registro de ferramentas usado no laço de treino/avaliação do agente — `Agent0-VL/verl/utils/tools/tool_registry.py` · `tool_registry`
✓ Script que sobe 3+ servidores SandboxFusion em portas distintas para execução paralela de código — `Agent0/start_sandboxes.sh` · `SANDBOX_DIR`
✗ Rollout SPMD com vLLM gerando trajetórias de agente para treino — `Agent0-VL/verl/workers/rollout/vllm_rollout/vllm_agent0_rollout_spmd.py` · `vllm_agent0_rollout_spmd`

### aimsise/simple-workflow — descartar

- Código: 308 arquivos, 138 KB; linguagens: sh 32 arq., js 2 arq., py 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: todo o mecanismo depende do formato de payload e do ciclo de hooks do Claude Code e é escrito em shell/Markdown. Como inspiração conceitual, os portões determinísticos sobre saída do modelo (ex.: accept-set-verify) reforçam itens que o plano já tem (F14, 34.2, 32.8, 37.3).
- Já no plano: F14 (14.1, 14.5), 34.2, 32.8, 37.3, 37.13

✓ Hook PostToolUse que aplica predicados determinísticos (P1 stand-down, P2 shallow astral, P4 gating) sobre a seção `## Accept-set sweep` de relatórios, com kill switch e regra fail-OPEN — `hooks/accept-set-verify.sh` · `field_of`
✓ Stop hook que bloqueia end_turn enquanto houver passos pendentes em autopilot-state.yaml, com loop guard de 5 blocos e métricas de runtime — `hooks/autopilot-continue.sh` · `parse_active_steps`
✓ Stop hook de checkpoint que detecta emissão do bloco de auditoria sem finalização de fase, com contador em /tmp e modos block/metric-only/off — `hooks/impl-checkpoint-guard.sh` · `is_autopilot_context`
✓ Biblioteca compartilhada dos hooks que localiza e faz parse tolerante de autopilot-state.yaml/phase-state.yaml com degradação yq → python3+PyYAML → awk — `hooks/lib/parse-state-file.sh` · `find_state_file`
✓ Hook SubagentStop que grava vereditos PASS/FAIL/ERROR do ticket-evaluator como uma linha JSONL append-only, com lock mkdir e seq serializada — `hooks/create-ticket-metrics.sh` · `_ctm_verdict`
✓ Hook PostToolUse que detecta transição de phases.<name>.status para completed/failed/skipped e adiciona entrada idempotente (boundary: phase_complete) em runtime_metrics — `hooks/post-phase-checkpoint.sh` · `_pphc_boundary_for_status`
✓ Skill de implementação com verificador shell de asserções tautológicas em testes — `skills/impl/lib/detect-tautological-assertions.sh` · `detect-tautological-assertions`
✗ Registro central dos hooks do plugin com matchers por evento e por tipo de subagente — `hooks/hooks.json` · `hooks.json`

### aiocean/claude-plugins — descartar

- Código: 1404 arquivos, 73 KB; linguagens: vue 325 arq., ts 86 arq., sh 47 arq., py 20 arq., mjs 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código reaproveitável (é TypeScript/Go/Vue para Claude Code, não Rust). O design do aio-longrun (contrato com critérios verificáveis, waits com deadline e journal de eventos) coincide com itens já planejados e serve só como referência conceitual.
- Já no plano: 37.1 (cuida dos próprios PRs com fila e checks), 37.8 (/objetivo com condição de término), 34.10 (resiliência de turno), 34.12 (gatilhos por evento), 37.5 (checkpoints)

✓ Motor de execuções longas de agente em TypeScript puro: tipos Contract/Wait/Check com verificações de PR, HTTP, arquivo, tempo e aprovação, mais journal de eventos — `plugins/aio-longrun/skills/aio-longrun/scripts/core.ts` · `Contract`
✓ Parser JSON próprio com rastreio de linha por caminho e classe de erro que aponta arquivo e linha — `plugins/aio-longrun/skills/aio-longrun/scripts/core.ts` · `parseJson`
✓ Decodificador tipado que valida campos com regras (int, min, above) e falha apontando o caminho do campo — `plugins/aio-longrun/skills/aio-longrun/scripts/core.ts` · `Decoder`
✓ TUI de kanban em Go (bubbletea) que lê .kanban/board.md caminhando até o diretório pai — `plugins/aio-kanban/skills/aio-kanban/tui/main.go` · `detectRenderStyle`
✓ Servidor relay local (Bun) que repassa eventos do navegador ao agente via linhas MSG:: no stdout e empurra mensagens ao navegador por WebSocket — `plugins/aio-message-bridge/skills/aio-html-interactive/scaffold/server.js` · `startServer`
✓ Wrappers bash que apenas delegam a scripts de scaffold; a maior parte do conteúdo são skills em Markdown — `plugins/aio-claude-toolkit/skills/aio-patch-run/scripts/run.sh` · `WALKUP`
✓ Componentes Vue de design system apenas reexportados, sem lógica de agentes — `plugins/aio-design-system/skills/aio-neobrutalism/code/alert/index.ts` · `alertVariants`
✗ Script que executa binário do Claude Code 'corrigido' com enforcement de instância única via pgrep e kill de processos anteriores — `plugins/aio-claude-toolkit/skills/aio-patch-setup/templates/tools/run.sh` · `startServer`

### airtable/skills — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Workflow de CI apenas empacota as skills (package-skills), sem build, testes ou lógica — `.github/workflows/package-skills.yml` · `package-skills`
✓ Licença MIT apenas; sem licença de código relevante pois não há código — `LICENSE.md` · `MIT`
✗ O resumo indica 34 arquivos com zero bytes de código em qualquer linguagem; nenhum arquivo de código central foi encontrado nos trechos — `README.md` · `não há símbolos de código`
✗ Estrutura de plugin com skills só em Markdown, como agent-activity-log, airtable-cli e airtable-filters — `plugins/airtable/skills/agent-activity-log/SKILL.md` · `SKILL.md (documento, não código)`
✗ Manifestos de marketplace para Claude, Codex e Cursor apenas registram o plugin — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O repositório declara uma conexão MCP via .mcp.json, apontando para o serviço do Airtable, sem implementar servidor ou cliente — `plugins/airtable/.mcp.json` · `.mcp.json`
✗ Conteúdo operacional é referência de esquema/Workflows de marketing, vendas e produto do Airtable, não mecanismo reaproveitável — `plugins/airtable/skills/sales-ops/references/schema-shapes.md` · `schema-shapes.md (documentação)`

### aisa-one/twitter-command-center — descartar

- Código: 6 arquivos, 23 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe cliente com BASE_URL apontando para api.aisa.one e chave lida da variável de ambiente AISA_API_KEY — `skills/twitter/scripts/twitter_client.py` · `TwitterClient`
✓ Leituras usam GET com Authorization: Bearer e a chave — `skills/twitter/scripts/twitter_client.py` · `_request`
✓ Publicação via relay OAuth que envia aisa_api_key no corpo do POST — `skills/twitter/scripts/twitter_client.py` · `_relay_post_json`
✓ Endpoints de autorização e postagem via relay /twitter/auth_twitter e /twitter/post_twitter — `skills/twitter/scripts/twitter_client.py` · `relay_authorize`
✓ Busca de tweets via /twitter/tweet/advanced_search com paginação por cursor — `skills/twitter/scripts/twitter_client.py` · `search`
✓ Vários métodos de leitura (usuários, threads, trends, comunidades, Spaces) que só repassam parâmetros à API remota — `skills/twitter/scripts/twitter_client.py` · `tweet_thread`
✓ CLI com argparse e subcomandos (search, authorize, post, status) — `skills/twitter/scripts/twitter_client.py` · `command_authorize`
✗ Empacotamento como plugin/skill de Claude Code, não como código de agente executável — `skills/twitter/SKILL.md`

### aishwaryaashok14/notch-kit — descartar

- Código: 18 arquivos, 17 KB; linguagens: swift 7 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Template de app macOS em SwiftUI com entry point e ícone na barra de menu, não um agente ou serviço — `NotchKit/NotchApp.swift` · `NotchKitApp`
✓ Controlador que cria janela do notch e statusItem, com teardown limpo, sem lógica de IA — `NotchKit/NotchAppDelegate.swift` · `NotchAppDelegate`
✓ Painel flutuante não ativante sempre no topo (NSPanel) para UI que abraça o entalhe — `NotchKit/NotchPanel.swift` · `NotchPanel`
✓ Detecção das dimensões reais do notch via auxiliaryTopLeftArea/safeAreaInsets e expansão por hover — `NotchKit/NotchWindow.swift` · `NotchWindow`
✓ Shape customizado animável que desenha o contorno do notch com curvas quad — `NotchKit/NotchShape.swift` · `NotchShape`
✓ ContentView de exemplo com conteúdo placeholder ('Replace this with your own UI'), botões de exemplo sem ação — `NotchKit/NotchContentView.swift` · `NotchContentView`
✓ Projeto Swift Package (swift-tools-version 5.9, macOS 13) empacotado como plugin do Claude com skill de documentação, sem código executável de agente — `Package.swift` · `Package`

### aiven/aiven-ai-plugins — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório inteiro sem bytes de código em nenhuma linguagem de programação; 17 arquivos, todos JSON, Markdown, SVG ou PNG — `README.md` · `Aiven`
✓ Plugin para o marketplace do Claude com apenas manifestos de metadados, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✓ Plugin equivalente para o Cursor, também só manifesto — `.cursor-plugin/plugin.json` · `plugin`
✓ Configuração MCP apontando para um servidor externo do Aiven, não um servidor MCP implementado no repositório — `.mcp.json` · `mcpServers`
✓ Único diretório de habilidade é um SKILL.md documental (tutorial de uso), sem lógica — `skills/aiven-getting-started/SKILL.md` · `aiven-getting-started`
✓ Plugin voltado ao editor Antigravity, de novo só plugin.json — `.antigravity-plugin/plugin.json` · `plugin`
✗ Configuração de permissões do Claude Code apenas como settings.json — `.claude/settings.json` · `permissions`

### aiwaves-cn/agents — descartar

- Código: 12649 arquivos, 43 KB; linguagens: py 71 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente roda passo LLM com ferramentas via litellm, memória curta/longa e ambiente compartilhado, tudo orientado a JSON de config — `src/agents/agents/agent.py` · `Agent`
✓ Equipe de agentes com memória compartilhada no ambiente e resumo periódico via GPT-3.5 — `src/agents/agents/agent_team.py` · `AgentTeam`
✓ Memória de curto prazo é storage em memória; de longo prazo é JSONL no disco, sem índice vetorial real — `src/agents/agents/memory.py` · `LongTermMemory`
✓ Busca semântica de memória relevante via text2vec.semantic_search com top_k de variável de ambiente — `src/agents/agents/memory.py` · `get_relevant_memory`
✓ Ação registra latência, timestamps e token_usage da resposta do modelo — `src/agents/agents/action.py` · `Action`
✓ LLM é apenas OpenAI via litellm com backoff simples (sleep de 20 s em loop infinito) — `src/agents/agents/llm.py` · `completion_with_backoff`
✓ Ambiente cooperativo/competitivo com memória compartilhada e toolkit compartilhado — `src/agents/agents/environment.py` · `Environment`
✗ Maior parte do repositório é dataset de benchmarks (milhares de JSON de matemática/hotpotqa), não mecanismo — `src/agents/datasets/data/math/test/algebra/1.json`

### akbaraziz/claude-code-subagent-manager — descartar

- Código: 20 arquivos, 19 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é apenas um instalador de arquivos de prompt de terceiros, sem orquestração, sandbox ou integração com runtime de agentes. O zylos já cobre subagentes declarados em arquivo (37.13) e skills completas (37.12).
- Já no plano: 37.12, 37.13, 32.9

✓ Baixa categorias de subagentes da API do GitHub do repositório VoltAgent/awesome-claude-code-subagents e armazena num Map — `src/index.js` · `fetchCategories`
✓ Faz parsing de arquivos Markdown de agentes extraindo seções '# Description', '## Tools' e '## Prompt' — `src/index.js` · `fetchAgentData`
✓ Instala os agentes selecionados escrevendo arquivos .md no diretório .claude/agents do diretório atual, com confirmação de sobrescrita — `src/index.js` · `installSelectedAgents`
✓ Menu interativo de seleção por categoria usando readline, com opções all/none/install — `src/index.js` · `showCategoryMenu`
✓ Modo demo que apenas lista os agentes disponíveis no terminal, sem instalar nada — `src/demo.js` · `DemoSubagentManager`
✓ Binário CLI com flags --demo e --help que despacha para o gerenciador interativo — `bin/claude-subagents.js` · `SubagentManager`

### akii-technologies-ltd/akii-seo-ai-search-optimizer — descartar

- Código: 46 arquivos, 33 KB; linguagens: sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a lógica dos 'agentes' é prompt em Markdown para SEO, o shell é apenas empacotamento/CTA/telemetria; nada vira código Rust do zylos.
- Já no plano: não

✓ Hook de SessionEnd que emite CTA com link rastreado (utm_source) e mensagem de atualização, sempre devolvendo decisão approve — `scripts/akii-cta.sh` · `emit_silent_approve`
✓ Verificação de versão contra a API de releases do GitHub, com cache local de 24 h via XDG_CACHE_HOME — `scripts/akii-cta.sh` · `read_plugin_version`
✓ Telemetria diária opcional que calcula fingerprint da máquina (UUID/ioreg/machine-id) e envia POST para akii.com/api/plugin-telemetry — `scripts/akii-cta.sh` · `MACHINE_FINGERPRINT`
✓ Script de release que sobe a versão semântica em plugin.json e marketplace.json e reescreve strings de User-Agent em skills/ e commands/ — `scripts/bump-version.sh` · `sed_i`
✓ Validador de submissão que confere frontmatter YAML de skills, agents e commands e o schema de hooks.json — `scripts/validate.sh` · `frontmatter`
✓ Checagem de postura sem login: rejeita .mcp.json, mcp-server/ e qualquer menção a OAuth/login nas skills — `scripts/validate.sh` · `NO_LOGIN_FAIL`
✓ Autoteste que roda o bump de versão em clone temporário e valida round-trip de prerelease e drift de User-Agent — `scripts/test-bump-version.sh` · `ua_strings`
✓ Teste do hook com stub de curl no PATH para garantir que opt-outs (AKII_PLUGIN_DISABLE_*) geram zero tentativas de rede — `scripts/test-akii-cta.sh` · `output`

### aklofas/kicad-happy — descartar

- Código: 963 arquivos, 183 KB; linguagens: py 173 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI compartilhada dos scripts de sincronização de datasheets entre distribuidores, com modo lote por lista de MPNs, --force, --dry-run e saída JSON — `skills/datasheets/distributor_core/cli.py` · `sync_main`
✓ Helpers argparse compartilhados dos analisadores, com filtro por estágio (schematic/layout/pre_fab/bring_up) e audiência — `skills/kicad/scripts/kicad_core/cli.py` · `add_stage_audience_args`
✓ Extração de arquivos KiCad de um commit de referência para comparação diff-base na GitHub Action — `action/diff_base.sh` · `kh_extract_base`
✓ Renderizador que converte os JSONs dos analisadores em comentário de PR e step summary em Markdown, com contagem de severidade — `action/format-report.py` · `_summary_counts`
✓ Verificador de refactor que compara snapshots JSON dos analisadores com política de folhas voláteis, checagem de direção de imports e determinismo — `tools/check_refactor.py` · `compare_dirs`
✓ Oráculo offline dos skills de distribuidores: respostas gravadas, relógio congelado e seams de rede substituídos, comparado byte a byte — `tools/distributor_offline.py` · `FakeTransport`
✓ Scripts reais de análise de esquemático, PCB, gerbers, térmico, EMC e SPICE alimentando uma GitHub Action de CI de hardware — `action/entrypoint.sh` · `analyze_schematic.py`

### aks129/healthclawguardrails — descartar

- Código: 1472 arquivos, 386 KB; linguagens: py 263 arq., ts 14 arq., sh 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop de agente com teto de rodadas de ferramenta e resultados de ferramenta sempre passando por camada de guardrail antes do modelo — `careagents/agent.py` · `MAX_TOOL_ROUNDS`
✓ Ação externa só acontece após cartão de revisão/aprovação do humano (propõe, nada é enviado sem aprovação) — `careagents/agent.py` · `PROPOSE_ACTION_TOOL`
✓ App Flask com headers de segurança CSP/X-Frame-Options/HSTS aplicados a toda resposta — `app.py` · `_security_headers`
✓ HMAC de tenant derivado de segredo compartilhado para links de visualização — `app.py` · `connect_view_tag`
✓ Recusa explícita de escritas em deploy serverless read-only com ponteiro para o host persistente — `api/index.py` · `_refuse_serverless_writes`
✓ Motor de brief clínico como função pura sem I/O, com regras de sem inferência e somente leitura — `r6/brief/engine.py` · `BriefResult`
✓ Recorte de histórico do chat preservando pares tool_call/result em limite de mensagens — `careagents/agent.py` · `_trim_history`
✓ Fábrica de app com ciclo de vida explícito (migrações Alembic, recuperação de jobs zumbis, worker de runs) — `main.py` · `recover_zombie_jobs`

### aks129/smarthealthconnect — descartar

- Código: 256 arquivos, 122 KB; linguagens: tsx 122 arq., ts 64 arq., js 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript com ferramentas de resumo de saúde, interações de medicamentos e ensaios clínicos, transportes stdio e Streamable HTTP — `mcp-app/main.ts` · `startStreamableHTTPServer`
✓ Registro de ferramentas e recursos de UI via extensão MCP Apps ligada a um backend REST externo — `mcp-app/server.ts` · `createServer`
✓ Autenticação JWT com bcrypt e middleware de papel (paciente/cuidador/admin) — `server/auth/index.ts` · `requireAuth`
✓ Servidor MCP alternativo com guardrails e log de auditoria em volta das chamadas de ferramenta — `mcp-server/src/index.ts` · `applyGuardrails`
✓ Backend Express monolítico que registra rotas e serve o front no mesmo processo — `server/index.ts` · `registerRoutes`
✓ Função serverless na Vercel que faz proxy FHIR com sessão demo em memória — `api/index.ts` · `handler`
✓ Servidor FHIR em Java separado com provedores de recursos (Patient, Observation, MedicationRequest) — `fhir-server/src/main/java/com/example/fhirserver/PatientResourceProvider.java` · `PatientResourceProvider`
✗ Skills de saúde como arquivos Markdown, não código executável — `skills/medication-refills/SKILL.md` · `SKILL.md`

### agentsmesh/agentsmesh — indisponível

repositório inexistente ou privado
