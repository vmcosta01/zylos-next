# Catálogo — lote 009

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 16 · descartar 30 · indisponível 4 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [23blocks-os/ai-maestro](https://github.com/23blocks-os/ai-maestro) | garimpar | Host TypeScript/Next.js de agentes orquestrados via tmux com código real e denso (subconsciente de memória, mensagens AMP assinadas, SDK de dispositivos com desafio Ed25519), mas stack e cobertura do plano limitam a utilidade direta ao zylos em Rust |
| 2 | [astral-sh/ruff](https://github.com/astral-sh/ruff) | garimpar | Linter Python maduro em Rust com pouco relevo para o núcleo de agentes do zylos, mas com mecanismos periféricos reaproveitáveis (mdtest, cache incremental, servidor LSP, renderização de diagnósticos). |
| 3 | [blackwell-systems/gcf-proxy](https://github.com/blackwell-systems/gcf-proxy) | garimpar | Código real e funcional em Go de proxy MCP bidirecional que re codifica respostas JSON de ferramentas em formato compacto (GCF) com dedup de sessão, delta e streaming por progress, mecanismo concreto para o objetivo de eficiência de tokens que o plano cobre apenas como meta (25.2) |
| 4 | [brijr/iris](https://github.com/brijr/iris) | garimpar | Ferramenta de captura de tela em Rust com pipeline CDP real (chromiumoxide) e servidor MCP via rmcp; mecanismo reaproveitável como ferramenta de navegador/captura para o zylos. |
| 5 | [dobermancore/doberman-core](https://github.com/dobermancore/doberman-core) | garimpar | Camada de autorização/governança para agentes (Python, não Rust) com mecanismos concretos — egress com limites de velocidade, taint por entidade, gate de turno, hooks fail-closed — que valem como referência para F14, mas a sobreposição com o plano é grande. |
| 6 | [emilkowalski/skills](https://github.com/emilkowalski/skills) | garimpar | O repositório é quase todo documentação/skills em Markdown para UI e animação (nada aproveitável), mas contém um único script real e autocontido de auditoria de layout shift com Playwright que é mecanismo concreto e reaproveitável. |
| 7 | [hackimov/turboquant-kv](https://github.com/hackimov/turboquant-kv) | garimpar | Implementação Python/C++ real e testada de quantização extrema de KV-cache (TurboQuant) com kernel Triton, mas é inferência/modelo em Python, fora do domínio Rust/agentes do zylos. |
| 8 | [henrikekblad/codelight](https://github.com/henrikekblad/codelight) | garimpar | Código real e bem testado, mas é um monitor de status/aprovação remota de agentes de código (Python/C++/JS), não orquestração — vale garimpar só os mecanismos de aprovação remota e presença de agente |
| 9 | [houtini-ai/houtini-lm](https://github.com/houtini-ai/houtini-lm) | garimpar | Servidor MCP real e bem escrito (TypeScript/Node) que conecta a endpoints locais OpenAI-compatíveis; código sólido, mas o papel central (servidor MCP de provedores locais) já é coberto pelo plano — valem só mecanismos pontuais. |
| 10 | [lewisliu007/full-page-screenshot](https://github.com/lewisliu007/full-page-screenshot) | garimpar | Script Node.js/CDP funcional e autocontido de captura de tela de página inteira com detecção de Chrome, estabilização de DOM de SPA e expansão de contêineres de scroll — mecanismo concreto, mas JS standalone sem licença e fora das fases de navegador/RAG do plano. |
| 11 | [quilrai/agentguard](https://github.com/quilrai/agentguard) | garimpar | Código Rust real e testado de compressão de saída de ferramentas/shell e leitura de arquivos com cache de sessão — mecanismo concreto de economia de tokens que o plano só tangencia (35.8), embora o app em si (desktop Tauri para hooks de Claude/Codex/Cursor) não sirva. |
| 12 | [raincherb/context-diamond](https://github.com/raincherb/context-diamond) | garimpar | Código Python real e testado de compressão determinística de contexto com orçamento de tokens, relatório de perdas e benchmark com portão de recall; não é Rust, então serve como referência de algoritmo, não como dependência. |
| 13 | [unslothai/unsloth](https://github.com/unslothai/unsloth) | garimpar | Código real e denso, mas é fine-tuning Python + Studio React/Tauri; o único núcleo reaproveitável ao zylos é o shell desktop Tauri em Rust (supervisão de backend, encerramento, bandeja), e a licença AGPL impede copiar código direto. |
| 14 | [uxkero/anydesign](https://github.com/uxkero/anydesign) | garimpar | Scripts Python reais e bem escritos de captura de site, extração de tokens CSS e verificação de contraste WCAG, úteis como ferramentas do agente mas fora do escopo central do plano |
| 15 | [ykdojo/claude-code-tips](https://github.com/ykdojo/claude-code-tips) | garimpar | Repositório de dicas/conteúdo do Claude Code com scripts shell reais, porém sem Rust e com licença proprietária (All Rights Reserved), tornando assimilação direta de código inviável; só conceitos aproveitáveis. |
| 16 | [zdk/lowfat](https://github.com/zdk/lowfat) | garimpar | Código Rust real e testado que comprime saída de comandos e conteúdo de arquivos para economizar tokens de LLM — mecanismo concreto e isolado que o plano cobre só de forma genérica (poda de resultados), sem a compressão por tipo de arquivo. |
| 17 | [agentlas-ai/agentlas-os](https://github.com/agentlas-ai/agentlas-os) | descartar | Projeto Python (não Rust) de skills/prompts em Markdown com CLIs auxiliares; os mecanismos concretos (busca híbrida RRF, memória curada por tickets, verificação de pacotes) já são cobertos pelo plano do zylos. |
| 18 | [angerybob/s2-moe](https://github.com/angerybob/s2-moe) | descartar | Fork do llama.cpp focado em MoE/self-speculative para Qwen (C++/CUDA), sem relação com agentes de IA em Rust; o zylos já consome llama.cpp via provedor OpenAI-compatível (F28A/28.6) e não precisa de modificações internas de inferência. |
| 19 | [anik-jha/moep](https://github.com/anik-jha/moep) | descartar | Kit de pesquisa em Python para podar especialistas de MoE (Qwen/GLM/Gemma) com PyTorch/llama-server; código real, mas sem relação com gateway de modelos, agentes, CLI ou cockpit do zylos em Rust. |
| 20 | [aws/aws-sdk-go-v2](https://github.com/aws/aws-sdk-go-v2) | descartar | SDK Go da AWS gerado por Smithy: código real e massivo, mas sem nenhum mecanismo aplicável ao plano do zylos (Rust, agentes, gateway, MCP/ACP) |
| 21 | [baihuajun24/spork](https://github.com/baihuajun24/spork) | descartar | Pesquisa de aceleração de decodificação speculative em Python sobre vLLM para benchmarks acadêmicos (BFCL/tau2/GAIA), sem nada reaproveitável no stack Rust do zylos |
| 22 | [buaa-oscar/remoe](https://github.com/buaa-oscar/remoe) | descartar | O repositório não tem nenhum código real: apenas um README.md, sem arquivos de código, sem licença e sem árvore utilizável; o veredito antigo GARIMPAR-FORTE baseado em números de llama.cpp não é sustentado por qualquer trecho de código. |
| 23 | [efficientmoe/moe-infinity](https://github.com/efficientmoe/moe-infinity) | descartar | Motor de inferência Python/C++/CUDA para MoE com offload de especialistas; mecanismo de GPU sem relação com o código Rust de agentes do zylos e não coberto como peça aproveitável pelo plano. |
| 24 | [emaynard/claude-family-history-research-skill](https://github.com/emaynard/claude-family-history-research-skill) | descartar | Repositório sem nenhum código: é só documentação e templates Markdown de uma skill de pesquisa genealógica, nada reaproveitável ao zylos. |
| 25 | [facebook/litho](https://github.com/facebook/litho) | descartar | Litho é um framework declarativo de UI para Android em Kotlin/Java/C++ (com Yoga), sem qualquer relação com agentes de IA, orquestração ou Rust; nada reaproveitável ao zylos. |
| 26 | [fighoture/moe_unsupervised_pruning](https://github.com/fighoture/moe_unsupervised_pruning) | descartar | Pesquisa acadêmica de poda de especialistas MoE em Python (DeepSeek-V2/Qwen1.5-MoE) com LoRA/SFT; sem licença, sem Rust, irrelevante para agentes e com risco jurídico (cópias de modeling de terceiros). |
| 27 | [frankfava/ai-skill--create-mvp](https://github.com/frankfava/ai-skill--create-mvp) | descartar | Sem código real: é só um conjunto de prompts em Markdown (skill do Claude Code) com dois scripts shell de instalação/empacotamento, nada reaproveitável para um projeto Rust de agentes. |
| 28 | [glanceapp/glance](https://github.com/glanceapp/glance) | descartar | Dashboard pessoal em Go com widgets de RSS/relógio/previsão do tempo; nada de memória, RAG ou agentes, além de ser outra linguagem (Go) e AGPL. |
| 29 | [home-assistant/os-agent](https://github.com/home-assistant/os-agent) | descartar | Agente de sistema D-Bus específico do Home Assistant OS (Go), sem relação com agentes de IA; nada reaproveitável ao plano. |
| 30 | [human-agent-society/reef](https://github.com/human-agent-society/reef) | descartar | Plataforma Python (não Rust) de loop de treinamento RL/evolução de harness e modelo, domínio alheio ao zylos; código real e bem-feito, mas quase nada reaproveitável num projeto de agentes em Rust. |
| 31 | [icsetepa44/tide](https://github.com/icsetepa44/tide) | descartar | Pipeline Python específico de OCR e extração de leis aduaneiras de Bangladesh com Gemini, sem componente Rust reutilizável e fora do escopo do plano zylos. |
| 32 | [ikawrakow/ik_llama.cpp](https://github.com/ikawrakow/ik_llama.cpp) | descartar | Motor de inferência C++ (fork avançado de llama.cpp) com código real e MIT, mas o zylos já consome servidores llama.cpp-compatíveis como provedor local e não deve embutir um engine próprio. |
| 33 | [jianshuod/ipi-exposure-signal](https://github.com/jianshuod/ipi-exposure-signal) | descartar | Pesquisa acadêmica em Python para treinar sondas de estados internos (hidden states) em modelos via patches no vLLM — nada reaproveitável para um projeto Rust de agentes. |
| 34 | [jjesusfilho/stj](https://github.com/jjesusfilho/stj) | descartar | Pacote R de web scraping do STJ sem trechos de código verificáveis nesta triagem (nenhum arquivo central com trecho), e domínio jurídico-brasileiro sem relação com o código Rust do zylos; nada reaproveitável. |
| 35 | [karpathy/tf-agent](https://github.com/karpathy/tf-agent) | descartar | Script de tutorial de TF1 de 2017 para RL em Atari (gym), sem relação com agentes de IA/LLM nem código reaproveitável ao zylos. |
| 36 | [microsoft/bitnet](https://github.com/microsoft/bitnet) | descartar | Código real de kernels C++/CUDA e tooling Python para inferência local de modelos ternarizados BitNet, mas é um runtime de inferência pesado em C/C++ (ggml), não um mecanismo reaproveitável em Rust para agentes. |
| 37 | [nvidia/garak](https://github.com/nvidia/garak) | descartar | Código real e maduro, mas é um framework Python de red-team/scan de vulnerabilidades de LLM, sem mecanismo reaproveitável em Rust que o plano do zylos não cubra já com seus próprios testes e evals. |
| 38 | [nvidia/kvpress](https://github.com/nvidia/kvpress) | descartar | Biblioteca Python de compressão de cache KV para transformers/PyTorch, mecanismo intrínseco à inferência de modelos locais — o zylos consome provedores prontos e nada no plano cobre ou precisa de compressão KV implementada em Python. |
| 39 | [openbmb/arclight](https://github.com/openbmb/arclight) | descartar | Motor de inferência LLM em C++ puro para CPU (NNML, NUMA, GGUF, tensor parallelism) — código real e competente, mas é uma reimplementação de inference engine que não integra com o stack Rust do zylos nem cobre lacuna que o plano não trate via provedores locais existentes. |
| 40 | [pleasedodisturb/awesome-llm-token-optimization](https://github.com/pleasedodisturb/awesome-llm-token-optimization) | descartar | É uma lista curada (awesome-list) de docs com um único script bash de portão de inclusão de entradas; não há código de otimização de tokens, e o plano do zylos já cobre eficiência de tokens (25.2, 35.8, 37.7). |
| 41 | [priyanka25aug/llm-failure-taxonomy](https://github.com/priyanka25aug/llm-failure-taxonomy) | descartar | É um dataset/artigo acadêmico com classificadores Python de incidentes de LLM; nada de agentes/Rust e o plano já cobre governança, rastro e orçamento de falha com mecanismos próprios. |
| 42 | [rampstackco/claude-skills](https://github.com/rampstackco/claude-skills) | descartar | Catálogo de skills em Markdown para marketing/branding com scripts de build/portabilidade próprios; nada do código é mecanismo reaproveitável para o Rust do zylos. |
| 43 | [sjtu-ipads/powerinfer](https://github.com/sjtu-ipads/powerinfer) | descartar | Motor de inferência LLM esparsa em C++/CUDA (fork do llama.cpp) — código real, mas escopo e linguagem distantes do zylos e o plano já cobre provedores locais via llama.cpp/vLLM. |
| 44 | [trevin-creator/autoresearch-mlx](https://github.com/trevin-creator/autoresearch-mlx) | descartar | É um pipeline de pré-treinamento GPT em MLX/Python para Apple Silicon (dados, tokenizador BPE, treino e portão de significância) — nada relacionado a agentes de IA, gateway, CLI, cockpit ou qualquer área do zylos. |
| 45 | [vectara/awesome-agent-failures](https://github.com/vectara/awesome-agent-failures) | descartar | Repositório só de documentação (estudos de caso e taxonomia de falhas de agentes), sem nenhum código executável em nenhuma linguagem. |
| 46 | [voltagent/awesome-ai-agent-papers](https://github.com/voltagent/awesome-ai-agent-papers) | descartar | Não há código algum: é apenas uma lista de links para papers (README), sem qualquer mecanismo implementável. |
| 47 | [holi-lab/tribench-ko](https://github.com/holi-lab/tribench-ko) | indisponível | repositório inexistente ou privado |
| 48 | [lizonghang/prima.cpp](https://github.com/lizonghang/prima.cpp) | indisponível | repositório inexistente ou privado |
| 49 | [roseval/juru-7b](https://github.com/roseval/juru-7b) | indisponível | repositório inexistente ou privado |
| 50 | [unicamp-dl/br-taxqa-r](https://github.com/unicamp-dl/br-taxqa-r) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### 23blocks-os/ai-maestro — garimpar

- Código: 2580 arquivos, 784 KB; linguagens: ts 594 arq., tsx 210 arq., mjs 88 arq., sh 39 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões a garimpar: o escalonamento por hash para espalhar manutenção de memória após reboot (útil ao F22/F20), a troca desafio-resposta Ed25519 do SDK de dispositivos (ressoa com 35.4 e 32.12) e o mapeamento de modos de permissão nomeados (37.4). A arquitetura 'subconsciente' com intervals adaptativos por atividade é ideia aproveitável para o daemon. O código em si (tmux, Next.js, cozo) não é reaproveitável.
- Já no plano: F22 (memória semântica), 35.4 (assinatura Ed25519), 37.4 (modos de permissão nomeados), 34.13 (hibernação de sessões), 32.6 (aprendizado em segundo plano)

✓ Classe de subconsciente roda em segundo plano por agente, com temporizadores adaptativos (ativo/ocioso/desconectado), escalonamento por hash do agentId para evitar rajada após reboot e consolidação de memória agendada por hora do dia — `lib/agent.ts` · `AgentSubconscious`
✓ SDK de dispositivos implementa troca criptográfica com desafio de 48 hex, pacotes selados com assinatura Ed25519 sobre domínio de separação 'ai-maestro-device/1', verificação de resposta correlacionada e limite de tamanho de resposta — `lib/device-sdk/index.mjs` · `exchange`
✓ Modos de permissão nomeados do agente (supervised, planOnly, trustEdits, smartAuto, fullAutonomy) mapeados para a flag --permission-mode da CLI do Claude Code — `types/agent.ts` · `PERMISSION_MODE_TO_CLI`
✓ Servidor com guardas de origem, mata PTY em duas fases (SIGTERM com fallback SIGKILL após verificação de existência), limpeza de PTY órfãs a cada 5 minutos e guard de crash que loga uncaughtException sem derrubar o processo — `server.mjs` · `killPtyProcess`
✓ Ferramentas de mensagem (inbox/read/reply/send) executam scripts AMP via execFile com argv, texto livre só por stdin para evitar injeção de opção, validação de destinatário e corte de saída com aviso de parcial — `scripts/pi/ai-maestro-amp/core.mjs` · `runTool`
✓ Módulo de memória de longo prazo com criação, embedding, reforço, ligação e promoção de memórias em tiers, além de busca por tipo (fatos, preferências, padrões, decisões) — `lib/memory/index.ts` · `consolidateMemories`
✓ Parser unificado de RAG que detecta tipo de projeto por arquivos marcadores (package.json, Gemfile, requirements.txt) e escolhe parser por linguagem e framework — `lib/rag/parsers/index.ts` · `detectProjectType`
✓ Estado vivo de agentes Codex/Copilot derivado dos eventos de turno no próprio transcript JSONL, sem depender de hook do host — `server.mjs` · `codexLiveStatus`

### astral-sh/ruff — garimpar

- Código: 11364 arquivos, 64 KB; linguagens: rs 1909 arq., py 1014 arq., tsx 31 arq., sh 16 arq., ts 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mdtest é um modelo concreto para o item 34.2 (testes de regressão a partir de fixtures gravadas em Markdown) e para avaliar skills/rules em arquivo. O servidor LSP e o ruff_db apóiam o item 37.18 (inteligência de código via LSP). O renderizador de snippets serve para a saída de diagnósticos do cockpit/CLI.
- Já no plano: parcial: 34.2, 37.18 (LSP); mdtest e renderização de diagnósticos não cobertos

✓ Framework mdtest executa suítes de teste escritas em blocos de Markdown com asserções inline de erro, filtro por variável de ambiente e atualização de snapshots inline — `crates/mdtest/src/lib.rs` · `run`
✓ Servidor embutido no binário CLI (LSP) com resolução de preview e confiança de workspace — `crates/ruff/src/lib.rs` · `server`
✓ Cache de projeto em disco por raiz de projeto para lints incrementais — `crates/ruff_cache/src/lib.rs` · `cache_dir`
✓ Banco de dados incremental baseado em Salsa com controle de revisões, arquivos e sistema de arquivos injetável — `crates/ruff_db/src/lib.rs` · `Db`
✓ Renderizador de diagnósticos com snippets, annotations, patches sugeridos e normalização de strings não confiáveis — `crates/ruff_annotate_snippets/src/lib.rs` · `normalize_untrusted_str`
✓ CLI com múltiplos formatos de saída (json, sarif, junit, gitlab) e expansão de arquivos de resposta @path — `crates/ruff_command_line/src/lib.rs` · `expand_args`
✓ CLI roda em modo watch com detecção de mudança de código versus configuração via notify — `crates/ruff/src/lib.rs` · `change_detected`

### blackwell-systems/gcf-proxy — garimpar

- Código: 50 arquivos, 51 KB; linguagens: go 7 arq., sh 4 arq., py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de compressão de contexto com dedup de sessão e delta por ferramenta serve diretamente ao item 25.2 (eficiência de tokens) e poderia envolver o transporte MCP do gateway (27A, 37.16), que hoje não tem camada de re codificação de respostas. Os números reivindicados (79%/63%) vêm da propaganda; o mecanismo, porém, é verificável no código e a lógica de cache de payload versus cache de saída com sessão ativa é um detalhe sutil que vale o estudo.
- Já no plano: parcial: 25.2 (meta de eficiência de tokens) e 27A/37.16 (transporte e cliente MCP) cobrem o entorno, mas nenhum item cobre re codificação compacta de respostas de ferramenta com dedup/delta

✓ Proxy stdio que faz spawn do servidor MCP como subprocesso, lê linha a linha do stdout e reescreve blocos text de tool results, convertendo JSON para GCF e decodificando GCF nos argumentos de tools/call na direção inversa — `main.go` · `rewriteResponse`
✓ Rewriter com cache de respostas por hash, payloadCache para re codificar com estado de sessão, e detecção de GCF já presente (GCF profile=graph) para aplicar delta ou dedup — `rewriter.go` · `RewriteToolResult`
✓ Delta encoding: compara payload atual com o anterior por ferramenta e envia só símbolos e arestas removidos/ adicionados, com heurística de só enviar se mudanças < 60% dos símbolos — `rewriter.go` · `tryDelta`
✓ Frontend HTTP que serve MCP via Streamable HTTP com resposta SSE ou JSON conforme o Accept, e rota /health — `frontend_http.go` · `HTTPFrontend`
✓ Backend HTTP que fala com servidor MCP remoto, gerencia Mcp-Session-Id e faz parse de SSE em mensagens JSON-RPC — `backend_http.go` · `HTTPBackend`
✓ Notificações de progresso JSON-RPC (notifications/progress) usadas para transmitir fragmentos GCF parciais ao cliente durante a conversão — `jsonrpc.go` · `makeProgressNotification`
✓ Estatísticas acumuladas por chamada (bytes JSON vs GCF, cache hits, símbolos, arestas) com sumário e escrita em arquivo para hooks — `stats.go` · `Stats`
✓ Teste de economia que roda um servidor MCP mock e mede a redução de bytes/tokens com e sem o proxy — `test.sh` · `extract_text`

### brijr/iris — garimpar

- Código: 15 arquivos, 65 KB; linguagens: rs 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A pipeline de captura de src/capture.rs (settle, lazy-load, retina, elemento/full-page) pode virar ferramenta de navegador/captura do zylos e alimentar o RAG multimodal do item 34.7 e o navegador do desktop (F19.G/32.14). O padrão de servidor MCP em rmcp (sessão compartilhada, Semaphore, structured_content) serve de referência para o 27A/37.16.
- Já no plano: parcial: 27A/37.16 (servidor/cliente MCP) e 34.7 (RAG multimodal) cobrem parte, mas nenhuma fase cobre captura de tela de página viva como ferramenta nativa

✓ CLI de captura de telas com modos viewport, página inteira e elemento por seletor, capturas concorrentes com buffer_unordered — `src/main.rs` · `run_capture`
✓ Sessão de navegador Chromium gerenciada via chromiumoxide com perfil temporário único limpo no Drop e laço de eventos CDP tolerante a erros de Serde — `src/capture.rs` · `Session::launch`
✓ Pipeline de captura que aplica override de métricas de dispositivo, user agent (com scrub de HeadlessChrome), emulação de prefers-color-scheme dark, JS de settle/scroll e espera por seletor — `src/capture.rs` · `CaptureMode::Element`
✓ Validação da requisição MCP: conflito full_page vs selector, padding exige selector, extensão de saída define o formato — `src/mcp.rs` · `CaptureRequest`
✓ Encerramento limpo do servidor MCP com cancellation_token e tratamento do travamento do reader stdio bloqueante — `src/mcp.rs` · `shutdown_signal`
✗ Servidor MCP sobre stdio com rmcp expondo a ferramenta capture, com ContentBlock de imagem base64 e structured_content tipado — `src/mcp.rs` · `IrisServer::capture_image`
✗ Reutilização de sessão do navegador com pool de 4 permissões (Semaphore), checagem de saúde e descarte da sessão morta por comparação de ponteiro — `src/mcp.rs` · `McpState::session`

### dobermancore/doberman-core — garimpar

- Código: 604 arquivos, 443 KB; linguagens: py 159 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de design para F14/F15: canonização de caminhos fail-closed antes de casar globs de política, egress com limites de velocidade (fan-out/rajada/volume), memória comportamental com poda e wipe protegido, e hooks de host que falham fechado. Não aproveita código direto (Python vs Rust), mas os mecanismos taint por entidade e o benchmark de injeção (tests/benchmarks) podem inspirar itens novos.
- Já no plano: F14 (14.2, 14.3, 14.7), F15 (15.x), 32.1, 32.8 cobrem egress, injeção, políticas declarativas e aprovação; o gate de turno decai no F37.3; benchmarks de injeção não têm item dedicado

✓ Proxy MCP que se põe na frente de um servidor de ferramentas e emite veredito JSON-RPC no stdout, com logs mandados só ao stderr para não corromper o protocolo — `src/doberman/cli/main.py` · `serve`
✓ Filtro de saída com limites de rajada/fan-out/volume que alimentam políticas de velocidade — `src/doberman/egress/velocity.py` · `VelocityThresholds`
✓ Canonizador único de caminhos que resolve symlinks/dot-dot, é insensível a caixa e marca escapes_root para falhar fechado — `src/doberman/canonical.py` · `canonicalize`
✓ Memória comportamental por entidade com wipe protegido por fator de posse e poda por retenção — `src/doberman/storage/memory.py` · `reset_memory`
✓ Dashboard local Starlette com fila de aprovação/deny via tabela SQLite e SSE, token bearer de uso único — `src/doberman/dash/app.py` · `create_app`
✓ Bridge para host agente que registra hook before_tool_call e falha fechado (bloqueia) em qualquer erro de spawn/timeout — `adapters/openclaw/index.js` · `askDoberman`
✓ Regras de decisão em módulos separados (comandos, segredos, destinos, limites de papel) com arquivo de benchmark contra injeção — `src/doberman/engine/rules/commands.py` · `DestructiveCommandRule`

### emilkowalski/skills — garimpar

- Código: 43 arquivos, 13 KB; linguagens: cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O script shifts.cjs serviria como ferramenta de auditoria visual do cockpit web (F23) e do navegador do rastreador: medir CLS e shifts de layout com vídeo antes/depois, relatório legível por agente e login manual sem expor senha. O formato 'relatório legível por agente com seletores em vez de texto' combina com os testes de navegador por aba (23.4). As skills de animação em si não servem.
- Já no plano: não

✓ Script injeta na página um observador de PerformanceObserver de layout-shift que registra tempo, valor e elementos que se moveram (descritos por seletor, nunca por texto), rodando antes dos scripts da página via addInitScript — `skills/fix-layout-shift/scripts/shifts.cjs` · `observeShifts`
✓ Calcula a pontuação CLS como a maior janela de sessão de shifts sem input recente (shifts a menos de 1s, janela de até 5s), imitando o Chrome — `skills/fix-layout-shift/scripts/shifts.cjs` · `cls`
✓ Mede cada rota em larguras mobile e desktop com cache desabilitado, throttling de rede (CDP Network.emulateNetworkConditions) e de CPU, gravando vídeo de cada carregamento — `skills/fix-layout-shift/scripts/shifts.cjs` · `measure`
✓ Gera relatórios em JSON e Markdown com tabela por página (CLS, contagem de shifts, se moveu elemento interativo, after input) e lista detalhada dos movimentos com retângulos de antes/depois — `skills/fix-layout-shift/scripts/shifts.cjs` · `writeReport`
✓ Funciona como CLI com subcomandos: run (medir rotas e fluxos configurados em shifts.config.cjs), compare (junta vídeos antes/depois via ffmpeg) e login (sesso manual gravada em storageState, senha nunca passa pelo script nem pelo agente) — `skills/fix-layout-shift/scripts/shifts.cjs` · `run`
✓ Suporta fluxos pós-interação: passos assíncronos por página (ex.: formulário com erro) com rótulo de fase ('load' vs 'flow') para distinguir shifts de carregamento dos causados por interação — `skills/fix-layout-shift/scripts/shifts.cjs` · `login`
✓ Todo o resto do repositório (42 dos 43 arquivos) são SKILL.md, RECIPES.md, CATÁLOGOS e cheatsheets em Markdown sobre animação, gestos e design de UI, sem código executável além do shifts.cjs — `skills/fix-layout-shift/scripts/shifts.cjs` · `compare`

### hackimov/turboquant-kv — garimpar

- Código: 54 arquivos, 110 KB; linguagens: py 21 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de compressão agressiva de KV/contexto (quantização ~3 bits com preservação de top-1 de atenção) poderia inspirar a compressão de contexto e a memória em camadas do zylos (F22, itens 35.8 e 34.20), e o benchmark proxy de needle-in-a-haystack é um teste barato de qualidade de compactação. Mas o código em si é Python/PyTorch com Triton e CUDA — nada é diretamente reaproveitável no Rust do zylos.
- Já no plano: 35.8 e 34.20 cobrem compressão/compactação e memória em camadas; 22.x cobre memória semântica/RAG; nada cobre quantização de KV especificamente

✓ Implementa o algoritmo 2 do TurboQuant (quantização MSE por rotação Π + QJL no resíduo) com cache de centróides Max-Lloyd em float64 — `turboquant/core.py` · `TurboQuantProd`
✓ Calibra centróides por k-means 1D sobre amostras de KV projetadas, com modos paper_pow2 e ternary_158 — `turboquant/calibration.py` · `calibrate_turboquant_from_tensor`
✓ Integra com o Cache do Hugging Face transformers: camada que armazena KV comprimido e decodifica no acesso, com modo híbrido float — `turboquant/hf_cache.py` · `TurboQuantCacheLayer`
✓ Atenção fundida multi-arquitetura sobre camada de cache comprimido com fallback SDPA em MPS e retorno ao forward stock quando há softcapping (Gemma2) — `turboquant/hf_fused_attention.py` · `_turboquant_fused_attention_forward`
✓ Kernels de atenção quantizada/fundida em Triton com empacotamento KV paginado — `turboquant/kernels/fused_attention.py` · `pack_dense_kv_to_paged`
✓ Benchmarks proxy (top-1 preservation e MSE de scores) em vez de benchmarks reais com LLM — `benchmarks/needle_in_a_haystack_simple.py` · `needle_trial`
✓ Índice vetorial próprio incluído no pacote — `turboquant/search.py` · `VectorIndex`
✗ Loader C++ do sidecar TQMeta para llama.cpp com patches documentados — `integrations/llama_cpp/reference/turboquant_sidecar_loader.cpp` · `turboquant_sidecar_loader`

### henrikekblad/codelight — garimpar

- Código: 138 arquivos, 246 KB; linguagens: py 37 arq., kt 11 arq., cpp 6 arq., h 5 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O protocolo de aprovação remota (pedidos pendentes com HMAC por desafio e resposta por D-Bus/WebSocket) serve de referência para os itens 15.8 (aprovação fora do cockpit) e 35.3/35.5 (cartões ao humano e check-ins proativos). O monitor de uso/cotas por agente e a presença com detecção de 'ninguém em casa' informam 31.6 e 34.13. O parsing de transcripts de agentes externos (Claude/Codex) é útil para 27.9/27.10 (delegação e diagnóstico).
- Já no plano: Parcial: 15.8, 27.9/27.10, 31.6 e 35.3/35.5 cobrem o essencial; os mecanismos de desafio HMAC para clientes leves e o parsing de transcripts de agentes externos não estão cobertos

✓ Daemon em Python que agrega status de múltiplos agentes (Claude, Codex, Copilot, Cursor, Grok, OpenCode) via registro de agentes com descoberta modular — `companion/codelight.py` · `AgentRegistry`
✓ Aprovação remota de permissões e respostas a perguntas do agente com pedidos pendentes, timeout e teto de espera de hook — `companion/codelight.py` · `PendingRequests`
✓ Hub WebSocket que difunde status para todos os clientes (widget Android, extensão GNOME, tela ESP8266) — `companion/codelight_core/ws_server.py` · `CodelightWebsocketHub`
✓ Interface D-Bus com métodos RespondPermission/RespondQuestion/ExtendRequest/Announce para aprovar execuções de agente pela notificação do desktop — `gnome-extension/extension.js` · `CodelightExtension`
✓ Autenticação do dispositivo por desafio HMAC-SHA256 com nonce, sem transmitir o segredo — `screen/src/main.cpp` · `hmacHex`
✓ Extração de cotas/limites de uso (percentual de sessão e janela semanal) direto dos transcripts JSONL do Codex — `companion/codelight_core/agents/codex.py` · `usage_from_rollout`
✓ Parser de transcript que normaliza mensagens e chamadas de ferramenta (oculta argumentos de transporte) em linhas role/texto — `companion/test_codelight.py` · `TranscriptParserTests`
✓ Estado central de sessões com janelas de ociosidade por estado (working/waiting) e persistência do último agente ativo — `companion/codelight_core/state.py` · `CodelightState`

### houtini-ai/houtini-lm — garimpar

- Código: 53 arquivos, 228 KB; linguagens: mjs 9 arq., ts 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Mecanismos pontuais para o gateway de provedores locais (F28A) e eficiência de tokens (25.2): recuperação do limite real de contexto a partir de erros 400, ajuste linear de TTFT/prefill para dimensionar orçamento de saída, e o lock entre processos para serializar inferência num único modelo local. A leitura com allowlist de raízes e symlink-resolve também serve ao perfil de ferramenta do F14.2. O núcleo servidor MCP em si não serve — já coberto por 27A e 27.2.
- Já no plano: 27A/27.2 (servidor MCP de provedores locais), 28.3 (capacidades do modelo), 28.5 (descoberta automática), 25.2 (eficiência de tokens, parcialmente); o lock entre processos e o parse de overflow de contexto não estão cobertos

✓ Implementa um servidor MCP completo via stdio com ferramentas de chat, tarefas de código, descoberta de modelos, recursos e streaming com progress keepalive — `src/index.ts` · `StdioServerTransport`
✓ Lock advisory de inferência entre processos com token por aquisição, roubo por idade/PID morto, classificação de falha de leitura (missing/garbled/unreadable) e fail-open com prazo limitado — `src/inference-lock.ts` · `acquireInferenceLock`
✓ Recupera o limite real de contexto e o teto de saída a partir das mensagens de erro 400 de vLLM/OpenAI/llama.cpp e recalcula o orçamento de max_tokens para retry — `src/context-overflow.ts` · `parseContextOverflow`
✓ Cache de perfis de modelo em SQLite (node:sqlite, WAL) com enriquecimento do HuggingFace, detecção de thinking e estatísticas de desempenho por modelo acumuladas entre sessões; quarentena de banco corrompido — `src/model-cache.ts` · `CachedModelProfile`
✓ Interpreta o /model/info de um roteador LiteLLM para mapear alias→modelo upstream, modo (chat/embedding/outros) e limites reais de tokens de entrada/saída — `src/litellm.ts` · `parseModelInfo`
✓ Estimativa de pré-checagem de prefill com ajuste linear de TTFT por tokens e critério de confiança que só recusa chamada em extrapolação justificada — `src/model-cache.ts` · `fitPrefillLinear`
✓ Helpers puros para orçamento de saída, validação de sampling por faixa, preparação de JSON Schema estrito para OpenAI e redação de segredos em URL — `src/pure.ts` · `capOutputBudget`
✓ Guardas de leitura de arquivos para ferramentas de código: teto por arquivo e allowlist de raízes com resolução de symlink para evitar fuga de contexto — `src/index.ts` · `readGuardedFile`

### lewisliu007/full-page-screenshot — garimpar

- Código: 3 arquivos, 34 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: As técnicas de estabilização de DOM de SPA e expansão de contêineres de scroll são diretamente úteis para o navegador/ferramentas web do zylos (captura de página inteira para RAG multimodal 34.7, rastreador 34.6 e证据 visual). A descoberta do Chrome via DevToolsActivePort também serve ao modo navegador do desktop (F19.G/32.14).
- Já no plano: parcialmente: 34.6/34.7 (leitura de sites e RAG multimodal), 32.13/32.14 (navegador/terminais), mas a captura de página inteira via CDP não está coberta explicitamente

✓ Descobre o Chrome lendo o arquivo DevToolsActivePort por plataforma (macOS/Linux/Windows) e sondando portas de debug comuns (9222, 9229, 9333) via conexão TCP — `scripts/full-page-screenshot.mjs` · `discoverChrome`
✓ Comunicação com o Chrome DevTools Protocol por WebSocket com mapa de promessas pendentes e timeout por chamada — `scripts/full-page-screenshot.mjs` · `send`
✓ Espera a página carregar (readyState=complete) e estabiliza SPAs contando elementos do DOM até 3 verificações consecutivas sem mudança — `scripts/full-page-screenshot.mjs` · `waitForLoad`
✓ Expande contêineres internos com overflow auto/scroll, rolando para disparar lazy-loading e removendo max-height/overflow com !important antes de medir a altura real — `scripts/full-page-screenshot.mjs` · `captureFullPage`
✓ Mede a altura do conteúdo com Page.getLayoutMetrics, define o viewport via Emulation.setDeviceMetricsOverride com teto de 8000px e usa captureBeyondViewport — `scripts/full-page-screenshot.mjs` · `captureFullPage`
✓ Modos de operação documentados: verificação de ambiente, listagem de abas abertas como JSON e captura por URL ou targetId — `scripts/full-page-screenshot.mjs` · `getDevToolsActivePortPaths`
✓ Injeção de CSS customizado antes da captura (ex.: esconder sidebars) — `scripts/full-page-screenshot.mjs` · `captureFullPage`
✗ Repositório é só uma skill empacotada (3 arquivos, 34 KB, sem código Rust e sem arquivo de licença) — `SKILL.md` · `SKILL.md`

### quilrai/agentguard — garimpar

- Código: 164 arquivos, 88 KB; linguagens: rs 90 arq., js 13 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Os módulos de compressão (shell_compression com padrões por comando, compression com SearchCompressor/DiffCompressor/ToolCrusher e cache por hash) e o ctx_read (refs de arquivo estáveis com cache de sessão) são diretamente aproveitáveis como crate para poda de resultados de ferramentas, sustentando os itens 25.2 e 35.8. O resto (Tauri, hooks de IDEs, DLP demo) não serve.
- Já no plano: 25.2 (eficiência de tokens) e 35.8 (poda de resultados) tangenciam; o mecanismo concreto de compressão por padrão + cache não está detalhado em nenhum item

✓ Compressão de saída de comandos shell por padrões específicos de ~45 ferramentas (git, cargo, kubectl, grep etc.), com testes unitários — `src-tauri/src/shell_compression/patterns/mod.rs` · `compress_output`
✓ Pipeline avançado que classifica conteúdo (diff unificado, saída de grep, JSON) e roteia ao compressor adequado, com limiar de 80 tokens — `src-tauri/src/compression/mod.rs` · `try_advanced_compress`
✓ Cache de compressão por hash de conteúdo em SQLite, com reutilização de resultado comprimido — `src-tauri/src/compression/compression_cache.rs` · `get_compressed`
✓ Leitura de arquivos com cache de sessão, refs estáveis (F1, F2...) e modos full/diff/lines:N-M, portada do lean-ctx — `src-tauri/src/ctx_read/mod.rs` · `ReadResult`
✓ Servidor HTTP local (axum) que recebe hooks de Claude Code, Codex e Cursor e comprime saída capturada em PostToolUse — `src-tauri/src/server.rs` · `cli_compression_handler`
✓ Compressão de saída já capturada sem reexecutar comando, para hooks pós-ferramenta — `src-tauri/src/shell_compression/mod.rs` · `compress_captured_output`
✓ Contabilidade de tokens original/comprimido/economizado exposta em cabeçalhos HTTP (X-Tokens-Saved) e logado em banco — `src-tauri/src/server.rs` · `tokens_saved`
✓ App é um desktop Tauri com bandeja e dashboard JS; a parte de DLP/governança é demo, não motor de execução de agentes — `src-tauri/src/lib.rs` · `run`

### raincherb/context-diamond — garimpar

- Código: 58 arquivos, 65 KB; linguagens: py 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de facetas determinísticas, relatório de perdas auditável, benchmark com recall de sinais e compressão adaptativa por modelo enriqueceriam a compactação de contexto (35.8, 37.6) e o RAG (F22) como referência de algoritmo e de critérios de avaliação. Não serve como dependência direta: é Python, enquanto o zylos é Rust.
- Já no plano: 35.8 e 37.6 cobrem compactação de contexto e 22.3 a busca híbrida, mas nenhum item prevê relatório de perdas auditável, benchmark de recall de sinais ou compressão em cascata como método

✓ Compressor determinístico que fatia texto em shards por frase, classifica em facetas (pulse, goal, constraints, decisions, facts, state, open_loops, glossary) e monta cápsulas dentro de um orçamento de tokens — `src/context_diamond/compressor.py` · `ContextDiamondCompressor`
✓ Detecção de faceta por regras: prefixos explícitos (decision:, risk:, state:), palavras-chave em inglês e russo e regex de código/caminho — `src/context_diamond/extractors.py` · `detect_facet`
✓ Compressão adaptativa que escolhe o orçamento pela janela de contexto do modelo alvo, com pass-through quando o texto já cabe — `src/context_diamond/adaptive.py` · `AdaptiveCompressor`
✓ Compressão em cascata com níveis progressivamente mais estritos, pesos por faceta e proveniência (sha256) pinada no original — `src/context_diamond/cascade.py` · `CascadeCompressor`
✓ Relatório de perdas auditável com itens mantidos/omitidos por faceta e preview dos omitidos — `src/context_diamond/compressor.py` · `LossReport`
✓ Benchmark determinístico contra baselines de corte head/tail, medindo recall de sinais (constraints, decisions, risks) com portão mínimo que falha o processo — `src/context_diamond/benchmark.py` · `recall_failures`
✓ Middleware de compressão automática para chat com estatísticas — `src/context_diamond/middleware.py` · `AutoCompressMiddleware`
✗ Servidor MCP que expõe a compressão como ferramenta, mais comando `repo` que comprime estado do repositório e arquivos alterados em cápsula — `src/context_diamond/mcp_server.py` · `mcp_server`

### unslothai/unsloth — garimpar

- Código: 13231 arquivos, 461 KB; linguagens: ts 1795 arq., py 1657 arq., tsx 817 arq., rs 57 arq., sh 52 arq.; licença detectada: AGPL (modelo: AGPL-3.0-only (headers SPDX em todos os arquivos; incompatível com uso como código copiado no zylos))
- Serve ao zylos: Como referência (não como dependência, por causa da AGPL): o desenho do shell Tauri — lease do processo backend, Job Object no Windows, encerramento em dois sinais e preferências em arquivos de marcador — ilumina o F19 e o F20 do zylos. As sondas de hardware/processo do backend também dialogam com o 34.17b (detectar hardware e sugerir modelo local).
- Já no plano: F19 (app desktop), F20 (daemon/supervisor), 34.17b (detecção de hardware) já cobrem os mecanismos aproveitáveis; não há item sobre fine-tuning, que foge do escopo

✓ Backend FastAPI/uvicorn do Studio com sonda de GPU/CPU cacheada (TTL de 10 s) e leitura de árvore de processos para RSS de filhos como llama-server — `studio/backend/main.py` · `_process_tree_rss_mb`
✓ Ponto de entrada do backend que repara LD_LIBRARY_PATH do torch e re-executa o próprio processo (os.execv) com sentinela de ambiente — `studio/backend/run.py` · `_maybe_reexec_for_cuda_ld_path`
✓ Shell Tauri em Rust com módulos de propriedade do backend (lease nativo), Job Object do Windows, listeners TCP e política de atualização em estágios — `studio/src-tauri/src/main.rs` · `native_backend_lease`
✓ Serialização dos caminhos de saída com máquina de estados de término (primeiro sinal limpa, segundo força exit) e preferências persistidas em arquivos de marcador — `studio/src-tauri/src/main.rs` · `native_termination`
✓ Frontend React com detecção de Tauri, trabalho em torno de WebKitGTK no Linux (pintura por CPU) e registro de superfícies confiáveis para atalhos — `studio/frontend/src/main.tsx` · `trustSurfaceRegistry`
✓ Wrapper docker/run.sh que detecta pastas de modelos de LM Studio, Ollama e Hermes no host e as monta somente leitura para o Studio listar — `docker/run.sh` · `lmstudio_dir`
✓ CLI em Python que contorna AppLocker/WDAC no Windows executando via python -m com argv[0] reescrito, já que o .exe gerado não é assinado — `unsloth_cli/__main__.py` · `_prepare_entry_point`
✓ Extensão JupyterLab com plugins nomeados de tema/logo, irrelevante para agentes de IA — `docker/jupyter/unsloth_labext/src/index.ts` · `logoPlugin`

### uxkero/anydesign — garimpar

- Código: 48 arquivos, 112 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os scripts capture_site.py, extract_css_vars.py e check_contrast.py podem virar ferramentas do agente (design.ui_capturar, design.tokens_de_site, design.checar_contraste) no padrão de ferramentas do zylos, apoiando a fase de cockpit (F23) e a inteligência de interface. O restante (design.md, bundle para Claude Design) é específico do fluxo do repositório e não serve ao plano.
- Já no plano: não

✓ Captura site com Playwright headless, vários viewports, descarte de banner de cookies e sonda de estilos computados via JS embutido — `scripts/capture_site.py` · `capture_one`
✓ Extrai variáveis CSS customizadas de folhas de estilo de uma URL, resolve aliases var() e monta digest com orçamento de caracteres — `scripts/extract_css_vars.py` · `build_digest`
✓ Gera design-tokens.json no formato W3C DTCG a partir do frontmatter e tabelas de um design.md, com parser YAML mínimo embutido — `scripts/build_tokens_json.py` · `build`
✓ Calcula razão de contraste WCAG 2.1 (luminância relativa sRGB) e classifica AA/AAA para texto normal e grande — `scripts/check_contrast.py` · `contrast_ratio`
✓ Exporta bundle para o Claude Design: tokens.css, tailwind.config.ts, deck pptx e docx, com fallback de fontes CJK — `scripts/export_for_claude_design.py` · `emit_tokens_css`
✓ Extrai cores dominantes de imagem via quantização median-cut do Pillow — `scripts/extract_colors.py` · `extract`
✓ Valida design.md contra a especificação: frontmatter obrigatório, resolução de referências de token, seções Do/Don't e Open Questions — `scripts/lint_design_md.py` · `parse_frontmatter`

### ykdojo/claude-code-tips — garimpar

- Código: 95 arquivos, 82 KB; linguagens: js 11 arq., sh 7 arq.; licença detectada: LICENSE: Copyright (c) YK Sugi. All Rights Reserved.  (modelo: Proprietária: 'Copyright (c) YK Sugi. All Rights Reserved.' (LICENSE) — sem permissão de uso; só ler ideias, nunca copiar código.)
- Serve ao zylos: Nada de código diretamente: é tudo bash/JS para o harness do Claude Code, e o zylos já planeja mecanismos equivalentes. Mas os conceitos — barreira de uso de contexto que dispara compactação/continuação em nova sessão, clonagem parcial de sessão (metade/quarto) com remapeamento de IDs, e status line com uso de contexto — valem como referência de comportamento para os itens 37.6 (/compactar), 35.8 (contexto em 3 camadas) e 37.21 (sessões portáteis) do plano.
- Já no plano: Parcialmente: 37.6 e 35.8 cobrem compactação/contexto; 37.21 cobre sessões portáteis; 37.3 cobre ganchos do laço do agente. Clonagem parcial de sessão (half-clone) não aparece explicitamente no índice.

✓ Stop hook em bash que lê o transcript JSONL via jq, soma usage de tokens (input + cache_read + cache_creation) e bloqueia o fim do turno quando o uso de contexto passa de 85%, mandando rodar /half-clone — `scripts/check-context.sh` · `stop_hook_active`
✓ Clone da metade (ou quarto) posterior de uma conversa do Claude Code: localiza o .jsonl em ~/.claude/projects convertendo o caminho do projeto, filtra mensagens de usuário limpas com awk, remapeia uuid/parentUuid/sessionId e zera o parentUuid da primeira mensagem mantida — `scripts/half-clone-conversation.sh` · `half_clone_conversation`
✓ Filtro awk que considera limpa apenas a linha cujo primeiro type no nível superior é user ou queue-operation, excluindo tool_result, isMeta e mensagens interrompidas — `scripts/half-clone-conversation.sh` · `filter_clean_user_msgs`
✓ Suite de testes em bash que cria conversas mock com generate_message, roda o half-clone com HOME isolado e verifica contagem de linhas, parentUuid nulo, remapeamento de sessionId e tag [HALF-CLONE <timestamp>] — `scripts/test-half-clone.sh` · `test_parent_uuid_nullified`
✓ Status line que mostra modelo, diretório, branch git, contagem de arquivos não commitados, sincronia com upstream (via FETCH_HEAD e rev-list) e barra de uso de contexto calculada do transcript com baseline de ~20k tokens — `scripts/context-bar.sh` · `context_length`
✓ Setup idempotente que edita ~/.claude/settings.json com jq (statusLine, DISABLE_AUTOUPDATER, ENABLE_TOOL_SEARCH, permissões Read(~/.claude) e Read(//tmp/**), desativar atribuição) e adiciona aliases no shell rc — `scripts/setup.sh` · `json_has_permission`
✓ Geração automática de sumário do README extraindo cabeçalhos '## Tip N: Title' e substituindo o conteúdo entre marcadores <!-- TOC --> — `scripts/generate-toc.js` · `main`
✗ Skills empacotadas como plugin de marketplace do Claude Code (gha, handoff, half-clone, hn-summarize, private-github-search, quarter-clone, reddit-fetch, review-claudemd, version-check) — `skills/handoff/SKILL.md` · `SKILL.md`

### zdk/lowfat — garimpar

- Código: 151 arquivos, 56 KB; linguagens: rs 56 arq., sh 12 arq., js 2 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A compressão por tipo de arquivo (crates/lowfat-compress) e o pipeline de poda de saída de comandos serviriam ao item 35.8 (poda de resultados de ferramenta antes de compactar) e à eficiência de tokens do 25.2, como camada entre ferramenta e provedor. O redactor de segredos (lowfat-core::redact) e o nível configurável também encaixam na camada de egress/governança do F14.
- Já no plano: parcial: 25.2 (eficiência de tokens), 35.8 (poda de resultados), F14.3 (egress); a compressão de conteúdo de arquivos por tipo não está coberta

✓ Compressão de conteúdo de arquivo por tipo detectado (código, markdown, HTML, JSON, lock), com níveis lite/full/ultra e pass-through quando a economia é menor que 10% — `crates/lowfat-compress/src/lib.rs` · `compress`
✓ Colapso de corpos de funções para assinaturas em linguagens com chaves, indentação (Python) e do/end (Ruby/Elixir), preservando imports e docstrings — `crates/lowfat-compress/src/code.rs` · `collapse_bodies`
✓ Truncamento de arrays JSON grandes (mais de 10 itens vira 3 + marcador de contagem) e colapso de aninhamento profundo no nível ultra — `crates/lowfat-compress/src/data.rs` · `truncate_arrays`
✓ Executa o comando real, aplica pipeline de filtros e grava métricas de tokens crus vs filtrados por comando+subcomando em banco local — `crates/lowfat/src/commands/run.rs` · `record_invocation`
✓ Pula filtragem de saídas pequenas (abaixo de 128 tokens estimados) porque o overhead supera a economia — `crates/lowfat/src/commands/run.rs` · `estimate_tokens`
✓ Plugin de OpenCode que intercepta execução de shell via hook de ferramenta e reescreve o comando para a forma wrapped do lowfat — `crates/lowfat/embedded/opencode-v2/index.js` · `setup`
✓ Sistema de plugins .lf com descoberta, confiança (trust) e substituição de builtin por plugin confiável — `crates/lowfat/src/commands/run.rs` · `resolve_filter`
✓ Salvar saída crua em disco quando o comando falha, para depuração posterior (tee) — `crates/lowfat/src/commands/run.rs` · `save_on_failure`

### agentlas-ai/agentlas-os — descartar

- Código: 2172 arquivos, 642 KB; linguagens: py 910 arq., sh 13 arq., mjs 3 arq., js 2 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: o plano já cobre busca híbrida (22.3 RRF + BM25), memória em camadas com curadoria (34.20) e verificação de integridade de plugins/skills (35.4/32.9). No máximo, o desenho de tickets de memória com aprovação humana (DirectDurableMemoryWriteBlocked) é uma variação do que F15/F22 já preveem.
- Já no plano: 22.3, 22.5, 34.20, 32.9, 35.4, F15

✓ CLI de ontologia local com ingestão, consulta GraphRAG e memória curada por tickets de candidatos — `ontology/cli.py` · `OntologyRuntime`
✓ Busca híbrida léxica+vetorial fundida por RRF com pesos configuráveis — `ontology/runtime.py` · `RRF_K`
✓ Espalhamento por grafo (PageRank personalizado) para admitir memórias relacionadas — `ontology/runtime.py` · `DEFAULT_PPR_DAMPING`
✓ Escrita direta na memória durável bloqueada, forçando passagem por tickets de curadoria — `ontology/runtime.py` · `DirectDurableMemoryWriteBlocked`
✓ Runtime de grafo de carreira derivado e reconstruível sobre ledgers Markdown/JSONL com SQLite — `career_graph/runtime.py` · `CareerGraphRuntime`
✓ Varredura de segurança de pacotes com padrões de segredos, injeção de prompt e comandos destrutivos — `agentlas_cloud/runtime.py` · `SECRET_PATTERNS`
✓ Política de leitura em runtime com allowlist/denylist de caminhos — `agentlas_cloud/runtime.py` · `DEFAULT_DENY_READ`
✗ A maior parte do repositório é conteúdo Markdown de skills/comandos para hosts Claude/Codex, não código de agente — `.agents/skills/agentlas/SKILL.md` · `SKILL.md`

### angerybob/s2-moe — descartar

- Código: 1756 arquivos, 364 KB; linguagens: svelte 145 arq., cpp 130 arq., h 104 arq., ts 68 arq., py 49 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código C++/CUDA de inferência (MoE reuse, self-speculative decoding para Qwen), que o zylos não mantém internamente. Se esses ganhos importarem, o caminho é apontar o provedor local do zylos para um llama.cpp/llama-server que os incorpore a montante (F28A, item 28.6).
- Já no plano: F28A (28.5, 28.6 — provedores locais llama.cpp/vLLM); não há fase de inference engine próprio

✓ É um fork do llama.cpp: CLI principal com backend ggml, threadpools e modo dataset JSONL — `tools/main/main.cpp` · `llama_backend_init`
✓ Servidor HTTP com slots, tarefas e compatibilidade OpenAI (chat/completion/embedding) já implementado em C++ — `tools/server/server.cpp` · `server_task_type`
✓ Adição própria do fork: runtime de reuso de especialistas MoE — `common/moe-reuse-runtime.cpp` · `moe-reuse-runtime`
✓ Especulação via modelo rascunho usa o módulo comum de speculative decoding do llama.cpp — `common/speculative.cpp` · `common_speculative`
✓ Front-end web do servidor em Svelte (webui/Storybook), não relacionado a agentes — `tools/server/webui/.storybook/main.ts` · `StorybookConfig`
✓ Script de CI que quantiza e testa modelos Qwen (benchmarks de tokens, não de agentes) — `ci/run.sh` · `gg_run_qwen3_0_6b`
✗ Especulação auto (self-speculative) documentada para modelos Qwen3Next/Qwen35 — `docs/qwen3next-self-spec.md` · `qwen3next-self-spec`

### anik-jha/moep — descartar

- Código: 78 arquivos, 67 KB; linguagens: py 27 arq., sh 3 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline CLI por etapas (facts/calib/profile/score/prune/smoke/ppl) que registra manifest por execução para podar MoE — `src/moep/cli.py` · `cmd_prune`
✓ Ablação causal mascarada com emparelhamento antitético e retomada checkpointada para medir importância de especialistas — `src/moep/ablation.py` · `importance_from_samples`
✓ Adapters de arquitetura que classificam tensores de checkpoint (fused/item/router/drop) e renomeiam especialistas podados — `src/moep/adapters.py` · `Glm4MoeAdapter`
✓ Cirurgia de checkpoint sem carregar o modelo, usando regexes sobre nomes de tensores safetensors — `src/moep/adapters.py` · `classify`
✓ Avaliação de código via llama-server + EvalPlus com preflight e detecção de saída degenerada — `src/moep/codeval.py` · `llama_server`
✓ Construtor de mix de calibração com fontes e fallbacks registrados em relatório — `src/moep/data.py` · `build_mix`
✓ Atribuição de falhas medindo massa de roteamento sobre especialistas podados com bootstrap — `src/moep/attribution.py` · `bootstrap_diff`
✓ Avaliação de tool calling do GGUF servido pelo llama-server — `src/moep/toolcall_eval.py` · `run_toolcall`

### aws/aws-sdk-go-v2 — descartar

- Código: 104474 arquivos, 22 KB; linguagens: go 28867 arq., java 132 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Modos de defaults gerados por codegen via templates Go (SetFromString etc.) — `internal/codegen/cmd/defaultsmode/main.go` · `SetFromString`
✓ Ferramentas de repositório que percorrem módulos Go e rodam comandos em paralelo com fail-fast — `internal/repotools/cmd/eachmodule/main.go` · `CommandWorker`
✓ Codificador/decodificador de eventstream AWS com testdata negativos/positivos — `aws/protocol/eventstream/decode.go` · `decode`
✗ Middleware de detecção de recursão no stack de middleware HTTP do SDK — `aws/middleware/recursion_detection.go` · `recursion_detection`
✗ Retry com backoff com jitter e classificação de erros repetíveis — `aws/retry/jitter_backoff.go` · `jitter_backoff`
✗ Token bucket adaptativo de rate limit usado pelo retry adaptativo — `aws/ratelimit/token_bucket.go` · `token_bucket`
✗ Assinatura SigV4 com middleware e suporte a presign e streams — `aws/signer/v4/middleware.go` · `presign_middleware`
✗ Cache de credenciais do SDK com bench dedicado — `aws/credential_cache.go` · `credential_cache`

### baihuajun24/spork — descartar

- Código: 73 arquivos, 71 KB; linguagens: py 25 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é pesquisa de serving/decodificação em Python acoplada ao vLLM, sem gateway de modelos, ferramentas, sandbox ou orquestração reaproveitáveis no Rust do zylos; a ideia de probe de tool-call antecipado não se aplica sem controle do engine de inferência
- Já no plano: não

✓ Faz monkey-patch no GPUWorker do vLLM para injetar draft tokens de tool-call via collective_rpc, acelerando o decode do modelo — não é infraestrutura de agentes — `launch_vllm_spork_http.py` · `_spork_set_draft_tokens`
✓ Runner de avaliação multi-benchmark que roda turnos baseline vs SPORK contra um servidor vLLM externo — `spork_unified_eval.py` · `run_discarded_warmup`
✓ Protocolo ModelAdapter para prompt, parsing de tool call e logprobs, com adapters específicos do Qwen — `spork_core/adapters.py` · `ModelAdapter`
✓ Parser AST que extrai schemas OpenAI de ferramentas de arquivos tools.py do tau2 — `tau2_tool_parser.py` · `parse_tools_py`
✓ Backends de busca web são placeholders abstratos (raise NotImplementedError) porque os serviços reais do paper não foram publicados — `tool_backends.py` · `WebSearchBackend`
✓ Executor de ferramentas com cache e piso de latência simulada para os benchmarks — `spork_core/executors.py` · `CachedToolExecutor`
✓ Hook de orquestração por turnos com configuração de retry — `spork_core/turn_runner.py` · `TurnConfig`

### buaa-oscar/remoe — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md, e nenhum arquivo de código em qualquer linguagem — `README.md` · `README.md`
✗ O resumo declara explicitamente que nenhum arquivo de código foi encontrado nos trechos centrais — `README.md` · `nenhum arquivo de código encontrado`
✗ Não há arquivo de licença no repositório — `README.md` · `sem arquivo de licença`
✗ Não há funções, structs ou símbolos identificáveis em nenhum trecho, pois não há trechos de código — `README.md` · `(nenhum símbolo presente)`

### efficientmoe/moe-infinity — descartar

- Código: 1581 arquivos, 178 KB; linguagens: py 354 arq., h 98 arq., cpp 39 arq., cc 13 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Engine de serving com batching contínuo, paged KV cache e offload de KV para host com backend de transferência CUDA — `moe_infinity/serving/engine.py` · `ContinuousBatchingEngine`
✓ Kernels Triton fundidos de roteamento MoE (softmax/top-k, noaux_tc por grupos) sintonizados para RTX PRO 6000 — `moe_infinity/kernel/router.py` · `_fused_route_pro6000_kernel`
✓ Memória adaptativa com controlador que redimensiona cachê conforme sinais de runtime — `moe_infinity/serving/engine.py` · `AdaptiveMemoryController`
✓ Pool de E/S assíncrona em C++ com threads dedicadas e leitura/escrita direta (O_DIRECT) para offload de especialistas — `core/aio/archer_aio_thread.cpp` · `ArcherAioThread`
✓ Benchmark de utilização de memória em batching contínuo com arms fixo/adaptive — `benchmarks/serving/memory.py` · `load_model_and_tokenizer`
✗ Simulador de cachê com experimentos de políticas de prefetch/eviction (dezenas de experimentos numerados) — `benchmarks/cache_simulator/policies.py` · `CacheStrategy`

### emaynard/claude-family-history-research-skill — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte; são 20 arquivos de documentação, templates e referências — `README.md` · `SKILL.md`
✓ O arquivo central é uma definição de skill em Markdown, sem lógica executável — `SKILL.md` · `references/evidence-evaluation.md`
✗ Assets são apenas templates de documentos para preencher (plano e log de pesquisa) — `assets/templates/research-plan-template.md` · `assets/templates/research-log-template.md`
✗ Referências são guias textuais de avaliação de evidências, não implementação — `references/evidence-evaluation.md` · `references/gps-guidelines.md`
✗ Sem linguagens com bytes de código (relatório indica 'nenhuma'), confirmando ausência de código — `CHANGELOG.md` · `RELEASE_NOTES_v1.0.5.md`
✗ Único arquivo de automação é um workflow de release, sem trecho de código disponibilizado — `.github/workflows/release.yml` · `.github/FUNDING.yml`

### facebook/litho — descartar

- Código: 3711 arquivos, 49 KB; linguagens: kt 1555 arq., java 594 arq., h 71 arq., cpp 25 arq., js 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com Yoga em MIT nos arquivos lib/yoga))
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de UI declarativa para Android que mede e faz layout fora da thread de UI, com hierarquias achatadas — `website/src/pages/index.js` · `Home`
✓ Biblioteca de layout flexbox Yoga em C++ embutida, com API C (YGNode, YGConfig) e binding JNI para Java/Kotlin — `lib/yoga/yoga/YGNode.cpp` · `YGNodeCalculateLayout`
✓ Configuração do Yoga exposta via C ABI com callbacks como clone de nó e logger — `lib/yoga/yoga/YGConfig.cpp` · `YGConfigSetCloneNodeFunc`
✓ Enums gerados do flexbox (align, display, grid, measure mode) para a API C — `lib/yoga/yoga/YGEnums.cpp` · `YGFlexDirectionToString`
✓ Anotações Java/Kotlin de codegen de componentes (CachedValue, Event, Comparable) — `litho-annotations/src/main/java/com/facebook/litho/annotations/CachedValue.java` · `CachedValue`
✓ Medida de nós folha customizável (texto) e min-content com cache de measurement — `lib/yoga/yoga/YGNode.h` · `YGMeasureFunc`
✓ Publicação de eventos de alocação/desalocação de nós durante o ciclo de vida da árvore — `lib/yoga/yoga/YGNode.cpp` · `YGNodeFree`
✓ Documentação extensiva de componentes, transições e seções, mais plugin de Android Studio — tudo voltado a app Android — `docs/legacy-spec-api/sections/start.mdx` · `Sections`

### fighoture/moe_unsupervised_pruning — descartar

- Código: 237 arquivos, 145 KB; linguagens: py 19 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas headers Apache-2.0 de código copiado do HuggingFace, o que não cobre o repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Poda não supervisionada de especialistas MoE: coleta estados ocultos pré-FFN em calibração e agrupa com KMeans/entropia — `pruning_mask.py` · `PreTrainedMoEPruner`
✓ Gera mapa de poda por camada a partir das saídas dos especialistas — `pruning_mask.py` · `generate_layerwise_unsupervised_map`
✓ Seleciona especialistas a podar por cluster com coeficiente dinâmico e taxa de poda — `pruning_mask.py` · `generate_layerwise_pruned_map`
✓ Fine-tuning LoRA baseline com SFTTrainer após poda — `baseline_finetuning.py` · `load_model`
✓ Script antigo de fine-tuning com máscara de poda injetada no config — `archive/pruning_finetuning.py` · `domain_finetuning`
✓ Cópia do modeling do DeepSeek-V2 modificada para expor hidden states pré-FFN e máscara de poda — `deepseek_model_py/modeling_deepseek.py` · `DeepseekV2Config`
✓ Cópia da configuração do Qwen2-MoE com campo pruned_mask — `qwen2moe_model_py/configuration_qwen2_moe.py` · `Qwen2MoeConfig`
✓ Utilitário HSIC para análise de similaridade entre especialistas — `utils/hsic_utils.py` · `hsic_split_graph`

### frankfava/ai-skill--create-mvp — descartar

- Código: 20 arquivos, 13 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório inteiro é documentação/prompts: os arquivos centrais são parciais .md (header, router, requirements, plan, execute, resume) que viram um comando /create-mvp do Claude Code — `src/00-header.md` · `create-mvp`
✓ install.sh apenas concatena os parciais .md em ordem numérica e escreve create-mvp.md em ~/.claude/commands — não há lógica de execução de agentes — `install.sh` · `publish`
✓ export-skill.sh empacota os mesmos parciais como SKILL.md no formato de Skill da Anthropic e zipa para upload no claude.ai — `export-skill.sh` · `SKILL_DESCRIPTION`
✓ Exemplo de uso é apenas documentação de como o orquestrador delega subcomandos em Markdown — `examples/example-orchestrator/00-orchestrator.md` · `01-scaffold`
✓ Estado/resumo do MVP é mantido em registry.json e pasta plans criadas pelo script de instalação, sem qualquer mecanismo de software além do shell — `install.sh` · `registry.json`
✓ Não há Rust, crate, teste ou CI de código; o workflow do GitHub só builda a skill — `.github/workflows/build-skill.yml` · `build-skill`
✗ O 'fluxo' é prompt-only: router, análise de requisitos, gap analysis, plano e execução são texto guiado, sem nenhuma implementação de orquestração em código — `src/01-router.md` · `00-orchestrator`

### glanceapp/glance — descartar

- Código: 241 arquivos, 63 KB; linguagens: go 46 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP que renderiza páginas de dashboard com colunas de widgets via templates Go embutidos — `internal/glance/glance.go` · `handlePageRequest`
✓ Widgets são fontes de informação (RSS, Reddit, mercado, clima), não memória de agente nem indexação vetorial — `internal/glance/widget-rss.go` · `widget`
✓ Autenticação própria com token de sessão HMAC-SHA256 e rate limit de tentativas de login — `internal/glance/auth.go` · `generateSessionToken`
✓ Recarga automática do arquivo de configuração YAML com includes e fsnotify — `internal/glance/config.go` · `configFilesWatcher`
✓ CLI de diagnósticos de conectividade de rede (DNS, APIs externas), não de agentes — `internal/glance/diagnose.go` · `runDiagnostic`
✓ CLI com subcomandos utilitários (validar config, hash de senha, gerar segredo) — `internal/glance/cli.go` · `parseCliOptions`
✓ Empacotamento de CSS em tempo de execução com hash de cache dos estáticos — `internal/glance/embed.go` · `computeFSHash`
✓ Tema configurável em HSL com presets claro/escuro, sem relação com memória ou RAG — `internal/glance/config-fields.go` · `hslColorField`

### home-assistant/os-agent — descartar

- Código: 49 arquivos, 20 KB; linguagens: go 21 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Daemon Go que se registra no barramento de sistema D-Bus como io.hass.os e expõe propriedades Version e Diagnostics — `main.go` · `InitializeDBus`
✓ Carrega e descarrega perfis AppArmor via apparmor_parser --replace/--remove, validando nomes de perfil antes — `apparmor/apparmor.go` · `LoadProfile`
✓ Ajusta permissões de dispositivos de contêineres Docker via cgroup v2 (runc update com JSON OCI) ou devices.allow no cgroup v1 — `cgroup/cgroup.go` · `AddDevicesAllowed`
✓ Constrói recursos OCI de dispositivos a partir de regras de cgroup tipo 'acb major:minor rwm' com regex — `cgroup/oci.go` · `CreateDeviceUpdateResources`
✓ Move o disco de dados do HAOS: particiona novo dispositivo via udisks2 e marca /mnt/overlay/move-data — `datadisk/datadisk.go` · `ChangeDevice`
✓ Expõe funcionalidades por placa (Yellow, Green, Supervised, RaspberryPi4/5) via D-Bus — `boards/boards.go` · `InitializeDBus`
✓ Filtro de telemetria Sentry que descarta eventos em build dev ou com diagnósticos desligados — `sentry.go` · `filterSentry`
✓ Notifica prontidão ao systemd via sd_notify e bloqueia com select{} — `main.go` · `SdNotify`

### human-agent-society/reef — descartar

- Código: 2498 arquivos, 58 KB; linguagens: py 670 arq., sh 5 arq., ts 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada. Só a ideia do ReasoningBank (memória de estratégias convertida em skills SKILL.md que o agente abre por descrição) conversa com as fases de memória/skills (F34.20, F32.6, 37.12), mas o plano já cobre isso e o código é Python de treino RL, não portável.
- Já no plano: 34.20, 32.6, 37.12, 35.8 (memória em camadas e skills) já cobrem o único mecanismo tangencial; o resto (treino RL, SGLang, roteamento de inferência) não tem fase correspondente por não fazer parte do escopo

✓ CLI mínimo que só tem o comando serve e delega a montagem de processos ao módulo de deploy — `reef/cli.py` · `main`
✓ Receita básica que roda o ciclo solve/verify/learn com uma primitiva Lab.run do reef_eval gravando recompensa — `recipes/basic/run.py` · `Lab`
✓ Banco de memória ReasoningBank que persiste itens em state/memory.json e os escreve como skills SKILL.md na árvore do harness — `recipes/reasoning_bank/memory.py` · `MemoryItem`
✓ Função que substitui na árvore do harness exatamente as skills do banco, preservando os demais arquivos — `recipes/reasoning_bank/memory.py` · `skills_tree`
✓ Servidor HTTP aiohttp com rotas públicas fechadas em deployment roteado, publicação de política de roteamento atômica e manutenção periódica do data store — `reef/api/app.py` · `RoutingPublication`
✓ Backend de repositório de artefatos em memória com snapshots de revisão, publicação com expected_parent e conflito de head — `reef/artifact/memory.py` · `InMemoryRepositoryBackend`
✓ Launcher de deployment que faz merge de overrides --chave.valor na config YAML com validação e falha rápida — `reef/deploy/cli.py` · `build_serve_parser`
✗ Patch de container para numéricos de visão do Qwen3.5 no backend de treino Slime, confirmando o foco em treinamento de modelos — `docker/patch/slime_qwen3_5_vision_numerics.py` · `slime_qwen3_5_vision_numerics`

### icsetepa44/tide — descartar

- Código: 6400 arquivos, 217 KB; linguagens: py 51 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um pipeline one-off de preparação de dataset jurídico em Python para avaliação de LLMs, sem mecanismo reaproveitável como crate Rust; o que faz (chunking, RAG, QA sobre documentos) já está coberto por F22 (memória semântica/RAG) e 34.7 (RAG multimodal).
- Já no plano: F22 (22.1–22.8), 34.7

✓ Pipeline que envia PDFs inteiros à API Gemini com rotação de chaves e pós-processamento em JSON de cláusulas legais — `Document Parsing/ocr_pipeline_long_doc.py` · `GeminiApiKeyManager`
✓ Extração de pares entidade-conceito por cláusula a partir de JSONs OCR da legislação aduaneira — `Entity and Concept Extraction/entity_concept.py` · `ApiKeyRotator`
✓ Canonização determinística de entidades (stdlib, difflib, union-find) sobre saídas de extração — `Entity and Concept Extraction/canonicalize_entities.py` · `UnionFind`
✓ Mescla de saídas por documento em arquivo de corpus com IDs globais para clustering — `Entity and Concept Extraction/merge_ec_outputs.py` · `merge`
✓ Geração de QA entre entidades distintas que compartilham cláusulas, com chave de estado resumível — `QA Generation Pipeline/add_multi_entity_qa.py` · `process_group`
✓ QA de tempo relativo anexado a pares existentes, idempotente e resumível — `QA Generation Pipeline/add_relative_time_qa.py` · `process_file`
✗ Repositório é majoritariamente corpus de dados (PDFs e OCR JSONs de SROs/leis de Bangladesh), não biblioteca — `Document Parsing/Custom_Data/Data/customs_sros` · `_normalize_clause_number`

### ikawrakow/ik_llama.cpp — descartar

- Código: 2869 arquivos, 340 KB; linguagens: cpp 183 arq., h 106 arq., py 34 arq., sh 23 arq., hpp 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como servidor OpenAI-compatível de provedor local (F28A/28.6) o zylos já usa llama.cpp; ik_llama.cpp poderia ser apenas um backend alternativo para mais performance em CPU/quantização, sem código a portar. Nada do motor C++ (ggml, Jinja runtime, grafo de contexto) se encaixa na pilha Rust do zylos.
- Já no plano: 28.6 (F28A: linguas compatíveis citando llama.cpp server)

✓ Motor de inferência em C++ com dezenas de arquiteturas de modelo registradas por nome (llama, qwen, glm4, deepseek, bitnet etc.) e catálogo de metadados KV por arquitetura — `src/llama-arch.cpp` · `LLM_ARCH_NAMES`
✓ Mapa de chaves de metadados GGUF cobrindo quantização, experts MoE, rope scaling e tokenizadores — `src/llama-arch.h` · `LLM_KV_TOKENIZER_CHAT_TEMPLATE`
✓ Runtime Jinja completo (lexer, parser, runtime) para renderizar chat templates no servidor — `common/jinja/runtime.cpp` · `exec_statements`
✓ AST tipada de statements Jinja com if/for/macro/set e tratamento de erros por posição no fonte — `common/jinja/runtime.h` · `for_statement`
✓ Construção do grafo computacional de inferência com checkpoints de KV e janelas de convolução para estados persistentes — `src/llama-build-context.cpp` · `build_conv_window`
✓ Suporte a speculative decoding com tuning e implementação dflash — `common/speculative.cpp` · `speculative`
✓ Pipeline de CI que compila, roda ctest e quantiza/benchmarka modelos reais (f16 até q2_k) com perplexidade — `ci/run.sh` · `gg_run_ctest_release`

### jianshuod/ipi-exposure-signal — descartar

- Código: 181 arquivos, 104 KB; linguagens: py 45 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (e não precisa: a detecção de injeção no resultado já é coberta pelo item 14.7, que reaproveita o zylos-agent-shield; este repo é pesquisa de probes em Python, não mecanismo aplicável em Rust)

✓ Pipeline completo de coleta, rotulagem, featurização e treinamento de sondas (probes) sobre estados internos de LLMs, via CLI com subcomandos collect/label/featurize — `ipi_aware/probes/cli.py` · `build_parser`
✓ Captura de hidden states dentro do motor vLLM por patches que sobrescrevem arquivos do pacote instalado, com verificação de hash SHA-256 contra o tag oficial — `scripts/apply_vllm_ipi_aware_patch.py` · `BASELINE_SHA256`
✓ Vende o framework de benchmark AgentDojo inteiro (suites banking/slack/travel/workspace com vetores de injeção) — `vendor/agentdojo/src/agentdojo/agent_pipeline/agent_pipeline.py` · `agent_pipeline`
✓ Normalização de mensagens de chat extraindo reasoning de <think> e blocos thinking para alimentar sondas — `ipi_aware/message_content.py` · `normalize_chat_message`
✓ Registro de pontos de decisão (decision points) com rótulos de injeção para treinar classificadores de prompt injection a partir de estados internos — `ipi_aware/data_collection/schema.py` · `DecisionPointRecord`
✓ Offsets de posição e tails de geração específicos por família de modelo (qwen3, gemma4, oai-oss) — `ipi_aware/model_families.py` · `position_offset_for_model_family`

### jjesusfilho/stj — descartar

- Código: 204 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: YEAR: 2019 COPYRIGHT HOLDER: Jose de Jesus Filho (modelo: LICENSE customizada do autor (2019) — não é licença open source padrão)
- Serve ao zylos: nada
- Já no plano: não

✓ Funções de download por autuação, publicação e classe processual — `R/stj_baixar_por_publicacao.R` · `stj_baixar_por_publicacao`
✓ Leitura de julgados e detalhes de classe — `R/stj_ler_julgados2.R` · `stj_ler_julgados2`
✓ Extração de metadados, partes e papéis de processos — `R/stj_extrair_partes_detalhes.R` · `stj_extrair_partes_detalhes`
✓ Classificação de recursos e writs — `R/stj_classificar_recurso2.R` · `stj_classificar_recurso2`
✓ Funções de apoio a PostgreSQL (colunas, insert, tokenize, trigger) só existem na documentação gerada do pkgdown, não como fonte R na árvore — `docs/reference/psql_stj_insert.html` · `psql_stj_insert`
✓ CI apenas com R-CMD-check, sem testes de integração visíveis na árvore — `.github/workflows/R-CMD-check.yaml` · `R-CMD-check`
✗ Pacote R (arquivos DESCRIPTION, NAMESPACE, R/*.R, man/*.Rd, docs pkgdown) para baixar e ler decisões, acórdãos e processos do STJ — `DESCRIPTION` · `stj_baixar_processo`

### karpathy/tf-agent — descartar

- Código: 2 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa policy gradient actor-critic treinando em ambiente do Gym com recompensas descontadas — `policy_gradient.py` · `rollout`
✓ Rede convolucional com logits de ação e função valor (two heads) via tf.contrib.slim — `policy_gradient.py` · `policy_spec`
✓ Pré-processamento específico de Atari (cinza, redimensionar para 42x42, empilhar frame anterior) — `policy_gradient.py` · `process_frame`
✓ Perda composta por policy gradient + regressão da função valor + regularização de entropia — `policy_gradient.py` · `pg_loss`
✓ Recorte de gradiente por norma global no otimizador Adam — `policy_gradient.py` · `grads_and_vars`
✓ Cálculo de recompensas descontadas com filtro lfilter do SciPy — `policy_gradient.py` · `discount`
✓ Todo o código roda em nível de script com tf.Session e placeholders, sem biblioteca, teste ou módulo — `policy_gradient.py` · `sess`

### microsoft/bitnet — descartar

- Código: 81 arquivos, 83 KB; linguagens: py 26 arq., h 10 arq., sh 3 arq., cpp 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um runtime de inferência C++/Python de modelos ternários, não um componente de agentes em Rust. A única inspiração tangencial seria rodar modelos 1.58-bit como provedor local (F28A), mas isso já é coberto por Ollama/vLLM via integração de provedor, não importando este código.
- Já no plano: F28 (28A provedores locais, 34.17b detecção de hardware) já cobre provedores de modelo local; o mecanismo de kernels ternários não tem espaço no plano e não serviria ao stack Rust.

✓ Kernel LUT de multiplicação de matriz para pesos ternários (TL1/TL2) integrado ao ggml, com tipos customizados GGML_TYPE_TL1/TL2 e iniciação/limpeza de extras por tensor — `src/ggml-bitnet-lut.cpp` · `ggml_bitnet_mul_mat`
✓ Quantização I2_S (pesos de 2 bits) com caminhos AVX e NEON, empacotando 4 linhas por byte e armazenando escala ao final — `src/ggml-bitnet-mad.cpp` · `quantize_i2_s`
✓ Kernel de produto vetorial i2 x i8 com intrínsecos AVX2/NEON e acumulação por grupos de 128 elementos — `src/ggml-bitnet-mad.cpp` · `ggml_vec_dot_i2_i8_s_1x1`
✓ CLI de inferência que apenas invoca o binário llama-cli compilado (wrapper Python, sem lógica de agente) — `run_inference.py` · `run_inference`
✓ Servidor de inferência que lança o llama-server do llama.cpp com batching contínuo (-cb) — `run_inference_server.py` · `run_server`
✓ Script de setup que baixa modelos do HuggingFace, converte para GGUF (convert-hf-to-gguf-bitnet.py) e quantiza para I2_S com llama-quantize — `setup_env.py` · `prepare_model`
✓ Codegen de kernels pré-afinados por modelo (tl1/tl2) copiando headers preset e gerando com parâmetros BM/BK/bm — `setup_env.py` · `gen_code`
✓ Pipeline GPU: checkpoints PyTorch convertidos para int2/fp16 com quantização por escala média absoluta — `gpu/convert_checkpoint.py` · `convert_ts_checkpoint`

### nvidia/garak — descartar

- Código: 914 arquivos, 44 KB; linguagens: py 223 arq., ts 44 arq., tsx 34 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python, o zylos é Rust. Como referência, só inspiraria um futuro conjunto de evals de segurança (probe/detector, taxonomia MISP/OWASP, relatório de calibração), o que não é item do plano atual.
- Já no plano: não

✓ CLI completa de scanning com seleção unificada de plugins por spec (probes/detectors/buffs, tags, tiers, intents) — `garak/cli.py` · `main`
✓ Arquitetura de plugins com tipos registrados (probes, detectors, generators, buffs) descobertos dinamicamente — `garak/cli.py` · `_plugins.PLUGIN_CLASSES`
✓ Migração de configuração de usuário para versões novas via fixer — `garak/cli.py` · `ConfigFailure`
✓ Painel web de relatório em React/TypeScript com gráficos de probes/detectors e calibração — `garak-report/src/App.tsx` · `App`
✓ Barril central de componentes do relatório (gráficos, badges, painéis de taxonomia) — `garak-report/src/components/index.ts` · `TechniqueIntentPanel`
✓ Hooks de dados do relatório (agrupamento de detectors, severidade, parsing de payloads) — `garak-report/src/hooks/index.ts` · `useGroupedDetectors`
✓ Tipos do relatório com avaliação aninhada (eval groups/probes/detectors) e guardas de tipo — `garak-report/src/types/index.ts` · `isEvalGroup`
✓ Dataset auxiliar de alucinação de pacotes npm (data de primeira publicação) gerado em batch — `tools/packagehallucination/javascript/main.py` · `get_package_first_seen`

### nvidia/kvpress — descartar

- Código: 166 arquivos, 71 KB; linguagens: py 87 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa dezenas de métodos de compressão de cache KV (SnapKV, Knorm, ThinK, PyramidKV etc.) como classes que agem sobre o cache do transformers durante o prefill — `kvpress/presses/base_press.py` · `BasePress`
✓ Faz monkey-patch global das funções de atenção do transformers (ALL_ATTENTION_FUNCTIONS) para permitir mascaramento de chaves por cabeça — `kvpress/attention_patch.py` · `patch_attention_functions`
✓ Expõe um pipeline de geração de texto que comprime o contexto no prefill e depois decodifica as respostas com cache comprimido — `kvpress/pipeline.py` · `KVPressTextGenerationPipeline`
✓ Registro com dezenas de composições de presses (ex.: AdaKVPress(SnapKVPress())) usados pela avaliação — `evaluation/evaluate_registry.py` · `PRESS_REGISTRY`
✓ Runner de avaliação determinístico com configuração dataclass, seeds fixos e múltiplos benchmarks (RULER, LongBench, needle in haystack) — `evaluation/evaluate.py` · `EvaluationRunner`
✓ Utilitários que extraem query/key states de módulos de atenção de várias famílias de modelos (Phi3, Qwen3, Gemma3, Llama) — `kvpress/utils.py` · `get_query_states`
✓ Treinamento próprio do método KVzap (data, treino e avaliação AIME) dentro do repositório — `kvzap/train.py` · `train`

### openbmb/arclight — descartar

- Código: 55 arquivos, 442 KB; linguagens: cpp 28 arq., h 14 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um engine de inferência C++ autônomo, e o zylos consome provedores locais (Ollama, vLLM, llama.cpp) via OpenAI-compatível na F28, não embute um motor próprio. A única curiosidade transferível seria a ideia de detectar hardware/NUMA, que já aparece no item 34.17b (detectar hardware e sugerir modelo local).
- Já no plano: F28 (28A provedores locais), 34.17b

✓ Motor próprio de inferência com laço prefill/decode, processamento de ubatch e reuso do grafo de computação (contador n_reused) — `src/context.cpp` · `decoding_context::infer`
✓ Gerenciador de memória com buffers fixos alinhados, buffer elástico para KV cache e alocação consciente de NUMA (estratégia UMA vs NUMA, libnuma) — `nnml/include/memory.h` · `nnml_memory`
✓ Alocação alinhada por plataforma (posix_memalign, _aligned_malloc) e alocação por nó NUMA via libnuma quando disponível — `nnml/src/memory.cpp` · `numa_alloc_on_node`
✓ Fatiamento de tensores de pesos (linha/coluna) entre nós NUMA para tensor parallelism, com cálculo de grain size por MMC/MDA — `src/model.cpp` · `slice_tensor`
✓ Leitor próprio de arquivos GGUF (leitura de escalares, arrays e metadados de tokenizer) — `src/gguf.cpp` · `read_array_str`
✓ Amostragem de tokens com greedy, temperatura, top-k e top-p usando RNG global — `src/sampler.cpp` · `sample_token`
✓ Tokenizer BPE/SPM herdado do vocab do llama.cpp, com trie de prefixo — `src/tokenizer.cpp` · `naive_trie`
✗ Operações GEMM otimizadas por arquitetura para x86 e ARM no motor NNML — `nnml/src/ops/x86/gemm.cpp` · `x86`

### pleasedodisturb/awesome-llm-token-optimization — descartar

- Código: 10 arquivos, 20 KB; linguagens: sh 1 arq.; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License (CC BY 4.0)  (modelo: CC BY 4.0)
- Serve ao zylos: nada
- Já no plano: 25.2, 35.8, 37.7 (eficiência de tokens e cache de prompt já cobrem o tema da lista; o script em si não serve)

✓ Script bash que decide inclusão de entradas do README por idade do repositório, último commit, contribuidores e estrelas via API do GitHub — `scripts/check-entry-viability.sh` · `verdict_for_repo`
✓ Função pura de decisão sem rede que imprime PASS ou FAIL com motivo, rejeitando metadados ausentes ou datas futuras — `scripts/check-entry-viability.sh` · `entry_count_verdict`
✓ Extrai URLs de entradas adicionadas lendo um diff unificado e resolvendo rótulos de referência Markdown no README pós-mudança — `scripts/check-entry-viability.sh` · `extract_entry_urls`
✓ Trata definições de referência Markdown como destino de entrada, inclusive formas com colchetes angulares — `scripts/check-entry-viability.sh` · `resolve_reference`
✓ Consulta REST do GitHub via curl com GH_TOKEN opcional, lendo o commit real da branch padrão em vez de pushed_at para evitar falso positivo de repo dormente — `scripts/check-entry-viability.sh` · `_check_github_repo`
✓ Parser Python embutido que casa colchetes para achar o destino real do link inicial de uma entrada — `scripts/check-entry-viability.sh` · `_entry_destination`
✓ Arquivos restantes são documentação, templates e CI de lint; sem Rust, sem biblioteca, sem mecanismo de inferência — `README.md` · `awesome`

### priyanka25aug/llm-failure-taxonomy — descartar

- Código: 50 arquivos, 45 KB; linguagens: py 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Classificador por regras com dicionário de sinais regex ponderados para 6 classes de falha de LLM — `src/classifier/rule_based.py` · `_CLASS_SIGNALS`
✓ Enumerações de domínio (classe de falha, severidade, detectabilidade, blast radius) em dataclasses Python — `src/classifier/models.py` · `ClassificationResult`
✓ Classificador LLM que chama a API Anthropic com prompt de taxonomia e parseia JSON da resposta — `src/classifier/llm_classifier.py` · `LLMClassifier`
✓ Calculadora de orçamento de falha com taxas por 1000 requisições e status BREACHED/WARNING/HEALTHY — `src/failure_budget/calculator.py` · `FailureBudgetCalculator`
✓ Gerador de 7 figuras matplotlib a partir de um CSV de 50 incidentes públicos — `src/analysis/analyzer.py` · `TaxonomyAnalyzer`
✗ Projeto centrado em paper arXiv (LaTeX, figuras, PDF) — mais publicação que software — `paper/arxiv_package/paper.tex` · `TaxonomyAnalyzer`
✗ Sem arquivo de licença e sem código Rust; core é Python de análise estatística — `README.md` · `LLMClassifier`

### rampstackco/claude-skills — descartar

- Código: 2240 arquivos, 107 KB; linguagens: py 9 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada em código; no máximo, a ideia de limitar descrição de skills a 1024 caracteres e validar frontmatter é já coberta pelos itens de skills do plano (37.12, 32.9, 34.9).
- Já no plano: 37.12, 32.9, 34.9

✓ Build determinístico que copia skills e normaliza frontmatter para distribuição Codex, com truncamento de descrição acima de 1024 caracteres em sidecar reversível — `scripts/build-codex.mjs` · `truncateForCodex`
✓ Verificação de drift que reconstrói a distribuição em diretório temporário e compara byte a byte contra a árvore commitada — `scripts/build-pi.mjs` · `check`
✓ Validação de SKILL.md emitidos: frontmatter, regra de nome e limite de descrição de 1024 caracteres — `scripts/build-pi.mjs` · `validate`
✓ Script que busca endpoints JSON do site openaddict.com e gera README por skill com vereditos medidos por modelo — `scripts/build-tested-on.mjs` · `readSite`
✓ Gerador de catálogo no README a partir do frontmatter das skills, com modo --check/--write e validação de categoria — `scripts/generate_readme_catalog.py` · `load_skills`
✓ Verificação de paridade que compara blob SHA de SKILL.md e references/ contra repositórios-subconjunto via API pública do GitHub — `tools/check_subset_parity.py` · `main`
✓ Passo de cross-linking idempotente que converte menções de references/X.md e SKILL.md em links markdown — `scripts/crosslink_pass.py` · `link_references_in_skill_md`
✓ A maior parte do repositório (2240 arquivos) é conteúdo em Markdown de skills de marketing (brand, ads, SEO), sem lógica de agente — `dist/codex/.agents/skills/brand-archetype-system/SKILL.md` · `brand-archetype-system`

### sjtu-ipads/powerinfer — descartar

- Código: 2369 arquivos, 347 KB; linguagens: h 184 arq., cpp 172 arq., hpp 123 arq., py 67 arq., sh 45 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um motor de inferência C++/CUDA separado do agente. O único uso teórico seria apontar o gateway (F28A) para um servidor compatível OpenAI como o de examples/server, mas isso já está coberto por F28.6 (llama.cpp server) e não precisa do código deste repo.
- Já no plano: F28.6 (línguas compatíveis: vLLM, llama.cpp server), F28A (provedores locais), F34.17b (sugerir modelo local pelo hardware)

✓ Resolver de particionamento de neurônios ativos em GPUs a partir de dados de ativação, com exportação do split — `powerinfer-py/powerinfer/__main__.py` · `solve_gpu_split`
✓ Servidor HTTP compatível com OpenAI com slots, tarefas e sampling completo (fork do server do llama.cpp) — `smallthinker/tools/server/server.cpp` · `server_task`
✓ CLI de geração/carregamento de modelo com threadpools do ggml e sessão persistente em arquivo — `smallthinker/tools/main/main.cpp` · `llama_state_load_file`
✓ Runner que baixa modelos por protocolo (hf://, ollama://, file://) com download .partial e lock de arquivo — `smallthinker/tools/run/run.cpp` · `parse_options_with_value`
✓ Núcleo de backend de tensores ggml com CUDA/OpenCL/Metal — `ggml-backend.c` · `ggml_backend`
✓ CI extensa de quantização/perplexidade/LiORA sobre open_llama para validar regressões de precisão — `ci/run.sh` · `gg_run_ctest_release`
✓ Backend adicional smallthinker com suporte a SYCL/Vulkan/MUSA além de CUDA/Metal — `smallthinker/ci/run.sh` · `gg_run_ctest_debug`
✓ CLI genérica de exemplo de inferência com parser de params e sampling — `examples/main/main.cpp` · `llama_backend_init`

### trevin-creator/autoresearch-mlx — descartar

- Código: 10 arquivos, 38 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Baixa shards parquet do Hugging Face e treina tokenizador BPE com rustbpe/tiktoken — `prepare.py` · `train_tokenizer`
✓ Dataloader com empacotamento best-fit por BOS, sem padding — `prepare.py` · `make_dataloader`
✓ Avaliação em bits por byte independente de vocabulário — `prepare.py` · `evaluate_bpb`
✓ Portão de manter/descartar com bootstrap de P(melhor) sobre várias seeds e ledger em JSONL — `rigor.py` · `prob_improvement`
✓ Roda train.py via subprocess e extrai val_bpb por regex — `rigor.py` · `run_once`
✓ Modelo GPT em MLX com janelas deslizantes SSSL, value embeddings com gate e máscaras em cache — `train.py` · `CausalSelfAttention`
✓ Otimizador AdamW próprio com configuração de LR por tipo de parâmetro — `train.py` · `AdamW`
✓ Autoresearch é port de karpathy/autoresearch para MLX, treino single-device — `train.py` · `GPTConfig`

### vectara/awesome-agent-failures — descartar

- Código: 86 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada como código; no máximo, os estudos de caso poderiam inspirar cenários de teste de segurança (F26.4, 14.7), mas isso é documentação, não mecanismo reaproveitável.
- Já no plano: não

✓ A árvore contém 86 arquivos todos em Markdown/imagens; linguagens em bytes de código: nenhuma, e nenhum trecho de código foi encontrado — `README.md` · `-`
✓ Taxonomia de modos de falha em Markdown puro (injeção de prompt, alucinação de ferramenta, violação de escopo), sem implementação — `docs/taxonomy.md` · `-`
✓ Páginas de modos de falha sem código, apenas descrição textual de cada categoria de falha — `docs/failure-modes/prompt-injection.md` · `-`
✓ Lista de ferramentas de monitoramento/observabilidade de agentes (LangSmith, Phoenix, TruLens) só com links e descrição — `docs/tools/README.md` · `-`
✓ Guia de contribuição para adicionar novos estudos de caso, confirmando a natureza de lista curada — `CONTRIBUTING.md` · `-`
✗ Diretório de estudos de caso com apenas documentos descritivos de incidentes reais de agentes (ex.: RCE do Antigravity, exclusão de banco do Replit) — `docs/case-studies` · `-`

### voltagent/awesome-ai-agent-papers — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — como repositório de código não há nada a aproveitar; no máximo referências de leitura para F34.7/F37, que o plano já cobre.
- Já no plano: não (não há mecanismo a plano; papers de agentes são insumo de pesquisa, não código para F13–F37)

✗ Repositório com apenas 4 arquivos, nenhum byte de código em nenhuma linguagem — `README.md` · `(nenhum — arquivo é prosa/links de papers)`
✗ Sem trechos de código centrais: o resumo indica explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `(nenhum — lista curada de papers)`
✗ Diretrizes de contribuição para a lista, não implementação — `CONTRIBUTING.md` · `(nenhum — texto de diretrizes)`
✗ Texto legal padrão MIT, sem código — `LICENSE` · `(nenhum — texto legal)`
✗ Apenas padrões de ignore, sem conteúdo funcional — `.gitignore` · `(nenhum — padrões de ignore)`

### holi-lab/tribench-ko — indisponível

repositório inexistente ou privado

### lizonghang/prima.cpp — indisponível

repositório inexistente ou privado

### roseval/juru-7b — indisponível

repositório inexistente ou privado

### unicamp-dl/br-taxqa-r — indisponível

repositório inexistente ou privado
