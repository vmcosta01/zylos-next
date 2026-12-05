# Catálogo — lote 047

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 38 · indisponível 7 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [drona23/claude-token-efficient](https://github.com/drona23/claude-token-efficient) | garimpar | Não é biblioteca reaproveitável (só dois scripts Python que medem tokens do CLI `claude` + perfis Markdown), mas o método A/B de custo/brevidade com avaliação semântica é útil de referência para o item 25.2. |
| 2 | [fitzgen/bumpalo](https://github.com/fitzgen/bumpalo) | garimpar | Alocador de arena (bump allocator) maduro e genérico, útil como dependência de desempenho, mas não é mecanismo de memória/RAG de agentes nem cobre algo do plano |
| 3 | [flare-collection/flare-redact](https://github.com/flare-collection/flare-redact) | garimpar | Biblioteca real e madura de redação de segredos/PII com gateway sidecar e controle de fluxo para agentes; não é memória/RAG, mas serve ao egress e ao filtro de dados sensíveis antes do provedor. |
| 4 | [gastownhall/beads](https://github.com/gastownhall/beads) | garimpar | Tracker de issues em Go (não é RAG), mas tem mecanismos concretos reaproveitáveis: memória KV persistente com teto de corpus, diagnósticos enriquecidos para agentes consumirem e grafos de dependências em camadas topológicas. |
| 5 | [green-dalii/obsidian-llm-wiki-cli](https://github.com/green-dalii/obsidian-llm-wiki-cli) | garimpar | Código TS real e testado de geração de wiki a partir de fontes markdown; mecanismos de curadoria (PPR de grafo de links, resolução de contradições, hubs, dedup) servem à camada wiki da memória em três camadas (34.20/F22), embora não seja RAG nem Rust. |
| 6 | [dontellu77/careerproof-claude-skills](https://github.com/dontellu77/careerproof-claude-skills) | descartar | Não há código real: só scripts de instalação (cópia de arquivos) e SKILL.md de um produto SaaS de carreira com API externa paga, nada reaproveitável ao zylos. |
| 7 | [dotsecenv/dotsecenv](https://github.com/dotsecenv/dotsecenv) | descartar | É um CLI em Go de cofre de segredos criptografados com GPG (dotenv seguro), sem qualquer relação com memória/RAG do zylos e não é Rust. |
| 8 | [droundy/arrayref](https://github.com/droundy/arrayref) | descartar | Crate minúsculo de 4 macros para fatiar arrays em referências, sem relação com agentes, memória/RAG ou qualquer subsistema do zylos. |
| 9 | [dtolnay/unicode-ident](https://github.com/dtolnay/unicode-ident) | descartar | Crate utilitário de classificação Unicode de identificadores (XID_Start/XID_Continue), sem relação com memória/RAG ou qualquer subsistema do zylos. |
| 10 | [duckdb/duckdb-skills](https://github.com/duckdb/duckdb-skills) | descartar | É só um pacote de skills em Markdown para o Claude Code (17 arquivos, 4 KB, único código é um script de avaliação em shell) — nenhum mecanismo reaproveitável em código para o zylos. |
| 11 | [edo-ceder/session-recharge](https://github.com/edo-ceder/session-recharge) | descartar | Plugin de hooks em shell para Claude Code (extrair/reinjetar memória antes/depois da compactação); não é Rust e o plano já cobre esse mecanismo com muito mais amplitude. |
| 12 | [edulazaro/laraclaude](https://github.com/edulazaro/laraclaude) | descartar | Repositório sem código real: apenas arquivos Markdown (SKILL.md, CLAUDE.md, JSONs de plugin) com 0 bytes de código em nenhuma linguagem. |
| 13 | [elastic/protections-artifacts](https://github.com/elastic/protections-artifacts) | descartar | Repositório de artifacts de detecção (regras TOML/YARA e artefato Lua do Elastic Defend), não é memória/RAG nem tem mecanismo reaproveitável para agentes de IA. |
| 14 | [estevanhernandez-stack-ed/vibe-doc](https://github.com/estevanhernandez-stack-ed/vibe-doc) | descartar | CLI TypeScript que analisa lacunas de documentação de código e gera docs por template; nada de memória/RAG nem mecanismo reaproveitável ao zylos. |
| 15 | [estevanhernandez-stack-ed/vibe-test](https://github.com/estevanhernandez-stack-ed/vibe-test) | descartar | Plugin/CLI TypeScript para auditar e gerar testes em projetos JS/TS (Claude Code), sem nada de memória/RAG nem código reaproveitável em Rust para o zylos. |
| 16 | [ethereal-sheep/heapify](https://github.com/ethereal-sheep/heapify) | descartar | Biblioteca mínima de heap em slice Rust, sem qualquer relação com memória/RAG de agentes; nada reaproveitável ao zylos. |
| 17 | [eventual-inc/daft](https://github.com/eventual-inc/daft) | descartar | O daft é um motor de dataframe distribuído (PyO3/Rust) com dashboards de query e catálogos de tabelas; nada de memória/RAG de agentes, apesar da categoria antiga. |
| 18 | [evermind-ai/msa](https://github.com/evermind-ai/msa) | descartar | Projeto de pesquisa em Python/PyTorch de atenção esparsa para memória com contexto gigante (MSA), multi-GPU e benchmarks próprios — mecanismo incompatível com a pilha Rust do zylos e sem licença. |
| 19 | [evmos/evmos](https://github.com/evmos/evmos) | descartar | Blockchain Cosmos-SDK compatível com EVM em Go; nenhum mecanismo de memória/RAG, tudo alheio ao zylos. |
| 20 | [farrellh1/another-me](https://github.com/farrellh1/another-me) | descartar | Não há código real: 25 arquivos somam 1 KB, sendo 1 script shell de bootstrap; o resto é Markdown de skills/docs e pastas .gitkeep vazias. |
| 21 | [federicodotta/semgrep-rules](https://github.com/federicodotta/semgrep-rules) | descartar | Coleção pequena de regras Semgrep (YAML) com fixtures em PHP/Kotlin/Java para injeção SQL, XSS, bypass de autenticação e WebView do Android; nada de memória/RAG e nada reaproveitável ao zylos. |
| 22 | [felipe-venturini/mind-plus-plus](https://github.com/felipe-venturini/mind-plus-plus) | descartar | Repositório só de prompts (arquivos .md de agentes e skills para plugins Claude), zero código real — não há nada executável ou reaproveitável. |
| 23 | [felixrivasuxdesigner/video-library-classifier](https://github.com/felixrivasuxdesigner/video-library-classifier) | descartar | Pipeline Python/Node dedicado a classificar vídeos de casamentos/eventos para FCPXML; não é Rust e não traz mecanismo reaproveitável que o plano do zylos não cubra. |
| 24 | [fizyk20/generic-array](https://github.com/fizyk20/generic-array) | descartar | Biblioteca utilitária de arrays genéricos em Rust (infra de tipagem, não memória/RAG); não é um mecanismo de memória ou RAG e nada no plano depende de reimplementá-la. |
| 25 | [flint-md/flint](https://github.com/flint-md/flint) | descartar | App de notas em Electron/React com agente Flask em Python e 'memória' por contagem de palavras em links [[wiki]] — nada de RAG real, nada em Rust, e tudo que faz o plano do zylos já cobre melhor. |
| 26 | [flouse/multi-ai-search](https://github.com/flouse/multi-ai-search) | descartar | Página HTML/JS estática que apenas abre abas de buscadores com a consulta; sem API, sem RAG, sem memória, nada reaproveitável ao zylos. |
| 27 | [followrabbit-ai/awesome-rabbit](https://github.com/followrabbit-ai/awesome-rabbit) | descartar | Não é memória/RAG nem código Rust: é um kit de ferramentas de otimização de custo do BigQuery (Python/TypeScript/Go/shell), sem nenhum mecanismo aproveitável ao zylos. |
| 28 | [fooftilly/kokoro-extension](https://github.com/fooftilly/kokoro-extension) | descartar | Extensão de navegador para TTS (leitura de páginas em voz alta) — código real e bem feito, mas sem relação com memória/RAG nem com qualquer subsistema do zylos. |
| 29 | [frametric/wayfinder-connector](https://github.com/frametric/wayfinder-connector) | descartar | É um único servidor MCP em JavaScript (12511 bytes) que consulta uma API de caridade terceirizada; nada de memória/RAG nem mecanismo reaproveitável ao zylos. |
| 30 | [fullstorydev/fullstory-skills](https://github.com/fullstorydev/fullstory-skills) | descartar | Pacote de skills/documentação em Markdown para análise de produtos FullStory, sem nenhum código real; nada relevante a memória/RAG do zylos. |
| 31 | [garycourt/uri-js](https://github.com/garycourt/uri-js) | descartar | Biblioteca JavaScript de parsing/serialização de URIs (RFC 3986/3987), sem relação com memória/RAG nem com o restante do plano do zylos, que é Rust. |
| 32 | [geal/nom](https://github.com/geal/nom) | descartar | nom é uma biblioteca de combinadores de parser em Rust, sem qualquer relação com memória/RAG do zylos; foi categorizada errado e não cobre lacuna do plano. |
| 33 | [gemini-cli-extensions/security](https://github.com/gemini-cli-extensions/security) | descartar | Extensão MCP em TypeScript para auditoria de segurança assistida por LLM no Gemini CLI; nada do mecanismo interno é reaproveitável nem cobre lacuna do plano |
| 34 | [geo-mena/distill](https://github.com/geo-mena/distill) | descartar | É um plugin/skill de design visual para Claude Code (TSX de UI, SVGs e HTML de preview), sem qualquer código de memória/RAG — categoria antiga não corresponde ao conteúdo real. |
| 35 | [getklaim/cairo](https://github.com/getklaim/cairo) | descartar | Não há código algum: só arquivos de marketplace/documentação de plugin Claude e um único SKILL.md de precificação, sem relação com memória/RAG. |
| 36 | [getzep/zep](https://github.com/getzep/zep) | descartar | O repositório virou casca de SDKs de integração (Go/TS para ADK, Mastra, Vercel AI) e de um harness de benchmarks que consomem o serviço Zep na nuvem (zep_cloud); não há código do motor de memória/RAG em si, e tudo depende de API externa paga, não reaproveitável ao zylos local. |
| 37 | [ggml-org/ggml](https://github.com/ggml-org/ggml) | descartar | ggml é a biblioteca C/C++ de tensores/backends do llama.cpp; é motor de inferência, não memória/RAG, e não há mecanismo de RAG no código. |
| 38 | [gimli-rs/gimli](https://github.com/gimli-rs/gimli) | descartar | Código Rust real e maduro, mas é um parser/escritor de DWARF (formato de depuração), sem qualquer relação com memória/RAG nem com as necessidades do plano do zylos. |
| 39 | [google/sanitizers](https://github.com/google/sanitizers) | descartar | É infraestrutura de buildbot/ferramentas C++ de diagnóstico de sanitizers (HWASan/MTE), sem qualquer código de memória/RAG ou mecanismo reaproveitável em Rust para o zylos. |
| 40 | [google/wycheproof](https://github.com/google/wycheproof) | descartar | É um repositório de vetores de teste criptográficos (JSON) e ferramenta Go para gerenciá-los, sem qualquer relação com memória/RAG ou agentes de IA do zylos. |
| 41 | [google/zerocopy](https://github.com/google/zerocopy) | descartar | Biblioteca Rust de conversão zero-custo entre bytes e tipos (traits de transmutação segura), sem qualquer relação com memória semântica, RAG ou embeddings. |
| 42 | [googlecloudplatform/microservices-demo](https://github.com/googlecloudplatform/microservices-demo) | descartar | Demo de e-commerce em microsserviços GCP (online boutique); não há memória/RAG nem mecanismo reaproveitável ao zylos. |
| 43 | [grodowski/undercover-claude](https://github.com/grodowski/undercover-claude) | descartar | Não há código algum: é só um plugin/skill de markdown para Claude Code, sem Rust e sem mecanismo reaproveitável. |
| 44 | [eugeniughelbur/obsidian](https://github.com/eugeniughelbur/obsidian) | indisponível | repositório inexistente ou privado |
| 45 | [galled-aluminumhydroxide356/contextium](https://github.com/galled-aluminumhydroxide356/contextium) | indisponível | repositório inexistente ou privado |
| 46 | [gd4ai/obsidian-llm-wiki](https://github.com/gd4ai/obsidian-llm-wiki) | indisponível | clone falhou: fatal: unable to access 'https://github.com/gd4ai/obsidian-llm-wiki.git/': Recv failure: Connection was reset |
| 47 | [github/spec-kit](https://github.com/github/spec-kit) | indisponível | clone falhou: fatal: unable to access 'https://github.com/github/spec-kit.git/': Could not resolve host: github.com |
| 48 | [gkamradt/llmtest_needleinahaystack](https://github.com/gkamradt/llmtest_needleinahaystack) | indisponível | clone falhou: fatal: unable to access 'https://github.com/gkamradt/llmtest_needleinahaystack.git/': Could not resolve host: github.com |
| 49 | [google/atheris](https://github.com/google/atheris) | indisponível | clone falhou: fatal: unable to access 'https://github.com/google/atheris.git/': Could not resolve host: github.com |
| 50 | [google/eng-practices](https://github.com/google/eng-practices) | indisponível | clone falhou: fatal: unable to access 'https://github.com/google/eng-practices.git/': Could not resolve host: github.com |

## Detalhe por repositório

### drona23/claude-token-efficient — garimpar

- Código: 35 arquivos, 20 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência metodológica para o item 25.2 (eficiência de tokens) e 26.7 (benchmarks): desenho A/B baseline vs. tratamento com isolamento de config, coleta de usage/custo do provedor e avaliação dupla (detectores determinísticos + juiz LLM verificando perda de sinal). O código em si é Python acoplado ao CLI `claude` e não entra no projeto Rust.
- Já no plano: 25.2 (eficiência de tokens) e 26.7 (refazer benchmarks); não cobre o método de avaliação semântica com juiz

✓ Harness de benchmark que invoca o CLI `claude -p` em diretório temporário isolado, com `--setting-sources project` para controlar o CLAUDE.md carregado, e mede output_tokens, palavras e custo — `benchmark/run.py` · `_invoke`
✓ Retries com backoff exponencial que detecta sinais de rate-limit/overload ('rate', '429', 'overload') e prolonga a espera — `benchmark/run.py` · `run_one`
✓ Grelha de condições (baseline vs variantes de CLAUDE.md) paralelizada com ThreadPoolExecutor e agregação de médias por célula — `benchmark/run.py` · `mean_metrics`
✓ Avaliação semântica sobre respostas já capturadas (sem re-rodar prompts): detectores mecânicos de comportamento indesejado por regex (preamble, sycophancy, closing_fluff, as_an_ai, em_dash, smart_quotes) — `benchmark/eval.py` · `markers`
✓ Juiz LLM (haiku, sem CLAUDE.md) que gradua conteúdo em JSON compacto {accurate, complete, key_point_hit} para verificar 'zero signal loss' da redução de tokens — `benchmark/eval.py` · `judge`
✓ Cinco testes fixos T1-T5 com reivindicação de comportamento alvo e ponto-chave semântico esperado por teste — `benchmark/eval.py` · `TESTS`
✗ Códigos de conduta em Markdown comprimido por perfil (coding, analysis, benchmark, compressed) que são a variável tratada do benchmark, não código — `profiles/CLAUDE.coding.md` · `CLAUDE.coding.md`

### fitzgen/bumpalo — garimpar

- Código: 49 arquivos, 225 KB; linguagens: rs 13 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 / MIT (arquivos LICENSE-APACHE e LICENSE-MIT; o sumário erra ao dizer que não há licença))
- Serve ao zylos: Como dependência direta (crate bumpalo) para arenas de curta duração em caminhos quentes: parsing de respostas de provedor, construção de rastros/planos por turno e no code mode WASM, reduzindo churn de alocação por execução. Não é módulo a assimilar: é biblioteca externa estabelecida (Apache-2.0/MIT). Não confundir com memória semântica do F22, que é um problema totalmente diferente.
- Já no plano: não

✓ Implementa um arena bump allocator com chunks encadeados, alocação por avanço de ponteiro e limite configurável de bytes — `src/lib.rs` · `Bump`
✓ Separa alocação de inicialização com rewind automático em drop se o valor não for finalizado — `src/emplace.rs` · `Emplace`
✓ RAII guard que devolve a memória ao checkpoint do arena quando a inicialização falha — `src/lib.rs` · `RewindGuard`
✓ Box próprio com dono que roda Drop sobre memória alocada no arena — `src/boxed.rs` · `Box::new_in`
✓ Coleções Vec/String alocadas dentro do arena, com RawVec para crescer capacidade — `src/collections/raw_vec.rs` · `RawVec`
✓ Trait de coleta de iteradores direto em coleções do arena, incluindo variantes fallible — `src/collections/collect_in.rs` · `CollectIn`
✓ Reimplementação local das APIs de alocação para no_std, com cálculo de layout e erros — `src/alloc.rs` · `AllocErr`
✓ Testes cobrindo limite de alocação, rewind em erro e regressão de issue específica — `tests/all/allocation_limit.rs` · `allocation_limit`

### flare-collection/flare-redact — garimpar

- Código: 388 arquivos, 107 KB; linguagens: ts 58 arq., java 34 arq., cs 22 arq., py 19 arq., mjs 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo AgentFlow (placeholder + capability + orçamento por sink) e o gateway sidecar que redige na ida e restaura na volta encaixam no item 35.7 (filtro de dados sensíveis antes do provedor) e no egress do F14.3; o Rust SDK (sdk/rust) é a parte diretamente aproveitável, com testes de conformidade prontos.
- Já no plano: 35.7, 14.3, 26.3 (parcialmente; o orçamento por sink e a restauração reversível não estão no plano)

✓ Motor de redação com múltiplos modos (mask, label, hash, pseudonym, surrogate, fpe) e presets nomeados (logs, llm, gdpr, strict) — `src/engine.ts` · `PRESETS`
✓ Redação reversível via vault com restauração de placeholders em respostas — `src/vault.ts` · `restore`
✓ Controle de fluxo para agentes: protege valores antes do contexto do modelo e só autoriza restauração em sinks com capability e orçamento (maxUses, maxUniqueValues, maxBytes) — `src/agent.ts` · `authorizeForSink`
✓ Decisão de sink com violações tipadas (unknown_token, key_position, capability_denied, capability_budget_exceeded, sink_budget_exceeded) — `src/agent.ts` · `AgentFlowDecision`
✓ Gateway sidecar HTTP que redige corpos de requisição a provedores de LLM (OpenAI, Anthropic por rota) e restaura no retorno, com streaming — `src/gateway/cli.ts` · `parseGatewayArgs`
✓ Percorre grafos de objetos com ciclos, Error/cause, Map/Set e URLs, mascarando valores sob chaves sensíveis em qualquer profundidade — `src/graph.ts` · `mapGraph`
✓ Modelo de confiança aprendido para reduzir falsos positivos de detectors genéricos de alta entropia — `src/ml.ts` · `secretProbability`
✓ SDK Rust espelhado com testes de conformidade compartilhados (spec/conformance/cases.json) — `sdk/rust/src/engine.rs` · `engine`

### gastownhall/beads — garimpar

- Código: 5812 arquivos, 280 KB; linguagens: go 1609 arq., sh 105 arq., py 26 arq., ps1 5 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias transplantáveis para Rust no zylos: (1) orçamento e guarda de escrita para a memória do agente (F22/F34.20), incluindo recusar slug parecido com chave; (2) o formato AgentDiagnostic com severidade, comandos sanitizados e arquivos-fonte para enriquecer o `zylos-cli doutor` (17.8) e o investigador de CI (34.5); (3) o layout de grafo em camadas topológicas com detecção de ciclos para visualizar dependências em projetos/coordenador (F31) e em skills com pré-requisitos. O mecanismo de armazenamento (Dolt) e o tracker em si não servem.
- Já no plano: parcialmente: 17.8 (doutor), 22.x/F22 (memória), 34.20 (memória em camadas), 34.5 (investigador de CI); o orçamento de corpus de memória, o AgentDiagnostic e o grafo em camadas com checagem de ciclos não têm item próprio

✓ Memória persistente de agente por chave-valor com derivador de chave e orçamento de corpus que recusa/grava com --force e avisa a partir de 80% do teto — `cmd/bd/memory.go` · `rememberBudgetVerdict`
✓ Superfície de memória acessível tanto em rota direta (store Dolt) quanto por servidor com proxy, via acessores de capability separados — `cmd/bd/memory.go` · `openMemories`
✓ Diagnósticos do doctor transformados em objetos estruturados para consumo por LLM, com severidade (blocking/degraded/advisory), comandos de correção sanitizados e arquivos-fonte para investigação — `cmd/bd/doctor/agent.go` · `EnrichForAgent`
✓ Tabela de enriquecimento especializado por nome de verificação, com mais de 40 checks (permissões, schema, ciclos, integrações Claude/Cursor) — `cmd/bd/doctor/agent.go` · `agentEnrichers`
✓ Visualização de grafo de dependências de issues em camadas topológicas (ordem de execução, nós paralelos por camada) com saída DOT/HTML/compacta — `cmd/bd/graph.go` · `GraphLayout`
✓ Verificador de integridade do grafo que detecta ciclos de dependência e devolve resultado estruturado com exit code distinto — `cmd/bd/graph.go` · `renderGraphCheck`
✓ Verificações de saúde de modo servidor (alcance TCP, versão do Dolt, schema compatível, pool, bancos órfãos de teste) com resultado agregado — `cmd/bd/doctor/server.go` · `RunServerHealthChecks`
✗ Suite extensa de contratos de conformidade por capability do backend de armazenamento (lifecycle, claim/lease, journal, row_version, CAS de metadata) — `backend/conformance/conformance.go` · `role_bundle`

### green-dalii/obsidian-llm-wiki-cli — garimpar

- Código: 128 arquivos, 80 KB; linguagens: ts 96 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os mecanismos de curadoria do grafo de conhecimento — detecção de convergência, resolução de contradições, hub detection/retirement, dedup semântico com top-K e ranqueamento PPR (monte-carlo-ppr, ppr-cascade) — são reaproveitáveis como camada 'wiki' da memória em três camadas (34.20) e como fatiamento por estrutura (22.4). Os orçamentos de tokens por etapa e a redação de segredos em mensagens de erro também são padrões úteis. É TypeScript/Node, então seria tradução de conceito, não código direto.
- Já no plano: F22 (22.1–22.8) cobre memória/RAG local; 34.20 cobre memória em três camadas (rastro bruto, wiki, skills) — a camada wiki e o fatiamento por estrutura (22.4) são os pontos onde os mecanismos deste repo entram; o resto (cliente LLM multi-provider, CLI) já está coberto por F28/F25.2

✓ Pipeline headless de ingestão que roda analyzeSource e generatePage por arquivo e emite eventos NDJSON (start/file/file-result/done) via AsyncIterable — `src/orchestration.ts` · `runIngest`
✓ CLI que valida fontes (--sources pasta ou .md, com checagem de colisão de basename) e despacha comandos ingest/lint/help/version como união discriminada — `src/cli.ts` · `parseIngestOptions`
✓ Wrapper de cliente LLM que injeta somente parâmetros avançados definidos (temperature, top_p, seed, repetition_penalty) preservando a cadeia de protótipos via Object.create — `src/llm-client-wrapper.ts` · `wrapWithAdvancedSettings`
✓ Carregador de configurações JSON com migrações idempotentes, aviso de chaves desconhecidas e redação de segredos em erros de parse — `src/settings.ts` · `loadSettings`
✓ Orçamentos de tokens nomeados por etapa (página, dedup, triagem de merge, query) com cabeçalho de configuração compartilhado — `src/constants.ts` · `MAX_TOKENS_BATCH`
✓ Rótulos de seções de página de wiki localizados em 12+ idiomas e instruções de granularidade de extração (fine/standard/coarse/minimal/custom) usadas nos prompts — `src/system-prompts.ts` · `getSectionLabels`
✓ Barrel de prompts de domínio (ingestão, geração, merge, correções, lint, conversação, PDF) organizado por domínio — `src/prompts.ts` · `PROMPTS`
✓ Erros propagados para o stream NDJSON passam por redactSecrets antes de sair, para não vazar chave de API/Bearer na mensagem — `src/orchestration.ts` · `redactSecrets`

### dontellu77/careerproof-claude-skills — descartar

- Código: 35 arquivos, 3 KB; linguagens: ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é conteúdo de skills de um SaaS de recrutamento com API externa; o zylos já tem sua própria trilha de skills (37.12, 32.9) e MCP próprio.
- Já no plano: não (skills são cobertas por 37.12/32.9/34.9, mas nada aqui agrega)

✓ Script de instalação apenas copia pastas de skills para ~/.gemini/skills ou ./.gemini/skills, sem lógica de agente — `gemini/install.ps1` · `SkillsSource`
✓ Versão bash do instalador faz o mesmo: loop de cp -r das skills e contagem — `gemini/install.sh` · `SKILL_COUNT`
✓ Instalador instrui colar uma chave de API do serviço careerproof.ai (cpk_...) no settings do Gemini CLI — produto fechado, não biblioteca — `gemini/install.ps1` · `YOUR_API_KEY_HERE`
✓ Configuração aponta para um MCP server externo do SaaS CareerProof, não para servidor MCP próprio implementado no repo — `gemini/install.sh` · `settings.json`
✗ Repositório é um pacote de skills em Markdown para CLI (Claude/Gemini), com evals JSON, sem código executável além dos dois instaladores — `skills/atlas-fit/SKILL.md` · `SKILL.md`
✗ Distribuição como plugin de marketplace do Claude, reforçando que é conteúdo, não engine — `.claude-plugin/marketplace.json` · `marketplace.json`

### dotsecenv/dotsecenv — descartar

- Código: 1609 arquivos, 26 KB; linguagens: go 79 arq., sh 19 arq., py 6 arq., ts 6 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (segredos/cofre do zylos já são cobertos por 16.5 crates/zylos-vault; memória/RAG por F22 e 34.20)

✓ CLI principal em Go que executa comandos cobra e sai com códigos de erro tipados — `cmd/dotsecenv/main.go` · `main`
✓ Núcleo do CLI carrega config XDG, aplica política de sistema fail-closed e abre cofres via resolver — `internal/cli/cli.go` · `NewCLI`
✓ Camada de cofre com formatos versionados v1/v2, append, compactação e tombstones — `pkg/dotsecenv/vault/format.go` · `format`
✓ Política declarativa com fusão de diretório policy.d e checagem de permissões de arquivo — `pkg/dotsecenv/policy/merge.go` · `merge`
✓ Comando de doctor com checagens de saúde do cofre e do GPG, saída JSON e --fix — `cmd/dotsecenv/cmd_doctor.go` · `doctorCmd`
✓ Comando init que gera arquivo .secenv com referências a segredos, nunca valores em texto puro — `cmd/dotsecenv/cmd_init.go` · `initSecenvCmd`
✓ Seleção interativa de cofres em TUI no /dev/tty com bubbletea — `internal/cli/secenvpicker/run.go` · `Run`
✗ Criptografia via GPG externo (encrypt/decrypt/sign/keyinfo/keygen) em vez de cripto nativa — `pkg/dotsecenv/gpg/gpg_encrypt.go` · `gpg_encrypt`

### droundy/arrayref — descartar

- Código: 10 arquivos, 17 KB; linguagens: rs 1 arq.; licença detectada: LICENSE: Copyright (c) 2015 David Roundy <[e-mail removido]> All rights reserved. (modelo: Copyright reservado (estilo BSD de 4 cláusulas, 2015) — não é MIT/Apache padrão)
- Serve ao zylos: nada
- Já no plano: não

✓ Crate sem_std com apenas quatro macros de criação de referências de array a partir de slices — `src/lib.rs` · `array_ref`
✓ Macro que divide um array inteiro em múltiplas referências contíguas não sobrepostas, com tamanhos checados em compile time — `src/lib.rs` · `array_refs`
✓ Macro para obter referências mutáveis a sub-blocos do array, mantendo o mesmo contrato de fatiamento total — `src/lib.rs` · `mut_array_refs`
✓ Macro de referência mutável a um subconjunto de slice, com pânico documentado se fora dos limites — `src/lib.rs` · `array_mut_ref`
✓ Testes com quickcheck verificando limites e comportamento fora de faixa das macros — `src/lib.rs` · `check_array_ref_5`
✓ Exemplos de uso empacotados como binários de exemplo do crate — `examples/array_refs.rs` · `array_refs`
✗ Licença proprietária estilo BSD de 2015 (copyright reservado), não uma licença open source padrão como MIT/Apache — `LICENSE` · `LICENSE`

### dtolnay/unicode-ident — descartar

- Código: 34 arquivos, 99 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença: LICENSE-APACHE e LICENSE-MIT (mais LICENSE-UNICODE para dados); sem arquivo de licença único)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o Unicode Standard Annex #31 classificando chars válidos em identificadores via is_xid_start/is_xid_continue — `src/lib.rs` · `is_xid_start`
✓ Tabelas geradas de propriedades Unicode versão 18.0.0 embutidas como estáticas — `src/tables.rs` · `TRIE_START`
✓ Gerador que constrói a trie de 2 níveis com chunks de 64 bytes e compressão por emparelhamento bipartito (Kuhn) — `generate/src/main.rs` · `compress`
✓ Parser dos dados DerivedCoreProperties.txt do UCD para extrair XID_Start/XID_Continue — `generate/src/parse.rs` · `parse_xid_properties`
✓ Escreve o src/tables.rs gerado com constantes LEAF/TRIE e tabelas alinhadas — `generate/src/write.rs` · `output`
✓ Benchmark Criterion comparando unicode-ident, unicode-xid, ucd-trie, fst e roaring — `benches/xid.rs` · `gen_string`
✓ Testes contra implementações alternativas (fst, trie) e comparação de resultados — `tests/compare.rs` · `compare`
✓ Diagrama de bitmap das propriedades gerado como imagem PNG — `diagram/src/main.rs` · `imgbuf`

### duckdb/duckdb-skills — descartar

- Código: 17 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills de agente já são tratadas em 37.12/F33, mas aqui não há implementação aproveitável)

✓ Único arquivo executável do repositório é um script bash de avaliação end-to-end que roda skills via CLI do Claude e verifica extensões DuckDB carregáveis — `skills/install-duckdb/eval.sh` · `eval_case`
✓ A avaliação depende de ferramentas externas (claude CLI e duckdb no PATH) e falha se não estiverem instaladas — `skills/install-duckdb/eval.sh` · `command -v claude`
✓ O script valida a instalação de extensões executando LOAD no duckdb em modo memória — `skills/install-duckdb/eval.sh` · `duckdb :memory: -c "LOAD ${ext};"`
✗ Repositório é um plugin Claude Code com manifesto de marketplace para distribuição de skills — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ As skills cobrem uso de DuckDB (attach de banco, consulta, instalação de extensões, exploração de S3, espacial) — `skills/query/SKILL.md` · `SKILL.md`
✗ Não há nenhum código Rust, biblioteca ou serviço — só documentos Markdown de instruções e um script de avaliação — `README.md` · `README.md`

### edo-ceder/session-recharge — descartar

- Código: 10 arquivos, 23 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de extrair um resumo de sessão antes da compactação e re-injetar depois é interessante, mas o zylos já a cobre de forma mais profunda (F37.6 compactação com foco, 35.8 contexto em 3 camadas, F22 memória semântica). Só a moldura de 'notas, não instruções' contra injeção armazenada é um detalhe pequeno já alinhado com 32.1.
- Já no plano: 37.6, 35.8, F22 (22.5), 32.1

✓ Hook PreCompact extrai contexto do transcript JSONL antes da compactação, gerando resumo estruturado via `claude -p` (Haiku) — `hooks/extract.sh` · `EXTRACTION_PROMPT`
✓ Extração incremental usa marca d'água LastLine gravada no arquivo de memória para processar só mensagens novas — `hooks/extract.sh` · `LAST_LINE`
✓ Validação de entrada: session_id precisa ser UUID e o transcript_path tem de ficar sob ~/.claude/, para bloquear path traversal — `hooks/extract.sh` · `ALLOWED_PREFIX`
✓ Hook SessionStart re-injeta o arquivo de memória no stdout com moldura que marca o conteúdo como notas extraídas, não instruções de sistema (anti prompt injection armazenado) — `hooks/inject.sh` · `HEADER`
✓ Instalador mescla a configuração dos hooks no settings.json do Claude Code via script Python embutido — `install.sh` · `pre_compact`
✓ Filtro do transcript descarta mensagens de assistente com tool_use e injeções de sistema/IDE, mantendo só texto de usuário e assistente — `hooks/extract.sh` · `MAX_BLOCK_CHARS`
✓ Logging com rotação de 1 MiB e umask 077 para proteger conteúdo sensível da conversa — `hooks/inject.sh` · `MAX_LOG_BYTES`

### edulazaro/laraclaude — descartar

- Código: 47 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código executável; todas as skills são arquivos SKILL.md (instruções em Markdown) — `skills/analyze-error/SKILL.md` · `analyze-error`
✓ Skills são voltadas ao ecossistema PHP/Laravel (Blade, Livewire, migrations, Spatie), não a Rust — `skills/blade-audit/SKILL.md` · `blade-audit`
✓ Cobertura de tópicos genérica de auditoria (N+1, dead code, security-audit) escrita como prompts, sem implementação — `skills/find-n-plus-one/SKILL.md` · `find-n-plus-one`
✓ Não há trechos de código centrais extraíveis — o resumo registra explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `README`
✗ É um plugin do Claude Code empacotado via manifestos de marketplace, não uma biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT e documento de privacidade, sem lógica programática associada — `LICENSE` · `LICENSE`
✗ Metadados de marketplace em JSON, não mecanismos reutilizáveis — `.claude-plugin/marketplace.json` · `marketplace.json`

### elastic/protections-artifacts — descartar

- Código: 2428 arquivos, 213 KB; linguagens: lua 1 arq., ps1 1 arq., py 1 arq.; licença detectada: LICENSE.txt: Elastic License 2.0  (modelo: Elastic License 2.0 (LICENSE.txt) — restrições de uso/modificação/redistribuição)
- Serve ao zylos: nada — é conteúdo de regras de EDR específico do Elastic Defend; nada disso alimenta memória/RAG, gateway ou agentes do zylos. No máximo inspiração conceitual para o detector de injeção (F14.7), que já está coberto.
- Já no plano: não (categoria MEMORIA_E_RAG do plano não cobre isso; e nada aqui deve ser coberto)

✓ Artefato Lua de detecção de ransomware define funções utilitárias para normalizar caminhos e julgar modificação fora do escopo do processo — `ransomware/artifact.lua` · `NormalizePath`
✓ Mesmo artefato tem helpers genéricos de manipulação de tabelas e bytes (deep copy, hexlify) — `ransomware/artifact.lua` · `ExtensionData`
✓ Artefato reconhece arquivos de lock do Microsoft Office para não gerar falso positivo no teste de magic bytes — `ransomware/artifact.lua` · `IsOfficeLockFile`
✓ Script PowerShell de teste simula comportamento de ransomware com criptografia AES/Rijndael sobre os primeiros 2048 bytes dos arquivos-alvo — `ransomware/testing/mock_ransomware.ps1` · `cryptoStream`
✓ Script PowerShell limita o número de arquivos sobrescritos e usa byte inicial 0x44 para garantir mismatch de magic bytes e disparar o alerta — `ransomware/testing/mock_ransomware.ps1` · `maxFiles`
✓ Script Python cria arquivos-alvo com cabeçalhos reais (GIF, PDF, ZIP etc.) e invoca o mock em PowerShell via subprocesso — `ransomware/testing/mock_ransomware.py` · `create_target_files`
✗ Grande volume (mais de 2400 arquivos) de regras de comportamento TOML do Elastic Defend categorizadas por MITRE (credential_access, defense_evasion, persistence etc.) — `behavior/rules/linux/defense_evasion_potential_fileless_execution_sequence.toml` · `behavior`

### estevanhernandez-stack-ed/vibe-doc — descartar

- Código: 112 arquivos, 42 KB; linguagens: ts 30 arq., js 5 arq., cjs 2 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scanner em 4 fases (arquivos, git, estrutura de código, enriquecimento) que monta um ArtifactInventory — `packages/vibe-doc/src/scanner/index.ts` · `scan`
✓ Classificador híbrido por sinais e motor de pontuação, com fallback para prompt de LLM quando a confiança fica abaixo de 0,85 — `packages/vibe-doc/src/classifier/index.ts` · `classify`
✓ Analisador de lacunas que atribui tiers (required/recommended/optional) e calcula percentual de cobertura — `packages/vibe-doc/src/gap-analyzer/index.ts` · `analyzeGaps`
✓ Verificador de CI que falha se documentos required estão ausentes ou obsoletos por mais de N commits — `packages/vibe-doc/src/checker/index.ts` · `runCheck`
✓ Estado persistido em .vibe-doc/state.json com readState/writeState simples em JSON — `packages/vibe-doc/src/state/index.ts` · `readState`
✓ Geração de documentos md/docx a partir de templates embutidos com versionamento e histórico — `packages/vibe-doc/src/generator/index.ts` · `generateDocument`
✗ CLI com comandos scan, report, generate e check que orquestra scanner, classificador, gap analyzer e gerador de documentos — `packages/vibe-doc/src/index.ts` · `program.command('scan [projectPath]')`

### estevanhernandez-stack-ed/vibe-test — descartar

- Código: 280 arquivos, 17 KB; linguagens: ts 67 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é ferramenta de QA/geração de testes para ecossistema Node/Claude Code; nada de memória, RAG ou agentes em Rust. No máximo a ideia de gate de cobertura por tier, que o plano já cobre melhor no F13.5 e F26.
- Já no plano: não

✓ CLI headless determinística com subcomandos audit, coverage, gate e posture; generate/fix exigem LLM e são exclusivos do plugin do Claude Code — `packages/vibe-test-cli/src/index.ts` · `runCli`
✓ Mede cobertura via adapters de vitest/jest com fallback para c8 e checagem de honestidade de denominador contra arquivos-fonte reais — `packages/vibe-test/src/coverage/index.ts` · `runCoverage`
✓ Pontuação ponderada de cobertura por nível com limiares por tier (prototype até regulated) — `packages/vibe-test/src/coverage/weighted-score.ts` · `computeWeightedScore`
✓ Scanner que inventaria componentes, rotas, integrações, modelos e detecta framework/harness do projeto alvo — `packages/vibe-test/src/scanner/index.ts` · `Inventory`
✓ Gerador de testes com stage/accept/reject atômico em .vibe-test/pending/ e rastreamento de rejeições consecutivas — `packages/vibe-test/src/generator/pending-dir-manager.ts` · `stagePendingTest`
✓ Runtime opt-in que sobe dev server, sonda rotas e derruba limpo; hook Playwright emite finding de deferral quando o MCP falta — `packages/vibe-test/src/runtime/dev-server-probe.ts` · `runDevServerProbe`
✓ Grava documentação (TESTING.md, plano de testes, stub de CI) com marcadores de seção idempotentes — `packages/vibe-test/src/handoff/testing-md-writer.ts` · `writeTestingMd`
✗ Estado persistente do projeto com escrita atômica, migrações e validadores de esquema — `packages/vibe-test/src/state/atomic-write.ts` · `atomic-write`

### ethereal-sheep/heapify — descartar

- Código: 17 arquivos, 13 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: dual MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Função que transforma um slice em heap máximo no lugar, usando partial_cmp como predicado — `src/lib.rs` · `make_heap`
✓ Variantes das funções de heap que aceitam predicado de comparação customizado — `src/lib.rs` · `make_heap_with`
✓ Push de elemento em heap in-place via bubble up sobre o slice — `src/lib.rs` · `push_heap`
✓ Pop que troca o topo com o último elemento e re-heapifica o restante — `src/lib.rs` · `pop_heap`
✓ Iterador que consome a heap em ordem decrescente usando ptr::read/write inseguros — `src/lib.rs` · `HeapIterator`
✓ Segundo iterador que armazena ponteiro de função de predicado — `src/lib.rs` · `PredHeapIterator`
✓ Acesso seguro ao topo do heap retornando None em slice vazio — `src/lib.rs` · `peek_heap`

### eventual-inc/daft — descartar

- Código: 2703 arquivos, 68 KB; linguagens: rs 1043 arq., py 303 arq., tsx 41 arq., ts 7 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um motor de dataframes distribuído para pipelines de dados, não memória/RAG de agentes. A única analogia rasa (eventos de query com subscribers) já é coberta pelo rastro e pelo livro de evidências do zylos.
- Já no plano: não (F22 e 34.20 cobrem memória/RAG com mecanismos próprios, sem relação com dataframes distribuídos)

✓ Crate raiz é um módulo Python (PyO3) que registra dezenas de subcrates de um motor de dataframes e um registry de funções de expressão — `src/lib.rs` · `daft`
✓ Contexto singleton que despacha eventos de ciclo de vida de query (início/fim/otimização/operador) a subscribers — `src/daft-context/src/lib.rs` · `DaftContext`
✓ Dashboard em axum que mantém estado de queries em memória com heartbeat, planos físico/otimizado e eviction de queries antigas — `src/daft-dashboard/src/engine.rs` · `DashboardState`
✓ Crate de catálogo com bindings para tabelas/identificadores/funções e integração Python — `src/daft-catalog/src/lib.rs` · `register_modules`
✓ Leitura/escrita de Avro com erros tipados via Snafu e registro de classes Python — `src/daft-avro/src/lib.rs` · `AvroError`
✓ Crate de core de dataframes com arrays, kernels, joins e datatypes — `src/daft-core/src/lib.rs` · `JoinStrategy`
✓ Leitura/streaming de CSV assíncrono com mapeamento de erros de formato — `src/daft-csv/src/lib.rs` · `read_csv_bulk`
✓ Store de checkpoints com builder e scan de blob store (feature s3) — `src/daft-checkpoint/src/lib.rs` · `build_store`

### evermind-ai/msa — descartar

- Código: 40 arquivos, 116 KB; linguagens: py 26 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada diretamente como código (Python/PyTorch, depende de flash_attention_2 e multi-GPU); a ideia de recuperar memória por chave de roteador sobre KV cache poderia inspirar o F22, mas o plano já cobre memória local com ONNX + sqlite-vec + busca híbrida.
- Já no plano: F22 (22.1-22.6, 34.20) já cobre memória semântica local e avaliação de RAG

✓ Implementa atenção esparsa para memória como modelo HuggingFace derivado do Qwen3, com modelo próprio MSAForCausalLM — `src/msa/configuration_msa.py` · `MSAConfig`
✓ Serviço distribuído de memória que mantém KV cache de documentos em CPU e faz recuperação por camada de roteador — `src/msa_service.py` · `Memory`
✓ Worker de prefill em múltiplas GPUs que fatia documentos em blocos e chunks para o cache de memória — `src/prefill.py` · `PrefillStage1Worker`
✓ Protocolo de comunicação entre processos via mp.Queue com constantes nomeadas — `src/types.py` · `ProtocolConstants`
✓ Registry de benchmarks de RAG (hotpotqa, musique, triviaqa, dureader) baixados do HuggingFace — `src/benchmarks.py` · `BenchMarks`
✓ Avaliação de recall/MRR e métricas de IR sobre respostas geradas — `src/app/benchmark.py` · `calculate_ir_metrics`
✓ Juiz LLM via OpenRouter para pontuar respostas de 0 a 5 — `src/evaluation/llm_judge.py` · `build_score_prompt`

### evmos/evmos — descartar

- Código: 1379 arquivos, 58 KB; linguagens: go 662 arq., sh 14 arq., py 14 arq., js 11 arq.; licença detectada: LICENSE: Evmos Non-Commercial License  (modelo: Evmos Non-Commercial License (não comercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação ABCI que agrega keepers de EVM, IBC, staking, erc20, inflation e vesting — nada de memória vetorial ou embeddings — `app/app.go` · `Evmos`
✓ CLI de nó de blockchain com prefixes bech32 e coin type BIP-44 — `cmd/evmosd/main.go` · `setupConfig`
✓ Fork do modelo de memória da go-ethereum embutido na EVM — `x/evm/core/vm/memory.go` · `Memory`
✓ Mapa de ativadores de opcodes EIP customizados para a EVM — `app/activators.go` · `evmosActivators`
✓ Configuração da chain (denom, EIPs estendidos) selada uma vez — `app/config.go` · `EvmosAppOptions`
✓ Encerramento gracioso flushing memiavl/versiondb — `app/baseapp.go` · `Close`
✓ Testes IBC com genesis de validadores — infra de teste de chain, não de RAG — `ibc/testing/app.go` · `SetupWithGenesisValSet`

### farrellh1/another-me — descartar

- Código: 25 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills são 37.12, ingestão/RAG é F22 — mas aqui não há código que contribute)

✓ O único executável é um script bash idempotente que valida a existência de .claude/settings.json e plugins/wiki no projeto. — `setup.sh` · `SETTINGS="$ROOT/.claude/settings.json"`
✓ O script corrige o caminho do marketplace do plugin wiki no Claude Code, editando a chave extraKnownMarketplaces via Python inline com a opção --absolute. — `setup.sh` · `extraKnownMarketplaces`
✓ O projeto depende da variável de ambiente CLAUDE_PROJECT_DIR do Claude Code; se a expansão falhar, o script instrui reexecutar com --absolute. — `setup.sh` · `CLAUDE_PROJECT_DIR`
✓ O fluxo de uso é manual dentro do Claude Code: soltar fontes em raw/books/ ou raw/articles/ e rodar /wiki:ingest <filename>. — `setup.sh` · `/wiki:ingest <filename>`
✗ Os skills de ingest/lint/query são apenas documentação Markdown, sem implementação executável própria; a execução real fica a cargo do Claude Code. — `plugins/wiki/skills/ingest/SKILL.md` · `plugins/wiki/skills/ingest/SKILL.md (sem trecho de código; arquivo só de documentação)`

### federicodotta/semgrep-rules — descartar

- Código: 24 arquivos, 17 KB; linguagens: php 7 arq., kt 3 arq., java 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo Kotlin de teste com consultas SQL construídas por concatenação de strings para detecção de injeção SQL — `kotlin/lang/security/sql-injection-kotlin-apps3c.kt` · `TestDao`
✓ Fixtures usam o ORM Exposed com TransactionManager para disparar as consultas vulneráveis — `kotlin/lang/security/sql-injection-kotlin-apps3c.kt` · `TransactionManager`
✓ Caso de teste de bypass de autenticação no Yii onde beforeAction redireciona sem retornar false — `php/frameworks/yii/auth-bypass-yii-framework-apps3c.php` · `beforeAction`
✓ Fixtures de injeção SQL no ActiveRecord do Yii com select/where recebendo parâmetro de usuário — `php/frameworks/yii/sql-injection-yii-framework-apps3c.php` · `TestCasePHPSQL`
✓ Fixture Java de WebView Android com JavaScript e acesso a arquivos habilitados e ponte JavascriptInterface — `java/android-webview/android-webview-java-apps3c.java` · `setupWebView`
✓ Par de arquivos 'potential' duplica as mesmas fixtures Kotlin para regras de menor confiança — `kotlin/lang/security/sql-injection-kotlin-potential-apps3c.kt` · `TestDao`
✓ Cobertura de WebViews em Kotlin com settings.allowFileAccess e addJavascriptInterface — `kotlin/android-webview/android-webview-kotlin-apps3c.kt` · `testJSEnabled2`

### felipe-venturini/mind-plus-plus — descartar

- Código: 112 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um pacote de prompts para plugins do Claude Code, sem motor de memória/RAG, sem código Rust ou de qualquer linguagem; o conteúdo de prompts poderia no máximo inspirar skills, mas o plano já cobre skills (F33/34.9, 37.12).
- Já no plano: não (e nada a cobrir: não há mecanismo; skills já tratadas em 37.12/34.9, memória/RAG em F22)

✓ Skill de revisão semanal em Markdown puro — `skills/weekly-review/SKILL.md` · `weekly-review`
✓ Resumo indica 112 arquivos, 0 bytes de código, nenhuma linguagem detectada — `README.md` · `README`
✗ Arquivo de definição de plugin para marketplace do Claude, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Coleção de ~60 agentes como arquivos Markdown de prompts, sem implementação — `agents/core__specialist_judge.md` · `core__specialist_judge`
✗ Skills como instruções em Markdown (ex. busca de conhecimento), não mecanismo de RAG — `skills/knowledge-search/SKILL.md` · `SKILL.md`
✗ Documentação de 'conectores' apenas textual — `CONNECTORS.md` · `CONNECTORS`
✗ Planos/specs em docs/superpowers, também só documentos — `docs/superpowers/specs/2026-07-13-agent-descriptions-review-design.md` · `2026-07-13-agent-descriptions-review-design`

### felixrivasuxdesigner/video-library-classifier — descartar

- Código: 30 arquivos, 93 KB; linguagens: py 7 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Extração de keyframes adaptativos por duração com ffmpeg, com cache por assinatura sha1 de path+tamanho+mtime e mapeamento de paths entre VM e host — `skills/classify-video-library/references/extract-frames.py` · `adaptive_frame_count`
✓ Extração de metadata com ffprobe, inferência de câmera por pasta/nome de arquivo e atribuição de momento por faixas horárias do evento — `skills/classify-video-library/references/ffprobe-metadata.py` · `assign_momento_horario`
✓ Classificador multimodal local zero-shot com EmbeddingGemma 2, truncamento de embeddings de 768d para 256d via MRL e similaridade de cosseno — `skills/classify-video-library/references/gemma-classify.py` · `truncate_and_normalize`
✓ Worker ONNX Runtime Q4 nativo que funde embeddings de imagem e áudio com pesos fixos 0.65/0.35 — `skills/classify-video-library/references/gemma-onnx-worker.mjs` · `readWav16kMono`
✓ Busca semântica de momentos em linguagem natural sobre cache de embeddings, com injeção de sub-rangos no CSV para virar keywords no Final Cut — `skills/classify-video-library/references/moment-finder.py` · `search_moments`
✓ Fusão de classificações visual e horária com limiar de confiança 0.6 e alertas de creation_time suspeito comparando tags visuais com faixa horária — `skills/classify-video-library/references/merge-classifications.py` · `detect_suspicious_creation_time`
✓ Gerador de FCPXML com timeline e keywords por categoria/energia/sub-ranges para o Final Cut Pro — `skills/classify-video-library/references/generate-fcpxml.py` · `generate_fcpxml`

### fizyk20/generic-array — descartar

- Código: 41 arquivos, 92 KB; linguagens: rs 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa GenericArray<T, N> com trait ArrayLength baseado em typenum para simular const generics — `src/lib.rs` · `ArrayLength`
✓ Macro de construção de arrays genéricos com inferência de comprimento, incluindo alocação em heap — `src/arr.rs` · `box_arr`
✓ Operações funcionais (map, zip, fold) sobre sequências genéricas — `src/functional.rs` · `FunctionalSequence`
✓ Implementação de iterador que move elementos com manipulação manual de ponteiros e drop parcial — `src/iter.rs` · `GenericArrayIter`
✓ Builders inseguros para construir/consumir arrays elemento a elemento com MaybeUninit — `src/internal.rs` · `IntrusiveArrayBuilder`
✓ Módulo de formatação hex de digests, com caminho rápido opcional via faster-hex — `src/hex.rs` · `hex_encode`
✓ Impls de traits de terceiros atrás de feature flags (serde, zeroize, bytemuck, rkyv, subtle) — `src/ext_impls/mod.rs` · `impl_serde`

### flint-md/flint — descartar

- Código: 66 arquivos, 118 KB; linguagens: tsx 18 arq., ts 10 arq., ps1 3 arq., sh 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local com embeddings ONNX e sqlite-vec), F25/F28 (provedores locais e gateway) e F19 (app desktop) já cobrem — e superam — tudo que este repositório faz

✓ Agente local é um servidor Flask em Python que só verifica o Ollama e lista modelos via /api/tags — `agent/agent.py` · `status`
✓ 'Memória' do agente é pontuação por correspondência de palavras no título/conteúdo e bônus para a nota ativa, não embeddings nem índice vetorial — `agent/agent.py` · `build_memory`
✓ Grafo de notas construído por expressão regular sobre links [[wikilink]] para escolher contexto — `agent/agent.py` · `build_memory`
✓ Clientes diretos para provedores via HTTP (OpenAI-compatível, Gemini, Claude) com requests.post, sem gateway unificado nem governança — `agent/agent.py` · `call_openai_compatible`
✓ Editor de notas é um app Electron que carrega dist/index.html e faz spawn do agente Python/empacotado como subprocesso — `electron/main.cjs` · `startAgent`
✓ Edições de notas pela IA são ações JSON aplicadas no reducer do frontend, com bloqueio para notas não abertas — `src/components/AIChat.tsx` · `applyAIActions`
✓ Estado inteiro (notas, cofres, chat) persistido em localStorage do navegador — `src/store.tsx` · `saveState`
✓ Extração frágil do JSON da resposta do modelo com regex \{.*\} sobre o texto bruto — `agent/agent.py` · `extract_json_object`

### flouse/multi-ai-search — descartar

- Código: 4 arquivos, 12 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Catálogo estático de buscadores com templates de URL e placeholder {query} — `script.js` · `ALL_ENGINES`
✓ Persistência das escolhas do usuário em localStorage — `script.js` · `savePreferences`
✓ Carrega preferências salvas validando IDs contra o catálogo — `script.js` · `loadPreferences`
✓ Renderiza checkboxes agrupados por categoria com fieldset/legend — `script.js` · `renderEngineChoices`
✓ Monta URLs substituindo {query} pelo texto codificado — `script.js` · `getSelectedEngineUrls`
✓ Abre cada aba com window.open escalonado por setTimeout, tratando bloqueio de pop-up — `script.js` · `openSelectedTabs`
✓ Mudança de checkbox salva a seleção atual lida do DOM — `script.js` · `handleCheckboxChange`

### followrabbit-ai/awesome-rabbit — descartar

- Código: 96 arquivos, 41 KB; linguagens: py 15 arq., ts 9 arq., sh 3 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Typer que roda SQL de assessment em escopos GCP (org/folder/project) e gera CSVs, manifest.json e relatório de economia — `assessment-cli/src/rabbit_assessment/cli.py` · `run_collection`
✓ CLI Node (commander) para backup/restauração de datasets BigQuery com dry-run e confirmação interativa — `bq-backup-and-restore/src/index.ts` · `BackupService`
✓ Teste de performance em Go contra API do BigQuery medindo latência p50/p95/p99 e sobrecarga via proxy, com pool round-robin de tokens OAuth2 — `bq-reverse-proxy/perftest/main.go` · `tokenPool`
✓ Script bash de leitura que diagnostica violações de VPC Service Controls e gera regras mínimas de ingress/egress — `vpc-sc-helper/rabbit-vpcsc-helper.sh` · `selectors`
✓ Motor de precificação próprio com resolução por localização, override via TOML e conversão de moeda — `assessment-cli/src/rabbit_assessment/pricing.py` · `resolve_pricing`
✗ Skill empacotada para agente (SKILL.md + openai.yaml) sobre scheduled queries de otimização de preço — `skills/optimize-bq-compute-pricing-model-scheduled-queries/SKILL.md` · `SKILL.md`
✗ Templates SQL parametrizados por projeto/localização para análise de desperdício de reserva e modelo de cobrança — `assessment-cli/src/rabbit_assessment/sql_templates/reservation_waste.sql` · `reservation_waste.sql`

### fooftilly/kokoro-extension — descartar

- Código: 250 arquivos, 109 KB; linguagens: js 47 arq., mjs 29 arq., py 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerencia sessões de síntese de voz com cache limitado, janela de retenção por frase, pins de download e fila serializada de inferência local — `audio-manager.js` · `AudioManager`
✓ Cliente HTTP para backend Kokoro-FastAPI com timeout via AbortController e classificação de falhas em network/http/malformed — `api-client.js` · `fetchWithTimeout`
✓ Exportação de áudio com limites rígidos e parser/validador de bytes MP3 (frames MPEG Layer III) e WAV PCM — `audio-export.js` · `looksLikeMp3`
✓ Service worker que sonda saúde do backend (/test, /health, /models) e sincroniza status da toolbar com coalescência de verificações — `background.js` · `probeFastApiToolbarStatus`
✓ Inferência TTS local no navegador via ONNX Runtime Web e MediaPipe WASM, com liberação de provedor por inatividade — `backend-disclosure.js` · `backendDisclosure`
✓ Pré-voo de capacidades do navegador (WebAssembly, WebGPU, SharedArrayBuffer) e métricas de latência de síntese — `benchmark-capabilities.js` · `inspectCapabilities`
✓ Bloqueio e integridade de dados de modelos baixados (revisão validada, lock de modelo) — `model-data-lock.js` · `withModelDataLock`
✗ Leitura de documentos (PDF/DOCX/EPUB) e processamento de texto com G2P em inglês e tokenização de fonemas — `text-processor.js` · `text-processor`

### frametric/wayfinder-connector — descartar

- Código: 3498 arquivos, 12 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Node expõe ferramentas de busca/perfil de caridades via SDK oficial — `servers/wayfinder-server.mjs` · `McpServer`
✓ Chave de API carregada de variável de ambiente ou arquivo com permissão 0600, recusando iniciar se inválida — `servers/wayfinder-server.mjs` · `loadKey`
✓ Transporte stdio do MCP — `servers/wayfinder-server.mjs` · `StdioServerTransport`
✓ Ferramenta de busca de caridades com limite, busca exata e mapeamento país→dataset — `servers/wayfinder-server.mjs` · `charity_search`
✓ Ferramenta de perfil por número de registro — `servers/wayfinder-server.mjs` · `charity_profile`
✓ Ferramenta de histórico financeiro — `servers/wayfinder-server.mjs` · `charity_financials`
✗ Apenas 1 arquivo .mjs em todo o repositório, sem licença; skills são só Markdown — `skills/charity-research/SKILL.md` · `SKILL`

### fullstorydev/fullstory-skills — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório de 29 arquivos com zero bytes de código em qualquer linguagem de programação; só Markdown, JSON de configuração e SVG — `README.md` · `não há símbolos de código no resumo`
✗ Skills são apenas documentos de instruções para ferramentas de análise do FullStory (comparações, análise de atrito, geração de ideias) — `skills/friction-analysis/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin para Claude, Antigravity e Cursor, com manifestos de marketplace, não como biblioteca ou serviço — `plugin.json` · `plugin.json`
✗ Não há implementação de embeddings, índice vetorial, busca híbrida, memória ou qualquer motor RAG — `skills/general-analysis/references/metrics.md` · `metrics.md`
✗ Configuração de MCP apenas aponta para o serviço externo do FullStory, sem servidor ou cliente MCP implementado — `mcp_config.json` · `mcp_config.json`
✗ Conteúdo é material de referência sobre dashboards, funis e jornadas de sessão de produto — `skills/general-analysis/references/funnels.md` · `funnels.md`

### garycourt/uri-js — descartar

- Código: 69 arquivos, 38 KB; linguagens: ts 12 arq., js 1 arq.; licença detectada: LICENSE: Copyright 2011 Gary Court. All rights reserved.  (modelo: BSD 2-Clause (copyright 2011, texto no LICENSE e no cabeçalho de src/uri.ts))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa parsing e normalização de URI/IRI conforme RFC 3986/3987, com registro extensível de esquemas — `src/uri.ts` · `parse`
✓ Constrói as expressões regulares completas para componentes de URI, incluindo IPv4/IPv6 e zona ID (RFC 6874) — `src/regexps-uri.ts` · `buildExps`
✓ Registro global de handlers por esquema, povoador em index — `src/uri.ts` · `SCHEMES`
✓ Handler do esquema http que normaliza porta padrão (80/443) e caminho vazio para '/' — `src/schemes/http.ts` · `handler`
✓ Handler mailto que decodifica destinatários, cabeçalhos subject/body e converte IDN via punycode — `src/schemes/mailto.ts` · `MailtoComponents`
✓ Handler urn:uuid que valida e normaliza o NSS do URN como UUID (RFC 4122) — `src/schemes/urn-uuid.ts` · `UUIDComponents`
✓ Funções auxiliares de percent-encoding/decoding usadas na normalização — `src/uri.ts` · `pctEncChar`
✓ Licença BSD de 2 cláusulas com aviso de copyright no cabeçalho do código — `src/uri.ts` · `URIComponents`

### geal/nom — descartar

- Código: 107 arquivos, 101 KB; linguagens: rs 42 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada direto ao tema memória/RAG. No máximo serviria como dependência genérica para parsear formatos (ex.: configs ou respostas de ferramentas), papel já coberto por crates de terceiros sem necessidade de garimpo.
- Já no plano: não

✓ Biblioteca de parser combinators com assinatura de parser genérica (input, output, erro) e tipos IResult/Err com estados Error, Incomplete e Failure — `src/lib.rs` · `IResult`
✓ Parser de bits que converte entrada byte-level em bit-level e converte erros de volta com ErrorConvert — `src/bits/mod.rs` · `bits`
✓ Combinador de escolha que testa parsers em sequência até um sucesso, com acumulação de erro via ErrorKind::Alt — `src/branch/mod.rs` · `alt`
✓ Parser que reconhece um padrão literal e trata Incomplete em modo streaming — `src/bytes/mod.rs` · `tag`
✓ Parser de predicado que retorna a maior fatia entre m e n itens — `src/bytes/mod.rs` · `take_while_m_n`
✓ Combinador opcional que retorna None em vez de propagar erro — `src/combinator/mod.rs` · `opt`
✓ Suporte a prioridade de operadores existe como crate separado nom-language — `nom-language/src/precedence/mod.rs` · `precedence`
✗ Crate tem fuzzing e testes de propriedade com regressions registradas, mas nada de embeddings, índice vetorial ou busca — `fuzz/fuzz_targets/fuzz_arithmetic.rs` · `fuzz_arithmetic`

### gemini-cli-extensions/security — descartar

- Código: 45 arquivos, 38 KB; linguagens: ts 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP que expõe ferramentas de auditoria (diff do git, contagem de linhas, localizar snippet) via stdio — `mcp-server/src/index.ts` · `McpServer`
✓ Escopo de auditoria obtido com git diff, usando --merge-base origin/HEAD quando é repositório GitHub — `mcp-server/src/filesystem.ts` · `getAuditScope`
✓ Filtragem de arquivos relevantes para auditoria por listas de pastas/extensões/arquivos ignorados — `mcp-server/src/constants.ts` · `IGNORED_FOLDERS`
✓ Parser de relatório de segurança em Markdown para structs tipados (vulnerabilidade, severidade, source/sink) — `mcp-server/src/parser.ts` · `parseMarkdownToDict`
✓ Execução de PoCs restrita a diretório seguro (.gemini_security/poc), com venv Python, go run e node conforme extensão — `mcp-server/src/poc.ts` · `runPoc`
✓ Base de conhecimento de vulnerabilidades carregada de arquivos Markdown por tipo saneado — `mcp-server/src/knowledge.ts` · `loadKnowledge`
✓ Localização de snippet em arquivo com verificação de path traversal via realpath antes de ler — `mcp-server/src/security.ts` · `findLineNumbers`
✓ Ferramenta que monta contexto e instruções para gerar PoC, incluindo arquivo-temp de teste de path traversal — `mcp-server/src/tools/poc_context.ts` · `getPocContext`

### geo-mena/distill — descartar

- Código: 236 arquivos, 90 KB; linguagens: tsx 9 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Componentes TSX são puro desenho SVG de diagramas (nós, arestas, beam search, árvore de debate), sem lógica de agentes ou memória — `plugins/distill-design/ui_kits/article/Graph.tsx` · `BeamSearchTree`
✓ Template de canvas de design com pan/zoom e estado persistido em arquivo JSON de UI, não RAG — `plugins/distill-design/templates/design-canvas.tsx` · `DesignCanvas`
✓ Painel de ajustes de UI (sliders, toggles) que se comunica via postMessage com janela pai — `plugins/distill-design/templates/tweaks-panel.tsx` · `useTweaks`
✓ Componentes de navegação/cabeçalho/rodapé de artigo científico — `plugins/distill-design/ui_kits/article/Chrome.tsx` · `ArticleHeader`
✓ Diagramas didáticos de redes neurais (FiLM) com heatmap interativo, só visual — `plugins/distill-design/ui_kits/article/Diagrams.tsx` · `FiLMScrubber`
✓ Distribuição como skill/plugin do Claude Code via symlink, não biblioteca — `scripts/install-claude.sh` · `SKILL_DIR`
✓ Script de sincronização de versão entre manifests, infra de release apenas — `scripts/bump-version.sh` · `bump`

### getklaim/cairo — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 6 arquivos e zero bytes de código em qualquer linguagem; a árvore só contém manifestos de plugin Claude e Markdown — `README.md` · `SKILL.md`
✗ Estrutura de plugin do Claude Code (marketplace), não biblioteca Rust nem serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único conteúdo funcional é uma skill de diagnóstico de precificação em Markdown puro — `skills/pricing-diagnose/SKILL.md` · `SKILL.md`
✗ Licença MIT declarada, mas sem código licenciável a aproveitar — `LICENSE` · `LICENSE`
✗ Categoria antiga MEMORIA_E_RAG não se sustenta: nenhum arquivo de embedding, índice vetorial ou busca — `PRIVACY.md` · `PRIVACY.md`

### getzep/zep — descartar

- Código: 1162 arquivos, 239 KB; linguagens: py 208 arq., ts 34 arq., go 7 arq., sh 3 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o motor de memória (Context Graph) não está no repositório; só SDKs de cliente e harnesses de avaliação que exigem a API em nuvem. No máximo serviria de referência conceitual para o F22, que já cobre RAG local com ONNX + sqlite-vec.
- Já no plano: F22 (22.1–22.8) cobre memória semântica local com embeddings ONNX, sqlite-vec e busca híbrida; itens 34.20 e 35.8 cobrem memória em camadas e contexto — não há mecanismo aqui que o plano não cubra

✓ Serviço de memória do ADK apenas busca um grafo via cliente Zep na nuvem, com grafo identificado por UUID resolvido pela aplicação; sem cliente, tudo é no-op — `integrations/adk/go/memory.go` · `NewMemoryService`
✓ Integração TS para ADK persiste turno e injeta Context Block via callbacks, falhando graciosamente (nunca lança) — é cola de SDK, não motor de memória — `integrations/adk/typescript/src/index.ts` · `createZepBeforeModelCallback`
✓ Integração Mastra só empacota processadores de entrada/saída e ferramentas de busca/lembrança sobre o ZepClient da nuvem — `integrations/mastra/typescript/src/index.ts` · `createZepProcessors`
✓ Middleware para Vercel AI SDK injeta Context Block como mensagem de sistema; também é camada fina sobre ZepClient remoto — `integrations/vercel-ai/typescript/src/index.ts` · `createZepMiddleware`
✓ O agente do benchmark requer ZEP_API_KEY e roda contra o serviço Zep em nuvem, não contra código local do repositório — `benchmarks/agent-skills/enterpriseops-gym/src/eog/run.py` · `_require_zep_environment`
✓ Agente do benchmark tau3-appworld é um loop de Responses API com skills compiladas e redactor, consumindo memory_provider externo — nada de implementação de memória aqui — `benchmarks/agent-skills/tau3-appworld/agent.py` · `ZepResponsesAgent`
✗ A maior parte do volume do repositório são resultados de experimentos e fixtures JSON de benchmarks, não código reutilizável — `benchmarks/locomo/experiments/experiment_20251203_171523/run_1_results.json` · `run_1_results`

### ggml-org/ggml — descartar

- Código: 2618 arquivos, 141 KB; linguagens: cpp 291 arq., h 241 arq., c 105 arq., hpp 87 arq., sh 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é o motor de inferência em C/C++ que já fica sob provedores como llama.cpp/Ollama (F28A); o zylos consome o servidor, não precisa da biblioteca de tensores.
- Já no plano: não

✓ Biblioteca de tensores com alocador de blocos livres para grafos de computação — `src/ggml-alloc.c` · `ggml_dyn_tallocr_alloc`
✓ Interface de backend com buffers e cópia de tensores (nada de embeddings ou indexação) — `src/ggml-backend-impl.h` · `ggml_backend_buffer_i`
✓ Registro de backends carregados dinamicamente (CPU, CUDA, Metal, Vulkan etc.) — `src/ggml-backend-reg.cpp` · `ggml_backend_registry`
✓ Carregamento dinâmico de bibliotecas de backend por plataforma — `src/ggml-backend-dl.cpp` · `dl_load_library`
✓ Backend dedicado ao DSP Hexagon da Qualcomm (HAP/VTCM/PMU), hardware específico — `src/ggml-hexagon/htp/main.c` · `htp_iface_open`
✓ CI roda ctest e exemplos de modelos (GPT-2, SAM, YOLO), sem nada de RAG — `ci/run.sh` · `gg_run_ctest_release`
✓ Backend reg com score e init via símbolos exportados da biblioteca dinâmica — `src/ggml-backend-reg.cpp` · `load_backend`

### gimli-rs/gimli — descartar

- Código: 96 arquivos, 133 KB; linguagens: rs 57 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT/Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: Nada diretamente: o zylos não consome binários nativos nem precisa decodificar DWARF; seu RAG, memória e diagnóstico operam sobre texto, SQL e rastros próprios. No máximo serviria para simbolizar stack traces de pânico, cenário que o plano não considera.
- Já no plano: não

✓ Implementa os índices de split DWARF (DWP), parseando .debug_cu_index e .debug_tu_index com busca por hash — `src/read/index.rs` · `DebugCuIndex`
✓ Tipos de entrada por seção DWARF (abbrev, info, line, loclists etc.) com offsets fortemente tipados — `src/read/mod.rs` · `DebugInfo`
✓ Escrita de DWARF construída em memória com conversão de leitura para escrita (Dwarf::convert) — `src/write/mod.rs` · `DwarfUnit`
✓ Hash DJB com case folding conforme DWARF 5 para índices de nomes — `src/case_fold.rs` · `case_folding_djb_hash`
✓ Gerador que baixa CaseFolding.txt do Unicode e produz a tabela estática de folding — `crates/case-fold-gen/src/main.rs` · `CASE_FOLD_DATA`
✓ Alvos de fuzzing dedicados para as seções DWARF principais — `fuzz/fuzz_targets/debug_info.rs` · `debug_info`
✗ Biblioteca no_std para ler e escrever o formato de depuração DWARF, com features opcionais read/write/read-core — `src/lib.rs` · `Dwarf`

### google/sanitizers — descartar

- Código: 87 arquivos, 598 KB; linguagens: sh 6 arq., cc 3 arq., cpp 1 arq., go 1 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop que clama workers de buildbot com locks em GCS e reinicia a instância quando ociosa — `buildbot/start_script.sh` · `claim_worker`
✓ Dashboard em Go que consulta a API JSON do buildbot do lab.llvm.org e faz merge de status em cache — `dashboard/dashboard.go` · `GetStatusFromJson`
✓ Ferramenta C++ que usa ptrace (PTRACE_PEEKMTETAGS) para extrair tags MTE de todos os processos em /proc — `hwaddress-sanitizer/dumptags.cc` · `dump_pid_tags`
✓ Ferramenta C++ que lê /proc/pid/pagemap e /proc/kpageflags para medir RSS das páginas de shadow do HWASan — `hwaddress-sanitizer/scan.cc` · `scan_pagemap`
✓ Script que roda um binário dentro de QEMU com Intel LAM habilitado, via SSH numa imagem Debian gerada por debootstrap — `hwaddress-sanitizer/run_in_qemu_with_lam.sh` · `boot_qemu`
✗ Scripts de provisionamento de instância GCE para workers do buildbot de sanitizers do LLVM (instala cuttlefish, ccache, systemd worker) — `buildbot/install_deps.sh` · `install_deps`
✗ Pasta android/ é só um app de demo Kotlin com APKs pré-compilados para testar GWP-ASan/HWASan/MTE no Android — `android/app/src/main/cpp/native-lib.cpp` · `MainActivity`

### google/wycheproof — descartar

- Código: 505 arquivos, 42 KB; linguagens: go 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Publica os vetores de teste como filesystem embutido em Go via embed.FS, para consumo por código Go downstream — `testvectors.go` · `TestVectors`
✓ CLI com subcomandos fmt/lint/add/update/replace/scaffold para manipular arquivos de vetores — `tools/vectorgen/main.go` · `handlers`
✓ Função Add insere grupos de teste em arquivos JSON de vetores, valida contra schema e escreve atomicamente (candidato rejeitado vai para .rej) — `vectorgen/add.go` · `Add`
✓ Lint valida cada vetor contra o schema declarado e invariantes estruturais (tcId único, numberOfTests correto) — `vectorgen/lint.go` · `Lint`
✓ Formatador canônico que preserva ordem de chaves e só normaliza whitespace — `vectorgen/format.go` · `FormatBytes`
✓ Tipo de objeto JSON ordenado que faz round-trip preservando a ordem dos membros — `vectorgen/ordered.go` · `OrderedObject`
✓ Substituição de um grupo de testes com renumeração completa dos tcIds — `vectorgen/replace.go` · `Replace`
✓ Vasta coleção de vetores de teste para primitives criptográficas (ECDSA, ECDH, AES-GCM, HPKE, ML-KEM/ML-DSA) — `testvectors_v1/ecdsa_secp256r1_sha256_test.json` · `tcId`

### google/zerocopy — descartar

- Código: 4127 arquivos, 427 KB; linguagens: rs 186 arq., py 32 arq., sh 27 arq.; licença detectada: sem arquivo de licença (modelo: BSD-2-Clause OU Apache-2.0 OU MIT (triple license; sem arquivo único de licença, mas LICENSE-APACHE/LICENSE-BSD/LICENSE-MIT presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece traits deriváveis para conversão custo-zero entre bytes e tipos: TryFromBytes, FromBytes, IntoBytes, KnownLayout — `zerocopy/src/lib.rs` · `TryFromBytes`
✓ Expõe macros de transmutação condicional com checagens de tamanho e alinhamento em tempo de compilação — `zerocopy/src/lib.rs` · `try_transmute`
✓ Implementa abstrações de ponteiros com invariantes de aliasing e projeções de cast (Project, Cast, CastUnsized) — `zerocopy/src/pointer/mod.rs` · `Project`
✓ Usa prova formal e testes simbólicos via Kani em funções utilitárias internas — `zerocopy/src/util/mod.rs` · `padding_needed_for`
✓ Roda suíte de UI tests multi-toolchain (msrv/stable/nightly) com ferramenta interna baseada em ui_test — `tools/ui-runner/src/main.rs` · `run_tests_generic`
✓ Possui wrapper de Cargo que resolve versões de toolchain pinadas por nome (msrv/stable/nightly) — `tools/cargo-zerocopy/src/main.rs` · `Versions`
✗ Contém apenas fixtures, relatórios e pacotes congelados de um programa de avaliação de código unsafe, sem nada de RAG — `evals/unsafe-rust/runs/2026-07-30-exploratory-pilot/manifest.md` · `manifest.md`

### googlecloudplatform/microservices-demo — descartar

- Código: 364 arquivos, 41 KB; linguagens: go 24 arq., py 13 arq., sh 12 arq., cs 8 arq., js 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço de checkout gRPC orquestra carrinho, câmbio, frete e pagamento via PlaceOrder — `src/checkoutservice/main.go` · `PlaceOrder`
✓ Serviço de câmbio em Node converte moedas a partir de JSON estático do Banco Central Europeu — `src/currencyservice/server.js` · `convert`
✓ Frontend Go com rotas mux e handler de chat do assistente (/bot) — `src/frontend/main.go` · `chatBotHandler`
✓ Servidor de pagamentos Node registra serviço gRPC PaymentService com handler Charge — `src/paymentservice/server.js` · `HipsterShopServer`
✓ Catálogo de produtos em Go com mutex de catálogo e recarga via sinal SIGUSR1 — `src/productcatalogservice/server.go` · `loadCatalog`
✓ Serviço de frete mockado gera cotação por contagem de itens e ID de rastreio — `src/shippingservice/main.go` · `GetQuote`
✓ Instrumentação OpenTelemetry via otelgrpc/otelhttp espalhada pelos serviços — `src/checkoutservice/main.go` · `initTracing`
✗ Componente kustomize do 'shopping assistant' apenas com scripts de deploy AlloyDB e YAML — `kustomize/components/shopping-assistant/kustomization.yaml` · `kustomization`

### grodowski/undercover-claude — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório é apenas documentação/markdown, 0 KB de código e nenhuma linguagem de programação detectada — `README.md` · `nenhum (arquivo sem código)`
✗ Skill definida só em markdown, no formato de plugin do Claude Code — `skills/coverage/SKILL.md` · `nenhum (arquivo sem código)`
✗ Não há Cargo.toml, .rs nem qualquer fonte compilável na árvore — `.claude-plugin/plugin.json` · `nenhum (arquivo sem código)`
✗ Nenhuma função, struct ou mecanismo executável existente para avaliar — `skills/coverage/references/ci.md` · `nenhum (arquivo sem código)`
✗ Conteúdo é material de referência textual sobre cobertura/CI, não implementação — `skills/coverage/references/pr-feedback.md` · `nenhum (arquivo sem código)`
✗ Categoria antiga MEMORIA_E_RAG não se sustenta: não há RAG, memória ou indexação em código — `skills/coverage/references/setup.md` · `nenhum (arquivo sem código)`

### eugeniughelbur/obsidian — indisponível

repositório inexistente ou privado

### galled-aluminumhydroxide356/contextium — indisponível

repositório inexistente ou privado

### gd4ai/obsidian-llm-wiki — indisponível

clone falhou: fatal: unable to access 'https://github.com/gd4ai/obsidian-llm-wiki.git/': Recv failure: Connection was reset

### github/spec-kit — indisponível

clone falhou: fatal: unable to access 'https://github.com/github/spec-kit.git/': Could not resolve host: github.com

### gkamradt/llmtest_needleinahaystack — indisponível

clone falhou: fatal: unable to access 'https://github.com/gkamradt/llmtest_needleinahaystack.git/': Could not resolve host: github.com

### google/atheris — indisponível

clone falhou: fatal: unable to access 'https://github.com/google/atheris.git/': Could not resolve host: github.com

### google/eng-practices — indisponível

clone falhou: fatal: unable to access 'https://github.com/google/eng-practices.git/': Could not resolve host: github.com
