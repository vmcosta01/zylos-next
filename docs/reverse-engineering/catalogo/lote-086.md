# Catálogo — lote 086

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 9 · descartar 40 · indisponível 1 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [aiming-lab/rsi-exam](https://github.com/aiming-lab/rsi-exam) | garimpar | Repositório pequeno de infra de avaliação (patch de CLI de agente + orçamento de tokens/tempo reportado ao agente) com código Python/shell real e um mecanismo de checkpoints de orçamento que tangencia o F25.2/34.18, mas não é infra central para o zylos. |
| 2 | [anthropic-experimental/sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime) | garimpar | Código real e testado de sandbox de rede/FS com mascaramento de credenciais e proxy de egress; é TypeScript, mas os mecanismos (filtro de domínio, sentinelas, violações, WFP/Seatbelt/seccomp) complementam o F17/F14 e o plano não cobre o proxy de re-assinatura/mascaramento |
| 3 | [aoci-spec/aoci-code](https://github.com/aoci-spec/aoci-code) | garimpar | Código Go real e maduro de servidor MCP stdio + CLI para manter um índice textual de 'cognição' do repositório, mas a maior parte do conceito já está coberta pelas fases de MCP, RAG e gestão de contexto do zylos. |
| 4 | [bioinfo/slopless](https://github.com/bioinfo/slopless) | garimpar | Hooks Python/TS reais e bem testados para o laço de ferramentas do Claude Code (guards de comando, portão de formatação, detector de 'slop' em prosa) que podem inspirar itens de governança e revisão do zylos, embora seja para outro harness e em Python/TS. |
| 5 | [browser-use/jev-ultrafast](https://github.com/browser-use/jev-ultrafast) | garimpar | Agente de navegador em Python com observação CDP e guards de frescor de página reais e testados; mecanismo de controle de navegador do zylos (32.14, 35.9) poderia se inspirar nos guards, mas é demo de produto e não Rust |
| 6 | [cassiiopeia/suh-devops-template](https://github.com/cassiiopeia/suh-devops-template) | garimpar | Template de DevOps/CI para mobile (Flutter/Expo) com CLI Node bem construída e skills de agente com memória versionada em Python; útil como referência pontual, não como base. |
| 7 | [cloudflare/sandbox-sdk](https://github.com/cloudflare/sandbox-sdk) | garimpar | Shim Rust sólido (backup/restauração transacional de diretório, montagem S3 gerenciada, protocolo stdin/stdout) que pode servir às fases de sandbox e estado persistente, apesar de acoplado a Workers/R2. |
| 8 | [cosmonaught/claude-code-cmv](https://github.com/cosmonaught/claude-code-cmv) | garimpar | Código TypeScript real e testado para gerenciar sessões de agentes de código (snapshot, branch, trim de contexto) — a ideia de aparar sessão JSONL e ramificar conversas é útil, mas é específico do formato de sessão do Claude Code e não é Rust. |
| 9 | [danielmiessler/personal_ai_infrastructure](https://github.com/danielmiessler/personal_ai_infrastructure) | garimpar | Sistema TypeScript real e grande (Pulse cron, Socrates SOAR, Router de modelos, STATVS registro de eventos), mas em TypeScript/Bun e com quase tudo já coberto pelas fases do zylos; só alguns mecanismos de registro/auditoria merecem garimpo. |
| 10 | [abdenasser/neohtop](https://github.com/abdenasser/neohtop) | descartar | É um monitor de processos estilo htop como app desktop Tauri/Svelte; não tem nenhum mecanismo ligado a agentes de IA que o plano do zylos não cubra com mais profundidade. |
| 11 | [aliyun/alibabacloud-oss-go-sdk-v2](https://github.com/aliyun/alibabacloud-oss-go-sdk-v2) | descartar | SDK Go completo e real do Alibaba Cloud OSS (object storage), mas sem qualquer mecanismo aproveitável para o zylos em Rust; integração com S3/OSS não é objetivo do plano. |
| 12 | [allenai/olmo](https://github.com/allenai/olmo) | descartar | É a base de código de pré-treinamento do OLMo (Python/PyTorch, configs de treino e dependências vendorizadas de LLM training infra), sem qualquer mecanismo reaproveitável para os domínios do zylos (gateway, agentes, sandbox, MCP, cockpit). |
| 13 | [alpbahadur/49-ide](https://github.com/alpbahadur/49-ide) | descartar | Código real mas todo em JavaScript/Node/Electron (controle remoto de terminais tmux do Claude Code via relay web), sem nenhum mecanismo Rust reaproveitável que o plano não cubra melhor |
| 14 | [andurilcode/accordo](https://github.com/andurilcode/accordo) | descartar | Ferramenta Python de configuração de servidores MCP em editores (Cursor/Claude/VS Code) com motor de workflows YAML em prompts; não é Rust e nada dela supera o que o plano já cobre. |
| 15 | [ankit-aglawe/tinyjev](https://github.com/ankit-aglawe/tinyjev) | descartar | Modelos de decisão minúsculos em Python (MLX/torch/Ollama) com demos e benchmarks; nada de infraestrutura Rust de agentes, gateway, sandbox, MCP ou orquestração que sirva ao zylos. |
| 16 | [asg017/sqlite-vss](https://github.com/asg017/sqlite-vss) | descartar | Extensão SQLite de busca vetorial em C++ com FAISS, arquivada e substituída; o plano do zylos já escolheu sqlite-vec para o índice vetorial do RAG. |
| 17 | [ashawkey/stable-dreamfusion](https://github.com/ashawkey/stable-dreamfusion) | descartar | Pesquisa de text-to-3D (NeRF/SDS) em Python/CUDA, sem relação com agentes de IA, gateway de modelos ou qualquer pilar do zylos. |
| 18 | [athena-ai-lab/athena-core](https://github.com/athena-ai-lab/athena-core) | descartar | Framework TypeScript/Node de plugins para agente com LLM, genérico e pequeno; nada que o plano zylos (Rust) ainda não cubra. |
| 19 | [athena-team/athena](https://github.com/athena-team/athena) | descartar | É um toolkit de reconhecimento de fala (ASR/TTS/KWS) em Python/TensorFlow e C++, sem qualquer relação com agentes de IA, gateways de modelos ou infraestrutura do zylos. |
| 20 | [autodistill/autodistill](https://github.com/autodistill/autodistill) | descartar | Framework Python de rotulagem/destilação de modelos de visão (base→target) para datasets do Roboflow; nada compartilha mecanismo com o zylos, que é Rust e não faz treino de modelos de visão. |
| 21 | [azure/ms-amp](https://github.com/azure/ms-amp) | descartar | Biblioteca Python de treino FP8 (MS-AMP) para PyTorch/DeepSpeed — nada reaproveitável em Rust para um projeto de agentes de IA. |
| 22 | [bentoml/bentoml](https://github.com/bentoml/bentoml) | descartar | Servidor de inferência de modelos ML em Python (ASGI/gRPC, empacotamento Bento, Docker/K8s) — domínio INFRA de ML serving, sem mecanismo reaproveitável para o núcleo Rust de agentes do zylos. |
| 23 | [bespokelabsai/curator](https://github.com/bespokelabsai/curator) | descartar | Biblioteca Python de geração de datasets em lote (batch/online) para fine-tuning; mecanismos de orquestração multiagente, custo e visualização já são cobertos pelo plano do zylos e o código é alheio à stack Rust. |
| 24 | [bmaltais/kohya_ss](https://github.com/bmaltais/kohya_ss) | descartar | GUI Python/Gradio para treino de Stable Diffusion (LoRA/Dreambooth), sem nenhum mecanismo reutilizável para agentes de IA em Rust. |
| 25 | [briansturgill/piecad](https://github.com/briansturgill/piecad) | descartar | É uma biblioteca Python de CAD/paramétrico (modelagem 3D, fillets, exportação 3MF) sem relação com agentes de IA, gateways, sandbox ou orquestração do zylos. |
| 26 | [browserbase/stagehand](https://github.com/browserbase/stagehand) | descartar | Código real e bem testado, mas é TypeScript e todo o valor (automação de navegador, CLI oclif, SDK do serviço cloud da Browserbase) serve a uma stack que o zylos não usa; os mecanismos transferíveis já têm análogos planejados. |
| 27 | [catalyst-team/catalyst](https://github.com/catalyst-team/catalyst) | descartar | Framework Python de deep learning (PyTorch) sem qualquer relação com agentes de IA, gateway de modelos ou infraestrutura do zylos. |
| 28 | [cfregly/ai-performance-engineering](https://github.com/cfregly/ai-performance-engineering) | descartar | Repositório Python/CUDA de engenharia de performance de GPU (livro com capítulos), sem nada em Rust ou aplicável ao gateway/agentes do zylos. |
| 29 | [chris-hughes10/pytorch-accelerated](https://github.com/chris-hughes10/pytorch-accelerated) | descartar | Biblioteca Python de loop de treinamento PyTorch com callbacks, sem relação com agentes de IA, gateway, MCP, sandbox ou qualquer componente do zylos (que é Rust). |
| 30 | [chronotope/chrono](https://github.com/chronotope/chrono) | descartar | Biblioteca madura de data/hora em Rust (chrono), mecanismo útil apenas como dependência pronta do crates.io, sem nenhum mecanismo reaproveitável que o plano do zylos ainda não cubra. |
| 31 | [cloudflare/cloudflare-os-starter](https://github.com/cloudflare/cloudflare-os-starter) | descartar | CLI TypeScript completa mas totalmente acoplada ao Cloudflare (Workers, Wrangler, Access, Gatekeepers) e sem mecanismo reaproveitável que o plano do zylos não cubra; o veredito antigo SKIP-INVIAVEL se mantém. |
| 32 | [cmu-safari/athena](https://github.com/cmu-safari/athena) | descartar | Simulador de CPU em C++ (fork de ChampSim) para pesquisa de prefetch/replacement de cache; nada compartilhável com o stack Rust do zylos. |
| 33 | [codeflash-ai/codeflash](https://github.com/codeflash-ai/codeflash) | descartar | Ferramenta Python/JS/Java/Go de otimização automática de performance via PRs, licença BUSL e sem sobreposição com o núcleo Rust do zylos |
| 34 | [coollabsio/coolify](https://github.com/coollabsio/coolify) | descartar | PaaS Laravel de deploy self-hosted (PHP/Svelte) sem mecanismo reaproveitável para agentes de IA em Rust; o plano já cobre as áreas adjacentes. |
| 35 | [cortexproject/cortex](https://github.com/cortexproject/cortex) | descartar | Cortex é um sistema de monitoramento (banco de séries temporais horizontalmente escalável do Prometheus) em Go, sem qualquer relação com agentes de IA, gateway de modelos, memória/RAG, MCP ou coordenação de agentes do zylos. |
| 36 | [datalab-to/chandra](https://github.com/datalab-to/chandra) | descartar | É um projeto Python de OCR de documentos (PDF/imagem → HTML/Markdown) com modelo dedicado, sem relação com agentes de IA em Rust do zylos. |
| 37 | [david-crty/databasement](https://github.com/david-crty/databasement) | descartar | Painel Laravel de backup/restauração de bancos de dados com agentes PHP para SSH; domínio (DevOps de DB) e stack (PHP/Livewire) não servem ao núcleo Rust do zylos. |
| 38 | [daytonaio/daytona](https://github.com/daytonaio/daytona) | descartar | O resumo não contém código algum: apenas README.md e imagens de logo, sem licença e sem símbolos; não há o que julgar tecnicamente. |
| 39 | [deep-floyd/if](https://github.com/deep-floyd/if) | descartar | É um modelo de difusão de geração de imagens em PyTorch (DeepFloyd IF), sem qualquer relação com agentes de IA, gateway, MCP ou infraestrutura do zylos. |
| 40 | [deeplethe/utopia](https://github.com/deeplethe/utopia) | descartar | Código real e maduro, mas é uma plataforma de grafo de conhecimento corporativo (ingestão de documentos, ontologia/RDF, resolução de entidades, servidor web com Postgres) sem relação com agentes de IA do zylos. |
| 41 | [deepseek-ai/deepseek-r1](https://github.com/deepseek-ai/deepseek-r1) | descartar | Repositório sem nenhum código: é só README, PDF e figuras; nada reaproveitável para o zylos. |
| 42 | [deepspeedai/deepspeed](https://github.com/deepspeedai/deepspeed) | descartar | Biblioteca Python/C++ de treinamento e inferência distribuída de LLMs (ZeRO, pipeline, kernels CUDA); nenhum mecanismo aproveitável para agentes de IA em Rust. |
| 43 | [z-lab/paroquant](https://github.com/z-lab/paroquant) | descartar | É um pacote de pesquisa em quantização de LLM (Python/CUDA/Metal) com scripts de ablação; nada de agentes, gateway ou orquestração e os trechos não mostram código central, só chamadas de CLI de experimento. |
| 44 | [z-lab/sparselora](https://github.com/z-lab/sparselora) | descartar | Biblioteca Python/PyTorch de esparsidade contextual em LoRA para treinar LLMs, totalmente fora do escopo Rust do zylos e não coberta nem necessária pelo plano. |
| 45 | [zcag/readdown-plugin](https://github.com/zcag/readdown-plugin) | descartar | Não há código real: 4 arquivos de configuração/documentação (plugin.json, .mcp.json, README, SKILL.md), 0 bytes de código e nenhuma linguagem detectada. |
| 46 | [zeglin/promptup](https://github.com/zeglin/promptup) | descartar | Hook bash pequeno e específico do UserPromptSubmit do Claude Code que só injeta instruções de reescrita de prompt no contexto; sem mecanismo reaproveitável que o plano não cubra. |
| 47 | [zipkero/cc-usage](https://github.com/zipkero/cc-usage) | descartar | Plugin TypeScript para exibir uma faixa de status (custo, limites de taxa, modelo, contexto) no prompt do Claude Code; é uma camada de UI de terminal sem mecanismo reutilizável para o zylos. |
| 48 | [zoom/zoom-chat-neural-search-assistant-sample](https://github.com/zoom/zoom-chat-neural-search-assistant-sample) | descartar | Exemplo tutorial em JavaScript (Zoom bot + Exa + Cerebras) sem nada que o plano Rust do zylos não cubra. |
| 49 | [zoom/zoom-teams-chat-snowflake-sample](https://github.com/zoom/zoom-teams-chat-snowflake-sample) | descartar | Tutorial de exemplo em JavaScript que integra bot do Zoom Teams com agentes Cortex do Snowflake; sem licença e sem mecanismo reaproveitável para o projeto Rust zylos. |
| 50 | [blainesmith33/umb-governance-stack](https://github.com/blainesmith33/umb-governance-stack) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### aiming-lab/rsi-exam — garimpar

- Código: 26 arquivos, 14 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de budget.py — relatar ao agente, em checkpoints, quanto do orçamento de tokens e de tempo já foi gasto, lendo os logs dos próprios harnesses — pode inspirar itens de eficiência de tokens e do laço de melhoria do harness (25.2, 34.18). O patch de flags de CLI de agentes externos ilustra armadilhas de integração com CLIs de terceiros úteis para 27.9/27.10. O restante (prompts de um exame específico, docs de rede/Docker) não serve.
- Já no plano: 25.2, 34.18, parcialmente 27.9/27.10

✓ Script que corrige (patch) o adaptador antigravity do harbor para adicionar a flag --print-timeout com padrão 12h, evitando que tarefas longas sejam cortadas aos 5 minutos, com verificação de idempotência e backup do arquivo alvo — `infra/harbor/patch-antigravity-flags.sh` · `CLI_FLAGS`
✓ Lê os rollouts JSONL do codex para somar tokens de saída consumidos, pegando o último registro de token_count da sessão mais recente — `infra/prompts/budget.py` · `codex`
✓ Localiza os logs de projeto do claude-code via CLAUDE_CONFIG_DIR e soma usage.output_tokens das mensagens do tipo assistant — `infra/prompts/budget.py` · `claude_logs`
✓ Define uma cadeia de leitores (READERS) que cobre codex, claude, gemini, qwen, kimi e grok, usando o primeiro que conseguir medir o consumo — `infra/prompts/budget.py` · `READERS`
✓ Emite avisos de checkpoint percentual (1,2,4,...,99) com arquivo de estado para não repetir aviso, instruíndo o agente a encerrar e deixar a versão para avaliação em /app/methods/main/ — `infra/prompts/budget.py` · `_fire`
✓ Descobre o início da execução do agente lendo o primeiro evento com timestamp dos transcripts dos vários harnesses (codex, claude, grok) ou o mtime mais antigo dos logs tee em /logs/agent — `infra/prompts/budget.py` · `started_at`
✓ Regenera o template Jinja de instruções concatenando o markdown de método com o bloco de instrução da tarefa e o caminho /app/AUTORESEARCH.md para releitura pelo agente — `infra/prompts/build.sh` · `autoresearch.j2`

### anthropic-experimental/sandbox-runtime — garimpar

- Código: 381 arquivos, 79 KB; linguagens: ts 50 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de design para o egress de verdade do F14.3 e para o sandbox nativo multi-SO do F17 (10-12): filtro de rede por domínio/IP, sentinelas de credencial que impedem vazamento de segredos ao provedor (relação com 35.7) e monitor de violações. A re-assinatura SigV4 e o proxy com decider por fd são mecanismos concretos que o plano não cobre, embora exijam portar de TypeScript para Rust.
- Já no plano: parcialmente: F17 (17.10-17.12, 32.5), F14.3 (egress) e 35.7 cobrem sandbox nativo, egress e mascaramento; o proxy de egress com re-assinatura de credenciais e sentinelas não está no plano

✓ CLI `srt` roda comandos em sandbox com restrição de rede e filesystem, com instalação no Windows que provisiona usuário dedicado `srt-sandbox` e filtros WFP — `src/cli.ts` · `installWindowsSandboxAsync`
✓ Gerenciador central exporta spawn de processos em sandbox e store de violações — `src/index.ts` · `SandboxManager`
✓ Proxy HTTP que decide cada requisição via 'decider' externo por file descriptors, com terminação TLS opcional — `src/proxy-cli.ts` · `startProxyOnly`
✓ Classificação e re-assinatura de AWS SigV4 para que credencial mascarada funcione através do proxy (par fake/real por host) — `src/sandbox/aws-sigv4.ts` · `detectSigv4`
✓ Substituição streaming de sentinelas de credencial em corpos de requisição, sem buffer inteiro, com direção fail-safe para o fake — `src/sandbox/body-substitution.ts` · `prepareBodySubstitution`
✓ Registro em memória de pares de credenciais AWS mascaradas, com auto-detecção das variáveis convencionais — `src/sandbox/credential-aws-pairs.ts` · `registerAwsPairs`
✓ Helpers de endereço com parsing CIDR, IPv4 embutido em IPv6 (NAT64/6to4) e detecção de loopback para o guard de endereços resolvidos — `src/sandbox/address.ts` · `embeddedIPv4`
✗ Suíte extensa de testes de sandbox por plataforma (Seatbelt no macOS, bwrap/seccomp no Linux, WFP/MXC no Windows) — `test/sandbox/macos-seatbelt.test.ts` · `SandboxManager`

### aoci-spec/aoci-code — garimpar

- Código: 1891 arquivos, 112 KB; linguagens: go 343 arq., py 27 arq., sh 8 arq., js 2 arq., jsx 1 arq.; licença detectada: LICENSE: # Functional Source License, Version 1.1, MIT Future License  (modelo: Functional Source License 1.1 (MIT Future License) — uso restrito por 2 anos, muda para MIT depois; evitar dependência direta de código)
- Serve ao zylos: As ideias de ledger de uso de ferramentas, modelo de erro classificado com sugestão de próximo passo, e o drill de migração entre binários com aprovação humana gravada são aproveitáveis como referência para o rastro/livro de evidências (F14) e o portão diferencial (34.4). O mecanismo de reler o estado a cada chamada em vez de cachear respalda o 35.8. O índice textual por nome com orçamento de tokens é paralelo ao 34.21/25.2.
- Já no plano: 27A (servidor MCP), 34.21, 35.8, 37.6, 14.4-14.6 (evidências/rastro), 34.4

✓ Servidor MCP com 9 ferramentas fixas (aoci_rules, aoci_overview, aoci_search etc.) que relê índice/baseline/config a cada chamada e recupera panics como resultado de erro MCP — `internal/mcptools/server.go` · `guard`
✓ Modelo de erro classificado Fail{Code,Msg,Hint} com códigos estáveis (not_initialized, index_invalid, write_conflict) que alimenta tanto MCP quanto CLI — `internal/mcptools/server.go` · `Fail`
✓ CLI `aoci index` que monta inventário do repositório com tamanho, linhas e seção sugerida por item — `internal/cli/index.go` · `BuildInventory`
✓ Servidor web local somente leitura que exige bind em loopback, token Bearer de 32 bytes gerado por crypto/rand, CSP restritiva e comparação constante do token — `internal/ui/server.go` · `Serve`
✓ Ledger de eventos de uso (operações, contagem de caminhos, duração em ms) gravado junto às operações do CLI — `internal/cli/index.go` · `ledger.Append`
✓ Drill de migração black-box que roda um binário antigo e um novo contra repositórios descartáveis, validando plano, aprovação humana e prova de alinhamento — `scripts/blackbox/legacy-migration/main.go` · `authorLegacyRepository`
✓ Experimento de longa duração que mede leituras de overview, tokens estimados do índice e consistência do ledger entre checkpoints de refresh — `scripts/blackbox/longrun-refresh/main.go` · `runThresholdExperiment`
✓ Verificação de conteúdo que proíbe palavras de propaganda/claims excessivos em arquivos do próprio repositório, com tabela de termos — `internal/safetycmd/main.go` · `CheckForbiddenClaims`

### bioinfo/slopless — garimpar

- Código: 51 arquivos, 98 KB; linguagens: py 9 arq., ts 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões dos guards (ancoragem em posição de comando, desembrulho de ssh/sh -c, fail-open, testes nos dois sentidos) servem de referência concreta para o egress/checker do F14.3, o detector de injeção do F14.7 e a política declarativa do 32.8; o detector de slop e o statusline informam qualidade de prosa/documentação e observabilidade de custo/cache (37.7, 35.2). É Python/TS para o harness do Claude Code, então seria reimplementado, não dependido.
- Já no plano: F14 (14.3 egress, 14.7 detector), 32.8, 34.1, 37.7, 35.2

✓ Guard PreToolUse que nega kill de grupo de processo (kill -9 -$PGID / -1), com análise consciente de aspas, heredocs e desembrulho de executores (ssh, sh -c), falhando aberto — `hooks/block-kill-pgid.py` · `targets_a_group`
✓ Módulo compartilhado que desembrulha comandos dentro de ssh/sh -c para os guards verem o comando interno, distinguindo menção em aspas de invocação real — `hooks/exec_unwrap.py` · `unwrap`
✓ Guard PreToolUse que nega rm -rf ancorado na posição de comando (não substring), permitindo menções em strings e heredocs de dados — `hooks/block-rm-rf.py` · `RM_RF`
✓ Portão PostToolUse que só formata com formatador que o projeto explicitamente configurou (marcadores .prettierrc/ruff.toml etc.), com selftest em ambas as direções — `hooks/format-gate.py` · `planned_commands`
✓ Suíte de controles que testa os guards nos dois sentidos (deny e allow), incluindo bypass por wrapper ssh/sh -c e varredura de tráfego real do histórico de sessão — `hooks/test_public_guards.py` · `verdict`
✓ Detector de 'AI slop' em prosa com famílias de regex (W01..W10), isenção preservando offsets de código/frontmatter/URLs, modo hook e selftest — `slopcheck/slopcheck.py` · `Family`
✓ Status line do Claude Code lendo JSON do stdin: barra de contexto com tokens/compaction, janelas de rate limit, custo e taxa de queima, hit ratio de prompt cache — `statusline.py` · `build`
✓ Hook PreToolUse que reescreve consultas de WebSearch adicionando o ano via hookSpecificOutput.updatedInput, com selftest — `hooks/websearch-year.py` · `decide`

### browser-use/jev-ultrafast — garimpar

- Código: 41 arquivos, 48 KB; linguagens: py 12 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de guardas de frescor (page_key + guard por nó antes do input, hit-test de elemento coberto) e a observação por CDP com identidade estável de nós servem de referência para o navegador do desktop do zylos (32.14) e para rotinas por demonstração (35.9), inclusive o modelo de testes de regressão de guardas sem LLM. A separação modelo-forte-escolhe/modelo-barato-escreve-texto dialoga com 34.22/37.9, mas o código é Python de demo e não integrável diretamente.
- Já no plano: parcialmente: 32.14 (navegador com cookies importados), 35.9 (rotina por demonstração) e 34.22/37.9 (modelo forte planeja, barato executa); as guardas de frescor por si não estão cobertas

✓ Agente com laço predict/act orientado a comandos, estado serializável via snapshot() e detecção de StalePage que reobserva a página sem nova chamada ao modelo — `jev_ultrafast/agent.py` · `Agent`
✓ Observação única via snapshot.js injetado por CDP que enumeram elementos visíveis com identidade estável de nó (WeakMap), papéis ARIA e ações click/fill/select, com fingerprint SHA-256 do estado — `jev_ultrafast/browser.py` · `browser_operation`
✓ Guard de frescor antes de cada ação: valida page_key e guard por nó (visibilidade, habilitado, valores) e rejeita clique em alvo coberto ou substituído — `jev_ultrafast/browser.py` · `fresh`
✓ Validação estrita da resposta do modelo: probabilidades somam 1, escolha dentro do espaço de ações válido, confiança finita; resposta inválida não executa ação — `jev_ultrafast/model.py` · `validate_choice`
✓ Espaço de ações tipado: uma pergunta para a operação e outra para o alvo, evitando seleção de operação sem alvo válido — `jev_ultrafast/model.py` · `action_space`
✓ Geração de texto de campos por modelo pequeno OpenAI-compatível separado, com JSON rígido de uma chave e proibição de inventar dados pessoais — `jev_ultrafast/model.py` · `field_text`
✓ Inspector local apenas em loopback com token aleatório, checagem de Host/Origin e trava de um passo por vez — `jev_ultrafast/demo.py` · `Handler`
✓ Testes de regressão de guardas sem chamadas de modelo em página fixture: alvo movido, desabilitado, oculto, substituído, coberto por overlay e navegação invalidam estado — `scripts/check_guards.py` · `main`

### cassiiopeia/suh-devops-template — garimpar

- Código: 1402 arquivos, 65 KB; linguagens: py 607 arq., js 122 arq., sh 12 arq., ts 4 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O scripts/common/memory.py é a peça mais interessante: histórico ok/fail, staleness, marca verify e teto de exposição diária são heurísticas concretas para os itens 32.6 e 34.20 (memória em camadas e curadoria), embora o plano já cubra a arquitetura RAG. O padrão 'resposta sempre em JSON com diagnóstico de erro' das skills CLIs serve ao item 27 (ferramentas MCP) e ao detector de simulação do F13.5. Os workflows de CI por tipo de projeto não servem: são mobile/loja de apps, fora do escopo do zylos.
- Já no plano: Parcialmente: 32.6/34.20 (curadoria e memória em camadas), 35.8 (controle de exposição de contexto), 27.1-27.4 (ferramentas com resposta estruturada) e F13.5 já cobrem o essencial; a heurística de ranking ok/fail/verify é o detalhe novo.

✓ CLI Node com pipeline detect→integrar→sumário, modo doctor somente leitura e modo options que emite esquema JSON para agentes lerem sem rede — `src/index.js` · `runCore`
✓ Resolução de idioma com ordem de precedência (flag > env > CI fixado em inglês > locale do sistema) e função para renderizar logs em inglês independentemente do idioma da tela — `src/i18n/index.js` · `resolveLang`
✓ Motor de migrações legado idempotente baseado em sinais, com tiers safe/confirm/ask e aplicação que tolera falha parcial — `src/core/migrations/index.js` · `runMigrations`
✓ Memória de skill em Python só com biblioteca padrão: similaridade por sobreposição de palavras, histórico ok/fail, marcação de staleness e teto de exposição diária por slot — `scripts/common/memory.py` · `find_similar`
✓ Memória antiga ou com falhas dominantes não é apagada, é marcada verify e rebaixada no ranking; entrada oculta quando fail >= ok + 2 — `scripts/common/memory.py` · `needs_verify`
✓ CLI de skill que devolve sempre um único JSON ao agente, inclusive erros de argumento com diagnóstico did_you_mean e known_fix — `skills/pro-launch/scripts/pro_launch/cli.py` · `emit_shaped`
✓ CLI de skill GitHub com registro declarativo de comandos, detecção de nomes duplicados e ordem de ajuda centralizada — `skills/pro-github/scripts/pro_github/cli.py` · `load_commands`
✗ Grande biblioteca de workflows reutilizáveis de CI/CD por tipo de projeto (Flutter iOS/Android, React/Expo, Spring, Node, Python) e scripts de changelog/versão — `.github/workflows/project-types/flutter/PROJECT-FLUTTER-CI.yaml` · `PROJECT-FLUTTER-CI`

### cloudflare/sandbox-sdk — garimpar

- Código: 298 arquivos, 44 KB; linguagens: ts 64 arq., rs 29 arq.; licença detectada: LICENSE: packages/sandbox/LICENSE (modelo: Apache-2.0/MIT (LICENSE e packages/sandbox/LICENSE; verificar o texto real ao assimilar))
- Serve ao zylos: O padrão de shim Rust com protocolo stdin/stdout e backup/restauração transacional de diretório se encaixa no F17 (escada de executores, arquivos de entrada/saída em 17.9) e no checkpoint/rollback do 37.5; a troca atômica com verificação é um mecanismo concreto que o plano não detalha. O controle de montagem s3fs é menos relevante, pois o zylos prioriza execução sem Docker. A parte TypeScript é presa a Workers/R2 e serve só como referência de design de concessões.
- Já no plano: F17 (17.1, 17.9, 17.10-17.12), 37.5, 34.23 parcialmente

✓ Shim binário Rust que despacha comandos (s3-mount, directory-backup, operações de arquivos) via stdin/stdout com protocolo próprio — `crates/sandbox-tools/src/main.rs` · `run`
✓ Backup de diretório como stream tar comprimido com zstd e multipart paralelo, com trava por contêiner e troca atômica na restauração (extração ao lado e swap) — `crates/sandbox-tools/src/directory_backup/mod.rs` · `Session`
✓ Restauração só troca o alvo depois de verificar integridade e receber confirmação do pacote, deixando o alvo intacto em aborto — `crates/sandbox-tools/src/directory_backup/mod.rs` · `request_swap`
✓ Controle de montagem FUSE s3fs com estados (Adopt/Repair/Start), marcador persistido e detecção de montagem não gerenciada/stale — `crates/sandbox-tools/src/s3_mount/mod.rs` · `prepare_mount`
✓ Gateway TypeScript que só serve uploads de partes (PUT /parts/N) ou leituras por intervalo (GET /object com Range) conforme a concessão ativa, com a chave vinda das props e nunca da requisição — `packages/sandbox/src/directory-backup/gateway.ts` · `handleDirectoryBackupRequest`
✓ Proxy S3 no Worker com lista branca de cabeçalhos encaminhados e classificação da resposta upstream (usable, rejected-credentials, rejected-not-found, unavailable) para inspeção — `packages/sandbox/src/s3-mount/gateway.ts` · `handleS3GatewayRequest`
✓ Operações de arquivo primitivas (mkdir, read, write, remove, rename, stat, lstat) implementadas no shim Rust — `crates/sandbox-tools/src/files/mod.rs` · `run`

### cosmonaught/claude-code-cmv — garimpar

- Código: 121 arquivos, 43 KB; linguagens: ts 40 arq., tsx 12 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência conceitual para os itens de gestão de contexto e sessões do zylos: análise de composição do contexto e trim/seleção do que apara (relaciona-se a 37.6 /contexto e /compactar e 35.8 contexto em 3 camadas), e o benchmark de custo com break-even de cache miss é um modelo para o benchmark de 25.2 (eficiência de tokens). O código em si é TypeScript acoplado ao formato de sessão do Claude Code, então não é assimilável diretamente — só a metodologia e as métricas.
- Já no plano: 37.6, 35.8, 25.2 (parcialmente; o trim de sessão JSONL em si não está coberto)

✓ CLI com 16 subcomandos (snapshot, branch, trim, benchmark, hook, dashboard TUI) que gerencia sessões de agentes de código como se fossem git — `src/index.ts` · `registerSnapshotCommand`
✓ Trim automático de transcrições JSONL disparado por hooks PreCompact/PostToolUse, com backup, rotação e substituição atômica do arquivo — `src/commands/auto-trim.ts` · `trimJsonl`
✓ Trimmer que remove/apara resultados de ferramentas, assinaturas de thinking, histórico de arquivos e imagens, preservando mensagens de usuário/assistente, com métricas de redução — `src/types/index.ts` · `TrimMetrics`
✓ Análise de composição do contexto (toolResults, thinkingSignatures, fileHistory, conversation) com percentuais e limite de contexto — `src/types/index.ts` · `SessionAnalysis`
✓ Criação de branch: copia uma sessão a partir de um snapshot, gera novo session ID e opcionalmente trima o contexto antes de relançar o agente — `src/commands/branch.ts` · `createBranch`
✓ Benchmark de custo que compara custo por turno com e sem trim, incluindo penalidade de cache miss e ponto de break-even em turnos — `src/commands/benchmark.ts` · `analyzeCacheImpactWithRealTrim`
✓ TUI dashboard (Ink) roda em processo filho via fork para não quebrar o stdin no Windows — detalhe concreto de robustez de terminal — `src/tui/index.tsx` · `launchDashboard`
✓ Instalação automática de hooks nas settings do Claude Code via postinstall, com substituição idempotente de entradas antigas — `src/postinstall.ts` · `buildHookConfig`

### danielmiessler/personal_ai_infrastructure — garimpar

- Código: 4296 arquivos, 109 KB; linguagens: ts 1659 arq., tsx 171 arq., sh 18 arq., js 7 arq., mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de design para três pontos: o registro de eventos append-only com selo, verificação e cursores de consumidor (STATVS) para endurecer o livro de evidências do F14; o parser cron total com validação na leitura e job desabilitado com motivo (F21/F20); e a redação de segredos por forma antes de qualquer envio ao provedor (35.7). O roteador SOAR propose-default com flap guard e idempotência por marcador também é padrão aplicável ao F21.
- Já no plano: F14 (livro de evidências), F20/F21 (daemon e SOAR), 35.7 (filtro de dados sensíveis antes do provedor), 35.1 (recibos), 16.8 (audit log), 32.7 (agendamento)

✓ Daemon de cron real que carrega PULSE.toml e PULSE.user.toml, valida expressões cron na leitura e desabilita job inválido com motivo persistido no estado — `LifeOS/install/LIFEOS/PULSE/lib.ts` · `checkSchedule`
✓ Parser cron total e defensivo: expressões limitadas a 512 chars, termos validados por regex e passo zero rejeitado explicitamente — `LifeOS/install/LIFEOS/PULSE/lib.ts` · `parseField`
✓ Motor de avaliação por modelo que recusa chamadas contendo formas de segredo antes do fetch e aplica redação de e-mails/telefones/credenciais em todo estado estruturado — `LifeOS/install/LIFEOS/ASSAY/Engine.ts` · `redactState`
✓ Roteador de agentes/modelos que resolve rota por arquivo de agente, valida paridade entre roster e registro e aponta violações de escada de esforço (ex.: Haiku só no rung low) — `LifeOS/install/LIFEOS/ROUTER/Router.ts` · `routeOf`
✓ Roteador SOAR propose-default que registra achados em registry, abre ticket no GitHub com busca idempotente por marcador e aplica flap guard com cooldown por instância — `LifeOS/install/LIFEOS/SOCRATES/Router.ts` · `planRoutes`
✓ Registro de estado como log de eventos com append, seal, verificação, recusa por classe de privacidade/credencial e cursores de consumidor (readSince/commit) — `LifeOS/install/LIFEOS/STATVS/index.ts` · `writeEventOnce`
✓ Registro de entidades com registry fechado de tipos (GENERA), verificação de movimentação e resolução somente leitura de todas as stores mapeadas para RES — `LifeOS/install/LIFEOS/CENSVS/index.ts` · `canMove`
✓ Comparação recorde-vs-vivo das execuções de workflow com janela de 7 dias e margem de acomodação de 60s para evitar diferenças de corrida — `LifeOS/install/LIFEOS/CENSVS/live/run.ts` · `runSource`
✓ Shell Electron com sandbox real: contextIsolation, sem Node nas views, permissões negadas por padrão e navegação restrita à página confiável — `LifeOS/install/LIFEOS/PULSE/Dashboard/main.ts` · `restoreWindowBounds`

### abdenasser/neohtop — descartar

- Código: 395 arquivos, 16 KB; linguagens: svelte 135 arq., ts 42 arq., rs 24 arq., js 17 arq., mjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o zylos já planeja monitor de processo longo (37.14), diagnóstico de sistema (17.8) e desktop Tauri (F19) com mais escopo. No máximo serviria como referência visual de UI de monitoramento, não como código a reaproveitar.
- Já no plano: não

✓ App desktop de monitoramento de processos em Tauri com comandos Rust expostos ao frontend Svelte — `src-tauri/src/commands.rs` · `commands`
✓ Interfaces TypeScript tipadas para processos, estatísticas do sistema e dispositivos GPU — `src/lib/types/index.ts` · `Process`
✓ Filtragem de processos com busca por termo, regex com cache e suporte a consulta de porta — `src/lib/utils/index.ts` · `filterProcesses`
✓ Parser de termos de busca de porta ('port:443' ou ':3000') usado no filtro — `src/lib/utils/index.ts` · `parsePortTerm`
✓ Ordenação de processos com pinos, direção configurável e heurística de leitura/escrita de disco — `src/lib/utils/index.ts` · `sortProcesses`
✓ Snapshot de monitoramento com processos, stats, GPUs, histórico de amostras e estado de pausa — `src/lib/types/index.ts` · `MonitorSnapshot`
✓ Modal de confirmação para matar processo exportado pelo índice de componentes — `src/lib/components/modals/index.ts` · `KillProcessModal`
✓ Utilitário de debounce para reduzir operações caras no frontend — `src/lib/utils/index.ts` · `debounce`

### aliyun/alibabacloud-oss-go-sdk-v2 — descartar

- Código: 635 arquivos, 92 KB; linguagens: go 415 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente expõe operações de access point (listar, obter, políticas PUT/GET/DELETE) montando OperationInput e chamando invokeOperation — `oss/api_op_accesspoint.go` · `ListAccessPoints`
✓ Listagem de objetos com paginação (Marker/NextMarker/IsTruncated) e desescapamento de encoding url para prefix, marker e chaves — `oss/api_op_bucket.go` · `ListObjects`
✓ Gerenciamento de CORS de bucket com regras tipadas (AllowedOrigins, AllowedMethods, preflight OptionObject) — `oss/api_op_bucket_cors.go` · `PutBucketCors`
✓ Mapeamento de CNAME com verificação de domínio via token e configuração de certificado TLS — `oss/api_op_bucket_cname.go` · `CreateCnameToken`
✓ Configuração de criptografia no lado do servidor do bucket (SSEAlgorithm KMS/AES256/SM4) — `oss/api_op_bucket_encryption.go` · `PutBucketEncryption`
✓ Recursos de monitoramento de acesso e leitura direta de objetos Archive — `oss/api_op_bucket_accessmonitor.go` · `PutBucketAccessMonitor`
✓ Assinatura de requisições via pacote signer com SubResource registrado nos metadados da operação — `oss/api_op_accesspoint.go` · `invokeOperation`
✗ Árvore contém módulo 'agentic' (buckets agênticos, ACL, quota, versioning), mas os trechos centrais mostrados não revelam mecanismos de orquestração de agentes, apenas APIs de storage — `oss/agentic/client.go` · `ListObjects`

### allenai/olmo — descartar

- Código: 1354 arquivos, 57 KB; linguagens: py 383 arq., sh 49 arq., cpp 4 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI 'gantry' para submeter experimentos de treino ao cluster Beaker, com secrets, prioridades e montagem de datasets — `inference/efficiency/dependencies/efficiency-pentathlon/eb_gantry/__main__.py` · `run`
✓ Pipeline de benchmark de eficiência de inferência com passos de predição e métricas — `inference/efficiency/dependencies/efficiency-pentathlon/efficiency_benchmark/__main__.py` · `PredictStep`
✓ Wrapper do modelo OLMo como modelo HF com geração causal e checkpointing de gradiente — `hf_olmo/modeling_olmo.py` · `OLMoForCausalLM`
✓ Conversão de checkpoints OLMo (sharded/S3) para formato HuggingFace, com unsharding e upload — `hf_olmo/convert_olmo_to_hf.py` · `convert_checkpoint`
✓ Configuração do modelo registrada no ecossistema transformers — `hf_olmo/configuration_olmo.py` · `OLMoConfig`
✓ Fixtures de treino/modelo/tokenizador para testes pytest do código de treino — `conftest.py` · `train_config`
✓ Dependência vendorizada inteira de quantização GPTQ com kernels CUDA/C++ — `inference/compression/dependencies/AutoGPTQ/auto_gptq/modeling/_base.py` · `BaseQuantizeConfig`
✗ Duzentas dezenas de YAML de treino/annealing (peteish7, OLMo-2, etc.), não código reutilizável — `configs/official-1124/OLMo2-7B-stage1.yaml` · `TrainConfig`

### alpbahadur/49-ide — descartar

- Código: 206 arquivos, 169 KB; linguagens: js 114 arq., sh 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript/Node/Electron, enquanto o zylos é Rust. Como inspiração de produto, a ideia de raspagem de estado de terminais remotos e painel mobile já está coberta pelas fases F20 (daemon), F23 (cockpit) e F25.3 (acesso pelo celular).
- Já no plano: F20 (daemon/serviço), F23 (cockpit real), F25.3 (acesso pelo celular), 18.x (persistência e migrações)

✓ Agente em Node conecta a um relay na nuvem e faz screen scraping de panes do tmux a cada 2s para detectar o estado do Claude — `agent/src/index.js` · `pushStatesNow`
✓ Gerenciador de terminais anexados via tmux/ttyd no lado do agente — `agent/src/terminalManager.js` · `terminalManager`
✓ Servidor Express com relay WebSocket entre navegadores e agentes, Helmet/CSP, OAuth GitHub/Google e modo local aberto — `cloud/src/index.js` · `setupWebSocketRelay`
✓ Banco SQLite via better-sqlite3 com migrações por try/ALTER ad hoc (sem versionamento user_version) — `cloud/src/db/index.js` · `initDatabase`
✓ App desktop Electron que spawna os serviços Node, gerencia tray, atualização automática e rebuild de better-sqlite3 por ABI — `desktop/src/main.js` · `prepareServices`
✓ Cliente de relay WebSocket no agente com autenticação por token e detecção de agente duplicado — `agent/src/relayClient.js` · `RelayClient`
✓ Autorização de comando com sanitização de caminhos no agente — `agent/services/sanitize.js` · `sanitize`
✗ UI web de canvas de panes (terminal, notas, iframe, git graph) otimizada para celular com gestos e orçamento de payload — `cloud/src-client/modules/payload-budget.js` · `payload-budget`

### andurilcode/accordo — descartar

- Código: 174 arquivos, 67 KB; linguagens: py 51 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27A/27.1 (servidor MCP completo), 27.2 (transporte stdio), 27.27 (configuração dos editores) e F34 item 34.15 já cobrem MCP e configuração de editores

✓ CLI Typer que escreve/remova entradas de servidores MCP nos arquivos de configuração de plataformas (mcpServers em JSON) — `src/accordo_cli/handlers/claude.py` · `ClaudeDesktopHandler`
✓ Handlers por plataforma (Cursor, VS Code, Claude Code/Desktop) com merge e backup de configuração — `src/accordo_cli/handlers/base.py` · `BaseConfigHandler`
✓ Servidor MCP em Python (fastmcp, transporte stdio) que registra prompts de descoberta e fases de workflow — `src/accordo_workflow_mcp/server.py` · `register_phase_prompts`
✓ Persistência de sessões de workflow em arquivos .accordo/sessions em MD/JSON com retenção e arquivamento — `src/accordo_workflow_mcp/config.py` · `ServerConfig`
✓ Modo cache opcional com ChromaDB e embeddings sentence-transformer para restaurar sessões de workflow por busca semântica — `src/accordo_workflow_mcp/server.py` · `SessionSyncService`
✓ Validação estrutural de configs MCP (command, args, env) antes de salvar — `src/accordo_cli/handlers/base.py` · `validate_server_config_raw`
✗ Motor de execução de workflows YAML com estados por nó — `src/accordo_workflow_mcp/utils/workflow_engine.py` · `workflow_engine`

### ankit-aglawe/tinyjev — descartar

- Código: 138 arquivos, 66 KB; linguagens: py 45 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime de decisão que carrega checkpoints locais (MLX ou torch) e responde perguntas tipadas (boolean/choice/score) em um único forward pass, sem geração de tokens — `tinyjev/agent.py` · `Agent`
✓ Servidor HTTP local com rotas /predict e /v1/systemone para servir um checkpoint — `tinyjev/serve.py` · `serve`
✓ CLI com subcomandos convert, serve, ask e models para converter checkpoints e responder requisições — `tinyjev/cli.py` · `main`
✓ Backend Ollama integrado via OllamaAgent para rodar modelos através de um Ollama local — `tinyjev/ollama.py` · `OllamaAgent`
✓ Conversão de checkpoints upstream (nanojev, kev sobre Qwen3) para o layout tinyjev-v2 com quantização 4/8 bits no backend MLX — `tinyjev/convert.py` · `convert`
✓ Benchmarks de verificação de decisão com relatório de acurácia, taxa de resposta positiva e acurácia em itens negativos — `benchmarks/noul_checks/run.py` · `score`
✓ Demo tipo triage/gate com limiar de confiança que separa decisões autônomas de casos para revisão humana — `demos/gate_desk.py` · `GATE`
✓ Demo de agente de jogo (ViZDoom) com roteador tático determinístico e o modelo escolhendo entre ações discretas — `demos/doom_corridor.py` · `route`
✗ Benchmarks comparando decisões paralelas em um forward pass contra geração JSON via API da OpenAI, medindo decisões por segundo — `benchmarks/semif_shape/run.py` · `main`

### asg017/sqlite-vss — descartar

- Código: 192 arquivos, 86 KB; linguagens: py 9 arq., sh 6 arq., ts 5 arq., js 4 arq., go 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 22.2 (Índice vetorial com sqlite-vec em crates/zylos-rag/src/indice.rs) e 22.3 (busca híbrida BM25+vetor) já cobrem esse papel com abordagem mais atual

✓ Extensão SQLite de busca vetorial que embute índices FAISS (IndexFlat, IndexIVFPQ) em virtual tables, com armazenamento em shadow tables ou em disco — `src/sqlite-vss.cpp` · `vss_index`
✓ Virtual table de índice VSS com cursor que executa busca k-NN, busca por faixa de distância e fullscan — `src/sqlite-vss.cpp` · `vss_index_cursor`
✓ Métricas de distância expostas como funções SQL (L1, L2, Linf, produto interno, similaridade de cosseno) sobre vetores float32 — `src/sqlite-vss.cpp` · `vss_cosine_similarity`
✓ Extensão companheira de manipulação de vetores: conversão entre JSON, blob com cabeçalho e blob bruto, mais virtual table fvecsEach para iterar arquivos fvecs — `src/sqlite-vector.cpp` · `vectorFromBlobValue`
✓ Binding Rust que registra as funções de inicialização das extensões via sqlite3_auto_extension e testa vss_version e vector_to_json com rusqlite — `bindings/rust/src/lib.rs` · `sqlite3_vss_init`
✓ Binding de linguagens variadas (Python, Ruby, Go, Node, Deno, Elixir) que só carregam a extensão compilada, sem lógica de vetor própria — `bindings/deno/mod.ts` · `loadVss`
✗ Benchmarks SQL com SIFT1M comparando busca flat e IVFFlat — `benchmarks/sift1m/query-ivfflat.sql` · `fvecsEachConnect`

### ashawkey/stable-dreamfusion — descartar

- Código: 178 arquivos, 79 KB; linguagens: py 83 arq., sh 16 arq., cpp 4 arq., h 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Treina NeRF guiado por difusão via CLI com argparse, com opções de SDS, dmtet e perpneg — `main.py` · `LoadFromFile`
✓ Fábrica de encoders que escolhe entre implementações torch, CUDA e taichi (frequency, sphere_harmonics, hashgrid, tiledgrid) — `encoding.py` · `get_encoder`
✓ Ativação trunc-exp customizada com backward manual para AMP — `activation.py` · `_trunc_exp`
✓ Otimizador Adan (variante Nesterov) copiado de terceiros, com passo single-tensor e multi-tensor — `optimizer.py` · `Adan`
✓ Pré-processamento de imagem de entrada: remoção de fundo, profundidade e normais via modelos DPT — `preprocess_image.py` · `BackgroundRemoval`
✓ Utilitários de malha: reconstrução Poisson, decimação e limpeza com open3d/pymeshlab — `meshutils.py` · `poisson_mesh_reconstruction`
✓ Scripts bash de treino com prompts de texto fixos, dois estágios (NeRF depois dmtet) — `scripts/run.sh` · `main.py`
✓ Backbone ViT do DPT com hooks de ativação e reinterpolação de pos-embed — `dpt.py` · `_make_vit_b16_backbone`

### athena-ai-lab/athena-core — descartar

- Código: 51 arquivos, 22 KB; linguagens: ts 30 arq., sh 3 arq., tsx 1 arq.; licença detectada: LICENSE: Copyright (c) 2024-2025, Athena Authors  (modelo: Copyright (c) 2024-2025, Athena Authors (licença proprietária/custom, sem SPDX claro))
- Serve ao zylos: Nada relevante: é um framework de plugins em TypeScript (Node/Ink), sem mecanismo que o plano não cubra já (F27 ferramentas/agentes externos, F30 code mode, F32.14 autodesenvolvimento). No máximo, a ideia de autorrecarga de plugins já está em 34.14/32.14.
- Já no plano: não

✓ Núcleo carrega plugins dinamicamente por import de módulo e registra/desregistra ferramentas em runtime — `src/core/athena.ts` · `loadPlugin`
✓ Registro tipado de ferramentas com args/retvals declarados e validação de duplicidade — `src/core/athena.ts` · `registerTool`
✓ Ferramenta que o próprio agente usa para recompilar e recarregar plugins (pnpm fast-build + reload) — `src/plugins/athena/init.ts` · `load-plugin`
✓ Estado dos plugins coletado e persistido em arquivo YAML entre sessões — `src/main.ts` · `saveStates`
✓ Base abstrata de plugin com ciclo load/unload e state/setState — `src/plugins/plugin-base.ts` · `PluginBase`
✓ TUI de terminal em React/Ink exibindo tool-call/tool-result/thinking — `src/plugins/cli-ui/components/App.tsx` · `App`
✓ Digest SHA-256 de arquivo por streaming — `src/utils/crypto.ts` · `fileDigest`
✗ Ferramentas de busca web via Exa, Jina e Tavily como plugins HTTP separados — `src/plugins/http/exa.ts` · `fileDigest`

### athena-team/athena — descartar

- Código: 474 arquivos, 25 KB; linguagens: py 125 arq., h 85 arq., cc 56 arq., sh 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada de treinamento registra modelos de ASR/TTS/KWS/VAD/LM e roda o laço de treino/avaliação com TensorFlow — `athena/main.py` · `SUPPORTED_MODEL`
✓ Server de decodificação de fala em C++ sobre WebSocket com sessões — `runtime/server/x86/server/server.cc` · `SessionHandler`
✓ Modelos de wake word (keyword spotting) — `athena/models/kws/transformer_wakeup.py` · `KWSTransformer`
✓ Dataset builders de reconhecimento de fala e síntese — `athena/data/datasets/asr/speech_recognition.py` · `SpeechRecognitionDatasetBuilder`
✓ Modelo TTS FastSpeech2 — `athena/models/tts/fastspeech2.py` · `FastSpeech2`
✗ Modelos de fala como conformer CTC para ASR — `athena/models/asr/speech_conformer_ctc.py` · `SpeechConformerCtc`
✗ Ops C++ customizadas de extração de características de áudio (fbank, mfcc, pitch) — `athena/transform/feats/ops/kernels/fbank.cc` · `FbankOp`

### autodistill/autodistill — descartar

- Código: 122 arquivos, 30 KB; linguagens: py 25 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI click que rotula imagens com um modelo base, treina um modelo alvo e faz upload para o Roboflow — `autodistill/cli.py` · `main`
✓ Registro estático de modelos que instala dinamicamente via pip os plugins autodistill_* com os.system — `autodistill/registry.py` · `import_requisite_module`
✓ Classe base abstrata que rotula uma pasta de imagens e divide o dataset em train/test/valid — `autodistill/classification/classification_base_model.py` · `ClassificationBaseModel`
✓ Helpers de carregamento de imagem (path/URL/PIL/numpy) e divisão de dataset em pastas train/valid — `autodistill/helpers.py` · `load_image`
✓ Ontologia por legendas mapeia prompts para classes no pipeline de detecção — `autodistill/detection/caption_ontology.py` · `CaptionOntology`
✗ Script Node que regenera tabela base/target no README a partir de models.csv — `automation/generate-model-matrix.js` · `compare`

### azure/ms-amp — descartar

- Código: 169 arquivos, 42 KB; linguagens: py 63 arq., js 5 arq., h 4 arq., sh 2 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada que converte modelo e otimizador PyTorch para FP8 nos níveis O1/O2, trocando linears e os otimizadores Adam/AdamW por variantes próprias — `msamp/__init__.py` · `initialize`
✓ Engine que estende a DeepSpeedEngine para habilitar otimizadores FP8 e ZeRO com FP8 quando msamp está ligado — `msamp/deepspeed/runtime/engine.py` · `MSAMPDeepSpeedEngine`
✓ Configura um otimizador FP8 com escala de loss dinâmica ou estática dentro do engine — `msamp/deepspeed/runtime/engine.py` · `_configure_fp8_optimizer`
✓ Engine de pipeline que estende o MSAMPDeepSpeedEngine e faz allreduce de gradientes com suporte a PP+ZeRO+BF16 — `msamp/deepspeed/runtime/pipe/engine.py` · `MSAMPPipelineEngine`
✓ Otimizador FP8 que envolve um otimizador base com escala de loss e clip de gradiente — `msamp/deepspeed/runtime/fp8/fused_optimizer.py` · `FP8Optimizer`
✓ Substitui módulos do modelo por versões compatíveis com FP8 (ou via Transformer Engine) — `msamp/nn/linear.py` · `LinearReplacer`
✓ Otimizador base Adam de baixa precisão que guarda estados com dtypes personalizados (uint8/float16 em O2) — `msamp/optim/adam.py` · `LBAdam`

### bentoml/bentoml — descartar

- Código: 815 arquivos, 86 KB; linguagens: py 294 arq., sh 6 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é serving de modelos ML em Python com foco em Docker/Kubernetes, não orquestração de agentes. No máximo, o padrão de middlewares (métricas, OTel, limite de concorrência) já está coberto pelo gateway do F18/F26.
- Já no plano: não

✓ Servidor HTTP/gRPC que sobe o serviço como subprocesso com Popen e espera readiness antes de devolver o cliente — `src/bentoml/server.py` · `Server.start`
✓ Fábrica de app Starlette com middlewares de métricas Prometheus, OpenTelemetry, CORS, timeout e limite de concorrência — `src/_bentoml_impl/server/app.py` · `ServiceAppFactory`
✓ Batching adaptativo com dispatcher que agrupa requisições por latência máxima e tamanho de lote — `src/_bentoml_impl/server/app.py` · `CorkDispatcher`
✓ Serialização de modelos Pydantic em Arrow IPC (stream) para payloads tabulares/tensores — `src/_bentoml_impl/arrow.py` · `serialize_to_arrow`
✓ Serde múltiplo: JSON, multipart com download de URL e pickle com buffers fora de banda — `src/_bentoml_impl/serde.py` · `PickleSerde`
✓ Geração de Dockerfile a partir de template Jinja com variáveis do Bento — `src/_bentoml_impl/docker.py` · `generate_dockerfile`
✓ Utilitário de teste que mata árvore de subprocessos cross-platform (taskkill no Windows) — `src/bentoml/testing/server.py` · `kill_subprocess_tree`
✓ CLI click com comandos de deploy, containerize, secrets e carregamento de extensões por entry points — `src/bentoml_cli/cli.py` · `create_bentoml_cli`

### bespokelabsai/curator — descartar

- Código: 275 arquivos, 40 KB; linguagens: py 71 arq., sh 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial: o coordenador multiagente do curator é voltado a gerar datasets de conversa, não a executar tarefas; o plano já cobre coordenador (F31), contabilidade de custo (35.2, 16.7), rastro visual (23.9) e eficiência de tokens (25.2). No máximo, a ideia de fingerprint de cache por hash do prompt é redundante com o rastro/evidências do F14.
- Já no plano: F31 (coordenador), 35.2 e 16.7 (custo/cotas), 23.9 (rastro visual), 25.2 (eficiência de tokens), F14 (livro de evidências)

✓ Classe de agente especializa o LLM base com um nome e participa de conversas multi-turno — `src/bespokelabs/curator/agent/agent.py` · `Agent`
✓ Orquestra conversa entre dois agentes (seeder e partner) com comprimento máximo e mensagem semente, delegando a um processador — `src/bespokelabs/curator/agent/agent.py` · `MultiTurnAgents`
✓ Metadados de execução persistidos em SQLite com validação estrita de esquema (PRAGMA table_info e erro ao divergir) — `src/bespokelabs/curator/db.py` · `MetadataDB`
✓ Token de escrita do viewer guardado em tabela própria com permissão 0o600 no banco, recusando guardar se não puder restringir leitura — `src/bespokelabs/curator/db.py` · `store_viewer_write_token`
✓ Processadores de custo por provedor (litellm, klusterai, inference.net, Azure) registrados por factory com multiplicador de batch (0.5x) — `src/bespokelabs/curator/cost.py` · `cost_processor_factory`
✓ Viewer é um servidor Next.js iniciado por subprocesso Node, com instalação de dependências npm na primeira execução — `src/bespokelabs/curator/viewer/__main__.py` · `ensure_dependencies`
✓ Cliente do viewer faz streaming de respostas com semáforo de concorrência e trava de escrita (header X-Viewer-Write-Token), marcando sessão como recusada após 401/403 — `src/bespokelabs/curator/client.py` · `stream_response`
✗ Código real e testado (275 arquivos, testes de integração com fixtures), não é só documentação — `tests/integrations/test_all.py` · `test_all`

### bmaltais/kohya_ss — descartar

- Código: 370 arquivos, 49 KB; linguagens: py 93 arq., sh 5 arq., ps1 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. É um empacotador de GUI e scripts de instalação de ambiente para treino de modelos de difusão, dominio totalmente alheio ao gateway de modelos, aos executores sandboxados e ao cockpit do zylos.
- Já no plano: não

✓ Entra a interface Gradio com abas de treino (Dreambooth, LoRA, Finetuning) e monta os launch_params do servidor — `kohya_gui.py` · `UI`
✓ Define o parser de argumentos CLI (config.toml, headless, share, requirements) — `kohya_gui.py` · `initialize_arg_parser`
✓ Executa subprocessos de treino com shell=True controlado pela configuração — `kohya_gui.py` · `use_shell`
✓ Função de instalação de dependências Python por plataforma/requirements (Linux, ROCm, macOS, RunPod) — `setup.sh` · `install_python_dependencies`
✓ Copia a configuração do accelerate para o diretório de cache do Hugging Face — `setup.sh` · `configure_accelerate`
✓ Detecta a distribuição Linux lendo /etc/os-release para o instalador — `setup.sh` · `get_distro_name`
✓ Detecta ambiente RunPod verificando RUNPOD_POD_ID ou RUNPOD_API_KEY — `gui.sh` · `env_var_exists`
✓ Carrega configuração padrão da GUI de um arquivo TOML — `kohya_gui.py` · `KohyaSSGUIConfig`

### briansturgill/piecad — descartar

- Código: 244 arquivos, 32 KB; linguagens: py 35 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera folha de consulta em HTML e PDF inspecionando as funções públicas do pacote piecad via módulo inspect — `mkcs.py` · `print_cheat_sheet`
✓ Define um decorador de canto (profile_corner) que revolve um perfil 2D para arredondar arestas de cuboides, com validações de geometria (ValidationError para cantos não alinhados ao eixo) — `experiments/printable_fillet.py` · `profile_corner`
✓ Cria um cortador por campo implícito level-set usando manifold3d para transicionar fillet em aresta elíptica — `experiments/level_set_demo.py` · `cutter_field`
✓ Testa perfis de aresta com round-trip de exportação/importação 3MF (save/load) e validação de malha via quick_check_mesh — `experiments/test_printable_fillet.py` · `test_registered_profile_printable_and_3mf_round_trip`
✓ Demonstra suavização e refinamento de malhas com a API Manifold (smooth_out, refine_to_tolerance, calculate_normals) — `experiments/manifold_smoothing_demo.py` · `examples`
✓ Aplica modificação de arestas com decoradores geodesic/esféricos em cubos e salva modelos .3mf — `experiments/geodesic.py` · `main`

### browserbase/stagehand — descartar

- Código: 1844 arquivos, 62 KB; linguagens: ts 715 arq., py 41 arq., mjs 6 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas ideias marginais: o formato de task de observação gravada dialoga com o item 35.9 (rotina por demonstração) e a detecção de agente com a F34, mas é código TypeScript acoplado ao Playwright/CDP e ao serviço cloud da Browserbase, sem nada portável ao Rust do zylos.
- Já no plano: 35.9 (rotina por demonstração), 34.6 (operações de leitura em sites), 32.14 (navegador do desktop)

✓ SDK TypeScript expõe API de navegador com locators, snapshots, cookies, clipboard e CDP subscriptions — `packages/sdk-ts/src/index.ts` · `Stagehand`
✓ Runtime do extensor de navegador implementa sessões de navegador com páginas, locators e ferramentas WebMCP — `packages/extension/runtime.ts` · `createStagehandRuntime`
✓ CLI oclif com dezenas de comandos de navegador (click, fill, snapshot, screenshot, tab) — `packages/cli/src/commands/click.ts` · `Click`
✓ Daemon local com cliente/servidor e protocolo próprio para controlar o navegador de fora — `packages/cli/src/lib/driver/daemon/server.ts` · `server`
✓ Framework de evals com definição de tarefas, descoberta, runner e métricas para agentes de navegador — `packages/evals/framework/index.ts` · `runEvals`
✓ Tarefa de eval grava observação de uma página do Playwright para virar task de avaliação — `packages/evals/tasks/cli.ts` · `writeObservationTask`
✓ Detecção de agente de IA executando a CLI via variáveis de ambiente e @vercel/detect-agent — `packages/cli/src/lib/agent.ts` · `detectAgent`
✗ Classificador de erros do driver de navegador para diagnóstico da CLI — `packages/cli/src/lib/driver/error-classifier.ts` · `error-classifier`

### catalyst-team/catalyst — descartar

- Código: 472 arquivos, 32 KB; linguagens: py 196 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de treino em PyTorch com engine de aceleração (CPU/GPU/DDP/XLA) baseado em accelerate — `catalyst/core/engine.py` · `Engine`
✓ CLI de experimentos que roda runners a partir de configs YAML mescladas — `catalyst/contrib/scripts/run.py` · `run_from_config`
✓ Ponto de entrada catalyst-contrib com subcomandos collect-env, project-embeddings, process-images — `catalyst/contrib/__main__.py` · `build_parser`
✓ Sistema de settings com detecção opcional de dependências (onnx, deepspeed, wandb, mlflow etc.) — `catalyst/settings.py` · `Settings`
✓ Registro de experimentos via registry para resolver runner do config — `catalyst/registry.py` · `REGISTRY`
✓ Pacote PyTorch empacotado via setup.py com entry_points console_scripts — `setup.py` · `load_requirements`

### cfregly/ai-performance-engineering — descartar

- Código: 7889 arquivos, 207 KB; linguagens: py 2367 arq., sh 128 arq., hpp 2 arq., cpp 2 arq., c 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor unificado de análise de performance com 10 domínios (gpu, profile, benchmark, inference etc.) expostos por CLI, MCP e API Python — `code/core/engine.py` · `PerformanceEngine`
✓ Profiler de memória GPU que rastreia timeline, picos e eventos de alocação via torch.cuda — `code/core/profiling/memory.py` · `MemoryProfiler`
✓ CLI de profiling com subcomandos profile, flame, timeline, hta e compile — `code/core/profiling/__main__.py` · `FlameGraphGenerator`
✓ Planejador de paralelismo distribuído (TP/PP/DP/EP, sharding ZeRO/FSDP, comandos torchrun/deepspeed) — `code/core/optimization/parallelism_planner/cli.py` · `ParallelismAdvisor`
✓ Busca de otimização por MCTS marcada como simulação-only, com flag --simulate obrigatória — `code/core/optimization/search/__main__.py` · `MCTSOptimizer`
✓ Skill de agente para scrub de privacidade em repo público — `.agents/skills/public-repo-privacy-scrub/scripts/privacy_scan.py` · `main`
✗ Benchmarks de GEMM/memória com arquivos de expectativa por hardware (b200, gb200) — `code/ch01/baseline_gemm.py` · `main`

### chris-hughes10/pytorch-accelerated — descartar

- Código: 88 arquivos, 117 KB; linguagens: py 12 arq.; licença detectada: LICENSE.txt:                            Version 2.0, January 2004                         http://www.apache.org/licenses/ (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um Trainer que encapsula o loop de treinamento com modelo, loss e otimizador, usando Accelerator da HuggingFace — `pytorch_accelerated/trainer.py` · `Trainer`
✓ Sistema de callbacks com eventos de ciclo de vida do treinamento (on_train_epoch_start, on_train_step_end etc.) — `pytorch_accelerated/callbacks.py` · `TrainerCallback`
✓ Handler que chama callbacks registrados em ordem para cada evento — `pytorch_accelerated/callbacks.py` · `CallbackHandler`
✓ Histórico de métricas em memória com API para atualizar/ler métricas e época atual — `pytorch_accelerated/tracking.py` · `InMemoryRunHistory`
✓ Congelamento/descongelamento de grupos de camadas para fine-tuning por transfer learning — `pytorch_accelerated/finetuning.py` · `ModelFreezer`
✓ Placeholders que permitem criar schedulers que dependem de valores só conhecidos durante o treino — `pytorch_accelerated/trainer.py` · `TrainerPlaceholderValues`
✓ Utilitários de treino distribuído e EMA de pesos do modelo — `pytorch_accelerated/utils.py` · `ModelEma`

### chronotope/chrono — descartar

- Código: 73 arquivos, 260 KB; linguagens: rs 47 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além do uso normal como dependência de crates.io para carimbos de tempo em execuções, agendamentos e expiração de aprovações; o código em si não oferece mecanismo novo para o plano.
- Já no plano: não

✓ Define o tipo genérico de data/hora com fuso, armazenando NaiveDateTime em UTC mais um offset do tipo do fuso — `src/datetime/mod.rs` · `DateTime`
✓ Constrói DateTime a partir de componentes naive em UTC e offset, marcado para desserialização e FFI — `src/datetime/mod.rs` · `from_naive_utc_and_offset`
✓ Trait de fuso que define o offset associado e construtores como with_ymd_and_hms convertendo hora local para DateTime — `src/offset/mod.rs` · `TimeZone`
✓ Enum de resultado de conversão de hora local com casos único, ambíguo (dobradeira de horário de verão) e inexistente (buraco) — `src/offset/mod.rs` · `LocalResult`
✓ Formatadores/parsers com itens numéricos (Year, Month, TimezoneOffsetColon etc.) compartilhados entre formatação e parsing estilo strftime — `src/format/mod.rs` · `Numeric`
✓ Representa semana naive por data e primeiro dia da semana, com cálculo verificado do primeiro/último dia e faixa inclusiva de dias — `src/naive/mod.rs` · `NaiveWeek`
✓ Data naive ISO 8601 sem fuso com codificação interna ano/ordinal/bissexto/flags de ano, validando dinamicamente campos alteráveis — `src/naive/date/mod.rs` · `NaiveDate`
✓ Lê o fuso local do sistema via dados TZif com parser e regras próprios (arquivos tz_info), além de bindings no Windows — `src/offset/local/tz_info/timezone.rs` · `TimeZone`

### cloudflare/cloudflare-os-starter — descartar

- Código: 118 arquivos, 33 KB; linguagens: ts 48 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI dispatcher que delega comandos a uma cópia local do projeto e carrega módulos sob demanda — `packages/cf-os/src/main.ts` · `CommandModule`
✓ Assistente de perguntas interativas com voltar (Esc) e replay silencioso de respostas — `packages/cf-os/src/back.ts` · `withBack`
✓ Constante de dica impressa antes da primeira pergunta do assistente — `packages/cf-os/src/back.ts` · `BACK_HINT`
✓ Worker de relatório de erros usado por RPC, não HTTP, com entrada vazia proposital — `packages/error-reporter/src/index.ts` · `ErrorReporter`
✓ Type de prompter com seleção, multiseleção, texto, senha e confirmação usado pelo laço de perguntas — `packages/cf-os/src/back.ts` · `Prompter`
✓ Configuração de build/teste com cache por padrões e exclusões de scratch do Wrangler — `packages/cf-os/vite.config.ts` · `withTestTimeout`
✓ Worker Gatekeeper customizável que só responde texto plano, esqueleto sem lógica real — `packages/custom-gatekeeper/src/index.ts` · `fetch`
✓ Comando api que roda o CLI do cloudflare-os pinado como processo filho em modo rawArgs — `packages/cf-os/src/main.ts` · `DELEGATION_SENTINEL`

### cmu-safari/athena — descartar

- Código: 195 arquivos, 235 KB; linguagens: h 77 arq., cc 70 arq., py 6 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Simulador ciclo a ciclo de CPU fora de ordem com knobs de warmup, instrução, DRAM e caches configuráveis — `src/main.cc` · `print_knobs`
✓ Filas de pacotes com verificação de endereço, enfileiramento e remoção circular para RQ/WQ/PQ/MSHR — `src/block.cc` · `PACKET_QUEUE::add_queue`
✓ Filas prioritárias de pacotes com políticas FCFS, ROB_POS_FCFS e OFFCHIP_FCFS — `src/block_helper.cc` · `PACKET_QUEUE_PRIORITY::compare_priorty`
✓ Controlador de memória DRAM com agendamento de leitura/escrita, hit de row buffer e turn-around do barramento — `src/dram_controller.cc` · `MEMORY_CONTROLLER::schedule`
✓ Monitore de exploração/exploração (bandido de dois braços) que liga/desliga DDRP e o prefetcher de dados conforme época — `src/ddrp_monitor.cc` · `DDRPMonitor::monitor_instr`
✓ Tracer de acesso à cache gravando endereço, tipo e hit em arquivo gzip — `src/cache_tracer.cc` · `CacheTracer::record_trace`
✓ Scripts Python de experimentação (geração/rollup/visualização) apenas para rodar simulações — `scripts/rollup.py` · `rollup`
✗ Família de prefetchers por nível (L1I/L1D/L2C/LLC), incluindo aprendizado de características (Scooby/Pythia) e helpers — `prefetcher/scooby.cc` · `l2c_prefetcher_cache_fill`

### codeflash-ai/codeflash — descartar

- Código: 1212 arquivos, 44 KB; linguagens: py 292 arq., js 30 arq., java 27 arq., go 8 arq., ts 8 arq.; licença detectada: BUSL (modelo: BUSL (Business Source License, não copyleft permissivo))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python que orquestra otimização de código, autenticação, telemetria (PostHog/Sentry) e abertura de PRs no GitHub — `codeflash/main.py` · `main`
✓ Parser de argumentos com modos de subagente, worktree, esforço e descoberta de raiz de projeto para múltiplas linguagens (Python, JS/TS, Java, Go) — `codeflash/cli_cmds/cli.py` · `parse_args`
✓ Runtime JavaScript de instrumentação de testes: captura de valores de retorno, serialização, comparação profunda e geração de testes de replay por tracing — `packages/codeflash/runtime/index.js` · `capture`
✓ Servidor LSP integrado ao editor que roda o otimizador em worktree com esforço baixo, sem criar PRs — `codeflash/lsp/server.py` · `CodeflashLanguageServer`
✓ Tracing do otimizador como comando principal do CLI — `codeflash/main.py` · `tracer_main`
✓ Código de exemplo para otimização (algoritmos de grafos em Go), não mecanismo reaproveitável — `code_to_optimize/go/graph.go` · `BFS`
✗ Ganchos e regras para agentes Claude no próprio repositório (config interna, não biblioteca) — `.claude/hooks/bash-guard.sh` · `bash-guard.sh`

### coollabsio/coolify — descartar

- Código: 5738 arquivos, 158 KB; linguagens: php 2408 arq., sh 28 arq., js 27 arq., svelte 22 arq., mjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo de servidor gerencia destinos Docker/Swarm, proxy (Traefik/Caddy) e valida reachability via SSH — `app/Models/Server.php` · `Server`
✓ Executa processos remotos em servidores via SSH (orquestração de deploy) — `app/Actions/CoolifyTask/RunRemoteProcess.php` · `RunRemoteProcess`
✓ Ações de ciclo de vida de banco gerenciam start/stop de PostgreSQL, Redis, MongoDB etc. como contêineres — `app/Actions/Database/StartDatabase.php` · `StartDatabase`
✓ Onboarding wizard cria chave privada e servidor remoto e instala Docker — `app/Livewire/Boarding/Index.php` · `saveServer`
✓ Painel administrativo com impersonação de usuário e auditoria de sessão — `app/Livewire/Admin/Index.php` · `switchUser`
✓ Configurações de instância com detecção de IPs públicos e validação de domínio/DNS — `app/Livewire/Settings/Index.php` · `detectPublicIps`
✓ Deploy de aplicação com limpeza de deploys cancelados e rollback de imagens — `app/Actions/Application/CleanupCancelledDeployment.php` · `CleanupCancelledDeployment`

### cortexproject/cortex — descartar

- Código: 10843 arquivos, 58 KB; linguagens: go 567 arq., sh 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Binário principal que inicializa o sistema Cortex a partir de um arquivo de configuração YAML, com módulos de Prometheus (distributor, ingester, querier etc.) — `cmd/cortex/main.go` · `LoadConfig`
✓ Motor de consulta PromQL que alterna entre o engine do Prometheus e o do Thanos com fallback — `pkg/engine/engine.go` · `NewRangeQuery`
✓ Serviço store-gateway que expõe API sobre o bucket de blocos TSDB com sharding por anel (ring) — `pkg/storegateway/gateway.go` · `NewStoreGateway`
✓ Proxy comparador de respostas de leitura (query-tee) para validação entre versões do Prometheus API — `cmd/query-tee/main.go` · `cortexReadRoutes`
✓ Exportador de teste de corretude de séries temporais (ondas senoide, delete_series) — `cmd/test-exporter/main.go` · `NewSimpleTestCase`
✓ Conversor de metadados de blocos do Thanos para o formato do Cortex — `cmd/thanosconvert/main.go` · `NewThanosBlockConverter`
✓ Injetor de cabeçalho de tenant X-Scope-OrgID em proxy reverso local, ferramenta de depuração de multitenancy — `tools/auth-injector/main.go` · `injectAuthHeader`
✓ Gerador de documentação/esquema JSON a partir de structs de configuração via reflexão — `tools/doc-generator/main.go` · `generateJSONSchemaMain`

### datalab-to/chandra — descartar

- Código: 53 arquivos, 35 KB; linguagens: py 17 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com MODEL_LICENSE separada para o modelo))
- Serve ao zylos: Poderia, no máximo, virar ferramenta externa de OCR/ingestão de PDFs para o RAG (F22/34.7), mas é um serviço Python pesado com modelo dedicado e GPU, fora do escopo Rust local-first do zylos. Nada do código é reaproveitável diretamente.
- Já no plano: não

✓ CLI que converte PDFs e imagens em Markdown, HTML e chunks de layout, com método de inferência hf ou vllm — `chandra/scripts/cli.py` · `InferenceManager`
✓ Carrega PDFs com pypdfium2 renderizando páginas em imagens PIL, com faixa de páginas e DPI configuráveis — `chandra/input.py` · `load_pdf_images`
✓ Converte a saída HTML do modelo em blocos de layout com bbox e rótulo, escalando coordenadas — `chandra/output.py` · `parse_layout`
✓ Sanitização de HTML perigoso (script, iframe, javascript:, handlers de evento) antes do parse — `chandra/output.py` · `sanitize_html`
✓ Prompts de OCR layout com rótulos como Table, Equation-Block, Code-Block e restrição de tags permitidas — `chandra/prompts.py` · `OCR_LAYOUT_PROMPT`
✓ Gerenciador de inferência que despacha para vLLM (API OpenAI local) ou modelo HF local — `chandra/model/__init__.py` · `generate_vllm`
✓ Embalagem de resultados em BatchOutputItem com markdown, html, chunks, imagens recortadas e contagem de tokens — `chandra/model/__init__.py` · `BatchOutputItem`
✓ Instala um SKILL.md de agente em diretório de skills via flag --install-skill — `chandra/scripts/cli.py` · `install_skill`

### david-crty/databasement — descartar

- Código: 1003 arquivos, 47 KB; linguagens: php 622 arq., sh 5 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo de agente com heartbeat de 60s, versão e commit, escopado por organização via global scope — `app/Models/Agent.php` · `isOnline`
✓ Painel Livewire que lista agentes com busca, ordenação e contagem de servidores — `app/Livewire/Agent/Index.php` · `confirmDeletion`
✓ Backup disparado via ação dedicada que despacha descoberta de bancos ao agente (Dispatched/AlreadyRunning/NotNeeded) — `app/Livewire/DatabaseServer/Index.php` · `TriggerBackupAction`
✓ Exclusão em lote de snapshots enfileirada, com travas e flag keepFiles — `app/Livewire/Snapshot/Index.php` · `DispatchSnapshotDeletionAction`
✓ Servidor MCP com ferramentas de disparar backup/restauração e listar snapshots e servidores — `app/Mcp/Servers/DatabasementServer.php` · `DatabasementServer`
✓ Tokens de API com abilities por organização e revogação restrita ao dono ou super admin — `app/Livewire/ApiToken/Index.php` · `abilitiesHeldBy`
✓ Restaurações agendadas com execução imediata, filtro por servidor fonte/alvo e tipo de banco — `app/Livewire/ScheduledRestore/Index.php` · `RunScheduledRestoreAction`
✓ Escopo global de organização aplicado ao modelo de agente para isolamento por tenant — `app/Models/Agent.php` · `OrganizationScope`

### daytonaio/daytona — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença
- Serve ao zylos: 
- Já no plano: 

✓ A árvore do repositório contém somente README.md e imagens de logotipo (PNG), sem nenhum arquivo de código — `README.md` · `Daytona-logotype-black.png`
✓ Não há arquivo de licença no repositório — `README.md` · `Daytona-logotype-black.png`
✓ O resumo declara explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `Daytona-logotype-white.png`
✗ A contagem de linguagens por bytes de código indica 'nenhuma', confirmando ausência de código real — `assets/images/Daytona-logotype-white.png` · `Daytona-logotype-white.png`

### deep-floyd/if — descartar

- Código: 57 arquivos, 83 KB; linguagens: py 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa difusão gaussiana com schedules linear/cosine e thresholding dinâmico do Imagen, em PyTorch — `deepfloyd_if/model/gaussian_diffusion.py` · `GaussianDiffusion`
✓ Define enumerações de tipo de saída do modelo (x0, epsilon) e tipo de variância — `deepfloyd_if/model/gaussian_diffusion.py` · `ModelMeanType`
✓ Porta das perdas de verossimilhança (KL normal e gaussiana discretizada) do código original de Ho et al. — `deepfloyd_if/model/losses.py` · `normal_kl`
✓ Blocos de rede neural para UNet: pooling por atenção, embeddings senoidais de timestep, ativações — `deepfloyd_if/model/nn.py` · `AttentionPooling`
✓ Bloco residual condicionado a timestep com upscale/downscale, típico de UNet de difusão — `deepfloyd_if/model/unet.py` · `ResBlock`
✓ Atenção QKV com suporte opcional a xformers memory_efficient_attention via variável de ambiente — `deepfloyd_if/model/unet.py` · `QKVAttention`
✓ Diffusion com respacing de timesteps (inclui modo DDIM e fast27) — `deepfloyd_if/model/respace.py` · `SpacedDiffusion`
✓ Pipelines de geração de imagem: dream, inpainting, super-resolution e style transfer — `deepfloyd_if/pipelines/dream.py` · `dream`

### deeplethe/utopia — descartar

- Código: 979 arquivos, 312 KB; linguagens: rs 262 arq., tsx 76 arq., ts 44 arq., mjs 25 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada direto: o zylos usa SQLite/local-first e agentes com ferramentas, não um grafo de conhecimento com Postgres e RDF. No máximo o cliente LLM com tipagem de erros de provedor inspira a robustez do F28A, mas o plano já cobre isso.
- Já no plano: não

✓ CLI de operador que faz backup e restauração do Postgres via pg_dump/pg_restore com tarball e manifest versionado — `crates/utopia-cli/src/main.rs` · `run_backup`
✓ Cliente LLM fino OpenAI-compatível com tipagem de erros de provedor (RateLimited, OutOfCredit, ContextTooLong) e tratamento de tool calls em streaming — `crates/utopia-llm/src/lib.rs` · `AssistantTurn`
✓ Motor de consistência pura que verifica axiomas (transitivo, funcional, assimétrico) sobre arestas e reporta violações de ciclo com limite de profundidade — `crates/utopia-reason/src/lib.rs` · `check_all`
✓ Pipeline de ingestão que parseia pdf/docx/xlsx/pptx/html, detecta binário por magic bytes e marca mídia que exige OCR/transcrição — `crates/utopia-ingest/src/lib.rs` · `parse`
✓ Extração com prompts e adjudicação de resolução de entidades em lote com regras de identidade fixadas em constante — `crates/utopia-extract/src/lib.rs` · `build_adjudication_messages`
✓ Servidor HTTP com rotas para chat, grafos, ontologia, MCP, tokens, conectores GitHub/GitLab/Jira/Google Drive e motores de consulta (ClickHouse, Snowflake, etc.) — `crates/utopia-server/src/api/mod.rs` · `mcp`
✗ Store com módulos de domínio (auditoria, jobs com claim, gate de execução, regras de negócio) sobre Postgres via sqlx — `crates/utopia-store/src/execution_gate.rs` · `execution_gate`

### deepseek-ai/deepseek-r1 — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não tem nenhum arquivo-fonte; só README, LICENSE, um PDF e uma imagem de benchmark — `README.md` · `DeepSeek`
✓ Único arquivo executável é workflow de triagem de issues obsoletas — `.github/workflows/stale.yml` · `stale`
✗ Peso do repositório é o artigo/model card, não implementação — `DeepSeek_R1.pdf` · `DeepSeek_R1`
✗ Imagem de resultados de benchmark, sem código que a produza — `figures/benchmark.jpg`
✗ Licença MIT presente, mas cobrindo apenas documentos — `LICENSE`
✗ Nenhuma linguagem com bytes de código detectada no resumo — `README.md`

### deepspeedai/deepspeed — descartar

- Código: 2085 arquivos, 442 KB; linguagens: py 806 arq., h 125 arq., cpp 71 arq., sh 6 arq., hpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de inferência que injeta kernels próprios no modelo e suporta paralelismo de tensor com grafos CUDA — `deepspeed/inference/engine.py` · `InferenceEngine`
✓ Engine central de treinamento com ZeRO, offload, checkpointing e compilação (deepcompile) — `deepspeed/runtime/engine.py` · `DeepSpeedEngine`
✓ Engine de paralelismo de pipeline com buffers de ativação e comunicação p2p entre estágios — `deepspeed/runtime/pipe/engine.py` · `PipelineEngine`
✓ Integração do ZenFlow, atualização seletiva do otimizador por intervalos — `deepspeed/runtime/zenflow/engine.py` · `zenflow_step`
✓ Subclasses de otimizador CPU-Adam/Lion com remapeamento do otimizador do cliente para o modo Reflow — `deepspeed/runtime/reflow/engine.py` · `maybe_remap_client_optimizer`
✓ Instalação multi-máquina via hostfile com pdsh/pip, típica de cluster de treinamento — `install.sh` · `PIP_INSTALL`
✗ Camada de abstração de acelerador com implementações por hardware (CUDA, CPU, XPU, NPU, MPS etc.) — `accelerator/abstract_accelerator.py` · `abstract_accelerator`

### z-lab/paroquant — descartar

- Código: 86 arquivos, 5 KB; linguagens: py 45 arq., sh 22 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é pesquisa de quantização de LLM em Python/CUDA/Metal; o zylos já trata provedores locais (F28) e não treina nem quantiza modelos.
- Já no plano: F28 (28A Provedores locais) cobre servir modelos locais; quantização/PTQ não é escopo do plano e não precisa ser.

✓ O projeto é acionado por CLI de otimização de quantização de modelo (4 bits, rotações, group-size), não por API de agentes — `experiments/ablations/ft_only.sh` · `optimize`
✓ Pipelines de ablação repetem o mesmo comando de treino de quantização variando datasets (wikitext2, c4, redpajama) e hiperparâmetros — `experiments/ablations/no_rotation.sh` · `optimize`
✓ Benchmarks comparam contra AWQ, OmniQuant, SpinQuant, QTIP e EfficientQAT, ou seja, é pesquisa de PTQ, não infraestrutura de inferência — `experiments/baselines/awq.sh` · `autoawq_cli`
✓ Kernels próprios são CUDA e Metal para rotação de pesos, irrelevante ao runtime Rust do zylos — `paroquant/kernels/cuda/rotation.cu` · `rotation`
✓ Não há trecho de código Python/Cpp real no resumo: os arquivos centrais aparecem só na árvore, os trechos mostrados são todos scripts de experimento em shell — `experiments/ablations/rotation_only.sh` · `optimize`
✓ Avaliação usa lighteval customizado com patches, pipeline de paper e não produto — `experiments/tasks/reasoning/lighteval_custom/inference.py` · `inference`
✗ Backends de inferência são MLX, transformers e vLLM em Python, com plugin para vLLM — `paroquant/inference/backends/vllm/plugin.py` · `plugin`

### z-lab/sparselora — descartar

- Código: 22 arquivos, 19 KB; linguagens: py 13 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ API principal que aplica esparsidade contextual a um modelo PEFT, substituindo módulos e fazendo monkey-patch de forward/generate/Trainer — `sparselora/api.py` · `apply_sparselora`
✓ Callback de Trainer que liga/desliga a esparsidade entre start_step e end_step do treino — `sparselora/callback.py` · `SparseLoRACallback`
✓ Dataclass de configuração com esparsidade por camada, carregável de diretório local ou repo do HuggingFace com modos o1/o2 — `sparselora/config.py` · `SparseLoRAConfig`
✓ Registry de módulos esparsos com mapeamento por tipo e forward alternativo de LoRA — `sparselora/modules/__init__.py` · `register_sparse_module`
✓ Script de treino que combina PEFT LoraConfig, liger_kernel e apply_sparselora sobre Llama-3-8B — `experiments/train.py` · `ScriptArguments`
✓ Script de avaliação em benchmarks (gsm8k, boolq, hellaswag etc.) com extração de resposta por regex e métrica de acurácia — `experiments/eval.py` · `extract_answer`
✓ Shell scripts de experimento com torchrun para datasets csr170k e math10k — `experiments/scripts/csr170k.sh` · `torchrun`
✗ Módulos esparsos específicos para arquitetura Llama com preditores de esparsidade por SVD — `sparselora/modules/llama.py` · `get_module_mapping`

### zcag/readdown-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório tem apenas 4 arquivos, todos de configuração ou documentação, sem nenhum arquivo de código — `README.md` · `readdown`
✓ Definição de skill em Markdown (instruções em texto), não em código — `skills/readdown/SKILL.md` · `readdown`
✗ Manifesto de plugin do Claude Code, formato declarativo JSON sem lógica executável — `.claude-plugin/plugin.json` · `plugin`
✗ Configuração de servidores MCP declarativa, apontando para skill externa, sem implementação — `.mcp.json` · `mcpServers`

### zeglin/promptup — descartar

- Código: 20 arquivos, 10 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de detectar prompt trivial/comando de barra antes de processar e a validação defensiva de config poderiam inspirar detalhes do laço do agente, mas o mecanismo é um script bash acoplado ao Claude Code com dependência de python3 — nada portável que valha assimilar.
- Já no plano: não (o mais próximo é 37.3, ganchos do laço do agente, e 37.2, instruções de projeto em arquivo, mas não cobrem reescrita de prompt)

✓ Hook UserPromptSubmit que lê JSON do stdin e injeta additionalContext com instruções de reescrita de prompt via python3 — `hooks/promptup-hook.sh` · `build_rewrite_instructions`
✓ Leitor/validador de config com enums de modo e nível e fallback para defaults quando o JSON é inválido — `hooks/lib/config.sh` · `load_config`
✓ Validação de valores de enum por comparação exata (silent/show-and-confirm/show-and-send; light/medium/deep) — `hooks/lib/config.sh` · `_validate_enum`
✓ Leitura de campos JSON de arquivo via python3 embutido com falha silenciosa — `hooks/lib/config.sh` · `_json_field`
✓ Detecção de skip que ignora comandos com barra, respostas triviais listadas e prompts curtos — `hooks/lib/skip.sh` · `should_skip`
✓ Lista embutida de prompts triviais (lgtm, ship it, thanks etc.) usada para não reescrever — `hooks/lib/skip.sh` · `_BUILTIN_TRIVIALS`
✓ Testes bats com fixtures de config válida e inválida — `tests/test_config.bats` · `load_config`
✓ Empacotamento como plugin do Claude Code com hook registrado em hooks.json — `hooks/hooks.json` · `UserPromptSubmit`

### zipkero/cc-usage — descartar

- Código: 12 arquivos, 30 KB; linguagens: ts 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o cálculo de largura de exibição de terminal e a lógica de truncação de caminho são genéricos, mas o plano já cobre UI (F23) e rastros. O parsing de slug remoto e o cache TTL de branch são triviais de reimplementar.
- Já no plano: não

✓ Registra um componente AbovePrompt que renderiza uma faixa com uso, modelo e limites, atualizado a cada 30 s — `hooks/register.ts` · `register`
✓ Interpreta a configuração do usuário em uma lista de widgets por linha com validação item a item — `hooks/settings.ts` · `resolveSettings`
✓ Renderiza widgets (projeto, modelo, contexto, custo, limites) como segmentos de texto coloridos — `hooks/widgets.ts` · `renderWidget`
✓ Calcula a largura de exibição de terminal com faixas de caracteres largos (CJK/Hangul) e quebra/trunca linhas dentro de um orçamento de largura — `hooks/width.ts` · `wrapLine`
✓ Detecta idioma por variáveis de ambiente de localidade (LC_ALL/LC_MESSAGES/LANG) e formata o tempo restante — `hooks/i18n.ts` · `formatTimeRemaining`
✓ Compressão e truncamento de caminho com dobra de maiúsculas e minúsculas para unidades no Windows e parsing de slug de URL remota git — `hooks/paths.ts` · `parseRemoteSlug`
✓ Define 8 temas com cores baseadas em papéis e limites de cores por porcentagem/token (<=50 seguro, <=80 aviso) — `hooks/themes.ts` · `percentRole`
✓ Cache por raiz de projeto com TTL e promessas pendentes para evitar consultas git repetidas — `hooks/register.ts` · `refreshRoot`

### zoom/zoom-chat-neural-search-assistant-sample — descartar

- Código: 14 arquivos, 8 KB; linguagens: js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que recebe webhook do Zoom num endpoint configurado por env e despacha para o handler — `index.js` · `handleZoomWebhook`
✓ Classificador por LLM que decide buscar (Saída 'SEARCH') antes de responder, com modelo llama3.1-8b — `src/clients/cerebrasClient.js` · `getDecision`
✓ Streaming manual de SSE da API Cerebras acumulando delta.content até [DONE] — `src/clients/cerebrasClient.js` · `streamCerebrasResponse`
✓ Histórico de conversa em memória, chaveado por toJid, sem persistência — `src/clients/cerebrasClient.js` · `conversationHistory`
✓ Busca neural na API Exa com autoprompt, 3 resultados, concatenando os textos — `src/clients/exaClient.js` · `performExaSearch`
✓ Envio de mensagem do bot via API do Zoom com token OAuth client_credentials — `src/zoom/sendChatbotMessage.js` · `sendChatToZoom`
✓ Validação de endpoint.url_validation do webhook devolvendo plainToken — `src/zoom/zoomWebhookHandler.js` · `handleZoomWebhook`

### zoom/zoom-teams-chat-snowflake-sample — descartar

- Código: 10 arquivos, 3 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com um único endpoint POST /botendpoint que lê payload.cmd e payload.toJid, consulta o Snowflake e envia a resposta como mensagem do Zoom — `index.js` · `app.post('/botendpoint'`
✓ Gera um JWT RS256 assinado com chave RSA privada de arquivo, com iss/sub do account e expiração de 1 hora, para autenticar no Snowflake — `snowflake.js` · `createSnowflakeJwt`
✓ Chama o endpoint do agente Snowflake com ferramentas cortex_analyst_text_to_sql e cortex_search usando semantic_model e search_service vindos de variáveis de ambiente — `snowflake.js` · `queryCortexWithFallback`
✓ Se o agente retorna SQL em tool_use.sql, executa o SQL no Snowflake e envia o dataframe para um endpoint de inferência pedindo explicação em inglês — `snowflake.js` · `agentResponse.data.choices?.[0]?.message`
✓ Obtém token de acesso do Zoom via client_credentials e envia mensagem do bot via API im/chat/messages com robot_jid e to_jid — `zoom.js` · `sendZoomMessage`
✗ Contém apenas SQL/YAML de configuração de serviços de busca e modelos semânticos de suporte e supply chain, sem lógica de agente própria — `cortex_search_service.sql` · `CREATE CORTEX SEARCH SERVICE`

### blainesmith33/umb-governance-stack — indisponível

repositório inexistente ou privado
