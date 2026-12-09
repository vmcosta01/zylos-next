# Catálogo — lote 806

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 12 · descartar 37 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [browser-use/terminal](https://github.com/browser-use/terminal) | analisar a fundo | Motor de agente Rust real e maduro com mecanismos concretos que o plano não cobre por completo: política de execução com canonicalização de comandos, allowlist/proxy de rede por agente e circuit breaker de guardião. |
| 2 | [browser-use/browser-harness-tui](https://github.com/browser-use/browser-harness-tui) | garimpar | É o codex-rs real (Rust, Apache-2.0) com mecanismos concretos que o plano não cobre por completo: identidade de agente assinada, topologia de agentes em grafo e transporte de eventos com camada sem perda sob contrapressão. |
| 3 | [browser-use/browser-use-pi](https://github.com/browser-use/browser-use-pi) | garimpar | SDK TypeScript real e denso de agente de navegador sobre CDP com mecanismos concretos (classificação de erro transiente com retry, turno final só de entrega com orçamento de tempo, custo real lido do stream do gateway, preflight antes de gastar) que o plano não cobre por extenso; não é núcleo Rust, então não entra como dependência. |
| 4 | [browser-use/browsercode](https://github.com/browser-use/browsercode) | garimpar | É um fork do opencode em TypeScript/SolidJS com camada de navegador via CDP, daemon/serve e SQLite via Effect; nada é Rust, então nada entra direto, mas mecanismos concretos (entrypoint serve-only reduzido, camada CDP vendida, skill browser-execute embutida no binário) valem lições pontuais já parcialmente cobertas pelo plano. |
| 5 | [browser-use/bux](https://github.com/browser-use/bux) | garimpar | Produto SaaS em Python que orquestra Claude Code/Codex em uma caixa remota via Telegram e WebSocket; não é biblioteca Rust, mas tem mecanismos concretos (cartões de aprovação persistentes, PTY sobre WS, rotação de browser CDP) que iluminam fases existentes do plano |
| 6 | [browser-use/cdp-use](https://github.com/browser-use/cdp-use) | garimpar | Cliente CDP WebSocket real e completo (código gerado de specs + gerador próprio), mas é Python, não Rust, e o plano já cobre navegador por acessibilidade; vale como referência de protocolo e de geração de código a partir de especificação. |
| 7 | [browser-use/desktop](https://github.com/browser-use/desktop) | garimpar | App desktop Electron funcional com agentes CLI plugáveis (claude-code/codex), skills por domínio e import de cookies, mas em TypeScript — mecanismos conceituais já mapeados no plano, pouca coisa nova para um projeto Rust. |
| 8 | [browser-use/macos-harness](https://github.com/browser-use/macos-harness) | garimpar | Código Python real e bem testado de harness de automação de desktop macOS via API de acessibilidade, com aprovam/clipboard/serviço em daemon — mecanismos conceituais reaproveitáveis, mas código não-Rust e específico de macOS. |
| 9 | [browser-use/rl-env-use](https://github.com/browser-use/rl-env-use) | garimpar | Código Python real e bem testado para construir ambientes de avaliação a partir de casos minerados por navegador (coleta, verificação anti-vazamento, graders auditáveis, hillclimb com split train/test e bootstrap pareado por caso), mecanismo concreto reaproveitável para os evals e o laço de melhoria do zylos, mas é Python/CLI dedicado a prompts, não arquitetura de agentes |
| 10 | [browser-use/webagents.md](https://github.com/browser-use/webagents.md) | garimpar | Biblioteca Python pequena e real para o padrão webagents.md (manifest de ferramentas de sites): descoberta por meta tag, parser Markdown→manifest, geração de declarações TypeScript para o LLM e execução de JS no navegador via Playwright — mecanismo concreto de descoberta de APIs de sites que o plano só cobre parcialmente (OpenAPI em 28.8). |
| 11 | [browser-use/windows-harness](https://github.com/browser-use/windows-harness) | garimpar | Código Python real e denso de automação de desktop no Windows (UIA, injeção de entrada, captura) com mecanismos concretos que o plano não cobre, mas em Python, não Rust — vale minerar as ideias e a matriz observada, não o código direto. |
| 12 | [mobile-next/mobilecli](https://github.com/mobile-next/mobilecli) | garimpar | Código Go/Swift/Java real e bem testado para controlar celular (Android/iOS) por CLI/servidor com agente injetado no aparelho — mecanismo concreto de automação de dispositivo que o plano cobre só de forma rasa (acesso pelo celular). |
| 13 | [mobile-next/mobilewright](https://github.com/mobile-next/mobilewright) | garimpar | Framework TypeScript real e bem testado de automação de mobile estilo Playwright, com snapshot de árvore de acessibilidade com refs (e1, e2...) que reforça o padrão do 34.24; fora disso é domínio (teste de apps mobile) que o zylos não persegue. |
| 14 | [browser-use/.github](https://github.com/browser-use/.github) | descartar | O repositório browser-use/.github contém apenas arquivos de perfil da organização (README e banner), sem nenhum código real. |
| 15 | [browser-use/agent-sdk](https://github.com/browser-use/agent-sdk) | descartar | SDK Python de laço de agente com tool calling e compação que só repete o que o zylos já tem em Rust (agente, gateway, compação 35.8, eventos AG-UI), sem mecanismo novo e sem licença. |
| 16 | [browser-use/awesome-projects](https://github.com/browser-use/awesome-projects) | descartar | Sem nenhum código real: apenas .gitignore e README, sem licença e sem bytes de código; é uma lista de links, não um mecanismo aproveitável. |
| 17 | [browser-use/awesome-prompts](https://github.com/browser-use/awesome-prompts) | descartar | Não há código: só um README e uma imagem; é uma lista curada de prompts, sem qualquer mecanismo reutilizável. |
| 18 | [browser-use/browser-agent-template](https://github.com/browser-use/browser-agent-template) | descartar | Template Next.js/TypeScript (14 KB de código) que amarra a SDK 'eve' e o browser-use em nuvem; é UI de demo com quase nenhuma lógica própria reaproveitável ao zylos em Rust. |
| 19 | [browser-use/browser-use-examples](https://github.com/browser-use/browser-use-examples) | descartar | Coleção de exemplos/demo em TypeScript e Python que apenas chamam a API em nuvem do browser-use (Slack, Discord, Next.js); sem motor próprio de navegador/agente e nada reaproveitável em Rust para o zylos. |
| 20 | [browser-use/browser-use-pydantic](https://github.com/browser-use/browser-use-pydantic) | descartar | Código real e competente, mas é um agente de navegação em Python (Pydantic AI + browser-harness) fora do escopo Rust do zylos, e o que há de aproveitável (REPL persistente killável, checkpoints/parciais, guardas de entrega) já está coberto pelas fases do plano. |
| 21 | [browser-use/browser-worlds-tinker-rl](https://github.com/browser-use/browser-worlds-tinker-rl) | descartar | Código real mas é um experimento pontual de RL (fine-tuning do modelo Inkling via Tinker) sobre um único ambiente de navegador com Daytona; nada disso é mecanismo reaproveitável pelo zylos em Rust. |
| 22 | [browser-use/bubus](https://github.com/browser-use/bubus) | descartar | Barramento de eventos Python pequeno e bem testado, mas em outra linguagem e sem mecanismo que o plano do zylos (Rust, com rastro, fluxos e SOAR próprios) não cubra. |
| 23 | [browser-use/cc_compaction](https://github.com/browser-use/cc_compaction) | descartar | Repositório só tem testes Python contra a API da Anthropic (TDD), sem nenhum código de implementação reaproveitável para o projeto Rust do zylos. |
| 24 | [browser-use/chat-ui-example](https://github.com/browser-use/chat-ui-example) | descartar | Front-end Next.js/React de demonstração que apenas consome a API de nuvem do browser-use (iframe do liveUrl, sessões remotas); sem mecanismo reaproveitável para um cockpit Rust/Leptos. |
| 25 | [browser-use/contact-use](https://github.com/browser-use/contact-use) | descartar | Demo Python pequena (FastAPI + browser-use) que busca contatos em navegador; estado em memória, parsing de e-mail por regex, sem licença e sem nada reaproveitável para o zylos. |
| 26 | [browser-use/evaluation-endpoint](https://github.com/browser-use/evaluation-endpoint) | descartar | Não há código real: apenas 4 arquivos de configuração/documentação (README, dependabot, workflow YAML, .gitignore), zero bytes de código em qualquer linguagem. |
| 27 | [browser-use/eve](https://github.com/browser-use/eve) | descartar | É só cola TypeScript de 24 arquivos que integra o serviço de nuvem pago do browser-use em apps do framework 'eve': provisiona navegador remoto, escreve um skill em Markdown de snippets CDP e um CLI de scaffolding; nenhum mecanismo próprio reaproveitável e todo o resto depende do SDK fechado e do ecossistema eve. |
| 28 | [browser-use/gemini-demo](https://github.com/browser-use/gemini-demo) | descartar | Demo única de ~16 KB que usa o browser-use como biblioteca para preencher um formulário de emprego; nenhuma engenharia própria reaproveitável |
| 29 | [browser-use/go-harnessless](https://github.com/browser-use/go-harnessless) | descartar | É código Go real, porém é só uma ponte CDP mínima (daemon com socket Unix e CLI) sem navegador inteligente, sem licença e duplicando capacidades de navegador que o plano já cobre melhor em Rust. |
| 30 | [browser-use/life-recorder](https://github.com/browser-use/life-recorder) | descartar | Código real e competente, mas é um gravador de áudio iOS com receptor Whisper em Mac — produto autônomo fora do escopo do zylos, e seus mecanismos de durabilidade/idempotência já estão cobertos pelo plano. |
| 31 | [browser-use/media](https://github.com/browser-use/media) | descartar | Repositório de mídia/marketing do browser-use com um único script utilitário Python para cortar pausas de vídeo; nada relacionado a agentes, gateway ou automação de navegador reaproveitável. |
| 32 | [browser-use/nicehack69](https://github.com/browser-use/nicehack69) | descartar | Não há código algum: 6 arquivos, zero bytes de código, só templates de issue, README e imagens de evento (hackathon). |
| 33 | [browser-use/online-mind2web](https://github.com/browser-use/online-mind2web) | descartar | É só um script de runner de benchmark contra a API paga do Browser Use Cloud, sem mecanismo de agente reaproveitável; o grosso do repositório são dumps de resultados JSON. |
| 34 | [browser-use/open-duet](https://github.com/browser-use/open-duet) | descartar | Aplicação web TypeScript/Next.js (Cloudflare Workers + D1) para cartões de decisão de uma agência; não é Rust, sem arquivo de licença e sem mecanismo reaproveitável que o plano não cubra. |
| 35 | [browser-use/profile-use-releases](https://github.com/browser-use/profile-use-releases) | descartar | Não há código algum: o repositório contém apenas um README.md, sem arquivos, símbolos ou licença. |
| 36 | [browser-use/sdk](https://github.com/browser-use/sdk) | descartar | SDK cliente (Python/TypeScript) da API em nuvem do browser-use, sem licença e sem mecanismo interno reaproveitável; o núcleo do agente de navegador não está neste repositório. |
| 37 | [browser-use/stress-tests](https://github.com/browser-use/stress-tests) | descartar | Não há código real: é um conjunto de páginas HTML estáticas de desafios de navegação/automação de navegador e arquivos JSON de tarefas, sem lógica reaproveitável em Rust e sem licença. |
| 38 | [browser-use/studio-pair](https://github.com/browser-use/studio-pair) | descartar | App utilitário de roteamento de áudio no macOS (emparelhar dois Studio Displays em estéreo via CoreAudio), sem qualquer relação com agentes de IA, gateway, MCP ou coordenação. |
| 39 | [browser-use/template-library](https://github.com/browser-use/template-library) | descartar | Coleção de templates/exemplos em Python para o serviço em nuvem do browser-use (demos de automação de navegador), sem mecanismo reaproveitável em Rust para o zylos. |
| 40 | [browser-use/usercontent-host](https://github.com/browser-use/usercontent-host) | descartar | Não há código real: o repositório tem só 2 arquivos (CNAME e index.html), 0 KB de código, nenhum símbolo ou trecho verificável — é apenas uma página de hospedagem de conteúdo do usuário. |
| 41 | [browser-use/vc-use](https://github.com/browser-use/vc-use) | descartar | Sem nenhum código real: apenas 3 arquivos de texto (.gitignore, README.md, system_prompt.md), zero bytes de código e sem licença; nada aproveitável pelo zylos. |
| 42 | [browser-use/vibetest-use](https://github.com/browser-use/vibetest-use) | descartar | Projeto Python pequeno que só empacota browser_use para um pool de agentes QA de navegador; sem mecanismo novo e sem licença. |
| 43 | [mobile-next/.github](https://github.com/mobile-next/.github) | descartar | Repositório sem nenhum código: 3 arquivos, só README e imagem de perfil da organização, sem licença e sem linguagens. |
| 44 | [mobile-next/appmeta](https://github.com/mobile-next/appmeta) | descartar | Biblioteca Go de extração de metadados de APK/IPA, sem relação com agentes de IA, Rust ou qualquer eixo do plano do zylos. |
| 45 | [mobile-next/devicekit-ios](https://github.com/mobile-next/devicekit-ios) | descartar | Código Swift real e funcional, mas é um servidor iOS de automação de UI por JSON-RPC/MJPEG (controle de iPhone via XCTest), sem relação com os domínios Rust do zylos (agentes, gateway, MCP, RAG, SOAR) e rodando em plataforma Apple que o plano não cobre. |
| 46 | [mobile-next/mobile-a2a](https://github.com/mobile-next/mobile-a2a) | descartar | Não há nenhum código real: o repositório contém apenas um README.md, sem arquivos, bytes de código ou licença. |
| 47 | [mobile-next/mobile-openrpc](https://github.com/mobile-next/mobile-openrpc) | descartar | Não há código algum: 6 arquivos, zero bytes de código, apenas JSON de método OpenRPC e Markdown descrevendo APIs do mobile-next; nada executável ou reaproveitável. |
| 48 | [mobile-next/mobilewright-skill](https://github.com/mobile-next/mobilewright-skill) | descartar | Não há código algum: só README.md e um SKILL.md, sem licença e sem bytes de código. |
| 49 | [mobile-next/next-roadmap](https://github.com/mobile-next/next-roadmap) | descartar | Não há código algum: o repositório contém apenas um README.md, sem arquivos de código, sem licença e sem mecanismo concreto a avaliar. |
| 50 | [mobile-next/priceyapp](https://github.com/mobile-next/priceyapp) | descartar | App SwiftUI de barra de menu em macOS para monitorar custo do Claude Code lendo ~/.claude/projects; Swift exclusivo de Apple, sem mecanismo que o plano do zylos ainda não cubra. |

## Detalhe por repositório

### browser-use/terminal — analisar a fundo

- Código: 353 arquivos, 2006 KB; linguagens: rs 221 arq., py 10 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência direta para o zylos-egress (F14.3) com allowlist/proxy de rede por execução, para o zylos-vault (F16.5) com o modelo de segredo por domínio + TOTP, e para o F17 nos backends Landlock/Seatbelt (17.11/17.12) e na política de comandos (34.1). O journal com durabilidade explícita também informa o 26.5/zylos-task-durability.
- Já no plano: parcial: F14.3 (egress), F16.5 (vault), F17.11/17.12 (Landlock/Seatbelt), 34.1 (classificador de comando), 37.5 (checkpoints/rollback); não cobertos: execpolicy com canonicalização, proxy/allowlist de rede do agente, guardian/circuit breaker

✓ Camada LLM neutra de provedor com roteamento protocol × provider e loop de ferramentas tipado — `crates/browser-use-llm/src/lib.rs` · `run_tool_loop`
✓ Política de execução de comandos com correção/canonicalização antes de aprovar shell — `crates/browser-use-agent/src/execpolicy/amend.rs` · `Amendment`
✓ Controle de saída de rede do agente: allowlist, aprovação e proxy — `crates/browser-use-agent/src/network/proxy.rs` · `NetworkProxy`
✓ Guardião com revisor e circuit breaker para ações do agente — `crates/browser-use-agent/src/guardian/circuit.rs` · `Circuit`
✓ Segredos por domínio com placeholders que o modelo vê, valores cifrados AES-256-GCM e geração TOTP — `crates/browser-use-secrets/src/lib.rs` · `FileSecretStore`
✓ Runtime de sessões com mailbox, spawn de subagentes, eventos de journal com durabilidade Barrier/BestEffort e leases de navegador — `crates/browser-use-runtime/src/lib.rs` · `RuntimeEventKind`
✓ Sessão com retomada por replay e rollback de fork — `crates/browser-use-agent/src/session/resume.rs` · `resume`
✓ Worker Python filho controlado por JSON-L sobre stdin/stdout com timeout, cancelamento e restart — `crates/browser-use-python-worker/src/lib.rs` · `PythonWorker`
✗ Loops de decisão puros separados (retry, decisão de ferramenta) com testes de paridade — `crates/browser-use-agent/src/decision/tool_decision.rs` · `ToolDecision`

### browser-use/browser-harness-tui — garimpar

- Código: 4956 arquivos, 128 KB; linguagens: rs 1843 arq., ts 575 arq., py 65 arq., sh 25 arq., ps1 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A assinatura Ed25519 com envelope e anti-replay por timestamp pode enriquecer o 35.4; o padrão de contrapressão com camada sem perda é diretamente aplicável ao agui_api.rs/SSE do cockpit; a agent-graph-store serve de referência para os subagentes e worktrees do 37.13/32.10.
- Já no plano: 35.4 (assinatura Ed25519), 37.13/32.10 (subagentes e worktrees), F20 (daemon/supervisor), F17 (sandbox por plataforma); a camada sem perda de eventos e o grafo pai/filho de agentes não estão no índice

✓ Assinatura de asserções de agente com Ed25519 (envelope com agent_runtime_id, task_id, timestamp e assinatura) e material de chave PKCS#8 gerado localmente — `codex-rs/agent-identity/src/lib.rs` · `authorization_header_for_agent_task`
✓ Decodificação e validação de JWT de identidade de agente contra JWKS com audiência e emissor fixos — `codex-rs/agent-identity/src/lib.rs` · `decode_agent_identity_jwt`
✓ Store neutra de armazenamento para topologia pai/filho de agentes criados por thread (bordas de spawn com status) — `codex-rs/agent-graph-store/src/lib.rs` · `LocalAgentGraphStore`
✓ Encaminhamento de eventos em processo com separação sem perda/melhor esforço sob contrapressão: deltas de transcrição e completions bloqueiam, o resto usa try_send e marca Lagged — `codex-rs/app-server-client/src/lib.rs` · `forward_in_process_event`
✓ Classificação explícita de quais notificações do servidor precisam de entrega garantida (AgentMessageDelta, ItemCompleted, TurnCompleted etc.) compartilhada entre transportes — `codex-rs/app-server-client/src/lib.rs` · `server_notification_requires_delivery`
✓ Daemon de app-server com laço de atualização coordenada, PID e instalação gerenciada do binário — `codex-rs/app-server-daemon/src/update_loop.rs` · `update_loop`
✓ Protocolo tipado de aprovações (exec de comando, patch de arquivo, permissões, elicitação MCP) com esquemas JSON versionados — `codex-rs/app-server-protocol/schema/json/ExecCommandApprovalParams.json` · `ExecCommandApprovalParams`
✓ Empacotamento canônico de binários por alvo (com sandbox por plataforma: bwrap no Linux e codex-command-runner/setup no Windows) — `scripts/codex_package/cli.py` · `build_source_binaries`

### browser-use/browser-use-pi — garimpar

- Código: 116 arquivos, 134 KB; linguagens: ts 29 arq., py 2 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de robustez do laço de inferência servem de referência para 34.2 (falha de rastro vira teste) e 35.2 (custo real lido do stream do provedor, em vez de estimativa). O turno de entrega com orçamento de tempo e o preflight de gateway antes de gastar complementam 37.8 e 28A. O zylos-rastreador pode se inspirar no controle de célula com timeout/reset explícito; nada do código entra como dependência (TypeScript/Node, não Rust).
- Já no plano: Parcialmente: 34.2, 35.2, 35.7, 37.8 e 28A cobrem partes; o turno de entrega por orçamento de tempo e o preflight pré-cobrança não estão no índice

✓ Laço do agente classifica erros transientes de provedor por regex de status/código/transporte e decide retry com Retry-After (header, retry-after-ms ou dica na própria mensagem de rate limit) — `src/agent.ts` · `transientModelError`
✓ Turno final 'só entrega' começa em 90% do orçamento de tempo (ou antes em budgets curtos, com até 30 s para a entrega) e bloqueia novas células após esse ponto — `src/agent.ts` · `deliveryAt`
✓ Ferramenta 'javascript' roda num REPL Node persistente em worker separado; timeout do worker é a fronteira de cancelamento e o estado JS é declarado resetado com aviso de que ações no navegador podem já ter ocorrido — `src/runtime.ts` · `BrowserRuntime`
✓ Worker lançado com fork execArgv '--max-old-space-size=256' e env {} para não herdar chaves de provedor/preloads; a saída da célula é gravada em arquivo com modo 0o600 antes de ser truncada — `src/runtime.ts` · `workerExecutable`
✓ Gateway próprio define modelos 'bu-*' com custo zero no catálogo e o custo real vem do campo browser_use.charge_usd, lido por um TransformStream que espia os eventos do stream de Respostas sem alterá-los — `src/gateway.ts` · `chargeReader`
✓ Preflight antes de criar o navegador: GET /models gratuito valida gateway, chave e se o modelo está listado, evitando cobrança em sessão fadada a falhar — `src/gateway.ts` · `gatewayPreflight`
✓ Bridge stdio versionado (protocolo JSON-lines, stdout só protocolo, teto de 32 MB, ping/create/tool_result) que expõe ferramentas do host Python ao agente e corrige assinaturas de thinking de gateways que re-serializam Respostas (campos null, base64 URL-safe) — `src/server.ts` · `withoutNullReasoningFields`
✓ Segredos declarados (sensitiveData, tokens) são injetados na lista de redaction que ofusca o payload antes de ir ao provedor, e domínios permitidos/proibidos são passados ao runtime — `src/index.ts` · `validateSensitiveData`
✓ Juiz avalia a execução além do veredito do agente, com prazo e avaliação separada do run — `src/judge.ts` · `judgeRun`

### browser-use/browsercode — garimpar

- Código: 6323 arquivos, 39 KB; linguagens: ts 1690 arq., tsx 576 arq., mjs 5 arq., sh 4 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente, pois é todo em TypeScript/Bun e o zylos é Rust; o que serve são lições: entrypoint enxuto por comando (espelho possível para o gateway/CLI do F20), skills embutidas no binário e resolvedas em runtime (37.12), e um subsistema de navegador via CDP embutido como referência para automação de navegador sem depender de Playwright. O padrão de store de sessões CDP por sessão de agente pode orientar o 32.13/32.14.
- Já no plano: Parcialmente: 37.12 (skills), 37.20 (modo sem tela), 32.13/32.14 (terminais e navegador com cookies), 20.x (daemon/serviço); a ideia de binário enxuto por variante não tem item equivalente

✓ Pacote dedicado 'Level-1' com camada CDP vendida (session.ts, generated.ts, codegen), execução JS in-process no navegador e store de sessões CDP por sessão do agente — `packages/bcode-browser/src/index.ts` · `browser_execute`
✓ Variante do binário só com o comando serve: registra um único comando em vez de 24 módulos, viabilizando compilação bytecode do bundle enxuto — `packages/bcode-serve/src/index.ts` · `ServeCommand`
✓ Drenagem única de hooks de desligamento de plugins OTel no fim do processo, com race de 3 segundos e saída explícita para subprocessos que ignoram SIGTERM — `packages/bcode-serve/src/index.ts` · `pluginShutdownHooks`
✓ Serviço de agentes com seleção que exclui subagentes e agentes ocultos, com fallback ao agente padrão 'build' — `packages/core/src/agent.ts` · `selectable`
✓ Cliente SQLite para Node com WAL condicional, semáforo de conexão única, transação ininterruptível e suporte a loadExtension — `packages/effect-sqlite-node/src/index.ts` · `SqliteClient`
✓ CLI com handlers carregados de forma lazy por subcomando (service start/stop/status, api, migrate, serve) sobre uma camada de daemon — `packages/cli/src/index.ts` · `Daemon.layer`
✓ Frontend SolidJS multi-servidor com providers por servidor/diretório e linhagem de sessão re-resolvida reativamente sem remontar a subárvore — `packages/app/src/app.tsx` · `createSessionLineage`
✓ Skills do navegador embutidas no binário e resolvidas em runtime, com decisão explícita de manter integração em uma linha no pacote principal — `packages/bcode-browser/src/index.ts` · `skills`

### browser-use/bux — garimpar

- Código: 68 arquivos, 247 KB; linguagens: py 12 arq., sh 2 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve de referência de implementação real para itens já planejados: o modelo de cartões de aprovação persistentes com decisão e status (F15/35.3), terminais vivos via PTY/tmux sobre WS (32.13), paridade com Claude Code/Codex como agentes externos (27.9/27.10, F37), serviço de sistema systemd (F20) e a rotação de sessão de navegador para o 32.14/35.9. Nada é Rust nem portável direto; vale como padrão de produto e detalhes de segurança do instalador.
- Já no plano: F15 (15.3-15.8), 35.3, 32.13, 27.9/27.10 (F37), F20 (20.2/20.3), 32.14, 35.9

✓ Store SQLite persistente de sugestões do 'Agency loop' com decisão do usuário (yes/no/different/regenerate), dedupe por source e tópico de trabalho dedicado — `agent/agency_db.py` · `record_decision`
✓ Backend do Mini App valida autenticidade do Telegram por HMAC-SHA256 sobre initData com o token do bot, checa expiração de auth_date e restringe ao dono da caixa — `agent/mini_app.py` · `_validate_init_data`
✓ Sessão de terminal PTY encapsulada em tmux e transmitida por WebSocket (attach/input/resize/close) para sobreviver a reconexões — `agent/box_agent.py` · `ShellSession`
✓ Serviço que mantém navegador remoto do Browser Use Cloud vivo, rotaciona 30 min antes da expiração de 239 min com graça de 60 s e grava credenciais CDP via rename atômico com modo 0640 — `agent/browser_keeper.py` · `write_env`
✓ Agente detecta login do Claude/Codex enquetando o CLI ('claude auth status', 'codex login status') e empurra o estado ao plano de controle; perfil gratuito sem login é detectado pelo config.toml — `agent/box_agent.py` · `check_codex_authed`
✓ Instalador idempotente cria usuário dedicado, nega sudo e senha no SSH, fixa versões com SHA-256 e trata symlinks como vetor TOCTOU em /home/bux/.ssh — `install.sh` · `say`
✓ Configura o Codex CLI como provedor alternativo de cérebro (DeepSeek via proxy do plano de controle) e instala atualizações do harness só quando o SHA muda — `agent/bootstrap.sh` · `bu-cp-token`

### browser-use/cdp-use — garimpar

- Código: 358 arquivos, 46 KB; linguagens: py 337 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de protocolo para o controle de navegador do zylos: a árvore de acessibilidade via CDP (Accessibility.getFullAXTree) e refs estáveis reforçam os itens 34.24 e 32.14, agora em Rust. O padrão de gerar código tipado a partir do JSON da especificação (com revisão do Chromium fixada) pode inspirar um gerador de cliente CDP em Rust. Não aproveitar código diretamente: é Python e o cliente WebSocket é trivial em Rust.
- Já no plano: 34.24 (página como árvore de acessibilidade com refs), 32.14 (navegador do desktop), 38.5 (árvore sintática); geração de código a partir de esquema aproxima-se de 30.5

✓ Cliente CDP assíncrono que conecta por WebSocket, mantém futures pendentes por id de mensagem e cancela tudo no encerramento — `cdp_use/client.py` · `CDPClient`
✓ Biblioteca tipada por domínio que instancia um cliente para cada domínio do protocolo (DOM, Page, Target, Runtime etc.) — `cdp_use/cdp/library.py` · `CDPLibrary`
✓ Registro central de callbacks de eventos CDP por método, com suporte a handlers async e session_id — `cdp_use/cdp/registry.py` · `EventRegistry`
✓ Gerador que transforma o JSON do protocolo CDP em TypedDicts de parâmetros e retornos, com resolução de $ref entre domínios — `cdp_use/generator/command_generator.py` · `CommandGenerator`
✓ Protocolo fixado a uma revisão específica do Chromium para que os tipos gerados correspondam ao navegador alvo — `cdp_use/generator/constants.py` · `DEVTOOLS_PROTOCOL_TAG`
✓ Exemplo real que descobre targets, anexa sessão com flatten, navega, coleta árvore de acessibilidade e dispara 10 comandos CDP concorrentes — `simple.py` · `CDPClient`
✓ Filtro de log que decodifica mensagens WebSocket do CDP em formato legível, com medição de latência de PING/PONG — `cdp_use/client.py` · `WebSocketLogFilter`
✓ Domínio browseruse próprio além dos domínios padrão do protocolo, gerado junto com os demais — `cdp_use/cdp/browseruse/library.py` · `BrowserUseClient`

### browser-use/desktop — garimpar

- Código: 554 arquivos, 107 KB; linguagens: ts 122 arq., tsx 48 arq., mjs 15 arq., sh 8 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de referência são: resolução segura de porta CDP com verificação de dono (evita apontar o agente para o Chrome errado), bootstrap de harness/skills editáveis preservando edições do usuário, e adaptadores de agentes CLI (claude-code, codex) como motores plugáveis — úteis como referência de comportamento para 27.9/27.10, 32.14 e 37.12, não como código (é TypeScript/Electron).
- Já no plano: 32.14 (cookies importados), 27.9/27.10 (claude/codex como agentes externos), 37.12 (skills), F19/G19 (desktop)

✓ Importa e chama registerChromeImportHandlers do módulo ipc do chrome-import, e bootstrapHarness de hl/harness, mostrando importação de cookies do Chrome e bootstrap de um harness editável — `app/src/main/index.ts` · `bootstrapHarness`
✓ Registro de handlers do import de cookies do Chrome exposto via IPC no processo principal — `app/src/main/index.ts` · `registerChromeImportHandlers`
✓ Seleção de motor do agente é fixa em hl-inprocess; os adaptadores externos (claude-code, codex) ficam em engines/ — `app/src/main/hl/engine.ts` · `getEngine`
✓ Resolve porta CDP com precedência CLI > env > porta alta aleatória com varredura de porta livre e verificação de dono do endpoint — `app/src/main/startup/cli.ts` · `resolveCdpPort`
✓ Confere via HTTP /json/version se o endpoint de depuração pertence à instância esperada (evita sequestrar o Chrome do usuário) — `app/src/main/startup/cli.ts` · `verifyCdpOwnership`
✓ Daemon mínimo que garante o daemon em pé e executa código lido do stdin via eval — mecanismo de execução, não lista de tarefas — `app/harnessless/run.js` · `ensure_daemon`
✓ Roteador de canais ligando WhatsApp às sessões do agente — `app/src/main/index.ts` · `ChannelRouter`
✓ Gerência de sessões persistidas em SQLite no userData — `app/src/main/index.ts` · `SessionManager`

### browser-use/macos-harness — garimpar

- Código: 135 arquivos, 89 KB; linguagens: py 37 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Conceitos para o F17/F23 e itens 37.x: escalonamento de ações de acessibilidade antes de coordenadas, diff de árvore de UI com orçamento de tokens, numeração estável de elementos, aprovação por app com escopo de sessão (análogo ao 27.22/32.x) e helper daemonizado com socket local autenticado por UID (paralelo ao 20.x/38.2). Código em si (Python/macOS) não entra no zylos; só os desenhos.
- Já no plano: parcialmente — F17.12 (Seatbelt/estrutura de executores no macOS), 37.4/37.3 (modos de permissão e ganchos), 20.x (daemon), 38.2 (autenticação de socket); o diff de árvore de UI com orçamento e numeração estável de elementos não tem item direto (aprox. 23.9/30.7)

✓ CLI leve que envia argv via socket Unix a um helper daemonizado, com retry seguro para evitar duplo clique quando o helper morre — `src/macos_harness/cli.py` · `_call`
✓ Ações de UI em escalões (ação de acessibilidade primeiro, eventos depois, nunca mover ponteiro real) com política de destinatário para painéis de outros processos — `src/macos_harness/actions.py` · `_recipient`
✓ Sistema de aprovação por app com escopo de sessão/permanente, persistido em JSON com escrita atômica (tmp + os.replace) e verificação de processo vivo — `src/macos_harness/approvals.py` · `ensure`
✓ Descoberta de apps via kernel (proc_listallpids), Info.plist e query de uso do Spotlight, com serviço de painel de arquivo mapeado ao app responsável — `src/macos_harness/apps.py` · `_System`
✓ Wrappers finos sobre AXUIElement com leitura em lote, cópia de subárvore privada e observers de notificação — `src/macos_harness/ax.py` · `subtree`
✓ Diff de árvore de UI entre estados com pareamento por elemento (LIS) e orçamento de custo em tokens para o que o modelo vê — `src/macos_harness/diff.py` · `pair`
✓ Numeração estável de elementos entre leituras com resolução número→elemento vivo — `src/macos_harness/elements.py` · `Revisions`
✗ Instruções por app em Markdown (browser, Music, Slack, Notion) como skill do agente — `src/macos_harness/instructions/browser.md` · `macos-harness`

### browser-use/rl-env-use — garimpar

- Código: 309 arquivos, 85 KB; linguagens: py 20 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O laço de hillclimb com split por caso, bootstrap pareado, A/A por ruído e auto-teste de grader serve diretamente aos evals do zylos (22.6, 30.10, 26.7) e ao laço de melhoria honesta da F36 (seletor cego, juiz calibrado, portão estatístico). A auditoria de saúde do eval e os checks anti-vazamento/anti-memorização são portáveis para o conjunto de avaliação de RAG e benchmarks. A parte de navegador/extração e o resto (CLI Python, prompts de sistema) não servem à base Rust.
- Já no plano: F36 (36.1-36.8) cobre o laço honesto e a F22/F30/F26 cobrem evals e benchmarks; a mecânica estatística (bootstrap case-clustered, noise floor, MDE, grader self-test) ainda não está detalhada no plano — é o ganho principal

✓ Hillclimb autônomo do prompt de sistema com split por caso, baseline, A/A por metades de reps, guardas de saturação e de potência estatística antes de gastar — `rl_env_use/climb.py` · `climb`
✓ Comparação pareada com bootstrap case-clustered que resamostra casos inteiros porque tarefas de um mesmo caso são correlacionadas — `rl_env_use/audit.py` · `paired`
✓ Auto-teste do grader: ouro deve passar, nulo, ouro alheio e ouro perturbado devem falhar — `rl_env_use/audit.py` · `grader_selftest`
✓ Verificação estrutural de tarefas: expressão derivada avaliada por código (ast), operandos precisam existir nos materiais, detecção de vazamento do ouro no prompt — `rl_env_use/checks.py` · `structural_issues`
✓ Captura de página em navegador real (navegador em nuvem ou Chrome local) com expansão de conteúdo oculto, mais baseline HTTP puro com detecção de bloqueio/CAPTCHA — `rl_env_use/browse.py` · `capture`
✓ App local de anotação com proteção contra DNS rebinding e checagem de mesma origem, pois rótulos podem sobrescrever gabaritos — `rl_env_use/annotate.py` · `make_handler`
✓ Auditoria executável da saúde do eval que emita achados com severidade: tamanho de amostra, taxa de base de previsões, memorização closed-book, evidência morta — `rl_env_use/audit.py` · `audit`
✓ Dry-run antes de execução paga que estima custo e tempo a partir de episódios anteriores do mesmo modelo no ambiente — `rl_env_use/__main__.py` · `cmd_run`

### browser-use/webagents.md — garimpar

- Código: 20 arquivos, 33 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de descobrir automaticamente as ferramentas de um site por manifest (meta tag + Markdown tipado) e virar declarações para o LLM executar código no navegador complementa 28.8 (que só importa OpenAPI) e 34.24 (motor de navegador); o formato declarativo poderia inspirar um 'webagents.md' lido pelo zylos-rastreador ou pelo code mode (F30). Só vale como referência de conceito — é Python e pequeno, não código para portar direto.
- Já no plano: parcialmente: 28.8 (importar OpenAPI), 34.24 (navegador motor leve) e 30.2/30.5 (declarações geradas para o LLM); a descoberta por manifest de site não é coberta

✓ Cliente do agente que detecta o manifest webagents.md de um site via meta tag, lista ferramentas, gera declarações TypeScript e monta o prompt de sistema — `src/webagent/client.py` · `AgentClient`
✓ Descoberta do URL do manifest por regex sobre a meta name="webagents-md" do HTML, com urljoin e fetch do arquivo — `src/webagent/discovery.py` · `discover_manifest_url`
✓ Parser Markdown em dois formatos (cabeçalhos ## e sintaxe compacta tool:) que extrai nome, params, returns e sample_code das ferramentas — `src/webagent/parser.py` · `parse`
✓ Geração de bloco declare const global com JSDoc e tipos para o LLM escrever código contra a API do site — `src/webagent/codegen.py` · `generate_typescript`
✓ Execução do JavaScript gerado pelo LLM no navegador (Playwright), envolvendo o código em IIFE assíncrona com global = globalThis — `src/webagent/client.py` · `execute`
✓ Validação de manifest (nome, ferramentas duplicadas, ferramenta sem params/sample_code) e construção programática para sites — `src/webagent/site.py` · `validate`
✓ Serialização de volta ao formato Markdown webagents.md e gravação em disco — `src/webagent/serializer.py` · `to_markdown`
✓ Modelos Pydantic de Manifest, Tool e Param com busca por nome e propriedade tool_names — `src/webagent/types.py` · `Manifest`

### browser-use/windows-harness — garimpar

- Código: 33 arquivos, 158 KB; linguagens: py 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design para automação do desktop Windows no zylos: a matriz de transporte silenciosamente descartado (delivery.py), a recusa honesta com diagnóstico acionável e a prova de ação carimbada no screenshot se encaixam como novas ferramentas/executor do F17 (nativo_windows.rs) e como itens do F39, mapeando para Rust com windows-rs. O mecanismo de âncora velha (anchor_health) e o diário de provas também alimentam o livro de evidências do F14.
- Já no plano: não

✓ Expõe uma superfície única de execução Python com browser, apps Windows, arquivos e PowerShell pré-carregados, com comandos doctor/apps/see/state/exec/run/repl — `src/windows_harness/cli.py` · `_namespace`
✓ Captura janelas em segundo plano via PrintWindow com PW_RENDERFULLCONTENT e fallback BitBlt, com detecção de janela oculta/cloaked/minimizada que recusa honestamente em vez de mentir — `src/windows_harness/capture.py` · `_capture_refusal_reason`
✓ Matriz de 'silenciosamente descartado' por classe de framework (Chromium/Electron, WPF HwndWrapper, Tk, GTK, XAML island, VCL SAL) que decide entre PostMessage, injeção de caneta sintética e SendInput em primeiro plano, com registro local de drops observados — `src/windows_harness/delivery.py` · `would_be_silently_dropped`
✓ Pré-checagem de UIPI lendo o nível de integridade do token do processo alvo antes de PostMessage, para não fingir sucesso quando o filtro do sistema descarta a mensagem — `src/windows_harness/delivery.py` · `_process_integrity_rid`
✓ Três transportes de entrada (pen via InjectSyntheticPointerInput, message via PostMessageW, foreground com SetForegroundWindow cloaked + SendInput) com contrato único e fallback quando SendInput é engolido — `src/windows_harness/inject.py` · `send_inputs`
✓ Carimbo de prova de ação sobre a captura de tela (retícula de clique, seta de scroll, linha de drag) devolvida em result["proof"], com diário JSONL append-only de provas — `src/windows_harness/annotation.py` · `annotate`
✓ Classificação de âncora de screenshot contra a geometria viva da janela (ok/moved/resized/offscreen) para evitar clique roteado errado com âncora velha — `src/windows_harness/capture.py` · `anchor_health`
✗ Escada de escape por UI Automation: dump da árvore, busca por tipo/nome/valor, elemento no ponto e ações via padrões (invoke/toggle/value), com verificação pós-escrita de SetValue — `src/windows_harness/controls.py` · `Accessibility.set_value`

### mobile-next/mobilecli — garimpar

- Código: 489 arquivos, 93 KB; linguagens: go 178 arq., swift 54 arq., h 21 arq., java 20 arq., sh 2 arq.; licença detectada: LICENSE: Functional Source License, Version 1.1, ALv2 Future License  (modelo: Functional Source License 1.1 (com transição para Apache-2.0 após 2 anos) — uso restrito a não-concorrência no período inicial; devicekit-ios tem LICENSE própria)
- Serve ao zylos: Serve como referência de como um agente de IA controla um celular de verdade: árvore de acessibilidade serializada, injeção de gestos, streaming de tela (MJPEG/AVC) e agente residente no aparelho com RPC. Os itens F29/35.12 (integração Android, compartilhamento) e 32.24 (árvore de acessibilidade com refs) ganham um modelo concreto de protocolo e de dispatcher JSON-RPC bidirecional. Não é Rust, então aproveita-se design/protocolo, não código direto.
- Já no plano: F29 (parcial), 32.12, 35.12, 38.2–38.4 (acesso remoto/papel do celular) — mas nenhum item cobre automação da árvore de UI do celular por agente; complementaria 32.24

✓ Daemon sobre socket unix com protocolo JSON-RPC, desligamento ocioso e cancelamento de requisições ao cair a conexão — `internal/daemon/server.go` · `Run`
✓ Servidor HTTP/WebSocket que despacha JSON-RPC e gerencia sessões de streaming de tela com expiração e limite de 128 sessões — `internal/server/server.go` · `SessionManager`
✓ Instalação do agente on-device no iOS com download verificado por checksum SHA-256 fixado e re-assinatura de IPA com provisioning profile — `internal/commands/agent.go` · `AgentInstallCommand`
✓ Injeção de código no processo iOS via mach_vm/mmap e chamada de métodos Objective-C (+[classe selector]) no alvo — `internal/devices/ios/machomap/runtime.go` · `CallClassMethod`
✓ Agente Android em Java com serialização da árvore de UI, injeção de gestos, captura de tela e servidor JSON-RPC no aparelho — `agents/android/java/UiTreeSerializer.java` · `UiTreeSerializer`
✓ CLI com comandos de agente (install/status/uninstall) que repassa ao daemon via runViaDaemon — `internal/cli/agent.go` · `agentInstallCmd`
✓ Handlers JSON-RPC por operação do dispositivo no agente iOS: tap, swipe, teclado, screenshot, VoiceOver, apps — `agents/ios/devicekit/DeviceKitTests/JSONRPC/Handlers/DumpUI.swift` · `DumpUI`

### mobile-next/mobilewright — garimpar

- Código: 293 arquivos, 37 KB; linguagens: ts 83 arq., mjs 3 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de snapshot de árvore de acessibilidade com refs estáveis (e1, e2...) persistidos entre comandos de sessão serve como referência concreta para o 34.24 (página como árvore de acessibilidade com refs @e1). As defesas do inspector (anti-DNS rebinding, exigência de JSON) também valem de exemplo para as rotas locais do gateway (F18/F26).
- Já no plano: 34.24 (árvore de acessibilidade com refs); parcialmente F27A/37.16 (servidor/cliente MCP); defesas de servidor local se encaixam em F26.1/F18.6

✓ CLI de agente que mantém sessão persistente com refs de elementos entre comandos, devolvendo snapshot da tela após cada ação — `packages/cli/src/cli.ts` · `withDevice`
✓ Comando snapshot imprime a tela como árvore compacta com refs e1, e2 e as regrava na sessão para uso em comandos seguintes — `packages/cli/src/cli.ts` · `renderSnapshot`
✓ Busca de elementos por estratégias declarativas (texto, papel semântico, test-id, rótulo, nth) construídas a partir das opções do CLI — `packages/cli/src/find-options.ts` · `buildStrategy`
✓ Servidor de inspeção local que se protege de DNS rebinding (só responde a hosts loopback) e exige JSON em todo POST para forçar preflight CORS — `packages/inspector/src/index.ts` · `rejectNonLoopbackHosts`
✓ Auto-start do servidor de dispositivos com polling de health check por WebSocket, drenagem de stdio e encerramento com SIGTERM/SIGKILL escalonado — `packages/driver-mobilecli/src/server.ts` · `startMobilecliServer`
✓ Verificação e instalação automática do agente no emulador/simulador, com cache por dispositivo e tolerância a saída não-zero do subprocesso — `packages/driver-mobilecli/src/agent.ts` · `ensureAgentInstalled`
✓ Abstração de app por bundle id com clearData que reseta permissões em simuladores — `packages/mobilewright-core/src/app.ts` · `clearData`
✗ Pacote MCP dedicado ao controle de dispositivos móveis para agentes (mobile-mcp) — `packages/mcp/index.js` · `MobilewrightDriver`

### browser-use/.github — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem só 3 arquivos: README.md, profile/README.md e um banner em PNG, sem nenhum arquivo de código — `profile/README.md` · `README`
✗ Nenhuma linguagem de programação detectada (bytes de código: nenhuma), confirmando que não há implementação — `README.md` · `README`
✗ Não há arquivo de licença no repositório — `README.md` · `README`

### browser-use/agent-sdk — descartar

- Código: 43 arquivos, 61 KB; linguagens: py 31 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 35.8 (compação em camadas), 14.6/23.9 (rastro visual), 28.1-28.6 (provedores), 27.9-27.12 (agentes externos), 32.6 (memória)

✓ Laço de agente em Python com tool calling nativo, histórico e limite de iterações — `bu_agent_sdk/agent/service.py` · `Agent`
✓ Compação automática do contexto por limite de tokens do modelo — `bu_agent_sdk/agent/compaction/service.py` · `CompactionService`
✓ Eventos de streaming tipados para a execução do agente — `bu_agent_sdk/agent/events.py` · `ToolCallEvent`
✓ Abstração de provedores LLM como Protocol com tool_choice — `bu_agent_sdk/llm/base.py` · `BaseChatModel`
✓ Observabilidade opcional via Laminar com decorators que viram no-op sem a dependência — `bu_agent_sdk/observability.py` · `observe`
✓ Serviço de custo e tokens com resumo de uso e preços — `bu_agent_sdk/tokens/service.py` · `TokenCost`
✓ Decoração de funções como ferramentas com injeção de dependência — `bu_agent_sdk/tools/decorator.py` · `Tool`
✓ Mensagens efêmeras destruídas para poupar contexto, com gravação opcional em disco — `bu_agent_sdk/agent/service.py` · `_destroy_ephemeral_messages`

### browser-use/awesome-projects — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém somente dois arquivos, nenhum de código — `.gitignore` · `.gitignore`
✗ Sem arquivos de código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### browser-use/awesome-prompts — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém apenas dois arquivos, ambos não-código (README e imagem PNG) — `README.md` · `(nenhum símbolo — sem código)`
✗ Nenhum arquivo com extensão de código em nenhuma linguagem (0 bytes de código) — `static/awesome-prompts.png` · `(nenhum símbolo — imagem)`
✗ Não há arquivo de licença no repositório — `README.md` · `(nenhum símbolo — sem código)`

### browser-use/browser-agent-template — descartar

- Código: 67 arquivos, 14 KB; linguagens: tsx 28 arq., ts 8 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extrai a URL de live view só da saída estruturada da ferramenta open_cloud_browser e valida o host exato (hostname === live.browser-use.com) para evitar spoof de domínio — `app/_components/agent-chat.tsx` · `extractLiveUrl`
✓ Validação de URL por comparação exata de hostname em vez de startsWith, com comentário explicando o ataque live.browser-use.com.evil.com — `app/_components/agent-chat.tsx` · `isLiveUrl`
✓ UI renderiza pedidos de aprovação de ferramenta como opções clicáveis (estado approval-requested/approval-responded) e envia requestId/optionId de volta ao agente — `app/_components/agent-message.tsx` · `InputRequestActions`
✓ Painel de visualização do navegador do agente é só um iframe do liveUrl com atributo sandbox allow-scripts allow-same-origin, sem interação — `app/_components/browser-panel.tsx` · `BrowserPanel`
✓ Canal do agente configura autenticação com vercelOidc e placeholderAuth, declarado explicitamente como placeholder que não permite requisições de navegador em produção — `agent/channels/eve.ts` · `eveChannel`
✓ Chat é wrapper fino sobre useEveAgent da SDK eve (estado submitted/streaming, agent.send), sem lógica de agente no repositório — `app/_components/agent-chat.tsx` · `AgentChat`

### browser-use/browser-use-examples — descartar

- Código: 119 arquivos, 12 KB; linguagens: tsx 38 arq., ts 21 arq., mjs 6 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Bot do Slack que valida assinatura e repassa tarefas ao SDK em nuvem do browser-use — `python/slack/app/main.py` · `SignatureVerifier`
✓ Serviço que cria tarefas de agente via API em nuvem e devolve link de compartilhamento no chat — `python/slack/app/service.py` · `SlackService`
✓ Comando do Discord que cria tarefa no browser-use e faz streaming de eventos (started/finished) editando a resposta — `typescript/discord/src/commands/run.ts` · `run`
✓ Cliente Discord que despacha interações para um registro de comandos — `typescript/discord/src/main.ts` · `Client`
✓ Configuração Drizzle com PostgreSQL para o exemplo de scrapper (esquema externo, trecho do schema.ts não incluído) — `typescript/scrapper/drizzle.config.ts` · `defineConfig`
✗ Rotas Next.js de scrape/lista/webhook apenas citadas na árvore, sem trecho de código no resumo — `typescript/scrapper/src/app/api/scrape/[id]/route.ts` · `route`
✗ Aplicação Next.js de chat com componentes de UI (ai-elements) que consome o SDK; trecho da rota de chat não incluído — `typescript/agent/src/app/api/chat/route.ts` · `route`

### browser-use/browser-use-pydantic — descartar

- Código: 23 arquivos, 97 KB; linguagens: py 8 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python e depende do ecossistema browser-harness/Pydantic AI. Como referência conceitual, o padrão de REPL persistente matável com resultados parciais em disco (Repl/checkpoint) e as guardas de entrega honesta (check_delivery) inspirariam itens de 30.x/34.2, mas o plano já cobre sandbox, execução de código e rastro.
- Já no plano: F17 (execução de código/sandbox), F30 (code mode), 34.2 (falha vira teste de regressão), 34.23 (sandbox persistente entre turnos); navegação por navegador não é objetivo do zylos

✓ Agente de navegador construído sobre Pydantic AI com loop de agente, entrega por ferramentas finish/finish_from_repl e dois modos (default/ultrafast) — `src/browser_use_pydantic/agent.py` · `build_agent`
✓ REPL Python persistente roda como subprocesso filho, matável em timeout, com saída de célula gravada em arquivo por célula — `src/browser_use_pydantic/agent.py` · `Repl`
✓ Checkpoint atômico em JSON que publica resultado parcial (partial.json) que sobrevive a timeout/queda do worker — `src/browser_use_pydantic/worker.py` · `checkpoint`
✓ Guardas de entrega: detecta resposta placeholder, arquivos citados inexistentes e resultado parcial com orçamento restante, forçando ModelRetry — `src/browser_use_pydantic/agent.py` · `check_delivery`
✓ Modo ultrafast implementa ações por árvore de acessibilidade do Chrome (bu.state(), bu.click(id)) com JS injetado de detecção de mudança de página — `src/browser_use_pydantic/ax.py` · `AxHelpers`
✓ Cliente da Browser Use Cloud: criação de browser remoto via API, live view, stop para encerrar faturamento e download paginado de arquivos — `src/browser_use_pydantic/api.py` · `Browser`
✓ Worker limita imagens por célula, redimensiona/valida com PIL antes de enviar ao provedor e intercepta Page.captureScreenshot — `src/browser_use_pydantic/worker.py` · `_add_image`
✓ Adapter de avaliação que executa tarefas isoladas com navegador dedicado, captura de evidências e eventos em jsonl — `eval/run.py` · `after_tool`

### browser-use/browser-worlds-tinker-rl — descartar

- Código: 14 arquivos, 89 KB; linguagens: py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python voltado a RL/fine-tuning do modelo Inkling num sandbox Daytona proprietário. No máximo, o padrão de recibo com hashes por geração ecoa o que o plano já tem em 35.1.
- Já no plano: não

✓ Loop de agente multi-turno que amostra turnos do modelo e executa chamadas da ferramenta browser_harness, controlando orçamento de tokens e terminações — `scripts/run_zenith_inkling_agent.py` · `run_agent_loop`
✓ Sanitiza o programa Python gerado pelo modelo removendo cercas de código e compilando para validar — `scripts/run_zenith_inkling_agent.py` · `clean_program`
✓ Executa rollouts paralelos em sandboxes Daytona com barreira de sincronização e soma recompensas determinísticas — `scripts/run_zenith_inkling_rollouts.py` · `execute_rollout`
✓ Protocolo interativo stdin/stdout JSON para o executor de sandbox atender pedidos de ferramenta por turno — `scripts/verify_zenith_daytona_sandbox.py` · `run_interactive_episode`
✓ Executa turnos de navegador enviando programa Python para o sandbox e coletando stdout, page_info e captura de tela como evidência — `scripts/verify_zenith_daytona_sandbox.py` · `execute_harness_turn`
✓ Experimento de overfitting com contrato declarado, LoRA, aprendizado por recompensa determinística e sem juiz LLM — `scripts/run_zenith_overfit_experiment.py` · `experiment_contract`
✓ Gravação de recibo de geração com hashes SHA-256 de prompt, resposta e argumentos da ferramenta — `scripts/run_zenith_inkling_rollouts.py` · `sample_program`
✓ Smoke test de um passo de RL no Terminal-Bench usando o cookbook tinker (Harbor) — `scripts/train_terminal_bench_smoke.py` · `main`

### browser-use/bubus — descartar

- Código: 34 arquivos, 153 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é uma biblioteca Python de barramento de eventos, e o zylos já tem rastro, fluxos e SOAR próprios em Rust. No máximo inspiração conceitual na árvore de eventos pai/filho, que o item 23.9 (rastro visual estilo LangSmith) já cobre melhor.
- Já no plano: 23.9 (rastro visual estilo LangSmith), 21.4 (fundir SOAR com Fluxos); não há fase de barramento de eventos e não falta uma

✓ Barramento de eventos assíncrono com fila FIFO, histórico de eventos e despacho serial com handlers paralelos opcionais — `bubus/service.py` · `EventBus`
✓ Subclasse de fila asyncio que encerra com limpeza, cancelando getters e putters pendentes com exceção dedicada — `bubus/service.py` · `CleanShutdownQueue`
✓ Lock reentrante entre tasks asyncio usando ContextVar para profundidade e posse do lock global — `bubus/service.py` · `ReentrantLock`
✓ Evento base pydantic genérico com timeout, id UUIDv7, pai do evento e resultados tipados por handler — `bubus/models.py` · `BaseEvent`
✓ Protocolos tipados para handlers sync/async como função, método ou classmethod, com contravariância de tipos de evento — `bubus/models.py` · `EventHandlerFunc`
✓ Semáforos de retry com escopo global/classe/instância e suporte a multiprocesso via semáforo nomeado em arquivos temporários — `bubus/helpers.py` · `_get_or_create_semaphore`
✓ Impressão em árvore do histórico de eventos com status, tempos e eventos filhos por handler — `bubus/logging.py` · `log_eventbus_tree`
✗ Testes incluem estresse com 20 mil eventos e teste de propriedade do barramento de eventos — `tests/test_stress_20k_events.py` · `test_stress_20k_events`

### browser-use/cc_compaction — descartar

- Código: 8 arquivos, 26 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada como código; as ideias (limpar resultados antigos de ferramentas, resumo como substituto do histórico) já são cobertas pelo plano em 37.6 (/compactar com foco) e 35.8 (contexto em 3 camadas: poda antes de compactar). No máximo servem como referência conceitual para o 37.6.
- Já no plano: 37.6, 35.8

✓ O repositório inteiro tem 8 arquivos e o único código é um arquivo de teste Python; não há módulo de implementação — `test_compaction.py` · `test_full_compaction_produces_summary`
✓ Compactação completa: envia a conversa com um prompt pedindo resumo e substitui o histórico pelo texto resumido — `test_compaction.py` · `compact_conversation`
✓ Micro-compactação por tempo: se o intervalo desde a última mensagem do assistente exceder 60 minutos, limpa resultados de ferramentas antigas mantendo as 2 mais recentes com um marcador — `test_compaction.py` · `time_based_mc`
✓ Lista fixa de ferramentas compactáveis (bash, file_read, grep, glob etc.) cujos resultados podem ser apagados — `test_compaction.py` · `COMPACTABLE_TOOLS`
✓ Teste que compara tokens de entrada com e sem a edição de API clear_thinking_20251015 para provar a redução — `test_compaction.py` · `test_api_thinking_clearing_reduces_tokens`
✓ Define um esquema de ferramenta bash e históricos com resultados grandes (3000 caracteres) para medir a diferença de tokens ao limpar — `test_compaction.py` · `BASH_TOOL`
✓ Testes exigem chave real da Anthropic via variável de ambiente e chamam a API de verdade, não são herméticos — `test_compaction.py` · `CLIENT`

### browser-use/chat-ui-example — descartar

- Código: 36 arquivos, 26 KB; linguagens: tsx 13 arq., ts 9 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F23 (cockpit sem casca) já cobre chat, rastro de passos e chamadas de ferramenta em Leptos; o plano não usa React/Next nem serviço de nuvem do browser-use

✓ Front-end React/Next que cria sessão remota no serviço browser-use e redireciona para a página da sessão — `src/app/page.tsx` · `createSession`
✓ Visualização do navegador do agente é um iframe apontando para o liveUrl do serviço de nuvem — `src/components/browser-panel.tsx` · `BrowserPanel`
✓ Extração da URL atual varrendo toolCalls do tipo 'browse' nas etapas da conversa — `src/components/browser-panel.tsx` · `extractCurrentUrl`
✓ Entrada de chat com auto-ajuste de altura, envio por Enter e botão de parar — `src/components/chat-input.tsx` · `ChatInput`
✓ Renderização da conversa como turnos com passos, chamadas de ferramenta e resposta final em Markdown — `src/components/chat-messages.tsx` · `ChatMessages`
✓ Passo de tarefa expansível com status (completed/error/in_progress) e pills de chamadas de ferramenta — `src/components/step-section.tsx` · `StepSection`
✓ Barra de configurações com seleção de modelo, perfil, workspace e país de proxy — `src/components/model-selector.tsx` · `SettingsBar`
✗ Streaming de eventos da sessão exposto como rota de API do Next que repassa o backend externo — `src/app/api/stream/[sessionId]/route.ts` · `route`

### browser-use/contact-use — descartar

- Código: 10 arquivos, 6 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor FastAPI que aceita pedidos de busca de contatos e cria tarefa de navegador assíncrona — `server.py` · `create_search`
✓ Executa um agente do browser-use com Browser e LLM (ChatOpenAI/ChatAnthropic) para achar contatos — `server.py` · `run_browser_search`
✓ Modelo Pydantic com campos de contato (email, telefone, LinkedIn etc.) — `server.py` · `ContactResult`
✓ Estado de consultas guardado só em dicionário em memória, sem persistência — `server.py` · `queries`
✓ Parsing do resultado do agente é só regex de e-mail sobre string — `server.py` · `email_match`
✓ Frontend servido como HTML estático pelo mesmo servidor — `server.py` · `serve_frontend`
✓ Navegador usa perfil local do usuário com headless=False — `server.py` · `user_data_dir`

### browser-use/evaluation-endpoint — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório contém apenas 4 arquivos, nenhum de código — `README.md` · `README`
✗ Workflow de CI para avaliação contínua (forward eval), mas sem código avaliado no repositório — `.github/workflows/forward-eval.yaml` · `forward-eval`
✗ Configuração do Dependabot, indicando ecossistema externo — `.github/dependabot.yml` · `dependabot`
✗ Sem arquivo de licença — `README.md` · `README`

### browser-use/eve — descartar

- Código: 24 arquivos, 17 KB; linguagens: ts 9 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que há de adjacente já cobre o essencial: 16.5 cofre por tenant para segredos fora do sandbox, 32.14 navegador com cookies no desktop, 34.6 operações de leitura em sites, 35.9 rotina por demonstração)

✓ Ferramenta que provisiona navegador na nuvem do browser-use, resolve a URL WebSocket via /json/version e entrega só o endpoint sem segredo ao sandbox — `src/tools/open-cloud-browser.ts` · `connectSnippet`
✓ Cliente do SDK oficial browser-use-sdk que cria navegador, faz polling de até 30s esperando o cdpUrl e encerra a instância com tolerância a 404 — `src/cloud.ts` · `createCloudBrowser`
✓ Skill que ensina o agente a navegar com Chrome DevTools Protocol cru via REPL do browser-harness-js, com regras de uma expressão por chamada e snippets de exemplo — `src/skill/index.ts` · `browserUseSkill`
✓ Sandbox preconfigurado que instala o driver browser-harness-js e o Bun via git clone e curl\|bash antes de cada uso — `src/sandbox/index.ts` · `browserUseSandbox`
✓ CLI de scaffolding que escreve arquivos de uma linha (import/reexport) num app eve, pulando existentes sem --force e checando dependência e chave no .env.local — `src/cli/scaffold.ts` · `scaffold`
✓ Ferramenta de teardown que lê o id do navegador gravado em arquivo no sandbox e chama o stop da nuvem para encerrar a cobrança — `src/tools/stop-cloud-browser.ts` · `stopCloudBrowser`
✓ Segurança mínima real: a chave BROWSER_USE_API_KEY nunca entra no sandbox; só a URL WS com escopo e o id são gravados lá — `src/cloud.ts` · `CDP_WS_PATH`
✗ Testes que garantem que cada snippet do skill é uma única expressão com saída não vazia antes de publicar — `test/skill-snippets.test.ts` · `SkillExample`

### browser-use/gemini-demo — descartar

- Código: 10 arquivos, 16 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python único que importa Agent/Browser/Tools/ChatGoogle do pacote browser_use e não implementa motor próprio — `main.py` · `apply_to_form`
✓ Formulário preenchido é uma vaga de emprego fixa no apply.appcast.io, com passos hardcoded no prompt da tarefa — `main.py` · `input_text`
✓ Injeta UI de botão/dropdown via page.evaluate com JavaScript inline, pura decoração da demo — `main.py` · `inject_start_button_and_wait`
✓ Ação de ferramenta personalizada só para upload de documento com UploadFileAction — `main.py` · `upload_document`
✓ Ação de esperar clique do usuário antes de continuar, com flag nonlocal — `main.py` · `wait_for_start_button`
✓ Navegador configurado com cross_origin_iframes=True e headless=False, opção pronta da biblioteca — `main.py` · `Browser`
✓ Empacotamento mínimo com uv/pyproject, sem pacote instalável nem API — `pyproject.toml` · `project`
✗ Projeto tem 10 arquivos/16 KB, sem testes, sem módulos além do main.py; dados do candidato estão em JSON de exemplo — `applicant_data.json` · `applicant_info`

### browser-use/go-harnessless — descartar

- Código: 11 arquivos, 48 KB; linguagens: go 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é Go, sem licença, e só passa comandos CDP brutos. As ideias (lock por aba, reciclagem de sessão CDP, buffer de eventos) são triviais e reimplementáveis; o zylos não tem hoje fase de automação de navegador em Go.
- Já no plano: não (navegador aparece só em 35.9, 32.14 e 34.24, que cobrem fluxo gravado, cookies importados e acessibilidade, não uma ponte CDP)

✓ Daemon que mantém conexão WebSocket persistente ao Chrome via CDP e atende clientes por socket Unix com pool de 4 workers — `daemon.go` · `NewDaemon`
✓ Bloqueio de leitura/escrita por aba, permitindo leituras concorrentes e escrita exclusiva por sessão — `tab_manager.go` · `TabManager`
✓ Recuperação automática de sessão CDP expirada reanexando ao primeiro target de página e repetindo a chamada — `daemon.go` · `handleCDP`
✓ API de alto nível amigável a LLM (navegar, clicar, digitar, screenshot, avaliar JS) como wrappers finos sobre CDP — `helpers.go` · `Helpers`
✓ Cliente que inicia o daemon automaticamente se o socket não responder, procurando o binário no PATH ou via HARNESSLESS_DAEMON — `client.go` · `EnsureDaemon`
✓ CLI com um subcomando por ação do navegador para uso por scripts e chamadas de ferramenta de LLM — `cmd/client/main.go` · `main`
✓ Classificação de métodos CDP somente leitura que tomam lock compartilhado em vez de exclusivo — `types.go` · `readOnlyMethods`
✗ Buffer circular de eventos CDP (máximo 500) drenado atomicamente pelo cliente — `daemon.go` · `DrainEvents`

### browser-use/life-recorder — descartar

- Código: 19 arquivos, 59 KB; linguagens: swift 7 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Swift/Python para captura contínua de áudio do iPhone e transcrição Whisper local, fora do escopo de agentes em Rust. Os padrões de durabilidade (receituário antes de apagar, dedup por id+checksum) já estão previstos no plano.
- Já no plano: 32.4 (ações idempotentes), 34.17 (upload retomável), 35.1 (recibos de execução)

✓ Receptor HTTP em Python stdlib com inbox SQLite (WAL, synchronous=FULL) que aceita chunks de áudio com checksum SHA-256 e só confirma após persistir — `receiver/receiver.py` · `Inbox`
✓ Aceitação idempotente: chunk_id repetido com conteúdo divergente gera conflito; inserção no banco e movimentação atômica do arquivo — `receiver/receiver.py` · `accept`
✓ Exportação atômica de transcrições em Markdown diário com marcadores por hora, seguida de limpeza dos áudios completos — `receiver/receiver.py` · `export`
✓ Limpeza de alucinações do Whisper (marcadores de direção de palco, repetições, ruídos) preservando fala real — `receiver/receiver.py` · `clean_transcript`
✓ Gravação AAC em chunks de 60 s com cópia do buffer do tap e journal JSON antes do arquivo, para recuperação após crash — `ios/LifeRecorder/ChunkWriter.swift` · `ChunkWriter`
✓ Recuperação de arquivos interrompidos: journals .recording.json são selados de novo via duração do AVURLAsset e áudio órfão é removido só depois do commit — `ios/LifeRecorder/Storage.swift` · `recoverInterruptedFiles`
✓ Upload em URLSession background com no máximo 2 tarefas simultâneas, retry exponencial e remoção local só após receituário durável verificado (id, sha256, durable) — `ios/LifeRecorder/UploadManager.swift` · `pump`
✓ Pinning de certificado TLS por SHA-256 configurado no pareamento, com token em Keychain — `ios/LifeRecorder/Storage.swift` · `ReceiverSettings`

### browser-use/media — descartar

- Código: 13 arquivos, 9 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI que analisa movimento entre frames (diferença média absoluta em tons de cinza) para detectar pausas em vídeo — `trim_pauses.py` · `frame_motion_score`
✓ Varre o vídeo frame a frame acumulando pontuações de movimento com OpenCV VideoCapture — `trim_pauses.py` · `analyze_motion`
✓ Detecta intervalos de baixo movimento acima de duração mínima e monta faixas de frames a manter — `trim_pauses.py` · `detect_pauses`
✓ Corta o vídeo via subprocesso do ffmpeg com filtro select entre faixas de frames — `trim_pauses.py` · `trim_video`
✓ Imprime estatísticas de movimento (média, percentis, histograma) para ajustar o limiar — `trim_pauses.py` · `print_motion_statistics`
✗ Resto do repositório é apenas banner, GIF, vídeos de demo e configuração de projeto (pyproject/uv.lock), sem código de produto — `browser-harness/banner-ink.svg` · `banner-ink`

### browser-use/nicehack69 — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum arquivo de código; árvore contém apenas templates de issue do GitHub, README e imagens estáticas — `.github/ISSUE_TEMPLATE/config.yml` · `config.yml`
✗ Template de submissão de hackathon, confirmando que o repo é material de evento, não software — `.github/ISSUE_TEMPLATE/hackathon-submission.yml` · `hackathon-submission`
✗ Template de perguntas do hackathon — `.github/ISSUE_TEMPLATE/hackathon-question.yml` · `hackathon-question`
✗ Banner estático do evento, sem lógica reaproveitável — `static/nicehack-banner.png` · `nicehack-banner`
✗ Imagem estática do evento — `static/nicehack-69.png` · `nicehack-69`
✗ README como único texto do repositório; nenhum símbolo de código para inspecionar — `README.md` · `README.md`

### browser-use/online-mind2web — descartar

- Código: 305 arquivos, 12 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (padrão de harness de benchmark remoto com retomada e concorrência limitada já é coberto pelo laço/avaliação do zylos, ex. F36 e evals de F22.6, sem nada novo a extrair)

✓ Cliente HTTP único que cria sessões, faz polling até status terminal e para a sessão na API v3 do Browser Use Cloud — `run.py` · `V3Client`
✓ Carrega as tarefas do benchmark direto do dataset HuggingFace osunlp/Online-Mind2Web — `run.py` · `load_tasks`
✓ Executa uma tarefa com até 3 retentativas e persiste o resultado em results/{task_id}/result.json — `run.py` · `run_task`
✓ Retomada por verificação de resultado salvo, reexecutando só resultados marcados como reprocessáveis — `run.py` · `_is_retriable`
✓ Execução em paralelo limitada por semáforo com contagem de progresso — `run.py` · `run_all`
✓ Nenhuma lógica de navegador/agente própria: o agente roda remotamente, o script só despacha a tarefa e coleta output, custo e contagem de passos — `run.py` · `poll_until_done`
✓ A maior parte do repositório (300 dos 305 arquivos) são dumps de resultado do benchmark, não código — `results/0059adc6b12a3822305deb68929b2de8/result.json` · `final_result_response`

### browser-use/open-duet — descartar

- Código: 78 arquivos, 57 KB; linguagens: ts 25 arq., tsx 5 arq., mjs 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F23 (cockpit), F31 (projetos com coordenador) e 35.5 já cobrem painel de coordenador, cartões de pedido ao humano e check-ins proativos

✓ Cria e migra tabelas SQLite (contexts, ideas, feedback, agent_jobs, card_attention) no D1 com colunas acrescidas via PRAGMA/ALTER de forma idempotente — `db/index.ts` · `runMaintenance`
✓ Cacheia manutenção do banco por processo e por minuto, retornando o handle do D1 direto nas demais requisições — `db/index.ts` · `ensureDatabase`
✓ Worker Cloudflare que roteia otimização de imagens e delega o resto ao app-router do vinext — `worker/index.ts` · `worker`
✓ Renderiza cartões de agente em Shadow DOM injetando cardHtml com ações data-radar-action (do/open) e remoção das ações change/no — `app/agency.tsx` · `AgentCard`
✓ Estado do radar tipado com ideias, laneCounts, jobs e métricas de decisão (medianas de tempo ativo/estimativa) — `app/agency.tsx` · `RadarState`
✓ Autenticação por cabeçalhos injetados (oai-authenticated-user-id/email) com redirecionamento e validação de return_to relativo — `app/chatgpt-auth.ts` · `getChatGPTUser`
✓ Atualização de cartão bloqueado guardada em SQL com version e EXISTS para não criar cartões nem reabrir decisões — `lib/blocked-card.ts` · `BLOCKED_CARD_UPDATE_SQL`
✓ Classifica cartões por tópico comparando categoria com id/label dos tópicos — `lib/card-cluster.ts` · `clusterForCard`

### browser-use/profile-use-releases — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório tem um único arquivo, README.md, com 0 KB de código — `README.md` · `(nenhum símbolo: não há código no repositório)`
✗ O resumo declara explicitamente que nenhum arquivo de código foi encontrado — `README.md` · `(nenhum símbolo)`

### browser-use/sdk — descartar

- Código: 522 arquivos, 31 KB; linguagens: py 98 arq., ts 36 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Praticamente nada: é um cliente REST de um serviço em nuvem, não um motor de agentes. A única ideia tangencial é o padrão de verificação HMAC de webhook com anti-replay, que o plano já cobre melhor nos itens 35.1 e 35.4.
- Já no plano: não

✓ SDK com clientes para três versões da API REST (v2/v3/v4), com recursos tipados de sessões, tarefas, browsers e billing — `browser-use-node/src/index.ts` · `BrowserUse`
✓ Cliente Node gerado a partir de esquemas OpenAPI com tipos reexportados dos componentes gerados — `browser-use-node/src/v4.ts` · `RunEventsResponse`
✓ Suporte a pagamentos x402 com consulta de carteira no núcleo compartilhado — `browser-use-node/src/v3.ts` · `getWalletBalance`
✓ Espelho do SDK em Python com a mesma estrutura de recursos e tipos gerados — `browser-use-python/src/browser_use_sdk/v4/client.py` · `client`
✓ Script que valida webhooks de produção contra fixtures de assinatura, incluindo anti-replay de timestamp — `scripts/check_webhook_example.py` · `verify_webhook`
✓ Script que confere drift entre a documentação e as assinaturas reais da biblioteca 1.0 — `scripts/check_oss_params.py` · `check_signature`
✗ Sem arquivo de licença no repositório, apesar de 522 arquivos — `README.md` · `BrowserUse`

### browser-use/stress-tests — descartar

- Código: 97 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada em código. No máximo, as páginas de desafio poderiam servir como fixtures de avaliação para um eventual navegador do agente (item 32.14/F19.G), mas o plano não tem fase para benchmark de navegação web.
- Já no plano: não

✓ O repositório é apenas um conjunto de páginas HTML de desafios de interação com formulários, sem código-fonte compilável — `challenges/react-hook-form.html` · `react-hook-form`
✓ Página de captcha baseada em canvas, caso de teste de interação difícil — `challenges/canvas-captcha.html` · `canvas-captcha`
✗ Contém tarefas de avaliação de agentes de navegador em JSON, versões v5 a v8 — `InteractionTasks_v8.json` · `InteractionTasks`
✗ Desafio de iframes aninhados em três níveis, útil para testar automação de navegação — `challenges/iframe-inception-level3.html` · `iframe-inception-level3`
✗ Formulário com Shadow DOM, outro caso de interação complexa — `challenges/shadow-dom-form.html` · `shadow-dom-form`
✗ Página de índice que lista os desafios — `challenges-index.html` · `challenges-index`
✗ O resumo não encontrou nenhum arquivo de código executável (bytes de código: nenhuma) — `README.md` · `README`

### browser-use/studio-pair — descartar

- Código: 21 arquivos, 53 KB; linguagens: rs 2 arq., py 2 arq., swift 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor Rust que roteia áudio via CoreAudio com validação de buffers e watchdog de travamento — `src/main.rs` · `Router`
✓ Interface nativa de barra de menu em Swift que controla pareamento, troca de lados e login — `app/App.swift` · `App`
✓ ObjC bridge compilado no build.rs ligando Foundation, CoreAudio e AudioToolbox — `build.rs` · `bridge.m`
✓ Externs para pareamento, journal e restauração de estado de áudio — `src/main.rs` · `sp_journal_begin`
✓ Gerenciador de instalação com lock de instância única via flock e backup do app anterior — `scripts/manage.py` · `quit_app`
✓ Declaração de tipos de áudio e callback de roteamento unsafe extern C — `src/main.rs` · `route`
✓ Recuperação de processo anterior antes de iniciar nova rota com solicitações por arquivo — `app/App.swift` · `restore`
✗ Script de verificação em hardware real com casos de crash (SIGKILL), expiração e modo contínuo — `scripts/hardware_check.py` · `hardware_check`

### browser-use/template-library — descartar

- Código: 91 arquivos, 25 KB; linguagens: py 24 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Template que cria caixa de entrada de e-mail temporária e injeta como ferramenta do agente de navegador — `agentmail/main.py` · `EmailTools`
✓ Usa CodeAgent e exporta a execução do agente como notebook — `all-openai-jobs/main.py` · `export_to_ipynb`
✓ Agente que preenche formulário de candidatura com ferramenta customizada de upload de arquivo — `job-application/main.py` · `upload_resume`
✓ Corre as mesmas tarefas em vários LLMs em paralelo com asyncio e ranqueia por tempo — `llm-arena/main.py` · `execute_task`
✓ Decorador que roda o agente em sandbox de nuvem com perfil de autenticação e proxy — `sandbox/main.py` · `sandbox`
✓ Agendador que redescobre scripts .py num diretório e os roda como subprocessos a cada N minutos — `scheduler/main.py` · `scheduler_loop`
✓ Extração estruturada de compras via esquema Pydantic ligado ao agente — `shopping/main.py` · `GroceryCart`
✗ Validação automática dos templates por script de CI — `.github/scripts/validate_templates.py` · `validate_templates`

### browser-use/usercontent-host — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém apenas dois arquivos, CNAME e index.html, sem nenhum diretório ou fonte — `CNAME` · `CNAME`
✗ Nenhum arquivo de código foi encontrado: bytes de código por linguagem = nenhuma e trechos dos arquivos centrais vazios — `index.html` · `index.html`
✗ Não há arquivo de licença no repositório — `CNAME` · `CNAME`
✗ Tamanho total do repositório é 0 KB, confirmando ausência de conteúdo programático — `index.html` · `index.html`
✗ O antigo rótulo 'perfil:browser-use' não se sustenta: não há mecanismo, função ou struct analisável no trecho — `index.html` · `index.html`

### browser-use/vc-use — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem só 3 arquivos e nenhuma linguagem de código detectada (0 bytes de código) — `README.md` · `(nenhum símbolo; o trecho não traz código)`
✗ O único conteúdo além de README é um prompt de sistema em texto, não um mecanismo executável — `system_prompt.md` · `(nenhum símbolo; arquivo de texto sem código)`
✗ Não há arquivo de licença no repositório — `.gitignore` · `(nenhum símbolo; o trecho não traz código)`
✗ Não há pacote, crate, módulo nem função importável — nada para integrar — `README.md` · `(nenhum símbolo; o trecho não traz código)`

### browser-use/vibetest-use — descartar

- Código: 13 arquivos, 22 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Lança N agentes browser_use em paralelo com semáforo e guarda resultados em dicionário em memória — `vibetest/agents.py` · `run_pool`
✓ Usa LLM (Gemini) para classificar bugs achados por severidade em alta/média/baixa — `vibetest/agents.py` · `summarize_bug_reports`
✓ Servidor MCP via FastMCP expõe duas ferramentas: iniciar teste e obter relatório — `vibetest/mcp_server.py` · `start`
✓ Ferramenta de consulta ao relatório lê estado global _test_results — `vibetest/mcp_server.py` · `results`
✓ Configura BrowserProfile com janelas pequenas lado a lado e desativa segurança do navegador — `vibetest/agents.py` · `BrowserProfile`
✓ Depende totalmente do browser_use e de ChatGoogle (Gemini) como LLM fixo — `vibetest/agents.py` · `ChatGoogle`
✓ Ponto de entrada do servidor MCP apenas roda o FastMCP — `vibetest/mcp_server.py` · `run`

### mobile-next/.github — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém apenas README.md, profile/README.md e profile/banner.png, com nenhum byte de código — `README.md` · `README.md`
✗ Não há arquivo de código em nenhuma linguagem, conforme a contagem de linguagens ('nenhuma') — `profile/README.md` · `profile/README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### mobile-next/appmeta — descartar

- Código: 56 arquivos, 49 KB; linguagens: go 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca em Go (não Rust) que extrai metadados de apps Android e iOS em JSON via CLI cobra — `cmd/appmeta/main.go` · `newRootCommand`
✓ Ponto de entrada único Parse que lê só o diretório central do zip e entradas necessárias, com limite de recursos — `appmeta.go` · `ParseContext`
✓ Parser de resources.arsc do Android que resolve referências de recursos a texto e arquivos — `arsc.go` · `parseResourceTable`
✓ Parser de AndroidManifest.xml binário que identifica atributos por resID e coleta permissões — `apk.go` · `parseAPK`
✓ Leitura do APK Signing Block v2/v3/v3.1 apenas para distinguir build de debug de release, sem verificar assinatura — `apksign.go` · `apkSigning`
✓ Decoder próprio do PNG CgBI da Apple (pngcrush -iphone) com unpremultiply e filtros de linha — `cgbi.go` · `decodeCgBI`
✓ Tratamento de entrada hostil: limite de entradas/tamanhos, recover de panic e leitura cancelável por contexto — `archive.go` · `readZipDirectory`

### mobile-next/devicekit-ios — descartar

- Código: 109 arquivos, 21 KB; linguagens: swift 54 arq., h 18 arq., sh 2 arq.; licença detectada: LICENSE: Functional Source License, Version 1.1, ALv2 Future License  (modelo: Functional Source License 1.1 (com ALv2 Future License) — restrições de uso concorrente nos primeiros anos; partes derivadas de Maestro (Apache-2.0) e WebDriverAgent (BSD))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor WebSocket/HTTP embutido que expõe JSON-RPC 2.0 em ws://127.0.0.1:12004/ws, POST /rpc, GET /mjpeg, /health e /shutdown — `DeviceKitTests/XCTestServer.swift` · `XCTestServer`
✓ Dispatch de métodos de automação (io_tap, io_swipe, dump_ui, screenshot, clipboard, launch/terminate de apps, VoiceOver) via handler registrado por método — `DeviceKitTests/JSONRPC/JSONRPCDispatcher.swift` · `JSONRPCDispatcher`
✓ Automatiza apps iOS usando headers privados do XCTest (XCUIApplication, XCAXClient_iOS, XCTRunnerDaemonSession) e proxy do daemon de testes — `DeviceKitTests/XCTest/RunnerDaemonProxy.swift` · `RunnerDaemonProxy`
✓ Streaming de tela como MJPEG, com produção de quadros e escalonamento de imagem — `DeviceKitTests/Streamer/MJPEG/MJPEGFrameProducer.swift` · `MJPEGFrameProducer`
✓ Consulta de apps ativos via interface de acessibilidade, retornando pid e bundleId (código derivado de Maestro/WebDriverAgent) — `DeviceKitTests/Categories/XCUIApplication+Helper.h` · `activeAppsInfo`
✓ Host app iOS que só inicia a captura de tela via ReplayKit broadcast para alimentar o stream — `DeviceKit/View/BroadcastStarterView.swift` · `BroadcastStarterView`
✓ Testes E2E em Playwright/TypeScript contra o runner no simulador, com coleta de cobertura Swift via llvm-cov — `scripts/test-coverage.sh` · `RUNNER_BUNDLE_ID`

### mobile-next/mobile-a2a — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore do repositório contém um único arquivo, README.md, sem nenhum código — `README.md` · `README.md`
✗ Resumo indica 1 arquivo, 0 KB e linguagens de código inexistentes — `README.md` · `nenhum arquivo de código encontrado`
✗ Não há arquivo de licença no repositório — `README.md` · `sem arquivo de licença`

### mobile-next/mobile-openrpc — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. São apenas especificações OpenRPC (documentos) de projetos terceiros, sem implementação, testes ou mecanismo que o plano já não cubra melhor (F27 MCP/F28 OpenAPI).
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (0 KB, linguagens: nenhuma); a árvore lista só .gitignore, README e arquivos openrpc.json/openrpc.md — `README.md` · `mobile-openrpc`
✓ Arquivo .md equivalente para o mobilefleet, também sem código — `mobilefleet/openrpc.md` · `mobilefleet`
✓ Definição OpenRPC em JSON para o mobilecli (especificação, não código) — `mobilecli/openrpc.json` · `openrpc`
✓ Definição OpenRPC em JSON para o mobilefleet (especificação, não código) — `mobilefleet/openrpc.json` · `openrpc`
✗ Documento Markdown descrevendo métodos OpenRPC do mobilecli, sem implementação — `mobilecli/openrpc.md` · `mobilecli`
✗ Sem arquivo de licença identificado no resumo — `.gitignore` · `gitignore`

### mobile-next/mobilewright-skill — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 2 arquivos, nenhum código em nenhuma linguagem — `README.md` · `-`
✓ Único conteúdo além do README é uma definição de skill em Markdown — `skills/mobilewright/SKILL.md` · `-`
✓ Nenhum arquivo de licença no repositório — `README.md` · `-`
✓ Tamanho total de 0 KB de código, sem funções, structs ou módulos para avaliar — `skills/mobilewright/SKILL.md` · `-`

### mobile-next/next-roadmap — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md, e nenhum código-fonte em nenhuma linguagem — `README.md` · `README.md`
✗ O resumo indica 'nenhum arquivo de código encontrado' nos trechos dos arquivos centrais — `README.md` · `nenhum arquivo de código encontrado`
✗ Bytes de código por linguagem figuram como 'nenhuma', confirmando ausência de implementação — `README.md` · `nenhuma`
✗ Não há arquivo de licença no repositório — `README.md` · `sem arquivo de licença`
✗ Tamanho total do repositório é 0 KB de código — `README.md` · `0 KB`

### mobile-next/priceyapp — descartar

- Código: 37 arquivos, 22 KB; linguagens: swift 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código reaproveitável (Swift/AppKit, não Rust). A única ideia tangencial — estimativa de custo por modelo consumindo tokens de cache — já é coberta pelas fases de gateway/preços (16.7, 35.2).
- Já no plano: 16.7 e 35.2 cobrem custo/contabilidade; 25.2 cobre eficiência de tokens

✓ Lê incrementalmente arquivos .jsonl de sessões do Claude Code com cache por offset de byte e por data de modificação do diretório — `Pricey/IncrementalJsonlReader.swift` · `IncrementalJsonlReader`
✓ Extrai usage (input_tokens, output_tokens, cache_creation_input_tokens, cache_read_input_tokens) e conta linhas adicionadas/removidas dos patches de ferramentas — `Pricey/IncrementalJsonlReader.swift` · `parseJsonLine`
✓ Tabela de preços por modelo com fallback dinâmico obtido do JSON público do litellm filtrando litellm_provider == anthropic — `Pricey/ModelPricingFetcher.swift` · `ModelPricingFetcher`
✓ Estrutura de preços do Claude com custo por token de entrada, saída, cache de criação e cache de leitura — `Pricey/ClaudePricing.swift` · `ClaudePricing`
✓ Acumulador de custo publicado via ObservableObject para a UI — `Pricey/CostTracker.swift` · `CostTracker`
✓ Calcula estatísticas agregadas de uso (tokens, prompts, tempo de espera, linhas) por intervalo de tempo — `Pricey/UsageCalculator.swift` · `UsageStat`
✓ Menu da barra de status mostra linhas alteradas, prompts, tokens, tempo 'vibed' e salário estimado — `Pricey/MenuBuilder.swift` · `MenuBuilder`
