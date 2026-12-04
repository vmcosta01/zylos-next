> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# barnett-studios/cxpak — relatório espectro

## Veredito (uma frase)
É um indexador/packager de contexto de código em Rust, maduro e bem decidido (211 ADRs, 30 linguagens via tree-sitter), cujo núcleo — empacotar contexto de repositório sob orçamento de tokens com degradação progressiva — é exatamente o que falta no plano do zylos, e por isso vale extrair o desenho (não necessariamente o código; licença dual MIT/Apache-2.0 presente em dois arquivos).

## O que o repositório faz de verdade (lido no código)

1. **Pipeline de empacotamento em uma chamada**: `docs/adrs/0083-auto-context-one-call-pipeline.md` e `0062-two-tool-context-handshake.md` definem um pipeline único — expansão de consulta, pontuação, seleção de sementes, empacotamento — sem que o agente orquestre várias chamadas. `docs/adrs/0070-hierarchical-query-expansion-core-plus-domain.md` detalha a expansão em dois níveis.
2. **Orçamento de tokens com "fill-then-overflow" e degradação em cinco níveis**: `docs/adrs/0056-fill-then-omit-token-budget-packing.md`, `0087-fill-then-overflow-budget-allocation.md`, `0073-progressive-degradation-five-detail-levels.md` e `0074-allocate-with-degradation-by-reference.md` descrevem alocação por seção onde o que não cabe é degradado (corpo → assinatura → referência → marcador de omissão com ponteiro, ADR-0018). ADR-0016 cobre orçamento ponderado por seção.
3. **Pontuação de relevância multissinal**: ADRs `0058-multi-signal-weighted-relevance-scoring.md`, `0116-recency-scoring-signal-weight.md`, `0045-per-file-git-recency-from-churn.md` (recência por churn do git em duas janelas, ADR-0098) e `0089-pagerank-on-dependency-graph-as-importance.md` compõem um score ponderado. `0040-focus-flag-score-boost.md` adiciona boost por foco.
4. **Índice central em memória com atualização incremental**: `docs/adrs/0003-index-as-central-data-structure.md`, `0109-incremental-indexing-via-mutation-api.md`, `0055-incremental-in-memory-index-updates.md` e `0133-incremental-rebuild-mtime-tracking.md`. Confirmado no código: `benches/indexing.rs` chama `CodebaseIndex::build` e `CodebaseIndex::incremental_rebuild(&files, &parses, &counter)` (símbolo `incremental_rebuild`), com a métrica-chave declarada no cabeçalho do bench como latência p50/p99 por edição.
5. **Benchmarks de indexação com quantis explícitos**: `benches/indexing.rs` (símbolo `report_per_edit_quantiles`) mede p50/p99/max de `incremental_rebuild` em 1000 arquivos com 300 edições (`report_per_edit_quantiles(1000, 300)`) e registra benches criterion (`cold_build_1k`, `incremental_edit_1k`). Há corpus em `bench/corpus.toml`, baseline em `bench/baseline.json` e documentação em `benches/BASELINES.md`; a comparação do baseline no CI não está no código mostrado — afirmar só a existência dos artefatos. O cabeçalho do bench cita "ADR-0165/0166/0167", que existem em `docs/adrs/` (0165-warm-started-pagerank, 0166-incremental-graph-edge-delta, 0167-persistent-derived-index-cache) e correspondem ao que o bench mede.
6. **Parsing paralelo com rayon e cache de parse**: `docs/adrs/0046-rayon-parallel-parsing.md`, `0024-cache-parseresult-serde-serialization.md`, `0029-parse-cache-mtime-size-key.md` (chave mtime+size) e `0030-shared-parse-with-cache-function.md`.
7. **Servidor MCP sobre stdio e HTTP com índice compartilhado**: `docs/adrs/0043-mcp-server-jsonrpc-over-stdio.md`, `0048-serve-http-api-shared-rwlock-index.md` (RWLock compartilhado entre `serve`/`watch`), ferramenta MCP de busca regex (`0063-cxpak-search-regex-mcp-tool.md`) e endpoint HTTP de busca em POST (`0066-search-http-endpoint-post-not-get.md`). O ADR `0211-shared-index-server-is-the-direction.md` declara a direção de servidor de índice compartilhado entre processos.
8. **Grafo de dependências tipado com arestas cross-language e SCC**: `docs/adrs/0081-typed-dependency-graph-edges.md`, `0105-cross-language-edge-type-graph-migration.md`, `0118-tarjan-scc-for-circular-deps.md` (ciclos via Tarjan), `0047-reverse-adjacency-index-dependents.md` e `0084-blast-radius-reverse-bfs-multiplicative-risk.md` (blast radius por BFS reverso com risco multiplicativo e piso, ADR-0112).
9. **Trace de call graph com confiança em camadas e profundidade sob orçamento**: `docs/adrs/0101-call-graph-tiered-confidence.md`, `0015-trace-call-graph-budget-controlled-depth.md`, `0022-trace-command-dependency-graph-bfs.md`.
10. **Suporte a 30 linguagens via trait + tree-sitter, com gramáticas compiladas atrás de feature flags**: `docs/adrs/0021-language-support-trait-tree-sitter.md`, `0068-tree-sitter-grammars-30-languages.md`, `0008-single-binary-grammars-compiled-in-behind-feature-flags.md`, `0064-filename-before-extension-language-detection.md`. O `build.rs` confirma: `compute_grammar_hash()` lê o `Cargo.lock`, coleta pares `(name, version)` de crates com nome começando em `tree-sitter`, ordena e hasheia com `DefaultHasher`, expondo `CXPAK_GRAMMAR_HASH` para invalidação de cache quando as gramáticas mudam.
11. **Camadas de ruído e ignore em três níveis**: `docs/adrs/0091-three-layer-noise-filtering.md`, `0011-three-layer-ignore-rules-via-ignore-crate.md`, `0017-cxpak-gitignore-injection.md`.
12. **Degradação composta e marcadores de omissão com ponteiro**: `docs/adrs/0069-composite-degradation-priority-score.md`, `0014-top-down-degradation-omission-markers.md`, `0018-omission-pointer-marker-format.md`, `0023-xml-omission-pointer-as-element.md`.
13. **Embeddings locais (MiniLM) com BYOK**: `docs/adrs/0088-local-embeddings-minilm-with-byok-providers.md`; contagem de tokens com tiktoken cl100k/o200k contada uma vez e cacheada (ADRs `0013`, `0051`).
14. **Higiene de engenharia real**: sincrono sem runtime async (ADR-0009), acesso ao git via biblioteca sem shell-out (ADR-0002), TDD com portão de cobertura (ADR-0010), `deny.toml` presente. O portão de piso de GLIBC ficou mais forte: `ci/glibc-floor.sh` trocou `objdump -T` por `readelf -V --wide` porque o objdump nativo não lê ELF de arquitetura estrangeira (aarch64) — o comentário diz que o portão "nunca tinha sido demonstrado falhando" e agora falha corretamente, lendo as duas metades da tabela de versões, com fixtures de teste em `ci/fixtures/readelf-2.28.txt` e `ci/fixtures/readelf-2.39-pidfd.txt`. Há também `scripts/feature-matrix.sh`, que verifica combinações de feature flags (`plugins`, `embeddings`, `lsp`, `daemon`, `visual`) para pegar drift antes do release.
15. **Ferramentas de análise adicionais**: schema SQL por regex e detecção agnóstica de SQL embutido (ADRs `0079`, `0078`), resolução de tabela ORM por convenção com perfis cacheados (`0076`, `0093`), código morto determinístico (`0107`), saúde em seis dimensões (`0103`), mineração de co-change com decaimento (`0102`), superfície de segurança por regex de segredo (`0117`).

