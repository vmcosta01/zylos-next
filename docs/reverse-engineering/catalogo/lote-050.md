# Catálogo — lote 050

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 46 · indisponível 1 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [obra/episodic-memory](https://github.com/obra/episodic-memory) | garimpar | Memória episódica funcional (SQLite + sqlite-vec + tool_calls) com indexação incremental e busca de transcrições de vários harnesses, mas em TypeScript e focada em transcrições de IDEs/CLIs — mecanismos úteis como referência, não como dependência direta |
| 2 | [obra/private-journal-mcp](https://github.com/obra/private-journal-mcp) | garimpar | Servidor MCP real e testado de journal privado com embeddings locais ONNX (all-MiniLM-L6-v2) e busca semântica; mecanismo de write-through com indexação tolerante a falhas é detalhe de engenharia útil, mas o plano (F22) já cobre embeddings locais e busca híbrida, então é referência, não peça nova. |
| 3 | [openai/tiktoken](https://github.com/openai/tiktoken) | garimpar | Tokenizador BPE real e eficiente em Rust (núcleo em src/lib.rs com CoreBPE e byte_pair_encode) que o plano não cobre explicitamente, útil para medir contexto, cotas e estimativa de custo; não é memória/RAG, mas é código sólido e pequeno. |
| 4 | [mootable/decimal-scaled](https://github.com/mootable/decimal-scaled) | descartar | É uma biblioteca Rust de aritmética decimal fixa determinística (ponto fixo base-10 com const-genéricos), sem qualquer relação com memória, embeddings ou RAG — a categoria antiga está errada. |
| 5 | [motchouk/claude-skill-security-check](https://github.com/motchouk/claude-skill-security-check) | descartar | Código real, mas é um skill Python externo para Claude Code (scan de CVEs em lockfiles PHP/JS via OSV.dev), sem relação com Rust/agentes nem mecanismo novo que o plano não cubra. |
| 6 | [mrwind-up-bird/letter-for-my-future-self](https://github.com/mrwind-up-bird/letter-for-my-future-self) | descartar | Plugin Claude Code com skills em Markdown e scripts shell/Python para salvar notas de sessão e gerar posts de blog; sem Rust, sem mecanismo de memória/RAG real. |
| 7 | [mtthwm/ece3710](https://github.com/mtthwm/ece3710) | descartar | Projeto escolar de FPGA (ECE 3710): CPU em Verilog, PPU e montador em Python para o próprio conjunto de instruções; nada ligado a memória/RAG, Rust ou agentes. |
| 8 | [mulfok/obsidian-absolve](https://github.com/mulfok/obsidian-absolve) | descartar | Sem código algum: repositório de tema CSS para Obsidian (6 arquivos, zero bytes de código, sem licença), nada relacionado a Rust, memória/RAG ou agentes. |
| 9 | [mulfok/obsidian-viridian](https://github.com/mulfok/obsidian-viridian) | descartar | É apenas um tema CSS do Obsidian: só arquivos .scss/.css e imagens, zero código executável, nada relacionado a memória/RAG ou Rust. |
| 10 | [narutorabby/shopify-polaris-claude-plugin](https://github.com/narutorabby/shopify-polaris-claude-plugin) | descartar | Não há nenhum código: apenas arquivos de documentação/skill (plugin.json, SKILL.md, README), zero bytes de código, sem mecanismo reaproveitável. |
| 11 | [nasum/study_with_claude](https://github.com/nasum/study_with_claude) | descartar | Não há nenhum código real: 8 arquivos, todos Markdown/JSON de plugin Claude Code (comandos .md), sem linguagem de programação e sem bytes de código. |
| 12 | [nathanmaine/memoriant-docforce-skill](https://github.com/nathanmaine/memoriant-docforce-skill) | descartar | Não há nenhum código real: 8 arquivos, zero bytes de código, só Markdown e manifests de plugin (Claude/Gemini), então não há mecanismo avaliável. |
| 13 | [nathanmaine/memoriant-env-bootstrap-skill](https://github.com/nathanmaine/memoriant-env-bootstrap-skill) | descartar | Repositório sem nenhum código real: são apenas arquivos de documentação/markdown de um plugin de agente (skill, prompts e manifests), nada executável ou reaproveitável. |
| 14 | [nathanmaine/memoriant-eval-sandbox-skill](https://github.com/nathanmaine/memoriant-eval-sandbox-skill) | descartar | O código é um stub determinístico: o 'runner' fabrica eventos de Doer/Judge fixos e sucesso sempre verdadeiro, sem executar agente, modelo ou avaliação real. |
| 15 | [nathanmaine/memoriant-governance-compiler-skill](https://github.com/nathanmaine/memoriant-governance-compiler-skill) | descartar | Repositório sem nenhum código real: 13 arquivos, zero bytes de código, apenas Markdown de skills/docs e JSON de manifestos, e os trechos não mostram símbolos verificáveis (as âncoras anteriores não conferiram). |
| 16 | [nathanmaine/memoriant-llm-gateway-skill](https://github.com/nathanmaine/memoriant-llm-gateway-skill) | descartar | É um gateway LLM em Python/FastAPI focado em compliance (trilha de auditoria com cadeia de hashes, políticas, rate limit), não memória/RAG; os mecanismos já são cobertos pelo plano do zylos e a base é protótipo didático. |
| 17 | [nathanmaine/memoriant-marketplace](https://github.com/nathanmaine/memoriant-marketplace) | descartar | Não há código algum: apenas manifest de marketplace do Claude e documentos (README, CONTRIBUTING, LICENSE), nada reaproveitável para o zylos. |
| 18 | [nathanmaine/memoriant-mcp-data-skill](https://github.com/nathanmaine/memoriant-mcp-data-skill) | descartar | Esqueleto didático sem código real: servidor MCP não implementa o protocolo e as ferramentas retornam dados de brinquedo fixos. |
| 19 | [nathanmaine/memoriant-ops-bot-skill](https://github.com/nathanmaine/memoriant-ops-bot-skill) | descartar | Bot Python de operações via Telegram/Matrix com orquestração de CLIs de agentes; não tem código real de memória/RAG (a 'memória' são arquivos Markdown de prompt) e o que existe já está coberto pelo plano, em outra linguagem. |
| 20 | [nathanmaine/memoriant-patent-platform](https://github.com/nathanmaine/memoriant-patent-platform) | descartar | Plataforma Python de patentes com RAG embutido, mas domínio (USPTO/patentes) e stack (FastAPI/React, não Rust) não servem ao zylos; mecanismos de memória/RAG já cobertos pelo plano. |
| 21 | [nathanmaine/memoriant-patent-skills](https://github.com/nathanmaine/memoriant-patent-skills) | descartar | Repositório sem nenhum código real: só arquivos Markdown de skills/agentes para pipeline de patentes e JSONs de manifesto, sem qualquer código executável ou mecanismo de memória/RAG reaproveitável. |
| 22 | [nathanmaine/memoriant-perf-test-skill](https://github.com/nathanmaine/memoriant-perf-test-skill) | descartar | Não há código real: são só arquivos de documentação/markdown de um plugin de skill para Claude/Gemini, sem nenhuma linha executável. |
| 23 | [nathanmaine/memoriant-screen-recorder-skill](https://github.com/nathanmaine/memoriant-screen-recorder-skill) | descartar | Bash de gravação de tela para gerar GIFs de demo de plugins — sem relação com memória/RAG nem com qualquer componente do zylos. |
| 24 | [nathanmaine/memoriant-temporal-planner-skill](https://github.com/nathanmaine/memoriant-temporal-planner-skill) | descartar | Não há nenhum código: 8 arquivos, todos Markdown/JSON de manifesto, zero bytes de código executável. |
| 25 | [nathanmaine/memoriant-test-coverage-skill](https://github.com/nathanmaine/memoriant-test-coverage-skill) | descartar | Não há código real: 8 arquivos, zero bytes de código, apenas Markdown e manifestos de plugin/extensão (tutorial/prompts de agente). |
| 26 | [ncrohn/claude-tamagotchi](https://github.com/ncrohn/claude-tamagotchi) | descartar | É um jogo de bicho virtual em shell script (hooks do Claude Code), sem relação com memória/RAG nem com qualquer mecanismo do zylos. |
| 27 | [nduckmink/arkon](https://github.com/nduckmink/arkon) | descartar | Sistema corporativo Python/Next.js de wiki de conhecimento com pipeline MRP (map-reduce-verify) e MCP; real e bem construído, mas arquitetura, licença e dependências pesadas (PostgreSQL/pgvector, Neo4j, MinIO, Redis) não servem ao zylos, cuja memória/RAG local já está coberta pelo F22. |
| 28 | [neo23x0/yara-performance-guidelines](https://github.com/neo23x0/yara-performance-guidelines) | descartar | Não há código algum: só um README.md (guia/doco) com zero bytes de código e sem licença, nada reaproveitável. |
| 29 | [neuml/txtai](https://github.com/neuml/txtai) | descartar | Biblioteca Python pesada de RAG/agentes que duplica o que o plano já cobre (F22, F27, F31); nada em Rust e mecanismos centrais dependem de backends de terceiros (smolagents, pydantic-ai). |
| 30 | [neutrally-app/neutrally-claude-plugin](https://github.com/neutrally-app/neutrally-claude-plugin) | descartar | Plugin JavaScript thin-client para o SaaS neutrally.app: todo o armazenamento e busca de memória é feito por API remota, sem motor local, e o plano do zylos já cobre memória/RAG (F22, 34.20) e hooks (37.3) de forma nativa. |
| 31 | [nicholasspisak/second-brain](https://github.com/nicholasspisak/second-brain) | descartar | Não há código real de memória/RAG: 16 de 17 arquivos são Markdown/imagens e o único código é um script shell de onboarding que cria pastas e checa CLIs de terceiros. |
| 32 | [nikhilenmudi/comprendo](https://github.com/nikhilenmudi/comprendo) | descartar | Plugin/tutorial JavaScript para aprovação de planos do Claude no navegador; um único arquivo CLI de ~5 KB, sem mecanismo reaproveitável para um projeto Rust de agentes. |
| 33 | [nikolasdehor/shieldcode](https://github.com/nikolasdehor/shieldcode) | descartar | Não há código real: só scripts de instalação/remoção de um skill em Markdown, exemplos estáticos e documentação — nenhum mecanismo executável reaproveitável. |
| 34 | [nisus74/pencil-skill](https://github.com/nisus74/pencil-skill) | descartar | Skill de documentação de design (SKILL.md) para Claude/Cursor/Codex com um linter Python de segurança de skills; sem nada de memória/RAG nem código Rust. |
| 35 | [nlohmann/json](https://github.com/nlohmann/json) | descartar | Biblioteca C++ de serialização JSON sem qualquer relação com memória/RAG ou agentes de IA; o zylos é Rust e já resolve JSON com crates do ecossistema. |
| 36 | [noatpad/obsidian-banners](https://github.com/noatpad/obsidian-banners) | descartar | Plugin Obsidian para banners visuais em notas, TypeScript/Svelte sem qualquer relação com agentes de IA, memória/RAG ou infraestrutura do zylos |
| 37 | [nodejs/node](https://github.com/nodejs/node) | descartar | nodejs/node é o runtime Node.js em C++/JS; nada de memória/RAG — a categoria antiga está errada e é um código-base gigante sem mecanismo aproveitável ao zylos. |
| 38 | [nomic-io/nomic](https://github.com/nomic-io/nomic) | descartar | É um protocolo blockchain de ponte Bitcoin/Cosmos (Tendermint, nBTC, Babylon, FROST, Ethereum), sem nenhum código de memória, embeddings, RAG ou agentes de IA. |
| 39 | [nominexhq/pmm-plugin](https://github.com/nominexhq/pmm-plugin) | descartar | Plugin de shell para Claude Code com memória em Markdown e hooks bash; não é código Rust reutilizável, licença não comercial e o plano já cobre memória/skills de forma muito mais avançada. |
| 40 | [nothings/stb](https://github.com/nothings/stb) | descartar | Coleção de bibliotecas C single-header para imagens, fontes, texto e estruturas de dados genéricas — nada de memória, RAG, embeddings ou infraestrutura de agentes; a classificação antiga MEMORIA_E_RAG não bate com o código. |
| 41 | [obra/double-shot-latte](https://github.com/obra/double-shot-latte) | descartar | Não há código real: é um plugin Claude Code só de hooks/scripts shell e cenários JSON de avaliação, sem nenhum byte de código de linguagem nem mecanismo reaproveitável em Rust. |
| 42 | [obsidianmd/jsoncanvas](https://github.com/obsidianmd/jsoncanvas) | descartar | Não há código real: é só o site de documentação/especificação do formato JSON Canvas (templates Jekyll, assets JS do site e Markdown), sem biblioteca ou implementação reaproveitável em Rust. |
| 43 | [omkamal/pypict-claude-skill](https://github.com/omkamal/pypict-claude-skill) | descartar | Não é RAG/memória nem código real: é um wrapper didático de string/IO em torno do PICT externo, com o próprio script se declarando placeholder, e o binário `pict` não está no repo. |
| 44 | [onome-aj/security-sweep-plugin](https://github.com/onome-aj/security-sweep-plugin) | descartar | Repositório sem nenhum código: apenas markdown, JSON de manifesto e skill prompt; nada executável nem mecanismo reaproveitável. |
| 45 | [openspg/kag](https://github.com/openspg/kag) | descartar | Framework Python grande e acoplado ao servidor OpenSPG/SPG; a ideia de RAG em grafo já é parcialmente coberta pela F22, e o código não é reaproveitável em Rust sem reescrever tudo. |
| 46 | [openucx/ucx](https://github.com/openucx/ucx) | descartar | UCX é uma biblioteca C de comunicação de alta performance (RDMA/InfiniBand) para HPC, sem qualquer relação com memória/RAG ou agentes de IA do zylos. |
| 47 | [orium/archery](https://github.com/orium/archery) | descartar | Biblioteca utilitária de abstração sobre Rc/Arc (SharedPointer com tipo de ponteiro parametrizável); nada de memória/RAG nem mecanismo aplicável ao zylos. |
| 48 | [orium/rpds](https://github.com/orium/rpds) | descartar | Biblioteca genérica de estruturas de dados persistentes (List, Vector, HashTrieMap etc.) sem qualquer mecanismo de memória, RAG ou embeddings; nada que o plano não cubra melhor com SQLite/sqlite-vec. |
| 49 | [ossf/fuzz-introspector](https://github.com/ossf/fuzz-introspector) | descartar | É uma suíte de análise de call graph/fuzzing em Python/Java/LLVM, sem relação com memória, RAG ou qualquer componente do zylos; o plano já cobre fuzzing próprio no item 26.2. |
| 50 | [nicholasgasior/claude-mem](https://github.com/nicholasgasior/claude-mem) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### obra/episodic-memory — garimpar

- Código: 223 arquivos, 30 KB; linguagens: ts 34 arq., js 10 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de desenho para a F22 (memória semântica local): esquema de trocas com embeddings versionados (EMBEDDING_VERSION para reindexar ao trocar de modelo), tool_calls ligados às trocas com CASCADE, e indexação incremental por arquivo. O suporte a múltiplos harnesses (Claude, Codex, Cursor, OpenCode) com doctor integrado também informa o F34.20 (memória em três camadas). Não há código Rust aproveitável diretamente.
- Já no plano: F22 (22.1–22.8) cobre embeddings locais, índice vetorial (sqlite-vec), busca híbrida e reindexação incremental; 34.20 cobre memória em camadas. O que não está coberto: doctor/diagnóstico de hooks de harness externo e importadores de histórico de IDEs (27.14 parcialmente).

✓ Cria banco SQLite com WAL, extensão sqlite-vec e tabela virtual vec_exchanges (FLOAT[384]) para busca vetorial de trocas de conversa — `src/db.ts` · `initDatabase`
✓ Esquema com migrações incrementais por coluna (harness, session_id, embedding_version) e migração de tool_calls para ON DELETE CASCADE — `src/db.ts` · `migrateSchema`
✓ Grava cada troca com embedding (Float32 buffer) e chamadas de ferramenta associadas (tool_name, tool_input, tool_result, is_error) — `src/db.ts` · `insertExchange`
✓ Importa conversas antigas do Cursor do state.vscdb (cursorDiskKV) para JSONL, pulando sessões que já têm transcript ao vivo — `src/cursor-legacy.ts` · `importCursorLegacy`
✓ Detecta o estado de confiança de hooks no Codex via JSON-RPC contra codex app-server, com timeout e estados trusted/modified/untrusted — `src/codex-hook-trust.ts` · `detectCodexHookTrustState`
✓ Doctor de diagnóstico para codex e opencode verificando versão, MCP, banco de índice e diretórios de transcrição — `src/doctor-cli.ts` · `buildCodexDoctorReport`
✓ Reconcilia cwd detectado com a raiz do repositório git subindo até encontrar .git antes de exportar — `src/cursor-legacy.ts` · `resolveProjectRoot`
✓ Marcador que identifica conversas do agente resumidor para excluí-las da indexação e não poluir a busca — `src/constants.ts` · `SUMMARIZER_CONTEXT_MARKER`

### obra/private-journal-mcp — garimpar

- Código: 34 arquivos, 56 KB; linguagens: ts 8 arq., cjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de padrões para o F22 e o servidor MCP do F27: indexação tolerante a falhas com backoff, write-through reportando 'gravado mas não indexado', journal de reflexão do agente como memória de aprendizado (coerente com 32.6/34.20). Nada de mecânica nova que o plano não cubra; a implementação é TS e o zylos usa ONNX/sqlite-vec próprios.
- Já no plano: F22 (22.1-22.5: embeddings ONNX, índice vetorial, memória do agente), 27A/27.2 (servidor MCP com stdio), 32.6 e 34.20 (curador de memória e memória em camadas)

✓ Servidor MCP em TypeScript sobre o SDK oficial (@modelcontextprotocol/sdk) com transporte stdio, registrando 5 ferramentas: process_thoughts, search_journal, read_journal_entry, list_recent_entries e read_recent_entries — `src/server.ts` · `PrivateJournalServer`
✓ Embeddings locais com @xenova/transformers (modelo Xenova/all-MiniLM-L6-v2), import dinâmico para não travar o handshake de inicialização, timeout de 30 s e similaridade cosseno implementada manualmente — `src/embeddings.ts` · `EmbeddingService`
✓ Gravação de journal em Markdown por dia (YYYY-MM-DD/HH-MM-SS-micros.md) com YAML frontmatter, separando notas do projeto (diretório local) e do usuário (global) — `src/journal.ts` · `JournalManager`
✓ Escrita atômica do sidecar .embedding via arquivo temporário + rename, com 1 tentativa de retry; resultado 'escrito mas não indexado' é reportado em vez de silenciado — `src/embeddings.ts` · `generateAndSaveEmbedding`
✓ Reconciliação em tempo de leitura: arquivos .md sem .embedding são reindexados com teto por chamada (maxBackfillPerCall=5) e backoff de 5 minutos por arquivo que falhou — `src/search.ts` · `SearchService`
✓ Resolução de caminhos multiplataforma (PRIVATE_JOURNAL_PATH, HOME, USERPROFILE, TEMP/TMP) e comparação de diretórios por dev/inode com normalização de maiúsculas no Windows — `src/paths.ts` · `isSameJournalPath`
✓ Leitura segura de entradas: só .md sob as raízes do journal, resolvendo symlinks com fs.realpath antes de ler — `src/search.ts` · `readEntry`
✓ Padrão compartilhado para reconhecer entradas válidas (HH-MM-SS-micros.md) e recuperar timestamp de frontmatter/nome de arquivo, evitando divergência entre startup e leitura — `src/entry-files.ts` · `resolveEntryTimestamp`

### openai/tiktoken — garimpar

- Código: 30 arquivos, 57 KB; linguagens: py 11 arq., rs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Usar como dependência (o núcleo é Rust puro com feature 'python' opcional) para contar tokens reais por modelo OpenAI no gateway: cotas por tenant (16.7), estimativa de custo aprovada (35.2) e eficiência de tokens (25.2). A ideia de tratar o próprio vocabulário como cache quente e o heap de merges são referências de implementação, não para copiar direto.
- Já no plano: não (25.2 e 35.2 tratam de custo/eficiência de tokens, mas nenhum item define um tokenizador local para medição)

✓ Implementa BPE em Rust com merge por rank usando heap binário e estrutura de estado encadeada para peças longas (>=100 bytes) — `src/lib.rs` · `_byte_pair_merge_large`
✓ API pública de codificação byte-pair que escolhe entre o caminho simples e o de heap conforme o tamanho da peça — `src/lib.rs` · `byte_pair_encode`
✓ Struct central do tokenizador guarda encoder/decoder, tokens especiais e regex por thread (thread-local sem cache LRU) — `src/lib.rs` · `CoreBPE`
✓ Encapsula o núcleo Rust num objeto Encoding Python com controle de tokens especiais permitidos/proibidos e correção de UTF-8 inválido via surrogatepass — `tiktoken/core.py` · `Encoding`
✓ Binding PyO3 que expõe encode/decode com liberação da GIL (py.detach) e buffer protocol para numpy sem cópia — `src/py.rs` · `encode_to_tiktoken_buffer`
✓ Erros tipados de decodificação/encoding expostos pela biblioteca — `src/lib.rs` · `DecodeKeyError`
✓ Benchmark comparativo de throughput contra o tokenizador do HuggingFace — `scripts/benchmark.py` · `benchmark_batch`

### mootable/decimal-scaled — descartar

- Código: 761 arquivos, 141 KB; linguagens: rs 383 arq., py 35 arq., ps1 9 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (sem arquivo LICENSE raiz; LICENSES/ contém Apache-2.0 e MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Tipos de ponto fixo decimal const-genéricos (D18 a D1232) com aritmética inteira determinística e suporte no_std — `src/lib.rs` · `Decimal`
✓ Biblioteca de kernels numéricos por família (sqrt, ln, exp, trig) operando sobre inteiros brutos de armazenamento — `src/algos/mod.rs` · `sqrt_newton`
✓ Camada de política que escolhe algoritmo por (N, SCALE) com const-folding em tempo de compilação — `src/policy/mod.rs` · `narrow_checked`
✓ Tabelas de constantes matemáticas por escala geradas a partir de flint/Arb — `src/consts/mod.rs` · `newton_recip_le`
✓ Camada de inteiros de largura fixa Int<N>/Uint<N> com seleção schoolbook vs Karatsuba — `src/int/mod.rs` · `BigInt`
✓ Suíte de testes golden com oráculos Python (mpfr, sympy, flint) para validar precisão e arredondamento — `decimal-scaled-golden/oracle/oracle.py` · `generate`
✓ Camada de inteiros de largura fixa com macros que emitem a superfície pública por largura — `src/macros/mod.rs` · `decl_decimal_`
✗ Módulos de skills apenas como prompts Markdown (.claude/skills/), não código executável — `.claude/skills/decimal-scaled.md` · `SKILL.md`

### motchouk/claude-skill-security-check — descartar

- Código: 11 arquivos, 23 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre o equivalente: 13.9 cargo deny/auditoria de dependências e 35.11 quarentena de dependências novas no CI; há também 32.9 integridade de skills via SHA-256+OSV)

✓ Skill instalável em ~/.claude/skills com installer bash com uninstall e verificação de Python 3.8+ — `install.sh` · `SKILL_NAME`
✓ Parseia composer.lock (seções packages e packages-dev) normalizando versões para o formato OSV — `skills/security-check/scripts/parsers.py` · `parse_composer_lock`
✓ Parseia package-lock.json v1/v2/v3, yarn.lock e pnpm-lock.yaml com parsers próprios sem dependências — `skills/security-check/scripts/parsers.py` · `detect_and_parse`
✓ Orquestra o scan: inventário de lockfiles, consulta em lote ao OSV.dev, cruzamento com CISA KEV e relatório JSON normalizado — `skills/security-check/scripts/scan.py` · `run_scan`
✓ Extrai a versão de correção do range OSV que contém a versão instalada e classifica o bump como patch/minor/major — `skills/security-check/scripts/scan.py` · `extract_fixed_version`
✓ Cliente HTTP só com stdlib (urllib) para OSV querybatch em chunks de 1000 e CISA KEV com cache em disco de 24 h — `skills/security-check/scripts/sources.py` · `query_osv_batch`
✓ Cache do catálogo CISA KEV em SECURITY_CHECK_CACHE_DIR com TTL e fallback silencioso em falha de rede — `skills/security-check/scripts/sources.py` · `fetch_cisa_kev`

### mrwind-up-bird/letter-for-my-future-self — descartar

- Código: 40 arquivos, 19 KB; linguagens: sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador copia agente e skills em Markdown para ~/.claude/ e instruemente o uso dos comandos /checkpoint e /letter-init — `install_agents.sh` · `AGENTS_DIR`
✓ Script de setup resolve chave de API Anthropic em ordem env > projeto > global, salvando config com permissão 0600 — `scripts/setup-api-key.sh` · `CONFIG_FILE`
✓ Script de sessão inicializa diretórios .memory e drafts, copia pipeline de blog e cria marcador .initialized — `scripts/check-project-key.sh` · `INIT_MARKER`
✓ Gerador Python converte o arquivo letter_*.md mais recente em post de blog via API Anthropic, com cálculo de custo por tokens — `.github/scripts/blog_gen.py` · `generate_blog_post`
✓ Descoberta do arquivo de memória mais recente por regex sobre formatos de timestamp legados (14, 8+4 e antigo) — `.github/scripts/blog_gen.py` · `get_memory_file`
✓ Sem qualquer código Rust no repositório (só sh e py); nenhum mecanismo de memória semântica, índice vetorial ou RAG — `.github/scripts/blog_gen.py` · `get_api_key`
✗ Skills são apenas arquivos SKILL.md; memória é armazenada como notas Markdown manuais em .memory/, sem índice, embedding ou busca — `skills/letter-checkpoint/SKILL.md` · `SKILL.md`

### mtthwm/ece3710 — descartar

- Código: 136 arquivos, 15 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Montador em Python que traduz mnemônicos de uma ISA própria para hex, com mapa de instruções e resolução de rótulos — `utils/bongo_assemble.py` · `encode_line`
✓ Conversor de dados de sprites e name tables para hex carregado na PPU RAM de 16 bits — `utils/ppu_ram_assemble.py` · `encode_plane0`
✓ CPU implementada em Verilog com decodificador de instruções, banco de registradores e unidade lógico-aritmética — `src/cpu.v` · `instruction_decoder`
✓ Controlador VGA do projeto (video game em FPGA) — `src/vga_controller.v` · `vga_controller`
✓ Testbenches de Verilog para ALU, regfile e instruções — `test/tb_alu.v` · `tb_alu`
✓ Leitor de sensor piezoelétrico ligado ao FPGA — `src/piezo_reader.v` · `piezo_reader`
✗ Áudio com geração de ondas quadradas, ruído e I2S/I2C em Verilog — `src/Audio/square_wave_gen.v` · `pulse_wave_gen`

### mulfok/obsidian-absolve — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas imagens, GIFs de demonstração e um único arquivo CSS, sem nenhum código Rust — `absolve.css` · `absolve`
✗ Nenhum arquivo de código foi encontrado no repositório (bytes de código: nenhuma), apesar da categoria antiga MEMORIA_E_RAG — `README.md` · `README`
✗ Não há arquivo de licença no repositório — `README.md` · `README`
✗ O repositório é um tema visual para Obsidian (capa, demo e GIFs de instalação), não uma biblioteca ou ferramenta — `Absolve Demo.gif` · `Absolve`

### mulfok/obsidian-viridian — descartar

- Código: 43 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em linguagem de programação; todos os arquivos são SCSS, imagens, README e manifest do Obsidian — `manifest.json` · `name`
✓ Tema com esquemas de cores alternativos (nord, oled, zenbones, dawnfox) definidos só em estilos — `src/scss/colour-schemes/dark-nord.scss` · `theme`
✓ Estilização de elementos do Obsidian (callouts, codeblocks, links) — cosmética — `src/scss/obsidian/callouts.scss` · `callout`
✓ Arquivo compilado do tema, saída puramente CSS — `theme.css` · `theme`
✓ Configuração de release via GitHub Actions para o tema, não lógica de aplicação — `.github/release.yml` · `on`
✓ Exemplo de markdown para demonstrar o tema, não funcionalidade — `example.md` · `#`
✓ Licença GPL que contaminaria código copiado — `LICENSE` · `GPL`
✗ 'Features' visuais do tema são meras folhas de estilo, sem lógica — `src/scss/features/float.scss` · `body`

### narutorabby/shopify-polaris-claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O resumo declara 'Linguagens (bytes de código): nenhuma' e nenhum arquivo de código encontrado nos trechos — `README.md` · `README.md`
✗ A árvore só contém arquivos de configuração e documentação de plugin/skill, sem nenhum arquivo Rust ou de código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ O repositório é uma skill de Claude com documentação sobre Shopify Polaris, não uma implementação de memória/RAG — `SKILL.md` · `SKILL.md`
✗ A única subpasta é uma skill adicional de documentação, também sem código — `skills/shopify-polaris/SKILL.md` · `SKILL.md`

### nasum/study_with_claude — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de instruções de projeto (CLAUDE.md), sem símbolos nem mecanismos reutilizáveis — `CLAUDE.md` · `CLAUDE.md`
✗ O repositório não contém nenhum arquivo de código; 'Linguagens (bytes de código): nenhuma' e o trecho central diz '(nenhum arquivo de código encontrado)' — `README.md` · `README.md`
✗ Estrutura limitada a comandos em Markdown para o Claude Code, sem qualquer implementação de memória/RAG — `commands/hint.md` · `hint.md`
✗ Comando em Markdown de revisão, apenas texto instrutivo, sem lógica executável — `commands/review.md` · `review.md`
✗ Manifesto de plugin do Claude Code (JSON de configuração), não código de memória ou RAG — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem LICENSE além de MIT e sem testes, CI ou crates — nada compilável — `LICENSE` · `LICENSE`

### nathanmaine/memoriant-docforce-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 8 arquivos e nenhuma linguagem de código em bytes, ou seja, nenhum arquivo executável ou de biblioteca — `README.md` · `README`
✓ Contém apenas instruções de contribuição/governança em texto — `AGENTS.md` · `AGENTS.md`
✗ É empacotado como plugin do Claude Code (manifest de plugin), não como código Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Também é empacotado como extensão Gemini, reforçando que é só declaração para outras plataformas — `gemini-extension.json` · `gemini-extension.json`
✗ Define um agente apenas como documento Markdown (prompt/descrição), sem implementação — `agents/docforce-agent.md` · `docforce-agent.md`
✗ O único 'skill' é um SKILL.md (texto de instrução), sem lógica que monitora drift de documentação — `skills/doc-drift-monitor/SKILL.md` · `SKILL.md`

### nathanmaine/memoriant-env-bootstrap-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 8 arquivos, todos .md ou .json, com zero bytes de código em qualquer linguagem — `README.md` · `SKILL.md`
✓ Não há arquivo de código central; o resumo declara explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `SKILL.md`
✓ Definição de agente apenas como markdown, sem lógica implementada — `agents/env-bootstrap-agent.md` · `env-bootstrap-agent`
✗ Conteúdo é um pacote de skill de bootstrap de ambiente (documentação de skill, não implementação) — `skills/env-bootstrap/SKILL.md` · `SKILL.md`
✗ Manifests de empacotamento para plugins Claude e extensão Gemini, sem código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT presente, mas sem código licenciável utilizável — `LICENSE` · `LICENSE`

### nathanmaine/memoriant-eval-sandbox-skill — descartar

- Código: 31 arquivos, 6 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A CLI `aes` apenas carrega um cenário, chama simulate_run e grava artefatos; não há execução real de agente ou modelo — `src/aes/cli.py` · `simulate_run`
✓ O runner gera eventos com ações fixas 'doer: completed goal' e 'judge: approved' para cada passo, com score success=true e reason 'deterministic stub' — `src/aes/runner.py` · `simulate_run`
✓ O registro de execução é um dataclass simples com run_id, steps, outputs e success, sem mecanismo de avaliação — `src/aes/models.py` · `RunRecord`
✓ A evidência é apenas um JSONL appendado com run_id, summary e outputs, sem assinatura, verificação ou vínculo com execução real — `src/aes/evidence.py` · `write_run_artifacts`
✓ O loader aceita YAML/JSON de cenário com papéis e passos (id/goal), sem lógica de avaliação — `src/aes/loader.py` · `load_scenario`
✗ O repositório é um plugin de skill/pacote de marketing (.claude-plugin, gemini-extension, imagens de cenário) e não biblioteca de avaliação funcional — `.claude-plugin/plugin.json` · `plugin.json`

### nathanmaine/memoriant-governance-compiler-skill — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14 (governança no laço do agente) e 32.8 (política declarativa em politicas.toml) já cobrem o tema; as skills aqui são só texto

✓ A árvore contém apenas arquivos de documentação e manifestos (13 arquivos, 0 KB de código, nenhuma linguagem detectada) — `README.md` · `—`
✓ O conteúdo central são definições de skills em Markdown, não implementação executável — `skills/compile-policy/SKILL.md` · `—`
✓ Há skills de 'compile-policy', 'detect-conflicts', 'generate-audit', 'trace-compliance' e 'analyze-graph', todas só em Markdown — `skills/detect-conflicts/SKILL.md` · `—`
✓ Agentes definidos como prompts em Markdown, sem código que os execute — `agents/policy-compiler-agent.md` · `—`
✗ Manifestos de empacotamento para plugins de assistente (Claude/Gemini), sem lógica de compilação de política — `gemini-extension.json` · `—`
✗ Não há trecho de código central; a seção 'trechos dos arquivos centrais' está vazia — `AGENTS.md` · `—`
✗ Licença MIT presente, mas não há licença aplicável a código inexistente — `LICENSE` · `—`

### nathanmaine/memoriant-llm-gateway-skill — descartar

- Código: 36 arquivos, 51 KB; linguagens: py 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de livro de evidências com hash encadeado já está nos itens 14.4/14.10 e os recibos HMAC por execução no 35.1, com implementação Rust própria planejada; o resto é gateway mínimo sem nada além do que o zylos-gateway já faz.
- Já no plano: 14.4, 14.5, 14.10, 35.1

✓ Endpoint único /v1/chat que valida pedido, avalia política (ALLOW/DENY/REQUIRE_APPROVAL), resolve alias, aplica rate limit e registra auditoria — `src/src/app.py` · `chat`
✓ Trilha de auditoria append-only em JSONL com cadeia de hashes SHA-256 (previous_hash/chain_hash) e retomada do último hash do arquivo — `src/src/audit.py` · `AuditTrail`
✓ Verificação de integridade da cadeia com cálculo de raiz de Merkle sobre os chain_hash — `src/src/audit.py` · `verify_chain`
✓ Motor de conformidade que mapeia entradas de auditoria para controles SOC 2 (CC6.1 etc.) e HIPAA 164.312 e gera pacotes de evidência JSON — `src/src/compliance.py` · `generate_evidence_package`
✓ Roteador que resolve alias de modelo para provedor/modelo a partir da configuração, sem lógica de seleção inteligente — `src/src/router.py` · `resolve_route`
✓ Rate limiter em memória de janela fixa por client_id (o próprio docstring diz 'suitable for a prototype only') — `src/src/limiter.py` · `RateLimiter`
✓ Autenticação por chave de API comparando hash SHA-256 com hmac.compare_digest; chaves só como hash no config — `src/src/auth.py` · `validate_api_key`

### nathanmaine/memoriant-marketplace — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém só 4 arquivos, todos documentação ou manifesto, sem qualquer código em linguagem alguma (bytes de código: nenhuma) — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Repositório é um marketplace de plugins do Claude, não um projeto Rust de memória/RAG — `README.md` · `README.md`
✗ Não há Cargo.toml, crates ou arquivos .rs na árvore — `CONTRIBUTING.md` · `CONTRIBUTING.md`
✗ Licença do repositório é MIT — `LICENSE` · `LICENSE`

### nathanmaine/memoriant-mcp-data-skill — descartar

- Código: 21 arquivos, 2 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O dispatcher de ferramentas é um if/else simples e o próprio docstring diz que evita escolher uma biblioteca MCP real, cabendo ao usuário 'adaptar depois' — `src/src/server.py` · `handle_tool_call`
✓ A função main é um placeholder que só imprime mensagens, sem registrar ferramentas em nenhum runtime MCP — `src/src/server.py` · `main`
✓ A busca de cliente do CRM retorna um registro fixo com nome 'Example Customer' e mrr 1234.56, sem nenhuma fonte de dados — `src/src/tools/crm.py` · `get_customer`
✓ A listagem de tickets retorna duas entradas hard-coded (T1 open, T2 closed) sem acesso a banco — `src/src/tools/tickets.py` · `list_tickets`
✓ O módulo de banco legado existe como terceira ferramenta do dispatcher (legacy_db.lookup), também sem lógica real de conexão no trecho — `src/src/server.py` · `legacy_db`
✗ O pacote é distribuído como plugin/skill de agentes (agentes em Markdown e quatro SKILL.md), não como biblioteca executável — `agents/data-query-agent.md` · `data-query-agent`

### nathanmaine/memoriant-ops-bot-skill — descartar

- Código: 597 arquivos, 150 KB; linguagens: py 236 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, não Rust, e as áreas que toca (daemon/supervisor, webhooks, sandbox Docker, acesso por Tailscale) já têm fases próprias no plano com implementação nativa. A 'memória' não é RAG de verdade, apenas arquivos de prompt.
- Já no plano: não (como RAG/memória); os mecanismos adjacentes já são cobertos por F20 (daemon/supervisor), F21.2 (webhook), F17.2 (Docker) e F22 (memória semântica real)

✓ Orquestrador central que roteia mensagens para CLIs externas (claude, codex, gemini) com sessões, cron e webhooks, tudo em Python — `src/memoriant_ops_bot/orchestrator/core.py` · `Orchestrator`
✓ Servidor WebSocket com criptografia E2E (nonce+ciphertext), autenticação por token e endpoints /health, /files, /upload — `src/memoriant_ops_bot/api/server.py` · `ApiServer`
✓ Frontend Telegram com aiogram 3.x, middleware de autorização por allowed_user_ids e despacho sequencial — `src/memoriant_ops_bot/messenger/telegram/app.py` · `TelegramBot`
✓ Servidor de webhooks de entrada com rate limit e validação HMAC por hook — `src/memoriant_ops_bot/webhook/server.py` · `WebhookServer`
✓ Supervisão de ciclo de vida do bot com pidlock, zombie guard e encerramento por sinal — `src/memoriant_ops_bot/__main__.py` · `run_bot`
✓ Configuração de sandbox via Docker opcional para os CLIs (image_name, mounts) — `src/memoriant_ops_bot/config.py` · `DockerConfig`
✗ A memória do agente é apenas MAINMEMORY.md e arquivos RULES.md injetados como lembretes no prompt, sem embeddings nem índice vetorial — `src/memoriant_ops_bot/_home_defaults/workspace/memory_system/MAINMEMORY.md` · `MAINMEMORY_REMINDER`

### nathanmaine/memoriant-patent-platform — descartar

- Código: 199 arquivos, 50 KB; linguagens: py 71 arq., tsx 16 arq., ts 6 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local, embeddings ONNX, busca híbrida) e 34.20 (memória em três camadas) já cobrem o que haveria de RAG/memória aproveitável

✓ Pipeline orquestrado com estágios descrever→buscar→analisar→rascunho→revisar→exportar, com reentrada por resume_from e portão de prior art — `core/pipeline.py` · `PatentPipeline`
✓ Base abstrata de módulos de análise que retornam AnalysisResult com severidade e status (clear/caution/conflict) — `core/analysis/base.py` · `AnalysisModule`
✓ Análise de definitude de reivindicações via LLM com prompt de sistema e parser de resposta em linhas chave:valor — `core/analysis/claims.py` · `ClaimsAnalyzer`
✓ Teste Alice/Mayo de elegibilidade (35 USC 101) implementado como módulo de análise — `core/analysis/eligibility.py` · `EligibilityAnalyzer`
✓ Estatísticas de examinadores via API PatentsView (httpx) com agregação por examiner_id — `core/analysis/examiner_stats.py` · `get_examiner_stats`
✓ API FastAPI com middlewares de auth, correlação e rate limit e envelope de erro padronizado — `api/main.py` · `AuthMiddleware`
✓ Front-end React com rotas protegidas e banner de disclaimer jurídico; nada em Rust — `web/src/App.tsx` · `RequireAuth`
✗ Camada de embedding com chunker e provedores Ollama/OpenAI sobre storage Qdrant/SQLite — `core/embedding/chunker.py` · `chunker`

### nathanmaine/memoriant-patent-skills — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código (bytes de código: nenhuma); são só .md, .json e templates de issue — `README.md` · `memoriant-patent-skills`
✓ Skills declarativas do Claude Code para busca, rascunho, revisão e pipeline de patentes, sem implementação — `skills/patent-pipeline/SKILL.md` · `patent-pipeline`
✗ Define agentes declarativos de patentes (redator, ilustrador, revisor, buscador de arte prévia) apenas em Markdown — `agents/patent-drafter.md` · `patent-drafter`
✗ Arquivos de exemplo são documentos de amostra (resultados de busca, rascunhos, achados de revisão), não código — `examples/sample-search-results.md` · `sample-search-results`
✗ Manifesto de distribuição para o marketplace de plugins do Claude Code — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de extensão para o Gemini CLI, reforçando que o pacote é de instruções/agentes, não de código — `gemini-extension.json` · `gemini-extension`
✗ Licença MIT no arquivo LICENSE — `LICENSE` · `LICENSE`

### nathanmaine/memoriant-perf-test-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código (bytes de código: nenhum); só markdown e JSON de manifesto — `README.md` · `README`
✗ Estrutura de plugin do Claude Code com manifesto em .claude-plugin, sem lógica implementada — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill descrita apenas em markdown de instruções, sem script ou código que meça desempenho — `skills/perf-test/SKILL.md` · `SKILL.md`
✗ Agente definido só como prompt em markdown (perf-test-planner), sem implementação — `agents/perf-test-planner.md` · `perf-test-planner.md`
✗ Manifesto de extensão Gemini ao lado do plugin Claude, também sem código — `gemini-extension.json` · `gemini-extension.json`

### nathanmaine/memoriant-screen-recorder-skill — descartar

- Código: 14 arquivos, 29 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de demo que itera sobre uma lista de plugins e chama record.sh para anotar e gravar GIFs — `scripts/demo-all.sh` · `demo-all`
✓ Detecção de gravador de tela por SO (screencapture no macOS, ffmpeg/wf-recorder no Linux) — `scripts/record.sh` · `detect_recorder`
✓ Preflight que testa permissões de Screen Recording e Accessibility do macOS via ffmpeg e osascript — `scripts/record.sh` · `setup_check`
✓ Captura o índice do dispositivo de tela do ffmpeg avfoundation — `scripts/record.sh` · `get_screen_device`
✓ Seletor de janelas que lista janelas visíveis com posição e tamanho via System Events — `scripts/record.sh` · `show_window_table`
✓ Fluxo interativo de gravação com guarda contra gravação em andamento via arquivo de PID — `scripts/record.sh` · `start_recording`
✗ Não há nenhum código Rust, embedding, índice vetorial ou RAG — só 2 scripts shell e markdowns — `skills/screen-recorder/SKILL.md` · `SKILL.md`

### nathanmaine/memoriant-temporal-planner-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos de documentação e manifestos de plugin, sem nenhum arquivo de código — `README.md` · `README.md`
✗ A 'skill' temporal-planner é só um arquivo Markdown de instruções, sem implementação — `skills/temporal-planner/SKILL.md` · `SKILL.md`
✗ Definição de agente também é só texto Markdown, sem lógica executável — `agents/temporal-planner-agent.md` · `temporal-planner-agent.md`
✗ Manifesto de plugin do Claude, apenas metadados — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto de extensão Gemini, apenas metadados, sem código — `gemini-extension.json` · `gemini-extension.json`
✗ Linguagens por bytes de código: nenhuma, confirmando ausência total de implementação — `AGENTS.md` · `AGENTS.md`

### nathanmaine/memoriant-test-coverage-skill — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só contém documentação e manifestos; nenhuma linguagem de programação registrada em bytes de código — `README.md` · `semantic-test-coverage`
✓ Agente declarado apenas como prompt em Markdown — `agents/test-coverage-agent.md` · `test-coverage-agent`
✓ Arquivo de diretrizes de agentes, sem implementação — `AGENTS.md` · `AGENTS.md`
✓ Licença MIT, permissiva, mas irrelevante por falta de código aproveitável — `LICENSE` · `MIT`
✗ Definido como plugin do Claude com manifesto de plugin, não como implementação executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill declarada apenas como documento Markdown (instruções, sem código) — `skills/semantic-test-coverage/SKILL.md` · `SKILL.md`
✗ Empacotamento alternativo para o Gemini, também só manifesto — `gemini-extension.json` · `gemini-extension.json`
✗ Documento de segurança sem código associado — `SECURITY.md` · `SECURITY.md`

### ncrohn/claude-tamagotchi — descartar

- Código: 19 arquivos, 26 KB; linguagens: sh 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor do jogo gerencia criatura em JSON com XP, HP, nível, morte por negligência e linhagem — `bin/tamagotchi-engine.sh` · `engine_award_xp`
✓ Cria criatura nova com herança de XP do pai morto — `bin/tamagotchi-engine.sh` · `engine_create_creature_with_inheritance`
✓ Hook PostToolUse conta chamadas de ferramenta e erros da sessão via jq — `hooks/post-tool-use.sh` · `engine_increment_session_errors`
✓ Hook SessionStart aplica decaimento de HP por dias inativo e detecta morte — `hooks/session-start.sh` · `engine_apply_neglect`
✓ Hook Stop dá XP, recupera HP e verifica aposentadoria/ovo/morte no fim da sessão — `hooks/session-stop.sh` · `engine_check_death`
✓ Renderizador escreve linha de status ANSI colorida em display.txt — `bin/tamagotchi-render.sh` · `render`
✓ Contador de turnos via hook UserPromptSubmit — `hooks/user-prompt.sh` · `engine_increment_session_turns`

### nduckmink/arkon — descartar

- Código: 302 arquivos, 129 KB; linguagens: py 128 arq., tsx 102 arq., ts 11 arq., mjs 2 arq., sh 1 arq.; licença detectada: LICENSE: # PolyForm Internal Use License 1.0.0  (modelo: PolyForm Internal Use License 1.0.0 (uso interno apenas; não permite redistribuição))
- Serve ao zylos: Nada diretamente: é Python com pilha de infraestrutura pesada (Postgres, Neo4j, MinIO, Redis) e licença PolyForm Internal Use que restringe redistribuição. No máximo serve como referência conceitual de pipeline map-reduce-verify para sumarização de documentos longos, já coberta pelo fatiamento do F22.4.
- Já no plano: F22 (22.1–22.8 memória semântica local, busca híbrida, reindexação incremental), 27.5 (recursos MCP), F16 (isolamento por tenant, equivalente aos escopos RBAC)

✓ Servidor MCP montado no FastAPI com gate OAuth RFC 9728 e middleware que filtra tools/list por identidade do token bearer — `app/main.py` · `_mcp_oauth_gate_mw`
✓ FastMCP registra tools e recursos e aplica ScopedToolsMiddleware que lê __arkon_requires__ de cada função — `app/mcp/server.py` · `create_mcp_server`
✓ Worker arq em Redis ingere documentos (MinIO → extração por página → outline → contagem de tokens) com portão de aprovação humana acima de 200 mil tokens — `app/worker.py` · `ingest_file_task`
✓ Pipeline MRP (mapper/merger/reducer/verifier/writer) que compila fontes em páginas de wiki LLM em vez de embeddings de chunks — `app/ai/mrp/pipeline.py` · `pipeline`
✓ Tipos neutros provider-agnostic para laços de agente multi-turno com tool calling, convertendo para formatos Anthropic, OpenAI e Gemini — `app/ai/agent_protocol.py` · `ToolCall`
✓ Caminho verbatim que indexa chunks crus sem LLM, pulando o pipeline MRP e o portão de aprovação de tokens — `app/worker.py` · `finalize_verbatim_source`
✓ Verificação de wiki por IA com checagens regex, estruturais, semânticas e de LLM em múltiplos arquivos — `app/services/ai_review/runner.py` · `runner`
✗ Serviços de permissão escopada (RBAC por departamento/projeto) com testes dedicados de middleware e permissões MCP — `tests/mcp_tools/test_permissions.py` · `test_permissions`

### neo23x0/yara-performance-guidelines — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas um README.md; nenhum arquivo de código-fonte em nenhuma linguagem — `README.md` · `README.md`
✗ Relatório de linguagens indica 'nenhuma' (0 bytes de código), confirmando ausência de implementação — `README.md` · `README.md`
✗ Tamanho do repositório é 0 KB de código e não há arquivo de licença — `README.md` · `README.md`
✗ Trechos centrais informam 'nenhum arquivo de código encontrado', ou seja, é só documentação/tutorial — `README.md` · `README.md`
✗ Conteúdo é guideline de performance de YARA (texto educacional), sem mecanismo executável para integrar — `README.md` · `README.md`

### neuml/txtai — descartar

- Código: 682 arquivos, 16 KB; linguagens: py 298 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8), F27 (27.1-27.28), F31, 34.20

✓ Agente executa loop de LLM com ferramentas e memória de sessão via deque, com backend escolhido por fábrica (smolagents ou pydantic-ai), não implementação própria — `src/python/txtai/agent/base.py` · `Agent`
✓ Fábrica de processos de agente apenas delega para backends externos smolagents e PydanticProcess — `src/python/txtai/agent/factory.py` · `ProcessFactory`
✓ Ferramentas de agente empacotam operações básicas (bash, grep, leitura/escrita, busca web, MCP) como wrappers — `src/python/txtai/agent/tool/mcp.py` · `mcp`
✓ Rota FastAPI que executa um agente nomeado com streaming opcional, fina sobre o aplicativo — `src/python/txtai/api/routers/agent.py` · `agent`
✓ Instalação puxa torch, transformers, faiss-cpu e dezenas de extras opcionais (ann, graph, pipeline), índice vetorial embutido em ecossistema Python — `setup.py` · `extras`
✓ Importação do módulo de agente é condicional e cai em placeholder quando as dependências extras não estão presentes — `src/python/txtai/agent/__init__.py` · `Agent`
✓ Prompt do agente renderizado com Jinja2 SandboxedEnvironment, com suporte a ler instruções de arquivo tipo agents.md — `src/python/txtai/agent/base.py` · `instructions`
✗ Repositório é majoritariamente documentação e notebooks de exemplo (85+ ipynb), pouco código de mecanismo próprio além de wrappers — `examples/rag_quickstart.py` · `rag_quickstart`

### neutrally-app/neutrally-claude-plugin — descartar

- Código: 18 arquivos, 24 KB; linguagens: mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável: é um cliente JS de um SaaS de memória, sem implementação local de embeddings, índice ou busca. A única ideia aproveitável — flush periódico com gravação em disco antes da chamada de rede (crash recovery) — já tem equivalente mais forte nos itens de rastro persistente (14.4/14.5) e no item 34.20.
- Já no plano: F22 (22.1-22.8), 34.20, 37.3

✓ Captura trocas de conversa (mensagem do usuário + resumo de ferramentas) em hooks do Claude Code, gravando primeiro em arquivo local para recuperação de queda e depois enviando a uma API remota — `hooks/conversation-capture.mjs` · `flushExchanges`
✓ Resumo curto de cada chamada de ferramenta (Edit, Write, Read, Bash, Glob, Grep) virando metadados de atividade em vez de transcrição — `hooks/conversation-capture.mjs` · `summariseTool`
✓ Após /compact, re-injeta contexto crítico (trabalho recente, decisões, mensagens anteriores) via additionalContext do SessionStart — `hooks/post-compact.mjs` · `fetchMemoryItems`
✓ No início da sessão, recupera trocas pendentes de sessões travadas, reinicia o estado e injeta um resumo de memória (contexto do usuário, notas do projeto, busca semântica) — `hooks/session-start.mjs` · `listPendingSessions`
✓ Estado por sessão em JSON no diretório ~/.neutrally/sessions com buffer de trocas pendentes e troca em andamento — `hooks/lib/session-state.mjs` · `readSessionState`
✓ Cliente HTTP autenticado por Bearer token contra endpoints /api/memory/* e /api/v1/memory do serviço externo, com timeout padrão de 6 s e falhas silenciosas — `hooks/lib/api.mjs` · `fetchSafe`
✓ Credenciais lidas de ~/.neutrally/credentials.json geradas por CLI externa, com base da API configurável — `hooks/lib/credentials.mjs` · `getApiBase`

### nicholasspisak/second-brain — descartar

- Código: 17 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é um pacote de skills/documentação para ferramentas CLI de terceiros; a ideia de wiki em três camadas já é coberta e superada pelo item 34.20 do plano (memória em três camadas).
- Já no plano: 34.20 (memória em três camadas), F22 (memória semântica local), F37.12 (skills)

✓ O único script do repositório cria uma estrutura de diretórios de vault (raw/, wiki/sources/, wiki/entities/, wiki/concepts/, wiki/synthesis/, output/) e dois arquivos Markdown via heredoc — `skills/second-brain/scripts/onboarding.sh` · `mkdir -p`
✓ O script apenas verifica se ferramentas externas de terceiros (summarize, qmd, agent-browser, instaladas via npm) existem no PATH, sem implementar nada delas — `skills/second-brain/scripts/onboarding.sh` · `check_tool`
✓ O resultado do onboarding é um resumo JSON em stdout com status, diretórios e ferramentas detectadas — `skills/second-brain/scripts/onboarding.sh` · `TOOLS_JSON`
✓ O conteúdo de memória é só documentação de skills em Markdown (ingest, lint, query) e esquema de wiki, sem nenhum motor de busca, embeddings ou índice implementado — `skills/second-brain/SKILL.md` · `—`
✓ Há referências a configurações de agentes externos (Claude Code, Codex, Cursor, Gemini) apenas como páginas de documentação — `skills/second-brain/references/agent-configs/claude-code.md` · `—`
✓ O repositório não tem arquivo de licença e o tamanho total de código é de cerca de 2 KB em shell script — `README.md` · `—`
✓ Existe um teste de shell para o onboarding, mas nada de lógica de recuperação semântica para testar — `tests/test_onboarding.sh` · `—`

### nikhilenmudi/comprendo — descartar

- Código: 11 arquivos, 5 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um fluxo de aprovação de plano em JS para Claude Code, sem memória/RAG real e sem componentes Rust reutilizáveis; no máximo a ideia de 'cartão de aprovação no navegador' já é coberta pelo cockpit/approvals do plano.
- Já no plano: sim — aprovação no cockpit (F15.4, F15.8) e interface de cartões (31.5) já cobrem o fluxo de decisão humana

✓ CLI Node que lê um bloco JSON de stdin com regex e um único comando 'review' — `cli.js` · `extractPlan`
✓ Sobe um servidor HTTP local sem dependências e injeta dados numa página HTML, escapando < e > — `cli.js` · `buildServer`
✓ Aguarda uma decisão de aprovação via POST /decision resolvendo uma Promise — `cli.js` · `decisionPromise`
✓ Tenta vincular portas sequenciais (2345..) com fallback para EADDRINUSE — `cli.js` · `tryListen`
✓ Abre o navegador com open/xdg-open via exec e há timeout de 5 minutos que rejeita por segurança — `cli.js` · `openBrowser`
✓ UI de revisão é um único arquivo HTML de browser, não há código de memória/RAG nenhum — `ui.html` · `__COMPRENDO_DATA__`
✗ Distribuído como plugin do Claude Code (marketplace.json) com um SKILL.md; categoria MEMORIA_E_RAG é incompatível com o conteúdo — `skills/comprendo/SKILL.md` · `SKILL`

### nikolasdehor/shieldcode — descartar

- Código: 48 arquivos, 1 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ install.sh copia um arquivo Markdown de skill para ~/.claude/skills/shieldcode, sem compilar nem instalar binário ou biblioteca — `install.sh` · `SKILL_DIR`
✓ install.sh usa apenas mkdir e cp; a 'instalação' é copiar o SKILL.md do skill — `install.sh` · `SKILL_DIR`
✓ uninstall.sh apenas remove o diretório do skill se ele existir — `uninstall.sh` · `SKILL_DIR`
✓ uninstall.sh é um shell script trivial de 203 bytes, sem lógica além do rm -rf — `uninstall.sh` · `SKILL_DIR`
✓ A árvore não contém nenhum arquivo .rs, .py de biblioteca ou módulo implementado; as linguagens somam apenas 2 arquivos shell (~1 KB) — `install.sh` · `SKILL_DIR`
✗ Os 'vulns' e 'frameworks' são páginas de documentação mkdocs, e os examples são pares vulnerable.py/hardened.py estáticos sem trecho de código verificado — `docs/vulns/sql-injection.md` · `SKILL_DIR`

### nisus74/pencil-skill — descartar

- Código: 112 arquivos, 33 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: só a ideia de um linter de skills (validar frontmatter, permissões declaradas e padrões perigosos como curl\|bash) poderia inspirar uma checagem de integridade de skills no F27A/32.9, mas o plano já cobre integridade via SHA-256+OSV e carregamento progressivo de skills no 37.12.
- Já no plano: 32.9, 37.12, 37.2 (parcialmente)

✓ Único código real é um linter Python que valida frontmatter YAML de SKILL.md, exigindo campos name/description e bloco permissions com chaves mcp/shell/filesystem/network — `tools/skill-lint.py` · `check_permissions_block`
✓ Linter detecta padrões perigosos em conteúdo de skill (curl\|bash, base64 -d\|sh, escrita em MEMORY.md/AGENTS.md, caminhos .env e ~/.ssh) — `tools/skill-lint.py` · `check_dangerous_content`
✓ Existe escape de false positive via fence com diretiva de permissão comentada no bloco de código — `tools/skill-lint.py` · `_split_fenced_blocks`
✓ Verifica consistência entre manifests de plugin das plataformas Claude, Cursor e Codex (name/version devem coincidir) — `tools/skill-lint.py` · `check_cross_manifest_consistency`
✓ Testes unitários cobrem o linter: frontmatter inválido, YAML tag python rejeitada, patterns perigosos e manifests divergentes — `tools/test_skill_lint.py` · `DangerousContentTest`
✓ Categoria antiga MEMORIA_E_RAG não se sustenta: não há embeddings, índice vetorial, busca híbrida nem qualquer mecanismo de memória no código — `tools/skill-lint.py` · `Finding`
✗ Repositório é essencialmente documentação de design: 100+ arquivos Markdown sob skills/pencil-design (references, examples, design-system), sem runtime de aplicação — `skills/pencil-design/SKILL.md` · `SKILL.md`

### nlohmann/json — descartar

- Código: 1678 arquivos, 355 KB; linguagens: hpp 85 arq., py 5 arq., cpp 2 arq., swift 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é uma biblioteca C++ header-only de JSON, sem código Rust nem mecanismo de memória/RAG reaproveitável; o zylos já usa serde/sqlite-vec conforme o plano.
- Já no plano: não

✓ Biblioteca header-only em C++ que define o tipo de valor JSON genérico basic_json com serialização via ADL e literais _json/_json_pointer — `include/nlohmann/json.hpp` · `basic_json`
✓ Serializador padrão baseado em ADL para converter tipos C++ de/para JSON — `include/nlohmann/adl_serializer.hpp` · `adl_serializer`
✓ Contêiner binário com subtipo para formatos binários (CBOR, BSON, MessagePack, BJData, UBJSON) — `include/nlohmann/byte_container_with_subtype.hpp` · `byte_container_with_subtype`
✓ Forward declarations do tipo json e ordered_json para compilação rápida — `include/nlohmann/json_fwd.hpp` · `ordered_json`
✓ Gerador de macros NLOHMANN_DEFINE_TYPE_* para serialização declarativa de structs — `tools/macro_builder/main.cpp` · `build_paste_code`
✓ Suporte a build em Swift/Apple via Swift Package Manager — `Package.swift` · `Package`
✓ Nenhum arquivo Rust, nenhum mecanismo de embeddings, índice vetorial, BM25 ou RAG na árvore de 1678 arquivos — `CMakeLists.txt` · `project`

### noatpad/obsidian-banners — descartar

- Código: 73 arquivos, 18 KB; linguagens: ts 32 arq., svelte 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Obsidian que injeta componentes Svelte de banner no editor, com ciclo de vida onload/onunload e registro de comandos — `src/main.ts` · `BannersPlugin`
✓ Cria, atualiza e destrói instâncias do componente Banner em leaves do Obsidian, mantendo um mapa por id de leaf — `src/banner/index.ts` · `createBanner`
✓ Lê e escreve dados de banner no frontmatter YAML das notas, com mapas bidirecionais de chaves e transformadores — `src/bannerData/index.ts` · `extractBannerData`
✓ Define nove comandos do plugin (adicionar/remover banner, ícone, cabeçalho, colar e baixar imagem) — `src/commands/index.ts` · `loadCommands`
✓ Registra extensões do CodeMirror (bannerExtender, bannerField) e reage a layout-change para inserir/remover banners no modo de edição — `src/editing/index.ts` · `loadExtensions`
✓ Post-processador de leitura que decide exibir banner conforme embed interno/popover e configurações — `src/reading/index.ts` · `postprocessor`
✓ Carrega, atualiza e salva configurações do plugin com merge de defaults e migração de versões antigas — `src/settings/index.ts` · `loadSettings`
✓ Barramento de eventos tipado ('setting-change') que registra os handlers de edição e leitura — `src/BannerEvents.ts` · `BannerEvents`

### nodejs/node — descartar

- Código: 57262 arquivos, 285 KB; linguagens: h 6716 arq., c 2534 arq., js 1646 arq., cc 1616 arq., cpp 883 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime Node.js: 'agent' aqui é o pool de conexões HTTP keepAlive com proteção contra envenenamento de socket livre, não agente de IA — `lib/internal/http/agent.js` · `Agent`
✓ Servidor HTTP interno com ServerResponse, parser e canais de diagnóstico, sem RAG nem embeddings — `lib/internal/http/server.js` · `ServerResponse`
✓ Implementação de HTTP/2 sobre binding nghttp2 com sessões e streams — `lib/internal/http2/core.js` · `Http2Session`
✓ Agente de tracing V8/Perfetto com interface de categorias e escritores, não memória semântica — `src/tracing/agent.cc` · `PerfettoTracingAgent`
✓ Sistema de arquivos virtual em memória com camadas montadas sob /vfs e provedores, não repositório vetorial — `lib/internal/vfs/router.js` · `getLayerRoot`
✓ Provider de FS em memória com entradas, symlinks e watchers, não índice RAG — `lib/internal/vfs/providers/memory.js` · `MemoryProvider`
✓ Runner de benchmark interno com reporters JSON/spec e IPC entre processos — `lib/internal/bench_runner/cli.js` · `runBenchmarks`
✓ Repositório inteiro é o runtime Node (57 mil arquivos, C++/JS) — nenhum arquivo de memória, embeddings ou RAG aparece na árvore — `lib/internal/http/agent.js` · `installFreeSocketDataGuard`

### nomic-io/nomic — descartar

- Código: 149 arquivos, 266 KB; linguagens: rs 54 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define o estado da aplicação de uma blockchain com staking, contas NOM, IBC e módulos bitcoin/ethereum/babylon/frost, nada de memória ou RAG — `src/app.rs` · `InnerApp`
✓ Estado e lógica de custódia descentralizada de Bitcoin: fila de headers, outpoints processados, checkpoints e contas de nBTC — `src/bitcoin/mod.rs` · `CheckpointQueue`
✓ Módulo de staking de nBTC no Babylon com filas de delegação, unbonding e scripts de assinatura Bitcoin — `src/babylon/mod.rs` · `DelegationQueue`
✓ Máquina de estados Ethereum com light client de consenso, provas de estado e mensagens assinadas por valset para ponte nBTC — `src/ethereum/mod.rs` · `relay_consensus_update`
✓ Coordenação de assinatura threshold FROST sobre secp256k1/taproot com rounds de DKG, não relacionado a agentes — `src/frost/mod.rs` · `FrostGroup`
✓ Cliente de aplicação para nós full via HTTP do Tendermint, sem gateway de modelos nem ferramentas de agente — `src/lib.rs` · `app_client`
✓ Crate WASM para cliente web do protocolo, sem cockpit de agentes — `wasm/src/lib.rs` · `web_client`

### nominexhq/pmm-plugin — descartar

- Código: 44 arquivos, 20 KB; linguagens: sh 5 arq.; licença detectada: LICENSE.md: # PolyForm Noncommercial License 1.0.0  (modelo: PolyForm Noncommercial License 1.0.0)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local), 34.20 (memória em três camadas), 37.2/37.12 (instruções de projeto e skills)

✓ Injeta arquivos de memória Markdown (config, decisões, graph.md) no contexto no início de sessão, com estratégias de carregamento full/tail:N/header/skip — `hooks/scripts/session-start.sh` · `emit`
✓ Força uma continuação do agente quando o contador de respostas atinge a cadência de salvamento configurada — `hooks/scripts/should-save.sh` · `CADENCE_MODE`
✓ Bloqueia commits cujo e-mail de autor/committer não seja noreply para evitar vazamento de identidade — `hooks/pre-commit-identity-check.sh` · `ERRORS`
✓ Cria symlinks de skills locais para .claude/skills/ de um projeto, com opções --force e relatório — `scripts/init-local.sh` · `SKILLS`
✓ Transforma SKILL.md de plugin em variante local via awk, renomeando e injetando frases-gatilho — `scripts/transform.sh` · `get_triggers`
✓ Memória 'vetorial' e grafo são apenas arquivos Markdown estáticos, sem embeddings nem índice real — `hooks/scripts/session-start.sh` · `TIER2_LOADED`
✓ Memória agents.md opcional para repositórios com coordenador, emitida sempre em inteiro — `hooks/scripts/session-start.sh` · `agents.md`

### nothings/stb — descartar

- Código: 480 arquivos, 195 KB; linguagens: h 26 arq., c 11 arq.; licença detectada: MIT (modelo: MIT ou domínio público (dupla licença, à escolha))
- Serve ao zylos: nada
- Já no plano: não

✓ Lexer C-like embutido para linguagens pequenas, configurável por macros e com tokens CLEX_* — `stb_c_lexer.h` · `stb_c_lexer_get_token`
✓ Componentes conexos em grades 2D com atualização incremental e consulta de alcançabilidade — `stb_connected_components.h` · `stbcc_query_grid_node_connection`
✓ Divisão/módulo de inteiros com sinal em três variantes (trunc, floor, eucl) sobre div() da stdlib — `stb_divide.h` · `stb_div_floor`
✓ Arrays dinâmicos e hash maps em C via macros (arrput, hmget, shput) com hash SipHash opcional — `stb_ds.h` · `stbds_hash_string`
✓ Compressor de blocos DXT1/DXT5/BC4/BC5 para texturas de GPU — `stb_dxt.h` · `stb_compress_dxt_block`
✓ Fonte bitmap ASCII que gera quads para render 3D, sem texturas — `stb_easy_font.h` · `stb_easy_font_print`
✗ Infraestrutura de testes e fuzzing para os decodificadores de imagem e áudio, com seeds OGG e pngsuite — `tests/ossfuzz.sh` · `image_test`

### obra/double-shot-latte — descartar

- Código: 76 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código de linguagem (bytes de código: nenhuma); a árvore é só hooks shell, JSON e Markdown — `README.md` · `README.md`
✗ Plugin do Claude Code definido por manifest, não por biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks são scripts shell/cmd, não código Rust ou mecanismo estruturado — `hooks/hooks.json` · `hooks.json`
✗ Script de continuação via juiz chamado pelo hook do Claude — `hooks/claude-judge-continuation` · `claude-judge-continuation`
✗ Avaliações são 65 cenários JSON descrevendo situações de aprovação/continuação, sem implementação — `test/evals/run-evals.sh` · `run-evals.sh`
✗ Cenário típico é apenas um arquivo JSON de caso de teste textual — `test/evals/scenarios/01-plan-presentation-asking-approval.json` · `01-plan-presentation-asking-approval.json`
✗ Scripts de teste de ambiente de trabalho, não de memória/RAG — `test/test-working-directory.sh` · `test-working-directory.sh`

### obsidianmd/jsoncanvas — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo a spec/1.0.md serve como referência textual caso o zylos um dia leia/abra arquivos .canvas, o que não consta no plano.
- Já no plano: não

✓ A árvore contém apenas arquivos de site estático Jekyll (Gemfile, _config.yml, layouts) e Markdown, sem nenhum diretório de código-fonte com testes ou manifesto de pacote — `readme.md` · `JSON Canvas`
✓ Um arquivo de exemplo do formato (.canvas) acompanha o repositório, sem parser ou validador que o leia — `sample.canvas` · `nodes`
✓ O único JavaScript presente é script do site de documentação, não biblioteca do formato — `assets/canvas.js` · `canvas`
✓ A página de aplicações lista softwares de terceiros que implementam o formato, em vez de implementar — `docs/apps.md` · `apps`
✓ O resumo reporta zero bytes de código em qualquer linguagem e nenhum trecho de código central encontrado — `LICENSE` · `MIT License`
✗ A especificação do formato é texto descritivo em Markdown, não implementação executável — `spec/1.0.md` · `Canvas File Extension`

### omkamal/pypict-claude-skill — descartar

- Código: 27 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O script se declara explicitamente placeholder, sem implementação completa: "This is a placeholder/example script. Full implementation coming soon!" — `scripts/pict_helper.py` · `generate_model`
✓ `generate_model` só monta linhas de texto (parâmetros e constraints) a partir do JSON; não chama a engine PICT — a execução real do `pict` fica a cargo do usuário no exemplo de uso — `scripts/pict_helper.py` · `generate_model`
✓ `format_output` apenas converte uma saída TSV do PICT em tabela Markdown, com parsing de strings simples — `scripts/pict_helper.py` · `format_output`
✓ `parse_output` só faz split de linhas TSV em dicionários, sem qualquer lógica de domínio de testes — `scripts/pict_helper.py` · `parse_output`
✓ Não há teste automatizado do helper: o CI (`.github/workflows/ci.yml`) existe, mas o único código Python é esse script de 5,6 KB sem testes no repositório — `scripts/pict_helper.py` · `main`
✗ O pacote é um skill de documentação de design de testes PICT, não biblioteca: nada em Python implementa geração de casos de teste combinatórios — `SKILL.md` · `parse_output`
✗ Manifesto de plugin Claude, sem qualquer código — `.claude-plugin/plugin.json` · `generate_model`

### onome-aj/security-sweep-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém 7 arquivos, todos docs/configuração (json, md, LICENSE, package.json), sem linguagem de programação alguma — `README.md` · `security-sweep`
✓ Padrões de segurança descritos em markdown, sem código que os detecte — `skills/security-sweep/patterns.md` · `patterns`
✗ Plugin de marketplace do Claude definido só por manifesto, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de varredura de segurança é apenas texto de instruções/padrões, sem lógica — `skills/security-sweep/SKILL.md` · `SKILL`
✗ Nenhum arquivo de código (bytes de código: nenhuma) e tamanho 0 KB — `package.json` · `package.json`

### openspg/kag — descartar

- Código: 1211 arquivos, 32 KB; linguagens: py 615 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco em código; servem como referência de design: medidor de tokens por execução (conversa com 35.2/F25.2), encadeamento de pipeline de ingestão com checkpoint incremental por chunk (relacionado a 22.8) e índices declarados com custo/descrição. Tudo em Python e dependente do servidor OpenSPG, então só como inspiração.
- Já no plano: 22.8 (reindexação incremental), 35.2 (gasto contabilizado), F22 como um todo (embeddings locais, busca híbrida, fatiamento); a parte de grafo de conhecimento pesado não tem fase, mas foi avaliada como desnecessária

✓ Pipeline de indexação encadeia reader, splitter, extractor, vectorizer e writer com registro por nome e execução paralela por chunk com checkpoint — `kag/builder/default_chain.py` · `DefaultUnstructuredBuilderChain`
✓ Interface abstrata de índices com descrição, custo e esquema, base do registro de índices — `kag/interface/indexer/index.py` · `IndexABC`
✓ Pontes que expõem scanner, reader, componentes, solver e medidor de tokens LLM via configuração JSON para um servidor externo — `kag/bridge/spg_server_bridge.py` · `SPGServerBridge`
✓ Medição de consumo de tokens LLM por task_id, com fábrica de medidores criada/destruída por execução — `kag/bridge/spg_server_bridge.py` · `TokenMeterFactory`
✓ CLI com subcomandos registráveis, incluindo servidor MCP e benchmark, resolvidos via registro — `kag/bin/base.py` · `Command`
✓ CLI principal registra subcomandos fixos como submit_builder_job e run_kag_mcp_server — `kag/bin/kag_cmds.py` · `build_parser`
✓ Gerenciador de índices KAG construído a partir de configuração de LLM e modelo de vetorização — `kag/bridge/spg_server_bridge.py` · `KAGIndexManager`

### openucx/ucx — descartar

- Código: 1757 arquivos, 32 KB; linguagens: h 408 arq., c 326 arq., sh 60 arq., cpp 55 arq., py 38 arq.; licença detectada: LICENSE: Copyright (c) 2014-2015      UT-Battelle, LLC. All rights reserved. Copyright (c) 2014-2020      NVIDIA corporation & af (modelo: BSD-3-Clause / MIT variados (Copyright NVIDIA, UT-Battelle; LICENSE por arquivo))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de comunicação UCP com criação de contexto, worker e endpoint para rede (InfiniBand/shared memory) — `src/tools/info/proto_info.c` · `print_ucp_info`
✓ Gerenciamento de memória registrada para acesso remoto zero-copy (mem map/unmap, rkey) — `bindings/java/src/main/native/memory.cc` · `Java_org_openucx_jucx_ucp_UcpMemory_unmapMemoryNative`
✓ Bindings Python do UCXX com contexto de aplicação async e endpoints — `bindings/ucxx/python/ucxx/ucxx/core.py` · `create_endpoint`
✓ Binding Go sobre a API C do UCP, com handles de memória e workers — `bindings/go/src/ucx/memory.go` · `UcpMemory`
✓ Utilitário de sistema para resolver símbolos de bibliotecas carregadas via dlopen/dlsym — `src/ucs/sys/lib.c` · `ucs_sys_lib_dlsym`
✓ Mock de InfiniBand (ibmock) para testes, com estruturas de lista e array — `contrib/ibmock/lib.h` · `array_append`
✗ Nenhum arquivo de embeddings, índice vetorial, RAG ou memória semântica na árvore; 'memória' aqui é memória de GPU/host para RDMA — `LICENSE` · `ucp_mem_map`

### orium/archery — descartar

- Código: 36 arquivos, 51 KB; linguagens: rs 16 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: no máximo seria uma dependência opcional se o zylos um dia quiser estruturas de dados com Rc/Arc parametrizável, o que o plano não pede.
- Já no plano: não

✓ Crate no_std que define um ponteiro de referência compartilhada com o tipo de ponteiro (Rc/Arc/triomphe) como parâmetro de tipo — `src/lib.rs` · `SharedPointer`
✓ Trait unsafe que serve como construtor de tipos para ponteiros com contagem de referências, com operações new, deref, try_unwrap e drop — `src/shared_pointer/kind/mod.rs` · `SharedPointerKind`
✓ Implementação do kind para Arc do std usando ponteiro apagado de tipo via Arc::into_raw/Arc::from_raw — `src/shared_pointer/kind/arc/mod.rs` · `ArcK`
✓ Implementação do kind opcional para triomphe::Arc, atrás da feature triomphe — `src/shared_pointer/kind/arct/mod.rs` · `ArcTK`
✓ Implementação do kind para Rc single-thread — `src/shared_pointer/kind/rc/mod.rs` · `RcK`
✓ Armazenamento central de ponteiro bruto com apagamento de tipo (*const ()) e primitiva map_owned com guard RAII de write-back e segurança contra pânico — `src/shared_pointer/kind/erased_ptr.rs` · `ErasedPtr`
✓ Testes estáticos com static_assertions garantindo Send/Sync corretos conforme o kind (RcK não é Send/Sync; ArcK herda de T) — `src/shared_pointer/test.rs` · `assert_not_impl_any`
✓ Benchmarks comparando SharedPointer com Rc/Arc do std e variantes — `benches/archery_shared_pointer_arc.rs` · `SharedPointer`

### orium/rpds — descartar

- Código: 58 arquivos, 99 KB; linguagens: rs 40 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente; no máximo seria dependência externa opcional se algum dia o zylos quiser snapshots imutáveis baratos de coleções em memória (ex.: histórico de rastro versionável), o que o plano já resolve com SQLite e user_version.
- Já no plano: não (e não precisa: F22 usa sqlite-vec/FTS5; 34.20 memória em três camadas também não pede estruturas persistentes)

✓ Oferece oito estruturas de dados persistentes com structural sharing: List, Vector, Stack, Queue, HashTrieMap, HashTrieSet, RedBlackTreeMap e RedBlackTreeSet — `src/lib.rs` · `HashTrieMap`
✓ Implementa lista funcional com cons/nil e métodos mutáveis mais rápidos (push_front_mut, drop_first_mut) — `src/list/mod.rs` · `push_front_mut`
✓ Queue persistente implementada como duas listas (in_list/out_list) com dequeue amortizado O(1) — `src/queue/mod.rs` · `dequeue_mut`
✓ Vector persistente via bitmapped vector trie com operações get/set/push_back em O(log n) — `src/vector/mod.rs` · `push_back_mut`
✓ Mapa com hash array mapped trie, com variantes thread-safe (Sync) via Arc e suporte opcional a rayon — `src/map/hash_trie_map/mod.rs` · `HashTrieMapSync`
✓ Parametriza o tipo de ponteiro de contagem de referência (Rc/Arc) via crate archery, com suporte a no_std — `src/utils/mod.rs` · `SharedPointer`
✓ Serialização opcional via feature serde nos tipos persistentes — `src/stack/mod.rs` · `Deserialize`
✓ Benchmarks próprios comparando contra coleções da std (BTreeMap, HashMap, Vec, VecDeque) — `benches/rpds_hash_trie_map.rs` · `rpds_hash_trie_map`

### ossf/fuzz-introspector — descartar

- Código: 657 arquivos, 46 KB; linguagens: py 102 arq., java 68 arq., sh 13 arq., rs 4 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 26.2 (fuzzing com cargo fuzz) e 13.x de CI já cobrem a parte de qualidade/fuzzing; nada da categoria MEMORIA_E_RAG

✓ CLI em Python com subcomandos light/full/report/correlate/diff para gerar relatórios de análise de fuzzing — `src/fuzz_introspector/cli.py` · `get_cmdline_parser`
✓ Roteia análise de código-fonte por linguagem (c, cpp, go, jvm, rust) retornando um módulo de código-fonte — `src/fuzz_introspector/frontends/core.py` · `analyse_source_file`
✓ Gera call graph de Python via PyCG e converte em dados de calltree/fuzzing — `frontends/python/main.py` · `CallGraphGenerator`
✓ Frontend Java que gera call graph via Soot a partir de jar files — `frontends/java/src/main/java/ossf/fuzz/introspector/soot/CallGraphGenerator.java` · `CallGraphGenerator`
✓ Analisador Rust dedicado que produz call tree e YAML de funções para o introspector — `frontends/rust/rust_function_analyser/src/call_tree.rs` · `call_tree`
✓ Converte call graph estendido em dicionário com functionName, CyclomaticComplexity, functionUses e functionDepth — `frontends/python/main.py` · `convert_cg_to_introspector_data`
✓ Analisadores de relatório como optimal targets, sink coverage e driver synthesizer para fuzzing — `src/fuzz_introspector/analyses/optimal_targets.py` · `OptimalTargets`
✓ Ferramenta que extrai handlers de IOCTL de drivers de kernel do Linux para gerar descrições syzkaller — `tools/syz-introspector/src/main.py` · `extract_ioctls_in_driver`

### nicholasgasior/claude-mem — indisponível

repositório inexistente ou privado
