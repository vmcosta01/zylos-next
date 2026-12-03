# Catálogo — lote 048

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 43 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [hammermei/poor-claude](https://github.com/hammermei/poor-claude) | garimpar | Daemon de sessões de Claude Code com hooks, roteamento MCP e registro de sessões é Python (não Rust) e envolve Claude Code como processo externo, mas os mecanismos de daemon, hooks e policy de ferramentas são concretos e reaproveitáveis como referência para itens do plano que já existem parcialmente (F20, 27.9). |
| 2 | [hawkw/sharded-slab](https://github.com/hawkw/sharded-slab) | garimpar | Crate real e maduro de slab/pool concorrente sem locks, mas é infraestrutura genérica de memória que não se encaixa na categoria MEMORIA_E_RAG nem em mecanismo concreto do plano do zylos |
| 3 | [hyperlynq/synaptic](https://github.com/hyperlynq/synaptic) | garimpar | Memória local real para agentes (SQLite+FTS5, embeddings ONNX, dedup, co-changes de git, checkpoints) em TypeScript/MCP — código concreto e testado, mas na stack errada (não Rust) e muito coberto pelo plano. |
| 4 | [ice-ice-bear/log-blog](https://github.com/ice-ice-bear/log-blog) | garimpar | Python fora da linguagem do zylos e sem RAG de fato (é um gerador de devlog), mas tem mecanismos concretos de ingestão não cobertos pelo plano: leitura do histórico do Chrome, parsing de exports de conversas de IA e extração estruturada de páginas |
| 5 | [infiniflow/ragflow](https://github.com/infiniflow/ragflow) | garimpar | Código Go real e denso de memória/RAG agêntica (tipos de memória por bit-flag, política de esquecimento, contabilidade de retrieval por turno) que pode informar a F22 e o item 34.20, embora o núcleo RAG do zylos já esteja coberto. |
| 6 | [jinho-von-choi/memento-mcp](https://github.com/jinho-von-choi/memento-mcp) | garimpar | Servidor de memória para agentes maduro e bem engenhado, mas em JavaScript/Node com Postgres/Redis e licença AGPL; mecanismos de ranking, recall híbrido e governança valem leitura, não assimilação direta. |
| 7 | [guillaumegomez/sysinfo](https://github.com/guillaumegomez/sysinfo) | descartar | Biblioteca madura de métricas de sistema por SO, sem qualquer mecanismo de memória/RAG; no máximo uma dependência utilitária para coletar métricas, não um gabarito a garimpar. |
| 8 | [haddock-development/claude-reflect-system](https://github.com/haddock-development/claude-reflect-system) | descartar | Código Python real, mas todo o mecanismo depende do ecossistema Claude Code (~/.claude, SKILL.md, transcript.jsonl, hooks de Stop) e as ideias centrais (aprender do rastro, memória em camadas com promoção) já estão cobertas pelo plano em Rust. |
| 9 | [harfbuzz/harfbuzz](https://github.com/harfbuzz/harfbuzz) | descartar | HarfBuzz é um motor de modelagem de texto/fontes em C++, sem qualquer relação com memória ou RAG; a categoria antiga estava errada. |
| 10 | [hazyhaar/claude-vault](https://github.com/hazyhaar/claude-vault) | descartar | Analytics de sessões do Claude Code em Go com MCP stdio — mecanismo concreto, mas específico do formato JSONL do Claude Code e já coberto pelo plano |
| 11 | [herrhelms/cognito-plugin](https://github.com/herrhelms/cognito-plugin) | descartar | Não há código real: nenhum byte de código, apenas markdown, JSON de manifest e scripts shell sem trechos; é um plugin de prompts/skills para Claude Code, não um mecanismo de memória/RAG reaproveitável em Rust. |
| 12 | [heyputer/puter](https://github.com/heyputer/puter) | descartar | É um sistema operacional em nuvem multiusuário (TypeScript/Express) com gateway de IA para aplicativos de terceiros, não tem memória/RAG; AGPL e pilha JS da web não servem ao zylos. |
| 13 | [https-deeplearning-ai/ragchatbot-codebase](https://github.com/https-deeplearning-ai/ragchatbot-codebase) | descartar | Tutorial de RAG em Python (ChromaDB + Anthropic) de curso educacional, genérico e coberto pelo plano; licença ausente impede reaproveitamento. |
| 14 | [huggingface/xet-core](https://github.com/huggingface/xet-core) | descartar | É um cliente de armazenamento CAS/dedup de arquivos grandes (protocolo Xet, git LFS, bindings PyO3/WASM) — nada de memória/RAG nem de mecanismo reaproveitável para agentes de IA. |
| 15 | [hydra-db/open-glean](https://github.com/hydra-db/open-glean) | descartar | App web Next.js/TypeScript de chat com memória sobre Hydra DB; sem código Rust e os mecanismos de RAG/citação/gasto já são cobertos (ou superados) pelas fases F22, F16, F35 do plano do zylos. |
| 16 | [ideo/rubber-duck](https://github.com/ideo/rubber-duck) | descartar | Projeto de hardware (pato de borracha com ESP32/Teensy, firmware C, áudio, servo, relay Python para impressoras Bambu e plugins de hooks shell para Claude/Gemini/Codex); nada de memória/RAG em Rust nem mecanismo aplicável ao zylos. |
| 17 | [ilyagorsky/memory-toolkit](https://github.com/ilyagorsky/memory-toolkit) | descartar | Plugin JavaScript acoplado aos hooks do Claude Code (SessionStart/PreCompact/PostToolUse) com memória em arquivos Markdown e busca por substring; nada é Rust nem reaproveitável diretamente, e o plano já cobre memória melhor (F22, 34.20, 32.6). |
| 18 | [imadattar/kaizen](https://github.com/imadattar/kaizen) | descartar | Não é memória/RAG nem código Rust: é um plugin de prompts/checklists em Markdown para Claude Code, com um único script shell de log de uso; nada mecanicamente reaproveitável para o zylos. |
| 19 | [inertialai/claude-plugin](https://github.com/inertialai/claude-plugin) | descartar | Cliente MCP em Python fino para a API de embeddings paga da InertialAI (chave no keychain do SO, armazenamento SQLite local, matemática de vetores ingênua) — a cobertura do F22 no plano (embeddings locais ONNX + sqlite-vec + busca híbrida) já supera isso em escopo e a dependência de um serviço externo o torna inadequado. |
| 20 | [inkeep/open-knowledge](https://github.com/inkeep/open-knowledge) | descartar | É um app de base de conhecimento local (editor React/TS com CRDT e MCP/ACP), não um motor de memória/RAG: embeddings são só configuração/credencial, licença GPL é incompatível e quase tudo já está coberto pelo plano. |
| 21 | [intel/neural-compressor](https://github.com/intel/neural-compressor) | descartar | Biblioteca Python de quantização/compressão de modelos (PT/JAX) sem qualquer relação com memória/RAG ou agentes em Rust; nada reaproveitável para o zylos. |
| 22 | [ironyjk/investment-framework](https://github.com/ironyjk/investment-framework) | descartar | Repositório sem nenhum código: são só documentos Markdown (skills de investimento em .claude-plugin), sem qualquer mecanismo de memória/RAG ou Rust. |
| 23 | [ironyjk/real-estate-framework](https://github.com/ironyjk/real-estate-framework) | descartar | Não há código real: 0 bytes de código, apenas SKILL.md, documentos de referência e prompts de domínio imobiliário, sem mecanismo reaproveitável para o zylos. |
| 24 | [is908/claude-lark-plugin](https://github.com/is908/claude-lark-plugin) | descartar | Plugin TypeScript para canal Feishu/Lark do Claude Code; não é memória/RAG e mecanismos úteis (log de auditoria, rotação de log, travas de instância única, dedup de memória) já são cobertos pelo plano do zylos em Rust. |
| 25 | [it-yun/seanwiki-releases](https://github.com/it-yun/seanwiki-releases) | descartar | Repositório sem código de memória/RAG: é só um script de verificação de releases (SHA-256 + assinatura ed25519) para um app de wiki, nada que o zylos aproveite. |
| 26 | [itaxh1/taskpilot](https://github.com/itaxh1/taskpilot) | descartar | API FastAPI de lista de tarefas em memória (~17 KB, 1 arquivo Python) que manda prompt em texto livre ao Ollama e faz parse de JSON com regex; nada de memória/RAG real e nada reaproveitável para o zylos. |
| 27 | [ivannovosad/codehog](https://github.com/ivannovosad/codehog) | descartar | Não há nenhum código real: 6 arquivos, todos JSON de marketplace de plugin Claude, README/PRIVACY e um SKILL.md em Markdown. |
| 28 | [jaan-mustafa/10x-team](https://github.com/jaan-mustafa/10x-team) | descartar | Não há código real: é só um pacote de arquivos Markdown (skills/prompts) para plugins de agente, sem nenhum byte de código ou mecanismo executável. |
| 29 | [jakozloski/claude-code-gh-dash](https://github.com/jakozloski/claude-code-gh-dash) | descartar | Repositório minúsculo (6 arquivos, ~1 KB) com um único script bash de hook que apenas sugere rodar um comando de dashboard após criar PR; nada de memória/RAG nem código Rust reaproveitável. |
| 30 | [jakubkrehel/make-interfaces-feel-better](https://github.com/jakubkrehel/make-interfaces-feel-better) | descartar | Não há nenhum código: o repositório é só documentação/skills de design de UI (Markdown e YAML), sem mecanismo executável aproveitável. |
| 31 | [jerrymwolf/scriptorium-cowork](https://github.com/jerrymwolf/scriptorium-cowork) | descartar | Plugin de skills em Markdown para pesquisa acadêmica no Claude/Cowork, com dois scripts Python auxiliares (verificação de citações e visualizador HTML); não é memória/RAG, não é Rust e nada é reaproveitável ao zylos. |
| 32 | [jesse-merhi/rag-anything-mcp](https://github.com/jesse-merhi/rag-anything-mcp) | descartar | Wrapper Python/MCP fino sobre RAGAnything+LightRAG com dependência total da API OpenAI; não é Rust e o plano já cobre RAG local com ONNX e Multimodal. |
| 33 | [johannesdwicahyo/wokku-plugin](https://github.com/johannesdwicahyo/wokku-plugin) | descartar | É um servidor MCP em Ruby para gerenciar apps/deploy de um PaaS (Wokku); nada de memória/RAG e em linguagem fora da pilha Rust do zylos. |
| 34 | [jonezzyboy/hollow-mode](https://github.com/jonezzyboy/hollow-mode) | descartar | Não há nenhum código real: 0 bytes de código, só um SKILL.md em Markdown e metadados de plugin do Claude Code, sem mecanismo executável. |
| 35 | [jorgsowa/claude-php-lsp-plugin](https://github.com/jorgsowa/claude-php-lsp-plugin) | descartar | Não há código algum: só arquivos JSON de configuração de plugin do Claude, CLAUDE.md e README, sem bytes de código em nenhuma linguagem. |
| 36 | [joseairosa/recall](https://github.com/joseairosa/recall) | descartar | Servidor MCP de memória em TypeScript com backend Redis/Valkey e SaaS multi-tenant (Stripe/Firebase), área já coberta pelo plano e em stack errada para o zylos |
| 37 | [joshglazebrook/smart-buffer](https://github.com/joshglazebrook/smart-buffer) | descartar | Biblioteca TypeScript utilitária de leitura/escrita em Buffer do Node.js (inteiros, strings, offsets) sem qualquer relação com memória/RAG nem com os domínios do zylos; é um wrapper maduro do próprio Buffer, trivialmente substituído em Rust por bytes/byteorder. |
| 38 | [jquery/jquery](https://github.com/jquery/jquery) | descartar | jQuery é biblioteca de manipulação de DOM em JavaScript, sem qualquer relação com memória/RAG ou com os agentes de IA do zylos. |
| 39 | [julialang/julia](https://github.com/julialang/julia) | descartar | É a implementação da linguagem Julia (compilador, GC, ABI, aritmética de inteiros de largura arbitrária em C/C++/Rust), sem qualquer mecanismo de memória, embeddings ou RAG aproveitável pelo zylos. |
| 40 | [juliangruber/brace-expansion](https://github.com/juliangruber/brace-expansion) | descartar | Expansor de chaves estilo Bash em TypeScript, sem relação com agentes de IA, memória/RAG ou qualquer mecânica do zylos. |
| 41 | [juliegoulet2/clearspeech-skill-](https://github.com/juliegoulet2/clearspeech-skill-) | descartar | Repositório sem nenhum código real: só arquivos de documentação Markdown (SKILL.md, planos e especificações), 10 arquivos, 0 bytes de código e sem licença. |
| 42 | [jupitexai/statutory-reporting-plugin](https://github.com/jupitexai/statutory-reporting-plugin) | descartar | Não há nenhum código real: 9 arquivos, 0 KB de código, apenas Markdown de skills/comandos e JSON de manifesto — sem função, struct ou mecanismo implementado. |
| 43 | [kalkih/mini-media-player](https://github.com/kalkih/mini-media-player) | descartar | Card de mídia para Home Assistant em Lit/TypeScript, sem qualquer relação com memória/RAG ou com os domínios do zylos. |
| 44 | [karellen/karellen-jdb-mcp](https://github.com/karellen/karellen-jdb-mcp) | descartar | Servidor MCP em Python para depurar Java via JDB: código real e testado, mas domínio (debugger JVM) e linguagem (Python) não servem ao zylos nem cobrem lacuna do plano. |
| 45 | [karellen/karellen-rr-mcp](https://github.com/karellen/karellen-rr-mcp) | descartar | Código real e bem testado, mas é um servidor MCP Python para rr (debug reverso GDB/MI em Linux), sem nada de memória/RAG e com mecanismo que o zylos não aproveitaria em Rust. |
| 46 | [kd-alt20/private-credit-plugin](https://github.com/kd-alt20/private-credit-plugin) | descartar | Não há nenhum código: o repositório é só Markdown (comandos e skills para Claude Plugin de crédito privado), sem bytes de código, sem Rust, e nada de memória/RAG. |
| 47 | [keitashimoda24-maker/slash-commands-jp](https://github.com/keitashimoda24-maker/slash-commands-jp) | descartar | Repositório sem nenhum código (4 arquivos, 0 KB de código): só manifest de plugin Claude, LICENSE, README e um SKILL.md de lista de slash commands; nada de memória/RAG em Rust. |
| 48 | [kenjudy/pdca-framework](https://github.com/kenjudy/pdca-framework) | descartar | É um framework de prompts PDCA empacotado como skill/plugin do Claude Code; o código real são scripts de build, métricas de commit e guardas de CI, sem mecanismo de memória/RAG reaproveitável pelo zylos |
| 49 | [keobu/ai-powered-knowledge-manager](https://github.com/keobu/ai-powered-knowledge-manager) | descartar | RAG em Python (SentenceTransformers/FAISS/Chroma/Streamlit/CustomTkinter) totalmente redundante com a F22 do zylos e sem licença; nada de Rust ou mecanismo novo. |
| 50 | [ke/memoorb](https://github.com/ke/memoorb) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### hammermei/poor-claude — garimpar

- Código: 52 arquivos, 153 KB; linguagens: py 23 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de design para o daemon do F20 (lock de spawn único, state file, /healthz), para os ganchos do laço do agente (37.3) e para a política de permissões nomeadas (37.4), além do wrapper de Claude Code como agente externo (27.9). Não há código Rust nem mecanismo que o plano não cubra; é material de estudo, não de assimilação direta.
- Já no plano: F20 (20.1, 20.6), 37.3, 37.4, 27.9, 34.19

✓ CLI compatível com a interface do Claude Code (flags --permission-mode, --allowed-tools, --resume, stream-json) que fala com um daemon local via HTTP — `poor_claude/cli.py` · `build_parser`
✓ Daemon de controle HTTP com registro de sessões, roteador MCP e gerenciador de processos, com verificação de fingerprint de settings por SHA-256 do conteúdo — `poor_claude/control_server.py` · `ControlState`
✓ Descoberta/spawn de daemon com lock flock, state file atômico (tmp+replace) e verificação de /healthz — `poor_claude/daemon.py` · `start_daemon`
✓ Lança o Claude Code em PTY com drain em thread, injetando system prompt de autorização de canal MCP para contornar recusa de prompt-injection — `poor_claude/launcher.py` · `launch_claude`
✓ Validação de identidade de sessão via hook Stop que compara session_id pedido vs observado — `poor_claude/identity_validation.py` · `validate_session_identity`
✓ Respostas são placeholders (PLACEHOLDER_RESPONSE) e stream_json_lines fabrica eventos de resultado sem custo real, indicando camada de compat sem execução de modelo própria — `poor_claude/compat.py` · `stream_json_lines`
✓ Cliente HTTP JSON mínimo para o daemon local, com tratamento de erro tipado — `poor_claude/http_client.py` · `request_json`
✗ Hooks pretool/posttool/stop/subagent_stop com policy de ferramentas allow/disallow escrita em arquivo lido a cada invocação — `poor_claude/hooks/pretool_hook.py` · `pretool_hook`

### hawkw/sharded-slab — garimpar

- Código: 35 arquivos, 113 KB; linguagens: rs 14 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia servir como estrutura de armazenamento de sessões/execuções ativas ou pool de buffers reutilizáveis no gateway e no daemon quando houver contensão medida por benchmark. Nada disso está desenhado no plano (F22 usa SQLite/sqlite-vec), então seria uma dependência oportunística, não peça do desenho atual.
- Já no plano: não

✓ Implementa um slab concorrente lock-free indexado por usize, com inserção e remoção simultâneas por múltiplas threads sem trava global — `src/lib.rs` · `Slab`
✓ Oferece um pool de objetos que reusa alocações existentes via Clear + Default, reduzindo carga do alocador — `src/pool.rs` · `Pool`
✓ Define trait Clear que limpa dados em lugar preservando a capacidade alocada, com implementações para Vec, String, HashMap, HashSet, Mutex e RwLock — `src/clear.rs` · `Clear`
✓ Usa índices geracionais empacotados nos bits altos para evitar o problema ABA quando slots são reutilizados — `src/lib.rs` · `OwnedEntry`
✓ Páginas mantêm listas locais e remotas de slots livres no estilo mimalloc, evitando sincronização na maioria das alocações — `src/page/mod.rs` · `Shared`
✓ Guardas de referência com contagem adiamem a remoção do slot enquanto existirem acessos pendentes — `src/pool.rs` · `RefMut`
✓ Configuração por constantes associadas (MAX_THREADS, INITIAL_PAGE_SIZE, RESERVED_BITS) com validação de bits por palavra — `src/cfg.rs` · `DefaultConfig`
✗ Testes de concorrência com oom e proptest incluídos na própria árvore (src/tests/loom_pool.rs, properties.rs) — `src/tests/loom_pool.rs` · `loom_pool`

### hyperlynq/synaptic — garimpar

- Código: 122 arquivos, 54 KB; linguagens: ts 58 arq., cjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias concretas para a F22 e a 34.20: dedup de memória por similaridade com limiares por tipo, arquivos que co-mudam via git como sinal de contexto, regras persistentes injetadas por sessão e gancho de pre-commit que grava falhas como memória encadeada. A implementação em si (TypeScript, plugin de Claude Code) não é reaproveitável diretamente no Rust.
- Já no plano: F22 (22.1–22.8) cobre embeddings locais, índice vetorial e busca híbrida; 34.20 cobre memória em três camadas; 37.5/37.12 cobrem checkpoints e skills. Dedup de memória e co-changes de git não estão explicitamente no índice.

✓ Servidor MCP com 14 ferramentas de contexto (save, search híbrida, archive, regras, dna, chain, cochanges) expostas via @modelcontextprotocol/sdk — `src/server.ts` · `createServer`
✓ Busca híbrida semântica + palavra-chave sobre ContextIndex em SQLite — `src/server.ts` · `contextSearch`
✓ Watcher de git que indexa commits e calcula arquivos que co-mudam com base no histórico — `src/storage/watcher.ts` · `GitWatcher`
✓ Dedup inteligente de entradas de memória com limiares de similaridade por tipo (0.85 a 0.95) e rebuild do índice FTS5 — `src/cli/cleanup.ts` · `smartDedup`
✓ Gancho pre-commit que captura falhas de lint/teste como entradas de memória com chain tag e registra resolução posterior — `src/cli/pre-commit.ts` · `enrichAndInsert`
✓ Gancho de commit-msg que bloqueia commits violando padrões extraídos de regras persistentes — `src/cli/commit-msg.ts` · `checkMessageAgainstPatterns`
✓ Ganchos de ciclo de vida (session-start, stop, pre-compact, user-prompt-submit, post-tool-use) alimentando memória automática — `src/hooks/pre-compact.ts` · `runPreCompact`
✓ Sincronização de memória entre máquinas via GitHub CLI com agendador em segundo plano e testes de serialização — `src/storage/sync-background.ts` · `SyncScheduler`

### ice-ice-bear/log-blog — garimpar

- Código: 57 arquivos, 87 KB; linguagens: py 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design para ingestão de fontes no zylos-rag/zylos-rastreador: um esquema único de conteúdo por fonte, classificador de URL que roteia o fetcher, extração com hierarquia de headings e blocos de código (útil ao fatiamento do item 22.4), e leitura do histórico do navegador e de exports de conversas de terceiros como fonte de memória do agente — nada disso existe no plano. É Python, então seria reimplementação em Rust, não reaproveitamento direto; o núcleo do projeto (geração e publicação de posts de blog, Kakao) não serve.
- Já no plano: Parcialmente coberto: 22.4 (fatiamento por estrutura), 34.6 (operações de leitura em sites sem API no zylos-rastreador) e 32.14 (navegador com cookies importados); leitura de histórico do navegador como fonte de memória e importação de exports de conversas de IA de terceiros não estão no plano

✓ Comando que extrai o histórico de navegação do Chrome numa janela de horas (ou desde a última execução, via hours_since_last_run/save_last_run) e classifica cada URL com classify_url antes de emitir JSON ou tabela — `src/log_blog/cli.py` · `cmd_extract`
✓ Comando que converte exports de conversas de IA (ChatGPT/Claude/Gemini) em JSON normalizado compatível com o esquema PageContent, para tratar conteúdo offline igual a páginas buscadas — `src/log_blog/cli.py` · `cmd_import_ai`
✓ Parser que auto-detecta o formato do export (_detect_service: árvore mapping = ChatGPT, chat_messages = Claude, HTML = Takeout/Gemini) e percorre a árvore de nós do ChatGPT seguindo sempre o último filho (resposta final aceita) — `src/log_blog/ai_export_parser.py` · `_walk_chatgpt_tree`
✓ Busca de conversas autenticadas conectando ao Chrome já em execução via Playwright connect_over_cdp na porta 9222, com retry de navegação interrompida e fallback para browser headless sem auth — `src/log_blog/ai_chat_fetcher.py` · `fetch_ai_chat`
✓ Extração de conteúdo por serviço (Perplexity/ChatGPT/Claude/Gemini) com seletores específicos por DOM e rótulos [USER]/[ASSISTANT]/[SOURCES] no texto resultante — `src/log_blog/ai_chat_fetcher.py` · `_extract_content`
✓ Dataclass PageContent (url, title, text_content, success, url_type, metadata) como esquema único de ingestão; extração de página coleta hierarquia de headings e blocos de código, e roteia YouTube, GitHub e chats de IA para fetchers dedicados via UrlType — `src/log_blog/content_fetcher.py` · `PageContent`
✓ Fetch de repos e PRs do Bitbucket via REST API v2 usando só urllib (sem dependências extras), com Basic auth opcional de App Password e fallback de README em vários nomes — `src/log_blog/bitbucket_fetcher.py` · `fetch_bitbucket_content`

### infiniflow/ragflow — garimpar

- Código: 6865 arquivos, 201 KB; linguagens: go 1628 arq., tsx 929 arq., ts 627 arq., h 67 arq., py 45 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A tipologia de memória em bit flags com política de esquecimento e escopo por tenant pode refinar o item 34.20 (memória em três camadas) e a F22. A contabilidade de retrieval por turno (chunks lidos vs. servidos, erros por ferramenta) serve de modelo para os evals da 22.6 e o rastro da F14. O resto (Go, Elasticsearch, eino) não é reaproveitável em Rust.
- Já no plano: F22 (22.1-22.8), 34.20, 22.6

✓ Modelo de memória com quatro tipos codificados como bit flags (raw, semantic, episodic, procedural) convertidos em inteiro para filtro de consulta — `internal/dao/memory.go` · `CalculateMemoryType`
✓ Registro de memória por tenant com política de esquecimento (FIFO), tamanho máximo e prompts de sistema/usuário embutidos na própria memória — `internal/entity/memory.go` · `Memory`
✓ Contabilidade detalhada por turno do agente: contagem de chamadas de ferramenta, erros, durações, documentos recuperados e chunks lidos (profundo vs. raso) para benchmark — `internal/agentic_rag/agent.go` · `Input`
✓ Desabilitação automática de ferramenta de conhecimento compilado que o corpus não pode satisfazer, com chave de conversa e expiração de 30 minutos — `internal/agentic_rag/agent.go` · `ConversationKey`
✓ Abstração de motor de documentos com oito implementações (Elasticsearch, Infinity, OceanBase etc.), incluindo busca híbrida KNN e push-down de filtro de metadados — `internal/engine/engine.go` · `DocEngine`
✓ Política de retry de modelo que distingue erro transiente (429/529/5xx) de erro terminal, recusa retry com streaming parcial já emitido e usa backoff 2s/5s/10s — `internal/agentic_rag/agent.go` · `agentModelRetryConfig`
✓ Middleware de autenticação e rotas de administração de usuários, serviços, variáveis e configuração de sandbox em API separada — `internal/admin/router.go` · `Setup`
✓ App desktop em Tauri com sidecar, mesmo formato de app do zylos — `desktop/src-tauri/src/main.rs` · `main`

### jinho-von-choi/memento-mcp — garimpar

- Código: 1540 arquivos, 118 KB; linguagens: js 498 arq., mjs 20 arq., sh 5 arq., rs 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Referência de design para o F22 (memória semântica): ranking composto com pesos de recência/importância/semântica, perfis por intenção de query, RRF entre camadas e janelas de segmento para embedding são ideias reaproveitáveis. Também serve de comparação para o dispatcher multi-provedor (27.13/25.2) e para a injeção de contexto com orçamento de tokens (35.8). A assimilação de código é limitada: é Node.js/Postgres/Redis com AGPL, e o plano já cobre RAG híbrido BM25+vetor com RRF em 22.2/22.3.
- Já no plano: 22.2, 22.3, 22.4, 22.5, 35.8, 27.13 (parciais: o plano já cobre RRF, busca híbrida e dispatcher; perfis por intenção e segment embedding não estão cobertos)

✓ Dispatcher de LLM com cadeia de fallback (LLM_PRIMARY + LLM_FALLBACKS), dedupe por provider\|baseUrl\|model\|hash da chave, semáforos por entrada e deadline de cadeia — `lib/llm/index.js` · `dispatchChain`
✓ 17 ferramentas MCP de memória baseada em fragmentos: remember, recall, forget, link, amend, reflect, context, graph_explore etc. — `lib/tools/index.js` · `getToolsDefinition`
✓ Handler tool_remember salva fragmento autocontido com topic, type, keywords, importance, supersedes, idempotencyKey e dryRun, com SymbolicPolicyViolationError propagado como -32003 — `lib/tools/memory.js` · `tool_remember`
✓ Busca híbrida com RRF (k=60), pesos por camada (L2 Redis, L2.5 grafo, lexical), perfis por intenção de query (EXACT_SYMBOL, CONCEPT_INTENT, HYBRID) — `config/memory.js` · `MEMORY_CONFIG`
✓ Config detalhada de injeção de contexto com orçamento de tokens, slots por tipo de fragmento e reservas de âncora por workspace — `config/memory.js` · `contextInjection`
✓ Servidor HTTP MCP completo: Streamable HTTP JSON-RPC em /mcp, SSE legado, OAuth 2.0, rate limit duplo IP/chave e health checks — `server.js` · `DualRateLimiter`
✓ Autenticação fail-closed com master key, chaves de API em banco, CIDR por chave e rejeição de OAuth não ligado a chave — `lib/auth.js` · `buildAuthDecision`
✓ Módulo nativo Rust/napi só para tokenização e contagem de tokens (tiktoken cl100k + analisador garu), não é o núcleo do sistema — `native/src/lib.rs` · `count_tokens`

### guillaumegomez/sysinfo — descartar

- Código: 160 arquivos, 26 KB; linguagens: rs 119 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente ao F22 (memória/RAG). Poderia ser apenas uma dependência opcional do daemon (F20) ou do `zylos-cli doutor` (17.8) para reportar métricas de RAM/CPU/discos do host, como qualquer crate pronto.
- Já no plano: não

✓ Coleta informações de sistema, processos, CPU, memória e discos por plataforma com interface comum — `src/lib.rs` · `System`
✓ Usa cfg_select! para escolher a implementação por sistema operacional (unix, windows, unknown) — `src/lib.rs` · `cfg_select`
✓ Expõe tipos de rede com dados por interface (estados, IP, MAC) — `src/lib.rs` · `NetworkData`
✓ Define IDs de usuário/grupo com tipos por plataforma (libc uid_t no Unix, Sid no Windows) — `src/common/mod.rs` · `Uid`
✓ Módulo Linux inclui leitura de limites de cgroup, relevante para sandboxes — `src/unix/linux/mod.rs` · `cgroup`
✓ Camada Windows dedicada com implementações próprias de CPU, disco, processo e usuários — `src/windows/mod.rs` · `CpuInner`
✓ Implementação vazia para alvos desconhecidos, garantindo compilação em qualquer plataforma — `src/unknown/mod.rs` · `MINIMUM_CPU_UPDATE_INTERVAL`
✓ Verificações estáticas de Send/Sync para todos os tipos públicos — `src/lib.rs` · `test_send_and_sync`

### haddock-development/claude-reflect-system — descartar

- Código: 33 arquivos, 66 KB; linguagens: py 10 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de extrair correções do rastro de conversa e curar memória com taxa de aceitação já existe no plano (32.6, 34.20, 37.12). Só valeria como inspiração conceitual para o curador de memória do F32.6, não como código reaproveitável.
- Já no plano: 32.6, 34.20, 22.5, 37.12

✓ Extrai sinais de aprendizado (correções, aprovações, perguntas) de transcripts JSONL por regex em inglês/alemão, com detecção semântica opcional — `reflect/scripts/extract_signals.py` · `extract_signals`
✓ Registra aprendizados em SQLite com fingerprint SHA-256 e contagem de repos, promovendo quando visto em 2+ repositorios — `reflect/scripts/learning_ledger.py` · `LearningLedger`
✓ Meta-aprendizado passivo: loga decisão do usuário (accept/modify/skip) em JSONL e calcula taxa de aceitação por padrão — `reflect/scripts/meta_learning.py` · `compute_pattern_scores`
✓ Promove aprendizados multi-repo apensando entrada ao CLAUDE.md global, com backup com timestamp e modo dry-run — `reflect/scripts/promote_learning.py` · `LearningPromoter`
✓ Hook de Stop dispara reflexão em segundo plano com lock anti-concorrência e lock obsoleto de 10 minutos — `reflect/scripts/hook-stop.sh` · `reflect.py`
✓ Apresenta sinais para aprovação interativa e mostra diff unificado da SKILL.md proposta — `reflect/scripts/present_review.py` · `present_review`
✓ Orquestra o fluxo completo: extrair sinais, revisar, aplicar mudanças nas skills e commitar no git — `reflect/scripts/reflect.py` · `main`
✓ Detecta quais skills foram invocadas na conversa via tool_uses e comandos de barra — `reflect/scripts/extract_signals.py` · `find_skill_invocations`

### harfbuzz/harfbuzz — descartar

- Código: 4290 arquivos, 31 KB; linguagens: cc 192 arq., h 62 arq., py 32 arq., rs 6 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de shaping OpenType com tabelas GSUB/GPOS organizadas por formato — `src/OT/Layout/GSUB/SingleSubstFormat1.hh` · `SingleSubstFormat1`
✓ Biblioteca Rust que apenas faz FFI/bindings para o harfbuzz via C ABI — `src/rust/lib.rs` · `HbBlob`
✓ Exemplo de shaper WASM que randomiza offsets de glifos — `src/wasm/sample/rust/hello-wasm/src/lib.rs` · `shape`
✓ Scripts de verificação de qualidade de código (linkage C, guards, includes) — `src/check-includes.py` · `removeprefix`
✓ Alocação global delegada às funções hb_malloc/hb_free do C — `src/rust/lib.rs` · `MyAllocator`
✗ Crate WASM que expõe interface de shaping (fonte, buffer, glifos) para shapers em Rust — `src/wasm/rust/harfbuzz-wasm/src/lib.rs` · `Font::shape_with`
✗ Infra de benchmarking de desempenho de shaping/subsetting — `perf/benchmark-shape.cc` · `benchmark-shape`

### hazyhaar/claude-vault — descartar

- Código: 11 arquivos, 38 KB; linguagens: go 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Go, analisa o formato de JSONL específico do Claude Code e só expõe analytics; a ideia de rastro de sessões consultável já é coberta com muito mais profundidade pelo rastro e livro de evidências do zylos.
- Já no plano: não (rastro de execuções e livro de evidências já cobrem isso em F14.6/F14.4; MCP servidor é F27A)

✓ Ingestão incremental de JSONL do Claude Code em SQLite com watermark por arquivo e dedup por hash SHA-256 da linha — `cmd/claude-vault/main.go` · `ingestFile`
✓ Schema com tabelas session_events, ingest_watermark e session_tags, índice único parcial de dedup e migração idempotente via ALTER TABLE — `cmd/claude-vault/main.go` · `schema`
✓ Servidor MCP stdio em JSON-RPC 2.0 com initialize, tools/list e tools/call — `cmd/claude-vault/mcp.go` · `runMCP`
✓ Ferramenta de consulta SQL apenas leitura (só SELECT) com limite forçado — `cmd/claude-vault/mcp.go` · `mcpQuery`
✓ Estatísticas pré-agregadas de sessões por projeto (contagem de mensagens, período) — `cmd/claude-vault/mcp.go` · `mcpStats`
✓ Relatório das sessões com extração de conteúdo e opção de redação — `cmd/claude-vault/mcp.go` · `mcpReport`
✓ Tagging de sessões por namespace deduzido dos paths de tool_use e filtro por tags — `cmd/claude-vault/mcp.go` · `mcpTag`

### herrhelms/cognito-plugin — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (memória local já coberta por F22 e item 34.20, com implementação real em Rust)

✓ Árvore de 20 arquivos sem nenhum arquivo de código-fonte (bytes de código: nenhuma); só .md, .json, .svg e scripts bin sem trechos. — `README.md` · `cognito-plugin`
✓ Agente de memória definido apenas como prompt em markdown. — `agents/memory-agent.md` · `memory-agent`
✓ Skills de memória (lembrar, recordar, diário, despertar) são só documentos de instruções, sem implementação de índice vetorial, embeddings ou busca. — `skills/remember/SKILL.md` · `remember`
✓ Sem arquivo de licença; impossível reutilizar legalmente sem verificação. — `README.md` · `cognito-bootstrap`
✗ Plugin empacotado para marketplace do Claude Code, não biblioteca Rust. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks declarados em JSON para o Claude Code, dependente do runtime do Claude, não portável ao zylos. — `hooks/hooks.json` · `hooks.json`

### heyputer/puter — descartar

- Código: 3382 arquivos, 101 KB; linguagens: js 640 arq., ts 529 arq., mjs 18 arq., cjs 8 arq., sh 2 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (copyleft forte de rede, incompatível com incorporação))
- Serve ao zylos: nada — é uma plataforma de nuvem web em TypeScript com foco em hospedar apps de terceiros; os mecanismos de gateway, metering, rate limit, tenant e migrações já são cobertos pelas fases F14/F16/F18/F25 do plano, e não há código de memória/RAG.
- Já no plano: F18 (gateway servindo o cockpit, migrações versionadas), F16 (identidade/tenant), F25.2 (eficiência de tokens), F22 (memória semântica — sem relação com este código)

✓ Registro de drivers de IA inclui chat, imagem, OCR, TTS, vídeo e fala, expostos via HTTP em rotas como /drivers/call — `src/backend/drivers/index.ts` · `ChatCompletionDriver`
✓ Servidor Express com camadas clients/stores/services/controllers/drivers extensíveis e muitos gates de middleware (rate limit, anti-CSRF, captcha, reputação, assinatura) — `src/backend/server.ts` · `PuterServer`
✓ Controller de IA próprio e controller de drivers roteiam chamadas de modelos para apps hospedados na plataforma — `src/backend/controllers/index.ts` · `PuterAIController`
✓ Serviço de metering e agendador de jobs fazem cobrança/limites por uso, orientados a plano pago do ator — `src/backend/services/index.ts` · `MeteringService`
✓ Modelo de atores distingue usuário, app e token de acesso, com ator de sistema explícito — `src/backend/core/index.ts` · `SYSTEM_ACTOR`
✓ Cliente de banco com fábrica e migrações versionadas para SQLite/MySQL/Postgres, incluindo tabela de threads de IA (0033 ai-usage, 0035 threads) — `src/backend/clients/index.ts` · `DatabaseClientFactory`
✓ Logs estruturados em JSON com trace id do OpenTelemetry e desligamento gracioso com dreno de 90 s em SIGTERM — `src/backend/index.ts` · `createGracefulShutdown`

### https-deeplearning-ai/ragchatbot-codebase — descartar

- Código: 37 arquivos, 38 KB; linguagens: py 10 arq., sh 3 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (22.1 a 22.8: embeddings locais, índice vetorial sqlite-vec, busca híbrida BM25+RRF, fatiamento estruturado, citações no chat, reindexação incremental)

✓ API FastAPI com /api/query, /api/courses e /api/clear-session usando sessões de conversa — `backend/app.py` · `query_documents`
✓ Laço de tool calling com até 2 rodadas contra a API da Anthropic — `backend/ai_generator.py` · `generate_response`
✓ Fatiamento de texto por sentença com overlap configurável — `backend/document_processor.py` · `chunk_text`
✓ Orquestrador RAG que combina processador, vector store, gerador de IA e gerenciador de sessão — `backend/rag_system.py` · `RAGSystem`
✓ Ferramentas de busca com definições de esquema estilo Anthropic e registro em ToolManager — `backend/search_tools.py` · `CourseSearchTool`
✓ Vector store usa ChromaDB com embeddings all-MiniLM-L6-v2 locais — `backend/config.py` · `Config`
✓ Reindexação incremental pulando cursos já existentes pelo título — `backend/rag_system.py` · `add_course_folder`
✓ Citações/fontes das buscas expostas para a UI e resetadas após o uso — `backend/search_tools.py` · `get_last_sources`

### huggingface/xet-core — descartar

- Código: 552 arquivos, 28 KB; linguagens: rs 346 arq., mjs 23 arq., sh 14 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Git LFS custom transfer agent que roda o laço de protocolo LFS sobre stdin/stdout — `git_xet/src/app.rs` · `lfs_protocol_loop`
✓ CLI nativa 'git-hf' com subcomandos clone/fetch/checkout/pull e filtro de processo Git (smudge passthrough) — `git_hf/src/cli.rs` · `GitHfApp`
✓ Módulo Python (PyO3) que expõe sessões, uploads e downloads Xet como classes pyclass — `hf_xet/src/lib.rs` · `hf_xet`
✓ Cliente CAS com controle adaptativo de concorrência baseado em predição de RTT — `xet_client/src/cas_client/adaptive_concurrency/controller.rs` · `controller`
✓ Pacote de simulação apenas para benchmarks de concorrência de upload, não funcionalidade de produto — `simulation/src/lib.rs` · `upload_concurrency`
✓ Suporte comum de credenciais Git (helper, SSH, fontes de credencial) para os clientes Xet — `git_extension_common/src/lib.rs` · `GitCredentialHelper`
✓ Testes de fumaça WASM em navegador headless com Chromium/Playwright para upload/download — `wasm/ci-smoke/lib.mjs` · `runBrowserSmoke`

### hydra-db/open-glean — descartar

- Código: 250 arquivos, 29 KB; linguagens: ts 47 arq., tsx 33 arq., mjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript/Next.js acoplado ao Hydra DB como backend, não um motor reaproveitável em Rust. Como referência de UX, citações clicáveis e feedback de recuperação já estão previstos (22.7, 35.1/35.8).
- Já no plano: F22 (22.1-22.8: embeddings locais, índice vetorial, busca híbrida, citações), F16 (multi-tenant), 35.1/35.8 (recibos e contexto em camadas)

✓ Cliente Hydra no navegador que busca, ingere e apaga memórias/conhecimento via proxy `/api/hydra`, com escopo de database/collection — `lib/api.ts` · `useHydra`
✓ Interface de servidor do Hydra DB com tipos de ingestão, consulta e relações (memória/knowledge) — `lib/hydra/index.ts` · `HydraDB`
✓ Pesquisa multi-passo que planeja DAG de sub-perguntas e produz resposta com citações — `lib/chatMode.ts` · `ChatMode`
✓ Marcação de citações `[n]` em HTML escapado com skip dentro de code/pre/a por segurança XSS — `lib/citationMarkup.ts` · `linkCitations`
✓ Multi-tenancy leve: tenants (databases) e sub-tenants (collections) expostos ao cliente — `lib/api.ts` · `listDatabases`
✓ Feedback de qualidade de recuperação (rating por requestId), fire-and-forget — `lib/api.ts` · `submitFeedback`
✓ Chat persistido no MongoDB com escopo por sujeito do navegador e recuperação de estado — `lib/mongo.ts` · `mongo`
✗ Controle de gasto de tokens/LLM no servidor — `lib/spendGuard.ts` · `spendGuard`

### ideo/rubber-duck — descartar

- Código: 369 arquivos, 116 KB; linguagens: swift 51 arq., sh 31 arq., h 28 arq., py 15 arq., c 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Firmware ESP32 conecta por WebSocket a um relay Python e troca PCM int16 bruto em frames binários, com tarefas FreeRTOS de microfone e alto-falante — `bambu/firmware/main/agent.c` · `ws_event_handler`
✓ Relay FastAPI multi-tenant mantém um registro de estados de impressora Bambu por duck_id, com rotas delimitadas por caminho e compartilhadas — `bambu/relay/main.py` · `printer_state_scoped`
✓ Migração idempotente de tokens.json legado para banco SQLite de patos na inicialização do relay — `bambu/relay/main.py` · `migrate_from_tokens_json`
✓ Chip envia credenciais de login da nuvem Bambu e segredos ElevenLabs pelo WebSocket do relay, com enum de resultados de login (OK, 2FA, credenciais ruins) — `bambu/firmware/main/agent.h` · `bambu_login_ws_result_t`
✓ Controle de eco acústico: enquanto o agente fala, o microfone zera amostras e um temporizador reativa o mic 500ms após o fim do áudio com dreno do buffer — `bambu/firmware/main/agent.c` · `mute_timer_task`
✓ Plugin de hooks shell para Claude Code reage a parada, permissão, compactação e eventos de sessão via scripts bash — `plugin/hooks/hooks.json` · `on-post-tool-use.sh`
✓ Automação de demo injeta cinco reações pré-definidas com notas (criatividade, solidez, risco) via POST /demo no serviço local na porta 3333 — `scripts/demo.sh` · `post`

### ilyagorsky/memory-toolkit — descartar

- Código: 41 arquivos, 111 KB; linguagens: js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de decaimento temporal + contador de hits para priorizar/reciclar memórias e o conceito de snapshot pré-compactação poderiam inspirar detalhes de F22/34.20, mas como mecanismo em Rust não há nada reaproveitável: é JS para hooks do Claude Code, busca semântica inexistente.
- Já no plano: F22 (22.1-22.8), 34.20 (memória em três camadas), 32.6 (curador de memória), 37.6 (compactação)

✓ CLI de memória com subcomandos de busca, workstreams, decisões, park/unpark e handoff sobre arquivos .md com frontmatter — `scripts/memory.js` · `queryWorkstream`
✓ Busca é por inclusão literal de substring (toLowerCase/includes), sem embeddings nem índice vetorial — `scripts/memory.js` · `querySearch`
✓ Evitação por peso: weight = typeBase * log(hits+2) * exp(-idade/meia-vida) com descarte do menor peso ao exceder max_lines — `scripts/lib/weight.js` · `calculateWeight`
✓ Contador de hits gravado no frontmatter com escrita atômica via arquivo .tmp + rename — `scripts/lib/weight.js` · `incrementHits`
✓ Watcher assíncrono que lê o transcript por offset de bytes e manda trechos ao claude CLI para extrair correções/decisões/planos como notas WATCH: — `scripts/session-watcher.js` · `readNewMessages`
✓ Hook SessionStart injeta handoff (com regra de frescor de 7/14 dias e checagem de branch), cartões de workstream e convites não repetidos — `scripts/session-log.js` · `findMemoryDirOrExit`
✓ Snapshot automático antes do PreCompact com escrita atômica e tolerância a falha de permissão (exit 0 garantido) — `scripts/session-save.js` · `findMemoryDirOrExit`
✓ Resolução do diretório de memória replicando o cálculo de chave de projeto do Claude Code (sanitize, djb2, worktree via commondir) — `scripts/lib/find-memory-dir.js` · `canonicalRoot`

### imadattar/kaizen — descartar

- Código: 22 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório de 22 arquivos, ~2 KB de código, com uma única linguagem (shell): o restante é Markdown de skill/checklists e JSON de configuração de plugin — `README.md` · `kaizen`
✓ O script filtra ferramentas de interesse (Bash, Edit, Write, Agent, Skill) e extrai campos via jq do stdin JSON — `plugins/kaizen/skills/coach/scripts/track-usage.sh` · `TOOL_NAME`
✓ Rotação de log simples: acima de 1000 linhas mantém as últimas 500 via tail em arquivo temporário — `plugins/kaizen/skills/coach/scripts/track-usage.sh` · `MAX_LINES`
✗ Único código real é um hook PostToolUse em bash que registra uso de ferramentas em JSONL com rotação por número de linhas — `plugins/kaizen/skills/coach/scripts/track-usage.sh` · `track-usage.sh`
✗ O conteúdo do coach é documentação/checklist em Markdown (memória, permissões, hooks, skills), não implementação — `plugins/kaizen/skills/coach/references/checklists/memory.md` · `memory.md`
✗ Manifestos de plugin/marketplace para o ecossistema Claude Code, sem lógica de runtime — `plugins/kaizen/.claude-plugin/plugin.json` · `plugin.json`

### inertialai/claude-plugin — descartar

- Código: 25 arquivos, 12 KB; linguagens: py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 22.1, 22.2, 22.3 (F22 cobre embeddings locais, índice vetorial e busca híbrida de forma mais robusta)

✓ Servidor MCP do FastMCP que registra 8 ferramentas de wrapper a partir de uma lista ALL_TOOLS — `plugins/inertialai/server/server.py` · `FastMCP`
✓ Ferramentas de embedding persistem em SQLite com uma tabela de embeddings e serialização manual de float32 por struct — `plugins/inertialai/server/store.py` · `unpack`
✓ Matemática de similaridade de cosseno ingênua implementada manualmente em Python puro, sem índice vetorial — `plugins/inertialai/server/store.py` · `cosine`
✓ Classificação de vizinho mais próximo sobre embeddings rotulados com uma pontuação de confiança baseada em lacuna — `plugins/inertialai/server/tools/classify.py` · `ClassifyTool`
✓ Resolução de chave de API: variável de ambiente INERTIAL_API_KEY, depois keyring do SO, com uma carga útil de erro padrão — `plugins/inertialai/server/auth.py` · `resolve_api_key`
✓ Script de configuração armazena a chave de API no keychain do SO (macOS Keychain/libsecret/Windows Credential Manager) após validá-la na API — `plugins/inertialai/scripts/setup-key.py` · `validate`
✓ Classe base de ferramenta que registra cada ferramenta como um ponto de extremidade MCP através de um decorador — `plugins/inertialai/server/tools/_base.py` · `Tool`
✓ Ferramenta de diagnóstico que informa se a chave de API está presente, sua fonte e o caminho do diretório de dados — `plugins/inertialai/server/tools/check_setup.py` · `CheckSetupTool`

### inkeep/open-knowledge — descartar

- Código: 7678 arquivos, 131 KB; linguagens: ts 2196 arq., tsx 543 arq., mjs 157 arq., sh 18 arq., rs 9 arq.; licença detectada: GPL (modelo: GPL (incompatível com integração de código no zylos))
- Serve ao zylos: Nada essencial: a ideia de editar configs MCP de editores preservando formatação já aparece no F27.24/F37.16, e embeddings/índice vetorial/híbrido do F22 já são mais completos que o que o código tem. No máximo, o padrão de 'entrada gerenciada' em TOML de terceiros inspira detalhes de implementação, mas a licença GPL impede reaproveitar o código.
- Já no plano: F22 (embeddings locais, índice vetorial, busca híbrida), F27 (27A/27B/27C: MCP, ACP), F37.12/F37.16 (skills e cliente MCP completo), 32.9/35.4 (integridade de plugins/MCP)

✓ Motor nativo Rust via N-API que edita arquivos TOML de config preservando formatação e comentários, inserindo/removendo só a entrada `[mcp_servers.<nome>]` do próprio app — `packages/native-config/src/lib.rs` · `upsert_mcp_server`
✓ Resolução de cadeia de symlinks para gravar configs de editores através de dotfiles gerenciados, sem quebrá-los — `packages/native-config/src/lib.rs` · `resolve_symlink_write_path`
✓ Servidor gerencia sessões de agentes ACP (threads com limite, persistência em disco e socket), e monta comando stdio do próprio MCP — `packages/server/src/index.ts` · `AcpThreadManager`
✓ Índice de backlinks e extração de wiki-links a partir de Markdown no servidor — `packages/server/src/index.ts` · `BacklinkIndex`
✓ Módulo de embeddings trata só de credenciais, chave de API e dimensões (backend de arquivo, leitura de chave de projeto) — não há engine de embeddings local nem índice vetorial — `packages/server/src/index.ts` · `resolveEmbeddingsCredential`
✓ CLI em Node (commander) com subcomandos mcp, embeddings, skills, sync, share — sem lógica de RAG própria — `packages/cli/src/cli.ts` · `mcpCommand`
✓ Matching de passos de texto para ancorar comentários em trechos do documento (busca contextual local, não RAG vetorial) — `packages/core/src/index.ts` · `contextMatchScore`
✓ Core exporta camada de bridge CRDT/frontmatter com invariantes e tolerância estrutural, foco em sincronização de documentos, não em memória de agente — `packages/core/src/index.ts` · `BridgeInvariantViolationError`

### intel/neural-compressor — descartar

- Código: 726 arquivos, 33 KB; linguagens: py 254 arq., sh 35 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote é uma biblioteca de quantização de modelos (PyTorch/JAX), versionada 3.11, sem código de memória ou RAG — `neural_compressor/version.py` · `__version__`
✓ Implementa quantização de pesos HQQ (2-8 bits) com QTensor, escala/zero e empacotamento de bits — `neural_compressor/torch/algorithms/weight_only/hqq/core.py` · `HQQTensorHandle`
✓ Módulo linear quantizado HQQLinear faz dequantização no primeiro forward pass — `neural_compressor/torch/algorithms/weight_only/hqq/core.py` · `HQQLinear`
✓ Benchmarks de agentes (SWE-bench, terminal bench, MCP Atlas) são scripts bash de avaliação de endpoints vLLM, não código de agente — `benchmark/agent_benchmarks/run_swe_verified.sh` · `run_swe_verified`
✓ Orquestração de workers de benchmark por GPU com travas de arquivo e encerramento por sinal, para gerar/vídeos VBench — `benchmark/vbench/run.py` · `run_workers`
✓ Plugin de quantização QDQ para vLLM com kernels Triton/CUTE (nvfp4, mxfp4), fora do escopo do zylos — `benchmark/vllm-qdq-plugin/src/vllm_qdq_plugin/qdq/nvfp4.py` · `nvfp4`
✓ Setup empacota neural-compressor, -pt e -jax como pacotes pip separados — `setup.py` · `PKG_INSTALL_CFG`

### ironyjk/investment-framework — descartar

- Código: 31 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos .md, .json e LICENSE; a análise de linguagens indica zero bytes de código — `README.md` · `README`
✗ Estrutura de plugin do Claude Code com manifest de plugin, não biblioteca nem serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Cada diretório é um 'skill' definido só por um SKILL.md e um foundation.md em Markdown — `all-weather/SKILL.md` · `SKILL.md`
✗ Roteamento de skills por prompt em texto puro, sem implementação executável — `money/router_prompt.md` · `router_prompt.md`
✗ Conteúdo temático de finanças (Kelly, FIRE, value investing etc.), fora do escopo do zylos — `kelly-criterion/SKILL.md` · `SKILL.md`
✗ Licença MIT declarada, mas não há código a licenciar de forma aproveitável — `LICENSE` · `LICENSE`

### ironyjk/real-estate-framework — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 0 KB e nenhum byte de código em nenhuma linguagem; só há arquivos Markdown e JSON. — `README.md` · `real-estate-framework`
✓ Cada 'skill' é apenas um documento de instruções de avaliação imobiliária (Cap Rate/DCF, precificação hedônica etc.), não código executável. — `cap-rate-dcf/SKILL.md` · `cap-rate-dcf`
✓ O único arquivo funcional é um prompt de roteamento que escolhe entre os documentos de análise. — `realty/router_prompt.md` · `router_prompt`
✓ Documentação bilíngue (inglês e coreano) reforça que é coleção de prompts/documentos, não biblioteca. — `README.ko.md` · `README`
✗ É um plugin do Claude empacotado só com manifesto, sem implementação. — `.claude-plugin/plugin.json` · `plugin`
✗ O conteúdo de cada skill é uma referência textual (foundation.md), sem funções, structs ou testes. — `cap-rate-dcf/references/foundation.md` · `foundation`
✗ Não háCargo.toml, package.json nem qualquer fonte em Rust/Python/JS na árvore. — `.gitignore` · `gitignore`

### is908/claude-lark-plugin — descartar

- Código: 84 arquivos, 169 KB; linguagens: ts 64 arq., sh 3 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript, acoplado a Feishu/Lark e ao Claude Code via MCP, enquanto o zylos já tem canais (F15.8) e planeja memória própria (F22, 32.6, 34.20). Ideias menores — dedup de injeção de memória por hash/TTL (35.8/34.20) e sentinela de chamador de sistema na destilação — já têm análogos no plano.
- Já no plano: 16.8 (audit-log), 20.4 (rotação de log), 32.6/34.20 (destilação e camadas de memória), 35.8 (contexto em camadas), 20.1 (supervisor/instância única)

✓ Servidor MCP em TypeScript sobre o SDK oficial do Model Context Protocol, com transporte stdio e ferramentas registradas para o canal Lark — `src/index.ts` · `McpServer`
✓ Buffer de conversas por chat/thread com destilação (flush) de perfis de memória disparado automaticamente — `src/index.ts` · `ConversationBuffer`
✓ Log de auditoria append-only de invocações sensíveis de ferramentas MCP, com rotação por tamanho e redação de campos longos — `src/audit-log.ts` · `audit`
✓ Trava de instância única via lock file em tmpdir com detecção de PID reciclado comparando hora de início do processo e verificação TOCTOU pós-escrita — `src/index.ts` · `acquireLock`
✓ Sessão de identidade em memória mapeando (chat_id, thread_id) ao open_id do chamador, com sentinelas reservados __terminal__ e __system_flush__, para ferramentas sensíveis não confiarem em identidade declarada pelo modelo — `src/identity-session.ts` · `IdentitySession`
✓ Classificação de erros transientes vs permanentes da API Feishu com retry com backoff curto no caminho quente — `src/feishu-retry.ts` · `withFeishuRetry`
✓ Dedup de injeção de memória por janela TTL com hash de conteúdo e stub de 'sem mudança' para economizar tokens — `src/config.ts` · `dedupWindowMs`
✓ Loja de memória em arquivos locais com migração idempotente de skills legados e metadados de propriedade (.meta.json) — `src/memory/file.ts` · `MemoryStore`

### it-yun/seanwiki-releases — descartar

- Código: 7 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que calcula SHA-256 do artefato baixado e compara com valor publicado pelo desenvolvedor — `scripts/verify-release.sh` · `shasum`
✓ Verificação de assinatura ed25519 destacada (detached) via Node crypto contra chave pública publicada — `scripts/verify-release.sh` · `crypto.verify`
✓ Constrói manualmente o DER SPKI da chave ed25519 concatenando o prefixo hex com a chave raw de 32 bytes — `scripts/verify-release.sh` · `Buffer.from`
✓ Projeto sem atualização automática por decisão de design, para evitar troca surpresa de versão — `README.md` · `Seanwiki`
✓ Repositório tem apenas 7 arquivos (script, READMEs, licença, screenshot, chave), 3 KB, sem nenhum código de memória, RAG, embeddings ou índice vetorial — `scripts/verify-release.sh` · `set -e`
✗ Chave pública do release distribuída em texto junto ao script, com alternativa por variável de ambiente — `scripts/seanwiki-pubkey.txt` · `RELEASE_PUBKEY_B64`

### itaxh1/taskpilot — descartar

- Código: 3 arquivos, 17 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local: 22.1-22.8) já cobre memória/RAG de verdade com muito mais profundidade

✓ Gerencia tarefas como lista Python em memória (sem persistência, sem banco), com IDs sequenciais atribuídos por contador — `main.py` · `TaskManager`
✓ Modela tarefa com Pydantic: título, descrição, prioridade, due_date, status, tags e created_at gerado automaticamente — `main.py` · `Task`
✓ Exposição HTTP via FastAPI/uvicorn com modelos de entrada e resposta tipados — `main.py` · `TaskInput`
✓ Sem arquivo de licença, 3 arquivos no total (main.py, readme.md, requirement.txt); categoria antiga MEMORIA_E_RAG não corresponde ao código: não há embeddings, índice vetorial, busca semântica nem memória persistente — `readme.md` · `main.py`
✗ Processa comando em linguagem natural montando um prompt com a lista de tarefas em JSON e chamando o Ollama em /api/generate, com extração do JSON da resposta por regex de bloco ```json ou de chaves — `main.py` · `LLMProcessor.process_command`
✗ Possui caminho de fallback sem LLM que reconhece 'add'/'create', 'list' e 'prioritize' por substring e ordena por um mapa fixo de prioridades — `main.py` · `LLMProcessor.fallback_process`
✗ Normaliza saída do LLM mapeando prioridades ('critical','urgent' etc.) e status ('in-progress','completed' etc.) para os enums, descartando tarefas inválidas com print de erro — `main.py` · `TaskManager.update_tasks_from_llm`

### ivannovosad/codehog — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; árvore contém só arquivos de configuração e documentação — `README.md` · `codehog`
✓ Plugin distribuído via marketplace do Claude Code, não biblioteca nem CLI reaproveitável — `.claude-plugin/plugin.json` · `codehog`
✓ Funcionalidade empacotada como skill em Markdown, não implementação executável — `skills/codehog/SKILL.md` · `codehog`
✓ Metadados de listagem no marketplace do Claude, sem lógica de programa — `.claude-plugin/marketplace.json` · `codehog`
✗ Nenhum arquivo .rs, .py, .ts ou similar na árvore (6 arquivos no total) — `LICENSE` · `codehog`

### jaan-mustafa/10x-team — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos .md, .json de manifestos de plugin e um teste de validação em JavaScript; nenhuma linguagem de código registra bytes ("Linguagens: nenhuma"). — `tests/validate-skills.test.js` · `validate-skills`
✓ Não há arquivos Rust, nem gateway, daemon, cockpit, memória/RAG ou MCP no repositório. — `AGENTS.md` · `AGENTS`
✓ O único arquivo executável é um teste que valida os arquivos de skill, confirmando que nada mais roda. — `tests/validate-skills.test.js` · `validate-skills`
✗ O repositório é um plugin/marketplace para ferramentas de agente (Claude, Codex, Cursor, Gemini, OpenCode), não um sistema funcional. — `.claude-plugin/marketplace.json` · `marketplace`
✗ O conteúdo central são descrições de papéis de equipe em Markdown (CTO, DBA, SRE, QA etc.), ou seja, prompts, não mecanismos. — `skills/cto/SKILL.md` · `SKILL`
✗ Sem LICENSE em código-fonte e sem licença aplicável a implementação; licença declarada é MIT, mas só cobre textos. — `LICENSE` · `LICENSE`

### jakozloski/claude-code-gh-dash — descartar

- Código: 6 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook do Claude Code que dispara após uso de ferramenta (PostToolUse) e lê JSON da stdin — `hooks/pr-trigger.sh` · `PostToolUse`
✓ Extrai o comando Bash e o código de saída da resposta da ferramenta com jq — `hooks/pr-trigger.sh` · `tool_input.command`
✓ Detecta especificamente o comando gh pr create bem-sucedido (exit 0) — `hooks/pr-trigger.sh` · `gh pr create`
✓ Ao detectar PR criado, apenas imprime uma mensagem sugerindo executar /gh-dash:pr para ver o dashboard — `hooks/pr-trigger.sh` · `tool_response.exitCode`
✓ Sai silenciosamente se jq não estiver instalado — `hooks/pr-trigger.sh` · `command -v jq`
✗ Empacotado como plugin do Claude Code via manifesto e registro de hooks, com definição de comando slash em Markdown — `hooks/hooks.json` · `hooks.json`

### jakubkrehel/make-interfaces-feel-better — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (0 bytes de código, nenhuma linguagem detectada); a árvore tem só .gitattributes, AGENTS.md, CLAUDE.md, LICENSE, README.md e uma pasta de skills — `README.md` · `make-interfaces-feel-better`
✗ O conteúdo central é uma skill em Markdown de diretrizes de interface (tipografia, animações, ícones, performance, superfícies) — `skills/make-interfaces-feel-better/SKILL.md` · `SKILL.md`
✗ Há arquivos temáticos de documentação de design, sem qualquer implementação — `skills/make-interfaces-feel-better/typography.md` · `typography.md`
✗ Arquivo de performance com diretrizes textuais, não benchmarks nem código — `skills/make-interfaces-feel-better/performance.md` · `performance.md`
✗ Manifesto de agente em YAML para OpenAI, apenas configuração de prompt — `skills/make-interfaces-feel-better/agents/openai.yaml` · `openai.yaml`
✗ Arquivo de metadados de repositório, sem lógica — `.gitattributes` · `.gitattributes`

### jerrymwolf/scriptorium-cowork — descartar

- Código: 42 arquivos, 64 KB; linguagens: py 4 arq., sh 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que tangencialmente lembraria — memória/RAG e citações no chat — já está coberto por F22, itens 22.1–22.8, incluindo 22.7 que mostra fontes no chat)

✓ Gera um HTML autocontido 'click-to-source' a partir de síntese + corpus + evidência em JSONL, para artefato do Cowork, não um serviço — `runtime/build-viewer.py` · `build_viewer`
✓ Verifica mecanicamente se cada afirmação de uma síntese resolve para uma linha de evidence.jsonl, falhando (exit 1) em citações não resolvidas ou metadados inferidos em modo estrito — `runtime/cite-check.py` · `split_sentences`
✓ A categoria 'memória/RAG' não se sustenta: não há embeddings, índice vetorial nem recuperação semântica em nenhum arquivo; o 'corpus' é JSONL estático de papers — `scripts/cite-check-test-fixture/corpus.jsonl` · `paper_id`
✓ Teste de fumaça que só faz grep de contratos textuais dentro de arquivos SKILL.md (prosa para o LLM), não código executável de produto — `scripts/smoke-test.sh` · `check`
✓ Script de release que empacota um zip .plugin do marketplace do Claude, valida via Node e publica no GitHub Releases — `scripts/release.sh` · `ACTUAL_VERSION`
✓ As 'skills' são apenas instruções em Markdown com gates de disciplina (disconfirmer, tipagem de frases), sem lógica de memória ou RAG implementada — `skills/synthesize/SKILL.md` · `is_meta`
✓ Validador Node do pacote verifica manifesto, contagem de skills e frontmatter, nada relacionado a agentes Rust — `scripts/validate-plugin.js` · `validate-plugin`

### jesse-merhi/rag-anything-mcp — descartar

- Código: 10 arquivos, 18 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é Python, depende de OpenAI paga e MinerU, e o zylos já planeja RAG local (ONNX, sqlite-vec, BM25 híbrido, fatiamento por estrutura) nas fases F22 e item 34.7 para multimodal. No máximo, o padrão de deduplicação por DocStatus antes de reindexar inspira o item 22.8 (reindexação incremental), que já está previsto.
- Já no plano: F22 (22.1–22.8, inclusive 22.8 reindexação incremental) e 34.7 (RAG multimodal)

✓ Servidor MCP em Python com FastMCP que expõe ferramentas de ingestão e consulta de documentos via RAGAnything/LightRAG — `main.py` · `mcp = FastMCP("rag-anything")`
✓ Verificação de documento já ingerido comparando nomes de arquivo no store de status do LightRAG — `main.py` · `_already_ingested`
✓ Ingestão de diretório inteiro em paralelo filtrando extensões (.pdf, .docx, .pptx, .txt, .md) — `main.py` · `process_directory`
✓ Consulta multimodal (imagens/equações) delegada ao rag.aquery_with_multimodal — `main.py` · `query_with_multimodal`
✓ Visão e embeddings hardcoded na API OpenAI (gpt-4.1, text-embedding-3-large, dim 3072), exigindo OPENAI_API_KEY — `main.py` · `_embed`
✓ Espaço de trabalho compartilhado único em ~/.rag_anything/shared_workspace com RAG global em memória — `main.py` · `_global_rag`
✓ Apagão total de dados dos diretórios de trabalho e saída via shutil.rmtree — `main.py` · `clear_all_data`
✓ Script de teste manual que replica o pipeline com timing, fora de qualquer framework de teste — `test.py` · `ensure_document`

### johannesdwicahyo/wokku-plugin — descartar

- Código: 21 arquivos, 63 KB; linguagens: rb 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um plugin MCP de PaaS específico (Wokku) em Ruby; a ideação de servidor MCP do zylos já está muito mais avançada no plano
- Já no plano: não (categoria MEMORIA_E_RAG é coberta por F22/22.1-22.8 e 34.20, que este repo não toca)

✓ Servidor MCP em Ruby que envolve a API REST do Wokku com Bearer token e cabeçalhos de cliente, sem relação com memória ou RAG — `plugins/wokku/mcp/server.rb` · `apply_wokku_headers`
✓ Ferramenta assíncrona que faz POST de comando e faz polling de run até status terminal (succeeded/failed) — `plugins/wokku/mcp/server.rb` · `run_command`
✓ Deploy de diretório local empacotando tarball (git archive ou tar com excludes) e subindo para URL presignada — `plugins/wokku/mcp/server.rb` · `build_tarball!`
✓ Polling de deploy com retry de erros transitórios de rede e limite de falhas consecutivas, nunca fabricando status — `plugins/wokku/mcp/server.rb` · `poll_deploy`
✓ Aviso de worktree suja antes de deployar só o HEAD commitado — `plugins/wokku/mcp/server.rb` · `dirty_worktree_warning`
✓ Script de verificação de cobertura de endpoints OpenAPI comparando chamadas do código-fonte com o contrato, com gate no CI e self-test — `script/openapi_coverage.rb` · `uncovered`
✓ Upload em streaming de dump de banco via application/octet-stream sem carregar em memória — `plugins/wokku/mcp/server.rb` · `api_upload`

### jonezzyboy/hollow-mode — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em nenhuma linguagem (tamanho total 0 KB) — `README.md` · `hollow-mode`
✓ Arquivo de marketplace do Claude Code, apenas metadados de distribuição — `.claude-plugin/marketplace.json` · `marketplace`
✓ Guia de publicação do plugin, documentação apenas — `PUBLISH.md` · `PUBLISH.md`
✗ Estrutura de plugin do marketplace do Claude Code, não projeto Rust — `.claude-plugin/plugin.json` · `plugin`
✗ Único conteúdo é um skill em Markdown (instruções em texto, sem implementação) — `skills/hollow-mode/SKILL.md` · `SKILL.md`
✗ Sem Cargo.toml, sem src/, sem testes — nada compilável nem reaproveitável — `.gitignore` · `.gitignore`

### jorgsowa/claude-php-lsp-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.18 (inteligência de código via LSP) já cobre o tema, mas o repositório não aporta implementação

✓ Repositório com 9 arquivos e nenhum byte de código em linguagem alguma — `README.md` · `LSP`
✓ Nenhum arquivo Rust, PHP ou de qualquer linguagem na árvore — `CLAUDE.md` · `LSP`
✗ Apenas metadados de plugin/marketplace, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração LSP apenas como JSON de configuração, sem lógica — `.lsp.json` · `LSP`
✗ Subpasta com o mesmo padrão de metadados, sem código — `php-lsp/plugin.json` · `plugin.json`
✗ Resumo do código indica explicitamente 'nenhum arquivo de código encontrado' — `.claude-plugin/marketplace.json` · `marketplace.json`

### joseairosa/recall — descartar

- Código: 216 arquivos, 145 KB; linguagens: ts 78 arq., tsx 19 arq., sh 11 arq., mjs 3 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada além de referência de organização de memórias por tipo/importância; a memória local do zylos é a F22 (ONNX + sqlite-vec + BM25) e o servidor MCP já é o item 27.1-27.5, em Rust e sem dependência de Redis.
- Já no plano: F22 (22.1-22.8), 34.20 (memória em três camadas), F27 27.1-27.5 (servidor MCP), F16 (tenant/workspace)

✓ Implementa servidor MCP completo (tools, resources, prompts) via stdio usando o SDK oficial em Node — `src/index.ts` · `StdioServerTransport`
✓ Camada HTTP SaaS que expõe CRUD de memórias com autenticação por API key/OAuth e log de auditoria por tenant — `src/http/server.ts` · `createHttpServer`
✓ Store de memórias sobre Redis/Valkey com fábrica de cliente de persistência, não é local/embedded — `src/persistence/storage-client.factory.ts` · `createStorageClient`
✓ Suporte multi-tenant: memórias criadas por tenant/workspace dentro das rotas da API — `src/http/server.ts` · `createTenantMemoryStore`
✓ Fábrica de embeddings com provedores de nuvem (Voyage, Cohere, OpenAI, Anthropic) e Ollama, sem índice vetorial local — `src/embeddings/providers/index.ts` · `OllamaProvider`
✓ Busca de memórias por similaridade com filtros de tipo/importância/tag, mas sem BM25/híbrido — `src/tools/index.ts` · `search_memories`
✓ Serviço RLM para processar conteúdo grande fora do contexto por decomposição em subtarefas — `src/services/rlm.service.ts` · `RLMService`
✓ Faturamento Stripe e times por workspace no serviço HTTP — `src/http/billing.service.ts` · `createCheckoutSession`

### joshglazebrook/smart-buffer — descartar

- Código: 21 arquivos, 47 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe SmartBuffer mantém um Buffer interno com readOffset/writeOffset e construtores por tamanho ou por Buffer fornecido — `src/smartbuffer.ts` · `SmartBuffer`
✓ Fábricas estáticas fromSize/fromBuffer/fromOptions para instanciar o buffer — `src/smartbuffer.ts` · `fromOptions`
✓ Leitura/escrita de inteiros sinalizados de 8 a 32 bits BE/LE e BigInt64 com offsets opcionais — `src/smartbuffer.ts` · `readBigInt64BE`
✓ Métodos insert* para inserir valores em offset arbitrário, além de write* — `src/smartbuffer.ts` · `insertInt16LE`
✓ Validações de encoding, offset, length e limites do buffer que lançam erros tipados — `src/utils.ts` · `checkTargetOffset`
✓ Verificação de suporte a BigInt/Int64 antes de usar métodos do Buffer.prototype — `src/utils.ts` · `bigIntAndBufferInt64Check`
✗ Testes unitários da biblioteca em TypeScript — `test/smartbuffer.test.ts` · `smartbuffer.test`

### jquery/jquery — descartar

- Código: 351 arquivos, 66 KB; linguagens: js 141 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de seleção e manipulação de DOM com objeto jQuery construído sobre init e pushStack — `src/core.js` · `jQuery`
✓ Cliente AJAX com prefilters, transports e conversores de dataType — `src/ajax.js` · `ajaxHandleResponses`
✓ Sistema de callbacks com opções once/memory/unique/stopOnFalse — `src/callbacks.js` · `jQuery.Callbacks`
✓ Implementação própria de Deferred/Promises compatível com Promises/A+ — `src/deferred.js` · `Deferred`
✓ Leitura e escrita de dados em elementos via caches interno dataPriv/dataUser — `src/data.js` · `dataAttr`
✓ Manipulação de estilos computados com cssHooks e ajuste de box model — `src/css.js` · `getWidthOrHeight`
✓ Nada de embeddings, índice vetorial, busca híbrida, memória de agente ou RAG no código — `src/jquery.js` · `jQuery`

### julialang/julia — descartar

- Código: 2070 arquivos, 86 KB; linguagens: c 106 arq., h 86 arq., cpp 50 arq., sh 16 arq., rs 14 arq.; licença detectada: MIT (modelo: MIT (LICENSE.md; THIRDPARTY.md lista terceiros))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa reservas de inferência por MethodInstance com detecção de deadlock/ciclo entre threads, para coordenar cache de código compilado — `src/engine.c` · `jl_engine_reserve`
✓ Funções de conversão int-para-double com arredondamento correto para mantissa de mbits bits — `src/APInt.c` · `uint_to_fp`
✓ Divisão binária longa de inteiros de largura arbitrária em C puro para intrínsecos do runtime — `src/APInt.c` · `udivrem`
✓ Classificação de argumentos conforme a ABI AArch64 (HFA/HVA, passagem por registrador vs sret) — `src/abi_aarch64.cpp` · `isHFAorHVA`
✓ ABI ARM que apenas classifica tipos primitivos em registradores VFP e reescreve agregados — `src/abi_arm.cpp` · `isLegalHA`
✓ Parser de Julia com stream de tokens, diagnóstico e nós de sintaxe (componente da linguagem, não de agentes) — `JuliaSyntax/src/JuliaSyntax.jl` · `JuliaSyntax`
✓ Lowering da linguagem: desugar, macro-expansão e conversão de closures antes da compilação — `JuliaLowering/src/JuliaLowering.jl` · `JuliaLowering`
✗ Binding Rust do MMTk como coletor de lixo alternativo da VM Julia, com trait VMBinding implementado por struct JuliaVM — `src/engine.c/../gc-mmtk/mmtk_julia/src/lib.rs` · `JuliaVM`

### juliangruber/brace-expansion — descartar

- Código: 19 arquivos, 22 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Expande padrões de chaves estilo Bash em listas de strings, com compatibilidade de quirk do Bash 4.3 para entrada começando com '{}' — `src/index.ts` · `expand`
✓ Impõe limites de segurança contra DoS (contagem, comprimento, profundidade, reescritas e passos) documentados a partir de CVEs — `src/index.ts` · `EXPANSION_MAX_STEPS`
✓ Cada chamada expand recebe um orçamento de passos compartilhado por todos os níveis de aninhamento; passado o teto, o resto fica literal — `src/index.ts` · `balancedWithBudget`
✓ Mascara '{' sem fechamento em uma única passada para evitar varredura quadrática — `src/index.ts` · `maskUnmatchedOpens`
✓ Divide membros separados por vírgula tratando grupos aninhados, iterativamente para não estourar a pilha — `src/index.ts` · `parseCommaParts`
✓ Escapa e desfaz escape de metacaracteres usando marcadores aleatórios (sentinelas) — `src/index.ts` · `escapeBraces`
✓ Valores ausentes ou NaN nas opções caem no limite padrão, evitando burlar os tetos de segurança — `src/index.ts` · `bound`
✓ Opções configuráveis de limite expostas publicamente (max, maxLength, maxDepth, maxRewrites, maxSteps) — `src/index.ts` · `BraceExpansionOptions`

### juliegoulet2/clearspeech-skill- — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas .gitignore, README.md, SKILL.md, plugin.json, YAML de agente e documentos de planejamento; nenhum arquivo de código fonte — `README.md` · `README.md`
✗ O único arquivo não-Markdown de plugin é um JSON de metadados de plugin do Claude, não lógica executável — `claude-clearspeech-skill/.claude-plugin/plugin.json` · `plugin.json`
✗ O conteúdo é um 'skill' de instruções em texto para Claude/Codex (limpeza de fala), sem implementação — `claude-clearspeech-skill/SKILL.md` · `SKILL.md`
✗ Há exemplo em Markdown, não código de demonstração executável — `claude-clearspeech-skill/examples/demo.md` · `demo.md`
✗ Existe variante equivalente para Codex, também só instrução em Markdown e YAML declarativo — `codex-clearspeech-skill/agents/openai.yaml` · `openai.yaml`
✗ Documentos de design e plano datados (2026-04-28) sob docs/superpowers, sem artefato implementado — `docs/superpowers/specs/2026-04-28-clearspeech-skill-design.md` · `2026-04-28-clearspeech-skill-design.md`

### jupitexai/statutory-reporting-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença Apache-2.0 presente, mas irrelevante sem código — `LICENSE` · `LICENSE`
✗ Árvore contém só arquivos .md, LICENSE e um plugin.json; nenhuma linguagem de programação com bytes de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são documentos Markdown de prompt (relatórios financeiros/regulatórios), não código executável — `skills/financial-statements/SKILL.md` · `SKILL.md`
✗ Comandos definidos como arquivos de prompt Markdown para Claude, sem lógica implementada — `commands/review-financials.md` · `review-financials.md`
✗ Skill de revisão forense apenas descreve instruções em Markdown — `skills/forensic-review/SKILL.md` · `SKILL.md`
✗ Skill de classificação de balancete (tb) só em texto de prompt — `skills/tb-classification/SKILL.md` · `SKILL.md`

### kalkih/mini-media-player — descartar

- Código: 47 arquivos, 59 KB; linguagens: ts 20 arq., js 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Web component Lit que renderiza card de media player do Home Assistant, controlado por entidade via hass.states — `src/main.ts` · `MiniMediaPlayer`
✓ Modelo de domínio que expõe estado do player (isPlaying, volume, grupo de alto-falantes) e chama serviços do Home Assistant — `src/model.ts` · `MediaPlayerObject`
✓ Editor visual de configuração do card com dropdowns e switches — `src/editor.js` · `MiniMediaPlayerEditor`
✓ Resolução de nome de entidade com verificação de versão do Home Assistant e fallback para friendly_name — `src/entity-name.ts` · `computeEntityName`
✓ Componente de garantia de custom elements legados do HA (ha-slider, ha-icon-button) — `src/ensureComponents.ts` · `customElements.get`
✓ Constantes de UI (ícones mdi, propriedades de progresso, plataformas como sonos/heos) — `src/const.ts` · `UPDATE_PROPS`

### karellen/karellen-jdb-mcp — descartar

- Código: 29 arquivos, 141 KB; linguagens: py 15 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP com ferramentas de depuração JDB que gerencia múltiplas sessões por porta e resolve sessão automaticamente quando há só uma ativa — `src/main/python/karellen_jdb_mcp/server.py` · `_require_session`
✓ Gerenciador de processos JVM que lança comandos com substituição de ${JDB_PORT} por porta livre e retenta em conflito de porta — `src/unittest/python/process_manager_tests.py` · `ProcessManager`
✓ Parser do protocolo textual do JDB que extrai eventos de parada, stack frames, threads e variáveis locais — `src/unittest/python/response_parser_tests.py` · `parse_stop_event`
✓ Sessão JDB que conversa com o processo via stdin/stdout usando regex de prompt para detectar fim de resposta — `src/unittest/python/jdb_session_tests.py` · `PROMPT_RE`
✓ Serialização de todas as chamadas de ferramenta através de um RLock porque o estado de sessões não é thread-safe — `src/main/python/karellen_jdb_mcp/server.py` · `_session_lock`
✓ Decorador que rotula erros por origem (jdb:, process:, internal:) antes de virarem ToolError do MCP — `src/unittest/python/server_tests.py` · `_tag_errors`
✓ Testes de protocolo MCP que dirigem o servidor por cliente stdio real e verificam que chamadas concorrentes nunca se sobrepõem — `src/unittest/python/mcp_protocol_tests.py` · `StdioTransportTests`

### karellen/karellen-rr-mcp — descartar

- Código: 33 arquivos, 70 KB; linguagens: py 15 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de imediato: é Python, depende de rr (só Linux) e não tem relação com memória/RAG. O máximo aproveitável seria a ideia de ferramentas de debug com checkpoint e execução reversa para o agente investigar falhas (43.x/37.17), mas o mecanismo não é portável.
- Já no plano: não

✓ Servidor MCP expõe ~25 ferramentas de debug reverso com rr (gravar traço, replay, breakpoints, step reverso) — `src/main/python/karellen_rr_mcp/server.py` · `rr_record`
✓ Camada GDB/MI que traduz comandos MI para sessão de replay conectada via extended-remote — `src/main/python/karellen_rr_mcp/gdb_session.py` · `GdbSession`
✓ Gerenciador do rr: checa disponibilidade, perf_event_paranoid, grava comando e acha o traço mais recente — `src/main/python/karellen_rr_mcp/rr_manager.py` · `ReplayServer`
✓ Parser das respostas GDB/MI (frames, breakpoints, stop events, memória, registradores) — `src/main/python/karellen_rr_mcp/response_parser.py` · `parse_stop_event`
✓ Serialização das chamadas de ferramenta com lock, pois o estado de sessão não é thread-safe — `src/main/python/karellen_rr_mcp/server.py` · `_session_lock`
✓ Testes de protocolo com cliente MCP real via stdio verificando versão e ausência de sobreposição de chamadas concorrentes — `src/unittest/python/mcp_protocol_tests.py` · `ConcurrentToolCallTests`
✓ Testes unitários das construções de comando MI (break-insert, rc, reverse-next, checkpoint) — `src/unittest/python/mi_commands_tests.py` · `CheckpointTests`
✓ Comandos rr via -interpreter-exec incluem checkpoint/restart, não só seek de evento — `src/unittest/python/mi_commands_tests.py` · `test_rr_seek`

### kd-alt20/private-credit-plugin — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem código executável: 17 arquivos, bytes de código 'nenhuma', tamanho 0 KB — `README.md` · `README`
✓ Comandos em Markdown para fluxos de crédito privado (memorando de IC, revisão de covenant) — `commands/ic-memo.md` · `ic-memo`
✓ Sem arquivo .rs, Cargo.toml ou qualquer fonte; a árvore contém só .md, .json, .gitignore e LICENSE — `LICENSE` · `LICENSE`
✗ Conteúdo é um plugin do Claude com manifest de plugin, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill em Markdown de monitoramento de devedores, não implementação de memória ou embeddings — `skills/borrower-monitoring/SKILL.md` · `SKILL.md`
✗ Skill de extração de pacote trimestral, documentação de processo, não motor de RAG — `skills/quarterly-package-extraction/SKILL.md` · `SKILL.md`

### keitashimoda24-maker/slash-commands-jp — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem apenas 4 arquivos e nenhuma linguagem de programação (bytes de código: nenhuma) — `README.md` · `slash-commands-jp`
✓ Não há trechos de código: a seção de arquivos centrais diz explicitamente '(nenhum arquivo de código encontrado)' — `skills/list/SKILL.md` · `list`
✓ O único conteúdo funcional é um skill de listagem de comandos — `skills/list/SKILL.md` · `list`
✗ É um pacote de plugin do Claude Code, não um projeto Rust — `.claude-plugin/plugin.json` · `plugin.json`

### kenjudy/pdca-framework — descartar

- Código: 167 arquivos, 29 KB; linguagens: py 22 arq., sh 9 arq., js 3 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota prompts em Markdown de mestres Obsidian num zip .skill, removendo o bloco de licença e substituindo marcadores CLAUDE_INJECT por conteúdo de injeção — `skill/build.py` · `strip_license`
✓ Declara um manifesto explícito de membros do pacote; arquivo construído fora da lista deve falhar o build — `skill/build.py` · `MANIFEST`
✓ Classifica um repositório em arquétipos DORA (harmonious-high-achiever, legacy-bottleneck etc.) a partir de métricas resumidas de commits — `lib/metrics.js` · `classifyDoraArchetype`
✓ Gera insights e avisos sobre aceitação em lote de código de IA por commits grandes e pesados em adições — `lib/metrics.js` · `generateInsights`
✓ Calcula percentis p50/p90/p95, desvio padrão, tendência por regressão linear e outliers (média + 2*desvio) sobre tamanhos de commit — `lib/statistics.js` · `computeStatistics`
✓ Guarda de PR que exige entrada no CHANGELOG quando o diff toca caminhos de comportamento, via git diff contra a base — `skill/check_changelog.py` · `needs_changelog_entry`
✓ Padrões de nome de arquivo para detectar arquivos de teste em várias linguagens (JS, C#, Java, Python, Go) — `lib/config.js` · `TEST_FILE_PATTERNS`
✓ Wrapper PowerShell que sonda python3/python com --version para evitar stubs da Microsoft Store antes de chamar o build — `skill/build-skill.ps1` · `build.py`

### keobu/ai-powered-knowledge-manager — descartar

- Código: 50 arquivos, 48 KB; linguagens: py 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 22.1–22.8 (F22: embeddings ONNX locais, sqlite-vec, busca híbrida, fatiamento por estrutura), 22.7 já cobre citações

✓ Chat RAG que recupera chunks por similaridade e monta prompt com contexto, com LLM plugável ou pipeline HuggingFace — `src/pkm_ai/chat.py` · `ChatEngine`
✓ Dois backends de índice vetorial (FAISS IndexFlatIP/L2 e ChromaDB) por fábrica — `src/pkm_ai/embeddings.py` · `build_vector_store`
✓ Fatiamento por janela fixa com overlap, sem fatiamento por estrutura — `src/pkm_ai/ingestion.py` · `split_text`
✓ Metadata store SQLite e JSON com upsert de documento e substituição de chunks — `src/pkm_ai/storage.py` · `SQLiteMetadataStore`
✓ Exportação de respostas com contexto citado para Markdown, PDF (reportlab) e JSON — `src/pkm_ai/export.py` · `export_summary_to_markdown`
✓ GUI desktop CustomTkinter com demo LLM fixo ('Demo response') e abas Dashboard/Search/Settings — `src/pkm_ai/gui.py` · `AIKnowledgeManagerApp`
✓ Embeddings por SentenceTransformer all-MiniLM-L6-v2 com dims fixa 384 — `src/pkm_ai/gui.py` · `EMBEDDING_DIM`
✗ Pipeline de ingestão: carrega documento, fatia com overlap, grava chunks no metadata store e embute no vector store — `src/pkm_ai/pipeline.py` · `DocumentIngestionPipeline.ingest_file`

### ke/memoorb — indisponível

repositório inexistente ou privado
