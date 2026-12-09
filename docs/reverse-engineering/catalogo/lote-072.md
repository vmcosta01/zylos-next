# Catálogo — lote 072

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** descartar 48 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [1pt-co/api](https://github.com/1pt-co/api) | descartar | Encurtador de URLs em JavaScript puro (1pt.co), sem relação com agentes de IA e com SQL por interpolação (injeção); nada reaproveitável ao projeto Rust do zylos. |
| 2 | [4chan/4chan-api](https://github.com/4chan/4chan-api) | descartar | Não há código algum: é só documentação Markdown de uma API de terceiros (9 páginas wiki, 0 bytes de código, sem licença), nada executável ou reaproveitável. |
| 3 | [a-solo-engineer/sapien](https://github.com/a-solo-engineer/sapien) | descartar | Protótipo Python de demo didática (grafo de conhecimento com WHY chains) rodando com professor mock hardcoded; nada reaproveitável para o Rust do zylos e o plano já cobre memória/RAG com motor próprio. |
| 4 | [alex/rust-asn1](https://github.com/alex/rust-asn1) | descartar | Biblioteca madura de parse/escrita DER de ASN.1, sólida mas sem relação com agentes de IA, gateway, MCP, RAG ou qualquer mecanismo do plano do zylos. |
| 5 | [alexdebrie/awesome-dynamodb](https://github.com/alexdebrie/awesome-dynamodb) | descartar | Não há código real: é uma lista de links (curadoria awesome-list) sobre DynamoDB, sem nada executável e sem relação com Rust ou agentes. |
| 6 | [alexhuszagh/rust-lexical](https://github.com/alexhuszagh/rust-lexical) | descartar | Biblioteca de conversão numérica (parse/write de inteiros e floats) de altíssima qualidade, mas sem qualquer relação com agentes de IA, gateway, ferramentas ou qualquer mecanismo do zylos. |
| 7 | [andyklimczak/thereportoftheweek-api](https://github.com/andyklimczak/thereportoftheweek-api) | descartar | API Fastify mínima sobre um JSON estático de reviews do YouTube + scripts pontuais de extração de legendas com OpenAI; domínio e código sem relação aproveitável com o zylos |
| 8 | [apify/apify-sdk-js](https://github.com/apify/apify-sdk-js) | descartar | SDK TypeScript do Apify para scraping/actors com cobrança por evento; código real, mas domínio (plataforma Apify, crawlers JS, storage remoto) não tem mecanismo aproveitável que o plano do zylos já não cubra. |
| 9 | [apify/crawlee-python](https://github.com/apify/crawlee-python) | descartar | Framework Python de web crawling/scraping, sem relação com o núcleo Rust de agentes do zylos e sem mecanismo reaproveitável não coberto pelo plano. |
| 10 | [ateliertriay/bricolage](https://github.com/ateliertriay/bricolage) | descartar | É um repositório de fonte tipográfica (Bricolage Grotesque), sem código relacionado a agentes, APIs ou dados — categoria DADOS_E_APIS era errada. |
| 11 | [azharimm/football-standings-api](https://github.com/azharimm/football-standings-api) | descartar | API REST minúscula em JavaScript/Express que só repassa dados de futebol da ESPN; nada relacionado a agentes, ferramentas ou infraestrutura do zylos. |
| 12 | [baidubce/bce-qianfan-sdk](https://github.com/baidubce/bce-qianfan-sdk) | descartar | SDK cliente (JS/Python/Java/Go) para as APIs de nuvem do Baidu Qianfan: é wrapper de provedor específico de terceiro, sem mecanismo genérico reaproveitável ao gateway Rust do zylos. |
| 13 | [basedosdados/analises](https://github.com/basedosdados/analises) | descartar | Coleção de notebooks, scripts SQL/R/Python avulsos de análise de dados públicos brasileiros; sem biblioteca, mecanismo ou componente reaproveitável para agentes de IA. |
| 14 | [bitflags/bitflags](https://github.com/bitflags/bitflags) | descartar | Biblioteca utilitária madura de flags bit a bit, sem relação com agentes de IA, gateway, sandbox ou qualquer tema do plano do zylos. |
| 15 | [bitvecto-rs/radium](https://github.com/bitvecto-rs/radium) | descartar | Biblioteca utilitária de atomics/Cell com API uniforme (no_std), sem relação com agentes, gateways, sandbox ou qualquer mecanismo do zylos. |
| 16 | [bluss/arrayvec](https://github.com/bluss/arrayvec) | descartar | Biblioteca genérica de vetor/string com capacidade fixa; sólida e madura, mas utilitária, sem relação com agentes, gateway ou qualquer mecanismo do zylos. |
| 17 | [bluss/rawpointer](https://github.com/bluss/rawpointer) | descartar | Micro-crate utilitário de aritmética de ponteiros crus (incr/decr/stride), sem relação com agentes, gateway ou qualquer subsistema do zylos. |
| 18 | [brasilapi/brasilapi](https://github.com/brasilapi/brasilapi) | descartar | API pública REST em Next.js/JavaScript para dados do Brasil; nada de agentes, gateway, sandbox, memória ou mecanismo de orquestração reaproveitável pelo zylos. |
| 19 | [bytecodealliance/wasi-rs](https://github.com/bytecodealliance/wasi-rs) | descartar | São bindings WASI gerados (wasip1/p2/p3) e um gerador witx legado; código real, mas sem mecanismo aproveitável ao zylos, que já cobre execução WASM no plano. |
| 20 | [c0mpiler/southparkdata](https://github.com/c0mpiler/southparkdata) | descartar | Não há código: apenas 20 arquivos CSV de dados de episódios de South Park, sem qualquer mecanismo executável. |
| 21 | [courtsbr/tjdf](https://github.com/courtsbr/tjdf) | descartar | Pacote R de 2018 para raspagem de sites do TJDF/TJDFT, sem bytes de código reais no resumo e sem qualquer relação com o stack Rust de agentes do zylos. |
| 22 | [courtsbr/tjsp](https://github.com/courtsbr/tjsp) | descartar | Sem nenhum byte de código no resumo (0 KB, nenhuma linguagem detectada): é um pacote R de raspagem de tribunais do TJSP, fora do escopo Rust do zylos e sem mecanismo reaproveitável |
| 23 | [cuviper/rayon-cond](https://github.com/cuviper/rayon-cond) | descartar | Utilitário genérico de iterador condicionalmente paralelo/serial sobre Rayon, sem relação com agentes de IA e sem mecanismo que o plano do zylos não cubra melhor com std/rayon diretos. |
| 24 | [dadosgovbr/catalogos-dados-brasil](https://github.com/dadosgovbr/catalogos-dados-brasil) | descartar | É só uma lista estática de catálogos de dados (CSV) com um script Python de exportação de metadados; nada de código de agentes, ferramentas ou mecanismos reaproveitáveis para o zylos. |
| 25 | [dalek-cryptography/subtle](https://github.com/dalek-cryptography/subtle) | descartar | Biblioteca criptográfica de utilidades constant-time (Choice, ConstantTimeEq, ConditionallySelectable) sem relação com agentes de IA; ao zylos basta depender do crate, não assimilar o código. |
| 26 | [dirs-dev/dirs-sys-rs](https://github.com/dirs-dev/dirs-sys-rs) | descartar | Biblioteca utilitária mínima para resolver diretórios do usuário (home, XDG, pastas conhecidas do Windows), já resolvida por crates padrão do ecossistema e sem mecanismo novo para o zylos. |
| 27 | [dtolnay/monostate](https://github.com/dtolnay/monostate) | descartar | Micro-biblioteca de macro Serde para tipos de tamanho zero que só desserializam de um valor literal específico; mecanismo real e bem feito, mas sem relação com agentes, gateway, sandbox, memória ou qualquer área do plano do zylos. |
| 28 | [dtolnay/proc-macro2](https://github.com/dtolnay/proc-macro2) | descartar | Biblioteca de manipulação de tokens de proc-macro em Rust, sem relação com agentes de IA, gateways, ferramentas, memória/RAG ou qualquer mecanismo do plano do zylos. |
| 29 | [dtolnay/syn](https://github.com/dtolnay/syn) | descartar | syn é um parser de tokens Rust para proc-macros, biblioteca madura e sem relação com agentes de IA; licença dupla MIT/Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes) |
| 30 | [dtolnay/thiserror](https://github.com/dtolnay/thiserror) | descartar | Biblioteca madura de derive macro para std::error::Error, utilitária como dependência do cargo, mas sem mecanismo reaproveitável para o plano do zylos |
| 31 | [eemeli/yaml](https://github.com/eemeli/yaml) | descartar | Biblioteca madura de parsing/stringificação YAML em TypeScript; zylos é Rust e já resolve YAML com crates serde, nada do código é reaproveitável. |
| 32 | [elalish/manifold](https://github.com/elalish/manifold) | descartar | Biblioteca C++ de geometria sólida 2D/3D (booleanos de polígono, sweep-line, CAD em WASM), sem relação com agentes de IA, gateway, MCP ou qualquer subsistema do zylos. |
| 33 | [evolutionapi/evolution-api](https://github.com/evolutionapi/evolution-api) | descartar | É um gateway de WhatsApp em TypeScript (Baileys + Express + Prisma) para bots de mensageria; código real e maduro, mas sem nenhum mecanismo aplicável a agentes de IA em Rust. |
| 34 | [facebook/react-native](https://github.com/facebook/react-native) | descartar | Framework de UI mobile (JS/C++/Kotlin) sem mecanismo reaproveitável para gateway de modelos, agentes, MCP ou SOAR em Rust; nada do domínio do zylos. |
| 35 | [faern/oneshot](https://github.com/faern/oneshot) | descartar | Biblioteca de canal oneshot SPSC de baixo nível, utilitária e sem relação com agentes de IA; o plano já usa primitivas equivalentes e não há mecanismo novo a assimilar. |
| 36 | [fastino-ai/gliner2](https://github.com/fastino-ai/gliner2) | descartar | Biblioteca Python/PyTorch de extração de entidades e esquemas (GLiNER2), código real e bem testado, mas fora do ecossistema Rust do zylos e sem mecanismo que o plano não cubra. |
| 37 | [fawazahmed0/currency-api](https://github.com/fawazahmed0/currency-api) | descartar | Não há código algum: apenas um README, sem licença e sem nenhum arquivo de fontes, portanto nada a julgar ou reaproveitar. |
| 38 | [feedbin/feedbin-api](https://github.com/feedbin/feedbin-api) | descartar | Repositório sem nenhum código: são apenas 17 arquivos Markdown de documentação da API REST do Feedbin, sem funções, estruturas ou implementação aproveitável. |
| 39 | [flutter/flutter](https://github.com/flutter/flutter) | descartar | Flutter é um framework de UI em Dart/C++ para apps móveis/desktop; nada do seu código (widgets, roteador, ferramenta de build) mecanicamente reaproveitável para os agentes Rust do zylos. |
| 40 | [franp-code/api-times-adder](https://github.com/franp-code/api-times-adder) | descartar | Micro-API Express (268 B + 3 KB) que apenas soma strings de tempo em segundos; JS toy, sem relação com agentes/Rust e nada que o plano não cubra. |
| 41 | [georgemarmelstein/bnp-api](https://github.com/georgemarmelstein/bnp-api) | descartar | Servidor MCP Python pequeno e específico (busca de precedentes jurídicos no CNJ), domínio e stack fora do zylos, mecanismos triviais já cobertos pelo plano. |
| 42 | [xiph/opus](https://github.com/xiph/opus) | descartar | Codec de áudio/voz Opus (celt, silk, DNN, projeção/ambisônico) em C/Python: sólido e real, mas nada com mecanismo aproveitável para agentes de IA do zylos |
| 43 | [xiph/vorbis](https://github.com/xiph/vorbis) | descartar | Codec de áudio Vorbis em C (codificação/decodificação), sem relação com agentes de IA, gateway, MCP, sandbox ou qualquer mecanismo do zylos. |
| 44 | [xujialiu/zotero-tts](https://github.com/xujialiu/zotero-tts) | descartar | Plugin Zotero de TTS/leitura em voz alta em TypeScript, sem relação com agentes de IA, Rust ou qualquer área do zylos. |
| 45 | [zackriya-solutions/meetily](https://github.com/zackriya-solutions/meetily) | descartar | Aplicação de desktop para transcrição/sumarização de reuniões (captura de áudio, Whisper local, resumo por LLM) — domínio AUDIO_E_VOZ confirmado pelo código, sem mecanismo aplicável aos agentes do zylos. |
| 46 | [zoom/probesdk-web](https://github.com/zoom/probesdk-web) | descartar | SDK distribuído fechado (bundles .js/.wasm sem código-fonte) para medição de qualidade de áudio/vídeo de reuniões, sem código real aproveitável e sob termos proprietários da Zoom. |
| 47 | [zoom/rtms-sdk-cpp](https://github.com/zoom/rtms-sdk-cpp) | descartar | Repositório sem nenhum código real: apenas .gitignore, LICENSE e README, com 0 bytes de código e nenhum arquivo de implementação. |
| 48 | [zoom/videosdk-rtms-transcribe-audio](https://github.com/zoom/videosdk-rtms-transcribe-audio) | descartar | App de exemplo em TypeScript da Zoom que transcreve áudio de reuniões via RTMS/Scribe; sem relação com os mecanismos Rust do zylos e coberto pelos planos de voz/interop apenas tangencialmente. |
| 49 | [api/odds-api](https://github.com/api/odds-api) | indisponível | repositório inexistente ou privado |
| 50 | [fayasnoushad/short-link-api](https://github.com/fayasnoushad/short-link-api) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### 1pt-co/api — descartar

- Código: 13 arquivos, 7 KB; linguagens: js 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ API Express com rotas de encurtamento: /getURL, /getInfo, /addURL, /getProfileInfo, todas empacotadas num wrapper de captura de erro — `index.js` · `safeguard`
✓ Redirecionador busca a URL longa por short_url e incrementa o contador de hits com UPDATE via interpolação de string — `handleRequests.js` · `getURL`
✓ Criação de URL curta com geração de slug aleatório de 5 caracteres e inserção direta no MySQL, com token Google OAuth opcional — `handleRequests.js` · `addURL`
✓ Verificação de URL maliciosa consultando a API Google Safe Browsing (threatMatches:find) — `handleRequests.js` · `isHarmful`
✓ Pool MySQL com query crua por string, sem parametrização — `helpers/db.js` · `query`
✓ Gerador de slug aleatório que re-chama a si mesmo recursivamente quando o slug já existe — `helpers/generateRandomString.js` · `generateRandomString`
✓ Validação de token de identidade Google via google-auth-library (verifyIdToken) — `helpers/verifyToken.js` · `verify`

### 4chan/4chan-api — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. O zylos não tem qualquer necessidade de ler imagens/threads de imageboards; se um conector HTTP fosse preciso, o F28.7 (`http.requisitar`) já cobre o caso genérico sem dependência desta doc.
- Já no plano: não

✓ Página que documenta a resposta do endpoint de catálogo de threads, descrevendo campos JSON de terceiros — `pages/Catalog.md` · `Catalog`
✓ Página que documenta o endpoint de threads e suas imagens, só texto descritivo — `pages/Threads.md` · `Threads`
✓ Página sobre listagem de boards, documentação de API de terceiros sem implementação — `pages/Boards.md` · `Boards`
✓ Página sobre arquivamento de threads, sem código — `pages/Archive.md` · `Archive`
✗ O repositório contém apenas arquivos .md documentando endpoints, sem qualquer código-fonte — `README.md` · `README`
✗ Página listando domínios e endpoints da API externa do 4chan — `pages/Endpoints_and_domains.md` · `Endpoints_and_domains`
✗ Página sobre conteúdo estático e imagens de usuário, apenas documentação — `pages/User_images_and_static_content.md` · `User_images_and_static_content`
✗ Página documentando o endpoint de índices, sem lógica executável — `pages/Indexes.md` · `Indexes`

### a-solo-engineer/sapien — descartar

- Código: 39 arquivos, 48 KB; linguagens: py 14 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local, embeddings e busca híbrida) já cobre memória de conhecimento com motor próprio; 34.20 cobre memória em três camadas

✓ Demo MVP de episódio didático com professor stub que responde hardcoded, não LLM real — `Phase 2/main.py` · `DefaultTeacher`
✓ Agente aprendiz que mantém grafo de conhecimento e gera perguntas a partir de lacunas (KU/SEED/PENDING) — `Phase 2/src/agents/learner.py` · `Learner`
✓ Interface abstrata de professor com resposta contendo cadeia de WHY e confiança — `Phase 2/src/agents/teacher.py` · `TeacherInterface`
✓ Grafo DAG persistido em SQLite com nós, arestas e status — `Phase 2/src/graph/dag.py` · `DAG`
✓ Cadeias de WHY com passos de claim/source/certainty e validação estrutural — `Phase 2/src/core/why_chain.py` · `build_why_chain_from_response`
✓ Laço de episódio que detecta fechamento epistêmico quando não há lacunas — `Phase 2/src/episode/episode_loop.py` · `DidacticEpisode`
✓ Estado epistêmico com conjuntos KK/KU/S/P e transições de status — `Phase 2/src/episode/state.py` · `EpistemicStateManager`
✓ Nós de piso axiomático que encerram cadeias de WHY — `Phase 2/src/core/seed.py` · `create_floor_node`

### alex/rust-asn1 — descartar

- Código: 37 arquivos, 148 KB; linguagens: rs 13 arq., sh 1 arq.; licença detectada: LICENSE: Copyright (c) Alex Gaynor and individual contributors. All rights reserved. (modelo: Copyright (c) Alex Gaynor and individual contributors (custom/all rights reserved, não é licença open-source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Parser DER sem std com limite de profundidade de aninhamento (64 níveis) para evitar estouro de pilha com entrada hostil — `src/parser.rs` · `MAX_PARSE_DEPTH`
✓ API de parse baseada em callback com Parser.read_element genérico sobre o trait Asn1Readable — `src/lib.rs` · `parse_single`
✓ Macros derive que geram implementações de leitura/escrita DER para structs e enums com atributos explicit/implicit/default/defined_by — `asn1_derive/src/lib.rs` · `derive_asn1_read_expand`
✓ Decodificador e codificador base128 usado por OIDs, com rejeição de codificações não minimais — `src/base128.rs` · `read_base128_int`
✓ OID armazenado em buffer fixo de 63 bytes com validação em from_string/from_der — `src/object_identifier.rs` · `ObjectIdentifier`
✓ Tipo BIT STRING com validação de bits de padding e consulta de bits individuais — `src/bit_string.rs` · `BitString`
✓ CLI asn1parse que renderiza DER/PEM em texto com enum recursiva de valores — `asn1parse/src/lib.rs` · `Value`
✗ Alvos de fuzzing dedicados ao parser além de CI, benchmarks e testes de roundtrip — `fuzz/fuzz_targets/fuzz_asn1_parse.rs` · `fuzz_asn1_parse`

### alexdebrie/awesome-dynamodb — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Único arquivo de CI é lint para o conteúdo Markdown, não código — `.github/workflows/lint.yml` · `lint`
✓ Guia de contribuição para a lista de links, não para software — `contributing.md` · `contributing`
✗ Repositório com apenas 4 arquivos e nenhum byte de código em qualquer linguagem — `README.md` · `awesome-dynamodb`
✗ Sem arquivo de licença no repositório — `README.md` · `README`
✗ Arquivo de backup do README indicando conteúdo apenas textual/editório — `README.md.bak` · `README.bak`

### alexhuszagh/rust-lexical — descartar

- Código: 638 arquivos, 114 KB; linguagens: rs 198 arq., sh 15 arq., py 15 arq.; licença detectada: MIT (modelo: MIT (e Apache-2.0, dupla via LICENSE-APACHE/LICENSE-MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ API de parsing de números validando a entrada completa e versão parcial que retorna bytes consumidos (útil em streaming) — `lexical-core/src/lib.rs` · `parse_partial`
✓ Parsing de float com controle extenso de formato (separadores de dígitos, sinais obrigatórios, radix 2-36) via builder de formato empacotado em u128 — `lexical-parse-float/src/lib.rs` · `NumberFormatBuilder`
✓ Escrita de float direto em buffer de bytes sem alocação, com tamanho garantido por constante associada — `lexical-write-float/src/lib.rs` · `ToLexical`
✓ Escrita de inteiro usando algoritmo Jeaiii e tabelas pré-computadas para radix — `lexical-write-integer/src/lib.rs` · `to_lexical`
✓ Crate utilitário compartilhado com erros, formatos pré-definidos (JSON, TOML, YAML etc.) e matemática otimizada — `lexical-util/src/lib.rs` · `NumberFormat`
✓ Suporte no_std e feature compact para reduzir tamanho de binário — `lexical-parse-integer/src/lib.rs` · `OptionsBuilder`
✗ Alvos de fuzzing dedicados para parse e write de todos os tipos numéricos — `fuzz/fuzz_targets/parse-float-f64.rs` · `parse-float-f64`

### andyklimczak/thereportoftheweek-api — descartar

- Código: 36 arquivos, 42 KB; linguagens: js 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Fastify que registra CORS (origin '*'), static, Swagger e autoload de plugins e rotas — `app.js` · `AutoLoad`
✓ Rota GET que filtra reports em memória por categoria, rating e data lendo um JSON via lowdb — `routes/api/v1/reports/index.js` · `JSONFilePreset`
✓ Script que baixa legendas de canal do YouTube via yt-dlp com detecção de rate-limit e arquivo de progresso — `scripts/subtitle-parse/download-subtitles.js` · `runCommand`
✓ Script que extrai campos estruturados (produto, fabricante, categoria, nota) das legendas com OpenAI responses e retry — `scripts/subtitle-parse/parse-subtitles.js` · `extractWithOpenAI`
✓ Parser de VTT que remove cabeçalhos, marcações e deduplica linhas do transcrição — `scripts/subtitle-parse/parse-subtitles.js` · `vttToText`
✓ Script que adiciona UUIDs com crypto.randomUUID a itens de JSON — `scripts/subtitle-parse/add-ids.js` · `parseArgs`
✓ Wrapper que encadeia download e parse em subprocessos — `scripts/subtitle-parse/subtitle-parse.js` · `run`

### apify/apify-sdk-js — descartar

- Código: 1189 arquivos, 144 KB; linguagens: ts 175 arq., js 11 arq., jsx 3 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript acoplado à plataforma Apify (cobrança, storage remoto, crawlers). Conceitos como fila single/shared e idempotência por uniqueKey já têm equivalentes nos itens 32.4, 34.10 e no task-durability do zylos.
- Já no plano: não (nada do SDK é coberto nem faz falta; temas adjacentes já em 32.4, 34.10 e F18)

✓ Classe central Actor com init/exit/main, graceful shutdown por sinais da plataforma e opções de storage backend injetável — `src/actor.ts` · `ActorOptions`
✓ Rastreamento de runs filhas com teto de runs concorrentes e abort junto do pai — `src/actor.ts` · `ChildRunTracker`
✓ Gerenciador de cobrança pay-per-event com limites de charge verificados antes de cobrar — `src/charging.ts` · `ChargingManager`
✓ Fila de requisições com dois modos de consumo (single sem lock, shared com lock no servidor) e estimativas locais de contadores — `src/apify_request_queue_backend.ts` · `ApifyRequestQueueBackend`
✓ Mutex FIFO assíncrono para serializar seções críticas — `src/apify_request_queue_backend.ts` · `AsyncLock`
✓ Backend de storage em sistema de arquivos que adota arquivo INPUT como registro do key-value store e preserva as chaves de input ao purgar — `src/apify_file_system_storage_backend.ts` · `ApifyFileSystemStorageBackend`
✓ Fila de requisições derivando ID de request de sha256 da uniqueKey sem round-trip extra — `src/apify_request_queue_backend.ts` · `uniqueKeyToRequestId`
✗ Backend de dataset que fatia pushes grandes em chunks abaixo do limite de 9MB da API preservando ordem — `src/apify_dataset_backend.ts` · `ApifyDatasetBackend.pushData`

### apify/crawlee-python — descartar

- Código: 1374 arquivos, 32 KB; linguagens: py 531 arq., js 23 arq., jsx 14 arq., lua 6 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador que despacha handlers por label com middlewares e handler padrão — `src/crawlee/router.py` · `Router`
✓ Template de projeto com cookiecutter escolhendo cliente HTTP (curl-impersonate, httpx, impit) — `src/crawlee/project_template/templates/main.py` · `main`
✓ Loader do site de docs que assina código via API externa do Apify — `website/roa-loader/index.js` · `encodeAndSign`
✓ Plugin Docusaurus de telemetria Segment para o site de documentação — `website/src/plugins/docusaurus-plugin-segment/index.js` · `getClientModules`
✓ Página inicial do site com exemplos e links de marketing, não código do runtime — `website/src/pages/index.js` · `BenefitsSection`
✓ Componente de tema do site Docusaurus para alternar modo claro/escuro — `website/src/theme/ColorModeToggle/index.js` · `ColorModeToggle`

### ateliertriay/bricolage — descartar

- Código: 153 arquivos, 9 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: OFL v1.1 (arquivo OFL.txt); sem arquivo de licença de software)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python apenas renderiza imagem de documentação da fonte com drawbot_skia e fontTools — `documentation/image1.py` · `TTFont`
✓ Script de inicialização do template do Google Fonts que reescreve URLs no README e no OFL após o clone — `scripts/first-run.py` · `repo_url`
✓ Leitor ad-hoc de YAML que extrai familyName e lista de sources do config da fonte — `scripts/read-config.py` · `familyName`
✓ Licença de fonte OFL v1.1 (arquivo OFL.txt), sem licença de software aplicável a código — `OFL.txt` · `OFL`
✗ Repositório de fonte: a árvore é dominada por arquivos .otf, .ttf e .woff2 da família Bricolage Grotesque — `fonts/variable/BricolageGrotesque[opsz,wdth,wght].ttf` · `BricolageGrotesque`
✗ CI apenas para build da fonte via template do googlefonts-project-template — `.github/workflows/build.yaml` · `build.yaml`

### azharimm/football-standings-api — descartar

- Código: 13 arquivos, 11 KB; linguagens: js 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rotas para ligas, temporadas e classificações, CORS liberado para qualquer origem — `index.js` · `app.get`
✓ Controller de classificações busca dados externos e mapeia entradas para um formato simplificado — `src/controllers/standingController.js` · `exports.index`
✓ Controller de temporadas consulta o mesmo endpoint externo com parâmetros de temporada e ordenação — `src/controllers/seasonController.js` · `exports.index`
✓ Controller de ligas lista e busca ligas por id em array local, devolvendo 404 se não encontrar — `src/controllers/leagueController.js` · `exports.show`
✓ Dados das ligas são uma lista estática em código com logos da ESPN, ordenada alfabeticamente no export — `src/data/leagues.js` · `leagues`
✓ Rota genérica devolve 404 em JSON para qualquer caminho não mapeado — `index.js` · `app.get`
✓ Porta lida de variável de ambiente com fallback para 3000 — `index.js` · `process.env.PORT`

### baidubce/bce-qianfan-sdk — descartar

- Código: 703 arquivos, 25 KB; linguagens: py 209 arq., java 125 arq., ts 36 arq., go 23 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o zylos já trata provedores via camada própria (F28, provedores.rs) com OpenAI-compatíveis e locais; este SDK é acoplado às APIs proprietárias do Baidu (IAM/OAuth do Baidu, console de endpoints) e nada dele é genérico o bastante para portar ao gateway Rust.
- Já no plano: 28.1–28.6 (provedores locais e chaves) e 28.8 (importar OpenAPI) já cobrem integração com provedores; não

✓ Cliente base em TypeScript que resolve autenticação (AK/SK com access token, IAM com assinatura) e monta a requisição antes de despachar pelo fetch configurado — `javascript/src/Base/index.ts` · `BaseClient`
✓ Obtenção e cache manual de access_token OAuth com expiração controlada por expires_in comparado ao relógio local — `javascript/src/Base/index.ts` · `getAccessToken`
✓ Cliente de chat que resolve o endpoint do modelo via mapa estático tipo->modelo e delega o envio ao cliente base, com opção de stream — `javascript/src/ChatCompletion/index.ts` · `ChatCompletion`
✓ Cliente de completions que converte corpo prompt em messages quando o mapa do modelo exige required_keys com 'messages' — `javascript/src/Completions/index.ts` · `Completions`
✓ Descoberta dinâmica de endpoints por tipo de API com cache expirável (refresh de 3600s) e mutex, consultando a lista de servidores do console — `javascript/src/DynamicModelEndpoint/index.ts` · `updateDynamicModelEndpoint`
✓ Cliente de embeddings que monta o corpo via getPathAndBody e casta a resposta para EmbeddingResp — `javascript/src/Embedding/index.ts` · `Eembedding`
✓ Proxy Express em Node que injeta access_token do Baidu nas requisições do navegador, com CORS liberado para qualquer origem e TLS desativado — `javascript/proxyserver/index.js` · `createProxyServer`
✓ Seleção de implementação de fetch por ambiente (browser vs node) e configuração de retries/timeout/backoff tipada — `javascript/src/Fetch/index.ts` · `FetchConfig`

### basedosdados/analises — descartar

- Código: 138 arquivos, 33 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts chamam a API do basedosdados com bd.read_sql e geram gráficos Plotly estáticos para redes sociais — `redes_sociais/br_anp_precos_combustiveis.py` · `bd.read_sql`
✓ Notebook do Colab consulta CNES/população e salva CSVs para visualização externa no QGIS — `redes_sociais/br_cnes_estabelecimento_20230322.py` · `gpd.GeoDataFrame`
✓ Dashboard Streamlit simples lendo CSVs locais e exibindo abas de gráficos — `redes_sociais/climadengue/dashboard.py` · `st.tabs`
✓ Módulo de gráficos com funções puras de Plotly, sem lógica de agentes, RAG ou gateway — `redes_sociais/climadengue/graficos.py` · `heatmap`
✓ Consultas SQL avulsas contra o data lake público, sem pipeline ou motor de execução próprio — `consultas_sql/br_anatel_telefonia_movel.microdados.sql` · `br_anatel_telefonia_movel.microdados`
✗ Tutoriais e workshops em R/Python, conteúdo didático sem código de produto — `workshops/bd_workshop_r_20210515/script.R` · `script.R`

### bitflags/bitflags — descartar

- Código: 129 arquivos, 87 KB; linguagens: rs 13 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0/MIT (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: Nada diretamente: o zylos não lida com flags C-style nem APIs de baixo nível de bits; seria apenas uma dependência comum de crate, não fonte de mecanismo a assimilar.
- Já no plano: não

✓ Gera tipos de flags C-style com operadores ergonômicos via macro declarativa — `src/lib.rs` · `bitflags`
✓ Divide o tipo gerado em struct público do usuário e struct interno mantido pela biblioteca — `src/example_generated.rs` · `__declare_internal_bitflags`
✓ Implementa conditionalmente traits de serde, arbitrary e bytemuck para o tipo interno — `src/external.rs` · `__impl_external_bitflags_serde`
✓ Implementa operações de conjunto sobre bits (união, interseção, diferença, complemento) — `src/public.rs` · `__impl_public_bitflags`
✓ Iteradores que separam flags nomeadas contidas de bits desconhecidos restantes — `src/iter.rs` · `IterNames`
✓ Parser de texto com gramática de nomes e números hex separados por barra vertical — `src/parser.rs` · `from_str`
✓ Garante ABI idêntica ao tipo de bits para casts seguros via bytemuck — `src/internal.rs` · `__impl_internal_bitflags`
✓ Suite extensiva de testes incluindo compile-fail para erros de macro — `tests/compile-fail/bitflags_missing_value.rs` · `bitflags`

### bitvecto-rs/radium — descartar

- Código: 12 arquivos, 42 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Trait que unifica operações load/store/swap/compare_exchange/fetch_* sobre tipos atômicos e Cell não-atômicos — `src/lib.rs` · `Radium`
✓ Macro de compilação condicional que escolhe código conforme a largura de instrução atômica disponível no alvo (8/16/32/64/ptr) — `src/macros.rs` · `if_atomic`
✓ Aliases de tipos que viram AtomicX em alvos com suporte e Cell<X> sem suporte — `src/types.rs` · `RadiumUsize`
✓ Build script que detecta suporte a atomics por arquitetura via string do TARGET e emite cfg radium_atomic_* — `build.rs` · `Atomics`
✓ Traits marcadores que restringem fetch_and/fetch_or aos tipos de bits e fetch_add/fetch_sub aos numéricos — `src/lib.rs` · `BitOps`
✓ Crate no_std compatível, sem dependências fora do core — `src/lib.rs` · `Radium`

### bluss/arrayvec — descartar

- Código: 22 arquivos, 74 KB; linguagens: rs 10 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ ArrayVec<T, CAP> é um vetor com capacidade fixa em array inline, usando MaybeUninit e comprimento guardado como LenUint, com métodos push/try_push/pop/insert/truncate — `src/arrayvec.rs` · `ArrayVec`
✓ ArrayString<const CAP: usize> é uma string com capacidade fixa suportada por [MaybeUninit<u8>; CAP], com try_push_str, pop, remove e zero_filled — `src/array_string.rs` · `ArrayString`
✓ Lógica comum do vetor é fatorada em uma trait interna ArrayVecImpl com try_push, push_unchecked, pop e truncate implementados sobre ponteiros brutos — `src/arrayvec_impl.rs` · `ArrayVecImpl`
✓ Erro de capacidade é CapacityError<T> genérico, com new, element e simplify — `src/errors.rs` · `CapacityError`
✓ Codificação UTF-8 manual de char para buffer com verificação de espaço, retornando EncodeUtf8Error se o buffer for curto — `src/char.rs` · `encode_utf8`
✓ Suporta no_std com feature std opcional, e features serde e zeroize para ArrayVec e ArrayString — `src/lib.rs` · `CapacityError`
✓ Construtor const new_const com verificação de limite de capacidade em tempo de compilação via macro assert_capacity_limit_const — `src/arrayvec.rs` · `new_const`

### bluss/rawpointer — descartar

- Código: 6 arquivos, 6 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Define a função `ptrdistance` que calcula a diferença em elementos entre dois ponteiros, tratando T de tamanho zero com wrapping_sub — `src/lib.rs` · `ptrdistance`
✓ Declara a trait `PointerExt: Copy` com métodos inseguros de offset para ponteiros crus — `src/lib.rs` · `PointerExt`
✓ Implementa incrementos estilo C: `pre_inc` retorna o novo valor e `post_inc` retorna o antigo — `src/lib.rs` · `post_inc`
✓ Fornece `stride_offset(stride, index)` para computar offsets com stride com sinal e índice sem sinal — `src/lib.rs` · `stride_offset`
✓ Implementa `PointerExt` para `NonNull<T>` usando `NonNull::new_unchecked` sobre `as_ptr().offset` — `src/lib.rs` · `NonNull`
✓ É um crate `#![no_std]` que depende apenas de `core::mem::size_of` e `core::ptr::NonNull` — `src/lib.rs` · `size_of`
✓ Cobertura por testes unitários que iteram um array de 16 elementos comparando `*mut T` e `NonNull<T>` — `src/lib.rs` · `nonnull_sub`

### brasilapi/brasilapi — descartar

- Código: 339 arquivos, 33 KB; linguagens: js 178 arq., sh 2 arq., jsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Empilha middlewares CORS, firewall, logger e cache com next-connect para todas as rotas da API — `app.js` · `middlewares/errorHandler`
✓ Consulta sedes de bancos via OData do Banco Central com Promise.allSettled, cache TTL e snapshot em disco como fallback — `services/banco-central/index.js` · `getBanksData`
✓  Enriquecimento de endereço de bancos por casamento exato e fuzzy de nomes com níveis de confiança — `services/banco-central/index.js` · `findSedesMatch`
✓ Cálculo de feriados nacionais e estaduais brasileiros pelo algoritmo de Páscoa (Computus) — `services/holidays/index.js` · `getEasterHolidays`
✓ Busca de hospitais por UF, município, atendimento e distância geográfica a partir de snapshot commitado — `services/hospitais/index.js` · `getHospitaisProximos`
✓ Testes de contrato e unidade por endpoint (cnpj-contract, cep-timeout, banks-v1) — `tests/cnpj-contract.test.js` · `getCnpjData`
✗ Páginas de API do Next.js expõem endpoints públicos de CEP, CNPJ, FIPE, PIX, câmbio etc. — `pages/api/cep/v2/[cep].js` · `getJsonDoc`

### bytecodealliance/wasi-rs — descartar

- Código: 93 arquivos, 64 KB; linguagens: rs 20 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 com exceção LLVM e MIT (arquivos LICENSE-APACHE/LICENSE-MIT na árvore))
- Serve ao zylos: Nada diretamente: são bindings de consumidor WASI (lado do componente), não de host. O zylos executa WASM como host (F17), e o plano não precisa de bindings wasip2/p3 para dentro dos módulos.
- Já no plano: não

✓ Crate wasip1 exporta bindings gerados de WASI snapshot preview1 a partir de witx, sem_std com feature std opcional — `crates/wasip1/src/lib.rs` · `lib_generated`
✓ Crate wasip2 fornece bindings wit-bindgen para os worlds wasi:cli/command e wasi:http/proxy, com macros de export — `crates/wasip2/src/lib.rs` · `_export_command`
✓ Crate wasip3 adiciona bindings para o world wasi:http/service com suporte async e http_compat — `crates/wasip3/src/lib.rs` · `_export_service`
✓ http_compat adapta corpos de requisição/resposta WASI para os tipos http/http_body com streaming via StreamReader — `crates/wasip3/src/http_compat/mod.rs` · `IncomingBody`
✓ wasi-ext expõe RNG do host seguro e inseguro implementando as traits do crate rand sobre random::get_random_u64 — `crates/wasi-ext/src/rand.rs` · `HostRng`
✓ witx-bindgen é um gerador de código Rust a partir de arquivos .witx, legado do formato substituído pelo WIT — `crates/witx-bindgen/src/lib.rs` · `generate`

### c0mpiler/southparkdata — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório só contém arquivos CSV, um por temporada, sem código em nenhuma linguagem — `All-seasons.csv` · `All-seasons.csv`
✗ Dados organizados por temporada (Season-1 a Season-18) como CSVs soltos — `Season-1.csv` · `Season-1.csv`
✗ Sem arquivo de licença e zero bytes de código identificados — `README.md` · `README.md`
✗ Nenhum arquivo de código central com trechos (resumo indica 'nenhum arquivo de código encontrado') — `README.md` · `README.md`

### courtsbr/tjdf — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: YEAR: 2018 COPYRIGHT HOLDER: Associação Brasileira de Jurimetria (modelo: Sem licença de código identificável além de um cabeçalho de copyright de 2018 (Associação Brasileira de Jurimetria); não é uma licença open-source padrão (MIT/Apache-2.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Funções de download de consultas judiciais do TJDF/TJDFT (CJSG, CPOPG, decisões), scrape de HTML — nada reaproveitável a agentes — `R/baixar_tjdft_cjsg.R` · `baixar_tjdft_cjsg`
✓ Leitura/parsing de página de processo do TJDFT via scraping web, não via API — `R/ler_tjdft_cpopg.R` · `ler_tjdft_cpopg`
✓ Baixar decisões individuais do tribunal — `R/baixar_tjdft_decisao.R` · `baixar_tjdft_decisao`
✗ Repositório é um pacote R (tem DESCRIPTION, NAMESPACE e .Rproj), não Rust; nenhum byte de código foi coletado no resumo — `DESCRIPTION` · `DESCRIPTION`
✗ Dependência de infraestrutura antiga de CI (.travis.yml, appveyor.yml), inativa hoje — `.travis.yml` · `.travis.yml`
✗ Licença de 2018 da Associação Brasileira de Jurimetria; projeto aparentemente abandonado — `LICENSE` · `LICENSE`

### courtsbr/tjsp — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Funções de consulta ao cjpg (consulta de movimentações de 1ª instância) com paginação e sessão — `R/cjpg.R` · `cjpg`
✓ Funções de consulta ao cjsg (jurisprudência de 2ª instância) — `R/cjsg.R` · `cjsg`
✓ Consulta ao cposg (processos de 2ª instância) com variante para um processo só — `R/cposg.R` · `cposg`
✓ Download de PDF de inteiro teor de processo — `R/inteiro-teor.R` · `download_pdf`
✓ Parsers separados das tabelas de resultado de cjpg e cjsg — `R/parse-cjpg.R` · `parse_cjpg`
✗ Repositório é um pacote R (tjsp.Rproj, DESCRIPTION, NAMESPACE), não Rust; o resumo registra 0 KB de bytes de código e nenhum trecho de código, então os símbolos abaixo vêm dos nomes de arquivo da árvore, não de trechos — `DESCRIPTION` · `tjsp.Rproj`
✗ Documentação só de roxygen (man/*.Rd) e vignette de exemplo; nada de código executável listado no trecho — `vignettes/decision.Rmd` · `parse_cjsg`

### cuviper/rayon-cond — descartar

- Código: 7 arquivos, 24 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Define um enum que envolve um ParallelIterator do Rayon ou um Iterator serial com API comum — `src/lib.rs` · `CondIterator`
✓ Construtor que escolhe paralelo ou serial conforme um bool — `src/lib.rs` · `new`
✓ Converte um iterador serial em paralelo via par_bridge retornando Either — `src/lib.rs` · `into_parallel`
✓ Macros internas para despachar métodos entre os ramos paralelo e serial — `src/lib.rs` · `either`
✓ Envolve adaptadores como filter e map preservando o modo paralelo/serial — `src/lib.rs` · `wrap_either`
✓ Implementa reduce/fold com comportamento distinto para o caso serial (fold acumulado em once) — `src/lib.rs` · `fold`
✓ Crate pequeno e experimental (um único arquivo Rust de ~24 KB) com dupla licença MIT/Apache e sem arquivo LICENSE listado na raiz além de LICENSE-APACHE e LICENSE-MIT — `Cargo.toml` · `rayon-cond`

### dadosgovbr/catalogos-dados-brasil — descartar

- Código: 14 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê dados/catalogos.csv e converte cada linha em um registro de portal com campos como name, url, api_endpoint e tags — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `slug`
✓ Gera slug normalizando acentos e substituindo caracteres não alfanuméricos por hífen — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `slug`
✓ Classifica entidades como 'outros' reconhecendo nomes de tribunais, TCE, TCM e MP — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `is_other`
✓ Monta descrição textual do portal com base em município, estado e poder (Executivo/Legislativo) — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `description`
✓ Quando a solução do catálogo é CKAN, deriva api_endpoint em /api/3 e api_type 'CKAN API' — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `description`
✓ Escreve portais.csv com DictWriter usando uma lista fixa de fieldnames de metadados — `scripts/exportacao/dataportals.org/dataportals.org-export.py` · `fieldnames`
✗ Os 'dados' do projeto são CSVs de catálogos (catalogos.csv, solucao.csv), não código executável — `dados/catalogos.csv` · `n/a`
✗ Exemplo de uso é apenas um notebook de tutorial com pandas, sem biblioteca ou mecanismo — `scripts/uso/como-usar-com-o-pandas.ipynb` · `n/a`

### dalek-cryptography/subtle — descartar

- Código: 16 arquivos, 34 KB; linguagens: rs 6 arq.; licença detectada: LICENSE: Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved. Copyright (c) 2016-2024 Isis Agora  (modelo: BSD-3-Clause (copyright dalek cryptography / Isis Agora Lovecruft, Henry de Valence))
- Serve ao zylos: Nada diretamente como código a assimilar; no máximo, se o zylos um dia precisar de comparação de segredos em tempo constante (ex.: verificar HMAC de recibo de execução do item 35.1), usar o crate `subtle` como dependência.
- Já no plano: não

✓ Define o tipo Choice, wrapper de u8 (0 ou 1) com barreira de otimização via leitura volátil para implementações constant-time — `src/lib.rs` · `Choice`
✓ Fornece a trait ConstantTimeEq com métodos ct_eq/ct_ne que retornam Choice em vez de bool, com implementação para slices que compara em tempo independente do conteúdo — `src/lib.rs` · `ConstantTimeEq`
✓ Implementa uma barreira de otimização própria (read_volatile) para impedir que o compilador infira que o valor é booleano, sem depender de nightly — `src/lib.rs` · `black_box`
✓ Crate no_std com feature opcional std e feature const-generics para implementar as traits em arrays [T; N] — `src/lib.rs` · `ConditionallySelectable`
✓ Contém fuzzers que verificam que conditional_assign atribui corretamente com escolha 0 e 1 para vários tipos inteiros — `fuzz/fuzzers/conditional_assign_u8.rs` · `conditional_assign`
✓ Tem testes e fuzzers dedicados, além de CI próprio — `.github/workflows/test.yml` · `test`
✓ Licença BSD-like com copyright da dalek cryptography, atribuindo direitos a autores do projeto — `LICENSE` · `Copyright`

### dirs-dev/dirs-sys-rs — descartar

- Código: 9 arquivos, 15 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (LICENSE-APACHE e LICENSE-MIT; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Resolve o diretório home no Unix via variável HOME com fallback a getpwuid_r do libc — `src/lib.rs` · `home_dir`
✓ Resolve pastas conhecidas do Windows (AppData, Downloads, Desktop etc.) via SHGetKnownFolderPath — `src/lib.rs` · `known_folder`
✓ Faz parsing do arquivo user-dirs.dirs do XDG em um HashMap de caminhos — `src/xdg_user_dirs.rs` · `parse_user_dirs`
✓ Desfaz o escaping POSIX shell dos valores do user-dirs.dirs — `src/xdg_user_dirs.rs` · `shell_unescape`
✓ Retorna um único diretório XDG sob demanda em vez de parsear tudo — `src/xdg_user_dirs.rs` · `single`
✓ Função utilitária para validar caminho absoluto de OsString — `src/lib.rs` · `is_absolute_path`
✓ Cobertura de Redox via crate redox_users, com cfg por alvo — `src/lib.rs` · `target_redox`

### dtolnay/monostate — descartar

- Código: 45 arquivos, 38 KB; linguagens: rs 23 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz e em impl/))
- Serve ao zylos: Nada essencial; no máximo um utilitário nitpick para desserializar enums untagged de respostas de APIs externas em que a tag tem tipo/valor inconsistente, caso que o plano não lista mas que é trivial de substituir por match manual.
- Já no plano: não

✓ Macro proc-macro MustBe! que gera tipos zero-sized restringindo a desserialização Serde a um literal exato (str, char, inteiro, bool, byte) — `impl/src/lib.rs` · `MustBe`
✓ Codifica strings constantes como árvore K-ária de tuplas de structs genéricas const para MustBeStr — `impl/src/lib.rs` · `must_be_str`
✓ Structs marker públicos por inteiro e bool com parâmetro const genérico (MustBeU8, MustBeI128, MustBeBool etc.) — `src/lib.rs` · `MustBePosInt`
✓ Álphabeto de type aliases que embute letras como parâmetros const char — `src/alphabet.rs` · `letters`
✓ Implementa Deserialize com Visitor que rejeita qualquer valor diferente do literal esperado, com erros de invalid_value — `src/deserialize.rs` · `MustBePosIntVisitor`
✓ Trait ConstStr exportado para strings em nível de tipo — `src/lib.rs` · `ConstStr`
✓ Trait ConstStr reexportado e implementações de Display/Debug/Default para todos os tipos MustBe* — `src/display.rs` · `MustBeStr`
✗ Testes de compilação negativa (ui tests) cobrindo overflow, float e len incorreto — `tests/ui/bad_integer.rs` · `compiletest`

### dtolnay/proc-macro2 — descartar

- Código: 41 arquivos, 95 KB; linguagens: rs 19 arq.; licença detectada: sem arquivo de licença (modelo: MIT ou Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo de licença único))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece um tipo TokenStream que envolve a API de proc_macro do compilador, utilizável fora de proc-macros e testável em unidade — `src/lib.rs` · `TokenStream`
✓ Detecta em tempo de execução se a API do compilador proc_macro está disponível, com fallback via panic::catch_unwind — `src/detection.rs` · `inside_proc_macro`
✓ Implementação alternativa completa do parser de tokens para uso fora do compilador, com parseamento de string para TokenStream — `src/fallback.rs` · `from_str_checked`
✓ Oferece spans de abertura e fechamento de grupos delimitados em representação compacta — `src/extra.rs` · `DelimSpan`
✓ Representa posição linha/coluna de um span de código-fonte — `src/location.rs` · `LineColumn`
✓ Invalida spans obsoletos da thread após processar mais de 2^32 bytes de código — `src/extra.rs` · `invalidate_current_thread_spans`
✓ Inclui alvo de fuzzing para parseamento de TokenStream — `fuzz/fuzz_targets/parse_token_stream.rs` · `parse_token_stream`

### dtolnay/syn — descartar

- Código: 167 arquivos, 111 KB; linguagens: rs 84 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: nada direto: o zylos não precisa de parser de código Rust; se um dia o code mode quiser analisar Rust, seria como dependência comum do crates.io, não como repositório a assimilar. Talvez o padrão de codegen de traits a partir de uma descrição JSON seja a única inspiração tangencial.
- Já no plano: não

✓ Biblioteca que parseia um fluxo de tokens Rust em árvore sintática, voltada a macros procedurais — `src/lib.rs` · `DeriveInput`
✓ Buffer de tokens endereçável estavelmente com cursor barato de copiar, implementação interna com unsafe — `src/buffer.rs` · `TokenBuffer`
✓ Parser de atributos Rust (meta, argumentos aninhados) para macros — `src/attr.rs` · `Attribute`
✓ Codegen gera programaticamente os traits de travessia Visit, VisitMut e Fold a partir da árvore sintática — `codegen/src/main.rs` · `generate`
✓ Crate syn-codegen fornece descrição JSON da árvore sintática consumível por qualquer linguagem — `json/src/lib.rs` · `Definitions`
✓ Classificação de expressões para regras de ponto-e-vírgula/vírgula na impressão do código — `src/classify.rs` · `requires_comma_to_be_match_arm`
✓ Macro para declarar palavras-chave customizadas com parse e impressão — `src/custom_keyword.rs` · `custom_keyword`
✓ Fuzzing dedicado ao parser com alvos parse_file e parse_literal — `fuzz/fuzz_targets/parse_file.rs` · `parse_file`

### dtolnay/thiserror — descartar

- Código: 118 arquivos, 21 KB; linguagens: rs 18 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz e em impl/; o resumo de 'sem arquivo de licença' é impreciso))
- Serve ao zylos: Nada diretamente: no máximo seria dependência passiva (#[derive(Error)]) nos crates de erro do zylos, papel que já é padrão no ecossistema Rust e não é um mecanismo do plano.
- Já no plano: não

✓ Derive macro `Error` gera impls de Display, From e source a partir dos atributos #[error], #[from], #[source] e #[backtrace] — `impl/src/lib.rs` · `derive_error`
✓ Probe em tempo de build detecta suporte ao recurso instável error_generic_member_access e emite cargo:rustc-cfg condicional — `build.rs` · `compile_probe`
✓ Trait selado AsDynError converte tipos em dyn Error para uso interno nas macros expandidas — `src/aserror.rs` · `AsDynError`
✓ Trait AsDisplay evita inferência estranha com Path/PathBuf e funciona com e sem std, incluindo placeholder quando a feature std está desligada — `src/display.rs` · `AsDisplay`
✓ Suporte a provide do Error encaminhado via trait ThiserrorProvide quando error_generic_member_access está ativo — `src/provide.rs` · `ThiserrorProvide`
✓ Crate é no_std com feature std condicional, ativada automaticamente quando rustc < 1.81 sem std — `src/lib.rs` · `private`
✗ Cobertura extensa de testes de UI com arquivos .stderr de diagnóstico de compilador para casos como transparent, duplicate-fmt e from-not-source — `tests/compiletest.rs` · `compiletest`

### eemeli/yaml — descartar

- Código: 154 arquivos, 33 KB; linguagens: ts 73 arq., js 5 arq.; licença detectada: LICENSE: Copyright Eemeli Aro <[e-mail removido]>  (modelo: ISC — LICENSE: Copyright Eemeli Aro)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser YAML completo com API pública de parse/stringify e suporte a YAML 1.1 e 1.2 — `src/index.ts` · `parseAllDocuments`
✓ Pipeline de composição que resolve documentos a partir de tokens do parser — `src/compose/composer.ts` · `Composer`
✓ Erros com código tipado, posição linha/coluna e formatação visual do erro com apontador de coluna — `src/errors.ts` · `prettifyError`
✓ Mitigação de billion laughs por contagem máxima de alias (maxAliasCount) — `src/options.ts` · `maxAliasCount`
✓ Lexer e parser de CST próprios, com rastreador de linhas para posições de erro — `src/parse/line-counter.ts` · `LineCounter`
✓ CLI de inspecionar/processar YAML (lex, cst, valid, saída JSON) sobre stdin — `src/cli.ts` · `cli`
✓ Visitor de documentos para transformações de nós — `src/visit.ts` · `visit`
✓ Testes de conformidade contra yaml-test-suite e suíte JSON — `tests/yaml-test-suite.ts` · `testEvents`

### elalish/manifold — descartar

- Código: 485 arquivos, 108 KB; linguagens: cpp 46 arq., h 35 arq., ts 19 arq., py 14 arq., sh 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa arranjo de segmentos 2D via varredura de Bentley-Ottmann com regra de bloco 7.6.2 de Smith e aplicação de regra de preenchimento (Add, Intersect, EvenOdd, NonZero) — `src/boolean2_sweep.cpp` · `SweepPass`
✓ Executa booleanos de polígonos 2D (união, interseção, subtração) achatando Polygons em vértices e arestas com multiplicidade — `src/boolean2.cpp` · `Boolean2D`
✓ Fornece offset de polígonos com joins round/miter/square/bevel, base para CrossSection::Offset — `src/boolean2_offset.cpp` · `OffsetContour`
✓ Infere epsilon de robustez de ponto flutuante a partir da escala absoluta das coordenadas (fórmula de orçamento alfa de Smith) — `src/boolean2_predicates.cpp` · `EpsilonFromScale`
✓ Oferece compatibilidade C++17/C++20 para atomic_ref e atomic shared_ptr, infraestrutura interna da biblioteca — `src/atomic_compat.h` · `AtomicRef`
✓ Exporta bindings WASM/TypeScript com editor CAD e CLI manifold-cad para npm — `bindings/wasm/manifold-cad/lib/manifoldCAD.ts` · `manifoldCAD`
✓ Diagnostics opcionais gravam fases do pipeline booleano para depuração — `src/boolean2_diagnostics.h` · `TraceRecorder`

### evolutionapi/evolution-api — descartar

- Código: 366 arquivos, 56 KB; linguagens: ts 187 arq., sh 5 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que inicializa Prisma, CORS, SSL opcional e o gerenciador de instâncias de WhatsApp — `src/main.ts` · `bootstrap`
✓ Composição de todos os controladores de integração (WhatsApp/Baileys, Meta, chatbots) num módulo singleton — `src/api/server.module.ts` · `WAMonitoringService`
✓ Motor de cache com dois backends trocáveis, Redis ou local (NodeCache) — `src/cache/cacheengine.ts` · `CacheEngine`
✓ Cache Redis com operações hash e varredura de chaves por prefixo — `src/cache/rediscache.ts` · `RedisCache`
✓ Webhook de erros global que posta o erro num endpoint externo — `src/main.ts` · `onUnexpectedError`
✓ Configuração tipada por variáveis de ambiente para RabbitMQ, Kafka, SQS, NATS, S3, Sentry etc. — `src/config/env.config.ts` · `ConfigService`
✓ Integrações de chatbot pluggable (Typebot, Dify, Flowise, n8n, OpenAI) cada uma com controller/service/schema próprios — `src/api/integrations/chatbot/chatbot.controller.ts` · `ChatbotController`
✗ Autenticação por chave de API global em guard do Express — `src/api/guards/auth.guard.ts` · `auth.guard`

### facebook/react-native — descartar

- Código: 8482 arquivos, 27 KB; linguagens: js 1438 arq., h 1277 arq., kt 808 arq., cpp 539 arq., py 44 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera view config de componentes nativos via plugin Babel que substitui o export padrão pelo código gerado — `packages/babel-plugin-codegen/index.js` · `generateViewConfig`
✓ Dev-server do CLI com middlewares de eventos, mensagens e cabeçalhos de segurança — `packages/community-cli-plugin/src/dev-server/createDevServerMiddleware.js` · `createDevServerMiddleware`
✓ Validação de origem permitida no dev-server (WebSocket) — `packages/community-cli-plugin/src/dev-server/isAllowedOrigin.js` · `isAllowedOrigin`
✓ Normalização de cores CSS para inteiro com cache de 1024 entradas — `packages/normalize-color/index.js` · `normalizeColor`
✓ Plugin ESLint com regras platform-colors e no-deep-imports — `packages/eslint-plugin-react-native/index.js` · `no-deep-imports`
✓ Polifills resolvidos via require.resolve para console e error-guard — `packages/polyfills/index.js` · `error-guard`
✓ Frontend do debugger escolhido por variável de ambiente apontando para dist/third-party — `packages/debugger-frontend/index.js` · `frontEndPath`

### faern/oneshot — descartar

- Código: 42 arquivos, 94 KB; linguagens: rs 11 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE; o resumo diz 'sem arquivo de licença', mas os arquivos existem na árvore))
- Serve ao zylos: nada
- Já no plano: não — comunicação interna já coberta por padrões próprios (ex.: zylos-task-durability, live-comm, agui_api.rs); nenhuma fase precisa de um canal oneshot específico

✓ Cria canal oneshot com alocação única no heap contendo estado atômico de 1 byte, mensagem e waker; send é lock- e wait-free — `src/lib.rs` · `channel`
✓ Struct interna do canal usa AtomicU8 de estado e UnsafeCell com MaybeUninit para mensagem e waker, com acesso por interior mutability — `src/channel.rs` · `Channel`
✓ Receptor oferece try_recv não bloqueante, recv bloqueante com park, recv_timeout e suporte assíncrono via IntoFuture — `src/receiver.rs` · `try_recv`
✓ Sender::send consome o sender e transita estados via fetch_add(AcqRel), acordando thread (UNPARKING) ou tarefa assíncrona — `src/sender.rs` · `send`
✓ Estados do canal codificados em bits (EMPTY, MESSAGE, RECEIVING, UNPARKING, DISCONNECTED) para trocar cmpxchg por fetch_* mais baratos — `src/states.rs` · `UNPARKING`
✓ SendError permite recuperar a mensagem não entregue via into_inner e é responsável por liberar o canal — `src/errors.rs` · `SendError`
✓ Box próprio substitui o std apenas para funcionar sob os testes do loom com alocação instrumentada — `src/loombox.rs` · `Box`
✗ Testes com loom, Miri e verificação de vazamento de memória cobrem os casos de borda de sincronização — `tests/loom.rs` · `raw`

### fastino-ai/gliner2 — descartar

- Código: 303 arquivos, 188 KB; linguagens: py 111 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Facade Classifier com cache LRU de esquemas compilados por fingerprint e validação de config — `gliner2/classification/engine.py` · `Classifier`
✓ Motor de extração pública compartilhada entre arquiteturas span e boundary via mixin — `gliner2/inference/runtime.py` · `ExtractorRuntimeMixin`
✓ Auto-registro de arquiteturas span e boundary no AutoExtractor — `gliner2/inference/engine.py` · `AutoExtractor`
✓ Motor Joint IE com otimizadores beam/greedy e resolução de esquema compilado — `gliner2/joint_ie/engine.py` · `JointIEEngine`
✓ Decodificação de candidatos de spans com resolução de sobreposição e cópia CPU única — `gliner2/models/boundary/engine.py` · `BoundaryExtractor`
✓ Benchmark estatístico com teste t pareado e Welch para otimizações — `benchmark_statistical.py` · `run_e2e`
✓ Formatação de resultados com deduplicação de spans e inclusão opcional de confiança — `gliner2/inference/runtime.py` · `format_results`

### fawazahmed0/currency-api — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém somente um README.md, sem qualquer arquivo de código — `README.md` · `README.md`
✗ O resumo reporta 1 arquivo, 0 KB e nenhuma linguagem com bytes de código — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### feedbin/feedbin-api — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas README.md e arquivos de documentação em content/, nenhum arquivo de código em nenhuma linguagem — `README.md` · `(nenhum símbolo — sem código)`
✗ Documenta autenticação da API do Feedbin (leitor de feeds), não implementando nada — `content/authentication.md` · `(nenhum símbolo — só docs)`
✗ Documenta endpoints de entries/unread/starred, tema de leitura de RSS, fora do escopo de agentes de IA — `content/entries.md` · `(nenhum símbolo — só docs)`
✗ Documenta extração de conteúdo completo de páginas (extract-full-content), apenas descritivo — `content/extract-full-content.md` · `(nenhum símbolo — só docs)`
✗ Sem arquivo de licença e 0 bytes de código, impossibilitando reaproveitamento — `README.md` · `(nenhum símbolo — sem código)`
✗ Mecanismo de saved searches documentado, sem implementação — `content/saved-searches.md` · `(nenhum símbolo — só docs)`

### flutter/flutter — descartar

- Código: 16389 arquivos, 255 KB; linguagens: dart 2836 arq., h 1489 arq., cc 1479 arq., java 213 arq., swift 119 arq.; licença detectada: LICENSE: Copyright 2014 The Flutter Authors. All rights reserved.  (modelo: BSD-style 3-clause (Copyright The Flutter Authors))
- Serve ao zylos: nada
- Já no plano: não

✓ Define o widget raiz de aplicações com design iOS, envolvendo WidgetsApp com rotas nomeadas, tema e navegação — `packages/flutter/lib/src/cupertino/app.dart` · `CupertinoApp`
✓ Define o widget raiz de aplicações Material com tema claro/escuro, rotas e ScaffoldMessenger — `packages/flutter/lib/src/material/app.dart` · `MaterialApp`
✓ Implementa resolução de locales com prioridade languageCode+scriptCode+countryCode para localização de apps — `packages/flutter/lib/src/widgets/app.dart` · `basicLocaleListResolution`
✓ Sistema de roteamento declarativo que converte RouteInformation em Pages para o Navigator, com suporte a restauração de estado serializado — `packages/flutter/lib/src/widgets/router.dart` · `RouterConfig`
✓ Comando `flutter run` monta opções de depuração (hot reload, VM service, renderização Impeller, WASM web) e cria DebuggingOptions para dispositivos — `packages/flutter_tools/lib/src/commands/run.dart` · `RunCommandBase`
✓ Servidor DAP de depuração de uso único que comunica por stdin/stdout, criado por sessão de debug no editor — `packages/flutter_tools/lib/src/debug_adapters/server.dart` · `DapServer`
✓ Repositório mantém skills de agente em Markdown com scripts Dart auxiliares (ex.: cherry-pick, análise de flakes de CI) — `.agents/skills/flutter-cherry-pick/scripts/flutter_cp.dart` · `main`

### franp-code/api-times-adder — descartar

- Código: 5 arquivos, 3 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria um servidor Express que escuta na porta do ambiente e monta o roteador em /api/v1 — `index.js` · `app.listen`
✓ Rota GET raiz responde 405 pedindo POST — `routes/mainRouter.js` · `router.get`
✓ Rota POST valida corpo como array de até 200 strings de tempo e soma horas/minutos/segundos — `routes/mainRouter.js` · `comunicateErrors`
✓ Converte o total em segundos de volta para formato hh:mm:ss na resposta — `routes/mainRouter.js` · `totalSeconds`
✓ Habilita parsing de JSON no corpo das requisições — `index.js` · `express.json`
✓ Rejeita valores com partes não numéricas e quantidades erradas de dois-pontos — `routes/mainRouter.js` · `isNaN`
✗ Projeto sem arquivo de licença e sem testes; README e package.json apenas acompanham o demo — `package.json`

### georgemarmelstein/bnp-api — descartar

- Código: 11 arquivos, 24 KB; linguagens: py 3 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP FastMCP que expõe a ferramenta buscar_precedentes para a API pública do CNJ — `src/bnp_api/server.py` · `buscar_precedentes`
✓ Cliente HTTP com retry exponencial via tenacity e timeout de 30s — `src/bnp_api/server.py` · `BNPApi`
✓ Dataclass que padroniza resultados de precedente com conteúdo, fonte, tipo, órgão e metadata — `src/bnp_api/server.py` · `ResultadoPrecedente`
✓ Formatação de resultados como XML com escape manual de caracteres — `src/bnp_api/server.py` · `_formatar_resultados_xml`
✓ Truncagem de texto por número aproximado de tokens (~4 chars/token) — `src/bnp_api/server.py` · `_truncar_por_tokens`
✓ Mapeamento fixo dos tipos de precedentes (RG, RR, SV, SUM, IRDR, IAC, PUIL) — `src/bnp_api/server.py` · `TIPOS_PRECEDENTES`
✓ Entrada do servidor MCP via transporte stdio — `src/bnp_api/__init__.py` · `main`
✓ Script de instalação que injeta o servidor no claude_desktop_config.json via uvx — `install.ps1` · `serverConfig`

### xiph/opus — descartar

- Código: 768 arquivos, 138 KB; linguagens: c 242 arq., py 219 arq., h 140 arq., sh 14 arq.; licença detectada: COPYING: Copyright 2001-2023 Xiph.Org, Skype Limited, Octasic,                     Jean-Marc Valin, Timothy B. Terriberry, (modelo: 3-clause BSD (Xiph.Org/Skype/Amazon/Google, COPYRIGHT 2001-2023))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementação do codec Opus com codificador/decodificador celt — `celt/celt_encoder.c` · `celt`
✓ Codificação estéreo com conversão LR para MS — `silk/main.h` · `silk_stereo_LR_to_MS`
✓ Análise tonal com detecção de VAD e largura de banda — `src/analysis.c` · `tonality_analysis_init`
✓ Parser de extensões do pacote Opus (idade: 2022) — `src/extensions.c` · `opus_extension_iterator_init`
✓ Matrizes de projeção para decodificação ambisônica até ordem 12 — `src/mapping_matrix.c` · `mapping_matrix_init_transposed`
✓ Modelo DNN de PLC em C com treino em PyTorch separado — `dnn/lpcnet_plc.c` · `LPCNet`
✗ Suite de testes unitários do celt — `celt/tests/test_unit_mdct.c` · `test_unit_mdct`

### xiph/vorbis — descartar

- Código: 421 arquivos, 72 KB; linguagens: h 49 arq., c 33 arq., sh 2 arq., cc 2 arq., py 1 arq.; licença detectada: COPYING: Copyright (c) 2002-2020 Xiph.org Foundation  (modelo: BSD-estyle (COPYING: Copyright (c) 2002-2020 Xiph.org Foundation))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa a análise de codificação de um bloco PCM, despachando para o mapping 0 e montando o ogg_packet de saída — `lib/analysis.c` · `vorbis_analysis`
✓ Gerencia taxa de bits na codificação com reservatório min/avg/max e escolha de packetblob por floater — `lib/bitrate.c` · `vorbis_bitrate_addblock`
✓ Faz pack/unpack de codebooks no bitstream, com verificação de limites na leitura — `lib/codebook.c` · `vorbis_decbook_unpack`
✓ Define structs de decodificação rápida de codebook (tabela de fastpath, codelist, codelengths) — `lib/codebook.h` · `dec_codebook`
✓ Gerencia janelamento, overlap-add e acumulador de PCM com dois tamanhos de bloco — `lib/block.c` · `vorbis_block_init`
✓ Define vtables genéricas de backend para floor, residue e mapping do codec — `lib/backends.h` · `vorbis_func_floor`
✓ Programa utilitário de teste que imprime a escala bark para várias taxas de amostragem — `lib/barkmel.c` · `main`

### xujialiu/zotero-tts — descartar

- Código: 1990 arquivos, 298 KB; linguagens: ts 176 arq., mjs 9 arq., js 4 arq., ps1 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de leitura em voz alta que intercepta o gerenciador do Zotero e cria sessões de áudio por aba — `src/read-aloud/engine/index.ts` · `createEngine`
✓ Provedores de TTS múltiplos (Azure, OpenAI, Fish, Cloudflare, Kokoro local) via fábrica — `src/core/providers/factory.ts` · `createProvider`
✓ Vozes do sistema operacional sintetizadas via processo auxiliar (daemon no Windows, say no macOS) — `src/core/providers/system/index.ts` · `createSystemProvider`
✓ Alinhamento de palavras faladas ao texto-fonte por LCS com bridging e janela limitada — `src/core/align.ts` · `alignWordsToText`
✓ Âncoras de texto com normalização NFC/NFD e correspondência por tokens para retomar posições de leitura — `src/core/document-anchor.ts` · `matchAnchor`
✓ Interceptação do push de leitores do Zotero para injetar interface remota própria — `src/read-aloud/index.ts` · `installHijack`
✓ Sincronização de configurações e posições via WebDAV entre máquinas — `src/core/settings-sync-transport.ts` · `createSettingsSyncTransport`

### zackriya-solutions/meetily — descartar

- Código: 548 arquivos, 154 KB; linguagens: rs 146 arq., tsx 118 arq., ts 56 arq., sh 14 arq., ps1 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Captura de áudio de microfone e sistema com comandos Tauri de iniciar/parar gravação e sincronização de transcrição com timestamps relativos à gravação — `frontend/src-tauri/src/lib.rs` · `start_recording`
✓ Pipeline de áudio modular extenso: VAD, mixador FFmpeg, buffer pool, detecção de hardware e monitor de dispositivos — `frontend/src-tauri/src/audio/mod.rs` · `AudioPipelineManager`
✓ Backend FastAPI que processa transcrições em chunks com overlap e agrega sumário estruturado em blocos (ações, decisões, próximos passos) — `backend/app/main.py` · `SummaryProcessor`
✓ Helper local de inferência llama_cpp_2 com protocolo JSON via stdin/stdout e cálculo heurístico de offload de camadas na GPU conforme VRAM — `llama-helper/src/main.rs` · `calculate_gpu_layers`
✓ Servidor HTTP C++ do whisper.cpp com diarização, timestamps por palavra e múltiplos formatos de saída — `backend/whisper-custom/server/server.cpp` · `whisper_params`
✓ Provedores de transcrição plugáveis (Whisper, Parakeet) com pool de workers de transcrição — `frontend/src-tauri/src/audio/transcription/mod.rs` · `whisper_provider`
✓ Sistema de áudio 'v2' declarado moderno mas com métodos vazios (TODO 'Phase 2'), indicando código incompleto/casca — `frontend/src-tauri/src/audio_v2/lib.rs` · `ModernAudioSystem`

### zoom/probesdk-web — descartar

- Código: 98 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.md: Use of this SDK is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/). (modelo: Proprietária — 'Use of this SDK is subject to our Terms of Use' (Zoom Video SDK Terms); não é open source)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença é apenas referência a Termos de Uso proprietários da Zoom, não uma licença de código aberto — `LICENSE.md` · `Terms of Use`
✓ Documentação gerada por JSDoc cobre apenas dois módulos, Prober e Reporter — `docs/Prober.html` · `Prober`
✗ Repositório contém apenas artefatos distribuídos compilados, sem código-fonte: 0 bytes de código por linguagem detectada — `dist/index.esm.js` · `(nenhum símbolo de código-fonte; apenas bundle minificado)`
✗ Biblioteca distribui um módulo WebAssembly de probing junto aos bundles JS — `dist/prober.wasm` · `(binário WASM, sem símbolos legíveis)`
✗ Pacote npm voltado a medir conectividade/qualidade para o Video SDK da Zoom, não a agentes de IA — `package.json` · `(sem código; apenas metadados do pacote)`
✗ Árvore é 98 arquivos, majoritariamente fontes, CSS e scripts da página de documentação gerada — `docs/index.html` · `(HTML de documentação, sem lógica do SDK)`

### zoom/rtms-sdk-cpp — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém somente três arquivos: .gitignore, LICENSE e README.md — `README.md` · `README.md`
✗ Nenhum arquivo de código foi encontrado no trecho dos arquivos centrais — `README.md` · `README.md`
✗ Nenhuma linguagem de programação registrada em bytes de código — `LICENSE` · `LICENSE`
✗ Licença MIT declarada no arquivo LICENSE — `LICENSE` · `LICENSE`

### zoom/videosdk-rtms-transcribe-audio — descartar

- Código: 20 arquivos, 19 KB; linguagens: ts 5 arq., js 2 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/) (modelo: LICENSE.md — sujeito aos Terms of Use do Video SDK da Zoom (não é licença open source clara; uso vinculado à conta Zoom))
- Serve ao zylos: Nada diretamente: é um exemplo Zoom-específico em TypeScript, sem motor de transcrição genérico nem mecanismo reaproveitável em Rust. O único interesse indireto seria o padrão de keep-alive/backpressure de WebSocket de áudio, já trivial.
- Já no plano: não

✓ Servidor Express recebe webhook da Zoom e valida o endpoint com HMAC-SHA256 do plainToken — `server/index.ts` · `ZoomSecretToken`
✓ Conecta ao WebSocket de sinalização RTMS e responde KEEP_ALIVE (msg_type 12/13) e handshake msg_type 1 com assinatura HMAC — `server/index.ts` · `connectToSignalingWebSocket`
✓ Após handshake de mídia (msg_type 2/4), abre WebSocket de áudio pedindo PCM/L16 16 kHz mono e encaminha pacotes msg_type 14 — `server/index.ts` · `connectToMediaWebSocket`
✓ Classe que mantém sessão de transcrição no serviço Scribe da Zoom (wss://api.zoom.us/v2/aiservices/scribe/live), enviando silêncio sintético para não cair o idle timeout — `server/scribe.ts` · `ScribeSession`
✓ Fragmenta áudio base64 em quadros binários de até 3200 bytes (100 ms) com controle de backpressure via bufferedAmount — `server/scribe.ts` · `sendAudio`
✓ Gera JWT HS256 artesanal (iss/iat/exp) para autenticar no serviço Scribe — `server/util.ts` · `generateScribeToken`
✓ Gera assinatura JWT para o cliente web entrar na sessão do Video SDK — `server/util.ts` · `generateSignatureForWebApp`
✓ Cliente web usa o SDK Zoom para entrar na sessão e iniciar/parar os fluxos RTMS pela UI — `web/main.ts` · `startRTMSSession`

### api/odds-api — indisponível

repositório inexistente ou privado

### fayasnoushad/short-link-api — indisponível

repositório inexistente ou privado