## Mecanismos que valem para o zylos

**1. Empacotamento de contexto sob orçamento com degradação progressiva.**
Onde: ADRs 0056, 0087, 0073, 0074, 0018 (`docs/adrs/`).
Por quê: os bots do zylos hoje montam contexto "tudo ou nada". O padrão "preenche, depois degrada por referência, com marcador que aponta para o arquivo/linha omitido" é o desenho que falta no 35.8 (que fala de poda em três camadas, mas não de empacotamento de código com ponteiro de omissão) e no 37.6 (`/compactar`).

**2. Relevância multissinal: PageRank no grafo de dependências + churn do git + recência.**
Onde: ADRs 0089, 0058, 0045, 0098 (`docs/adrs/`).
Por quê: o RAG do 22.3 funde BM25+vetor por RRF, mas só sobre documentos. Para código, o sinal estrutural (quem importa quem) e o sinal histórico (o que mudou recente) são mais baratos e mais corretos que similaridade vetorial. O índice reverso de dependentes (ADR-0047) dá blast radius de graça.

**3. Índice incremental com latência por edição como métrica-chave.**
Onde: `benches/indexing.rs`, símbolos `CodebaseIndex::incremental_rebuild` e `report_per_edit_quantiles`.
Por quê: o zylos precisa indexar memória e código localmente sem travar o daemon (F20). A disciplina de medir p50/p99 do rebuild por edição — não só o build frio — é o critério de aceite que o item 22.8 (reindexação incremental) não tem.

