# Catálogo — lote 004

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 26 · descartar 23 · indisponível 1 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [agricidaniel/claude-obsidian](https://github.com/agricidaniel/claude-obsidian) | garimpar | Código Python real e bem testado, mas é um plugin Claude Code/Obsidian voltado a vault local; só alguns mecanismos (avaliação de recuperação, transação com hash de aprovação, checkpoint Git) valem garimpo pontual. |
| 2 | [aiming-lab/simplemem](https://github.com/aiming-lab/simplemem) | garimpar | Código Python real e testado de memória de longo prazo (compressão semântica, busca híbrida, memória entre sessões com injeção de contexto e isolamento por namespace/tenant), mas é Python e o plano zylos já cobre o núcleo em F22/34.20 — vale garimpar padrões, não portar direto. |
| 3 | [ar9av/obsidian-wiki](https://github.com/ar9av/obsidian-wiki) | garimpar | Código real e maduro de superfície de memória em Markdown (log/im índice/cache quente com trava e gravação atômica), MCP server com OAuth/API key e context pack com orçamento — ideas úteis para a F22/22.5, mas é Python/Obsidian, não reaproveitável direto. |
| 4 | [astrbotdevs/astrbot](https://github.com/astrbotdevs/astrbot) | garimpar | Código real e maduro, mas em Python sob AGPL (incompatível com cópia direta no zylos): só serve como referência de ideias, e quase tudo já está coberto pelo plano (F22, F17, F27, F37). |
| 5 | [axoviq-ai/synthadoc](https://github.com/axoviq-ai/synthadoc) | garimpar | Código Python real e bem testado de RAG em wiki (busca híbrida BM25+vetor, citações com proveniência de linha, benchmarks de recuperação reutilizáveis), mas é AGPL e o plano já cobre o núcleo de memória/RAG no F22. |
| 6 | [basicmachines-co/basic-memory](https://github.com/basicmachines-co/basic-memory) | garimpar | Código real e maduro de memória local (grafo de conhecimento sobre Markdown, busca semântica com embeddings, MCP completo), mas em Python — só ideias e benchmark são reaproveitáveis no zylos Rust, e a licença AGPL impede copiar código. |
| 7 | [breferrari/obsidian-mind](https://github.com/breferrari/obsidian-mind) | garimpar | Código TypeScript real e testado (memória em vault Obsidian com índice QMD, MCP e hooks), mas é ecossistema Claude Code/Obsidian — só as ideias de ciclo de vida da memória servem, e o plano já cobre a maior parte. |
| 8 | [caspianmoon/memoripy](https://github.com/caspianmoon/memoripy) | garimpar | Memória de agentes com código real e maduro (admissão com quarentena/barreira de reinserção, gateway multi-tenant, MCP, auditoria), mas em Python e cobrindo terreno que o plano já encaminha — vale extrair ideias, não o motor. |
| 9 | [coleam00/claude-memory-compiler](https://github.com/coleam00/claude-memory-compiler) | garimpar | Código Python real e funcional para capturar transcritos, destilar memória e compilar wiki de conhecimento, mas todo acoplado ao Claude Code/Agent SDK e em Python, útil só como referência de desenho. |
| 10 | [ctxrs/ctx](https://github.com/ctxrs/ctx) | garimpar | Código Rust real e maduro de captura de histórico de agentes, MCP, skills e atribuição/blame com evidências imutáveis por geração — nada disso é memória/RAG como categorizado, mas há mecanismos concretos reaproveitáveis que o plano não cobre. |
| 11 | [davekilleen/dex](https://github.com/davekilleen/dex) | garimpar | Repositório Python real (não Rust) de vault pessoal estilo Obsidian, com mecanismos concretos e incomuns (motor de transação de arquivos crash-safe com journal/snapshot/rollback e projeção SQLite descartável de páginas Markdown) que valem garimpo pontual, embora nada do conjunto seja incorporável direto. |
| 12 | [dzmitrys-dev/supamem](https://github.com/dzmitrys-dev/supamem) | garimpar | Código Python real e bem testado de memória/RAG (Qdrant, híbrido BM25+denso, reranker, daemon de modelos), mas é Python e não Rust — útil só como referência de desenho, não como dependência. |
| 13 | [elara-labs/code-context-engine](https://github.com/elara-labs/code-context-engine) | garimpar | Código Python real e testado de RAG de código (chunker, embeddings, FTS+vetor, grafo) e memória entre sessões, mas não é Rust e o plano do zylos já cobre a maior parte no F22; vale garimpar técnicas, não integrar direto. |
| 14 | [eugeniughelbur/obsidian-second-brain](https://github.com/eugeniughelbur/obsidian-second-brain) | garimpar | Código real e bem escrito, mas é um ecossistema Python/TS/Shell para vaults Obsidian em cima do Claude Code; nada é Rust, porém tem padrões de MCP de vault, orçamento de injeção de contexto e avaliação de recuperação que valem garimpo. |
| 15 | [evermind-ai/everos](https://github.com/evermind-ai/everos) | garimpar | Código Python real e sólido de memória md-first (consolidação por reflexão, índice derivado LancDB/SQLite, agendador offline), mas é Python e o plano já cobre o motor de memória/RAG na F22; só a consolidação/reflexão episódica e a recuperação de jobs após crash são ideia aproveitável. |
| 16 | [garrytan/gbrain](https://github.com/garrytan/gbrain) | garimpar | Sistema de memória pessoal real e maduro em TypeScript (motor Postgres/PGLite, CLI, MCP, subagentes) com mecanismos de memória que complementam o F22, mas em TS e com escopo muito além do que o zylos precisa. |
| 17 | [gentleman-programming/engram](https://github.com/gentleman-programming/engram) | garimpar | Código Go real e maduro de memória persistente para agentes (servidor HTTP+MCP, deduplicação por topic_key, daemon com pidfile) — não é Rust e o plano cobre RAG/memória em fases próprias, mas alguns mecanismos concretos são aproveitáveis como referência. |
| 18 | [getzep/graphiti](https://github.com/getzep/graphiti) | garimpar | Biblioteca Python de memória em grafo temporal robusta e madura, mas dependente de banco de grafo e de LLM para extração; o plano do zylos já cobre memória local com SQLite/RAG, então vale só garimpar mecanismos pontuais (estado de ingestão com lease, temporalidade valid_at/invalid_at, rerankers plugáveis). |
| 19 | [gibsonai/memori](https://github.com/gibsonai/memori) | garimpar | Núcleo Rust real e bem feito (busca híbrida densa+BM25, runtime de jobs em segundo plano, ponte de storage por callback) que complementa a F22 sem duplicar o plano, mas o produto é SDK Python/TS e não um agente Rust completo. |
| 20 | [gman1911/claude-cognitive](https://github.com/gman1911/claude-cognitive) | garimpar | Código Python real (hooks do Claude Code) com um mecanismo concreto de roteamento de contexto por decaimento de atenção (HOT/WARM/COLD) reaproveitável como ideia, mas acoplado a hooks do Claude Code e não ao Rust do zylos. |
| 21 | [green-dalii/obsidian-llm-wiki](https://github.com/green-dalii/obsidian-llm-wiki) | garimpar | Plugin Obsidian em TypeScript (não Rust) muito bem testado que constrói wiki/RAG local a partir de notas; mecanismos de recuperação e avaliação são ideias aproveitáveis, mas código é acoplado ao Obsidian |
| 22 | [hkuds/lightrag](https://github.com/hkuds/lightrag) | garimpar | Motor graph-RAG em Python maduro e genérico; o zylos é Rust e o F22 já cobre RAG híbrido local, então vale só garimpar mecanismos pontuais (registry de parsers/chunkers, formato sidecar, harness de avaliação de retrieval), não o código. |
| 23 | [iwe-org/iwe](https://github.com/iwe-org/iwe) | garimpar | Base de conhecimento em Markdown com grafo, busca BM25, servidor MCP (rmcp) e LSP é sólida, mas o mecanismo mais valioso é o pipeline de destilação de memória a partir de transcrições de sessão (stage/inbox/rejeições), que o plano cobre só como ideia. |
| 24 | [yonkoo11/hermes-dojo](https://github.com/yonkoo11/hermes-dojo) | garimpar | Código Python real e pequeno que classifica falhas de ferramentas de sessões (SQLite do Hermes) e gera patches/criação de skills; a ideia do laço de análise→correção de skills é reaproveitável, mas é código de outro agente, em Python e atado ao schema do state.db, então só vale como referência de design. |
| 25 | [yvgude/lean-ctx](https://github.com/yvgude/lean-ctx) | garimpar | Código Rust/TS real e denso de compressão de contexto de agentes, verificador offline de evidências e compactação de transcrição — mecanismo concreto que o plano do zylos só tangencia (35.1/35.8/14.10) sem motor equivalente. |
| 26 | [zzet/gortex](https://github.com/zzet/gortex) | garimpar | Código Go real e denso (grafo de código com shards, busca AST via tree-sitter, memória durável em camadas, daemon MCP com roteamento híbrido e federação read-only) com mecanismos reaproveitáveis como referência de projeto, embora o plano já cubra grande parte. |
| 27 | [akihikowatanabe/paper_notes](https://github.com/akihikowatanabe/paper_notes) | descartar | Site pessoal de notas de artigos (Jekyll) com dois scripts Python utilitários; nada de memória/RAG reutilizável em Rust, é conteúdo documental + automação de issues no GitHub. |
| 28 | [alibaba/zvec](https://github.com/alibaba/zvec) | descartar | Motor vetorial embutido em C++ real e maduro, mas empilhado sobre Arrow/Parquet e com bindings Python/C — incompatível com a pilha Rust/SQLite do zylos, e o plano já cobre busca híbrida e índice vetorial na F22. |
| 29 | [alirezajalilii/karpathy-wiki-protocol](https://github.com/alirezajalilii/karpathy-wiki-protocol) | descartar | Não há nenhum código real: 0 bytes de código em qualquer linguagem, só Markdown (protocolo em texto para wiki/Claude), nada executável para o zylos. |
| 30 | [beiyuii/personal-api-skill](https://github.com/beiyuii/personal-api-skill) | descartar | Não há código de sistema: é scaffolding em shell/Python que cria pastas de vault Obsidian e empacota um skill (docs, templates, YAML) — nada de memória/RAG implementado em Rust. |
| 31 | [bevibing/tutor-skills](https://github.com/bevibing/tutor-skills) | descartar | Sem código real: é só um par de scripts de instalação e documentos Markdown de skills de tutoria para Claude Code, nada de memória/RAG reaproveitável. |
| 32 | [bindila-bogdan/auto-qa-generation](https://github.com/bindila-bogdan/auto-qa-generation) | descartar | Projeto acadêmico em Python/notebooks para gerar QA de folhetos (um caso específico), com centenas de CSVs de dados; nada reaproveitável para o Rust do zylos. |
| 33 | [bradnovation/big-brains](https://github.com/bradnovation/big-brains) | descartar | Código real é só um bracket de checkpoint/rollback em bash (~6 KB) para fluxos markdown do Claude Code; sem licença, sem Rust, e o que ele faz já está coberto pelos itens 37.5/37.2 e pela memória do F22/34.20. |
| 34 | [deusdata/codebase-memory-mcp](https://github.com/deusdata/codebase-memory-mcp) | descartar | Bem escrito, mas é um daemon de índice de código em C com IPC/daemon/versionamento de build já cobertos pelas fases F20/F27 do zylos; nada mecânico novo e reaproveitável, e a base em C não se encaixa no stack Rust. |
| 35 | [elder-plinius/l1b3rt4s](https://github.com/elder-plinius/l1b3rt4s) | descartar | Repositório sem nenhum código executável: são só arquivos .mkd/.json de prompts e tokens de jailbreak, nada reaproveitável em Rust para o zylos. |
| 36 | [federicodecillia/ai-second-brain](https://github.com/federicodecillia/ai-second-brain) | descartar | Não é código de memória/RAG: é um vault Obsidian em Markdown (PARA) com dois scripts shell de setup/smoke-test; nenhum mecanismo de embeddings, índice ou busca vetorial existe no repositório. |
| 37 | [floucs/notebooklm-obsidian-pipeline](https://github.com/floucs/notebooklm-obsidian-pipeline) | descartar | Script Python pessoal e pontual (PDF de aula → NotebookLM CLI → nota Obsidian), sem biblioteca, sem mecanismo genérico e sem relação com Rust/agentes; nada reaproveitável ao zylos. |
| 38 | [getao/icae](https://github.com/getao/icae) | descartar | Código Python de pesquisa (autoencoder de contexto para comprimir texto em slots de memória via LoRA/transformers) que exige treinar modelos de 7B em GPU; nada reaproveitável em Rust para o zylos e o mecanismo já é coberto conceitualmente pelo F22 com embeddings ONNX locais. |
| 39 | [heyitsnoah/claudesidian](https://github.com/heyitsnoah/claudesidian) | descartar | Não há código de memória/RAG: é um vault Obsidian com skills em Markdown e scripts shell/Node de raspagem e manutenção de links; o antigo cherry-pick não se sustenta pelo código. |
| 40 | [jamesmcroft/obsidian-ai-second-brain](https://github.com/jamesmcroft/obsidian-ai-second-brain) | descartar | Não há código real: é apenas um cofre Obsidian em Markdown (pastas PARA, templates e arquivos .base), sem funções, scripts ou engine de memória/RAG |
| 41 | [jianshuo/cclight](https://github.com/jianshuo/cclight) | descartar | É um app macOS de status visual (notch/barra luminosa) para sessões do Claude Code, sem qualquer mecanismo de memória ou RAG; a categoria antiga não corresponde ao código. |
| 42 | [joshylchen/zettelkasten](https://github.com/joshylchen/zettelkasten) | descartar | CRUD de notas em Markdown com FTS5, LLM stub e servidor MCP de 7 ferramentas triviais; nada que o plano F22/F27A já não cubra com muito mais profundidade em Rust. |
| 43 | [jtmckay/existential](https://github.com/jtmckay/existential) | descartar | Não é biblioteca de memória/RAG: é um aglomerado de docker-compose e shell para homelab pessoal; o único código real relevante (gateway de modelos com lease de GPU) já é coberto pelo próprio gateway do zylos e a licença AGPL impede reaproveitamento direto. |
| 44 | [yzhao062/anywhere-agents](https://github.com/yzhao062/anywhere-agents) | descartar | É um instalador/bootstrap em Python/PowerShell que sincroniza skills e comandos Markdown para o Claude Code — nada de runtime de agentes, gateway ou mecanismo executável em Rust; o plano já cobre skills, governança e aprovação de forma mais completa. |
| 45 | [zanwei/design-dna](https://github.com/zanwei/design-dna) | descartar | Skill de design visual em JavaScript (medição determinística de cores de capturas de tela), sem relação com agentes de IA, gateway, sandbox ou orquestração do zylos. |
| 46 | [zen4-bit/proxima](https://github.com/zen4-bit/proxima) | descartar | Código real, mas em Python/JavaScript/Electron com licença pessoal (não open source), e os mecanismos que valem (MCP, roteador de provedores, subagentes, verificação) já são cobertos pelo plano em Rust; nada é portável legalmente ou tecnicamente. |
| 47 | [zhouhao1024/awesome-self-evolving-coding-agents](https://github.com/zhouhao1024/awesome-self-evolving-coding-agents) | descartar | Não há código algum: só um README e imagens/PDF de paisagem de pesquisa sobre agentes auto-evolutivos, sem licença nem implementação. |
| 48 | [zorazrw/agent-workflow-memory](https://github.com/zorazrw/agent-workflow-memory) | descartar | Benchmarks acadêmicos de navegação web (Mind2Web/WebArena) em Python com indução de 'workflows' por prompt; nada reaproveitável para o zylos em Rust. |
| 49 | [zydo/agent-readable](https://github.com/zydo/agent-readable) | descartar | Biblioteca Python pequena e bem feita para gerar documentação orientada a agente de código Python, mas é código Python introspectivo, sem relação com os crates Rust do zylos e sem mecanismo que o plano não cubra. |
| 50 | [flowelement-xinliuyuansu/m_flow](https://github.com/flowelement-xinliuyuansu/m_flow) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### agricidaniel/claude-obsidian — garimpar

- Código: 266 arquivos, 245 KB; linguagens: py 42 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O garimpo útil é metodológico: avaliação de qualidade de retrieval com conjunto de queries/fixtures (reforça 22.6), e o padrão 'aplicar só com hash do plano seco revisado' que ecoa F15/F35.1. O checkpoint Git por operação (F37.5) e a compaction sem perda de ledgers são referências de design, mas em Python e sem ligação direta com o stack Rust do zylos.
- Já no plano: 22.3, 22.6 (avaliação de RAG), 15.1/35.1 (hash de aprovação/recibo), 37.5 (checkpoints e voltar atrás)

✓ CLI principal com subcomandos de transação, lint, contracts e doctor, tudo sobre um vault Obsidian — `claude_obsidian/cli.py` · `command_transaction_apply`
✓ Aplicação de escrita exige hash do plano revisado comparado com hmac.compare_digest (dry-run aprovado antes de --apply) — `claude_obsidian/cli.py` · `_require_approved_plan`
✓ Fila de captura offline-first com escrita atômica via descritores O_NOFOLLOW e fsync, sem dependências de terceiros — `claude_obsidian/capture.py` · `_atomic_runtime_write`
✓ Checkpoint explícito em Git por transação concluída, com cwd ancorado em descritor e limpeza de variáveis GIT_* do ambiente — `claude_obsidian/checkpoint.py` · `checkpoint_operation`
✓ Motor de lint do vault (links mortos, frontmatter, índice obsoleto) usado como barreira do checkpoint — `claude_obsidian/checkpoint.py` · `BLOCKING_LINT_CATEGORIES`
✓ Capacidade dos ledgers JSON com compaction sem perda que remove só whitespace fora de strings e recusa truncar registros — `claude_obsidian/capacity.py` · `compaction_bundle`
✓ Validação determinística de artefatos (Canvas/Bases) com checagem de path relativo ao vault sem traversal e só HTTPS — `claude_obsidian/artifacts.py` · `validate_canvas_bytes`
✗ Pipeline de recuperação avaliável: índice BM25, rerank e suíte de qualidade de retrieval com fixtures e queries — `scripts/retrieve.py` · `run_quality`

### aiming-lab/simplemem — garimpar

- Código: 461 arquivos, 69 KB; linguagens: py 331 arq., sh 5 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões para o F22/34.20: injeção de contexto com orçamento de tokens no início de sessão a partir de memórias de sessões anteriores, registro de uso de ferramenta como evento de memória, e namespaces/tenant como barreira de isolamento de memória (35.6). O servidor MCP stdio com namespaces também dá referência para o 27A/37.16. Nada portável direto: é Python e depende de LanceDB/OpenRouter.
- Já no plano: F22 (22.1–22.8), 34.20, 34.7, 35.6, F27 (27A, 37.16)

✓ Pipeline de três estágios: compressão semântica estruturada dos diálogos para entradas de memória, seguida de Q&A com planejamento de recuperação e reflexão adicionais — `main.py` · `SimpleMemSystem`
✓ Recuperador híbrido configurável com planejamento multi-query, reflexão com teto de rodadas e paralelismo na recuperação — `main.py` · `HybridRetriever`
✓ Memória entre sessões: grava mensagens e usos de ferramenta por sessão, ao finaliza extrai observações e resumo, e no início da sessão monta um ContextBundle com teto de tokens injetado no prompt de sistema — `cross/orchestrator.py` · `CrossMemOrchestrator`
✓ Registro de uso de ferramenta com nome, entrada e saída serializados como evento de memória da sessão — `cross/orchestrator.py` · `record_tool_use`
✓ Isolamento por tenant e escopo de projeto na memória entre sessões, com SQLite para registros e LanceDB para busca vetorial — `cross/orchestrator.py` · `tenant_id`
✓ Servidor MCP stdio próprio (JSON-RPC delimitado por linha) com namespaces como clusters de memória isolados por agente e recursos omni://namespaces e omni://stats — `OmniSimpleMem/omni_mcp/server.py` · `OmniMCPServer`
✓ Roteador de backends de memória por registro (factory com checagem de dependências e modo auto que escolhe backend pelo primeiro método chamado) — `simplemem/router.py` · `create`
✓ Servidor MCP HTTP multi-tenant com registro de chave de API, token Bearer e web UI que gera a config do cliente MCP — `MCP/run.py` · `main`

### ar9av/obsidian-wiki — garimpar

- Código: 639 arquivos, 346 KB; linguagens: py 64 arq., sh 8 arq., js 4 arq., jsx 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões para a F22/22.5 (memória do agente): log append-only parseável + índice reconciliado + cache quente com teto e trava única de escrita atômica; contexto empacotado com orçamento de tokens; guarda de 'não sobrescrever o que foi curado à mão'; write hook fail-closed antes de gravar memória. Os snippets de conexão MCP com chave por env servem de referência para 27.2/37.16.
- Já no plano: F22 (22.1-22.5, 22.8) cobre embeddings/índice/híbrido/citações; o log parseável e a trava de memória não têm item explícito (aprox. 22.5 e 35.8)

✓ Superfície de memória com quatro artefatos (log.md append-only, index.md reconciliado com o disco, hot.md com teto de palavras, perfil/todos por escopo) serializados por uma única trava consultiva e gravação atômica para evitar escrita rasgada entre skills paralelas — `obsidian_wiki/memory.py` · `memory_lock`
✓ Log de memória com formato parseável '- [TS] VERBO chave=valor', com validação de verbo e campos, e parser que reconstrói entradas estruturadas — `obsidian_wiki/memory.py` · `format_log_line`
✓ Guarda de adoção: só regenera index.md/hot.md marcados como gerados, e recusa migrar cofre curado à mão sem backup — evita sobrescrever trabalho humano — `obsidian_wiki/memory.py` · `is_generated`
✓ Escopo de memória por pessoa/agente (profile.<escopo>.md) validado contra regex que vira nome de arquivo, pois em servidor o escopo chega como user_id de request — `obsidian_wiki/memory.py` · `check_scope`
✓ Servidor HTTP+MCP de memória com fronteira única de confiança de caminho (resolve_in_vault), chave de API mais chave opcional somente-leitura, e recusa de início sem nenhuma credencial — `obsidian_wiki/server.py` · `_resolve`
✓ Write hook do operador: comando externo recebe a página como JSON no stdin, pode reescrever o corpo (redação) e falha fechada em erro/timeout; saída só aceita {"content": str} — `obsidian_wiki/server.py` · `_write_hook`
✓ Context pack que monta pacote de contexto por tópico com orçamento de tokens (padrão 8000), flags de recentes/só-público/só-metadados, delegando busca ao graphrag sem trabalho de LLM no servidor — `obsidian_wiki/server.py` · `context_pack`
✓ Snippets prontos de conexão MCP (stdio e http com OAuth/bearer) para Claude Code, Codex, Cursor, Gemini, VS Code etc., com a chave sempre por env, nunca no argv — `ui/src/lib.js` · `connectSnippets`

### astrbotdevs/astrbot — garimpar

- Código: 2148 arquivos, 60 KB; linguagens: py 604 arq., vue 210 arq., ts 79 arq., js 14 arq., mjs 12 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Como referência apenas: os parsers e fatiamentos da base de conhecimento (arquivos em astrbot/core/knowledge_base/chunking/ e parsers/ confirmam epub/pdf/url/markdown) e o índice vetorial FAISS com storage SQLite (astrbot/core/db/vec_db/faiss_impl/) podem inspirar detalhes do F22; o process_sandbox (bubblewrap/seatbelt/windows na árvore) confirma abordagens do F17. Nada é copiável diretamente por ser Python + AGPL.
- Já no plano: F22 (22.1-22.8) cobre embeddings, índice vetorial e fatiamento; F17 (17.10-17.12) cobre sandboxes nativos; F27 cobre MCP client; F37.6 cobre compactação de contexto; F14.8/16.7 cobrem rate limit e quotas

✓ Dashboard tem rate limiting por IP com token bucket e expiração de entradas ociosas para endpoints de autenticação — `astrbot/dashboard/server.py` · `_AuthRateLimiter`
✓ Middleware de limite de tamanho de corpo por rota, com overrides por prefixo e rejeição 411/413 antes do parse multipart — `astrbot/dashboard/server.py` · `_check_body_limit`
✓ Logger do Hypercorn resolve o IP real do cliente a partir de x-forwarded-for/x-real-ip com validação de IP — `astrbot/dashboard/server.py` · `_ProxyAwareHypercornLogger`
✓ Núcleo do agente é uma dataclass mínima com nome, instruções, lista de ferramentas e hooks de execução — `astrbot/core/agent/agent.py` · `Agent`
✓ Inicialização resolve, baixa e repara os arquivos estáticos do dashboard, validando compatibilidade da versão antes de servir — `main.py` · `check_dashboard_files`
✓ CLI em Click com subcomandos init/run/plug/conf/password e verificação de versão — `astrbot/cli/__main__.py` · `cli`
✓ Persistência de histórico de mensagens de grupo com limite configurável de mensagens, ligada ao RAG de contexto de grupo (group_icl_enable) — `astrbot/builtin_stars/astrbot/main.py` · `persist_group_message`

### axoviq-ai/synthadoc — garimpar

- Código: 1272 arquivos, 361 KB; linguagens: py 228 arq., tsx 16 arq., ts 15 arq., js 2 arq., mjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0-or-later (copyleft forte: só reaproveitar como referência de design, não copiar código))
- Serve ao zylos: O que vale garimpar são ideias e design, não código (AGPL, Python): a metodologia de benchmark de recuperação com corpora fixados e baseline versionado pode moldar o item 22.6; a invalidação de cache por época monotônica serve ao 22.8 (reindexação incremental); e a citação com proveniência de arquivo+linha reforça o 22.7 (citações no chat).
- Já no plano: F22 (22.1–22.8) cobre o núcleo RAG; 22.6 cobre avaliação de 200 perguntas; 22.7/22.8 cobrem citações e reindexação

✓ Orquestrador real com fila de jobs SQLite, banco de auditoria, cache com época monotônica e busca híbrida (BM25 + fastembed com BAAI/bge-small-en-v1.5) — `synthadoc/core/orchestrator.py` · `Orchestrator`
✓ Invalidação de índice por época persistida (epoch salvo +1 a cada restart) para nunca servir cache de conteúdo antigo — `synthadoc/core/orchestrator.py` · `wiki_changed`
✓ Busca híbrida sobre storage de wiki com inicialização de vetores via fastembed e fallback para BM25 só — `synthadoc/core/orchestrator.py` · `HybridSearch`
✓ Suite de benchmark de recuperação executável por CLI, com corpora fixados (Wikipedia, HotpotQA, SciFact/NFCorpus/DuRetrieval), geração de perguntas por LLM, baselines e gráficos — `benchmarks/retrieval/__main__.py` · `cmd_evaluate`
✓ Plugin Obsidian que renderiza chips de citação clicáveis no formato ^[arquivo:L-L] com proveniência de página e intervalo de linhas — `obsidian-plugin/src/main.ts` · `_makeChip`
✓ Snapshot de edição com debounce de leitura (2 s) e captura única por sessão de edição via troca de foco ou timeout de ociosidade de 10 min, normalizando frontmatter — `obsidian-plugin/src/main.ts` · `stripFrontmatter`
✓ Guardas de segurança e custo concretos: SSRF com limite de tamanho, bloqueio de domínio e CostGuard com estimativa de custo — `synthadoc/core/orchestrator.py` · `CostGuard`
✓ CLI Typer real com subcomandos registrados (ingest, query, lint, serve, audit, lifecycle, workflow, auth) e correção específica de encoding/event loop no Windows — `synthadoc/cli/main.py` · `main`

### basicmachines-co/basic-memory — garimpar

- Código: 1939 arquivos, 51 KB; linguagens: py 685 arq., ts 32 arq., sh 7 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: Nada de código direto (Python, AGPL), mas o desenho vale como referência para o F22: memória como Markdown com grafo de relações, busca semântica com status/diagnóstico de embeddings, validação de URLs de memória e o pacote de benchmarks de memória (conjuntos locomo/longmemeval com métricas de recuperação) serve de modelo para o eval de 200 perguntas do item 22.6.
- Já no plano: F22 (22.1-22.8, especialmente 22.5 e 22.6) e 34.20 cobrem memória semântica, memória em camadas e avaliação de RAG

✓ Servidor MCP via FastMCP com lifespan que inicializa banco, coordena watcher de arquivos e drena filas de materialização no shutdown — `src/basic_memory/mcp/server.py` · `lifespan`
✓ Instruções do servidor descrevem ferramentas bm_write/bm_search/bm_read/bm_edit com checksum para guardar edições sobre memória em Markdown — `src/basic_memory/mcp/server.py` · `BASIC_MEMORY_INSTRUCTIONS`
✓ Status de embeddings semânticos checado na inicialização, contando entidades, chunks e rowids de embeddings — `src/basic_memory/mcp/server.py` · `_log_embedding_status`
✓ Cliente tipado de contexto de memória que percorre relações com profundidade, janela de tempo e paginação — `src/basic_memory/mcp/clients/memory.py` · `build_context`
✓ Esquema de contexto de grafo com resultados hierárquicos, observações e itens relacionados discriminados por tipo — `src/basic_memory/schemas/memory.py` · `GraphContext`
✓ Visualização do grafo de conhecimento com nós, arestas de relações e resposta de entidades órfãs — `src/basic_memory/schemas/v2/graph.py` · `OrphanEntitiesResponse`
✓ API FastAPI com middleware de contexto de workspace por cabeçalho e routers v2 por projeto — `src/basic_memory/api/app.py` · `workspace_permalink_context_middleware`
✗ Benchmark com provedores comparáveis (mem0, supermemory, zep, baseline grep/fullcontext) e métricas de recuperação/QA para memória de agentes — `benchmarks/src/basic_memory_benchmarks/providers/mem0_local.py` · `mem0_local`

### breferrari/obsidian-mind — garimpar

- Código: 327 arquivos, 34 KB; linguagens: ts 77 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de ciclo de vida de memória (index automático por frontmatter, supersede/substituição de memórias desatualizadas com testes de corrida, reinjeção pós-compactação e dedupe de dicas por sessão) podem inspirar o F22 e o item 32.6. O padrão de MCP thin server com handlers testáveis em processo e auditoria por chamador reforça o 27A. O código em si é TypeScript/Node acoplado a Obsidian e qmd, não reutilizável diretamente em Rust.
- Já no plano: F22 (22.1–22.8), 34.20, 32.6, 35.6 e 27A (27.1) cobrem a maior parte; só o mecanismo de supersede de memórias e a reinjeção pós-compactação não têm item explícito

✓ MCP server do vault com sessão JSON-RPC por stdio, cliente qmd preguiçoso com cooldown de respawn e auditoria de chamadas por projeto chamador — `.claude/scripts/om-mcp.ts` · `McpSession`
✓ Bootstrap idempotente do índice QMD: registra coleção por vault, sincroniza filtros de ignore do Obsidian, valida versão mínima e gera embeddings — `.scripts/qmd-bootstrap.ts` · `spawnQmd`
✓ Geração do índice de memória MEMORY.md a partir do frontmatter das notas de brain/ — `.claude/scripts/generate-memory-index.ts` · `collectBrainNotes`
✓ Hook de UserPromptSubmit que classifica mensagens por padrões de sinal e injeta dicas com deduplicação por sessão (arquivo de estado com teto de 7 dias/200 sessões) — `.claude/scripts/classify-message.ts` · `claimUnseen`
✓ Biblioteca de memória com descoberta, recall, similaridade, substituição (supersede) e escrita, cada uma com testes próprios inclusive de concorrência — `.claude/scripts/lib/memory-recall.ts` · `parseFrontmatter`
✓ Contagem de caracteres por seção de Markdown com códigos de saída que distinguem seção ausente de limite excedido — `.claude/scripts/charcount.ts` · `countSection`
✓ Geração de wrappers TOML para o Gemini CLI a partir dos comandos Markdown, com detecção de órfãos e teste que falha quando o wrapper está velho — `.scripts/gemini-commands.ts` · `commandDescription`

### caspianmoon/memoripy — garimpar

- Código: 86 arquivos, 176 KB; linguagens: py 34 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os padrões de admissão/quarentena de memória (barreira contra reingestão de memória recuperada, detectores de injeção e de eco de prompt, conflito por autoridade) e o audit de qualidade da memória são diretamente reaproveitáveis como design para F22 e 35.6/35.7. O modelo de trust/durability por camada (semântica/episódica/procedural) e a barreira de vazamento entre escopos também informam a memória em três camadas (34.20). O código em si não é portável (Python), só os mecanismos.
- Já no plano: Parcialmente: F22 (22.1-22.8), 34.20 (memória em três camadas), 35.6/35.7 (barreira de vazamento e filtro de dados sensíveis), 27A (MCP) — faltam a política de admissão com quarentena e o audit de poluição/confiança da memória

✓ Política de admissão que rejeita/coloca em quarentena dados sensíveis, injeção de instrução, eco de prompt de sistema e reingestão de memória recuperada, com conflito de autoridade por rank de confiança — `memoripy/admission.py` · `DefaultAdmissionPolicy`
✓ Auditoria do estado da memória que detecta memória sem evidência, laço de feedback de memória recuperada e memória semântica auto-autorada pelo assistente — `memoripy/audit.py` · `audit_state`
✓ Gateway HTTP multi-tenant autenticado com escopos read/write/admin, isolamento físico de stores por tenant e checagem de conflito de organization_id no payload — `memoripy/gateway.py` · `TenantMemoryGateway`
✓ Motor de memória com write tipado por kind/layer/durability/trust, busca com filtros de escopo (user/agent/run/project/organization), consulta temporal as_of e ContextPack com teto de tokens — `memoripy/engine.py` · `MemoryEngine`
✓ CLI completa com subcomandos audit, inspect, eval, recover, gateway, mcp, tune e compare entre adaptadores de memória (mem0, graphiti, langmem) — `memoripy/cli.py` · `build_parser`
✓ Extração assistida por modelo com exigência de evidence span verificado (offsets confirmados no texto de origem) e fallback determinístico — `memoripy/assisted.py` · `AssistedMemoryExtractor`
✓ Servidor MCP com transportes stdio/streamable-http/sse, modo read-only e token-file — `memoripy/cli.py` · `run_mcp_server`

### coleam00/claude-memory-compiler — garimpar

- Código: 15 arquivos, 44 KB; linguagens: py 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O desenho de três camadas (log bruto diário → destilação por LLM → wiki compilada com índice e lint) e os ganchos de captura antes da compactação/fim de sessão são referência direta para F22 e 34.20/32.6; os lints de wiki também informam a curadoria de skills. Mas é tudo Python preso ao Claude Code, então nada de código reaproveitável diretamente em Rust.
- Já no plano: 34.20 (memória em três camadas), 32.6 (curador de memória), F22 (22.4, 22.5, 22.8), 37.6 (compactação)

✓ Hook PreCompact extrai as últimas ~30 voltas do transcript JSONL antes da compactação e dispara flush.py em processo de fundo — `hooks/pre-compact.py` · `extract_conversation_context`
✓ Hook de fim de sessão grava contexto em arquivo .md e lança flush.py com CREATE_NO_WINDOW no Windows — `hooks/session-end.py` · `main`
✓ Hook de início de sessão injeta índice da base de conhecimento e log diário recente como additionalContext (teto de 20k chars) — `hooks/session-start.py` · `build_context`
✓ flush.py usa o Claude Agent SDK para decidir o que vale salvar e anexa ao log diário, com dedup de 60 s por sessão — `scripts/flush.py` · `run_flush`
✓ compile.py transforma logs diários em artigos de wiki (conceitos/conexões) via LLM, com controle de hash incremental e custo em USD — `scripts/compile.py` · `compile_daily_log`
✓ lint.py roda 7 verificações de saúde da wiki (links quebrados, órfãos, backlinks ausentes, artigos escassos, contradições via LLM) — `scripts/lint.py` · `check_broken_links`
✓ query.py faz recuperação guiada por índice (sem embeddings/RAG), com opção de arquivar a resposta como artigo Q&A — `scripts/query.py` · `run_query`

### ctxrs/ctx — garimpar

- Código: 4388 arquivos, 52 KB; linguagens: rs 2367 arq., sh 101 arq., py 89 arq., ts 56 arq., java 49 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de citações de evidência verificáveis (digest + faixa de bytes + geração imutável) e a linhagem tipada de sessões de agentes fortaleceriam os recibos de execução (35.1), o rastro (14.6) e os subagentes com memória (37.13). O registry de MCP multi-formato e o ciclo de skills instaláveis complementam 27A e 37.12. A atribuição/blame de qual agente alterou qual linha não existe no plano e seria diferencial para 34.3 e 37.1.
- Já no plano: 27.1/27A (MCP), 37.12 (skills), 35.1 (recibos — parcialmente, sem citação por digest), 22.2/34.20 (busca/memória — sem geração imutável); blame de código e linhagem de sessão: não

✓ Modelo canônico de citações de evidência com digest SHA-256, faixa de bytes e validação estrutural por evento de sessão — `crates/ctx-attribution-model/src/lib.rs` · `EvidenceCitation`
✓ Linhagem de sessão de agente tipada (root, delegado, fork, workflow_child, resumed_from) com marcação de primário — `crates/ctx-attribution-model/src/lib.rs` · `SessionRelationshipKind`
✓ Índice de atribuição derivado com gerações imutáveis, segmentos e commit de projeção — `crates/ctx-attribution-index/src/lib.rs` · `pinned_generation`
✓ Runtime de blame/attribution local que consulta grafo de segmentos sobre snapshot retido e detecta projeção obsoleta — `crates/ctx-attribution/src/runtime.rs` · `query_pinned`
✓ Instalação/remoção/seleção de skills e comandos de barra headless para agentes de código — `crates/ctx-agent-integrations/src/skill/install.rs` · `install`
✓ Configuração durável com escrita atômica, raízes de provedor e toggle de busca semântica — `crates/ctx-app-config/src/lib.rs` · `AppConfig`
✓ Orçamento de workers planejado para materialização em segundo plano com telemetria — `crates/ctx-attribution-derivation/src/worker_budget/planning.rs` · `worker_budget`
✗ Registro de configuração MCP em JSON/TOML/YAML com raízes de provedor validadas — `crates/ctx-agent-integrations/src/mcp_config/registry.rs` · `registry`

### davekilleen/dex — garimpar

- Código: 2328 arquivos, 205 KB; linguagens: py 411 arq., cjs 64 arq., sh 61 arq., js 11 arq., swift 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de transação (journal+snapshot+verify+rollback com injeção de falha) é um modelo para o estado durável do F18 e para checkpoints/rewind do 37.5; a projeção SQLite descartável com fingerprints e o padrão de recibos/ledger imutável aproximam o 35.1 e o 34.2. A estrutura de skills e hooks já é coberta pelo plano (37.12/37.3) e nada é Rust, então é referência de método, não código a portar diretamente.
- Já no plano: parcial: F18 (estado persistente/migrações), 34.2, 35.1, 37.3, 37.5, 37.12

✓ Motor de transação de arquivos com ciclo plano→autorizar→snapshot→aplicar→verificar→commit, journal antes de cada transição, rollback byte-idêntico e seams de teste que derrubam o processo em cada janela de crash — `core/transaction/engine.py` · `Transaction`
✓ Plano de mutação com content=None como deleção autorizada, guarda por expected_current_sha256 e expected_absent, e cálculo de digest sha256 por entrada — `core/transaction/engine.py` · `PlanEntry`
✓ Projeção SQLite descartável de páginas de pessoas/empresas em Markdown, com tabelas nodes/node_keys/edges/touches, WAL, quick_check e reconstrução a partir de fingerprints de arquivos-fonte — `core/entity_engine/index.py` · `database_path`
✓ Adapter CLI de lote JSON que valida o pedido inteiro antes de aplicar e devolve status+fingerprint por operação (create-if-absent e mutate otimista) — `core/entity_engine/cli.py` · `_validate_op`
✓ Recibos de adoção de release com arquivos gravados, transaction_id, refs de snapshot e detecção documentada de snapshot podado (falha segura no rewind) — `core/lifecycle/engine.py` · `AdoptionReceipt`
✓ CLI de ledger imutável de eventos de ciclo de vida com verify da cadeia, rebuild-state e reparo de quebras de line-ending do Windows (byte-mode com apply/rollback) — `core/lifecycle/cli.py` · `repair_state`
✓ Migração de customizações com token de confirmação que amarra o SHA-256 do preview exato antes de criar/ativar a cápsula, e rewind com acknowledgement token — `core/customization_migration/cli.py` · `create_confirmed_capsule`
✗ Laço de hooks do agente em .claude/hooks (adapters por serviço, captura de correções, guarda de segurança) mais ~100 skills em .agents/skills/*/SKILL.md com evals de gatilho em YAML — `.claude/hooks/adapters/run.cjs` · `correction-capture.py`

### dzmitrys-dev/supamem — garimpar

- Código: 311 arquivos, 173 KB; linguagens: py 96 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho para o F22: busca híbrida BM25+denso com RRF, reranker plugável, decaimento temporal por fonte e caps de resposta MCP; o daemon de modelo compartilhado (ADR-0005) também inspira 34.13/22.1. Como é Python, nada entra como código — só como ideias e decisões verificadas por testes.
- Já no plano: F22 (22.1-22.8) e parcialmente 34.20 (memória em três camadas); o daemon de modelos não tem item direto no índice

✓ CLI Typer com subcomandos index, mcp-server e hook, incluindo ingestão de transcrições de sessões JSONL com janela de recência --since — `src/supamem/cli.py` · `cmd_index`
✓ Daemon de modelos compartilhado via socket Unix com FileLock de pid, pool único de modelos, limite de espera MAX_WAITERS e saída por ociosidade — `src/supamem/daemon/server.py` · `DaemonState`
✓ Configuração por projeto com escada de precedência (env, TOML, pyproject, padrões) e rastreio da origem de cada campo — `src/supamem/config.py` · `ResolvedConfig`
✓ Primitivas de escrita atômica com backup .bak e blocos gerenciados com fences versionados e cura de duplicatas — `src/supamem/config_io.py` · `atomic_write_json`
✓ Pipeline de recuperação híbrida afinada com rerankers plugáveis (mxbai_v2 local e openrouter remoto) e cap de resposta MCP — `src/supamem/config.py` · `reranker_name`
✓ Módulos de recuperação separados (bm25, dense, filtered_dense, tuned_hybrid, HyDE) sobre Qdrant — `src/supamem/retrieval/tuned_hybrid.py` · `TunedHybridBackend`
✓ Suíte de avaliação extensa (CodeRAG, LongMemEval, baselines, gate de regressão, goldens) com mais de 100 arquivos de teste — `src/supamem/eval/coderag/runner.py` · `runner`
✗ Chunker com tree-sitter e classificador de caminhos de código em salas (tests, docs, backend) para filtragem de memória — `src/supamem/indexer/chunker_tree_sitter.py` · `chunker_tree_sitter`

### elara-labs/code-context-engine — garimpar

- Código: 316 arquivos, 219 KB; linguagens: py 62 arq., mjs 1 arq., ts 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Técnicas transferíveis para o F22: redação de segredos/PII antes de indexar ou gravar memória, gramática de compressa/expand para resumos de sessão, marginal_ratio de poda de recuperação (corte quando o score cai abaixo de 0,75 do topo, medido em benchmark A/B) e extração de decisões como tipo de chunk próprio. O grafo de chamadas/imports (graph_store) e o rastreio de economia de tokens também são referências úteis.
- Já no plano: F22 (22.1–22.8 embeddings locais, sqlite-vec, busca híbrida, memória do agente), 35.6 e 35.7 (barreira de vazamento e filtro de dados sensíveis) já cobrem a maior parte; o grafo de código e o marginal_ratio não aparecem explicitamente no índice

✓ Índice com chunking, embeddings (fastembed ONNX ou Ollama) e pipeline durável com watcher de arquivos — `src/context_engine/indexer/pipeline.py` · `run_indexing`
✓ Camadas de armazenamento separadas para FTS, vetor e grafo com backend local ou remoto — `src/context_engine/storage/vector_store.py` · `VectorStore`
✓ Recuperador com nível de confiança e parser de consulta dedicados, testados — `src/context_engine/retrieval/retriever.py` · `Retriever`
✓ Memória entre sessões em SQLite com resumo de sessão, extração de decisões e scrub de PII antes de gravar — `src/context_engine/memory/db.py` · `memory_db_path`
✓ Gramática de compressão que comprime o resumo na escrita e expande na leitura do painel — `src/context_engine/memory/grammar.py` · `expand`
✓ Redação de segredos no indexador (pula arquivos de credenciais e mascara padrões AWS/GitHub/JWT) ativada por padrão — `src/context_engine/indexer/secrets.py` · `secrets`
✓ Compressão de saída do contexto via Ollama local com níveis off/lite/standard/max e regras de saída configuráveis — `src/context_engine/compression/compressor.py` · `Compressor`
✗ Servidor MCP que expõe busca de contexto e memória a editores/agentes, com configuração automática para vários editores — `src/context_engine/integration/mcp_server.py` · `mcp_server`

### eugeniughelbur/obsidian-second-brain — garimpar

- Código: 416 arquivos, 59 KB; linguagens: py 81 arq., sh 25 arq., ts 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias reaproveitáveis em Rust: (1) ferramentas MCP de memória estilo obsidian_search/update/validate/backlinks como modelo para as ferramentas de memória do F22; (2) o padrão do hook de contexto com orçamento e fallback honesto de 'não carregado' (relacionado a 37.6/35.8); (3) o harness de avaliação de recuperação com casos em JSONL como base para o conjunto de 200 perguntas do item 22.6. A implementação em si (bash/Python/Obsidian) não entra no zylos.
- Já no plano: F22 (22.5, 22.6, 22.7), 37.6 e 35.8 já cobrem as partes aproveitáveis; não

✓ Servidor MCP que expõe um vault de notas como ferramentas (busca, leitura paginada, gravação com sumário 'para o agente futuro'), compatível com mcp v1 (FastMCP) e v2 (MCPServer) — `integrations/obsidian-mcp-server/server.py` · `obsidian_search`
✓ Edição guardada de nota existente: só append/set_fields, nunca cria nota, recusa caminhos fora do vault, e substituição atômica de texto que recusa âncoras ambíguas e escapes de caminho — `integrations/obsidian-mcp-server/server.py` · `obsidian_update_note`
✓ Saúde e integridade do vault via MCP: wikilinks órfãos, backlinks e validação de conformidade do esquema de nota (frontmatter, preâmbulo, links quebrados) — `integrations/obsidian-mcp-server/server.py` · `obsidian_vault_health`
✓ Skills expostas como ferramentas MCP: lista de playbooks e busca do passo a passo por nome para o agente executar com as outras ferramentas — `integrations/obsidian-mcp-server/server.py` · `obsidian_get_skill`
✓ Hook SessionStart que injeta contexto com orçamento de 10.000 caracteres: se o manual não cabe, injeta um bloco que diz explicitamente que NÃO foi carregado em vez de um fragmento truncado que fingiria estar completo — `hooks/load_vault_context.py` · `pointer_block`
✓ Build que porta comandos para várias plataformas (Claude Code, Codex, Gemini etc.): neutraliza nomes de ferramentas por regex e emite tabelas de roteamento e frases-gatilho por idioma a partir do frontmatter — `adapters/lib.sh` · `rewrite_tool_neutral`
✓ Plugin de lint do vault que roda dentro do Obsidian: varredura de todas as notas com cache de leitura, regras puras isoladas em lint.ts e relatório truncado que declara o que foi cortado — `integrations/obsidian-plugin/src/main.ts` · `lintVault`
✓ Instalador multiplataforma que descobre um interpretador Python executável de verdade (contorna o alias falso do python3 da Microsoft Store no Windows executando candidatos, não só checando existência) — `install.sh` · `osb_python`

### evermind-ai/everos — garimpar

- Código: 1377 arquivos, 307 KB; linguagens: py 475 arq., js 17 arq., ts 17 arq., tsx 9 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias para a curadoria de memória (32.6/34.20): consolidação de episódios fragmentados em fatos com deprecação dos originais, e o padrão de recuperação de execuções órfãs após crash, útil ao daemon (F20) e à durabilidade de tarefas. O código em si é Python, então nada vira dependência direta — apenas referência de desenho.
- Já no plano: F22 (motor de memória/RAG local), 22.5, 32.6, 34.20 cobrem a maior parte; consolidação/reflexão episódica não tem item dedicado

✓ Framework de memória md-first com API FastAPI que monta rotas /api/v1 e /api/v2 (memorize, search, get, delete, purge, ome, knowledge) sobre um serviço Application com lifespan — `src/everos/entrypoints/api/app.py` · `create_app`
✓ Pipeline de índice derivado: watcher + scanner + worker projetam arquivos markdown em LanceDB/SQLite com ledger de mudanças, reconciliação versionada e saúde operacional — `src/everos/infra/cascade/orchestrator.py` · `CascadeOrchestrator`
✓ Consolidação de memória: seleciona clusters de episódios, funde membros em um episódio de qualidade via refletor LLM, extrai fatos atômicos e deprecia os originais em duas etapas — `src/everos/memory/reflection/orchestrator.py` · `ReflectionOrchestrator`
✓ Motor offline de estratégias com APScheduler: trava de arquivo por jobstore, recuperação de execuções RUNNING órfãs após crash (marcar CRASHED e reenfileirar com o mesmo payload) — `src/everos/infra/ome/engine.py` · `OfflineEngine`
✓ Componentes plugáveis de embedding, rerank, tokenizer e LLM com protocol/factory (openai, vllm, dashscope, jieba/nltk) — `src/everos/component/embedding/factory.py` · `EmbeddingProvider`
✓ CLI Typer que roda comandos in-process sobre a mesma camada de serviço que a API HTTP — `src/everos/entrypoints/cli/main.py` · `app`
✓ Runner de benchmark LoCoMo completo com pool de clientes LLM round-robin com failover em 429 e pinagem de provedor no OpenRouter — `benchmarks/run.py` · `LLMClientPool`

### garrytan/gbrain — garimpar

- Código: 18680 arquivos, 456 KB; linguagens: ts 4836 arq., rs 622 arq., sh 130 arq., swift 29 arq., mjs 29 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os conceitos de memória core com orçamento de contexto, trust tier por linha com marcação de 'contested' e sugestão de páginas por links de entrada podem enriquecer o F22 e os itens 34.20/35.8 do plano; o padrão de boot adiado do servidor MCP também serve como referência para o 27.1. O código em si é TypeScript, então servem mais os desenhos do que uma assimilação direta.
- Já no plano: 22.1-22.8 (F22), 34.20, 35.6, 35.8, 27.1

✓ CLI de memória 'core' que monta um bloco de memória sempre carregada com orçamento de caracteres, prioridade por página, aviso de estouro e pages 'withheld' por conteúdo sensível — `src/commands/core.ts` · `loadCoreBlock`
✓ Motor de brain com camada de confiança por página e por linha (facts/takes/timeline): trust_tier, write_origin, flagged e marcação de linha 'contested' por proposta de substituição pendente — `src/core/engine.ts` · `RowTrustRow`
✓ Servidor MCP próprio sobre o SDK oficial com boot adiado (initialize/tools/list não esperam o grafo de módulos do dispatch), superfície de tools dimensionável e gate de escopo por fonte antes de cada chamada — `src/mcp/server.ts` · `deferredBoot`
✓ Runtime de subagentes durável com fila de jobs, fan-out de N subagentes com agregador, timeout por job e rejeição de modelos sem tool calling estável — `src/commands/agent.ts` · `MinionQueue`
✓ Sugestão zero-LLM de páginas para virar memória core, rankeando por padrões de título/perfil e contagem de links de entrada, respeitando orçamento restante — `src/commands/core.ts` · `suggestCandidates`
✓ Entrada CLI com fast path que responde help/version e a lane de hooks de skill-resolver sem carregar o grafo de importação do dispatcher — `src/cli.ts` · `cliFastPath`
✓ Primitivas de lote do motor com retry decorrelacionado, AbortSignal que cancela transação e auditoria JSONL por site, com guard de CI contra retry duplo — `src/core/engine.ts` · `BatchOpts`

### gentleman-programming/engram — garimpar

- Código: 1205 arquivos, 415 KB; linguagens: go 270 arq., mjs 29 arq., sh 19 arq., ps1 8 arq., ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência para o protocolo de escrita de memória com deduplicação por topic_key e histórico de fatos superados (complementa F22 e 34.20), para a varredura semântica de conflitos de memória e para detalhes de daemon (handshake de readiness com token, apagamento seguro de pidfile) que reforçam F20. É Go, então nada entra como dependência — só como desenho.
- Já no plano: F22, 34.20, 35.6, 35.8, 32.6 (memória/RAG); F20 (daemon)

✓ Servidor HTTP de memória com busca, observações, sessões e timeline, com auth opcional por Bearer em comparação de tempo constante — `internal/server/server.go` · `requireAuth`
✓ Servidor MCP próprio sobre mcp-go com transporte stdio e desligamento por EOF do stdin — `cmd/engram/main.go` · `listenMCPStdio`
✓ CLI de memória que resolve projeto por detecção com histórico, escopo projeto/pessoal/global e opções de busca — `cmd/engram/main.go` · `resolveCLIProjectScope`
✓ Daemon destacável com pidfile, token de start, sonda /health e apagamento de registro obsoleto antes de sinalizar — `cmd/engram/run.go` · `assertDaemonStartable`
✓ Protocolo de memória tópico: buscar antes de gravar, atualizar por ID mantendo topic_key e registrar fatos superados como histórico em vez de duplicar — `plugin/pi/index.ts` · `MEMORY_INSTRUCTIONS`
✓ Contrato de agente gerado e verificado em CI, com esquemas JSON dos tools mem_* conferidos contra captura real do host — `tools/agent-contract/main.go` · `VerifyPiInputSchemas`
✓ Varredura semântica de conflitos de memória via runner LLM injetado (SemanticRunner) na API — `internal/server/server.go` · `SemanticRunnerFactory`
✓ Validação estrita de URL de servidor de nuvem (só http/https, sem query nem fragment) — `internal/cloudconfig/server.go` · `ValidateServerURL`

### getzep/graphiti — garimpar

- Código: 462 arquivos, 73 KB; linguagens: py 212 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência conceitual para o F22 e o item 34.20: o esquema de temporalidade dos fatos (valid_at/invalid_at/expired_at), o store de estado de ingestão com lease e fencing (útil para reindexação incremental do 22.8) e a biblioteca de prompts com esquema de resposta fixo. O código em si é Python e exige banco de grafo, então não é assimilável diretamente.
- Já no plano: F22 (22.1-22.8), 34.20, 22.8, 35.8

✓ Store de estado de ingestão em SQLite com unidades, lease e erros de unidade expirada/em-progresso/commit-obsoleto (fencing) — `graphiti_core/errors.py` · `UnitInProgressError`
✓ Arestas de entidade carregam temporalidade explícita: valid_at (quando o fato virou verdade), invalid_at (quando deixou de ser) e expired_at (transação) — `graphiti_core/edges.py` · `EntityEdge`
✓ Cliente de rerankers plugáveis (OpenAI, Gemini, BGE) para reordenar resultados de busca — `graphiti_core/errors.py` · `SearchRerankerError`
✓ Biblioteca de prompts versionada com registro fixo de prompt_name -> response_model e proibição de sobrescrever esquemas — `graphiti_core/prompts/lib.py` · `PromptSpec`
✓ Deduplicação de nós e arestas guiada por LLM como fase do pipeline de ingestão — `graphiti_core/prompts/lib.py` · `DedupeNodesPrompts`
✓ Suporte multi-driver (Neo4j, FalkorDB, Neptune, Relate) com geração de índices fulltext e vetoriais por provedor — `graphiti_core/graph_queries.py` · `get_fulltext_indices`
✓ Decorator que roda a operação por group_id em grafos clonados em paralelo e funde os resultados (isolamento por partição) — `graphiti_core/decorators.py` · `handle_multiple_group_ids`
✗ Camada de busca com configurações e receitas pré-definidas de busca híbrida (fulltext + semântica) sobre o grafo — `graphiti_core/search/search_config_recipes.py` · `SearchResults`

### gibsonai/memori — garimpar

- Código: 673 arquivos, 44 KB; linguagens: py 142 arq., ts 55 arq., rs 48 arq., js 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor Rust de busca híbrida (denso + BM25) e o WorkerRuntime de fila limitada podem ser garimpados como referência para a F22 (memória semântica local) e o item 34.20 (memória em três camadas), sem introduzir dependência de Python/Node. A trait StorageBridge e os drivers SQL com migrações versionadas servem de comparação para o padrão de migracoes/user_version do item 18.3.
- Já no plano: F22 (22.1-22.8), 34.20, 18.3

✓ Pipeline de recuperação em Rust que embute a consulta e roda busca híbrida (cosseno denso + re-rank BM25 lexical) sobre uma ponte de storage fornecida pelo host, retornando fatos ranqueados — `core/src/lib.rs` · `EngineOrchestrator`
✓ Módulo de busca de dois estágios explícito: recuperação por cosseno denso seguida de re-ranqueamento léxico BM25, com funções de similaridade expostas — `core/src/search/mod.rs` · `search_facts`
✓ Runtime de jobs em segundo plano dentro do processo: fila limitada com backpressure, concorrência limitada, flush e shutdown idempotente documentados contra deadlock — `core/src/runtime/mod.rs` · `WorkerRuntime`
✓ Trait de abstração de storage que desacopla o motor do banco (SQLite/PostgreSQL/MySQL via drivers próprios), implementada por callbacks Python e Node com timeout — `core/bindings/python/src/lib.rs` · `StorageBridge`
✓ Embeddings locais síncronos via fastembed (ONNX) com utilitários de fatiamento (chunking) e serialização de embeddings para o banco — `core/src/embeddings/mod.rs` · `SentenceTransformersEmbedder`
✓ Pipeline de enriquecimento de memória que roda em worker em segundo plano, grava lote no storage e reanexa embeddings de fatos de entidade em caso de pânico da task — `core/src/lib.rs` · `run_advanced_augmentation`
✓ Drivers SQL nativos em Rust com migrações versionadas e dialetos para SQLite, PostgreSQL e MySQL — `core/src/storage/mod.rs` · `RustStorageManager`
✗ Contratos de teste em Rust cobrindo orquestrador, recuperação, runtime de worker e integração real de SQLite — `core/tests/storage_sqlite_integration.rs` · `orchestrator_contract`

### gman1911/claude-cognitive — garimpar

- Código: 70 arquivos, 90 KB; linguagens: py 11 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de decaimento de atenção com faixas HOT/WARM/COLD, coativação e estado persistente pode inspirar o item 35.8 (contexto em 3 camadas) e a memória do F22/F34.20 como política de seleção de contexto por arquivo. O pool de coordenação entre instâncias com relevância por domínio dialoga com 34.3 (coordenação no mesmo repositório). Não há código Rust portável; o valor é o desenho do algoritmo.
- Já no plano: parcial: 35.8, 34.20, 34.3, 37.6

✓ Roteador de contexto classifica arquivos em faixas HOT (>0.8, injeção integral), WARM (0.25-0.8, só cabeçalho) e COLD (evictado), com taxas de decaimento por categoria e teto de 25000 caracteres — `scripts/context-router-v2.py` · `DECAY_RATES`
✓ Estado de atenção persiste entre turnos em arquivo JSON e histórico em JSONL com retenção de 30 dias — `scripts/context-router-v2.py` · `PROJECT_STATE`
✓ Boost por coativação de arquivos relacionados (0.35) e arquivos fixados (pinned) que nunca caem abaixo de WARM — `scripts/context-router-v2.py` · `load_keyword_config`
✓ Visualizador de histórico filtra por tempo, instância, padrão de arquivo e transições de faixa, com estatísticas agregadas — `scripts/history.py` · `load_history`
✓ Pool de coordenação entre instâncias: extração de blocos ```pool de respostas do assistente e escrita em instance_state.jsonl com TTL de 3600 s e hash SHA-256 — `scripts/pool-extractor.py` · `extract_pool_block`
✓ Detecção heurística implícita de sinais de coordenação (completed/blocked/signaling) por regex sobre a última resposta do assistente, com cooldown de 300 s — `scripts/pool-auto-update.py` · `detect_implicit_signals`
✓ Carregador de sessão injeta entradas do pool filtradas por idade, relevância por domínio (score por palavras-chave) e bloqueios — `scripts/pool-loader.py` · `load_recent_pool`
✓ Instalador de hook Stop que grava uso em usage_history.jsonl editando settings.json do Claude Code — `scripts/add-usage-tracking-hook.py` · `usage_hook`

### green-dalii/obsidian-llm-wiki — garimpar

- Código: 944 arquivos, 86 KB; linguagens: ts 337 arq., mjs 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias para o F22 e o item 34.20: busca híbrida lexical (BM25F com pesos, aliases de título), expansão de consulta com cache, orçamento de contexto/teto de saída por provedor, proveniência de parágrafo com citações, e principalmente o harness de avaliação de recall com ground truth (contraparte do evals/rag do 22.6). O código em si é TypeScript/Obsidian e não pode ser importado, só servir de referência.
- Já no plano: F22 (22.3 busca híbrida, 22.6 avaliação, 22.7 citações), 34.20 (memória em camadas) e parcialmente 35.8 (contexto em camadas); a parte de teto de saída por provedor toca o 28.6

✓ Motor de wiki extrai entidades/conceitos de fontes via LLM e cria/atualiza páginas em pastas entities/concepts/sources, com triagem de merge e conflito — `src/wiki/page-factory/index.ts` · `PageFactory`
✓ Contexto de engine injetado em submódulos com gate de escrita, callbacks de contradição e movimentação de página — `src/types/engine.ts` · `EngineContext`
✓ Pipeline de query com expansão de consulta, cache e busca por índice lexical (BM25F) com testes dedicados — `src/__tests__/core/query-expansion.test.ts` · `query-expansion`
✓ Orçamento de contexto e teto de saída dinâmico por chamada, com sonda e cache do teto do provedor — `src/__tests__/core/output-ceiling-probe.test.ts` · `output-ceiling-probe`
✓ Recuperação avaliada com harness de recall, fixtures de ground truth (wiki de 50 páginas) e baseline golden de query/ingest — `src/__tests__/golden/query.test.ts` · `query`
✓ Rastreabilidade de citação: proveniência de parágrafo, marcador de proveniência e formato de citação testados — `src/__tests__/core/paragraph-provenance.test.ts` · `paragraph-provenance`
✓ Plano de fundo automático: watcher de arquivos e lint periódico via AutoMaintainManager no plugin — `src/main.ts` · `AutoMaintainManager`
✗ Ranking com BM25F ponderado, casamento léxico por título/alias e determinismo de ranking verificado por testes — `src/__tests__/core/lex-match-bm25f.test.ts` · `lex-match-bm25f`

### hkuds/lightrag — garimpar

- Código: 1644 arquivos, 50 KB; linguagens: py 208 arq., tsx 86 arq., ts 74 arq., sh 23 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias, não código: o padrão de registry com entry-points para parsers/chunkers de terceiros, o formato sidecar de documento parseado (blocos com heading, tabelas, equações) para o F22.4 e o harness de avaliação de retrieval com dataset/oracle como inspiração para o evals/rag do 22.6. O grafo de conhecimento em si está fora do escopo do plano.
- Já no plano: F22 (22.1-22.4, 22.6, 22.8) cobre embeddings locais, índice vetorial, busca híbrida, fatiamento e avaliação; 34.7 cobre RAG multimodal. Registry de parsers/chunkers e formato sidecar não estão cobertos (candidato a item F39).

✓ CLI de debug de parsers faz dispatch por registro: qualquer engine de terceiro registrado via register_parser é válida como --engine sem mudar o CLI, e escreve sidecars (tabelas, desenhos, equações) num layout plano ao lado do arquivo de origem — `lightrag/parser/cli.py` · `get_parser`
✓ O CLI constrói um RAG de depuração e despacha o arquivo para o parser com um contexto de parse, com cache de bundle externo (mineru/docling) e --force-reparse — `lightrag/parser/cli.py` · `build_debug_rag`
✓ A webui mantém um grafo cru com mapas de id por índice (nó/aresta/aresta dinâmica) com protótipo nulo para lookups seguros, sobre NetworkX ou Neo4j — `lightrag_webui/src/stores/graph.ts` · `RawGraph`
✓ Supervisor de layout de grafo com dono único: registrar um novo layout mata o anterior, evitando dois layouts mutando coordenadas dos nós em concorrência — `lightrag_webui/src/stores/graph.ts` · `releaseLayoutSupervisor`
✓ A App faz health check periódico do backend (desligável) e usa um 'epoch' de identidade que remonta a visão de retrieval quando a identidade muda (troca de token/guest) — `lightrag_webui/src/App.tsx` · `useBackendState`
✗ A árvore mostra registro de chunkers (registry.py, token_size.py, paragraph_semantic.py, semantic_vector.py) e ~20 backends de storage plugáveis em lightrag/kg/ (postgres, neo4j, qdrant, milvus, nano_vector_db etc.), além de módulo de avaliação offline com dataset e oracle de retrieval — `lightrag/chunker/registry.py` · `registry`

### iwe-org/iwe — garimpar

- Código: 492 arquivos, 287 KB; linguagens: rs 154 arq., js 6 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 (LICENSE-APACHE na raiz e nos crates; sem arquivo LICENSE tradicional))
- Serve ao zylos: O pipeline de memória curada a partir de sessões (digest em janelas com orçamento de caracteres, candidatos com evidência e classificação, caixa de entrada, registro de rejeições) é um mecanismo concreto para os itens 32.6 e 34.20 do plano. O padrão de teto de tokens e nota de truncamento nas respostas de ferramentas serve ao 35.8. O servidor MCP de conhecimento (iwec) é referência para o 27.1/27.5, mas o zylos já terá MCP próprio.
- Já no plano: Parcialmente: 32.6 (curador de memória e skills), 34.20 (memória em três camadas) e F22 cobrem a ideia; o mecanismo de destilação com candidatas/rejeições não está detalhado no plano

✓ Servidor MCP completo sobre rmcp com ferramentas de busca (fuzzy, BM25 lexical, refs_to/refs_from), projeção de campos e teto de tokens por resultado — `crates/iwec/src/lib.rs` · `FindParams`
✓ Nota de truncamento estruturada quando a saída excede o orçamento de tokens (emitted/matched/clipped/hint) — `crates/iwec/src/lib.rs` · `TruncationNote`
✓ Índice de busca lexical BM25 construído sobre o corpus de documentos — `crates/iwec/src/lib.rs` · `Bm25Index`
✓ Subcomandos internos de integração com Claude Code: digest de transcrição, habilitar memória, hooks, sessões e política — `crates/iwe/src/main.rs` · `digest_claude_transcript`
✓ Pipeline de destilação de sessão com candidatos em estágio, caixa de entrada e registro de propostas rejeitadas pelo usuário como sinal de feedback — `crates/iwe/src/main.rs` · `session_stage`
✓ Validação do documento de política MEMORY.md contra as seções e knobs que o binário lê, com códigos de saída 0/1 — `crates/iwe/src/main.rs` · `policy_report`
✓ Grafo de documentos com arestas de inclusão e referência, resolução de wiki-links e índice de referências reconstruído incrementalmente — `crates/liwe/src/graph.rs` · `DocumentReference`
✓ Servidor LSP com watcher de filesystem e reconstrução adiada do índice de busca quando ocioso — `crates/iwes/src/router.rs` · `refresh_search_index`

### yonkoo11/hermes-dojo — garimpar

- Código: 15 arquivos, 86 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência para o 34.18 (laço de melhoria do próprio harness) e o 32.6 (curador de skills em segundo plano): o desenho de classificar causa raiz de erros de ferramenta, distinguir falha corrigível por skill de falha de infra/auth, e detectar lacunas/correções do usuário em mensagens. Os templates de skill também exemplificam o padrão do 37.12.
- Já no plano: 34.18, 32.6, 37.12, 34.20 (parcialmente cobertos em espírito; a análise dirigida por falha de sessão não está detalhada)

✓ Lê o banco SQLite do Hermes (sessions e messages) e classifica resultados de ferramentas como erro por regex, computando taxa de sucesso por ferramenta — `scripts/monitor.py` · `analyze_sessions`
✓ Detecta lacunas de skill por padrões regex em mensagens do usuário (ex.: parse CSV, deploy, docker) contadas com Counter — `scripts/monitor.py` · `REQUEST_PATTERNS`
✓ Detecta loops de retry: mesma ferramenta chamada em sequência rápida dentro da mesma sessão — `scripts/monitor.py` · `detect_retry_patterns`
✓ Gera recomendações priorizadas (patch/create/evolve/investigate), classificando causa raiz de erro e decidindo se é corrigível por skill (infra/auth/rate limit não são) — `scripts/analyzer.py` · `generate_recommendations`
✓ Mapeia ferramenta falha para skill existente por nome e por sobreposição de palavras-chave na descrição do SKILL.md, evitando criar skill duplicada — `scripts/analyzer.py` · `search_skills_for_capability`
✓ Gera patches de skill a partir de estratégias fixas por tipo de erro (path_not_found, timeout, permission_denied etc.) e instruções para a ferramenta skill_manage do agente aplicar — `scripts/fixer.py` · `generate_skill_patch`
✓ Contém templates de skill com conteúdo concreto (pré-checagens de caminho/branch, backoff, tabela de erros e recuperação) usados ao criar novas skills — `scripts/fixer.py` · `SKILL_TEMPLATES`
✓ Grava snapshots de métricas e mostra curva de aprendizado ao longo dos dias, comparando taxa de sucesso com execução anterior — `scripts/tracker.py` · `save_snapshot`

### yvgude/lean-ctx — garimpar

- Código: 5652 arquivos, 87 KB; linguagens: rs 2931 arq., py 77 arq., ts 30 arq., sh 21 arq., tsx 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de compressão/compactação de contexto determinístico e prompt-cache-friendly (modos de leitura, ctx_transcript_compact) reforça os itens 35.8 e 25.2 de eficiência de tokens com uma implementação concreta. O verificador offline independente de evidências (leanctx-verify) e o envelope OCLA com verificação de admissibilidade dão um modelo melhor para o 35.1 (recibos HMAC) e o 14.10 (verificador independente). O cliente Rust e os schemas wire são diretamente aproveitáveis como referência de contrato.
- Já no plano: parcial: 35.1 (recibos), 35.8 (contexto em camadas), 14.10 (verificador independente), 25.2 (eficiência de tokens) cobrem o espaço, mas nenhum item especifica motor de compressão de contexto; o ganho entra como implementação de referência

✓ Verificador offline independente de pacotes de evidência (evidence-bundle v1/v2) com chave Ed25519, trust store e limite de bytes, sem depender do engine — `packages/leanctx-verify/src/main.rs` · `verify_bundle`
✓ Servidor gRPC loopback-only do verificador OCLA v1 com semáforo global de concorrência, limites de mensagem e rejeição de endereço não-loopback — `packages/ocla-grpc/src/lib.rs` · `OclaVerifierService`
✓ Compaction determinística de janela de mensagens via daemon (ctx_transcript_compact) com fallback local, invariantes de pareamento tool_call/tool_result e offload de turnos para recuperação — `integrations/hermes-lean-ctx/engine.py` · `_compress_via_daemon`
✓ Extensão de agente com modos de leitura (full/map/signatures/diff/anchored) que reduz tokens de leitura de código escolhendo modo por extensão e tamanho do arquivo — `packages/pi-lean-ctx/extensions/index.ts` · `chooseReadMode`
✓ Bridge HTTP local do editor com token por header (timingSafeEqual), limite de corpo e porta efêmera em 127.0.0.1 — `packages/vscode-lean-ctx/src/bridge/server.ts` · `startBridge`
✓ Engine Rust único com pilares Engine/Cloud/Compartilhado: daemon, MCP tools, hooks de agente, LSP, shell hooks e proxy — `rust/src/lib.rs` · `daemon_client`
✗ Cliente Rust do protocolo OCLA com schemas wire (ocla-wire-v1, agent-envelope) e testes de conformidade e fronteira de dependência — `clients/rust/lean-ctx-client/src/client.rs` · `verify_agent_gateway_admissibility`

### zzet/gortex — garimpar

- Código: 8448 arquivos, 253 KB; linguagens: go 2995 arq., py 21 arq., sh 10 arq., js 3 arq., ts 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de projeto para três pontos do plano: o grafo de código shardado com enriquecedores (churn/co-change) alimenta a paridade de inteligência de código do item 37.18; o par memória de sessão + memória durável com surface_memories e --supersedes informa o desenho das três camadas do item 34.20 e o F22; e o roteador local/remoto com portão de efeito e federação read-only é um modelo para o cliente/servidor MCP do F27A e o modo multi-réplica do 26.5. É Go, então serve como design a portar, não como dependência.
- Já no plano: Parcial: F22 (22.1-22.8) cobre memória/RAG local; F27A (27.1-27.6) cobre servidor MCP; 34.20 cobre memória em três camadas; 37.18 cobre inteligência de código via LSP — mas o grafo de símbolos com enriquecedores de churn/co-change e o portão de efeito na federação não têm item equivalente

✓ Motor de busca estrutural sobre arquivos indexados com queries tree-sitter (S-expressions ou detectores nomeados), enriquecimento com símbolo do grafo, cache de query compilada por (padrão, língua) e pool de concorrência — `internal/astquery/engine.go` · `Run`
✓ Memória em camadas exposta como CLI: notas por sessão, destilação de sessão e memória durável entre sessões com importância, confiança, escopo e substituição por --supersedes — `cmd/gortex/memory.go` · `memorySurfaceCmd`
✓ Roteador híbrido de chamadas de ferramenta que decide local vs. proxy remoto com portão de habilitação por slug, portão de efeito (só leituras vão ao remoto) e recusas estruturadas fail-closed — `internal/daemon/router.go` · `RouteToolCall`
✓ Daemon de longa vida com socket Unix + transporte MCP Streamable HTTP, detecção de drift do binário (size+mtime) e hooks de início/fim de sessão para notificações server-initiated — `internal/daemon/server.go` · `Server`
✓ Grafo de código com escrita shardada por FNV (contagem de shards ajustável por CPU), dedup de arestas por hash de 128 bits e contadores de memória por repositório — `internal/graph/graph.go` · `hashEdgeKey`
✓ Enriquecedores de grafo expostos na superfície de controle: churn por símbolo/arquivo, releases, blame, cobertura e mineração de arestas de co-change, sem tomar o lock de escrita da store — `internal/daemon/server.go` · `EnrichCochange`
✓ Benchmarks de portão de orçamento com laço de edição medido (ack, coalescing, portão de leitura com freshness retry) e fixtures multi-língua para validação — `bench/check-budgets/edit_loop.go` · `editLoop`
✓ Ranking de memórias proativas por sobreposição de símbolos/arquivos, palavras-chave, importância, pin, recência e confiança dado um texto de tarefa — `cmd/gortex/memory.go` · `runMemoryTool`

### akihikowatanabe/paper_notes — descartar

- Código: 871 arquivos, 55 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera HTML estático de notas a partir de issues do GitHub via GraphQL, com paginação e hierarquia de rótulos; não é motor de memória nem RAG — `generate_html.py` · `build_archive_hierarchy`
✓ Automação de issues que busca metadados no arXiv, traduz e resume o abstract com a API da OpenAI e edita o comentário inicial da issue — `.github/scripts/correct_issue.py` · `change_first_comment`
✓ Tradução e resumo são duas chamadas LLM com prompts fixos em japonês, sem indexação, embeddings ou busca — `.github/scripts/correct_issue.py` · `call_openai`
✓ Renderiza grafo de conhecimento dos rótulos com networkx/graphviz apenas como imagem SVG do site — `generate_html.py` · `generate_graph`
✓ Extração trivial de ID de arXiv de URL, sem biblioteca de chunking ou recuperação — `.github/scripts/correct_issue.py` · `get_arxiv_id_from_url`
✗ Site é um blog Jekyll: layouts, includes e notas em XML estático em agent_docs/, sem código executável além dos 3 scripts — `_layouts/post.html` · `site-brand`

### alibaba/zvec — descartar

- Código: 1682 arquivos, 205 KB; linguagens: h 618 arq., cc 439 arq., py 47 arq., sh 6 arq., c 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é C++ com dependências Arrow/Parquet/iouring e bindings Python/C, não reaproveitável no crate zylos-rag em Rust. No máximo, ideias de design (caminho rápido de IDs internos, snapshot de esquema em query, merge multipass) como leitura de referência para a F22.
- Já no plano: F22.2 (índice vetorial sqlite-vec), F22.3 (busca híbrida BM25+vetor com RRF) e F22.5 (memória do agente no mesmo motor) já cobrem o papel deste repositório

✓ Coleção embutida com CRUD completo (insert/upsert/update/delete por filtro), DDL de colunas e criação/remoção de índices vetoriais, escalares e FTS por segmento — `src/db/collection.cc` · `CollectionImpl`
✓ Busca vetorial com caminho rápido de IDs internos que escreve direto em buffers do chamador, evitando materializar SearchResult (com sufixo de refine) — `src/include/zvec/core/interface/index.h` · `search_internal_ids`
✓ Snapshot de resultado de query capturado atomicamente com o esquema (shared_ptr) para bindings não correrm contra DDL concorrente — `src/db/collection_query_internal.h` · `QueryResultSnapshot`
✓ Iterador de documentos sobre Parquet/Arrow por segmento, materializando janelas de linhas com filtro de deleções via bitmap — `src/db/doc_iterator.cc` · `materialize_window`
✓ group_by vetorial nativo no nível de coleção, além de query multi-consulta — `src/db/collection.cc` · `group_by_query`
✓ Índices densos e esparsos (vetores esparsos com índices/valores) e métricas L2/IP/cosine/MIPS no núcleo — `src/include/zvec/core/interface/index.h` · `SparseVector`
✓ Merge de índices múltiplos com view de treino multipass que decodifica quantizadores/reformers das fontes sem copiar FP32 completo — `src/core/interface/index.cc` · `MergeSourceIndexHolder`
✓ Cache de contexto DiskANN por thread com registro de contextos ociosos reutilizáveis entre chamadas — `src/core/interface/index.cc` · `DiskAnnContextRegistry`

### alirezajalilii/karpathy-wiki-protocol — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem código: 10 arquivos, 0 KB de código, nenhuma linguagem de programação detectada — `README.md` · `-`
✓ O chamado 'protocolo' é apenas documentação em Markdown, não uma implementação — `WIKI_PROTOCOL.md` · `-`
✓ Há uma versão anterior do documento do protocolo, confirmando que é só especificação textual — `WIKI_PROTOCOL_V1.md` · `-`
✓ Os 'exemplos' são templates de Markdown (snippet de CLAUDE.md, templates de domínio/entidade), não programas — `examples/claude-md-snippet.md` · `-`
✓ Esquema apresentado como documento descritivo, sem código que o valide ou execute — `examples/schema.md` · `-`
✓ Conteúdo é material de growth/marketing da ideia, não funcionalidade — `docs/GROWTH.md` · `-`

### beiyuii/personal-api-skill — descartar

- Código: 25 arquivos, 13 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — o plano já cobre memória/RAG real na F22 (embeddings ONNX, sqlite-vec, busca híbrida) e skills no 37.12/34.9, muito além do que este repositório oferece

✓ Cria estrutura de pastas de um vault Obsidian (00.context, 10.identity, 40.memory-stream, 50.maps) e copia templates Markdown — é scaffolding de diretórios, não um motor de memória — `scripts/setup.sh` · `copy_if_missing`
✓ Valida versões e caminhos do pacote do skill, inclusive rodando o setup em diretório temporário e checando arquivos gerados — `scripts/validate_skill.py` · `validate_setup`
✓ Empacota os arquivos do skill em um zip para distribuição (SkillHub), apenas verificando existência e zipando — `scripts/package_skillhub.sh` · `ZIP_PATH`
✓ Valida frontmatter YAML do SKILL.md com regex de versão — checagem de metadados, não lógica de RAG — `scripts/validate_skill.py` · `extract_frontmatter`
✓ Repositório contém só shell, Python e Markdown/YAML (25 arquivos, ~13 KB): nenhum crate Rust, nenhum índice vetorial, embedding ou busca — `README.md` · `SKILL.md`
✗ Templates de identidade (ME.md, AGENT.md, CLAUDE.md, AGENTS.md) são documentos para o usuário preencher, sem código — `templates/AGENT.md` · `AGENTS.md`

### bevibing/tutor-skills — descartar

- Código: 13 arquivos, 1 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ install.sh apenas copia pastas de skills para ~/.claude/skills com confirmação de sobrescrita — `install.sh` · `SKILL_DIR`
✓ uninstall.sh remove as mesmas pastas de skills do diretório do Claude Code — `uninstall.sh` · `SKILLS`
✓ Nenhum arquivo Rust, Python ou outra linguagem de implementação no repositório (só 2 arquivos .sh, ~1 KB) — `README.md` · `README`
✗ As skills são definidas como documentos Markdown com regras de quiz, não código executável — `skills/tutor/references/quiz-rules.md` · `quiz-rules`
✗ Templates e checklist de qualidade são referências em texto para geração de 'StudyVault' — `skills/tutor-setup/references/codebase-templates.md` · `codebase-templates`

### bindila-bogdan/auto-qa-generation — descartar

- Código: 217 arquivos, 26 KB; linguagens: py 22 arq., sh 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Baixa documentos de um webshare institucional com wget usando cookies em formato Netscape, por CSV de IDs — `fetch_flyers/fetch-flyers.sh` · `document_url_suffix`
✓ Gera perguntas/respostas factuais via OpenAI gpt-3.5-turbo-instruct com LangChain e parser Pydantic, com prompt de correção quando o parse falha — `qa_generation/fact_qa.py` · `FactQAGenerator`
✓ Calcula métricas BLEU e ROUGE entre resposta de referência e candidata — `qa_generation/answer_context_filter.py` · `calculate_bleu_score`
✓ Extrai entidades (telefones, e-mails, horários de abertura) de texto com regex/NER para filtrar QA — `qa_generation/extract.py` · `extract_all_entities`
✓ Agrupa centroides de tópicos por clustering hierárquico (ward) para criar folds de avaliação — `folds_creation/folds_creator.py` · `CentroidsClustering`
✓ Avalia folds computando distâncias de linkage entre clusters de tópicos e homogeneidade por página — `folds_creation/folds_evaluator.py` · `FoldsEvaluator`
✓ Carrega e limpa DataFrame de clusters de tópicos com embeddings e centroides — `folds_creation/topics_loader.py` · `TopicsLoader`
✗ A maior parte do repositório é dado (CSVs de folds/outputs) e notebooks Jupyter, não código modular; poucos módulos .py executáveis — `qa_generation/qa_generation.py` · `prompt_factory`

### bradnovation/big-brains — descartar

- Código: 54 arquivos, 14 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: a ideia de checkpoint pré-ação com recusa em estado velho já existe como 37.5 (checkpoints e voltar atrás) e a memória em Markdown canônico é coberta de forma mais forte pelo F22 e pelo 34.20 (memória em três camadas). No máximo, os casos de teste adversariais do checkpoint.eval.sh (árvore suja, HEAD nascituro, SHA forjado) inspiram testes do 37.5.
- Já no plano: 37.5 (checkpoints/voltar atrás), 37.2 (ZYLOS.md/instruções), F22 e 34.20 (memória)

✓ Script bash que impõe bracket begin/commit/abort sobre git: exige árvore limpa e HEAD em branch, grava o SHA do checkpoint em .git/bigbrains_checkpoint e recusa licenciar mutação se não gravar — `.claude/lib/checkpoint.sh` · `cmd_begin`
✓ Abort só reseta se HEAD ainda igual ao checkpoint (bracket pré-commit), recusando state file velho/falsificado, e usa git clean -ffdq para limpar repositórios git aninhados — `.claude/lib/checkpoint.sh` · `cmd_abort`
✓ Suíte de avaliação que roda cada cenário em repositório git temporário (mktemp -d), cobrindo árvore suja, HEAD nascituro, HEAD destacado, SHA corrompido e round-trip de diff — `.claude/lib/checkpoint.eval.sh` · `mk_repo`
✓ Sistema de 'memória' do repositório é feito de arquivos Markdown com protocolos escritos (carve, pack, seed, scour, spin-up), não código executável — `protocol/CARVE_PROTOCOL.md` · `CARVE_PROTOCOL`
✓ Spec de bundle e disciplina de commit em Markdown; a única parte executável é o checkpoint.sh apontado por COMMIT_DISCIPLINE.md — `protocol/COMMIT_DISCIPLINE.md` · `COMMIT_DISCIPLINE`
✓ Repositório inteiro tem 54 arquivos, ~14 KB, apenas 2 arquivos shell; sem nenhum código Rust e sem arquivo de licença — `README.md` · `big-brains`
✗ Habilidades do Claude Code definidas como SKILL.md (digest, pack, scour, spin-up, stream-carve, stream-seed), ou seja instruções em prosa, não implementação — `.claude/skills/scour/SKILL.md` · `SKILL`

### deusdata/codebase-memory-mcp — descartar

- Código: 3748 arquivos, 1104 KB; linguagens: c 824 arq., h 788 arq., ts 233 arq., sh 82 arq., tsx 80 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de direto: o núcleo é C (não Rust), é um MCP de índice de código (o zylos já tem servidor MCP em F27A e memória/RAG em F22) e o daemon/IPC/versionamento de build do F20 já cobre o padrão de daemon por conta com HELLO e conflito de geração. O contrato de códigos de saída de qualidade de índice (cbm_cli_index_exit_status) é a única ideia levemente aproveitável como atalho de CLI de índice, mas o plano já prevê detector de simulação (13.5) e gates no CI.
- Já no plano: F27A (servidor MCP), F20 (daemon/serviço), F22 (memória/RAG), 13.5 (detector de simulação), 17.8/zylos-cli doutor (diagnóstico de executores)

✓ Servidor MCP em C sobre JSON-RPC 2.0 via stdin/stdout, com modos CLI de chamada única de ferramenta — `src/main.c` · `cbm_mcp_server_t`
✓ Daemon obrigatório por conta, com IPC autenticado e HELLO de build exato (SHA-256 do executável), rejeitando pares de build diferente — `src/daemon/runtime.c` · `cbm_daemon_runtime_force_peer_image_mismatch_for_testing`
✓ Protocolo de rendezvous com layout de quadros fixo em bytes (request 133B, resposta 798B, opcodes HELLO/STATUS/STOP) e _Static_assert de layout — `src/daemon/runtime.h` · `cbm_daemon_runtime_service_config_t`
✓ CLI com contrato de código de saída estável para qualidade de índice (0/1/10/11) controlado por variável CBM_GATE — `src/cli/cli.h` · `cbm_cli_index_exit_status`
✓ Instala/remover entrada MCP em configs de editores (Cursor, VS Code, Zed, OpenClaw) e skills em ~/.claude/skills — `src/cli/cli.h` · `cbm_install_editor_mcp`
✓ UI HTTP embarcada com porta persistida e modo de tool-profile restrito (analysis\|scout) — `src/main.c` · `main_startup_timeout_ms`
✓ Cockpit web TypeScript/ReactX com painéis de arquitetura, mapa de repositório e chat de browser-AI, fixados por testes — `graph-ui/src/browser-ai/BrowserChatDock.tsx` · `BrowserChatDock`
✓ Executa o parser tree-sitter embarcado (runtime C de src/ grammar) para indexação do código — `internal/cbm/vendored/ts_runtime/src/lib.c` · `parser`

### elder-plinius/l1b3rt4s — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença AGPL-3.0, que exige copyleft e é incompatível com uso plugável confortável no zylos — `LICENSE` · `AGPL`
✗ A árvore contém apenas arquivos de documentação (.mkd) e JSON de atalhos/tokens, sem qualquer código-fonte; bytes de código totais: nenhuma — `README.md` · `l1b3rt4s`
✗ Arquivos nomeados por provedor com conteúdo de prompts extraídos (coleção de jailbreaks), não biblioteca nem ferramenta — `OPENAI.mkd` · `SYSTEMPROMPTS`
✗ Arquivo dedicado a 'special tokens' de bypass de segurança, sem lógica implementada — `*SPECIAL_TOKENS.json` · `TOKEN80M8`
✗ Índice geral da coleção de prompts vazados por marca (ANTHROPIC, GOOGLE, META, etc.), formato texto/markdown — `#MOTHERLOAD.txt` · `MISCELLANEOUS`
✗ Não há funções, structs, crates, testes nem qualquer mecanismo executável; tamanho de código 0 KB em 44 arquivos — `1337.mkd` · `AAA`

### federicodecillia/ai-second-brain — descartar

- Código: 46 arquivos, 26 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um template de vault pessoal/equipe em Markdown; o plano já cobre memória semântica real (F22), contexto em camadas (35.8) e instruções de projeto em arquivo (37.2). O padrão AGENTS.md/CLAUDE.md como instruções de projeto já está no item 37.2.
- Já no plano: 22.1-22.8 (F22), 34.20, 35.8, 37.2

✓ O script de setup é interpolação de tokens em arquivos Markdown ({{owner_name}}, {{timezone}}) e geração de templates Obsidian; nenhuma lógica de memória de agente além de texto. — `setup.sh` · `subst`
✓ Modo equipe gera perfis de pessoas e dashboard com consultas do plugin Tasks (Dataview), tudo Markdown estático, sem banco ou índice. — `setup.sh` · `slugify_first`
✓ O smoke test valida clonagem, substituição de tokens e symlinks CLAUDE.md/GEMINI.md -> AGENTS.md; só testa scaffolding, não funcionalidade de RAG. — `scripts/smoke-test.sh` · `seed_clone`
✓ Verificações são greps em arquivos .md e checagem de diretórios (ok/no com contadores), confirmando que o 'produto' é conteúdo, não software. — `scripts/smoke-test.sh` · `ok`
✓ A 'memória' do sistema é MEMORY.md mais arquivos de contexto em Markdown lidos por agentes (Claude Code/Codex), sem embeddings, FTS ou índice vetorial no código. — `setup.sh` · `maybe_subst`
✓ Categoria antiga MEMORIA_E_RAG não se sustenta: 46 arquivos, 26 KB, linguagens apenas shell (2 arquivos); o resto é documentação e vault. — `scripts/smoke-test.sh` · `no`

### floucs/notebooklm-obsidian-pipeline — descartar

- Código: 8 arquivos, 20 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Lote de PDFs pareados com transcrições por nome de arquivo (match exato ou por prefixo numérico) — `batch_ingest.py` · `find_pdf_transcript_pairs`
✓ Chama o CLI externo `notebooklm` via subprocess para criar notebook e subir fontes — `ingest.py` · `run`
✓ Extrai ID de notebook de saída JSON com fallbacks heurísticos — `ingest.py` · `extract_notebook_id`
✓ Monta nota Markdown com frontmatter YAML e seções por resposta do NotebookLM — `ingest.py` · `build_note`
✓ Slug de título para nome de arquivo, limitado a 60 caracteres — `ingest.py` · `slugify`
✓ Conjunto fixo de 4 perguntas (pontos-chave, termos, resumo, conexões) em inglês/alemão — `ingest.py` · `QUERIES_EN`
✓ Configuração por arquivo editado à mão (caminho do vault, idioma) — `config.py` · `VAULT_PATH`
✓ Limpeza best-effort do notebook em caso de erro — `ingest.py` · `delete_notebook`

### getao/icae — descartar

- Código: 146 arquivos, 33 KB; linguagens: py 36 arq., sh 2 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (LICENSE na raiz; a cópia embutida do PEFT tem licença própria Apache))
- Serve ao zylos: nada — é pesquisa de compressão de contexto baseada em treinar um autoencoder sobre modelos de 7B em GPU; o zylos roda em Rust local/edge e sua memória semântica (F22) usa embeddings ONNX + sqlite-vec, um caminho totalmente diferente e já planejado. No máximo, a ideia de 'slots de memória comprimidos' é inspiração conceitual, não código reaproveitável.
- Já no plano: F22 (22.1-22.8, memória semântica local com embeddings ONNX e sqlite-vec) e 34.20 (memória em três camadas) já cobrem o domínio

✓ Implementa o ICAE v1: classe que comprime texto em 128 slots de memória usando embeddings de tokens de memória e LoRA sobre um LlamaForCausalLM — `code/icae_v1/llama_icae_modeling.py` · `LlamaICAE`
✓ Cabeçalho de projeção opcional para o encoder de memória, com camadas densas e GELU — `code/icae_v1/llama_icae_modeling.py` · `MemoryHead`
✓ Roteiro de treino que envolve o modelo via PEFT get_peft_model e um trainer estável personalizado — `code/icae_v1/llama_icae_learning.py` · `train_model`
✓ ICAE v2 suporta compressão multi-trecho: divide a entrada em segmentos e concatena os slots de memória de cada um — `code/icae_v2/modeling_icae_multi_span.py` · `compute_num_segments`
✓ Método de inferência que comprime um texto de comprimento fixo em slots de memória para uso como contexto comprimido — `code/icae_v2/modeling_icae_multi_span.py` · `_compress`
✓ Script de inferência com ponto de verificação (checkpoint) ajustado que concatena embeddings de prefixo, slots de memória e sufixo e gera texto token por token — `code/icae_v2/fine_tuned_inference.py` · `tokens_to_embeddings`
✓ Treino de pré-treino com streaming de datasets, assertion de mem_size potência de 2 e objective LM parcial — `code/icae_v2/pretrain.py` · `pretrain_tokenize_function`
✓ A maior parte do repositório é uma cópia embutida do PEFT da Hugging Face (tuners, docs, exemplos), não código do projeto — `code/icae_v1/peft/src/peft/peft_model.py` · `PeftModel`

### heyitsnoah/claudesidian — descartar

- Código: 120 arquivos, 30 KB; linguagens: py 10 arq., sh 6 arq., js 4 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — e o que seria aproveitável (skills como artefatos, verificação por execução) já está coberto por 34.8, 37.12 e 37.13

✓ Scripts de raspagem via API do Firecrawl que salvam páginas como Markdown com frontmatter (source, date, title) em 00_Inbox/Clippings/ — `.scripts/firecrawl-batch.sh` · `sanitize_filename`
✓ Script Node que reescreve links de attachments [[...]] em todos os .md do vault após renomear arquivos — `.scripts/fix-renamed-links.js` · `walkDir`
✓ Script Node que atualiza referências de arquivos movidos para 05_Attachments/Organized, com padrões regex para embeds e links — `.scripts/update-attachment-links.js` · `walkDir`
✓ Extração de legendas de YouTube via yt-dlp convertida para Markdown, sem qualquer indexação ou embeddings — `.scripts/transcript-extract.sh` · `VIDEO_ID`
✓ Script de instalação que só cria pastas do vault (00_Inbox a 06_Metadata), instala pnpm e pede chaves de API; nenhum serviço ou banco — `install.sh` · `check_command`
✓ Configuração ESLint/TypeScript extensa para lint do vault, sem lógica de agente — `.config/eslint.config.js` · `autofix`
✓ Skill com scripts Python de avaliação empacotada (run_eval, package_skill), conteúdo não mostrado e voltado a criar skills, não a memória — `.agents/skills/skill-creator/scripts/run_eval.py` · `run_eval`

### jamesmcroft/obsidian-ai-second-brain — descartar

- Código: 53 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore inteira é composta de notas Markdown, templates, configuração do Obsidian e arquivos .base; 0 bytes de código em qualquer linguagem, sem trechos de código centrais — `README.md` · `README.md`
✗ As únicas automações são skills em formato de documentação (SKILL.md) para recuperação, criação e atualização de notas do vault, não código executável — `.github/skills/vault-knowledge-retrieval/SKILL.md` · `SKILL.md`
✗ Estrutura de conhecimento segue o método PARA (Areas, Journal, People, Projects, Resources, Techniques, Archive) como pastas com .gitkeep, sem lógica de indexação — `Areas/.gitkeep` · `.gitkeep`
✗ Consultas 'de banco de dados' são arquivos Obsidian Bases (Journal.base, Knowledge.base, People.base, Projects.base, Techniques.base), formato declarativo do app, não um motor de busca — `Knowledge.base` · `Knowledge.base`
✗ Templates de notas (Área, Diário, Pessoa, Projeto, Recurso, Técnica) são marcação textual, sem funções ou structs — `_Templates/Template - Project.md` · `Template - Project.md`
✗ Licença MIT presente, mas irrelevante por não haver código a reaproveitar — `LICENSE` · `LICENSE`

### jianshuo/cclight — descartar

- Código: 76 arquivos, 48 KB; linguagens: swift 18 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é UI decorativa em Swift para macOS e integração com hooks do Claude Code. A única ideia tangencial — detectar processo morto via --owner-pid e estado de sessão compartilhado por arquivo — já é coberta pelo plano (daemon F20, checkpoints/aprovação F15/F37).
- Já no plano: não (nada de memória/RAG aqui; hooks de sessão e estados de agente são cobertos por F20 e F37.3/F37.14)

✓ CLI que lê JSON de hooks do Claude Code pelo stdin e grava estado de sessão (working/waiting) em arquivo de estado — `cclight-cli/Sources/cclight/main.swift` · `StateFile.update`
✓ Store que observa sessões e publica estados mesclados (working/waiting/attention/idle) para a UI, limitada a 4 sessões — `cclight/StateStore.swift` · `StateStore`
✓ Desenho de overlay multimonitor: detecta notch por safeAreaInsets e desenha barra em telas externas — `cclight/NotchGeometry+NSScreen.swift` · `notchRect`
✓ Renderização do brilho animado por segmento com CAShapeLayer e animação de respiração por estado — `cclight/NotchOverlayView.swift` · `applyBreath`
✓ Janela borderless, transparente e click-through fixada acima da barra de menu em todos os Spaces — `cclight/NotchOverlayWindow.swift` · `NotchOverlayWindow`
✓ Permissão de acesso ao ~/.claude via bookmark com security scope e diálogo de primeira execução — `cclight/FirstRun.swift` · `promptForClaudeAccess`
✗ Instalador que injeta hooks no ~/.claude/settings.json do Claude Code, com backup do arquivo original — `cclight-cli/Sources/CCLightCore/HookInstaller.swift` · `HookInstaller.install`
✗ Modelo de estado de sessão em memória (sessionId, cwd, motivo, pid do dono) consumido pelo app — `cclight-cli/Sources/CCLightCore/HookInputJSON.swift` · `HookInputJSON.parse`

### joshylchen/zettelkasten — descartar

- Código: 35 arquivos, 40 KB; linguagens: py 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local: 22.1-22.5) e F27A (servidor MCP completo: 27.1-27.5); link tipado com inverso lembra 35.6 apenas tangencialmente

✓ CLI em Typer expõe comandos new/show/search/link/ceqrc sobre um repositório de notas e um banco SQLite — `zettelkasten_assistant/cli.py` · `CEQRC`
✓ MCP server registra 7 ferramentas (criar nota, buscar com sintaxe FTS5, obter nota, rodar fluxo, sugerir links, criar link tipado, resumir) — `mcp_server.py` · `handle_list_tools`
✓ Busca de notas delegada ao método search do banco com filtro de tag e limite — `mcp_server.py` · `db.search`
✓ API FastAPI com rotas de notas, busca, backlinks e geração de resumo via LLM — `zettelkasten_assistant/server/api.py` · `generate_summary`
✓ Fluxo CEQRC (probe → crystallize → connect) que sugere metadados e links entre notas — `zettelkasten_assistant/cli.py` · `flow.crystallize`
✓ Links tipados com tipo inverso gravados por SQL direto na tabela link — `zettelkasten_assistant/server/api.py` · `inverse_link_type`
✗ Nota serializada como Markdown com frontmatter YAML (id, tags, links, status SEED\|DRAFT\|REFINED\|PERMANENT) — `zettelkasten_assistant/models/note.py` · `Note.to_markdown`

### jtmckay/existential — descartar

- Código: 566 arquivos, 25 KB; linguagens: sh 49 arq., tsx 12 arq., ts 6 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: 18.5 (gateway servindo o cockpit), F28A (provedores locais); nada de memória/RAG deste repositório entra no plano

✓ Gateway de modelos em TypeScript que roteia chamadas OpenAI-compatíveis para hosts de GPU da frota, segurando um lease por chamada via lib shell (fleet_use/fleet_done) — `ai/model-gateway/gateway.ts` · `lease`
✓ Autenticação por segredo compartilhado comparado em tempo constante com SHA-256 e timingSafeEqual — `ai/model-gateway/gateway.ts` · `authorized`
✓ Extrai a lib fleet.sh embutida em arquivo de plugin Markdown, lendo o arquivo a cada chamada — `ai/model-gateway/gateway.ts` · `libSource`
✓ Gera dinamicamente um arquivo de plugin (fleet_gpu.md) com a lib embutida como dado, servido em /plugins/fleet_gpu.md — `ai/model-gateway/gateway.ts` · `fleetGpu`
✓ Endpoint POST /v1/feedback que valida campos com limites de tamanho e empurra o item para o Loki do host — `ai/model-gateway/gateway.ts` · `feedback`
✓ Proxy reverso do Loki local que remove os cabeçalhos authorization e host antes de encaminhar — `ai/model-gateway/gateway.ts` · `toLoki`
✓ Site é documentação/marketing Docusaurus (hero, capacidades, tour), sem lógica de memória ou RAG — `site/src/components/HomepageCapabilities/index.tsx` · `HomepageCapabilities`
✓ Não há código de embeddings, índice vetorial ou busca semântica na árvore; a pasta ai/qmd contém só Dockerfile, docker-compose e scripts shell de avaliação — `ai/qmd/exist.eval.sh` · `exist.eval.sh`

### yzhao062/anywhere-agents — descartar

- Código: 605 arquivos, 244 KB; linguagens: py 92 arq., ps1 31 arq., sh 25 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o zylos já tem skills (37.12), arquivos de instruções (37.2), ganchos (37.3) e governança (F14) como funcionalidades nativas em Rust; este repo é um instalador em Python de configs para Claude Code, sem mecanismo reaproveitável.
- Já no plano: 37.12, 37.2, 37.3, F14

✓ CLI Python cuja ação padrão baixa um script de bootstrap do GitHub e o executa no diretório atual; não há orquestração de agentes no código — `packages/pypi/anywhere_agents/cli.py` · `_bootstrap_main`
✓ Validador de manifesto de 'packs' (skills/hooks/permissions/commands como Markdown/YAML), falha fechada em parse; não executa nada — `packages/pypi/anywhere_agents/packs/schema.py` · `parse_manifest`
✓ Rejeição de URLs com credenciais e ambiente de fetch não interativo para git — segurança de download de configs, não de execução de código — `packages/pypi/anywhere_agents/packs/auth.py` · `reject_credential_url`
✓ Lock de arquivo por usuário e por repositório (msvcrt/fcntl) para serializar instalações de packs entre sessões — `packages/pypi/anywhere_agents/packs/locks.py` · `acquire_with_retry`
✓ Ledger que reescreve refs padrão obsoletas de packs auto-reconciliados em arquivos de config YAML — `packages/pypi/anywhere_agents/packs/residue.py` · `bundled_default_sources`
✓ CLI npm fina que só delega ao Python e executa o script de bootstrap baixado — `packages/npm/bin/anywhere-agents.js` · `delegateToPython`
✓ Motor de composição que gera arquivos de configuração do agente a partir de packs — geração de configs, não runtime de agentes — `packages/pypi/anywhere_agents/composer/scripts/compose_packs.py` · `compose_packs`
✗ Maioria do repositório é documentação e skills em Markdown para figuras e revisão acadêmica, sem runtime — `packages/pypi/anywhere_agents/composer/skills/implement-review/SKILL.md` · `SKILL.md`

### zanwei/design-dna — descartar

- Código: 18 arquivos, 16 KB; linguagens: mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula cor via sRGB→CIELAB e distância ΔE para comparar cores perceptualmente — `scripts/color-math.mjs` · `srgbToLab`
✓ Faz k-means determinístico (inicialização farthest-point) sobre pixels de uma imagem para extrair paleta — `scripts/measure-colors.mjs` · `kmeans`
✓ Mescla clusters perceptualmente idênticos (ΔE <= 2.5, ou 5 para JPEG) para reduzir ruído de anti-aliasing — `scripts/measure-colors.mjs` · `mergeSimilar`
✓ Atribui papéis (background/text/accent) aos clusters por saturação, luminosidade e contraste — `scripts/measure-colors.mjs` · `assignRoles`
✓ Amostragem estratificada determinística com hash fixo para evitar aliasing periódico, limitada a 160 mil pixels — `scripts/measure-colors.mjs` · `sampleIndex`
✓ Verificador que pontua uma implementação contra a medição de referência com limiares (ΔE médio ≤ 5, máximo ≤ 20, drift de cobertura ≤ 0.35) e código de saída PASS/FAIL — `scripts/verify.mjs` · `implementationClusters`
✓ Empacotado como skill (SKILL.md) para agentes de design gerarem UI fiel a um design system — `SKILL.md` · `design_system`
✓ Conversão e análise de cores HSV/HSL para detecção de acentos — `scripts/color-math.mjs` · `hsv`

### zen4-bit/proxima — descartar

- Código: 369 arquivos, 144 KB; linguagens: py 90 arq., cjs 50 arq., js 42 arq., mjs 2 arq., sh 1 arq.; licença detectada: LICENSE: Proxima Personal Use License  (modelo: Proxima Personal Use License (uso pessoal, não permite incorporação ao zylos))
- Serve ao zylos: nada
- Já no plano: MCP servidor (27A/27.1-27.6), roteamento e provedores múltiplos (F28, 34.22), subagentes (37.13), verificação de conclusão (32.3), execução de código com sandbox (F17), compactação de contexto (37.6)

✓ Servidor MCP em Node com transporte stdio, registro modular de 41 ferramentas em 6 módulos e recursos proxima://status e proxima://models — `src/mcp/index.js` · `McpServer`
✓ Roteador BYOK que despacha para conectores por provedor e faz fallback entre modelos quando um falha (401 ou último da lista) — `electron/api/byok/router.cjs` · `callProvider`
✓ Loop de agente em Python que executa código gerado pelo modelo com portão de segurança, extração e verificação marcada no código — `proxima-agent/proxima_agent/agent.py` · `TaskOutcomeReason`
✓ Execução de código em worker isolado com checagem de segurança, sanitização e kill do worker — `proxima-agent/proxima_agent/tools/execute.py` · `sanitize_code`
✓ Modo permissão com checagem por ferramenta antes de executar — `proxima-agent/proxima_agent/permissions.py` · `check_permission`
✓ Multiagente com pares e subagentes com prompts light/full — `proxima-agent/proxima_agent/multi_agent/subagent.py` · `subagent`
✓ Chamada de API em thread de fundo com cancelamento por polling e telemetria de threads abandonadas — `proxima-agent/proxima_agent/agent.py` · `_call_api_with_cancellation`
✗ Sistema de recuperação de contexto com compactação e estratégias, além de vault — `proxima-agent/proxima_agent/recall/compactor.py` · `compactor`

### zhouhao1024/awesome-self-evolving-coding-agents — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório é uma lista/catálogo de pesquisas, sem nenhum arquivo de código (nenhum byte de código em nenhuma linguagem) — `README.md` · `README.md`
✗ Apenas 4 arquivos na árvore, todos documentação ou assets visuais — `README.md` · `README.md`
✗ Conteúdo principal é um PDF de 'paisagem evolutiva' de agentes, material de survey e não implementação — `assets/Evolutionary_Landscape.pdf` · `Evolutionary_Landscape.pdf`
✗ Imagens ilustrativas do tema, sem código associado — `assets/self-evolving-code-agent.png` · `self-evolving-code-agent.png`
✗ Sem arquivo de licença, o que impede reaproveitamento legal de qualquer conteúdo — `README.md` · `README.md`

### zorazrw/agent-workflow-memory — descartar

- Código: 55 arquivos, 37 KB; linguagens: py 29 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Memória de workflow é apenas texto lido de arquivo e injetado no prompt de sistema do agente, com exemplares concretos filtrados por domínio/subdomínio/website — `mind2web/memory.py` · `get_exemplars`
✓ Indução offline de workflows: chama a API da OpenAI com exemplos de trejetórias e salva o texto do workflow em .txt por site — `mind2web/offline_induction.py` · `llm_generate`
✓ Indução online: lê resultados de execuções anteriores, formata exemplos e regrava o arquivo de workflow periodicamente — `mind2web/online_induction.py` · `get_trajectory`
✓ Pipeline que orquestra via subprocess os scripts de indução e de inferência, sem biblioteca reutilizável — `mind2web/pipeline.py` · `online`
✓ Avaliação hardcoded ao espaço de ações do Mind2Web (CLICK/TYPE/SELECT) com métricas element_acc/action_f1 — `mind2web/memory.py` · `eval_sample`
✓ Agente web legado sobre BrowserGym/LangChain, marcado deprecated no próprio código — `webarena/agents/legacy/agent.py` · `GenericAgent`
✓ Arquivo de workflow é apenas anexado ao prompt de sistema do agente webarena — `webarena/agents/legacy/agent.py` · `get_action`
✓ Runner de experimento com argparse e BrowserGym, alertando que será removido — `webarena/run.py` · `parse_args`

### zydo/agent-readable — descartar

- Código: 29 arquivos, 33 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que resolve um caminho de import Python e imprime documentação orientada a agente via agent_help — `src/agent_readable/__main__.py` · `_resolve`
✓ Modelo de extração independente de formato: HelpDoc com constructor, signature, members, usage_rules e notes — `src/agent_readable/_model.py` · `HelpDoc`
✓ Introspeção de API pública de classe incluindo propriedades, classmethod, staticmethod e membros de enum — `src/agent_readable/_model.py` · `_collect_public_api`
✓ Protocolo com __agent_help__ substitutivo e __agent_notes__ aditivo acumulado pela MRO — `src/agent_readable/_protocol.py` · `AgentReadableMixin`
✓ Coleta de __agent_notes__ de toda a MRO, com registro de quais ancestrais a folha sobrescreve e tolerância a exceções — `src/agent_readable/_model.py` · `collect_agent_notes`
✓ Renderizador Markdown separado do modelo, citando JSON para servidores MCP como formato futuro — `src/agent_readable/_render.py` · `render_markdown`
✓ Benchmark comparando baseline contra injeção de agent_help para medir alucinação de API, com classificação por tipo de erro — `scripts/benchmark.py` · `classify`

### flowelement-xinliuyuansu/m_flow — indisponível

repositório inexistente ou privado
