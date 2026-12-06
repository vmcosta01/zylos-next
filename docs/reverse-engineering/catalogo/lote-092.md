# Catálogo — lote 092

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 41 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [danielfbm/claude-discord-multisession](https://github.com/danielfbm/claude-discord-multisession) | garimpar | Código TypeScript real e testado de canal Discord multiplexado por daemon/shim com aprovação via chat; relevante como referência para canais e aprovação fora do cockpit, mas é TS/Node, não Rust, e o plano já cobre essa área. |
| 2 | [giancarloerra/socraticode](https://github.com/giancarloerra/socraticode) | garimpar | Servidor MCP real e bem testado de indexação semântica + grafo de dependências/símbolos de código; mecanismos concretos (busca híbrida RRF, grafo de chamadas por símbolo via ast-grep, indexação incremental resumível) são ideas aproveitáveis, mas o plano já cobre RAG (F22) e inteligência de código (37.18), e a licença AGPL impede copiar código direto. |
| 3 | [opendataloader-project/opendataloader-pdf](https://github.com/opendataloader-project/opendataloader-pdf) | garimpar | Extrator real e maduro de PDF para markdown/JSON/HTML (núcleo Java + CLI + wrapper Node/Python + servidor MCP), útil como ferramenta de ingestão para o RAG do zylos (F22 / item 34.7), mas é Java e não cobre OCR de imagem pesado por si só. |
| 4 | [steipete/canvas](https://github.com/steipete/canvas) | garimpar | Código Go real e testado que controla Chromium via CDP com daemon + RPC autenticado por token — útil como referência para o navegador do desktop e o rastreador, embora nada de visão/OCR como sugeria a categoria antiga |
| 5 | [steipete/summarize](https://github.com/steipete/summarize) | garimpar | Código TypeScript real e denso (extensão Chrome + daemon local com agente, skills, extração de páginas/YouTube, transcrição com Whisper offscreen) com mecanismos reaproveitáveis como referência, apesar de não ser Rust. |
| 6 | [studio-dots-ai/dots.ocr](https://github.com/studio-dots-ai/dots.ocr) | garimpar | Código Python real de OCR/layout com parser JSON→Markdown e pipeline vLLM, mas é demo de modelo, não mecanismo Rust; só vale colher o modelo e as prompts para a trilha multimodal. |
| 7 | [allenai/olmocr](https://github.com/allenai/olmocr) | descartar | Pipeline Python de OCR em massa de PDFs com GPU/treinamento de modelo VLM — domínio fora do escopo do zylos, que já cobre visão/RAG multimodal quando preciso. |
| 8 | [anil-matcha/open-generative-ai](https://github.com/anil-matcha/open-generative-ai) | descartar | Studio web/Electron em JavaScript para geração de imagem/vídeo via API de terceiros, sem mecanismo Rust reutilizável para agentes, gateway, sandbox ou RAG do zylos. |
| 9 | [assistant-ui/assistant-ui](https://github.com/assistant-ui/assistant-ui) | descartar | Biblioteca TypeScript/React de UI para chat de IA, sem relação com o código Rust do zylos e sem mecanismo reaproveitável que o plano não cubra |
| 10 | [baidu/unlimited-ocr](https://github.com/baidu/unlimited-ocr) | descartar | Script de avaliação (benchmark harness) específico do modelo Unlimited-OCR-2 em Python sobre servidor SGLang, sem mecanismo reaproveitável em Rust para o zylos; o plano já cobre RAG multimodal e ingestão de documentos. |
| 11 | [beshuaxian/higgsfield-seedance2-jineng](https://github.com/beshuaxian/higgsfield-seedance2-jineng) | descartar | Sem código real: são só prompts de geração de vídeo (SKILL.md), scripts de instalação de prompt no Claude e READMEs traduzidos — nada de Rust, gateway, agentes ou visão/OCR executável. |
| 12 | [blaizzy/mlx-vlm](https://github.com/blaizzy/mlx-vlm) | descartar | Biblioteca Python de inferência de modelos de visão no MLX (Apple Silicon); nada em Rust nem mecanismo aplicável ao zylos. |
| 13 | [browser-use/video-use](https://github.com/browser-use/video-use) | descartar | Pipeline Python/ffmpeg para edição e produção de vídeo (transcrição, corte por EDL, color grade, legendas) — nada relacionado a agentes, gateway, sandbox, RAG, MCP ou coordenação do zylos. |
| 14 | [calesthio/openmontage](https://github.com/calesthio/openmontage) | descartar | Projeto Python/TS de pipeline de produção de vídeo com IA (assets, checkpoints, board web), sem relação com visão/OCR nem com agentes Rust do zylos. |
| 15 | [camelot-dev/camelot](https://github.com/camelot-dev/camelot) | descartar | Biblioteca Python madura de extração de tabelas de PDF, sem relação com agentes de IA, Rust ou qualquer subsistema do zylos. |
| 16 | [carmel/gooxml](https://github.com/carmel/gooxml) | descartar | Biblioteca Go para criar/ler documentos Office OOXML (docx/xlsx/pptx), sem relação com visão/OCR nem com qualquer mecanismo do zylos; AGPL dificulta incorporação. |
| 17 | [cococr300/flauncher](https://github.com/cococr300/flauncher) | descartar | Launcher de Android TV em Flutter/Dart, sem qualquer relação com IA, OCR, visão ou Rust; categoria antiga não corresponde ao código real |
| 18 | [comfy-org/comfyui](https://github.com/comfy-org/comfyui) | descartar | É o ComfyUI: servidor web de geração de imagens/vídeo por grafos de difusão em Python, sem mecanismo de agente de IA reutilizável em Rust para o zylos. |
| 19 | [courtsbr/stfstj](https://github.com/courtsbr/stfstj) | descartar | Projeto R antigo (2017) de scraping de metadados do STF/STJ, sem trechos de código reais disponíveis no resumo e sem relação com Rust/agentes de IA. |
| 20 | [fanqingm/r1-multimodal-journey](https://github.com/fanqingm/r1-multimodal-journey) | descartar | Fork de treino de modelos (SFT/GRPO multimodal em PyTorch/vLLM) de pesquisa acadêmica; código real mas sem relação com agentes de IA em Rust do zylos. |
| 21 | [getomni-ai/zerox](https://github.com/getomni-ai/zerox) | descartar | OCR/visão via LLM em TypeScript/Python com dependências de sistema (Ghostscript, LibreOffice, Poppler); mecanismo já coberto pelo plano e não serve ao pipeline Rust do zylos |
| 22 | [getstream/chat-app-in-5-frameworks](https://github.com/getstream/chat-app-in-5-frameworks) | descartar | Tutoriales de demo que usam o SDK stream-chat-react em 5 frameworks JS; nada além de exemplos de interface, sem código reaproveitável em Rust para o zylos. |
| 23 | [jaidedai/easyocr](https://github.com/jaidedai/easyocr) | descartar | OCR em Python/PyTorch completo, mas não há nenhum mecanismo reaproveitável para o núcleo Rust de agentes do zylos; o plano já cobre o único ponto de contato (RAG multimodal) de forma própria. |
| 24 | [juancruzrobledo/kb-creator](https://github.com/juancruzrobledo/kb-creator) | descartar | Repositório sem nenhum código real: 5 arquivos só de documentação (Markdown), 0 bytes de código e sem licença. |
| 25 | [lak7/devildev](https://github.com/lak7/devildev) | descartar | SaaS web em Next.js/TypeScript que gera arquitetura de software por IA com chat, GitHub App e cobrança; não é visão/OCR e não há mecanismo reaproveitável em Rust para o zylos. |
| 26 | [lamatic/docs](https://github.com/lamatic/docs) | descartar | É um site de documentação em Next.js (MDX, componentes de marketing e APIs auxiliares), sem mecanismo de agente/Rust reaproveitável ao zylos. |
| 27 | [livehelperchat/livehelperchat](https://github.com/livehelperchat/livehelperchat) | descartar | Sistema PHP monolítico de chat de suporte ao vivo (web widget, departamentos, REST API), sem relação com agentes de IA em Rust; a categoria antiga VISAO_E_OCR não corresponde ao código. |
| 28 | [lonelytransistor/launcherandroidtv](https://github.com/lonelytransistor/launcherandroidtv) | descartar | Launcher de TV Android em Java para UI de cartões de streaming, sem qualquer relação com visão/OCR nem com agentes, gateways ou ferramentas do zylos. |
| 29 | [manjunathshiva/mistral-ocr-demo](https://github.com/manjunathshiva/mistral-ocr-demo) | descartar | Não há código real: só notebooks e PDFs de um tutorial de OCR, sem nenhum módulo reaproveitável em Rust. |
| 30 | [meituan-longcat/longcat-video](https://github.com/meituan-longcat/longcat-video) | descartar | Pipeline PyTorch de geração de vídeo/avatar (DiT+VAE+áudio) em CUDA multi-GPU; não é Rust e nada no escopo do zylos (gateway, agentes, sandbox, RAG, MCP/ACP, cockpit) reaproveita isso. |
| 31 | [nextcloud/server](https://github.com/nextcloud/server) | descartar | Plataforma PHP de arquivos/sync corporativa, sem mecanismo de agentes de IA reaproveitável em Rust para o zylos. |
| 32 | [nielsvanvelzen/tv-launcher](https://github.com/nielsvanvelzen/tv-launcher) | descartar | Launcher Android TV em Kotlin/Compose, sem relação com agentes de IA, gateway de modelos, sandbox ou qualquer subsistema do zylos |
| 33 | [openmathlib/openblas](https://github.com/openmathlib/openblas) | descartar | OpenBLAS é uma biblioteca C de kernels BLAS/LAPACK otimizados por arquitetura; nada de agentes, gateway ou protocolos de IA, sem mecanismo reaproveitável pelo zylos. |
| 34 | [ornicar/lila](https://github.com/ornicar/lila) | descartar | Lichess é uma plataforma web de xadrez em Scala/Play; nada do código tem relação com agentes de IA, gateway de modelos, sandbox ou MCP do zylos (categoria antiga VISAO_E_OCR parece um erro de triagem). |
| 35 | [philwin94/ocrmypdf-gui](https://github.com/philwin94/ocrmypdf-gui) | descartar | GUI Tkinter em Python que apenas empacota a CLI ocrmypdf; Python/OCR de desktop, sem relação com Rust ou agentes de IA. |
| 36 | [pikepdf/pikepdf](https://github.com/pikepdf/pikepdf) | descartar | Biblioteca Python/C++ de manipulação de PDF sobre qpdf, sem qualquer relação com agentes de IA, gateway de modelos ou o ecossistema do zylos. |
| 37 | [pymupdf/pymupdf](https://github.com/pymupdf/pymupdf) | descartar | Biblioteca Python de manipulação/extração de PDF (bindings de MuPDF) sob AGPL, sem relação com agentes de IA em Rust e sem mecanismo reaproveitável que o plano já não cubra de outra forma. |
| 38 | [qihoo360/induocrbench](https://github.com/qihoo360/induocrbench) | descartar | Não há código algum: só dois READMEs e uma imagem, sem licença e sem bytes de código; é um anúncio de benchmark de OCR industrial. |
| 39 | [rapidai/rapidocr](https://github.com/rapidai/rapidocr) | descartar | OCR em Python (PaddleOCR/ONNX) maduro e real, mas fora do escopo Rust do zylos e não cobre mecanismo de agente que o plano não tenha; no máximo inspiração futura para RAG multimodal (34.7). |
| 40 | [roboflow/multimodal-maestro](https://github.com/roboflow/multimodal-maestro) | descartar | É um framework Python de fine-tuning de VLMs de visão (Florence-2, PaliGemma-2, Qwen2.5-VL) com Lightning/LoRA; não há nenhum mecanismo de agente, gateway, ferramenta ou protocolo reaproveitável para o zylos. |
| 41 | [roboflow/notebooks](https://github.com/roboflow/notebooks) | descartar | É uma coleção de notebooks tutorial de visão computacional (treinamento de YOLO, SAM, rastreadores), sem código de biblioteca reutilizável para agentes em Rust; o único script Python é gerador de tabela Markdown do README. |
| 42 | [roboflow/supervision](https://github.com/roboflow/supervision) | descartar | Biblioteca Python madura de visão computacional (detecção, anotação, datasets, profundidade) sem qualquer mecanismo reaproveitável para o núcleo Rust do zylos. |
| 43 | [rocm-developer-tools/hipcc](https://github.com/rocm-developer-tools/hipcc) | descartar | Repositório sem nenhum código: apenas um README.md, 0 KB de código e sem licença, então não há mecanismo concreto a reaproveitar. |
| 44 | [snapotter-hq/snapotter](https://github.com/snapotter-hq/snapotter) | descartar | É um SaaS de processamento de imagens/OCR/PDF em TypeScript, sem relação com agentes de IA, Rust ou qualquer componente do zylos; linguagem (TS) e domínio (VISAO_E_OCR como produto) não servem ao plano. |
| 45 | [sunnychase/open-higgsfield-ai](https://github.com/sunnychase/open-higgsfield-ai) | descartar | Front-end JS de estúdio de geração de imagens/vídeo via API Muapi.ai, sem relação com visão/OCR nem com agentes; sem licença. |
| 46 | [tesseract-ocr/tessdata](https://github.com/tesseract-ocr/tessdata) | descartar | Não há código algum: o repositório é apenas um conjunto de arquivos binários de modelo (.traineddata) para o Tesseract, sem função, struct ou mecanismo analisável. |
| 47 | [tesseract-ocr/tesseract](https://github.com/tesseract-ocr/tesseract) | descartar | OCR engine completo em C++ (motor LSTM/legado, renderizadores hOCR/ALTO/PDF), sem relação com agentes de IA em Rust; o plano não prevê motor de OCR e integrar uma lib C++ nativa de 196 KB/775 arquivos via FFI traria custo alto e nada reaproveitável |
| 48 | [nvidia/cosmos3-edge](https://github.com/nvidia/cosmos3-edge) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### danielfbm/claude-discord-multisession — garimpar

- Código: 54 arquivos, 75 KB; linguagens: ts 17 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de design para o F15.8 (aprovação fora do cockpit via canal de chat: pedido de permissão por botões, decisão allow/deny, expiração e pareamento por allowlist) e para o F34.12/F31 (eventos externos de canal entrando na execução em andamento). Os padrões de escrita atômica de estado em JSON e a validação server-side de argumentos de ferramenta também são aproveitáveis. Não copiar código: é TypeScript/Bun, o zylos é Rust.
- Já no plano: F15.8, 34.12, 34.19, 35.3

✓ Daemon de longa vida que mantém uma única conexão ao gateway do Discord e roteia mensagens entre o Discord e múltiplos shims conectados via socket Unix, com IPC por frames — `src/daemon.ts` · `startDaemon`
✓ Decisão de permissão de ferramenta (allow/deny) recebida do Discord por botões ou resposta textual e aplicada à execução pendente — `src/daemon-entry.ts` · `permissionDecision`
✓ Hook PreToolUse que intercepta AskUserQuestion, renderiza a pergunta no Discord, bloqueia esperando a resposta e injeta a resposta no motivo do deny — `src/ask-hook.ts` · `runAskHook`
✓ Persistência de bindings sessão→thread com escrita atômica (tmp+rename, chmod 0600), fila de serialização por arquivo e re-leitura do disco para evitar lost-update — `src/bindings.ts` · `upsertBinding`
✓ Política de acesso declarativa em JSON com pareamento por DM, allowlist por grupo, expiração de pedidos pendentes e modo de registro marcado-only — `src/access.ts` · `loadAccess`
✓ Validação server-side dos argumentos de ferramenta MCP com specs tipadas, sinônimos e aliases para o LLM se autocorrigir — `src/daemon.ts` · `validateToolArgs`
✓ Identidade de sessão derivada de cwd/thread/ppid (sha1) para chavear bindings, com CLI que espelha a derivação do shim — `src/derive-binding-key-cli.ts` · `deriveShimIdentity`
✓ Segmentação de mensagens longas por limite de tamanho com corte preferencial em parágrafo, linha e espaço — `src/chunk.ts` · `chunk`

### giancarloerra/socraticode — garimpar

- Código: 302 arquivos, 182 KB; linguagens: ts 67 arq., mjs 6 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0-only (com opção comercial LICENSE-COMMERCIAL))
- Serve ao zylos: Ideias de design para o F22/37.18: a busca híbrida RRF com score denso separado, a identidade de índice por hash de caminho com sufixo de branch (útil para worktrees do 32.10/37.13), a limpeza de coleções órfãs com barreira de propriedade, e a divisão de chunks por fronteira segura. O grafo de chamadas por símbolo via ast-grep é referência para o item 37.18 antes de investir em LSP. Nada de código aproveitável diretamente (TypeScript + AGPL).
- Já no plano: F22 (22.1-22.3: embeddings locais, índice vetorial, BM25+RRF), 22.4 (fatiamento), 34.20, 37.18 (inteligência de código via LSP), 34.16

✓ Servidor MCP (stdio) que expõe ferramentas de indexação, busca semântica, grafo e gerenciamento de coleções — `src/index.ts` · `McpServer`
✓ Busca híbrida em que o score é fusão de ranks recíprocos (RRF) por coleção, com cosine denso opcional para comparar entre coleções — `src/types.ts` · `SearchResult`
✓ Grafo de dependências e grafo de chamadas por símbolo extraído por análise estática com ast-grep, com resolução de qualificadores e níveis de confiança — `src/services/code-graph.ts` · `SymbolEdge`
✓ Modelo de símbolos (função, classe, método, struct etc.) com identidade estável, qualificação e metadados específicos por linguagem (PHP/C#) — `src/types.ts` · `SymbolNode`
✓ Fatiamento de chunk com teto de caracteres que divide por fronteira segura (newline ou token) em vez de truncar, preservando todo o conteúdo — `src/services/chunk-split.ts` · `splitTextToCharCap`
✓ Identidade de projeto derivada de SHA-256 do caminho, com override por env/arquivo e sufixo por branch do git para coleções separadas — `src/config.ts` · `projectIdFromPath`
✓ Limpeza automática periódica de coleções órfãs com recusa conservadora baseada em metadados de propriedade local — `src/services/auto-cleanup.ts` · `runAutomaticCleanup`
✓ Vigilância de arquivos com modos auto/manual/off/git para atualização incremental do índice — `src/constants.ts` · `getWatcherMode`

### opendataloader-project/opendataloader-pdf — garimpar

- Código: 486 arquivos, 43 KB; linguagens: java 116 arq., py 26 arq., sh 17 arq., ts 6 arq., mjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Poderia ser a ferramenta de ingestão de PDF para o pipeline de memória/RAG (F22) e para o item 34.7 (RAG multimodal), via subprocesso CLI ou pelo servidor MCP já pronto integrado ao F27A. A sanitização de dados sensíveis na extração conversa com o item 35.7 (filtro antes do provedor). Como é Java, o uso realista é como ferramenta externa/executável empacotado, não como código a portar.
- Já no plano: Parcialmente: F22 (ingestão/RAG) e 34.7 (RAG multimodal, pipeline de figuras/tabelas); o servidor MCP pode conectar ao 27A. A extração estruturada de PDF em si não está coberta por nenhum item do índice.

✓ Conversa PDFs para markdown, texto, JSON ou HTML com autotagging estrutural e processadores dedicados a tabelas, listas, cabeçalhos, captions e ordem de leitura — `java/opendataloader-pdf-core/src/main/java/org/opendataloader/pdf/api/OpenDataLoaderPDF.java` · `OpenDataLoaderPDF`
✓ Modo híbrido que faz triagem de páginas e delega a um backend Docling externo, com cliente, schema transformer e fallback para o caminho Java — `java/opendataloader-pdf-core/src/main/java/org/opendataloader/pdf/hybrid/TriageProcessor.java` · `TriageProcessor`
✓ Sanitização configurável de conteúdo (emails, telefones, IPs, cartões, URLs substituídos por placeholders) com regras carregadas de JSON — `java/opendataloader-pdf-core/src/main/java/org/opendataloader/pdf/utils/SanitizationRulesLoader.java` · `SanitizationRulesLoader`
✓ Servidor MCP pronto que expõe a conversão de PDF como ferramenta `convert_pdf` com opções de formato, senha, páginas e imagens — `python/opendataloader-pdf-mcp/src/opendataloader_pdf_mcp/server.py` · `convert_pdf`
✓ Wrapper Node que empacota o JAR shaded, resolve caminhos de temp dir por plataforma e lida com não-ASCII no Windows via variável de ambiente OPENDATALOADER_PDF_ARGS — `node/opendataloader-pdf/src/index.ts` · `executeJar`
✓ Entrada de bytes em memória (`convertBytes`) que grava o PDF num diretório temporário com permissão 0o600 e limpa após o uso — `node/opendataloader-pdf/src/index.ts` · `convertBytes`
✓ Pipeline de imagens: extração de figuras com descrição, embutidas como Base64 ou salvas em diretório — `java/opendataloader-pdf-core/src/main/java/org/opendataloader/pdf/entities/EnrichedImageChunk.java` · `EnrichedImageChunk`
✓ Suite extensa de testes de integração e de regressão por issue (dezenas de casos de tabelas, listas, ordem de leitura e OCR híbrido), indicando mecanismo consolidado — `java/opendataloader-pdf-core/src/test/java/org/opendataloader/pdf/hybrid/TriageProcessorIntegrationTest.java` · `TriageProcessorIntegrationTest`

### steipete/canvas — garimpar

- Código: 78 arquivos, 21 KB; linguagens: go 36 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência concreta para o navegador controlado pelo desktop (F19.G/32.14) e para o zylos-rastreador em sites sem API (34.6): descoberta de binário, espera do endpoint DevTools, serialização de ações com gate, fechamento com timeout e RPC com token Bearer. Em Go, então só o desenho se transfere para Rust (ex.: via chromiumoxide/ferrishot CDP).
- Já no plano: 32.14, 34.6, 23.4 (Playwright) cobrem parte; nada sobre daemon de navegador com RPC autenticado por token

✓ Controlador que lança Chromium com DevTools remoto, conecta por WebSocket a uma aba específica e serializa ações de página (navegar, clicar, digitar, esperar, screenshot) com timeout e gate de concorrência — `internal/browser/controller.go` · `Controller`
✓ Descoberta do binário de navegador por SO via build tags, com candidatos por caminho no macOS e LookPath no Linux — `internal/browser/find_linux.go` · `FindChromiumBinary`
✓ Lançamento do navegador com flags seguras (--remote-debugging-address=127.0.0.1, headless novo, app mode) e espera do endpoint /json/version com encerramento delimitado por timeout — `internal/browser/launch.go` · `LaunchOptions`
✓ Consulta HTTP aos endpoints /json/version e /json/list do DevTools para obter a URL de WebSocket e alvos de aba, com polling e prazo — `internal/browser/devtools.go` · `DevToolsTargets`
✓ Servidor RPC HTTP com middleware de autenticação Bearer token antes de despachar as rotas — `internal/rpc/server.go` · `Handler`
✓ Daemon oculto que serve um diretório via navegador em modo app, com state-dir, porta livre aleatória e stealth opcional — `internal/cmd/daemon.go` · `daemon.Run`
✓ Script stealth que mascara navigator.webdriver via AddScriptToEvaluateOnNewDocument — `internal/browser/controller.go` · `stealthScript`
✓ Encerramento delimitado do navegador: fecha a aba via CDP, cancela contexto e usa SIGTERM com kill após timeout reaproveitando o erro de prazo — `internal/browser/launch.go` · `waitProcess`

### steipete/summarize — garimpar

- Código: 1527 arquivos, 44 KB; linguagens: ts 655 arq., mjs 15 arq., tsx 10 arq., sh 6 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de implementação para três pontos do plano: extração/leitura de páginas para o RAG e o rastreador (34.6, 34.7), transcrição de mídia local para o RAG multimodal, e o padrão de daemon-instalável como serviço com Native Messaging (paralelo ao F20). Os runners de CLIs de agentes externos confirmam o desenho dos itens 27.9/27.10, mas em TypeScript.
- Já no plano: 27.9, 27.10, 34.6, 34.7 (parcial), F20 (padrão de serviço)

✓ Daemon local HTTP em Node com health check, autenticação por token com rate limit, registro de processos e rotas administrativas/sessão/sumarização — `src/daemon/server.ts` · `runDaemonServer`
✓ CLI de instalação/gestão do daemon como serviço do sistema (install/status/restart/uninstall) com Native Messaging host para o Chrome — `src/daemon/cli.ts` · `installNativeMessagingHost`
✓ Agente com ferramentas de navegador (navigate, repl em sandbox, debugger, skills, artifacts) e resolução de modelo/provedor — `src/daemon/agent.ts` · `TOOL_DEFINITIONS`
✓ Runner genérico que invoca CLIs de agentes externos (claude, codex, gemini, copilot, devin, grok, opencode etc.) com resolução de binário, timeout e AbortSignal — `src/llm/cli.ts` · `runCliModel`
✓ Extensão Chrome com sandbox de REPL JavaScript no navegador com contratos de RPC e política de segurança — `apps/chrome-extension/src/automation/repl-sandbox.ts` · `repl-sandbox`
✓ Provedores diretos (Anthropic, Google, OpenAI-compatible) embutidos na extensão, além de roteamento de modelos e leitor de SSE — `apps/chrome-extension/src/lib/direct-provider.ts` · `direct-provider`
✓ Transcrição de áudio offscreen com Whisper e captura de transcrição do YouTube (inclui modo SABR) — `apps/chrome-extension/src/entrypoints/offscreen/whisper.ts` · `whisper`
✗ Extração de conteúdo de páginas com extractores por site (readability, thread do Reddit, roteador por URL) e cache — `apps/chrome-extension/src/entrypoints/background/extractors/router.ts` · `router`

### studio-dots-ai/dots.ocr — garimpar

- Código: 90 arquivos, 186 KB; linguagens: py 23 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O modelo em si (pesos servidos via vLLM/OpenAI-compatible) poderia entrar como provedor local do F28 para o RAG multimodal do item 34.7, parseando PDFs e capturas de tela em Markdown para o índice do F22; o parser JSON de layout e a conversão para Markdown (format_transformer) são a referência a reimplementar em Rust. As demos Gradio/Streamlit não servem.
- Já no plano: 34.7 (RAG multimodal: figuras, tabelas, pipeline de parse) e F22/F28A (indexação e provedores locais); nada cobre explicitamente OCR de documento

✓ Parser central que orquestra inferência via vLLM (OpenAI-compatible), PDF→imagem e saída em células JSON + Markdown — `dots_ocr/parser.py` · `DotsOCRParser`
✓ Inferência real contra servidor vLLM com temperatura/top_p e model_name configuráveis — `demo/demo_vllm.py` · `inference_with_vllm`
✓ Converte o layout JSON do modelo (células com bbox) em Markdown reconstruído — `dots_ocr/utils/format_transformer.py` · `layoutjson2md`
✓ Pós-processamento das células detectadas: redimensionamento por min/max pixels e desenho das caixas sobre a imagem — `dots_ocr/utils/layout_utils.py` · `draw_layout_on_image`
✓ Conjunto de prompts por modo de tarefa (layout completo, só layout, OCR em bbox, página web, cena, SVG) — `dots_ocr/utils/prompts.py` · `dict_promptmode_to_prompt`
✓ Demos de inferência local com transformers e flash-attention sobre o modelo multimodal Qwen-VL-like — `demo/demo_hf.py` · `AutoModelForCausalLM`
✓ Fila de tarefas em lote com threads, retentativas e backoff, mais API de script para exportação — `demo/demo_gradio_batch.py` · `ExportBuilder`

### allenai/olmocr — descartar

- Código: 429 arquivos, 100 KB; linguagens: py 143 arq., sh 32 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada direto; no máximo a ideia de repetição por n-grama (RepeatDetector) como heurística barata de detecção de loop de modelo, que o plano já cobre de forma mais ampla (34.10, 35.8)
- Já no plano: 34.7 (RAG multimodal) e 22.x cobrem ingestão de documentos; nada do pipeline de OCR em massa é plano

✓ Pipeline assíncrono que renderiza páginas de PDF em PNG base64 e envia para endpoint /chat/completions com retry por temperatura crescente e correção de rotação — `olmocr/pipeline.py` · `try_single_page`
✓ Fila de trabalho distribuída com backends local e S3 para coordenar workers de processamento — `olmocr/work_queue.py` · `WorkQueue`
✓ Detector de repetição por n-grama usado para validar se o modelo entrou em loop na saída — `olmocr/repeatdetect.py` · `RepeatDetector`
✓ Métricas em janela deslizante (tokens/s) e rastreio de estado dos workers — `olmocr/metrics.py` · `MetricsKeeper`
✓ Fila de trabalho distribuída com backends local e S3 para coordenar workers — `olmocr/work_queue.py` · `S3Backend`
✓ Download de modelos de weka://, gs:// ou s3:// com verificação por hash — `olmocr/s3_utils.py` · `download_directory`
✓ Benchmark comparando contra runners de vários OCRs concorrentes (ChatGPT, Gemini, docling, mineru etc.) com revisão humana via app web — `olmocr/bench/benchmark.py` · `benchmark`
✓ Treinamento próprio (SFT e GRPO) do modelo VLM com configs YAML e quantização — `olmocr/train/train.py` · `train`
✓ Validação de ambiente: exige pdftoppm, sglang e GPU com ≥15 GB — `olmocr/check.py` · `check_torch_gpu_available`

### anil-matcha/open-generative-ai — descartar

- Código: 260 arquivos, 14 KB; linguagens: js 124 arq., jsx 23 arq., mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador de SPA que monta studios de imagem, vídeo, lipsync e agentes importando componentes dinamicamente, sem daemon nem gateway — `src/main.js` · `navigate`
✓ Pacote de studios de mídia (imagem, vídeo, marketing, MCP CLI etc.) que só reexporta componentes React e o cliente muapi — `packages/studio/src/index.js` · `ImageStudio`
✓ App Electron com janela e registro de provedores de inferência local (local-ai/wan2gp), não cockpit Leptos nem app Tauri — `electron/main.js` · `createWindow`
✓ Catálogo i18n en/zh com merge recursivo de mensagens para rotas de locale paralelas no Next.js — `lib/locales.js` · `mergeCopy`
✓ Backend Next.js que só faz proxy de rotas de agentes/workflow e upload de binário para API externa — `app/api/agents/[[...path]]/route.js` · `GET`
✓ Testes unitários apenas de utilitários JS (download de modelos, catálogo wan2gp, polling muapi) — `tests/localInferenceDownload.test.js` · `localInferenceDownload`

### assistant-ui/assistant-ui — descartar

- Código: 9183 arquivos, 33 KB; linguagens: ts 1754 arq., tsx 965 arq., mjs 102 arq., py 41 arq., vue 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente ACP em TypeScript WebSocket com permissões e sessões, não em Rust — `packages/acp/src/index.ts` · `AcpClient`
✓ Runtime core agnóstico de framework com tipos de thread, composer e runtime de chat — `packages/core/src/index.ts` · `ThreadRuntimeCore`
✓ Streaming de mensagens e execução de ferramentas com acumulador de mensagem — `packages/assistant-stream/src/index.ts` · `ToolExecutionStream`
✓ Persistência de mensagens e lease de run em serviço cloud — `packages/cloud/src/index.ts` · `CloudMessagePersistence`
✓ Adaptador de runtime para o AI SDK com transporte de chat reutilizável — `packages/ai-sdk/src/index.ts` · `AssistantChatTransport`
✓ Pacote de visualização de gráficos/diagramas em SVG para React — `packages/diagrammatic/src/index.ts` · `Treemap`
✓ CLI de scaffolding que faz spawn do binário assistant-ui — `packages/create-assistant-ui/src/run.ts` · `runSpawn`

### baidu/unlimited-ocr — descartar

- Código: 16 arquivos, 24 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um script de avaliação pontual para um modelo específico; as ideias gerais (ingestão multimodal, RAG multimodal) já estão cobertas pelo item 34.7 do plano.
- Já no plano: 34.7 (RAG multimodal), F22 (memória semântica local), F28 (provedores locais)

✓ Cliente de inferência que envia páginas de documentos como imagens base64 ao endpoint /v1/chat/completions de um servidor SGLang, com orçamento de tokens calculado por benchmark — `infer.py` · `build_payload`
✓ Planejamento de modo gundam/base com fallback: calcula max_tokens a partir de tabelas per-pdf de tokens de imagem/texto e refaz uma vez quando o servidor rejeita por excesso — `infer.py` · `plan`
✓ Processador logit customizado anti-repetição (n-gram) acoplado ao modelo DeepseekOCR no SGLang — `infer.py` · `DeepseekOCRNoRepeatNGramLogitProcessor`
✓ Parser do formato proprietário de blocos <PAGE>/<BLOCK>/<LEVEL>/<FORK> do modelo, convertendo a saída para Markdown com títulos, imagens com bbox e tabelas HTML — `utils/process_unlimitedOCR2.py` · `_parse_blocks`
✓ União de fragmentos de tabelas entre páginas via union-find, com deduplicação de linhas de cabeçalho repetidas — `utils/process_unlimitedOCR2.py` · `_merge_table_fragments`
✓ Execução paralela de documentos com ThreadPoolExecutor, tolerante a falha por documento — `infer.py` · `request_one`
✓ Repositório é essencialmente harness de avaliação (MPDocBench/MarathonDocBench) com PDFs de benchmark e um wheel do sglang empacotado; só 2 arquivos Python — `infer.py` · `BENCHMARKS`

### beshuaxian/higgsfield-seedance2-jineng — descartar

- Código: 49 arquivos, 12 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um pacote de prompts de engenharia para o modelo Seedance 2.0 no Higgsfield, não software: o init-repo.sh apenas cria um repositório Git, faz `git add -A` e um commit inicial com a lista das 15 skills. — `init-repo.sh` · `print_header`
✓ install.sh copia pastas de skills (arquivos Markdown) para o diretório de skills do app Claude no macOS/Linux e explicitamente não suporta Windows, saindo com erro em MINGW/MSYS/CYGWIN. — `install.sh` · `detect_skills_directory`
✓ A descoberta de skills percorre o diretório local `skills/` e considera skill válida qualquer subpasta que contenha `SKILL.md` — conteúdo é prompt textual, não código. — `install.sh` · `get_available_skills`
✓ O script de instalação é interativo apenas para escolher quais prompts copiar (`cp -r` da pasta da skill para o destino), sem lógica de runtime, teste ou integração. — `install.sh` · `install_skill`
✓ Não há licença no repositório (sem arquivo LICENSE), e a maior parte do volume é documentação/marketing traduzida em 10+ idiomas (README.de.md, README.ja.md etc.). — `README.md` · `README.md`
✗ Os arquivos centrais são 15 pares de SKILL.md (cinematic, 3d-cgi, cartoon, fight-scenes etc.) com variantes zh-CN, ou seja 49 arquivos de ~12 KB total, sem nenhuma linguagem além de 2 shell scripts. — `skills/01-cinematic/SKILL.md` · `SKILL.md`

### blaizzy/mlx-vlm — descartar

- Código: 2163 arquivos, 123 KB; linguagens: py 1881 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos de geração de texto/imagem/vídeo/áudio e conversão de modelos, despachados por importlib — `mlx_vlm/__main__.py` · `subcommands`
✓ Servidor FastAPI compatível com OpenAI/Anthropic que carrega modelos VLM e expõe métricas de fila e preload — `mlx_vlm/server/app.py` · `_server_runtime_snapshot`
✓ Registro de caches por tipo de modelo (texto, TTS, STT) no runtime do servidor — `mlx_vlm/server/runtime.py` · `ModelCacheRegistry`
✓ Extração de tenant via cabeçalhos X-APC-Tenant/X-Tenant-Id para separar cache APC — `mlx_vlm/server/app.py` · `_read_tenant_id`
✓ Loop de treinamento único para todas as modalidades com acumulação de gradiente e métricas de memória — `mlx_vlm/trainer/common/engine.py` · `GradientAccumulation`
✓ Loss SFT para VLM com máscara de completion e checagem de truncamento que preserva placeholders de imagem — `mlx_vlm/trainer/vlm/cross_entropy/runtime.py` · `vlm_sft_loss`
✓ Fino em Apple via MLX com kernels próprios e quantização de KV — `mlx_vlm/kernels/__init__.py` · `expert_routing`

### browser-use/video-use — descartar

- Código: 36 arquivos, 75 KB; linguagens: py 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza vídeo a partir de um EDL JSON com extração por segmento, tonemap HDR→SDR e concat sem perda — `helpers/render.py` · `extract_segment`
✓ Análise de cor automática por clipe via signalstats do ffmpeg com ajustes limitados a ±8% — `helpers/grade.py` · `auto_grade_for_clip`
✓ Transcrição de vídeo via API ElevenLabs Scribe com diarização e timestamps por palavra, com cache em JSON — `helpers/transcribe.py` · `transcribe_one`
✓ Empacota transcrições palavra a palavra em frases por silêncio/troca de falante para caber em menos tokens no contexto do agente editor — `helpers/pack_transcripts.py` · `group_into_phrases`
✓ Gera PNG composto de filmstrip + forma de onda RMS com silêncios sombreados para inspeção de pontos de corte — `helpers/timeline_view.py` · `render_timeline`
✓ Transcrição em lote paralela com ThreadPoolExecutor e cache por arquivo — `helpers/transcribe_batch.py` · `transcribe_batch`
✓ Skill de vídeos Manim é só documentação de referência mais script de checagem de pré-requisitos, sem código de agente — `skills/manim-video/scripts/setup.sh` · `ok`

### calesthio/openmontage — descartar

- Código: 2285 arquivos, 75 KB; linguagens: py 286 arq., mjs 34 arq., tsx 28 arq., ts 12 arq., js 7 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra produção de vídeo por estágios com checkpoints validados por JSON Schema e portões de aprovação humana por estágio — `lib/checkpoint.py` · `validate_checkpoint`
✓ Servidor FastAPI com SSE por projeto, watcher de arquivos e cache de resumos invalidado pelo watcher — `backlot/server.py` · `ChangeHub`
✓ Cache content-addressed com manifest JSONL, lock de arquivo e evicção LRU para pular chamadas pagas repetidas de provedores — `lib/asset_cache.py` · `AssetCache`
✓ CLI que sobe o servidor em processo destacado, aguarda /api/health e abre o navegador de forma idempotente — `backlot/__main__.py` · `_spawn_server`
✓ Embedder CLIP (ViT-B/32) para indexar corpus visual e similaridade texto-imagem — `lib/clip_embedder.py` · `embed_images`
✓ Configuração tipada com pydantic cobrindo LLM, orçamento em USD e política de checkpoints — `lib/config_model.py` · `OpenMontageConfig`
✓ Grande biblioteca de skills em Markdown/HTML para geração de vídeo, animação e APIs de mídia — `.agents/skills/hyperframes-core/SKILL.md` · `sub-compositions`

### camelot-dev/camelot — descartar

- Código: 630 arquivos, 122 KB; linguagens: py 29 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos lattice/stream/hybrid que lê PDF e exporta tabelas em csv, excel, html, json, markdown e sqlite, com inferência de formato pela extensão — `camelot/cli.py` · `_infer_format`
✓ Motor de detecção de áreas de tabela por arestas de texto (text edges) com validação por número mínimo de interseções — `camelot/core.py` · `TextEdge`
✓ Biblioteca de métricas de benchmark (TEDS aproximado, F1 de detecção, acurácia de linhas/colunas) para comparar configurações de extração — `bench/_metrics.py` · `simple_teds`
✓ Microbenchmark que compara implementação legada em loop Python contra versão NumPy vetorizada, exigindo saída bit-idêntica — `bench/bench_get_table_index.py` · `get_table_index_old`
✓ Benchmark de resultados negativos documentando que candidatos NumPy foram mais lentos que o código Python nos tamanhos realistas — `bench/bench_negative_results.py` · `merge_close_lines_np`
✓ Benchmark em FinTabNet com parsers borderless (flavor network) e construção de ground-truth a partir de anotações por célula — `bench/benchmark_fintabnet.py` · `_gt_cells_to_grid`
✓ Parsers de tabela organizados em lattice, stream, hybrid, network e ml com backends de conversão de PDF (ghostscript, pdfium, poppler) — `camelot/parsers/base.py` · `TextBaseParser`
✓ Sessões Nox de CI (mypy, typeguard, safety, xdoctest) típicas de projeto Python, não Rust — `noxfile.py` · `typeguard`

### carmel/gooxml — descartar

- Código: 3983 arquivos, 17 KB; linguagens: go 2087 arq., sh 6 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (com opção de licença comercial, LICENSE.commercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Extrai texto de arquivos .docx abrindo o documento e iterando parágrafos e runs — `cmd/catdoc/main.go` · `Paragraphs`
✓ Converte CSV em planilha .xlsx criando workbook, sheet, rows e células tipadas — `cmd/csv2xlsx/main.go` · `AddSheet`
✓ Converte .docx em Markdown, mapeando estilos Heading1-4, negrito/itálico e extraindo imagens embutidas — `cmd/docx2md/main.go` · `DrawingAnchored`
✓ Abre e revalida/salva .docx e .xlsx para testar round-trip OOXML — `cmd/test-open-write/main.go` · `Validate`
✓ Remove proteção de planilha xlsx, lendo hash de senha e limpando proteção de estrutura e folhas — `cmd/unprotect-xlsx/main.go` · `ClearProtection`
✓ Modela runs de texto OOXML com formatação, campos e desenhos inline/ancorados via wrappers do esquema XML gerado — `document/run.go` · `AddDrawingAnchored`
✓ Camada de drawing com wrapper tipado sobre EG_TextRun para texto de formas — `drawing/run.go` · `MakeRun`
✓ Esquemas OOXML gerados de namespaces Dublin Core na árvore de schema — `schema/purl.org/dc/elements/ElementContainer.go` · `ElementContainer`

### cococr300/flauncher — descartar

- Código: 133 arquivos, 71 KB; linguagens: dart 43 arq., java 7 arq., js 1 arq.; licença detectada: GPL (modelo: GPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher Android em Flutter que lista aplicativos do sistema via canal de plataforma nativo — `lib/main.dart` · `main`
✓ Modelo de aplicativo com packageName, versão, oculto e sideloaded vindo do sistema Android — `lib/models/app.dart` · `App.fromSystem`
✓ Banco SQLite via drift com migrações versionadas (schemaVersion 7) para apps e categorias do launcher — `lib/database.dart` · `FLauncherDatabase`
✓ Política de navegação por foco linha a linha para controle remoto de TV — `lib/custom_traversal_policy.dart` · `RowByRowTraversalPolicy`
✓ Código Java nativo que escuta eventos de launcher e de rede no Android — `android/app/src/main/java/me/efesser/flauncher/LauncherAppsEventStreamHandler.java` · `LauncherAppsEventStreamHandler`
✓ UI principal do launcher com papel de parede, seções, linhas e grades de apps — `lib/flauncher.dart` · `FLauncher`
✓ Testes de widget e de banco do launcher (nada de agentes, modelos ou OCR) — `test/database_migration_test.dart` · `FLauncherDatabase`

### comfy-org/comfyui — descartar

- Código: 1378 arquivos, 160 KB; linguagens: py 923 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada essencial: é um pipeline de difusão em Python, domínio alheio ao gateway/agentes Rust do zylos. O único padrão tangencial (host de plugin com contrato v1 e feature flag) já é coberto pelo plano (F27 MCP/ACP, 32.9, 35.4).
- Já no plano: F27 (27.1–27.28), 32.9, 35.4

✓ Servidor aiohttp com fila de prompts e middlewares de segurança de origem (anti-DRM de localhost) e CSP — `server.py` · `PromptServer`
✓ Middleware que compara Host e Origin para impedir que sites externos enfileirem workflows em 127.0.0.1 — `server.py` · `create_origin_only_middleware`
✓ Motor de execução de grafo com ordenação topológica, cache de saída e blocos externos — `comfy_execution/graph.py` · `ExecutionList`
✓ Host de agente opcional descoberto por entry point 'comfyui.agent' que monta rotas no app vivo e publica feature flag — `app/agent_host.py` · `register`
✓ Governança de carregamento de custom nodes com recusa de pacotes no pré-startup — `main.py` · `governance.pack_refusal`
✓ Exportação de assets em zip com chave de idempotência por owner e resolução de colisão de nomes — `app/asset_export.py` · `ExportRequest`
✓ Configurações por usuário gravadas em arquivo JSON com rotas REST — `app/app_settings.py` · `AppSettings`

### courtsbr/stfstj — descartar

- Código: 64 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: YEAR: 2017 COPYRIGHT HOLDER: Associação Brasileira de Jurimetria (modelo: LICENSE (YEAR: 2017 COPYRIGHT HOLDER: Associação Brasileira de Jurimetria))
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um pacote R (RStudio), não Rust; a árvore é dominada por estado do IDE (.Rproj.user) sem bytes de código contabilizados — `DESCRIPTION` · `R`
✓ Pacote importa/vincula funções de ajuda documentadas para consulta ao STF/STJ — `man/stf_help_view.Rd` · `stf_help_view`
✓ Existem funções de metadados de opinião do STF e do STJ com documentação gerada — `man/stj_opinion_metadata.Rd` · `stj_opinion_metadata`
✓ Cobertura de tesauro (thesaurus) de jurisprudência — `man/stf_thesaurusDF.Rd` · `stf_thesaurusDF`
✓ Acompanhamento processual do STF — `R/stf_acompanhamento.R` · `stf_acompanhamento`
✓ Metadados monocráticos tanto do STF quanto do STJ — `R/stf_mono_metadata.R` · `stf_mono_metadata`
✓ CI legado via Travis e AppVeyor, nenhum build Rust — `.travis.yml` · `R`
✗ Licença registrada no resumo pertence a entidade de jurimetria, ano 2017 — `LICENSE.md` · `Associação Brasileira de Jurimetria`

### fanqingm/r1-multimodal-journey — descartar

- Código: 40 arquivos, 66 KB; linguagens: py 15 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de SFT supervisionado com TRL/SFTTrainer para treinar LMs, não código de agentes — `src/open_r1/sft.py` · `SFTTrainer`
✓ Treinamento GRPO com vLLM para modelos visuais Qwen2-VL/Aria — `src/open_r1/trainer/grpo_trainer_vllm.py` · `Qwen2VLGRPOTrainer`
✓ Funções de recompensa (accuracy/format) para RL de raciocínio matemático — `src/open_r1/grpo_vllm.py` · `accuracy_reward`
✓ Geração de dados sintéticos via distilabel apontando para servidor vLLM local — `src/open_r1/generate.py` · `build_distilabel_pipeline`
✓ Avaliação em benchmarks matemáticos (AIME24, MATH-500) com lighteval — `src/open_r1/evaluate.py` · `LightevalTaskConfig`
✓ Avaliação do MathVista via vLLM com imagens — `eval/evaluate_mathvista.py` · `evaluate_chat_model`
✓ Scripts de treino distribuído com DeepSpeed/Slurm — `local_scripts/train_qwen2_vl.sh` · `torchrun`

### getomni-ai/zerox — descartar

- Código: 157 arquivos, 33 KB; linguagens: py 24 arq., ts 15 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada para o núcleo; no máximo conceito de ingestão de documentos para RAG (F22) e RAG multimodal (34.7), mas o código é TS/Python com dependências de sistema e o zylos usaria ONNX local (22.1)
- Já no plano: F22 (22.1-22.4), 34.7

✓ Função principal recebe PDF/imagem, converte páginas em imagens e envia a um LLM para gerar Markdown, com concorrência via p-limit — `node-zerox/src/index.ts` · `zerox`
✓ Fábrica de provedores (Azure, Bedrock, Google, OpenAI) com validação de credenciais por type guard — `node-zerox/src/models/index.ts` · `createModel`
✓ Interface única de modelo com dois modos de operação, OCR e EXTRAÇÃO estruturada por esquema — `node-zerox/src/types.ts` · `ModelInterface`
✓ Prompt de sistema fixo que dita regras de conversão para Markdown, incluindo tabelas em HTML e marcações de logo/marca d'água — `node-zerox/src/constants.ts` · `SYSTEM_PROMPT_BASE`
✓ Script de instalação que exige dependências de sistema externas via apt/brew (Ghostscript, GraphicsMagick, LibreOffice, Poppler) — `node-zerox/scripts/install-dependencies.js` · `checkAndInstall`
✓ Extração estruturada com esquema dividido por página (splitSchema) e modo híbrido de OCR + extração — `node-zerox/src/index.ts` · `splitSchema`
✓ Pipeline Python equivalente usando LiteLLM como camada de provedores — `py_zerox/pyzerox/models/modellitellm.py` · `LiteLLM`
✗ OCR local com Tesseract para corrigir orientação de páginas antes do LLM, com pool de workers — `node-zerox/src/utils/image.ts` · `getTesseractScheduler`

### getstream/chat-app-in-5-frameworks — descartar

- Código: 94 arquivos, 13 KB; linguagens: ts 10 arq., js 6 arq., tsx 3 arq., mjs 2 arq., svelte 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App React chama o SDK stream-chat-react com apiKey e token JWT fixados no código-fonte, sem backend próprio — `react-chat-app/src/App.js` · `useCreateChatClient`
✓ App Next.js é um wrapper client-side do mesmo SDK, montando ChannelList/Channel/MessageList — `nextjs-chat-app/components/App.tsx` · `useCreateChatClient`
✓ App Vue usa Pinia para guardar canais do stream-chat e enviar mensagens — `vue-chat-app/src/stores/streamStore.ts` · `useStreamStore`
✓ Componente Vue é apenas UI de chat (lista de canais, mensagens, contador de não lidas) — `vue-chat-app/src/App.vue` · `sendMessage`
✓ App Angular só faz bootstrap do componente raiz — `angular-chat-app/src/main.ts` · `bootstrapApplication`
✓ Configuração do SvelteKit com adapter-auto, sem lógica de domínio — `svelte-chat-app/svelte.config.js` · `config`
✓ Total de 13 KB de código em 94 arquivos, majoritariamente configs de build (package.json, tsconfig, eslint, tailwind) — `nextjs-chat-app/tailwind.config.ts` · `config`

### jaidedai/easyocr — descartar

- Código: 313 arquivos, 103 KB; linguagens: py 66 arq., rb 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 34.7 (RAG multimodal, que eventualmente consumiria OCR) — mas o código em si não serve

✓ CLI de console com entry_point que instancia o Reader e imprime caixas de texto por linha — `easyocr/cli.py` · `main`
✓ Empacotamento do pacote easyocr versão 1.7.2 sob licença Apache 2.0 — `setup.py` · `setup`
✓ Modelo de detecção CRAFT com backbone VGG16 e U-network para mapas de região de texto — `easyocr/craft.py` · `CRAFT`
✓ Pós-processamento que converte mapas de calor em caixas via connected components e minAreaRect do OpenCV — `easyocr/craft_utils.py` · `getDetBoxes_core`
✓ Wrapper de inferência do detector alternativo DBNet com quantização dinâmica em CPU — `easyocr/detection_db.py` · `get_detector`
✓ Classe principal que baixa modelos por URL, valida md5 e escolhe rede de reconhecimento por idioma — `easyocr/easyocr.py` · `Reader`
✓ Catálogo estático de modelos com URL e md5sum para craft, dbnet18 e dbnet50 — `easyocr/config.py` · `detection_models`
✓ Pipeline de reconhecimento separado (get_recognizer/get_text) para o módulo de leitura de texto — `easyocr/recognition.py` · `get_recognizer`

### juancruzrobledo/kb-creator — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos .md, nenhum código fonte em nenhuma linguagem — `README.md` · `README.md`
✓ Sem arquivo de licença no repositório — `README.md` · `README.md`
✗ Arquivo de skill em Markdown, sem implementação executável — `SKILL.md` · `SKILL.md`
✗ Pasta assets só com documentos de texto, sem templates de código ou contrato de estado implementado — `assets/canonical-templates.md` · `canonical-templates.md`
✗ Documento de perguntas estratégicas, apenas conteúdo textual — `assets/strategic-questions.md` · `strategic-questions.md`

### lak7/devildev — descartar

- Código: 498 arquivos, 1 KB; linguagens: tsx 261 arq., ts 133 arq., mjs 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (temas adjacentes já cobertos por F22 memória/RAG, F27 MCP e F31 coordenador de projetos, mas sem relação com este código)

✓ Aplicação Next.js com componentes de chat de projeto (lista de mensagens, entrada e cabeçalho) e componentes de 'pactos' exportados de um índice de módulo — `src/components/Project/index.ts` · `ChatMessageList`
✓ O código inclui uma tela de detalhe de pacto e listagem de pactos, indicando documentos de 'model pact' ligados a projetos (confirmado por migrations do Prisma sobre model_pact) — `src/components/Project/index.ts` · `PactDetailView`
✓ Há rotas de API do GitHub para auth, callback, import de repositórios, instalações do GitHub App e mcp-auth, mais webhook do GitHub em webhook/github — `src/components/Project/index.ts` · `PactList`
✓ Prompts dedicados a arquitetura inversa (extrair arquitetura de código existente) e opções de stack, com migrations que gravam stack e arch_options por usuário — `src/components/Project/index.ts` · `ChatInput`
✓ Sandbox de preview usando E2B (e2b.Dockerfile, e2b.toml) com script de compilação de página, para renderizar apps Next.js gerados — `src/components/Project/index.ts` · `ChatHeader`
✓ Editor de texto rico via Tipac/Tiptap com dezenas de ícones e extensões customizadas, para docs de contexto do projeto — `src/components/Project/index.ts` · `ChatMessageList`
✓ Pipeline de background com Inngest (rota api/inngest) e actions server-side como agentsFlow, retriever e reverse-architecture — `src/components/Project/index.ts` · `ChatMessageList`
✗ Monetização embutida: modelo de créditos/soul count no usuário (migrations de credit field e créditos padrão 200), assinatura, webhooks de Clerk e Dodo — `src/components/Project/index.ts` · `index`

### lamatic/docs — descartar

- Código: 1062 arquivos, 27 KB; linguagens: tsx 117 arq., ts 34 arq., js 6 arq., py 5 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Interface declarativa AgentKitData com dados de marketing de kits de agente (deployUrl, features, faq), conteúdo estático para o site de docs — `lib/agentKitData.ts` · `AgentKitData`
✓ Lista de templates de agentes apenas como dados estáticos (título, tags, complexidade), sem lógica de execução — `lib/templateData.ts` · `templates`
✓ Middleware do Next.js que reescreve requisições para o site de marketing landing.lamatic.ai — `middleware.ts` · `middleware`
✓ Mapeamento de rotas de notebooks do cookbook para caminhos de documentação — `lib/cookbook_route_mapping.ts` · `COOKBOOK_ROUTE_MAPPING`
✓ Mapeamento de caminhos legados de nós de integração para slugs, usado só para redirecionamentos do site — `lib/movedAppNodes.ts` · `MOVED_APP_NODES`
✓ Funções utilitárias de conversão entre caminhos de URL e caminhos de arquivo no GitHub para edição de docs — `lib/utils.ts` · `urlPathToGitHubPath`
✓ Hook de UI para rolagem horizontal com a roda do mouse, nada relacionado a agentes — `lib/useHorizontalScroll.ts` · `useHorizontalScroll`

### livehelperchat/livehelperchat — descartar

- Código: 6070 arquivos, 122 KB; linguagens: php 3811 arq., js 718 arq., ts 41 arq., svelte 22 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Front controller PHP com bootstrap de módulos, template e despacho de exceções, típico de aplicação web legada — `lhc_web/index.php` · `erLhcoreClassModule::moduleInit`
✓ Módulos administrativos apenas renderizam templates de configuração (departamentos, notificações, temas) — `lhc_web/modules/lhdepartment/index.php` · `erLhcoreClassTemplate::getInstance`
✓ Biblioteca de gráficos eZ Components embutida (constantes de símbolos, tipos de gráfico) — `lhc_web/ezcomponents/Graph/src/graph.php` · `ezcGraph`
✓ Widget de chat embutível em JavaScript empacotado com webpack, com iframe, TrustedHTML e push notifications — `lhc_web/design/defaulttheme/js/widgetv2/index.js` · `constructUIIframe`
✓ Configuração de módulo via formulário POST gravada em erLhcoreClassModelChatConfig — `lhc_web/modules/lhproduct/index.php` · `ezcInputForm::hasPostData`
✓ Código não é de agentes: 3.811 arquivos PHP e 718 JS de chat de suporte, nenhum mecanismo de LLM/gateway/tool calling nos trechos — `lhc_web/index.php` · `erLhcoreClassChatEventDispatcher::getInstance`

### lonelytransistor/launcherandroidtv — descartar

- Código: 99 arquivos, 80 KB; linguagens: java 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher Android TV que monta fileiras de cartões de apps, entradas de TV e filmes recomendados, com foco/teclado do controle remoto — `app/src/main/java/net/lonelytransistor/launcher/LauncherWindow.java` · `LauncherWindow`
✓ Barra de UI com RecyclerView, animação de foco por escala 1.1 e atraso de 200 ms — `app/src/main/java/net/lonelytransistor/launcher/LauncherBar.java` · `LauncherBar`
✓ Consulta do provedor de TV do Android (canais de prévia e Watch Next) para montar recomendações — `app/src/main/java/net/lonelytransistor/launcher/LauncherWindow2.java` · `LauncherWindow2`
✓ Cliente da API pública do JustWatch para buscar títulos populares por plataforma e tipo (filme/série) — `app/src/main/java/net/lonelytransistor/launcher/LauncherWindow2.java` · `JustWatch`
✓ Cartão de filme com título, descrição, ícone de estado, barra de progresso e nota IMDB — `app/src/main/java/net/lonelytransistor/launcher/MovieCard.java` · `MovieCard`
✓ Janela de apps recentes com grade horizontal e animação de foco — `app/src/main/java/net/lonelytransistor/launcher/RecentsWindow.java` · `RecentsWindow`
✓ Inventário de apps instalados do aparelho por categoria (vídeo, áudio, jogos) — `app/src/main/java/net/lonelytransistor/launcher/RecentsWindow.java` · `ApkRepo`

### manjunathshiva/mistral-ocr-demo — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas PDFs (calendário acadêmico, syllabus, tabela de horários), dois notebooks Jupyter e README/LICENSE; nenhum arquivo de código-fonte em linguagem alguma — `README.md` · `README`
✗ Notebook de uso do OCR com conteúdo educacional (Grade4), não biblioteca nem serviço — `Grade4_MistralOCR.ipynb` · `Grade4_MistralOCR`
✗ Notebook de revisão/experimento do OCR, sem API, testes ou empacotamento — `MistralOCR_Review.ipynb` · `MistralOCR_Review`
✗ Tamanho total de bytes de código indicado como 'nenhuma' e 0 KB de tamanho, confirmando ausência de código real — `LICENSE` · `LICENSE`
✗ Resumo declara '(nenhum arquivo de código encontrado)' nos trechos centrais, ou seja, não há funções/structs a citar — `README.md` · `MistralOCR_Review`

### meituan-longcat/longcat-video — descartar

- Código: 61 arquivos, 89 KB; linguagens: py 35 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de vídeo com DiT, VAE e scheduler de flow matching carregados de checkpoints diffusers — `run_demo_text_to_video.py` · `LongCatVideoPipeline`
✓ Geração de avatar falado a partir de áudio, com separação de vocais ONNX e embedding de áudio (wav2vec2/whisper) — `run_demo_avatar_single_audio_to_video.py` · `LongCatVideoAvatarPipeline`
✓ Continuação de vídeo longo por segmentos com cache de KV — `run_demo_long_video.py` · `generate_vc`
✓ Refinamento em 720p via LoRA e atenção block-sparse — `run_demo_image_to_video.py` · `enable_bsa`
✓ Quantização do DiT em INT8 e FP8 nos FFN — `longcat_video/modules/quantization.py` · `load_quantized_dit`
✓ Paralelismo de contexto (split espacial) sobre torch.distributed/NCCL — `longcat_video/context_parallel/context_parallel_util.py` · `init_context_parallel`
✓ Sincronização de forma do embedding de áudio entre ranks CP — `run_demo_avatar_single_audio_to_video.py` · `cp_broadcast`
✗ Utilitários de LoRA: carregar, mesclar estaticamente e misturar duas LoRAs — `longcat_video/modules/lora_utils.py` · `load_lora`

### nextcloud/server — descartar

- Código: 13850 arquivos, 81 KB; linguagens: php 3445 arq., js 1885 arq., ts 412 arq., vue 373 arq., sh 7 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (AGPL-3.0-only / AGPL-3.0-or-later))
- Serve ao zylos: Nada: é um servidor de arquivos/colaboração em PHP/JS, sem gateway de modelos, agentes, sandbox de código ou MCP. O único paralelo tênue (rate limiting, audit log, CSP) já está coberto pelo plano (16.7, 16.8, 18.6).
- Já no plano: não

✓ Contêiner de serviços central que registra centenas de serviços e aliases de interface (autenticação, arquivos, segurança) via injeção de dependência — `lib/private/Server.php` · `Server`
✓ Roteador HTTP baseado no Symfony que carrega rotas de apps habilitados (appinfo/routes.php) e rotas de atributos — `lib/private/Route/Router.php` · `findMatchingRoute`
✓ Ponto de entrada de requisição que resolve controlador via DI, executa middleware e escreve cabeçalhos, cookies e saída — `lib/private/AppFramework/App.php` · `main`
✓ Bootstrapping do front controller com tratamento de exceções e páginas de erro (503/429/500) para requisições web — `index.php` · `handleRequests`
✓ Frontend legado Vue/TS que apenas expõe helpers deprecados (locais, URLs, permissões, CSRF) para apps do Nextcloud — `core/src/OC/index.js` · `getCurrentUser`
✓ Sessão em memória simples (array não persistente) usada em CLI/testes — `lib/private/Session/Memory.php` · `Memory`
✓ Recarga de token CSRF no cliente web ao submeter formulário de senha — `core/src/main.ts` · `initCore`

### nielsvanvelzen/tv-launcher — descartar

- Código: 83 arquivos, 10 KB; linguagens: kt 44 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Activity principal que apenas refresca listas de apps, inputs e canais da TV ao resumir — `app/src/main/kotlin/nl/ndat/tvlauncher/LauncherActivity.kt` · `LauncherActivity`
✓ Resolver de canais do provedor de TV do Android para popular o banco local — `app/src/main/kotlin/nl/ndat/tvlauncher/data/resolver/ChannelResolver.kt` · `ChannelResolver`
✓ Banco SQLite via SQLDelight com adapters para enums e colunas inteiras — `app/src/main/kotlin/nl/ndat/tvlauncher/data/DatabaseContainer.kt` · `DatabaseContainer`
✓ Repositório de inputs HDMI/TV com refresh a partir do sistema — `app/src/main/kotlin/nl/ndat/tvlauncher/data/repository/InputRepository.kt` · `InputRepository`
✓ Helper que verifica e pede o papel de launcher padrão via RoleManager — `app/src/main/kotlin/nl/ndat/tvlauncher/util/DefaultLauncherHelper.kt` · `DefaultLauncherHelper`
✓ UI Compose para TV com abas Home e Apps e cartões de programas — `app/src/main/kotlin/nl/ndat/tvlauncher/ui/tab/home/HomeTab.kt` · `HomeTab`

### openmathlib/openblas — descartar

- Código: 12855 arquivos, 201 KB; linguagens: c 6910 arq., h 90 arq., py 21 arq., cpp 5 arq., sh 4 arq.; licença detectada: LICENSE: Copyright (c) 2011-2014, The OpenBLAS Project All rights reserved. (modelo: BSD de 3 cláusulas (OpenBLAS Project; partes da University of Texas at Austin))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa a API CBLAS completa (rotinas nível 1/2/3 como dgemm, dnrm2, idamax) com exportação de símbolos — `cblas.h` · `cblas_dgemm`
✓ Controla número de threads detectando CPUs via sysconf/sched_getaffinity no Linux, GetSystemInfo no Windows e sysctl nos BSDs — `driver/others/memory.c` · `get_num_procs`
✓ Gerencia pool de buffers de memória por thread com TLS, usando mmap no Unix e VirtualAlloc/MEM_LARGE_PAGES no Windows — `driver/others/memory.c` · `gotoblas`
✓ Expõe controle de threads e cancelamento cooperativo de operações em voo (token por thread com bit de cancelamento) — `cblas.h` · `openblas_cancel`
✓ Define primitivas de sincronização de baixo nível com spinlock em assembly específico por arquitetura (ldrex/strex em ARM, ldq_l/stq_c em Alpha) — `common_arm.h` · `blas_lock`
✓ Define barreiras de memória por arquitetura (dmb ish em ARM64, __dmb via MSVC intrínseco) — `common_arm64.h` · `WhereAmI`
✓ Tem backend dinâmico por CPU (DYNAMIC_ARCH) com tabela de despacho gotoblas para kernels de bgemm/bgemv — `common_b.h` · `BGEMM_KERNEL`
✓ Tipos numéricos amplos: bfloat16 e hfloat16 definidos como uint16_t ou _Float16 conforme arquitetura — `common.h` · `blasint`

### ornicar/lila — descartar

- Código: 16665 arquivos, 54 KB; linguagens: scala 1479 arq., ts 727 arq., js 182 arq., mjs 5 arq., py 5 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação web Play/Scala com controladores MVC de domínio de xadrez (torneios, puzzles, relay, simuls), sem nenhum módulo de agente de IA — `app/controllers/Main.scala` · `class Main`
✓ Interface web em TypeScript com Snabbdom para o lobby, sem cockpit genérico reutilizável — `ui/lobby/src/main.ts` · `patch`
✓ Detecção de dessincronização do cliente de partida com o servidor via timer e reload — `ui/round/src/server.ts` · `checkForDesync`
✓ Ferramentas de moderação de usuários (shadowban, marcação de engine,_ip/fingerprint) para anti-trapaça, não relacionada a agentes — `app/controllers/Mod.scala` · `impersonate`
✓ Interface de administração exibindo logins, IPs e fingerprints de usuários vinculados — `app/views/user/mod.scala` · `identification`
✓ Gráficos de avaliação de partida com Chart.js (linha de ply, temas claro/escuro) — `ui/chart/src/index.ts` · `plyLine`
✓ Pipeline de build do frontend (esbuild, sass, tsc, i18n) específico do Lichess — `ui/.build/src/main.ts` · `boolArg`
✗ CLI interno do servidor que despacha comandos via Bus com timeout de 1 segundo (uptime, announce, assets) — `modules/api/src/main/Cli.scala` · `Cli.run`

### philwin94/ocrmypdf-gui — descartar

- Código: 4 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Constrói comandos ocrmypdf com flags --language, --force-ocr, --deskew, --clean e --optimize a partir de widgets Tkinter — `ocr_gui.py` · `run_ocr`
✓ Processa em lote todos os PDFs de uma pasta de entrada, um subprocess.run por arquivo, contando sucessos e erros — `ocr_gui.py` · `run_ocr`
✓ Executa o binário externo ocrmypdf via subprocess com captura de stdout/stderr — `ocr_gui.py` · `run_ocr`
✓ Trata FileNotFoundError para avisar que o ocrmypdf não está no PATH e interromper o lote — `ocr_gui.py` · `run_ocr`
✓ Seleção de pastas de entrada/saída via filedialog.askdirectory — `ocr_gui.py` · `select_input_folder`
✓ Nomes de saída derivados do original com sufixo _ocr.pdf — `ocr_gui.py` · `run_ocr`
✓ Interface inteira em Tkinter com variáveis globais e loop mainloop; nada de Rust, gateway, daemon ou MCP — `ocr_gui.py` · `run_ocr`

### pikepdf/pikepdf — descartar

- Código: 454 arquivos, 70 KB; linguagens: py 85 arq., cpp 29 arq., h 14 arq., ps1 1 arq., sh 1 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe bindings nanobind de formulários AcroForm do qpdf (campos, flags, aparições) — `src/core/acroform.cpp` · `init_acroform`
✓ Implementa anexos de arquivos embutidos com manutenção do array /AF do catálogo — `src/core/embeddedfiles.cpp` · `create_filespec`
✓ Sistema de locks de Pdf por binding verificado em tempo de compilação — `src/core/locked_bindings.h` · `LockedFunctionT`
✓ Filtro de stream JBIG2 que delega decodificação a código Python via pipeline — `src/core/jbig2-inl.h` · `JBIG2StreamFilter`
✓ Binding do QPDFJob para executar operações qpdf configuradas por JSON/argv — `src/core/job.cpp` · `job_from_json_str`
✓ Pipeline que repassa logs do qpdf ao módulo logging do Python — `src/core/logger.cpp` · `Pl_PythonLogger`
✓ Módulo Python de sanitização de PDF (remoção de conteúdo perigoso) — `src/pikepdf/sanitize.py` · `sanitize`
✓ Binding de anotações PDF com retângulo, flags e streams de aparição — `src/core/annotation.cpp` · `init_annotation`

### pymupdf/pymupdf — descartar

- Código: 1012 arquivos, 1122 KB; linguagens: py 26 arq., h 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (com alternativa comercial da Artifex) — contaminante para uso em biblioteca, indica apenas consumir como binário externo se necessário)
- Serve ao zylos: Poderia, no máximo, servir de referência de parser de PDF/OCR de documentos caso o zylos um dia queira ingerir PDFs no RAG (F22/F34.7) — mas como dependência Python AGPL em projeto Rust, não é reaproveitável diretamente. O código é de PDFs, não de agentes, gateway nem memória.
- Já no plano: F22 (memória semântica/RAG, itens 22.1-22.8) e F34.7 (RAG multimodal: figuras, tabelas e equações) já cobrem a ingestão de documentos; nada cobre um parser PDF como dependência AGPL

✓ CLI de inspeção e manipulação de PDFs (show, clean, join, arquivos embutidos) sobre os bindings Python do MuPDF — `src/__main__.py` · `recoverpix`
✓ Autenticação de documentos PDF protegidos por senha com níveis user/owner — `src/__main__.py` · `open_file`
✓ Processamento concorrente de páginas via multiprocessing (Pool e fork) para extração em lote — `src/_apply_pages.py` · `_worker_fn`
✓ Detecção de cabeçalho de tabela por classificação heurística de células (money, percent, date_period, code_id) sobre grade de texto — `src/_table_headers.py` · `cell_type`
✓ Refinamento de grade de tabela usando geometria de texto e desenhos vetoriais, com índice ordenado de centros de palavras — `src/_table_refine.py` · `_WordCenterIndex`
✓ Reconstrução de células mescladas (colspan/rowspan) de tabelas detectadas — `src/_table_spans.py` · `SpanCell`
✓ Ponto de entrada apenas Python (26 arquivos py, 1 h); nenhum código Rust ou de agentes no repositório — `src_classic/__main__.py` · `doc_join`

### qihoo360/induocrbench — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore do repositório contém apenas README.md, README_zh-CN.md e uma imagem assets/InduOCRBench_overview.png; não há nenhum arquivo de código fonte — `README.md` · `InduOCRBench_overview.png`
✓ O resumo de linguagens reporta zero bytes de código, confirmando ausência total de implementação — `README_zh-CN.md` · `README_zh-CN.md`
✓ Não existe arquivo de licença no repositório — `README.md` · `README.md`

### rapidai/rapidocr — descartar

- Código: 191 arquivos, 56 KB; linguagens: py 86 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python e atua em visão/OCR, não em agentes. Poderia um dia alimentar o item 34.7 (RAG multimodal: OCR de figuras/tabelas ligado à seção), mas como dependência externa, não como código a assimilar.
- Já no plano: 34.7 (RAG multimodal) tangencia o tema; nada mais no índice cobre OCR

✓ Pipeline completo de OCR com detecção, classificação de orientação e reconhecimento orquestrados numa classe chamável — `python/rapidocr/main.py` · `RapidOCR`
✓ Calcula caixas por caractere/palavra mapeando crops de volta à imagem original, inclusive rotação de 180° do classificador — `python/rapidocr/cal_rec_boxes/main.py` · `CalRecBoxes`
✓ Classificador de orientação de texto com pré-processamento redimensionando/normalizando batches — `python/rapidocr/ch_ppocr_cls/main.py` · `TextClassifier`
✓ Detector de texto DB com pós-processamento e ordenação estável de caixas por linha/coluna — `python/rapidocr/ch_ppocr_det/main.py` · `TextDetector`
✓ Reconhecedor CTC com dicionário baixado sob demanda e suporte a línguas RTL — `python/rapidocr/ch_ppocr_rec/main.py` · `TextRecognizer`
✓ Camada de motor de inferência plugável com múltiplos backends via fábrica — `python/rapidocr/inference_engine/onnxruntime/main.py` · `OrtInferSession`
✓ Backend alternativo MNN implementando a mesma interface de sessão — `python/rapidocr/inference_engine/mnn/main.py` · `MNNInferSession`
✓ Código real de produção com testes amplos, não apenas documentação — `python/tests/test_det_cls_rec.py` · `test_det_cls_rec`

### roboflow/multimodal-maestro — descartar

- Código: 89 arquivos, 49 KB; linguagens: py 44 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Typer que apenas registra sub-apps de receitas de treino por modelo e comandos info/version — `maestro/cli/main.py` · `find_training_recipes`
✓ Descobre dinamicamente receitas de treino (florence_2, paligemma_2, qwen_2_5_vl) e avisa se a importação falha — `maestro/cli/introspection.py` · `find_training_recipes`
✓ Resolve dataset local ou baixa via API do Roboflow exigindo ROBOFLOW_API_KEY, e cria DataLoaders de treino/validação/teste detectando formato JSONL ou COCO — `maestro/trainer/common/datasets/core.py` · `resolve_dataset_path`
✓ Adapter que converte anotações COCO em pares prefix/suffix para treino de VLM — `maestro/trainer/common/datasets/core.py` · `COCOVLMAdapter`
✓ Trainer Lightning para Florence-2 com LoRA/freeze, métricas mAP via supervision e checkpoints — `maestro/trainer/models/florence_2/core.py` · `Florence2Trainer`
✓ Trainer análogo para PaliGemma-2, com configuração dataclass (otimização, batch, métricas) — `maestro/trainer/models/paligemma_2/core.py` · `PaliGemma2Trainer`
✓ Trainer para Qwen2.5-VL que usa sv.Detections.from_vlm para converter saídas de texto do modelo em caixas para avaliação — `maestro/trainer/models/qwen_2_5_vl/core.py` · `Qwen25VLTrainer`
✓ Configuração de logging global de Lightning/Transformers por variáveis de ambiente, sem relação com agentes — `maestro/trainer/logger.py` · `get_maestro_logger`

### roboflow/notebooks — descartar

- Código: 118 arquivos, 8 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ O único script Python do repositório gera a tabela de notebooks no README a partir de um CSV, injetando-a entre dois tokens — `automation/autogenerate_notebooks_table.py` · `inject_markdown_table_into_readme`
✓ O README é dividido em seções modeladas por um Enum com valores 'models', 'trackers' e 'skills' — `automation/autogenerate_notebooks_table.py` · `READMESection`
✓ Cada linha do CSV vira uma entrada de tabela com campos display_name, notebook_name e seção validados por contagem de 9 campos — `automation/autogenerate_notebooks_table.py` · `TableEntry`
✗ O conteúdo principal são ~110 notebooks .ipynb de tutorial de treinamento e uso de modelos de visão (YOLO, SAM, RF-DETR, PaliGemma), não código de produto — `notebooks/train-yolov8-object-detection-on-custom-dataset.ipynb` · `NOTEBOOKS_ROOT_PATH`
✗ Há um workflow de CI que regenera a tabela do README quando PRs são mesclados — `.github/workflows/rebuild-readme-notebooks-table-on-pr-merge-to-main.yml` · `AUTOGENERATED_NOTEBOOKS_TABLE_TOKEN`
✗ Os notebooks cobrem tarefas de OCR com GLM-OCR e extração de JSON com PaliGemma2/Qwen2.5-VL, mas apenas como tutorial executável no Colab — `notebooks/how-to-finetune-paligemma2-for-json-data-extraction.ipynb` · `SKILLS_SECTION_HEADER`
✗ Sem arquivo de licença no repositório — `README.md` · `WARNING_HEADER`

### roboflow/supervision — descartar

- Código: 588 arquivos, 511 KB; linguagens: py 160 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Padroniza resultados de detectores de objetos em um dataclass com xyxy, máscaras, confiança, class_id e tracker_id — `src/supervision/detection/core.py` · `Detections`
✓ Define anotadores que desenham caixas e rótulos sobre imagens com OpenCV/Pillow — `src/supervision/annotators/core.py` · `BoxAnnotator`
✓ Padroniza resultados de classificadores (CLIP, Ultralytics, timm) com validação e top-k — `src/supervision/classification/core.py` · `Classifications`
✓ Carrega/exporta datasets em COCO, YOLO, Pascal VOC, LabelMe e CreateML com validação de class_id — `src/supervision/dataset/core.py` · `load_coco_annotations`
✓ Modela mapas de profundidade (disparidade, métrico, inverso relativo) com parâmetros de câmera estéreo — `src/supervision/depth/core.py` · `DepthMap`
✓ Primitivas geométricas 2D (ponto, vetor, posição de âncora) usadas pelos anotadores — `src/supervision/geometry/core.py` · `Vector`
✓ Reexporta famílias de NMS/merge de caixas e máscaras a partir do núcleo de detecção — `src/supervision/detection/core.py` · `box_non_max_suppression`

### rocm-developer-tools/hipcc — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém um único arquivo, README.md, e nenhum código fonte — `README.md` · `README`
✗ Resumo declara 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `README`
✗ Linguagens por bytes de código: nenhuma; tamanho 0 KB — `README.md` · `README`
✗ Sem arquivo de licença identificado — `README.md` · `README`

### snapotter-hq/snapotter — descartar

- Código: 8822 arquivos, 25 KB; linguagens: ts 713 arq., tsx 328 arq., mjs 47 arq., py 46 arq., sh 39 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de imagens com pipeline de operações sobre sharp (resize, crop, strip-metadata etc.) e materialização de estágios — `packages/image-engine/src/engine.ts` · `processImage`
✓ OCR e Tesseract com metadados de execução, limites de entrada e seleção de família de idioma — `packages/ai/src/index.ts` · `runAdaptiveTesseract`
✓ OCR de PDF preparando páginas e rodando Tesseract sobre PDF — `packages/ai/src/index.ts` · `runTesseractPdf`
✓ Verificação de integridade/assinatura do runtime de OCR baixado (índice assinado e chaves de confiança) — `packages/ai/src/index.ts` · `verifyRuntimeIndex`
✓ Motor de documentos chamando binaries externos (ghostscript, qpdf, pdfcpu, pandoc, libreoffice) para operações de PDF — `packages/doc-engine/src/index.ts` · `qpdfMerge`
✓ Worker de jobs com filas, reconciliação, backoff de erro e arquivamento de auditoria na API — `apps/api/src/jobs/worker.ts` · `worker-pipeline`
✓ Remoção de fundo via dispatcher Python com status e shutdown — `packages/ai/src/index.ts` · `PythonDispatcher`
✓  Internacionalização com 21 locales e carregadores dinâmicos — `packages/shared/src/i18n/index.ts` · `loadTranslations`

### sunnychase/open-higgsfield-ai — descartar

- Código: 53 arquivos, 69 KB; linguagens: js 16 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador SPA simples que troca conteúdo por innerHTML e importa componentes ImageStudio/VideoStudio/CinemaStudio — `src/main.js` · `navigate`
✓ Guarda a chave de API do usuário em localStorage sem cofre ou criptografia — `src/components/AuthModal.js` · `AuthModal`
✓ Seletor estilo roleta de câmera/lente/focal/abertura que só alimenta o prompt de texto — `src/components/CameraControls.js` · `CameraControls`
✓ Estúdio cinema que monta prompt via buildNanoBananaPrompt e chama a API muapi — `src/components/CinemaStudio.js` · `CinemaStudio`
✓ Estúdio de imagem com lista de modelos t2i e enums de resolução/megapixels — `src/components/ImageStudio.js` · `ImageStudio`
✓ Código é manipulação direta de DOM com document.createElement, sem framework nem estado persistente real — `src/components/SettingsModal.js` · `SettingsModal`
✓ Residual de template Vite (contador de exemplo) que não serve a nada — `src/counter.js` · `setupCounter`

### tesseract-ocr/tessdata — descartar

- Código: 171 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0 (aplicável aos modelos; nota: o conteúdo dos .traineddata pode ter origem/termos próprios documentados no README))
- Serve ao zylos: nada. Só seria útil como dado de entrada (arquivos .traineddata) caso o zylos um dia implemente OCR local via Tesseract; não há mecanismo, algoritmo ou componente reaproveitável — o motor está no tesseract-ocr/tesseract, não aqui.
- Já no plano: não. Nada de OCR/modelos de visão está no índice; o item 34.7 menciona RAG multimodal (figuras/tabelas), mas como extração própria, sem Tesseract.

✓ Há um arquivo de fonte embutida para geração de PDF pesquisável — `pdf.ttf` · `ttf`
✓ A pasta configs contém apenas arquivos de configuração do motor Tesseract, não código — `configs` · `configs`
✓ O projeto referencia um submódulo via .gitmodules, não implementação própria — `.gitmodules` · `submodule`
✗ O repositório é composto de 171 entradas, quase todas arquivos binários de modelo OCR com extensão .traineddata, sem nenhum byte de código-fonte — `eng.traineddata` · `traineddata`
✗ Há modelos por idioma (por exemplo português e chinês simplificado/tradicional) na raiz da árvore — `por.traineddata` · `traineddata`
✗ Há modelos verticais específicos para chinês e japonês, indicando suporte a escrita vertical — `chi_sim_vert.traineddata` · `traineddata`
✗ Existe uma subpasta script/ com modelos por sistema de escrita (latino, cirílico, Han simplificado, etc.) — `script/HanS.traineddata` · `traineddata`
✗ Há um modelo auxiliar de detecção de orientação e script (osd) — `osd.traineddata` · `traineddata`

### tesseract-ocr/tesseract — descartar

- Código: 775 arquivos, 196 KB; linguagens: cpp 273 arq., h 250 arq., java 13 arq., sh 4 arq., py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um motor de OCR C++ standalone, e o zylos é Rust; no máximo serviria via binário externo ou FFI se um dia o plano quiser OCR de imagens no RAG multimodal (34.7), que hoje não exige isso.
- Já no plano: não

✓ API pública principal encapsula todo o pipeline de OCR com Init datapath/idioma/OEM, SetVariable e Recognize — `src/api/baseapi.cpp` · `TessBaseAPI::Init`
✓ CLI define modos de segmentação de página (PSM 0-13) e modos de motor (OEM 0-3) via mapas string→valor — `src/tesseract.cpp` · `stringToPSM`
✓ Renderizador de saída em XML ALTO com caixas, confiança por palavra e estilos de fonte — `src/api/altorenderer.cpp` · `TessBaseAPI::GetAltoText`
✓ Renderizador hOCR com bbox, coeficientes de baseline e atributos de linha — `src/api/hocrrenderer.cpp` · `TessBaseAPI::GetHOCRText`
✓ Detecção de SIMD em tempo de execução (AVX512, AVX2, FMA, SSE, NEON, RVV) para kernels de rede neural — `src/arch/simddetect.cpp` · `SIMDDetect`
✓ C API estável que envolve TessBaseAPI e os renderizadores para consumo externo — `src/api/capi.cpp` · `TessBaseAPICreate`
✓ Detecção de orientação e script da página no motor legado — `src/ccmain/osdetect.cpp` · `osdetect`
✗ Kernel de matriz INT8 SIMD otimizado por arquitetura usado pelo motor LSTM — `src/arch/intsimdmatrixavx2.cpp` · `IntSimdMatrixAVX2`

### nvidia/cosmos3-edge — indisponível

repositório inexistente ou privado