**4. Cache de parse invalidado por conteúdo/gramática, não só por mtime.**
Onde: ADRs 0029, 0024 e `build.rs` (`compute_grammar_hash` → `CXPAK_GRAMMAR_HASH`).
Por quê: o hash das versões das gramáticas tree-sitter no `Cargo.lock` invalida o cache quando a extração de símbolos muda de comportamento. Diretamente reaproveitável no índice de código/memória do zylos: invalidar por hash do extrator, não só por data do arquivo.

**5. Ferramentas MCP pequenas com handshake de duas chamadas.**
Onde: ADRs 0062, 0063, 0092 (`docs/adrs/`).
Por quê: 37.16 e 27.1 constroem o transporte MCP do zylos; o desenho aqui — poucas ferramentas, contrato semver v1, handshake de duas ferramentas (ADR-0062) em vez de devolver tudo — é a política de superfície que evita inflar o contexto do agente.

## O que já existe no plano do zylos
- **Busca híbrida e índice vetorial**: 22.2/22.3 (sqlite-vec, BM25+RRF) e 22.8 (reindexação incremental) cobrem a parte de recuperação — o que falta lá é o sinal estrutural de código, não o motor.
- **Contexto em camadas e compactação**: 34.20 e 35.8 cobrem a memória em camadas e a poda; 37.6 cobre `/contexto` e `/compactar`.
- **Inteligência via LSP**: 37.18 cobre erros de tipo, definição e referências — o LSP suplementar do cxpak (ADR-0111) não precisa ser duplicado.
- **Superfície MCP**: 27.1/27.2/27.5 e 37.16 cobrem servidor, transporte e recursos; 34.21 (índice de ferramentas por nome, esquema sob demanda) já cobre a política de superfície enxuta.
- **Grafo de dependências de código**: parcialmente em 30 (code mode) e 37.15 (divisão em worktrees), mas sem indexação estrutural persistente.
- **Bench de eficiência de tokens**: 25.2 já tem a diretriz; o corpus de PRs reais do cxpak (`bench/corpus.toml`) é o que falta como artefato.
- **Higiene de release**: 13.9 (`cargo deny`), 26.6 (SBOM) e 35.11 (quarentena de dependências) cobrem o que os workflows `ci.yml`/`security.yml` fazem aqui.
- **Sessões portáteis e fingerprint**: 37.21 já cobre exportar/retomar sessão em outra máquina — o risco de "caminho absoluto no cache" deve ser tratado dentro do item novo abaixo, sem item separado.

## O que construir no zylos (como e por quê)
O buraco real é um **indexador estrutural de código que alimenta o empacotamento de contexto do agente** — o F22 é de documentos, o 37.18 é LSP sob demanda, e nada empacota código sob orçamento de tokens.

**Módulo proposto: `crates/zylos-code-context`** (ou trilha de código dentro de `zylos-rag`):
1. **Passo 1 — índice estrutural**: scan do workspace (ignore em três camadas), parse com tree-sitter atrás de feature flags (começar por Rust e Python), grafo de dependências tipado com índice reverso. Cache por chave mtime+size com hash do extrator (padrão ADR-0029 + `build.rs` do cxpak). Teste: build frio e rebuild por edição com p99 publicado.
2. **Passo 2 — ranking multissinal**: PageRank no grafo + churn do git (sem shell-out, ADR-0002) + recência + boost por foco do turno. Sem embeddings no primeiro corte.
3. **Passo 3 — empacotador**: orçamento de tokens do turno dividido por seções; alocação fill-then-overflow; degradação em níveis (corpo → assinatura → referência com ponteiro); marcador de omissão que a ferramenta `codigo.ler_arquivo` consegue resolver.
4. **Passo 4 — integração**: expor como ferramenta única `codigo.empacotar_contexto` (ou como fonte do 37.6 `/contexto`) e como recurso MCP (27.5).
5. **Passo 5 — bench de recall**: corpus de tarefas reais do zylos (do noturno, 13.7) e gate no CI.

