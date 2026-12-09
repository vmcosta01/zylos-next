# Catálogo — lote 082

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 42 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [hllj/sdd-superpowers](https://github.com/hllj/sdd-superpowers) | garimpar | Pacote de skills/hook do Claude Code (bash+js, nada em Rust), mas os ganchos de laço do agente (portão de spec aprovada antes de planar, validação de memória, injeção de contexto na sessão) são mecanismos concretos que ilustram itens já previstos no plano. |
| 2 | [jkrish/byom-code-review](https://github.com/jkrish/byom-code-review) | garimpar | Plugin JS (não Rust) de revisão de código multi-modelo via OpenRouter com mecanismos concretos e testados (comparação de 2-5 modelos, timeout de straggler, detecção de structured outputs), útil como referência para itens já planejados, não como código |
| 3 | [jordanrendric/claude-video-vision](https://github.com/jordanrendric/claude-video-vision) | garimpar | Servidor MCP real e testado de análise de vídeo/áudio em TypeScript, com mecanismos concretos (extração de frames via ffmpeg, chunking por silêncio, verificação de checksum de modelo Whisper) que podem inspirar itens multimodais e de provedores locais do zylos, embora não seja Rust nem esteja no plano. |
| 4 | [joshua-burnell-1/prompt-squeeze](https://github.com/joshua-burnell-1/prompt-squeeze) | garimpar | Compressor determinístico de prompts em Python com proteção de trechos, redação de segredos e contabilidade de economia — mecanismo concreto e reaproveitável que o plano cobre só parcialmente via 25.2 (eficiência de tokens). |
| 5 | [justvugg/colibri](https://github.com/justvugg/colibri) | garimpar | Engine de inferência C/Python com código real e denso (quantização, MoE, backends GPU, servidor OpenAI, MCP) útil como referência de provedor local, mas não faz parte do escopo Rust do zylos. |
| 6 | [jwrede/llmprobe](https://github.com/jwrede/llmprobe) | garimpar | Ferramenta Go madura de saúde/latência de endpoints LLM (TTFT, tokens/s, limiares, baseline p50, CI gate, MCP stdio) com código real; mecanismo de probe com limiar relativo a baseline é reutilizável e o plano não tem equivalente explícito. |
| 7 | [lambda-brahman/pramana](https://github.com/lambda-brahman/pramana) | garimpar | Código Rust real e testado de memória/RAG local (embeddings ONNX, FTS5, RRF, sqlite-vec, MCP stdio) que serve como referência concreta de implementação, embora o plano já cubra a funcionalidade |
| 8 | [hkuds/lightreasoner](https://github.com/hkuds/lightreasoner) | descartar | Scripts Python de pesquisa em fine-tuning (destilação expert-amateur com rótulos suaves por KL) sem relação com o stack Rust/agentes do zylos. |
| 9 | [hminnnnnn/juicify](https://github.com/hminnnnnn/juicify) | descartar | Sem nenhum código: é só documentação Markdown (skills de prompt para o Claude), nada executável ou reaproveitável em Rust. |
| 10 | [hojonathanho/diffusion](https://github.com/hojonathanho/diffusion) | descartar | Código real e bem escrito de difusão gaussiana (Trecho 1.x) para treinar/gerar imagens no TensorFlow 1 em TPU, sem qualquer mecanismo aproveitável para gateway de modelos, agentes, sandbox, RAG, MCP ou coordenação, e sem arquivo de licença. |
| 11 | [hpdps-group/kvserve](https://github.com/hpdps-group/kvserve) | descartar | Código real e sério, mas é compressão/descompressão de KV cache de GPU (nvCOMP/CUDA/vLLM/Mooncake), totalmente fora do escopo do zylos. |
| 12 | [hsingjui/openai-to-claude](https://github.com/hsingjui/openai-to-claude) | descartar | Proxy FastAPI em Python que converte API Anthropic para OpenAI e vice-versa; funcionalidade já coberta pelo gateway de modelos do zylos e em linguagem diferente do projeto. |
| 13 | [huggingface/accelerate](https://github.com/huggingface/accelerate) | descartar | Biblioteca Python de treinamento distribuído em PyTorch, sem relação com o código Rust do zylos (gateway, agentes, sandbox, cockpit) nem mecanismo reaproveitável que o plano não cubra. |
| 14 | [huggingface/hub-docs](https://github.com/huggingface/hub-docs) | descartar | Repositório de documentação do Hub (Markdown + um gerador TypeScript de páginas de docs), sem mecanismo executável reaproveitável ao núcleo do zylos. |
| 15 | [huggingface/peft](https://github.com/huggingface/peft) | descartar | Biblioteca Python (PyTorch) de fine-tuning com adapters (LoRA, Poly, etc.), sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao plano do zylos. |
| 16 | [huggingface/smollm](https://github.com/huggingface/smollm) | descartar | Scripts Python de pré-treinamento/fine-tuning de modelos e pipelines de dados para treinar os SmolLM; nada disso é componente de agente reutilizável em Rust para o zylos. |
| 17 | [huggingface/spm_precompiled](https://github.com/huggingface/spm_precompiled) | descartar | Código minúsculo e especializado em decodificar o precompiled_charsmap do SentencePiece (trie DoubleArray + regras de normalização NFKC), útil apenas para carregar tokenizadores SPM — nada que o zylos precise. |
| 18 | [huggingface/transformers](https://github.com/huggingface/transformers) | descartar | Biblioteca Python de modelagem/inferência de transformers; nada reaproveitável para um projeto Rust de agentes e o plano já cobre provedores/servidor de modelos por integração. |
| 19 | [hyunmin625/claude-hwp-plugin](https://github.com/hyunmin625/claude-hwp-plugin) | descartar | Servidor MCP em TypeScript para manipular documentos HWP/HWPX coreanos via biblioteca kordoc; domínio (formato Hangul) e pilha (Node/TS) não servem ao zylos, sem licença. |
| 20 | [idea-research/grounded-segment-anything](https://github.com/idea-research/grounded-segment-anything) | descartar | Pipeline Python/PyTorch de segmentação visual (GroundingDINO+SAM) sem qualquer relação com agentes de IA, gateway, MCP, SOAR, sandbox ou qualquer mecanismo do zylos |
| 21 | [imageoptim/libimagequant](https://github.com/imageoptim/libimagequant) | descartar | Biblioteca madura de quantização de imagens RGBA para paletas de 8 bits (pngquant); código real e de alta qualidade, mas sem qualquer relação com agentes de IA, gateway, MCP, RAG ou execução de código do zylos. |
| 22 | [inference-sh/skills](https://github.com/inference-sh/skills) | descartar | Repositório de conteúdo: 141 dos 144 arquivos são SKILL.md/referências em Markdown (guias de prompt e chamadas a CLIs de terceiros); o único código real são 3 scripts bash que apenas invocam o CLI externo `belt app run agent-browser`, sem mecanismo reaproveitável para o zylos. |
| 23 | [intel/neural-speed](https://github.com/intel/neural-speed) | descartar | Runtime de inferência C++/Python (fork de ggml com kernels Bestla JIT) para quantizar e rodar LLMs na CPU; o zylos não implementa inferência própria e consome provedores locais via API, não via biblioteca nativa. |
| 24 | [into-the-intraverse/claude-money-burn](https://github.com/into-the-intraverse/claude-money-burn) | descartar | Script Python único que estima custo de tokens lendo JSONLs locais do Claude Code — utilitário pontual, sem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 25 | [introlix/swiftlet](https://github.com/introlix/swiftlet) | descartar | Reimplementação em PyTorch de Gemma/Gemma2/Gemma3/Qwen com kernels (RoPE, RMSNorm, quantização bitsandbytes), redundante: o zylos consome provedores locais e não roda modelos em Python. |
| 26 | [isaacre/vllm-kvcompress](https://github.com/isaacre/vllm-kvcompress) | descartar | Fork do vLLM (Python/CUDA) com kernels de compressão de KV cache para serving de LLM; nada disso é reaproveitável no zylos, que consome provedores via API e não roda motores de inferência próprios. |
| 27 | [isanthoshgandhi/foresight-engine](https://github.com/isanthoshgandhi/foresight-engine) | descartar | Scripts Python de heurísticas de previsão de futuro para um plugin Claude Code; não é Rust, sem mecanismo reaproveitável ao zylos. |
| 28 | [isanthoshgandhi/venture-capital-intelligence](https://github.com/isanthoshgandhi/venture-capital-intelligence) | descartar | Pacote de skills de análise de venture capital (scripts Python de cálculo financeiro) sem qualquer relação com agentes de IA, gateway, RAG, MCP ou coordenação; nada reaproveitável ao zylos. |
| 29 | [jaace/claude-model-advisor](https://github.com/jaace/claude-model-advisor) | descartar | Não é biblioteca nem código reutilizável: é um plugin de prompt do Claude Code — um hook em shell que injeta um texto fixo de orientação de escolha de modelo/esforço na sessão. |
| 30 | [jamaalx/claude-chat-namer](https://github.com/jamaalx/claude-chat-namer) | descartar | CLI JavaScript utilitária só para listar/renomear/buscar transcrições locais do Claude Code; não é Rust e não traz mecanismo que o plano do zylos já não cubra. |
| 31 | [jay2zxy/open-crab](https://github.com/jay2zxy/open-crab) | descartar | Servidor MCP em JavaScript com 4 ferramentas triviais que só despacham prompts a um LLM local compatível com OpenAI — nada que o zylos (Rust, MCP próprio já no F27) não tenha ou não planeje de forma mais completa. |
| 32 | [jenson500/truinorva-triz](https://github.com/jenson500/truinorva-triz) | descartar | Repositório sem nenhum código real: 60 arquivos, zero bytes de código, apenas SKILL.md e arquivos de referência (CSV/PDF) de metodologia TRIZ |
| 33 | [jsegov/autoresearch-win-rtx](https://github.com/jsegov/autoresearch-win-rtx) | descartar | É um script Python autônomo de pré-treinamento de LLM em GPU RTX (fork simplificado de nanochat), sem relação com agentes de IA, gateway, CLI ou qualquer componente Rust do zylos. |
| 34 | [justinedavemagnaye/the-courtroom](https://github.com/justinedavemagnaye/the-courtroom) | descartar | Não há nenhum código real: 17 arquivos, todos Markdown/JSON de plugin Claude, sem nenhum byte de código-fonte; é só um pacote de prompts/skills de roleplay. |
| 35 | [karpathy/deep-vector-quantization](https://github.com/karpathy/deep-vector-quantization) | descartar | Código real, porém é um VQ-VAE de pesquisa em imagens (CIFAR-10, PyTorch) sem qualquer relação com agentes, gateway, RAG em texto ou infraestrutura do zylos. |
| 36 | [karpathy/hn-time-capsule](https://github.com/karpathy/hn-time-capsule) | descartar | Pipeline Python de nicho (raspa HN de uma data, roda LLM para 'notar' artigos e gera HTML estático); Python, sem licença, e nada do mecanismo é reaproveitável além de um scraper pontual já coberto pelo plano. |
| 37 | [karpathy/nanochat](https://github.com/karpathy/nanochat) | descartar | É um pipeline completo de pré-treino/avaliação de GPT em PyTorch (treino, tokenizer, DDP, evals), não Rust nem infra de agentes; nada reaproveitável ao plano do zylos. |
| 38 | [kawehtaher/deploycheck](https://github.com/kawehtaher/deploycheck) | descartar | Servidor MCP pequeno em TypeScript para checar saúde de deploys/CI/Docker Hub, domínio fora do escopo do zylos e já coberto pelo plano; nada de mecanismo reaproveitável. |
| 39 | [keras870924/stock-analysis-plugin](https://github.com/keras870924/stock-analysis-plugin) | descartar | Não há nenhum código real: apenas plugin.json, marketplace.json, README e um SKILL.md, sem bytes de código em nenhuma linguagem. |
| 40 | [kevdogg102396-afk/djclaude](https://github.com/kevdogg102396-afk/djclaude) | descartar | Não há código nenhum: apenas README.md e SKILL.md, sem bytes de código nem licença, então nada a julgar ou reaproveitar. |
| 41 | [kijai/comfyui-kjnodes](https://github.com/kijai/comfyui-kjnodes) | descartar | Coleção de nós Python/JS para o ComfyUI de geração de imagem/vídeo (difusão, máscaras, LoRA), sem relação com agentes de IA, gateway, CLI, sandbox, MCP ou coordenação de agentes do zylos. |
| 42 | [kjeld-p/pysarif](https://github.com/kjeld-p/pysarif) | descartar | Biblioteca de modelos de dados Python para o formato SARIF, gerada automaticamente a partir do esquema JSON — sem mecanismo de inferência ou agente e não aplicável a um projeto Rust. |
| 43 | [ksegit/version-sentinel](https://github.com/ksegit/version-sentinel) | descartar | Coleção de hooks shell/Python para forçar auditoria de versões de dependências em sessões de agentes (Claude/Codex/Gemini), sem nada em Rust nem mecanismo reaproveitável além do que o plano já cobre. |
| 44 | [kungfusheep/glyph-skill](https://github.com/kungfusheep/glyph-skill) | descartar | Não há código real: 5 arquivos, zero bytes de código, apenas README, plugin.json declarativo e um SKILL.md em Markdown. |
| 45 | [langerrr/distributed-architect](https://github.com/langerrr/distributed-architect) | descartar | Repositório sem nenhum código real: é só documentação Markdown, skills e templates para plugins de Claude/Codex, sem mecanismo executável reaproveitável. |
| 46 | [latiotech/secure-supply-chain-skills](https://github.com/latiotech/secure-supply-chain-skills) | descartar | Pacote só de documentação Markdown (skills/comandos em .md para Claude Code), sem nenhum código real — 34 arquivos, zero bytes de código, nenhum símbolo executável. |
| 47 | [lclm-horizon/a-comprehensive-survey-for-long-context-language-modeling](https://github.com/lclm-horizon/a-comprehensive-survey-for-long-context-language-modeling) | descartar | Não há código algum: o repositório é só um PDF de survey acadêmico com README e imagens, sem qualquer implementação. |
| 48 | [leejet/stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) | descartar | Inferência local de difusão em C++/ggml; o plano do zylos não prevê geração de imagem/vídeo nem motor de inferência próprio. |
| 49 | [leonickson1/swiftlet](https://github.com/leonickson1/swiftlet) | descartar | Runtime de inferência local em Swift/Metal (Apple, Qwen MoE) com código real e denso, mas alheio à pilha Rust multiplataforma do zylos e sem mecanismo reaproveitável não coberto pelo plano. |
| 50 | [kwaipilot/kat-coder-v2.5](https://github.com/kwaipilot/kat-coder-v2.5) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### hllj/sdd-superpowers — garimpar

- Código: 228 arquivos, 32 KB; linguagens: sh 11 arq., js 2 arq., cjs 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de ganchos do laço do agente (portão que nega ação até aprovação explícita, validação estrutural de arquivos de memória, injeção de contexto por evento) servem de referência para os itens 37.3, 37.2 e 32.6/34.20 do plano. O resto é específico de Claude Code e em bash/JS, não reaproveitável como código Rust.
- Já no plano: 37.3, 37.2, 37.12, 32.6/34.20 (memória em camadas e curadoria)

✓ Portão PreToolUse que nega escrever plan.md se spec.md não existir ou não estiver com Status aprovado — `scripts/hooks/pre-write-plan-gate.sh` · `deny`
✓ Validação de arquivos de memória: exige frontmatter YAML com name, description e metadata.type e entrada no índice MEMORY.md — `scripts/hooks/post-write-memory-validate.sh` · `add_issue`
✓ Injeção de contexto no início da sessão com foundation.md, MEMORY.md e a spec ativa (teto de 8000 caracteres) — `scripts/hooks/session-start.sh` · `append_section`
✓ No fim da sessão, marca via arquivo de estado se houve escritas e pede invocar session-wrap para capturar memória e lições — `scripts/hooks/stop.sh` · `STATE_FILE`
✓ Gancho de subagente que extrai título e objetivo da spec ativa e injeta no contexto do subagente — `scripts/hooks/subagent-start.sh` · `OBJECTIVE`
✓ Servidor Node com WebSocket implementado à mão (RFC 6455), autenticação por token de sessão comparado em tempo constante, cookie e cabeçalhos de segurança — `skills/sdd-brainstorm/scripts/server.cjs` · `timingSafeEqualStr`
✓ Gancho PostToolUse que lê um manifesto .claude/integrations.md e anuncia integrações registradas para a skill antes de invocá-las — `scripts/hooks/post-skill-integration-check.sh` · `MATCHES`
✗ Suíte de testes de hooks em bash com fixtures JSON de entrada para cada evento de gancho — `tests/hooks/test_pre_write_plan_gate.sh` · `run_all`

### jkrish/byom-code-review — garimpar

- Código: 37 arquivos, 35 KB; linguagens: mjs 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design para o item 34.11 (conselho multiprovedor com divergência registrada) e para o 37.17 (revisão de código sob pedido): o padrão de comparar N modelos no mesmo diff com custo agregado, timeout de straggler e detecção de suporte a saída estruturada é portável para o gateway Rust. O código em si é JavaScript para plugin do Claude Code, não reaproveitável diretamente.
- Já no plano: 34.11 (conselho multiprovedor), 37.17 (revisão de código), 37.10 (resposta em formato garantido por esquema JSON)

✓ Compara 2 a 5 modelos em paralelo sobre o mesmo diff, com pool de concorrência limitada, timeout de straggler que aborta os atrasados após a primeira sucesso, e agregado de custo/duração por modelo — `plugins/byom-review/scripts/byom-companion.mjs` · `executeMultiModelReview`
✓ Executa tarefas assíncronas com concorrência limitada, AbortController global e timer de straggler rearmado a cada conclusão quando já há sucesso — `plugins/byom-review/scripts/lib/concurrency.mjs` · `asyncPoolWithStragglerTimeout`
✓ Consulta /models do OpenRouter e detecta quais modelos suportam structured_outputs (json_schema), com fallback otimista se o endpoint falhar — `plugins/byom-review/scripts/lib/openrouter.mjs` · `getStructuredOutputSupport`
✓ Resolve o alvo da revisão entre PR (via gh), working tree suja ou diff de branch contra a base detectada (merge-base, log, diff --stat), coletando contexto completo — `plugins/byom-review/scripts/lib/git.mjs` · `resolveReviewTarget`
✓ Interpola templates de prompt (revisão padrão e adversarial) e valida saída contra JSON Schema lido de schemas/review-output.schema.json — `plugins/byom-review/scripts/byom-companion.mjs` · `buildAdversarialReviewPrompt`
✓ Hook de ciclo de vida de sessão do Claude Code que escreve BYOM_SESSION_ID no arquivo de env com escaping de shell — `plugins/byom-review/scripts/session-lifecycle-hook.mjs` · `handleSessionStart`
✓ Parser de argumentos próprio com opções booleanas/valor, aliases curtos, passthrough após -- e tokenizador de string bruta com aspas — `plugins/byom-review/scripts/lib/args.mjs` · `parseArgs`
✓ Encerra árvores de processo de forma multiplataforma (taskkill /T /F no Windows, grupo de processo no Unix) com detecção de processo já morto — `plugins/byom-review/scripts/lib/process.mjs` · `terminateProcessTree`

### jordanrendric/claude-video-vision — garimpar

- Código: 73 arquivos, 46 KB; linguagens: ts 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode servir de referência para o item 34.7 (RAG multimodal: pipeline de fatiamento por estrutura de áudio/vídeo) e para o F22/F28A na parte de modelos locais (Whisper via binário externo com verificação de checksum e VAD). O padrão de servidor MCP com ferramentas tipadas e limpeza de sessões por idade complementa o F27A, mas o código é TypeScript e teria de ser reescrito em Rust.
- Já no plano: parcialmente: 34.7 (RAG multimodal), F22 (memória semântica local), F27A (servidor MCP) e 28.x (provedores locais); nada cobre percepção de vídeo/áudio como ferramenta de agente

✓ Servidor MCP em TypeScript que registra seis ferramentas de vídeo (watch, info, setup, configure, analyze, detail) sobre transporte stdio — `mcp-server/src/index.ts` · `registerVideoWatch`
✓ Extração de frames de vídeo com ffmpeg, fps automático por duração e teto de frames — `mcp-server/src/extractors/frames.ts` · `calculateAutoFps`
✓ Analisadores ffmpeg de cena, preto, silêncio, movimento (Si/Ti) e loudness EBU R128 com parsing dedicado de stderr e de arquivo de metadados — `mcp-server/src/extractors/analyzers.ts` · `parseScdetOutput`
✓ Plano de fatias de áudio guiado por detector de silêncio para transcrição em pedaços paralelos com retry e avisos por chunk — `mcp-server/src/extractors/audio-chunker.ts` · `planChunks`
✓ Transcrição local com whisper.cpp incluindo download de modelo com checksum SHA-256 conhecido, VAD Silero e normalização do JSON de saída — `mcp-server/src/backends/local.ts` · `transcribeWithWhisperCpp`
✓ Backend Gemini API com upload de arquivo, polling até estado ACTIVE, saída JSON estruturada por schema e limpeza do arquivo remoto — `mcp-server/src/backends/gemini-api.ts` · `waitForFileActive`
✓ Medidor offline de consumo de tokens de vídeo usando fórmula de imagem da Anthropic e tiktoken cl100k_base — `mcp-server/scripts/measure-tokens.ts` · `countImageTokens`
✓ Sessões com manifesto por hash do vídeo e limpeza por idade, além de limpeza de downloads expirados — `mcp-server/src/session/manifest.ts` · `SessionManifest`

### joshua-burnell-1/prompt-squeeze — garimpar

- Código: 62 arquivos, 55 KB; linguagens: py 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias de compressão determinística de prompts (proteção de trechos, regras com atribuição, estimativa de custo/energia) podem alimentar o item 25.2 de eficiência de tokens e o F37.7 (cache/otimização de prompt) como referência de regras e de recibo de economia; o padrão de redação de segredos (35.7) e escrita atômica de estado também são aproveitáveis. É Python, então viraria referência/reimplementação em Rust, não dependência.
- Já no plano: 25.2, 37.7, 35.7

✓ Compressor determinístico de prompts com proteção de código, URLs, caminhos e strings entre aspas por substituição de placeholders, e atribuição de regras aplicadas — `skills/prompt-squeeze/scripts/compress.py` · `compress_with_hits`
✓ Registro de regras de compressão aplicadas em sequência sobre o texto — `skills/prompt-squeeze/scripts/compress.py` · `DEFAULT_REGISTRY`
✓ Estimativa de economia em dólares, Wh e CO2e a partir de pricing.json e energy.json, com inflação de tokenizer — `skills/prompt-squeeze/scripts/estimate.py` · `estimate`
✓ Hook de UserPromptSubmit que mede tokens (tiktoken cl100k ou fallback por palavra) e decide nudge/bloqueio por modo e limiar — `hooks/user_prompt_submit.py` · `_process`
✓ Redação de segredos (sk-, ghp_, AKIA, JWT, e-mails) antes de gravar artefatos em disco — `hooks/redaction.py` · `redact`
✓ Cache de pendências por sessão com escrita atômica (temp+os.replace) para desfazer compressão (/sq undo) — `hooks/pending_cache.py` · `write_pending`
✓ Estado de consentimento por sessão persistido com escrita atômica — `hooks/session_state.py` · `write_consent`
✓ Servidor MCP com ferramentas de estatísticas agregadas (personal_stats, team_stats, weekly_report) lendo log local — `mcp/stats_server.py` · `personal_stats`

### justvugg/colibri — garimpar

- Código: 2639 arquivos, 71 KB; linguagens: h 207 arq., py 204 arq., c 38 arq., sh 14 arq., rs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência para F28 (provedores locais): formato de quantização, auto-cap de RAM e detecção de hardware/modelo cabível (item 34.17b) têm mecânica concreta que o plano pode comparar. O servidor OpenAI e o MCP servido localmente são alternativas de arquitetura a medir contra o gateway e o 27A. Nada é reaproveitável como código (C/Python, não Rust).
- Já no plano: F28 (28.1-28.6), 34.17b, F27A

✓ Motor de inferência em C com múltiplos backends de GPU (CUDA, Metal, Vulkan, XDNA) carregados dinamicamente — `c/backend_loader.c` · `backend_loader`
✓ Matmul de referência para pesos quantizados MLX affine (Q4/Q8) com validação de buffer e oracle CPU — `c/affine_quant.h` · `coli_affine_matmul_ref`
✓ Ablação causal por expert de MoE com modos contribution/route-around/module-swap para diagnóstico de roteamento — `c/abl.h` · `abl_set_item`
✓ Servidor local compatível com API OpenAI servindo o motor de inferência — `c/openai_server.py` · `Handler`
✓ Servidor MCP em Python integrado ao motor — `c/mcp_server.py` · `server`
✓ Servidor proxy da UI com proteções contra DNS rebinding, verificação de Origin/Host e sessão via cookie HttpOnly — `ui/server.py` · `Handler`
✓ App desktop Tauri que localiza o binário `coli`, gerencia ciclo de vida do gateway e injeta Python embutido — `desktop/src-tauri/src/lib.rs` · `find_coli`
✓ Escolha de modelo conforme hardware/RAM disponível para inferência local com orçamento de RAM — `c/scripts/run.sh` · `RAM_GB`

### jwrede/llmprobe — garimpar

- Código: 80 arquivos, 23 KB; linguagens: go 27 arq., sh 3 arq., py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de sonda de saúde com TTFT/throughput, limiares multiplicadores sobre baseline p50 e oportuno status degraded pode virar verificação de provedores no gateway do zylos (diagnóstico tipo 'zylos doutor' e descoberta do F28). O formato JSONL/baseline serve de referência para métricas de provedores; o servidor MCP é só wrapper, o plano já cobre MCP (27A/37.16).
- Já no plano: parcial: F28.5 (descoberta de provedores) e 17.8/GET /sistema/executores cobrem diagnóstico, mas não há fase para sondas de saúde/latência de provedores de modelo

✓ Classifica status por limiares absolutos e multiplicadores sobre baseline p50 de TTFT e latência por endpoint — `internal/probe/engine.go` · `applyThresholds`
✓ Detecta degradação sutil: HTTP 200 sem tokens de conteúdo, com dica específica para modelos de raciocínio que estouram max_tokens — `internal/probe/engine.go` · `runOne`
✓ Validação opcional de JSON na resposta do modelo marcando resultado como degraded — `internal/provider/validate.go` · `ValidateJSON`
✓ Gera baseline p50 de TTFT e latência por endpoint a partir de JSONL histórico, usado depois nos limiares — `cmd/baseline.go` · `baseline.Create`
✓ Servidor MCP via stdio expondo ferramentas probe_all, probe_model, list_providers e get_config — `cmd/mcp.go` · `runMCP`
✓ Watch contínuo com exportação Prometheus e OpenTelemetry além de TUI de dashboard — `cmd/watch.go` · `runWatch`
✓ Porta de CI/CLI com --fail-on error\|degraded que sai 1 listando endpoints falhos — `cmd/probe.go` · `checkExitCondition`
✗ Motor de sondas que roda probes concorrentes contra múltiplos provedores com errgroup e limite de concorrência, medindo TTFT, latência total e tokens/s — `internal/probe/engine.go` · `Engine.RunAll`

### lambda-brahman/pramana — garimpar

- Código: 171 arquivos, 72 KB; linguagens: rs 56 arq., ts 9 arq., sh 3 arq., ps1 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Referência de implementação para a F22: embedder ONNX em Rust puro (ort + tokenizers) com pooling e normalização, RRF de busca híbrida e esquema SQLite com FTS5/sqlite-vec. O servidor MCP via rmcp também serve de exemplo para o 27A. Não traz mecanismo que o plano não cobra, apenas código pronto para comparar.
- Já no plano: F22 (22.1, 22.2, 22.3, 22.6), F27A (27.1, 27.2), F16 (tenants, 16.1-16.3)

✓ Embeddings locais via ONNX Runtime com tokenizers, pooling com máscara de atenção, L2 normalize e modelos configuráveis (gte-small padrão) — `crates/pramana-embedder/src/lib.rs` · `Embedder`
✓ Storage SQLite com FTS5 e sqlite-vec, modo WAL e disciplina de conexão única de escrita documentada no módulo — `crates/pramana-storage/src/lib.rs` · `Storage`
✓ Busca híbrida com fusão Reciprocal Rank Fusion como função exportada — `crates/pramana-storage/src/rrf.rs` · `rrf`
✓ Servidor MCP stdio completo com rmcp expondo ferramentas list-tenants/get/search/traverse/list sobre tenants de conhecimento — `crates/pramana-mcp/src/server.rs` · `PramanaServer`
✓ Multi-tenancy com TenantManager que monta, recarrega e valida nomes reservados de tenant — `crates/pramana-engine/src/lib.rs` · `TenantManager`
✓ Parser de Markdown para artefatos de conhecimento com frontmatter, seções e wikilinks tipados como relacionamentos — `crates/pramana-parser/src/lib.rs` · `parse_wikilinks`
✓ HTTP server próprio (tiny_http) com rotas /v1/{tenant}/search\|traverse\|list\|reload, healthz/readyz e teste de invariantes de rota — `crates/pramana-cli/src/server.rs` · `handle_traverse`
✓ Benchmark de busca com corpora e resultados versionados (RRF vs FTS5) já executados — `bench/search-benchmark.ts` · `rrf`

### hkuds/lightreasoner — descartar

- Código: 31 arquivos, 34 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de fine-tuning LoRA com rótulos suaves contrastivos via perda de KL sobre logits do vocabulário — `LightR_finetuning.py` · `SoftLabelKLTrainer`
✓ Dataset PyTorch que monta rótulos suaves esparsos a partir de token_ids e pesos — `LightR_finetuning.py` · `ContrastiveSoftLabelDataset`
✓ Amostragem CDRS que compara distribuições de modelo expert e amateur para gerar dados de treino com checkpoint em JSONL — `LightR_sampling.py` · `expert_probs`
✓ Preparação dos datasets GSM8K e MATH em JSONL — `data_prep.py` · `load_dataset`
✓ Merge de adaptador LoRA no modelo base para checkpoint standalone — `merge.py` · `PeftModel`
✓ Avaliação de perplexidade por checkpoint do treino — `analysis/PPL_analysis.py` · `compute_ppl`
✓ Estatísticas e histograma de cauda alta de KL dos logs de análise — `analysis/pre_analysis_stats.py` · `high_kl_threshold`
✓ Log token-level de divergência KL e entropias entre expert e amateur — `analysis/preliminary_analysis.py` · `log_records`

### hminnnnnn/juicify — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só tem 7 arquivos, todos JSON de manifesto ou Markdown; bytes de código: nenhuma — `README.md` · `juicify`
✓ Arquivos de skills são apenas instruções em Markdown, sem implementação — `plugins/juicify/skills/skill-juice/SKILL.md` · `skill-juice`
✓ Segunda skill no mesmo formato de documentação — `plugins/juicify/skills/work-juice/SKILL.md` · `work-juice`
✓ Sem arquivo de licença e sem Cargo.toml, Rust ou qualquer fonte — `README-ko.md` · `juicify`
✗ Manifesto de plugin do Claude, sem lógica — `plugins/juicify/.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto de marketplace, apenas metadados — `.claude-plugin/marketplace.json` · `marketplace.json`

### hojonathanho/diffusion — descartar

- Código: 21 arquivos, 62 KB; linguagens: py 17 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (sem licença declarada; uso do código não é permitido por padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa treino e amostragem de difusão com previsão de ruído, agendamentos de beta e loop reverso de amostragem — `diffusion_tf/diffusion_utils.py` · `GaussianDiffusion`
✓ Implementação 2 com parametrizações do alvo (xprev/xstart/eps), variância aprendida/fixa e cálculo de bpd — `diffusion_tf/diffusion_utils_2.py` · `GaussianDiffusion2`
✓ Define a loss de treino como MSE entre ruído e predição da rede de denoise — `diffusion_tf/diffusion_utils.py` · `p_losses`
✓ Modelo U-Net com blocos residuais, atenção espacial e embeddings de passo de tempo — `diffusion_tf/models/unet.py` · `attn_block`
✓ Utilitários que escrevem resumos de imagens escalares para os logs de treino — `diffusion_tf/utils.py` · `SummaryWriter`
✓ Scripts de treino/avaliação no dataset CelebA-HQ 256 em TPU com caminhos no Google Cloud Storage — `scripts/run_celebahq.py` · `train`
✓ Calcula log-verossimilhança de dados discretizados como gaussiana para pixels 8 bits — `diffusion_tf/utils.py` · `discretized_gaussian_log_likelihood`
✗ Cálculo de métricas por numpy apenas para avaliação de amostras no TPU — `diffusion_tf/tpu_utils/classifier_metrics_numpy.py` · `classifier_metrics_numpy`

### hpdps-group/kvserve — descartar

- Código: 225 arquivos, 84 KB; linguagens: py 131 arq., sh 8 arq., cpp 4 arq., h 3 arq., hpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca Python de compressão de KV cache com codecs, quantizador e transformada de Hadamard sobre CUDA/nvCOMP — `kvserve_v1/compression/runtime/memory.py` · `build_memory_plan`
✓ Pipeline CUDA que prova tamanhos de workspace e aloca buffers do codec ANS por stream — `kvserve_v1/compression/runtime/memory.py` · `_probe_operators`
✓ Benchmark que mede throughput de compressão/descompressão e tempos teóricos de transferência em Gbps — `scripts/bench_codec_throughput.py` · `bench_one`
✓ Benchmark de estágios com backend adaptável (nativo ou módulo externo) e verificação contra referência BF16 em CPU — `scripts/bench_compression_stages.py` · `KVServeLegacyBackend`
✓ Connector de KV comprimido para vLLM exportado como API pública do pacote — `kvserve_v1/__init__.py` · `CompressedKVConnector`
✓ Backend C++/CUDA nativo com kernels fundidos (FWHT + quantização) compilado via torch cpp_extension — `scripts/bench_accelerated_stages.py` · `load_kernels`
✓ Integração com a store Mooncake para transferência de KV comprimido entre instâncias vLLM — `kvserve_v1/integrations/mooncake_store/adapter.py` · `adapter`
✗ Fork/patch do vLLM 0.30.0 com connector Mooncake e compressão acoplada ao worker de GPU — `kvsfuse-vllm0.30.0/mooncake/mooncake_connector.py` · `mooncake_connector`

### hsingjui/openai-to-claude — descartar

- Código: 45 arquivos, 27 KB; linguagens: py 27 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. O zylos já tem gateway de modelos próprio em Rust que fala múltiplos formatos de provedor; um proxy Python externo de Anthropic↔OpenAI é redundante e não se encaixa na arquitetura.
- Já no plano: F28 (provedores locais e integrações, itens 28.1-28.6) já cobre falar com provedores em formatos variados; conversão de formatos de API está no escopo do gateway (F18.5)

✓ Servidor FastAPI que expõe o endpoint /v1/messages em formato Anthropic e repassa ao backend OpenAI — `src/api/handlers.py` · `MessagesHandler`
✓ Converte requisições Anthropic em OpenAI antes de enviar ao provedor — `src/api/handlers.py` · `AnthropicToOpenAIConverter`
✓ Converte respostas OpenAI de volta para o formato Anthropic, incluindo stream — `src/api/handlers.py` · `OpenAIToAnthropicConverter`
✓ Conversão de stream SSE de OpenAI para eventos Anthropic — `src/api/handlers.py` · `convert_openai_stream_to_anthropic_stream`
✓ Cliente HTTP dedicado para o backend OpenAI com verificação de saúde — `src/core/clients/openai_client.py` · `OpenAIServiceClient`
✓ Watcher que recarrega a configuração em tempo real e recria o handler — `src/config/watcher.py` · `ConfigWatcher`
✓ Middleware de autenticação por chave de API — `src/api/middleware/auth.py` · `APIKeyMiddleware`
✓ Contador de tokens utilitário — `src/common/token_counter.py` · `TokenCounter`

### huggingface/accelerate — descartar

- Código: 361 arquivos, 351 KB; linguagens: py 115 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe central que orquestra treino distribuído e precisão mista em PyTorch, configurável por plugins (DeepSpeed, FSDP, Megatron) — `src/accelerate/accelerator.py` · `Accelerator`
✓ Decorador que reduz automaticamente o batch size (multiplica por 0,9) quando ocorre OOM em CUDA/XPU/MPS/CPU — `src/accelerate/utils/memory.py` · `find_executable_batch_size`
✓ Contexto que cria o modelo com todos os parâmetros no dispositivo meta, sem gastar RAM na inicialização — `src/accelerate/big_modeling.py` · `init_empty_weights`
✓ Offload completo de pesos para CPU com hooks que trazem os parâmetros ao dispositivo de execução no forward — `src/accelerate/big_modeling.py` · `cpu_offload`
✓ Salva/carrega estados de modelo, otimizador, scheduler, sampler do dataloader e estados de RNG por processo — `src/accelerate/checkpointing.py` · `save_accelerator_state`
✓ Sampler aleatório com semente por época para treino distribuído reprodutível — `src/accelerate/data_loader.py` · `SeedableRandomSampler`
✓ BatchSampler que reparte lotes entre processos garantindo tamanhos iguais (modo split ou não) — `src/accelerate/data_loader.py` · `BatchSamplerShard`
✓ Sistema de hooks genéricos com callbacks antes/depois do forward de um nn.Module — `src/accelerate/hooks.py` · `ModelHook`

### huggingface/hub-docs — descartar

- Código: 490 arquivos, 24 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é um repositório de documentação com um gerador estático de páginas; as descrições de provedores de inferência e de MCP (docs/hub/agents-mcp.md) são material de referência que o plano já cobre pelas fases F28 (provedores) e F27 (MCP).
- Já no plano: F28 (28A provedores locais e remotos, 28.6 línguas compatíveis) e F27/37.16 (MCP servidor e cliente) já cobrem o tema; nada do código se aplica.

✓ Gera documentação dos provedores de inferência buscando do hub a lista de modelos por tarefa e montando mapa PER_TASK_SUPPORTED_PROVIDERS só com provedores que têm modelo 'live' — `scripts/inference-providers/scripts/generate.ts` · `PER_TASK_SUPPORTED_PROVIDERS`
✓ Autentica requisições à API do Hugging Face com Bearer token lido de HF_TOKEN e degrada silenciosamente para objeto vazio em falha — `scripts/inference-providers/scripts/generate.ts` · `authFetchJson`
✓ Renderiza páginas de docs por tarefa e por provedor a partir de templates Handlebars, gravando Markdown com cabeçalho de metadados — `scripts/inference-providers/scripts/generate.ts` · `writeTaskDoc`
✓ Converte esquemas de payload JSON (input/output/stream_output) em tabelas de documentação, resolvendo $ref contra definições comuns — `scripts/inference-providers/scripts/generate.ts` · `processPayloadSchema`
✓ Busca as especificações de tarefas do repositório huggingface.js por URL fixa com revisão fixada (SPECS_REVISION 'main') — `scripts/inference-providers/scripts/generate.ts` · `fetchSpecs`
✗ O restante do repositório é quase inteiramente documentação em Markdown do Hub (modelos, datasets, Spaces, segurança, MCP), sem código de produto — `docs/hub/index.md` · `(sem símbolo; página de documentação em Markdown)`

### huggingface/peft — descartar

- Código: 1058 arquivos, 158 KB; linguagens: py 288 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa roteador de habilidades por tarefa para o método Poly, com logits por tarefa e amostragem RelaxedBernoulli em treino — `src/peft/tuners/poly/router.py` · `PolyRouter`
✓ Suite de comparação de métodos PEFT em Gradio com gráfico de fronteira de Pareto por métricas — `method_comparison/app.py` · `compute_pareto_frontier`
✓ Benchmark de geração de texto medindo tempo de inferência, tokens por segundo e uso de memória com modelos carregados via transformers — `method_comparison/text_generation_benchmark/run.py` · `measure_inference_time`
✓ Benchmark de treino que calcula perda por token em Wikipedia para medir esquecimento antes/depois do treino — `method_comparison/MetaMathQA/run.py` · `calculate_mean_per_token_loss`
✓ Pipeline de treino de geração de imagens (diffusers) com cache pré-computado de embeddings de prompt e latentes da VAE — `method_comparison/image-gen/run.py` · `precompute_prompt_caches`
✓ App 'PEFT shop' que agrega resultados de benchmarks por método e extrai descrições das páginas de documentação para gerar data.json — `method_comparison/peft-shop/app.py` · `load_benchmark_results`

### huggingface/smollm — descartar

- Código: 712 arquivos, 59 KB; linguagens: py 428 arq., sh 23 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos consome modelos via provedores/gateway (F28), não treina nem curate datasets. No máximo os snippets de inferência local são referência já coberta.
- Já no plano: não

✓ Agente demo em Python que roda SmolLM2 via llama.cpp com 4 ferramentas triviais (clima, hora, abrir navegador, número aleatório) usando CodeAgent do transformers — `tools/smol_tools/smol_tools/agent.py` · `SmolToolAgent`
✓ Script de fine-tuning SFT com LoRA via TRL/PEFT para SmolLM2 — `text/finetuning/train.py` · `SFTTrainer`
✓ Pipeline de treino multimodal M4 com accelerate/DeepSpeed e LoRA, para visão+texto — `vision/m4/training/main.py` · `Accelerator`
✓ App Streamlit de busca por n-gramas em banco SQLite para inspeção de dados de treino — `vision/m4/sourcing/processing/app.py` · `run_query`
✓ Scripts de dedup/filtragem/opt-out do dataset LAION para pré-treino de visão — `vision/data/datasets_processing_scripts/build_laion_dataset/python_scripts/03_01_prepare_dedup_laion.py` · `prepare_dedup_laion`
✓ Exemplos mínimos de inferência local (llama-cpp-python, MLC, MLX), essentially snippets de tutorial — `tools/smollm_local_inference/llama-cpp-python.py` · `Llama`
✗ YAMLs de configuração de estágios de pré-treino (schedule de tokens, LR) sem código executável — `text/pretraining/smollm3/stage2_8T_9T.yaml` · `stage2_8T_9T`

### huggingface/spm_precompiled — descartar

- Código: 12 arquivos, 10 KB; linguagens: rs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos usa provedores de modelo via API/HTTP e não carrega tokenizadores SentencePiece localmente. Se um dia implementar tokenização local de modelos SPM (ex.: embeddings locais), poderia reaproveitar, mas o F22 já usa fastembed que resolve isso internamente.
- Já no plano: não

✓ Decodifica o formato binário [u32 tamanho da trie, trie: [u32], string normalizada] do precompiled_charsmap do SentencePiece com nom — `src/lib.rs` · `parse`
✓ Implementa busca de prefixo comum sobre a trie DoubleArray extraída do charsmap — `src/lib.rs` · `common_prefix_search`
✓ Normaliza texto aplicando as regras de reescrita embutidas, grapheme a grapheme (compatibilidade com XNLI/Mbart/XLMRoberta/Marian) — `src/lib.rs` · `normalize_string`
✓ Serializa/desserializa o charsmap como base64 em JSON para embutir no tokenizador — `src/lib.rs` · `Precompiled`
✓ Testes validam a normalização NMT-NFKC contra casos tailandês, hindi e árabe, incluindo substituição multichar — `src/tests.rs` · `test_precompiled_multi_char_replace_bug`
✓ Embutir o mapa binário no binário via include_bytes para os testes — `src/tests.rs` · `nmt_nfkc`

### huggingface/transformers — descartar

- Código: 6366 arquivos, 148 KB; linguagens: py 3420 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é biblioteca Python de inferência/treinamento de modelos, não mecanismo de agente. No máximo, referência conceitual de API compatível com OpenAI (/v1/chat/completions) já contemplada no gateway do zylos.
- Já no plano: não

✓ Servidor FastAPI compatível com OpenAI expõe rotas /v1/chat/completions, /v1/completions, /v1/responses, /v1/audio/transcriptions e /health com verificação de engine morta — `src/transformers/cli/serving/server.py` · `build_server`
✓ Classe de erro EngineDeadError levada a resposta 503 e middleware de cancelamento na desconexão do cliente — `src/transformers/cli/serving/server.py` · `CancelOnDisconnect`
✓ Carga lazy de módulos por backend via dicionário _import_structure com guardas de disponibilidade (is_torch_available, is_tokenizers_available etc.) — `src/transformers/__init__.py` · `_LazyModule`
✓ Cerca de centenas de classes de ativação PyTorch (GELU em variações, xIELU com fallback CUDA/Python) — código de modelos, não de agentes — `src/transformers/activations.py` · `XIELUActivation`
✓ Sniffing de formato de áudio por magic bytes e carregamento com backends torchcodec/soundfile/torchaudio — `src/transformers/audio_utils.py` · `get_audio_filetype`
✓ Infra de backbones com validação de out_features/out_indices e hooks para capturar hidden states — `src/transformers/backbone_utils.py` · `BackboneMixin`
✓ Protocolos de tipagem (logger e interface de modelo generativo) apenas para o type checker — `src/transformers/_typing.py` · `GenerativePreTrainedModel`

### hyunmin625/claude-hwp-plugin — descartar

- Código: 19 arquivos, 25 KB; linguagens: ts 2 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra seis ferramentas MCP (hwp_parse, hwp_fill_form, hwp_create etc.) num servidor stdio com validação zod — `mcp-server/src/index.ts` · `McpServer`
✓ Limita tamanho de arquivo a 500MB e restringe extensões a .hwp/.hwpx/.pdf — `mcp-server/src/index.ts` · `readDocumentFile`
✓ Converte documentos HWP/HWPX/PDF para markdown e blocos estruturados delegando toda a lógica à biblioteca kordoc — `mcp-server/src/index.ts` · `parse`
✓ Preenche formulários substituindo padrões de lacunas ('___', '\|', '( )') no markdown por regex e depois gera HWPX — `mcp-server/src/index.ts` · `hwp_fill_form`
✓ Gera novos arquivos HWPX a partir de markdown via markdownToHwpx — `mcp-server/src/index.ts` · `markdownToHwpx`
✓ Empacota o plugin como ZIP (.plugin) com manifesto, skills e dist do servidor MCP — `scripts/package-plugin.mjs` · `archiver`
✓ Tem testes unitários com vitest e cobertura v8 — `mcp-server/vitest.config.ts` · `defineConfig`

### idea-research/grounded-segment-anything — descartar

- Código: 245 arquivos, 134 KB; linguagens: py 116 arq., h 3 arq., cpp 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline que combina GroundingDINO (detecção por texto) e SAM (segmentação) com pós-processamento NMS e salvamento de máscaras em JSON — `automatic_label_demo.py` · `get_grounding_output`
✓ Implementação do SAM com encoder de imagem, decodificador de máscara e gerador automático de máscaras — `segment_anything/segment_anything/automatic_mask_generator.py` · `SamAutomaticMaskGenerator`
✓ Chatbot visual estilo Visual ChatGPT usando LangChain que encadeia ferramentas de edição/segmentação de imagem — `chatbot.py` · `initialize_agent`
✓ Demo Gradio que roda grounding, segmentação automática e inpainting com Stable Diffusion em uma interface — `gradio_app.py` · `run_grounded_sam`
✓ Variantes eficientes do SAM (MobileSAM, FastSAM, EdgeSAM, HQ-SAM) como scripts de configuração e modelos — `EfficientSAM/grounded_mobile_sam.py` · `SamPredictor`
✓ Geração de tags/caption via BLIP, RAM/Tag2Text e LLM (litellm/OpenAI) para rotular imagens automaticamente — `automatic_label_ram_demo.py` · `inference_ram`
✗ Modelo completo de transformer de detecção com backbone Swin e atenção deformável custom em C++/CUDA — `GroundingDINO/groundingdino/models/GroundingDINO/groundingdino.py` · `build_model`

### imageoptim/libimagequant — descartar

- Código: 49 arquivos, 70 KB; linguagens: rs 21 arq., java 5 arq., c 3 arq., cs 1 arq., h 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no resumo (apenas COPYRIGHT); verificar GPL do pngquant antes de qualquer uso)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada cria atributos de configuração e expõe quantização de imagens RGBA para paleta de até 256 cores — `src/lib.rs` · `Attributes`
✓ API principal roda histograma de cores e gera resultado de quantização com qualidade tipo JPEG (0-100) — `src/attr.rs` · `quantize`
✓ Histograma conta cores com mapa hash u32, cores fixas garantidas e posterização progressiva — `src/hist.rs` · `HistogramEntry`
✓ Refinamento de paleta por k-means paralelo com rayon e ThreadLocal, com fusão de lotes — `src/kmeans.rs` · `Kmeans`
✓ Imagem suporta importance_map, mapa de bordas/dither, cor de fundo e cores fixas na paleta — `src/image.rs` · `set_importance_map`
✓ Filtros locais de blur e vizinhança máx/mín usados nos mapas de contraste — `src/blur.rs` · `liq_blur`
✓ Camada C FFI estável exposta via crate imagequant-sys para consumo de outras linguagens — `src/capi.rs` · `liq_write_remapped_image_rows_impl`
✓ Códigos de erro próprios incluindo QualityTooLow, Aborted (cancelamento via callback) e BufferTooSmall — `src/error.rs` · `Error`

### inference-sh/skills — descartar

- Código: 144 arquivos, 14 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Os três únicos arquivos de código são templates bash que chamam o CLI externo `belt` para abrir sessões de navegador, sem biblioteca própria — `tools/utilities/agent-browser/templates/authenticated-session.sh` · `cleanup`
✓ Template de captura de página usa apenas jq e chamadas ao CLI externo para extrair texto/links/screenshot — `tools/utilities/agent-browser/templates/capture-workflow.sh` · `SESSION_ID`
✓ Template de automação de formulários segue o padrão snapshot-interact-verify, todo via CLI `belt`, com discovery mode em comentários — `tools/utilities/agent-browser/templates/form-automation.sh` · `FORM_URL`
✓ Ferramentas de LLM/imagem/áudio são apenas instruções de chamada a APIs de terceiros em Markdown — `tools/llm/ai-rag-pipeline/SKILL.md` · `ai-rag-pipeline`
✗ O grosso do repositório são guias de conteúdo/marketing em Markdown (design, vídeo, social, escrita), sem qualquer código — `guides/design/landing-page-design/SKILL.md` · `SKILL.md`
✗ SDKs documentados são apenas referências em Markdown para Node e Python, não código implementado — `sdk/python-sdk/references/agent-patterns.md` · `agent-patterns`
✗ Há um manifesto de plugin do Claude (formato de skills empacotadas), mas é metadado, não mecanismo de execução — `.claude-plugin/plugin.json` · `plugin.json`

### intel/neural-speed — descartar

- Código: 337 arquivos, 58 KB; linguagens: h 88 arq., cpp 88 arq., py 52 arq., sh 21 arq., hpp 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente. O zylos consome servidores de inferência como Ollama/vLLM/llama.cpp via HTTP (F28A); neural-speed é uma biblioteca C++/Python embutida, não um servidor, e nada no plano pede inferência nativa embutida. No máximo, referência conceitual de quantização int4 em CPU, já coberta porprovedores locais existentes.
- Já no plano: F28A (28.1-28.6: provedores locais via Ollama/vLLM/llama.cpp) cobre inferência local por API; 34.17b detecta hardware e sugere modelo local. Nada cobre inferência embutida, porque não é objetivo do plano.

✓ Pipeline de uma linha que converte, quantiza e roda inferência encadeando três subprocessos Python (convert.py, quantize.py, inference.py) com opções de weight_dtype int4/int8/fp8 e formato NE/GGUF — `scripts/run.py` · `main`
✓ Classe Python que orquestra conversão e quantização de modelos HF, com cache de binários quantizados em runtime_outs e suporte a GPTQ/AWQ/AutoRound — `neural_speed/__init__.py` · `Model`
✓ Máquina de despacho que importa o módulo pybind C++ correspondente a cada arquitetura de modelo (llama_cpp, qwen_cpp, chatglm2_cpp etc.) — `neural_speed/__init__.py` · `_import_package`
✓ Kernel de máscara de padding de atenção em C, operando direto sobre tensores ne_tensor com paralelização por ith/nth — `neural_speed/core/layers/memory.cpp` · `ne_attention_padding_mask_f32_forward`
✓ Avaliação de accuracy integrada ao lm-eval com opções de quantização passadas via model_args — `scripts/accuracy.py` · `cli_evaluate`
✗ Biblioteca de kernels GEMM com templates por ISA (AVX2, AVX512_VNNI, AVX512_BF16/FP16) e camada JIT de kernels — `bestla/bestla/bestla_gemm.h` · `bestla_gemm.h (cabeçalho da biblioteca Bestla; trecho não fornecido)`
✗ Conversores por arquitetura de modelo (llama, mistral, mixtral, qwen, phi3, gemma etc.) para os formatos proprietários NE e GGUF — `neural_speed/convert/convert_llama.py` · `convert_llama.py (trecho não fornecido)`

### into-the-intraverse/claude-money-burn — descartar

- Código: 6 arquivos, 31 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula custo por família de modelo (opus/sonnet/haiku, com multiplicador 6x para fast mode) a partir de uma tabela de preços fixa em USD por milhão de tokens — `skills/burn/scripts/estimate_cost.py` · `PRICING`
✓ Mapeia strings de modelo para a família de preço, com fallback para 'sonnet' quando não reconhece — `skills/burn/scripts/estimate_cost.py` · `model_family`
✓ Lê o cache de estatísticas do Claude Code (stats-cache.json, versão 2) como fonte de dados — `skills/burn/scripts/estimate_cost.py` · `load_stats_cache`
✓ Descobre o diretório ~/.claude testando USERPROFILE, HOME e APPDATA (suporte Windows) — `skills/burn/scripts/estimate_cost.py` · `find_claude_dir`
✓ Localiza a sessão atual via diretório de projeto derivado do CWD e pega o JSONL mais recente por mtime — `skills/burn/scripts/estimate_cost.py` · `find_current_session`
✓ Percorre as conversas ignorando mensagens de sidechain e sintéticas, somando usage reportado pela API (input, output, cache creation/read) por modelo — `skills/burn/scripts/estimate_cost.py` · `analyze_conversation`
✓ Calcula custo com preços diferenciados de cache: 1.25x para criação e 0.10x para leitura — `skills/burn/scripts/estimate_cost.py` · `estimate_cost`
✓ Decodifica nomes de diretório de projeto codificados de volta para caminhos legíveis e detecta worktrees — `skills/burn/scripts/estimate_cost.py` · `clean_project_name`

### introlix/swiftlet — descartar

- Código: 32 arquivos, 40 KB; linguagens: py 29 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (setup.py declara Apache 2.0, mas não há LICENSE no repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Define camadas lineares com quantização opcional via bitsandbytes (int8/int4/nf4/fp4) — `swiftlet/kernels/linear.py` · `Linear`
✓ Geração autoregressiva com KV cache manual, máscara causal e janela deslizante para os modelos Gemma — `swiftlet/kernels/text_generation.py` · `TextGeneration`
✓ Mapeador automático de nomes de parâmetros entre convenções de checkpoints por regex, para carregar pesos de safetensors — `swiftlet/kernels/pretrained_model.py` · `AutoParameterMapper`
✓ Kernel RoPE clássico que precomputa freqs_cis e aplica rotação complexa em q/k — `swiftlet/kernels/rope.py` · `apply_rotary_emb`
✓ RMSNorm com offset de unidade, no estilo Gemma/Llama — `swiftlet/kernels/rmsnorm.py` · `RMSNorm`
✓ Classe de modelo causal Gemma3 com quantização ativada por config e carregamento de pesos via from_pretrained — `swiftlet/models/gemma3/model.py` · `Gemma3ForCausalLM`
✓ Kernel de embedding com caminho de quantização inteiramente comentado (código morto) — `swiftlet/kernels/embedding.py` · `Embedding`
✗ Pipeline de visão SigLIP com pan-and-scan para os modelos Gemma multimodais — `swiftlet/kernels/siglip_vision/pan_and_scan.py` · `siglip_vision`

### isaacre/vllm-kvcompress — descartar

- Código: 1223 arquivos, 70 KB; linguagens: py 447 arq., sh 35 arq., h 23 arq., cpp 10 arq., hpp 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor RPC sobre ZMQ que expõe generate, abort e check_health do AsyncLLMEngine via pickle — `vllm/entrypoints/openai/rpc/server.py` · `AsyncEngineRPCServer`
✓ Roteia mensagens ZMQ para handlers de generate/abort/config conforme o tipo do request — `vllm/entrypoints/openai/rpc/server.py` · `_make_handler_coro`
✓ Build via CMake a partir do setup.py com extensão CMakeExtension, detectando CUDA/ROCm/Neuron/TPU/CPU — `setup.py` · `cmake_build_ext`
✓ Script de lint/formato (yapf, ruff, mypy, clang-format) herdado do vLLM upstream, sem relação com o domínio kvcompress — `format.sh` · `clang_format_changed`
✓ Coletor de ambiente de sistema/diagnóstico de GPU (nvidia-smi, ROCm, Neuron) para bug reports — `collect_env.py` · `get_gpu_topo`
✓ Benchmark de serving com dataset ShareGPT contra o api_server do vLLM no pipeline de CI — `.buildkite/run-benchmarks.sh` · `bench_serving_exit_code`
✓ Verificação de tamanho máximo de wheel (.whl) no CI — `.buildkite/check-wheel-size.py` · `check_wheel_size`

### isanthoshgandhi/foresight-engine — descartar

- Código: 19 arquivos, 66 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador determinístico de consultas com 5 regras (personagens fictícios, horizonte de tempo, especificidade) retornando dataclass de resultado — `skills/hard-predict-future/scripts/input_validator.py` · `ValidationResult`
✓ Cálculo de confiança puramente aritmético: densidade de sinais (0-40), equilíbrio de evidências (0-30) e fundamentação histórica (0-30) com penalidade por zonas cegas — `skills/hard-predict-future/scripts/confidence_calc.py` · `calculate_confidence`
✓ Constrói matriz 6×3 STEEEP×Temporal a partir de sinais pontuados e emite resumo em tabela ASCII — `skills/hard-predict-future/scripts/matrix_builder.py` · `build_matrix`
✓ Calcula pontuações brutas provável/plausível/possível a partir de contagens de sinais e similaridade de análogos, mapeadas a 0-100 via curva exponencial — `skills/hard-predict-future/scripts/probability_calc.py` · `ProbabilityResult`
✓ Tabelas fixas de multiplicadores regionais (india/usa/europe/china/global) por célula STEEEP, com detecção de região por palavras-chave — `skills/hard-predict-future/scripts/regional_context.py` · `get_multipliers`
✓ Formatador de relatório com regras rígidas de formato (barras visuais, prova com número/data, máx. 5 linhas) emitindo texto e JSON — `skills/hard-predict-future/scripts/report_formatter.py` · `format_report`
✗ O projeto é um plugin do Claude Code com definições de skill, não uma biblioteca Rust — `.claude-plugin/plugin.json` · `plugin.json`

### isanthoshgandhi/venture-capital-intelligence — descartar

- Código: 27 arquivos, 40 KB; linguagens: py 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula conversão de SAFE e tabelas de ownership pós-rodada lendo e escrevendo JSON em pasta de saída local — `skills/cap-table-waterfall/scripts/captable_calc.py` · `safe_conversion`
✓ Roda waterfall de saída em 4 passos (preferência de liquidez, participação, remainder ao common) para múltiplos cenários — `skills/cap-table-waterfall/scripts/waterfall_calc.py` · `run_waterfall`
✓ Pontua sinais de investimento (HIRING/FUNDING/PRODUCT/TEAM/MARKET/TECH) com pesos e curva exponencial — `skills/deal-sourcing-signals/scripts/signal_scorer.py` · `score_signal_type`
✓ Calcula DCF com valor terminal de Gordon Growth e faixa de valuation por múltiplo de receita por estágio — `skills/financial-model/scripts/financial_calc.py` · `dcf_valuation`
✓ Métricas SaaS (LTV:CAC, payback, burn multiple, runway, Rule of 40) com vereditos de saúde — `skills/financial-model/scripts/financial_calc.py` · `saas_metrics`
✓ Formata relatório de fundo com TVPI/DPI/RVPI/IRR, carry e ranking por MOIC — `skills/fund-operations/scripts/fund_formatter.py` · `moic_label`
✗ Repositório é um plugin Claude com SKILL.md por skill e marketplace.json; nenhum agente, provedor ou protocolo de rede no código — `.claude-plugin/plugin.json` · `plugin.json`

### jaace/claude-model-advisor — descartar

- Código: 12 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um script shell que imprime JSON de hook com um campo additionalContext contendo texto estático de instruções — `.claude-plugin/plugins/model-advisor/hooks-handlers/session-start.sh` · `hookSpecificOutput`
✓ O hook é do tipo SessionStart, disparado no início da sessão via hooks.json — `.claude-plugin/plugins/model-advisor/hooks/hooks.json` · `SessionStart`
✓ O repositório é um pacote de plugin para marketplace do Claude Code, com metadados declarativos, sem lógica própria — `.claude-plugin/marketplace.json` · `model-advisor`
✓ A 'lógica' de recomendação é uma matriz heurística em prosa (Haiku/Sonnet/Opus × low/medium/high/max) embutida na string do prompt, não em código — `.claude-plugin/plugins/model-advisor/hooks-handlers/session-start.sh` · `additionalContext`
✗ O comando exposto é um arquivo Markdown de prompt (/model-check), não implementação — `.claude-plugin/plugins/model-advisor/commands/model-check.md` · `model-check`
✗ Site/documentação é página estática, sem backend ou código — `docs/index.html` · `index.html`

### jamaalx/claude-chat-namer — descartar

- Código: 23 arquivos, 36 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (37.2 já cobre ler CLAUDE.md/AGENTS.md; sessões e retomada já em 37.21)

✓ Lê transcrições JSONL do Claude Code em ~/.claude/projects e extrai metadados (primeira mensagem, contagem, cwd, títulos) por varredura de linhas com regex, sem parse completo do JSON — `scripts/index.js` · `consumeLine`
✓ Mantém cache de metadados por arquivo com reparse incremental apenas dos bytes novos (offset salvo), pois as transcrições são append-only — `scripts/index.js` · `getTranscriptMeta`
✓ Grava renomeações em chat-names.json por projeto usando escrita em arquivo temporário seguida de rename atômico — `scripts/index.js` · `saveNames`
✓ Resolve o título exibido numa ordem de precedência (renomeado > nomeado > título de IA > resumo > auto-nome) — `scripts/index.js` · `resolveTitle`
✓ Hook que auto-nomeia conversas no evento Stop do Claude Code, lendo JSON do stdin e nunca bloqueando em erro — `scripts/hook-auto-name.js` · `main`
✓ CLI interativa com comandos list/search/resume/recap/rename e spawn do `claude --resume` — `scripts/cli.js` · `resumeCmd`
✓ Gera auto-nome heurístico da primeira mensagem do usuário, limpando blocos de código e marcação de comandos — `scripts/index.js` · `generateAutoName`
✓ Filtragem de texto real do usuário, excluindo entradas de slash commands e system-reminder — `scripts/index.js` · `isRealUserText`

### jay2zxy/open-crab — descartar

- Código: 19 arquivos, 11 KB; linguagens: js 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 27.1–27.6 (servidor MCP completo), 28.5/28.6 (provedores locais, Ollama, llama.cpp, descoberta automática), 22.x (busca/sumarização com modelo local, RAG muito superior ao file_search por prompt)

✓ Servidor MCP via SDK oficial (@modelcontextprotocol/sdk) com transporte stdio e registro de ferramentas — `mcp/server.js` · `McpServer`
✓ Conversão de JSON Schema para Zod antes de registrar cada ferramenta — `mcp/server.js` · `toZodShape`
✓ Cliente LLM genérico compatível com OpenAI apontando para Ollama/LM Studio/llama.cpp com timeout via AbortController — `mcp/llm.js` · `askLLM`
✓ Verificação de saúde do servidor LLM listando modelos disponíveis — `mcp/llm.js` · `checkLLMStatus`
✓ Busca de arquivos por significado: caminha o diretório, lê previews de 30 linhas e pede ao modelo ranquear por relevância — `mcp/tools/file-search.js` · `collectFiles`
✓ Resumo de arquivo truncado a max_lines com foco opcional, via prompt ao modelo local — `mcp/tools/file-summarize.js` · `handler`
✓ Análise de log de varredura usando só as últimas 200 linhas para recência — `mcp/tools/scan-analyze.js` · `handler`
✓ Wrapper que transforma erros de handler em resposta MCP isError — `mcp/server.js` · `wrapHandler`

### jenson500/truinorva-triz — descartar

- Código: 60 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há código Rust ou de qualquer linguagem; são skills de prompt/documentos para Claude. No máximo os textos de referência TRIZ poderiam virar conteúdo de skills do zylos (37.12), mas isso é conteúdo, não mecanismo.
- Já no plano: não

✗ A árvore inteira é composta de SKILL.md e pastas references/ com documentos estáticos — `skills/contradiction-solver/SKILL.md` · `SKILL.md`
✗ Sem nenhum arquivo de código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Estrutura de plugin do Claude com manifesto, não um projeto Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Conteúdo é método TRIZ em texto (matriz de Altshuller, 40 princípios) em CSV/PDF/MD — `skills/contradiction-solver/references/Altshuller_Contradiction_Matrix_AI.csv` · `Altshuller_Contradiction_Matrix_AI.csv`
✗ Sem trechos centrais de código: o resumo declara 'nenhum arquivo de código encontrado' — `PRIVACY.md` · `PRIVACY.md`

### jsegov/autoresearch-win-rtx — descartar

- Código: 11 arquivos, 69 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. É treino de modelo do zero em PyTorch, não inferência/servindo de modelos; o zylos usa provedores (locais e remotos) e não treina LLMs.
- Já no plano: não

✓ Baixa o dataset TinyStories em parquet e treina um tokenizador BPE com rustbpe/tiktoken, salvando em pickle — `prepare.py` · `train_tokenizer`
✓ Detecta GPU, calcula VRAM e escolhe perfis de batch/checkpointing por arquitetura (Turing a Blackwell) — `train.py` · `_resolve_gpu_profile`
✓ Tabela de pico de FLOPS por nome de GPU de consumidor (4090, 5090, etc.) — `train.py` · `_get_gpu_peak_flops`
✓ Monta RuntimeConfig com dispositivo CUDA, dtype AMP e backend de atenção SDPA; desativa torch.compile — `train.py` · `detect_runtime`
✓ Cache de autotune em JSON por chave de GPU/versão do torch — `train.py` · `_make_autotune_cache_key`
✓ Define GPTConfig com GQA, embeddings de valor alternados e janela SSSL — `train.py` · `GPTConfig`
✓ Sem arquivo de licença no repositório — `README.md` · `program.md`

### justinedavemagnaye/the-courtroom — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O núcleo é um comando Markdown do Claude Code, não uma implementação de agente — `commands/courtroom.md` · `courtroom`
✗ A árvore não contém nenhum arquivo de código executável (nenhum .rs, .py, .ts etc.); só .md, .json e LICENSE — `README.md` · `README.md`
✗ A skill é definida inteiramente por arquivos de referência de prompts, sem lógica programável — `skills/courtroom/SKILL.md` · `SKILL.md`
✗ Não há mecanismos concretos: os arquivos são catálogos textuais (objeções, procedimento, checklists, log de sessão em texto) — `skills/courtroom/references/objection-catalog.md` · `objection-catalog`
✗ Empacotado como plugin do Claude (manifests), não uma biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Zero bytes de código em qualquer linguagem, conforme o próprio resumo (Linguagens: nenhuma) — `version.txt` · `version.txt`

### karpathy/deep-vector-quantization — descartar

- Código: 14 arquivos, 26 KB; linguagens: py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Treina um VQVAE completo com PyTorch Lightning sobre CIFAR-10, com callbacks de annealing coseno de temperatura, beta e learning rate — `dvq/vqvae.py` · `VQVAE`
✓ Quantização vetorial com inicialização de embeddings por kmeans2, commitment cost e straight-through estimator — `dvq/model/quantize.py` · `VQVAEQuantize`
✓ Quantizador alternativo via Gumbel-Softmax com straight-through opcional e temperatura controlada — `dvq/model/quantize.py` · `GumbelQuantize`
✓ Encoder/decoder no estilo DALL-E da OpenAI com blocos residuais e validação de forma e dtype da entrada — `dvq/model/openai_enc_dec.py` · `OpenAIEncoder`
✓ Encoder/decoder convolucional simples no estilo do exemplo VQVAE do Sonnet da DeepMind — `dvq/model/deepmind_enc_dec.py` · `DeepMindEncoder`
✓ Perdas de reconstrução Normal (MSE com variância fixa do CIFAR-10) e LogitLaplace do paper DALL-E — `dvq/model/loss.py` · `LogitLaplace`
✓ DataModule do Lightning com dataloaders de treino/validação/teste para CIFAR-10 — `dvq/data/cifar10.py` · `CIFAR10Data`

### karpathy/hn-time-capsule — descartar

- Código: 7 arquivos, 57 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (busca/leitura de web já coberta de forma mais ampla pelo item 34.6 do F34, no zylos-rastreador)

✓ Pipeline de 5 estágios (fetch, prompt, analyze, parse, render) que captura a página inicial do HN de uma data específica — `pipeline.py` · `fetch_frontpage`
✓ Parser HTML da página inicial escrito com html.parser padrão, extraindo rank, título, pontos e autor — `pipeline.py` · `HNFrontpageParser`
✓ Busca comentários via API Algolia do HN montando árvore recursiva de Comment — `pipeline.py` · `fetch_comments`
✓ Extração de texto de artigos externos com limites de tamanho e lista de domínios ignorados (PDF, YouTube, Twitter) — `pipeline.py` · `ArticleTextParser`
✓ Fetch com retry exponencial e User-Agent de navegador para contornar bloqueio TLS/403 — `pipeline.py` · `fetch_url`
✓ Template de prompt fixo para análise de artigos por LLM e parsing de notas das respostas — `pipeline.py` · `PROMPT_TEMPLATE`
✗ Projeto Python único arquivo, sem testes, sem licença definida — `pyproject.toml` · `pipeline`

### karpathy/nanochat — descartar

- Código: 53 arquivos, 66 KB; linguagens: py 30 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (e o plano já cobre provedores locais em F28A e RAG/memória em F22 por caminhos próprios; treinar modelos não faz parte do escopo)

✓ Engine de inferência com KV cache para Flash Attention 3, prefill em batch=1 e replicação do cache por amostra — `nanochat/engine.py` · `KVCache`
✓ Máquina de estados de geração com blocos python especiais que executam calculadora via eval filtrado e reinjeção forçada de tokens — `nanochat/engine.py` · `RowState`
✓ Gerenciador de checkpoints que salva carrega pesos/otimizador/metadata com sharding de otimizador por rank — `nanochat/checkpoint_manager.py` · `save_checkpoint`
✓ Dataloader distribuído com empacotamento best-fit alinhado a BOS e retomada por estado (pq_idx, rg_idx, epoch) — `nanochat/dataloader.py` · `tokenizing_distributed_data_loader_with_state_bos_bestfit`
✓ Avaliação CORE do DCLP com tarefas multiple_choice/schema/language_modeling e sincronização por all_reduce — `nanochat/core_eval.py` · `evaluate_task`
✓ Detecção de dtype de computação e inicialização DDP/NCCL com autodetecção de dispositivo — `nanochat/common.py` · `compute_init`
✗ Script de referência para repacotar datasets (FinewebEdu/ClimbMix) em shards parquet comprimidos com zstd — `dev/repackage_data_reference.py` · `list_parquet_files`

### kawehtaher/deploycheck — descartar

- Código: 36 arquivos, 24 KB; linguagens: ts 12 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27A/27.1 (servidor MCP completo), 27.5, 21.2 (webhook ligado a CI como gatilho SOAR) e 34.5 (investigador de CI veredo playbook) já cobrem esse domínio

✓ Servidor MCP stdio com 5 ferramentas registradas num Map de ToolHandler via SDK oficial — `server/src/index.ts` · `StdioServerTransport`
✓ Ferramenta check_health faz ping de endpoints de ambiente com timeout de 5s e mede tempo de resposta — `server/src/tools/check-health.ts` · `checkEndpoint`
✓ Comparação entre dois ambientes junta saúde e tag de imagem do Docker Hub, marcando divergências — `server/src/tools/compare-envs.ts` · `compareEnvironments`
✓ Status de CI via provedores plugáveis GitHub Actions e GitLab CI atrás de interface CIProvider — `server/src/tools/get-ci-status.ts` · `createCIProvider`
✓ Config carregada de YAML com validação Zod e resolução por env var ou cwd — `server/src/config/loader.ts` · `loadConfig`
✓ Esquema tipado de config com ambientes, CI e refs de staging/produção — `server/src/config/schema.ts` · `configSchema`

### keras870924/stock-analysis-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem código executável: 5 arquivos, 0 KB, nenhuma linguagem detectada — `README.md` · `stock-analysis`
✓ Manifesto de plugin do Claude (marketplace) sem implementação — `.claude-plugin/plugin.json` · `plugin`
✓ Skill declarada como Markdown, sem lógica — `skills/stock-analysis/SKILL.md` · `stock-analysis`

### kevdogg102396-afk/djclaude — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém apenas dois arquivos Markdown, sem nenhum arquivo de código — `README.md` · `README.md`
✗ O único outro arquivo é SKILL.md, sugerindo apenas uma definição de skill documental — `SKILL.md` · `SKILL.md`
✗ O resumo indica 'Linguagens (bytes de código): nenhuma' e tamanho 0 KB, confirmando ausência de implementação — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Não há Cargo.toml, crates, src nem testes — nada compilável — `README.md` · `README.md`

### kijai/comfyui-kjnodes — descartar

- Código: 79 arquivos, 169 KB; linguagens: js 33 arq., py 29 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra centenas de nós do ComfyUI (constantes, condicionamento, máscaras, imagens) num dicionário NODE_CONFIG que mapeia nome para classe Python — `__init__.py` · `NODE_CONFIG`
✓ Cria máscaras de imagem a partir da amplitude normalizada de áudio usando PIL/torch, para sincronização audiovisual — `nodes/audioscheduler_nodes.py` · `NormalizedAmplitudeToMask`
✓ Recorta e recola imagens em lote a partir de máscaras, com suavização de bounding box entre quadros — `nodes/batchcrop_nodes.py` · `BatchCropFromMask`
✓ Visualiza e aplica janelas de contexto de difusão temporal (agendamentos e fusão tipo hann/gaussian) sobre o modelo de sampler — `nodes/context_windows_visualizer.py` · `ContextWindowsVisualizerKJ`
✓ Compila modelos com TorchCompile e carrega checkpoints/GGUF para otimização de inferência de difusão — `nodes/model_optimization_nodes.py` · `TorchCompileModelAdvanced`
✓ Construtor de prompt para FLUX.3 que converte caixas delimitadoras do editor visual em linhas JSON numa grade 0-1000 embutida no prompt — `nodes/flux3_nodes.py` · `Flux3BoxReconcileKJ`
✓ Editor de splines interativo no frontend que gera coordenadas/valores flutuantes para agendamentos de pesos — `nodes/curve_nodes.py` · `SplineEditor`

### kjeld-p/pysarif — descartar

- Código: 71 arquivos, 12 KB; linguagens: py 63 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, apenas modelos estáticos do esquema SARIF e nada de execução de agentes. Se o zylos um dia precisar emitir relatórios SARIF das execuções, seria reimplementado em Rust em dezenas de linhas triviais de serde.
- Já no plano: não

✓ Biblioteca com dataclasses para todas as entidades do formato SARIF (log, runs, results, tools) — `src/pysarif/__init__.py` · `SarifLog`
✓ Carregamento e salvamento de logs SARIF em dict, arquivo e JSON — `src/pysarif/__init__.py` · `load_from_file`
✓ Modelo de artefato analisado com hashes, MIME e localização — `src/pysarif/_artifact.py` · `Artifact`
✓ Modelo de região de interesse dentro de um arquivo — `src/pysarif/_region.py` · `Region`
✓ Modelo de resultado de análise com localizações e correções — `src/pysarif/_result.py` · `Result`
✓ Modelo de ferramenta de análise que produziu os resultados — `src/pysarif/_tool.py` · `Tool`
✓ Serialização via dataclasses_json com convenção camelCase — `src/pysarif/_address.py` · `Address`
✗ Gerador de código incluído que produz as dataclasses a partir do esquema JSON — `generator/jschema_to_python/class_generator.py` · `class_generator`

### ksegit/version-sentinel — descartar

- Código: 279 arquivos, 11 KB; linguagens: sh 34 arq., py 9 arq., mjs 6 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Bash/Python acoplado a hooks de Claude/Codex/Gemini, não Rust. A ideia de 'quarentena de dependência nova' já existe no item 35.11 do plano (CI falha com dependência <72h), e a auditoria de dependências já está no 13.9 (cargo deny).
- Já no plano: 13.9 (cargo deny e auditoria de dependências), 35.11 (quarentena de dependências novas no CI)

✓ Hook que bloqueia edits/instalações de dependência sem verificação online recente, com janela de 24h e registro em sidecar — `scripts/check-sidecar.sh` · `sidecar_find_verified`
✓ Auditoria obrigatória que compara versões de manifests (npm, pip, pyproject, cargo, csproj) contra registros e detecta drift e pins intencionais — `scripts/check-versions.sh` · `registry_latest`
✓ Circuit breaker por ecossistema para falhas de consulta a registro — `scripts/check-versions.sh` · `cb_record_failure`
✓ Gate de estado do projeto que retorna exit 2 (bloqueia) quando prerequisitos faltam, com checagem de segurança encadeada — `scripts/audit-state.sh` · `project-state.py`
✓ Hooks públicos PostToolUse puramente consultivos que nunca bloqueiam o trabalho autorizado — `scripts/auto-record.sh` · `vs_advisory_hook`
✓ Verificação de prerequisitos (jq, curl, python3) no SessionStart, sempre não-bloqueante — `scripts/prereq-check.sh` · `_warn_missing`
✓ Detecção de comando de instalação e edição de manifest via hooks consultivos com validação separada — `scripts/detect-manifest-edit.sh` · `vs_advisory_hook`
✗ Testes extensivos (100+ scripts de teste) cobrindo parsing de manifests, security engine, hooks e integração CLI — `tests/security_engine_test.py` · `security_engine_test`

### kungfusheep/glyph-skill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Restam apenas LICENSE e .gitignore além dos arquivos acima — `LICENSE` · `LICENSE`
✗ Repositório com 5 arquivos e nenhuma linguagem de código (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Único conteúdo de skill é um arquivo Markdown sem símbolos de código — `skills/glyph/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude é JSON declarativo, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`

### langerrr/distributed-architect — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo Rust/Python de implementação; linguagens em bytes de código: nenhuma — `README.md` · `(nenhum símbolo de código)`
✗ Catálogo de falhas distribuídas é apenas documentação narrativa (ex.: vazamento de estado de fronteira) — `catalog/boundary-state-leak.md` · `(sem código)`
✗ Skills são arquivos SKILL.md para plugins, não código — `skills/dist-debug/SKILL.md` · `(sem código)`
✗ Módulos de conhecimento são Markdown (concorrência, ciclo de vida de dados) — `modules/concurrency.md` · `(sem código)`
✗ O único arquivo com extensão de código é um teste de superfície do plugin, não um mecanismo de execução — `tests/test_plugin_surfaces.py` · `(trecho não fornecido)`
✗ Template declarativo de topologia, sem motor que a processe — `templates/topology.yaml` · `(sem código)`
✗ Arquivos de manifest de plugin para Claude/Codex confirmam que é um pacote de prompts/skills, não biblioteca — `.claude-plugin/plugin.json` · `(sem código)`

### latiotech/secure-supply-chain-skills — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código. No máximo, o checklist de hardening de supply chain poderia inspirar texto de documentação, mas o zylos já cobre SBOM/proveniência (26.6) e quarentena de dependências (35.11).
- Já no plano: 26.6 (SBOM e proveniência), 35.11 (quarentena de dependências), 32.9 (integridade de plugins/skills)

✗ O repositório não contém nenhum arquivo de código: a árvore tem apenas .md, .json de plugin e LICENSE; o resumo indica "Linguagens (bytes de código): nenhuma" e "nenhum arquivo de código encontrado" — `README.md` · `nenhum (sem código no repositório)`
✗ As "skills" são apenas guias de procedimento em Markdown, com referências de checklist e configs, não implementação — `skills/supply-chain-hardening/SKILL.md` · `nenhum (arquivo só de documentação)`
✗ Os comandos são prompts em Markdown para um agente de código (audit/harden/setup), não ferramentas nem bibliotecas — `commands/audit-supply-chain.md` · `nenhum (arquivo só de documentação)`
✗ É empacotado como plugin/marketplace do Claude Code, fora do formato do zylos — `.claude-plugin/plugin.json` · `nenhum (metadados JSON, sem símbolos de código)`
✗ O conteúdo é sobre endurecimento de supply chain (SBOM, assinatura de imagens, OIDC, pinning), domínio de segurança de CI, não de agentes — `skills/supply-chain-hardening/references/checklist.md` · `nenhum (arquivo só de documentação)`

### lclm-horizon/a-comprehensive-survey-for-long-context-language-modeling — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas LICENSE, README.md e dois assets; nenhum arquivo de código em nenhuma linguagem — `README.md` · `README`
✓ Não há trechos de arquivos centrais com símbolos; a seção de código diz 'nenhum arquivo de código encontrado' — `README.md` · `README`
✓ Licença MIT presente, mas não cobre ausência de implementação — `LICENSE` · `MIT`
✗ O 'código' do repositório é um PDF de survey (0 KB de código, linguagens: nenhuma) — `assets/lclm-survey.pdf` · `lclm-survey.pdf`

### leejet/stable-diffusion.cpp — descartar

- Código: 1226 arquivos, 106 KB; linguagens: cpp 231 arq., h 222 arq., hpp 105 arq., c 20 arq., py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Compilador/verificador de grafos DGL com bind de argumentos, inferência de formas de tensor e iterações map/fold — `src/dgl/graph.cpp` · `bind_iteration`
✓ Estrutura de grafo com fases, recursos e contagem de referências — `src/dgl/graph.h` · `Graph`
✓ Abstração unificada CUDA/HIP/MUSA para kernels GPU (dot, shuffle, memset/copy async) — `src/core/cuda/runtime.h` · `cuda_dot_i8x4`
✓ Configuração de amostragem, cache de passos e contexto com orçamento de VRAM/RAM — `src/config.h` · `ContextConfig`
✓ Conversão/exportação de tensores em streaming com orçamento de memória e workers — `src/convert.cpp` · `stream_tensor_data`
✓ Gerenciador de residência de pesos em GPU com prefetch, evicção e planejamento de reclaim — `src/device_residency_manager.h` · `DeviceResidencyManager`
✓ Catálogo de dezenas de versões de modelos de difusão (SD, Flux, Wan, Qwen Image etc.) — `src/model.h` · `SDVersion`

### leonickson1/swiftlet — descartar

- Código: 113 arquivos, 121 KB; linguagens: swift 26 arq., py 13 arq., sh 2 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Swift/Metal específico da Apple, enquanto o zylos é Rust multiplataforma (Windows primeiro) e já resolve inferência local via provedores externos (F28: Ollama, llama.cpp, vLLM). A ideia de cache sob pressão de memória e streaming resumível de pesos poderia inspirar itens como 34.13/34.17, mas o código em si não é aproveitável.
- Já no plano: F28 (28A provedores locais, 34.17b detecção de hardware), 34.13/34.17 cobrem as ideias adjacentes; inferência em runtime próprio não está no plano e não deveria

✓ Motor de inferência Metal com streaming de experts MoE via cache limitado em .qpack, usando modelo Qwen (DeltaNet/GQA) — `Sources/SwiftletCore/QwenMetalModel.swift` · `QwenMetalModel`
✓ Servidor HTTP loopback compatível com OpenAI Chat Completions, sem auth/TLS, uma requisição por vez — `Sources/SwiftletServer/main.swift` · `ChatRequest`
✓ Instalador/res-packador de contêineres .qpack com download em streaming retomável do Hugging Face ou URL direta — `Sources/SwiftletRepack/main.swift` · `StreamingInstaller`
✓ Monitor de pressão de memória do SO que encolhe o cache de experts sob aviso/crítico e restaura sob pressão normal — `Sources/SwiftletServer/main.swift` · `makeMemoryPressureMonitor`
✓ Verificação teacher-forcing do modelo CPU contra fixtures gerados por mlx, com comparação camada a camada (maxAbsDiff) — `Sources/SwiftletCLI/main.swift` · `runVerify`
✓ Implementação de referência em Python/MLX do kernel gated delta net (atentimento linear de estados recorrentes) — código de terceiros em references/, não do próprio projeto — `references/gated_delta.py` · `gated_delta_update`
✓ Suite de testes extensa (39 arquivos) cobrindo kernels Metal, cache de experts, janela de contexto e servidor — `Tests/SwiftletCoreTests/ExpertCacheTests.swift` · `ExpertCacheTests`
✓ Plataforma restrita a macOS 14 / iOS 17, dependências Swift (swift-transformers, swift-nio) — `Package.swift` · `SwiftletCore`

### kwaipilot/kat-coder-v2.5 — indisponível

repositório inexistente ou privado
