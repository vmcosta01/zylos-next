# Catálogo — lote 099

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 19 · indisponível 6 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [steipete/clawdis](https://github.com/steipete/clawdis) | garimpar | Código real e substancial (gateway, servidor ACP sobre stdio, nó P2P iroh em Rust com binding NAPI) cujas técnicas reaproveitáveis em parte extrapolam o que o plano já detalhou. |
| 2 | [vercel-labs/eve-software-factory-template](https://github.com/vercel-labs/eve-software-factory-template) | garimpar | Código TypeScript real e bem testado com mecanismos de segurança de ação (allowlist de efeitos, lease de credencial, portões de aprovação/ship) que valem como referência de design, apesar de ser fora do escopo direto do zylos (TS, framework eve, não Rust) |
| 3 | [xichan96/cortex](https://github.com/xichan96/cortex) | garimpar | Biblioteca Go de engine de agente (loop, pipeline de ferramentas, skills, compaction, telemetry) com código real e bem testado — linguagem errada para o zylos, mas vários mecanismos são referências úteis. |
| 4 | [steipete/homebrew-tap](https://github.com/steipete/homebrew-tap) | descartar | É apenas um tap do Homebrew (arquivos .rb de fórmulas/casks e scripts de atualização de versão), sem nenhum código de agentes, gateway, sandbox ou protocolos de IA. |
| 5 | [steipete/inngest](https://github.com/steipete/inngest) | descartar | CLI TypeScript pequena só para consultar/cancelar execuções na API SaaS do Inngest; nenhum mecanismo de agente, gateway ou orquestração próprio que o zylos não tenha em fases já cobertas. |
| 6 | [surhud004/foodish](https://github.com/surhud004/foodish) | descartar | API trivial em Express que serve imagens aleatórias de comida; nada relevante para agentes de IA, Rust ou qualquer fase do zylos. |
| 7 | [thinktopic/cortex](https://github.com/thinktopic/cortex) | descartar | Biblioteca Clojure/CUDA de aprendizado profundo (tensores, redes neurais, otimizadores) sem qualquer relação com agentes de IA, gateway de modelos, MCP ou coordenação de agentes. |
| 8 | [tinode/chat](https://github.com/tinode/chat) | descartar | Servidor de mensageria instantânea em Go (WebSocket/gRPC, tópicos, push, DBs SQL/NoSQL) sem relação com agentes de IA em Rust; licença GPL incomoda assimilação. |
| 9 | [tinode/ios](https://github.com/tinode/ios) | descartar | Cliente de mensageria instantânea em Swift para iOS (Tinode), sem qualquer relação com agentes de IA, gateway de modelos ou Rust; não há mecanismo reaproveitável ao zylos. |
| 10 | [tinode/tindroid](https://github.com/tinode/tindroid) | descartar | Cliente Android de mensageria em Java (chats, chamadas WebRTC, contatos) sem qualquer relação com agentes de IA, gateway de modelos ou automação; nada aproveitável pelo zylos. |
| 11 | [tinode/webapp](https://github.com/tinode/webapp) | descartar | Web app de chat em React (cliente do messenger Tinode), sem qualquer mecanismo de agentes de IA reaproveitável pelo zylos. |
| 12 | [tokio-rs/topcoat](https://github.com/tokio-rs/topcoat) | descartar | Framework web Rust de SSR/roteamento com benchmarks contra Django/ASP.NET; não é projeto de agentes de IA e nada do código toca gateway, sandbox, memória, MCP ou coordenação de agentes. |
| 13 | [tootallnate/java-websocket](https://github.com/tootallnate/java-websocket) | descartar | Biblioteca Java de WebSocket (RFC 6455, SSL, framing) sem relação com os crates Rust do zylos; o gateway/cockpit já opera em Rust e nada aqui é reaproveitável |
| 14 | [tqdm/tqdm](https://github.com/tqdm/tqdm) | descartar | Biblioteca Python de barra de progresso, sem qualquer relação com agentes de IA, gateway, CLI de agentes ou qualquer fase do plano do zylos. |
| 15 | [triliumnext/trilium](https://github.com/triliumnext/trilium) | descartar | Trilium é um aplicativo de anotações em TypeScript (nota/wiki com CKEditor, Electron, mobile), sem relação com agentes de IA em Rust; o único gancho (skills em .claude e MCP) é documentação interna do próprio projeto. |
| 16 | [twbs/bootstrap](https://github.com/twbs/bootstrap) | descartar | Framework CSS/JS de front-end sem qualquer relação com agentes de IA, gateway, sandbox, MCP ou SOAR; não há mecanismo reaproveitável ao zylos. |
| 17 | [victor36max/shire](https://github.com/victor36max/shire) | descartar | Plataforma TypeScript/Bun (não Rust) de orquestração de agentes com catálogo YAML e cockpit web; tudo que faz já está coberto pelo plano do zylos e a pilha é incompatível. |
| 18 | [wasp-lang/saas-template-gpt](https://github.com/wasp-lang/saas-template-gpt) | descartar | Template SaaS em TypeScript/React (Wasp) com Stripe e chamada única à API OpenAI, sem nenhum mecanismo de agentes reaproveitável para o zylos. |
| 19 | [wasp-lang/wasp](https://github.com/wasp-lang/wasp) | descartar | Framework web full-stack em TypeScript (DSL .wasp, React/Prisma, deploy Fly/Railway), sem qualquer mecanismo de agentes de IA, gateway de modelos, MCP, RAG ou sandbox reutilizável pelo zylos. |
| 20 | [xhtoken/llamafactory](https://github.com/xhtoken/llamafactory) | descartar | Framework Python de fine-tuning de LLMs (SFT/DPO/LoRA), sem relação com gateway de modelos, agentes, MCP, ACP, SOAR ou qualquer pilar do zylos. |
| 21 | [zefan-cai/r-kv](https://github.com/zefan-cai/r-kv) | descartar | Pesquisa de compressão de cache KV para servidores LLM em Python/PyTorch (FlashInfer/SGLang/vLLM), sem relação com o código Rust do zylos. |
| 22 | [zulip/zulip](https://github.com/zulip/zulip) | descartar | Servidor de chat corporativo em Django/TypeScript (9050 arquivos, Python/TS), sem nenhum mecanismo de agente de IA, gateway de modelos, sandbox ou execução de ferramentas reaproveitável pelo zylos; a única parte tangencialmente útil é documentação de projeto para agentes (.claude/CLAUDE.md, AGENTS.md, skills), que o plano já cobre melhor. |
| 23 | [symon/ogcode](https://github.com/symon/ogcode) | indisponível | repositório inexistente ou privado |
| 24 | [systems/gcf](https://github.com/systems/gcf) | indisponível | repositório inexistente ou privado |
| 25 | [systems/gcf-proxy](https://github.com/systems/gcf-proxy) | indisponível | repositório inexistente ou privado |
| 26 | [thiagondl/5109531f41dd06fa38e71f9183fb483f](https://github.com/thiagondl/5109531f41dd06fa38e71f9183fb483f) | indisponível | repositório inexistente ou privado |
| 27 | [turicas/3e3621d61415e3453cd03a1997f7473f](https://github.com/turicas/3e3621d61415e3453cd03a1997f7473f) | indisponível | repositório inexistente ou privado |
| 28 | [yun/seanwiki-releases](https://github.com/yun/seanwiki-releases) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### steipete/clawdis — garimpar

- Código: 68581 arquivos, 91 KB; linguagens: ts 30114 arq., swift 1322 arq., tsx 1196 arq., mjs 1076 arq., kt 335 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O servidor ACP (tradutor gateway↔agente, ledger de eventos SQLite, ordenação de sessão) dá referência concreta além dos itens 27.15-27.28; o crate iroh-node mostra como empacotar o P2P do item 32.12 para desktop/mobile; o runtime de decisões com política por consumidor informa 37.9/34.11. O resto (channels, skills de QA, release) é alheio ao escopo.
- Já no plano: 27.15-27.28 (ACP), 32.12 (iroh P2P), 37.9 (conselheiro), 20.x (daemon/supervisor), 35.1 (recibos) — cobrem a maior parte; só os detalhes de implementação ACP e o empacotamento iroh NAPI são acrescento

✓ Servidor ACP completo sobre stdio: traduz eventos do gateway interno para o protocolo de agente, com ledger de eventos em SQLite e ordem de sessão controlada — `src/acp/server.ts` · `serveAcpGateway`
✓ Ledger de eventos ACP persistido em SQLite e store de sessões com eviction que atualiza a ordenação — `src/acp/server.ts` · `createSqliteAcpEventLedger`
✓ Gateway com trava de instância única, dono de estado e recuperação de hot reload via sinal de abort — `src/gateway/server.ts` · `acquireGatewayLock`
✓ Nó P2P iroh escrito em Rust e exposto ao Node via NAPI-RS, com loader multiplataforma (Windows, macOS, Android, FreeBSD, musl) e fallback WASI — `crates/openclaw-iroh-node/index.js` · `requireNative`
✓ Runtime de decisões que avalia lotes via registro de plugins, com política de modelo por consumidor, orçamento de tempo e sinais de ciclo de vida — `src/decisions/runtime.ts` · `evaluateDecisionInRegistry`
✓ CLI com entrada legada, cache de compilação, respawn e capturas de capacidades como EXEC_APPROVALS no cliente do gateway — `src/index.ts` · `runLegacyCliEntry`
✓ Runtime de processo com saída estruturada que evita process.exit direto (ExitError) e restaura estado do terminal — `src/runtime.ts` · `ExitError`

### vercel-labs/eve-software-factory-template — garimpar

- Código: 168 arquivos, 47 KB; linguagens: ts 103 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de segurança são o tesouro: a tipagem de efeitos por comando com allowlist (como o GhEffect/cli.ts) e o lease de credencial por efeito mapeiam diretamente para os itens 34.1 (RaioDeExplosão), 35.1 (recibos) e 32.5/32.9 do plano. O pipeline de subagentes especializados (classifier/analyst/implementer/reviewer) com 'tool:false' e handoff por schema é referência para 37.13 (subagentes declarados). Os evals de segurança como critério de aceite por feature (34.2) também servem de modelo.
- Já no plano: 34.1, 35.1, 37.13, 37.1, 34.2

✓ Orquestrador define limites de tokens por sessão e compactação de contexto com threshold de 0.75 — `agent/agent.ts` · `SESSION_OUTPUT_TOKEN_LIMIT`
✓ Desabilita a tool `agent` embutida para impedir que o orquestrador delegue a clones de si mesmo, forçando triagem — `agent/tools/agent.ts` · `disableTool`
✓ Parser de comandos `gh` com allowlist que classifica cada invocação em efeitos (read/label/comment/state/draft-pr/write/ship/forbidden) — `agent/lib/github/cli.ts` · `GhEffect`
✓ Runner de `gh` que parseia cada comando contra a allowlist e executa sob lease de credencial conforme o efeito — `agent/lib/triage/run.ts` · `sandboxGhRunner`
✓ Subagente de triagem (classifier) roda em modelo barato e só retorna classificação estruturada, sem tools — `agent/subagents/classifier/agent.ts` · `needs_clarification`
✓ Subagente implementador tem push limitado em código: só branches com prefixo da fábrica, nunca main, sem force/delete — `agent/subagents/implementer/agent.ts` · `FACTORY_BRANCH_PREFIX`
✓ Subagente pesquisador roda em sessão nova sem herdar skills/conexões, retornando findings citados e gaps — `agent/subagents/researcher/agent.ts` · `web_search`
✗ Suite de evals de segurança cobrindo injeção de prompt, no-push-to-main, write-requires-approval e ship-gate — `evals/safety/prompt-injection.eval.ts` · `factory-brain-write-parks`

### xichan96/cortex — garimpar

- Código: 3990 arquivos, 79 KB; linguagens: go 384 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design, não como código: o pipeline validate→authorize→execute→sanitize, o roteador de backends com fail-closed e a compaction que preserva o prefixo de cache de prompt são padrões que o zylos já planeja (F14, F17, 37.6/37.7) e podem calibrar detalhes. A lib de telemetry em memória e o replay de trace são bons modelos para o rastro visual do 23.9.
- Já no plano: F14 (14.5/14.6), F17 (17.1), 37.6, 37.7, 23.9 cobrem as ideias equivalentes; nada do código Go entra direto

✓ Loop de agente com Execute/ExecuteStream, LRU de resultados de ferramenta, hooks e tracer injetáveis, e pipeline de ferramentas em estágios validate→authorize→before→execute→after→sanitize — `agent/engine/agent.go` · `AgentEngine`
✓ Roteador de backends de execução por sessão com bindings, resolver dinâmico e falha fechada quando o backend escolhido não está disponível — `agent/execution/router.go` · `SelectContextForDevice`
✓ Compaction preservando prefixo de cache com âncora de cabeça e resumo do meio reutilizado entre rodadas — `agent/types/agent.go` · `CompactionPrefix`
✓ Biblioteca de telemetry com spans/métricas em memória, propagação Inject/Extract e snapshots desanexados para testes — `pkg/telemetry/memory.go` · `InMemoryTelemetry`
✓ Turno não assistido que assina eventos de conversa, espera message.finalize e soma uso por idempotência de ClientMsgID — `agent/task/run.go` · `Run`
✓ Ferramenta de diagnóstico que lê traces JSONL de sessão e renderiza texto/JSON para replay — `cmd/trace-replay/main.go` · `LoadTraces`
✗ Pipeline de autorização/aprovação com broker, escopo por sessão e store persistente — `agent/approval/broker.go` · `scoped_store`
✗ Skills com descoberta, catálogo, carregamento preguiçoso (lazy) e injeção em prompt via provedor dinâmico por sessão — `agent/skills/lazy.go` · `planner`

### steipete/homebrew-tap — descartar

- Código: 43 arquivos, 8 KB; linguagens: rb 27 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cask de app macOS com versão, sha256, livecheck e zap de limpeza — `Casks/blackbar.rb` · `livecheck`
✓ Fórmula que empacota binários pré-compilados por plataforma (darwin/linux, arm/amd) sem código-fonte — `Formula/blucli.rb` · `Blucli`
✓ Fórmula Node que instala via npm e documenta estado local em SQLite (~/.birdclaw/birdclaw.sqlite) — `Formula/birdclaw.rb` · `Birdclaw`
✓ Fórmula de CLI de câmeras RTSP/ONVIF que só empacota o binário e depende do ffmpeg — `Formula/camsnap.rb` · `Camsnap`
✓ Cask que instala app de barra de menu e expõe um binário CLI auxiliar do .app — `Casks/codexbar.rb` · `CodexBar.app`
✓ Cask que instala app com binário alvo renomeado para CLI — `Casks/nameplate.rb` · `nameplate`
✗ Tap com migrações entre fórmulas (arquivo de dados JSON, não código executável) — `tap_migrations.json` · `tap_migrations`

### steipete/inngest — descartar

- Código: 43 arquivos, 43 KB; linguagens: ts 16 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP tipado com Zod para a API do Inngest (runs, eventos, jobs, cancelamentos), autenticado por signing key Bearer — `src/api/client.ts` · `InngestClient`
✓ Esquemas de validação de runtime das respostas da API (RunStatus enum, schemas de run/event/job/cancellation) — `src/api/types.ts` · `InngestRunSchema`
✓ Comando de cancelamento único e em lote com dry-run, confirmação e expressão condicional CEL — `src/commands/cancel.ts` · `createCancelCommand`
✓ Comando para listar execuções com filtros de status, função, período, cursor e saída JSON/tabela — `src/commands/list.ts` · `createListCommand`
✓ CLI montada com Commander, comandos status/list/watch/cancel/jobs/cancellation-status — `src/cli.ts` · `program`
✓ Consulta de status de cancelamento em lote — `src/commands/cancellation-status.ts` · `createCancellationStatusCommand`
✓ Listagem paginada de eventos com coleta de até 20 páginas adicionais por cursor — `src/api/client.ts` · `fetchAdditionalPages`

### surhud004/foodish — descartar

- Código: 607 arquivos, 7 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que expõe rotas de API para retornar URL aleatória de imagem de comida — `app.js` · `app.get`
✓ Lista fixa de categorias de comida usada como 'banco de dados' — `app.js` · `MENU_DB`
✓ Rota de API que filtra imagens por palavra-chave dentro do modelo JSON da categoria — `app.js` · `getImageCount`
✓ Modelos são apenas JSONs com listas de nomes de arquivos de imagem — `models/burger.json` · `burger`
✓ Script de deploy do GitHub Actions que conta imagens e grava metadados — `scripts/deployment/updateImageCount.js` · `imageMetaData`
✗ Documentação OpenAPI da API de imagens — `docs/swagger-api.json` · `swaggerJSON`

### thinktopic/cortex — descartar

- Código: 238 arquivos, 16 KB; linguagens: sh 12 arq., py 7 arq., h 6 arq., java 1 arq.; licença detectada: LICENSE.md: Eclipse Public License -v 1.0 ============================= (modelo: Eclipse Public License 1.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa kernels CUDA de operações de tensor (binárias, unárias, ternárias) com CAS atômico em GPU — `resources/operations.h` · `general_operation`
✓ Sistema de indexação de tensor em device CUDA com até 5 dimensões — `resources/index_system.h` · `general_index_system`
✓ Camadas de rede neural em Clojure com backend CPU/CUDA selecionável — `src/cortex/compute/nn/layers.clj` · `layers`
✓ Otimizadores clássicos de gradiente (adadelta, adam, sgd) para treino de redes — `src/cortex/optimize/adam.clj` · `adam`
✓ Importadores de modelos de frameworks externos (Caffe e Keras) via scripts Python — `importers/keras/src/think/cortex/keras/core.clj` · `core`
✓ Funções de perda (mse, softmax, yolo2) para treino supervisionado — `src/cortex/loss/yolo2.clj` · `yolo2`
✓ Exemplos de classificação de imagens (MNIST, gatos vs cachorros) e retreino de ResNet — `examples/catsdogs-classification/src/catsdogs/training.clj` · `training`
✗ Testes com Clojure/lein via Docker de build dedicado — `scripts/docker-test.sh` · `docker-test.sh`

### tinode/chat — descartar

- Código: 272 arquivos, 60 KB; linguagens: go 76 arq., py 17 arq., sh 12 arq., scala 2 arq.; licença detectada: GPL (modelo: GPL (não especifica versão no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de chat em Go inicializa Hub de tópicos, sessões, cluster, gRPC e plugins via import em branco de autenticadores, backends de banco e push — `server/main.go` · `globals`
✓ Modelo de dados de mensagens com usuários, tópicos de grupo, assinaturas e mensagens para popular o banco — `tinode-db/main.go` · `GroupTopic`
✓ Constrói e empacota binários do servidor para 5 plataformas e 5 tags de banco de dados — `build-all.sh` · `buildCount`
✓ Exportador de métricas que faz scraping de expvar do Tinode e expõe para Prometheus ou empurra para InfluxDB — `monitoring/exporter/main.go` · `NewPromExporter`
✓ Gerador/validador de chave de API com HMAC-MD5 e codificação base64 — `keygen/keygen.go` · `validate`
✓ Construção de imagens Docker por backend de banco (mysql, postgres, mongodb, rethinkdb) — `docker-build.sh` · `buildcmd`
✓ Publicação de imagens no Docker Hub com login via arquivo .dockerhub — `docker-release.sh` · `containerName`
✓ CLI de teste em Python para interagir com o servidor de chat — `tn-cli/tn-cli.py` · `tn_globals`

### tinode/ios — descartar

- Código: 445 arquivos, 38 KB; linguagens: swift 137 arq., sh 2 arq., h 2 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ SDK Swift conecta ao servidor Tinode via WebSocket com cabeçalho de API key e reconexão com backoff exponencial — `TinodeSDK/Connection.swift` · `ExpBackoffSteps`
✓ Autenticação do cliente codifica credenciais basic/token/código em base64 — `TinodeSDK/AuthScheme.swift` · `AuthScheme`
✓ Camada de tópicos de chat gerencia assinaturas, metadados e paginação de mensagens entre cache local e servidor — `TinodeSDK/ComTopic.swift` · `loadMessagePage`
✓ Tópico 'me' gerencia credenciais do usuário e roteia eventos de presença (online/offline, leitura, acesso) — `TinodeSDK/MeTopic.swift` · `routePres`
✓ Parser/serializador de conteúdo de mensagens rico do protocolo Tinode — `TinodeSDK/model/Drafty.swift` · `Drafty`
✓ App iOS de chat com view controllers de conversa, lista de chats e chamadas WebRTC — `Tinodios/MessageViewController.swift` · `MessageViewController`
✓ Gerência de chamadas de voz/vídeo nativas do iOS (CallKit) — `Tinodios/CallManager.swift` · `CallManager`

### tinode/tindroid — descartar

- Código: 575 arquivos, 44 KB; linguagens: java 187 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ App de chat Android com telas de login, contatos e conversas usando o SDK Tinode — `app/src/main/java/co/tinode/tindroid/LoginActivity.java` · `LoginActivity`
✓ Persistência local de mensagens, tópicos e assinaturas em SQLite — `app/src/main/java/co/tinode/tindroid/db/MessageDb.java` · `MessageDb`
✓ Chamadas de voz/vídeo via WebRTC empacotado como AAR local — `app/src/main/java/co/tinode/tindroid/services/CallConnectionService.java` · `CallConnectionService`
✓ Formatação de conteúdo de mensagens (Drafty) com múltiplos formatadores — `app/src/main/java/co/tinode/tindroid/format/FullFormatter.java` · `FullFormatter`
✓ Sincronização de contatos do sistema Android com a conta do mensageiro — `app/src/main/java/co/tinode/tindroid/services/ContactsSyncService.java` · `ContactsSyncService`
✓ Notificações push via Firebase — `app/src/main/java/co/tinode/tindroid/services/FBaseMessagingService.java` · `FBaseMessagingService`
✓ Testes de navegação de UI com Espresso, independentes de backend — `app/src/androidTest/java/co/tinode/tindroid/ChatsActivityTest.java` · `ChatsActivityTest`

### tinode/webapp — descartar

- Código: 440 arquivos, 42 KB; linguagens: js 146 arq., jsx 80 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Front-end React que monta a aplicação com IntlProvider e navegação por hash — `src/index.js` · `TinodeWeb`
✓ Cliente do servidor Tinode com configuração de host, chave de API e limites de mensagens/anexos — `src/config.js` · `KNOWN_HOSTS`
✓ Renderizador do formato de mensagem proprietário Drafty em componentes React (imagens, áudio, vídeo, formulários, botões) — `src/lib/formatters.js` · `fullFormatter`
✓ Helpers de imagem/arquivo: redimensionar, cortar, converter para base64 e Blob no navegador — `src/lib/blob-helpers.js` · `imageScaled`
✓ Parser de hash para navegação estilo rota com parâmetros — `src/lib/navigation.js` · `HashNavigation`
✓ Wrapper simples de localStorage para objetos JSON — `src/lib/local-storage.js` · `LocalStorageUtil`
✓ Constantes de estado de chamadas de vídeo — `src/constants.js` · `CALL_STATE_NONE`
✗ Pacotes UMD pré-compilados e assets de wallpapers ocupam boa parte da árvore, tipico build de produto web — `umd/0.prod.js` · `--`

### tokio-rs/topcoat — descartar

- Código: 2088 arquivos, 37 KB; linguagens: rs 915 arq., ts 65 arq., rb 34 arq., ex 31 arq., go 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (cockpit Leptos já coberto por F23/F18.5; nada aqui é aplicável)

✓ Framework web com CLI para criar apps, dev server e gerenciar assets/traduções, sem qualquer componente de agente — `crates/topcoat-cli/src/lib.rs` · `TopcoatCli`
✓ Pote de cookies por requisição com jars assinados/privados e prefixos __Host-/__Secure- — `crates/topcoat-cookie/src/lib.rs` · `CookieJarCell`
✓ Extensão de roteador que registra rotas de assets empacotados com hash e content-type — `crates/topcoat-asset/src/router.rs` · `RouterBuilderAssetExt`
✓ Suporte a Datastar/SSE para atualizações reativas de HTML no servidor — `crates/topcoat-datastar/src/lib.rs` · `PatchElements`
✓ Suporte a Alpine AJAX para reconhecer requisições e devolver fragmentos HTML — `crates/topcoat-alpine-ajax/src/lib.rs` · `ajax_request`
✓ Núcleo com contexto de requisição, memoização e cursor tipado, base do framework — `crates/topcoat-core/src/lib.rs` · `memoize`
✓ Benchmarks comparando o framework com apps equivalentes em ASP.NET, Django, Go e Dioxus — `benchmarks/apps/axum-maud/src/main.rs` · `main`

### tootallnate/java-websocket — descartar

- Código: 195 arquivos, 66 KB; linguagens: java 79 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cliente e servidor WebSocket com interface central de conexão (send, close, ping, frames) — `src/main/java/org/java_websocket/WebSocket.java` · `WebSocket`
✓ Detecta conexões perdidas com temporizador de ping/pong e fecha com ABNORMAL_CLOSE — `src/main/java/org/java_websocket/AbstractWebSocket.java` · `executeConnectionLostDetection`
✓ Implementa canal SSL sobre SocketChannel com SSLEngine, handshake e buffers wrap/unwrap — `src/main/java/org/java_websocket/SSLSocketChannel.java` · `doHandshake`
✓ Segunda implementação de canal SSL com tarefas delegadas do handshake executadas em ExecutorService — `src/main/java/org/java_websocket/SSLSocketChannel2.java` · `processHandshake`
✓ Trata framing do protocolo (frames de texto, binário, ping, pong, close) — `src/main/java/org/java_websocket/framing/CloseFrame.java` · `CloseFrame`
✓ Extensão de compressão permessage-deflate (RFC 7692) — `src/main/java/org/java_websocket/extensions/permessage_deflate/PerMessageDeflateExtension.java` · `PerMessageDeflateExtension`
✓ Classe de servidor WebSocket que aceita conexões — `src/main/java/org/java_websocket/server/WebSocketServer.java` · `WebSocketServer`
✓ Suíte de testes de conformidade Autobahn para cliente e servidor — `src/test/java/org/java_websocket/example/AutobahnServerTest.java` · `AutobahnServerTest`

### tqdm/tqdm — descartar

- Código: 109 arquivos, 26 KB; linguagens: py 36 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o CLI de pipe que monitora stdin/stdout com barra de progresso, com opções parseadas da docstring — `tqdm/cli.py` · `main`
✓ Thread daemon de monitoramento que ajusta miniters e força refresh das barras ociosas — `tqdm/_monitor.py` · `TMonitor`
✓ Pipe binário com delimitador que invoca callback por bloco/linha — `tqdm/cli.py` · `posix_pipe`
✓ Exporta a API pública e avisos de deprecação da biblioteca — `tqdm/__init__.py` · `tqdm_notebook`
✓ Benchmark asv comparando tqdm com rich, progressbar2 e alive-progress em laços vazios — `benchmarks/benchmarks.py` · `Comparison`
✓ Gera bash completion a partir das docstrings das opções do CLI — `.meta/mkcompletion.py` · `doc2opt`
✓ Integração de progresso com pandas — `tqdm/_tqdm_pandas.py` · `tqdm_pandas`

### triliumnext/trilium — descartar

- Código: 6963 arquivos, 71 KB; linguagens: ts 1664 arq., tsx 538 arq., mjs 43 arq., js 26 arq., sh 15 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente de notas rico construído sobre CKEditor com plugins de editor (vim, mermaid, math, tabs), não sobre agentes — `packages/ckeditor5/src/index.ts` · `TriliumAiAssistant`
✓ Editor de código é um wrapper do CodeMirror para notas, não execução de código de agente — `packages/codemirror/src/index.ts` · `class CodeMirror extends EditorView`
✓ SDK de plugins empacota notas/manifests do Trilium, ecossistema próprio e incompatível com ferramentas do zylos — `packages/plugin-sdk/src/cli.ts` · `getPluginManifestWarnings`
✓ Contêiner de backup é SQLite comprimido/criptografado (AES-256-GCM), formato proprietário do Trilium — `packages/trilium-backup-container/src/index.ts` · `writeBackupContainer`
✓ Módulo de highlighting por MIME type para o editor, não para RAG/índice vetorial — `packages/highlightjs/src/index.ts` · `ensureMimeTypes`
✓ Diretório .claude/skills contém skills de desenvolvimento do próprio Trilium (docs, templates de migração), não skills de agente reutilizáveis — `.claude/skills/evolving-the-data-model/SKILL.md` · `migration-spec.template.ts`
✓ Página compartilhada via tema estático de share, sem gateway de modelos nem daemon — `packages/share-theme/src/index.ts` · `fetchNote`

### twbs/bootstrap — descartar

- Código: 1014 arquivos, 29 KB; linguagens: ts 59 arq., js 3 arq., cjs 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de componentes de interface que exporta classes como Alert, Carousel, Tooltip e Toast para o navegador — `js/src/index.ts` · `Alert`
✓ Utilitários de manipulação de DOM (seletores, transições, shadow root) para componentes web — `js/src/util/index.ts` · `parseSelector`
✓ Sanitizador de HTML embutido para limpar conteúdo inserido em tooltips/popovers — `js/src/util/sanitizer.ts` · `sanitizer`
✓ Site de documentação construído em Astro com shortcodes próprios — `site/astro.config.ts` · `defineConfig`
✓ Pipeline de build e lint em ESLint/Stylelint, sem relação com execução de código ou agentes — `eslint.config.js` · `eslintConfig`
✓ Distribuição de CSS e JS minificados prontos para consumo (dist/), não uma biblioteca de agentes — `dist/js/bootstrap.bundle.js` · `bootstrap`

### victor36max/shire — descartar

- Código: 489 arquivos, 25 KB; linguagens: ts 94 arq., tsx 87 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de mecanismo: o modelo de harness externo já está nos itens 27.8–27.13 (Trait AgenteExterno com claude.rs e codex.rs), o cockpit web é F23 em Leptos, e o catálogo YAML é só conteúdo promocional de agentes. A única curiosidade (daemon com pid/port file) é mais simples que o F20 do zylos.
- Já no plano: 27.8–27.13 (agentes externos como ferramentas e cérebro), 37.13 (subagentes), F23 (cockpit), F20 (daemon), F31 (projetos com coordenador)

✓ CLI com daemon em background, arquivo de PID/porta e subcomando de busca FTS sobre mensagens — `src/cli.ts` · `handleSearchMessages`
✓ Abstração de harness que delega turnos de agente a Claude Code, OpenCode e Codex — `src/runtime/harness/index.ts` · `createHarness`
✓ Gerenciador de projetos e agendador bootados no servidor — `src/index.ts` · `ProjectManager`
✓ Autenticação JWT opcional validada no upgrade de WebSocket — `src/index.ts` · `jwtVerify`
✓ API Hono com rotas de projetos, agentes, mensagens, agendamentos e canais de alerta — `src/server.ts` · `createApp`
✓ SQLite WAL com FTS5 e migrações Drizzle — `src/db/index.ts` · `getDb`
✓ Catálogo de ~130 definições de agentes em YAML como conteúdo, não como mecanismo de código — `catalog/agents/specialized/agents-orchestrator.yaml` · `agents-orchestrator`

### wasp-lang/saas-template-gpt — descartar

- Código: 42 arquivos, 32 KB; linguagens: tsx 13 arq., ts 7 arq., cjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Ação que cria sessão de checkout Stripe e grava stripeId/checkoutSessionId no usuário — `src/server/actions.ts` · `stripePayment`
✓ Chamada direta a api.openai.com/v1/chat/completions com modelo fixo gpt-3.5-turbo e cobrança por créditos — `src/server/actions.ts` · `generateGptResponse`
✓ Página de formulário que envia instruções/comando/temperature via ação do Wasp e mostra a resposta — `src/client/GptPage.tsx` · `GptPage`
✓ Página de conta que mostra plano, créditos e botões de compra/portal Stripe — `src/client/AccountPage.tsx` · `BuyMoreButton`
✓ Página de preços estática com planos de créditos e assinatura mensal — `src/client/PricingPage.tsx` · `PricingPage`
✓ Worker agendado para verificar e enfileirar e-mails — `src/server/workers/checkAndQueueEmails.ts` · `checkAndQueueEmails`
✓ Página de checkout que só lê parâmetros de sucesso/cancelamento da URL e redireciona após 4 segundos — `src/client/CheckoutPage.tsx` · `CheckoutPage`

### wasp-lang/wasp — descartar

- Código: 6054 arquivos, 11 KB; linguagens: ts 821 arq., tsx 327 arq., js 90 arq., jsx 53 arq., cjs 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de deploy que só empacota comandos Commander para provedores de nuvem Fly e Railway, nada de modelos ou agentes — `packages/deploy/src/index.ts` · `createFlyCommand`
✓ Studio que serve arquivo de dados via Express/Socket.IO e emite eventos de atualização, sem relação com execução de agentes — `packages/studio/src/index.ts` · `readFile`
✓ Runner que sobe app Wasp em modo dev/build com banco Postgres/SQLite via Docker, orquestração de app web, não de agentes — `packages/wasp-app-runner/src/index.ts` · `runWaspApp`
✓ SDK core tipa operações RPC (Query/Action), rotas HTTP e validação de ambiente com Zod — camada de app web, não de IA — `packages/libs/sdk-core/src/index.ts` · `makeOperationRoute`
✓ Configuração de banco do runner escolhe entre SQLite e Postgres por enum, sem embeddings nem índice vetorial — `packages/wasp-app-runner/src/db/index.ts` · `setupDb`
✓ Cliente do Studio é dashboard React Flow de visualização de dados, não cockpit de agentes — `packages/studio/client/src/App.tsx` · `App`

### xhtoken/llamafactory — descartar

- Código: 601 arquivos, 14 KB; linguagens: py 260 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor FastAPI compatível com OpenAI que expõe /v1/chat/completions e /v1/score/evaluation sobre um ChatModel de inferência — `src/llamafactory/api/app.py` · `create_chat_completion`
✓ CLI que despacha para launcher v1 ou v0 conforme USE_V1 — `src/llamafactory/cli.py` · `main`
✓ Web UI Gradio de treino/chat com Manager, Runner e WebChatModel — `src/llamafactory/webui/engine.py` · `Engine`
✓ Carregamento opcional de modelo mixture-of-depth via biblioteca MoD — `src/llamafactory/model/model_utils/mod.py` · `load_mod_pretrained_model`
✓ Ponto de entrada de treino que chama run_exp do tuner — `src/train.py` · `run_exp`
✓ API standalone que sobe uvicorn com ChatModel e create_app — `src/api.py` · `create_app`
✓ Web UI standalone que lança Gradio com create_ui — `src/webui.py` · `create_ui`

### zefan-cai/r-kv — descartar

- Código: 411 arquivos, 37 KB; linguagens: py 109 arq., sh 24 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de geração em GPU única com pool de KV cache paginado e compressão R-KV no decode — `FlashInfer/rkv/engine.py` · `FlashInferEngine`
✓ Compressor que decide quando compactar e seleciona posições de tokens mantidos por camada — `rkv/serving.py` · `RKVServing`
✓ Benchmark de throughput de geração com Qwen3-0.6B — `Nano-vLLM/bench.py` · `main`
✓ Pipeline de avaliação matemática com monkey-patch de Llama/Qwen para aplicar compressão de KV — `HuggingFace/run_math.py` · `replace_llama`
✓ Integração com patch no SGLang 0.5.14 para compressão R-KV — `SGLang/rkv/integration.py` · `integration`
✓ Benchmarks de sweep em A100/H100 com FullKV vs R-KV vs SnapKV — `FlashInfer/benchmark/bench_rkv.py` · `bench_rkv`
✗ Reimplementações do algoritmo R-KV em backends de inferência (FlashInfer, SGLang, Mini-SGLang, Nano-vLLM, HuggingFace) — `Nano-vLLM/nanovllm/layers/rkv.py` · `nanovllm`

### zulip/zulip — descartar

- Código: 9050 arquivos, 34 KB; linguagens: py 1877 arq., ts 442 arq., js 12 arq., rb 12 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código: é um produto completo de chat corporativo em Python/TS, sem mecanismo de agente, sandbox, gateway ou RAG. No máximo inspiração documental (AGENTS.md, .claude/rules), que o item 37.2 do plano já cobre explicitamente.
- Já no plano: 37.2 (instruções de projeto em arquivo, lê AGENTS.md) já cobre a única parte relevante; o resto não

✓ Servidor de chat Django com modelo de contagem analítica por realm/usuário/stream — `analytics/models.py` · `RealmCount`
✓ CLI de administração Django com filtro de comandos documentados e recusa de root — `manage.py` · `FilteredManagementUtility`
✓ Aplicação web frontend empacotada com webpack, jQuery e Tippy, sem Leptos/WASM próprio — `web/src/bundles/app.ts` · `ui_init`
✓ Configuração ESLint estrita tipo TypeScript para o frontend (infra de lint, não de agentes) — `eslint.config.js` · `defineConfig`
✓ Controle de versão e nível de API do servidor de chat — `version.py` · `ZULIP_VERSION`
✓ Rotas REST de estatística de uso (charts de analytics), não de gateway de modelos — `analytics/urls.py` · `get_chart_data`
✓ Modelo de faturamento corporativo com Stripe (billing, não agente) — `corporate/models/plans.py` · `CustomerPlan`
✗ Skills e regras para o Claude Code apenas como documentação do próprio repositório — `.claude/skills/commit-message/SKILL.md` · `SKILL.md`

### symon/ogcode — indisponível

repositório inexistente ou privado

### systems/gcf — indisponível

repositório inexistente ou privado

### systems/gcf-proxy — indisponível

repositório inexistente ou privado

### thiagondl/5109531f41dd06fa38e71f9183fb483f — indisponível

repositório inexistente ou privado

### turicas/3e3621d61415e3453cd03a1997f7473f — indisponível

repositório inexistente ou privado

### yun/seanwiki-releases — indisponível

repositório inexistente ou privado
