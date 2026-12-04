# Catálogo — lote 812

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 37 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ggml-org/llama-connect](https://github.com/ggml-org/llama-connect) | garimpar | Túnel WebRTC P2P real e compacto (host Rust + cliente TS) sem redirecionamento de porta, mecanismo concreto e reaproveitável para acesso remoto ao gateway pelo celular, complementar ao F29/32.12 que planeja iroh. |
| 2 | [ggml-org/llama-install.sh](https://github.com/ggml-org/llama-install.sh) | garimpar | Código real e bem feito de instalação de binários pré-compilados com detecção de hardware (CUDA/ROCm/Vulkan/Metal/CPU), mas o mecanismo é específico de distribuir o llama.cpp e o plano já cobre detecção de hardware no 34.17b. |
| 3 | [ggml-org/llama-macos](https://github.com/ggml-org/llama-macos) | garimpar | App menu bar macOS real e maduro (Swift) que gerencia binários do llama-server, catálogo com escolha de modelo por orçamento de RAM, downloads HF com hash e deeplinks — código real, mas Swift; serve só como referência de mecanismos para o desktop (F19) e para o 34.17b, já cobertos em ideia pelo plano |
| 4 | [affaan-m/ecc](https://github.com/affaan-m/ecc) | descartar | É essencialmente um pacote de configurações/skills/prompts para harnesses de agentes (Claude Code, Cursor, Codex, Pi, OpenCode) em JS/TS e Markdown; o único código Rust real é um módulo pequeno de mensagens entre sessões que o plano do zylos já cobre. |
| 5 | [alex-damian/pulse](https://github.com/alex-damian/pulse) | descartar | Projeto Python de super-resolução de rostos com StyleGAN (PyTorch), sem qualquer relação com agentes de IA, Rust ou infraestrutura do zylos. |
| 6 | [amfe/article](https://github.com/amfe/article) | descartar | Repositório sem nenhum código: apenas README.md e um arquivo de marketing em chinês, sem licença e sem símbolos avaliáveis. |
| 7 | [express-rate-limit/express-rate-limit](https://github.com/express-rate-limit/express-rate-limit) | descartar | Biblioteca TypeScript de rate limit HTTP para Express, sem relação com os crates Rust do zylos; o tema (limites de requisição) já está coberto pelo plano. |
| 8 | [fserb/pt-br](https://github.com/fserb/pt-br) | descartar | Sem nenhum código: são só listas de palavras (léxico, conjugações, municípios) em texto, 0 KB de código em qualquer linguagem. |
| 9 | [ggml-org/.github](https://github.com/ggml-org/.github) | descartar | Repositório sem nenhum código: apenas profile/README.md e profile/PARTNERS.md (páginas de organização do GitHub), 0 bytes de código e sem licença. |
| 10 | [ggml-org/convert](https://github.com/ggml-org/convert) | descartar | Repositório de scripts Bash de conversão/quantização de modelos para GGUF (pipeline Hugging Face/llama.cpp), sem qualquer relação com agentes de IA em Rust do zylos. |
| 11 | [ggml-org/ggml-org.github.io](https://github.com/ggml-org/ggml-org.github.io) | descartar | É apenas o site institucional da ggml-org com dois scripts shell de instalação/demonstração; não há biblioteca nem mecanismo reaproveitável em Rust para o zylos. |
| 12 | [ggml-org/gha](https://github.com/ggml-org/gha) | descartar | São só scripts bash de provisionamento de runners de CI auto-hospedados da ggml-org (Docker + GPU NVIDIA), sem relação com agentes de IA, Rust ou qualquer mecanismo do zylos; sem licença declarada. |
| 13 | [ggml-org/llama-brand](https://github.com/ggml-org/llama-brand) | descartar | Repositório de identidade visual (logos, fontes, ícones e Storybook em Svelte) sem nenhum mecanismo de agentes, gateway ou execução — nada reaproveitável ao código do zylos. |
| 14 | [ggml-org/llama-pages](https://github.com/ggml-org/llama-pages) | descartar | É apenas o site de marketing/documentação em SvelteKit dos apps do llama.cpp (catálogo de modelos, páginas de download e docs), sem mecanismo de agente, gateway ou execução reutilizável pelo zylos. |
| 15 | [ggml-org/llama-windows](https://github.com/ggml-org/llama-windows) | descartar | App desktop WinUI 3 em C# para baixar e servir modelos GGUF do llama.cpp no Windows — código real e bem testado, mas linguagem/plataforma fora do ecossistema Rust do zylos e sem mecanismo de agente; as ideias aproveitáveis já estão no plano. |
| 16 | [ggml-org/media](https://github.com/ggml-org/media) | descartar | Repositório de mídia (scripts de cartões de imagem e logos), sem código reaproveitável — não é projeto de software para agentes. |
| 17 | [ggml-org/p1](https://github.com/ggml-org/p1) | descartar | Repositório sem nenhum código real: apenas um README, zero bytes de código, sem licença; nada verificável para julgar. |
| 18 | [ggml-org/security-scan-prompt](https://github.com/ggml-org/security-scan-prompt) | descartar | É um arsenal de PoCs/fuzzing para vulnerabilidades de memória no carregador de modelos do llama.cpp (GGUF/CLIP/Jinja), em Python e C++, sem qualquer relação com agentes de IA em Rust e sem licença definida. |
| 19 | [ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp) | descartar | Código real e maduro de reconhecimento de fala em C/C++ (Whisper e Parakeet via ggml), sem mecanismo reaproveitável para agentes de IA, gateway, sandbox, MCP ou coordenação do zylos. |
| 20 | [hkuds/agentpilot](https://github.com/hkuds/agentpilot) | descartar | Código Python real, mas é um harness de pesquisa acadêmica (UCB/arena/benchmark) sem mecanismo reaproveitável que o plano do zylos já não cubra melhor em Rust |
| 21 | [lmb-embrapa/machado](https://github.com/lmb-embrapa/machado) | descartar | Aplicação Django/Chado para gestão de dados genômicos (Embrapa), Python, sem qualquer mecanismo de agentes de IA, gateway de modelos, MCP, RAG ou execução de código relevante ao zylos. |
| 22 | [microsoft/vscode-containers](https://github.com/microsoft/vscode-containers) | descartar | Extensão VS Code para gerenciar contêineres Docker/Podman em TypeScript; nada de agentes de IA, gateway de modelos ou mecanismo reaproveitável ao plano do zylos. |
| 23 | [moh4696/ak-range](https://github.com/moh4696/ak-range) | descartar | Não há código real: 3 arquivos (PROMPT.md, index.html, three.min.js), 0 bytes de código e nenhum símbolo nos trechos; parece um experimento de prompt/web 3D sem utilidade para o zylos. |
| 24 | [moh4696/apu-app](https://github.com/moh4696/apu-app) | descartar | Miniapp Next.js de lista de espera em Farcaster/Base (template quickstart do MiniKit), sem qualquer relação com agentes de IA em Rust nem código reaproveitável ao zylos. |
| 25 | [moh4696/dubai](https://github.com/moh4696/dubai) | descartar | Não há nenhum código real: só 3 arquivos (PROMPT.md, README.md, index.html), 0 KB de código e nenhum símbolo verificável na árvore. |
| 26 | [moh4696/eclipse](https://github.com/moh4696/eclipse) | descartar | Não há nenhum código: 0 arquivos, 0 KB, sem licença; só é possível julgar a ausência de conteúdo. |
| 27 | [moh4696/futurefold](https://github.com/moh4696/futurefold) | descartar | É apenas um site de marketing em React/TSX (hero com shader WebGL e cards estáticos), sem qualquer mecanismo de agente, gateway, ou backend reaproveitável para o zylos. |
| 28 | [moh4696/hormuz-flight](https://github.com/moh4696/hormuz-flight) | descartar | Projeto de cinematic WebGL/voo sobre o Estreito de Ormuz com ferramentas Node de bake e render headless; nada relacionado a agentes de IA, gateway, sandbox, MCP ou coordenação de agentes. |
| 29 | [moh4696/layerzero-user-fees-analysis---top-100k-users](https://github.com/moh4696/layerzero-user-fees-analysis---top-100k-users) | descartar | Não há nenhum código: o repositório só contém um README.md, sem arquivos, linguagens ou licença. |
| 30 | [moh4696/m0h](https://github.com/moh4696/m0h) | descartar | Não há código real: apenas um requirements.txt vazio (0 KB, nenhuma linguagem com bytes de código), sem trechos para inspecionar. |
| 31 | [moh4696/m0h-site](https://github.com/moh4696/m0h-site) | descartar | Não há código real: apenas um index.html e uma imagem de perfil, sem bytes de código, sem licença e sem nenhum trecho de código para inspecionar. |
| 32 | [moh4696/mini-app](https://github.com/moh4696/mini-app) | descartar | É um template quickstart do MiniKit da Coinbase para uma lista de espera (waitlist) em TypeScript/Next.js, sem nenhuma relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos. |
| 33 | [moh4696/monsoon-rally](https://github.com/moh4696/monsoon-rally) | descartar | É um jogo de corrida 3D em JavaScript/Three.js, sem qualquer relação com agentes de IA, Rust ou componentes do zylos. |
| 34 | [moh4696/neuromap](https://github.com/moh4696/neuromap) | descartar | O resumo mostra zero arquivos, zero bytes de código e nenhum trecho: não há código real para julgar, só um repositório vazio ou inacessível. |
| 35 | [moh4696/nitro-rush](https://github.com/moh4696/nitro-rush) | descartar | Jogo arcade de corrida 3D em JavaScript com Three.js, sem qualquer relação com agentes de IA, Rust ou os domínios do zylos. |
| 36 | [moh4696/spicy-bite](https://github.com/moh4696/spicy-bite) | descartar | Site estático de divulgação sem nenhum código real (0 bytes de código, nenhum arquivo executável), irrelevante para o zylos. |
| 37 | [moh4696/tesla-lineup](https://github.com/moh4696/tesla-lineup) | descartar | Site de vitrine 3D de carros Tesla em Three.js/JS puro, sem qualquer relação com agentes de IA, Rust ou infraestrutura de agentes. |
| 38 | [moh4696/the-desert](https://github.com/moh4696/the-desert) | descartar | Landing page estática de vitrine de produtos com servidor de arquivos Node de 2 KB; nenhum mecanismo de agentes, IA ou Rust aproveitável. |
| 39 | [mqyqingfeng/blog](https://github.com/mqyqingfeng/blog) | descartar | Blog didático de JavaScript (artigos em Markdown e demos pequenas), sem nenhum componente de agente/gateway/sandbox reaproveitável; nada além de tutoriais em JS. |
| 40 | [wyddmw/openread](https://github.com/wyddmw/openread) | descartar | Apesar do nome 'openread', o código é um fork/mirror do ms-swift (framework Python de fine-tuning/RLHF da Alibaba): zero relação com agentes de IA, gateway, MCP, RAG ou qualquer pilar do zylos. |

## Detalhe por repositório

### ggml-org/llama-connect — garimpar

- Código: 22 arquivos, 50 KB; linguagens: rs 6 arq., ts 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de acesso P2P sem porta aberta (sinalização por tracker, código de pareamento legível, autenticação por senha no canal) serve diretamente ao F29/32.12 (aprovar execuções pelo celular fora da rede local) como alternativa ou fallback ao iroh. O padrão de encerramento por EOF do stdin (main.rs) também é aplicável ao daemon (F20) e ao supervisor de processos filhos.
- Já no plano: 32.12 (acesso remoto P2P com iroh), F29 via itens 38.2-38.4 (pareamento do celular, papel por aparelho, lista fechada de campos), F20 (daemon/supervisor)

✓ Loop do host anuncia em trackers WebTorrent por WebSocket e responde cada oferta do navegador uma única vez, com dedup de ofertas por (peer, offer_id) e reconnect com backoff exponencial — `src/signaling.rs` · `run_tracker`
✓ Resposta WebRTC não-trickle construída com webrtc-rs 0.17, resolvendo candidatos mDNS de navegadores e respeitando a marca de loopback LSC_LOOPBACK_ICE para testes — `src/peer.rs` · `answer_offer`
✓ Protocolo de código de compartilhamento de 40 caracteres (sala 8 + senha 32) com caracteres sem ambiguidade, geração, parse e teste de ida-e-volta — `src/protocol.rs` · `ShareCode`
✓ Túnel de dados com autenticação por senha, encaminhamento HTTP ao servidor local com streaming em blocos de 8 KiB, controle de buffer (high water mark de 1 MiB) e cancelamento pelo cliente — `src/tunnel.rs` · `forward_request`
✓ Enum de mensagens de túnel (auth, req, res_start, res_chunk, res_end, res_err, cancel) com testes que conferem o formato exato da frase contra o cliente TS — `src/protocol.rs` · `TunnelMsg`
✓ Encerramento garantido quando o processo pai morre, lendo EOF no stdin (alternativa portável ao PR_SET_PDEATHSIG e aos job objects do Windows) — `src/main.rs` · `exit_on_stdin_eof`
✓ Licenças de terceiros embutidas no binário e geradas por script com --fail para dependência sem licença — `generate_thrid_party_licenses.sh` · `cargo about generate`
✓ Cliente de referência do lado do navegador (HostTunnel/Tracker) mantido em lockstep com o host Rust — `refs/webrtc-tunnel.ts` · `HostTunnel`

### ggml-org/llama-install.sh — garimpar

- Código: 56 arquivos, 51 KB; linguagens: py 12 arq., c 4 arq., ps1 1 arq., sh 1 arq., cc 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de probe de hardware (GPU vendor/VRAM/features de CPU por binário pequeno nativo) pode inspirar o 34.17b e o 28.5 (sugerir o modelo local que cabe, detectar Ollama/llama.cpp instalado). O esquema de benchmark pareado com estatística rigorosa serve de modelo para o 26.7. O resto (distribuição de binários do llama.cpp, toolchains CMake) não se aplica.
- Já no plano: 34.17b (detectar hardware e sugerir modelo local, F28A) e 28.5 (descoberta automática de provedores locais) cobrem a ideia de detecção; o padrão de benchmark rigoroso é reforço para o 26.7

✓ Script de instalação no Windows que sonda GPU via binários probe (CUDA, ROCm, Vulkan) e baixa o binário pré-compilado correspondente de um bucket no Hugging Face — `install.ps1` · `ProbeCUDA`
✓ Instalador POSIX equivalente com sondagem por SO/arch e verificação de versão antes de instalar em ~/.local/bin — `install.sh` · `probe_vulkan`
✓ Probe em C que enumera dispositivos CUDA via cuInit/cuDeviceGetCount, escolhe a melhor compute capability compatível com o driver e detecta cublas64_12/13.dll no Windows — `cuda/probe.c` · `cuDeviceGetAttribute`
✓ Probe HIP que identifica a GPU AMD por gcnArchName e verifica hipblas.dll antes de selecionar o binário — `rocm/probe.cc` · `hipGetDeviceProperties`
✓ Gerador que explode combinações de features de CPU (AVX-512, AMX, SVE, SME) com regras de implicação para gerar presets de compilação por variante de hardware — `scripts/generate.py` · `generate_features`
✓ Análise estática de binários ELF/PE/Mach-O para gerar tabela de requisitos mínimos (GLIBC, versão do Windows, macOS) por backend — `scripts/generate-reqs.py` · `analyze_pe`
✓ Benchmark comparativo pareado entre versões com teste de permutação de sinais e correção de Holm-Bonferroni para travar regressão de desempenho no CI — `scripts/bench-compare.py` · `holm_bonferroni`

### ggml-org/llama-macos — garimpar

- Código: 144 arquivos, 48 KB; linguagens: swift 91 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de implementação para o F19 (desktop): ciclo de vida do processo do servidor local, deeplinks com fila de cold-launch, instalação/atualização de binários de engine e instalação em primeiro uso. O mecanismo de sugerir o maior modelo que cabe na RAM com teto por família e fallback de quant valida o item 34.17b/F28A. A guarda de exposição de rede por SSID reforça o F26.1.
- Já no plano: F19 (app desktop), 34.17b/F28A (detectar hardware e sugerir modelo local), F26.1 (modelo de ameaças/exposição de rede); deeplinks aparecem em 37.21

✓ Ciclo de vida do app: inicia o llama-server em Router Mode quando o binário está pronto e o encerra graciosamente no quit; deeplinks que chegam em cold-launch são enfileirados e drenados após o bootstrap — `Llama/LlamaApp.swift` · `applicationDidFinishLaunching`
✓ Catálogo remoto em JSON com decodificação tipada de Family/Size/Build; sugestões por família respeitam teto de memória por família e por tamanho (maxMemGb) e um minEngine por build que esconde modelos que o binário atual não roda — `Llama/Catalog/Catalog.swift` · `fetchFeatured`
✓ Escolha mecânica do build: maior tamanho que cabe no orçamento de memória (budgetMb via Model.deviceMemoryBudgetMb) e, dentro dele, o quant de maior precisão que coube — quant menor é estritamente fallback — `Llama/Catalog/Catalog.swift` · `pick`
✓ Instalador de engine que baixa binários pré-compilados (somente aarch64) e sobe o servidor quando houver binário utilizável — `Llama/Engine/LlamaInstallManager.swift` · `LlamaInstallManager`
✓ Guarda de exposição de rede: o escopo de acesso à rede é preso à rede em que foi concedido, para a configuração não seguir o laptop para outro Wi-Fi — `Llama/Server/NetworkExposureGuard.swift` · `NetworkExposureGuard`
✓ Plano de download de modelos do Hugging Face com escrita parcial e retomada, além de verificação de mudanças dos arquivos do modelo no HF (updates) — `Llama/Downloads/HFDownloadPlan.swift` · `HFDownloadPlan`
✓ Parser de metadados GGUF e de quantização para estimar memória de pesos e compatibilidade com o hardware — `Llama/HF/GGUFMetadata.swift` · `GGUFMetadata`
✓ Captura global de prompt por hotkey do sistema que despacha o prompt para a UI web do servidor local — `Llama/GlobalInput/GlobalInputController.swift` · `GlobalInputController`

### affaan-m/ecc — descartar

- Código: 4951 arquivos, 528 KB; linguagens: js 554 arq., py 122 arq., sh 33 arq., cjs 33 arq., ts 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: a comunicação entre sessões com conflito de arquivo já aparece nos itens 34.3 (coordenação no mesmo repositório) e F31 (coordenador de projetos); as skills de Markdown não são código reaproveitável para um agente Rust com cockpit próprio. No máximo, o formato de MessageType (handoff/query/conflict) confirma o desenho já previsto.
- Já no plano: 34.3, F31 (31.1–31.4), 37.13, 27.26

✓ Módulo Rust de comunicação entre agentes define MessageType com TaskHandoff, Query, Response, Completed e Conflict e envia via StateStore (banco de sessões SQLite) — `ecc2/src/comms/mod.rs` · `MessageType`
✓ Função de envio serializa a mensagem em JSON e grava no store, distinguindo atribuições nativas de ECC de handoffs externos do usuário — `ecc2/src/comms/mod.rs` · `send_native_assignment`
✓ CLI de memória em Node (ECC Memory Vault) com escopos project/team/user, tipos de memória (context, decision, lesson, handoff etc.), busca e comando doctor; cria apenas arquivos Markdown revisáveis como contexto não confiável — `scripts/memory.js` · `sanitizeTerminalText`
✓ Pacote de hooks do OpenCode (auto-format, checagem de TypeScript, ferramentas run-tests, security-audit, lint-check) exportado como plugin npm — `.opencode/tools/index.ts` · `runTests`
✓ Adaptador para o agente Pi que roda hooks do ECC via execFile sem shell, injeta regras no prompt de sistema e degrade a aviso em falha de hook — `.pi/extensions/index.ts` · `runEccHook`
✓ Avaliador de efetividade de um gate de perguntas ('Fact-Forcing Gate') que roda sessões headless do Claude em cenários com grader oculto e métricas em jsonl (desenvolvimento, não produto) — `docker/gateguard-effectiveness/run.js` · `withOutputLock`
✓ Repositório contém dezenas de SKILL.md apenas para harnesses de terceiros (.agents/skills/, .cursor/rules/, .kiro/agents/), sem runtime próprio — `.agents/skills/verification-loop/SKILL.md` · `verification-loop`

### alex-damian/pulse — descartar

- Código: 19 arquivos, 27 KB; linguagens: py 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI que lê imagens PNG de um diretório e roda um loop de otimização em lote para gerar imagens de alta resolução — `run.py` · `Images`
✓ Módulo principal que carrega redes StyleGAN do Google Drive e otimiza latentes e ruídos por gradiente descendente projetado — `PULSE.py` · `PULSE`
✓ Otimizador customizado que projeta os parâmetros de volta à superfície de uma esfera após cada passo — `SphericalOptimizer.py` · `SphericalOptimizer`
✓ Construtor de funções de perda parseadas de string (L2, L1, GEOCROSS) com pesos — `loss.py` · `LossBuilder`
✓ Amostragem bicúbica como camada de downsampling diferente com kernel fixo — `bicubic.py` · `BicubicDownSample`
✓ Alinhamento facial FFHQ com dlib e preditor de marcos de 68 pontos — `shape_predictor.py` · `align_face`
✓ Utilitário de download com cache local e retries para pesos hospedados no Google Drive — `drive.py` · `open_url`

### amfe/article — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém só 2 arquivos de documentação (README.md e um .md com nome em chinês), nenhum arquivo de código — `README.md` · `README.md`
✗ Bytes de código por linguagem: nenhuma — não há fonte Rust ou de outra linguagem para analisar — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ O segundo arquivo é material de marketing/escrita (营销支撑之路, 'caminho de suporte ao marketing'), não mecanismo técnico — `营销支撑之路.md` · `营销支撑之路.md`

### express-rate-limit/express-rate-limit — descartar

- Código: 153 arquivos, 51 KB; linguagens: ts 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código TypeScript/Express, e o zylos já prevê rate limit por tenant no gateway (item 16.7). No máximo inspiração conceitual para os cabeçalhos RateLimit-* do gateway, mas nada reutilizável.
- Já no plano: 16.7 (cotas por tenant em apps/zylos-gateway/src/rate_limit.rs)

✓ Middleware de rate limit que incrementa contadores por chave e retorna totalHits/resetTime — `source/rate-limit.ts` · `rateLimit`
✓ Store em memória com janelas current/previous e limpeza por intervalo — `source/memory-store.ts` · `MemoryStore`
✓ Implementa cabeçalhos RateLimit-* dos drafts 6/7/8 da IETF além dos legados X-RateLimit-* — `source/headers.ts` · `setDraft8Headers`
✓ Gera chave por IP com sub-rede IPv6 (padrão /56) para agrupar clientes — `source/ip-key-generator.ts` · `ipKeyGenerator`
✓ Interface Store plugável com increment/decrement/resetKey e compatibilidade com stores legadas via callback — `source/types.ts` · `Store`
✓ Adaptador que prometifica stores legadas com callback incr — `source/rate-limit.ts` · `promisifyStore`
✓ Validações de configuração e proxies (trustProxy, X-Forwarded-For) executadas no keyGenerator padrão — `source/rate-limit.ts` · `parseOptions`

### fserb/pt-br — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore com 11 arquivos, todos dados textuais ou README; nenhuma linguagem de programação registrada (bytes de código: nenhuma) — `README.md` · `não aplicável (sem código)`
✗ Lista de municípios brasileiros como dado bruto, sem parser nem código de carregamento — `listas/municipios-br` · `não aplicável (sem código)`
✗ Lista de países como dado bruto — `listas/paises` · `não aplicável (sem código)`
✗ Lista de verbos como dado bruto — `listas/verbos` · `não aplicável (sem código)`
✗ Conjugações verbais armazenadas como arquivo de dados, sem lógica de conjugação implementada — `conjugações` · `não aplicável (sem código)`
✗ Listas auxiliares (continentes, estados do Brasil, palavras negativas) sem nenhum consumidor de código no repositório — `listas/continentes` · `não aplicável (sem código)`

### ggml-org/.github — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas dois arquivos Markdown de perfil da organização, sem nenhum arquivo de código ou manifesto Rust — `profile/README.md` · `README`
✗ Não há código executável; os trechos centrais do resumo indicam 'nenhum arquivo de código encontrado' — `profile/PARTNERS.md` · `PARTNERS`

### ggml-org/convert — descartar

- Código: 273 arquivos, 24 KB; linguagens: sh 180 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (none))
- Serve ao zylos: nada
- Já no plano: não

✓ Script orquestrador que converte e quantiza modelos HF via llama.cpp, compara SHAs de dependências para decidir re-conversão e sobe resultados com upload retomável — `convert.sh` · `hf_upload_with_retry`
✓ Cria/consulta coleções no Hugging Face com título hash sha256 do nome para não expor modelos não lançados — `create-collection.sh` · `sha256_of`
✓ Submete job de conversão na infraestrutura HF via hf jobs run com segredo HF_TOKEN e hardware configurável — `hf-job.sh` · `CONVERT_ARGS`
✓ Cada modelo tem script que roda convert_hf_to_gguf.py, chama llama-quantize e grava manifest de arquivos produzidos — `models/bespoke-nimble-9b-v3/convert.sh` · `FLAGS_Q4_K_M`
✓ Conversão multimodal com flag --mmproj para gerar arquivos mmproj-F16/Q8_0 do encoder de voz — `models/chatterbox/convert.sh` · `.produced_files`
✗ CI do repositório apenas para rodar os scripts, não há código Rust ou biblioteca — `.github/workflows/main.yml` · `main.yml`

### ggml-org/ggml-org.github.io — descartar

- Código: 9 arquivos, 17 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que clona e compila llama.cpp e whisper.cpp com CUDA e sobe cinco serviços locais (embeddings, FIM, chat com ferramentas, visão, STT) em portas fixas — `dgx-spark.sh` · `pids`
✓ Laço de health-check que consulta /health de cada porta e classifica estado em down/loading/ready — `dgx-spark.sh` · `state`
✓ Função de limpeza que derruba os serviços filhos ao receber SIGINT/SIGTERM via trap — `dgx-spark.sh` · `cleanup`
✓ Script de implantação interativa do llama-server que detecta backend (cuda/metal/opencl/cpu) pelo ambiente — `server-llm.sh` · `backend`
✓ Download de pesos GGUF do Hugging Face com arquivo de verificação para cache (.chk) e comparação de data (-nt) — `server-llm.sh` · `do_download`
✗ O repositório é a página web (index.html, CNAME, GIFs) e não contém código de produto — `index.html` · `n/a (HTML estático, sem funções)`

### ggml-org/gha — descartar

- Código: 6 arquivos, 18 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que cria/destrói/inicia/para uma frota de containers de runners do GitHub Actions com nomes, tokens e labels fixados para a organização ggml-org — `dgx-spark/fleet.sh` · `create_fleet`
✓ Provisiona um container Docker Ubuntu 24.04 com CUDA 13.0 e Vulkan montados do host, limites de CPU (--cpuset-cpus) e memória, e executa o runner do GitHub Actions — `dgx-spark/setup.sh` · `RESOURCE_FLAGS`
✓ Entrypoint do container que baixa a última versão do runner oficial (actions/runner), registra com config.sh e retrya em falha de autenticação até MAX_AUTH_RETRIES — `dgx-spark/start.sh` · `run_runner`
✓ Restringe permissões do .env que contém o token do runner (chmod 600) após o registro — `dgx-spark/start.sh` · `configure_runner`
✓ Verificação pós-setup que confere whoami, gcc, cmake, nvcc, nvidia-smi e vulkaninfo dentro do container — `dgx-spark/setup.sh` · `Pre-flight`
✗ Dockerfile dedicado à imagem ggml-org/gha-dgx com toolchain (gcc, cmake) e acesso a GPU NVIDIA para runners aarch64 — `dgx-spark/Dockerfile` · `IMAGE`

### ggml-org/llama-brand — descartar

- Código: 573 arquivos, 9 KB; linguagens: svelte 175 arq., ts 33 arq., py 9 arq., mjs 3 arq., js 2 arq.; licença detectada: LICENSE: Attribution-NonCommercial 4.0 International  (modelo: Attribution-NonCommercial 4.0 International (CC BY-NC 4.0) — uso não comercial proibido, inviável para um produto; fonts sob OFL e logos com termos próprios da marca llama)
- Serve ao zylos: Nada em termos de código. No máximo, as fontes Llama Mono/Sans (OFL) e os ícones de app multiplataforma poderiam servir de referência estética ao cockpit/desktop, mas isso é decisão de design, não de engenharia.
- Já no plano: não

✓ O repositório é um kit de marca: SVG/PNG/WebP de logos, ícones de app e capas sociais gerados por scripts, sem lógica de produto — `logo/scripts/build_app_icons.py` · `build_app_icons`
✓ Fontes Llama Sans/Mono com scripts de construção em Python, sem qualquer código de agente ou inferência — `fonts/scripts/build_llama_mono.py` · `build_llama_mono`
✓ Storybook configurado apenas para documentar componentes visuais da marca; o próprio comentário diz que não há app para compilar — `svelte.config.js` · `vitePreprocess`
✓ Mockups de Dock/Taskbar do Windows e macOS servem só como cenário visual para histórias do Storybook — `.storybook/mockups/index.ts` · `WindowsTaskbar`
✓ Componentes Svelte de 'motivos' comunicacionais desenham SVGs isométricos de servidor, sem funcionalidade além de ilustração — `stories/brand/communications/posts/motifs/Server.svelte` · `device`
✓ Testes de navegador (Playwright/Chromium) existem só para validar a renderização das histórias da marca — `vite.config.ts` · `storybookTest`
✗ Uso da marca definido em documento de diretrizes, sem código executável associado — `BRAND-USAGE.md`

### ggml-org/llama-pages — descartar

- Código: 124 arquivos, 87 KB; linguagens: svelte 23 arq., ts 21 arq., js 3 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Componentes do site são só interface de documentação e navegação (busca, sidebar, toc, botões de cópia), exportados como biblioteca de UI — `src/lib/components/app/index.ts` · `DocsSidebar`
✓ Catálogo de modelos define tipos family → size → build e funções de exibição/estimativa de memória para o site e apps consumirem — `src/lib/catalog.ts` · `minMemForBuild`
✓ Função que gera deeplink de instalação do app (esquema llama://install) e comando CLI equivalente — `src/lib/catalog.ts` · `deeplink`
✓ Hook do servidor faz negociação de conteúdo para redirecionar clientes que pedem markdown nas páginas de docs — `src/hooks.server.ts` · `handle`
✓ Página inicial pré-renderizada busca contagem de estrelas dos repositórios no GitHub para os badges do cabeçalho — `src/routes/+layout.server.ts` · `fetchAllStars`
✓ Homepage é conteúdo promocional estático (mockups de menu, textos e destaques por SO), sem lógica de agente — `src/routes/+page.svelte` · `commandWords`
✓ Geração de deeplink de instalação não serve: zylos não distribui apps de chat de modelos locais — `src/lib/catalog.ts` · `cliCommand`
✗ Testes E2E e de unidade cobrem só a página inicial e a loja de modelos exibida no site — `tests/llama-models.test.ts` · `llama-models`

### ggml-org/llama-windows — descartar

- Código: 326 arquivos, 134 KB; linguagens: cs 201 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Só inspiração conceitual: heurística de encaixe de modelo local por RAM/VRAM (já coberta pelo 34.17b/F28A), detecção de sidecars de decodificação especulativa e seleção conservadora de quantização, que serviriam ao provedor local do F28 se reimplementadas em Rust. Nenhum código é reaproveitável (C#/WinUI 3, sem crate Rust).
- Já no plano: 34.17b (detectar hardware e sugerir modelo local, F28A); o resto (app desktop Windows, downloads do Hub, toasts) não tem equivalente no plano e não é reaproveitável

✓ Gerencia o ciclo de vida do llama-server como processo filho: portas, endereço de escuta, chave de API, poller de /models com snapshot e recarga de presets INI — `App.xaml.cs` · `LlamaManager`
✓ Detecta cabeças de decodificação especulativa (mtp-/dflash-) listando os arquivos do repositório no Hub e grava o spec-type por modelo com cache negativo e backoff de falha — `DraftHeadDetection.cs` · `DraftHeadDetection`
✓ Seleção pura e testável de quantização a partir dos GGUFs do repositório: encaixe na memória via heurística de hardware, escada conservadora (Q4_K_M, Q4_0) e escolha determinística por tamanho — `QuantSelection.cs` · `SelectQuant`
✓ Estimativa de memória e classificação de encaixe (Fit/MightFit/NoWay) por orçamento de RAM/VRAM dos dispositivos — `LlamaApp.LlamaCpp/HardwareFitHeuristic.cs` · `HardwareFitHeuristic`
✓ Token do Hugging Face protegido com DPAPI e nunca serializado em claro no settings.json — `Settings.cs` · `ProtectedHuggingFaceToken`
✓ Watcher de pastas de modelos matriculados que re-renderiza o --models-preset e pede rescan ao roteador sem reiniciar, com fallback por cooldown ao abrir o flyout — `EnrolledFolderWatch.cs` · `EnrolledFolderWatch`
✓ Instância única com handoff entre processos via arquivo + evento nomeado para deep links llama://install e abertura de .gguf, evitando downloads paralelos — `App.xaml.cs` · `InstanceHandoff`
✓ Estado de ciclo de vida de toast de progresso que evita reexibir popup a cada tick e sela sessões terminadas contra callbacks atrasados — `ProgressToastState.cs` · `ProgressToastState`

### ggml-org/media — descartar

- Código: 22 arquivos, 12 KB; linguagens: sh 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas LICENSE da fonte ProFontWindows incluída))
- Serve ao zylos: nada — é um repositório de materiais de divulgação (imagens de cartões, logos, fontes) do ecossistema ggml, sem nenhum mecanismo de agente, gateway, RAG ou sandbox em código.
- Já no plano: não

✓ Script de shell que gera imagens de cartões promocionais via textimg e ImageMagick (magick), com função de moldura gg_add_frame — `cards/common.sh` · `gg_add_frame`
✓ Script que apenas imprime texto ASCII e renderiza um cartão sobre a feature cache-reuse do llama.cpp; sem lógica de IA — `cards/llama.cpp-feature-cache-reuse.sh` · `do_img`
✓ Cartão meramente descritivo/speculativo de speculative decoding, sem implementação — `cards/llama.cpp-feature-speculative-decoding.sh` · `do_img`
✓ Cartão informativo sobre o modelo Gemma 3 (autor, licença, tamanhos), sem código — `cards/llama.cpp-model-gemma-3-test.sh` · `do_img`
✓ Cartão do modelo nomic-embed-text-v2 citando RAG/busca apenas como texto de marketing — `cards/llama.cpp-model-nomic-embed-text-v2.sh` · `do_img`
✗ Script de sincronização de assets de mídia, não funcionalidade de produto — `scripts/sync-to-ggml-org.sh` · `sync-to-ggml-org`

### ggml-org/p1 — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore do repositório contém um único arquivo, README.md, sem qualquer fonte — `README.md` · `(nenhum símbolo — não há código no repositório)`
✗ Nenhuma linguagem de programação detectada (0 bytes de código) — `README.md` · `(nenhum símbolo — trecho vazio/nenhum arquivo de código)`
✗ Não há arquivo de licença no repositório — `README.md` · `(nenhum símbolo — ausência de LICENSE/README de licença)`

### ggml-org/security-scan-prompt — descartar

- Código: 37 arquivos, 31 KB; linguagens: py 19 arq., cpp 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera GGUF mínimos que provocam escrita OOB no carregador de hparams de várias arquiteturas (lfm2, qwen35 etc.) omitindo chaves como feed_forward_length — `resources/craft_oob_lfm2.py` · `main`
✓ Cria GGUF com merges BPE duplicados que causam OOB write em llama_vocab::get_bpe_merges() ao salvar o modelo — `resources/craft_oob_vocab_dup_merges.py` · `main`
✓ Explora default de eos_id sem checagem contra id_to_token, causando leitura/escrita OOB no vocabulário SPM — `resources/craft_oob_vocab_eos.py` · `main`
✓ Provoca OOB write no wavtokenizer-dec usando posnet.block_count sem bound check contra o vetor layers — `resources/craft_oob_wavtokenizer.py` · `add_tensor_info`
✓ Ferramenta genérica de manipulação de metadados GGUF (set/batch/dump/tensors) para research de vulnerabilidades no loader, clip e mtmd — `resources/gguf_craft.py` · `set_metadata`
✓ Testa leitura OOB no tokenizador RWKV via token contendo byte nulo que estende a travessia da trie além do fim da string — `resources/craft_oob_vocab_rwkv_null.py` · `main`
✓ Reproduções em C++ de bugs de OOB de gramática, KV-cache e escrita parcial de estado — `resources/test_grammar_oob.cpp` · `main`
✗ Fuzzing do parser de chat/Jinja e do servidor em C++ e Python — `resources/scripts/jinja_fuzz.cpp` · `LLVMFuzzerTestOneInput`

### ggml-org/whisper.cpp — descartar

- Código: 2281 arquivos, 568 KB; linguagens: cpp 293 arq., h 241 arq., c 120 arq., hpp 87 arq., sh 32 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é inferência de AST em C/C++, fora do escopo do plano (não há F de voz/áudio e nada em gateway, sandbox, MCP, SOAR ou coordenação dependesse disso). No máximo, num futuro distante, serviria de referência para uma ferramenta opcional de transcrição de áudio local, o que o índice não prevê.
- Já no plano: não

✓ Biblioteca de inferência ASR implementada sobre o ggml, com estratégias de amostragem e decodificadores múltiplos — `src/whisper.cpp` · `whisper_log_callback_default`
✓ Implementação própria do modelo NVIDIA Parakeet TDT (RNN-T) com redes de predição e junção — `src/parakeet.cpp` · `parakeet_prediction_network`
✓ Mapas declarativos de nomes de tensores por sistema (encoder/decoder/cross) para carregar os modelos — `src/whisper-arch.h` · `ASR_TENSOR_NAMES`
✓ Backend dedicado ao DSP Hexagon (Qualcomm) com alocação de VTCM e filas de DMA — `ggml/src/ggml-hexagon/htp/main.c` · `vtcm_alloc`
✓ Servidor HTTP de exemplo para transcrição — `examples/server/server.cpp` · `httplib.h`
✓ VAD integrado com tensores próprios (STFT, encoder LSTM) — `src/whisper-arch.h` · `VAD_TENSOR_OPS`
✓ CI que compila em múltiplos backends (CUDA, SYCL, Vulkan, Metal) e roda ctest e benchmarks por modelo — `ci/run.sh` · `gg_run_bench`
✓ Exemplo de transcrição em tempo real com captura de áudio — `examples/stream/stream.cpp` · `stream`

### hkuds/agentpilot — descartar

- Código: 2764 arquivos, 237 KB; linguagens: py 1074 arq., ts 160 arq., tsx 98 arq., js 8 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos run/resume/campaign e códigos de erro por contrato (exit 64-79) — `agentpilot/src/agentpilot/app/cli.py` · `_ErrorContract`
✓ Persistência em memória transacional com tabelas de ações, planos, custo e transições válidas de batch — `agentpilot/src/agentpilot/persistence/memory.py` · `InMemoryDatabase`
✓ Instalação de skills para hosts de código externos (setup/doctor/project) — `agentpilot/src/agentpilot/host/cli.py` · `install_skills`
✓ Política de memória com ranking, resumo e barreira de vazamento — `agentpilot/src/agentpilot/policy/memory/barrier.py` · `barrier`
✓ Servidor web Flask local com controle de computador via PyAutoGUI e token bearer — `openspace/openspace/local_server/main.py` · `enforce_local_server_auth`
✓ Runtime de sessão com cost tracker, histórico de arquivos e persistência de sessão — `openspace/openspace/runtime/app.py` · `OpenSpaceRuntimeState`
✓ Pasta separada rsi_arena com client de avaliação por benchmark (run-set, submit, result) — `arena/src/rsi_arena/cli.py` · `ArenaClient`
✗ Alocação UCB de braços para busca evolutiva de prompts/direções — `agentpilot/src/agentpilot/policy/ucb/arm_allocator.py` · `arm_allocator`

### lmb-embrapa/machado — descartar

- Código: 211 arquivos, 34 KB; linguagens: py 94 arq.; licença detectada: GPL (modelo: GPL (LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ App Django que serve um esquema relacional Chado genômico com modelos não gerenciados (managed = False) gerados a partir do banco — `machado/models.py` · `Featureprop`
✓ Busca com full-text search do PostgreSQL, facetas e fallback de substring sobre um índice de features — `machado/forms.py` · `FeatureSearchForm`
✓ Cache de página inteira por audiência (anon/auth) com invalidação por evento — `machado/caching.py` · `cache_page_per_auth`
✓ Índice de busca reconstruído com prefetch e snapshots de teste, incluindo retomada de rebuild — `machado/searchindex.py` · `prefetch_chunk`
✓ Visualização de genoma embutida via JBrowse servida por views Django — `machado/views/jbrowse.py` · `jbrowse`
✓ Verificações de configuração de projeto registradas como system checks do Django — `machado/checks.py` · `check_machado_settings`
✗ Loaders para formatos bioinformáticos (FASTA, GFF, BLAST, OrthoMCL, VCF) via comandos de management do Django — `machado/management/commands/load_fasta.py` · `load_fasta`

### microsoft/vscode-containers — descartar

- Código: 630 arquivos, 7 KB; linguagens: ts 420 arq., mjs 11 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente de contêineres com implementações para Docker, Podman, Finch e Nerdctl, todas via CLI do runtime — `packages/vscode-container-client/src/index.ts` · `ContainerClient`
✓ Servidor de language service para YAML de Docker Compose sobre vscode-languageserver — `packages/compose-language-service/src/server.ts` · `ComposeLanguageService`
✓ Camada de registros de contêiner (Docker Hub, GitHub, Registry V2) com provedores de dados e OAuth — `packages/vscode-docker-registries/src/index.ts` · `RegistryV2DataProvider`
✓ Pacote MCP mínimo apenas para expor ferramentas ao Copilot dentro do VS Code, sem protocolo completo de servidor — `packages/vscode-inproc-mcp/src/mcp/index.ts` · `registerMcpTool`
✓ Andaimes (scaffolding) de Dockerfile/compose/debug por plataforma via assistente em passos — `extensions/vscode-containers/src/scaffolding/scaffold.ts` · `ScaffoldingWizardContext`
✓ Gerenciador de runtimes de contêiner que abstrai Docker/Podman/Finch como provedores de comandos — `extensions/vscode-containers/src/runtimes/ContainerRuntimeManager.ts` · `RuntimeManager`
✓ Utilitário de spawn de processos com cancellation e quoting de shell para execução de CLI — `packages/vscode-processutils/src/index.ts` · `spawnStreamAsync`

### moh4696/ak-range — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem só 3 arquivos e 0 KB, sem nenhuma linguagem de código detectada — `PROMPT.md` · `nenhum símbolo de código presente no resumo`
✗ O trecho de index.html não traz nenhum símbolo de código reaproveitável — `index.html` · `nenhum símbolo de código presente no resumo`
✗ three.min.js é apenas biblioteca minificada de terceiros (Three.js), não código próprio do autor — `three.min.js` · `nenhum símbolo de código presente no resumo`
✗ Não há arquivo de licença no repositório — `PROMPT.md` · `nenhum símbolo de código presente no resumo`

### moh4696/apu-app — descartar

- Código: 29 arquivos, 12 KB; linguagens: ts 4 arq., tsx 4 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App Next.js que usa o MiniKit da Coinbase para miniapp do Farcaster, com formulário de lista de espera que valida e-mail apenas no cliente — `app/page.tsx` · `handleSubmit`
✓ Autenticação via quick-auth do Farcaster: verifica JWT Bearer e retorna o FID do usuário, sem sessão, tenant ou autorização — `app/api/auth/route.ts` · `verifyJwt`
✓ Arquivo de email enviado não é salvo em banco nem API — só console.log com TODO — `app/page.tsx` · `validateEmail`
✓ Provider de onchain com carteira na chain Base, sem nenhuma lógica de agentes, gateway ou modelos — `app/rootProvider.tsx` · `RootProvider`
✓ Página de sucesso apenas compõe um cast (post) compartilhando o app — `app/success/page.tsx` · `useComposeCast`
✓ Configuração declarativa da miniapp (manifesto Farcaster) com webhook que não existe na árvore — `minikit.config.ts` · `minikitConfig`
✓ Rota que apenas devolve o manifesto .well-known do Farcaster — `app/.well-known/farcaster.json/route.ts` · `GET`
✓ Projeto sem licença e sem código Rust; 12 KB no total, essencialmente um template de quickstart com marca 'Cubey' — `package.json` · `dependencies`

### moh4696/dubai — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há trechos de código central: a seção de trechos indica 'nenhum arquivo de código encontrado' — `index.html` · `html`
✓ Nenhuma função, struct ou mecanismo reaproveitável aparece na árvore do repositório — `index.html` · `html`
✗ O repositório tem apenas 3 arquivos e nenhum byte de código em nenhuma linguagem — `README.md` · `README`
✗ Ausência de arquivo de licença — `PROMPT.md` · `PROMPT`

### moh4696/eclipse — descartar

- Código: 0 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código (0 arquivos, 0 KB) — `(árvore vazia)` · `(nenhum símbolo presente)`

### moh4696/futurefold — descartar

- Código: 22 arquivos, 43 KB; linguagens: tsx 5 arq., ts 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App é só uma landing page que renderiza um hero e uma seção de cenários — `src/App.tsx` · `App`
✓ Cards de cenários com dados fixos em array constante, sem cálculo real ('Probabilities are illustrative') — `src/components/scenario-preview.tsx` · `SCENARIOS`
✓ Hook de cena WebGL com loop de render, pointer smoothing e teardown — `src/hooks/use-future-fold-scene.ts` · `useFutureFoldScene`
✓ Shader procedural WebGL2 de visualização (rio de tempo/ramificações), puramente estético — `src/components/ui/future-fold-shader.ts` · `createFutureFoldRenderer`
✓ Hero com navegação, badge e botões sem ações implementadas (onClick indefinido) — `src/components/ui/future-fold-hero.tsx` · `FutureFoldHero`
✓ Botão genérico de biblioteca de UI (shadcn/Radix), sem lógica de domínio — `src/components/ui/button.tsx` · `Button`
✓ Hook utilitário de preferência de movimento reduzido — `src/hooks/use-prefers-reduced-motion.ts` · `usePrefersReducedMotion`

### moh4696/hormuz-flight — descartar

- Código: 41 arquivos, 36 KB; linguagens: mjs 10 arq., cjs 7 arq., py 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP local que recebe frames RGBA via POST /frame e serve arquivos estáticos, para renderização fora de tela — `tools/server.mjs` · `startServer`
✓ Driver mínimo do Chrome DevTools Protocol sem dependências, com lock de GPU por máquina e captura de pixels via readPixels — `tools/cdp.mjs` · `launch`
✓ Ferramenta de download de dados geográficos (costas do OSM via Overpass e tiles de elevação Terrarium) para pasta refs/ — `tools/hormuz_fetch.mjs` · `mkdirSync`
✓ Leitor de tiles Terrarium PNG que monta grade de alturas em metros com projeção Web Mercator e saída JSON de relevo — `tools/dem.mjs` · `relief`
✓ Síntese de paisagem sonora procedural em WAV 48 kHz estéreo com DSP puro (ruído rosa, filtro SVF, panning equal-power) — `tools/hormuz_audio.mjs` · `svf`
✓ Montador de index.html a partir de template e blocos de dados via substituição de marcadores — `tools/build_v2.cjs` · `put`
✓ Auxiliar que plota linhas de costa do OSM em imagem via ffmpeg com coordenadas convertidas para metros — `tools/coast.mjs` · `toM`

### moh4696/layerzero-user-fees-analysis---top-100k-users — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém um único arquivo, README.md, e nenhuma linguagem com bytes de código — `README.md` · `README.md`
✗ O resumo indica explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `README.md`

### moh4696/m0h — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, requirements.txt, e nenhum outro diretório ou fonte — `requirements.txt` · `requirements.txt`
✗ O resumo declara 1 arquivo com 0 KB e 'nenhuma' linguagem de código, ou seja, nada de código executável ou de biblioteca — `requirements.txt` · `requirements.txt`
✗ A seção de trechos dos arquivos centrais está vazia ('nenhum arquivo de código encontrado'), sem funções, structs ou classes para citar — `requirements.txt` · `requirements.txt`

### moh4696/m0h-site — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório contém só 2 arquivos, um HTML e uma imagem PNG, sem nenhum byte de código nas linguagens detectadas — `index.html` · `index.html`
✗ Não há arquivo de licença no repositório — `LICENSE` · `ausente`
✗ Nenhum trecho de código foi encontrado para análise — `m0h-pfp.png` · `m0h-pfp.png`

### moh4696/mini-app — descartar

- Código: 29 arquivos, 12 KB; linguagens: ts 4 arq., tsx 4 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo Next.js de lista de espera que coleta e-mail e valida com regex, sem persistência (TODO de salvar no banco) — `app/page.tsx` · `handleSubmit`
✓ Autenticação via quick-auth do Farcaster verificando JWT e retornando o FID do usuário — `app/api/auth/route.ts` · `verifyJwt`
✓ Provedor do OnchainKit da Coinbase configurado para a chain Base com MiniKit habilitado — `app/rootProvider.tsx` · `RootProvider`
✓ Metadados de frame do Farcaster gerados a partir da configuração do minikit para lançamento do miniapp — `app/layout.tsx` · `generateMetadata`
✓ Página de sucesso que compartilha um cast (post no Farcaster) via hook do MiniKit — `app/success/page.tsx` · `composeCastAsync`
✓ Manifest do Farcaster servido em .well-known usando helper oficial do MiniKit — `app/.well-known/farcaster.json/route.ts` · `withValidManifest`
✓ Configuração estática do miniapp com accountAssociation e campos de aparência — `minikit.config.ts` · `minikitConfig`

### moh4696/monsoon-rally — descartar

- Código: 48 arquivos, 81 KB; linguagens: js 30 arq., mjs 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop de renderização e registro de módulos de um jogo WebGL com Three.js (céu, terreno, carro, física, pós-processamento) — `src/main.js` · `boot`
✓ Áudio procedural de motor, cascalho e chuva com WebAudio, sincronizado ao estado do carro — `src/audio.js` · `makeEngineWave`
✓ Câmeras de jogo (chase, bonnet, cockpit, bumper e órbita fotográfica) — `src/cameras.js` · `carBasis`
✓ API de depuração determinística com visões nomeadas, warmup fixo e piloto automático para screenshots — `src/debug.js` · `autopilotStep`
✓ Fluxo de etapa do jogo: contagem regressiva, cronômetro, splits e recorde salvo em localStorage — `src/game.js` · `loadBest`
✓ Entrada de teclado com rampa de direção e ações de uma tecla via barramento de eventos — `src/input.js` · `idleFor`
✓ Pilha de pós-processamento com N8AO, bloom com clamp de firefly, FXAA e grade/vinheta em shader próprio — `src/post.js` · `GradeShader`
✓ Construção paramétrica da carroceria com texturas de pintura geradas em canvas — `src/car/body.js` · `sidePanel`

### moh4696/neuromap — descartar

- Código: 0 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore de arquivos está vazia (nenhum arquivo listado) — `(árvore vazia)` · `(nenhum símbolo)`
✗ Total de arquivos informado é 0 e tamanho 0 KB — `(cabeçalho do resumo)` · `(nenhum símbolo)`
✗ Nenhuma linguagem de programação detectada por bytes de código — `(cabeçalho do resumo)` · `(nenhum símbolo)`
✗ Nenhum trecho de código central foi extraído ('nenhum arquivo de código encontrado') — `(trechos)` · `(nenhum símbolo)`
✗ Não há arquivo de licença no repositório — `(cabeçalho do resumo)` · `(nenhum símbolo)`

### moh4696/nitro-rush — descartar

- Código: 20 arquivos, 70 KB; linguagens: js 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Jogo de corrida 3D em navegador com cena Three.js, câmera de perseguição e loop de quadros — `js/game.js` · `updatePlayer`
✓ Áudio sintetizado (motor, nitro, impactos) via Web Audio API, sem arquivos de áudio — `js/audio.js` · `noiseBuffer`
✓ Catálogo de carros com malhas low-poly geradas proceduralmente por extrusão de silhueta — `js/cars.js` · `buildCar`
✓ Pista fechada gerada de spline Catmull-Rom com rampas e painéis de boost — `js/track.js` · `buildTrack`
✓ HUD 2D desenhado em canvas sobre a cena WebGL (velocímetro, nitro, posições) — `js/hud.js` · `createHud`
✓ Corrida com 7 rivais e colocação calculada no estado do jogo — `js/game.js` · `buildRivalState`
✓ Vendorização completa do Three.js e addons de pós-processamento (bloom) — `vendor/addons/postprocessing/UnrealBloomPass.js` · `UnrealBloomPass`

### moh4696/spicy-bite — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem bytes de código em nenhuma linguagem: só HTML/CSS/JS estáticos e mídia — `README.md` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`
✗ Página única index.html com vídeos e imagens de divulgação (hero.webp, l1.mp4 a l3.mp4) — `index.html` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`
✗ Pasta assets/ contém apenas webp, css, js e mp4 de apresentação — `assets/site.js` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`
✗ Pasta docs/ com apenas imagens (anatomy.jpg, preview.jpg), sem documentação técnica — `docs/preview.jpg` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`
✗ Sem licença declarada e sem arquivos de build/teste (sem Cargo.toml, package.json etc.) — `PROMPT.md` · `não há símbolos de código no trecho (nenhum arquivo de código encontrado)`

### moh4696/tesla-lineup — descartar

- Código: 38 arquivos, 64 KB; linguagens: js 14 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Página de apresentação dos carros Tesla com navegação por stops (hero, c1, c2, c3) usando Three.js e animação de poses de câmera — `js/main.js` · `go`
✓ Definição de conteúdo estático da vitrine: lineup de 5 carros com textos e especificações, nada de API ou agente — `js/content.js` · `LINEUP`
✓ Cena 3D deserto/céu com shaders de ruído e iluminação, puramente visual — `js/scene.js` · `createWorld`
✓ Catálogo de construtores de modelos 3D dos carros (roadster, cybertruck, semi, modely, cybercab) — `js/cars/index.js` · `BUILDERS`
✓ Geração procedural da carroceria do Cybercab com loft de estações e shaders de pintura/vidro/portas — `js/cars/cybercab.js` · `cybercab`
✓ Modelagem facetada do Cybertruck com interior em x-ray e tonneau animado — `js/cars/cybertruck.js` · `cybertruck`
✓ Modelagem do Model Y com lofts suaves e cabine 3D — `js/cars/modely.js` · `modely`

### moh4696/the-desert — descartar

- Código: 36 arquivos, 2 KB; linguagens: mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP estático em Node que serve a pasta public com tabela de MIME types — `server.mjs` · `http.createServer`
✓ Proteção básica de path traversal comparando o caminho resolvido com a raiz antes de ler o arquivo — `server.mjs` · `startsWith(root + sep)`
✓ Suporte a requisições Range para streaming de vídeo .mp4 com resposta 206 parcial — `server.mjs` · `res.writeHead(206`
✓ Escuta apenas em 127.0.0.1 na porta definida por PORT (padrão 4173) — `server.mjs` · `server.listen`
✓ Build que apenas limpa dist e copia public para dist recursivamente — `scripts/build.mjs` · `await cp('public','dist',{recursive:true})`
✓ Repositório tem 36 arquivos, 2 KB de código mjs, dominated por imagens webp de produtos e prompts criativos; sem licença e sem código de agentes — `README.md` · `The Desert`

### mqyqingfeng/blog — descartar

- Código: 152 arquivos, 4 KB; linguagens: js 49 arq., vue 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Demos de debounce construídas em versões incrementais (throttle e cancel), código de tutorial de blog, não biblioteca — `demos/debounce/debounce5.js` · `debounce`
✓ Demo do módulo vm do Node mostrando criação de contexto isolado, apenas exemplo didático — `demos/node-vm/index.js` · `vm.createContext`
✓ Demo de Web Worker que conta iterações e usa postMessage, código de exemplo de artigo — `demos/web-worker/index.js` · `timedCount`
✓ Plugin VuePress mínimo para botão de copiar código, utilitário do próprio site do blog — `demos/VuePress/vuepress-plugin-code-copy/index.js` · `clientRootMixin`
✓ Demo de módulos ES6 com Sea.js, exemplo didático de carregamento de módulos — `demos/ES6/module/seajs/vender/main.js` · `add`
✗ Artigos em Markdown da série 'JavaScript深入' (this, escopo, protótipos, closures), conteúdo de texto, não código executável — `articles/深入系列文章/JavaScript深入之闭包.md` · `闭包`

### wyddmw/openread — descartar

- Código: 1016 arquivos, 29 KB; linguagens: py 412 arq., sh 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença; código traz cabeçalhos 'Copyright (c) Alibaba, Inc. and its affiliates.' (ms-swift é Apache-2.0 a montante, mas não confirmado neste tree))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Python que só despacha subcomandos (pt, sft, rlhf, deploy, export) para módulos internos via importlib e torchrun — `swift/cli/main.py` · `cli_main`
✓ Web UI de treinamento/inferência em Gradio que monta abas de treino, RLHF, GRPO, infer, export e eval — `swift/ui/app.py` · `SwiftWebUI`
✓ Runtime que gerencia tarefas lançadas por linha de comando, matando processos com pkill/taskkill via psutil — `swift/ui/llm_infer/runtime.py` · `kill_task`
✓ App de chat de inferência que sobe deploy do modelo e abre interface Gradio — `swift/llm/app/app.py` · `app_main`
✓ CLI do Megatron apenas reutiliza o dispatcher do swift apontando para módulos _megatron — `swift/cli/_megatron/main.py` · `cli_main`
✓ Runtime de avaliação que só reexpõe o Runtime de inferência com locale próprio — `swift/ui/llm_eval/runtime.py` · `EvalRuntime`
✓ Benchmarks de trajetória/LingoQA com juiz GPT para avaliar modelos treinados, não para operar agentes — `eval/LingoQA/benchmark/evaluate.py` · `evaluate`
