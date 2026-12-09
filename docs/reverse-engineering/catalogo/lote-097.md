# Catálogo — lote 097

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 2 · descartar 27 · indisponível 21 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [fzkuji/openprogram](https://github.com/fzkuji/openprogram) | garimpar | Código real e denso de agente de IA com ACP, MCP, CLI TUI, desktop, mas em Python/TS/Go (não Rust) e o plano zylos (F27/F37) já cobre quase tudo; interesse pontual em ACP e desenho de desktop. |
| 2 | [huggingface/tokenizers](https://github.com/huggingface/tokenizers) | garimpar | Biblioteca Rust madura de tokenização (BPE, Unigram, WordPiece) com pre-tokenizador SIMD bitstream e bindings WASM/Python; útil só como dependência para contagem de tokens, não como código a assimilar. |
| 3 | [deepanwadhwa/opendecision](https://github.com/deepanwadhwa/opendecision) | descartar | Motor Python de decisão semântica (NLI/zero-shot) para perguntas sobre estados/documentos, sem agentes, gateway, ferramentas nem infraestrutura que o zylos reutilize. |
| 4 | [derhuerst/vbb-rest](https://github.com/derhuerst/vbb-rest) | descartar | API REST Node.js para dados de transporte público de Berlim (HAFAS/VBB), sem relação alguma com agentes de IA, Rust ou qualquer parte do escopo do zylos. |
| 5 | [diljotsg/mcu-countdown](https://github.com/diljotsg/mcu-countdown) | descartar | API Flask em Python de contagem regressiva para lançamentos da TMDB (Marvel etc.), sem relação com agentes de IA em Rust do zylos. |
| 6 | [dubinc/dub](https://github.com/dubinc/dub) | descartar | Plataforma SaaS de encurtamento de links em TypeScript/Next.js, sem relação com agentes de IA em Rust do zylos; nada de mecanismo reaproveitável que o plano não cubra |
| 7 | [ebenezerdon/chat-app-vanilla-js](https://github.com/ebenezerdon/chat-app-vanilla-js) | descartar | Tutorial de chat em JS puro com persistência em localStorage, sem servidor, sem agentes e sem código reaproveitável ao zylos. |
| 8 | [egno/work-calendar](https://github.com/egno/work-calendar) | descartar | Micro-serviço Python/Flask para calendário de dias úteis da Rússia (data.gov.ru), sem relação com agentes de IA, Rust ou qualquer fase do plano do zylos. |
| 9 | [elder-plinius/cl4r1t4s](https://github.com/elder-plinius/cl4r1t4s) | descartar | Repositório sem nenhum código: é só uma coleção de textos de system prompts e ferramentas extraídos de produtos de terceiros (0 bytes de código, nenhuma linguagem) |
| 10 | [elizabethadegbaju/remotecalc](https://github.com/elizabethadegbaju/remotecalc) | descartar | API Django em Python de calculadora aritmética via base64, sem qualquer relação com Rust, agentes de IA ou componentes do zylos. |
| 11 | [f4r4n/movie-quote](https://github.com/f4r4n/movie-quote) | descartar | API Django REST de citações de filmes (CRUD, JWT, relatório mensal), Python sem relação com agentes de IA ou Rust, nada mecanicamente reaproveitável ao zylos. |
| 12 | [fanqi89/dsh-rea](https://github.com/fanqi89/dsh-rea) | descartar | É só um pacote de scripts de instalação (sh/ps1/C#) de ferramentas de engenharia reversa para um plugin MCP do DeepSeek Harness — sem Rust, sem agentes próprios e sem mecanismo reaproveitável ao zylos. |
| 13 | [first-fluke/mimic](https://github.com/first-fluke/mimic) | descartar | Extensões TS/VSCode para opencode com skills em Markdown e aprendizado de padrões de uso; nada disso é mecanismo Rust reaproveitável para o zylos, e a maior parte é documentação/templates. |
| 14 | [flintlib/flint](https://github.com/flintlib/flint) | descartar | Biblioteca C de aritmética numérica de alto desempenho (inteiros, bolas, funções hipergeométricas), sem qualquer relação com agentes de IA, gateways ou orquestração do zylos. |
| 15 | [gfxlabs/chat](https://github.com/gfxlabs/chat) | descartar | É o Tinode, servidor de mensageria instantânea (chat humano) em Go sem qualquer relação com agentes de IA, ferramentas, MCP ou execução de código. |
| 16 | [gobelieveio/im_service](https://github.com/gobelieveio/im_service) | descartar | Servidor de mensagens instantâneas (IM) em Go, multicanal (peer/grupo/sala/customer service), sem relação com agentes de IA, gateway de modelos, MCP, RAG ou qualquer componente do zylos. |
| 17 | [golang/go](https://github.com/golang/go) | descartar | Compilador, runtime e biblioteca padrão da linguagem Go, em Go/C, sem qualquer mecanismo de agente de IA reaproveitável ao zylos. |
| 18 | [haiwen/seafile](https://github.com/haiwen/seafile) | descartar | Sincronização de arquivos em C (estilo Git) para armazenamento em nuvem, sem qualquer relação com agentes de IA, gateway de modelos ou qualquer mecanismo do zylos. |
| 19 | [hemingkx/tokenskip](https://github.com/hemingkx/tokenskip) | descartar | Pipeline Python de pesquisa (treino LoRA e avaliação em GSM8K/MATH com compressão de CoT via LLMLingua-2) sem mecanismo reaproveitável em Rust para o zylos. |
| 20 | [hkuds/.github](https://github.com/hkuds/.github) | descartar | Não há nenhum código real: só um QR e um README de perfil da organização, sem licença e sem linguagem de programação. |
| 21 | [huggingface/notebooks](https://github.com/huggingface/notebooks) | descartar | É um repositório de notebooks tutoriais do curso de Transformers (py/sh de apoio), sem componente reaproveitável para um sistema de agentes em Rust. |
| 22 | [hyperz111/hyperz111](https://github.com/hyperz111/hyperz111) | descartar | Repositório sem código relevante: é apenas um script de 683 bytes que sorteia uma figurinha e atualiza o README, nada de agentes, gateway, sandbox ou memória. |
| 23 | [ixartz/saas-boilerplate](https://github.com/ixartz/saas-boilerplate) | descartar | Boilerplate SaaS em Next.js/TypeScript (auth Clerk, billing, landing page, i18n) sem qualquer relação com agentes de IA, gateway de modelos ou execução de código; nada reaproveitável ao zylos. |
| 24 | [jamesseanwright/ron-swanson-quotes](https://github.com/jamesseanwright/ron-swanson-quotes) | descartar | API de frases de sitcom em TypeScript/Express, sem relação com agentes de IA nem mecanismo reaproveitável ao zylos. |
| 25 | [kindafun/cratesync](https://github.com/kindafun/cratesync) | descartar | App local de migração de coleção do Discogs (FastAPI + React), sem relação com agentes de IA, gateway, sandbox, MCP ou coordenação de agentes do zylos. |
| 26 | [kissmetothemoon/asd](https://github.com/kissmetothemoon/asd) | descartar | É uma implementação de referência em Python de decodificação especulativa aproximada (ASD) para servir modelos com SGLang em 8 GPUs — nada disso toca gateway de agentes, ferramentas, cockpit, MCP ou coordenação do zylos |
| 27 | [komodorio/helm-dashboard](https://github.com/komodorio/helm-dashboard) | descartar | Dashboard web para Helm/Kubernetes (React + Go/gin) sem qualquer relação com agentes de IA, gateway de modelos ou automação do zylos. |
| 28 | [korbinzhao/donate](https://github.com/korbinzhao/donate) | descartar | Repositório sem nenhum código: apenas HISTORY.md e README.md, sem licença e sem linguagem de programação detectada. |
| 29 | [marus/cortex-debug](https://github.com/marus/cortex-debug) | descartar | Extensão VSCode em TypeScript para depuração de microcontroladores (GDB, SWO/RTT, OpenOCD/J-Link), sem relação com agentes de IA, gateway de modelos, MCP, RAG ou coordenação de agentes do zylos. |
| 30 | [davekilleen/dex.gi](https://github.com/davekilleen/dex.gi) | indisponível | repositório inexistente ou privado |
| 31 | [developer/full-featured-example](https://github.com/developer/full-featured-example) | indisponível | repositório inexistente ou privado |
| 32 | [dvorka-oss/mindforger-repository](https://github.com/dvorka-oss/mindforger-repository) | indisponível | repositório inexistente ou privado |
| 33 | [eclaire-labs/eclair](https://github.com/eclaire-labs/eclair) | indisponível | repositório inexistente ou privado |
| 34 | [eldermoraes/9bc426c67410081e1881b1b5127764b5](https://github.com/eldermoraes/9bc426c67410081e1881b1b5127764b5) | indisponível | repositório inexistente ou privado |
| 35 | [en/articles](https://github.com/en/articles) | indisponível | repositório inexistente ou privado |
| 36 | [en/enterprise-server](https://github.com/en/enterprise-server) | indisponível | repositório inexistente ou privado |
| 37 | [en/pull-requests](https://github.com/en/pull-requests) | indisponível | repositório inexistente ou privado |
| 38 | [en/repositories](https://github.com/en/repositories) | indisponível | repositório inexistente ou privado |
| 39 | [example-org/sdk](https://github.com/example-org/sdk) | indisponível | repositório inexistente ou privado |
| 40 | [github/collect](https://github.com/github/collect) | indisponível | repositório inexistente ou privado |
| 41 | [gortex/gortex](https://github.com/gortex/gortex) | indisponível | repositório inexistente ou privado |
| 42 | [gustavojannuzzi/249f45decabb76ea1bd5c63f7c48ba75](https://github.com/gustavojannuzzi/249f45decabb76ea1bd5c63f7c48ba75) | indisponível | repositório inexistente ou privado |
| 43 | [haih-net/agen](https://github.com/haih-net/agen) | indisponível | repositório inexistente ou privado |
| 44 | [hqman/e29cb6386c539d795767e8c3fd2c959b](https://github.com/hqman/e29cb6386c539d795767e8c3fd2c959b) | indisponível | repositório inexistente ou privado |
| 45 | [immutability/immutability](https://github.com/immutability/immutability) | indisponível | repositório inexistente ou privado |
| 46 | [io/xberg](https://github.com/io/xberg) | indisponível | repositório inexistente ou privado |
| 47 | [joyrexus/e20ead11b3df4de46ab32b4a7269abe0](https://github.com/joyrexus/e20ead11b3df4de46ab32b4a7269abe0) | indisponível | repositório inexistente ou privado |
| 48 | [lab/kode](https://github.com/lab/kode) | indisponível | repositório inexistente ou privado |
| 49 | [labs/bolt.diy](https://github.com/labs/bolt.diy) | indisponível | repositório inexistente ou privado |
| 50 | [linear/loops](https://github.com/linear/loops) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### fzkuji/openprogram — garimpar

- Código: 8894 arquivos, 218 KB; linguagens: py 2129 arq., ts 760 arq., tsx 566 arq., swift 263 arq., js 105 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Referências de desenho para o F27 (ACP como agente com permissões mapeadas na aprovação do zylos, servidor MCP com progresso/cancelamento) e para o F19/F20 (shell desktop com worker supervisionado, auto-update, recovery). O acesso remoto por Tailscale embutido (tsnet) com pairing por código é um mecanismo concreto que o plano não cobre (F29/F32.12 usam iroh) e pode ser comparado. Como é Python/TS/Go, aproveitamento é conceitual, não de código.
- Já no plano: 27.15-27.28 (ACP), 27.1-27.7 (MCP), F19 (desktop), F20 (daemon/supervisor), 37.4 (modos de permissão), 32.12 (acesso remoto P2P, via iroh)

✓ Servidor ACP lado agente completo (initialize, session/new/load/prompt/cancel) que mapeia o portão de aprovação do próprio agente em session/request_permission — `openprogram/interfaces/acp/server.py` · `ACPServer`
✓ Servidor MCP stdio autenticado com list_tools/call_tool, cancelamento e notificações de progresso — `openprogram/interfaces/mcp_server/server.py` · `build_server`
✓ CLI TUI em Ink/React com REPL, handshaking de inicialização e client WebSocket do backend — `apps/cli/src/index.tsx` · `createTuiReadyHandshake`
✓ Shell desktop Electron com atualização automática selada, recuperação de worker e multi-instância — `apps/desktop/main.js` · `createRecoveryCoordinator`
✓ Acesso remoto via Tailscale Funnel embutido (tsnet) como processo filho com pairing por código de uso único — `apps/tailnet/main.go` · `sidecar`
✓ Servidor web FastAPI+WebSocket com rastro de execução como DAG em SessionDB, slots de run por branch e cache LRU de mensagens — `openprogram/interfaces/server/server.py` · `BranchSlots`
✓ Permissões resolvidas por modo nomeado e autoridade por cliente MCP (tier dono, interativo) — `openprogram/interfaces/acp/server.py` · `resolve_mode`

### huggingface/tokenizers — garimpar

- Código: 350 arquivos, 81 KB; linguagens: rs 190 arq., py 6 arq., js 3 arq., sh 2 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve apenas como dependência para contagem local de tokens (estimativa de custo e cotas por tenant, itens 16.7 e 35.2) e potencialmente para fatiamento por tokens no RAG (22.4). O código em si não é assimilável: é um motor de tokenização, não um mecanismo de agentes.
- Já no plano: não

✓ Crate guarda-chuva que reexporta tk-encode (pipeline de inferência), tk-serialize (leitor de tokenizer.json sem serde) e tk-convert (canonicalização de configs legadas) — `tokenizers/src/lib.rs` · `canonicalize_file`
✓ Motor bitstream de pre-tokenização por classes de caracteres em blocos de 64 bytes com SIMD (SSSE3/NEON/RVV) e paridade byte-exata contra oniguruma — `tokenizers/bitcannon/src/lib.rs` · `blocks`
✓ Implementação BPE com tabelas de fusão, mapa de pares e serialização própria — `tokenizers/tk-encode/src/models/bpe/model.rs` · `bpe`
✓ Modelo Unigram com lattice e trie para busca de tokens — `tokenizers/tk-encode/src/models/unigram/lattice.rs` · `lattice`
✓ Gerador dev-time que produz tabelas densas de classificação de codepoints (ASCII, 2/3 bytes, BMP RLE, astral) validando 1,1 milhão de codepoints — `tokenizers/bitmap_gen/src/lib.rs` · `generate_atom_tables`
✓ Binding WASM com Tokenizer.fromJson/fromPretrained/encode/decode para uso no navegador — `bindings/wasm/src/lib.rs` · `from_pretrained`
✓ Pipeline de encoding paralelo por threads com rayon atrás de feature flag — `tokenizers/tk-encode/src/tokenizer/pipeline/parallel.rs` · `parallelism`
✗ Cache de vocabulário com buckets para tokens adicionados — `tokenizers/tk-encode/src/vocab/bucket_added_vocabulary.rs` · `bucket_added_vocabulary`

### deepanwadhwa/opendecision — descartar

- Código: 122 arquivos, 64 KB; linguagens: py 32 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada relevante direto: é um serviço Python de classificação semântica, não um componente de agente. Apenas a ideia de relação proposition/contradiction com saída supports/contradicts/unknown/conflicted poderia inspirar o verificador de objetivo (32.3), mas o plano já prevê isso de forma independente.
- Já no plano: não

✓ Motor de decisão com primitivas tipadas (choice, score, relation, noul) sobre zero-shot classification com transformers/PyTorch — `src/opendecision/engine.py` · `OpenDecisionEngine`
✓ Backend de evidência substituível que classifica relação de proposições como supports/contradicts/unknown/conflicted via NLI nativo ou entailment binário — `src/opendecision/evidence.py` · `NliEvidenceBackend`
✓ Serviço de decisão sobre documentos com fatiamento estrutural e ranking de evidência com citações — `src/opendecision/documents.py` · `DocumentDecisionService`
✓ API FastAPI com rotas /v1/systemone e /v1/documents/decide e contagem de tokens de entrada — `src/opendecision/api/app.py` · `system_one`
✓ Motor opcional de imagens com SigLIP2, com validação de tamanho e formato — `src/opendecision/images.py` · `ImageDecisionEngine`
✓ Motor de regras de quatro valores usado para compor alarmes a partir de respostas tipadas — `demos/images/run.py` · `evaluate_rule`
✗ Benchmarks com casos em JSONL, ablações e resultados de holdout — `benchmarks/run_eval.py` · `run_eval`

### derhuerst/vbb-rest — descartar

- Código: 28 arquivos, 13 KB; linguagens: js 11 arq.; licença detectada: license.md: Copyright (c) 2022, Jannis R  (modelo: Proprietária suave: license.md com 'Copyright (c) 2022' (sem licença OSS padrão identificável; requisitos de uso incertos))
- Serve ao zylos: nada
- Já no plano: não

✓ Cria uma API REST sobre o cliente HAFAS do VBB com cache Redis opcional e health check — `api.js` · `createHafasRestApi`
✓ Rota que filtra linhas de transporte de dados estáticos de pacotes npm (vbb-lines) com saída JSON ou NDJSON — `routes/lines.js` · `linesRoute`
✓ Rota que busca uma linha por id em dados estáticos carregados via require — `routes/line.js` · `lineRoute`
✓ Serializa itens em buffer NDJSON — `lib/to-ndjson-buf.js` · `toNdjsonBuf`
✓ Carrega dados de estações de um pacote npm e expõe data e timeModified — `lib/vbb-stations.js` · `allStations`
✓ Rota que apenas redireciona para PDFs de mapas de transporte públicos — `routes/maps.js` · `mapsRoute`
✓ Ponto de entrada que sobe o servidor HTTP na porta configurada — `index.js` · `api`
✓ Define configuração do servidor (hostname, port, csp, healthCheck) e rotas customizadas — `api.js` · `config`

### diljotsg/mcu-countdown — descartar

- Código: 41 arquivos, 12 KB; linguagens: py 12 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Flask criada por fábrica com CORS e rotas de blueprint registradas — `src/__init__.py` · `create_flask_app`
✓ Dataclass que modela produção (filme/série) com conversão a partir do dicionário da TMDB e cálculo de dias restantes — `src/objects/production.py` · `Production`
✓ Serviço que busca lista da TMDB, encontra a próxima produção após uma data e formata a saída — `src/services/oracle.py` · `Oracle`
✓ Cliente TMDB referenciado pelo Oracle para buscar listas e URLs de pôster — `src/services/tmdb.py` · `TMDBService`
✓ Rotas web/API que tratam parâmetros de data e lista nomeada com cabeçalhos de cache — `src/routes/root.py` · `handle_countdown_request`
✓ Dicionário de listas nomeadas da TMDB (MCU, Star Wars, DC etc.) — `src/consts.py` · `NAMED_LISTS`
✓ Exceções de domínio para lista inexistente e ausência de lançamentos futuros — `src/exceptions.py` · `NoUpcomingProductionsError`
✓ Testes unitários de API, Oracle, produção e serviço TMDB — `tests/test_api.py` · `test_api`

### dubinc/dub — descartar

- Código: 2376 arquivos, 22 KB; linguagens: tsx 1102 arq., ts 1013 arq., js 6 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node com Commander que só faz login, config, domínios, encurtar e listar links — `packages/cli/src/index.ts` · `shorten`
✓ Wrapper de e-mail que escolhe Resend ou cai para SMTP via NodeMailer — `packages/email/src/index.ts` · `sendBatchEmail`
✓ Combobox genérico de seleção única/múltipla sobre cmdk e Popover com criação de opções em linha — `packages/ui/src/combobox/index.tsx` · `ComboboxOption`
✓ Sistema de filtros tipado com parse de tokens de intervalo — `packages/ui/src/filter/index.ts` · `FilterList`
✓ Tipos do CLI contendo token de acesso e tratamento de erro de API — `packages/cli/src/types/index.ts` · `DubConfig`
✓ Árvore com centenas de rotas Next.js de cobrança, SAML/SCIM, Stripe, tracking de cliques e webhooks — `apps/web/app/(ee)/api/stripe/webhook/route.ts` · `POST`
✗ Biblioteca de UI React com dezenas de componentes exportados (accordion, combobox, modal etc.) — `packages/ui/src/index.tsx` · `Combobox`

### ebenezerdon/chat-app-vanilla-js — descartar

- Código: 5 arquivos, 2 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Mensagens persistidas apenas no localStorage do navegador, sem backend — `app.js` · `localStorage`
✓ Renderiza mensagens no DOM concatenando innerHTML diretamente — `app.js` · `createChatMessageElement`
✓ Alterna entre dois remetentes fixos (John/Jane) só na interface — `app.js` · `updateMessageSender`
✓ Envio de mensagem é handler de formulário local, sem rede — `app.js` · `sendMessage`
✓ Botão de limpar apaga o localStorage e o innerHTML do chat — `app.js` · `chatInputForm.addEventListener`
✗ Sem licença, sem testes, sem estrutura de projeto — 5 arquivos, ~2 KB — `index.html` · `chatInputForm`

### egno/work-calendar — descartar

- Código: 10 arquivos, 5 KB; linguagens: py 4 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ API REST Flask com rotas /day/, /day/<day>/ e /update/ que delegam a um calendário governamental — `api.py` · `GovCalendar`
✓ Raspador que baixa CSV do opendata data.gov.ru via XPath e faz parse de feriados por ano/mês — `gov_work_calendar.py` · `_parseData`
✓ Calendário Singleton com fallback de fim de semana por weekday e dicionário em memória — `work_calendar.py` · `WorkCalendar`
✓ Script CLI que consulta a API local e sai com código 1 se for feriado — `isworkday.py` · `isHoliday`
✓ Cliente HTTP simples com requests e timeout de 10s, sem autenticação — `gov_work_calendar.py` · `_loadTextFromURL`
✗ Deploy via Docker com docker-compose, aplicação em Flask puro — `Dockerfile` · `ProxyFix`

### elder-plinius/cl4r1t4s — descartar

- Código: 82 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de licença confirma a natureza documental do repositório (AGPL) e não há módulo Rust, crate ou binário em lugar algum da árvore — `LICENSE` · `LICENSE`
✗ O repositório não contém nenhum arquivo de código executável; os bytes de código por linguagem são 'nenhuma' e não há trechos de código nos arquivos centrais — `README.md` · `README`
✗ A árvore é composta quase inteiramente de arquivos .txt/.md/.json com prompts e definições de ferramentas de produtos comerciais (Claude, ChatGPT, Cursor, Devin, Windsurf etc.) — `ANTHROPIC/Claude_Code_03-04-24.md` · `Claude_Code_03-04-24.md`
✗ Diretório OPENAI inclui arquivos de ferramentas em JSON de produtos de terceiros, não implementações — `OPENAI/Codex_Desktop/5.6-Sol_Tools.json` · `5.6-Sol_Tools.json`
✗ Diretório CURSOR contém apenas prompt e lista de ferramentas em texto, sem lógica — `CURSOR/Cursor_Tools.md` · `Cursor_Tools.md`
✗ Diretório MANUS contém prompt e funções em texto, sem implementação — `MANUS/Manus_Functions.txt` · `Manus_Functions.txt`
✗ Diretório WINDSURF contém apenas prompt e ferramentas em markdown, sem código — `WINDSURF/Windsurf_Tools.md` · `Windsurf_Tools.md`
✗ Diretório ZAI/ZCode contém prompts, skills e tools.json extraídos, não biblioteca reaproveitável — `ZAI/ZCode/Tools.json` · `Tools.json`

### elizabethadegbaju/remotecalc — descartar

- Código: 26 arquivos, 14 KB; linguagens: py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ View única que decodifica expressão aritmética em base64 e avalia com parser recursivo próprio (precedência e parênteses) — `api/views.py` · `calculus`
✓ Filtro de caracteres que só permite dígitos e os símbolos + - / * ( ), rejeitando o resto com erro 400 — `api/views.py` · `filter_unwanted_characters`
✓ Resolução recursiva de parênteses que insere multiplicação implícita entre termos — `api/views.py` · `solve_matched_parenthesis`
✓ Divisão de expressão por operador para avaliação recursiva por precedência — `api/views.py` · `split_expression`
✓ Correção de padding ausente na decodificação base64 da query — `api/views.py` · `check_padding`
✓ Testes de API cobrindo erro, operadores proibidos, aninhamento profundo e caso especial de valor único — `api/tests.py` · `ApiTestCase`
✓ Projeto Django/DRF padrão com SQLite e deploy no Heroku, sem modelos nem administração relevantes — `remoteCalc/settings.py` · `REST_FRAMEWORK`

### f4r4n/movie-quote — descartar

- Código: 71 arquivos, 29 KB; linguagens: py 45 arq., sh 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CRUD REST de citações de filmes com modelos Quote, Show, Role e Ticket e chave aleatória de 10 dígitos — `api/models.py` · `QuoteBaseClass`
✓ Autenticação JWT com endpoint de criação de usuário admin validado contra o primeiro superusuário — `api/serializers.py` · `AdminAddUserSerializer`
✓ Endpoint de citação aleatória com filtro de censura por parâmetro ?censored, coberto por testes APITestCase — `api/tests.py` · `RandomQuoteTestCase`
✓ Agendador cron diário que dispara comando Django de relatório mensal via apscheduler — `clock.py` · `send_report`
✓ Relatório mensal via comando de management com módulo auxiliar privado — `statistic/management/commands/monthly_report.py` · `monthly_report`
✓ Serializadores de admin que criam Show/Role on-the-fly a partir de nome — `api/serializers.py` · `AdminQuoteSerializer`
✓ Documentação Swagger/ReDoc exposta publicamente via drf-yasg — `swagger_urls.py` · `schema_view`

### fanqi89/dsh-rea — descartar

- Código: 21 arquivos, 78 KB; linguagens: sh 2 arq., ps1 2 arq., cs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É tooling de instalação de dependências externas (Ghidra, jadx, adb, apktool) para um plugin de RE de terceiros, fora do escopo de gateway, sandbox, MCP, SOAR e agentes do zylos.
- Já no plano: não

✓ Shim em C# que repassa argumentos ao `java -jar apktool.jar` para o launcher do REA ler `--version` e `d` no Windows — `scripts/apktool-shim.cs` · `ApktoolShim`
✓ Script bash que roda dentro de WSL instalando pwntools, binwalk, unblob e mitmproxy via pipx e o pacote npm `rea-agents@6.9.0` — `scripts/linux-tools-setup.sh` · `node_ok`
✓ Script PowerShell que baixa e verifica por SHA-256 Ghidra 12.1.4, JDK, adb e apktool, gravando variáveis de usuário (GHIDRA_INSTALL_DIR, REA_ADB_PATH, REA_APKTOOL_COMMAND) — `scripts/setup-rea-tools.ps1` · `Invoke-Download`
✓ Script POSIX com verificação de versão de Node contra os engines do rea-agents (^22.23.4 \|\| ^24.22.1 \|\| >=26.12.1) e modo --dry-run que não altera nada — `scripts/setup-rea-tools.sh` · `node_engines_ok`
✓ Script que provisiona WSL 2 (habilita recursos do Windows, importa ubuntu-base e roda o toolchain Linux) e imprime o comando MCP `rea-linux` para o Harness — `scripts/setup-wsl-linux-toolchain.ps1` · `Get-WslDistros`
✓ Patch de perfil que registra os servidores MCP do REA, incluindo uma entrada `rea-linux` desabilitada que executa via `wsl.exe` — `cordis.patch.yml` · `rea-linux`
✓ Instalação fixada (pin) do servidor MCP do REA em ~/.rea/dsh/agents/<versão> com resolução de entrada em camadas ($REA_MCP_ENTRY → caminho local → npx) — `docs/SETUP-POSIX.md` · `REA_MCP_ENTRY`

### first-fluke/mimic — descartar

- Código: 224 arquivos, 63 KB; linguagens: ts 65 arq., sh 10 arq., py 5 arq., tsx 1 arq., dart 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (só apps/vscode-mimic/LICENSE))
- Serve ao zylos: Quase nada. As ideias de observação de padrões de uso e geração de skill a partir de repetição já estão cobertas (32.6, 35.9, 30.8, 34.8); o dashboard de memória é inferior ao cockpit do F23. Seria no máximo referência conceitual, não código.
- Já no plano: 32.6, 34.8, 30.8, 35.9, F22, F23

✓ Plugin opencode que observa eventos de sessão (sessão criada, ociosa, arquivo editado, ferramenta executada) e grava padrões de uso do agente — `apps/opencode-plugin-mimic/src/index.ts` · `mimic`
✓ Motor de evolução que gera esqueleto de código (ferramenta, hook, skill, agente, config MCP) a partir de padrões repetidos, mas o corpo é TODO vazio — `apps/opencode-plugin-mimic/src/modules/evolution/engine.ts` · `generateToolCode`
✓ Memória entre sessões em JSON com detecção de padrões de fluxo de trabalho, horário, foco e combinações de ferramentas — `apps/opencode-plugin-mimic/src/modules/knowledge/memory.ts` · `SessionMemoryManager`
✓ Registro de ferramentas do plugin via fábricas (core, git, mcp, instincts, evolution) para o opencode — `apps/opencode-plugin-mimic/src/tools/main.ts` · `createTools`
✓ Dashboard web em Node que vigia arquivos de memória (.serena/memories) com chokidar e difunde estado por WebSocket, sem Rust — `scripts/dashboard-web/server.js` · `buildFullState`
✓ Skills de orquestração de subagentes são quase só Markdown e scripts shell, não um coordenador programático — `.agent/skills/orchestrator/scripts/parallel-run.sh` · `spawn-agent.sh`
✓ Extensão VSCode com ponte/OAuth para Antigravity e serviços de observação em TypeScript, sem código compartilhável com Rust — `apps/vscode-mimic/src/services/AntigravityBridge.ts` · `AntigravityBridge`

### flintlib/flint — descartar

- Código: 11449 arquivos, 80 KB; linguagens: c 6041 arq., h 265 arq., py 22 arq., sh 3 arq.; licença detectada: GPL (modelo: GPL (LGPL v3+ nos cabeçalhos dos arquivos; COPYING e COPYING.LESSER na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa aritmética de inteiros arbitrários com promoção para GMP, função fmpz_mod com ramos para valores pequenos e grandes — `src/fmpz/mod.c` · `fmpz_mod`
✓ Fornece conversores diretos entre os tipos fmpz/fmpz_poly do FLINT e os tipos ZZ/ZZX da NTL — `src/NTL-interface.h` · `fmpz_set_ZZ`
✓ Define números complexos em aritmética de intervalos (bolas), com init/clear, testes de contenção e operações arredondadas por precisão — `src/acb.h` · `acb_init`
✓ Oferece integração numérica rigorosa de funções complexas com estrutura de opções (limites de grau, avaliações, profundidade) — `src/acb_calc.h` · `acb_calc_integrate`
✓ Implementa DFT como wrapper fino sobre gr_dft com aritmética de ponto fixo e error bounds rigorosos — `src/acb_dft.h` · `acb_dft_precomp`
✓ Calcula função zeta de Riemann, funções L de Dirichlet, zeros de Hardy Z e somas de Gauss/Jacobi com precomputação — `src/acb_dirichlet.h` · `acb_dirichlet_zeta_rs`
✓ Funções hipergeométricas (gamma, Bessel, Airy, Coulomb, pFq) com múltiplos algoritmos (soma forward, RS, binomial splitting) — `src/acb_hypgeom.h` · `acb_hypgeom_pfq_sum`
✓ Integrais elípticas completas e incompletas (K, E, RF, RJ, pi de Weierstrass) com variantes de série/jet — `src/acb_elliptic.h` · `acb_elliptic_k`

### gfxlabs/chat — descartar

- Código: 262 arquivos, 51 KB; linguagens: go 70 arq., py 13 arq., sh 12 arq., scala 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de chat com hub de tópicos e store de sessões, protocolo próprio de mensageria — `server/main.go` · `Hub`
✓ Autenticadores plugáveis (anon, basic, rest, token) via import em branco — `server/main.go` · `credValidator`
✓ Adaptadores de banco para arango, mongodb, mysql e rethinkdb registrados como plugins de store — `server/db/adapter.go` · `adapter`
✓ Notificações push via FCM, stdout e tnpg — `server/push/push.go` · `push`
✓ Exportador de métricas para Prometheus/InfluxDB raspando expvar do servidor — `monitoring/exporter/main.go` · `NewPromExporter`
✓ Gerador de chave de API com HMAC-MD5 e flag isRoot — `keygen/keygen.go` · `generate`
✓ Bot de chat em Python apenas responder citações, sem agente de IA — `chatbot/python/chatbot.py` · `chatbot`
✗ Handler de sessões com long polling e websocket — `server/hdl_longpoll.go` · `SessionStore`

### gobelieveio/im_service — descartar

- Código: 102 arquivos, 55 KB; linguagens: go 74 arq., py 2 arq.; licença detectada: GPL (modelo: GPL (GPLv2+ conforme COPYING/cabeçalhos))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor IM com autenticação por token, handshake de login e roteamento de mensagens por appid/uid — `server/server.go` · `HandleAuthToken`
✓ Roteador de clientes TCP com pub/sub de mensagens peer, grupo e sala entre nós — `router/server.go` · `HandlePublishGroup`
✓ Abstração de canais de rota com envio e push de mensagens offline — `server/app.go` · `RouteChannel`
✓ Storage persistente de mensagens com flush periódico em disco e sync master/slave — `ims/main.go` · `FlushIndexLoop`
✓ Pool de Redis dedicado para estado de sessão e sync keys — `im/main.go` · `NewRedisPool`
✓ Filtro de palavras sensíveis aplicado ao conteúdo das mensagens — `server/server.go` · `FilterDirtyWord`
✓ Cliente de teste em Python do protocolo binário (struct.pack do cabeçalho length/seq/cmd) — `im_client.py` · `recv_message_`
✓ Entrega de mensagens de supergrupo distribuída em filas com múltiplos delivadores — `im/main.go` · `GroupMessageDeliver`

### golang/go — descartar

- Código: 16613 arquivos, 42 KB; linguagens: go 5381 arq., c 87 arq., h 23 arq., sh 13 arq., js 5 arq.; licença detectada: LICENSE: Copyright 2009 The Go Authors.  (modelo: BSD-style, Copyright 2009 The Go Authors (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa funções matemáticas da biblioteca padrão (resto de ponto flutuante) — `src/math/mod.go` · `Mod`
✓ Runtime com conversão entre relógio de CPU e nanotempo para profiling — `src/runtime/runtime.go` · `ticksPerSecond`
✓ Primitivas de semáforo expostas pelo runtime para o pacote sync — `src/sync/runtime.go` · `runtime_Semacquire`
✓ Ferramenta addr2line minimalista que traduz endereços em arquivo:linha para o pprof — `src/cmd/addr2line/main.go` · `PCToLine`
✓ Montador multi-arquitetura que gera arquivos objeto — `src/cmd/asm/main.go` · `NewParser`
✓ Gerador de bindings C/Go que analisa AST e referenciações C.xxx — `src/cmd/cgo/main.go` · `ExpFunc`
✓ Compilador com despacho de inicialização por arquitetura, incluindo wasm — `src/cmd/compile/main.go` · `archInits`
✓ Exportador experimental de informação de tipos via checagem de tipos e exportdata — `src/cmd/export/main.go` · `exportdata.Encode`

### haiwen/seafile — descartar

- Código: 217 arquivos, 220 KB; linguagens: c 52 arq., h 50 arq., py 6 arq., sh 4 arq., cpp 1 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o índice de diretório estilo Git, lendo e validando entradas de cache com SHA-1 e mmap — `common/index/index.c` · `read_index_from`
✓ Define as estruturas de cache_entry e index_state copiadas do código-fonte do Git — `common/index/index.h` · `struct index_state`
✓ Envolve o SQLite com auxiliares variádicos para abrir, consultar e iterar sobre o banco de dados — `lib/db.c` · `sqlite_query_exec`
✓ Fornece TCP não-bloqueante multiplataforma (Win32/POSIX) e auxiliares de socket para o daemon de sincronização — `lib/net.c` · `ccnet_net_open_tcp`
✓ Gera classes GObject (Repo, SyncTask, EncryptionInfo) para o modelo de dados de sincronização de repositório — `lib/repo.c` · `SeafileRepo`
✓ O daemon monitora a árvore de trabalho para alterações de arquivos por plataforma (Linux, macOS, Win32) — `daemon/wt-monitor.c` · `wt_monitor`
✓ O armazenamento em bloco com desduplicação por conteúdo faz o backup de blocos de arquivo no armazenamento de objetos — `common/block-mgr.c` · `block-mgr`

### hemingkx/tokenskip — descartar

- Código: 30 arquivos, 46 KB; linguagens: py 8 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Comprime saídas de cadeia de raciocínio com LLMLingua-2 (PromptCompressor) em várias taxas para gerar dados de treino — `LLMLingua.py` · `compress_cot_outputs`
✓ Filtra previsões corretas e formatadas dos outputs do modelo antes da compressão — `LLMLingua.py` · `filter_correct_outputs`
✓ Monta prompts com a razão de compressão embutida como token especial no template do modelo — `evaluation.py` · `infer`
✓ Gera dataset LlamaFactory misturando amostras originais e comprimidas com razões aleatórias — `get_llamafactory_input.py` · `get_llamafactory_input`
✓ Compara respostas numéricas e simbólicas (sympy) para avaliar benchmarks de matemática — `eval/eval_utils.py` · `math_equal`
✓ Avaliação roda com vLLM e LoRA adapter (LoRARequest) ou transformers/peft — `evaluation.py` · `infer`
✓ Extração e normalização de respostas matemáticas em LaTeX (boxed, frac, sqrt) — `data_processing/answer_extraction.py` · `extract_boxed_answers`

### hkuds/.github — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas dois arquivos, um QR de perfil e um README; nenhuma linguagem com bytes de código — `profile/README.md` · `nenhum`
✗ O relatório indica explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais — `profile/README.md` · `nenhum`
✗ Sem arquivo de licença no repositório — `profile/README.md` · `nenhum`

### huggingface/notebooks — descartar

- Código: 1624 arquivos, 68 KB; linguagens: py 25 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que cria índice BM25 no Elasticsearch e busca trechos para QA de longa resposta, tudo fora do stack Rust do zylos — `longform-qa/lfqa_utils.py` · `query_es_index`
✓ Conversor de documentação .rst para notebooks Jupyter (utilitário de conteúdo do curso) — `utils/convert_doc_to_notebooks.py` · `split_blocks`
✓ Script marimo com função de recompensa de formato para fine-tuning GRPO, material didático — `course/en/chapter13/grpo_format.py` · `format_reward`
✓ Script marimo com recompensa baseada em comprimento de completions, exemplo didático — `course/en/chapter13/grpo_length.py` · `length_reward`
✓ Script marimo com recompensa para respostas de matemática verificável, exemplo didático — `course/en/chapter13/grpo_math.py` · `problem_reward`
✓ Script de treino PyTorch para SageMaker com Trainer e métricas de classificação — `sagemaker/01_getting_started_pytorch/scripts/train.py` · `compute_metrics`
✗ A maioria dos 1624 arquivos são notebooks de curso em múltiplos idiomas (pt, en, fr, de, ja, ko, hi, it, es, fa, ru), não biblioteca — `course/pt/chapter1/section3.ipynb` · `ipynb`

### hyperz111/hyperz111 — descartar

- Código: 38 arquivos, 1 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que sorteia uma imagem aleatória da pasta images/ e reescreve a primeira referência de imagem do README, com carimbo de data — `update.js` · `getRandomValues`
✓ Lê o README e escreve a versão atualizada de volta no disco — `update.js` · `writeFileSync`
✓ Workflow de CI apenas para rodar periodicamente a atualização do README (update.yml), sem testes nem build de software — `.github/workflows/update.yml` · `update`
✓ Pacote Node com prettier e lockfile, sem dependências de IA ou execução de agentes — `package.json` · `prettier`
✗ Conteúdo do repositório é majoritariamente imagens de stickers (32 arquivos .webp/.jpeg), 2 arquivos JS no total — `images/ez-men.webp` · `ez-men`

### ixartz/saas-boilerplate — descartar

- Código: 155 arquivos, 8 KB; linguagens: tsx 52 arq., ts 34 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Middleware de autenticação via Clerk com rotas protegidas e redirecionamento para escolha de organização, sem lógica de agentes — `src/proxy.ts` · `clerkMiddleware`
✓ Instrumentação de observabilidade é apenas Sentry no servidor Node/Edge — `src/instrumentation.ts` · `register`
✓ Instrumentação client-side com Sentry (replay, tracing, logs), sem rastro de execuções de ferramentas — `src/instrumentation-client.ts` · `onRouterTransitionStart`
✓ Configuração do Storybook com addons de docs e acessibilidade, nada além de UI de marketing/dashboard — `.storybook/main.ts` · `StorybookConfig`
✓ Componente de navegação que destaca link ativo pelo pathname, UI pura — `src/components/ActiveLink.tsx` · `ActiveLink`
✓ Página de erro global que só reporta exceção ao Sentry — `src/app/global-error.tsx` · `GlobalError`
✗ Migração única de banco inicial via Drizzle (Postgres), sem memória vetorial nem RAG — `migrations/0000_init-db.sql` · `0000_init-db`

### jamesseanwright/ron-swanson-quotes — descartar

- Código: 13 arquivos, 12 KB; linguagens: ts 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rate limit de 10 requisições por 2500 ms e CORS liberado para qualquer origem — `src/server.ts` · `requestLimiter`
✓ Rota de busca que filtra citações por regex case-insensitive construída com o termo recebido — `src/searchQuotes.ts` · `searchQuotes`
✓ Rota de esquema exposta em /v2/schema com Cache-Control de 2 dias e stale-while-revalidate — `src/server.ts` · `app.get`
✓ Seleção de N citações aleatórias sem repetição por recursão com Math.random — `src/getRandomQuotes.ts` · `randomUniqueRange`
✓ Busca aceita termo bruto direto em RegExp sem escape, o que permite metacaracteres quebrarem a requisição — `src/searchQuotes.ts` · `regExp`
✗ Lista de citações exportada como array const com cerca de cem strings — `src/quotes.ts` · `quotes`

### kindafun/cratesync — descartar

- Código: 109 arquivos, 36 KB; linguagens: tsx 22 arq., py 19 arq., ts 15 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend FastAPI que serve API e o bundle do frontend, com CORS e inicialização de banco SQLite — `backend/app/main.py` · `app`
✓ Configuração de OAuth e tokens do Discogs via variáveis de ambiente, com keychain para tokens — `backend/app/config.py` · `Settings`
✓ Roteador de API montado no app FastAPI — `backend/app/api/routes.py` · `router`
✓ Frontend React com hooks de snapshot de coleção, plano de migração e filtros de seleção — `frontend/src/App.tsx` · `App`
✓ Serviço backend que fala com a API do Discogs — `backend/app/services/discogs.py` · `discogs`
✓ Empacotamento do app como binário macOS congelado via PyInstaller — `scripts/package_macos.sh` · `launcher`
✓ Script Python que consulta a API do Discogs e remove releases de uma conta antiga — `discogs_deletion.py` · `get_releases_to_delete`

### kissmetothemoon/asd — descartar

- Código: 72 arquivos, 47 KB; linguagens: py 28 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo puro de seleção de prefixo com orçamento de risco: escolhe o maior prefixo contíguo de tokens do draft sob restrições de regret e teto de tokens relaxados — `src/asd/budget.py` · `choose_prefix`
✓ Configuração validada do método (risk_budget, max_regret_per_value) com fingerprint SHA-256 para consistência entre ranks — `src/asd/config.py` · `ASDConfig`
✓ Métrica pareada B-C-B que julga ganho de TPS contra critérios de qualidade (drift do baseline, queda de acurácia) — `src/asd/metrics.py` · `evaluate_pair`
✓ Reprodução congelada do DSpark: prepara runtime clonando SGLang em commit fixo, aplicando patch verificado por hash e sincronizando com uv — `src/asd/reproduce/dspark/runtime.py` · `prepare_runtime`
✓ Diagnóstico de máquina que exige Linux, 8 GPUs NVIDIA H20 e 48 shards de pesos do modelo — `src/asd/reproduce/dspark/runtime.py` · `doctor`
✓ Ciclo de vida do servidor SGLang com verificação de identidade de decodificação via /server_info e limpeza atômica de contadores — `src/asd/reproduce/dspark/server.py` · `collect_server_evidence`
✓ CLI de reprodução com estágios (download-model, run-calibration, run-formal, compare) e controle de resumo/retomada — `src/asd/reproduce/dspark/cli.py` · `run_all`
✓ CLI pequena de demo e checagem de par B-C-B sem dependências — `src/asd/cli.py` · `pair_check`

### komodorio/helm-dashboard — descartar

- Código: 279 arquivos, 19 KB; linguagens: tsx 90 arq., ts 24 arq., go 16 arq., sh 3 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP em Go que expõe a API do dashboard usando gin e detecta modo in-cluster — `pkg/dashboard/server.go` · `StartServer`
✓ Camada de objetos que agrega cliente Kubernetes e ações Helm (releases e repositórios) — `pkg/dashboard/objects/app.go` · `NewApplication`
✓ Frontend React com rotas de repositórios, charts instalados e revisões de release — `frontend/src/App.tsx` · `App`
✓ CLI em Go com flags de porta, namespace e bind que sobe o servidor do dashboard — `main.go` · `parseFlags`
✓ Camada de dados que executa tarefas periódicas e semeia repositórios de um arquivo YAML — `pkg/dashboard/server.go` · `seedRepositories`
✓ Criação da configuração de ação do Helm com cliente de registry e cache — `pkg/dashboard/server.go` · `NewHelmConfig`

### korbinzhao/donate — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém somente dois arquivos de documentação, sem qualquer arquivo de código — `README.md` · `README`
✗ Arquivo de histórico de doações, não de software — `HISTORY.md` · `HISTORY`
✗ Nenhum arquivo de licença presente no repositório — `README.md` · `README`
✗ Resumo indica 0 KB de código e nenhuma linguagem detectada, confirmando ausência de implementação — `README.md` · `README`

### marus/cortex-debug — descartar

- Código: 116 arquivos, 78 KB; linguagens: ts 60 arq., js 3 arq., sh 1 arq., mjs 1 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Spawna o servidor GDB como processo filho, faz buffer de stdout/stderr e resolve a inicialização por regex de match (initMatch) — `src/backend/server.ts` · `GDBServer`
✓ Define a interface que cada controlador de probe implementa (initCommands, launchCommands, swoAndRTTCommands, allocateRTTPorts) — `src/common.ts` · `GDBServerController`
✓ Decodifica pacotes ITM/SWO byte a byte com máquina de estados e ring buffer de sincronização — `src/frontend/swo/core.ts` · `ITMDecoder`
✓ Processador de decoder RTT que emite mensagens de dados para gráfico em webview e grava log em arquivo — `src/frontend/swo/decoders/graph.ts` · `SWORTTGraphProcessor`
✓ Controlador do Black Magic Probe com comandos monitor (tpwr, swdp_scan) via interpreter-exec console — `src/bmp.ts` · `BMPServerController`
✓ Webview de gráficos (timeseries, XY) alimentada por mensagens postMessage do VSCode API — `src/grapher/main.ts` · `TimeseriesGraph`
✓ Gera documentação Markdown a partir das propriedades de launch/attach do package.json — `src/docgen.ts` · `packageJSONtoMd`

### davekilleen/dex.gi — indisponível

repositório inexistente ou privado

### developer/full-featured-example — indisponível

repositório inexistente ou privado

### dvorka-oss/mindforger-repository — indisponível

repositório inexistente ou privado

### eclaire-labs/eclair — indisponível

repositório inexistente ou privado

### eldermoraes/9bc426c67410081e1881b1b5127764b5 — indisponível

repositório inexistente ou privado

### en/articles — indisponível

repositório inexistente ou privado

### en/enterprise-server — indisponível

repositório inexistente ou privado

### en/pull-requests — indisponível

repositório inexistente ou privado

### en/repositories — indisponível

repositório inexistente ou privado

### example-org/sdk — indisponível

repositório inexistente ou privado

### github/collect — indisponível

repositório inexistente ou privado

### gortex/gortex — indisponível

repositório inexistente ou privado

### gustavojannuzzi/249f45decabb76ea1bd5c63f7c48ba75 — indisponível

repositório inexistente ou privado

### haih-net/agen — indisponível

repositório inexistente ou privado

### hqman/e29cb6386c539d795767e8c3fd2c959b — indisponível

repositório inexistente ou privado

### immutability/immutability — indisponível

repositório inexistente ou privado

### io/xberg — indisponível

repositório inexistente ou privado

### joyrexus/e20ead11b3df4de46ab32b4a7269abe0 — indisponível

repositório inexistente ou privado

### lab/kode — indisponível

repositório inexistente ou privado

### labs/bolt.diy — indisponível

repositório inexistente ou privado

### linear/loops — indisponível

repositório inexistente ou privado
