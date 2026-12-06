# Catálogo — lote 073

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 47 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [j178/prek](https://github.com/j178/prek) | garimpar | Gerenciador de hooks Git em Rust maduro e bem testado; não é agente de IA, mas oferece hooks embutidos prontos (detectar chave privada, commits assinados, arquivos grandes) e um walker paralelo com gitignore reutilizáveis no laço dos próprios PRs do zylos. |
| 2 | [github/explore](https://github.com/github/explore) | descartar | É o site editorial de coleções e tópicos do GitHub (Jekyll/Ruby), sem código de agentes: nenhum arquivo de código real e nenhum símbolo executável nos trechos. |
| 3 | [googlecloudplatform/knowledge-catalog](https://github.com/googlecloudplatform/knowledge-catalog) | descartar | Coleção de agentes Python/TypeScript acoplados a Google Cloud (ADK, Vertex AI, Firestore, Dataplex, BigQuery), sem mecanismo reaproveitável em Rust para o zylos; mais amostras e docs do que um motor genérico. |
| 4 | [googlefonts/silkscreen](https://github.com/googlefonts/silkscreen) | descartar | É um repositório de fontes (Silkscreen) do template do googlefonts: só scripts de inicialização/build de fonte, binários de fonte e documentação — nada relacionado a agentes, gateway ou qualquer mecanismo do zylos. |
| 5 | [guizsantos/portaldatransparencia](https://github.com/guizsantos/portaldatransparencia) | descartar | É apenas um cliente Python gerado (wrapper) para a API pública do Portal da Transparência, sem mecanismo reaproveitável para um projeto Rust de agentes; o plano já cobre integrações HTTP/OpenAPI genéricas. |
| 6 | [hackernews/api](https://github.com/hackernews/api) | descartar | Repositório sem nenhum código: apenas LICENSE e README, 0 KB de código em qualquer linguagem. |
| 7 | [hanmertens/dary_heap](https://github.com/hanmertens/dary_heap) | descartar | Biblioteca genérica de fila de prioridade d-ária, sem qualquer relação com agentes, gateway, sandbox ou qualquer mecanismo do plano do zylos. |
| 8 | [harvard-edtech/zaccl](https://github.com/harvard-edtech/zaccl) | descartar | Cliente TypeScript da API do Zoom (reuniões, webinars, gravações), domínio e stack sem relação com o zylos em Rust |
| 9 | [hashgraph/hedera-sdk-js](https://github.com/hashgraph/hedera-sdk-js) | descartar | SDK JavaScript para a blockchain Hedera (contas, tokens, contratos, transações protobuf) — nada comum com agentes de IA em Rust; mecanismos centrais não são reaproveitáveis e o plano não cobre nem precisa disso. |
| 10 | [host-oman/libraqm](https://github.com/host-oman/libraqm) | descartar | Biblioteca C de layout de texto complexo (HarfBuzz/FriBidi/FreeType) sem qualquer relação com agentes de IA, gateway, execução sandbox ou interop do zylos. |
| 11 | [hsivonen/utf16_iter](https://github.com/hsivonen/utf16_iter) | descartar | Código real e correto, mas é só um iterador de chars UTF-16; utilidade marginal e nenhuma lacuna do plano cobre ou precisa disso. |
| 12 | [hsivonen/utf8_iter](https://github.com/hsivonen/utf8_iter) | descartar | Crate minúsculo e correto de iteração UTF-8 com handler pluggável, mas genérico demais e sem relação com agentes de IA; o plano do zylos não tem lacuna que ele preencha. |
| 13 | [hsivonen/write16](https://github.com/hsivonen/write16) | descartar | Micro-crate utilitário (~6 KB) que só define um trait de sink UTF-16 com implementações para Vec/SmallVec/ArrayVec; nada relacionado a agentes, gateways, execução ou protocolos. |
| 14 | [hyperium/hyper-util](https://github.com/hyperium/hyper-util) | descartar | Biblioteca de utilidades HTTP de baixo nível (cliente/servidor hyper) sem mecanismo novo e reaproveitável que o plano do zylos não cubra; o gateway já usa a stack hyper/tower. |
| 15 | [hypertidy/manifoldr](https://github.com/hypertidy/manifoldr) | descartar | Pacote R antigo para ler bancos Manifold GIS via ODBC, sem licença, sem relação com Rust/agentes de IA; confirmado veredito antigo de inviável. |
| 16 | [idigbio/idigbio-search-api](https://github.com/idigbio/idigbio-search-api) | descartar | API de busca em Elasticsearch de dados biológicos em JavaScript/Koa, domínio e stack sem qualquer relação com o zylos. |
| 17 | [inspirehep/rest-api-doc](https://github.com/inspirehep/rest-api-doc) | descartar | Não há código algum: são só 3 arquivos de documentação (README, CITATION.cff, LICENSE) sem bytes de código, nada reaproveitável. |
| 18 | [isaacs/node-graceful-fs](https://github.com/isaacs/node-graceful-fs) | descartar | Biblioteca JS madura para suavizar erros de fs no Node (fila de retry para EMFILE/ENFILE, polyfills de chown/rename no Windows) — mecanismo sem equivalente útil em Rust, onde std/tokio já tratam isso; o zylos não usa Node. |
| 19 | [jeanyvesbrisset/react_repository_analysis](https://github.com/jeanyvesbrisset/react_repository_analysis) | descartar | Script Python de análise pontual de estatísticas do GitHub (commits e contribuidores do React), com ~2 KB e nada reaproveitável ao zylos. |
| 20 | [juliayxhuang/florida-man-api](https://github.com/juliayxhuang/florida-man-api) | descartar | É só um script Python que fatia um JSON de manchetes em arquivos estáticos para GitHub Pages — dado divertido, mas sem mecanismo reaproveitável ao zylos. |
| 21 | [kaggle/kaggle-api](https://github.com/kaggle/kaggle-api) | descartar | CLI Python do Kaggle: cliente HTTP de um serviço de dados específico, sem mecanismo de agente, sandbox, gateway ou memória que o zylos ainda não cubra. |
| 22 | [ligurio/semgrep-rules](https://github.com/ligurio/semgrep-rules) | descartar | Repositório de regras Semgrep para Lua/C/Python/Go, sem relação com agentes de IA, gateway, MCP ou qualquer mecanismo do zylos. |
| 23 | [lokathor/tinyvec](https://github.com/lokathor/tinyvec) | descartar | Biblioteca genérica de vetores sem alocação (ArrayVec/SliceVec/TinyVec), sem qualquer mecanismo ligado a agentes, gateway, execução ou memória do zylos. |
| 24 | [lukeapage/pngjs](https://github.com/lukeapage/pngjs) | descartar | Biblioteca JavaScript madura de decodificação/encoding PNG, sem relação com agentes de IA, gateway, Rust ou qualquer mecanismo do plano do zylos. |
| 25 | [m-media-group/covid-19-api](https://github.com/m-media-group/covid-19-api) | descartar | API Python/Lambda de dados de COVID-19 (baixa de CSV da JHU e agregação por país), domínio obsoleto e sem relação com agentes de IA em Rust do zylos. |
| 26 | [mapika/decider](https://github.com/mapika/decider) | descartar | Projeto Python/Torch de treino e serving de um modelo classificador (roteamento de decisões) com CUDA graphs e GGUF; sem relação com o stack Rust do zylos. |
| 27 | [mathdroid/covid-19-api](https://github.com/mathdroid/covid-19-api) | descartar | API REST de dados de COVID em TypeScript para Vercel/Now, desmantelada (endpoints principais comentados e status 'not maintained'), sem nenhuma relação com agentes de IA em Rust. |
| 28 | [microsoft/mimalloc](https://github.com/microsoft/mimalloc) | descartar | Alocador C de alto desempenho com bindings Rust completos, mas código de infraestrutura de memória sem relação com agentes, gateway, sandbox ou RAG do zylos; no máximo serviria como global_allocator opcional. |
| 29 | [mpi4py/mpi4py](https://github.com/mpi4py/mpi4py) | descartar | Biblioteca Python de bindings MPI (computação paralela HPC); código real e maduro, mas sem mecanismo reaproveitável para o Rust do zylos e sem relação com agentes, gateway, sandbox ou memória. |
| 30 | [mquan/cortex](https://github.com/mquan/cortex) | descartar | Biblioteca JavaScript antiga (2015) para estado imutável mutável-com-diffs em React; nada de agentes, gateways ou Rust, sem relação com o zylos. |
| 31 | [msxdos/ntapi](https://github.com/msxdos/ntapi) | descartar | É apenas um crate de bindings FFI (tipos e protótipos de funções NT do Windows, sem lógica própria) — como biblioteca madura já publicada, no máximo viraria dependência do sandbox nativo do Windows, não algo a assimilar. |
| 32 | [myrrlyn/funty](https://github.com/myrrlyn/funty) | descartar | Biblioteca genérica de traits para tipos numéricos e ponteiros do Rust; nada relevante a agentes de IA, gateway, ferramentas ou qualquer fase do plano do zylos. |
| 33 | [nabijaczleweli/safe-transmute-rs](https://github.com/nabijaczleweli/safe-transmute-rs) | descartar | Biblioteca utilitária madura de transmutação verificada em Rust, sem relação com agentes de IA; nada do plano depende de reinterpretar bytes, e o que ela resolve já é coberto por dependências de mercado. |
| 34 | [netoferraz/py-lexml-acervo](https://github.com/netoferraz/py-lexml-acervo) | descartar | Scripts Python pequenos para baixar metadados do LexML e carregar em Elasticsearch/TinyDB; nada reaproveitável para o gateway Rust do zylos. |
| 35 | [odds-api/odds-api](https://github.com/odds-api/odds-api) | descartar | SDKs em TypeScript/Python/R para uma API comercial de odds esportivas e um servidor MCP que só as encapsula; nada de mecanismo agênico reaproveitável, domínio alheio ao zylos e código não é Rust. |
| 36 | [open-telemetry/opentelemetry-specification](https://github.com/open-telemetry/opentelemetry-specification) | descartar | É o repositório da especificação OpenTelemetry: 352 arquivos quase todos Markdown/YAML de documentação; o único código real são dois scripts Python de triagem/matrix de conformidade, sem relação com agentes de IA nem com o código do zylos. |
| 37 | [openlegaldata/awesome-legal-data](https://github.com/openlegaldata/awesome-legal-data) | descartar | Repositório sem código real: apenas um README.md curadorial de lista de links, sem licença e sem nenhum arquivo executável. |
| 38 | [polymarket/py-sdk](https://github.com/polymarket/py-sdk) | descartar | SDK Python de trading da Polymarket, totalmente fora do domínio do zylos; nada de agentes, gateway ou mecanismos genéricos reaproveitáveis. |
| 39 | [privatenumber/resolve-pkg-maps](https://github.com/privatenumber/resolve-pkg-maps) | descartar | Biblioteca TypeScript pequena para resolver campos exports/imports do package.json do Node — sem relação com agentes, Rust ou qualquer trilha do zylos. |
| 40 | [public-apis/public-apis](https://github.com/public-apis/public-apis) | descartar | É um catálogo em Markdown de APIs públicas cujo único código real é tooling de CI para validar formatação e links do próprio README; nada aplicável ao zylos. |
| 41 | [pyo3/pyo3-async-runtimes](https://github.com/pyo3/pyo3-async-runtimes) | descartar | Código real e sólido de interop Python↔Rust (PyO3/asyncio), mas o zylos é um projeto Rust puro sem embedding de Python, e nada no plano prevê estender agentes via Python embutido. |
| 42 | [pyo3/rust-numpy](https://github.com/pyo3/rust-numpy) | descartar | Biblioteca de bindings Rust para a API C do NumPy via PyO3; útil apenas para estender o Python com Rust, mecanismo sem relação com gateway de modelos, execução sandboxada ou memória/RAG do zylos. |
| 43 | [pypa/virtualenv](https://github.com/pypa/virtualenv) | descartar | Ferramenta Python madura para criar ambientes virtuais; mecanismo bom mas de domínio alheio ao zylos, sem mecanismo reaproveitável que o plano não cubra. |
| 44 | [r-spacex/spacex-api](https://github.com/r-spacex/spacex-api) | descartar | API REST JavaScript/Koa/MongoDB de dados públicos da SpaceX, sem relação com agentes de IA nem mecanismos reaproveitáveis para o zylos. |
| 45 | [rapidfuzz/strsim-rs](https://github.com/rapidfuzz/strsim-rs) | descartar | Biblioteca utilitária madura de métricas de similaridade de strings; código real e correto, mas sem mecanismo novo e não cobre lacuna do plano além de casar difuso que já é trivialemente substituível. |
| 46 | [rayon-rs/either](https://github.com/rayon-rs/either) | descartar | Biblioteca utilitária genérica de tipo soma Either, sem mecanismo relacionado a agentes, gateway, sandbox, RAG, MCP ou coordenação; nada que o plano não cubra ou precise. |
| 47 | [rayon-rs/rayon](https://github.com/rayon-rs/rayon) | descartar | Biblioteca madura de paralelismo de dados em Rust; não é agente de IA e o plano não pede work-stealing como mecanismo próprio. |
| 48 | [real-time-finance/finance-websocket-api](https://github.com/real-time-finance/finance-websocket-api) | descartar | Não há nenhum código real: 4 arquivos, 0 bytes de código, sem licença, apenas README, JSONs de lista e um gif de demonstração. |
| 49 | [luizfelipejs/csvtojson-.luizfelipejs.github.io](https://github.com/luizfelipejs/csvtojson-.luizfelipejs.github.io) | indisponível | repositório inexistente ou privado |
| 50 | [momahadi/bangladesh-legal-qa-dataset](https://github.com/momahadi/bangladesh-legal-qa-dataset) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### j178/prek — garimpar

- Código: 375 arquivos, 168 KB; linguagens: rs 174 arq., py 13 arq., sh 7 arq., ps1 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os hooks embutidos (detect_private_key, check_signed_commit, check_added_large_files) e o motor de seleção de arquivos serviriam ao laço de qualidade dos próprios PRs do zylos (F37.1) e aos ganchos antes/depois de ferramenta (37.3), como verificações locais baratas antes de aprovar mudanças. O crate prek-ignore também é um walker reutilizável para ferramentas de arquivos do zylos. Não contribui para agentes, gateway, MCP ou RAG.
- Já no plano: 37.1 e 37.3 cobrem parcialmente (o laço de ganchos e os PRs próprios); nada cobre explicitamente hooks Git pré-commit como verificação local

✓ Framework de hooks com ~40 verificações embutidas em Rust puro, incluindo detect_private_key, check_signed_commit, check_added_large_files e check_merge_conflict, cada uma como módulo com execução assíncrona e modo check/fix — `crates/prek/src/hooks/mod.rs` · `HookFuture`
✓ Motor de identificação de tipo de arquivo via bitset compacto de tags (extensão, nome, shebang, texto/binário), com consultas parciais para filtrar hooks por tipo de arquivo — `crates/prek-identify/src/lib.rs` · `TagSet`
✓ Walker paralelo de diretórios com suporte a gitignore, whitelisting e agregação estruturada de erros por caminho/linha — `crates/prek-ignore/src/lib.rs` · `WalkState`
✓ Parser e validador de configuração YAML/TOML de hooks com avisos de chaves não usadas, detecção de rev mutável (branch/SHA) e resolução de prioridades por alias — `crates/prek/src/config/mod.rs` · `load_config`
✓ Mecanismo de verificação pós-correção (FixCheck) que revalida arquivos escritos por um hook (JSON válido, idempotência do trim/padrão) sem segunda passada completa — `crates/prek/src/hooks/mod.rs` · `FixCheck`
✓ CLI completa com store em SQLite, locks exclusivos/compartilhados, cache com GC, seletor de hooks com completão de shell e status de saída propagado de comandos externos — `crates/prek/src/cli/mod.rs` · `ExitStatus`
✓ Suporte a múltiplas linguagens de hook (python/uv, node, rust, deno, golang, docker, system) com instaladores e resolução de versão de toolchain por hook — `crates/prek/src/languages/mod.rs` · `Language`
✓ Self-update via receita cargo-dist com rollback do binário anterior no Windows (renomeia para .previous.exe e restaura em falha) — `crates/prek-update/src/lib.rs` · `Updater`

### github/explore — descartar

- Código: 2254 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.txt: Attribution 4.0 International  (modelo: Attribution 4.0 International (CC-BY 4.0, conteúdo))
- Serve ao zylos: nada
- Já no plano: não

✓ Testes em Ruby apenas validam estrutura de Markdown das coleções, não lógica de agentes — `test/collections_test.rb` · `collections_test`
✓ Tópico de IA é página editorial de descrição, não implementação — `topics/ai-agent/index.md` · `description`
✓ Workflows do CI só constroem o site Jekyll e checam lint de Markdown — `.github/workflows/lint.yml` · `lint`
✓ Licença é atribuição de conteúdo (CC-BY 4.0), não licença de software reaproveitável — `LICENSE.txt` · `Attribution 4.0 International`
✗ Repositório é um site Jekyll com coleções de curadoria de links, sem bytes de código de linguagem nenhuma — `_config.yml` · `jekyll_build`
✗ Coleção sobre agentes de IA é só uma página de listagem de repositórios de terceiros — `collections/ai-agents/index.md` · `title`

### googlecloudplatform/knowledge-catalog — descartar

- Código: 623 arquivos, 72 KB; linguagens: ts 104 arq., py 83 arq., sh 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente de descoberta usa o ADK do Google com modelo Gemini e uma única ferramenta de busca no Knowledge Catalog — `samples/discovery/agent.py` · `discovery_agent`
✓ Agente de referência monta ferramentas FunctionTool sobre conceitos de bundles BigQuery e ingestão web — `okf/src/reference_agent/agent.py` · `build_bq_agent`
✓ CLI de enriquecimento faz crawling web com limites de páginas, hosts permitidos, prefixo de caminho e profundidade de saltos — `okf/src/reference_agent/cli.py` · `_collect_seeds`
✓ Regenera automaticamente arquivos index.md de diretórios de um bundle, sintetizando descrições com modelo — `okf/src/reference_agent/bundle/index.py` · `regenerate_indexes`
✓ Memória de políticas em Firestore com busca vetorial por similaridade (cosine) e pós-filtro em Python — `samples/policy-as-code-agent/policy_as_code_agent/memory.py` · `find_policy_in_memory`
✓ Agente policy-as-code gera código de política via LLM, valida segurança do código gerado e roda simulação sobre metadados do GCS — `samples/policy-as-code-agent/policy_as_code_agent/agent.py` · `run_policy_from_gcs`
✓ Entrypoint TypeScript do agente de enriquecimento é só um CLI cac com patches no ADK — `toolbox/enrichment/src/agent/main.ts` · `enrichCommand`
✗ Agente de governança tem plugin RAG de documentos com engine de similaridade e embedder Vertex — `samples/governance-agent/metadata_propagation/agent/plugins/document_rag_engine.py` · `document_rag_engine`

### googlefonts/silkscreen — descartar

- Código: 28 arquivos, 5 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: OFL (o OFL.txt na árvore, mas sem preprocessamento; o resumo indica ausência de licença detectada))
- Serve ao zylos: nada
- Já no plano: não

✓ Script de primeira execução que reescreve URLs do README e da licença OFL para o repositório clonado e fixa dependências com pip freeze — `scripts/first-run.py` · `touch`
✓ Mesmo script gera o marcador .init.stamp para não rodar novamente e sai se o repositório for o template upstream — `scripts/first-run.py` · `lose`
✓ Script que extrai familyName e a lista de fontes do sources/config.yaml com regex, sem parser YAML — `scripts/read-config.py` · `read`
✗ Árvore é essencialmente artefatos de fonte compilada (OTF/TTF/WOFF2) e arquivos de editor de fonte, sem código Rust ou de agente — `fonts/otf/Silkscreen-Regular.otf` · `Silkscreen-Regular.otf`
✗ Sem arquivo de licença detectado pelo resumo (apenas AUTHORS.txt/CONTRIBUTORS.txt na árvore), e nenhum teste, API ou serviço — `README.md` · `README.md`
✗ CI do template do googlefonts (build.yaml) herdado, não é pipeline do projeto em si — `.github/workflows/build.yaml` · `build.yaml`

### guizsantos/portaldatransparencia — descartar

- Código: 11 arquivos, 52 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um cliente HTTP específico de uma API pública brasileira, em Python. O mecanismo equivalente no zylos (ferramenta http.requisitar e importação de OpenAPI no item 28.8) já cobre consumir APIs REST com header de autenticação; e o parsing de Swagger do scraping.py é inferior ao que o 28.8 propõe importar de OpenAPI estruturado.
- Já no plano: 28.7 (http.requisitar), 28.8 (importar OpenAPI), 28.9/28.10 (integrações e teste)

✓ Classe fachada que instancia ~23 subclientes da API do Portal da Transparência, cada um recebendo o token — `portaldatransparencia.py` · `PortalDaTransparencia`
✓ Cliente base que monta a URL a partir de base_url e endpoint, autentica com o cabeçalho 'chave-api-dados' e lança RequestException em status não-ok — `portaldatransparencia.py` · `_request`
✓ Montagem manual de query string a partir de um dict, escapando '/' como %2F e pulando chaves nulas ou 'self' — `portaldatransparencia.py` · `_query_string`
✓ Métodos wrappers tipados por endpoint da API, como consulta de sanções do CEIS por nome/CNPJ/órgão — `portaldatransparencia.py` · `ceis`
✓ Script de geração de código que parseia um dump HTML do Swagger (api-docs.html) com BeautifulSoup para produzir os métodos do cliente automaticamente — `webscraping/scraping.py` · `endpoints`
✗ Arquivo de suporte: cópia local da página do Swagger UI da API, não código executável do projeto — `webscraping/api-docs.html`

### hackernews/api — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém somente dois arquivos, LICENSE e README.md, sem nenhum código-fonte — `README.md` · `README.md`
✗ O resumo declara 2 arquivos e 0 KB de tamanho, com linguagens de código inexistentes (nenhum byte de código) — `LICENSE` · `LICENSE`
✗ Não há trechos de arquivos centrais: a seção de trechos indica explicitamente que nenhum arquivo de código foi encontrado — `README.md` · `README.md`

### hanmertens/dary_heap — descartar

- Código: 19 arquivos, 87 KB; linguagens: rs 5 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: Nada. É uma estrutura de dados pura (heap d-ário) sem conexão com agentes, RAG, MCP, sandbox ou qualquer fase do plano; no máximo um detalhe interno de fila de prioridade, que a std já cobre.
- Já no plano: não

✓ Implementa uma fila de prioridade max-heap d-ária com aridade parametrizada por constante de tipo (d de 2 a 8), como substituto do BinaryHeap da std — `src/lib.rs` · `DaryHeap`
✓ Expõe aliases de tipo para cada aridade (binária até octonária), no_std, com feature unstable_nightly para especializações — `src/lib.rs` · `QuaternaryHeap`
✓ Benchmarks com criterion comparando push/pop/append/extend entre std e as oito aridades — `criterion/dary_heap.rs` · `heap_bench`
✓ Fuzz target que valida o invariante do heap após push, pop, peek_mut, append, retain e into_sorted_vec para cada aridade — `fuzz/fuzz_targets/dary_heap.rs` · `assert_valid_state`
✓ Script que sincroniza o código-fonte com o binary_heap da biblioteca padrão do Rust aplicando patches do repositório do rustc — `scripts/sync.sh` · `patch`
✗ Teste de crash herdado dos testes da std para pânico/abort em operações do heap — `tests/binary_heap/crash_test.rs` · `crash_test`

### harvard-edtech/zaccl — descartar

- Código: 330 arquivos, 83 KB; linguagens: js 60 arq., ts 57 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Função initZoomAPI valida credenciais de três formas (JWT key+secret, token fixo, OAuth server-to-server) e monta uma instância de API do Zoom — `src/index.ts` · `initZoomAPI`
✓ Fábrica genVisitEndpoint recebe a configuração e produz a função de requisição usada por todas as categorias de endpoints — `src/index.ts` · `genVisitEndpoint`
✓ Categoria de endpoints de gravações na nuvem com paginação via callback onNewPage e recuperação automática de gravação quando Zoom retorna 404-3301 — `lib/endpoints/ECatCloudRecording.js` · `ECatCloudRecording`
✓ Categoria de reuniões com create/update/delete/get e mapeamento de erros do Zoom (errorMap) por código HTTP e código interno — `lib/endpoints/ECatMeeting.js` · `ECatMeeting`
✓ Classe de erro própria com códigos tipados (ex.: CredentialsNotIncluded, InvalidMeetingId, NotFoundAndUnrecoverable) — `lib/shared/classes/ZACCLError.js` · `ZACCLError`
✓ Helper de requisição com suporte a throttle control (minMsBetweenPageRequests) e cabeçalhos de limite do Zoom — `lib/shared/helpers/sendZoomRequest.js` · `sendZoomRequest`
✓ Categorias de endpoints para usuários e webinars do Zoom, incluindo promover usuário a licença, licença de webinar, painelistas e relatórios de participantes — `lib/endpoints/ECatUser.js` · `ECatUser`

### hashgraph/hedera-sdk-js — descartar

- Código: 1467 arquivos, 14 KB; linguagens: js 400 arq., ts 62 arq., sh 11 arq., mjs 5 arq., cjs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ SDK expõe Client de Node e transporte HTTP próprio para falar com a rede Hedera — `src/index.js` · `NodeClient`
✓ Código gerado de protobuf para os tipos de transação da rede, com patch para Long.js — `packages/proto/src/index.js` · `Reader`
✓ Servidor JSON-RPC (Express) apenas para o TCK, suíte de conformidade do SDK — `tck/server.ts` · `JSONRPCServer`
✓ Descoberta dinâmica de métodos de teste por glob de arquivos do diretório de métodos — `tck/methods/index.ts` · `allMethods`
✓ Wrapper estruturado de access list EIP-2930 sobre a tupla de fio RLP — `src/AccessListItem.js` · `AccessListItem`
✓ Modelo imutável de autorização EIP-7702 com conversão de/para tupla — `src/Authorization.js` · `Authorization`
✗ Pacote de criptografia implementa chaves e mnemônicos Ed25519/ECDSA específicos de carteira — `packages/cryptography/src/index.js` · `Ed25519PrivateKey`

### host-oman/libraqm — descartar

- Código: 84 arquivos, 108 KB; linguagens: h 2 arq., py 1 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa layout de texto complexo com runs e glifos, combinando bidi e shaping sobre FreeType e HarfBuzz — `src/raqm.c` · `raqm_layout`
✓ API pública de criação e destruição com contagem de referências do objeto de layout — `src/raqm.c` · `raqm_create`
✓ Converte índice do texto em posição (x, y) e vice-versa, para cursores de edição — `src/raqm.h` · `raqm_index_to_position`
✓ Define direção de parágrafo incluindo vertical top-to-bottom — `src/raqm.h` · `raqm_set_par_direction`
✓ Gera tabela compactada de quebra de grafemas a partir dos dados Unicode via download do UCD — `scripts/gen-grapheme-data.py` · `build_grapheme_break_data`
✓ Dados gerados de propriedades de quebra de grafema (Unicode 17) embutidos em C — `src/grapheme-data.h` · `_raqm_grapheme_t`
✓ Suporta backend alternativo SheenBidi no lugar do FriBidi via compilação condicional — `src/raqm.c` · `RAQM_SHEENBIDI`
✗ Suite de testes com fixtures de direção, posições de cursor e fontes de teste — `tests/raqm-test.c` · `raqm-test.c`

### hsivonen/utf16_iter — descartar

- Código: 16 arquivos, 27 KB; linguagens: rs 7 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (arquivos LICENSE-APACHE e LICENSE-MIT; sem licença única))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece iteração por char sobre slices de u16 com UTF-16 potencialmente inválido, substituindo erros por U+FFFD, com #![no_std] e #![forbid(unsafe_code)] — `src/lib.rs` · `Utf16CharsEx`
✓ Trait de conveniência que adiciona chars() e char_indices() a slices de u16 — `src/basic.rs` · `Utf16CharsEx`
✓ Decodificação UTF-16 com handler plugável que mapeia BMP, par de surrogates e erro para um tipo Output genérico — `src/handler.rs` · `Utf16Handler`
✓ Iteradores double-ended e fused que emitem char com posição em unidades de código, com método offset() — `src/indices.rs` · `Utf16CharIndicesWithHandler`
✓ Macro que gera pares de iteradores (chars e char_indices) a partir de um handler sem argumentos — `src/macros.rs` · `named_iterators_from_no_argument_handler`
✓ Modo alternativo que reporta erro tipado (um Utf16CharsError por surrogate não pareado) em vez de substituir por U+FFFD — `src/report.rs` · `ErrorReportingUtf16Chars`
✓ Alvo de fuzz que compara Utf16Chars com decode_utf16 da std sobre dados arbitrários — `fuzz/fuzz_targets/compare_std.rs` · `fuzz_target`

### hsivonen/utf8_iter — descartar

- Código: 17 arquivos, 49 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT presentes; COPYRIGHT da Mozilla Foundation))
- Serve ao zylos: No máximo serviria como dependência de baixo nível se o zylos um dia precisar decodificar bytes UTF-8 com tolerância a erro acima do que a std oferece (ex.: streaming de rede bruta); nada no plano atual pede isso.
- Já no plano: não

✓ Crate no_std que fornece iteração por char sobre &[u8] potencialmente UTF-8 inválido, seguindo o padrão WHATWG (String::from_utf8_lossy) — `src/lib.rs` · `Utf8CharsEx`
✓ Trait de handler pluggável que mapeia sequências de 1 a 4 bytes e erro para um tipo de saída arbitrário, permitindo fundar lookups no decoder — `src/handler.rs` · `Utf8Handler`
✓ Handler padrão que produz char com REPLACEMENT_CHARACTER em erro WHATWG — `src/basic.rs` · `DefaultHandler`
✓ Variante que reporta erros como Result<char, Utf8CharsError> em vez de substituir — `src/report.rs` · `ErrorReportingUtf8Chars`
✓ Iteradores com índices de byte derivados da implementação CharIndices da std do Rust — `src/indices.rs` · `Utf8CharIndicesWithHandler`
✓ Iterador sobre &str garantidamente bem-formado com método next_with_minimum_lead para pular até lead byte mínimo — `src/str.rs` · `CharsWithHandler`
✓ Macro que gera pares de iteradores (chars e char_indices) a partir de um handler sem argumentos — `src/macros.rs` · `named_iterators_from_no_argument_handler`
✓ Fuzz target que compara o comportamento com String::from_utf8_lossy da std, direta e reversamente — `fuzz/fuzz_targets/compare_std.rs` · `fuzz_target`

### hsivonen/write16 — descartar

- Código: 7 arquivos, 6 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Define a trait pública Write16, análoga UTF-16 de core::fmt::Write, com métodos write_slice, write_char e size_hint — `src/lib.rs` · `Write16`
✓ Implementa Write16 para alloc::vec::Vec<u16> sob a feature alloc, incluindo codificação manual de surrogate pairs (0xD7C0/0xDC00) — `src/lib.rs` · `write_char`
✓ Implementa Write16 para SmallVec sob a feature smallvec, com reserve no size_hint — `src/lib.rs` · `write_slice`
✓ Implementa Write16 para ArrayVec<u16, CAP> sob a feature arrayvec, retornando core::fmt::Error quando não há capacidade — `src/lib.rs` · `try_extend_from_slice`
✓ Crate no_std com features opcionais alloc, arrayvec e smallvec declaradas via cfg — `src/lib.rs` · `extern crate alloc`
✓ Contém testes unitários que verificam a escrita de BMP e de chars fora do BMP ('☃', '😊') para os três containers — `src/lib.rs` · `test_vec`
✗ Licenciamento duplo Apache-2.0/MIT declarado no cabeçalho do código e nos arquivos LICENSE-APACHE e LICENSE-MIT da raiz — `LICENSE-MIT` · `write_slice`

### hyperium/hyper-util — descartar

- Código: 64 arquivos, 65 KB; linguagens: rs 46 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada que o plano não cubra: o gateway do zylos (F18.5, tower-http) já opera na mesma stack hyper/tower, e os itens de rede (http.requisitar no 28.7, egress no 14.3) não precisam de pool/connector próprios do hyper-util.
- Já no plano: não (coberto implicitamente pela stack hyper/tower já usada no gateway; F18.5 e 28.7 tratam a camada HTTP do lado do zylos)

✓ Crate de utilidades para hyper com feature flags (client, server, service, tokio, tracing) e componentes de runtime TokioExecutor/TokioIo — `src/lib.rs` · `TokioExecutor`
✓ Implementação de cliente HTTP legado com builder, pool e conectores — `src/client/legacy/mod.rs` · `Client`
✓ Abstração de conexão com metadados (ALPN, proxy) e mecanismo de PoisonPill para não reusar conexão contaminada no pool — `src/client/legacy/connect/mod.rs` · `PoisonPill`
✓ Suporte a proxy SOCKS v4 e v5 no cliente — `src/client/legacy/connect/proxy/socks/v5/mod.rs` · `strip_ipv6_brackets`
✓ Servidor HTTP/1 ou HTTP/2 automático com detecção de versão e suporte a upgrades — `src/server/conn/auto/mod.rs` · `serve_connection_with_upgrades`
✓ Encerramento gracioso de servidor — `src/server/graceful.rs` · `GracefulShutdown`
✓ Ponte Tower-to-Hyper para reusar middleware tower dentro do hyper — `src/service/glue.rs` · `TowerToHyperService`
✓ Pool de conexões componível em camadas (cache, map, negotiate, singleton) — `src/client/pool/mod.rs` · `singleton`

### hypertidy/manifoldr — descartar

- Código: 58 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote R que conecta a bancos Manifold GIS via ODBC, não código Rust nem agentes — `R/odbc.r` · `odbcConnectManifold`
✓ Função de leitura de banco espacial do Manifold — `R/manifold_sf.r` · `mfd_read_db`
✓ Conversão de WKT/CRS para proj4, utilidade de projeção cartográfica — `R/projection.r` · `wktCRS2proj4`
✓ Componentes de desenho/imagem do Manifold expostos como classes S4 do pacote — `R/components.r` · `Drawing`
✓ Testes de leitura espacial, único conteúdo de teste real do pacote — `tests/testthat/testthat_read_spatial.r` · `testthat`
✓ Sem nenhum byte de código compilado/relevante e nenhum arquivo de licença — `DESCRIPTION` · `manifoldr`

### idigbio/idigbio-search-api — descartar

- Código: 128 arquivos, 15 KB; linguagens: js 39 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Koa com rotas registradas para controllers de busca, view, manage, mapping e summary — `src/app.js` · `app`
✓ Encerramento gracioso em SIGTERM/SIGINT fechando o servidor HTTP/HTTP2 — `index.js` · `registerGracefulShutdown`
✓ Cache em duas camadas (memória local + Redis) com chave melhorada por versão e lastModified — `src/cache.js` · `improveKey`
✓ Chave de cache embutida com versão do pacote e timestamp de lastModified para cache busting — `src/cache.js` · `wrap`
✓ Cliente Elasticsearch com hosts embaralhados e validação da existência dos índices — `src/esclient.js` · `validateConfigAsync`
✓ Pool de conexões Redis que promisifica todos os comandos do protocolo — `src/redisclient.js` · `promisifyFromPool`
✓ Loop de atualização de lastModified/índices de termos a cada 5 minutos como warmup — `src/app.js` · `updateLastModifiedLoop`
✓ Rota de health expondo versão, índice, limites e hostname — `src/api.js` · `api`

### inspirehep/rest-api-doc — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.txt: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike 4.0 International, conforme LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Licença é ShareAlike 4.0 (CC BY-SA), o que contaminaria código derivado copiado literalmente — `LICENSE.txt` · `Attribution-ShareAlike 4.0 International`
✗ A árvore contém apenas três arquivos, nenhum de código ou configuração — `README.md` · `README`
✗ O repositório é documentação de API pública do INSPIRE-HEP, não um componente executável — `README.md` · `README`
✗ Sem trechos de código: o resumo confirma 'nenhum arquivo de código encontrado' e nenhuma linguagem com bytes — `README.md` · `README`

### isaacs/node-graceful-fs — descartar

- Código: 34 arquivos, 27 KB; linguagens: js 6 arq., sh 2 arq.; licença detectada: LICENSE.md: # Blue Oak Model License  (modelo: Blue Oak Model License (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Fila compartilhada que enfileira e refaz chamadas de fs que falham com EMFILE ou ENFILE, com timeout total de 60 segundos — `graceful-fs.js` · `enqueue`
✓ Reembala fs.readFile/writeFile/appendFile/copyFile/readdir/open para repetir automaticamente em EMFILE/ENFILE — `graceful-fs.js` · `patch`
✓ No Windows, fs.rename é refeito com backoff crescente por até 60 s em EACCES/EPERM/EBUSY (antivírus travando arquivos) — `polyfills.js` · `rename`
✓ Ignora silenciosamente EINVAL/EPERM/ENOSYS em chown/chmod quando não-root — `polyfills.js` · `chownErOk`
✓ Repete leituras que retornam EAGAIN até 10 vezes, na versão síncrona e assíncrona — `polyfills.js` · `readSync`
✓ Corrige uid/gid negativos retornados por versões antigas do Node em stat/lstat/fstat — `polyfills.js` · `statFix`
✓ Reimplementa ReadStream/WriteStream com abertura lazy para Node legado — `legacy-streams.js` · `legacy`
✓ Testes que executam cada arquivo de teste com e sem patch global, com --expose-gc e verificação de vazamento de memória — `test.js` · `tap`

### jeanyvesbrisset/react_repository_analysis — descartar

- Código: 2 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Busca commits das últimas 24 h do repositório facebook/react via API do GitHub — `react_repository_script.py` · `commits_params`
✓ Pagina a lista de contribuidores (100 por página) até acabar — `react_repository_script.py` · `all_contrib`
✓ Soma contribuições e lista contribuidores anônimos com rótulo anon-N — `react_repository_script.py` · `anonymous`
✓ Calcula a proporção de contribuidores com o mesmo número de contribuições — `react_repository_script.py` · `count_equals`
✓ Grava o resultado em JSON datado (react_contrib_YYYY-MM-DD.json) — `react_repository_script.py` · `json.dump`
✗ Só há 2 arquivos, incluindo um notebook Jupyter; sem testes, sem pacote, sem licença — `jupyter_notebook_react_contributions.ipynb` · `react_contributions`

### juliayxhuang/florida-man-api — descartar

- Código: 385 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que carrega um headlines.json e fatia por mês/dia em arquivos estáticos para servir como API no GitHub Pages — `build_api.py` · `build`
✓ Normaliza cada manchete para campos fixos (title, url, source, date, keywords) com imagem opcional — `build_api.py` · `clean`
✓ Aceita múltiplas formas de JSON de entrada (lista pura ou chaves headlines/items/articles/data/results) — `build_api.py` · `load_headlines`
✓ Escreve JSON compactado (sem espaços, ensure_ascii=False) criando diretórios conforme necessário — `build_api.py` · `write_json`
✓ Gera índices por mês e um índice geral com total, datas e endpoints documentados — `build_api.py` · `build`
✓ Descarta e conta entradas com data ausente ou fora do formato YYYY-MM-DD — `build_api.py` · `build`
✗ Saída é só dados estáticos (385 arquivos JSON sob api/MM/DD.json), sem servidor nem lógica de API em execução — `api/01/index.json` · `index.json`

### kaggle/kaggle-api — descartar

- Código: 154 arquivos, 662 KB; linguagens: py 8 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada direto no núcleo; no máximo seria uma integração/ferramenta opcional de datasets via API do Kaggle, que o item 28.8 (importar OpenAPI) já cobre de forma genérica. A pasta `skills/` é documentação de skill, não mecanismo reaproveitável.
- Já no plano: 28.8, 28.9 (F28B cobre integrações de API de terceiros de forma genérica)

✓ CLI em Python com subparsers para competições, datasets, kernels, models, busca, quota e auth, roteando cada comando para métodos do objeto global `api` — `src/kaggle/cli.py` · `parse_competitions`
✓ Autenticação automática na importação do pacote, autenticando o singleton da API no import — `src/kaggle/__init__.py` · `KaggleApi`
✓ Tratamento de erro no CLI: limpa username em cache de access token em 401 e imprime ajuda de autenticação — `src/kaggle/cli.py` · `print_auth_help`
✓ Modelos de domínio são wrappers sobre dicionários JSON com parsing de datas e tamanhos de arquivo — `src/kaggle/models/kaggle_models_extended.py` · `ResumableUploadResult`
✓ Modelo de upload de arquivo com token de upload reutilizável entre requisições, gerado por Swagger — `src/kaggle/models/upload_file.py` · `UploadFile`
✓ Contorno de bug do argparse para permitir posição + subparsers no comando `competitions pages`, com preservação de opções do parser pai — `src/kaggle/cli.py` · `_DefaultListSubParsersAction`
✗ Suite de testes unitários ampla (mais de 90 arquivos) cobrindo CLI, download com retomada, retry-after e extração segura de tar — `tests/unit/test_download_resume.py` · `conftest`

### ligurio/semgrep-rules — descartar

- Código: 208 arquivos, 11 KB; linguagens: lua 77 arq., c 12 arq., py 10 arq., go 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: são regras estáticas para Lua/C/Python de outros projetos. A ideia tangencial de usar Semgrep como ferramenta de auditoria de código do agente já está coberta de forma mais ampla pelas fases de segurança e revisão do plano.
- Já no plano: não

✓ Coleção de regras Semgrep para Lua (geradas a partir de lua-pitfalls), C (API do Lua e libc) e testes de flakiness em Python/Go — `rules/lua/basic/L1001.yaml` · `L1001`
✓ Regras detectam uso de índice 0 na API C do Lua (lua_tostring, lua_getfield etc.) com casos positivos e negativos — `rules/c/lua_capi_arg_index.c` · `lua_capi_arg_index`
✓ Regras de API C do Lua deprecada por versão (5.1 a 5.4), com exemplos ok/ruleid — `rules/c/lua_capi_deprecated_51.c` · `lua_capi_deprecated_51`
✓ Regras de flakiness em testes Python: sleep síncrono, seed dependente de tempo, comparação de floats, retries ausentes — `rules/python/flakiness/sync_sleep.py` · `sync_sleep`
✓ Servidor HTTP em Go que carrega YAML de regras e serve pacotes por rota /r/ e /p/ — `tools/server/main.go` · `rulesHandler`
✓ Gerador de tabela Markdown das regras a partir dos YAML, com metadados impact/confidence — `tools/rules_table_generator.py` · `rule_cell`
✓ Regra genérica de 'bad words' e detecção de CLOCK_REALTIME vs CLOCK_MONOTONIC em C — `rules/c/libc_clock.c` · `realtime_clock`

### lokathor/tinyvec — descartar

- Código: 38 arquivos, 147 KB; linguagens: rs 19 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 / MIT / Zlib (arquivos LICENSE-APACHE.md, LICENSE-MIT.md e LICENSE-ZLIB.md na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece três tipos de vec-like 100% seguros: ArrayVec (array fixo), SliceVec (slice emprestada) e TinyVec (enum Inline/Heap que transborda para o heap) — `src/lib.rs` · `TinyVec`
✓ Define a trait de arrays com capacidade em tempo de compilação e item exigindo Default — `src/array.rs` · `Array`
✓ ArrayVec guarda len em u16 e um array backing, com Index/Deref para emular a API de Vec — `src/arrayvec.rs` · `ArrayVec`
✓ SliceVec é um vec sobre uma slice mutável emprestada, com push que entra em pânico ao estourar capacidade — `src/slicevec.rs` · `SliceVec`
✓ TinyVec alterna Inline(ArrayVec) e Heap(Vec) via macro impl_mirrored que espelha chamadas entre variantes — `src/tinyvec.rs` · `TinyVecConstructor`
✓ Implementa Serialize/Deserialize condicionais a features (serde, borsh, bin-proto, schemars, arbitrary) — `src/arrayvec.rs` · `ArrayVecDrain`
✓ Função cautious_capacity limita pré-alocação com comprimento não confiável vindo da rede para evitar DoS de alocação — `src/tinyvec.rs` · `cautious_capacity`
✓ O crate inteiro usa #![forbid(unsafe_code)] e tem suporte a no_std — `src/lib.rs` · `ArrayVec`

### lukeapage/pngjs — descartar

- Código: 239 arquivos, 22 KB; linguagens: js 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Decodifica pixels PNG por profundidade de bits e tipo de cor, com suporte a interlace via iteradores de passes — `lib/bitmapper.js` · `dataToBitMap`
✓ Reempacota dados de imagem convertendo entre tipos de cor (grayscale, RGB, RGBA) e profundidades 8/16 bits com fundo para alfa removido — `lib/bitpacker.js` · `getRGBA`
✓ Implementa stream de leitura com fila de requisições de comprimento fixo ou mínimo sobre buffers acumulados — `lib/chunkstream.js` · `ChunkStream`
✓ Define constantes do formato PNG: assinatura, tipos de chunk (IHDR, IDAT, PLTE, tRNS, gAMA) e mapa de tipo de cor para bytes por pixel — `lib/constants.js` · `COLORTYPE_TO_BPP_MAP`
✓ Calcula CRC32 com tabela pré-computada para validar chunks — `lib/crc.js` · `CrcCalculator`
✓ Aplica os 5 filtros de linha do PNG (none, sub, up, avg, paeth) escolhendo por linha o de menor soma heurística na codificação — `lib/filter-pack.js` · `filterPaeth`
✓ Parse de filtros síncrono usando SyncReader e Buffer.concat do resultado — `lib/filter-parse-sync.js` · `process`

### m-media-group/covid-19-api — descartar

- Código: 12 arquivos, 19 KB; linguagens: py 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Baixa séries temporais CSV do repositório CSSEGISandData/COVID-19 e agrega somas por país e província em dicionários aninhados — `lambda_functions/all/main.py` · `proccessMain`
✓ Transforma colunas de data do formato '%m/%d/%y' em '%F' acumulando totais por data — `lambda_functions/all/main.py` · `converted_dates`
✓ Busca dados diários do JHU com data de ontem e soma confirmed/deaths/recovered por região — `lambda_functions/all/main.py` · `proccessLatestFromJHU`
✓ Faz download de CSV de opendata.arcgis.com e agrega casos mais recentes por país — `lambda_functions/all/main.py` · `proccessLatest`
✓ Baixa JSON de países com população do repositório country-json e cacheia em /tmp/countries.json — `lambda_functions/all/get_countries.py` · `proccessCountries`
✓ Cache de resultados escritos como JSON em arquivos '/tmp/history-<status>.json' do contêiner Lambda — `lambda_functions/all/main.py` · `getRowsFromCsv`
✗ Empacotamento como função Lambda com container image e AWS SAM — `lambda_functions/all/Dockerfile` · `template.yaml`

### mapika/decider — descartar

- Código: 178 arquivos, 84 KB; linguagens: py 86 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência com CUDA graphs por bucket de forma (B, T) para um modelo de decisão — `decider/engine.py` · `Engine`
✓ Motor de serving v2 que captura toda a grade de buckets no warmup e depois sela, sem capturas em tempo de requisição — `decider/engine_v2.py` · `EngineV2`
✓ Motor GGUF sobre llama.cpp que projeta logits apenas nas letras das opções nos slots de resposta — `decider/engine_gguf.py` · `GGUFEngine`
✓ Planejamento de batching exato por programação dinâmica sobre custo em token-unidades — `decider/batching.py` · `plan_batches`
✓ Registro de tarefas de datasets públicos para treino/avaliação do classificador — `decider/data/core.py` · `task`
✓ Ajuste de temperatura por tipo de resposta via NLL com busca de seção áurea — `decider/calibrate.py` · `fit_by_type`
✓ Benchmark de otimizações (eager vs CUDA graph vs torch.compile) sobre buckets fixos — `decider/bench/engine.py` · `_cli`

### mathdroid/covid-19-api — descartar

- Código: 51 arquivos, 6 KB; linguagens: ts 37 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Endpoint raiz responde com JSON estático de URLs e status 'not maintained'; lógica real de totais está toda comentada — `api/index.ts` · `getTotalConfirmed`
✓ Endpoint de confirmados retorna objeto vazio, com todo o corpo comentado — `api/confirmed/index.ts` · `shouldGroupByCountryRegion`
✓ Lista de países retorna array vazio, com o mapeamento para ISO2/ISO3 comentado — `api/countries/index.ts` · `availableCountries`
✓ Endpoint de mortos retorna array vazio com o pipeline de normalização comentado — `api/deaths/index.ts` · `matchCountryCode`
✓ Endpoint de recuperados ainda busca planilha JHU e normaliza chaves por país — `api/recovered/index.ts` · `fetchFeatures`
✓ Endpoint de países 404 sempre, com o bloco try de agregação inteiro comentado — `api/countries/[country]/index.ts` · `getTotalRecovered`
✓ Handler raw de série temporal repassa query com filtro SQL-like ao endpoint externo — `api/raw/cases-time/index.ts` · `createSortQuery`
✓ Cache simples de URL com fetch com retry para o resumo diário — `util/cacheurl.ts` · `dailyUrl`

### microsoft/mimalloc — descartar

- Código: 686 arquivos, 115 KB; linguagens: h 47 arq., c 42 arq., rs 7 arq., sh 4 arq., swift 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como dependência externa opcional (`MiMalloc` como global_allocator) para reduzir fragmentação e RSS do gateway/daemon em execuções longas; nada do mecanismo interno (páginas, arenas, override de malloc) é reaproveitável no código do zylos.
- Já no plano: não

✓ Fornece um global allocator Rust (`MiMalloc`) que despacha `alloc`/`dealloc`/`realloc` para as funções `mi_*` da biblioteca C, com caminho rápido para blocos pequenos — `contrib/rust/src/lib.rs` · `MiMalloc`
✓ Expondo heaps de primeira classe e arenas como tipos Rust seguros sobre a API C — `contrib/rust/src/lib.rs` · `Heap`
✓ Bindings brutos declarando toda a API C do mimalloc (v3.7.2), incluindo opções de runtime, heaps, arenas e estatísticas — `contrib/rust/sys/src/lib.rs` · `mi_heap_t`
✓ Implementa alocação alinhada com fast path natural, over-allocation para alinhamentos grandes e ajuste de ponteiro dentro do bloco — `src/alloc/alloc-aligned.c` · `mi_theap_malloc_zero_aligned_at`
✓ Caminho lento de alocação busca página com blocos livres nas filas, com score adaptativo de reuso de páginas revividas por frees entre threads — `src/alloc/alloc-generic.c` · `mi_page_queue_find_free_ex`
✓ Sobrescreve malloc/free do sistema via aliasing de GCC/Clang, interposition no macOS e override do CRT no Windows — `src/alloc/alloc-override.c` · `MI_INTERPOSE_DECLS`
✓ Permite compilar a biblioteca inteira como um único arquivo incluído para link estático e override — `src/static.c` · `MI_MALLOC_OVERRIDE`
✓ Estatísticas do processo exportáveis em JSON, úteis para diagnóstico de memória — `contrib/rust/src/lib.rs` · `stats_json`

### mpi4py/mpi4py — descartar

- Código: 517 arquivos, 28 KB; linguagens: py 127 arq., h 57 arq., sh 30 arq., c 9 arq., ps1 1 arq.; licença detectada: LICENSE.rst: Copyright (c) 2026, Lisandro Dalcin  (modelo: BSD-style (Copyright Lisandro Dalcin em LICENSE.rst))
- Serve ao zylos: Nada diretamente: é Python/C para HPC com MPI, não Rust, e nenhum mecanismo (pool distribuído, binding C, DLL path) atende necessidade do plano que não esteja já coberta de forma mais adequada.
- Já no plano: não

✓ Executor de código via linha de comando que roda scripts/módulos e aborta o programa MPI em exceção não tratada — `src/mpi4py/run.py` · `run_command_line`
✓ Pool de workers MPI estilo futures: rank 0 submete tarefas aos demais processos do COMM_WORLD — `src/mpi4py/futures/__main__.py` · `SharedPoolCtx`
✓ Entry point dedicado para processos workers do pool distribuído — `src/mpi4py/futures/server.py` · `server_main`
✓ Localiza e registra diretórios de DLL do MPI (Intel MPI, MS-MPI, mpi_abi) no PATH do Windows em tempo de importação — `src/_mpi_dll_path.py` · `_mpi_dll_directories`
✓ Camada de compatibilidade da API C do Python (Py_LIMITED_API) com resolução dinâmica de símbolos via GetProcAddress no Windows — `src/pyapicompat.h` · `PyMPI_LoadDLLSymbol`
✓ Agregador de cabeçalhos C da camada de binding (config, defines, fallback, mpiabi, mpiapi) — `src/lib-mpi.h` · `PyMPI_LIBMPI_H`
✓ Testes de inicialização/finalização do MPI parametrizados por nível de threads, erros e buffers via mpiexec — `demo/init-fini/run.sh` · `test_0.py`

### mquan/cortex — descartar

- Código: 27 arquivos, 19 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cortex é um wrapper imutável de estado com atualização por diffs e callback, dependendo da biblioteca deep-diff — `src/immutable_wrapper.js` · `ImmutableWrapper`
✓ Aplica diffs recursivamente por caminhos aninhados criando nova árvore de wrappers — `src/change_handler.js` · `ChangeHandler`
✓ Pub/sub interno simples com tópicos para propagar atualizações entre instâncias — `src/pubsub.js` · `PubSub`
✓ Wrappers de array geram diffs com path -1 para push/pop/splice sem mutação in-place — `src/wrappers/array_wrapper.js` · `ArrayWrapper`
✓ Wrapper de objeto expõe keys/values/merge como diffs — `src/wrappers/object_wrapper.js` · `ObjectWrapper`
✓ Classe principal estende ImmutableWrapper, agrupa diffs via setTimeout e recria o Cortex a cada lote — `src/cortex.js` · `Cortex`
✓ Projeto em JS com build via gulp/browserify e exemplos React, sem nenhum código Rust ou de agentes — `gulpfile.js` · `scripts`

### msxdos/ntapi — descartar

- Código: 47 arquivos, 175 KB; linguagens: rs 37 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE unificado))
- Serve ao zylos: Nada diretamente: é um crate de bindings tipados para a API NT, útil apenas como dependência pronta se o F17.10 (sandbox nativo do Windows com token restrito e Job Object) precisar de chamadas NT fora do `windows`/`windows-sys`. Não há mecanismo, algoritmo ou arquitetura a assimilar.
- Já no plano: 17.10 e 32.5 (sandbox nativo do Windows) cobrem o único ponto de contato possível; nada no índice precisa deste crate além de eventual dependência

✓ Macro EXTERN gera declarações `extern` vinculadas a ntdll (feature user) ou ntoskrnl (feature kernel), sem implementar nenhuma função — `src/macros.rs` · `EXTERN`
✓ Macros STRUCT/UNION/BITFIELD apenas declaram tipos C (structs #[repr(C)], unions e accessors de bitfield) para layout de estruturas NT — `src/macros.rs` · `BITFIELD`
✓ Define tipos base NT como CLIENT_ID/CLIENT_ID64 e helpers de NTSTATUS (NT_FACILITY, WIN32_FROM_NTSTATUS) — `src/ntapi_base.rs` · `WIN32_FROM_NTSTATUS`
✓ Declara protótipos de APIs de depuração do Windows (NtCreateDebugObject, NtWaitForDebugEvent, DbgUiContinue) e tipos DBGKM_* — `src/ntdbg.rs` · `NtWaitForDebugEvent`
✓ Arquivo de ~105 KB só com constantes, enums, structs e protótipos EXTERN de APIs de execução/processo (NtCreateEvent, NtCreateMutant, NtCreateTimer, boot entries) — `src/ntexapi.rs` · `NtCreateMutant`
✓ Enumera classes de informação de arquivo e structs FILE_*_INFORMATION para APIs de E/S NT — `src/ntioapi.rs` · `FILE_INFORMATION_CLASS`
✓ Define estados de thread e motivos de espera do kernel (KTHREAD_STATE, KWAIT_REASON) e protótipos como NtYieldExecution — `src/ntkeapi.rs` · `KWAIT_REASON`
✗ Testes garantem layout de memória dos structs por arquitetura (x86, x86_64, aarch64) — `tests/layout_x86_64.rs` · `layout_x86_64`

### myrrlyn/funty — descartar

- Código: 24 arquivos, 70 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define trait Fundamental que encapsula conversões numéricas dos tipos primitivos do Rust — `src/lib.rs` · `Fundamental`
✓ Define trait Numeric que unifica inteiros e flutuantes com operações aritméticas e conversão para bytes — `src/num.rs` · `Numeric`
✓ Gera traits via macro que apenas repassa os métodos da biblioteca padrão do Rust — `src/macros.rs` · `new_trait`
✓ Implementa wrapper Pointer<T, P> tipado por permissão Shared/Unique sobre ponteiros crus — `src/ptr.rs` · `Pointer`
✓ Define trait Permission com tipos associados Ptr e Ref para modelar acesso const/mut em tempo de tipos — `src/ptr.rs` · `Permission`
✓ Define trait Integral que repassa a superfície inteira de checked/saturating/wrapping dos inteiros — `src/num.rs` · `Integral`

### nabijaczleweli/safe-transmute-rs — descartar

- Código: 47 arquivos, 63 KB; linguagens: rs 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não faz parsing de formatos binários crus onde transmutação verificada traria ganho real; casos marginais (leitura de índices vetoriais do sqlite-vec ou buffers ONNX) usam crates prontos e o F22 não pede esse mecanismo. No máximo seria dependência utilitária, não base para nenhum item do plano.
- Já no plano: não

✓ Crate no_std com funções de transmutação verificada: conversão de slices de bytes em valores/sequências de tipos TriviallyTransmutable, com checagem de alinhamento e de limites — `src/lib.rs` · `transmute_many_pedantic`
✓ API de guards que define políticas de fronteira de tamanho (SingleValue, Pedantic, AllOrNothing, SingleMany, Permissive) retornando GuardError com required/actual/reason — `src/guard.rs` · `PedanticGuard`
✓ Checagem de alinhamento de memória que informa quantos bytes descartar do início do slice para tornar a conversão segura — `src/align.rs` · `check_alignment`
✓ Transmutação segura de bytes para bool validando que cada byte vale 0 ou 1 antes de reinterpretar, incluindo reuso do buffer do Vec — `src/bool.rs` · `transmute_bool_vec_pedantic`
✓ Erro tipado com variantes Guard/Unaligned/IncompatibleVecTarget/InvalidValue e caminhos de recuperação por cópia (copy/copy_unchecked) — `src/error.rs` · `UnalignedError`
✓ Operação inversa: reinterpretar valores arbitrários como bytes, com variante segura para tipos trivialmente transmutáveis — `src/to_bytes.rs` · `transmute_one_to_bytes`
✓ Transmutação de Vec para Vec reusando a alocação, recusada quando tamanho ou alinhamento dos tipos divergem — `src/full.rs` · `transmute_vec`
✓ Trait marcador unsafe impl que garante estaticamente que qualquer combinação de bits é valor válido do tipo — `src/trivial.rs` · `TriviallyTransmutable`

### netoferraz/py-lexml-acervo — descartar

- Código: 14 arquivos, 18 KB; linguagens: py 6 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Raspa metadados JSON-LD embutidos em páginas de URN do LexML com BeautifulSoup e retry com sleep — `download-metadados.py` · `get_metadata`
✓ Carrega NDJSON no Elasticsearch com bulk indexing e mapeamento de tipo de legislação pela URN — `pyes/load_into_es.py` · `get_legislation_keyword_type`
✓ Insere JSONs em TinyDB em lotes de 5000 registros — `dump-metadados-into-tinydb.py` · `insert_into_db`
✗ Cliente SRU/CQL que consulta a API do LexML com paginação automática e salva XML — `apis/acervo.py` · `LexmlAcervo.automatic_pagination`
✗ Converte XML do acervo em JSON extraindo campos Dublin Core (urn, dc:title, dc:date) — `apis/acervo.py` · `XmlToJson.parseToJson`
✗ Converte JSONs soltos em NDJSON para carga no ES — `convert-into-ndjson.py` · `(script de nível de módulo, sem funções)`
✗ Orquestra download por ano (1985-2020) com coleta de lixo explícita — `download-acervo.py` · `(script de nível de módulo, sem funções)`

### odds-api/odds-api — descartar

- Código: 112 arquivos, 101 KB; linguagens: ts 3 arq., py 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (mcp-server e sdks/typescript); sdks/r tem LICENSE próprio)
- Serve ao zylos: nada
- Já no plano: não (servidor MCP já é coberto pelo item 27A do F27, sem lacuna que este repo preencha)

✓ Cliente HTTP tipado em TypeScript com autenticação por X-API-Key/Bearer, tratamento de erro com status e corpo, e injeção de transport (fetch customizável) — `sdks/typescript/src/index.ts` · `OddsApiClient`
✓ Cliente Python equivalente usando urllib, com transport substituível e método find_best_odds que deduplica a melhor cotação por seleção — `sdks/python/src/odds_api/client.py` · `find_best_odds`
✓ Servidor MCP (~53 KB) que expõe ferramentas como odds_api.get_odds e odds_api.search_events via McpServer do SDK oficial em transporte stdio — `mcp-server/src/index.ts` · `createServer`
✓ Gerenciador de streams persistentes SSE/WebSocket com reconexão, limites rígidos de eventos/timeout e buffer limitado em memória — `mcp-server/src/index.ts` · `PersistentStreamManager`
✓ Mock completo do fetch da API com fixtures de eventos, orderbooks de exchange e prediction markets, ativado por ODDS_API_MOCK=1 — `sdks/typescript/src/mock.ts` · `oddsApiMockFetch`
✓ Script de fumaça que sobe um servidor HTTP local e roda todos os exemplos JavaScript e Python com o mock ligado — `scripts/smoke_examples.mjs` · `smokeMinimalRestJavascript`
✗ Grande volume de páginas de descoberta/SEO (docs/discovery-pages/) e arquivos para agentes (AGENTS.md, SKILL.md) sem lógica de produto adicional — `docs/discovery-pages/sports-betting-odds-api-with-mcp-server.md` · `README`

### open-telemetry/opentelemetry-specification — descartar

- Código: 352 arquivos, 14 KB; linguagens: py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como código, nada: só serve como material de leitura de especificação de telemetria (rastro/OTLP), que o plano já cobre com rastro próprio (14.6, 23.9, 30.7).
- Já no plano: não

✓ Gera a matriz de conformidade da especificação em Markdown a partir de YAML por linguagem, incluindo rust.yaml — `.github/scripts/compliance_matrix.py` · `MarkdownGenerator`
✓ Script de triagem que percorre issues abertas do GitHub e aplica o rótulo 'triage:followup' quando falta atividade há duas semanas — `.github/scripts/triage-helper/app.py` · `needs_followup`
✓ Monta uma linha de tempo de eventos e comentários de cada issue para decidir o follow-up — `.github/scripts/triage-helper/app.py` · `get_timeline`
✓ Estado do repositório é documental: modelos de dados de logs, métricas, traces, baggage e schemas versionados, sem biblioteca executável — `specification/logs/data-model.md` · `README.md`
✓ Propostas (OTEPs) cobrem visões e protocolos como OTLP, amostragem e compressão zstd, tudo em texto de especificação — `oteps/5321-otlp-zstd-compression.md` · `README.md`
✗ Automação de CI limitada a verificações de estilo, changelog e scorecard, não a runtime de telemetria — `.github/workflows/checks.yaml` · `zizmor.yml`

### openlegaldata/awesome-legal-data — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém um único arquivo, README.md, sem nenhuma linguagem de programação (0 bytes de código) — `README.md` · `(nenhum símbolo de código; não há funções, structs ou classes no trecho)`
✗ Nenhum arquivo de código-fonte encontrado no repositório (o resumo indica 'nenhum arquivo de código encontrado') — `README.md` · `(nenhum símbolo)`
✗ Sem arquivo de licença declarado, impedindo qualquer reaproveitamento de conteúdo — `README.md` · `(nenhum símbolo)`
✗ Tamanho total de 0 KB indica conteúdo mínimo ou vazio além do índice de links — `README.md` · `(nenhum símbolo)`
✗ Categoria antiga (DADOS_E_APIS) e veredito antigo (SKIP) sugerem que já foi avaliado como não aproveitável — `README.md` · `(nenhum símbolo)`

### polymarket/py-sdk — descartar

- Código: 459 arquivos, 45 KB; linguagens: py 197 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ SDK com clientes públicos e seguros (síncronos e assíncronos) para as APIs da Polymarket — `src/polymarket/clients/__init__.py` · `AsyncSecureClient`
✓ Configuração de ambiente com endereços de contratos, URLs CLOB/Gamma/relayer e chain_id — `src/polymarket/environments.py` · `_EnvironmentConfig`
✓ Sistema de paginação com cursor, detecção de limite de profundidade e exportação para Arrow/pandas/polars — `src/polymarket/pagination.py` · `Page`
✓ Hierarquia de erros tipados com retry_after e estado de rate limit anexado — `src/polymarket/errors.py` · `RateLimitError`
✓ Assinatura e credenciais de API com representação redigida (segredos mascarados no repr) — `src/polymarket/auth.py` · `BuilderApiKey`
✓ Camada interna de streams WebSocket com reconexão e heartbeat — `src/polymarket/_internal/streams/reconnect.py` · `Reconnect`
✗ Clientes de alta camada para ações de trading, relayer e perps — `src/polymarket/_internal/actions/orders/place.py` · `place_order`

### privatenumber/resolve-pkg-maps — descartar

- Código: 34 arquivos, 7 KB; linguagens: ts 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa resolveExports que interpreta o mapa de exports de um package.json, aceitando string, array ou objeto condicional, e valida que alvos começam com './' ou têm protocolo — `src/exports.ts` · `resolveExports`
✓ Implementa resolveImports para o campo imports do package.json, reutilizando a mesma resolução de condições e correspondência de caminhos — `src/imports.ts` · `resolveImports`
✓ Corresponde pedidos a entradas do mapa com suporte a padrão '*' e especificidade (posição do asterisco e tamanho da chave) — `src/utils/find-matching-map-entry.ts` · `findMatchingPath`
✓ Resolve condições como 'default' e 'node' recursivamente sobre string, array e objeto, rejeitando alvos com '..', 'node_modules' ou chaves numéricas — `src/utils/resolve-conditions.ts` · `resolveConditions`
✓ Define os códigos de erro espelhando os do Node (ERR_PACKAGE_PATH_NOT_EXPORTED etc.) — `src/utils/errors.ts` · `ERR_INVALID_PACKAGE_CONFIG`
✓ Cria erros tipados via createError usados por exports e imports — `src/utils/create-error.ts` · `createError`
✓ Lógica portada do resolvedor interno do Node (nodejs/node v18 internal/modules/esm/resolve.js), não um mecanismo novo — `src/exports.ts` · `resolveExports`
✗ Suíte de testes cobrindo fallback de arrays, curingas, condições e casos de erro para exports e imports — `tests/exports/star.ts` · `index`

### public-apis/public-apis — descartar

- Código: 23 arquivos, 18 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que baixa o diff de um PR via curl e extrai adições para validar links novos — `scripts/github_pull_request.sh` · `GITHUB_PULL_REQUEST`
✓ Validador em Python que checa formatação das tabelas Markdown (títulos, ordem alfabética, colunas, tamanho de descrição) — `scripts/validate/format.py` · `check_file_format`
✓ Verifica ordem alfabética das APIs dentro de cada categoria — `scripts/validate/format.py` · `check_alphabetical_order`
✓ Extrai URLs de texto com regex e verifica duplicatas e se os links respondem — `scripts/validate/links.py` · `find_links_in_text`
✓ Detecta respostas bloqueadas por proteção Cloudflare (403/503 com Server: cloudflare) para não marcar link como morto — `scripts/validate/links.py` · `has_cloudflare_protection`
✓ Usa user agents falsos aleatórios para evitar bloqueio por hosting — `scripts/validate/links.py` · `fake_user_agent`
✓ Workflow de CI que roda a validação de links em pushes e PRs — `.github/workflows/validate_links.yml` · `validate_links`

### pyo3/pyo3-async-runtimes — descartar

- Código: 46 arquivos, 133 KB; linguagens: rs 21 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos não embute Python nem expõe bindings Python; seus executores de código (F17) rodam WASM/WSL/sandbox nativo, não CPython hospedado. Só seria útil se o zylos um dia oferecesse um SDK em Python para escrever bots.
- Já no plano: não

✓ Converte awaitables de Python em futures de Rust e vice-versa, preservando event loop e contextvars via TaskLocals — `src/lib.rs` · `TaskLocals`
✓ Define uma trait genérica de runtime para plugar qualquer executor async de Rust — `src/generic.rs` · `Runtime`
✓ Implementa a trait de runtime para async-std com task-locals e spawn_blocking — `src/async_std.rs` · `AsyncStdRuntime`
✓ Macros proc que geram main async com tokio/async-std e registro de testes via inventory — `pyo3-async-runtimes-macros/src/lib.rs` · `tokio_main`
✓ Exceção Python criada para propagar panics de futures Rust — `src/err.rs` · `RustPanic`
✓ Cancelamento de future Rust quando o asyncio.Future de Python é cancelado — `pytests/tokio_asyncio/mod.rs` · `test_cancel`
✓ Conversão de geradores async de Python em streams de Rust (feature unstable-streams) — `pytests/tokio_asyncio/mod.rs` · `into_stream_v2`

### pyo3/rust-numpy — descartar

- Código: 63 arquivos, 124 KB; linguagens: rs 27 arq., py 1 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece wrappers tipados PyArray<T, D> para o ndarray do NumPy, verificando dimensionalidade e dtype na extração — `src/array.rs` · `PyArray`
✓ Implementa borrow checking dinâmico para garantir disciplina de aliasing em referências a arrays NumPy compartilhados com Python — `src/borrow/mod.rs` · `PyReadonlyArray`
✓ Expõe bindings FFI de baixo nível para a API C do NumPy (multiarray e ufunc) compatíveis com ABI v2 — `src/npyffi/mod.rs` · `PY_ARRAY_API`
✓ Define traits de conversão entre tipos Rust (Vec<T>, slices, ndarray) e arrays NumPy, copiando ou transferindo posse do buffer — `src/convert.rs` · `IntoPyArray`
✓ Permite receber arrays ou tipos array-like de funções Python, com ou sem conversão de dtype — `src/array_like.rs` · `PyArrayLike`
✓ Suporta os tipos datetime64/timedelta64 do NumPy com unidades tipadas — `src/datetime.rs` · `Datetime`
✓ Integração opcional com nalgebra convertendo matrizes em views de arrays NumPy — `src/lib.rs` · `PyArrayMethods`

### pypa/virtualenv — descartar

- Código: 346 arquivos, 27 KB; linguagens: py 119 arq., sh 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de entrada que roda a sessão, trata falhas de subprocesso e sai com o código de status do filho — `src/virtualenv/__main__.py` · `run_with_catch`
✓ Classe abstrata que gera scripts de ativação com flag de prompt e gancho de suporte por interpretador — `src/virtualenv/activation/activator.py` · `Activator`
✓ Registra ativadores por shell (bash, batch, fish, nushell, powershell, xonsh, cshell, python) — `src/virtualenv/activation/__init__.py` · `BashActivator`
✓ Sonda em tempo de execução se o sistema de arquivos suporta symlink, com cache por processo — `src/virtualenv/info.py` · `fs_supports_symlink`
✓ Consulta índices pip (PEP 691/503) lendo configurações de pip.conf/PIP_* para detectar arquivos yanked sem rodar pip — `src/virtualenv/seed/wheels/index.py` · `yanked_files`
✓ Configura logging raiz por verbosidade (-v) com formato e nível mapeados — `src/virtualenv/report.py` · `setup_report`
✗ Projeto mantém mutants CodeQL para vulnerabilidades concretas (shebang sem aspas, valor de ativação sem escape, etc.) — `.github/codeql/queries/ShebangWithoutShellQuote.ql` · `ShebangWithoutShellQuote`

### r-spacex/spacex-api — descartar

- Código: 162 arquivos, 5 KB; linguagens: js 79 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP Koa conectado a MongoDB com tratamento de eventos de conexão (erro, conectado, desconectado) — `app.js` · `app`
✓ Encerramento gracioso em SIGTERM/SIGINT fechando a conexão Mongo e o servidor HTTP — `server.js` · `gracefulShutdown`
✓ Registro dinâmico de rotas por pasta e versão (v4/v5) via import dinâmico — `routes/index.js` · `FOLDERS`
✓ Barrel de modelos Mongoose de dados da SpaceX (Capsule, Launch, Starlink etc.) — `models/index.js` · `Capsule`
✓ Middleware próprio de tempo de resposta, erros e logger pino exportado num index — `middleware/index.js` · `responseTime`
✓ Jobs agendados de sincronização de dados (launches, starlink, webcast etc.) com worker — `jobs/worker.js` · `worker`
✓ Autenticação e autorização como middleware para rotas admin/users — `middleware/auth.js` · `auth`
✗ Transformação dedicada de query e resposta só para a rota de lançamentos — `routes/launches/v4/_transform-query.js` · `_transform-query`

### rapidfuzz/strsim-rs — descartar

- Código: 14 arquivos, 38 KB; linguagens: rs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas como dependência opcional para casar difuso de nomes de ferramentas/skills ou dedupe de memória (ex.: 34.20, 34.21); não há mecanismo arquitetural a assimilar — é uma lib pronta de usar via Cargo, não um código a garimpar.
- Já no plano: não

✓ Implementa métricas de distância/similaridade sobre iteradores genéricos, não só strings — `src/lib.rs` · `generic_hamming`
✓ Implementa similaridade de Jaro com faixa de busca e contagem de transposições — `src/lib.rs` · `generic_jaro`
✓ Implementa Jaro-Winkler com bônus de prefixo comum até 4 caracteres — `src/lib.rs` · `generic_jaro_winkler`
✓ Implementa Levenshtein com cache em vetor de uma dimensão — `src/lib.rs` · `generic_levenshtein`
✓ Implementa distância OSA (Damerau-Levenshtein restrito) com três vetores deslizantes — `src/lib.rs` · `osa_distance`
✓ Implementa Damerau-Levenshtein verdadeiro com matriz achatada e HashMap de última ocorrência — `src/lib.rs` · `generic_damerau_levenshtein`
✓ Proíbe código inseguro no crate inteiro — `src/lib.rs` · `forbid(unsafe_code)`
✓ Tem benchmarks para todas as métricas implementadas — `benches/benches.rs` · `bench_sorensen_dice`

### rayon-rs/either — descartar

- Código: 12 arquivos, 67 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE único))
- Serve ao zylos: Nada diretamente; no máximo seria dependência transitiva comum de outras crates (como itertools/axum já usam), não um mecanismo a assimilar.
- Já no plano: não

✓ Define o enum de tipo soma Either<L,R> com variantes Left e Right e macros for_both!/map_both!/try_left!/try_right! para tratar os dois lados uniformemente — `src/lib.rs` · `Either`
✓ Implementa Iterator para Either quando ambos os lados são iterators, delegando next, size_hint, fold, collect e demais operações via macro for_both! — `src/iterator.rs` · `IterEither`
✓ Oferece trait IntoEither que converte qualquer valor de tamanho conhecido em Left ou Right por bool ou predicado — `src/into_either.rs` · `IntoEither`
✓ Fornece serialização/desserialização serde sem tag (untagged) para Either, útil para campos com tipos alternativos — `src/serde_untagged.rs` · `deserialize`
✓ Versão equivalente para Option<Either<L,R>> com suporte a None — `src/serde_untagged_optional.rs` · `Either`
✓ Crate no_std por padrão com feature opcional std e serde; código de utilitário puro, sem I/O, rede, execução ou estado — `src/lib.rs` · `for_both`

### rayon-rs/rayon — descartar

- Código: 218 arquivos, 224 KB; linguagens: rs 166 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE unificado))
- Serve ao zylos: Como dependência apenas: rayon pode acelerar funções internas do zylos (indexação de RAG, avaliação de playbooks, coleta de evidências) via par_iter. Não há mecanismo novo a assimilar; o plano já resolve concorrência por outros caminhos e nenhum item pede paralelismo de dados como funcionalidade.
- Já no plano: não

✓ Biblioteca de paralelismo de dados com iteradores paralelos, par_sort e par_extend sobre os tipos da std — `src/lib.rs` · `ParallelIterator`
✓ Núcleo com work stealing: join, scope, spawn e ThreadPool com pool global configurável — `rayon-core/src/lib.rs` · `ThreadPoolBuilder`
✓ Infraestrutura de consumidores/produtores divisíveis para implementar combinadores paralelos personalizados — `src/iter/plumbing/mod.rs` · `UnindexedConsumer`
✓ Coleta paralela escrita diretamente em Vec com verificação de número de escritas e set_len após validação — `src/iter/collect/mod.rs` · `collect_with_consumer`
✓ find_first/find_last paralelo com bounds lógicos e AtomicUsize para interromper consumidores à direita — `src/iter/find_first_last/mod.rs` · `FindConsumer`
✓ Ordem de parada adaptativa baseada em roubo de trabalho, reiniciando o número de divisões quando um job é roubado — `src/iter/plumbing/mod.rs` · `Splitter`
✓ Extensões paralelas de slice: par_split, par_windows, par_chunks, par_chunk_by e variantes mut — `src/slice/mod.rs` · `ParallelSlice`
✓ Testes de falha de compilação para provar que tipos não-Send não atravessam iteradores paralelos — `src/compile_fail/cell_par_iter.rs` · `compile_fail`

### real-time-finance/finance-websocket-api — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas README, duas listas JSON e um gif; nenhum arquivo de código-fonte — `README.md` · `finance-websocket-api`
✗ Nenhum arquivo de código foi encontrado (bytes de código: nenhuma) — `companies_list.json` · `companies_list`
✗ Repositório sem arquivo de licença — `README.md` · `LICENSE`
✗ O único conteúdo de dados são pares de negociação em JSON — `pairs_list.json` · `pairs_list`

### luizfelipejs/csvtojson-.luizfelipejs.github.io — indisponível

repositório inexistente ou privado

### momahadi/bangladesh-legal-qa-dataset — indisponível

repositório inexistente ou privado
