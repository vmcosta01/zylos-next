# Catálogo — lote 087

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 9 · descartar 38 · indisponível 2 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [hmbown/codewhale](https://github.com/hmbown/codewhale) | analisar a fundo | Código Rust real e denso (servidor de app, protocolo tipado, ACP/MCP, aprovações, memória, skills) com mecanismos concretos reaproveitáveis que o plano só planeja, não cobre como implementado |
| 2 | [different-ai/openwork](https://github.com/different-ai/openwork) | garimpar | Produto real e maduro em TypeScript/Electron (não Rust), com mecanismos concretos de automação idempotente, MCP de controle de UI e abas de navegador por conversa que valem como referência de design, mas o código em si não é reaproveitável no zylos. |
| 3 | [dimillian/codexmonitor](https://github.com/dimillian/codexmonitor) | garimpar | Cliente de backend remoto em TCP com RPC de métodos, retry só de operações idempotentes e daemon separado são mecanismos reais e bem fatorados, mas o essencial (desktop Tauri, daemon, acesso remoto) já é coberto pelo plano |
| 4 | [eigent-ai/eigent](https://github.com/eigent-ai/eigent) | garimpar | Monorepo Python/TypeScript (Electron) com backend de agentes grande e real (3645 arquivos), mas os trechos verificáveis são só do frontend; mecanismos centrais (política de permissão, run_journal, subagentes remotos) existem na árvore sem trechos para confirmar símbolos, então vale uma passada direcionada, não análise a fundo. |
| 5 | [getpaseo/paseo](https://github.com/getpaseo/paseo) | garimpar | Código TypeScript/Electron real e maduro de daemon + clientes para controlar agentes de IA, útil como referência de mecanismos (pareamento, sync, deep links, terminal), mas todo em TS e quase tudo já coberto pelas fases do plano. |
| 6 | [ghostapp-ai/ghost](https://github.com/ghostapp-ai/ghost) | garimpar | App desktop Tauri local com RAG (sqlite-vec + FTS5), agente ReAct nativo via llama-cpp-2 e cliente/servidor MCP — código real e reaproveitável, mas dentro do escopo já coberto pelo plano. |
| 7 | [halofyai/halofy](https://github.com/halofyai/halofy) | garimpar | Kernel de memória em TypeScript com código real e denso (syscalls de memória, ACL por namespace, projeção de acesso, sidecar BM25/mem0), mas em outra linguagem e sob AGPL, servindo mais como referência de design do que código reaproveitável. |
| 8 | [hermes-labs-ai/lintlang](https://github.com/hermes-labs-ai/lintlang) | garimpar | Linter Python determinístico e bem construído para instruções/prompts de agentes (AGENTS.md, SKILL.md, descrições de ferramentas MCP extraídas por AST), com motor de preflight PF001-PF005, baseline por hash e saída SARIF — mecanismo concreto reaproveitável que o plano não cobre |
| 9 | [justrach/codegraff](https://github.com/justrach/codegraff) | garimpar | Harness de agentes completo e real em Zig (loop de agente, subagentes com worktree isolado, portão de aprovação, ACP/MCP, compaction, evals) que confirma e adianta ideias do F37/F36, embora o plano já cubra a maioria dos mecanismos. |
| 10 | [lirantal/repolyze](https://github.com/lirantal/repolyze) | garimpar | CLI TypeScript real e testada que mineria o histórico git para churn, hotspots de bugs/segurança e atribuição de trabalho a agentes de IA; sinal analítico único que o plano não cobre. |
| 11 | [denisidoro/navi](https://github.com/denisidoro/navi) | descartar | O navi é um browser de cheatsheets para terminal (fzf/skim + snippets de shell), sem agentes, gateway, MCP, RAG nem execução segura; nada do mecanismo central serve ao zylos. |
| 12 | [edunext/tvm](https://github.com/edunext/tvm) | descartar | Gerenciador de versões/plugins do Tutor (Open edX) em Python, domínio e utilidade totalmente alheios ao zylos. |
| 13 | [eleutherai/gpt-neox](https://github.com/eleutherai/gpt-neox) | descartar | Framework de pré-treino de LLMs em Python/CUDA (Megatron/DeepSpeed), sem relação com agentes, gateway, sandbox ou qualquer mecanismo do zylos. |
| 14 | [ermongroup/ddim](https://github.com/ermongroup/ddim) | descartar | Repositório de pesquisa em geração de imagens por difusão (PyTorch, DDIM), sem qualquer relação com agentes de IA, gateways de modelos, MCP, sandbox ou DevOps do zylos. |
| 15 | [esengine/deepseek-reasonix](https://github.com/esengine/deepseek-reasonix) | descartar | É um agente de código CLI competidor (tipo Claude Code) escrito em Go, não Rust; mecanismos úteis (bench e2e, servidor MCP stdio de exemplo) já são cobertos pelas fases F27 e F30/26.7 do plano zylos. |
| 16 | [esrbwt1/manifold](https://github.com/esrbwt1/manifold) | descartar | Projeto Python minúsculo (8 arquivos) que só envolve o Docker CLI via FastAPI: um daemon que roda/para contêineres e uma CLI que lê logs JSONL, com custo 'estimado' gerado por random.uniform — nada reaproveitável que o plano do zylos já não cubra de forma mais completa. |
| 17 | [ever-co/ever-gauzy](https://github.com/ever-co/ever-gauzy) | descartar | Monólito TypeScript/NestJS de ERP com agentes de IA acoplados a DOM, sob AGPL; nada do mecanismo é reaproveitável em Rust e o plano já cobre os equivalentes. |
| 18 | [fastai/fastai](https://github.com/fastai/fastai) | descartar | Biblioteca Python de treinamento de deep learning (visão/tabular/texto) sem qualquer mecanismo de agentes, gateway, MCP ou execução de código relevante ao zylos. |
| 19 | [fasterxml/jackson](https://github.com/fasterxml/jackson) | descartar | Não é o código do Jackson (não há parser/JSON): é o repositório meta da organização, só com documentos de CLA, governança e um script de automação de CLA em Actions — nada reaproveitável ao zylos. |
| 20 | [feiskyer/codex-settings](https://github.com/feiskyer/codex-settings) | descartar | Pacote de configurações e skills do Codex CLI (markdown, scripts Python/JS de imagem e plugin); sem código Rust nem mecanismo reaproveitável para o núcleo do zylos. |
| 21 | [google/ax](https://github.com/google/ax) | descartar | Servidor Go de orquestração de agentes sobre Kubernetes/'Agent Substrate' com CRDs, gRPC e runners em contêineres — arquitetura cluster-first incompatível com o zylos local-first em Rust e sem mecanismo reaproveitável que o plano não cubra. |
| 22 | [gpustack/gpustack](https://github.com/gpustack/gpustack) | descartar | Python servindo modelos LLM em GPUs com Docker/Kubernetes/Higress — infraestrutura pesada fora do escopo Rust do zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 23 | [halofyai/halofy-releases](https://github.com/halofyai/halofy-releases) | descartar | Não há nenhum código: só README.md e announcements.json, sem licença, sem função ou mecanismo aproveitável. |
| 24 | [hamishivi/tmax](https://github.com/hamishivi/tmax) | descartar | É um projeto de pesquisa Python (geração de datasets RL e avaliação terminal-bench com harbor/vLLM), sem código Rust nem infraestrutura de agentes reaproveitável ao zylos. |
| 25 | [hardenrun/aif](https://github.com/hardenrun/aif) | descartar | Não há nenhum código real: 8 arquivos de metadados e documentação (templates de issue, README, licença beta proprietária), zero bytes de código em nenhuma linguagem. |
| 26 | [hexgrad/misaki](https://github.com/hexgrad/misaki) | descartar | Biblioteca Python de conversão texto-fonema (G2P) para TTS multilíngue, sem relação com agentes de IA, gateway ou qualquer área do plano do zylos. |
| 27 | [hipcityreg/situation-monitor](https://github.com/hipcityreg/situation-monitor) | descartar | Dashboard SvelteKit de notícias/mercados para fins individuais, sem relação com agentes de IA/Rust e sem licença; nada reaproveitável ao plano do zylos. |
| 28 | [hipvlady/prizm](https://github.com/hipvlady/prizm) | descartar | Simulação acadêmica em Python de revogação de capacidades (MESI) para IAM de agentes; não é infraestrutura Rust reutilizável e o plano já cobre governança/isolamento/aprovação com mecanismos próprios. |
| 29 | [huggingface/diffusers](https://github.com/huggingface/diffusers) | descartar | Biblioteca Python de modelos de difusão (imagem/vídeo/áudio), sem mecanismo reaproveitável para os agentes Rust do zylos. |
| 30 | [huggingface/trl](https://github.com/huggingface/trl) | descartar | Código real em Python de treinamento/fine-tuning de modelos (SFT, GRPO, DPO) e scripts auxiliares do Hugging Face, sem mecanismo reaproveitável para o gateway/agentes Rust do zylos |
| 31 | [hwchase17/langchain](https://github.com/hwchase17/langchain) | descartar | Framework Python gigante e genérico; nenhum mecanismo reaproveitável em Rust que o plano do zylos ainda não cubra (perfis de capacidade, SSRF, tracing já têm equivalentes em F28, F26, F23.9). |
| 32 | [ikermoel/open-alternative-jev](https://github.com/ikermoel/open-alternative-jev) | descartar | Biblioteca Python de pesquisa (decisões tipadas via pontuação de próximos tokens) com benchmarks de MMLU/RACE; não é Rust, não é infra de agentes e não cobre nenhuma lacuna do plano. |
| 33 | [instantid/instantid](https://github.com/instantid/instantid) | descartar | Biblioteca Python de geração de imagens com identidade facial (SDXL + IP-Adapter + ControlNet); mecanismo de inferência de difusão sem relação com os agentes, gateway, sandbox ou RAG do zylos. |
| 34 | [jamessdevops/micracode](https://github.com/jamessdevops/micracode) | descartar | App TypeScript/Electron de código-generativo por prompt (tipo v0) sem Rust nem mecanismos que o plano zylos ainda não cubra; é concorrente de produto, não peça reaproveitável. |
| 35 | [janghyun1230/fastkvzip](https://github.com/janghyun1230/fastkvzip) | descartar | Pesquisa acadêmica em Python/CUDA sobre compressão de cache KV (gate por atenção), sem licença no topo e sem mecanismo reaproveitável em Rust para o zylos |
| 36 | [jaredpalmer/kev](https://github.com/jaredpalmer/kev) | descartar | É um projeto de pesquisa de fine-tuning de modelos de decisão (LoRA + ponta de logits sobre base Qwen) em Python/PyTorch/Modal, sem relação com agentes de IA, gateway, ferramentas ou execução segura que o zylos precisa. |
| 37 | [jerryjliu/docjev](https://github.com/jerryjliu/docjev) | descartar | Biblioteca Python de classificação/segmentação de documentos PDF/DOCX com benchmark próprio; código real e bem-feito, mas domínio (OCR/decisão sobre documentos) não é infraestrutura de agentes nem mecanismo reaproveitável que o plano do zylos não cubra. |
| 38 | [jina-ai/finetuner](https://github.com/jina-ai/finetuner) | descartar | SDK Python cliente de um serviço de fine-tuning em nuvem (Jina AI Cloud), sem relação com agentes de IA em Rust nem mecanismo reaproveitável pelo zylos. |
| 39 | [kabanya/pomodoist](https://github.com/kabanya/pomodoist) | descartar | App de pomodoro/tarefas em Dart/Flutter com backend Supabase; não há nenhum mecanismo de agentes de IA, gateway, sandbox ou MCP no código. |
| 40 | [khoj-ai/pipali](https://github.com/khoj-ai/pipali) | descartar | Assistente pessoal completo em TypeScript/Bun (frontend React, servidor Bun, Tauri, PGlite) — produto concorrente, sem mecanismo em Rust reaproveitável que o plano não cubra. |
| 41 | [killop/anything_about_game](https://github.com/killop/anything_about_game) | descartar | Repositório sem nenhum código: 13 arquivos, apenas documentação (.md, drawio, config) e imagens, zero bytes de código em qualquer linguagem. |
| 42 | [kushneryk/join.cloud](https://github.com/kushneryk/join.cloud) | descartar | Relé TypeScript de salas de mensagens entre agentes (MCP+A2A+HTTP) já coberto pelo plano do zylos, sem mecanismo novo e reaproveitável |
| 43 | [kyegomez/tree-of-thoughts](https://github.com/kyegomez/tree-of-thoughts) | descartar | Python pequeno e dependente do framework swarms, com padrões frágeis (eval em string_to_dict), sem mecanismo reaproveitável que o plano já não cubra com plano/conselheiro. |
| 44 | [lanl/morph](https://github.com/lanl/morph) | descartar | Pesquisa científica em PyTorch (foundation model de PDEs para física de fluidos), Python sem relação com agentes de IA/infra Rust do zylos. |
| 45 | [layabox/layaair](https://github.com/layabox/layaair) | descartar | Motor de jogos 2D/3D em TypeScript (renderização WebGL/WebGPU, física, adaptadores de minigames), sem qualquer mecanismo de agentes de IA, gateway de modelos ou orquestração aproveitável pelo zylos. |
| 46 | [lyhue1991/torchkeras](https://github.com/lyhue1991/torchkeras) | descartar | Biblioteca Python de treinamento PyTorch estilo Keras (notebooks, modelos tabulares, callbacks), sem qualquer relação com agentes de IA, gateway, sandbox ou infraestrutura Rust do zylos. |
| 47 | [majdyz/openclaw-claude-proxy](https://github.com/majdyz/openclaw-claude-proxy) | descartar | Proxy em Node.js de arquivo único que emula a API /v1/messages via `claude -p` com ponte de tool_use; mecanismo concreto mas já coberto pelos itens 27.9/27.13/28.4 do plano, e não é Rust. |
| 48 | [manasdutta04/layr](https://github.com/manasdutta04/layr) | descartar | Extensão VS Code em TypeScript que gera planos de projeto em Markdown via LLM (Groq/Gemini/Ollama); nada de infraestrutura Rust, agentes executáveis, sandbox, MCP ou gateway que o zylos ainda não cubra. |
| 49 | [group/opensandbox](https://github.com/group/opensandbox) | indisponível | repositório inexistente ou privado |
| 50 | [machines/smolvm](https://github.com/machines/smolvm) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### hmbown/codewhale — analisar a fundo

- Código: 4821 arquivos, 858 KB; linguagens: rs 1531 arq., ts 438 arq., tsx 97 arq., mjs 75 arq., py 59 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência real para o F27 (ACP/MCP já implementados e testados), para o F18/F26 (catálogo de capacidades, envelope de eventos com seq e replay por Last-Event-ID) e para o 34.4/35.4 (idempotência por operation_key e envelope assinado Ed25519 com chaves fixadas). O padrão de git/arquivos/snapshots por thread também dialoga com F31 (worktrees por conversa).
- Já no plano: Parcialmente: F27 (27.15-27.28 ACP/MCP), F15 (aprovações), F22 (memória), 35.4 (assinatura Ed25519), 34.4; não cobre o catálogo de capacidades versionado nem a idempotência durável por operation_key no gateway

✓ Servidor HTTP/stdio de runtime com catálogo de capacidades versionado anunciado por GET /v1/runtime/info (degradação graciosa para clientes antigos) — `crates/app-server-protocol/src/runtime.rs` · `RuntimeCapabilities`
✓ Cliente de fatos na nuvem que busca envelope assinado Ed25519 com chaves fixadas, cache em disco reverificado a cada carga e kill switch por env — `crates/cloud-facts/src/lib.rs` · `verify_envelope`
✓ Servidor ACP integrado com testes de conformidade e de jornada do protocolo — `crates/app-server/src/acp_server.rs` · `acp_server`
✓ Idempotência durável por operation_key em criação de thread e turnos, com lookup de turno aceito por chave — `crates/app-server-protocol/src/runtime.rs` · `turn_operation_idempotency`
✓ Fleet de membros com operações duráveis por (store, thread, operation_key) e replay de eventos — `crates/app-server-protocol/src/runtime.rs` · `thread_fleet_member_durable_operations_v1`
✓ CLI de conta/nuvem com Work durável, dispatch com consentimento explícito de compute e retry seguro por message_id/operation_key — `crates/account-cli/src/lib.rs` · `CloudCommand`
✓ Trabalho com escopo por thread: git, arquivos, snapshots e terminais confinados ao workspace do thread — `crates/app-server-protocol/src/runtime.rs` · `thread_scoped_git_writes`
✗ Protocolo JSON-RPC do app-server com testes de contrato fixados (snapshots pinados de mensagens Initialize/JSONRPC) — `crates/app-server-protocol/tests/pinned/InitializeResponse.json` · `contract.rs`

### different-ai/openwork — garimpar

- Código: 9008 arquivos, 76 KB; linguagens: ts 3514 arq., tsx 1199 arq., mjs 345 arq., sh 54 arq., swift 44 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de design, não de código: o contrato de engine de automação (admissão idempotente, recibo, eventos ordenados com idempotência) alimenta os itens 32.4 e 35.1; o MCP de controle de UI e o modelo de abas por conversa alimentam 32.13/32.14 e F27; o controle fino de ferramentas por equipe/pessoa no CLI informa F16.7. Nada copiável diretamente, pois é todo TypeScript/Electron.
- Já no plano: 32.4, 35.1, 32.13, 32.14, F27 (27.1-27.6, 37.16), F16.7, F21, 35.5

✓ Motor de automações com contrato de engine declarando admissão idempotente, recibo de reanexação persistente e validador de eventos com sequência estrita e chave de idempotência — `packages/automations/src/engine.ts` · `createAutomationEngineEventSequenceValidator`
✓ Servidor MCP que expõe contexto semântico e controle de UI do app desktop via bridge HTTP local com descoberta por arquivo e token Bearer — `packages/openwork-ui-mcp/index.mjs` · `discoverBridge`
✓ Registro puro de abas de navegador por conversa: abas de fundo continuam rodando com emulação de viewport/foco via CDP — `packages/browser-tabs/index.mjs` · `createBrowserTabRegistry`
✓ Utilitário de caminhos e ambiente com tratamento cuidadoso do Windows (caminhos verbatim, UNC, nomes de env case-insensitive) e rejeição de caracteres de controle no raiz de config — `packages/paths/index.mjs` · `normalizeWorkspaceRootPath`
✓ CLI de organização com tenancy: membros, equipes, conectores com allow/block/ask por ferramenta, limites de gasto e orçamento por agente — `packages/cli/src/main.ts` · `COMMANDS`
✓ Lógica de calendário compartilhada sem UI, com reconciliação de blocos de automação a partir de execuções e agendamentos — `packages/calendar/src/index.ts` · `CalendarEvent`
✗ Script de teste de nó que valida o runtime do devcontainer — `.devcontainer/node-runtime.test.mjs` · `node-runtime.test.mjs`

### dimillian/codexmonitor — garimpar

- Código: 860 arquivos, 74 KB; linguagens: ts 295 arq., tsx 121 arq., rs 93 arq., mjs 6 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do remote_backend (RPC por método com lista explícita de operações seguras para retry após desconexão) serve de referência para o acesso remoto do celular (32.12/F29), inclusive como fallback semântico ao iroh. A separação app/daemon com encerramento limpo e a lista de comandos de worktree/git do desktop ilustram detalhes que o F19 e o F20 podem reaproveitar como referência de UX e robustez. Não há motor de agentes nem gateway aqui: é um cliente do Codex.
- Já no plano: F19 (app desktop), F20 (daemon/serviço e encerramento limpo, 18.7), 32.12 (acesso remoto P2P), 37.21 (link deeplike); o retry seletivo de operações idempotentes dialoga com 32.4

✓ Cliente de backend remoto com chamadas RPC por método, mapa de pendentes com id incremental e timeouts de envio (15 s) e de resposta (300 s) — `src-tauri/src/remote_backend/mod.rs` · `call_remote`
✓ Após desconexão, só reexecuta métodos marcados como seguros (leitura/listagem); métodos como send_user_message e start_thread não têm retry automático — `src-tauri/src/remote_backend/mod.rs` · `can_retry_after_disconnect`
✓ Autenticação do transporte remoto por token enviada como chamada 'auth' logo após conectar (transporte TCP) — `src-tauri/src/remote_backend/mod.rs` · `ensure_remote_backend`
✓ Comandos de thread (iniciar, retomar, inscrever em eventos ao vivo, fork, compactar) desviados para o backend remoto quando o modo é Remote — `src-tauri/src/codex/mod.rs` · `thread_live_subscribe`
✓ Camada de git com macro que tenta a via remota primeiro e cai no núcleo local; cobre stage/commit/push/pull/fetch/sync e operações de PR do GitHub — `src-tauri/src/git/mod.rs` · `commit_git`
✓ Encerramento controlado do app: ao pedir saída, impede o exit, marca limpeza em andamento e só então para o daemon gerenciado, com opção de manter o daemon rodando — `src-tauri/src/lib.rs` · `stop_managed_daemons_for_exit`
✓ Sessões por workspace criadas como processo filho do servidor de aplicativo, com sink de eventos próprio — `src-tauri/src/codex/mod.rs` · `spawn_workspace_session`
✓ Frontend React/TS com ajustes móveis reais (zoom por gesto, altura do visual viewport, foco do compositor) para iOS/Android no Tauri — `src/main.tsx` · `disableMobileZoomGestures`

### eigent-ai/eigent — garimpar

- Código: 3645 arquivos, 27 KB; linguagens: py 577 arq., ts 467 arq., tsx 380 arq., js 18 arq., mjs 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco diretamente reaproveitável: é Python/TypeScript, não Rust, e quase tudo (gatilhos, subagentes, política de permissão, app desktop) já é coberto pelo plano. Vale garimpar apenas padrões de design: política de permissão declarativa (backend/app/permission_policy/engine.py), journal de execução com orçamento de contexto (backend/app/run_journal/) e o gate de inbox durável antes de aceitar comandos remotos.
- Já no plano: F14/F15 (permissões e aprovação), F19 (app desktop), F20/F21 e 34.12 (daemon, SOAR, gatilhos webhook/cron), 27.26 e 37.13 (subagentes), F22 (memória), 27.28/F27 (MCP)

✓ Sistema de gatilhos com tipos schedule, webhook e slack, limites de execução por hora/dia e auto-desativação após falhas consecutivas — `src/types/index.ts` · `Trigger`
✓ Motivos de pulo de execução tipados como código estruturado (ex.: resource_cap, memory_pressure, apply_conflict) — `src/types/index.ts` · `SkipReasonCode`
✓ Ponte de controle remoto no desktop só anuncia o dispositivo depois que o comando recebido persiste numa inbox durável local — `src/App.tsx` · `useRemoteControlBridge`
✓ Modo local faz auto-login sem provedor de nuvem via rota própria do backend — `src/routers/index.tsx` · `proxyFetchPost`
✓ Camada host abstrai desktop/web/CLI/extensão de navegador por trás de um provider React — `src/host/index.ts` · `createHost`
✓ Replay de projeto a partir do histórico gravado, com âncora de frescor para detectar estado desatualizado — `src/lib/index.ts` · `replayProject`
✓ Distinção entre desktop e web no cliente para escolher router e canal de conexão — `src/client/index.ts` · `isDesktop`
✓ Envio de log de tarefa para o servidor a partir do cliente desktop com token de autenticação — `src/lib/index.ts` · `uploadLog`

### getpaseo/paseo — garimpar

- Código: 8458 arquivos, 219 KB; linguagens: ts 2912 arq., tsx 940 arq., kt 289 arq., h 203 arq., mjs 110 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de desenho para F19/F20/F23: pareamento de cliente ao daemon (QR/credencial local), coleções sincronizadas com cursor e overlay otimista, deep links zylos:// já previstos no 37.21, e isolamento por worktree do 37.13/32.10. Como é todo em TypeScript/Expo, serve de inspiração de protocolo e UX, não de código reaproveitável em Rust.
- Já no plano: F19, F20, F23, 25.3/F29 (32.12, 35.12), 32.10, 37.13, 37.21

✓ CLI completa com comandos de daemon, agentes, agendamento, permissões e pareamento via QR, com manifest de comandos carregados sob demanda — `packages/cli/src/cli.ts` · `COMMAND_MANIFEST`
✓ Cliente do daemon com reconexão configurável, criptografia ponta a ponta opcional (e2ee) e espera longa por turnos de minutos — `packages/client/src/index.ts` · `PaseoClientConfig`
✓ Estado sincronizado tipado com coleções/fluxos, cursor de sincronização, overlay otimista e persistência — `packages/client/src/index.ts` · `SyncStore`
✓ Criação de agente com chave de idempotência, agente em segundo plano oculto das listas e permanecendo endereçável por id — `packages/client/src/index.ts` · `PaseoAgentCreateOptions`
✓ Desktop Electron com deep links de agente (esquema paseo://), segunda instância entregando navegação ao renderizador após bootstrap completo — `packages/desktop/src/main.ts` · `AgentNavigationInbox`
✓ Isolamento por worktree do git no desenvolvimento: userData separado por instância do Electron para rodar janelas lado a lado — `packages/desktop/src/main.ts` · `devWorktreeName`
✓ Desktop embute e gerencia o daemon como processo próprio, com credencial local gerida e parada do daemon ao sair — `packages/desktop/src/main.ts` · `registerDaemonManager`
✓ App móvel Expo que limpa rascunhos órfãos de abas de workspace e tem watchdog de inicialização — `packages/app/index.ts` · `sweepOrphanedWorkspaceDrafts`

### ghostapp-ai/ghost — garimpar

- Código: 249 arquivos, 148 KB; linguagens: rs 37 arq., tsx 15 arq., ts 10 arq., sh 3 arq., kt 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências úteis para a F17/F19 (desktop Tauri com lógica em Rust nativo, capabilities por plataforma desktop/mobile), para a F22 (padrões de FTS5+sqlite-vec, sanitize de MATCH, watcher de reindexação incremental, sanitização e transações em lote) e para a F27 (cliente MCP embutido e eventos AG-UI em desktop). O tool calling por gramática GBNF é uma alternativa interessante para modelos locais sem tool calling nativo (item 28.4).
- Já no plano: F22 (22.1-22.3), F27 (27.16, 27.19, agui_api), F28 (28.4), F19 (desktop Tauri)

✓ Busca híbrida que combina FTS5 com vetor via extensão sqlite-vec carregada dinamicamente, com detecção de falha e desabilitação graciosa — `src-tauri/src/db/mod.rs` · `register_vec_extension`
✓ Memória de conversação persistente em SQLite com índice FTS5 (tokenize porter unicode61) e triggers de sincronização para busca no histórico — `src-tauri/src/agent/memory.rs` · `initialize_memory_schema`
✓ Agente ReAct local com tool calling por gramática GBNF (formato Hermes 2 Pro) via llama-cpp-2, sem servidor externo, com seleção de modelo por RAM/VRAM — `src-tauri/src/agent/mod.rs` · `AgentTool`
✓ Camada de segurança que classifica risco de cada chamada de ferramenta antes de executar — `src-tauri/src/agent/mod.rs` · `ExecutedToolCall`
✓ Motor de chat com cadeia de fallback Native (llama.cpp) → Ollama, com detecção de GPU em runtime e progresso de download do modelo do HuggingFace — `src-tauri/src/chat/mod.rs` · `ChatEngine`
✓ Streaming de eventos do agente pelo protocolo AG-UI via event bus, emitido ao frontend do Tauri — `src-tauri/src/lib.rs` · `AgUiEventBus`
✓ Cliente MCP com gerenciador de conexões e listagem de ferramentas no estado da aplicação — `src-tauri/src/lib.rs` · `McpClientManager`
✓ Watcher de arquivos que reindexa arquivos alterados e remove documentos apagados do índice — `src-tauri/src/lib.rs` · `start_watcher`
✓ Sanitização de consulta FTS5 contra operadores/injeção de sintaxe do MATCH — `src-tauri/src/db/mod.rs` · `sanitize_fts5_query`
✓ Transações BEGIN IMMEDIATE com rollback automático para inserções em lote no índice — `src-tauri/src/db/mod.rs` · `with_transaction`

### halofyai/halofy — garimpar

- Código: 543 arquivos, 177 KB; linguagens: ts 195 arq., js 41 arq., mjs 9 arq., sh 3 arq., py 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (com LICENSE-APACHE-2.0 parcial em módulos de integração/MCP))
- Serve ao zylos: Referência de design para a F22 (syscalls de memória, drivers de retrieval plugáveis com kit de conformidade, sidecar BM25 fora de processo) e para a F16 (ACL por namespace/subárvore com fail-closed e invalidação por versão). O dedupe idempotente por request-id em chamadas custosas também serve ao laço de ferramentas. Não há código Rust a portar diretamente.
- Já no plano: F22 (22.1-22.8), F16 (16.1-16.9), parcialmente 35.6/35.7; dedupe idempotente guarda relação com 32.4

✓ Kernel de memória exporta syscalls tipadas (ler, buscar, escrever, montar contexto) como API pública do barrel — `kernel/src/index.ts` · `memAssemble`
✓ CLI de gerência de chaves com keygen/revoke/list, primeira chave no boot vazio, escopo por subárvore de namespace — `kernel/src/cli.ts` · `requireSubtree`
✓ Serviço de projeção de acesso resolve autorização por dependências server-side, com fail-closed e invalidação por versão/hash — `kernel/src/access-projection/index.ts` · `resolveProjection`
✓ Sidecar de recuperação fora de processo com contrato POST /plan, ranking BM25 determinístico sem chaves e modo mem0 opcional — `kernel/sidecar/mem0/server.py` · `rank_fallback`
✓ Dedupe idempotente por request-id em /plan (event + cache LRU) para não re-executar gasto de LLM em retry — `kernel/sidecar/mem0/server.py` · `run_plan_deduped`
✓ Apagamento compliance (forget) com certificado assinado e escopo por ator/entidade/namespace/memória — `kernel/src/cli.ts` · `erasure`
✓ Driver plugável de retrieval com kit de conformidade hermética (fixture + teste por driver) — `kernel/src/cli.ts` · `DriverRegistry`
✓ Frontmatter e links de saída de notas são extraídos com limites de bytes e sanitização de caminhos antes do envio — `kernel/integrations/halomem-sync/main.js` · `parsePairing`

### hermes-labs-ai/lintlang — garimpar

- Código: 212 arquivos, 133 KB; linguagens: py 33 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias de lint de instruções/skills do zylos (ZYLOS.md, SKILL.md, descrições de ferramentas MCP) e o motor de preflight com regras determinísticas (PF001-PF005) poderiam virar um verificador de qualidade de skills e instruções no laço de assimilação de skills (F33/34.8/37.12). Os padrões de baseline por fingerprint servem também para portão diferencial (34.4). É Python, não Rust, então seria referência de mecanismo, não dependência direta.
- Já no plano: não (o mais próximo são 34.4, 34.8 e 37.12, que não cobrem lint de qualidade de instruções/prompts)

✓ CLI de varredura com veredito PASS/REVIEW/FAIL, descoberta automática de arquivos de instrução de agentes (AGENTS.md, CLAUDE.md, SKILL.md, agent.yaml) e formatos terminal/markdown/json/sarif/gitlab — `src/lintlang/cli.py` · `_cmd_scan`
✓ Extrator que usa o AST do Python para achar prompts embutidos (sinais como 'you are', marcadores ReAct), thresholds não calibrados e ferramentas MCP declaradas como literais (name/description/inputSchema) — `src/lintlang/extractors.py` · `PythonPromptExtractor`
✓ Baseline determinístico de achados por caminho relativo e fingerprint SHA-256, com validação estrita de esquema, contagens e publicação atômica sem sobrescrever — `src/lintlang/baseline.py` · `create_baseline`
✓ Autofix conservador que reescreve apenas uma instrução de verbosidade conhecida sob cabeçalho '# Instructions', checando symlink, hardlink, inode e modo do arquivo antes de escrever atomicamente — `src/lintlang/autofix.py` · `prepare_fix`
✓ Geração idempotente de workflow do GitHub Actions que escaneia as instruções e sobe SARIF para code scanning, com ordem determinística de alvos — `src/lintlang/github_init.py` · `run_init`
✓ Scanner principal que varre arquivos e diretórios e produz ScanResult com achados estruturais H1-H7 e veredito computado por compute_verdict — `src/lintlang/scanner.py` · `scan_directory`
✓ Interface pública expõe preflight_text, apply_correction, scan_config e score_text (HERM), indicando pipeline completo de análise e correção de prompts — `src/lintlang/__init__.py` · `preflight_text`
✗ Motor de preflight provider-neutral com regras PF001-PF005 (frames de busca de validação, causalidade pressuposta, referência de contexto não resolvida, contexto exigido faltante, conflito de instruções) com códigos de saída por status — `src/lintlang/preflight/engine.py` · `run_preflight_rule`

### justrach/codegraff — garimpar

- Código: 2857 arquivos, 135 KB; linguagens: zig 1088 arq., py 362 arq., sh 76 arq., ts 16 arq., mjs 7 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Serve de referência concreta para os itens de paridade com o Claude Code (F37): checkpoint por turn com autocommit em worktree, máquina de estados de /goal com epoch, orçamento compartilhado de chamadas e detecção de turno travado. Também valida o desenho do F30/F27 (MCP, ACP, subagentes) e oferece a suíte de evals/benchmarks que o item 26.7 pede. É Zig, não Rust, então nada entra como dependência — só como desenho e fixtures de teste.
- Já no plano: F37 (37.1, 37.4, 37.5, 37.8, 37.13), F30 (30.x), F27 (27A/27C), F32/F34 (34.11, 34.18), F26.7 e F36 (harness2); itens novos poderiam virar F39

✓ Struct Agent centraliza histórico, provider, MCP registry, subagentes em pool de threads com provider próprio, portão de aprovação compartilhado e worktree git isolado por subagente (agent_cwd) — `src/agent.zig` · `Agent`
✓ Objetivo permanente (/goal) com máquina de estados real (active/paused/blocked/complete) e epoch que invalida checklist de objetivos substituídos, persistindo entre resumes — `src/agent.zig` · `Goal`
✓ Cache delta de conversa sobre WebSocket do Responses API (envia só messages[codex_sent_upto..] com previous_response_id), invalidado por compaction/edição de histórico — `src/agent.zig` · `codex_chain_rewrites`
✓ CLI de atualização autônoma com checagem SemVer, recusa de downgrade, verificação SHA256SUMS e troca atômica do binário, incluindo caminho específico para Windows — `src/cli.zig` · `updateBetaCommand`
✓ Laço agêntico com orçamento de chamadas compartilhado entre raiz/filhos/juízes, teto por turno, dedupe de chamadas de ferramenta e detector de lote repetido que encerra o turno — `src/main.zig` · `run_budget_mod`
✓ Guarda embutida que bloqueia comando bash que lê arquivo-fonte concreto e redireciona para a ferramenta de código estrutural (codedb), com cache tri-estado — `src/main.zig` · `g_codedb_guard`
✓ Suite de avaliação autocontida que materializa sandbox por tarefa, roda múltiplos harnesses (graff/claude/codex/opencode), mede tokens, RSS, latência e custo e escreve JSONL — `graff-evals/run.py` · `parse_answer_and_usage`
✓ Benchmark de 30 chamadas de shell contra modelo falso medindo mediana e p90 do tempo entre tool_call e tool_result, com isolamento de workspace por run — `bench/shell/run.py` · `one_run`

### lirantal/repolyze — garimpar

- Código: 84 arquivos, 41 KB; linguagens: ts 13 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As heurísticas de atribuição de commits a agentes (trailers Co-authored-by, e-mails de bot, padrões de ferramentas) e os cálculos de churn/hotspots de segurança poderiam alimentar o 'zylos cuida dos próprios PRs' (F37) e métricas de qualidade do laço do agente. É pequeno e autocontido, fácil de portar para Rust.
- Já no plano: não

✓ Roda uma bateria de coletas git em paralelo (churn, hotspots de bugs, firefighting, curto-prazo de contribuidores, hotspots de segurança e de ferramentas de IA) e monta um relatório versionado — `src/analyze/index.ts` · `analyzeRepository`
✓ Classifica commits como escritos por agente de IA via trailers Co-authored-by, e-mails noreply de apps do GitHub (slug[bot]) e linha 'Made-with: Cursor', com conjunto de padrões versionado — `src/analyze/aiToolingPatterns.ts` · `classifyAiToolingCommit`
✓ Detecta hotspots de segurança em três níveis (GHSA/CVE/CWE, prefixos de commit de correção, palavras de classe de vulnerabilidade) com passe extra consciente do corpo para merges de fork — `src/analyze/collect.ts` · `collectSecurityHotspots`
✓ Mede arquivos em churn alto cruzando com commits de correção de bug e gera insights de sobreposição e concentração de bus factor — `src/analyze/insights.ts` · `buildInsights`
✓ Wrapper de git com erros tipados e desativação de pager para execução via execFile — `src/lib/git.ts` · `runGit`
✓ Relatório estruturado com contagem de commits por identidade de agente rastreada (Claude, Cursor, Windsurf, bots do GitHub) — `src/analyze/types.ts` · `AnalysisReport`
✓ CLI com saída --json e --markdown otimizada para consumo por LLM — `src/cli/parseArgs.ts` · `parseCliArgv`

### denisidoro/navi — descartar

- Código: 119 arquivos, 24 KB; linguagens: rs 51 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que lista snippets de shell de arquivos .cheat via finder externo (fzf ou skim) e executa ou imprime o snippet escolhido — `src/commands/core/mod.rs` · `init`
✓ Integração com finder externo spawna o binário fzf/skim como processo filho, com checagem de versão mínima e passagem de stdin — `src/finder/mod.rs` · `check_fzf_version`
✓ Configuração única que mescla CLI (clap), env e YAML, decidindo fonte de dados (arquivos, tldr, cheat.sh) e estilo do finder — `src/config/mod.rs` · `Config`
✓ Parser de interpolação de variáveis <nome> em snippets e tratamento de quebras de linha — `src/deser/mod.rs` · `VAR_REGEX`
✓ Clientes que buscam cheatsheets de serviços externos tldr e cheat.sh como fontes alternativas — `src/commands/core/mod.rs` · `get_fetcher`
✓ Parser de cheatsheets do sistema de arquivos e comando de gestão de repositórios git de cheats — `src/commands/repo/add.rs` · `repo`
✓ Execução do snippet escolhido via shell, com opção --print para não executar — `src/config/cli.rs` · `ClapConfig`
✗ Plugin de shell para integrar o navi como widget em bash/zsh/fish/nu/PowerShell — `shell/navi.plugin.zsh` · `navi.plugin.zsh`

### edunext/tvm — descartar

- Código: 113 arquivos, 27 KB; linguagens: py 42 arq., js 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em click com grupo de comandos tvm e shell completion para versões — `tvm/cli.py` · `TutorVersionType`
✓ Instala versões do Tutor clonando/baixando de tags do GitHub do overhangio/tutor — `tvm/cli.py` · `VERSIONS_URL`
✓ Gera script switcher que despacha para o binário tutor da versão ativa — `tvm/templates/tutor_switcher.py` · `TUTOR_SWITCHER_TEMPLATE`
✓ Cria script de ativação estilo virtualenv que manipula PATH e TUTOR_ROOT — `tvm/templates/tvm_activate.py` · `TVM_ACTIVATE_SCRIPT`
✓ Repositórios concretos git para version_manager e environment_manager — `tvm/settings.py` · `VersionManagerGitRepository`
✓ Casos de uso de instalação/remoção de plugins por delegação ao repositório — `tvm/environment_manager/application/plugin_installer.py` · `PluginInstaller`
✓ Estado ativo guardado em ~/.tvm/current_bin.json com symlink em /usr/local/bin/tutor — `tvm/cli.py` · `setup_tvm`
✓ Empacotamento setuptools com entry point tvm = tvm.cli:main — `setup.py` · `load_requirements`

### eleutherai/gpt-neox — descartar

- Código: 342 arquivos, 42 KB; linguagens: py 92 arq., sh 7 arq., cpp 5 arq., h 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Lançador de treino que apenas converte argumentos em chamada do DeepSpeed — `deepy.py` · `main`
✓ Roteadores MoE (Sinkhorn e TopK token-choice) para treino distribuído de modelos — `megatron/model/router.py` · `SinkhornRouter`
✓ Script de treino que delega ao pretrain do Megatron com NeoXArgs — `train.py` · `pretrain`
✓ Geração de texto (uncondicional, arquivo, interativo) sobre o modelo treinado — `generate.py` · `generate_samples_interactive`
✓ Avaliação com lm-evaluation-harness e logging em wandb/comet — `eval.py` · `run_eval_harness`
✓ Download e pré-processamento de datasets de treino com tokenizadores — `prepare_data.py` · `prepare_dataset`
✓ Gerador de documentação dos argumentos a partir de dataclasses — `configs/gen_docs.py` · `get_docs`
✗ Fusão de kernels CUDA (softmax, RoPE, cross-entropy) para GPU — `megatron/fused_kernels/scaled_masked_softmax_cuda.cu` · `scaled_masked_softmax_cuda`

### ermongroup/ddim — descartar

- Código: 22 arquivos, 37 KB; linguagens: py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de treino/amostragem com argparse que despacha para um runner de difusão, nada de agentes — `main.py` · `parse_args_and_config`
✓ Runner central de treino/teste/amostragem de modelos de difusão — `runners/diffusion.py` · `Diffusion`
✓ Definição do modelo de difusão — `models/diffusion.py` · `diffusion`
✓ Datasets de imagens (CelebA com download do Google Drive) para treino — `datasets/celeba.py` · `CelebA`
✓ Dataset FFHQ lido de LMDB — `datasets/ffhq.py` · `FFHQ`
✓ Utilitário de download de arquivos (código herdado do torchvision) — `datasets/utils.py` · `download_file_from_google_drive`
✓ Fábrica simples de otimizadores Adam/RMSProp/SGD — `functions/__init__.py` · `get_optimizer`
✓ Média móvel exponencial de pesos do modelo — `models/ema.py` · `ema`

### esengine/deepseek-reasonix — descartar

- Código: 10895 arquivos, 111 KB; linguagens: go 3082 arq., py 571 arq., ts 543 arq., tsx 462 arq., mjs 226 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Go, um produto concorrente (harness de agente de código), e os mecanismos que valem (bench e2e com custo/tokens, servidor MCP stdio, atualização delta) já têm equivalente nas fases F27, F30 e 26.7 do plano.
- Já no plano: F27 (27A/27.2 MCP), F30 (30.10 benchmark de code mode), 26.7 (refazer benchmarks), F37 (paridade com Claude Code)

✓ CLI de agente de código em Go com boot assembly que monta controller, ferramentas, skills, hooks, servidores MCP e provedores — `internal/assembly/boot/runtime.go` · `BuildRuntime`
✓ Harness de benchmark e2e que roda tarefas contra provedor real e mede tokens, custo, taxa de acerto de cache e passos — `cmd/e2ebench/main.go` · `runMetrics`
✓ Tarefas e2e com marcadores de memória semeados que provam ponto de uso da memória na trajetória — `cmd/e2ebench/main.go` · `MemoryMarkers`
✓ Implementação de exemplo de servidor MCP stdio via JSON-RPC 2.0 linha a linha com tools, prompts e recursos — `cmd/reasonix-plugin-example/main.go` · `toolDef`
✓ Host de desktop (Studio) que roda kernel em loopback com credencial efêmera gerada por processo e handshake pelo pipe do pai — `cmd/reasonix-studio-host/main.go` · `launchCredential`
✓ Ferramenta de atualização delta que divide release em chunks e simula replay da atualização antes do cliente — `cmd/studio-delta/main.go` · `delta.Build`
✓ Métricas de delegação a subagentes incluem evidência do escopo do pai e caminhos descobertos pelo filho — `cmd/e2ebench/main.go` · `ParentScopeHints`
✗ Suíte de tarefas e2e com verificação por script e taxonomia de falha (resolved, wrong_patch) — `benchmarks/e2e/tasks/context-pressure-forced/task.toml` · `verify.sh`

### esrbwt1/manifold — descartar

- Código: 8 arquivos, 10 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada. É um wrapper trivial de Docker em Python com custo simulado; o zylos já tem sandbox (F17), daemon real (F20), rastro com evidências (F14) e auditoria muito além disso.
- Já no plano: F17 (executores/sandbox), F20 (daemon real), F14 (livro de evidências), F21 (SOAR)

✓ Daemon FastAPI que sobe contêineres Docker com rótulo de gerenciamento e prefixo de nome — `manifold/daemon.py` · `run_service`
✓ Captura de logs do contêiner em thread separada gravando JSONL com flush imediato — `manifold/daemon.py` · `log_container_output`
✓ Custo por linha de log é simulado com random.uniform(0.0001, 0.0005), não medido de verdade — `manifold/daemon.py` · `estimated_cost_usd`
✓ Para e remove o contêiner procurando pelo nome com prefixo manifold- — `manifold/daemon.py` · `get_container_by_name`
✓ CLI em Typer que checa se o daemon responde em /docs antes de agir — `manifold/cli.py` · `is_daemon_running`
✓ Comando de logs segue o arquivo JSONL somando o campo de custo estimado — `manifold/cli.py` · `logs`
✓ Lista apenas contêineres com o rótulo managed-by=manifold — `manifold/daemon.py` · `list_services`
✗ Sem arquivo de licença e sem testes; Python, não Rust — `README.md` · `README`

### ever-co/ever-gauzy — descartar

- Código: 22382 arquivos, 49 KB; linguagens: ts 13025 arq., js 80 arq., mjs 65 arq., tsx 59 arq., cjs 53 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP e OIDC como pacotes próprios de autenticação — `packages/auth/src/index.ts` · `social-auth.module`
✓ Catálogo enorme de modelos de domínio incluindo agentes de IA, webhooks e outbox de eventos — `packages/contracts/src/index.ts` · `ai-agents.model`
✓ Helpers de migração multi-dialeto (SQLite/MySQL/Postgres) com probes idempotentes — `packages/core/src/index.ts` · `addColumnIfMissing`
✓ Fila transacional serializada para fonte de dados embarcada — `packages/core/src/index.ts` · `serializeEmbeddedTransactions`
✓ Registro de 'settlers' para decisões de aprovação sobre registros de terceiros — `packages/core/src/index.ts` · `registerRequestApprovalSettler`
✓ Fila persistente de eventos de teclado/mouse no desktop Electron — `packages/desktop-activity/src/index.ts` · `persistent-queue`
✓ Gerenciador de janelas do app desktop — `packages/desktop-core/src/index.ts` · `window.manager`
✗ Deploy do servidor MCP via Docker/K8s com workflows dedicados — `.deploy/mcp/Dockerfile` · `entrypoint.prod.sh`

### fastai/fastai — descartar

- Código: 258 arquivos, 85 KB; linguagens: py 76 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Sistema de callbacks do laço de treino com eventos nomeados e exceções de cancelamento por fase — `fastai/callback/core.py` · `Callback`
✓ DataLoader transformado que aplica pipelines de transformação por evento (after_item/before_batch/after_batch) — `fastai/data/core.py` · `TfmdDL`
✓ Pré-processamento tabular com categorização e preenchimento de faltantes sobre DataFrame — `fastai/tabular/core.py` · `Categorify`
✓ Tokenização paralela em processos com regras de pré/pós-processamento de texto — `fastai/text/core.py` · `parallel_tokenize`
✓ Pipeline de visão com abertura de imagem, conversão a tensor e escalonamento de pontos/bboxes — `fastai/vision/core.py` · `PointScaler`
✓ Construção de modelos de linguagem com encoder RNN e decoder linear amarrado — `fastai/text/models/core.py` · `get_language_model`
✓ Fonte Python gerada a partir de notebooks (AUTOGENERATED), não infraestrutura de agentes — `fastai/data/core.py` · `show_batch`

### fasterxml/jackson — descartar

- Código: 24 arquivos, 11 KB; linguagens: cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script único de automação: função exportada que varre PRs abertos com rótulo 'cla-needed', decide entre 'request'/'remind'/'wait'/'done' e comenta via API do GitHub — `.github/scripts/cla-nudge.cjs` · `claNudge`
✓ Lógica de pulo de PRs já resolvidos/fechados/travados por rótulos cla-needed/cla-received — `.github/scripts/cla-nudge.cjs` · `skipReason`
✓ Detecção heurística por regex de pedidos manuais de CLA feitos por mantenedores em comentários e reviews — `.github/scripts/cla-nudge.cjs` · `maintainerAsked`
✓ Padrões de reconhecimento de pedido de assinatura de CLA em texto de comentário (inglês) — `.github/scripts/cla-nudge.cjs` · `requestPatterns`
✓ Identificação de comentários 'próprios' do bot (github-actions[bot]) por marcadores <!-- cla-nudge:request --> e <!-- cla-nudge:reminder --> — `.github/scripts/cla-nudge.cjs` · `isOurs`
✓ Workflow que roda essa automação em CI (e testes dela em workflow separado); o resto da árvore é só documentação (CLA em PDF/MD, guias de contribuição, auditoria de segurança de 2022) — `.github/workflows/cla-nudge.yml` · `cla-nudge`

### feiskyer/codex-settings — descartar

- Código: 74 arquivos, 71 KB; linguagens: py 6 arq., sh 5 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor local do companion de brainstorming em Node implementa WebSocket RFC 6455 na mão (encode/decode de frames) com autenticação por chave de sessão comparada em tempo constante e cabeçalhos de segurança — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ A autorização aceita a chave via query ?key= ou cookie e usa crypto.timingSafeEqual, com defesa contra DNS rebinding e verificação de Origin do WebSocket — `skills/brainstorming/scripts/server.cjs` · `isAuthorized`
✓ Skill de imagem OpenAI gera/edita imagens via API do OpenAI, com download limitado a 50 MB, timeout e validação de extensão de saída — `skills/gpt-image-skill/gpt_image.py` · `generate_image`
✓ Skill de imagem MiniMax chama a API de geração de imagem por região (global/china), valida contagem por metadados e baixa imagens com limite de tamanho — `skills/minimax-image-skill/minimax_image.py` · `request_generation`
✓ Skill Gemini via Nanobanana gera/edita imagens com referências (até 14), controle de thinking e salvamento de texto/metadados — `skills/nanobanana-skill/nanobanana.py` · `run`
✓ Script de teste instala o plugin em CODEX_HOME isolado e compara byte a byte os arquivos de skill instalados contra a árvore staged — `scripts/test-plugin-install.sh` · `cleanup`
✓ Script atualizador de plugins congelando o conjunto instalado antes do refresh de marketplaces Git, pulando plugins desabilitados e marketplaces locais, com dry-run — `scripts/update-codex-plugins.sh` · `load_json`
✗ Demais skills (github-review-pr, deep-research, grill-me etc.) são só SKILL.md + yaml de agente, ou seja, prompts/documentação, não código executável de runtime — `skills/github-review-pr/SKILL.md` · `SKILL.md`

### google/ax — descartar

- Código: 233 arquivos, 125 KB; linguagens: go 74 arq., sh 17 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: todo o valor depende de Kubernetes, gRPC/protobuf e do Substrate da Google, enquanto o zylos roda local com executores próprios (F17). A ideia de gateway com regras de egress por hostname já é coberta pelo zylos-egress (F14.3) e a validação de hostnames negados poderia inspirar o checker, mas nada de código aproveitável.
- Já no plano: F14.3 (egress checker) cobre filtragem de rede; F17 cobre execução sandbox; F27 cobre gateway de modelos — nada do mecanismo de orquestração em cluster do ax está no plano e não interessa

✓ CLI que aplica manifestos YAML de Task/Workspace/Gateway/Model via RPCs gRPC tipados, no estilo kubectl — `cmd/ax/main.go` · `applyDocument`
✓ API gRPC de servidor com CRUD de tasks imutáveis, validação e travas exclusivas por recurso — `internal/server/server.go` · `CreateTask`
✓ Validação de regras de egress de gateway rejeitando wildcard, IP e localhost como hostnames — `internal/apivalidation/gateway.go` · `ValidateCustom_GatewaySpec_Egress`
✓ Servidor de metadata dentro do contêiner da task com endpoints /healthz, /readyz e /metadata em loopback, e guest gRPC só quando spec.debug — `internal/metadata/server.go` · `NewServer`
✓ Runner que é o entrypoint de todo contêiner de task, esperando push de Task/Workspace do servidor ou lendo YAML de arquivos/env — `cmd/ax-runner/main.go` · `main`
✓ Cliente de controle do 'Agent Substrate' com opções de TLS, token e endpoint gRPC — `internal/substrate/client.go` · `NewClientWithOptions`
✓ Store PostgreSQL com schema SQL versionado para tasks, workspaces e gateways — `internal/store/postgres/store.go` · `Open`
✓ CLI com comandos suspend/resume de task com checkpoint e promote entre clusters — `cmd/ax/main.go` · `runSuspend`

### gpustack/gpustack — descartar

- Código: 2533 arquivos, 123 KB; linguagens: py 557 arq., sh 24 arq., ps1 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos (start, reload-config, migrate, images, reset-admin-password) via argparse — `gpustack/main.py` · `main`
✓ Reconciliador que mantém o gateway do operador inscrito em clusters com workers READY, com retry por heartbeat e lock de asyncio — `gpustack/gpu_instances/gateway.py` · `OperatorSubscriptionReconciler`
✓ Servidor FastAPI com ciclo de vida, middlewares de CORS/uso, tracing Tempo e carregamento de plugins por entry points — `gpustack/server/app.py` · `create_app`
✓ Servidor distribuído com eleição de líder, controladores (Model, Worker, Cluster), migrations Alembic e sub-processos monitorados — `gpustack/server/server.py` · `Server`
✓ Adaptador que expõe subprocess.Popen como handle semelhante a multiprocessing.Process, com bomba de log por threads — `gpustack/server/server.py` · `_ExternalSubprocess`
✓ Detecção de GPUs via gpustack_runtime, com expansão de dispositivos MIG e dicas de topologia — `gpustack/detectors/runtime/runtime.py` · `Runtime`
✓ Proxy WebSocket federado com registro de peers e túneles por sessão — `gpustack/websocket_proxy/main.py` · `MessageServerHandler`
✓ Camada de fontes com fetch http(s), limites de tamanho, anti-SSRF (recusa link-local) e merge com precedência — `gpustack/server/sources/core.py` · `reject_a_forbidden_address`

### halofyai/halofy-releases — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório contém apenas 2 arquivos, nenhum código em nenhuma linguagem (0 bytes de código) — `README.md` · `(nenhum símbolo de código existe no repositório)`
✗ Segundo arquivo é apenas um JSON de anúncios, sem lógica executável — `announcements.json` · `(nenhum símbolo de código existe no repositório)`
✗ Sem arquivo de licença declarado no repositório — `README.md` · `(nenhum símbolo de código existe no repositório)`

### hamishivi/tmax — descartar

- Código: 36957 arquivos, 87 KB; linguagens: py 338 arq., sh 242 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente bash minimalista (mini-SWE-agent) que roda no framework Harbor chamando LiteLLM diretamente, com retries e limite de custo — `Vanillux2Agent/agent.py` · `Vanillux2Agent`
✓ Loop de execução persistente que grava trajectory.json, timing.json e usage.json ao fim de cada execução — `Vanillux2Agent/agent.py` · `_execute_bash`
✓ Persistência de estado do shell entre comandos via cd/env salvos em /tmp/.vanillux2 — `Vanillux2Agent/agent.py` · `_wrap_command`
✓ Suíte de comparação de datasets com módulos de dificuldade, mistura de comandos, composição, diversidade, realismo e verificador — `rl_data/comparison/cli.py` · `module_difficulty`
✓ Eval de descontaminação por sobreposição de n-gramas entre datasets e benchmarks — `rl_data/decontamination/cli.py` · `scan_doc`
✓ Servidor MCP de clima fictício apenas para testar ferramenta MCP genérica em treino — `training/open-instruct/open_instruct/environments/tools/servers/weather_mcp_server/server.py` · `get_current_weather`
✓ Script de avaliação que sobe servidor vLLM em GPUs e roda harbor run contra datasets terminal-bench — `beaker_configs/launch_eval.sh` · `launch_eval`
✗ Massa de artefatos de avaliação (36957 arquivos, maioria JSONs de resultado em evaluation_assets), não biblioteca reutilizável — `evaluation_assets/v1.0/daytona/Qwen3.5-2B/terminal-bench-2-0/bn-fit-modify__7BkEsK7/result.json` · `result.json`

### hardenrun/aif — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.txt: AIF BETA LICENSE AGREEMENT ========================== (modelo: AIF BETA LICENSE AGREEMENT (proprietária, beta, não open-source))
- Serve ao zylos: nada
- Já no plano: não

✓ Licença proprietária personalizada de beta, não uma licença open-source aprovada (MIT/Apache), o que impede reaproveitamento no zylos — `LICENSE.txt` · `AIF BETA LICENSE AGREEMENT`
✓ Sem arquivos de código central: a seção de trechos retorna 'nenhum arquivo de código encontrado' — `NOTICE` · `NOTICE`
✗ Repositório com 8 arquivos, todos de metadados/documentação; nenhuma linguagem de programação detectada (0 bytes de código) — `README.md` · `README`
✗ Apenas templates de issue do GitHub, sem nenhum código de funcionalidade — `.github/ISSUE_TEMPLATE/bug_report.yml` · `bug_report`
✗ Não há Cargo.toml, crate Rust, nem qualquer fonte (.rs) na árvore, apesar do zylos ser projeto Rust — `SUPPORT.md` · `SUPPORT`

### hexgrad/misaki — descartar

- Código: 67 arquivos, 73 KB; linguagens: py 44 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Conversor japonês-romaji com tabela de mapeamento kana-fonema e tagger fugashi — `misaki/cutlet.py` · `Cutlet`
✓ G2P inglês com léxico ouro/prata (US/GB), estresse e vocabulários fonéticos — `misaki/en.py` · `Lexicon`
✓ Fallback via espeak-ng para fonemização com mapa de substituição E2M — `misaki/espeak.py` · `EspeakFallback`
✓ G2P japonês via pyopenjtalk com acentos moraicos e pitch — `misaki/ja.py` · `JAG2P`
✓ Conversão de números em kana/kanji/romaji até 9 dígitos — `misaki/num2kana.py` · `Convert`
✓ Token de texto com fonemes e timestamps opcionais usado por todas as línguas — `misaki/token.py` · `MToken`
✓ G2P coreano encapsulando o pacote g2pk — `misaki/ko.py` · `KOG2P`

### hipcityreg/situation-monitor — descartar

- Código: 111 arquivos, 10 KB; linguagens: ts 46 arq., svelte 34 arq., js 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Camada de serviços com cache, circuit breaker e deduplicação de requisições para APIs externas — `src/lib/services/index.ts` · `ServiceRegistry`
✓ Cliente de serviços com opções de requisição e status de saúde — `src/lib/services/client.ts` · `ServiceClient`
✓ Motor de análise de correlação entre fontes de notícias com sinais de momentum — `src/lib/analysis/index.ts` · `analyzeCorrelations`
✓ Armazenamento de monitores personalizados do usuário com contagem de correspondências de palavras-chave — `src/lib/stores/index.ts` · `hasMatches`
✓ Configuração de ~25 painéis de dashboard (mercados, cripto, notícias, mapa de conflitos, Polymarket) — `src/lib/config/index.ts` · `PANELS`
✓ APIs de dados públicos: notícias, preços de cripto, contratos governamentais, indicadores do Fed — `src/lib/api/index.ts` · `fetchAllMarkets`
✓ Código exclusivamente em TypeScript/Svelte (46 arquivos ts, 34 svelte), nenhum arquivo Rust na árvore — `src/lib/types/index.ts` · `NewsItem`
✗ Projeto sem arquivo de licença e implantado na Vercel — `vercel.json` · `PanelConfig`

### hipvlady/prizm — descartar

- Código: 116 arquivos, 59 KB; linguagens: py 36 arq., tsx 2 arq., js 1 arq., ts 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é um simulador de pesquisa em Python sobre propagação de revogação de credenciais, não um componente executável de produção. No máximo, as métricas (janela de staleness, latência de revogação, ações não autorizadas por profundidade de delegação) podem inspirar itens de avaliação do laço de governança (F14), mas o mecanismo em si não se aplica ao runtime Rust do zylos.
- Já no plano: F14 (governança no laço do agente, 14.1-14.10), F16 (identidade e isolamento, 16.1-16.8) e 35.4 (assinatura/anti-replay) já cobrem revogação, delegação e evidência de autorização com mecanismos próprios

✓ Runtime do agente como Policy Enforcement Point que valida ações contra estratégia de revogação e cache local de capacidades — `agent-revoke/src/agent/runtime.py` · `AgentRuntime`
✓ Cache de capacidades por agente com estados transitórios e fail-safe de timeout forçando INVALID — `agent-revoke/src/agent/cache.py` · `check_transient_timeouts`
✓ Registro canônico de capacidades com travessia BFS do grafo de delegação pai→filho — `agent-revoke/src/authority/registry.py` · `get_delegation_chain`
✓ Motor de simulação por ticks lógicos comparando estratégias eager/lazy/lease/exec_count com métricas de consistência — `agent-revoke/src/simulation/engine.py` · `SimulationEngine`
✓ Broadcast de eventos de revogação por barramento simulado com latência e perda de mensagem — `agent-revoke/src/authority/broadcaster.py` · `RevocationBroadcaster`
✓ Script CLI que roda comparação de estratégias com múltiplas seeds e gera relatório HTML e payload JSON — `agent-revoke/scripts/run_strategy_comparison.py` · `run_comparison`
✓ Dashboard React que apenas visualiza o JSON agregado de métricas (upload de arquivo, sem backend) — `agent-revoke/web/dashboard/src/App.tsx` · `App`

### huggingface/diffusers — descartar

- Código: 3078 arquivos, 229 KB; linguagens: py 1311 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que executa pipelines de difusão localmente ou em sandbox remoto do HF Hub, com upload/download de mídia — `src/diffusers/commands/run.py` · `BaseDiffusersCLICommand`
✓ Importação preguiçosa com registro de estruturas de módulos e objetos dummy por backend opcional — `src/diffusers/__init__.py` · `_LazyModule`
✓ Classe de configuração serializável em JSON com registro de parâmetros e salvamento no Hub — `src/diffusers/configuration_utils.py` · `ConfigMixin`
✓ Callbacks de pipeline que cortam CFG e ajustam IP-Adapter em passos específicos da difusão — `src/diffusers/callbacks.py` · `PipelineCallback`
✓ Pré/pós-processamento de imagens (redimensionar, normalizar, converter PIL/tensor) para pipelines — `src/diffusers/image_processor.py` · `VaeImageProcessor`
✓ Verificação de versões de dependências em tempo de execução a partir de tabela gerada — `src/diffusers/dependency_versions_check.py` · `dep_version_check`
✗ Dozens de workflows de CI/testes/benchmark dedicados a treinar e publicar modelos de difusão — `.github/workflows/pr_tests.yml` · `pr_tests`

### huggingface/trl — descartar

- Código: 732 arquivos, 112 KB; linguagens: py 230 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é uma biblioteca Python de fine-tuning (SFT/GRPO/DPO) com scripts de geração de datasets e CLI própria, sem sobreposição com gateway, cockpit, daemon, MCP, sandbox ou coordenação de agentes do zylos. No máximo inspiração conceitual para o conjunto de avaliação do F22.6, mas em outro ecossistema.
- Já no plano: não

✓ CLI do TRL construída com ArgumentParser e subcomandos registrados por objetos Command, retornando código de saída em main — `trl/cli/main.py` · `main`
✓ Script que valida que os chat templates de repositórios de referência (REPOS) estão armazenados em trl/chat_templates e que virgens de turno terminam em stop tokens, usando apply_chat_template com return_assistant_tokens_mask — `scripts/check_chat_templates.py` · `get_unstopped_turn_ends`
✓ Script que gera dataset de conversas com campo 'thinking' e chat_template_kwargs (reasoning_effort, model_identity), com split de treino/teste e push opcional ao Hub — `scripts/generate_harmony_dataset.py` · `ScriptArguments`
✓ Script que gera dataset de tool calling sintético: funções fictícias convertidas em esquemas JSON e mensagens com tool_calls e role 'tool' — `scripts/generate_toolcall_dataset.py` · `get_json_schema`
✓ Script que gera datasets de avaliação em quatro formatos (language modeling, prompt-only, prompt-completion, preference) com split determinístico — `scripts/generate_zen_dataset.py` · `main`
✓ Script que gera datasets multimodais com imagem (numpy RGB) junto de mensagens conversacionais e features tipadas — `scripts/generate_zen_image_dataset.py` · `Features`
✓ O repositório é massivamente PyTorch/transformers (230 arquivos .py) com exemplos de treino (grpo_*, sft_*, dpo_*), nada em Rust e nenhum componente de gateway de modelos, execução sandboxada ou coordenação de agentes em produção — `pyproject.toml` · `main`

### hwchase17/langchain — descartar

- Código: 3314 arquivos, 139 KB; linguagens: py 1789 arq., sh 22 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código (Python). Como referência, o esquema de perfis de capacidade por modelo reforça o item 28.3 e o tracing hierárquico (trace_id/dotted_order) é análogo ao rastro do F14.6/23.9, já planejado.
- Já no plano: 28.3 (capacidades do modelo), 28.7/26.4 (SSRF/HTTP), 14.6 e 23.9 (rastro estilo LangSmith)

✓ Gera perfis de modelos (limites de contexto, modalidades, tool_calling, structured_output) baixados do catálogo models.dev com augmentations em TOML — `libs/model-profiles/langchain_model_profiles/cli.py` · `_model_data_to_profile`
✓ Camada de proteção SSRF dedicada com políticas e transporte seguro para requisições HTTP — `libs/core/langchain_core/_security/_ssrf_protection.py` · `_policy`
✓ Tracer com árvore de runs (trace_id, dotted_order, parent_run_id) que sustenta rastro hierárquico de execuções — `libs/core/langchain_core/tracers/core.py` · `_TracerCore`
✓ Grafo de Runnables com nós, arestas condicionais e renderização Mermaid/ASCII/PNG — `libs/core/langchain_core/runnables/graph.py` · `Graph`
✓ Roteador de runnables que despacha por chave para um Runnable escolhido, com batch e streaming — `libs/core/langchain_core/runnables/router.py` · `RouterRunnable`
✓ Agente clássico ReAct com plano/observação, parada antecipada e salvamento em JSON/YAML (código legado depreciado) — `libs/langchain/langchain_classic/agents/agent.py` · `BaseSingleActionAgent`
✓ Metadados de gateway propagados do provedor para o rastro via generation_info — `libs/core/langchain_core/tracers/core.py` · `_extract_gateway_metadata`

### ikermoel/open-alternative-jev — descartar

- Código: 186 arquivos, 40 KB; linguagens: py 21 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o mais próximo é 37.10, resposta em formato garantido por esquema JSON, mas mecanismo e linguagem diferentes)

✓ Biblioteca 'so1' responde perguntas com opções fixas lendo a distribuição do próximo token, sem gerar texto livre — `so1/__init__.py` · `Decider`
✓ Média de probabilidades sobre permutações das opções para cancelar viés de posição — `so1/decider.py` · `option_orders`
✓ Calibração por temperatura ajustada em dados rotulados, com ECE e ajuste cross-fitted — `so1/calibration.py` · `TemperatureScaler`
✓ Esquema tipado de pergunta com 2 a 26 opções distintas e helpers sim/não e escala — `so1/schema.py` · `Choice`
✓ Backends HF e vLLM que retornam pontuações por rótulo em vez de geração — `so1/backends/base.py` · `softmax`
✓ Benchmark pareado de MMLU medindo ECE, NLL, Brier e bootstrap por grupo — `benchmarks/scripts/benchmark.py` · `metrics`
✓ Demo Gradio que roda o decisor em um passe único e mostra probabilidades por opção — `demo/app.py` · `decide`
✗ Empacota várias perguntas de um mesmo contexto em uma sequência com uma posição de leitura por pergunta — `so1/prompting.py` · `PromptBuilder.packed`

### instantid/instantid — descartar

- Código: 44 arquivos, 186 KB; linguagens: py 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline SDXL que injeta embedding facial via IP-Adapter no UNET, com processadores de atenção próprios — `pipeline_stable_diffusion_xl_instantid.py` · `StableDiffusionXLInstantIDPipeline`
✓ Carrega adapter facial e injeta embeddings de rosto como image_embeds na geração — `infer.py` · `load_ip_adapter_instantid`
✓ Resampler Perceiver que projeta embeddings de imagem (512d) para o espaço cross-attention do UNET — `pipeline_stable_diffusion_xl_instantid_img2img.py` · `Resampler`
✓ Processador de atenção que soma features IP com escala configurável nas camadas cross-attention — `pipeline_stable_diffusion_xl_instantid_img2img.py` · `IPAttnProcessor`
✓ Detecção de rosto e extração de embedding/kps via insightface antelopev2 — `gradio_demo/app.py` · `FaceAnalysis`
✓ Parser de pesos de prompt tipo LPW ((abc:1.2), [abc], BREAK) copiado da comunidade diffusers — `pipeline_stable_diffusion_xl_instantid_full.py` · `parse_prompt_attention`
✓ Máscara de região facial via ControlNet com bbox do rosto (control_mask) — `infer_full.py` · `MidasDetector`
✓ Demo Gradio com estilos, seeds e controle LCM/Lora para geração interativa — `gradio_demo/app.py` · `generate_image`

### jamessdevops/micracode — descartar

- Código: 135 arquivos, 38 KB; linguagens: ts 57 arq., tsx 40 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é TypeScript/Electron voltado a gerar apps web por prompt (clone tipo v0/Lovable), enquanto o zylos é Rust com execução em sandbox e governança própria. No máximo, a ideia de checkpoint git pré-turno com diff já está coberta pelo item 37.5 do plano.
- Já no plano: não (conceitos equivalentes já cobertos: 37.5 checkpoints, 35.1 recibos, F19 desktop, 23.x cockpit)

✓ Servidor HTTP local embutido no processo principal do Electron com token Bearer por lançamento e comparação timing-safe — `apps/core/src/index.ts` · `startCoreServer`
✓ Superfície /v1 em Hono com rotas de projects, sessions, checkpoints e stream SSE de eventos — `apps/core/src/server.ts` · `createApp`
✓ Snapshots git pré-turno por projeto com diff e restore — `apps/core/src/checkpoints.ts` · `Checkpoints`
✓ Contrato de eventos SSE tipado com type guard (message.delta, file.write, shell.exec, todo.update) — `packages/shared/src/stream-events.ts` · `isStreamEvent`
✓ Dev server por projeto com proxy reverso na frente para renderizar preview em iframe — `apps/desktop/src/main.ts` · `startDevServer`
✓ App desktop Electron com auto-update, protocolo app:// e export estático do Next.js — `apps/desktop/electron-builder.config.js` · `electron-builder`
✓ Sessões de agente com log de eventos e interrupção/retomada de turno — `apps/core/src/sessions.ts` · `SessionManager`
✗ Testes reais de autenticação, checkpoints e harness de CLI — `apps/core/test/checkpoints.test.ts` · `checkpoints.test`

### janghyun1230/fastkvzip — descartar

- Código: 149 arquivos, 19 KB; linguagens: py 74 arq., sh 10 arq., h 2 arq.; licença detectada: sem arquivo de licença (modelo: Sem licença no topo; apenas csrc/LICENSE (MIT herdado do AdaKV) e latex2sympy/LICENSE.txt)
- Serve ao zylos: nada diretamente: é um método de remoção de tokens do cache KV para inferência de LLM, que o zylos (que consome APIs de provedores) não controla no nível do motor de atenção. No máximo inspira a ideia de poda de contexto do item 35.8.
- Já no plano: não

✓ Treina 'gates' por camada (projeções q/k com RMSNorm do Qwen3) que pontuam tokens para remoção do cache KV — `optim.py` · `Weight`
✓ Carrega os pesos dos gates salvos em .pt por modelo, com parâmetro 'sink' opcional — `optim.py` · `load_gate`
✓ Loop de otimização SGD por camada com split de treino/teste e métricas de acerto por limiar — `optim.py` · `optimize`
✓ Carrega dados de treino de estados ocultos e self-scores de pastas .pt pré-computadas — `load_data.py` · `load_data`
✓ Divisão de treino/teste por amostra a cada 100º token do cache — `load_data.py` · `split_fn`
✓ Perdas alternativas (mse, l1, focal, cross-entropy binária) para treinar o gate — `utils.py` · `loss_fn`
✓ Construção de extensão CUDA para gathers de KV adaptativos, modificada do AdaKV sob licença MIT apenas em csrc — `csrc/build.py` · `CUDAExtension`
✓ Benchmarks comparam fastkvzip contra SnapKV, RKV, StreamingLLM e fullkv em AIME24/MATH com orçamentos de KV de 2048 a 4096 — `math/run.sh` · `fastkvzip`

### jaredpalmer/kev — descartar

- Código: 3062 arquivos, 147 KB; linguagens: py 121 arq., tsx 18 arq., ts 5 arq., mjs 3 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP com esquema Pydantic tipado para perguntas de decisão (noul/choice/score) e cálculo determinístico de diferenças entre datas no estado — `kev/api.py` · `SystemOneRequest`
✓ Espaço Gradio que carrega checkpoints LoRA fundidos e responde probabilidades em uma única passada adiante, sem geração de texto — `space/app.py` · `decide`
✓ Orquestrador de experimentos na Modal com um contêiner de GPU por tentativa, volumes, segredos e verificação de hash do código embarcado — `modal_app.py` · `run_trial`
✓ Sessões autônomas de pesquisa com teto de gasto lido do billing da Modal e leaderboard gerado dos result.json — `kev/autoresearch.py` · `session`
✓ Geração de alvos âncora (KL contra a distribuição zero-shot do modelo base) para o fine-tune preservar conhecimento do base — `kev/anchors.py` · `build`
✓ Ferramenta web de adjudicação de rótulos com atalhos de teclado, histórico com undo e exportação JSONL — `tools/review/src/App.tsx` · `exportReviews`
✗ Duzentas+ suítes de avaliação em JSONL com manifestos, partições de treino/dev/teste e teste travado — `evals/decision-v1/manifest.json` · `manifest.json`

### jerryjliu/docjev — descartar

- Código: 461 arquivos, 99 KB; linguagens: py 34 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Typer com comandos parse/classify/split/doctor que emite JSON em stdout e progresso em stderr — `src/jev_docs/cli.py` · `parse_command`
✓ Classificação de documento contra regras em linguagem natural, com limite de probabilidade e marcação needs_review — `src/jev_docs/classify.py` · `aclassify_document`
✓ Conversão de DOCX/PPTX para PDF via LibreOffice headless com perfil isolado e macro desabilitada — `src/jev_docs/conversion.py` · `canonicalize`
✓ Cache endereçado por conteúdo com escrita atômica e validação por sha256 do documento canônico — `src/jev_docs/cache.py` · `load_document`
✓ Benchmark congelado com orçamento em dólares, reserva de custo e sortear ordem com semente — `benchmarks/run.py` · `Budget`
✓ UI local FastAPI sobre a biblioteca com corrida entre motores jev e openai — `src/jev_docs/web/app.py` · `RaceRun`
✓ Diagnóstico de instalação que relata presença de credenciais sem expor valores — `src/jev_docs/doctor.py` · `doctor`

### jina-ai/finetuner — descartar

- Código: 142 arquivos, 72 KB; linguagens: py 17 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP que submete e monitora jobs de treinamento no serviço em nuvem, com polling de status e streaming de logs — `finetuner/run.py` · `Run`
✓ Função de API que cria um job de fine-tuning enviando os dados para a nuvem, dependendo de login obrigatório — `finetuner/__init__.py` · `fit`
✓ Orquestra experimentos e runs via chamadas REST ao backend remoto — `finetuner/experiment.py` · `Experiment`
✓ Parsers de CSV para construir DocumentArray de treino/avaliação (dados rotulados, pares query-documento, scores) — `finetuner/data.py` · `CSVContext`
✓ Tabelas de modelos e resultados impressas com Rich — apenas apresentação no terminal — `finetuner/console.py` · `print_model_table`
✓ Constantes apontando para endpoints externos (api.compute.finetuner.fit, api.hubble.jina.ai), confirmando dependência de serviço proprietário — `finetuner/constants.py` · `DEFAULT_FINETUNER_HOST`
✓ Exceções de ciclo de vida do job remoto — `finetuner/excepts.py` · `RunFailedError`

### kabanya/pomodoist — descartar

- Código: 2917 arquivos, 108 KB; linguagens: dart 752 arq., ts 81 arq., py 54 arq., sh 42 arq., swift 30 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de tarefas com comandos create/complete/uncomplete/delete e sincronização otimista via Supabase — `apps/telegram-mini-app/app.js` · `sendCommand`
✓ Motor puro de operações de tarefa (criar, editar, concluir com subtarefas, tombstone de delete) sobre registros em cache local — `apps/chrome-extension/src/core.js` · `taskOperations`
✓ Roteador completo do app Flutter com telas de tarefas, hábitos, kanban, calendário e vinculação de conta do Telegram — `apps/flutter/lib/routing/router.dart` · `routerProvider`
✓ Runner de desktop Windows que encaminha deep link para instância em execução e define AppUserModelID por flavor — `apps/flutter/windows/runner/main.cpp` · `ForwardAppLinkToRunningInstance`
✓ Edge Function Deno que roteia funções Supabase via userWorkers com limite de memória — `server/docker/functions/main/index.ts` · `Deno.serve`
✓ Edge Function de exclusão de conta que verifica ownership de projetos compartilhados e apaga objetos de storage — `server/supabase/functions/account-delete/index.ts` · `handleAccountDelete`
✓ Runner Linux GNOME que escolhe backend X11 ou Wayland antes de inicializar o GTK — `apps/flutter/linux/runner/main.cc` · `main`

### khoj-ai/pipali — descartar

- Código: 631 arquivos, 133 KB; linguagens: ts 202 arq., tsx 76 arq., py 8 arq., rs 6 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada em código; no máximo ideias já cobertas pelo plano (histórico de rotina com modos all/summarized/fresh lembra 35.8, confirmações de automação lembram F15/F21).
- Já no plano: F19, F15, F21, F27, 35.8

✓ Servidor local em Bun com WebSocket de chat, migrations Drizzle embutidas no binário compilado e modo anônimo sem autenticação de plataforma — `src/server/index.ts` · `runEmbeddedMigrations`
✓ Sistema de automações com gatilhos cron e watcher de arquivos, fila de execuções e confirmações pendentes — `src/server/automation/index.ts` · `startAutomationSystem`
✓ Autenticação contra plataforma remota com refresh de token protegido por mutex e sincronização de chaves de provedores no banco local — `src/server/auth/index.ts` · `refreshAccessToken`
✓ Módulo compartilhado server/cliente define cabeçalho de conversa delegada e caixa de entrada do pai para tarefas em segundo plano — `src/shared/index.ts` · `formatConversationHeader`
✓ App React cliente com páginas de chat, skills, automações e servidores MCP, confirmações via toast e deep links — `src/client/app.tsx` · `pageFromUrl`
✓ Cliente de desktop Tauri com sidecar embutido que fornece a URL base do servidor local — `src/client/hooks/useSidecar.ts` · `useSidecar`
✗ Apenas 6 arquivos Rust, todos na casca do Tauri (comandos, notificação, wake lock) — `src-tauri/src/commands.rs` · `notification.rs não é símbolo; trecho central não inclui src-tauri`

### killop/anything_about_game — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém só arquivos Markdown, uma imagem e um diagrama; não há nenhum arquivo de código — `README.md` · `README.md`
✓ Nenhum trecho de código central foi encontrado pelo resumo ('nenhum arquivo de código encontrado') — `README.md` · `README.md`
✓ Os bytes de código por linguagem são 'nenhuma', confirmando ausência total de implementação — `README.md` · `README.md`
✓ Licença Apache-2.0 presente, mas sem código para licenciar — `LICENSE` · `LICENSE`
✗ O repositório é material de leitura sobre jogos/Unity (AI.md, UnityTips.md, FamousGame.md), não software — `UnityTips.md` · `UnityTips.md`
✗ Há apenas um diagrama de recursos sem código associado — `Resource.drawio` · `Resource.drawio`

### kushneryk/join.cloud — descartar

- Código: 116 arquivos, 43 KB; linguagens: ts 43 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada essencial: o plano já tem MCP completo (27.1-27.6, 37.16) e A2A servidor/cliente (27.17-27.19), mais maduros. Apenas a ideia de gerar ferramentas MCP de uma registry única e servir docs em texto para agentes é referência superficial.
- Já no plano: 27.1-27.6, 27.17-27.19, 37.16

✓ Servidor que registra métodos de domínio numa registry protocolo-agnóstica e os expõe por adaptadores MCP, A2A e HTTP — `src/server/server.ts` · `JoinCloudServer`
✓ Geração automática de ferramentas MCP a partir dos métodos da registry, com sessões Streamable HTTP e TTL de 1 hora — `src/server/protocols/mcp/server.ts` · `createMcpServer`
✓ Implementação de A2A com JSON-RPC SendMessage, agent card e entrega por push — `src/server/protocols/a2a/index.ts` · `startA2aPushDelivery`
✓ Cliente SDK/CLI com salas, histórico, não lidas e replay de mensagens perdidas via SSE — `src/client/index.ts` · `JoinCloud`
✓ Cliente RPC que embute ações (room.join, message.send) como metadata dentro de mensagens A2A — `src/client/index.ts` · `Room`
✓ Store SQLite (sql.js) com migrações versionadas aplicadas idempotentemente — `src/server/storage/migrations/index.ts` · `runMigrations`
✓ Servir docs em markdown para agentes e HTML para humanos na mesma rota, detectando user-agent — `src/server/website/index.ts` · `isAgent`
✓ Migração de sessão MCP obsoleta com re-inicialização automática e encaminhamento do pedido original — `src/server/protocols/mcp/server.ts` · `startMcpServer`

### kyegomez/tree-of-thoughts — descartar

- Código: 29 arquivos, 16 KB; linguagens: py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: a ideia de busca em árvore com poda por avaliação já é coberta de forma mais robusta pelos itens de planejamento (34.22, 37.9). O código é tutorial/empacotado sobre o swarms e usaria eval() em entrada do modelo, antipadrão que não queremos portar para Rust.
- Já no plano: não (temas afins: 34.22, 37.9, 37.6)

✓ Agente ToT que gera e autoavalia pensamentos com score 0.1–1.0 via chamador de funções OpenAI — `tree_of_thoughts/agent.py` · `TotAgent`
✓ Busca em largura com limite de ramificação selecionando estados por avaliação — `tree_of_thoughts/bfs.py` · `BFSWithTotAgent`
✓ Busca em profundidade com poda por prune_threshold e registro de ramos podados — `tree_of_thoughts/dfs.py` · `ToTDFSAgent`
✓ Geração de novos estados em paralelo com ThreadPoolExecutor chamando o agente — `tree_of_thoughts/bfs.py` · `_generate_new_states`
✓ Modelo Pydantic do pensamento com campo de avaliação opcional — `tree_of_thoughts/agent.py` · `Thought`
✓ Dependência dura do framework swarms (Agent, OpenAIFunctionCaller) e do dotenv — `tree_of_thoughts/agent.py` · `OpenAIFunctionCaller`
✓ Persistência dos runs como JSON em pasta dedicada — `tree_of_thoughts/dfs.py` · `create_file_in_folder`

### lanl/morph — descartar

- Código: 162 arquivos, 18 KB; linguagens: py 143 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa mecanismo de atenção multi-cabeça padrão em PyTorch (nada de agentes, gateways ou ferramentas) — `src/utils/attention.py` · `MultiHeadAttention`
✓ Atenção axial 3D para volumes (D/H/W) voltada a simulações físicas — `src/utils/axial_attention.py` · `AxialAttention3D`
✓ Variante espaço-temporal com fine-tuning LoRA sobre atenção multi-cabeça — `src/utils/axial_attention_3dspacetime_2_lora.py` · `AxialAttention3DSpaceTime`
✓ Wrappers de batching de datasets iteráveis para treino — `src/utils/batched_stream.py` · `BatchedStream`
✓ Utilitários de conversão de dados científicos NetCDF/HDF5 para NumPy — `src/utils/convert_nc_h5_to_npy.py` · `convert_nc_to_npy`
✓ Operador convolucional 3D com padding dinâmico de canais de entrada — `src/utils/convolutional_operator.py` · `ConvOperator`
✗ Experimentos de fine-tuning por domínio físico (ICF/JAG, LANSCe, CFD, MHD etc.), tudo em Python/treinamento científico — `experiments/ft_llnl_jag/trainers.py` · `trainers.py (sem código exibido; trechos só cobrem src/utils)`

### layabox/layaair — descartar

- Código: 2277 arquivos, 34 KB; linguagens: ts 1892 arq., js 29 arq., mjs 12 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Adaptador de plataforma Huawei que sobrescreve writeFile para forçar encoding binário em ArrayBuffer e registra o adaptador de filesystem via PAL.register("fs", ...) — `src/layaAir/platforms/huawei/index.ts` · `HwFileSystemAdapter`
✓ Adaptador da plataforma ByteDance que configura classe de áudio curto (WebAudioChannel) e classes de vídeo/mídia no PAL, desabilitadas no devtools — `src/layaAir/platforms/bytedance/index.ts` · `MgBrowserAdapter.afterInit`
✓ Adaptador OPPO que define PAL.g com a global qg e atribui classe WebSocket ao navegador PAL — `src/layaAir/platforms/oppo/index.ts` · `MgBrowserAdapter.beforeInit`
✓ Adaptadores de minigames (Alipay/Bilibili) que apenas setam flags no Browser (Browser.onAlipayMiniGame, Browser.onBLMiniGame) e injetam a global da plataforma em PAL.g — `src/layaAir/platforms/alipay/index.ts` · `MgBrowserAdapter.beforeInit`
✓ O código do motor é uma biblioteca de UI/renderação em TypeScript: os trechos centrais importam massivamente classes de exibição e física (Sprite, Stage, Loader, Rigidbody3D, Physics2DWorldManager) para amostras do engine, sem lógica de agentes — `src/layaAir/platforms/bilibili/index.ts` · `PAL`

### lyhue1991/torchkeras — descartar

- Código: 155 arquivos, 54 KB; linguagens: py 102 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 no LICENSE (o setup.py declara MIT — inconsistência, irrelevante aqui))
- Serve ao zylos: nada
- Já no plano: não

✓ Envolve `KerasModel` que aceita rede PyTorch, loss, otimizador e métricas, com `fit`, `evaluate` e checkpoint — `kerasmodel_example.py` · `KerasModel`
✓ Empacota o `Trainer` do Hugging Face com early stopping e callbacks de visualização — `torchkeras/hugmodel.py` · `HugModel`
✓ Callbacks de log para TensorBoard e Weights & Biases sobre `model.history` — `torchkeras/kerascallbacks.py` · `TensorBoardCallback`
✓ Utilitários de EDA tabular (KS de correlação e estabilidade) para dataframes de treino — `torchkeras/eda.py` · `stability_ks`
✓ Envio de e-mail com credenciais SMTP embutidas em código (chave exposta no fonte) — `torchkeras/email.py` · `send_msg`
✓ Aranhão de imagens do Baidu com user agent aleatório para baixar datasets — `torchkeras/data.py` · `BaiduPictures`
✗ Módulo de chat com integrações ChatGPT/Ollama voltado a notebooks de treino de LLMs, não a orquestração de agentes — `torchkeras/chat/ollama.py` · `chatllm`

### majdyz/openclaw-claude-proxy — descartar

- Código: 7 arquivos, 22 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de aplanar histórico/ferramentas num prompt e parsear tool calls textuais é uma referência para o item 28.4 (modo sem ferramentas nativas), mas é trivial e o zylos já faria em Rust. Nada além disso.
- Já no plano: 27.9, 27.13, 28.4 (e F27B)

✓ Servidor HTTP em Node que recebe POST /v1/messages, achata system+tools+histórico num prompt de texto único e chama a CLI claude em single-shot — `claude-proxy.js` · `buildUserTurnText`
✓ Ponte de ferramentas: pede ao modelo `<tool_call name=...>` e converte a resposta em blocos tool_use do formato Anthropic, com parsing por regex e JSON — `claude-proxy.js` · `parseToolCalls`
✓ Invoca a CLI claude com `-p --output-format json --max-turns 1 --allowed-tools ""` via stdin, com timeout e SIGKILL — `claude-proxy.js` · `runClaude`
✓ Emite SSE no formato de stream do Anthropic, mas simulado (bufferiza tudo e envia em rajada após o fim) — `claude-proxy.js` · `emitAnthropicStream`
✓ Trunca resultados de ferramenta longos no histórico antes de reenviar ao modelo — `claude-proxy.js` · `renderMessage`
✓ Instalador idempotente que cria serviço systemd do proxy e injeta baseUrl no openclaw.json — `install.sh` · `PATCH_OPENCLAW`
✓ Serviço systemd com Restart=always e verificação de /health após subir — `claude-proxy.service` · `ExecStart`

### manasdutta04/layr — descartar

- Código: 75 arquivos, 72 KB; linguagens: ts 24 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe Planner gera plano de projeto chamando provedor de IA e exige provedor online (sem fallback offline) — `src/planner/index.ts` · `Planner`
✓ Fábrica de provedores de IA com implementações Gemini, Groq e Ollama — `src/planner/providers/index.ts` · `GroqProvider`
✓ Cache LRU em memória com TTL e tamanho máximo para planos gerados — `src/planner/cache.ts` · `PlanCache`
✓ Estimador de custo mensal de nuvem por detecção de palavras-chave no texto do plano — `src/cost-estimation/costEstimator.ts` · `estimateCost`
✓ Banco de preços estático de serviços de nuvem com alternativas mais baratas — `src/cost-estimation/pricingData.ts` · `PRICING_DATABASE`
✓ Ativação da extensão registra comandos createPlan/executePlan e carrega GROQ_API_KEY do .env manualmente — `src/extension.ts` · `activate`
✓ Reparo heurístico de JSON malformado de resposta de LLM (vírgulas, aspas) antes de parsear — `src/planner/ai.ts` · `GeminiPlanGenerator`
✓ Gerenciador de histórico de versões de planos com diff provider no VS Code — `src/version-control/VersionManager.ts` · `VersionManager`

### group/opensandbox — indisponível

repositório inexistente ou privado

### machines/smolvm — indisponível

repositório inexistente ou privado
