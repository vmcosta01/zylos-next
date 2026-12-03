# Catálogo — lote 071

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 46 · indisponível 3 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [remsky/kokoro-fastapi](https://github.com/remsky/kokoro-fastapi) | garimpar | Servidor TTS local maduro (Kokoro) com API compatível OpenAI/ElevenLabs/Cartesia e streaming; o plano do zylos não cobre voz, mas ele serve como serviço externo pronto, sem portar código. |
| 2 | [advanced-chat/advanced-chat-components](https://github.com/advanced-chat/advanced-chat-components) | descartar | Biblioteca de componentes Vue de UI de chat (bolhas, temas, áudio, emojis); é frontend genérico de mensageria, sem mecanismo de agente/IA que o plano não cubra melhor. |
| 3 | [altajvirani/autoqa](https://github.com/altajvirani/autoqa) | descartar | Chatbot de FAQ em Python/NLTK com TF-IDF coseno, tutorial clássico, sem relação com agentes, gateway, sandbox ou qualquer peça do zylos |
| 4 | [asimov-academy/kokoro-tts---guia-de-uso](https://github.com/asimov-academy/kokoro-tts---guia-de-uso) | descartar | Tutorial didático de TTS em Python com 2 scripts de exemplo, sem mecanismo reaproveitável em Rust e sem licença. |
| 5 | [aslp-lab/voicesculptor](https://github.com/aslp-lab/voicesculptor) | descartar | Pipeline Python/PyTorch de TTS instrutivo com RAG de áudio (Milvus + vLLM + GPU) para síntese de voz em chinês; sem relação com Rust, agentes ou qualquer pilar do zylos, e nada do mecanismo de RAG de texto supera o que o F22 já planeja. |
| 6 | [audiorective/audiorective](https://github.com/audiorective/audiorective) | descartar | DAW em TypeScript/Web Audio com editor de música no navegador; nada de agentes de IA em Rust, e a parte MCP é só ponte para controlá-la remotamente |
| 7 | [bassgaming/customtts](https://github.com/bassgaming/customtts) | descartar | Extensão de navegador em JavaScript para TTS (ler texto selecionado em voz alta), sem relação com agentes de IA em Rust nem mecanismo reaproveitável pelo zylos. |
| 8 | [bastibe/python-soundfile](https://github.com/bastibe/python-soundfile) | descartar | Biblioteca Python de leitura/escrita de áudio via libsndfile, sem relação com agentes de IA, Rust ou qualquer mecanismo do plano do zylos. |
| 9 | [beecho01/kokoro-tts](https://github.com/beecho01/kokoro-tts) | descartar | Integração TTS específica do Home Assistant em Python, sem licença; nada reaproveitável para o zylos (Rust) e o plano não prevê TTS. |
| 10 | [bennykok/omg.dev](https://github.com/bennykok/omg.dev) | descartar | Código real e maduro, mas em TypeScript/Bun (não Rust), e o que ele cobre (ACP, MCP, aprovações, subagentes, device link) já está no plano em F15/F27/F37 — categoria AUDIO_E_VOZ também não corresponde ao conteúdo. |
| 11 | [bigsk1/voice-chat-ai](https://github.com/bigsk1/voice-chat-ai) | descartar | App Python de chat por voz com personagens (FastAPI/PyAudio/TTS); nada de arquitetura de agentes Rust reaproveitável pelo zylos. |
| 12 | [bytezbridge/gst-invoice-payment](https://github.com/bytezbridge/gst-invoice-payment) | descartar | Servidor de pagamentos/licenciamento em Node/Express para vender um plugin de invoice GST (Razorpay, Resend, marketing) — sem relação com agentes de IA, gateway de modelos ou qualquer componente do zylos. |
| 13 | [chidiwilliams/buzz](https://github.com/chidiwilliams/buzz) | descartar | App desktop Python/PyQt de transcrição de áudio com Whisper; mecanismos são de GUI, empacotamento e áudio, sem relação com o pipeline de agentes do zylos. |
| 14 | [cjpais/handy](https://github.com/cjpais/handy) | descartar | É um app de ditado/transcrição por voz em Tauri (React+Rust), sem mecanismo reaproveitável para agentes de IA do zylos. |
| 15 | [debpalash/voicestudio](https://github.com/debpalash/voicestudio) | descartar | Projeto Python/TypeScript de áudio e voz (TTS/ASR/dublagem) com shell de desktop Electron/Tauri; nada de Rust nem mecanismo aplicável ao núcleo de agentes do zylos. |
| 16 | [eduardolat/kokoro-web](https://github.com/eduardolat/kokoro-web) | descartar | App SvelteKit de TTS local com Kokoro-82M via ONNX, com API compatível com OpenAI; é áudio/voz, domínio que o plano do zylos não cobre e que o veredito antigo já marca como suplantado |
| 17 | [feder-cr/dots](https://github.com/feder-cr/dots) | descartar | Aplicativo Python de candidatura automática a vagas (TUI + Playwright/MCP), fora do domínio AUDIO_E_VOZ e sem mecanismo reaproveitável que o plano do zylos não cubra. |
| 18 | [guillaumekln/faster-whisper](https://github.com/guillaumekln/faster-whisper) | descartar | Biblioteca Python de transcrição de fala (Whisper via CTranslate2) sem mecanismo reaproveitável para o stack Rust de agentes do zylos. |
| 19 | [guoxiaowen/wechat-audio-toolkit](https://github.com/guoxiaowen/wechat-audio-toolkit) | descartar | Pipeline Python de transcrição de áudio com diarização via DashScope/OSS, sem relação com os mecanismos de agente Rust do zylos e sem nada que o plano não cubra melhor. |
| 20 | [komi-store/komi-store](https://github.com/komi-store/komi-store) | descartar | App Kotlin/Compose Multiplatform (loja de APKs do GitHub para Android/desktop), sem qualquer relação com agentes de IA, áudio/voz ou Rust; categoria antiga estava errada e nada do plano é coberto ou retomável. |
| 21 | [lfnovo/open-notebook](https://github.com/lfnovo/open-notebook) | descartar | Aplicação de notebook/podcast em Python+Next.js (áudio e voz), sem mecanismo reaproveitável para o Rust do zylos e já coberto pelo plano. |
| 22 | [mackron/miniaudio](https://github.com/mackron/miniaudio) | descartar | Biblioteca C de áudio (playback/captura, decodificadores, grafos de nós) sem qualquer relação com agentes de IA, gateway de modelos, MCP ou orchestracão; nada do plano cobre ou precisa disto. |
| 23 | [openbmb/voxcpm](https://github.com/openbmb/voxcpm) | descartar | TTS/voz em Python com PyTorch, sem relação com agentes de IA, gateway, MCP, ACP, RAG ou qualquer mecanismo do zylos; não há código Rust nem mecanismo reaproveitável pelo plano. |
| 24 | [outfitio/outfit-fonts](https://github.com/outfitio/outfit-fonts) | descartar | É um repositório de distribuição de uma fonte tipográfica (arquivos .ttf/.otf/.woff2) com scripts Python de build/imagem do template googlefonts/Unified-Font-Repository; nada de áudio, voz nem código útil ao zylos. |
| 25 | [p0n1/epub_to_audiobook](https://github.com/p0n1/epub_to_audiobook) | descartar | Conversor Python de EPUB em audiolivro via TTS; nada relacionado a agentes de IA, gateway, MCP, SOAR ou qualquer mecanismo do zylos. |
| 26 | [pipecat-ai/pipecat-esp32](https://github.com/pipecat-ai/pipecat-esp32) | descartar | Firmware C++ para ESP32 como cliente de voz WebRTC/RTVI do pipecat; nada reaproveitável para um projeto Rust de agentes no desktop/servidor, e o plano não prevê hardware embutido. |
| 27 | [pipecat-ai/pipecat-ui](https://github.com/pipecat-ai/pipecat-ui) | descartar | Biblioteca de componentes React/TypeScript para frontends de voz do pipecat (shadcn registry + Storybook + docs); não é Rust nem mecanismo agente, e o zylos já tem cockpit próprio em Leptos. |
| 28 | [prakharsr/audiobook-creator](https://github.com/prakharsr/audiobook-creator) | descartar | Pipeline Python de ebook→áudio (TTS kokoro/orpheus via OpenAI-compat) sem qualquer relação com agentes de IA, gateway, Rust ou mecanismos reaproveitáveis pelo zylos. |
| 29 | [rahulsamant37/ai-voice-coach](https://github.com/rahulsamant37/ai-voice-coach) | descartar | App Next.js/React de tutorial para coach de voz (Convex + Stack Auth), sem Rust, sem mecanismo reaproveitável ao zylos; só UI/CRUD básico. |
| 30 | [ranjeetds/articul](https://github.com/ranjeetds/articul) | descartar | Aplicação web Next.js/TypeScript de treinamento de fala por voz (coach de entrevistas), sem relação com agentes de IA em Rust e sem licença; nada reaproveitável ao zylos. |
| 31 | [remsky/inno-kokoro](https://github.com/remsky/inno-kokoro) | descartar | Código real e competente, mas é um afinador de clonagem de voz para TTS Kokoro (Python/NumPy/torch/ONNX), sem qualquer relação com agentes de IA, gateway, MCP, RAG ou qualquer peça do zylos. |
| 32 | [richardr1126/openreader](https://github.com/richardr1126/openreader) | descartar | Projeto TypeScript/Next.js de leitura com TTS e audiobooks (não Rust, domínio AUDIO_E_VOZ), e os únicos mecanismos genericamente úteis (supervisor de processos com shutdown gracioso, servidor MCP com CLI declarativa, SQLite WAL com fallback Postgres) já são cobertos pelo plano. |
| 33 | [roryeckel/wyoming_openai](https://github.com/roryeckel/wyoming_openai) | descartar | Proxy Wyoming STT/TTS em Python para áudio (voz), domínio sem relação com o núcleo Rust de agentes do zylos e não coberto como lacuna no plano. |
| 34 | [rustaudio/ogg](https://github.com/rustaudio/ogg) | descartar | Código real e sólido de contêiner Ogg, mas sem qualquer relação com agentes de IA, gateway, execução, memória ou interoperabilidade do zylos. |
| 35 | [sagebind/castaway](https://github.com/sagebind/castaway) | descartar | Biblioteca utilitária mínima de downcasting/specialização em tempo de compilação em Rust estável, sem qualquer relação com áudio/voz ou com agentes de IA; nada reaproveitável ao plano do zylos. |
| 36 | [sfortis/openai_tts](https://github.com/sfortis/openai_tts) | descartar | Integração Python específica de Home Assistant para TTS/OpenAI; código real e bem escrito, mas nada mecanicamente reaproveitável ao núcleo Rust do zylos. |
| 37 | [steipete/brabble](https://github.com/steipete/brabble) | descartar | Código real e bem feito, mas é um daemon de voz com wake word e whisper.cpp em Go — escopo fora do plano do zylos, sem mecanismo reaproveitável novo. |
| 38 | [swivid/f5-tts](https://github.com/swivid/f5-tts) | descartar | TTS em Python fora do escopo do zylos, sem mecanismo reaproveitável para agentes/gateway/sandbox |
| 39 | [tanvi-15/voicecoach](https://github.com/tanvi-15/voicecoach) | descartar | Pipeline Python de análise de voz com Whisper/Praat/librosa/Ollama bem escrito, mas totalmente fora do escopo dos agentes do zylos (nada de gateway, ferramentas, sandbox, MCP, memória ou coordenação de agentes). |
| 40 | [vercel/next.js](https://github.com/vercel/next.js) | descartar | Framework web full-stack (React/Next.js com bundler em Rust), sem qualquer mecanismo de áudio/voz nem mecanismo reaproveitável que o plano do zylos não cubra melhor. |
| 41 | [wqyjh/go-cosyvoice](https://github.com/wqyjh/go-cosyvoice) | descartar | Cliente Go fino e exclusivo do WebSocket do DashScope (CosyVoice da Alibaba) para TTS em nuvem; é SDK de um serviço pago específico, sem mecanismo genérico reaproveitável pelo zylos. |
| 42 | [zoom/zoomapps-advancedsample-react](https://github.com/zoom/zoomapps-advancedsample-react) | descartar | App de exemplo oficial do Zoom Apps em JavaScript/React (demonstração de SDK, OAuth e RTMS), sem qualquer relação com agentes de IA em Rust. |
| 43 | [zoom/zoomapps-cameramode-vuejs](https://github.com/zoom/zoomapps-cameramode-vuejs) | descartar | Demo oficial do SDK de Zoom Apps em Vue (câmera/immersivo), sem relação alguma com agentes de IA, gateway, CLI ou qualquer peça do zylos. |
| 44 | [zoom/zoomapps-customlayout-js](https://github.com/zoom/zoomapps-customlayout-js) | descartar | App de exemplo Zoom (Node/Express/Socket.IO) para layout personalizado de reunião, sem relação com agentes de IA em Rust; categoria FERRAMENTAS_CLI era errada e nada do código é aproveitável. |
| 45 | [zoom/zoomapps-sample-js](https://github.com/zoom/zoomapps-sample-js) | descartar | Sample oficial do Zoom Apps em JavaScript/Express: boilerplate de app web com OAuth do Zoom, sem qualquer relação com agentes de IA, Rust ou mecanismos do zylos. |
| 46 | [zoom/zoomapps-serverless-vuejs](https://github.com/zoom/zoomapps-serverless-vuejs) | descartar | App de To-Do Vue/Firebase como Zoom App (OAuth PKCE + deeplink), sem relação com agentes de IA, Rust ou qualquer componente do zylos. |
| 47 | [zoom/zoomapps-workshop-sample](https://github.com/zoom/zoomapps-workshop-sample) | descartar | Sample oficial de workshop Zoom Apps em Next.js/JS para OAuth PKCE e SDK do Zoom; não há Rust nem mecanismo útil de agentes, CLI, gateway ou ferramentas. |
| 48 | [charliegreenman/ghostty-dynamic-themes](https://github.com/charliegreenman/ghostty-dynamic-themes) | indisponível | repositório inexistente ou privado |
| 49 | [drew345/voicecoach](https://github.com/drew345/voicecoach) | indisponível | repositório inexistente ou privado |
| 50 | [hexgrad/kokoro-82m](https://github.com/hexgrad/kokoro-82m) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### remsky/kokoro-fastapi — garimpar

- Código: 436 arquivos, 52 KB; linguagens: py 52 arq., js 20 arq., sh 6 arq., ps1 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código entra no zylos (é Python/PyTorch); o valor é operacional: rodar o kokoro-fastapi como serviço TTS local e consumi-lo pelo gateway via ferramenta HTTP (28.7) ou como provedor de voz na F28A. Os routers compatíveis com OpenAI/ElevenLabs mostram o contrato de API que uma futura função de voz do zylos deveria seguir.
- Já no plano: 28.7 e 28A cobrem só o consumo HTTP genérico; nenhuma fase cobre TTS/voz em si (não)

✓ Servidor FastAPI que no startup inicializa o modelo TTS e os pacotes de voz com warmup, detectando CUDA/MPS/CPU — `api/src/main.py` · `lifespan`
✓ Todas as rotas de TTS (OpenAI compatível, ElevenLabs, Cartesia, realtime websocket, SSML) ficam atrás de dependência de chave de API — `api/src/main.py` · `require_api_key`
✓ Expõe endpoint de saúde simples usado por orquestração — `api/src/main.py` · `health_check`
✓ Middleware próprio de limite de tamanho de corpo aplicado ao app — `api/src/main.py` · `BodySizeLimitMiddleware`
✓ Web player em JavaScript puro com estados de player, seleção de vozes, visualizador de onda, read-along e clonagem/afinação de voz por gravação — `web/src/App.js` · `App`
✓ Testes e2e de navegador com Playwright servindo o player estático — `playwright.config.mjs` · `defineConfig`
✓ Scripts de inicialização para CPU/GPU/macOS (MPS) que baixam o modelo e sobem o uvicorn na porta 8880 — `start-cpu.sh` · `USE_GPU`

### advanced-chat/advanced-chat-components — descartar

- Código: 193 arquivos, 21 KB; linguagens: ts 66 arq., vue 28 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta ~29 componentes Vue de interface de chat (bolhas, rodapé, reações, upload de arquivo, player de áudio) via índice do pacote — `src/index.ts` · `AdvancedChat`
✓ Composables expostos cobrem autocomplete, seleção de mensagens, responder/editar, scroll infinito e busca local — lógica de UI de mensagens, não de agentes — `src/composables/index.ts` · `useAutocomplete`
✓ Localização tipada com dicionário JSON e negociação de locale apenas para 'en' — `src/localization/index.ts` · `negotiateLocale`
✓ Plugin Vue que injeta strings de localização via provide/inject com deep merge de overrides — `src/plugin/index.ts` · `AdvancedChatPlugin`
✓ Sistema de temas light/dark/auto com centenas de variáveis CSS e reação a prefers-color-scheme — `src/themes/index.ts` · `useThemeStyles`
✓ Formatação de texto com micromark/GFM, autolink, underline e marcação de menção de usuário para HTML — `src/utils/text-formatter/index.ts` · `formatText`
✓ Publica também como web component empacotado (build dedicado e spec própria) — `src/web-component.ts` · `web-component`
✓ Stack de verificação de UI via Storybook (stories por componente, scripts de captura/verificação), não mecanismo de execução de agentes — `.storybook/main.ts` · `StorybookConfig`

### altajvirani/autoqa — descartar

- Código: 40 arquivos, 19 KB; linguagens: py 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Chatbot de recuperação que responde perguntas de Python combinando TF-IDF e similaridade de cosseno sobre corpora de texto fixos — `BotAPI/bot.py` · `response`
✓ Corpora carregados de caminhos absolutos do disco do autor (D:\Downloads\...), sem empacotamento portável — `BotAPI/bot.py` · `raw`
✓ Regras de saudação e respostas fixas por correspondência literal de frases — `BotAPI/bot.py` · `greeting`
✓ Lemmatização e normalização de tokens com NLTK (WordNetLemmatizer, remoção de pontuação) — `BotAPI/bot.py` · `LemNormalize`
✓ Síntese de voz simples via pyttsx3 (inicializa, define taxa/volume e fala o texto) — `TextToSpeechAPI/TextToSpeech.py` · `playResponce`
✓ Interface de chat em Kivy/KivyMD com RecycleView, bolhas de mensagem e thread para a voz — `UI/HomeScreen/HomeScreen.py` · `AutoQA_AI`
✓ Ao não entender (similaridade zero), há recursão infinita potencial chamando a própria resposta — `BotAPI/bot.py` · `response`

### asimov-academy/kokoro-tts---guia-de-uso — descartar

- Código: 8 arquivos, 2 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Usa o pipeline Kokoro (KPipeline) para TTS em pt-br com o lang_code 'p' e a voz 'pf_dora' — `kokoro_basic.py` · `KPipeline`
✓ Gera áudio em blocos e concatena os chunks com numpy antes de salvar — `kokoro_basic.py` · `audio_chunks`
✓ Escreve o áudio final em WAV a 24000 Hz com soundfile — `kokoro_basic.py` · `sf.write`
✓ Script de 'streaming' que na verdade acumula todos os chunks antes de reproduzir via PyAudio, sem streaming real — `kokoro_stream.py` · `stream_kokoro_local`
✓ Reprodução de áudio local com PyAudio em paFloat32 mono 24 kHz — `kokoro_stream.py` · `pyaudio.PyAudio`
✗ Repositório é só guia de uso: 8 arquivos, 2 KB, sem testes, sem empacotamento além do pyproject/uv.lock e sem arquivo de licença — `README.md` · `README`

### aslp-lab/voicesculptor — descartar

- Código: 21 arquivos, 44 KB; linguagens: py 5 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.5: embeddings locais, índice vetorial, busca híbrida) já cobre o único mecanismo tangencial (RAG); áudio/voz não existe no plano e não cabe ao escopo

✓ Inferência TTS autoregressiva que gera tokens de fala e decodifica com XCodec2, dependente de CUDA e modelos locais — `infer.py` · `extract_speech_ids`
✓ Interface web Gradio de TTS instrutivo com ASR Paraformer, CosyVoice2 e workers de GPU em múltiplos processos — `gradio/webui.py` · `ParallelInferenceManager`
✓ Servidor FastAPI de busca RAG que consulta Milvus com embedding do SentenceTransformer — `rag/server.py` · `rag_search`
✓ Criação de coleção Milvus com índice vetorial e inserção em lote de embeddings de texto — `rag/create_database.py` · `AudioRAGMilvus`
✓ Cliente HTTP simples que só faz POST para o serviço de RAG — `rag/client.py` · `rag_infer`
✓ Pool de workers com fila de tarefas em multiprocessing para inferência em várias GPUs — `gradio/webui.py` · `worker_process`

### audiorective/audiorective — descartar

- Código: 1335 arquivos, 182 KB; linguagens: ts 481 arq., mjs 51 arq., tsx 34 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa servidor MCP stdio em Node que faz ponte WebSocket com uma página web para expor ferramentas da DAW — `packages/mcp/src/cli.ts` · `createMcpServer`
✓ Motor de grafo de áudio com detecção de arestas de retorno e compensação de latência por caminho mais longo (DFS + Kahn) — `packages/core/src/graph.ts` · `defineGraph`
✓ Normaliza e valida resultados de análise de áudio (onsets, beats, loudness) com gate de esquema e erros tipados — `packages/analysis/src/index.ts` · `normalizeAnalysis`
✓ Analisador que envia áudio como WAV via HTTP POST e valida a resposta JSON com versionamento do envelope — `packages/analysis/src/index.ts` · `httpAnalyzer`
✓ Workspace DAW completo sobre AudioContext com transport, sampler, mixer, automação e render offline — `packages/daw/src/runtime.ts` · `Workspace`
✓ Clock de transporte com fontes de tick (worker/interval/manual) e réguas lineares/cíclicas — `packages/clock/src/index.ts` · `Clock`
✓ Aplicação studio web (TypeScript) com editor, comentários, MIDI, waveforms e integração MCP na UI — `apps/studio/src/views/mcp/bridge.ts` · `bridge`

### bassgaming/customtts — descartar

- Código: 15 arquivos, 45 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Faz chamadas a API OpenAI-compatible de TTS no endpoint /audio/speech, com modelo kokoro por padrão — `background.js` · `fetchSentenceAudio`
✓ Reproduz áudio em streaming PCM com Web Audio API, contendo taxa de amostragem e canais fixados — `background.js` · `processPCMStream`
✓ Divide o texto em frases para converter em fala separadamente e enfileira o áudio — `background.js` · `splitTextIntoSentences`
✓ Gerencia fila de reprodução, com stop/pause/resume controlados por mensagens da extensão — `background.js` · `playNextAudio`
✓ Mostra chip flutuante 'Read selection' em páginas quando há texto selecionado, só no mobile — `content/selection-chip.js` · `createChip`
✓ Configurações persistidas em browser.storage.local com auto-save e validação de limites — `shared/settings.js` · `saveCurrentSettings`
✓ Notificações de erro convertidas em mensagens amigáveis por contexto (API_REQUEST, AUDIO_PLAYBACK) — `shared/notifications.js` · `getUserFriendlyError`
✓ Constantes de configuração: limiar de texto, formatos PCM e regex de separação de frases — `shared/config.js` · `CONFIG`

### bastibe/python-soundfile — descartar

- Código: 28 arquivos, 77 KB; linguagens: py 4 arq.; licença detectada: LICENSE: Copyright (c) 2013, Bastian Bechtold All rights reserved. (modelo: BSD 3-Clause (LICENSE: Copyright (c) 2013))
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper CFFI que carrega a libsndfile via dlopen com fallback entre lib empacotada, biblioteca do sistema e caminhos explícitos — `soundfile.py` · `_find_library`
✓ Leitura de arquivos de som como arrays NumPy, com leitura em blocos e por intervalo start/stop — `soundfile.py` · `read`
✓ Declaração da ABI C da libsndfile (sf_open, sf_read_float, sf_write_float, SF_VIRTUAL_IO etc.) — `soundfile_build.py` · `ffibuilder`
✓ Mapeamento de formatos e subtipos de áudio (WAV, FLAC, OGG, MP3, PCM_16, VORBIS etc.) em constantes numéricas — `soundfile.py` · `_formats`
✓ Objeto de arquivo de som com seek, leitura e escrita diretas — `soundfile.py` · `SoundFile`
✓ Build de wheels por plataforma e arquitetura via variáveis de ambiente — `build_wheels.py` · `cleanup`
✓ Empacotamento setuptools com wheel half-pure por SO/arquitetura — `setup.py` · `bdist_wheel_half_pure`

### beecho01/kokoro-tts — descartar

- Código: 77 arquivos, 48 KB; linguagens: py 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Integração Home Assistant que encaminha a plataforma TTS via config entry — `custom_components/kokoro_tts/__init__.py` · `async_setup_entry`
✓ Descoberta dinâmica de modelos e vozes nos endpoints /v1/models e /v1/audio/voices de um servidor Kokoro FastAPI — `custom_components/kokoro_tts/config_flow.py` · `_discover_models_and_personas`
✓ Entidade TTS que faz requisição POST ao endpoint /v1/audio/speech e trata resposta binária, JSON base64 ou download_url — `custom_components/kokoro_tts/tts.py` · `KokoroTTSEntity`
✓ Streaming por sentença: divide o buffer de texto em frases com regex e sintetiza cada uma separadamente — `custom_components/kokoro_tts/tts.py` · `split_sentences`
✓ Tabela de mapeamento de vozes para idioma/gênero, incluindo pt-BR (pf_dora, pm_alex, pm_santa) — `custom_components/kokoro_tts/const.py` · `PERSONA_MAPPINGS`
✓ Mapeia formatos que sobrevivem à concatenação de áudio em streaming (mp3, opus, pcm) e faz fallback para mp3 — `custom_components/kokoro_tts/const.py` · `STREAM_SAFE_FORMATS`
✓ Teste de conexão com servidor externo distinguindo erros de auth, SSL, timeout e conectividade — `custom_components/kokoro_tts/config_flow.py` · `_test_connection`

### bennykok/omg.dev — descartar

- Código: 1474 arquivos, 146 KB; linguagens: ts 504 arq., tsx 139 arq., sh 11 arq., cjs 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript/Bun, não Rust, e os mecanismos (ACP como cliente, MCP stdio, aprovação com grant, delegação a subagentes em worktree) já são cobertos pelo plano. A ideia de grant com teto por decisão e lista de argv fixa sem shell poderia inspirar o F15/F17, mas não como código reaproveitável.
- Já no plano: F15 (15.1-15.9, aprovação/grants), 27.2 e 27A (MCP stdio), 27.15-27.28 e 27.11 (ACP), 37.13 (subagentes com worktree), 34.3 (coordenação no mesmo repositório)

✓ Servidor MCP local via stdio e um segundo 'Computer MCP server' separado, expostos como comandos do CLI — `src/cli.ts` · `cmdMcp`
✓ Sessões ACP para múltiplos agentes (Cursor, Devin, Grok, DeepSeek etc.) como backends plugáveis — `src/agents/backends/cursor-acp-session.ts` · `cursor-acp-session`
✓ Sistema de grants com prazo, timeout ocioso, teto por decisão e aprovações 'in-grant'/'once-per-grant' executadas por lista de argv fixa sem shell — `src/devices/agent.ts` · `Grant`
✓ Runtime do dispositivo com long-poll para aprovações remotas de telefones (approvers), inscrição por QR e decisões verificadas localmente por chaves — `src/devices/runtime.ts` · `DeviceRuntime`
✓ Ações de agente que preparam worktree próprio, despacham sessão em tmux e o agente abre e faz merge do PR — `src/actions/index.ts` · `executeAction`
✓ Camada de conectores por membro com OAuth, hub e endpoint MCP host-agnostic — `packages/connectors/src/index.ts` · `configureConnectors`
✓ Camada de transporte autenticado com grants de curta vida, upload com progresso e WebSocket autenticado — `packages/client/src/index.ts` · `createSameOriginTransport`
✗ Delegação a múltiplos harnesses externos (Claude, Codex, Opencode, Copilot SDK) gerenciados num registry com sessão tmux — `src/agents/backends/managed-sdk-session.ts` · `spawnManagedAisdkSession`

### bigsk1/voice-chat-ai — descartar

- Código: 431 arquivos, 289 KB; linguagens: py 46 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um app de voz conversacional monolítico em Python, sem mecanismo de agentes, ferramentas ou gateway que o plano não já cubra melhor.
- Já no plano: não

✓ Servidor FastAPI com WebSocket para streaming de conversa por voz e dashboard HTML/Jinja2 — `app/main.py` · `lifespan`
✓ Gravação de microfone via PyAudio e transcrição com Faster Whisper local ou API OpenAI — `app/app_logic.py` · `record_audio_and_transcribe`
✓ TTS com múltiplos provedores (OpenAI, ElevenLabs, Kokoro, Spark-TTS local, xAI, Typecast, Speechify) escolhido por env — `app/app.py` · `process_and_play`
✓ TTS local opcional com Spark-TTS que detecta CUDA e cai para OpenAI se indisponível — `app/app.py` · `ensure_sparktts_available`
✓ Streaming de resposta do LLM com sanitização e truncamento antes do TTS — `app/app_logic.py` · `process_text`
✓ Streaming de logs do servidor para o dashboard via WebSocket com buffer circular — `app/log_stream.py` · `install_log_streaming`
✓ Extração de instruções de voz por personagem a partir do arquivo de prompt — `app/enhanced_logic.py` · `enhanced_text_to_speech`

### bytezbridge/gst-invoice-payment — descartar

- Código: 40 arquivos, 59 KB; linguagens: js 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com checkout, assinatura, verificação de assinatura Razorpay e webhook autenticado por HMAC — `server.js` · `verifyRazorpayWebhookSignature`
✓ Banco SQLite (better-sqlite3, WAL) com tabelas de pagamentos e licenças, contendo e-mail, telefone e GSTIN do cliente — `server.js` · `generateLicenseKey`
✓ Licenças freemium com cota de 5 faturas/mês, aviso e e-mail de desconto de 24 h — `server.js` · `LICENSE_FREE_QUOTA`
✓ Download do produto entregue por token HMAC-SHA256 com expiração (TTL de 7 dias) — `server.js` · `signDownloadToken`
✓ Templates de e-mail transacionais (Resend) de marketing para o freemium — `lib/email-templates.js` · `quotaHitEmail`
✓ Rate limiting diferenciado por endpoint (checkout, signup de licença, leitura) — `server.js` · `licenseSignupLimiter`
✓ Script de deploy one-shot para GitHub e Railway — `scripts/init-github-and-deploy.sh` · `init-github-and-deploy`

### chidiwilliams/buzz — descartar

- Código: 487 arquivos, 35 KB; linguagens: py 151 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com QCommandLineParser que resolve modelo (baixa via ModelDownloader se ausente) e enfileira tarefas de transcrição — `buzz/cli.py` · `_handle_add_command`
✓ Suporta diarização de falantes com dois algoritmos selecionáveis (msdd e sortformer) — `buzz/cli.py` · `CommandLineDiarizer`
✓ Recupera token da OpenAI do keyring do sistema quando não passado na linha de comando — `buzz/cli.py` · `get_password`
✓ Reinicializa o PortAudio para detectar dispositivos de áudio novos, protegido por WeakSet de streams ativos — `buzz/audio_devices.py` · `refresh_audio_devices`
✓ Hook de build que compila binários do whisper.cpp e calcula tag de plataforma pela versão de glibc dos ELF — `hatch_build.py` · `CustomBuildHook`
✓ Parchea o cabeçalho PT_GNU_STACK de ELF empacotados para limpar a flag de pilha executável — `appimage/clear-execstack.py` · `clear_execstack`
✓ Script de empacotamento AppImage com fallback extract-and-run quando FUSE não está disponível — `appimage/build-appimage.sh` · `APPIMAGE_EXTRACT_AND_RUN`
✓ Sistema de plugins Python com exemplos embutidos (ai_summary, export_docx, skip_already_transcribed) e diálogos de preferências na GUI — `buzz/plugins/loader.py` · `plugin`

### cjpais/handy — descartar

- Código: 491 arquivos, 22 KB; linguagens: tsx 152 arq., rs 83 arq., ts 71 arq., swift 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial; o padrão de supervisor de engine em processo separado (engine_supervisor) e o VAD local são os únicos trechos conceitualmente próximos, mas o plano já cobre supervisor/serviço no F20 e não há demanda de voz no índice.
- Já no plano: F20 (daemon/supervisor) cobre o único mecanismo tangencial; nada de áudio/voz no índice

✓ O app é uma interface de configurações/onboarding de ditado com detecção de plataforma e permissões de microfone, não um sistema de agentes — `src/App.tsx` · `checkOnboardingStatus`
✓ Pipeline de transcrição com jobs ao vivo e por chunks, orquestrado no processo Tauri (área de áudio/voz pura) — `src-tauri/src/managers/transcription/live.rs` · `live`
✓ Supervisor de engine em processo separado com protocolo e worker dedicado para rodar modelos de transcrição fora do processo principal — `src-tauri/src/engine_supervisor/supervisor.rs` · `supervisor`
✓ VAD local com Silero e earshot embutidos como recursos do app — `src-tauri/src/audio_toolkit/vad/silero.rs` · `silero`
✓ Fluxo de onboarding em React com telas de permissões, download de modelo e teste ao vivo — `src/components/onboarding/OnboardingFlow.tsx` · `OnboardingFlow`
✓ Loja de modelos com inicialização de eventos no front-end e seleção/migração de modelos aposentados — `src/main.tsx` · `useModelStore`
✓ Overlay de gravação é uma webview separada que sincroniza tema por eventos do Tauri — `src/overlay/main.tsx` · `RecordingOverlay`
✗ Pós-processamento do texto transcrito via LLM é feita por cliente HTTP próprio no Rust — `src-tauri/src/llm_client.rs` · `llm_client`

### debpalash/voicestudio — descartar

- Código: 4846 arquivos, 218 KB; linguagens: py 577 arq., ts 415 arq., tsx 374 arq., swift 128 arq., kt 115 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Backend FastAPI focado em voz: roteadores de TTS em stream, transcrição, dublagem e clone de voz — `backend/api/routers/tts_stream.py` · `routers`
✓ Proxy MCP stdio↔HTTP adaptado do voicebox, não um servidor MCP próprio de agentes — `backend/mcp_shim/__main__.py` · `_handle_request`
✓ Cliente de fala para terminais e hooks de agente; comandos nativos de ditado foram aposentados — `backend/speech_client/__main__.py` · `_transcribe`
✓ CLI em Python de 54 KB com árvore de comandos via registry e subcomandos de voz/modelos — `cli/voicestudio_cli/__main__.py` · `build_parser`
✓ CLI descobre e inicia o app desktop (Electron) em segundo plano para alcançar o backend local — `cli/voicestudio_cli/runtime.py` · `start_backend`
✓ Entrada do backend resolve dezenas de hacks de plataforma Windows (stdio, accept guard, cuDNN, safetensors) — `backend/main.py` · `arm_desktop_parent_watchdog`
✓ Pipeline Dagger local/CI espelhando o ci.yml com passos content-addressed — `.dagger/src/voicestudio/main.py` · `Voicestudio`

### eduardolat/kokoro-web — descartar

- Código: 83 arquivos, 23 KB; linguagens: ts 36 arq., svelte 14 arq., mjs 1 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um gerador de voz TTS completo em TypeScript/SvelteKit, e o zylos não tem fase de áudio/voz no índice. No máximo, se um dia houver saída falada dos canais, a API compatível com OpenAI (/api/v1/audio/speech) poderia ser um provedor externo de voz, sem reaproveitar código interno.
- Já no plano: não

✓ Gera o formato 3D [chunks,1,256] exigido pelo modelo Kokoro para inferência, baixando vozes do Hugging Face — `src/lib/shared/resources/index.ts` · `getShapedVoiceFile`
✓ Busca os arquivos .onnx do modelo por id de quantização a partir de URL fixa no Hugging Face — `src/lib/shared/resources/index.ts` · `getModel`
✓ Fonemiza texto com espeak-ng compilado em WASM, com fallback de carregamento por CDN no navegador, e normaliza pontuação CJK/latin antes — `src/lib/shared/phonemizer/index.ts` · `phonemize`
✓ Download do arquivo de voz .bin correspondente ao id escolhido — `src/lib/shared/resources/index.ts` · `getVoiceFile`
✓ Interface web com escolha de local de execução (navegador vs API compatível com OpenAI) e detecção de WebGPU para aceleração — `src/routes/+page.svelte` · `detectWebGPU`
✓ Chamada de geração de áudio a partir do perfil escolhido na página principal — `src/routes/+page.svelte` · `generate`
✓ Perfis de configuração (voz, velocidade, modelo) persistidos no localStorage do navegador, com salvar/duplicar/excluir — `src/routes/ProfileManager.svelte` · `saveProfile`
✓ Toasts via Notyf com instância singleton apenas como utilitário de UI — `src/lib/client/toaster/index.ts` · `getNotyf`

### feder-cr/dots — descartar

- Código: 93 arquivos, 109 KB; linguagens: py 23 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — domínio é candidatura de empregos em Python; o laço anti-loop e as razões de falha tipadas já têm equivalentes cobertos pelo plano (F14 rastro/evidência, 35.1 recibos, 32.3 juiz de objetivo).
- Já no plano: F14 (14.6, 14.7), 35.1, 32.3

✓ Agente LLM preenche formulários de emprego via MCP (browser-playwright), com ferramenta finish_form estruturada e razões de bloqueio tipadas (captcha, login, missing_info) — `src/aihawk/apply.py` · `FINISH_TOOL`
✓ Detecta laços do agente: ciclos de chamadas repetidas contadas por fingerprint e revisão do histórico por LLM com esquema de stuck/confidence — `src/aihawk/apply.py` · `LOOP_CHECK_SCHEMA`
✓ Busca lexical de vagas em DuckDB com plano de nós/arcs ponderados, raridade de termos e ranqueamento de títulos — `src/aihawk/database.py` · `search`
✓ Biblioteca local de dados em chunks/deltas parquet com sincronização incremental e merge de deltas — `src/aihawk/library.py` · `Library`
✓ Checagem de vagas fechadas por requisição HTTP simples com classificação por fornecedor antes de abrir o navegador — `src/aihawk/liveness.py` · `posting_is_closed`
✓ Configuração em aihawk.yaml com validação estrita de plano de filtros (nós, forms, arcs) — `src/aihawk/config.py` · `load_config`
✓ Log de erros com mascaramento de chaves e rotação por tamanho — `src/aihawk/errors.py` · `mask`
✓ Dúvida de propaganda: aponta para serviço de chaves com link de referral (OrcaRouter), dependência de API de terceiros — `src/aihawk/config.py` · `KEY_URL`

### guillaumekln/faster-whisper — descartar

- Código: 40 arquivos, 12 KB; linguagens: py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é inferência de ASR em Python, não mecanismo de agente, gateway, sandbox ou memória. No máximo serviria de referência se um dia o zylos quiser STT local como ferramenta, chamando um binário externo.
- Já no plano: não

✓ Exporta a API pública do pacote: WhisperModel, BatchedInferencePipeline e decode_audio — `faster_whisper/__init__.py` · `WhisperModel`
✓ setup.py empacota o projeto como 'faster-whisper' com licença MIT e requirements.txt — `setup.py` · `get_project_version`
✓ Pipeline de inferência em lote usado em benchmark de WER sobre dataset de YouTube — `benchmark/evaluate_yt_commons.py` · `url_to_audio`
✓ Benchmark de memória mede uso máximo de RAM e de GPU durante a inferência — `benchmark/memory_benchmark.py` · `measure_memory`
✓ Benchmark de velocidade repete a inferência com timeit e reporta o tempo mínimo — `benchmark/speed_benchmark.py` · `measure_speed`
✓ Thread utilitária que roda a função de medição em paralelo à inferência — `benchmark/utils.py` · `MyThread`
✗ Exemplo mínimo de inferência em contêiner Docker transcrevendo jfk.flac com timestamps por palavra — `docker/infer.py` · `inference`

### guoxiaowen/wechat-audio-toolkit — descartar

- Código: 19 arquivos, 32 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI dispatcher com subcomandos check/preprocess/transcribe/preview/finalize que orquestra transcrição assíncrona — `skills/audio-to-transcript/scripts/run.py` · `cmd_transcribe`
✓ Envia áudio para o serviço paraformer-v2 do DashScope com diarização e faz polling do resultado — `lib/transcribe.py` · `poll`
✓ Faz upload do wav para Alibaba OSS, gera URL assinada e apaga depois — `lib/oss_upload.py` · `OSSClient`
✓ Converte qualquer áudio para wav mono 16kHz via ffmpeg e mede duração com ffprobe — `lib/preprocess.py` · `to_16k_mono_wav`
✓ Transforma o JSON do paraformer-v2 em transcrição com tags SPEAKER_XX e mescla falas adjacentes — `lib/format_transcript.py` · `to_labeled_text`
✓ Cada execução cria diretório isolado com timestamp e grava manifest.json — `skills/audio-to-wechat-md/scripts/run.py` · `_new_run_dir`
✓ Instalação via script bash com Homebrew, ffmpeg, uv e plugin do Claude Code — `install.sh` · `INSTALL_DIR`

### komi-store/komi-store — descartar

- Código: 1789 arquivos, 42 KB; linguagens: kt 1245 arq., py 4 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente KMP de releases do GitHub com varredura de cache Gradle e hash SHA512 para gerar fontes offline do Flatpak — `packaging/flatpak/generate-all-sources.py` · `scan_gradle_cache`
✓ Script de empacotamento Linux que contorna o launcher nativo do jpackage lendo o .cfg e invocando a JVM direto — `packaging/linux/github-store-launcher.sh` · `expand`
✓ App Compose com navegação, deep links e diálogos de rate limit/sessão expirada — `composeApp/src/commonMain/kotlin/zed/rainxch/githubstore/Main.kt` · `App`
✓ Instalação de APK no Android via Shizuku/Dhizuku com classificador de instalador externo — `core/data/src/androidMain/kotlin/zed/rainxch/core/data/services/installer/SilentInstallerDispatcher.kt` · `SilentInstallerDispatcher`
✓ Banco local Room com esquemas versionados e DAOs de favoritos/histórico de atualizações — `core/data/src/commonMain/kotlin/zed/rainxch/core/data/local/db/AppDatabase.kt` · `AppDatabase`
✓ Scripts de convenção Gradle stubados para build Flatpak sem SDK Android — `packaging/flatpak/disable-android-for-flatpak.sh` · `remove_block`
✓ Downloads multi-fonte com retomada parcial e throttle de progresso — `core/data/src/commonMain/kotlin/zed/rainxch/core/data/download/MultiSourceDownloaderImpl.kt` · `MultiSourceDownloaderImpl`
✗ Fixture de replay offline que coleta releases de reais projetos Android para casar nomes de assets — `tools/asset-replay/collect_corpus.py` · `collect_corpus.py`

### lfnovo/open-notebook — descartar

- Código: 695 arquivos, 240 KB; linguagens: tsx 129 arq., ts 95 arq., py 85 arq., sh 5 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (áudio/voz não é meta do zylos; RAG/memória já cobertos por F22/35.8, credenciais por 16.5/16.6, i18n por 23.8)

✓ API FastAPI com middleware de autenticação por senha e política CORS same-host quando não há senha configurada — `api/main.py` · `_uses_same_host_cors`
✓ Espera o banco ficar alcançável com retry exponencial e roda migrações no startup — `api/main.py` · `_wait_for_database`
✓ Cabeçalhos CORS construídos manualmente para respostas de erro, espelhando o comportamento do CORSMiddleware — `api/main.py` · `_cors_headers`
✓ Roteadores de domínio (chat, embeddings, podcasts, transformações) registrados no app FastAPI — `api/main.py` · `lifespan`
✓ Sistema de i18n do frontend com 14 línguas tipadas, incluindo pt-BR — `frontend/src/lib/locales/index.ts` · `resources`
✓ Barrel de componentes de configuração de modelos e credenciais (troca de modelo de embedding, teste de modelo, descoberta de modelos) — `frontend/src/components/settings/index.ts` · `EmbeddingModelChangeDialog`

### mackron/miniaudio — descartar

- Código: 198 arquivos, 8622 KB; linguagens: c 20 arq., h 15 arq.; licença detectada: LICENSE: This software is available as a choice of the following licenses. Choose whichever you prefer. (modelo: Domínio público ou MIT-0 (escolha do usuário), conforme LICENSE e cabeçalhos)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de playback e captura de áudio multiplataforma em C single-header, com conversão de formatos PCM — `extras/miniaudio_split/miniaudio.h` · `MA_VERSION_STRING`
✓ Decodificador Opus implementado como data source plugável via vtable — `extras/miniaudio_libopus.h` · `ma_libopus_init`
✓ Decodificador Vorbis com callbacks de read/seek/tell e interleaving de frames — `extras/miniaudio_libvorbis.h` · `ma_libvorbis_read_pcm_frames`
✓ Decoder Ogg Vorbis público embutido de terceiros (stb) dentro do repositório — `extras/stb_vorbis.c` · `stb_vorbis_open_memory`
✓ Biblioteca de sistema de arquivos separada com montagem de diretórios e suporte a arquivos ZIP/PAK — `external/fs/fs.h` · `fs_mount`
✓ Nós de efeito de áudio (reverb, vocoder, separação de canais) para grafo de áudio — `extras/nodes/ma_vocoder_node/ma_vocoder_node.c` · `ma_vocoder_node`
✓ Exemplos de uso cobrindo playback, duplex, espacialização e engine — `examples/simple_playback.c` · `main`

### openbmb/voxcpm — descartar

- Código: 82 arquivos, 167 KB; linguagens: py 46 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de TTS com classe principal que expõe generate/generate_streaming para síntese de fala com clonagem de voz via prompt_wav_path e reference_wav_path — `src/voxcpm/core.py` · `VoxCPM`
✓ CLI de voz com comandos design, clone e batch que grava wav com soundfile — `src/voxcpm/cli.py` · `cmd_batch`
✓ Modelo de TTS tokenizer-free com MiniCPM4 como LM e DiT local de flow-matching — `src/voxcpm/model/voxcpm.py` · `VoxCPMModel`
✓ Aplicação de LoRA configurável sobre LM, DiT e camadas de projeção — `src/voxcpm/model/voxcpm.py` · `LoRAConfig`
✓ Denoise de áudio via pipeline do ModelScope (ZipEnhancer) com normalização de loudness por torchaudio — `src/voxcpm/zipenhancer.py` · `ZipEnhancer`
✓ Wrapper de tokenizer que divide tokens chineses de múltiplos caracteres em caracteres únicos — `src/voxcpm/model/utils.py` · `mask_multichar_chinese_tokens`
✓ WebUI de demonstração em Gradio com transcrição do áudio de referência via ASR (SenseVoice) — `app.py` · `VoxCPMDemo`

### outfitio/outfit-fonts — descartar

- Código: 45 arquivos, 6 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: OFL 1.1 (OFL.txt), sem LICENSE dedicado)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de geração de imagem promocional da fonte usando drawbot_skia e fontTools, não relacionado a áudio/voz — `documentation/image1.py` · `remap`
✓ Script de inicialização que reescreve URLs do README para o repositório clonado, parte do template de fontes do Google Fonts — `scripts/first-run.py` · `lose`
✓ Workflow de CI apenas para build da fonte — `.github/workflows/build.yaml` · `build`
✓ Fonte sob SIL Open Font License 1.1 — `OFL.txt` · `OFL`
✓ Não há código Rust nem qualquer mecanismo de software reutilizável no repositório — `sources/config.yaml` · `familyName`
✗ O conteúdo principal são arquivos binários de fonte em três formatos (OTF, TTF, WOFF2) e fontes variáveis — `fonts/ttf/Outfit-Regular.ttf` · `Outfit-Regular`
✗ Parser YAML mínimo para extrair nome da família e fontes de sources/config.yaml — `scripts/read-config.py` · `read-config`

### p0n1/epub_to_audiobook — descartar

- Código: 54 arquivos, 28 KB; linguagens: py 25 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que converte EPUB em audiolivro escolhendo provedor TTS (azure, openai, edge, piper) com modo de pré-visualização e estimativa de custo — `main.py` · `handle_args`
✓ Parser de EPUB com ebooklib/BeautifulSoup que extrai capítulos, títulos e aplica limpeza de texto por regex — `audiobook_generator/book_parsers/epub_book_parser.py` · `EpubBookParser`
✓ Orquestrador que processa capítulos em paralelo com multiprocessing.Pool e registra capítulos que falharam — `audiobook_generator/core/audiobook_generator.py` · `AudiobookGenerator`
✓ Interface base de provedores TTS com fábrica por nome de provedor — `audiobook_generator/tts_providers/base_tts_provider.py` · `get_tts_provider`
✓ Interface base de parsers de livro com fábrica que hoje só suporta EPUB — `audiobook_generator/book_parsers/base_book_parser.py` · `BaseBookParser`
✓ WebUI hospedada em host/porta para acionar o conversor — `audiobook_generator/ui/web_ui.py` · `host_ui`
✓ Configuração que espelha argumentos de CLI (idioma, voz, workers, opções por provedor) — `audiobook_generator/config/general_config.py` · `GeneralConfig`

### pipecat-ai/pipecat-esp32 — descartar

- Código: 51 arquivos, 20 KB; linguagens: cpp 22 arq., h 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada do firmware inicializa flash NVS, event loop, áudio, Wi-Fi e WebRTC e roda um laço com vTaskDelay — `esp32-m5stack-atoms3r/src/main.cpp` · `app_main`
✓ Callbacks RTVI de fala do bot e texto de TTS chegam por struct de ponteiros de função — `esp32-m5stack-atoms3r/src/main.h` · `rtvi_callbacks_t`
✓ Captura/reprodução de áudio via codec ES8311 em I2S a 16 kHz com configuração de GPIOs e ganho — `esp32-m5stack-atoms3r/src/media.cpp` · `configure_es8311`
✓ Codificação Opus (VOIP, 30 kbps) do microfone e envio pelo peer connection WebRTC — `esp32-m5stack-atoms3r/src/media.cpp` · `pipecat_send_audio`
✓ Decodificação Opus com buffer anel do FreeRTOS e detecção de silêncio para alternar captura/reprodução — `esp32-m5stack-atoms3r/src/media.cpp` · `pipecat_audio_decode`
✓ Troca de oferta/answer SDP por HTTP POST (small webrtc) com cJSON e reinício do dispositivo em erro — `esp32-m5stack-atoms3r/src/http.cpp` · `pipecat_http_request`
✓ Três variantes de hardware (M5Stack AtomS3R, CoreS3, S3-Box-3) compartilham o mesmo conjunto de fontes com pequenas diferenças de display — `esp32-s3-box-3/src/main.cpp` · `pipecat_init_screen`

### pipecat-ai/pipecat-ui — descartar

- Código: 341 arquivos, 32 KB; linguagens: tsx 86 arq., ts 15 arq., mjs 5 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Componente Graph é um wrapper do React Flow com empacotamento de grupos em grade e animação de reorganização, sem ligação com agentes ou LLM — `packages/registry/src/components/graph/graph.tsx` · `arrangeGroups`
✓ Componente Graph expõe props de grade/tons/empacotamento e usa o hook useReactFlow do @xyflow/react — `packages/registry/src/components/graph/graph.tsx` · `Graph`
✓ Validador do registry em Node verifica fechamento de dependências, caminhos seguros, existência de docs MDX e testes para cada item — `packages/registry/scripts/validate.mjs` · `validateRegistry`
✓ Build do registry gera artefatos JSON via CLI shadcn e confere artefato contra o manifesto — `packages/registry/scripts/build.mjs` · `validateArtifacts`
✓ Teste de instalação sobe servidor HTTP local e instala componentes com o CLI shadcn em apps temporários, rodando tsc e vite build — `packages/registry/scripts/install-test.mjs` · `satisfiesRange`
✓ Parser de dependências aceita apenas versões explícitas com range testado no workspace — `packages/registry/scripts/validate.mjs` · `parseDependency`
✓ Storybook configurado para carregar histórias do registry, confirmando que o foco do repo é biblioteca de UI — `apps/storybook/.storybook/main.ts` · `StorybookConfig`

### prakharsr/audiobook-creator — descartar

- Código: 40 arquivos, 169 KB; linguagens: py 16 arq.; licença detectada: GPL (modelo: GPL-3.0 (copyleft incompatível com uso direto no zylos))
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline em 4 etapas: extrair texto, identificar personagens, adicionar tags de emoção e gerar audiobook, exposto em UI Gradio sobre FastAPI — `app.py` · `generate_audiobook_wrapper`
✓ Extração de texto de ebooks via textract ou ebook-convert do Calibre com comando validado por allowlist — `book_to_txt.py` · `extract_text_from_book_using_calibre`
✓ Identificação de personagens por LLM local (LM Studio) em duas passadas, gerando JSONL com falante por linha — `identify_characters_and_output_book_to_jsonl.py` · `identify_characters_and_output_book_to_jsonl`
✓ Geração de áudio via API compatível com OpenAI (TTS_BASE_URL/TTS_MODEL), com capítulos detectados por expressão regular — `generate_audiobook.py` · `check_if_chapter_heading`
✓ Montagem de M4B e manipulação de áudio com ffmpeg/ffprobe executados por função centralizada segura — `utils/audiobook_utils.py` · `merge_chapters_to_m4b`
✓ Adição de tags de emoção por LLM em chunks, com contagem de tokens via tiktoken e correção de tags órfãs — `utils/add_emotion_tags_to_text.py` · `process_emotion_tags_for_jsonl_data`
✓ Mapeamento de vozes por pontuação de gênero do personagem, separando narrador e diálogo — `utils/voice_mapping.py` · `get_voice_for_character_score`
✓ Wrapper seguro de execução de comandos shell com allowlist e validação de caminho — `utils/run_shell_commands.py` · `run_shell_command_secure`

### rahulsamant37/ai-voice-coach — descartar

- Código: 70 arquivos, 14 KB; linguagens: jsx 27 arq., js 10 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Geração de usuário no login via mutation do Convex, sem lógica de agente ou voz — `app/AuthProvider.jsx` · `AuthProvider`
✓ Backend é apenas o cliente gerado pelo Convex (queryGeneric, mutationGeneric, actionGeneric), sem código próprio de servidor — `convex/_generated/server.js` · `actionGeneric`
✓ Página inicial é landing page estática com cartões de recursos e botões de navegação — `app/page.js` · `LandingPage`
✓ Provider apenas configura ConvexReactClient com a URL pública, nada de gateway de modelos — `app/provider.jsx` · `ConvexReactClient`
✓ Layout raiz só monta StackProvider/StackTheme e um Toaster — `app/layout.js` · `RootLayout`
✓ Painel do app é só header com logo e UserButton do Stack Auth — `app/(main)/_components/AppHeader.jsx` · `AppHeader`

### ranjeetds/articul — descartar

- Código: 87 arquivos, 47 KB; linguagens: tsx 36 arq., ts 33 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App Next.js de coaching por voz com tela de prática e sessão usando personas de voz do ElevenLabs e avaliação via Claude — `src/app/page.tsx` · `LandingPage`
✓ Tipos do domínio são sessões de fala com pontuação em 5 dimensões (clareza, estrutura etc.) e XP/gamificação — `src/types/index.ts` · `SessionScores`
✓ Rotas de API para voz, pontuação e follow-up de sessão, tudo acoplado a serviços externos (Firecrawl, ElevenLabs) — `src/app/api/voice/speak/route.ts` · `route`
✓ Autenticação e persistência via Supabase com middleware de proteção de rotas — `src/middleware.ts` · `middleware`
✓ Cliente Supabase no servidor lendo cookies do Next — `src/lib/supabase/server.ts` · `createClient`
✓ Hook de gravação de voz no navegador para transcrição da sessão — `src/lib/hooks/useVoiceRecorder.ts` · `useVoiceRecorder`
✓ Cliente Firecrawl para buscar contexto de empresas/vagas como insumo das perguntas — `src/lib/firecrawl/client.ts` · `client`

### remsky/inno-kokoro — descartar

- Código: 29 arquivos, 47 KB; linguagens: py 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com pesos no Hub sob licenças próprias: CC BY 4.0 e CC BY-SA 3.0 no teacher))
- Serve ao zylos: nada
- Já no plano: não

✓ Codifica um speaker encoder ResNet34 destilado que imita embeddings do UniSpeech-SAT-sv, com fbank kaldi vendado em torch puro — `inno_kokoro/encoder.py` · `SpeakerEncoder`
✓ Gera um voice pack do Kokoro a partir de um clipe de referência, misturando linhas de packs estoque via mínimos quadrados não negativos (nnls) — `inno_kokoro/enroll.py` · `blend_weights`
✓ Implementa rastreador de pitch por autocorrelação com Viterbi, portando o algoritmo de Boersma/Praat em NumPy sem torch — `inno_kokoro/pitch.py` · `track_f0`
✓ Mede prosódia (F0 em semitons, taxa de fala, tilt espectral, F0 cepstral) usada no enrolamento — `inno_kokoro/prosody.py` · `stats`
✓ Front end NumPy kaldi fbank 80 mels, 25/10 ms, input do grafo ONNX, validado contra o torch em teste — `inno_kokoro/fbank.py` · `mel_banks`
✓ Exporta encoder e style head para ONNX e confere paridade numérica contra torch no onnxruntime — `tools/export_onnx.py` · `Graph`
✓ Sweep de paridade torch vs onnxruntime sobre diretórios de áudio, comparando embeddings e packs completos — `tools/parity_sweep.py` · `diff`
✓ Baixa pesos do Hugging Face Hub com pin de sha256 e verificação de integridade — `inno_kokoro/enroll.py` · `fetch_weights`

### richardr1126/openreader — descartar

- Código: 2426 arquivos, 102 KB; linguagens: ts 582 arq., tsx 196 arq., mjs 37 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: supervisor/serviço do sistema é F20 (20.1-20.7), servidor MCP completo é 27.1-27.6, shutdown limpo é 18.7, e SQLite/Postgres com migrações versionadas é 18.1-18.3

✓ Bootstrap que orquestra subprocessos (app, worker, NATS, SeaweedFS) com shutdown gracioso por SIGINT/SIGTERM e encerramento via IPC disconnect para o shell desktop no Windows — `packages/bootstrap/src/cli.mjs` · `terminateChild`
✓ Camada de banco com driver carregado lazily por require(), alternando Postgres (drizzle-orm/node-postgres) e SQLite (better-sqlite3 com WAL e busy_timeout), mais proxy que só abre a conexão no primeiro acesso — `packages/database/src/index.ts` · `getDrizzleDB`
✓ Worker de computação Fastify que consome jobs via NATS JetStream (TTS Kokoro, Whisper, layout de PDF), com política de limites de concorrência buscada e atualizada por timer — `packages/compute-worker/src/api/app.ts` · `createComputeWorkerApp`
✓ Infra de inferência local que baixa e garante modelos ONNX (Whisper tiny, modelo de layout de PDF) e roda alinhamento áudio-texto — `packages/compute-worker/src/inference/runtime.ts` · `ensureComputeModels`
✓ Servidor MCP com autenticação OAuth e scopes por principal, expondo comandos de biblioteca, pastas, busca em documentos e audiobooks como ferramentas — `src/lib/server/mcp/server.ts` · `mcpAuthInfo`
✓ Mini-framework declarativo de CLI para ferramentas MCP: comandos definidos com args/flags tipados, parser estilo shell, help e metadados `_meta.cli` para o cliente — `src/lib/server/mcp/cli.ts` · `commandsFor`
✓ Broker de credenciais TTS interno exposto como rota de API do worker (`/api/internal/compute/tts-credentials`), com segredo de playback exigido no boot — `packages/compute-worker/src/api/app.ts` · `getTtsCredentialBrokerConfig`
✓ Desligamento do worker controlado por flag `stopping` com contagem de trabalho em voo (HTTP, SSE, jobs) e reconciliação de operações JetStream — `packages/compute-worker/src/api/app.ts` · `createOperationReconciler`

### roryeckel/wyoming_openai — descartar

- Código: 116 arquivos, 269 KB; linguagens: py 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Wyoming que expõe STT/TTS de backends compatíveis com OpenAI, registrando programas ASR e vozes TTS no protocolo Wyoming — `src/wyoming_openai/compatibility.py` · `create_asr_programs`
✓ Handler de eventos Wyoming que transcreve e sintetiza áudio, com estado por síntese e por fluxo de áudio — `src/wyoming_openai/handler.py` · `OpenAIEventHandler`
✓ Limite de concorrência por semáforo asyncio para requisições STT/TTS em voo — `src/wyoming_openai/concurrency.py` · `ConcurrencyLimit`
✓ Transformador incremental que projeta SSML leniente em texto plano seguro para o backend — `src/wyoming_openai/utilities.py` · `SsmlTextTransformer`
✓ Parser e enquadramento de WAV/PCM, com detecção de áudio estranho como MP3 e ADTS AAC — `src/wyoming_openai/wav.py` · `WavFramer`
✓ Logging com censura de credenciais em mensagens e tracebacks — `src/wyoming_openai/__main__.py` · `_CredentialFreeFormatter`
✗ Testes E2E contra Home Assistant com cenários roteirizados e fixtures de áudio — `tests/ha_e2e/test_ha_scripted.py` · `test_ha_scripted`

### rustaudio/ogg — descartar

- Código: 15 arquivos, 76 KB; linguagens: rs 5 arq.; licença detectada: LICENSE: NOTE: The full list of contributors can be obtained by looking (modelo: Licença customizada restritiva nos termos do LICENSE (redistribuição apenas conforme o arquivo LICENSE; não é OSS padrão claro))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa decodificador/encoder do contêiner Ogg com PacketReader e PacketWriter públicos — `src/lib.rs` · `PacketReader`
✓ CRC32 específico do vorbis com tabela de lookup gerada em tempo de compilação (const fn) — `src/crc.rs` · `vorbis_crc32_update`
✓ Parser de páginas Ogg de baixo nível com verificação opcional de checksum e opção para fuzzing — `src/reading.rs` · `PageParsingOptions`
✓ Escrita de páginas com lacing de segmentos, controle de pacotes que transbordam entre páginas e fim de stream lógico — `src/writing.rs` · `PacketWriteEndInfo`
✓ Testes de leitura/escrita/seek em granule position com pacotes de até 270.000 bytes e recaptura após ruído — `src/test.rs` · `test_seeking_continued`
✓ Proíbe unsafe (#![forbid(unsafe_code)]) e expõe exemplos de dump, info de formato e repack — `src/lib.rs` · `Packet`
✗ Leitura assíncrona testada em teste de integração dedicado — `tests/async_read.rs` · `async_read`

### sagebind/castaway — descartar

- Código: 14 arquivos, 33 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É uma micro-crate de utilidade de tipagem (downcasting em contexto genérico), sem mecanismo ligado a agentes, gateway, execução, memória ou interoperabilidade; no máximo seria dependência de conveniência, não fonte de ideias ou código.
- Já no plano: não

✓ Expõe as macros cast! e match_type! para resolver tipos genéricos a tipos concretos via especialização por autoderef em Rust estável, sem gerar código em build release — `src/lib.rs` · `cast`
✓ Usa uma cadeia de traits TryCast* escolhida pela resolução de métodos (truque autoderef com CastToken e PhantomData) — `src/internal.rs` · `CastToken`
✓ Define o trait unsafe LifetimeFree para permitir casts de tipos não-'static sem parâmetros de lifetime, com impls para primitivas, Option, Result, slices, tuplas e tipos de alloc — `src/lifetime_free.rs` · `LifetimeFree`
✓ Compara tipos por TypeId, layout e type_name, e obtém TypeId sem bound 'static via transmute de um trait fantasma NonStaticAny — `src/utils.rs` · `type_eq_non_static`
✓ Faz transmute unchecked com assert de tamanho por causa de um bug conhecido do LLVM (rust-lang/rust#127286) — `src/utils.rs` · `transmute_unchecked`
✓ Funciona em no_std com features opt-in std e alloc, documentado no cabeçalho da crate — `src/lib.rs` · `match_type`

### sfortis/openai_tts — descartar

- Código: 67 arquivos, 65 KB; linguagens: py 31 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada diretamente: é código Python preso ao Home Assistant para falar texto em alto-falantes. No máximo, as ideias de sonda de validação de chave (400/422 como aceitação) e health tracker com janela de retry poderiam inspirar notas, mas o plano já cobreprovedores e saúde via F28 e 18.8.
- Já no plano: não

✓ Integração custom de Home Assistant que configura entradas, subentradas de perfil e migração de esquema (v1→v2.1) — `custom_components/openai_tts/__init__.py` · `async_migrate_entry`
✓ Divide alvos de anúncio em rotas por plataforma (Music Assistant, Sonos, gerenciado) com volume em `extra` — `custom_components/openai_tts/announce_routes.py` · `plan_routes`
✓ Rastreador de saúde da API com estados discretos (auth/quota/rate limit) e janela de retry de 600s — `custom_components/openai_tts/api_health.py` · `OpenAITTSHealthTracker`
✓ Validação de chave de API por sonda de requisição de fala com texto vazio (400/422 = chave aceita, nada é faturado) — `custom_components/openai_tts/api_validation.py` · `async_validate_api_key`
✓ Cadeia ffmpeg de normalização de loudness medida (acompressor + dynaudnorm) e limitador com oversampling — `custom_components/openai_tts/audio_filters.py` · `build_audio_filter`
✓ Cache de duração de áudio por hash da mensagem com sentinela de falha e evição LRU por entidade — `custom_components/openai_tts/cache.py` · `MessageDurationCache`
✓ Parsers tolerantes de catálogo de vozes de backends OpenAI-compatíveis (Mistral, Kokoro-FastAPI, OpenRouter) — `custom_components/openai_tts/catalogue_parsers.py` · `voice_options_from_payload`

### steipete/brabble — descartar

- Código: 66 arquivos, 35 KB; linguagens: go 32 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não tem entrada por voz no plano e o que existe de análogo (daemon F20, serviços do sistema 20.2/20.3, encerramento limpo 18.7, doctor 17.8) já está coberto com designs próprios em Rust.
- Já no plano: não

✓ Daemon que captura áudio do microfone, aplica VAD webrtc e transcreve localmente com whisper.cpp via bindings Go — `internal/asr/live_whisper.go` · `whisperRecognizer`
✓ Interface de reconhecimento com segmentos parciais/finais e confiança — `internal/asr/asr.go` · `Recognizer`
✓ Servidor do daemon com socket de controle Unix, fila de hooks, métricas Prometheus, watchdog e encerramento por sinal — `internal/run/server.go` · `Serve`
✓ Detecção de wake word com aliases, remoção da palavra do texto e seleção de hook por token — `internal/run/server.go` · `wakeMatches`
✓ Hooks configuráveis por wake word com cooldown, fila, timeout e RedactPII — `internal/config/hooktypes.go` · `HookConfig`
✓ Configuração TOML com padrões, sobrescrita por variáveis de ambiente e caminhos de estado (pid, socket, transcript) — `internal/config/config.go` · `Load`
✗ Instalação como serviço do sistema em launchd e systemd — `internal/service/launchd.go` · `launchd.go (arquivo dedicado ao launchd)`

### swivid/f5-tts — descartar

- Código: 97 arquivos, 45 KB; linguagens: py 47 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um projeto Python de TTS, não um componente Rust de agentes. No máximo, como provedor externo opcional de voz via HTTP/socket para um futuro canal de áudio, mas nada disso está no plano.
- Já no plano: não

✓ API de inferência TTS com classe de alto nível que carrega modelo, vocoder e faz infer com clonagem de voz por áudio de referência — `src/f5_tts/api.py` · `F5TTS`
✓ Resolução de dispositivo (CUDA/NPU/XPU/MPS/CPU) compartilhada pelos pontos de entrada — `src/f5_tts/device_utils.py` · `get_default_device`
✓ Servidor TCP que faz streaming de áudio em chunks com escrita assíncrona em arquivo por thread — `src/f5_tts/socket_server.py` · `TTSStreamingProcessor`
✓ Cliente de socket que reproduz o stream de áudio recebido via PyAudio — `src/f5_tts/socket_client.py` · `listen_to_F5TTS`
✓ Pipeline de inferência em lote com avaliação (WER, sim, UTMOS) sobre LibriSpeech e Seed-TTS — `src/f5_tts/eval/eval_infer_batch.py` · `CFM`
✓ Modelo de verificação de similaridade de falante (ECAPA-TDNN) usado só para avaliação — `src/f5_tts/eval/ecapa_tdnn.py` · `ECAPA_TDNN`
✓ Deploy com TensorRT-LLM/Triton (conversão de checkpoint, vocoder ONNX, benchmark) — `src/f5_tts/runtime/triton_trtllm/run.sh` · `convert_checkpoint`

### tanvi-15/voicecoach — descartar

- Código: 23 arquivos, 45 KB; linguagens: py 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de análise de fala que encadeia ASR, prosódia, VAD e rubrica e exporta relatório JSON — `main.py` · `run`
✓ Interface Streamlit que sobe áudio, roda o pipeline e mostra métricas e rubrica (1–5) por categoria — `app.py` · `run_pipeline`
✓ Transcrição com faster-whisper extraindo timestamps por palavra — `asr_whisper.py` · `ASR`
✓ Feedback de coaching via Ollama local (endpoint /api/generate) montando prompt com métricas e rubrica — `coach_ollama.py` · `Coach`
✓ Cálculo de índices compostos (claridade, variabilidade de tom, ritmo) com pesos fixos — `metrics.py` · `Metrics`
✓ Prosódia via parselmouth/Praat: jitter, shimmer, HNR, CPPs e análise de contorno final de pitch — `prosody_praat.py` · `PraatProsody`
✓ Coerência entre sentenças via embeddings sentence-transformers e similaridade de cosseno — `nlp_features.py` · `NLPFeatures`
✓ Extração de RMS, tempo e centroide espectral com librosa — `prosody_librosa.py` · `LibrosaProsody`

### vercel/next.js — descartar

- Código: 35807 arquivos, 228 KB; linguagens: ts 1603 arq., js 1326 arq., rs 1014 arq., tsx 716 arq., mjs 111 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de scaffolding de aplicações web com prompts, preferências salvas e flags para agentes; nada de áudio/voz — `packages/create-next-app/index.ts` · `validateNpmName`
✓ Plugin webpack/turbopack de MDX para páginas web; nada relacionado a voz — `packages/next-mdx/index.js` · `mdxRsOptions`
✓ Ponte de bundler que alterna entre Rspack e Turbopack via variáveis de ambiente; infra de build web, não de agentes — `packages/next-rspack/index.js` · `withRspack`
✓ Carregamento de arquivos .env para o servidor do Next.js; utilidade de configuração genérica — `packages/next-env/index.ts` · `loadEnvConfig`
✓ Motor incremental em Rust do Turbopack que monta o grafo de módulos e rotas do App Router (RSC/SSR/edge) — `crates/next-api/src/app.rs` · `AppProject`
✓ Configurador de webpack que injeta o BundleAnalyzerPlugin para relatórios de bundle — `packages/next-bundle-analyzer/index.js` · `BundleAnalyzerPlugin`

### wqyjh/go-cosyvoice — descartar

- Código: 25 arquivos, 14 KB; linguagens: go 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente cria o WebSocket do DashScope com cabeçalho de API key e opções de dialer, logger e ping — `client.go` · `AsyncSynthesizer`
✓ Sintetizador assíncrono roda uma tarefa TTS e expõe canal de resultados com SendText e FinishTask — `async_call.go` · `RunTask`
✓ Conexão WebSocket demultiplexa eventos do protocolo (task-started, result-generated, task-finished, task-failed) e mantém ping periódico — `conn.go` · `handleEvent`
✓ Camada síncrona apenas empacota a assíncrona: roda tarefa, envia texto e encerra — `sync_call.go` · `Call`
✓ Tipos descrevem o protocolo proprietary do DashScope: formatos pcm/wav/mp3, sample rates, 20 vozes e geradores dos comandos run-task/continue-task/finish-task — `types.go` · `generateRunTaskCmd`
✓ Configuração fixa aponta para o endpoint wss://dashscope.aliyuncs.com da Alibaba Cloud — `config.go` · `DefaultConfig`

### zoom/zoomapps-advancedsample-react — descartar

- Código: 81 arquivos, 14 KB; linguagens: js 37 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que monta rotas do Zoom App, OAuth via Auth0 e proxy da API do Zoom, servido por http.createServer — `backend/server.js` · `zoomAppRouter`
✓ Frontend React que configura o SDK do Zoom com lista de capabilities e trata eventos in-meeting e pré/pós-reunião via postMessage — `frontend/src/App.js` · `configureSdk`
✓ Receptor de webhook RTMS que junta buffers de áudio e vídeo e converte para WAV e MP4 quando a reunião para — `rtms/sdk/index.js` · `rtms.onWebhookEvent`
✓ Mini-servidor Express dedicado ao RTMS que monta o router em /rtms — `rtms/websocket/index.js` · `rtmsWebSocket`
✓ Rotas de autenticação de terceiros (login, redirect, proxy para a Management API do Auth0, logout) — `backend/api/thirdpartyauth/router.js` · `requiresThirdPartyAuth`
✓ Proxy da API do Zoom com middleware encadeado de obter usuário, renovar token e definir cabeçalho de auth — `backend/api/zoom/router.js` · `refreshToken`
✓ Rotas do Zoom App: install, auth, home, authorize in-client e onauthorized — `backend/api/zoomapp/router.js` · `inClientAuthorize`
✓ Renderização raiz em React 18 com HashRouter — `frontend/src/index.js` · `createRoot`

### zoom/zoomapps-cameramode-vuejs — descartar

- Código: 21 arquivos, 23 KB; linguagens: vue 7 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Componente que desenha participante e webview na câmera via zoomSdk.drawParticipant/drawWebView — `client/CameraCard.vue` · `drawParticipant`
✓ Modo câmera que renderiza lower-third recebido por mensagem do SDK — `client/CameraMode.vue` · `onMessageLowerThird`
✓ Bootstrap que declara capabilities do SDK e monta a app Vue — `client/ImmersiveApps.js` · `deepAssignWithOptions`
✓ Card de contexto que alterna renderização camera/immersive com cutout — `client/ContextCard.vue` · `runRenderingContext`
✓ Raiz que troca de tela conforme runningContext (inCamera/inImmersive) — `client/ImmersiveApps.vue` · `showMainCards`
✓ Cabeçalhos de segurança apenas para o dev server Parcel (CSP, HSTS) — `.proxyrc.js` · `module.exports`
✓ Exemplo de componente de UI sem lógica de agente/ferramenta — `client/ErrorAlert.vue` · `defineComponent`

### zoom/zoomapps-customlayout-js — descartar

- Código: 38 arquivos, 12 KB; linguagens: js 11 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com helmet, CSP restritiva e rotas de OAuth do Zoom (instalação com state/verifier PKCE) — `app.js` · `start`
✓ WebSocket Socket.IO sincroniza estado de sala (topic, participants, color) por meetingUUID em Map em memória — `server/server.js` · `startWS`
✓ Salas persistidas apenas em Map local, sem banco nem durabilidade — `server/server.js` · `rooms`
✓ Rota de launch que decodifica cabeçalho de contexto do Zoom via cipher para distinguir Zoom vs navegador — `server/routes/index.js` · `getAppContext`
✓ Configuração obrigatória via variáveis de ambiente ZM_CLIENT_ID/ZM_CLIENT_SECRET/ZM_REDIRECT_URL/SESSION_SECRET com falha rápida — `config.js` · `zoomApp`
✓ Sessão por cookie assinado com httpOnly e expiração de 24 h — `server/session.js` · `cookieSession`
✓ Bundle frontend com Rollup/Babel gerando IIFE e ESM a partir de public/js/index.js — `rollup.config.js` · `terser`
✗ Cliente frontend usa canvas e socket para render de layout imersivo dentro do cliente Zoom — `public/js/lib/immersive-app.js` · `immersive-app`

### zoom/zoomapps-sample-js — descartar

- Código: 28 arquivos, 11 KB; linguagens: js 11 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com helmet definindo CSP que só permite carregar o SDK do Zoom de appssdk.zoom.us — `app.js` · `headers`
✓ Função que sobe um servidor HTTP e trata erros EACCES/EADDRINUSE — `server/server.js` · `start`
✓ Rota de lançamento do Zoom App que decodifica o cabeçalho de contexto e verifica expiração com Date.now() — `server/routes/index.js` · `isContextExpired`
✓ Rota de instalação que gera URL OAuth com state e verifier guardados na sessão — `server/routes/index.js` · `getInstallURL`
✓ Validação rígida de variáveis de ambiente (ZM_CLIENT_ID, ZM_CLIENT_SECRET, ZM_REDIRECT_URL, SESSION_SECRET) — `config.js` · `zoomApp`
✓ Sessão via cookie-session httpOnly com maxAge de 24 horas — `server/session.js` · `cookieSession`
✓ Geração de segredo de sessão com crypto.randomBytes(32) — `scripts/gen-secrets.cjs` · `envsub`
✓ Bundle frontend com rollup, babel e terser para formatos iife e module — `rollup.config.js` · `plugins`

### zoom/zoomapps-serverless-vuejs — descartar

- Código: 34 arquivos, 8 KB; linguagens: js 9 arq., vue 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Front-end Vue com rota única Home e Vuetify, sem lógica de agentes — `src/router/index.js` · `createRouter`
✓ Autenticação anônima Firebase e Firestore fornecido ao app via provide — `src/main.js` · `signInAnonymously`
✓ Função de instalação gera OAuth state/verifier PKCE (S256) e salva no Firestore — `functions/index.js` · `install`
✓ Callback OAuth valida state e verifier, troca código por token e redireciona para deeplink do Zoom — `functions/index.js` · `redirectURL`
✓ Troca do código de autorização por access_token via endpoint /oauth/token do Zoom — `functions/index.js` · `getToken`
✓ Obtenção de deeplink via POST /v2/zoomapp/deeplink com Bearer token — `functions/index.js` · `getDeeplink`
✓ App detecta contexto do Zoom via zoomSdk.config e mostra TodoList ou botão de instalação — `src/views/Home.vue` · `zoomSdk`
✓ Store Pinia guarda apenas firebaseUID, state e verifier — `src/stores/auth.js` · `useAuthStore`

### zoom/zoomapps-workshop-sample — descartar

- Código: 29 arquivos, 10 KB; linguagens: js 11 arq., mjs 2 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App Next.js que detecta se roda dentro do Zoom via cabeçalho HTTP e mostra botão de instalação — `app/page.js` · `Home`
✓ Cliente React que configura o SDK do Zoom com a capability shareApp — `app/zoom.js` · `Zoom`
✓ Rota OAuth que troca código por token, valida state e redireciona para deeplink do Zoom — `app/auth/route.js` · `GET`
✓ Camada de acesso a dados que lê cookie de sessão e descriptografa JWT com state e verifier — `app/lib/dal.js` · `verifySession`
✓ Sessões stateless com JWT HS256 (jose), cookie httpOnly e expiração de 7 dias — `app/lib/session.js` · `encrypt`
✓ Cliente da API Zoom com geração de PKCE (S256), obtenção e renovação de tokens — `app/lib/zoom-api.js` · `getInstallURL`
✓ Rota de instalação que cria sessão com state e verifier e redireciona para autorização OAuth — `app/auth/install/route.js` · `GET`

### charliegreenman/ghostty-dynamic-themes — indisponível

repositório inexistente ou privado

### drew345/voicecoach — indisponível

repositório inexistente ou privado

### hexgrad/kokoro-82m — indisponível

repositório inexistente ou privado
