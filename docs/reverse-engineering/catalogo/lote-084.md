# Catálogo — lote 084

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 39 · indisponível 3 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [pettha/tts-attention-alert](https://github.com/pettha/tts-attention-alert) | garimpar | Código real e testado de alertas de atenção no Windows (TTS, overlay pulsante e áudio-duck) acoplado a hooks do Claude Code; não é inferência, mas o mecanismo de notificação de aprovação pendente com escalonamento é reaproveitável no app desktop. |
| 2 | [protectai/llm-guard](https://github.com/protectai/llm-guard) | garimpar | Biblioteca Python madura de scanners de entrada/saída para LLM (injeção, segredos, anonimização, PII) com pipeline scan_prompt/scan_output e API FastAPI; mecanismos concretos e reaproveitáveis como referência de design para o egress/shield do zylos, embora em Python e não em Rust. |
| 3 | [pymupdf/pymupdf4llm](https://github.com/pymupdf/pymupdf4llm) | garimpar | Pipeline Python maduro de extração PDF→Markdown/chunks com chunking estruturado, OCR por decisão ONNX e conversão em lote — não é inferência de modelos, é ingestão/documento; útil como referência para F22 (fatiamento e RAG), mas não mecanismo novo que o plano não cubra. |
| 4 | [rjspence3/claude-hooks](https://github.com/rjspence3/claude-hooks) | garimpar | Conjunto pequeno mas real de ganchos shell/Python para o laço do agente (auto-commit, bloqueio de comandos, roteador de modelo por fase, injeção de contexto), útil como referência direta para itens do plano, embora nada seja mecanismo novo. |
| 5 | [satyamamarpandey/claudetokensap](https://github.com/satyamamarpandey/claudetokensap) | garimpar | Plugin JavaScript para hooks do Claude Code com mecanismos concretos de economia de contexto (compressão de saída, resumo de arquivos, orçamento de tokens) que podem inspirar itens do plano, mas é código Node dependente do ecossistema Claude Code, não reaproveitável direto em Rust |
| 6 | [shariqriazz/openwiki](https://github.com/shariqriazz/openwiki) | garimpar | Código Rust real e denso de indexação/RAG de repositórios (chunks tree-sitter, grafo de dependências, busca híbrida, reindexação incremental) que pode complementar o F22, mas sem licença e com sobreposição parcial do plano. |
| 7 | [smol-machines/smolvm](https://github.com/smol-machines/smolvm) | garimpar | Runtime de microVMs OCI maduro em Rust, mas pesado demais para o sandbox do zylos que já escolheu WASM/nativo e sem Docker; só pedaços de protocolo/egress/credenciais valem garimpo. |
| 8 | [stevegustafson32/google-multi-account](https://github.com/stevegustafson32/google-multi-account) | garimpar | Servidor MCP real e maduro (JS) com múltiplas contas Google, portão determinístico de ferramentas com efeito colateral e tokens no keychain — mecanismos aproveitáveis além do escopo atual do 27A |
| 9 | [osmosis-labs/osmosis](https://github.com/osmosis-labs/osmosis) | descartar | Blockchain DEX em Cosmos SDK (Go) para trocas de tokens; nada ligado a inferência, agentes de IA ou qualquer pilar do zylos — a categoria antiga era erro de classificação. |
| 10 | [owebeeone/pythonopenscad](https://github.com/owebeeone/pythonopenscad) | descartar | Biblioteca Python de geração de scripts OpenSCAD/CAD (geometria 3D, renderização, visualizador OpenGL) sem nenhuma relação com agentes de IA, inferência ou modelos — categoria antiga era erro; sem arquivo de licença no nível do projeto (apenas LGPL-2.1 citado no cabeçalho dos fontes). |
| 11 | [paddlepaddle/paddleocr](https://github.com/paddlepaddle/paddleocr) | descartar | Biblioteca Python/C++ de OCR com modelos Paddle e MCP server próprio; não é código Rust nem mecanismo de agente que o plano não cubra. |
| 12 | [paramify/paramify-plugin](https://github.com/paramify/paramify-plugin) | descartar | Não há código algum: só manifestos JSON de plugin Claude, README e .gitignore, com zero bytes de código e sem licença. |
| 13 | [pesser/pytorch_diffusion](https://github.com/pesser/pytorch_diffusion) | descartar | Código Python/PyTorch de difusão de imagens (DDPM) sem qualquer relação com agentes de IA, gateway, ferramentas ou infraestrutura do zylos. |
| 14 | [pimzino/spec-workflow-mcp](https://github.com/pimzino/spec-workflow-mcp) | descartar | Servidor MCP de fluxo de trabalho de especificação em TypeScript com dashboard React para documentos/tarefas/aprovações de especificação; é um produto vertical autônomo cujo mecanismo (especificações em Markdown, aprovação em arquivo, dashboard) já é amplamente coberto pelo plano do zylos e não é reutilizável em Rust. |
| 15 | [podman-container-tools/podman](https://github.com/podman-container-tools/podman) | descartar | Projeto Go gigante de motor de contêineres; nada de mecanismo novo em Rust para o plano, que já cobre Podman como executor externo. |
| 16 | [princeton-nlp/autocompressors](https://github.com/princeton-nlp/autocompressors) | descartar | Pesquisa de treino/avaliação de compressores de contexto via softprompts treináveis em PyTorch/HF; nada disso é código reaproveitável num agente Rust em produção. |
| 17 | [princeton-nlp/tree-of-thought-llm](https://github.com/princeton-nlp/tree-of-thought-llm) | descartar | Código de pesquisa em Python (ToT com GPT-4/OpenAI antigo) para três tarefas de benchmark; mecanismo genérico de busca em árvore (gerar/avaliar/votar) é ideia já amplamente coberta pelo planejamento de planejamento/conselho do zylos, sem peça reaproveitável em Rust. |
| 18 | [promptbookgg/claude-code-plugin](https://github.com/promptbookgg/claude-code-plugin) | descartar | Plugin JavaScript depreciado de telemetria de sessões do Claude Code que envia estatísticas agregadas para uma API externa; sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 19 | [qibin0506/cortex](https://github.com/qibin0506/cortex) | descartar | Pipeline educacional em Python para treinar um mini-LLM próprio (pretrain/SFT/DPO/PPO/GRPO); nada reaproveitável em Rust para o zylos, que consome provedores e não treina modelos. |
| 20 | [qibin0506/llm_model](https://github.com/qibin0506/llm_model) | descartar | Implementação didática em Python/PyTorch da arquitetura de um LLM (atenção, Gated DeltaNet, MoE, RoPE, KV cache) — nada rodeável como serviço de inferência e sem relação com o stack Rust do zylos. |
| 21 | [qinnovates/bci-security](https://github.com/qinnovates/bci-security) | descartar | Servidor MCP TypeScript específico de segurança neuro-BCI (domínio alheio ao zylos) e sem licença para o código; nada de mecanismo reaproveitável que o plano não cubra. |
| 22 | [qwenlm/qwen3-coder](https://github.com/qwenlm/qwen3-coder) | descartar | Repositório de benchmarks/fine-tuning/demos em Python e Go para os modelos Qwen Coder, sem mecanismo reaproveitável em Rust para o zylos. |
| 23 | [raqueljezweb/anythingllm-mcp-server](https://github.com/raqueljezweb/anythingllm-mcp-server) | descartar | É um wrapper MCP em JavaScript (não Rust) que apenas repassa chamadas HTTP à API do AnythingLLM; mecanismo trivial que o plano já cobre melhor. |
| 24 | [raymondhuang210129/llama.cpp-adaptive-kv-streaming](https://github.com/raymondhuang210129/llama.cpp-adaptive-kv-streaming) | descartar | Fork do llama.cpp em C++ com roadmarks de KV adaptativo; os trechos mostrados são código genérico do upstream (runtime Jinja, servidor HTTP, CI) sem mecanismo reaproveitável para um projeto Rust de agentes. |
| 25 | [razzmatazz/csharp-language-server](https://github.com/razzmatazz/csharp-language-server) | descartar | Servidor de linguagem C# em F# (LSP sobre Roslyn); não há trechos de código reais disponíveis (nenhum símbolo verificável) e o domínio não serve aos mecanismos Rust do zylos. |
| 26 | [rebase-energy/timedatamodel-skill](https://github.com/rebase-energy/timedatamodel-skill) | descartar | Não há código algum: é só um pacote de skill em Markdown/JSON para o Claude (documentos de referência de data model), sem nada executável ou reaproveitável em Rust para o zylos. |
| 27 | [redhatofficial/redhatfont](https://github.com/redhatofficial/redhatfont) | descartar | É apenas um repositório de fontes tipográficas (binários .ttf/.otf/.woff2 e fontes-fonte .glyphs), sem nenhum código de software; nada relacionado a IA, agentes, inferência ou modelos. |
| 28 | [remotivated/job-hunt-skills](https://github.com/remotivated/job-hunt-skills) | descartar | Plugin de skills de busca de emprego para Claude/Codex (prompts, graders em Markdown, empacotamento e checagens de docs); nada de agentes Rust, gateway, memória ou coordenação. |
| 29 | [rishurajgautam24/free-claude-code](https://github.com/rishurajgautam24/free-claude-code) | descartar | Proxy Python que traduz Anthropic API para provedores OpenAI-compatíveis e intercepta chamadas internas do Claude Code com respostas locais; já coberto pelas fases F28/F27 do plano, que são em Rust |
| 30 | [roboflow/inference](https://github.com/roboflow/inference) | descartar | Servidor de inferência de visão computacional em Python (PyTorch/ONNX, Docker, GPU) — domínio e stack alheios ao zylos, que já cobre gateway de modelos e execução sandbox nas fases próprias |
| 31 | [rocmsoftwareplatform/composable_kernel](https://github.com/rocmsoftwareplatform/composable_kernel) | descartar | Biblioteca C++ de kernels GPU (GEMM/conv/MFMA) para ROCm/AMD, sem relação com agentes de IA, gateway, MCP ou qualquer mecanismo do zylos; não há Rust nem mecanismo reaproveitável pelo plano. |
| 32 | [rumitdev/claude-api-contract-forge](https://github.com/rumitdev/claude-api-contract-forge) | descartar | Sem nenhum código: é só um pacote de skill em Markdown com checklist e referências para gerar APIs, nada reaproveitável ao projeto Rust do zylos. |
| 33 | [rupesh4604/rs-dl-architect](https://github.com/rupesh4604/rs-dl-architect) | descartar | Não há nenhum código real: 0 bytes de código, só um SKILL.md com referências em Markdown de visão computacional/deep learning, sem relação com o zylos. |
| 34 | [ruyue0001/rl-icl](https://github.com/ruyue0001/rl-icl) | descartar | O resumo não mostra nenhum arquivo de código (0 arquivos, 0 KB, sem licença), então não há código real para julgar. |
| 35 | [ryokamoi/llm-self-correction-papers](https://github.com/ryokamoi/llm-self-correction-papers) | descartar | Não há nenhum código: só LICENSE, README.md e uma imagem; é uma coleção de referências sobre autocorreção de LLM, sem mecanismo reaproveitável. |
| 36 | [searxng/searxng](https://github.com/searxng/searxng) | descartar | Metabuscador web em Python (agregador de motores de busca), nada de inferência/modelos de IA e em linguagem estranha ao núcleo Rust do zylos; mecanismo não reaproveitável diretamente. |
| 37 | [seob717/redash-mcp](https://github.com/seob717/redash-mcp) | descartar | Servidor MCP em TypeScript completo e bem testado para Redash (BI/SQL), mas domínio alheio ao zylos e os mecanismos genéricos (guarda de SQL, cache LRU) não preenchem lacuna que o plano já não cubra de outra forma. |
| 38 | [servo/rust-smallvec](https://github.com/servo/rust-smallvec) | descartar | Biblioteca utilitária de vetor com buffer inline (SmallVec), sem relação com agentes de IA; no máximo seria dependência passiva de performance, não código a garimpar. |
| 39 | [shinhyukahn/cck](https://github.com/shinhyukahn/cck) | descartar | Sem nenhum código real: apenas arquivos Markdown/JSON de um plugin do Claude Code em inglês coreano, sem mecanismo executável aproveitável. |
| 40 | [sillytavern/extension-websearch](https://github.com/sillytavern/extension-websearch) | descartar | Extensão JS monolítica acoplada ao SillyTavern (prompt injection de resultados de busca), sem mecanismo reaproveitável ao Rust do zylos e já coberto pelo plano. |
| 41 | [simplyarun/unstack](https://github.com/simplyarun/unstack) | descartar | Não há código real: 12 arquivos, zero bytes de código, apenas SKILL.md/docs/HTML de exemplo, sem serventia para o zylos. |
| 42 | [snu-mllab/kvzip](https://github.com/snu-mllab/kvzip) | descartar | Código real e bem feito, mas é pesquisa de compressão de KV cache em Python/CUDA para inference local de LLM — o zylos não treina nem serve modelos, só consome APIs de provedores, e o plano já cobre eficiência de tokens por outro caminho. |
| 43 | [speakai/speakai-mcp](https://github.com/speakai/speakai-mcp) | descartar | Servidor MCP/CLI TypeScript para a API SaaS do Speak AI (transcrição/mídia): cliente HTTP específico de um provedor externo, sem mecanismo genérico reaproveitável que o plano do zylos não cubra. |
| 44 | [sqlalchemy/sqlalchemy](https://github.com/sqlalchemy/sqlalchemy) | descartar | SQLAlchemy é um ORM/kit de SQL em Python, sem qualquer relação com agentes de IA, gateway de modelos, ferramentas ou orquestração que o zylos precisa; a categoria antiga (INFERENCIA_E_MODELOS) não corresponde ao código. |
| 45 | [stayce/icd-mcp-cloudflare](https://github.com/stayce/icd-mcp-cloudflare) | descartar | Servidor MCP TypeScript específico e único para a API WHO ICD-10/ICD-11 (domínio clínico), sem mecanismo genérico reaproveitável que o plano do zylos já não cubra melhor nas fases de MCP. |
| 46 | [stayce/icf-mcp-cloudflare](https://github.com/stayce/icf-mcp-cloudflare) | descartar | Servidor MCP de domínio clínico (classificação ICF da OMS) em TypeScript para Cloudflare Workers; o código é real, mas nada dele é infraestrutura reaproveitável ao zylos, cujas fases F27A/27.1 já cobrem servidor MCP próprio em Rust. |
| 47 | [steve228uk/reactotron-mcp](https://github.com/steve228uk/reactotron-mcp) | descartar | Servidor MCP TypeScript dedicado a depurar apps React Native via Reactotron; domínio, linguagem e ferramentas não servem ao zylos, que já cobre MCP completo em Rust no plano. |
| 48 | [qwen/qwen3.8-27b](https://github.com/qwen/qwen3.8-27b) | indisponível | repositório inexistente ou privado |
| 49 | [ryjoxtechnologies/octopoda-os](https://github.com/ryjoxtechnologies/octopoda-os) | indisponível | repositório inexistente ou privado |
| 50 | [samuraigpt/llm-wiki-agen](https://github.com/samuraigpt/llm-wiki-agen) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### pettha/tts-attention-alert — garimpar

- Código: 45 arquivos, 37 KB; linguagens: js 6 arq., py 2 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de 'atenção sob pedido de aprovação' — overlay pulsante com escalonamento temporal, TTS curto com throttle e duck de mídia — se encaixa no app desktop Tauri (F19) e na fila de aprovações (F15/35.3), como alerta quando uma aprovação fica esperando o humano. Os WAVs pré-sintetizados evitam dependência de modelo local para sons de sistema. Não serve como código Rust direto; é referência de UX e mecanismo Windows.
- Já no plano: F15 (15.4, 15.8) e F19 cobrem notificações/aprovações em geral, mas nenhum item cobre alerta visual/sonoro escalonado de aprovação pendente; item novo começaria em F39

✓ Hook que dispara no evento PermissionRequest (matcher Bash), lê o comando do stdin JSON e fala 'Bash permission needed: <verbo>' via System.Speech do Windows — `hooks/bash-permission-alert.js` · `buildPowerShellScript`
✓ Overlay WPF click-through (WS_EX_TRANSPARENT) que pulsa as quatro bordas do monitor até o usuário focar a janela alvo, com escalonamento Gold→DarkOrange→Red em 20s/40s — `hooks/edge-pulse.ps1` · `Find-VSCodeHwnd`
✓ Pausa e retoma mídia (Spotify, YouTube) via contrato SMTC do Windows ao redor do áudio do alerta — `hooks/lib/audio-duck.js` · `buildDuckWrappedAction`
✓ Throttle persistente por arquivo de estado para não repetir alertas, e log forense de cada evento em notifications.log — `hooks/notification-alert.js` · `shouldThrottle`
✓ Releitura ao vivo do bloco env de ~/.claude/settings.json a cada disparo para que mute em sessão propague sem reiniciar — `hooks/lib/load-settings.js` · `readClaudeEnv`
✓ Pré-síntese de frases TTS em WAV com Supertonic (evita baixar modelo ONNX de 99M no usuário final) e fallback SAPI ao vivo — `scripts/generate-audio.py` · `STATIC_PHRASES`
✓ Filtro de parada de subagente: só o Stop do agente principal gera alerta — `hooks/stop-notify.js` · `isPulseDisabled`
✓ Testes unitários com node:test dos hooks e libs (pulse-disabled, load-settings, play-wav) — `hooks/lib/load-settings.test.js` · `_resetCacheForTests`

### protectai/llm-guard — garimpar

- Código: 320 arquivos, 45 KB; linguagens: py 168 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de catálogo e taxonomia de scanners (injeção de prompt, segredos, dados sensíveis, URLs maliciosas, tóxico) para enriquecer o zylos-egress (14.3) e o zylos-agent-shield (14.7), e como inspiração para a API de scanning do gateway (F14.8). O código é Python/transformers, então o valor é de design e de padrões de regex/regras (ex.: regex_patterns.py, secrets_plugins), não de dependência direta.
- Já no plano: 14.3, 14.7, 26.2, 26.3, 35.7 (filtros de egress/dados sensíveis); não cobre o catálogo amplo de scanners

✓ Pipeline central varre prompt com lista de scanners e retorna texto sanitizado, validade e risco por scanner, com fail_fast — `llm_guard/evaluate.py` · `scan_prompt`
✓ Varredura do output do modelo usando prompt original como contexto, mesma assinatura de (sanitized, valid, scores) — `llm_guard/evaluate.py` · `scan_output`
✓ Base comum de scanner que define o contrato scan -> (texto, válido, risco) usado por todos os scanners — `llm_guard/input_scanners/base.py` · `Scanner`
✓ Detector de injeção de prompt com opção ONNX para inferência local — `llm_guard/input_scanners/prompt_injection.py` · `PromptInjection`
✓ Detecção de segredos com dezenas de plugins por serviço (GitHub, OpenAI, AWS etc.) — `llm_guard/input_scanners/secrets.py` · `Secrets`
✓ Anonimização com NER (DeBERTa via Presidio), vault de placeholders e deanonymize na saída — `llm_guard/input_scanners/anonymize.py` · `Anonymize`
✓ Vault em memória guarda pares placeholder/valor para reverter anonimização depois — `llm_guard/vault.py` · `Vault`
✓ API FastAPI de scanning com auth bearer/basic, rate limit, healthcheck e métricas Prometheus/OTel — `llm_guard_api/app/app.py` · `create_app`

### pymupdf/pymupdf4llm — garimpar

- Código: 90 arquivos, 130 KB; linguagens: py 37 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (copyleft forte; usar como referência de estudo, não copiar código no zylos))
- Serve ao zylos: Referência de implementação para o F22 (fatiamento por estrutura 22.4, busca/ingestão do RAG) e possivelmente para 34.7 (RAG multimodal: tabelas/figuras ligadas à seção). Não é Rust nem inference runtime; seria reimplementado, não dependido diretamente. O chunking estruturado e a reconstrução de leitura multi-coluna são os trechos mais aproveitáveis.
- Já no plano: F22 (22.4 fatiamento por estrutura, 22.3 busca híbrida) e 34.7 (RAG multimodal); categoria antiga INFERENCIA_E_MODELOS estava errada

✓ API pública de conversão de PDF para Markdown/JSON/texto com dupla via: motor de layout (GNN) quando disponível e caminho legado pymupdf_rag como fallback — `src/__init__.py` · `to_markdown`
✓ Conversão em lote de documentos com estratégias sequencial e pool de processos, escrevendo saída .md/.json/.txt e log por documento — `src/batch_converter.py` · `_ProcessPoolStrategy`
✓ Dimensionamento seguro de workers por CPU/RAM considerando DPI e uso de tesseract — `src/worker_sizing.py` · `auto_workers`
✓ Extração de tabelas do layout com grade de linhas/colunas, células e bbox, convertida para Markdown — `src/helpers/document_layout.py` · `get_table_details`
✓ Módulo de chunking dedicado com montagem de chunks, scorer de fronteiras e construção de frases (fatiamento por estrutura) — `src/helpers/chunking/chunk_assembler.py` · `ChunkAssembler`
✓ Reconstrução de texto em leitura natural a partir de spans do TextPage, com sanitização e junção de spans quebrados — `src/helpers/get_text_lines.py` · `get_raw_lines`
✓ Detecção de colunas múltiplas em páginas com reconstrução de blocos e ordenação de leitura — `src/helpers/multi_column.py` · `column_boxes`
✗ OCR seletivo com modelo de decisão ONNX (ocr_decision_model.onnx) e múltiplos backends (tesseract, rapidocr, paddle) — `src/ocr/analyze_page.py` · `OCRMode`

### rjspence3/claude-hooks — garimpar

- Código: 14 arquivos, 18 KB; linguagens: sh 7 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A lista de padrões de bloqueio do safety-net alimenta o classificador de risco de comandos (34.1) e a camada de egress/governança (F14.3); o model-router serve de referência para o roteador por classificador (32.16) e o modelo forte planeja/barato executa (34.22); os ganchos de checkpoint/contexto ilustram os pontos de gancho do laço do agente (37.3) e checkpoints (37.5).
- Já no plano: 34.1, 32.16, 34.22, 37.3, 37.5, F14.3

✓ Gancho que cria micro-commits do git após ferramentas Edit/Write, como ponto de restauração — `hooks/auto-commit.sh` · `TOOL`
✓ Script de pré-execução que bloqueia comandos perigosos (rm -rf, force push a main, DROP DATABASE, curl\|sh, chmod 777) retornando exit 2 — `hooks/safety-net.sh` · `CMD_LOWER`
✓ Classificador determinístico de prompt por regex ponderada em 4 fases (quick/build/plan/review) que recomenda modelo e gera aviso de divergência, sem chamadas de LLM — `hooks/model-router.py` · `classify`
✓ Roteador ligado ao UserPromptSubmit que compara o modelo atual (lido de settings.json) com o recomendado e injeta additionalContext — `hooks/route-model.sh` · `MODEL_ROUTER_MIN_CONFIDENCE`
✓ Injeção de contexto na primeira mensagem da sessão: árvore do projeto, git status e definições Python/JS extraídas por grep, com flag por session_id para não repetir — `hooks/smart-map.sh` · `CONTEXT`
✓ Formatação automática pós-edição com Ruff/Black (Python) e Prettier (JS/TS), detectando as ferramentas disponíveis — `hooks/enforce-style.sh` · `format_python`
✓ Arquivamento de plan.md/TODO.md concluídos no Stop da sessão, verificando checkboxes '[ ]' e marcadores TODO:/FIXME: antes de mover para .archive/ — `hooks/smart-archive.sh` · `TARGETS`

### satyamamarpandey/claudetokensap — garimpar

- Código: 31 arquivos, 45 KB; linguagens: js 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os heurísticos de compressão de resultado de ferramenta (head/tail + linhas de erro do meio) e a detecção de loop de erro por assinatura normalizada alimentam os itens 35.8 (poda de resultados) e 34.18 (laço de melhoria do próprio harness) como referência de design; o conceito de orçamento de tokens com gatilho de compactação também serve ao 37.6 (/compactar com foco). O código em si é JavaScript/Node amarrado aos hooks do Claude Code e não seria portado diretamente.
- Já no plano: 35.8 (poda de resultados antes de compactar), 37.6 (/compactar), 37.3 (ganchos do laço do agente), 34.18 (laço de melhoria do próprio harness); a detecção de loop de erro é próxima de itens de skills do 37.12/obra-superpowers citados em F38

✓ Compressa saída de Bash acima de 200 linhas mantendo head/tail e apenas as linhas de erro/aviso do meio, devolvendo additionalContext ao hook PostToolUse — `hooks/bash_compress.js` · `compressOutput`
✓ Normaliza assinaturas de erro (remove números, caminhos, timestamps) e detecta loop do mesmo erro após 3 ocorrências, injetando intervenção de depuração sistemática — `hooks/error_loop_guard.js` · `extractErrorSignature`
✓ Resume arquivos grandes lidos (por tipo: log, JSON, CSV, código-fonte, YAML, Markdown) extraindo imports, funções, classes, TODOs e contagens de ERROR/WARN em vez do conteúdo bruto — `hooks/file_read_compress.js` · `summarizeSourceCode`
✓ Orçamento de tokens por sessão com estimativa grosseira de 1 token ≈ 4 caracteres, alertas em 60%/80% e gatilho de compactação em 70% ou a cada 6 prompts — `lib/token-budget.js` · `shouldCompact`
✓ Rastreia arquivos já lidos na sessão (máx. 50 entradas, poda por data) para evitar leituras duplicadas — `lib/dedup-tracker.js` · `recordRead`
✓ Estado de sessão e log de depuração persistidos em JSON no tmpdir com rotação de arquivo de 2 MB — `lib/debug-log.js` · `mergeSessionState`
✓ Estima tokens de entrada/saída lendo o transcript JSONL da sessão do Claude Code por linha e contando caracteres por papel — `lib/transcript-tracker.js` · `estimateTranscriptTokens`
✓ Estado de sessão e log de depuração persistidos em JSON no tmpdir com rotação de arquivo de 2 MB — `lib/debug-log.js` · `rotateIfNeeded`

### shariqriazz/openwiki — garimpar

- Código: 184 arquivos, 60 KB; linguagens: rs 116 arq., tsx 26 arq., ts 4 arq., mjs 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (risco: uso restrito a referência de estudo))
- Serve ao zylos: Os mecanismos de chunking por símbolo, chunks cross-file a partir de imports, dedup e reindexação incremental podem elevar o fatiamento e a reindexação do F22 (22.4, 22.8); o grafo de dependências com scoring alimenta a inteligência de código do 37.18 e o rastro de citações (22.7). Não serve como wiki produto em si.
- Já no plano: parcial: 22.4, 22.8, 22.7, 37.18

✓ Indexa repositórios com chunks, extração de imports e deduplicação, montando files/chunks/edges — `crates/openwiki-indexer/src/lib.rs` · `index_repository_with_config`
✓ Reindexação incremental que detecta arquivos novos/alterados/apagados e remove vetores obsoletos — `crates/openwiki-cli/src/commands/index.rs` · `incremental_index_with_config`
✓ Chunks sintéticos entre arquivos construídos a partir de arestas de dependência — `crates/openwiki-cli/src/commands/index.rs` · `build_cross_file_chunks`
✓ Grafo de dependências com pontos de entrada, dependentes e dependências via petgraph — `crates/openwiki-graph/src/lib.rs` · `DependencyGraph`
✓ Geração de wiki com planejador, contexto do projeto e citações ligadas ao código — `crates/openwiki-wiki/src/lib.rs` · `extract_project_context`
✓ Servidor Axum com middlewares de segurança (CSP, HSTS), rate limit, auditoria e JWT/API key — `crates/openwiki-server/src/lib.rs` · `security_headers`
✓ Store dupla SQLite/Postgres com migrações e histórico de busca, jobs e auditoria — `crates/openwiki-store/src/lib.rs` · `run_migrations`
✗ Busca híbrida com full-text (Tantivy), vetorial, Qdrant opcional e expansão de consulta — `crates/openwiki-search/src/lib.rs` · `FullTextIndex`

### smol-machines/smolvm — garimpar

- Código: 1203 arquivos, 131 KB; linguagens: rs 442 arq., sh 38 arq., py 15 arq., c 1 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco direto: o F17 do zylos já cobre executores Docker/Podman/WASM/nativo e o smolvm é um runtime de VM completo, caro e orientado a Linux/macOS. O que vale garimpar são ideias de protocolo (regras de egress mediado, segredos com scrub, eventos de egresso observáveis) para endurecer o zylos-egress e o zylos-sandbox, e o formato de checkpoint portável como referência para o item 37.5.
- Já no plano: F17 (17.1-17.12), 14.3 (egress), 26.2 (fuzzing), 37.5 (checkpoints); não cobre as ideias de protocolo de credenciais/egress mediado

✓ Runtime de microVMs via libkrun (KVM/Hypervisor.framework) com ciclo de vida de VM, rootfs de OCI e montagens virtiofs — `src/lib.rs` · `VmBackend`
✓ Servidor HTTP de controle com axum, OpenAPI e rotas de criação/exec/fork/checkpoint de máquinas — `src/api/mod.rs` · `ApiDoc`
✓ Compatibilidade com Docker Engine API para rodar docker/compose/Testcontainers sobre microVMs — `src/cli/engine.rs` · `EngineCmd`
✓ Egress com denylist/observabilidade: leitura de negações, fluxos e sinais de egresso da VM — `src/agent/mod.rs` · `EgressDenial`
✓ Cliente de agente via vsock para execução interativa e transferência de arquivos dentro da VM — `src/agent/mod.rs` · `AgentClient`
✓ Crates separados de rede (stack TCP/UDP, DNS, relay) com alvos de fuzz — `crates/smolvm-network/fuzz/fuzz_targets/classify_guest_frame.rs` · `classify_guest_frame`
✓ Resolução/interceptação de credenciais com política e limpeza (scrub) de segredos — `crates/smolvm-credentials/src/scrub.rs` · `scrub`
✗ Regras de egress mediado como tipos compartilhados entre host e convidado — `crates/smolvm-protocol/src/egress_rule.rs` · `egress_rule`

### stevegustafson32/google-multi-account — garimpar

- Código: 34 arquivos, 69 KB; linguagens: js 14 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três padrões reaproveitáveis no servidor MCP e nas ferramentas do gateway: (1) marcação declarativa de ferramentas de efeito colateral que exigem aprovação sempre (conecta ao F15/14.2), (2) erros de provedor traduzidos em dica estruturada de correção para o modelo, e (3) armazenamento de tokens por conta no keychain do SO com migração automática e fallback (conecta ao 16.5/28.1). As ferramentas Google em si são integrations comuns, já cobertas em espírito pelo 28B.
- Já no plano: parcialmente: 27.1-27.6 cobrem o servidor MCP e 16.5/28.1 cobrem cofre de chaves; o portão 'requiresUserInteraction' por ferramenta e o erro→dica de reauth não estão explícitos no índice

✓ Servidor MCP em Node que registra dinamicamente ferramentas de Gmail, Calendar e Drive por conta configurada, com parâmetro 'account' em cada ferramenta (enum de rótulos ou 'all') — `servers/index.js` · `registerGmailTools`
✓ Portão determinístico de aprovação: um conjunto de ferramentas de efeito colateral recebe _meta anthropic/requiresUserInteraction para sempre pedir aprovação ao usuário, mesmo em modos automáticos — `servers/index.js` · `markSideEffectTools`
✓ Tokens de refresh migrados do config.json para o keychain do SO com fallback para arquivo modo 0600 quando não há keychain, avisando uma vez no stderr — `servers/config.js` · `migrateTokensToKeychain`
✓ Erros de autenticação Google viram resposta estruturada com comando de reautenticação em vez de 401 opaco, para o modelo poder instruir o usuário — `servers/auth.js` · `withAuthErrorHandling`
✓ Servidor MCP nunca chama process.exit em erro de configuração (cliente trata crash como morte permanente); inicia com zero ferramentas e registra no stderr — `servers/index.js` · `getAccountLabels`
✓ Bloqueio de injeção de cabeçalho CRLF e detecção de assunto 'Re:' sem pai, forçando threading correto em envio/resposta de e-mail — `servers/compose.js` · `assertThreadingIntent`
✓ Download de anexos sanitiza nome controlado pelo remetente (path.basename) para impedir escape do diretório de destino e não sobrescreve arquivos — `servers/attachments.js` · `targetFor`
✓ Atualização de rascunho com trava otimista expectedMessageId e carregamento de anexos/cabeçalhos não passados — `servers/drafts.js` · `updateDraft`

### osmosis-labs/osmosis — descartar

- Código: 2063 arquivos, 110 KB; linguagens: go 925 arq., rs 89 arq., sh 30 arq., py 26 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Monta um app blockchain completo com dezenas de módulos Cosmos SDK e atualizações encadeadas v4 a v33 — `app/app.go` · `OsmosisApp`
✓ Roteador de swaps que encadeia pools multihop, cobra taker fee e aplica proteção de impacto de preço — `x/poolmanager/router.go` · `RouteExactAmountIn`
✓ Binário de nó via Cosmos SDK, nada a ver com IA — `cmd/osmosisd/main.go` · `main`
✓ Gerador de código a partir de query.yml de protobuf para clientes gRPC — `cmd/querygen/main.go` · `codegenQueryYml`
✓ Contratos CosmWasm em Rust para swaps cross-chain via IBC, não agentes nem LLM — `cosmwasm/contracts/crosschain-swaps/src/lib.rs` · `ContractError`
✓ Script Python de aproximações numéricas (Chebyshev) para matemática de precisão fixa da DEX — `scripts/approximations/main.py` · `exponent_approximation_choice`
✓ Interfaces para simulação de transações na blockchain — `simulation/simtypes/app.go` · `AppCreator`

### owebeeone/pythonopenscad — descartar

- Código: 161 arquivos, 216 KB; linguagens: py 19 arq.; licença detectada: sem arquivo de licença (modelo: LGPL-2.1 (apenas no cabeçalho dos fontes; sem arquivo de licença na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca que gera scripts OpenSCAD a partir de Python, com primitivas 3D e CSG (cube, cylinder, union, difference, hull, minkowski) — `src/pythonopenscad/__init__.py` · `PoscBase`
✓ Conversão e validação estrita de argumentos tipados para as primitivas, com exceções dedicadas — `src/pythonopenscad/base.py` · `ConversionException`
✓ Renderização real de geometria via manifold3d/numpy e exportação para STL — `src/pythonopenscad/m3dapi.py` · `manifold_to_stl`
✓ Implementação dos modificadores do OpenSCAD (disable, show_only, debug, background) sobre a árvore de objetos — `src/pythonopenscad/modifier.py` · `OscModifier`
✓ CLI para visualizar/exportar modelos em STL/PNG/SCAD com visualizador OpenGL próprio — `src/pythonopenscad/posc_main.py` · `PoscMainRunner`
✓ Renderização de texto com shaping via HarfBuzz e fontes via fontTools/PIL — `src/pythonopenscad/text_render.py` · `FontCacheEntry`
✓ Anotação de tipo para computação distribuída com Dask (sem uso de IA) — `src/pythonopenscad/dask_anno.py` · `TypedDelayed`
✗ Licença LGPL-2.1 declarada apenas no cabeçalho docstring de base.py, sem arquivo LICENSE na raiz do projeto — `src/pythonopenscad/LICENSE` · `PoscGlobals`

### paddlepaddle/paddleocr — descartar

- Código: 2458 arquivos, 46 KB; linguagens: py 542 arq., h 60 arq., ts 50 arq., sh 47 arq., cc 43 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é inferência de OCR em Python/C++/TS, não um mecanismo de agente. No máximo, como servidor MCP de terceiros poderia ser consumido como ferramenta externa (27A/37.16), mas isso já está coberto e não exige garimpar o código.
- Já no plano: não

✓ Servidor MCP próprio expõe ferramentas OCR via FastMCP com transporte stdio ou Streamable HTTP e provedores local/aistudio/qianfan/self_hosted — `mcp_server/paddleocr_mcp/__main__.py` · `async_main`
✓ Cliente de API em nuvem com CLI 'api' que roda OCR e parsing de documento com opções tipadas e polling de job — `paddleocr/_api_client/cli.py` · `_execute_api`
✓ Conversor de documentos Office para Markdown com registro de conversores e salvamento de imagens — `paddleocr/_doc2md/core.py` · `convert`
✓ CLI C++ de inferência com pipelines ocr e doc_preprocessor e parâmetros de detecção/reconhecimento de texto — `deploy/cpp_infer/cli.cc` · `GetPipelineMoudleParams`
✓ SDK TypeScript do cliente de API exporta modelos, opções e erros tipados de OCR/document parsing — `api_sdk/typescript/src/index.ts` · `PaddleOCRClient`
✓ Pipeline de compressão/quantização de modelos com paddleslim e callback de avaliação — `deploy/slim/auto_compression/run.py` · `AutoCompression`
✓ Ponto de entrada de console do pacote com tratamento de SIGPIPE chamando a CLI interna — `paddleocr/__main__.py` · `console_entry`

### paramify/paramify-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 4 arquivos e nenhuma linguagem de programação com bytes de código — `README.md` · `README`
✗ Manifesto de marketplace do plugin Claude, não código executável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto do plugin sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença definido — `README.md` · `README`

### pesser/pytorch_diffusion — descartar

- Código: 11 arquivos, 49 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa difusão/denoising com agendamentos de beta (quad, linear, warmup, const, jsd) e passos de denoising em PyTorch — `pytorch_diffusion/diffusion.py` · `get_beta_schedule`
✓ Classe de alto nível com denoise/diffuse e carregamento de checkpoints pré-treinados (cifar10, lsun) — `pytorch_diffusion/diffusion.py` · `Diffusion`
✓ Baixa checkpoints por URL com verificação de hash MD5 em cache local — `pytorch_diffusion/ckpt_util.py` · `get_ckpt_path`
✓ U-Net com ResnetBlock e AttnBlock para previsão de ruído por timestep — `pytorch_diffusion/model.py` · `ResnetBlock`
✓ Converte pesos do modelo TensorFlow original (hojonathanho/diffusion) para PyTorch camada por camada — `scripts/convert.py` · `copy_model`
✓ Demo interativa em Streamlit para difundir/denoiar imagens — `pytorch_diffusion/demo.py` · `get_state`
✓ É código real e funcional de pesquisa em geração de imagens, mas nada voltado a agentes, orquestração ou gateway de modelos — `pytorch_diffusion/__init__.py` · `Diffusion`

### pimzino/spec-workflow-mcp — descartar

- Código: 435 arquivos, 213 KB; linguagens: ts 83 arq., tsx 55 arq., js 8 arq., cjs 2 arq., mjs 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada de essencial: o ciclo de especificação/tarefas/aprovações em Markdown repete o que o F31 (coordenador), F15 (aprovação única) e F23 (cockpit) já planejam, e o código é TypeScript/React, não reaproveitável nos crates Rust. No máximo, inspira detalhes de UX (kanban de tarefas, diff de aprovação lado a lado) já cobertos pelo cockpit.
- Já no plano: F15, F23, F31, 27A (servidor MCP completo); nada mecânico novo

✓ Servidor MCP implementado com o SDK oficial que registra ferramentas (guia de especificação, guia de direcionamento, status de especificação, aprovações, log de implementação) e prompts, sobre transporte stdio — `src/server.ts` · `SpecWorkflowMCPServer`
✓ Despacho de chamadas de ferramenta por nome com switch e resposta de sucesso/erro envolvida em formato MCP — `src/tools/index.ts` · `handleToolCall`
✓ Análise de argumentos de CLI (caminho do projeto, --dashboard, --port, --no-shared-worktree-specs) com resolução da raiz do workspace do git para suportar worktrees — `src/index.ts` · `parseArguments`
✓ Registro global de projetos multi-servidor que registra o workspace com PID e se desregistra no encerramento, com modo Docker que ignora o desregistro — `src/server.ts` · `ProjectRegistry`
✓ Dashboard de projetos múltiplos com sessão única, vinculação de rede, limitação de taxa e configurações de CORS opcionais — `src/index.ts` · `MultiProjectDashboardServer`
✓ Fila de aprovação persistida em disco com testes de resolução de caminho e de conteúdo de aprovações de vários servidores — `src/dashboard/approval-storage.ts` · `ApprovalStorage`
✓ Parser de tarefas com casos de teste dedicados usado para converter documentos Markdown de tarefas em tarefas estruturadas — `src/core/task-parser.ts` · `parseTasks`
✓ Frontend do dashboard React completo (kanban, visualização de especificação, aprovações lado a lado/diff, logs, i18n em 11 idiomas) alimentado por WebSocket — `src/dashboard_frontend/src/modules/app/App.tsx` · `AppInner`

### podman-container-tools/podman — descartar

- Código: 10639 arquivos, 54 KB; linguagens: go 1139 arq., sh 36 arq., ps1 7 arq., c 5 arq., rb 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos usa o binário podman como executor externo no F17 (DockerSandbox), não o código Go. No máximo serve de referência de comportamento da API/CLI de contêineres.
- Já no plano: 17.2 (Docker e Podman no docker_sandbox), 17.8 (zylos-cli doutor / GET /sistema/executores)

✓ CLI do podman registra comandos cobra com anotações de modo de engine (ABI/tunnel) e bloqueio de comandos rootless — `cmd/podman/main.go` · `parseCommands`
✓ Comando podman run monta SpecGenerator e chama o engine de contêiner — `cmd/podman/containers/run.go` · `NewSpecGenerator`
✓ Helper privilegiado no macOS que gerencia /var/run/docker.sock via launchd — `cmd/podman-mac-helper/main.go` · `getUserInfo`
✓ Gerador systemd do quadlet carrega units, faz merge de drop-ins e cria symlinks de enable — `cmd/quadlet/main.go` · `loadUnitsFromDir`
✓ Encaminhamento de portas rootless com reexec em netns filho via /proc/self/exe — `cmd/rootlessport/main.go` · `exposePorts`
✓ Ferramenta Windows que altera o PATH no registro e faz broadcast de WM_SETTINGCHANGE — `cmd/winpath/main.go` · `broadcastEnvironmentChange`
✓ Binário auxiliar de teste que reusa reexec/unshare do containers/storage — `cmd/podman-testing/main.go` · `before`

### princeton-nlp/autocompressors — descartar

- Código: 17 arquivos, 84 KB; linguagens: py 11 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (sem LICENSE no repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Treina tokens-resumo que comprimem contexto em softprompts, processando a sequência em segmentos com accumulação opcional — `args.py` · `TrainingArguments`
✓ Mixin que transforma um CausalLM em compressor: segmenta entradas, gera novo softprompt por segmento e devolve past_key_values com softprompt embutido — `auto_compressor.py` · `AutoCompressorMixin`
✓ Implementação de forward por segmento com gradient checkpointing e máscaras concatenadas para softprompt+segmento — `auto_compressor.py` · `forward_segment`
✓ Trainer customizado sobre o HF Trainer apenas com logging e loop de avaliação próprios — `base_trainer.py` · `BaseTrainer`
✓ Preprocessamento padrão de datasets HuggingFace (tokenização e agrupamento em blocos) — `data.py` · `preprocess_datasets`
✓ Avaliação de ICL comparando modelos vanilla contra compressores, com calibração por NLL — `evaluate_icl.py` · `get_calibration_nlls`
✓ Patch experimental de atenção rápida para modelos OPT usando scaled_dot_product_attention causal — `fast_attention.py` · `patch_opt_attn`
✓ Carregamento de datasets de classificação (ag_news, sst2, boolq) com templates de prompt — `icl_dataset_loading.py` · `get_dataset`

### princeton-nlp/tree-of-thought-llm — descartar

- Código: 46 arquivos, 21 KB; linguagens: py 13 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (conceitos afins já cobertos: 34.11 conselho multiprovedor, 34.22 modelo forte planeja/barato executa, 37.9 conselheiro; nada aproveitável do código em si)

✓ Loop de busca BFS/DFS em candidatos: gera amostras ou propostas, avalia por valor ou voto e seleciona por greedy ou amostragem probabilística — `src/tot/methods/bfs.py` · `solve`
✓ Solve ingênuo sem busca, apenas amostragem de candidatos com CoT ou prompt padrão — `src/tot/methods/bfs.py` · `naive_solve`
✓ Cliente OpenAI legado (openai.ChatCompletion) com backoff exponencial e contagem global de tokens/custo — `src/tot/models.py` · `completions_with_backoff`
✓ Cache de valores por prompt para não reavaliar candidatos duplicados — `src/tot/methods/bfs.py` · `get_value`
✓ Classe base abstrata de tarefa com get_input/test_output — `src/tot/tasks/base.py` · `Task`
✓ Fábrica de tarefas fixa com três benchmarks (game24, text, crosswords) — `src/tot/tasks/__init__.py` · `get_task`
✓ CLI de experimento que roda intervalos de índices de tarefa e grava logs JSON — `run.py` · `run`
✓ Prompts fixos few-shot embutidos em código para cada tarefa (propose/value/vote) — `src/tot/prompts/crosswords.py` · `propose_prompt`

### promptbookgg/claude-code-plugin — descartar

- Código: 20 arquivos, 68 KB; linguagens: js 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencialmente: é telemetria opcional que envia métricas de sessão para serviço de terceiros, o oposto do princípio local-first do zylos. O único padrão conceitualmente próximo (agregação de tokens e custo por execução) já é coberto pelas métricas de custo do F16.7 e pelos recibos do 35.1.
- Já no plano: não

✓ Hooks sincronizados (<50ms) de UserPromptSubmit incrementam contador de prompts e timestamps em arquivo de sessão JSON com lock por mkdir e escrita atômica — `plugins/promptbook/scripts/prompt-count.js` · `prompt_count`
✓ SessionEnd calcula duração, extrai tokens (input/output/cache) e agrega tokens de subagentes do transcript JSONL, depois despacha submit.js como processo desanexado — `plugins/promptbook/scripts/session-end.js` · `parseSubagentTokens`
✓ Backfill varre transcritos históricos de ~/.claude/projects e envia estatísticas em lote para API externa com backoff exponencial e checkpoint de progresso — `plugins/promptbook/scripts/backfill-history.js` · `fetchWithRetry`
✓ Submissão separada envia builds para API externa com Bearer token, gera título/resumo chamando o CLI claude --print --model haiku, com fila de retry de sessões antigas — `plugins/promptbook/scripts/submit.js` · `submitBuild`
✓ PostToolUse conta linhas alteradas por Edit/Write/NotebookEdit e acumula extensões de arquivo por sessão para detectar linguagem — `plugins/promptbook/scripts/track-edits.js` · `lines_changed`
✓ Biblioteca de I/O compartilhada com lock por mkdir atômico, escrita atômica com retry para EPERM no Windows e validação de session_id contra path traversal — `plugins/promptbook/scripts/lib/io.js` · `acquireLock`
✗ Repositório marcado como DEPRECATED na raiz (DEPRECATED.md presente na árvore) — `DEPRECATED.md` · `DEPRECATED`

### qibin0506/cortex — descartar

- Código: 22 arquivos, 22 KB; linguagens: py 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (plano não cobre treino de modelos; F28A cobre provedores locais de inferência)

✓ Servidor de chat Bottle com SSE que carrega o modelo treinado de um .bin baixado do ModelScope — `app.py` · `chat_stream`
✓ Configuração de um modelo minúsculo (hidden 768, 8 camadas, MoE com 8 experts, YaRN para contexto longo) — `app.py` · `get_model_config`
✓ Dataset que baixa arquivos .npy sob demanda do ModelScope e apaga o anterior para economizar disco — `file_dataset.py` · `FileDatasetBase`
✓ PPO com função de recompensa híbrida: regras de formato <think>/<answer> + LLM judge externo via API OpenAI-compatível — `train_ppo.py` · `reward_func`
✓ Judge via LLM externo (DeepSeek) que só avalia formato e coerência, não factualidade — `train_ppo.py` · `call_llm_judge`
✓ Scripts finos de treino que apenas instanciam Trainer/DPOTrainer/PPOTrainer de uma biblioteca não inclusa (llm_trainer) — `train_dpo.py` · `DPOTrainer`
✓ Extração dos pesos de política de um checkpoint PPO para inferência — `extract_ppo_result.py` · `extract_policy_weights_from_ppo`

### qibin0506/llm_model — descartar

- Código: 15 arquivos, 68 KB; linguagens: py 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Define implementações de atenção SDPA e manual com seleção automática e suporte a GQA — `llm_model/attention_interface.py` · `sdpa_attention_forward`
✓ Constrói máscara causal e expansão de máscara de padding para o decoder — `llm_model/attention_masks.py` · `_make_causal_mask`
✓ Implementa atenção linear Gated DeltaNet em forma chunked e recorrente pura em PyTorch, com fallback opcional para a biblioteca fla — `llm_model/gated_deltanet.py` · `torch_chunk_gated_delta_rule`
✓ Cache KV por camada com capacidade máxima, controle de seen_tokens e estado recorrente por camada — `llm_model/kv_cache.py` · `KVCache`
✓ Decoder com camadas híbridas softmax/GatedDeltaNet segundo razão configurável e MoE opcional — `llm_model/llm_model.py` · `_resolve_layer_attn_type`
✓ Configuração declarativa do modelo com subconfigurações de RoPE, MoE, atenção residual e VLM — `llm_model/model_config.py` · `Config`
✓ Camada com agregação de resíduos por blocos via pesos aprendidos (Attention Residuals) — `llm_model/llm_model.py` · `BlockAttnRes`

### qinnovates/bci-security — descartar

- Código: 65 arquivos, 60 KB; linguagens: ts 21 arq., py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença geral (apenas LICENSE-CODE/LICENSE-DATA e nota de dados sob licença própria nos JSON); reutilização de código não autorizada explicitamente)
- Serve ao zylos: Quase nada: o domínio é segurança de interfaces cérebro-computador (TARA/NISS/EEG), irrelevante ao zylos. O único padrão vagamente paralelo — detecção de injeção, redação de credenciais e auditoria por chamada — já é coberto pelo F14 (14.3, 14.4, 14.7), F26 e 32.9/35.1. O protocolo MCP do repositório é genérico e o zylos já tem servidor/cliente MCP na F27.
- Já no plano: não

✓ Implementa um servidor MCP real em TypeScript com 8 ferramentas registradas via SDK oficial e transporte stdio — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Validação de entrada com Zod por ferramenta antes do handler — `mcp-server/src/index.ts` · `TaraLookupSchema`
✓ Pipeline de defesa em profundidade em 7 camadas documentado com exportações concretas (injeção, redação de credenciais, sanitização, path guard, auditoria) — `mcp-server/src/security/index.ts` · `assertNoInjection`
✓ Auditoria estruturada por chamada de ferramenta em stderr com resultado ok/erro — `mcp-server/src/index.ts` · `auditToolCall`
✓ Recursos MCP somente leitura expondo catálogos JSON (TARA, PII, compliance) com handler de leitura por URI — `mcp-server/src/resources/index.ts` · `registerResources`
✓ Orquestrador que executa ferramentas externas locais (Semgrep, Gitleaks, Grype, TruffleHog) com flags de air-gap e mergeia achados — `local-tools/security-orchestrator.ts` · `runSemgrep`
✓ Hook PostToolUse em Python que detecta arquivos de dados neurais por allowlist de extensão e falha fechado — `hooks/neural-data-guard.py` · `NEURAL_EXTENSIONS`
✗ Sanitiza mensagens de erro para não vazar caminhos internos (substitui por '[path]') — `mcp-server/src/index.ts` · `sanitizeReport`

### qwenlm/qwen3-coder — descartar

- Código: 2210 arquivos, 72 KB; linguagens: py 597 arq., go 112 arq., sh 65 arq., java 44 arq., rb 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é um ecossistema de treino/avaliação dos modelos Qwen em Python, não um componente de agente, gateway, sandbox ou protocolo em Rust. O único paralelo (execução segura de código gerado em subprocesso) já é coberto com mais profundidade pelas fases F17 e 34.23 do plano.
- Já no plano: F17 (17.1-17.12, executores/sandbox), 34.23 (sandbox persistente), 34.2 (rastro como teste de regressão); benchmarks locais são 26.7/30.10

✓ Avaliação de execução de código gerado com executores por linguagem (Rust, Go, Java etc.) — `finetuning/sft/utils/multiple_metrics/eval_rust.py` · `generic_eval`
✓ Benchmarks de FIM e conclusão em nível de repositório com dados pré-processados e métricas — `qwencoder-eval/base/benchmarks/fim-bench/repoeval/repoeval.py` · `repoeval`
✓ Avaliação de tool calling com agentes (tool-calling, act, react, few-shot) sobre ambientes retail/airline — `qwencoder-eval/tool_calling_eval/tau-bench/tau_bench/run.py` · `agent_factory`
✓ CLI de leaderboard de function calling com geração e avaliação por categoria de teste — `qwencoder-eval/tool_calling_eval/berkeley-function-call-leaderboard/bfcl_eval/__main__.py` · `generate`
✓ Scripts de fine-tuning SFT/DPO com DeepSpeed e LoRA para os modelos Qwen Coder — `finetuning/sft/train.py` · `train`
✓ Demos Gradio que chamam a API dashscope e renderizam código gerado em iframe sandbox — `demo/artifacts/app.py` · `send_to_sandbox`
✓ Vendored CLI aider para avaliação de edição de código com git e lint — `qwencoder-eval/instruct/aider/aider/main.py` · `register_models`
✗ Harness de avaliação multi-linguagem que executa código gerado via subprocesso seguro e calcula pass@k — `finetuning/sft/utils/multiple_metrics/evaluation.py` · `safe_subprocess`

### raqueljezweb/anythingllm-mcp-server — descartar

- Código: 10 arquivos, 33 KB; linguagens: js 4 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1 a 27.7 e 37.16 já cobrem servidor e cliente MCP completos, com aprovação, identidade e recursos

✓ Servidor MCP via SDK oficial com transporte stdio e só a capability de tools — `src/index.js` · `StdioServerTransport`
✓ Expõe ~30 ferramentas de CRUD de workspaces, documentos, usuários e chaves da API do AnythingLLM — `src/index.js` · `CallToolRequestSchema`
✓ Cliente HTTP com Bearer token que embute os endpoints /api/v1 do AnythingLLM — `src/client.js` · `AnythingLLMClient`
✓ Ferramentas adicionais incluem busca em workspace, embeddings e invocação de agentes externos — `src/additional-handlers.js` · `handleAdditionalTools`
✓ Estado do cliente é uma variável global mutável inicializada por uma própria ferramenta (initialize_anythingllm), com chave de API passada como argumento de tool — `src/index.js` · `initialize_anythingllm`
✓ Sem testes, sem sandbox, sem controle de aprovação; erros só viram texto isError — `src/index.js` · `main`
✓ Scripts do repositório são apenas de publicação no npm — `scripts/publish.sh` · `npm publish`

### raymondhuang210129/llama.cpp-adaptive-kv-streaming — descartar

- Código: 4105 arquivos, 140 KB; linguagens: cpp 651 arq., h 361 arq., svelte 340 arq., ts 327 arq., py 178 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um motor de inferência C++ focado em KV cache adaptativo e benchmarks de hardware; o zylos já usa provedores locais via API (F28A) e não embute runtimes de modelo. No máximo, o servidor llama.cpp upstream permanece apenas como provedor externo compatível.
- Já no plano: não

✓ Fork do llama.cpp (C++/CMake) com múltiplos backends de build (CUDA, ROCm, SYCL, Vulkan, WebGPU, MUSA) controlados por flags de ambiente no CI — `ci/run.sh` · `gg_run_ctest_release`
✓ Runtime Jinja completo em C++ com AST e execução de statements (if, for, macro, set) — `common/jinja/runtime.h` · `for_statement`
✓ Implementação de expressões binárias do Jinja com operadores lógicos, aritméticos e de pertencimento — `common/jinja/runtime.cpp` · `binary_expression`
✓ Servidor HTTP do llama.cpp com modo router que faz proxy de rotas OpenAI/Anthropic para instâncias de modelo — `tools/server/server.cpp` · `llama_server`
✓ Servidor integra gerenciador MCP e rotas /v1/* via wrapper de exceções — `tools/server/server.cpp` · `server_mcp`
✓ CLI com tratamento de sinal (SIGINT/SIGTERM e CTRL_C_EVENT no Windows) e contexto próprio — `tools/cli/cli.cpp` · `cli_context`
✓ Runner de benchmark para dispositivos Snapdragon com seleção de dispositivos Hexagon NPU e OpenCL — `scripts/snapdragon/run.py` · `parse_target`

### razzmatazz/csharp-language-server — descartar

- Código: 286 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um language server para C# escrito em F#, com handlers LSP completos (completion, hover, rename, semantic tokens etc.) — `src/CSharpLanguageServer/Handlers/Completion.fs` · `Handlers`
✓ Inclui uma biblioteca de protocolo LSP embutida (Ionide.LanguageServerProtocol) com camada JSON-RPC própria e metamodelo gerado da especificação 3.17.0 — `src/Ionide.LanguageServerProtocol/src/JsonRpc.fs` · `JsonRpc`
✓ Possui módulo de agendamento de requisições e laço de estado do servidor em tempo de execução — `src/CSharpLanguageServer/Runtime/RequestScheduling.fs` · `RequestScheduling`
✓ Camada Roslyn separada para solução/documento/símbolo e serviços de workspace — `src/CSharpLanguageServer/Roslyn/Solution.fs` · `Solution`
✓ Suite de testes por handler LSP com fixtures de projetos C# (multi-target, razor, source generators, editorconfig) — `tests/CSharpLanguageServer.Tests/CompletionTests.fs` · `CompletionTests`
✓ Entrada do programa com comando de diagnóstico dedicado — `src/CSharpLanguageServer/Program.fs` · `Program`

### rebase-energy/timedatamodel-skill — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; só 9 arquivos de documentação/configuração — `README.md` · `timedatamodel`
✓ A única 'skill' é um documento de instruções em Markdown — `skills/timedatamodel/SKILL.md` · `timedatamodel`
✗ Empacotado como plugin do Claude Code (marketplace), não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin`
✗ Referências são páginas de enumeração e workflows em Markdown, sem implementação — `skills/timedatamodel/references/enums.md` · `enums`
✗ Outro arquivo de referência textual de workflows — `skills/timedatamodel/references/workflows.md` · `workflows`
✗ Página HTML de apresentação, sem lógica reaproveitável — `index.html` · `index`
✗ Manifesto de plugin para registro no marketplace do Claude — `.claude-plugin/marketplace.json` · `marketplace`
✗ Licença MIT e package.json, mas nenhum módulo/funcionalidade implementada — `package.json` · `package.json`

### redhatofficial/redhatfont — descartar

- Código: 147 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Copyright 2021 Red Hat, Inc., with Reserved Font Name Red Hat. (modelo: OFL (SIL Open Font License) para as fontes, com Nome de Fonte Reservado 'Red Hat'; LICENSE: Copyright 2021 Red Hat, Inc.)
- Serve ao zylos: nada
- Já no plano: não

✓ Único workflow de CI é publicação de páginas web de specimen das fontes — `.github/workflows/gh-pages.yml` · `gh-pages`
✓ A categoria antiga 'INFERENCIA_E_MODELOS' não bate com o conteúdo: não há modelo, runtime nem inferência — `OFL.txt` · `LICENSE`
✗ A árvore contém só arquivos de fontes binárias em otf, ttf, variable e webfonts/woff2, sem nenhum arquivo de código executável — `fonts/Mono/RedHatMono/ttf/RedHatMono-Regular.ttf` · `RedHatMono-Regular`
✗ Fontes de desenho Glyphs dos três famílias (Mono, Display, Text) são os 'fontes' do projeto, não código compilável — `source/Mono/RedHatMono.glyphs` · `RedHatMono`
✗ Pipeline de build tipográfico (Google Fonts) via config.yaml, não código de aplicação — `source/Mono/config.yaml` · `CustomFilter_GF_Latin_All`
✗ Demo web dos webfonts é HTML/CSS estático — `webfonts-demo/font.css` · `font.min.css`
✗ Metadados de empacotamento de fonte, sem lógica — `fonts/METADATA.pb.txt` · `DESCRIPTION.en_us.html`

### remotivated/job-hunt-skills — descartar

- Código: 661 arquivos, 35 KB; linguagens: mjs 26 arq., sh 10 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runner de evals comportamentais que monta e despacha o comando `claude plugin eval` com modelos e teto de custo padrão — `evals/run.mjs` · `buildCommand`
✓ Runner exporta ponto de entrada `main` que executa spawnSync do CLI claude e recusa rodar no Windows fora do WSL — `evals/run.mjs` · `main`
✓ Script de release que empacota só a pasta do plugin via `git archive --format=zip` e regenera o marketplace Codex apontando para a raiz do ZIP — `scripts/build-cowork-zip.mjs` · `releaseCodexMarketplace`
✓ Build de vendor com esbuild que empacota dependências (ex. fontkit) no plugin companheiro e gera inventário de licenças, falando se houver licença não resolvida — `scripts/build-vendor.mjs` · `packageRecord`
✓ Verificador de links internos em Markdown que valida arquivo e âncora via slugs estilo GitHub, excluindo blocos de código — `scripts/check-internal-links.py` · `check_link`
✓ Checagem de higiene de conteúdo público que procura placeholders não resolvidos e marcadores ASK/VERIFY em docs e templates — `scripts/check-content-hygiene.py` · `add_pattern_issues`
✓ Gerador de miniaturas PNG da primeira página de PDFs de exemplo com pypdfium2 — `scripts/render-pdf-preview.py` · `render`
✓ Launcher que escolhe entre `python3` e `python` por probe de `--version` antes de rodar o script contribuidor — `scripts/run-python.mjs` · `spawnSync`

### rishurajgautam24/free-claude-code — descartar

- Código: 149 arquivos, 31 KB; linguagens: py 66 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de interceptar pedidos baratos e repetitivos do harness (cheque de cota, título, detecção de prefixo) e responder localmente economiza tokens e latência, e ecoa o 25.2 do plano; o restante é um gateway de provedores que o F28 já planeja em Rust nativo.
- Já no plano: 28.1-28.6 (provedores locais e línguas), 27.9 (Claude Code como agente externo), 25.2 (eficiência de tokens), 17.8 (zylos-cli doutor, análogo ao doctor.py)

✓ FastAPI com fábrica de app que monta plataforma de mensageria (Telegram/Discord), gerenciador de sessões CLI e armazenamento de árvores de conversa com restauração após reinício — `api/app.py` · `create_app`
✓ Registro de provedores por tipo (nvidia_nim, open_router, lmstudio, ollama, custom) com cache e comparação de token por hmac.compare_digest — `api/dependencies.py` · `_create_provider_for_type`
✓ Interceptação de pedidos internos do Claude Code (cheque de cota, geração de título, detecção de prefixo de comando, modo de sugestão) respondendo localmente sem chamar o provedor — `api/optimization_handlers.py` · `try_optimizations`
✓ Extração local de prefixo de comando de shell via shlex com detecção de injeção de comando — `api/command_utils.py` · `extract_command_prefix`
✓ Autenticação do proxy com suporte a sobrescrita de modelo no token Bearer '<token>:<modelo>' — `api/dependencies.py` · `require_auth`
✓ Diagnóstico de setup que verifica provedores configurados, presença do claude CLI, saúde do proxy e problemas de segurança — `doctor.py` · `check_providers`
✗ Camada de provedores com conversores de mensagens, parser heurístico de ferramentas, parser de thinking e montagem de SSE — `providers/common/heuristic_tool_parser.py` · `heuristic_tool_parser`

### roboflow/inference — descartar

- Código: 5302 arquivos, 93 KB; linguagens: py 2206 arq., sh 38 arq., tsx 15 arq., ts 8 arq., ps1 3 arq.; licença detectada: LICENSE: LICENSE.core (Apache 2.0) applies to all files in this repository except for files in or under any directory that contai (modelo: Apache 2.0 (LICENSE.core para a maior parte; exceções em diretórios específicos))
- Serve ao zylos: nada diretamente: é infraestrutura de inferência de visão em Python, não agente de IA. No máximo inspiração genérica para o gateway (dedup de carga por modelo, redação de segredos em erros), mas os itens equivalentes do zylos (F18 gateway, 16.5 cofre, 35.7 mascaramento) já cobrem isso.
- Já no plano: F18 (gateway serve o cockpit), 16.5, 35.7, F28A (provedores locais) já cobrem o que seria aproveitável

✓ Servidor FastAPI de inferência com roteadores /v2/models e /v2/server, middleware de limite de concorrência, pré-carga de modelos e coletor de uso — `inference_server/inference_server/app.py` · `_preload_models`
✓ Gateway de modelos em processo que gerencia carga/descarga com deduplicação por modelo, travas por modelo, pinagem e falhas de carga registradas — `inference_server/inference_server/gateway.py` · `ModelManagerGateway`
✓ CLI em Typer para inferir contra um servidor e para subir/parar container de inferência local (Docker ou Podman), com túnel opcional — `inference_cli/server.py` · `start_inference_container`
✓ Redação de segredos (api_key, token, authorization) em mensagens de erro e URLs antes de expor detalhes de falha de carga — `inference_server/inference_server/gateway.py` · `_redact_secrets`
✓ Active learning com amostragem por estratégias, crédito em cache e registro de datapoints na plataforma Roboflow — `inference/core/active_learning/core.py` · `execute_datapoint_registration`
✓ CLI interna de profiling com aquecimento, captura NVTX/Nsight e manifesto YAML por execução — `development/profiling/main.py` · `run_profile`
✓ Gerenciador de streams WebRTC standalone em processo separado com pipelines pré-aquecidos — `stream_vision/streamvision/__main__.py` · `build_parser`

### rocmsoftwareplatform/composable_kernel — descartar

- Código: 7649 arquivos, 30 KB; linguagens: cpp 2181 arq., hpp 1957 arq., py 249 arq., sh 52 arq., h 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de kernels C++ HIP para GPU AMD com primitivas de MMA/tensor e tipos numéricos (fp8, bf16, pk_fp4), não um sistema de agentes — `include/ck_tile/core.hpp` · `ck_tile`
✓ Gerador de código que emite instâncias de operações GEMM como strings de template C++ a partir de um registro de emissores — `codegen/driver/main.cpp` · `Emitters`
✓ Modelo de problema de host para GEMM com múltiplas saídas, com dimensões M/N/K e epílogo injetável — `codegen/include/ck/host/device_gemm_multiple_d/problem.hpp` · `device_gemm_multiple_d`
✓ CLI Python unificada para análise de dependências do build Ninja/CMake e filtragem seletiva de testes entre refs git — `script/dependency-parser/main.py` · `run_selective_test_filter`
✓ Verificação de CI que rejeita bytes fora de ASCII imprimível em arquivos do repositório — `script/check_ascii_only.sh` · `check_ascii_only`
✓ Gate de CI que mede comprimento de caminhos contra o MAX_PATH do Windows com orçamento de prefixo configurável — `script/check_path_length.sh` · `repo_relative`
✗ Exemplos de cliente cobrindo GEMM agrupado, convolução, atenção fundida e quantização, todos em C++ com CMake — `client_example/08_fused_attention/fused_attention.cpp` · `fused_attention`

### rumitdev/claude-api-contract-forge — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore com 18 arquivos, todos Markdown/JSON, sem nenhum arquivo de código-fonte e zero bytes de código em qualquer linguagem — `README.md` · `README.md`
✗ Pacote empacotado como plugin do Claude (.claude-plugin), não uma biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill definida apenas como documento de instruções em Markdown — `skills/api-contract-forge/SKILL.md` · `SKILL.md`
✗ Avaliações da skill são um JSON de prompts/avaliação textual, não testes de código — `skills/api-contract-forge/evals/evals.json` · `evals.json`
✗ Referências são guias de como construir APIs em frameworks web de terceiros (Django, Express, FastAPI, Go, Laravel, NestJS, Rails, Spring Boot) — `skills/api-contract-forge/references/build-express.md` · `build-express.md`
✗ Checklist de contrato de API é documento de processo, não mecanismo implementado — `API-CONTRACTING-CHECKLIST.md` · `API-CONTRACTING-CHECKLIST.md`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### rupesh4604/rs-dl-architect — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte; a linguagem de código é reportada como 'nenhuma' (0 bytes) — `README.md` · `rs-dl-architect`
✗ O núcleo é um skill em Markdown (prompt/documento), não uma biblioteca ou binário — `rs-dl-architect/SKILL.md` · `SKILL.md`
✗ O conteúdo é documentação de referência sobre tópicos de visão computacional (detecção, segmentação, análise temporal), fora do escopo de agentes/gateway/CLI do zylos — `rs-dl-architect/references/object-detection.md` · `references`
✗ Nem sequer um exemplo de código ou template compilável é distribuído como fonte; os 'templates' ficam dentro de um Markdown — `rs-dl-architect/references/code-templates.md` · `code-templates.md`
✗ Os únicos artefatos além de Markdown são páginas estáticas de site e imagens — `docs/index.html` · `docs`
✗ Licença MIT presente, mas irrelevante dado que não há código para reutilizar — `LICENCE` · `LICENCE`

### ruyue0001/rl-icl — descartar

- Código: 0 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não tem nenhum arquivo listado na árvore — `(árvore vazia)` · `(nenhum símbolo presente)`
✗ O tamanho total do código é 0 KB e nenhuma linguagem de programação foi detectada — `(árvore vazia)` · `(nenhum símbolo presente)`
✗ Não há trechos de código central — a seção de trechos diz 'nenhum arquivo de código encontrado' — `(árvore vazia)` · `(nenhum símbolo presente)`
✗ Não há arquivo de licença no repositório — `(árvore vazia)` · `(nenhum símbolo presente)`
✗ A categoria antiga era INFERENCIA_E_MODELOS, mas sem código não é possível confirmar qualquer mecanismo de inferência — `(árvore vazia)` · `(nenhum símbolo presente)`

### ryokamoi/llm-self-correction-papers — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte, apenas documentação e licença — `README.md` · `README`
✓ Bytes de código por linguagem: nenhuma (0 KB), confirmando ausência de implementação — `LICENSE` · `LICENSE`
✓ Sem Cargo.toml ou qualquer projeto compilável, nada a integrar em Rust — `README.md` · `README`
✗ O único arquivo além de LICENSE e README é uma imagem de categorias, sem lógica executável — `figures/categories.png` · `categories.png`

### searxng/searxng — descartar

- Código: 1017 arquivos, 54 KB; linguagens: py 377 arq., ts 21 arq., sh 15 arq., mjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0-or-later)
- Serve ao zylos: Como inspiração apenas: o padrão de agregação de múltiplos provedores de busca com resultado tipado poderia informar uma futura ferramenta de busca web dos bots; nada do código (Python/JS) é aproveitável diretamente.
- Já no plano: não

✓ Metabuscador que agrega resultados de dezenas de motores via módulos por motor com setup/request/response — `searx/engines/core.py` · `response`
✓ Tipos de resultado tipados por categoria (Paper, vídeo, arquivo) retornados por cada motor — `searx/engines/core.py` · `EngineResults`
✓ Cache SQLite com expiração usado por dados internos e favoritos — `searx/data/core.py` · `ExpireCacheSQLite`
✓ CLI de manutenção do cache de engines via typer — `searx/enginelib/__main__.py` · `app`
✓ Cliente web em TypeScript com carregamento preguiçoso de plugins por endpoint — `client/simple/src/js/router.ts` · `ready`
✓ Scripts de instalação/administração em bash (utilitários, não lógica de produto) — `utils/lib.sh` · `install_template`
✓ Empacotamento Python com entry point de servidor WSGI — `setup.py` · `setup`

### seob717/redash-mcp — descartar

- Código: 70 arquivos, 59 KB; linguagens: ts 22 arq., ps1 1 arq., sh 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: o zylos não tem ferramenta SQL/BI nem integração Redash no plano. Como inspiração, o padrão de guarda por efeito (bloqueio de operação destrutiva + aviso de PII + teto de linhas) dialoga com o egress do F14.3 e com os recibos do 35.1, mas em outro domínio.
- Já no plano: 27.1/27A (servidor MCP), 28.7 (http.requisitar) e 35.1 (recibos de execução) cobrem as partes relevantes; nada sobre Redash ou guarda de SQL

✓ Registra ferramentas MCP (list_data_sources, run_query, get_query_result etc.) num McpServer com transporte stdio do SDK oficial — `src/index.ts` · `McpServer`
✓ Guarda de SQL que bloqueia DROP/TRUNCATE/ALTER/DELETE sem WHERE, avulta PII e injeta LIMIT automático por configuração de ambiente — `src/sql-guard.ts` · `analyzeQuery`
✓ Scanner de SQL que separa literais de código para que comentários e valores de dados não confundam a análise nem a chave de cache — `src/sql-text.ts` · `segmentSql`
✓ Cache de resultados em memória com chave SHA-256, TTL, teto de tamanho estimado por amostragem de linhas e ordem LRU — `src/query-cache.ts` · `setCached`
✓ Cliente HTTP do Redash com validação de URL, timeout com AbortController, polling de job assíncrono com backoff e cache de schema com deduplicação de requisições concorrentes — `src/redash-client.ts` · `pollQueryResult`
✓ Tradutor de erros de API em mensagens MCP seguras sem vazamento de detalhes internos — `src/tool-error.ts` · `handleToolError`
✓ Assistente de instalação que registra o servidor em Claude Desktop, Claude Code, Cursor, Gemini CLI e Codex CLI — `src/setup.ts` · `buildClaudeMcpAddArgs`

### servo/rust-smallvec — descartar

- Código: 54 arquivos, 106 KB; linguagens: rs 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um vetor com armazenamento inline configurado por const genérico e suporte a alocador customizado — `src/lib.rs` · `SmallVec`
✓ Codifica comprimento e flag de spill num único usize via bit de tag, incluindo caso ZST — `src/locatedlength.rs` · `LocatedLength`
✓ Fornece erro de alocação/capacidade com handler que chama handle_alloc_error — `src/error.rs` · `SmallVecError`
✓ Converte de/para Vec, arrays, slices e tipos de outras crates (arrayvec, heapless, tinyvec) movendo buffers sem copiar — `src/conversions.rs` · `TryFrom`
✓ Implementa PartialEq/PartialOrd/Equivalent contra Vec, arrays e ArchivedVec via macro genérica — `src/comparisons.rs` · `Equivalent`
✓ Iteradores especializados drain/extractif/splice exportados publicamente — `src/iterators/drain.rs` · `Drain`
✓ Integrações de serialização opcional (borsh, rkyv, serde, zeroize) e métricas de memória — `src/borsh.rs` · `BorshDeserialize`
✓ Macro de construção smallvec está deprecada em favor de SmallVec::from/inline — `src/macros.rs` · `smallvec`

### shinhyukahn/cck — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem de programação (19 arquivos, 0 KB de código) — `README.md` · `CLAUDE.md`
✓ Estrutura de plugin do Claude Code com marketplace e plugin.json, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✓ Apenas comandos em Markdown (definições de prompt, não código) — `commands/cheat.md` · `cheat`
✓ Dados estáticos JSON para aliases/comandos/receitas, sem código que os consuma no repo — `data/recipes.json` · `recipes`
✗ Skill em Markdown puro, sem lógica executável — `skills/korean-autopilot/SKILL.md` · `SKILL.md`
✗ Agente definido só como prompt em Markdown — `agents/korean-helper.md` · `korean-helper`
✗ Templates de projeto em Markdown, não geração de código — `commands/templates/web-app.md` · `web-app`

### sillytavern/extension-websearch — descartar

- Código: 8 arquivos, 66 KB; linguagens: js 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é JavaScript acoplado ao SillyTavern e o padrão de injetar resultados crus no prompt contraria a abordagem de ferramentas/governança do zylos. No máximo serve como referência de lista de provedores de busca (SearXNG, Tavily, Serper) para a F28B/F34.6.
- Já no plano: 28.8/28.9 (ferramentas HTTP/integrações) e 34.6 (operações de leitura em sites sem API) já cobrem busca e scraping

✓ Busca web via múltiplos provedores (SerpApi, Tavily, Serper, SearXNG, KoboldCpp, Z.AI) com verificação de chave antes de usar — `index.js` · `isSearchAvailable`
✓ Injeta o resultado da busca diretamente no prompt do modelo com template configurável — `index.js` · `setExtensionPrompt`
✓ Detecta gatilhos de busca por frases pré-definidas na mensagem do usuário — `index.js` · `extractSearchQuery`
✓ Suporte opcional a busca como function tool quando o backend suporta tool calling — `index.js` · `canUseFunctionTool`
✓ Visita links dos resultados, extrai texto de HTML e anexa como arquivo à mensagem — `index.js` · `visitLinksAndAttachToMessage`
✓ Cache local de resultados com tempo de vida de uma semana via localforage — `index.js` · `storage`
✓ Regras de regex personalizadas mapeando padrão para query de busca — `index.js` · `createRegexRule`

### simplyarun/unstack — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único conteúdo técnico é uma skill em Markdown, não lógica programável — `plugins/unstack/skills/unstack/SKILL.md` · `unstack`
✓ Exemplos são páginas HTML e um arquivo de texto de resumo, não código — `examples/techcrunch.html` · `techcrunch`
✓ Metadados de plugin do Claude Code, não componente Rust reutilizável — `plugins/unstack/.claude-plugin/plugin.json` · `unstack`
✗ O repositório é um plugin/skill para Claude (marketplace.json), sem nenhum código executável — `.claude-plugin/marketplace.json` · `marketplace`
✗ Referência auxiliar de assinaturas de detecção em Markdown, ainda documentação — `plugins/unstack/skills/unstack/references/detection-signatures.md` · `detection-signatures`
✗ Molde de relatório em HTML estático dentro das referências da skill — `plugins/unstack/skills/unstack/references/report-template.html` · `report-template`

### snu-mllab/kvzip — descartar

- Código: 107 arquivos, 47 KB; linguagens: py 33 arq., h 2 arq.; licença detectada: MIT (modelo: MIT (com submódulo csrc também MIT e trechos derivados de AdaKV/transformers sob MIT))
- Serve ao zylos: nada — o zylos não executa pesos de modelo localmente nem implementa inferência; compressão de KV cache em CUDA/PyTorch não se encaixa no gateway de modelos nem no RAG (que usa embeddings ONNX + sqlite-vec). A ideia abstrata de 'podar contexto por importância' já está coberta por 35.8 (poda de resultados/compactação em 3 camadas) por outro mecanismo.
- Já no plano: 35.8 (contexto em 3 camadas com poda) e 25.2 (eficiência de tokens) cobrem a intenção por outro caminho; nada do mecanismo em si é reaproveitável

✓ Implementa cache KV com poda por razão de compressão, retendo pares chave/valor importantes antes do decoding — `attention/kvcache.py` · `EvictCache`
✓ Segunda variante de cache que subamostra o KV por módulo de atenção mantendo o cache completo em memória para avaliar várias razões com um só prefill — `attention/kvcache.py` · `RetainCache`
✓ Calcula scores de importância do KV a partir dos pesos de atenção (softmax com máscara causal, amax sobre grupo e query) — `attention/score.py` · `KVScore`
✓ Faz monkeypatch do forward de atenção de Llama/Qwen3/Gemma3 do transformers para usar o cache podado com FlashAttention varlen — `attention/attn.py` · `llama_qwen_attn_forward`
✓ Demonstra o uso: prefill do contexto, poda do cache (ratio 0.3) e geração de respostas a consultas sobre um repositório — `demo.py` · `ModelKVzip`
✓ Kernel CUDA próprio (compilado como pacote 'tiny_pkg') para atualizar a visualização achatada do cache durante a geração — `csrc/build.py` · `CUDAExtension`
✓ Orquestra avaliação em benchmarks (squad, needle, scbench) com o cache 'retain' e várias razões de compressão — `eval.py` · `set_ratios`
✓ Thresholding dos scores de importância, inclusive com orçamento uniforme por cabeça via top-k — `attention/score.py` · `_threshold_uniform`

### speakai/speakai-mcp — descartar

- Código: 146 arquivos, 80 KB; linguagens: ts 52 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (MCP cliente/servidor já coberto por F27.1–27.6 e 37.16; este repo é só um conector específico do provedor Speak AI)

✓ Entrada dupla que detecta modo CLI versus servidor MCP em stdio e monta o McpServer com ferramentas, recursos e prompts — `src/index.ts` · `serveStdio`
✓ Registro de ~24 módulos de ferramentas (mídia, webhooks, dashboards, billing etc.) contra um servidor MCP com opções por perfil — `src/tools/index.ts` · `registerAllTools`
✓ Cliente axios com autenticação por chave de API, refresh de token, retry em 401/429 e cabeçalho que identifica a ferramenta chamadora — `src/client.ts` · `instrumentSpeakClient`
✓ Redação de segredos (token, cookie, authorization) na saída de erros antes do texto chegar ao contexto do modelo — `src/client.ts` · `redactValue`
✓ Lookup de capacidade por conta com cache TTL e estado unknown propagado em vez de falhar — `src/capabilities.ts` · `multimodalCapability`
✓ Interceptor AsyncLocalStorage que correlaciona chamada HTTP à ferramenta e captura recusas da API — `src/client.ts` · `runToolCall`
✓ CLI com comandos de configuração e detecção/auto-configuração de clientes MCP (Claude Desktop, Cursor, Windsurf, VS Code) — `src/cli/index.ts` · `createCli`
✓ Cartão de UI MCP Apps registrado como recurso com MIME type ui:// para renderizar lista de arquivos no chat — `src/ui/media-list/index.ts` · `registerMediaListCard`

### sqlalchemy/sqlalchemy — descartar

- Código: 924 arquivos, 106 KB; linguagens: py 268 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos já usa SQLite direto (FTS5, sqlite-vec, user_version) e nada em Python/ORM se aplica a um projeto Rust. No máximo inspiração arquitetural (eventos de pool, erros com código), que o plano já cobre por outros caminhos.
- Já no plano: não

✓ Biblioteca de acesso a banco relacional com engine síncrono e conexões/pool — `lib/sqlalchemy/__init__.py` · `create_engine`
✓ Camada asyncio que faz proxy de conexões síncronas via greenlet para drivers async — `lib/sqlalchemy/ext/asyncio/engine.py` · `create_async_engine`
✓ Proxy AsyncConnection com transações aninhadas delegando ao engine síncrono — `lib/sqlalchemy/ext/asyncio/engine.py` · `AsyncConnection`
✓ Sistema de inspeção genérica por registro de tipos (MRO) para objetos do ORM/Core — `lib/sqlalchemy/inspection.py` · `inspect`
✓ Hierarquia de exceções de banco/compilação com códigos de erro documentados — `lib/sqlalchemy/exc.py` · `SQLAlchemyError`
✓ Logging adaptado por instância (flag echo) para Engine/Pool — `lib/sqlalchemy/log.py` · `InstanceLogger`
✓ Namespace de schema/DDL com tabelas, constraints e ordenação topológica — `lib/sqlalchemy/schema.py` · `sort_tables`
✓ Interfaces de eventos de conexão, pool e DDL — `lib/sqlalchemy/events.py` · `ConnectionEvents`

### stayce/icd-mcp-cloudflare — descartar

- Código: 15 arquivos, 41 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um conector de domínio (classificação médica WHO) em TypeScript para Cloudflare; o zylos já planeja servidor MCP completo e ferramentas HTTP/OpenAPI genéricas (F27A, 28.7, 28.8) que cobririam um conector assim sem código novo.
- Já no plano: F27A (27.1–27.6) servidor MCP; 28.7/28.8 ferramenta HTTP e OpenAPI; 27.5 recursos MCP

✓ Cria um servidor MCP com uma única ferramenta 'icd' que despacha 12 ações (lookup, search, autocode, browse, etc.) e expõe via endpoint HTTP /mcp em Cloudflare Worker — `src/index.ts` · `createServer`
✓ Cliente autenticado na API do WHO com OAuth2 client credentials, cache de token com expiração e retry em 401 — `src/client.ts` · `WHOICDClient`
✓ Funções concretas de domínio médico: busca flexisearch, autocode de texto clínico e ancestralidade de códigos ICD-10/ICD-11 — `src/client.ts` · `autocodeICD11`
✓ Dispatcher de ações com validação de parâmetros por Zod e mensagens de erro formatadas para o LLM — `src/handlers.ts` · `handleAction`
✓ Esquema do tool com enum de ações, campos opcionais e descrições para o modelo — `src/types.ts` · `ICDParams`
✓ Toda a lógica é wrapper da API pública do WHO (id.who.int), sem estado local, memória, sandbox ou agente — `src/client.ts` · `apiRequest`
✓ Formatação das respostas da ferramenta em Markdown textual, incluindo regras de codificação estáticas embutidas no código — `src/handlers.ts` · `formatEntity`

### stayce/icf-mcp-cloudflare — descartar

- Código: 18 arquivos, 108 KB; linguagens: ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1, 27A (servidor MCP completo do zylos); o padrão de tool único com despacho por ação lembra o 34.21, mas o código é TypeScript de domínio clínico e não traz mecanismo transferível

✓ Expõe um único tool MCP 'icf' com despacho por ação (lookup, search, parse, score etc.) via McpServer do SDK oficial — `src/index.ts` · `createServer`
✓ Roteia cada ação para handlers que formatam entidades ICF em texto — `src/handlers.ts` · `handleAction`
✓ Cliente HTTP autenticado por OAuth2 client-credentials contra a API ICD da OMS, com cache no Cache API do Cloudflare — `src/who-client.ts` · `WHOICFClient`
✓ Parser puro de códigos ICF com qualificadores (b280.23, s730.312, e120+3) e escalas de severidade — `src/qualifiers.ts` · `parseIcfCode`
✓ Catálogo embutido de instrumentos clínicos (GAD-7, PHQ-9, RADAI-5) com pontuação e mapeamento ICF — `src/instruments.ts` · `scoreGeneric`
✓ Rate limit por camadas (anon/autenticado) usando caches.default do Workers — `src/index.ts` · `enforceRateLimit`
✓ Esquema zod com todas as ações e campos opcionais do tool único — `src/types.ts` · `ICFParams`

### steve228uk/reactotron-mcp — descartar

- Código: 46 arquivos, 26 KB; linguagens: ts 36 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é um servidor MCP específico de React Native/Reactotron em TypeScript. No máximo, o padrão de resources MCP com notificação de atualização (sendResourceUpdated) e o mapeamento tipo-de-mensagem→URIs são referências de design para o item 27.5 (recursos do MCP), mas isso já é genérico no plano.
- Já no plano: 27.1, 27.2, 27.4, 27.5 e 37.16 (servidor e cliente MCP completos, recursos e prompts) já cobrem o mecanismo; nada específico deste repo entra

✓ Expõe um servidor MCP sobre stdio usando o SDK oficial @modelcontextprotocol, com 16 ferramentas registradas — `src/index.ts` · `McpServer`
✓ Faz proxy WebSocket entre o app e o Reactotron desktop, com reconexão em backoff exponencial (1s a 16s) — `src/proxy-server.ts` · `ProxyConnection`
✓ Mantém buffers em memória de até 1000 mensagens por tipo (logs, rede, timeline, benchmarks) com consulta filtrada — `src/message-store.ts` · `MessageStore`
✓ Notifica clientes MCP quando um recurso tem dados novos via sendResourceUpdated — `src/index.ts` · `sendResourceUpdated`
✓ Consulta de estado do app usa mutex e pending queries com timeout resolvidas por mensagens state.keys.response/state.values.response — `src/proxy-server.ts` · `queryStateKeys`
✓ Serializa/deserializa sentinelas como '~~~ undefined ~~~' e referências circulares ao ingerir mensagens — `src/message-store.ts` · `deserializeSentinels`
✓ Registra prompts prontos de depuração (app, erros, performance, rede) que orquestram as ferramentas em passos numerados — `src/prompts/debug-app.ts` · `registerDebugAppPrompt`
✓ Pode despachar ações e comandos customizados no app conectado (efeito de escrita no alvo) — `src/proxy-server.ts` · `dispatchAction`

### qwen/qwen3.8-27b — indisponível

repositório inexistente ou privado

### ryjoxtechnologies/octopoda-os — indisponível

repositório inexistente ou privado

### samuraigpt/llm-wiki-agen — indisponível

repositório inexistente ou privado
