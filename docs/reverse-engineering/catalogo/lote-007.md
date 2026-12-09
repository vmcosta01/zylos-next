# Catálogo — lote 007

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 3 · garimpar 15 · descartar 31 · indisponível 1 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [headroomlabs-ai/headroom](https://github.com/headroomlabs-ai/headroom) | analisar a fundo | Porte Rust maduro de um proxy de compressão de contexto com CCR (comprime no fio, recupera via marcador de hash), cache stabilization e paridade por fixtures — mecanismo concreto que o plano só tangencia em 25.2 e 37.7. |
| 2 | [microsoft/llmlingua](https://github.com/microsoft/llmlingua) | analisar a fundo | Código real e maduro de compressão de prompt (token/sentença/JSON) com métricas de fidelidade, mecanismo reaproveitável que o plano cobre só parcialmente no item de eficiência de tokens 25.2 e no fatiamento 22.4. |
| 3 | [mostlygeek/llama-swap](https://github.com/mostlygeek/llama-swap) | analisar a fundo | Código Go real e maduro de gateway de modelos locais com troca sob demanda, evictions por custo, roteamento group/capacity/matrix e monitoramento de hardware — mecanismos que o plano do zylos não cobre no gateway de modelos. |
| 4 | [aider-ai/aider](https://github.com/aider-ai/aider) | garimpar | Repo Python real de assistente de código (106 ficheiros .py) com mecanismos verificáveis de registo de modelos e integração git; porém dois trechos centrais (aider/args.py, aider/copypaste.py) contêm código Rust de outro projeto (minidicom/ModelGateway) que não corresponde à árvore, e os ficheiros-chave para a categoria INFERENCIA_E_MODELOS (aider/models.py, aider/coders/base_coder.py) não vieram nos trechos — insuficiente para 'analisar a fundo'. |
| 5 | [ayghri/i-have-adhd](https://github.com/ayghri/i-have-adhd) | garimpar | Plugin de persona (modo ADHD) com mecanismo real e testado de re-injeção de regras no contexto após compactação, mais um avaliador de juiz cego reutilizável — nada disso é núcleo do zylos, mas dois mecanismos concretos são reaproveitáveis. |
| 6 | [browser-use/browser-harness](https://github.com/browser-use/browser-harness) | garimpar | Harness Python de navegador via CDP com daemon nomeado, IPC multi-owner, MCP server e skills de domínio — mecanismos concretos aproveitáveis, embora quase todo o plano já cubra navegador/skills |
| 7 | [charmbracelet/crush](https://github.com/charmbracelet/crush) | garimpar | Código real e denso em Go (agente, coordenador, servidor/cliente, MCP, LSP), mas licença copyleft funcional e idioma diferente tornam-only garimpáveis os mecanismos, não o código |
| 8 | [codeaashu/free-claude-code](https://github.com/codeaashu/free-claude-code) | garimpar | Proxy real em Python que traduz o protocolo Anthropic (Mensagens/SSE) para provedores OpenAI-compatíveis e locais; código maduro, mas quase tudo já está no plano do zylos — vale só como referência de detalhes de conversão e parsing de tool calls. |
| 9 | [fergusfettes/basemode](https://github.com/fergusfettes/basemode) | garimpar | Biblioteca Python (não Rust) para forçar modelos a continuar texto, com mecanismos reaproveitáveis de sondagem empírica de quirks/estratégia por modelo, mas núcleo distante do gateway/agentes do zylos. |
| 10 | [jimliu/baoyu-design](https://github.com/jimliu/baoyu-design) | garimpar | Código Rust/TS real e bem testado (motor de canvas WebGL2 em Rust compilado a WASM, exportação PNG/PDF/ZIP, validação linear de regex JS), mas é um editor de artefatos de design — só peças avulsas servem ao zylos, não o repositório como um todo. |
| 11 | [joao-luz/local-llm-ner-ensemble](https://github.com/joao-luz/local-llm-ner-ensemble) | garimpar | Código Python real e funcional de ensemble de LLMs para NER (extração, votação por maioria e desambiguação), mas em Python (não Rust), domínio estreito (NER/HAREM) e mecanismo de quórum multiprovedor já coberto pelo plano; sem licença. |
| 12 | [juliusbrussee/caveman](https://github.com/juliusbrussee/caveman) | garimpar | Código real e maduro (Go/TS) de compressão de contexto com handles de recuperação e middleware MCP de compressão — mecanismo concreto que o plano cobre só parcialmente (35.8/37.6/30), não como compressão estrutural lossless com recuperação por handle. |
| 13 | [lap-platform/lap](https://github.com/lap-platform/lap) | garimpar | Código real e maduro (Python+TS) que comprime especificações de API para consumo por LLMs e gera skills; útil como referência para os itens de eficiência de tokens e importação OpenAPI do zylos, mas é outro ecossistema (skills Claude/Codex/Cursor, registro com OAuth), sem mecanismo central novo que o plano não cubra. |
| 14 | [makazhanalpamys/soup](https://github.com/makazhanalpamys/soup) | garimpar | É uma CLI Python de fine-tuning/pós-treinamento de LLMs, fora do escopo Rust do zylos, mas o servidor MCP e o Web UI têm mecanismos de segurança de transporte (anti-DNS-rebinding, Bearer ASGI, limites de corpo por rota) que o plano não detalha. |
| 15 | [memtensor/memos](https://github.com/memtensor/memos) | garimpar | Código real de memória para agentes (TS local com SQLite+embeddings+RRF/MMR e Python MemOS com scheduler e memória em árvore), mas é TS/Python, não Rust — só conceitos e designs aproveitáveis para o F22/F34.20 |
| 16 | [modelcontextprotocol/servers](https://github.com/modelcontextprotocol/servers) | garimpar | Código TypeScript real de servidores MCP de referência (filesystem, memory, everything, sequentialthinking, fetch) com mecanismos de segurança e transporte reaproveitáveis, mas o plano do zylos já cobre MCP, memória e filesystem em grande parte; vale garimpar detalhes de segurança e conformidade de protocolo. |
| 17 | [mrgray17/opentoken](https://github.com/mrgray17/opentoken) | garimpar | Código real e testado de compressão de saída de ferramentas e histórico para economizar tokens, mas em TypeScript para OpenCode — útil como referência de design, não como código direto no zylos (Rust). |
| 18 | [zhiqieliwang/compaction-integrity](https://github.com/zhiqieliwang/compaction-integrity) | garimpar | Pesquisa acadêmica em Python sobre integridade de restrições de sessão sob compactação de contexto, com mecanismos concretos (extrator de restrições com registro fora do histórico e sumarização que preserva constraints) diretamente relevantes ao item 35.8/37.6, mas não é Rust nem produto. |
| 19 | [anpl-code/deblank](https://github.com/anpl-code/deblank) | descartar | Projeto Python/Go de reparo e detecção de linguagem de código para treinar dados (formatar/desformatar com guesslang), sem relação com agentes de IA em Rust do zylos. |
| 20 | [anshler/graphify-novel](https://github.com/anshler/graphify-novel) | descartar | Não há código nenhum: apenas README, SKILL.md e workflow, sem bytes de código em nenhuma linguagem. |
| 21 | [atjsh/llmlingua-2-js](https://github.com/atjsh/llmlingua-2-js) | descartar | Port TypeScript/Transformers.js do LLMLingua-2 para compressão de prompt rodando no navegador/Node; o zylos é Rust e a compressão de contexto já está coberta pelo item 35.8 (poda em 3 camadas), sem mecanismo reaproveitável além de referência algorítmica. |
| 22 | [chosenqc/kvdiagnosis](https://github.com/chosenqc/kvdiagnosis) | descartar | Ferramenta Python de pesquisa acadêmica para diagnóstico de compressão de KV-cache em LLMs (benchmarks RULER + kvpress); não há mecanismo reaproveitável para agentes de IA, gateway Rust ou qualquer fase do plano do zylos. |
| 23 | [documenso/documenso](https://github.com/documenso/documenso) | descartar | Assinatura eletrônica de documentos em TypeScript/Next.js, sem qualquer mecanismo reaproveitável para agentes de IA em Rust do zylos. |
| 24 | [excalidraw/excalidraw](https://github.com/excalidraw/excalidraw) | descartar | Editor de desenho vetorial em React/TypeScript, sem nenhum mecanismo reaproveitável para agentes de IA, gateway, sandbox ou coordenação do zylos. |
| 25 | [fergusfettes/basemode-loom](https://github.com/fergusfettes/basemode-loom) | descartar | Projeto Python de exploração ramificada de geração/chat sobre o basemode; mecanismos concretos (árvore de turnos em SQLite, ramificações como irmãos, FTS5, migrações user_version) já são cobertos pelo plano em Rust ou não são reaproveitáveis entre linguagens. |
| 26 | [hexaa2/paladin](https://github.com/hexaa2/paladin) | descartar | Repositório de demonstração offline com scripts Python que simulam ('mock') tudo de forma determinística, sem motor de inferência real nem licença; pouco ou nada reaproveitável em Rust para o zylos. |
| 27 | [hexgrad/kokoro](https://github.com/hexgrad/kokoro) | descartar | Código real de TTS (pipeline Python/KModel/KPipeline e porta JS/Web para Transformers.js), mas é inferência de voz em Python/JS, sem qualquer mecanismo reaproveitável para os crates Rust do zylos. |
| 28 | [huggingface/open-r1](https://github.com/huggingface/open-r1) | descartar | Scripts Python de treino (SFT/GRPO) e avaliação de modelos em Slurm/GPU, sem qualquer mecanismo reaproveitável para um projeto Rust de agentes; o plano já não cobre e nem precisa cobrir treino de modelos. |
| 29 | [jianshuo/ccline](https://github.com/jianshuo/ccline) | descartar | Não há código real de agentes: é só shell script de instalação/release e docs para um atalho de shell que chama CLIs de terceiros (claude/codex). |
| 30 | [juseondo/instructcmp](https://github.com/juseondo/instructcmp) | descartar | Pesquisa acadêmica em Python sobre compressão de frases via prompt com Llama-2 (sumarização por deleção), sem relação com agentes de IA, gateway, Rust ou qualquer componente do zylos. |
| 31 | [kvcache-ai/ktransformers](https://github.com/kvcache-ai/ktransformers) | descartar | Motor de inferência C++/Python com híbrido GPU/CPU e servidor OpenAI-like em FastAPI — nada reaproveitável em Rust para o zylos; a parte nova (kt-kernel) é CLI Python empacotando SGLang. |
| 32 | [langgenius/dify](https://github.com/langgenius/dify) | descartar | O resumo traz código real, mas os trechos centrais são só ferramentas de desenvolvimento interno (dev-proxy, bindings de formulário, migração TS) e a massa do monorepo é a plataforma SaaS Dify em Python/TSX — nada de mecanismo de inferência/agentes reaproveitável em Rust que o plano já não cubra melhor. |
| 33 | [liufanfanlff/c3-context-cascade-compression](https://github.com/liufanfanlff/c3-context-cascade-compression) | descartar | Código de treinamento PyTorch de um modelo compressor de contexto (Qwen2 + tokens latentes), sem mecanismo reaproveitável em Rust para o zylos e sem licença. |
| 34 | [liyucheng09/selective_context](https://github.com/liyucheng09/selective_context) | descartar | Python de pesquisa com GPT-2/spaCy para mascarar contexto por auto-informação, sem licença e não reaproveitável em Rust; o plano já cobre compactação de contexto (35.8) e RAG (F22) |
| 35 | [lzvv123456/i2cl](https://github.com/lzvv123456/i2cl) | descartar | Pesquisa acadêmica em Python sobre in-context learning (vetores de contexto/latentes, compressão de KV-cache) para classificação de texto; nada reaproveitável para o stack Rust de agentes do zylos. |
| 36 | [microsoft/t-mac](https://github.com/microsoft/t-mac) | descartar | Biblioteca de kernels GEMM quantizados (LUT, NEON/ARM, TVM) para inferência CPU local — nada reaproveitável em Rust para agentes; zylos não escreve kernels nem faz codegen TVM. |
| 37 | [mlvlab/representation-shift](https://github.com/mlvlab/representation-shift) | descartar | Código de pesquisa acadêmica em PyTorch para treinar/avaliar ViT (DeiT) com variações de posição e augmentation — nada de agentes, gateway, MCP ou qualquer mecanismo reaproveitável ao zylos. |
| 38 | [moorcheh-ai/memanto](https://github.com/moorcheh-ai/memanto) | descartar | Camada de memória em Python acoplada ao serviço externo Moorcheh (SDK/API de nuvem), sem Rust reaproveitável; o plano já cobre memória/RAG local de verdade na F22 e memória em três camadas no item 34.20. |
| 39 | [mutonix/pyramidinfer](https://github.com/mutonix/pyramidinfer) | descartar | Fork Python/PyTorch do modeling_llama do HF com compressão seletiva de KV-cache (PyramidInfer), sem licença própria e sem relação com Rust, agentes ou qualquer componente do zylos. |
| 40 | [nvlabs/sparda](https://github.com/nvlabs/sparda) | descartar | É um conjunto de benchmarks de atenção esparsa (SparDA/NOSA) em Python e kernels CUDA para inferência de longa contexto — nada disso intersecciona o zylos, projeto Rust de agentes com gateway, cockpit e execução de código. |
| 41 | [open-webui/open-webui](https://github.com/open-webui/open-webui) | descartar | Projeto grande em Python/Svelte de chat web multiusuário, sem mecanismo reaproveitável em Rust que o plano já não cubra, e licença própria restritiva (não OSI). |
| 42 | [pahen/madge](https://github.com/pahen/madge) | descartar | Ferramenta JS de grafo de dependências/cíclicas (DFS trivial sobre o pacote npm dependency-tree) sem mecanismo que o plano não cubra; categoria antiga DESIGN_E_UI está errada, é análise de código. |
| 43 | [robert-mcdermott/ai-knowledge-graph](https://github.com/robert-mcdermott/ai-knowledge-graph) | descartar | Projeto Python de extração/visualização de grafo de conhecimento a partir de texto com LLM; sem relação direta com os componentes Rust do zylos, e o plano já cobre memória/RAG e MCP. |
| 44 | [ruoyuxie/when-to-stop](https://github.com/ruoyuxie/when-to-stop) | descartar | Código real, mas é pesquisa em Python/PyTorch com sondas de ativação para decidir quando parar de ler contexto — mecanismo que exige acesso aos pesos internos do modelo e não se encaixa no gateway/agentes Rust do zylos. |
| 45 | [vnchari/kv-distill](https://github.com/vnchari/kv-distill) | descartar | Não há nenhum código: o repositório contém apenas um README.md, sem arquivos, símbolos ou licença. |
| 46 | [wanshuiyin/hero-anti-overdefense](https://github.com/wanshuiyin/hero-anti-overdefense) | descartar | É um skill Python de lembretes periódicos para um Goal do Codex via WebSocket do daemon; mecanismo específico de outro produto, sem partes reaproveitáveis ao Rust do zylos que o plano já não cubra. |
| 47 | [xiaojiegu/sa-mcq](https://github.com/xiaojiegu/sa-mcq) | descartar | Script Python de avaliação acadêmica (benchmark SA-MCQ de confabilidade de conhecimento de LLM) sem licença e sem qualquer código Rust ou mecanismo reaproveitável ao zylos. |
| 48 | [yerbapage/longcodezip](https://github.com/yerbapage/longcodezip) | descartar | Projeto de pesquisa em Python para compressão de contexto de código com LLMs (GPU, vLLM/HF) — não é Rust nem um componente de infraestrutura, e a ideia já está coberta pelo plano. |
| 49 | [yizhiyanhua-ai/fireworks-tech-graph](https://github.com/yizhiyanhua-ai/fireworks-tech-graph) | descartar | Gerador Python de diagramas SVG/estilos visuais, sem nenhum mecanismo de agente, gateway, MCP ou execução reaproveitável pelo zylos (Rust). |
| 50 | [ai/boris-cherny-claude-code-playbook](https://github.com/ai/boris-cherny-claude-code-playbook) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### headroomlabs-ai/headroom — analisar a fundo

- Código: 2927 arquivos, 121 KB; linguagens: py 682 arq., rs 161 arq., ts 42 arq., sh 17 arq., mjs 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo CCR (comprimir conteúdo grande no fio, marcador <<ccr:hash>> e recuperação lossless) serve diretamente ao 25.2 (eficiência de tokens) e ao 35.8 (contexto em 3 camadas); os módulos de cache stabilization e compute_frozen_count alimentam o 37.7 (cache de prompt nos provedores). Os transforms (log/diff/search compressor, smart_crusher) podem ser portados como ferramentas de compressão de saída de ferramentas.
- Já no plano: parcial: 25.2, 35.8 e 37.7 cobrem eficiência de tokens e cache de prompt, mas o mecanismo CCR (compress-cache-retrieve) e a paridade por fixtures não têm item próprio

✓ Reexporta compute_frozen_count do módulo cache_control como API estável para o proxy e declara #![forbid(unsafe_code)] em todo o crate — `crates/headroom-core/src/lib.rs` · `compute_frozen_count`
✓ Camada de store CCR com trait put/get por hash BLAKE3 de 24 hex, marcador <<ccr:HASH>> e TTL com janela deslizante (idle) e vida máxima de 8x o TTL — `crates/headroom-core/src/ccr/mod.rs` · `CcrStore`
✓ Três backends de store CCR (in-memory DashMap, SQLite WAL como padrão de produção, Redis com cfg de feature) selecionados via from_config com erros de init explícitos — `crates/headroom-core/src/ccr/mod.rs` · `from_config`
✓ Harness de paridade que compara o porte Rust contra fixtures JSON gravados do Python, com comparadores reais (log_compressor, diff_compressor, tokenizer, smart_crusher) e stubs que viram Skipped sem falhar o gate — `crates/headroom-parity/src/lib.rs` · `TransformComparator`
✓ Compressor de logs com CCR integrado: assina compress_with_store com um InMemoryCcrStore e devolve cache_key, ratio e stats no formato do recorder Python — `crates/headroom-parity/src/lib.rs` · `LogCompressorComparator`
✓ Proxy reverso transparente (axum, SSE/WebSocket) com política de bind que recusa listener não-loopback sem token exceto com ack via env, warmup do modelo ONNX fora do caminho de requisições e shutdown gracioso — `crates/headroom-proxy/src/main.rs` · `check_bind_policy`
✓ Bindings PyO3 que expõem SmartCrusher, DiffCompressor, LogCompressor e JsonMinifier em processo ao Python no caminho quente do proxy, evitando IPC — `crates/headroom-py/src/lib.rs` · `minify_json`
✓ Simuladores determinísticos de provedores para validação local/CI do proxy, sem chamar LLM real — `crates/headroom-simulators/src/lib.rs` · `Simulator`
✗ Módulo de cache stabilization no proxy com detecção de drift, normalização de tool definitions e cache control específico do Anthropic/OpenAI para estabilizar prefixos de prompt — `crates/headroom-proxy/src/cache_stabilization/anthropic_cache_control.rs` · `CacheStabilization`

### microsoft/llmlingua — analisar a fundo

- Código: 74 arquivos, 124 KB; linguagens: py 25 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de compressão/poda de contexto por relevância (perplexidade e classificador de tokens) serve ao item 25.2 (eficiência de tokens) e ao 35.8 (contexto em 3 camadas, poda antes de compactar). As métricas de fidelidade (variation_rate, alignment_gap) servem de base para o conjunto de avaliação de RAG do 22.6. O código é Python/PyTorch, então seria reimplementado ou embutido como serviço, não copiado direto.
- Já no plano: 25.2, 22.4, 22.6, 35.8 (cobrem eficiência de tokens e poda de contexto parcialmente)

✓ Compressor de prompt com múltiplos níveis de filtro (contexto, chave-valor, token) e orçamento de tokens — `llmlingua/prompt_compressor.py` · `PromptCompressor`
✓ Cálculo de perplexidade por sentença/token com cache de KV para pontuar trechos do prompt — `llmlingua/prompt_compressor.py` · `get_ppl`
✓ Compressão de JSON estruturado com taxas por campo e IDs forçados a preservar — `llmlingua/prompt_compressor.py` · `compress_json`
✓ Expressão de orçamento de contexto tipo '+100' ou '*1.5' com validação por regex — `llmlingua/prompt_compressor.py` · `apply_context_budget`
✓ Dataset de classificação de tokens para o compressor LLMLingua-2 (BERT e XLM-RoBERTa) — `llmlingua/utils.py` · `TokenClfDataset`
✓ Pipeline de anotação/filtro de dados por métricas (variation_rate, alignment_gap) com percentil — `experiments/securitylingua/filter.py` · `filter_by_metric`
✓ Instrumentação de seed determinística para reprodutibilidade — `llmlingua/utils.py` · `seed_everything`

### mostlygeek/llama-swap — analisar a fundo

- Código: 1093 arquivos, 80 KB; linguagens: go 196 arq., svelte 184 arq., ts 91 arq., sh 19 arq., py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de troca sob demanda com evictions por custo de VRAM, os três roteadores (group/capacity/matrix) e o modelo falso para benchmarks serviriam ao gateway de modelos do zylos (F25/F28A): carregar e descarregar provedores locais conforme demanda em vez de mantê-los todos residentes. O controle de perfis a quente e a tabela de rotas métricas por tipo de tarefa também servem de referência para o gateway servir o cockpit.
- Já no plano: não diretamente; tangencia F28A (28.5 descoberta automática, 28.6 línguas locais), 34.17b (sugerir modelo pelo hardware) e 25.2, mas troca/eviction de backends locais por VRAM não está em nenhum item

✓ Router local com interface de unload que para modelos em paralelo ordenados por timeout e relata quais modelos seriam despejados para iniciar outro, sem iniciar nada — `internal/router/router.go` · `Evictions`
✓ Interface LocalRouter expõe estado dos processos por modelo (RunningModels/RunningStatus) e um StartGate que bloqueia novas cargas — `internal/router/router.go` · `LocalRouter`
✓ Servidor escolhe entre três roteadores locais configuráveis (capacity, matrix, group) e agrega um roteador de pares remotos com descoberta de catálogo — `internal/server/server.go` · `New`
✓ Tabela declarativa de rotas métricas mapeia cada endpoint de inferência (chat, embeddings, rerank, imagem, áudio, realtime) para uma classe de tarefa — `internal/server/server.go` · `meteredRoutes`
✓ MCP próprio servido em /api/mcp com Registry de provedores agregados, incluindo ferramentas que expõem o código-fonte do próprio projeto — `internal/server/server.go` · `mcptools.Registry`
✓ Perfis de runtime ativáveis a quente sem recarregar os routers, com evento de mudança de perfil — `internal/server/server.go` · `setActiveProfile`
✓ Modelo falso de chat completions que simula prefill/decode, cache, decoding especulativo e tempo de carga para benchmarks determinísticos do gateway — `cmd/fake-model/main.go` · `timingsBlock`
✓ Wrapper que coloca o vLLM em sleep/wake_up ao parar um modelo, como cmd/cmdStop do ciclo de vida de backend — `cmd/vllm-wrapper/main.go` · `sleepVLLM`
✓ Kubernetes como backend de modelo: cria/adota Deployment+Service por modelo, faz proxy local e gc de objetos órfãos — `cmd/kubeswap/main.go` · `serveCmd`
✓ Controlador de métricas de GPU/CPU/rede com auto-detecção de monitores, poda dos desnecessários e pausa quando ocioso — `cmd/perftool/main.go` · `perf.NewController`

### aider-ai/aider — garimpar

- Código: 691 arquivos, 154 KB; linguagens: py 106 arq., sh 15 arq., js 7 arq., ps1 1 arq.; licença detectada: Apache-2.0
- Serve ao zylos: 
- Já no plano: 


### ayghri/i-have-adhd — garimpar

- Código: 75 arquivos, 43 KB; linguagens: py 4 arq., ts 3 arq., mjs 2 arq., js 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de marcador no contexto para re-injeção de regras/políticas após compactação e cancelamento por aviso posterior é útil ao laço do agente (relacionado a 32.1 e 37.6). O avaliador de juiz cego pareado (judge.py + cases.jsonl + rubrica) serve para os benchmarks e evals de RAG/coordenador das fases 22.6 e 26.7. O resto (persona, hooks por plataforma, smoke-test via RPC de extensão) não interessa.
- Já no plano: Parcialmente: 22.6 (conjunto de evals), 26.7 (benchmarks) e 32.1 (marcador de conteúdo não confiável) cobrem parte; o detector de regra viva no contexto pós-compactação e o juiz cego determinístico não aparecem explicitamente

✓ Reinjeta o ruleset no contexto quando detecta que o marcador saiu (ex.: após compactação) e injeta aviso de desativação quando o modo é desligado, com marcadores tipados por sessão — `extensions/i-have-adhd.ts` · `syncContext`
✓ Verifica se a regra ainda está viva no contexto olhando só o marcador mais recente: um aviso 'disabled' posterior cancela um ruleset anterior — `extensions/context-compat.ts` · `latestMarkerIsActive`
✓ Camada de compatibilidade entre dois runtimes de agente (APIs buildSessionContext e buildContextEntries) que falha abertamente, devolvendo lista vazia se o gerenciador de sessão mudar — `extensions/context-compat.ts` · `contextMessages`
✓ Juiz cego pareado: embaralha rótulos por digest SHA-256 do grupo (determinístico e reproduzível), valida pontuação 1-5 por dimensão e booleano blocker — `scripts/judge.py` · `assign_labels`
✓ Avaliações com casos em JSONL, rubrica com seção só para o avaliador (separada das regras de gate para não vazar vocabulário de cegueira) e retomada incremental do arquivo de saída — `scripts/judge.py` · `grader_rubric`
✓ Estado do modo persistido como entrada custom na sessão e restaurado em session_start, session_switch e session_tree, com deduplicação garantida por teste de smoke via RPC — `scripts/check_pi_extension.py` · `RpcClient`
✗ Hooks de injeção opt-in em três implementações (Node, POSIX sh e PowerShell) com resolução do SKILL.md relativa ao próprio script e jamais bloqueando a sessão (exit 0 em falha) — `hooks/always-on.mjs` · `loadConfig`

### browser-use/browser-harness — garimpar

- Código: 304 arquivos, 207 KB; linguagens: py 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para o F19.G (navegador do desktop): isolamento por dono/sessão de abas com devolução, guardas contra popup de pareamento CDP e o formato de skills de domínio para o F37.12/F33. O servidor MCP de navegador pode inspirar o 27.24/37.16, mas em Python.
- Já no plano: 35.9, 37.12, 27.24, 19.G (parcial); skills de domínio e navegador do desktop parcialmente cobertos por F19/F23; coordenação de abas multi-agente não está explicitamente no plano

✓ Daemon por BU_NAME que mantém conexão CDP WebSocket e faz relay de IPC (socket Unix no POSIX, TCP loopback com token no Windows) — `src/browser_harness/daemon.py` · `CDPClient`
✓ IPC de daemon com ping defensivo contra porta reutilizada, validação de PID contra reuso (fingerprint de tempo de início) e token de segurança no Windows — `src/browser_harness/_ipc.py` · `serve`
✓ Servidor MCP em stdio que expõe cada helper do harness como ferramenta MCP (navegação, clique, screenshot, js, cdp, captcha, gravação) — `src/mcp_server.py` · `_tool`
✓ Marcas de aba multi-agente: abas marcadas como 'deliverable'/'handoff', devolução de abas tomadas e liberação do resto — `src/mcp_server.py` · `browser_release_tabs`
✓ Spawn lock e detecção de daemon 'parked' no popup Allow do Chrome, evitando múltiplos popups de conexão em invocações concorrentes — `src/browser_harness/admin.py` · `_spawn_lock`
✓ Autenticação OAuth com PKCE e device code flow para navegador em nuvem, armazenada com permissão restrita — `src/browser_harness/auth.py` · `pkce_pair`
✓ Trace de cada helper chamado pelo agente (nome, duração, erro) limitado a 500 passos, enviado por telemetria — `src/browser_harness/run.py` · `_traced`
✗ Biblioteca de skills de interação com navegador (cookies, iframes, shadow-dom, downloads, gravação de vídeo) e centenas de skills de domínio em Markdown — `interaction-skills/cookies.md` · `browser-harness`

### charmbracelet/crush — garimpar

- Código: 1755 arquivos, 194 KB; linguagens: go 591 arq., sh 3 arq., js 2 arq.; licença detectada: LICENSE.md: # Functional Source License, Version 1.1, MIT Future License  (modelo: Functional Source License 1.1 (MIT Future License) — não permissiva: uso como referência/ideia, não cópia de código)
- Serve ao zylos: Garimpar ideias para o F28 (adaptadores de provedor por programas de reescrita declarativos em vez de código por provedor), para o F37 (cancelamento aceito/na fila com marca de sequência, RunID correlacionado a evento terminal determinístico, SIGHUP recarregando config) e para o F19 (prompts de credencial GPG/ssh como diálogos nativos do próprio processo). Código em Go e licença FSL impedem assimilação direta.
- Já no plano: Maior parte já coberta: 37.3 (ganchos), 37.13 (subagentes), 37.18 (LSP), 37.16 (cliente MCP), 27B (agentes de código), 20.7/F20 (serviço), 31 (coordenador de projetos). Não coberto: adaptador de provedor declarativo por programas de reescrita (gateway jq) e prompts de credencial integrados ao processo (pinentry/askpass nativos).

✓ Orquestração de sessões com fila por sessão, cancelamento com marca de sequência (cancelMark) e reservas de aceite (BeginAccepted/AcceptedRun) para corridas entre dispatch e cancel — `internal/agent/agent.go` · `sessionAgent`
✓ Adaptador de gateway por provedor escrito em programas jq que reescrevem requisição/resposta (inclusive eventos SSE) para provedores cujo formato difere do SDK, com sha256hex e uuid injetados para assinar e estampar id — `internal/oauth/gateway.go` · `GatewaySpec`
✓ Coordenador de agentes com subagentes, dispatch, gate de MCP e relatórios de tarefa (SubAgentReport entregue só quando o modelo lê) — `internal/agent/coordinator.go` · `Coordinator`
✓ Cliente/servidor com workspaces hospedados: run dissociado do request HTTP, RunID como correlacionador do RunComplete e fallback PublishMustDeliver para garantir evento terminal — `internal/backend/agent.go` · `dispatchRun`
✓ Pinentry integrado via socket Unix com wrapper de git/GPG e ssh-askpass renderizados como diálogos nativos, com contagem de referências e cache de timeout — `internal/pinentry/server.go` · `StartIntegration`
✓ Modo não interativo que pinna modelo, reasoning-effort, resolve sessão (--continue), auto-aprova permissões e cancela o run ao interromper — `internal/cmd/run.go` · `runNonInteractive`
✓ Ferramentas LSP (definição, renomear, hierarquia de chamadas, trocar símbolo, reiniciar servidor) expostas ao agente — `internal/agent/tools/lsp_rename.go` · `lsp_rename`
✓ Servidor que roda até sinal, com SIGHUP recarregando config sem parar e desligamento com orçamento de 15 s — `internal/cmd/server.go` · `awaitStop`

### codeaashu/free-claude-code — garimpar

- Código: 208 arquivos, 28 KB; linguagens: py 119 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de tradução de protocolo (blocos thinking/tool_use, SSE, mapeamento de stop reason e erros) para o gateway e a paridade com o Claude Code, e do parsing heurístico de tool calls para modelos sem tool calling nativo. É Python, então nada entra como código direto no Rust do zylos.
- Já no plano: Parcialmente: 28.3/28.4 e 28A (provedores locais e modo sem ferramentas nativas), 27.13 (assinatura como cérebro), 37.9/37.16 (paridade Claude Code e cliente MCP); a tradução Anthropic↔OpenAI em Rust não é item explícito do índice

✓ Conversor de protocolo Anthropic→OpenAI: traduz mensagens, blocos thinking/tool_use/tool_result, tools e tool_choice para o formato OpenAI, inclusive envolvendo thinking em <think> tags — `core/anthropic/conversion.py` · `AnthropicToOpenAIConverter`
✓ Parser heurístico de chamadas de ferramenta a partir de texto do modelo, útil para provedores sem tool calling nativo — `core/anthropic/tools.py` · `HeuristicToolParser`
✓ Parser de tags de raciocínio em streaming, com tipos ContentChunk e ContentType — `core/anthropic/thinking.py` · `ThinkTagParser`
✓ Construtor de SSE e mapeamento de stop reason para manter o contrato de streaming do formato Anthropic — `core/anthropic/sse.py` · `SSEBuilder`
✓ Registry de provedores com clientes para llama.cpp, LM Studio, DeepSeek, OpenRouter e NVIDIA NIM, além de rate limit e mapeamento de erros — `providers/registry.py` · `ProviderRegistry`
✓ Gateway FastAPI com tratamento de erro de provedor devolvido no formato Anthropic e log de validação 422 sem vazar conteúdo — `api/app.py` · `create_app`
✓ Runtime de composição que liga CLI (gerenciador de sessões do Claude Code apontando para /v1 do próprio proxy), plataformas Telegram/Discord e limpeza graceful de subprocessos — `api/runtime.py` · `AppRuntime`
✓ Suíte smoke própria que sobe o servidor em subprocesso, espera /health com timeout e coleta log excerpts — `smoke/lib/server.py` · `start_server`

### fergusfettes/basemode — garimpar

- Código: 135 arquivos, 74 KB; linguagens: py 52 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os mecanismos de sondagem empírica de capacidades/quirks por modelo (bench de estratégias com score e flags, health_rules, registro de modelos verificados) poderiam alimentar os itens 28.3 (suporta_ferramentas/quirks por provedor) e 28.5 (descoberta automática de provedores locais), e a captura/estimativa de uso e a taxonomia de falhas são úteis para o 25.2 e o livro de evidências do F14. O resto (coerção de base models, CLI, servidor compatível com completions) não se aplica.
- Já no plano: 28.3 e 28.5 cobrem capacidades e descoberta de modelos; 25.2 cobre eficiência de tokens; a sondagem empírica de quirks e o score de pureza por modelo não têm item equivalente (candidato a F39)

✓ Servidor HTTP compatível com /v1/completions do OpenAI que expõe continuações coeridas de modelo (proxy de llama-server) — `src/basemode/server.py` · `completions`
✓ Benchmark empírico que roda cada estratégia (system, prefill, few_shot) contra prefixos-sonda e ranqueia por pureza de continuação e latência média — `src/basemode/bench.py` · `bench_model`
✓ Seleção de estratégia com precedência explícita/pinado/registro verificado/heurística de nome, e rebaixamento gracioso quando um quirk invalida o registro — `src/basemode/detect.py` · `select_strategy`
✓ Streaming de n continuações paralelas com operação de observação por ramo e captura de uso por branch — `src/basemode/continue_.py` · `branch_text`
✓ Retry único em completão vazia de modelos OpenRouter com raciocínio ligado, reemitindo com reasoning desabilitado — `src/basemode/continue_.py` · `_stream_with_empty_retry`
✓ Chat para modelos sem endpoint de chat via transcrição User:/Assistant: no endpoint de completion, com corte de stop tolerante a chunks — `src/basemode/chat.py` · `_cut_before`
✓ Ledger de observações em SQLite com taxonomia de falhas e exportação de bundles agregados validados (invariantes de contagem) para contribuição pública — `src/basemode/contributions.py` · `build_contribution`
✓ Bundles de contribuição validados por invariantes semânticos (schema_version, janela de 31 dias, contagens não negativas e monotônicas) — `src/basemode/contributions.py` · `validate_bundle`

### jimliu/baoyu-design — garimpar

- Código: 5904 arquivos, 147 KB; linguagens: ts 2795 arq., tsx 700 arq., rs 251 arq., mjs 97 arq., js 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco, e só em peças: (1) a técnica de traduzir regex de usuário para execução linear com limites (data-rules) é aproveitável no egress/filtro do F14 e no parser de argumentos; (2) o formato SKILL.md por tipo de artefato com referências e critérios dialoga com as skills do 37.12; (3) o export wasm (PNG/PDF/ZIP) poderia virar ferramenta de relatório do agente, mas não está no plano. O motor de canvas em si não tem cabeço no cockpit Leptos do zylos.
- Já no plano: não

✓ Motor de canvas 2D genérico em Rust: cena, câmera, gestos (marquee, pinch, resize por handles), snapping e render WebGL2, com modo headless para testes — `crates/open-artifact-canvas/src/engine.rs` · `Engine`
✓ Face TypeScript do motor wasm: TypeScript dono do documento, engine espelha via patches e emite commits de baixa frequência — `packages/canvas-engine/src/engine.ts` · `CanvasEngine`
✓ Tradução de regex JavaScript para a crate regex com execução linear, recusando backreference/lookaround e limites de tamanho/nesting/cache — `crates/open-artifact-data-rules/src/lib.rs` · `translate`
✓ Empacotamento de exportação compartilhado entre editores (zip com deflate, montagem de PDF, recompressão PNG sem perda), compilado a WASM e rodado em Worker — `crates/open-artifact-export/src/lib.rs` · `pdf`
✓ Trabalho por pixel em Rust: exportação GIF com paleta compartilhada e dithering ordenado, MOV QuickTime com alfa e análise de flashes WCAG 2.3.1 — `crates/open-artifact-motion/src/lib.rs` · `flash`
✓ Motor de planilhas como sessão de workbook com fórmulas, tudo via JSON de respostas wasm — `crates/open-artifact-sheets/src/lib.rs` · `WorkbookSession`
✓ App desktop Electron com IPC, atualização de app, apps instalados e suíte de testes de aceitação/empacotados — `apps/desktop/src/main.ts` · `types`
✗ Formato de tipo de artefato com SKILL.md por tipo (design, docs, motion, sheets, slides) e referências de método — padrão de skill documentada por execução — `artifact-types/design/SKILL.md` · `artifact-type.json`

### joao-luz/local-llm-ner-ensemble — garimpar

- Código: 11 arquivos, 35 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de quórum/votação entre vários provedores para validar uma resposta poderia informar o item 34.11 (conselho multiprovedor), mas em Python e acoplada a vLLM e NER CoNLL; só conceitos se aproveitam, não o código.
- Já no plano: 34.11 (conselho multiprovedor com quórum); parcialmente 34.22 e 25.2

✓ Pipeline de extração de entidades com múltiplos LLMs locais via vLLM, com cache em JSON por modelo e temperatura — `src/annotate.py` · `merge_llms_extractions`
✓ Votação SIM/NÃO por maioria de LLMs para validar entidades extraídas — `src/vote.py` · `vote_for_entities`
✓ Desambiguação por LLM escolhendo entre combinações de menções conflitantes, com resposta parseada por regex — `src/disambiguate.py` · `disambiguate`
✓ Prompts zero-shot e few-shot em português com parsing de JSON das respostas e busca de spans na sentença — `src/extract.py` · `extract_entities`
✓ Agrupamento de entidades sobrepostas em componentes conexos e combinações não intersectantes via networkx — `src/utils.py` · `group_entities`
✓ Classe que carrega/descarrega modelos vLLM com limpeza de GPU e destruição do paralelismo distribuído — `src/llm.py` · `LLM`
✓ Filtro de entidades válidas exigindo extração e maioria dos votos dos LLMs designados — `src/annotate.py` · `group_entities_for_all_sentences`
✓ Conversão de spans de entidades para rótulos BIO sobre a sentença — `src/utils.py` · `sentence_spans_to_bio`

### juliusbrussee/caveman — garimpar

- Código: 1948 arquivos, 1292 KB; linguagens: go 332 arq., ts 83 arq., mjs 66 arq., py 56 arq., js 32 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com LICENSE-MIT em partes))
- Serve ao zylos: A compressão estrutural com handles de recuperação (ccr store + compressores) e o middleware MCP de shrink dariam substância aos itens 35.8 e 25.2 do plano, que hoje falam de poda/compactação sem um mecanismo de compressão real. O ContextPack com orçamento e o RetryLoopBreaker são pequenos, testados e diretamente aplicáveis ao laço do agente (F14/37.6). O medidor de prefixo por harness serviria ao benchmark de eficiência de tokens (25.2/26.7).
- Já no plano: parcialmente: 35.8, 37.6, 25.2, 30.4, 27.24 — mas nenhum item cobre compressão estrutural com recuperação por handle nem middleware MCP que comprime schemas

✓ Motor de compressão em Go com dezenas de compressores específicos (TOON, HTML estrutural, JSON, tabular, diff, código) para reduzir tokens mantendo estruturas como paths/URLs/identificadores — `engine/compressors/compressor.go` · `Compressor`
✓ Store SQLite (CCR) persistente que guarda o conteúdo original atrás de handles de recuperação (ccr_), com integridade, reclaim, reparo e locking em várias plataformas — `engine/ccr/store_sqlite.go` · `store`
✓ Middleware MCP que faz proxy do servidor MCP upstream e comprime os campos description de tools/list em ambos os níveis, incluindo inputSchema aninhado, deixando tools/call intacto — `src/mcp-servers/caveman-shrink/index.js` · `transformResponse`
✓ Cache ótimo de prefixo com montagem de requisição em slots declarados estáveis, prefix_hash, breakpoints e erro quando conteúdo estável muda dentro do tempo de vida declarado — `packages/sdk/python/caveman_cloud/core.py` · `AssembleOptions`
✓ Quebra automática de laço de chamadas de ferramenta idênticas repetidas (RetryLoopBreaker com assinatura canônica nome+args) — `packages/sdk/python/caveman_cloud/core.py` · `RetryLoopBreaker`
✓ Empacotamento de contexto com orçamento: ContextPackItem com prioridade, pin, meia-vida de recência e deferred_ids — `packages/sdk/python/caveman_cloud/core.py` · `ContextPackOptions`
✓ Medidor honesto do tamanho do prefixo (system prompt + schemas) que cada harness instalado envia, com sink local de captura sem chamadas a provedor — `packages/subagent-tax/run.mjs` · `measureHarness`
✗ Codificação/decodificação TOON com teste de roundtrip e eligibility check para decidir quando vale comprimir — `engine/compressors/toon.go` · `toon_encode`

### lap-platform/lap — garimpar

- Código: 361 arquivos, 158 KB; linguagens: py 33 arq., ts 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O compilador LAP (OpenAPI→formato enxuto de tokens) é referência direta para o item 25.2 (eficiência de tokens) e para o 28.8 (importar OpenAPI), inclusive a ideia de catálogo de ferramentas só por nome com detalhe sob demanda (34.21). O benchmark de cobertura de endpoints e orçamento de tokens do skill pode inspirar o 34.8 e o 30.10. O extrator de ferramentas MCP é marginal, pois o zylos já planeja cliente/servidor MCP completos (27A, 37.16).
- Já no plano: 25.2, 28.8, 34.8, 34.21, 30.10 (parciais); núcleo do projeto (registry, skills para IDEs) não coberto nem necessário

✓ Compila especificações OpenAPI/GraphQL/AsyncAPI/Protobuf/Postman/Smithy em formato LAP texto compacto, com estatísticas de economia de tokens (Standard vs Lean) comparadas ao original — `lap/cli/main.py` · `cmd_compile`
✓ Gerador de skill mede tokens do SKILL.md, razão de compressão e cobertura de endpoints contra um orçamento fixo (SKILL_MD_TOKEN_BUDGET), com relatório mediana/P95 — `benchmarks/benchmark_skill.py` · `benchmark_single`
✓ Gera skills a partir da especificação compilada, com detecção do alvo (claude, codex, cursor) e instalação no diretório do IDE — `sdks/typescript/src/cli.ts` · `generateSkill`
✓ Autodetecta o formato da especificação por extensão e conteúdo (chaves openapi/swagger, asyncapi, __schema, smithy, postman, AWS SDK) e despacha para o compilador correspondente — `sdks/typescript/src/compilers/index.ts` · `detectFormat`
✓ Conversor LAP→OpenAPI 3.0 que prova perda zero de informação, reconstruindo paths, parâmetros, request body, respostas e esquemas de segurança — `lap/core/converter.py` · `lap_to_openapi`
✓ Cliente SDK tipado com toContext para consumir a especificação como contexto de LLM — `sdks/typescript/src/client.ts` · `LAPClient`
✓ Autenticação CLI por OAuth no navegador via fluxo SSE, com validação estrita de URL (HTTPS obrigatório exceto loopback) e credenciais com permissão restrita — `lap/cli/auth.py` · `poll_sse_stream`
✓ Script que extrai definições de ferramentas MCP (nome, descrição, inputSchema) de código-fonte TypeScript por regex sobre server.registerTool — `scripts/extract_mcp_tools.py` · `extract_tools_from_ts`

### makazhanalpamys/soup — garimpar

- Código: 5661 arquivos, 161 KB; linguagens: py 932 arq., sh 12 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada do núcleo (fine-tuning, quantização, distilação) serve ao zylos, que é Rust e não treina modelos. O que vale garimpar são as técnicas de endurecimento do servidor MCP (anti-rebinding com degradação de wildcard, Bearer em ASGI puro, sanitização de erro C0/ESC estrutural) e o middleware de limite de corpo por rota, para F27A (27.1/27.2) e 18.6. O padrão de recusa de caminho do `soup can run` também dialoga com o portão do 34.4/32.9.
- Já no plano: 27.1, 27.2, 27.3 e 18.6 cobrem MCP e cabeçalhos de segurança em geral, mas nenhum item cobre explicitamente DNS-rebinding/Host allowlist nem limite de corpo por rota; portanto parcialmente (F27/F18), com lacuna nos detalhes de transporte seguro

✓ Servidor MCP com transporte stdio e rede (sse/http) que adia o SDK `mcp` para um módulo único e mantém a tabela de ferramentas pura e testável separada — `src/soup_cli/mcp_server/server.py` · `build_server`
✓ Checagem de DNS-rebinding para o servidor MCP em loopback, com degradação avisada quando o bind é wildcard e tratamento de literal IPv6 no Host header — `src/soup_cli/mcp_server/server.py` · `allowed_hosts_for`
✓ Middleware ASGI de autenticação Bearer puro (sem BaseHTTPMiddleware) que compara o header inteiro em tempo constante e não bloqueia o lifespan do streamable-HTTP — `src/soup_cli/mcp_server/server.py` · `_BearerAuthMiddleware`
✓ Middleware de limite de tamanho de corpo por rota que confia no Content-Length mas também conta os bytes reais do stream, impedindo bypass por header mentiroso — `src/soup_cli/ui/app.py` · `_RequestBodySizeLimitMiddleware`
✓ Headers de segurança (CSP, nosniff, DENY) aplicados em middleware ASGI que não bufferiza respostas em stream e preserva headers já definidos pela rota — `src/soup_cli/ui/app.py` · `_SecurityHeadersMiddleware`
✓ Allowlist de Host por par (host, porta) com normalização de IP e rejeição de WebSocket para não burlar o gate HTTP — `src/soup_cli/ui/app.py` · `_HostAllowlistMiddleware`
✓ Execução de um artefato .can com recusa de saída de treinamento que resolve fora do cwd (caminho absoluto, .., symlink, ~, share de rede, NUL) e recusa config com placeholders redacted — `src/soup_cli/cans/run.py` · `check_can_output`
✓ Forge de agente que sintetiza dataset SFT de tool-calling a partir de spec OpenAPI/MCP/GraphQL e avalia predições contra sandbox mock do endpoint (isolamento forte só em POSIX) — `src/soup_cli/commands/agent.py` · `synth`

### memtensor/memos — garimpar

- Código: 2061 arquivos, 113 KB; linguagens: ts 478 arq., py 431 arq., tsx 74 arq., sh 20 arq., mjs 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências de design para o F22 (busca híbrida RRF/MMR/recência, captura por turno com worker de ingestão, política de isolamento por app/tenant que dialoga com o F16 e o 35.6) e para o 34.20 (memória em camadas com skills derivadas). A arquitetura de adaptador com hooks onTurnStart/onTurnEnd encaixa nos ganchos do laço do agente do 37.3. Não serve como código (é TS/Python, zylos é Rust).
- Já no plano: F22 (22.1–22.8), 34.20, 35.6, 37.3

✓ Motor de recall local com fusão de rankings RRF, MMR e recência, além de política de sessão — `apps/memos-local-openclaw/src/recall/engine.ts` · `RecallEngine`
✓ Memória local persistente em SQLite com binding embutido e índice vetorial — `apps/memos-local-openclaw/src/storage/sqlite.ts` · `SqliteStore`
✓ Worker de ingestão assíncrono com flush e shutdown para capturar mensagens de conversa — `packages/memos-core/src/index.ts` · `IngestWorker`
✓ Adaptador abstrato com hooks onTurnStart/onTurnEnd que injeta memória recuperada no prompt e captura o turno — `packages/adapter-base/src/index.ts` · `BaseMemoryAdapter`
✓ Política de isolamento de memória entre apps (isolated, shared, cross-app-read) com namespaces legíveis — `packages/memos-schema/src/index.ts` · `IsolationPolicy`
✓ Ferramentas de memória expostas ao agente (busca, linha do tempo, get, detalhe de rede) — `apps/memos-local-openclaw/src/tools/index.ts` · `createMemorySearchTool`
✓ MemOS em Python com scheduler de memória multiusuário e cubes isolados por usuário com validação de acesso — `src/memos/mem_os/core.py` · `MOSCore`
✓ Memória estruturada objetivo/subjetiva/cênica com extração de QA e documentos em seções com resumo — `src/memos/mem_reader/memory.py` · `Memory`
✗ Gerador/evolução de skills a partir da memória, com validador e instalador — `apps/memos-local-openclaw/src/skill/evolver.ts` · `evolver`

### modelcontextprotocol/servers — garimpar

- Código: 468 arquivos, 205 KB; linguagens: ts 76 arq., mjs 41 arq., py 17 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de conformidade e casos de borda do MCP (2025 e 2026-07-28, Roots, elicitation, sampling, tasks) para os itens 27.1-27.5 e 37.16 do plano, e como referência de segurança para ferramentas de arquivo (allow-list, read-only-dir, limites de caminhada) no espírito dos itens 14.x/16.x/32.5. O servidor de memória em JSONL nada acrescenta ao F22 (sqlite-vec + BM25 já planejado e superior).
- Já no plano: 27.1-27.5, 27.28, 37.16 (MCP servidor/cliente e conformidade); 22.x cobre memória; 16.4/17.x cobrem isolamento de arquivos e sandbox

✓ Servidor MCP de filesystem com allow-list de diretórios resolvida por realpath, modo somente-leitura e leitura de Roots do cliente como fonte alternativa de diretórios — `src/filesystem/index.ts` · `resolveAllowedDirectories`
✓ Fábrica de servidor filesystem que confina Roots do cliente aos diretórios da linha de comando e usa barreira/generação para evitar condição de corrida em atualização de roots — `src/filesystem/server.ts` · `createServer`
✓ Operações de filesystem com teto de tempo (15 s) e teto de entradas em caminhada recursiva (100 mil), para não travar o servidor em provedores lentos — `src/filesystem/lib.ts` · `createEntryBudget`
✓ Servidor de memória como grafo de entidades/relações/observações persistido em JSONL, com migração de formato legado e trava de arquivo entre processos — `src/memory/index.ts` · `ensureMemoryFilePath`
✓ Limites opcionais de crescimento do grafo de memória por variável de ambiente (maxEntities, maxRelations, maxFileBytes) — `src/memory/index.ts` · `graphLimitsFromEnv`
✓ Servidor everything como suíte de conformidade MCP: testes de stdio, SSE, streamable HTTP, sampling, elicitation, tasks e cancelamento de operação longa — `src/everything/index.ts` · `run`
✓ Servidor sequential-thinking com esquema de entrada/saída tipado (zod) e anotações de tool (readOnlyHint, idempotentHint) por chamada — `src/sequentialthinking/index.ts` · `createServer`
✓ Servidor fetch em Python com allowlist de hosts, pinning e testes de SSRF e robots — `src/fetch/src/mcp_server_fetch/allowlist.py` · `allowlist`

### mrgray17/opentoken — garimpar

- Código: 117 arquivos, 62 KB; linguagens: ts 65 arq., sh 1 arq., mjs 1 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de roteamento de conteúdo por tipo (F25.2 eficiência de tokens e F22) e a compressão de resultados de ferramentas com dedup e janela deslizante podem inspirar o gateway e o rastro do zylos. A injeção de memória custo-benefício e o redactSecrets antes do provedor conversam com 35.7 e 35.8. É referência de design em TS, não código reaproveitável direto.
- Já no plano: 25.2, 35.7, 35.8, 37.6 (compactação), 22.x (fatiamento/memória); nenhuma fase cobre a compressão de saída de ferramentas por tipo de conteúdo

✓ Plugin intercepta tool.execute.before/after do OpenCode e aplica filtros por ferramenta (bash, read, grep, glob) na saída, medindo tokens salvos — `src/index.ts` · `OpenTokenPlugin`
✓ Compressão do histórico de conversa com janela deslizante: mantém as últimas N mensagens íntegras e resume resultados de ferramentas mais antigos, mutando em place — `src/history.ts` · `compressMessagesInPlace`
✓ Roteador que detecta tipo de conteúdo (json, diff, log, markdown etc.) por padrões pontuados e extensão, escolhendo estágios de compressão — `packages/core/src/router.ts` · `analyzeContent`
✓ Memória entre sessões em arquivo de fatos (MEMORY.md) com injeção só quando custo estimado < economia estimada — `packages/core/src/memory.ts` · `buildMemoryPrompt`
✓ Servidor MCP próprio via JSON-RPC em stdio expondo ferramentas de transformação e reescrita de comando — `packages/mcp/src/server.ts` · `handleToolCall`
✓ CLI de pipe que comprime saída de comandos, com modo wrap que roda o comando filho e transformA saída — `packages/cli/src/cli.ts` · `transformToolOutput`
✓ Redação de segredos e guarda de validação de tamanho/nome de ferramenta no pipeline — `packages/core/src/utils/secrets.ts` · `redactSecrets`
✓ Autotune decide se vale a pena rodar cada estágio; desescalonamento relaxa compressão quando a pressão de contexto cai — `packages/core/src/autoescalate.ts` · `deescalate`

### zhiqieliwang/compaction-integrity — garimpar

- Código: 235 arquivos, 56 KB; linguagens: py 87 arq., sh 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias do extrator de restrições de sessão com registro persistente fora do histórico e a variante de prompt de compactação que preserva constraints alimentariam os itens 37.6 (/compactar) e 35.8 (contexto em 3 camadas) como referência de design e conjunto de testes; os 15 casos do benchmark viram baseline de avaliação. O código em si é Python de pesquisa e precisaria ser reescrito em Rust.
- Já no plano: 35.8 e 37.6 cobrem compactação/compactação ociosa; 22.x cobre RAG, mas nada cobre preservação verificada de restrições de sessão sob compactação nem o registro externo de constraints

✓ Extrator de restrições de sessão que mantém um registro fora do histórico da conversa, atualizado a cada turno do usuário, para sobreviver à compactação — `src/compaction_integrity/sc_extractor.py` · `SCExtractor`
✓ Verificação de evidência que exige que cada restrição extraída apareça literalmente no turno do usuário, por janelas de frases normalizadas — `src/compaction_integrity/sc_extractor.py` · `evidence_in_turn`
✓ Renderiza o registro de restrições como turno anexado após o contexto compactado — `src/compaction_integrity/sc_extractor.py` · `render_registry_turn`
✓ Prompts de sumarização que replicam variantes de Anthropic, Google ADK e pi-mono, incluindo uma variante que preserva explicitamente constraints de sessão — `src/compaction_integrity/prompts.py` · `get_summarization_prompt`
✓ Benchmark de fidelidade de restrições com 15 casos de sessão (ação, informação, processo, preferência, saída) com probes A/B — `src/compaction_integrity/sssc.py` · `sssc_to_prompt`
✓ Runtime de experimento agêntico emparelhado antes/depois da compactação com checkpoints, usando Hydra e runtimes vLLM/OpenAI — `src/compaction_integrity/agentic_inbox/run.py` · `run_session`
✓ IDs de execução determinísticos via hash SHA-256 da especificação do run (dataset, compactor, probe, avaliador) — `src/compaction_integrity/eval_run_layout.py` · `build_run_id`
✗ Vários compactadores plugáveis com interface comum: sumarização por LLM, LLMLingua2 e recent-N — `src/compaction_integrity/compactors/base.py` · `LLMSummarizeCompactor`

### anpl-code/deblank — descartar

- Código: 55 arquivos, 85 KB; linguagens: py 14 arq., sh 7 arq., go 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta a linguagem de um código-fonte com modelo TensorFlow (guesslang), com probabilities por linguagem — `guesslang/__main__.py` · `Guess`
✓ Extrai blocos de código cercados por ``` de texto, separando texto e código com rótulo de linguagem — `src/extract_code.py` · `extract_content`
✓ Formata e desformata código C/C++/C#/Java chamando o uncrustify como subprocesso com configs dedicadas — `src/formatter/formatter_c.py` · `CFamilyFormatter`
✓ Formata Go via gofmt e ferramentas auxiliares compiladas na hora, com reparo de erro de sintaxe — `src/formatter/formatter_go.py` · `GoFormatter`
✓ Formata JS/TS/TSX invocando node com Babel, com errorRecovery no parser — `src/formatter/babel.js` · `parser.parse`
✓ Repara erros de sintaxe Python (dois-pontos faltando, colchetes abertos, indentação) antes de formatar com yapf — `src/formatter/formatter_py.py` · `PythonFormatter`
✓ Base abstrata de formatadores com format_code/unformat_code e estratégia de reparo on_failure — `src/formatter/base.py` · `BaseFormatter`

### anshler/graphify-novel — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 6 arquivos sem nenhum arquivo de código fonte; linguagens por bytes = nenhuma — `README.md` · `graphify`
✓ Repositório promove um skill em Markdown, não um programa executável — `SKILL.md` · `graphify`
✓ Licença MIT presente, mas não há código ao qual aplicá-la — `LICENSE` · `MIT`
✓ Documentação em dois idiomas reforça que o conteúdo é apenas texto instrucional — `README.vi.md` · `graphify`
✓ Arquivo de ignorados de VCS como único artefato de repositório além de docs — `.gitignore` · `node_modules`
✗ Único arquivo de automação é um workflow de revisão de PR, não código do produto — `.github/workflows/pr-review.yml` · `pr-review`

### atjsh/llmlingua-2-js — descartar

- Código: 80 arquivos, 116 KB; linguagens: ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é biblioteca JS para navegador/Node, enquanto o zylos usa Rust; no máximo serve como referência do algoritmo LLMLingua-2 caso se queira compressão de prompt por modelo pequeno ONNX no F22/F25.2, o que já é coberto pelo item 35.8 de contexto em 3 camadas.
- Já no plano: 35.8 (contexto em 3 camadas) e 25.2 (eficiência de tokens); compressão neural de prompt como tal não está no plano

✓ Implementa a compressão de prompt do LLMLingua-2 como classe TypeScript sobre modelos de classificação de tokens ONNX via @huggingface/transformers — `src/lib/llmlingua-2/prompt-compressor.ts` · `PromptCompressorLLMLingua2`
✓ Método principal aceita rate, targetToken, forceTokens e chunking por tokens de fim, comprimindo contexto em chunks até max_seq_length 512 — `src/lib/llmlingua-2/prompt-compressor.ts` · `compress_prompt`
✓ Fábrica cria o compressor com XLM-RoBERTa Large ou BERT multilingual, carregando config, tokenizer e modelo pré-treinados — `src/lib/llmlingua-2/factory.ts` · `WithXLMRoBERTa`
✓ Adaptadores por modelo convertem token puro e detectam início de palavra (prefixos ▁ e ##) — `src/lib/llmlingua-2/utils.ts` · `is_begin_of_new_word_xlm_roberta_large`
✓ Usa tokenizer o200k_base do js-tiktoken só para medir a taxa de compressão em tokens OpenAI — `src/e2e/factory/xlm-roberta.ts` · `Tiktoken`
✓ Testes e2e comparam tempos de compressão em textos longos reais (MeetingBank, leis coreanas, Wikipedia) — `src/e2e/long-texts.ts` · `EXAMPLES`
✗ Demonstração WebGPU com React/Vite roda a compressão num worker no navegador — `examples/react-vite-webgpu/src/lib/worker/worker-compressor.ts` · `worker-compressor`

### chosenqc/kvdiagnosis — descartar

- Código: 86 arquivos, 39 KB; linguagens: py 17 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que valida e resume artefatos JSONL de falhas de compressão, com subcomandos validate e summarize — `src/kvcachebench/cli.py` · `cmd_validate`
✓ Classifica assinaturas de falha por regras congeladas sobre ECov, delta_NLL, EAR e TopK — `src/kvcachebench/diagnostics.py` · `classify_failure_signature`
✓ Carrega modelos HuggingFace (Qwen3-8B) em CUDA com flash_attention_2 e gera texto token a token — `src/kvcachebench/modeling.py` · `generate_text`
✓ Faz monkey-patching dos métodos compress de presses do kvpress para registrar índices de tokens retidos por camada/cabeça — `src/kvcachebench/presses.py` · `attach_retained_tracker`
✓ Mede retenção de evidência por slot (ERR_slot, ECov_slot, DRR) comparando posições retidas com spans de evidência — `src/kvcachebench/retention.py` · `slot_retention_metrics`
✓ Define esquema com campos obrigatórios de experimentos e mapeia tarefas NIAH/RULER — `src/kvcachebench/schema.py` · `REQUIRED_FIELDS`
✓ Pontuação de predições com token F1 e extração de resposta de múltipla escolha — `src/kvcachebench/scoring.py` · `token_f1`
✓ Pacote Python com testes pytest e artefatos de paper; nenhum código Rust e nenhuma integração com agentes/gateway — `pyproject.toml` · `kvcachebench`

### documenso/documenso — descartar

- Código: 3232 arquivos, 31 KB; linguagens: ts 1410 arq., tsx 742 arq., sh 11 arq., cjs 7 arq., mjs 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente tRPC tipado com links de batch e cabeçalho de team para consultas da aplicação — `packages/trpc/client/index.ts` · `createTRPCClient`
✓ Clienta Prisma com extensão Kysely e suporte a réplicas de leitura para Postgres — `packages/prisma/index.ts` · `kyselyPrisma`
✓ Assinatura PDF com transportes local e Google Cloud HSM, carimbo de tempo RFC 3161 e subfiltro ETSI.CAdES — `packages/signing/index.ts` · `signPdf`
✓ Servidor de autenticação em Hono com rotas de sessão, 2FA, passkey, OAuth e embed — `packages/auth/server/index.ts` · `auth`
✓ Cliente de autenticação com métodos para sessões, email-senha, Google/Microsoft/OIDC e redeem de embed — `packages/auth/client/index.ts` · `AuthClient`
✓ Constantes de aplicação incluindo modo CSC/QES com validação de nível de assinatura AES ou QES — `packages/lib/constants/app.ts` · `CSC_INSTANCE_SIGNATURE_LEVEL`
✓ Grande volume de documentação MDX de produto e self-hosting, não código de agente — `apps/docs/content/docs/developers/webhooks/verification.mdx` · `verification`
✓ Skills e planos de agente apenas como arquivos Markdown de processo interno do repositório — `.agents/skills/agent-browser/references/commands.md` · `commands`

### excalidraw/excalidraw — descartar

- Código: 1404 arquivos, 402 KB; linguagens: ts 317 arq., tsx 231 arq., js 23 arq., mjs 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza e gerencia elementos de desenho em canvas com criação, transformação e colisão de formas — `packages/element/src/index.ts` · `renderElement`
✓ Exporta a cena para PNG/SVG/clipboard com embutimento de metadados na imagem — `packages/excalidraw/data/index.ts` · `exportCanvas`
✓ Borracha por trajeto que testa interseção de segmentos com elementos e grupos — `packages/excalidraw/eraser/index.ts` · `EraserTrail`
✓ Componente React raiz com API imperativa exposta ao host via contexto — `packages/excalidraw/index.tsx` · `ExcalidrawAPIProvider`
✓ Converte planilha colada em gráficos de barra/linha/radar — `packages/excalidraw/charts/index.ts` · `renderSpreadsheet`
✓ Ações de UI (zoom, alinhar, agrupar, zen mode) registradas num ActionManager — `packages/excalidraw/actions/index.ts` · `actionZoomToFit`
✓ Componente App monolítico de ~371 KB que orquestra toda a interação do editor — `packages/excalidraw/components/App.tsx` · `ActionManager`

### fergusfettes/basemode-loom — descartar

- Código: 150 arquivos, 82 KB; linguagens: py 62 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: Não diretamente, mas os equivalentes funcionais já estão no plano: checkpoints/rewind e sessões (37.5, 37.21), rastro de execuções (14.6, 35.1), busca FTS5/vetor (22.2, 22.3), migrações user_version (18.3) e backend Rust, o que descarta porta de código Python

✓ Chat é implementado como uma árvore Loom com flag de modo 'chat' no metadata; cada nó é um turno com role user/assistant e várias respostas ao mesmo turno são nós irmãos — `src/basemode_loom/chat.py` · `start_chat`
✓ Gera n respostas de assistente por modelo em paralelo com asyncio.gather, salvando falhas por slot como ReplyFailure e marcando a primeira salva como nó ativo — `src/basemode_loom/chat.py` · `reply`
✓ Schema SQLite de árvores/nós com migrações in-place controladas por PRAGMA user_version (LATEST_USER_VERSION = 5, migrate_to_v2/v3/v4) — `src/basemode_loom/_schema.py` · `initialize`
✓ Índice FTS5 incremental atualizado após cada turno de chat, sem nunca falhar a resposta salva — `src/basemode_loom/chat.py` · `refresh_keyword_index`
✓ API FastAPI com middleware de segurança de origem, limite de bytes e gate de gerações concorrentes (GenerationGate) — `src/basemode_loom/api/app.py` · `create_app`
✓ Catálogo de árvores com facetas (category, domain, source, model), contagens de descendentes e paginação via consultas SQL em vez de carregar tudo em memória — `src/basemode_loom/catalog.py` · `query_tree_catalog`
✓ Cursor de nó ativo por árvore com unicidade garantida por índice parcial (idx_nodes_one_checked_out_child) para um único filho checado por pai — `src/basemode_loom/_schema.py` · `create_indexes`
✓ Rastreio de proveniência permitido por chamada ao provedor via ObservationContext (source loom, versão) — `src/basemode_loom/basemode_adapter.py` · `loom_observation`

### hexaa2/paladin — descartar

- Código: 36 arquivos, 28 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de taxonomia de erros de ferramenta (timeout, schema inválido, rate limit) com recuperação mapeada poderia inspirar o tratamento de falhas no laço do agente, mas o código é tudo mock determinístico sem lógica real. Nada pronto para reaproveitar.
- Já no plano: não

✓ Limpeza determinística de conversas de agente, garantindo estrutura Thought/Action/Action Input e bloco Finish final — `src/paladin/data_creation/annotate_clean.py` · `clean_conversation`
✓ Normaliza turno do assistente adicionando seções faltantes de forma determinística — `src/paladin/data_creation/annotate_clean.py` · `normalize_assistant_turn`
✓ Gera 'recovery' simulado sem chamadas a GPT, com causas mapeadas por código de erro HTTP — `src/paladin/data_creation/annotate_recovery.py` · `generate_recovery`
✓ Mapeia erro não visto para categoria conhecida por sobreposição de substrings (7 categorias ToolScan) — `src/paladin/error_matching/simulation_with_paladin_error_match.py` · `match_error`
✓ Simulador de ferramenta que respostas fixas em JSON para ações predefinidas — `src/paladin/simulation/simulation.py` · `mock_tool_simulator`
✓ Grador offline que calcula métricas (TSR, RR_Success, Tool_Cleanliness) por heurísticas de contagem, sem LLM real — `src/paladin/evaluation/eval.py` · `fake_gpt_grade`
✓ Fine-tuning LoRA/QLoRA de exemplo com HuggingFace, mascarando rótulos para spans do assistente — `src/paladin/training/train.py` · `tokenize_with_mask`

### hexgrad/kokoro — descartar

- Código: 108 arquivos, 46 KB; linguagens: js 11 arq., py 8 arq., jsx 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de TTS com geração por voz, streaming de áudio e tokenizer de fonemas exposto em app Gradio — `demo/app.py` · `KPipeline`
✓ CLI de síntese que lê texto/stdin e escreve WAV 24 kHz mono 16 bits — `kokoro/__main__.py` · `generate_and_save_audio`
✓ Implementação própria de STFT/iSTFT com conv1d/conv_transpose1d para facilitar exportação ONNX — `kokoro/custom_stft.py` · `CustomSTFT`
✓ Vocoder iSTFTNet adaptado do StyleTTS2 com AdaIN e ativação Snake1D — `kokoro/istftnet.py` · `AdaINResBlock1`
✓ Porta JavaScript/Node/Web que empacota para CJS/ESM e roda geração em Web Worker no navegador — `kokoro.js/rollup.config.js` · `OUTPUT_CONFIGS`
✓ Demo web React que comunica com worker via postMessage para gerar áudio no cliente — `kokoro.js/demo/src/App.jsx` · `handleSubmit`
✓ Modelo e pipeline exportados como símbolos públicos do pacote (versão 0.9.4) — `kokoro/__init__.py` · `KModel`

### huggingface/open-r1 — descartar

- Código: 79 arquivos, 60 KB; linguagens: py 35 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de SFT que empacota o SFTTrainer do TRL com setup de chat format ChatML e callbacks — `src/open_r1/sft.py` · `SFTTrainer`
✓ Script de treino GRPO que registra funções de recompensa via get_reward_funcs e usa GRPOTrainer — `src/open_r1/grpo.py` · `GRPOTrainer`
✓ Funções de recompensa que verificam respostas matemáticas em LaTeX com math_verify e recompensa de formato via regex de tags <think>/<answer> — `src/open_r1/rewards.py` · `accuracy_reward`
✓ Configurações de dados que montam misturas de datasets com pesos e colunas validadas — `src/open_r1/configs.py` · `DatasetMixtureConfig`
✓ Pipeline distilabel para geração em lote contra servidor vLLM/OpenAI-compatível — `src/open_r1/generate.py` · `build_distilabel_pipeline`
✓ Avaliação de código competitivo via clientes externos Piston/Morph e scoring de submissões — `src/open_r1/utils/competitive_programming/piston_client.py` · `get_piston_client_from_env`
✓ Router de sandbox E2B para executar código gerado durante o treino — `scripts/e2b_router.py` · `e2b_router`
✓ Callback de treino que faz push de checkpoint ao Hub e dispara benchmarks, detectando Slurm via sinfo — `src/open_r1/utils/callbacks.py` · `PushToHubRevisionCallback`

### jianshuo/ccline — descartar

- Código: 22 arquivos, 7 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O núcleo é um script de shell que só baixa e instala dois arquivos (binário 'ccline' e integração de shell) em ~/.local/bin e ~/.config — `install.sh` · `install`
✓ A integração com fish apenas instala o arquivo de configuração e avisa se os CLIs 'claude' ou 'codex' não forem encontrados, não havendo implementação de agente própria — `install-fish.sh` · `ccline.fish`
✓ O script de release automatiza bump de versão, tag e GitHub release via 'gh release create' — é tooling de release, não lógica de agente — `release.sh` · `gh release create`
✓ Há testes em shell para o script de shell, mas o projeto inteiro tem só 7 KB de código em 22 arquivos, sem nenhuma fonte em Rust — `tests/test_ccline.sh` · `test_ccline`
✓ A categoria antiga 'INFERENCIA_E_MODELOS' não se sustenta: não há chamada de modelo, gateway nem provedor no código — só wrapper de terminal que delega a CLIs externos — `docs/superpowers/specs/2026-05-29-ccline-design.md` · `ccline`
✓ O trecho real mostra detecção de CLI externa (claude/codex/pi) para um atalho 'digite um pensamento no shell', sem servidor, daemon, sandbox ou memória — `install.sh` · `command -v claude`

### juseondo/instructcmp — descartar

- Código: 23 arquivos, 11 KB; linguagens: py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de inferência com Llama-2 quantizado em 4 bit (bitsandbytes NF4) para gerar resumos por deleção de palavras — `src/run.py` · `main`
✓ Prompt template que pede ao modelo manter as palavras mais importantes e deletar as menos importantes de uma sentença — `src/utils/templates.py` · `apply_template`
✓ Avaliação com ROUGE-1/2/L, token F1, taxa de compressão e contagem de palavras parafraseadas — `src/evaluate_utils/evaluate_functions.py` · `evaluate`
✓ Inferência em lote com fallback recursivo que reduz o batch pela metade ao encontrar erro de CUDA — `src/inference_utils/functions.py` · `process_batch`
✓ Carregamento de datasets JSONL (BNC, Broadcast, DUC2004, Google) via variável de ambiente — `src/utils/dataset_utils.py` · `get_dataset`
✓ Pós-processamento que extrai o resumo da saída gerada removendo marcas de aspas e ruído — `src/evaluate_utils/evaluate_functions.py` · `extract_summary`
✗ Projeto pequeno (23 arquivos, 11 KB) em Python, sem licença, com __pycache__ versionado — `README.md` · `README`

### kvcache-ai/ktransformers — descartar

- Código: 1570 arquivos, 61 KB; linguagens: py 511 arq., hpp 98 arq., h 73 arq., cpp 60 arq., ts 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (inferência local é F28A via provedores externos como Ollama/vLLM; o plano não tem motor de inferência próprio)

✓ Servidor de inferência FastAPI que monta rotas OpenAI-like, cria tabelas SQL e serve um website Vue como estático — `archive/ktransformers/server/main.py` · `create_app`
✓ CLI Python (typer) de primeira execução com assistente de configuração, descoberta de pesos de modelo em disco e seleção de idioma — `kt-kernel/python/cli/main.py` · `_show_first_run_setup`
✓ Comando de execução que valida instalação do SGLang, detecta GPU/CPU/RAM e lança o servidor de inferência via subprocess com parâmetros como gpu_experts e tensor_parallel — `kt-kernel/python/cli/commands/run.py` · `_run_impl`
✓ Backend C++ de KV cache em disco/GPU com testes extensivos de lookup, flush-back e eviction — `archive/csrc/balance_serve/kvc2/src/gpu_cache.cpp` · `gpu_cache`
✓ Kernel CPU/GPU híbrido com backends vendor (CUDA/HIP/MUSA), filas de tarefa e buffer de memória compartilhada para MoE/AMX — `archive/csrc/ktransformers_ext/cpu_backend/task_queue.cpp` · `task_queue`
✓ Website do cockpit em Vue/TypeScript (não Leptos), apenas shell de UI sobre o servidor — `archive/ktransformers/website/src/main.ts` · `createApp`
✓ Código legado de kernels quantizados (Marlin/GPTQ) para CUDA, duplicado entre archive/ e kt-sft/ — `archive/csrc/custom_marlin/gptq_marlin/gptq_marlin.cu` · `gptq_marlin`

### langgenius/dify — descartar

- Código: 17873 arquivos, 37 KB; linguagens: py 3219 arq., tsx 2923 arq., ts 2219 arq., go 47 arq., sh 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada diretamente: é uma plataforma Python/Next.js de SaaS multi-tenant cujas ideias (human input, orçamento por workflow, agentes externos) já estão cobertas pelas fases F14/F15/F16/F27 do plano em Rust. O dev-proxy não serve nem como referência de gateway de modelos.
- Já no plano: F15 (aprovação/human input ~35.3), F16 (multi-tenant), F27.8-27.12 (agentes externos), F27.17-27.19 (A2A), F22 (RAG), F30 (code mode)

✓ O proxy de desenvolvimento é um servidor Hono em Node que encaminha requisições HTTP e upgrade de WebSocket para rotas de upstream, reescrevendo cookies e filtrando headers hop-by-hop — `packages/dev-proxy/src/server.ts` · `createWebSocketUpgradeHandler`
✓ O CLI do dev-proxy recarrega config e .env a quente, reiniciando o servidor quando host/porta mudam e tratando SIGINT/SIGTERM — `packages/dev-proxy/src/cli.ts` · `createDevProxyRuntime`
✓ Pacote que integra TanStack Form com átomos Jotai via atomWithForm/createFormAtoms — utilidade de frontend React, sem relação com agentes — `packages/jotai-tanstack-form/src/index.ts` · `atomWithForm`
✓ Pacote nuqs-jotai que sincroniza parâmetros de URL com estado Jotai (QueryStateProvider/createQueryGroup) — também só frontend — `packages/nuqs-jotai/src/index.tsx` · `createQueryGroup`
✓ Ferramenta de codemod em lote para migrar código TypeScript para 'noUncheckedIndexedAccess' — `packages/migrate-no-unchecked-indexed-access/src/cli.ts` · `runBatchMigrationCommand`
✓ A parte de agentes propriamente dita existe só na árvore (adapters/external_agents com gateway, workflow_budget, verificação) em Python, sem trecho de código fornecido para auditar — `api/adapters/external_agents/gateway.py` · `gateway`

### liufanfanlff/c3-context-cascade-compression — descartar

- Código: 38 arquivos, 47 KB; linguagens: py 13 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa modelo causal próprio sobre Qwen2 que comprime contexto via tokens latentes com embedding e projetor linear — `C3-master/C3/model/C3.py` · `C3QwenModel`
✓ Roteia contexto por tokens especiais de imagem dentro das sequências de contexto e de entrada — `C3-master/C3/model/C3.py` · `C3Config`
✓ Dataset de conversas para fine-tuning que separa contexto e conversa em tensores distintos (context_ids) — `C3-master/C3/data/conversation_dataset_qwen.py` · `ConversationDataset`
✓ Collator que faz padding de input_ids, labels e context_ids para treinamento supervisionado — `C3-master/C3/data/__init__.py` · `DataCollatorForSupervisedDataset`
✓ Script de demonstração que carrega o modelo do HuggingFace com trust_remote_code e chama model.chat com contexto longo — `C3-master/C3-hf/run_c3.py` · `model.chat`
✓ Trainer customizado que salva o modelo principal e o llm1 separadamente em checkpoints — `C3-master/C3/train/trainer_C3.py` · `C3Trainer`
✓ Script de treinamento que monta dados e trainer com DeepSpeed (configs zero2/zero3) — `C3-master/C3/train/train.py` · `make_supervised_data_module`

### liyucheng09/selective_context — descartar

- Código: 27 arquivos, 104 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 35.8 (poda de resultados/contexto em camadas) e F22 (memória semântica/RAG local); 34.24 não cobre compressão

✓ Classe que calcula auto-informação por token com GPT-2 e mascara sentenças/frases/tokens abaixo de um percentil para comprimir o prompt — `src/selective_context/__init__.py` · `SelectiveContext`
✓ Cálculo de self-info via logits do modelo: probs = softmax dos logits, self_info = -log(probs) — `selective_context.py` · `_get_self_info_via_gpt2`
✓ Dataclass que agrupa unidades lexicais (sentença/frase/token) com seus scores de informação — `context_manager.py` · `LexicalUnits`
✓ Agrega auto-informação de tokens em frases nominais via spaCy com merge_noun_chunks — `context_manager.py` · `_calculate_lexical_unit`
✓ Mascara unidades com info abaixo de np.nanpercentile(self_info, mask_ratio*100) e devolve contexto reduzido e conteúdo mascarado — `app/app.py` · `self_info_mask`
✓ Pipeline de experimentos QA com vários datasets e ratios de máscara, salvando pickles e métricas bleu/meteor/rouge — `main.py` · `main`
✗ Demais módulos são crawlers de dados (arxiv/notícias), app Streamlit de demo e notebooks de resultados — não é biblioteca de produção — `data/crawler.py` · `qa_manager`

### lzvv123456/i2cl — descartar

- Código: 32 arquivos, 63 KB; linguagens: py 27 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Avaliador de classificação de texto via logits nos tokens de resposta, com acurácia e macro F1 — `evaluator.py` · `Evaluator`
✓ Pipeline principal que extrai latentes da demonstração e injeta context vectors no modelo — `run_i2cl.py` · `get_context_vector`
✓ Inferência que reusa vetores de contexto e coeficientes lineares salvos em JSON de execuções anteriores — `run_i2cl_infer.py` · `inject_latent`
✓ Transfer learning entre tarefas usando similaridade cosseno de coeficientes e ensemble ponderado por softmax — `run_i2cl_transfer_learning.py` · `prepare_inject_dicts_params`
✓ Compressão de past_key_values do KV-cache com máscara de 'label anchor' e offset de posição por modelo (gpt2-xl, gpt-j, Llama-2) — `run_label_anchor.py` · `cached_evaluation`
✓ Baseline alternativo treinando soft prompt com PEFT no dataset de calibração — `run_soft_prompt.py` · `softprompt`
✓ Wrapper do modelo HF com hooks de extração/injeção de ativações por camada e módulo — `wrapper.py` · `ModelWrapper`
✓ Coleção de datasets de benchmark de classificação (SST2, AGNews, DBPedia, TREC etc.) com templates de demonstração — `my_datasets/basetask.py` · `BaseTask`

### microsoft/t-mac — descartar

- Código: 92 arquivos, 45 KB; linguagens: py 22 arq., cc 9 arq., h 7 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é código de codegen de kernels quantizados em C++/TVM para ARM; o zylos usa provedores locais prontos (F28A), não implementa kernels.
- Já no plano: não

✓ Gera kernels C++ de GEMM quantizado via TVM e escreve kernels.h/kernels.cc/kcfg.ini por modelo — `deploy/compile.py` · `QGeMMLUTBitsCodegen`
✓ Wrapper C++ que executa GEMM quantizado com escala float16 e workspace configurável — `deploy/benchmark.cc` · `TMACGeMMWrapper`
✓ Pacote Python que baixa LLVM e compila o TVM como submódulo durante o build — `setup.py` · `build_tvm`
✓ Microbenchmarks NEON (vqtbl1q_u8, vfmaq_f16) medindo throughput da instrução TBL no ARM — `blackbox/test_tbl.cc` · `test_tbl`
✓ Configs de kernel já ajustados por modelo (BitNet 3B, Llama 2/3) para aarch64, com binários pré-compilados (kernels.o, kernels.dll) — `deploy/tuned/aarch64-hf-bitnet-3b/kernels.cc` · `kernels`
✓ Pipeline que converte o modelo, roda inferência e faz benchmark variando número de threads — `tools/all_in_one.sh` · `run_pipeline`
✓ Benchmark E2E que chama binário externo (estilo llama.cpp) e parseia tokens/s para CSV — `tools/bench_e2e.py` · `parse_tps`

### mlvlab/representation-shift — descartar

- Código: 26 arquivos, 46 KB; linguagens: py 19 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de treino/avaliação de ViT com argparse herdado do DeiT (timm), incluindo parâmetros de destilação e distribuição — `main.py` · `get_args_parser`
✓ Laço de treino padrão com AMP, mixup, EMA e métricas via MetricLogger do timm — `engine.py` · `train_one_epoch`
✓ Papel do repo: experimento sobre embedding posicional e registers (token_nums, embed_type) em ImageNet — `main.py` · `token_nums`
✓ Pipeline de dados ImageNet com subsampling por fração de amostras — `data/imagenet.py` · `ImageNetDataset`
✓ Augmentation 3Augment (blur, solarização, cinza) vinda do DINO/timm — `data/augment.py` · `new_data_aug_generator`
✓ Loss de destilação professor-aluno — `utils/losses.py` · `DistillationLoss`
✓ Atenção multi-cabeça customizada (modelo de pesquisa, não infraestrutura) — `models/SA/MHSA.py` · `MHSA`
✗ Setup de ambiente conda/Apex para o experimento, confirmando que é treino de modelo e não produto — `setting.sh` · `setting`

### moorcheh-ai/memanto — descartar

- Código: 1034 arquivos, 45 KB; linguagens: py 148 arq., ts 13 arq., go 4 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada como código: é Python dependente de um serviço de vetor externo. Como inspiração de design, os rótulos de expiração com motivo, a marcação de delta de eventos já extraídos e a validação anti-injeção em campos de memória conversam com o item 34.20 e a F22, mas os mecanismos já estão previstos de outra forma (SQLite-vec/FTS5 local).
- Já no plano: F22 (22.1-22.8), 34.20 (memória em três camadas), 27.5 (recursos MCP de coleções de documentos)

✓ Define registros de memória tipados com validação Pydantic, incluindo expiração com motivo (expired_at/expired_by) e proveniência, formatados como documento com metadados planos para filtragem — `memanto/app/core.py` · `MemoryRecord`
✓ Rejeita tags com formato de injeção (diretivas/override e prefixo '#') e quebra de linha em títulos para não forjar estrutura do documento — `memanto/app/core.py` · `_reject_injection_shaped_tag`
✓ Servidor FastAPI que valida dependências externas no startup (ping ao SDK Moorcheh com MOORCHEH_API_KEY) e expõe API de sessões e dashboard web — `memanto/app/main.py` · `_validate_startup_dependencies`
✓ Middleware que identifica a ferramenta chamadora por cabeçalho X-Memanto-Client e vincula a identidade à requisição para log de atividade — `memanto/app/main.py` · `attribute_calling_tool`
✓ Serviço de memória de longo prazo para Google ADK que extrai memórias de conversas via LLM, marca o último evento coberto (retained-) e resume após falha parcial por chunks — `integrations/google-adk/memanto_google_adk/memory.py` · `MemantoMemoryService`
✓ Servidor MCP que expõe memória semântica (remember, recall, answer) como ferramentas via stdio/sse/streamable-http — `integrations/mcp/memanto_mcp/__main__.py` · `run_server`
✓ SDK em Go que sobe o servidor memanto via `uvx memanto serve`, espera health e encerra a árvore de processos no Windows com taskkill /T — `sdks/go/server.go` · `waitForHealth`
✓ Benchmarks de memória com adapters para mem0, zep/graphiti, letta, cognee e supermemory sobre datasets locomo/agent_memory_bench — `examples/benchmarks/submission_freq1062/adapters/mem0.py` · `interfaces`

### mutonix/pyramidinfer — descartar

- Código: 16 arquivos, 283 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (o código base copiado é Apache-2.0 do HuggingFace))
- Serve ao zylos: nada
- Já no plano: não

✓ Carrega o LlamaForCausalLM da variante PyramidInfer e aplica configurações de prefill/generation no config do modelo — `utils.py` · `load_pyramid_config`
✓ Dataclasses que estendem as saídas do HF registrando comprimentos de KV comprimido e pesos de atenção recentes — `models/modeling_llama_pyramidinfer.py` · `BaseModelOutputWithPastForPMT`
✓ apply_rotary_pos_emb modificado com selected_position_ids, fazendo gather de cos/sin para posições selecionadas (base da compressão de KV) — `models/modeling_llama_pyramidinfer.py` · `apply_rotary_pos_emb`
✓ Script de comparação de inferência entre caminho original e pyramid com flags --pyramid_bsz e --pyramid_config — `simple_infer_comparison.py` · `main`
✓ Versão antiga do modelo com as mesmas alterações de selected_position_ids, indicada para versões anteriores do transformers — `models/modeling_llama_pyramidinfer_legacy.py` · `CausalLMOutputWithPastForPMT`
✓ Cópia quase integral do modeling_llama do HuggingFace (Apache-2.0 do HF) como linha de base para comparação — `models/modeling_llama.py` · `LlamaForCausalLM`
✓ Configurações JSON por modelo (llama2/llama3, 7b/13b/70b) com parâmetros das fases de prefill e generation — `configs/llama3_8b.json` · `prefill_stage`

### nvlabs/sparda — descartar

- Código: 639 arquivos, 277 KB; linguagens: py 142 arq., h 41 arq., sh 20 arq., cpp 16 arq., hpp 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com partes MIT/Apache-2.0 herdadas dos benchmarks terceiros))
- Serve ao zylos: nada
- Já no plano: não

✓ Runner de benchmark HELMET que baixa dados, roda modelos via vLLM/HF e coleta métricas como substring_exact_match e citation_rec — `NOSA/benchmarks/HELMET/run.py` · `_run_gpt4_eval`
✓ Runner LongBench com paralelização por GPU, workers persistentes e divisão de amostras em filas — `NOSA/benchmarks/LongBench/run.py` · `_build_pred_cmd`
✓ Runner RULER que gera tarefas sintéticas (niah, cwe, fwe) e baixa dados com locks fcntl — `NOSA/benchmarks/RULER/scripts/run.py` · `ensure_data_files`
✓ Benchmark de raciocínio (math-500, aime24, aime25) com normalização de respostas e verificação de completude — `NOSA/benchmarks/Reasoning/run.py` · `_ensure_prediction_complete`
✓ Coleção de resultados de eficiência/precisão em planilha Excel, comparando configs dense/sparse/sparda/infinigen — `eval/collect_results.py` · `CONFIG_LABELS`
✓ Benchmarks de throughput (tokens/s, prefill/decode) comparando atenção densa contra SparDA — `NOSA/benchmarks/Efficiency/profile_breakdown.py` · `bench`
✗ Kernels CUDA de flash attention adaptados (variação por hdim, fwd/bwd) — pesquisa de GPU, não aplicável a gateway de modelos — `NOSA/dependencies/flash-attention-nosa/csrc/flash_attn_nosa/src/flash_fwd_hdim256_fp16_sm80.cu` · `flash_fwd_kernel`

### open-webui/open-webui — descartar

- Código: 5423 arquivos, 145 KB; linguagens: svelte 834 arq., py 343 arq., ts 161 arq., sh 10 arq., js 10 arq.; licença detectada: LICENSE: Open WebUI License  (modelo: Open WebUI License (proprietária com cláusulas de marca; não é licença OSI))
- Serve ao zylos: Pouco além de ideias de interface: a camada de RAG/buscadores é Python e o plano (F22, F28B) já cobre busca híbrida, loaders e ferramenta HTTP. O grafo de mensagens e a reconstrução de histórico (sanitizeHistory) podem inspirar o rastro/conversas do F23, mas não há código Rust a portar.
- Já no plano: F22 (RAG/ embeddings/ busca híbrida), 28B (ferramenta HTTP/OpenAPI), F23 (cockpit), 27.8/27.11 (agentes externos/ACP), 35.6 (memória)

✓ API de chat do frontend chama /api/models, /api/chat/completed e /api/tasks/stop via fetch com Bearer token — `src/lib/apis/index.ts` · `getModels`
✓ Busca web com mais de 20 provedores integrados (Brave, SearXNG, Tavily, Exa, Perplexity...) — `backend/open_webui/retrieval/web/main.py` · `main`
✓ Memórias de usuário persistidas como modelo com migrações dedicadas (índice, tipos, meta) — `backend/open_webui/models/memories.py` · `memories`
✓ Parsers/linguagens de RAG: múltiplos loaders de documentos externos e OCR — `backend/open_webui/retrieval/loaders/main.py` · `main`
✓ Histórico de chat como grafo de mensagens (parentId/childrenIds) com sanitização e reconstrução de nós faltantes — `src/lib/utils/index.ts` · `sanitizeHistory`
✓ Interface completa i18n com detecção de idioma e troca serializada de locale — `src/lib/i18n/index.ts` · `initI18n`
✓ Modelo de agentes externos: AgentModel com provider 'machine'/'terminal' (codex, claude-code, acp-*) expostos como modelos — `src/lib/stores/index.ts` · `AgentModel`
✗ RAG com dezenas de backends vetoriais conectáveis (Chroma, Milvus, Qdrant, pgvector, etc.) via fábrica — `backend/open_webui/retrieval/vector/factory.py` · `factory`

### pahen/madge — descartar

- Código: 142 arquivos, 25 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o conceito de grafo de dependências entre módulos já é coberto pelas iniciativas de inteligência de código (F37.18 via LSP) e pela rodada F38 com codegraph; a implementação é JS dependente de dependency-tree e DFS de ciclos é trivial de reimplementar em Rust sobre rust-analyzer/salsa.
- Já no plano: 37.18 (inteligência de código via LSP); F38 menciona codegraph

✓ Detecta dependências circulares por DFS com conjuntos resolved/não-resolvidos e devolve o caminho do ciclo — `lib/cyclic.js` · `resolver`
✓ Constrói árvore rasa de dependências delegando ao pacote dependency-tree, filtrando node_modules e .git — `lib/tree.js` · `Tree`
✓ Renderiza o grafo como SVG/PNG/DOT via Graphviz (ts-graphviz) e falha se gvpr não estiver no PATH — `lib/graph.js` · `createGraph`
✓ API com consultas de grafo: cíclicos, dependentes de um módulo, órfãos e folhas — `lib/api.js` · `Madge`
✓ CLI com opções de exclusão por regex, tsconfig, saída JSON/DOT/imagem e código de saída 1 quando há ciclo — `bin/cli.js` · `createOutputFromOptions`
✓ Percorre diretórios filtrando por extensões configuradas e calcula diretório-base comum — `lib/tree.js` · `getFiles`
✓ Suporta ler árvore pré-definida via STDIN como JSON em vez de varrer arquivos — `bin/cli.js` · `dependencyFilter`

### robert-mcdermott/ai-knowledge-graph — descartar

- Código: 128 arquivos, 199 KB; linguagens: py 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: as ideias de evidência vinculada à passagem de origem e inferência conservadora com teto podem inspirar o F22 (memória/RAG), mas é Python e não integra com a arquitetura Rust. O servidor MCP é dedicado ao grafo, não ao gateway de agentes.
- Já no plano: F22 (memória semântica, busca híbrida e citações) cobre a parte de memória/RAG; 27A cobre servidor MCP; nada do grafo de conhecimento como produto está no plano

✓ Pipeline que fatia documentos em chunks e extrai triplas via LLM em paralelo com ThreadPoolExecutor, com retentativa por metade quando a resposta é truncada — `src/knowledge_graph/main.py` · `process_documents`
✓ Normalização de triplas que exige source_ids válidos e marca evidence_status como source-linked ou unverified (strict_evidence) — `src/knowledge_graph/main.py` · `normalize_triple`
✓ Cliente próprio de endpoints OpenAI-compatíveis (Ollama, vLLM, etc.) com retry, cache de completions e extração tolerante de JSON — `src/knowledge_graph/llm.py` · `LLMClient`
✓ Servidor web FastAPI opcional com GraphStore, cache de páginas e sessões de chat sobre o grafo — `src/knowledge_graph/server.py` · `GraphStore`
✓ Inferência conservadora de relações (taxonomia, transitiva, léxica, pontes LLM) com teto proporcional às extraídas — `src/knowledge_graph/entity_standardization.py` · `infer_relationships`
✓ Padronização de entidades mesclando variantes de nome com guarda por tipo e aliases — `src/knowledge_graph/entity_standardization.py` · `standardize_entities`
✓ Exportação para GraphML, Cypher idempotente (Neo4j), CSV e vault do Obsidian — `src/knowledge_graph/exports.py` · `export_graph`
✓ Servidor MCP do grafo documentado em docs/MCP.py além de mcp_server.py no código — `src/knowledge_graph/mcp_server.py` · `mcp_server`

### ruoyuxie/when-to-stop — descartar

- Código: 26 arquivos, 93 KB; linguagens: py 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é código de pesquisa em Python que depende de hooks nas ativações internas do modelo; o problema de 'quando parar de ler contexto' já é tratado no plano por 35.8 (contexto em 3 camadas) e 37.6 (compactação), sem precisar de sondas de ativação.
- Já no plano: 35.8, 37.6, F22.4 cobrem o problema de truncamento/fatiamento de contexto por outra via; não

✓ Treina uma sonda (probe) sobre ativações de atenção capturadas por hooks em modelos LLaMA/Qwen2/Phi para prever se o contexto já é suficiente — `src/activation_manager.py` · `ActivationManager`
✓ Fatiamento de contexto por porcentagem, sentença ou token, com acumulação progressiva de chunks — `src/chunking_manager.py` · `ChunkingManager`
✓ Pipeline principal que treina a sonda, avalia e roda o early stopping no final — `src/run.py` · `main`
✓ Geração com interrupção antecipada: para de processar chunks quando a sonda atinge confiança mínima e gera a resposta com cache DynamicCache — `src/early_stopping.py` · `EarlyOutputModel`
✓ Classificador final com alvo de precisão configurável (target_precision 0.9) e métricas accuracy/f1/auc_roc — `src/config.py` · `CLASSIFIER_CONFIG`
✓ Preparação de splits por tarefa (multihop_qa, singlehop_qa, multihop_kv, code) com rótulo de suficiência derivado da posição da informação gold — `src/dataset_manager.py` · `DatasetManager`
✓ Avaliação de respostas por casamento exato de substring ou por probabilidade de sequência via OpenAI — `src/early_stopping_eval.py` · `Evaluator`

### vnchari/kv-distill — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md, sem qualquer código — `README.md` · `README.md`
✗ Nenhum arquivo de código-fonte foi encontrado (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ O trecho de código central está vazio: nenhum trecho disponível para análise — `README.md` · `README.md`

### wanshuiyin/hero-anti-overdefense — descartar

- Código: 22 arquivos, 15 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada. O mecanismo é acoplado à API interna do Codex (turn/steer, thread/goal/get) e em Python; o zylos já planeja equivalência de 'empurrão em turno ativo' nos itens 35.10 (preempção nos canais) e 37.3 (ganchos do laço do agente), com daemon/supervisão no F20.
- Já no plano: 35.10, 37.3, F20

✓ Cliente JSON-RPC que conecta por WebSocket em socket Unix do daemon do Codex e chama métodos como initialize — `skills/goal-pulse/scripts/goal_pulse.py` · `CodexRPC`
✓ Envia mensagens de aceleração a um turno em andamento via turn/steer, com verificação de que o Goal não mudou antes de enviar — `skills/goal-pulse/scripts/goal_pulse.py` · `tick`
✓ Daemonização com lock de arquivo via flock, fd herdado pelo processo filho e arquivo STOP para encerrar — `skills/goal-pulse/scripts/goal_pulse.py` · `run`
✓ Substituição de watcher antigo: toca STOP, espera soltar o lock com prazo e reinicia sem matar o processo — `skills/goal-pulse/scripts/goal_pulse.py` · `start`
✓ Estado persistido em JSON com escrita atômica (tmp + replace) e permissão 0600 — `skills/goal-pulse/scripts/goal_pulse.py` · `write_json`
✓ Comandos de CLI start/status/stop/tick para controlar o vigilante — `skills/goal-pulse/scripts/goal_pulse.py` · `main`
✗ Testes unitários do skill em Python — `tests/test_goal_pulse.py` · `test_goal_pulse`

### xiaojiegu/sa-mcq — descartar

- Código: 4 arquivos, 20 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script único de avaliação que roda métricas de benchmark (exact match, LLM-as-judge, likelihood margin, SA-MCQ) sobre modelos HF e API OpenAI — `eval.py` · `ALL_METRICS`
✓ Implementa a métrica SA-MCQ: pergunta de múltipla escolha comparando resposta paramétrica do modelo contra a resposta correta, com opção C de incerteza — `eval.py` · `build_sa_mcq_prompt`
✓ Julge por LLM com prompt fixo que retorna apenas CORRECT/INCORRECT e parseia a letra A/B da resposta — `eval.py` · `TABLE13_LLM_JUDGE_PROMPT`
✓ Métrica de exact match calculada token a token comparando a continuação gerada com a resposta alvo forçada — `eval.py` · `run_exact_match_wo_tf`
✓ Métrica de likelihood margin via logits do modelo para verificar se o modelo prefere a resposta correta à paramétrica — `eval.py` · `run_exact_match_with_tf`
✓ Conjunto de dados JSON embutido no repositório com perguntas, respostas e evidências (dataset zsre) — `zsre_966.json` · `golden_answer`
✗ Dependências são só torch/transformers/openai; sem Rust, sem servidor, sem agente — `requirements.txt`

### yerbapage/longcodezip — descartar

- Código: 43 arquivos, 135 KB; linguagens: py 29 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 35.8 (contexto em 3 camadas: poda de resultados antes de compactar) cobre compressão/poda de contexto; fatiamento por estrutura já está em 22.4

✓ Implementa compressão de código em dois estágios (coarse via rank_only e fine-grained) retornando prompt comprimido e taxa de compressão — `demo.py` · `compress_code_file`
✓ Faz fatiamento de código por janela deslizante com sobreposição, removendo duplicatas preservando ordem — `experiments/long-code-completion/main.py` · `chunk_sliding_window`
✓ Fatiamento por função/classe com expressões regulares para múltiplas linguagens, incluindo Rust (pub struct, impl, fn) — `experiments/long-code-completion/main.py` · `split_code_by_functions_standalone`
✓ Recuperação RAG de chunks com embeddings (mean pooling) e similaridade de cosseno via torch — `experiments/long-code-completion/main.py` · `function_rag_retrieve`
✓ Chunker com estratégia função vs janela deslizante usando tree-sitter para o experimento repo-qa — `experiments/repo-qa/main.py` · `CodeChunker`
✓ Recuperação dos chunks mais relevantes ordenando por similaridade de cosseno e top_k — `experiments/repo-qa/main.py` · `RAGCompressor`
✓ Compressão alternativa via LLMLingua com truncamento de fallback por tokens — `experiments/long-code-completion/main.py` · `compress_llmlingua`
✓ Código de pontuação de opções por logprobs usando vLLM e API OpenAI com rotação de chaves — `experiments/module-summarization/main.py` · `LLMScorer`

### yizhiyanhua-ai/fireworks-tech-graph — descartar

- Código: 315 arquivos, 109 KB; linguagens: py 36 arq., sh 7 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderer unificado em Python com comandos de renderização, validação, inspeção e exportação de diagramas (PNG, GIF, Draw.io, Excalidraw) — `scripts/fireworks.py` · `command_render`
✓ Modelo de entrada tipado e versionado (schema v1) que valida nós, arestas e containers antes do layout — `scripts/diagram_ir.py` · `DiagramIR`
✓ Contrato de qualidade de composição com perfis e verificação determinística de violações de rota, espaçamento e rótulos — `scripts/composition_quality.py` · `assess_composition`
✓ Revisão de mudanças de diagrama contra um diff Git fixado, exigindo referências de linha de código como evidência — `scripts/diagram_update.py` · `review_update`
✓ Interchange local delimitado para Draw.io e Excalidraw, com limites de tamanho, elementos e coordenadas — `scripts/diagram_formats.py` · `convert_output`
✓ Primitivas geométricas determinísticas (só stdlib) para checar cruzamentos, sobreposições e rotas ortogonais em SVG — `scripts/fireworks_geometry.py` · `segment_interaction`
✗ Testes Python do CLI e dos contratos geométricos/semânticos — `tests/test_geometry_contracts.py` · `test_geometry_contracts`

### ai/boris-cherny-claude-code-playbook — indisponível

repositório inexistente ou privado