Riscos: tree-sitter multiplica dependências (usar feature flags e a quarentena do 35.11); churn do git em repositórios grandes é caro (janelas limitadas, ADR-0098); cache portável entre clones exige chave por conteúdo relativo, não por caminho absoluto.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.75 | P1 | 4 d | O bot cita o arquivo e a linha certa ao responder sobre código, porque o contexto vem do índice estrutural e não de grep | Build frio e rebuild por edição de `zylos-code-context` em repo de 1k arquivos com p99 publicado no CI; teste de invalidação de cache por hash do extrator |
| F39.76 | P1 | 3 d | Respostas sobre código cabem no orçamento do turno: contexto empacotado com degradação e marcador de omissão resolvível | Em 30 tarefas com orçamento de 20k tokens, nenhum estouro e ≥90% dos marcadores de omissão resolvíveis pela ferramenta de leitura |
| F39.77 | P2 | 2 d | Ranking de código prioriza o que é importante (grafo) e o que mudou (git), não o que é textualmente parecido | Corpus de 20 perguntas sobre o próprio zylos com recall@5 ≥ baseline textual, medido no noturno (13.7) |
| F39.78 | P2 | 1 d | Ferramenta única `codigo.empacotar_contexto` no MCP/CLI em vez de várias chamadas que inflam o contexto | Registro de chamadas mostra ≤2 chamadas de contexto por turno na média do noturno |

## Licença e riscos de reaproveitamento
Dual MIT + Apache-2.0 presente na árvore (`LICENSE-MIT`, `LICENSE-APACHE`) — uso e cópia de trechos permitidos mantendo os dois avisos; não há arquivo `LICENSE` único. Riscos: o repositório é sincrono por decisão (ADR-0009) e o zylos tem daemon com concorrência — adaptar o índice compartilhado (RWLock do ADR-0048) ao modelo do zylos; gramáticas tree-sitter são ~30 crates no `Cargo.lock`, o que pesa no `deny.toml` e na quarentena do 35.11; o desenho de degradação por referência exige que toda superfície do zylos saiba resolver o marcador de omissão, senão vira ruído.

## Recomendação (uma linha)
Extrair o desenho (ADRs 0056/0073/0087/0089 e o bench por edição de `benches/indexing.rs`) como especificação do `zylos-code-context` e começar pelo F39.75; não copiar o código de uma vez.

## Auditoria independente

Veredito da auditoria: APROVADO

- Todas as âncoras de ADR citadas (0056, 0073, 0087, 0074, 0018, 0089, 0058, 0045, 0098, 0029, 0211, 0165–0167, etc.) existem na árvore `docs/adrs/` com nomes compatíveis com o afirmado.
- `build.rs` confirma `compute_grammar_hash()` lendo o `Cargo.lock`, ordenando pares `(name, version)` de crates `tree-sitter*` e expondo `CXPAK_GRAMMAR_HASH` — exatamente como o relatório descreve.
- `benches/indexing.rs` confirma `report_per_edit_quantiles(1000, 300)`, `CodebaseIndex::incremental_rebuild`, `cold_build_1k`/`incremental_edit_1k` e o cabeçalho citando ADR-0165/0166/0167 com latência p50/p99 por edição como métrica-chave.
- Artefatos `bench/corpus.toml`, `bench/baseline.json`, `benches/BASELINES.md`, `deny.toml`, `ci/glibc-floor.sh` (com `readelf -V --wide` e fixtures 2.28/2.39-pidfd) e `scripts/feature-matrix.sh` (features plugins/embeddings/lsp/daemon/visual) existem; o relatório corretamente evita afirmar comparação de baseline no CI.
- A contagem de "211 ADRs" bate (0001–0211); licença dual `LICENSE-MIT`/`LICENSE-APACHE` presente na árvore.
- Referências ao plano do zylos checam no índice: 22.3, 22.8, 25.2, 34.20/34.21, 35.8, 35.11, 37.6, 37.15, 37.16, 37.18, 37.21, 13.7, 13.9, 26.6, F20, F30 — nenhuma duplicação: os itens propostos F39.75–F39.78 são novos (o índice diz que itens novos começam em F39).
- Ressalva menor (não invalida): o cabeçalho dos dados diz "licença detectada: sem arquivo de licença", em tensão com os dois arquivos LICENSE-*/; o relatório resolve corretamente a favor da árvore, mas a detecção automática falhou.
- Ressalva menor 2: `scripts/mcp-ready.py` no próprio repo cita "ADR-0214", que não existe na árvore (termina em 0211) — inconsistência do cxpak, não do relatório, que não usa essa âncora.
- Prioridades e esforços dos itens propostos parecem proporcionais; nenhuma afirmação sem base foi encontrada contra o código mostrado.

## Conferência automática das âncoras

57 caminhos citados; todos encontrados na árvore do repositório. 17 símbolos citados; todos achados nos arquivos lidos.
