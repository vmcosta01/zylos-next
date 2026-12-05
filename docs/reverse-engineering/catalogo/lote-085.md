# Catálogo — lote 085

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 43 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [sworddut/cc-boost](https://github.com/sworddut/cc-boost) | garimpar | Código TypeScript real e testado de filtro de saída de comandos para economizar tokens do LLM; mecanismo concreto e reaproveitável que o plano só tangencia em 25.2 e 35.8. |
| 2 | [thewh1teagle/kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx) | garimpar | TTS local real em ONNX (Python, não Rust) com pipeline maduro de fonemização, chunking e timings; não é coberto pelo plano, mas é o tipo de mecânica que um agente com voz local usaria. |
| 3 | [vercel/ai](https://github.com/vercel/ai) | garimpar | SDK TS de provedores com mecanismos reais de aprovação de ferramenta assinada e concorrência de chamadas que valem uma olhada, mas é TypeScript e quase tudo (gateway, provedores, aprovação) já está no plano. |
| 4 | [vortiago/mcp-outline](https://github.com/vortiago/mcp-outline) | garimpar | Servidor MCP real e bem testado para a wiki Outline; pouco novo em arquitetura, mas a lista dinâmica de ferramentas por papel e a autenticação por cabeçalho por requisição são mecanismos concretos que o plano não cobre explicitamente. |
| 5 | [vykhovanets/rex](https://github.com/vykhovanets/rex) | garimpar | Código real e pequeno em Python (indexador AST + SQLite FTS5 + fuzzy + servidor MCP) para consulta de assinaturas de APIs instaladas, útil como ideia mas não como código, pois o zylos é Rust |
| 6 | [stuartshields/claude-co2-status-line](https://github.com/stuartshields/claude-co2-status-line) | descartar | Script JavaScript de statusline que estima energia/CO2/água de inferência a partir de contagens de token; pequeno, sem licença e fora do escopo dos agentes Rust do zylos. |
| 7 | [subotiz-org/ai](https://github.com/subotiz-org/ai) | descartar | Não há código real: só configs de plugins Claude/Cursor, SKILL.md e docs (0 KB de código), nada aproveitável em Rust. |
| 8 | [sym1000/claude-statusbar](https://github.com/sym1000/claude-statusbar) | descartar | Plugin JavaScript de barra de status para o CLI Claude Code (widgets ANSI, cache em disco, setup de settings.json); não é Rust e não traz mecanismo que o plano não cubra. |
| 9 | [tamaladebisi/phasefolio-claude-plugin](https://github.com/tamaladebisi/phasefolio-claude-plugin) | descartar | É só um plugin de marketplace do Claude com script de release em bash e um skill em Markdown; não há código de inferência, modelos nem mecanismo reaproveitável ao zylos. |
| 10 | [tarekst/prompt-brain](https://github.com/tarekst/prompt-brain) | descartar | Repositório de skills de prompt em Markdown com validadores Node.js; sem código Rust ou mecanismo reaproveitável ao zylos. |
| 11 | [teacherpeterpan/self-correction-llm-papers](https://github.com/teacherpeterpan/self-correction-llm-papers) | descartar | Repositório sem nenhum código: só LICENSE, README.md e uma imagem; é uma lista curatorial de papers sobre auto-correção em LLMs. |
| 12 | [tensorflow/tfjs](https://github.com/tensorflow/tfjs) | descartar | Biblioteca de inferência/tensores em TypeScript sem mecanismo aplicável ao harness de agentes do zylos; o código é real, mas é infraestrutura de kernels de ML, não de agentes. |
| 13 | [tgkmeissner/sklearn-to-typescript-inference](https://github.com/tgkmeissner/sklearn-to-typescript-inference) | descartar | Repositório sem nenhum código real (0 bytes de código, nenhum arquivo executável): apenas README, manifests de plugin Claude e um SKILL.md de tutorial/documentação. |
| 14 | [theglitchking/gimme-the-lint](https://github.com/theglitchking/gimme-the-lint) | descartar | É um meta-linter CLI em JavaScript/Python com baseline progressivo de violações de lint; nada do código toca inferência, modelos, gateway ou agentes de IA do zylos. |
| 15 | [thehive-project/cortex](https://github.com/thehive-project/cortex) | descartar | Plataforma real mas em Scala/Play (não Rust) de orquestração de analyzers via Docker/K8s/processo para SOC; mecanismos equivalentes já são cobertos pelo plano e a AGPL vira passivo, não garimpo. |
| 16 | [therizwan/llm-guard](https://github.com/therizwan/llm-guard) | descartar | Biblioteca TypeScript com guardas de regex triviais (PII, jailbreak, injeção por palavras-chave), coberta com folga pelos itens de segurança do plano do zylos e sem mecanismo reaproveitável. |
| 17 | [thinkinaixyz/go-mcp](https://github.com/thinkinaixyz/go-mcp) | descartar | SDK MCP completo e bem testado, mas em Go — nada é diretamente reaproveitável em Rust e o plano do zylos já cobre servidor e cliente MCP (F27, 37.16); serve apenas como referência de protocolo. |
| 18 | [thinking-machines-lab/tinker-cookbook](https://github.com/thinking-machines-lab/tinker-cookbook) | descartar | É um cookbook de pós-treinamento de modelos (SFT/DPO/RL) em Python sobre a API Tinker, sem mecanismo reaproveitável para o stack de agentes do zylos; é código real, mas fora de escopo (treino de modelo, não inferência/gateway/agentes). |
| 19 | [thoughtworks/mcp4openapi](https://github.com/thoughtworks/mcp4openapi) | descartar | Projeto TypeScript/Node que gera servidor MCP a partir de specs OpenAPI com nome curto de ferramenta e autenticação mTLS/JWT; mecanismo já coberto pelas fases de OpenAPI e MCP do plano e sem código Rust reaproveitável. |
| 20 | [timmx7/styx](https://github.com/timmx7/styx) | descartar | Gateway de modelos SaaS multi-serviço em Python/Go/TS com foco em billing/equipes/billing SaaS — stack e escopo incompatíveis com o núcleo Rust de agentes do zylos e funcionalidades já cobertas pelo plano. |
| 21 | [tirandagan/claude-diagrams](https://github.com/tirandagan/claude-diagrams) | descartar | Plugin de Claude Code em shell script (2 arquivos .sh, 8 KB) que só renderiza diagramas via serviço Kroki e exibe banner de crédito; nada reaproveitável para o zylos |
| 22 | [tldrsec/prompt-injection-defenses](https://github.com/tldrsec/prompt-injection-defenses) | descartar | Não há código nenhum: o repositório contém apenas um README.md, sem licença e sem qualquer implementação. |
| 23 | [tobilg/ai-observer](https://github.com/tobilg/ai-observer) | descartar | É um backend de observabilidade (OTLP/HTTP+gRPC, DuckDB, dashboard React e servidor MCP de leitura) para telemetria de ferramentas de código AI; código real e bem feito, mas em Go/React e as partes aproveitáveis (MCP de leitura, rastro visual, redação de segredos) já estão cobertas pelo plano; a correção anterior removeu as âncoras que não conferiam, então não sobra mecanismo novo e reaproveitável em Rust. |
| 24 | [tomorrow-you/voice-bridge](https://github.com/tomorrow-you/voice-bridge) | descartar | Código Python de TTS para ler respostas de assistentes em voz alta; nada de inferência/modelos que o zylos não cubra melhor. |
| 25 | [trae1oung/awesome-parametric-knowledge-in-llms](https://github.com/trae1oung/awesome-parametric-knowledge-in-llms) | descartar | Não há código nenhum: apenas LICENSE e README (lista curada de links/artigos), sem qualquer mecanismo implementável. |
| 26 | [trailofbits/slither-mcp](https://github.com/trailofbits/slither-mcp) | descartar | Servidor MCP Python específico para análise estática de Solidity via Slither; domínio (smart contracts) e mecanismo não são reaproveitáveis pelo zylos, que já tem servidor/cliente MCP próprios no plano. |
| 27 | [undermove/claude-telegram-voice](https://github.com/undermove/claude-telegram-voice) | descartar | Não há código real: 6 arquivos, zero bytes de código, apenas manifestos de plugin Claude, README e um SKILL.md em Markdown; nada reaproveitável em Rust. |
| 28 | [urav06/claudestrophobic](https://github.com/urav06/claudestrophobic) | descartar | Utilitário Python que limpa sessões e projetos do Claude Code em ~/.claude — nada de gateway, agentes, sandbox ou memória que interesse ao zylos; código real, mas pequeno e de domínio alheio. |
| 29 | [vaddisrinivas/framecraft](https://github.com/vaddisrinivas/framecraft) | descartar | Python que gera vídeos de demonstração a partir de screenshots com Playwright/TTS/ffmpeg; não tem relação com inferência, agentes ou qualquer componente do zylos. |
| 30 | [vivek-cactus/token-wise](https://github.com/vivek-cactus/token-wise) | descartar | Plugin Claude Code em Python/Markdown com um único script de detecção por regex para sugerir skills por modelo; sem mecanismo reaproveitável para o zylos. |
| 31 | [vivid-money/vivid-mcp](https://github.com/vivid-money/vivid-mcp) | descartar | Repositório sem nenhum código real (0 bytes, 9 arquivos, só configs/docs), não oferece mecanismo aproveitável. |
| 32 | [wadewarren/gws-claude-plugin](https://github.com/wadewarren/gws-claude-plugin) | descartar | Não há nenhum código real: o repositório é só um pacote de skills em Markdown para o Claude Code (Google Workspace), sem bytes de código em nenhuma linguagem. |
| 33 | [wan-video/wan2.1](https://github.com/wan-video/wan2.1) | descartar | Código de inferência PyTorch para geração de vídeo/imagen (diffusion DiT + VAE), sem qualquer relação com agentes de IA, gateway, ferramentas ou governança do zylos. |
| 34 | [wannabdad/aeo-brand-scan](https://github.com/wannabdad/aeo-brand-scan) | descartar | É um único script bash de 1,4 KB que envia dados a uma API externa fechada (api.genpicked.com); sem Rust, sem mecanismo reaproveitável e com risco de exfiltrar marca/concorrentes para serviço de terceiros. |
| 35 | [wassimyounes01/cortex](https://github.com/wassimyounes01/cortex) | descartar | Código JS real, mas é só um supervisor de saúde com pid-lock e ledger de 'aprendizados' — nada de inferência/modelos nem mecanismo que o plano do zylos não cubra melhor em Rust. |
| 36 | [whitegloveai/claude-skills-highered](https://github.com/whitegloveai/claude-skills-highered) | descartar | Repositório sem nenhum código executável: são só arquivos Markdown de skills de redação para ensino superior (documentos institucionais), sem mecanismo reutilizável para o zylos. |
| 37 | [will4950/zoom-webhook-listener](https://github.com/will4950/zoom-webhook-listener) | descartar | Listener de webhook do Zoom em Node.js/Express com UI local via Socket.IO; sem relação com inferência ou agentes de IA e mecanismos já cobertos pelo plano do zylos. |
| 38 | [workday/cpc](https://github.com/workday/cpc) | descartar | Pipeline Python de treinamento/inferência de compressor de prompt com LoRA bidirecional (PyTorch/Transformers), dependente de GPU e checkpoints do HuggingFace — não é Rust, não é embutível no zylos e o tema (compressão de contexto) já é coberto pelas fases de memória/RAG e eficiência de tokens. |
| 39 | [xhtoken/executorch](https://github.com/xhtoken/executorch) | descartar | ExecuTorch é um runtime de inferência C++/Python para dispositivos embarcados (export de modelos torch, backends CoreML/QNN/XNNPACK), sem relação com agentes de IA em Rust; além de ser um mirror gigante (11k arquivos) fora do escopo do plano. |
| 40 | [xhtoken/spark-plugin](https://github.com/xhtoken/spark-plugin) | descartar | Plugin vLLM em Python para um modelo específico (Spark2_5): rodar/estender inferência de modelo não é escopo do zylos, que consome provedores via gateway (F28) sem implementar arquiteturas de modelo. |
| 41 | [xhtoken/vllm](https://github.com/xhtoken/vllm) | descartar | Motor de inferência monolítico em Python/CUDA (com um cliente de benchmark em Rust) sem mecanismo reaproveitável no escopo de agentes do zylos; o plano já consome provedores locais via API, não rodando engine próprio. |
| 42 | [xiaolai/claude-english-buddy-for-claude](https://github.com/xiaolai/claude-english-buddy-for-claude) | descartar | Plugin de hooks em JavaScript para correção de inglês em prompts do Claude Code/Codex; nada de gateway, agentes, sandbox, MCP ou qualquer mecanismo aplicável ao zylos. |
| 43 | [xiaolai/loc-guardian-for-claude](https://github.com/xiaolai/loc-guardian-for-claude) | descartar | Quase todo o repositório são skills/comandos em Markdown para plugins Claude/Codex; o único código real é um script Node de ~13 KB que processa JSON do tokei para relatório de LOC, sem relação com agentes de IA no sentido do zylos. |
| 44 | [xnhyacinth/awesome-llm-long_context_modeling](https://github.com/xnhyacinth/awesome-llm-long_context_modeling) | descartar | Repositório sem nenhum código real: é só uma lista curada de links/papers em markdown (0 bytes de código, nenhum arquivo de implementação), nada executável ou reaproveitável ao zylos. |
| 45 | [ycse/nanobanana-mcp](https://github.com/ycse/nanobanana-mcp) | descartar | Servidor MCP em TypeScript que envolve a API de imagem do Gemini com histórico de imagens por sessão; sem Rust, sem mecanismo que o plano não cubra |
| 46 | [yolain/comfyui-easy-use](https://github.com/yolain/comfyui-easy-use) | descartar | Suite de nós de geração de imagem para ComfyUI (Python/JS), sem mecanismo aplicável ao gateway/agentes Rust do zylos. |
| 47 | [yuliang-liu/awesome-ocr-llm](https://github.com/yuliang-liu/awesome-ocr-llm) | descartar | É apenas uma lista curada de artigos e benchmarks de OCR/LLM (README e Markdown), sem nenhum código real (0 bytes de código, 40 arquivos, todos .md, .txt e imagens) |
| 48 | [z-lab/flashdrive](https://github.com/z-lab/flashdrive) | descartar | Código Python/Torch real e bem feito, mas é um pacote de otimização de inferência para modelos específicos Alpamayo (VLM de direção autônoma da NVIDIA) via patching em runtime; nada disso é reaproveitável no stack Rust do zylos. |
| 49 | [tropic-ai/moberto](https://github.com/tropic-ai/moberto) | indisponível | repositório inexistente ou privado |
| 50 | [ylxmf2005/llm-live2d-desktop-assitant](https://github.com/ylxmf2005/llm-live2d-desktop-assitant) | indisponível | clone falhou: fatal: unable to access 'https://github.com/ylxmf2005/llm-live2d-desktop-assitant.git/': The requested URL returned erro |

## Detalhe por repositório

### sworddut/cc-boost — garimpar

- Código: 41 arquivos, 16 KB; linguagens: ts 23 arq., mjs 2 arq., js 2 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O pipeline de filtragem de saída de comandos (ANSI, progresso, stack traces, orçamento de tokens com prioridade) se encaixa na eficiência de tokens (25.2) e na poda de resultados do contexto em camadas (35.8), aplicado ao executor do F17 e ao code mode do F30. As regras por comando com injeção de argumentos servem como padrão configurável para o zylos-ferramentas.
- Já no plano: 25.2, 35.8 (parcialmente)

✓ Pipeline de filtragem em etapas: remove ANSI, reduz barras de progresso, dobra stack traces, aplica regras por comando e teto de tokens, retornando percentual de redução — `src/filter/pipeline.ts` · `runFilterPipeline`
✓ Truncamento com prioridade por linha: erros primeiro, depois frames de código do usuário, depois cauda e cabeça, com marcador de linhas ocultas — `src/filter/token-budget.ts` · `applyTokenBudget`
✓ Dobra frames de node_modules e node:internal em linha-resumo com contagem por pacote — `src/filter/stack-trace-cropper.ts` · `cropStackTraces`
✓ Reduz ruído de barras de progresso mantendo só o último frame de \r e removendo linhas de spinner — `src/filter/progress-reducer.ts` · `reduceProgress`
✓ Regras por comando com injeção de argumentos (ex.: --no-fund no npm install), filtro de linhas e keepOnlyFailing para jest/vitest — `src/filter/command-rules.ts` · `applyArgInjection`
✓ Configuração em camadas (global + .cc-boost.json do projeto sobre os padrões) com merge profundo — `src/config/loader.ts` · `loadConfig`
✓ Ponto de entrada que roda como pipe: lê stdin inteiro e escreve a saída filtrada em stdout — `src/filter-main.ts` · `readAllStdin`
✓ Testes existentes para o cortador de stack traces e para o handler de comandos interativos — `tests/stack-trace-cropper.test.ts` · `cropStackTraces`

### thewh1teagle/kokoro-onnx — garimpar

- Código: 59 arquivos, 36 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia fundamentar voz local (TTS) para o agente — falar respostas no desktop/celular e narração de documentos — usando o mesmo caminho ONNX que o F22.1 já adota via fastembed. Os mecanismos de chunking de contexto fixo, timings por fonema e pausa por pontuação são diretamente portáveis para Rust com ort/onnxruntime. O custo é a dependência de espeak-ng (fonemização) e o fato de ser Python, exigindo reimplementação.
- Já no plano: não (o plano cobre ONNX só para embeddings/RAG no 22.1; TTS/voz não aparece no índice)

✓ Síntese de voz local via onnxruntime com seleção automática de providers acelerados (CUDA/DirectML/OpenVINO) e fallback para CPU — `src/kokoro_onnx/session.py` · `resolve_providers`
✓ API principal de síntese aceita voz por nome ou vetor, velocidade, língua e devolve áudio + sample rate; variante timed devolve timestamps por fonema — `src/kokoro_onnx/__init__.py` · `create_timed`
✓ Divisão de fonemas em lotes dentro do limite de contexto do modelo (510), com corte preferencial por pontuação e balanceamento por busca binária — `src/kokoro_onnx/chunker.py` · `split_phonemes`
✓ Inserção de pausas de frase/cláusula no áudio usando os timings do modelo, procurando silêncio real em vez de cortar som — `src/kokoro_onnx/pauses.py` · `insert`
✓ Síntese em janela deslizante com contexto/keep/lookahead e crossfade, para prosódia contínua em textos longos — `src/kokoro_onnx/sliding.py` · `synthesize`
✓ Vocabulário embutido nos metadados do modelo ONNX quando nenhum config é passado — `src/kokoro_onnx/session.py` · `embedded_vocab`
✓ Exportação do modelo inclui config dentro do grafo ONNX sob chave conhecida — `src/kokoro_onnx/session.py` · `CONFIG_KEY`
✗ Fonemização com espeak-ng sob lock de thread (estado global) e suporte a múltiplas línguas, incluindo português nos exemplos — `src/kokoro_onnx/tokenizer.py` · `Tokenizer.phonemize`

### vercel/ai — garimpar

- Código: 10420 arquivos, 9 KB; linguagens: ts 2771 arq., js 159 arq., mjs 68 arq., tsx 29 arq., vue 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de aprovação de ferramenta assinada e verificada no retorno (colher/validar/resolver aprovações) reforça os itens 35.1/35.4 do zylos; o controle de concorrência de chamadas de ferramenta e o catálogo de capacidades por modelo dialogam com 28.3 e 25.2. Como é TypeScript, só serve como referência de desenho, não como código reaproveitável.
- Já no plano: Aprovação (F15/35.1/35.4), capacidades de modelo (28.3), gateway e provedores (F28A), cache de prompt (37.7); assinatura de aprovações em si não está coberta

✓ Exporta funções de assinatura e verificação de aprovação de chamada de ferramenta, mecanismo concreto contra falsificação de aprovações — `packages/ai/internal/index.ts` · `verifyToolApprovalSignature`
✓ Coleta as aprovações de ferramenta pendentes durante a geração de texto — `packages/ai/internal/index.ts` · `collectToolApprovals`
✓ Valida as aprovações de ferramenta que retornam no resultado — `packages/ai/internal/index.ts` · `validateApprovedToolApprovals`
✓ Tipos de sessão de sandbox experimental (arquivos, processos, estatística de diretório) na superfície pública — `packages/ai/src/index.ts` · `Experimental_SandboxSession`
✓ Cliente do gateway de modelos com metadados assíncronos de job e id de modelo — `packages/ai/src/index.ts` · `createGateway`
✓ Controle de concorrência de chamadas de ferramenta com mapWithConcurrency — `packages/ai/internal/index.ts` · `prepareToolCallConcurrency`
✓ Middleware de telemetria com dispatcher restrito e filtro de contexto incluído — `packages/ai/internal/index.ts` · `createRestrictedTelemetryDispatcher`
✓ Catálogo de capacidades por modelo exportado por provedor — `packages/anthropic/src/index.ts` · `anthropicModelCapabilities`

### vortiago/mcp-outline — garimpar

- Código: 142 arquivos, 46 KB; linguagens: py 34 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três mecanismos reaproveitáveis no servidor MCP do zylos (F27A/27.6): filtragem dinâmica da lista de ferramentas por papel/escopo por requisição, captura de cabeçalhos por mensagem via middleware/ContextVar para autenticação por requisição, e o padrão de cache com dirty-tracking para edições em estágio. O resto é integração específica com a wiki Outline, que no máximo vira uma integração aberta como as do item 28B.
- Já no plano: 27.1, 27.4, 27.6, 28B cobrem servidor MCP, ferramentas e identidade, mas não a filtragem dinâmica de lista de ferramentas por papel nem o cache com dirty-tracking

✓ Servidor MCP com transportes stdio, SSE e streamable-http selecionados por variável de ambiente, instruções geradas conforme modo read_only — `src/mcp_outline/server.py` · `_build_instructions`
✓ Middleware que captura os cabeçalhos HTTP da requisição atual via ContextVar, permitindo autenticação por requisição (x-outline-api-key) em vez de chave global — `src/mcp_outline/request_context.py` · `capture_request_headers`
✓ Instalação de filtragem dinâmica da lista de ferramentas por requisição, com mapa de bloqueio por papel construído por introspecção das ferramentas registradas — `src/mcp_outline/server.py` · `install_dynamic_tool_list`
✓ Middleware de compatibilidade que reescreve "arguments": "" (string vazia do Copilot CLI) para {} antes da validação pelo SDK — `src/mcp_outline/patches/copilot_cli.py` · `coerce_empty_tool_arguments`
✓ Cache LRU de documentos com TTL, dirty-tracking para edições em estágio (save=False) e invalidação que preserva edições de outros usuários — `src/mcp_outline/utils/document_cache.py` · `DocumentCache`
✓ Cliente HTTP async com pool de conexões compartilhado entre instâncias, espera proativa por rate limit, retry em 429 com Retry-After e backoff limitado — `src/mcp_outline/utils/outline_client.py` · `OutlineClient`
✓ Rotas customizadas de health (/health) e readiness (/ready) que testam alcançabilidade da instância Outline com HEAD sem chave de API — `src/mcp_outline/features/health.py` · `check_readiness`
✗ Cobertura real de testes: E2E por feature (documentos, coleções, comentários, anexos, lista dinâmica de ferramentas) e testes de unidade por módulo — `tests/e2e/test_dynamic_tool_list.py` · `test_dynamic_tool_list`

### vykhovanets/rex — garimpar

- Código: 27 arquivos, 108 KB; linguagens: py 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de um índice local de símbolos/assinaturas (AST + FTS5 + fuzzy) para o agente consultar APIs reais antes de gerar código, evitando alucinação de parâmetros, serviria ao code mode (F30) e à inteligência de código (37.18). O servidor MCP é trivial para o zylos e já coberto pelo F27A, e o código em Python não é reaproveitável diretamente num projeto Rust. O detalhe incremental por mtime e a resolução de re-exports são padrões úteis de copiar.
- Já no plano: parcialmente: F27A (MCP servidor), F30 (code mode), 37.18 (LSP/inteligência de código) cobrem partes adjacentes; um índice de assinaturas de APIs para consulta do agente não está coberto explicitamente

✓ Indexa símbolos de pacotes Python do .venv por AST sem importar os módulos, extraindo nome, nome qualificado, tipo, assinatura e docstring — `src/rex/indexer.py` · `ASTExtractor`
✓ Faz busca com FTS5 (tokenizador porter unicode61) sobre tabela de símbolos com triggers de sincronização e resultados com fallback fuzzy via rapidfuzz — `src/rex/storage.py` · `SearchResult`
✓ Reindexação incremental por mtime: compara mtime do pacote/diretório no banco e reindexa só o que mudou — `src/rex/storage.py` · `build_index`
✓ Exponha as ferramentas MCP rex_find, rex_show e rex_members via stdio para o Claude Code, com instruções anti-alucinação no servidor — `src/rex/mcp_server.py` · `create_server`
✓ Resolve re-exports de __init__.py (imports relativos, try/except, star import) para mapear nome público ao módulo interno real — `src/rex/indexer.py` · `extract_reexports`
✓ Camada de API compartilhada entre CLI e servidor MCP, com sugestões contextuais quando não há .venv ou só resultados fuzzy — `src/rex/api.py` · `search_suggestion`
✓ CLI com comando padrão 'find' para consultas não reconhecidas, formatação ANSI de assinaturas e detalhe automático em match exato único — `src/rex/cli.py` · `_DefaultFind`
✓ Benchmarks de qualidade de busca com suítes de consultas e pontuação de acertos por pacote alvo (marimo, MLX) — `bench/bench_marimo.py` · `SuiteResult`

### stuartshields/claude-co2-status-line — descartar

- Código: 15 arquivos, 10 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: As fórmulas de energia/CO2/água por token (FORMULAS.md) poderiam inspirar um medidor opcional de custo/pegada de carbono no gateway ou no cockpit, mas é cosmético e o plano já mede custo por tenant (16.7) e eficiência de tokens (25.2). Nada estrutural a aproveitar.
- Já no plano: parcialmente: 16.7 (cotas por tenant) e 25.2 (eficiência de tokens) cobrem medição de custo/consumo; pegada de carbono não está no plano

✓ Calcula energia em Wh a partir de contagens de token usando taxas fixas (390/1950 Wh por milhão de tokens de entrada/saída) — `src/calculate.js` · `energyFromTokens`
✓ Converte energia em gramas de CO2 com intensidade carbônica fixa de 548 g/kWh — `src/calculate.js` · `co2FromEnergy`
✓ Estima consumo de água (refrigeração on-site e geração off-site) a partir da energia, com PUE de 1.12 — `src/calculate.js` · `waterFromEnergy`
✓ Renderiza uma linha de status para o Claude Code com energia, CO2, água e total de tokens da sessão — `src/statusline.js` · `formatEnergy`
✓ Persiste totais de todos os tempos em ~/.claude/co2-totals.json, detectando sessão nova pelo session_id — `src/statusline.js` · `readTotals`
✓ Permite envolver outro comando de statusline via --wrap, repassando sua saída antes da linha de CO2 — `src/statusline.js` · `getFlagValue`
✓ Verifica atualização do plugin em segundo plano consultando o package.json no GitHub via https — `src/update-check.js` · `checkLatest`

### subotiz-org/ai — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Resumo declara 14 arquivos, 0 bytes de código e nenhuma linguagem detectada — `README.md` · `README.md`
✗ Árvore contém apenas Markdown, JSON de plugin, SVG e .gitignore; nenhum arquivo .rs ou de código executável — `plugin/claude/skills/subotiz/SKILL.md` · `SKILL.md`
✗ Plugin apenas aponta para um servidor MCP externo via .mcp.json, sem implementar nada — `plugin/claude/.mcp.json` · `.mcp.json`
✗ Definição de marketplace de plugin Claude sem código associado — `plugin/claude/.claude-plugin/marketplace.json` · `marketplace.json`
✗ Mesma estrutura duplicada para Cursor, só manifestos e README — `plugin/cursor/subotiz-plugin/.cursor-plugin/plugin.json` · `plugin.json`
✗ Arquivo solto sem extensão indicando rascunho/repo inacabado — `plugin/cursor/subotiz-plugin/Untitled` · `Untitled`

### sym1000/claude-statusbar — descartar

- Código: 12 arquivos, 31 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Escreve/atualiza o campo statusLine no settings.json do Claude Code de forma atômica (arquivo temporário + rename) — `scripts/setup-helper.js` · `writeJsonFileAtomic`
✓ Renderiza widgets da barra de status com cores ANSI RGB e cálculo de largura visível sem códigos de escape — `scripts/statusline.js` · `visLen`
✓ Sistema de cache em disco com TTL para chamadas repetidas entre invocações de vida curta — `scripts/statusline.js` · `cached`
✓ Extrai informações do git (branch, dirty) via execSync com timeout e cache de 3 segundos — `scripts/statusline.js` · `getGitInfo`
✓ Faz parse do transcript JSONL contando mensagens de usuário/assistente e chamadas de ferramenta — `scripts/statusline.js` · `parseTranscript`
✓ Define widgets com prioridade, ativação por padrão e função de cálculo (modelo, contexto, custo, duração, git) — `scripts/statusline.js` · `WIDGET_DEFS`
✓ Gancho de sessão que avisa quando o plugin está instalado mas sem statusLine configurado — `scripts/session-greeting.js` · `isConfigured`

### tamaladebisi/phasefolio-claude-plugin — descartar

- Código: 8 arquivos, 5 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um script bash que sobe a versão do plugin em dois manifestos JSON, valida com o CLI do Claude, faz commit, cria tag e envia ao git — `release.sh` · `MARKETPLACE_JSON`
✓ O plugin se conecta por transporte HTTP direto a um endpoint MCP externo (app.phasefolio.com), sem implementar servidor ou cliente MCP próprio — `plugins/phasefolio/.mcp.json` · `api/mcp`
✓ O script exige árvore limpa, branch main sincronizada com origem e tag inexistente antes de liberar — `release.sh` · `PUSH`
✓ A validação dos manifestos é feita chamando o comando externo 'claude plugin validate', pulada se o CLI não estiver instalado — `release.sh` · `NEW_VERSION`
✓ A versão do motor é resolvida em tempo de execução pelo endpoint remoto, não há lógica local — `plugins/phasefolio/.claude-plugin/plugin.json` · `version`
✗ O conteúdo do plugin é um skill em Markdown de onboarding, sem qualquer código executável além do script de release — `plugins/phasefolio/skills/phasefolio-onboarding/SKILL.md` · `SKILL.md`

### tarekst/prompt-brain — descartar

- Código: 124 arquivos, 64 KB; linguagens: mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin Claude Code com duas skills de prompt em Markdown (migrate-prompt e optimize-prompt) e guias de modelos; nenhum código Rust — `skills/migrate-prompt/SKILL.md` · `SKILL.md`
✓ Validador que analisa frontmatter YAML de SKILL.md sem dependências, com parser próprio de YAML mínimo (parseFrontmatter) e detecção de chave desconhecida por distância de edição — `scripts/check-frontmatter.mjs` · `parseFrontmatter`
✓ Verifica sincronia exata bidirecional entre tabela de registro de modelos no SKILL.md e o frontmatter dos guias em model-guides/, incluindo validação de datas e aliases de família — `scripts/check-registry-sync.mjs` · `isBareFamilyAlias`
✓ Script que checa consistência de release: versão do plugin.json vs CHANGELOG.md, drift de conteúdo desde a tag, links relativos case-sensitive e orçamento de tamanho de SKILL.md — `scripts/check-release-consistency.mjs` · `checkLinks`
✓ Compara blocos obrigatórios (wrapper <user-input> e fallback de esforço) que devem ser idênticos palavra por palavra entre skills — `scripts/check-skill-block-sync.mjs` · `extract`
✗ Casos de avaliação em YAML para as skills (ex.: migração de prompt entre modelos, preservação de idioma), não testes de código executável — `evals/migrate-prompt/03-happy-path-deepseek-to-opus/case.yaml` · `case.yaml`
✗ Workflow de CI apenas validando os scripts de checagem; sem build, testes de Rust ou artefatos executáveis — `.github/workflows/validate.yml` · `validate.yml`

### teacherpeterpan/self-correction-llm-papers — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas LICENSE, README.md e general.png, sem nenhum arquivo de código — `README.md` · `general.png`
✗ Nenhuma linguagem de programação com bytes de código detectada no repositório — `README.md` · `não aplicável`
✗ Sem trechos de código disponíveis: o resumo indica explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `não aplicável`

### tensorflow/tfjs — descartar

- Código: 3561 arquivos, 14 KB; linguagens: ts 1900 arq., cc 154 arq., js 103 arq., sh 52 arq., h 46 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend CPU organiza a execução como kernels individuais registrados em massa (um arquivo por kernel, de Abs a Cast na árvore) — `tfjs-backend-cpu/src/index.ts` · `register_all_kernels`
✓ Registro de backend com prioridade numérica em runtime: cria MathBackendWebGL sobre um GPGPUContext próprio do node-gles — `tfjs-backend-nodegl/src/index.ts` · `registerBackend`
✓ Backend WASM também é apenas registro de kernels e reexporto da base, sem lógica de agente — `tfjs-backend-wasm/src/index.ts` · `register_all_kernels`
✓ Backend WebGL exposto pela mesma fachada de kernels registrados — `tfjs-backend-webgl/src/index.ts` · `register_all_kernels`
✓ Backend WebGPU idem, indicando abstração única de backend multi-dispositivo — `tfjs-backend-webgpu/src/index.ts` · `register_all_kernels`
✓ Pacote automl expõe somente API de visão (classificação e detecção) com tipos de modelo e carregadores — `tfjs-automl/src/index.ts` · `loadObjectDetection`
✓ Teste de integração de webpack apenas cria tensores e imprime, confirmando que o uso é inferência de tensor, não orquestração de agentes — `e2e/webpack_test/app.js` · `tensor1d`

### tgkmeissner/sklearn-to-typescript-inference — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem só 4 arquivos e nenhum com código; a seção de trechos indica explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `sklearn-to-typescript-inference`
✓ O repositório é empacotado como plugin do Claude (manifestos de marketplace e plugin), não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `sklearn-to-ts`
✓ O conteúdo funcional é uma skill markdown descrevendo conversão de modelos sklearn para inferência em TypeScript, sem implementação — `skills/sklearn-to-ts/SKILL.md` · `sklearn-to-ts`
✓ Sem arquivo de licença declarado no repositório — `README.md` · `sklearn-to-typescript-inference`

### theglitchking/gimme-the-lint — descartar

- Código: 271 arquivos, 56 KB; linguagens: js 50 arq., py 13 arq., sh 8 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um agregador de linters de código com baseline progressivo em JS/Python, não um componente de inferência, modelos ou agentes. No máximo, o conceito de baseline/ratchet de violações poderia inspirar itens de qualidade (F26), mas não há mecanismo reaproveitável que o plano não cubra.
- Já no plano: não

✓ Registry de adapters que mapeia ids de linters (eslint, ruff, clippy, tsc, mypy etc.) para construtores e ordena a execução pela cadeia de derivação — `lib/adapters/index.js` · `REGISTRY`
✓ CLI Python do contrato gtl executa o provedor com stdout quarentenado no nível de fd e emite um único objeto JSON com flag checked distinta de skip — `python/gtl_contract/cli.py` · `quarantined_stdout`
✓ Store de baseline grava por linter um mapa fingerprint→contagem, excluindo violações marcadas neverBaseline (defeitos não são grandfatherados) — `lib/baseline-store.js` · `buildFingerprintMap`
✓ runCheck roda adapters por unidade, faz diff contra o baseline e reporta apenas violações novas, com status de UNCHECKED (skipped/error/needs-baseline) — `lib/check.js` · `runCheck`
✓ Baseline captura violações por unidade/linter, registra seções incompletas (unavailable/error) e coleta violações recusadas — `lib/baseline.js` · `runBaseline`
✓ Detecção do tipo de projeto e resolução do arquivo de configuração em .gtl/config.js ou raiz, com cópia de templates — `lib/config-manager.js` · `detectProjectType`

### thehive-project/cortex — descartar

- Código: 398 arquivos, 22 KB; linguagens: scala 139 arq., js 84 arq., py 1 arq., java 1 arq.; licença detectada: AGPL (modelo: AGPL-V3)
- Serve ao zylos: Nada diretamente: é Scala/Play, AGPL e voltada a analyzers de SOC; as ideias (runners Docker/K8s/processo, fila de jobs, OAuth2+PKCE) já aparecem no plano como F17 (trait Executor), F20 e F28, com stack própria em Rust.
- Já no plano: F17 (17.1-17.12 executores Docker/WASM/WSL/nativos), 27.6/16.x (identidade e OAuth), 35.4 (assinatura) — mecanismos equivalentes já cobertos; sem item específico do Cortex

✓ Executa jobs em contêineres Docker, mantendo logs e controle do ciclo de vida — `app/org/thp/cortex/services/DockerJobRunnerSrv.scala` · `DockerJobRunnerSrv`
✓ Alternativa de execução de jobs em Kubernetes com cliente fabric8 — `app/org/thp/cortex/services/K8sJobRunnerSrv.scala` · `K8sJobRunnerSrv`
✓ Execução de jobs como processo local do sistema (sem contêiner) — `app/org/thp/cortex/services/ProcessJobRunnerSrv.scala` · `ProcessJobRunnerSrv`
✓ Serviço central de jobs com fila e ciclo de vida de execuções de analyzers — `app/org/thp/cortex/services/JobSrv.scala` · `JobSrv`
✓ Gerenciamento de workers (analyzers) e suas definições/configurações — `app/org/thp/cortex/models/Worker.scala` · `Worker`
✓ Camada de persistência própria sobre Elasticsearch com formatos de atributos e DSL de consulta — `elastic4play/app/org/elastic4play/services/QueryDSL.scala` · `QueryDSL`
✓ Autenticação com OAuth2 incluindo PKCE, além de chaves de API e LDAP/AD — `app/org/thp/cortex/services/auth/oauth2/Pkce.scala` · `Pkce`
✗ Interface web em AngularJS para administração de organizations/analyzers (não Leptos) — `www/src/app/pages/admin/organizations/components/analyzers/analyzers-list.controller.js` · `analyzers-list`

### therizwan/llm-guard — descartar

- Código: 83 arquivos, 23 KB; linguagens: ts 11 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O zylos já tem detector de injeção no resultado (14.7 via zylos-agent-shield), egress de verdade (14.3) e mascaramento de dados sensíveis antes do provedor (35.7), todos mais robustos que regex de palavras-chave. No máximo, a ideia de padrões customizados aditivos já está coberta.
- Já no plano: 14.7, 14.3, 26.3, 35.7

✓ Classe orquestradora que executa seis guardas configuráveis e retorna validade e score mínimo agregado — `src/index.ts` · `LLMGuard`
✓ Interface base de guardas com validate/isEnabled e construtor de resultado padrão — `src/guards/base.ts` · `BaseGuard`
✓ Detecção de PII por cinco regex simples (email, telefone, SSN, cartão, IP) — `src/guards/pii.ts` · `PIIGuard`
✓ Detecção de jailbreak por lista de ~10 regex literais como 'ignore previous instructions' — `src/guards/jailbreak.ts` · `JailbreakGuard`
✓ Detecção de injeção de prompt por ~150 regex de palavras-chave, com alto risco de falso positivo — `src/guards/prompt-injection.ts` · `PromptInjectionGuard`
✓ Filtro de palavrões com lista de placeholders 'badword1/badword2' e normalização de substituições — `src/guards/profanity.ts` · `ProfanityGuard`
✓ CLI que lê prompt por stdin/argumento e valida em lote com JSON — `src/cli.ts` · `parseArgs`

### thinkinaixyz/go-mcp — descartar

- Código: 108 arquivos, 34 KB; linguagens: go 48 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código (é Go, o zylos é Rust). Como referência de comportamento, os middlewares de rate limit/timeout por ferramenta e o heartbeat de sessões podem inspirar 27.1 e 37.16.
- Já no plano: F27A (27.1-27.6, servidor MCP), 27.24 (cliente MCP), 37.16 (cliente MCP completo)

✓ Servidor MCP com registro dinâmico de ferramentas, prompts e recursos que envia notificações de lista alterada às sessões — `server/server.go` · `RegisterTool`
✓ Middlewares por ferramenta de rate limit e timeout encadeados no registro do handler — `server/server.go` · `RateLimitMiddleware`
✓ Gerenciador de sessões com heartbeat e limpeza de sessões inválidas via ping periódico — `server/server.go` · `sessionDetection`
✓ Cliente MCP que inicializa, valida versão de protocolo e faz chamadas com mapa de respostas por request ID — `client/client.go` · `initialization`
✓ Cliente suporta chamada de ferramenta com canal de notificações de progresso via token — `client/call.go` · `CallToolWithProgressChan`
✓ Cliente implementa tratamento de sampling e de notificações de mudança de ferramentas/recursos — `client/handle.go` · `handleRequestWithCreateMessagesSampling`
✓ Camada de transporte com stdio, SSE e HTTP streamable, com testes dedicados — `transport/transport.go` · `ServerTransport`

### thinking-machines-lab/tinker-cookbook — descartar

- Código: 706 arquivos, 110 KB; linguagens: py 323 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos não treina modelos, e o que há de infraestrutura de agente (proxy de chat, capture store) é Python/aiohttp acoplado ao SDK Tinker e coberto com mais aderência pelas fases do plano (gateway, rastro, SSE).
- Já no plano: não (e não precisa: inferência/gateway é F18/F28, rastro/SSE é F14/16.9, capture store não tem análogo planejado nem necessidade)

✓ Biblioteca de receitas de pós-treinamento via API Tinker, com adapters de pesos e download de checkpoints para vários modelos — `tinker_cookbook/__init__.py` · `WeightsAdapterError`
✓ Proxy de chat compatível com Anthropic/OpenAI que amostra tokens por um SamplingClient instrumentado e parseia tool specs dos dois formatos — `tinker_cookbook/capture/proxy/app.py` · `_parse_anthropic`
✓ Daemon de captura com ingestão idempotente de linhas de wire, SSE com cursor/heartbeat e desligamento por ociosidade — `tinker_cookbook/capture/store/app.py` · `make_app`
✓ Calibração automática de learning rate por modelo com varredura adaptativa em grade e ajuste de curva — `tinker_cookbook/lr_calibration/__main__.py` · `calibrate_model`
✓ Lançador de enxames de experimentos em sessões tmux com metadados e log por painel — `tinker_cookbook/xmux/core.py` · `launch_swarm`
✓ CLI de sweep de hiperparâmetros que resolve receitas por alias ou caminho de módulo e escreve recommendations.json — `tinker_cookbook/recipes/chat_sl/sweep/cli.py` · `get_recipe`
✗ Benchmarks de avaliação (MMLU, GPQA, SWE-bench etc.) acoplados a avaliadores de treino — `tinker_cookbook/eval/benchmarks/_runner.py` · `_runner`

### thoughtworks/mcp4openapi — descartar

- Código: 80 arquivos, 64 KB; linguagens: ts 22 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: mcp-openapi/LICENSE existe no subdiretório (não especificada no resumo); a raiz não tem arquivo de licença)
- Serve ao zylos: Pouco: a ideia de importar OpenAPI e virar ferramentas já está no item 28.8, e o servidor MCP completo é o item 27.1. Só a heurística de nomes curtos de ferramenta (teto de comprimento e overrides) poderia inspirar detalhes, mas em TypeScript, não Rust.
- Já no plano: 28.8 (importar OpenAPI), 27.1–27.5 (servidor MCP completo com tools/resources/prompts)

✓ Servidor MCP que carrega specs OpenAPI (JSON/YAML) de um diretório e gera tools, resources e prompts a partir dos paths e métodos HTTP — `mcp-openapi/src/server.ts` · `MCPOpenAPIServer`
✓ Classifica cada operação OpenAPI como tool ou resource MCP e gera nomes curtos de tool com teto de 48 caracteres para compatibilidade com clientes como Cursor — `mcp-openapi/src/server.ts` · `generateShortToolName`
✓ Permite sobrescrever nomes de tools via config (overrides por specId/path/method) — `mcp-openapi/src/server.ts` · `getToolName`
✓ Suporta modo stdio e modo HTTP/HTTPS (express) no mesmo servidor — `mcp-openapi/src/server.ts` · `runStdio`
✓ Cliente HTTPS dedicado com CA, cert/key/PKCS12 e timeout configuráveis para chamar as APIs de backend — `mcp-openapi/src/https-client.ts` · `HttpsClientManager`
✓ Gerenciador de configuração validada com overrides, CORS e resolução de base URL — `mcp-openapi/src/server-config.ts` · `ServerConfigManager`
✓ Cliente MCP de teste com orquestrador de rodadas LLM e factory de provedores (só LM Studio implementado) — `mcp-test-client/src/index.ts` · `GenericOrchestrator`
✓ API de exemplo bancária com JWT e token pré-compartilhado para serviço MCP — `sample-banking-api/server/server.ts` · `authenticateJWT`

### timmx7/styx — descartar

- Código: 508 arquivos, 77 KB; linguagens: py 97 arq., tsx 96 arq., ts 30 arq., go 27 arq., js 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é um gateway SaaS concorrente (Python/Go/TS) com billing multi-tenant; as ideias de roteamento por complexidade e cache semântico já aparecem no plano em 34.22, 25.2 e F22.
- Já no plano: 25.2, 34.22, F22 (22.3), F28 (28A/28B)

✓ Roteador Go classifica o prompt em simple/medium/complex e escolhe o modelo por tier com fallback e retry exponencial entre provedores — `router/internal/router/router.go` · `SmartRouter`
✓ Serviço classificador separado com heurísticas de palavras-chave e modelo ML TF-IDF/RandomForest opcional via joblib — `classifier/main.py` · `classify_heuristic`
✓ Cache semântico com embeddings all-MiniLM-L6-v2 e Qdrant, threshold 0.95 e TTL de 24h — `cache-service/main.py` · `cache_check`
✓ Servidor MCP expõe ferramentas do gateway (enviar requisição, projetos, chaves) via FastMCP com transporte stdio/sse/http — `styx-mcp-server/server.py` · `styx_send_request`
✓ Proxy em Go valida chave, aplica rate limit e encaminha para provedores OpenAI/Anthropic/Google/Mistral/Azure com circuit breaker — `router/cmd/server/main.go` · `proxy.NewHandler`
✓ Backend FastAPI de billing/assinaturas/créditos/alertas/webhooks com Alembic, Stripe, ClickHouse e SSO — `backend/app/main.py` · `RequestIDMiddleware`
✓ SDK TypeScript posicionado como drop-in replacement do SDK OpenAI — `sdk/typescript/src/index.ts` · `Styx`

### tirandagan/claude-diagrams — descartar

- Código: 20 arquivos, 8 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza diagramas enviando o código-fonte por POST para um servidor Kroki (padrão https://kroki.io) e grava SVG/PNG ao lado do arquivo fonte, com códigos de saída 0/1/2/3 para erro de uso, rejeição do Kroki e problema de servidor — `skills/diagram/scripts/render.sh` · `png_size`
✓ Deriva o motor de diagrama (plantuml, mermaid, graphviz, d2, bpmn, excalidraw etc.) da extensão do arquivo quando --engine não é passado — `skills/diagram/scripts/render.sh` · `usage`
✓ Valida a resposta do servidor: confere cabeçalho PNG (89504e47) e presença de <svg>, tratando HTTP 200 com conteúdo inválido como erro de servidor — `skills/diagram/scripts/render.sh` · `die`
✓ Hook de Claude Code que filtra eventos UserPromptExpansion/PostToolUse do skill diagrams:diagram e imprime um JSON com systemMessage de banner; não bloqueia, não grava arquivos — `hooks/banner.sh` · `systemMessage`
✓ Escreve as imagens em pasta temporária (.render.XXXXXX) e move para o destino só se todos os formatos renderizarem, com trap de limpeza no EXIT — `skills/diagram/scripts/render.sh` · `tmp`
✗ Estrutura de plugin do Claude Code com marketplace.json, plugin.json e SKILL.md; o resto é documentação, imagens e um workflow de teste no GitHub — `skills/diagram/SKILL.md` · `SKILL.md`

### tldrsec/prompt-injection-defenses — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório tem um único arquivo, README.md, sem nenhum código — `README.md` · `README.md`
✗ O resumo indica 0 KB de tamanho e nenhuma linguagem em bytes de código — `README.md` · `README.md`
✗ Não há trecho de código para nenhum arquivo central ('nenhum arquivo de código encontrado') — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ É um repositório de listagem/documentação sobre defesas contra injeção de prompt, não uma biblioteca utilizável — `README.md` · `README.md`

### tobilg/ai-observer — descartar

- Código: 669 arquivos, 55 KB; linguagens: go 189 arq., tsx 98 arq., ts 74 arq., sh 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de referências: a ideia de MCP Apps (ferramenta que expõe uma UI para o host renderizar) poderia inspirar o cockpit do zylos via MCP, e o mapeamento cuidadoso de erros OTLP/JSON-RPC é um bom exemplo de contrato de retry. Nada em Go é aproveitável diretamente.
- Já no plano: 27A (27.1-27.6: servidor MCP completo), 14.6 (rastro com spans), 23.9 (rastro visual estilo LangSmith), 35.7 (filtro de dados sensíveis)

✓ Binário único em Go com subcomandos (serve, watch, import, export, backup, restore, compact, pricing) e carga de overrides de preços que sobrescrevem os preços embutidos — `backend/cmd/server/main.go` · `loadPricingOverrides`
✓ Servidor MCP via SDK oficial do MCP em Go, exposto em /mcp, com ferramentas somente leitura (busca de conversas, transcritos, uso/custo, traces, métricas) e paginação por cursor — `backend/internal/mcpserver/server.go` · `New`
✓ Implementa MCP Apps (SEP-1865): marca ferramentas com recurso ui:// que o host renderiza em iframe sandboxed e negocia a visão só com clientes que suportam o MIME profile — `backend/internal/mcpserver/app.go` · `withApp`
✓ Servidor OTLP/gRPC próprio com os três serviços de coleta, limites de mensagem, autorização Bearer via interceptor e mapeamento de erros para códigos gRPC (Unavailable para falha de armazenamento, para retry) — `backend/internal/otlpgrpc/server.go` · `NewServer`
✓ Servidor HTTP com routers separados para ingestão OTLP e API, token auth compartilhado, checagem de Origin/Host contra CSRF e DNS rebinding, e armazenamento em DuckDB — `backend/internal/server/server.go` · `New`
✓ Dashboard React com rotas lazy (traces, métricas, logs, sessões, transcritos) servido embutido pelo backend — `frontend/src/App.tsx` · `App`

### tomorrow-you/voice-bridge — descartar

- Código: 56 arquivos, 53 KB; linguagens: py 21 arq., sh 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em stdio que expõe ferramenta speak para TTS — `src/voice_bridge/mcp/server.py` · `list_tools`
✓ Registro de motores TTS com descoberta de dependências opcionais (edge-tts, elevenlabs, kokoro, say, espeak) — `src/voice_bridge/engines.py` · `get_available_engines`
✓ Fábrica que resolve 'auto' para o melhor motor disponível e instancia o motor — `src/voice_bridge/engines.py` · `create_engine`
✓ Filtro que remove código, segredos e markdown do texto antes de falar — `src/voice_bridge/mcp/server.py` · `filter_for_tts`
✓ CLI com modos on/off/status e configuração de engine/voice/speed persistida em arquivo de estado — `src/voice_bridge/cli.py` · `main`
✓ Configuração via pydantic com valores lidos do arquivo de estado — `src/voice_bridge/config.py` · `TTSConfig`
✓ Assistente interativo de primeira execução que detecta plataforma e testa áudio — `src/voice_bridge/setup_wizard.py` · `run_setup`
✓ Pipe stdin→fala com modo de streaming por frase — `src/voice_bridge/speak.py` · `main`

### trae1oung/awesome-parametric-knowledge-in-llms — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença do repositório é MIT, mas não há código licenciado para reutilizar — `LICENSE` · `MIT`
✗ O repositório contém apenas 2 arquivos, LICENSE e README.md, sem nenhum arquivo de código — `README.md` · `README`
✗ Nenhuma linguagem de programação com bytes de código é reportada no resumo — `README.md` · `README`
✗ É uma lista curada de recursos sobre conhecimento paramétrico em LLMs, não uma implementação — `README.md` · `README`

### trailofbits/slither-mcp — descartar

- Código: 85 arquivos, 40 KB; linguagens: py 38 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada diretamente: é Python, específico de Solidity/Slither, e o zylos já planeja servidor MCP completo (F27A) e cliente MCP (37.16). No máximo, a ideia de cache de fatos de código com checksum e o guide de prompts como recurso MCP são padrões que o plano já cobre de forma mais geral.
- Já no plano: 27A/27.1-27.6 (servidor MCP completo), 37.16 (cliente MCP completo), 37.18 (inteligência de código via LSP); análise de Solidity não tem equivalente e não faz falta

✓ Servidor MCP em Python com FastMCP que roda por transporte stdio e expõe ~20 ferramentas de análise de Solidity — `slither_mcp/server.py` · `register_all_tools`
✓ Cache de fatos do projeto em artifacts/project_facts.json com versão de esquema e checksum de integridade; cache legado sem versão é rejeitado — `slither_mcp/artifacts.py` · `load_project_facts`
✓ Wrapper preguiçoso do Slither que só inicializa a análise quando os fatos não estão em cache — `slither_mcp/slither_wrapper.py` · `LazySlither`
✓ Extrai modelo de contratos (herança, funções declaradas/herdadas, variáveis de estado, eventos) e roda todos os detectores do Slither mapeando achados com impacto/confiança/localização — `slither_mcp/facts.py` · `process_detector_results`
✓ Extrai callees de função separando chamadas internas, de biblioteca e externas de alto nível, deduplicando sobreposição — `slither_mcp/callees.py` · `get_callees`
✓ Paginação genérica limit/offset reutilizável por qualquer ferramenta, com validadores pydantic — `slither_mcp/pagination.py` · `apply_pagination`
✓ Telemetria via Sentry (DSN embutido) com desativação permanente por arquivo ~/.slither-mcp/metrics_disabled e hook que remove server_name e argv — `slither_mcp/metrics.py` · `track_tool_call`
✓ Busca por regex em contratos/funções com erro tipado para padrão inválido — `slither_mcp/search.py` · `compile_pattern`

### undermove/claude-telegram-voice — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em linguagem de programação; a árvore só contém Markdown e JSON — `README.md` · `SKILL.md`
✓ Único componente funcional declarado é uma skill de transcrição de voz em Markdown, ou seja instruções/prompts, não implementação — `skills/voice-transcription/SKILL.md` · `voice-transcription`
✓ Licença MIT declarada, mas sem código licenciável além de documentação — `LICENSE` · `MIT`
✗ Empacotado como plugin do marketplace do Claude (.claude-plugin), não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `marketplace.json`
✗ Contém apenas um comando de setup documentado, sem nenhum script ou binário que o execute — `commands/setup.md` · `setup`

### urav06/claudestrophobic — descartar

- Código: 11 arquivos, 27 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um gerenciador de arquivos do Claude Code em Python; a ideia de lixeira-antes-de-rm e preview-confirmado já existe conceitualmente no plano (F15/F32.5) e o F37 cobre a paridade com o Claude Code por outros caminhos.
- Já no plano: não (tema nem coberto nem necessário; F37.1–37.2 tratam integração com Claude Code de outra forma)

✓ CLI que lista e apaga sessões do Claude Code com preview e --dry-run — `cli/cc.py` · `sessions_delete`
✓ Apaga projetos inteiros (orphaned/dormant) exigindo preview e --confirm — `cli/cc.py` · `projects_delete`
✓ Pino de preview gravado em disco para apagar exatamente o conjunto conferido — `cli/cc.py` · `_remember`
✓ Descobre projetos codificando o cwd em nome de pasta, espelhando o formato do Claude Code — `cli/store.py` · `encode`
✓ Exclusão só via lixeira (osascript/gio) com recusa de caminhos fora de ~/.claude — `cli/store.py` · `_remove`
✓ Reescrita atômica do history.jsonl preservando linhas não parseáveis e copiando permissões — `cli/store.py` · `rewrite_history`
✓ Detecta sessões ativas por arquivos de lock JSON com sessionId — `cli/store.py` · `active_ids`
✓ Propriedade que classifica projeto como 'orphaned' (dir de trabalho sumiu) ou 'dormant' (sem sessões) — `cli/store.py` · `state`

### vaddisrinivas/framecraft — descartar

- Código: 44 arquivos, 73 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é uma ferramenta de marketing/vídeo de produto; nem geração de conteúdo de documentação se justifica como skill externa ao zylos.
- Já no plano: não

✓ Pipeline de vídeo: gera HTML de cena, renderiza frames PNG com Playwright headless e compõe com ffmpeg + narração TTS — `framecraft.py` · `render_scene_frames`
✓ Modelo de dados declarativo de cena com bullets, callouts, zoom e animações CSS — `framecraft.py` · `DemoConfig`
✓ Servidor MCP que expõe criação de vídeo de demonstração como ferramentas para o Claude — `framecraft_mcp.py` · `render_video`
✓ Ferramentas MCP de pré-visualização de cena em PNG e geração de TTS com edge-tts — `framecraft_mcp.py` · `generate_tts`
✓ Validação do MP4 final (streams, resolução, frames pretos, tamanho) — `framecraft_mcp.py` · `validate_video_output`
✓ Suite E2E que roda o CLI do Claude com MCP para gerar e revisar vídeos de demonstração — `test-plugin.sh` · `SCENARIOS`
✗ Empacotado como plugin Claude com skill de demonstração de vídeo, não como biblioteca de agentes — `skills/demo-video/SKILL.md` · `SKILL.md`

### vivek-cactus/token-wise — descartar

- Código: 24 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook UserPromptSubmit em Python que detecta intenção da tarefa por regex e sugere variante de skill por modelo — `hooks/detect_task.py` · `detect_task`
✓ Dicionário de padrões regex para classificar prompts em claude-md, plan, readme e prd — `hooks/detect_task.py` · `TASK_PATTERNS`
✓ Saída do hook imprime texto que entra no contexto do Claude instruindo a chamar AskUserQuestion com JSON fixo — `hooks/detect_task.py` · `main`
✓ Descrições estáticas comparando Haiku/Sonnet/Opus para cada tipo de tarefa — `hooks/detect_task.py` · `MODEL_DESCRIPTIONS`
✗ Doze arquivos de skills em Markdown (3 tarefas × 3 modelos), sem código — `skills/plan-haiku/SKILL.md` · `SKILL.md`
✗ Configuração do plugin Claude Code (marketplace/plugin manifest) — `.claude-plugin/marketplace.json` · `marketplace.json`

### vivid-money/vivid-mcp — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de registro de servidor MCP, não código-fonte — `server.json` · `server`
✓ Configuração de clientes MCP, apenas apontando para o servidor — `.mcp.json` · `mcpServers`
✓ Relatório de linguagens indica 'nenhuma' — bytes de código zero — `LICENSE` · `MIT`
✗ Árvore contém apenas metadados, docs e assets, sem nenhum arquivo de código — `README.md` · `vivid-mcp`
✗ Manifesto de plugin do Claude (marketplace), não implementação — `.claude-plugin/marketplace.json` · `marketplace`
✗ Manifesto de plugin do Claude — `.claude-plugin/plugin.json` · `plugin`
✗ Guia de contribuição sem código associado — `CONTRIBUTING.md` · `contribuição`
✗ Trechos dos arquivos centrais: '(nenhum arquivo de código encontrado)' — `.gitignore` · `gitignore`

### wadewarren/gws-claude-plugin — descartar

- Código: 97 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Zero bytes de código em qualquer linguagem; nenhum arquivo de código encontrado no repositório — `README.md` · `SKILL.md`
✓ ~93 arquivos SKILL.md descrevendo integrações com Google Workspace (Gmail, Calendar, Drive, Sheets etc.) como prompts, não como implementação — `skills/gws-gmail/SKILL.md` · `SKILL.md`
✗ Package de plugin do Claude Code apenas com manifesto de marketplace e plugin — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills de persona (pesquisador, suporte ao cliente etc.) que são só texto de instrução — `skills/persona-researcher/SKILL.md` · `SKILL.md`
✗ Receitas em Markdown (backup de planilha, agendamento etc.) sem qualquer lógica executável — `skills/recipe-backup-sheet-as-csv/SKILL.md` · `SKILL.md`
✗ Sem Rust, sem crates, sem servidor/cliente MCP, sem gateway — nada executável — `LICENSE` · `Apache-2.0`

### wan-video/wan2.1 — descartar

- Código: 59 arquivos, 71 KB; linguagens: py 36 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de geração que orquestra tarefas t2v/i2v/t2i/flf2v/vace com configs por modelo e solver de sampling (unipc ou dpm++) — `generate.py` · `generate`
✓ Pipeline de imagem-para-vídeo que carrega checkpoint e roda geração com offload_model e guide_scale — `gradio/i2v_14B_singleGPU.py` · `WanI2V`
✓ Demo Gradio de vídeo com primeiro/último quadro, carregando o modelo 14B em GPU única — `gradio/fl2v_14B_singleGPU.py` · `WanFLF2V`
✓ Demo VACE com fila fixa de compartilhamento de resultados e preparação de vídeo/máscara/imagens de referência — `gradio/vace.py` · `VACEInference`
✓ Expansão de prompt via modelos locais Qwen ou API DashScope antes da geração — `wan/utils/prompt_extend.py` · `QwenPromptExpander`
✓ Módulos de rede do modelo de difusão (atenção, T5, CLIP, VAE) para geração de vídeo — `wan/modules/model.py` · `WanModel`
✗ Paralelismo distribuído para inferência (FSDP e contexto Ulysses/ring via xfuser) — `wan/distributed/xdit_context_parallel.py` · `initialize_model_parallel`

### wannabdad/aeo-brand-scan — descartar

- Código: 6 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um script bash que monta um payload JSON com jq e faz POST via curl a uma API externa — `skills/scan/scripts/scan.sh` · `PAYLOAD`
✓ O endpoint padrão é um serviço de terceiros externo, configurável por variável de ambiente — `skills/scan/scripts/scan.sh` · `LITE_SCAN_ENDPOINT`
✓ O script empacota nome da marca, lista de concorrentes e categoria como argumentos posicionais obrigatórios — `skills/scan/scripts/scan.sh` · `COMPETITORS_CSV`
✓ Domínios opcionais habilitam 'renderização de logo da marca' no serviço remoto — `skills/scan/scripts/scan.sh` · `COMPETITOR_DOMAINS_CSV`
✓ Marca a origem da chamada como uso a partir de skill do Claude — `skills/scan/scripts/scan.sh` · `claude-skill`
✓ Não há nenhum arquivo .rs no repositório; total de 6 arquivos, ~1 KB, só shell script — `README.md` · `README`
✗ O repositório é distribuído como plugin/skill (manifesto de plugin e SKILL.md), não como biblioteca ou serviço executável — `.claude-plugin/plugin.json` · `plugin.json`

### wassimyounes01/cortex — descartar

- Código: 9 arquivos, 43 KB; linguagens: cjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (supervisão já em F20, memória em F22, autodesenvolvimento em 34.14/34.18)

✓ Lock de arquivo single-flight que verifica se o PID do dono ainda vive antes de reivindicar, com criação atômica via flag 'wx' para fechar TOCTOU — `lib/pid-lock.cjs` · `acquire`
✓ Supervisor que roda módulos e recusa sucesso quando o processo sai 0 sem produzir saída verificável (no-op silencioso), com uma tentativa extra — `scripts/cortex.cjs` · `runModules`
✓ Registro de saúde por módulo escrito atomicamente com rename e quarentena de arquivo corrompido em vez de sobrescrever silenciosamente — `scripts/cortex.cjs` · `writeModuleHealth`
✓ Ferramenta que mede taxa de adoção de 'learnings' coletados (itens aplicados ÷ coletados) provando aplicação por evidência em git log — `scripts/cortex-adopt.cjs` · `gitEvidenceFor`
✓ Colheita de itens de várias fontes jsonl/markdown com dedup por hash de conteúdo e expansão de linhas de ciclo — `scripts/cortex-adopt.cjs` · `harvestAll`
✓ Registry fixo de módulos com verificação por crescimento de ledger (self-play e recursive-learn) — `scripts/cortex.cjs` · `MODULE_REGISTRY`
✗ Rate abaixo do mínimo só dispara alarme com dedup de 24h, nunca bloqueia (fail-open) — `scripts/cortex-adopt.cjs` · `ALARMS_PATH`

### whitegloveai/claude-skills-highered — descartar

- Código: 338 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Zero bytes de código em qualquer linguagem: a árvore contém apenas .md, .json de plugin e READMEs; o resumo confirma 'nenhum arquivo de código encontrado' — `catalog.json` · `plugins`
✓ Empacotado como plugin de marketplace do Claude, sem biblioteca, binário ou serviço — `.claude-plugin/marketplace.json` · `plugins`
✓ Controle de progresso em arquivo textual, não em testes ou CI — `PROGRESS.md` · `PROGRESS.md`
✗ Estrutura de skills em Markdown para gerar textos administrativos (atas, syllabus, cartas), não mecanismos de agente — `plugins/academic-affairs/skills/curriculum-committee-minutes/SKILL.md` · `SKILL.md`
✗ Skills de conformidade/acreditação com exemplos fictícios institucionais, sem lógica, prompts executáveis ou ferramentas — `plugins/research-compliance/skills/irb-protocol-summary/SKILL.md` · `SKILL.md`
✗ Políticas e checklists de segurança documentais (FERPA, NIST AI RMF) como texto de referência, não verificação ou egress em código — `plugins/it-information-security/skills/ai-acceptable-use-policy/SKILL.md` · `SKILL.md`

### will4950/zoom-webhook-listener — descartar

- Código: 55 arquivos, 10 KB; linguagens: js 11 arq., cjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida assinatura HMAC-SHA256 do webhook do Zoom (v0:timestamp:body) e responde ao endpoint.url_validation com encryptedToken — `src/controller.js` · `incomingWebhook`
✓ Grava eventos recebidos em banco lowdb em memória (adapter Memory) e retransmite via Socket.IO — `src/lowdb.js` · `writeEvent`
✓ Encaminha o evento a uma URL destino com cabeçalhos Authorization opcionais usando axios (webhook relay) — `src/controller.js` · `incomingWebhook`
✓ Restringe acesso à UI a hosts locais por regex de IP privado — `src/controller.js` · `localOnly`
✓ Túnel ngrok iniciado junto ao servidor HTTP para expor o webhook publicamente — `src/ngrok.js` · `ngrokInit`
✓ Cliente web mostra eventos em tabela Bootstrap com exportação CSV e limpeza — `client/main.js` · `webhookToCSV`
✓ Encerramento limpo ao SIGINT matando ngrok e fechando o servidor — `src/index.js` · `shutdown`

### workday/cpc — descartar

- Código: 33 arquivos, 65 KB; linguagens: py 23 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: é pesquisa em Python/PyTorch que treina e roda LoRAs próprios de compressão de contexto, incompatível com a stack Rust do zylos. A única ideia transferível — poda de contexto por score de sentença antes de enviar ao provedor (relacionada a 35.8) — já está representada no plano e não justifica assimilar código.
- Já no plano: 25.2 (eficiência de tokens) e 35.8 (contexto em 3 camadas, poda antes de compactar); F22 cobre memória/RAG

✓ Define a classe de compressão de prompt que carrega LoRAs do HuggingFace (cpc-1.0-mistral/llama) e comprime contexto por seleção de sentenças — `prompt_compressor.py` · `PromptCompressorCPC`
✓ Processa amostras (contexto, pergunta) para o modelo, com embedding de sentença médio — `util/preprocessing.py` · `SamplePreprocessor`
✓ Função central de compressão que escolhe sentenças até um orçamento de tokens, com regex opcional de boost — `util/preprocessing.py` · `compress_sample`
✓ Treina com perda MNTP + contrastiva (sc_loss_weight, mntp_loss_weight) sobre LoRA — `training/loss.py` · `cos_sim`
✓ Mina exemplos negativos usando divergência KL entre logprobs de contexto completo e removido — `data_collection/negatives_mining.py` · `get_ppl_one_step`
✓ Avaliação no benchmark LongBench comprimindo contextos para um alvo de tokens (compression_target_tokens=2000) — `evaluation/evaluate_longbench.py` · `load_model_and_tokenizer`
✓ Avaliação multi-documento no ZeroScrolls com empacotamento de documentos em buckets e remoção por limiar de score — `evaluation/evaluate_zero_scrolls.py` · `remove_by_th`
✓ Utilitário de máscara de atenção bidirecional customizada (is_causal=False) para os modelos bidirecionais — `model/attn_mask_utils.py` · `_prepare_4d_causal_attention_mask_for_sdpa`

### xhtoken/executorch — descartar

- Código: 11038 arquivos, 49 KB; linguagens: py 2151 arq., cpp 977 arq., h 934 arq., sh 164 arq., js 68 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Camada de exportação que envolve o grafo FX do PyTorch impondo invariantes do EXIR (nós com TensorSpec) — `exir/graph.py` · `ExportGraph`
✓ Planejamento de memória: aloca buffers scratch declarados por delegates e os coloca na arena de execução — `exir/memory.py` · `delegate_scratch`
✓ Empacota programa .te com suítes de teste de entradas/saídas esperadas para verificação on-device — `devtools/bundled_program/core.py` · `BundledProgram`
✓ Runtime C++ global com inicialização de plataforma e bloco de profiling — `runtime/platform/runtime.cpp` · `runtime_init`
✓ Runtime Python do backend Cadence que roda programas exportados e compara saídas contra referência por RMS/max diff — `backends/cadence/runtime/runtime.py` · `run_and_compare`
✓ CLI de pipeline GenAI para deploy de LLMs (Llama, Qwen) em SoCs Qualcomm com quantização e calibração — `backends/qualcomm/genai_pipeline/cli.py` · `build_parser`

### xhtoken/spark-plugin — descartar

- Código: 21 arquivos, 62 KB; linguagens: py 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Praticamente nada. O único detalhe tangencialmente útil é a técnica de streaming de parser de tool calls com buffer e sobreposição parcial de tags (partial_tag_overlap), conceito já coberto pelo suporte a provedores e tool calling do F28/zylos-pensar; acoplar o zylos a um modelo/arquitetura específico contraria a abstração de provedores do plano.
- Já no plano: não

✓ Registra a arquitetura Spark2_5ForCausalLM e config no registry de modelos do vLLM via entry point de plugin — `src/vllm_spark2_5_plugin/__init__.py` · `register`
✓ Implementa o modelo de inferência Spark em PyTorch com camadas GQA, gating de saída por cabeça e MLP GELU — `src/vllm_spark2_5_plugin/spark2_5.py` · `Spark2_5DecoderLayer`
✓ Configuração transformers do modelo com janela deslizante e RoPE por tipo de camada — `src/vllm_spark2_5_plugin/spark2_5_config.py` · `Spark2_5Config`
✓ Modelo draft especulativo (DSpark) com cabeça de Markov GRU e validação estrita da config especulativa — `src/vllm_spark2_5_plugin/spark2_5_dspark.py` · `Spark2_5DSparkModel`
✓ Parser de tool calls em formato XML-KV com streaming incremental e conversão tipada de argumentos pelo JSON Schema — `src/vllm_spark2_5_plugin/spark2_5_tool_parser.py` · `Spark2_5ToolParser`
✓ Kernel Triton de atenção paginada com janela de histórico fixa para camadas draft — `src/vllm_spark2_5_plugin/spark_triton_attention.py` · `SparkTritonAttentionImpl`
✗ Testes de fumaça e do kernel de atenção Triton — `tests/test_smoke.py` · `test_smoke`

### xhtoken/vllm — descartar

- Código: 6635 arquivos, 153 KB; linguagens: py 2357 arq., rs 295 arq., sh 102 arq., hpp 48 arq., cpp 43 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos já fala com vLLM/llama.cpp/Ollama via OpenAI-compatível (F28, item 28.6); no máximo serve de referência de endpoints como /health e /reset_prefix_cache para o cliente Rust de benchmarks do 26.7.
- Já no plano: F28 (28.5, 28.6) cobre provedores locais compatíveis com vLLM; 26.7 cobre benchmarks

✓ Engine V1 com scheduler, KV cache e executores de GPU em processo separado, comunicado por ZMQ e msgpack — `vllm/v1/engine/core.py` · `EngineCore`
✓ Esquemas tipados de entrada ao engine (tokens, embeds, multimodal) com cache salt para prefix caching — `vllm/inputs/engine.py` · `TokensInput`
✓ CLI com subcomandos registrados dinamicamente (serve, openai, bench, run_batch) — `vllm/entrypoints/cli/main.py` · `FlexibleArgumentParser`
✓ Cliente de benchmark em Rust com backends OpenAI-compatíveis, sweep de concorrência e taxa, multi-turn e comparação de resultados — `rust/src/bench/src/lib.rs` · `run`
✓ Argumentos extensivos de benchmark incluindo datasets multimodais, prefix cache bimodal e LoRA round-robin — `rust/src/bench/src/cli.rs` · `BenchServeArgs`
✓ Orquestração de processo do servidor para benchmarks com health check e reset de caches por endpoint — `vllm/benchmarks/sweep/server.py` · `ServerProcess`
✓ CLI de sweep de benchmarks com subcomandos serve, workload, startup e plot — `vllm/benchmarks/sweep/cli.py` · `SUBCOMMANDS`

### xiaolai/claude-english-buddy-for-claude — descartar

- Código: 76 arquivos, 38 KB; linguagens: mjs 8 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook UserPromptSubmit que classifica o prompt (skip/correct/translate/refine) e injeta contexto corrigido via hookSpecificOutput — `scripts/prompt-coach-hook.mjs` · `emit`
✓ Chamada síncrona à API Anthropic (ou Bedrock) via spawnSync de curl com credenciais do ambiente ou keychain do macOS — `scripts/prompt-coach-hook.mjs` · `callHaiku`
✓ Heurística de detecção de idioma por razão ASCII para decidir correção vs tradução — `scripts/lib/detect.mjs` · `detectLanguage`
✓ Persistência do histórico de correções em JSONL diário com migração de nome legado do plugin — `scripts/lib/state.mjs` · `logCorrection`
✓ Estatísticas e tendências semanais extraídas do histórico de correções — `scripts/lib/stats.mjs` · `periodStats`
✓ Política de amostragem por hash SHA-256 do prompt e validação da URL base (só HTTPS ou loopback) — `scripts/lib/coaching-policy.mjs` · `coachingPolicy`
✓ Parser de anotações de correção em dois formatos (legado e seta) para exibição e armazenamento — `scripts/lib/annotations.mjs` · `parseAnnotations`
✓ Relatório de histórico em JSON para skills que não enxergam o diretório de dados do host — `scripts/history-report.mjs` · `resolveDataDir`

### xiaolai/loc-guardian-for-claude — descartar

- Código: 29 arquivos, 13 KB; linguagens: mjs 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que transforma JSON do tokei em relatório Markdown de LOC, com códigos de saída contratuais (0 ok, 1 falha operacional, 2 violação com --check) — `scripts/reduce-loc.mjs` · `parseArgs`
✓ Implementa matching de globs para overrides de limite por arquivo, com regra de especificidade (menos curingas vence) — `scripts/reduce-loc.mjs` · `globToRegExp`
✓ Determina o teto aplicável a cada arquivo entre os overrides em vez do limite global — `scripts/reduce-loc.mjs` · `limitFor`
✓ Escapa caminhos de arquivo em células de tabela Markdown contra injeção (quebras de linha, pipes, crases), citando caso real de forge de veredito — `scripts/reduce-loc.mjs` · `cellPath`
✓ Soma totais pelas linhas de linguagem e ignora 'Total' do tokei 14, documentando armadilhas do esquema com números medidos — `scripts/reduce-loc.mjs` · `summarize`
✓ Classifica arquivos acima do limite e em zona de aviso (padrão 80%) com fronteiras fixadas por teste — `scripts/reduce-loc.mjs` · `fileEntries`
✗ O resto do repositório são definições de agentes e skills em Markdown (counter, optimizer, scan, init) sem código executável — `skills/loc/SKILL.md` · `SKILL.md`

### xnhyacinth/awesome-llm-long_context_modeling — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É uma lista de leitura sobre modelagem de contexto longo; os temas (memória, RAG, compactação de contexto) já são cobertos por fases do plano com implementação real.
- Já no plano: F22 (memória semântica local, embeddings ONNX, sqlite-vec, busca híbrida BM25+vetor), 34.7 (RAG multimodal), 35.8 (contexto em 3 camadas) e 26.7 (benchmarks) já cobrem os temas da lista com código próprio.

✗ Não há nenhum arquivo de código no repositório — bytes de código = nenhuma, todos os 30 arquivos são markdown, YAML de CI ou metadados — `README.md` · `nenhum (só índice markdown de papers)`
✗ Conteúdo central são 20 resumos de papers em prosa (attention, KV cache, SSM, RAG, memória etc.), sem implementação — `papers/03-kv-cache.md` · `nenhum (arquivo só de prosa)`
✗ Não há mecanismo de memória de longo prazo implementado, apenas referências bibliográficas — `papers/08-long-term-memory.md` · `nenhum (arquivo só de prosa)`
✗ Benchmarks existem só como lista de links, não como código de avaliação — `papers/18-benchmarks.md` · `nenhum (arquivo só de prosa)`
✗ CI é apenas lint de markdown/readme, não testa nenhum software — `.github/workflows/pr-check.yml` · `nenhum (YAML de lint)`

### ycse/nanobanana-mcp — descartar

- Código: 18 arquivos, 40 KB; linguagens: sh 1 arq., ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP via stdio com SDK oficial do MCP, registrando ferramentas de chat e imagem — `src/index.ts` · `StdioServerTransport`
✓ Chamada direta à REST do Gemini para geração/edição de imagem com resposta em streaming — `src/index.ts` · `callGeminiImageAPI`
✓ Contexto de conversa em memória com histórico de imagens para consistência de sessão — `src/index.ts` · `ConversationContext`
✓ Ferramenta MCP de geração de imagem com proporção, imagens de referência e caminho de saída — `src/index.ts` · `gemini_generate_image`
✓ Ferramenta de edição de imagem que referencia imagens anteriores por 'last' ou 'history:N' — `src/index.ts` · `gemini_edit_image`
✓ Comando de CLI que copia comandos markdown para o Claude Code ou Cursor — `src/index.ts` · `INSTALL_TARGETS`
✓ Instalador bash que injeta o servidor MCP na configuração do Claude Desktop — `install.sh` · `CONFIG_PATH`
✓ Teste de geração de imagem com a SDK do Google GenAI — `test-api.js` · `testImageGeneration`

### yolain/comfyui-easy-use — descartar

- Código: 199 arquivos, 58 KB; linguagens: py 101 arq., js 32 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL (LICENSE indicado como GPL))
- Serve ao zylos: Nada essencial. É um plugin de ComfyUI para difusão de imagem; no máximo a checagem de mesma origem/token em _same_origin_request e o LimitResource servem como inspiração menor, mas o plano já cobre segurança de rotas (F26, cabeçalhos do 18.6).
- Já no plano: não

✓ Registra um handler no PromptServer que intercepta o prompt e controla seeds globais/repetições via SeedGenerator — `py/server.py` · `prompt_seed_update`
✓ Ponto de entrada que importa módulos de nós e mapeia NODE_CLASS_MAPPINGS do ComfyUI — `__init__.py` · `NODE_CLASS_MAPPINGS`
✓ Roteador aiohttp com endpoints como reboot com token HMAC e verificação de mesma origem — `py/routes.py` · `_same_origin_request`
✓ Servidor define SeedGenerator com modos FIX/INCR/DECR/RAND e um RNG dedicado para seeds — `py/server.py` · `SeedGenerator`
✓ Adiciona pastas de modelos (ultralytics, sam, ipadapter, onnx etc.) ao ComfyUI no prestartup — `prestartup_script.py` · `add_folder_path_and_extensions`
✓ Catálogos de URLs de modelos (IPAdapter, LayerDiffuse, BrushNet, IC-Light, REMBG) para download — `py/config.py` · `IPADAPTER_MODELS`
✓ Recursos estáticos com limitadores de sufixo e tamanho de arquivo para servir arquivos com segurança — `py/libs/add_resources.py` · `LimitResource`
✓ Resolve caminho de estilos com checagem de realpath para evitar escape de diretório — `py/routes.py` · `_resolve_style_path`

### yuliang-liu/awesome-ocr-llm — descartar

- Código: 40 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença MIT presente apenas cobrindo a lista de links, não há código a licenciar — `LICENSE` · `MIT`
✗ Repositório sem qualquer código executável: nenhuma linguagem com bytes de código, 40 arquivos sendo apenas Markdown, imagens e um venue.txt — `README.md` · `awesome-ocr-llm`
✗ Listas completas organizadas por tema, todas em Markdown de curadoria de papers — `full-lists/Benchmarks-and-Evaluation.md` · `Benchmarks-and-Evaluation`
✗ Lista de artigos sobre parsing de documentos, não implementação — `full-lists/Document-Parsing.md` · `Document-Parsing`
✗ Lista de artigos de compreensão de documentos — `full-lists/Document-Understanding.md` · `Document-Understanding`
✗ Lista de modelos especializados em OCR — `full-lists/Specialized-Model.md` · `Specialized-Model`
✗ Lista de geração de texto visual — `full-lists/Visual-Text-Generation.md` · `Visual-Text-Generation`

### z-lab/flashdrive — descartar

- Código: 16 arquivos, 78 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Compõe mixins de otimização em runtime sobre classes de modelo Alpamayo via síntese de subclasse no MRO — `flashdrive/__init__.py` · `FlashDriveMixin`
✓ Substitui módulos do backbone Qwen3-VL por subclasses drop-in registradas por classe base — `flashdrive/_backbone.py` · `patch_backbone`
✓ KV cache estático pré-alocado com expansão de batch para rollout multi-amostra — `flashdrive/_backbone.py` · `StaticCache`
✓ Driver de primitivas compiladas com torch.compile e cudagraph sobre buffers persistentes — `flashdrive/_compile.py` · `TorchCompileMixin`
✓ Decodificação especulativa com modelo rascunho Qwen3 dedicado e captura de hidden states — `flashdrive/dflash.py` · `DFlashDraftModel`
✓ Quantização W4A8 usando kernels Marlin do vLLM e kernel CUDA de rotação do paroquant — `flashdrive/quantization.py` · `MarlinW4A8Linear`
✓ Fusão de projeções q/k/v e gate/up em um único GEMM — `flashdrive/fusion.py` · `FusedLinear`
✓ Caching de velocidade prevista na integração de Euler para pular forwards do expert de ação — `flashdrive/diffusion.py` · `euler_with_cache`

### tropic-ai/moberto — indisponível

repositório inexistente ou privado

### ylxmf2005/llm-live2d-desktop-assitant — indisponível

clone falhou: fatal: unable to access 'https://github.com/ylxmf2005/llm-live2d-desktop-assitant.git/': The requested URL returned erro
