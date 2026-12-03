# Codex (openai/codex): relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/openai/codex` @ `1640c74f1f68f012244c6accb9db485ad006c27e` (commit de 2026-12-01 23:40 +0000).
> Clone lido: `C:\Users\<usuario>\espectro-repos\codex` (git --depth 1, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

- **Nome**: Codex CLI. Pacote npm `@openai/codex` (`codex-cli/package.json`); o `package.json` da raiz se chama `codex-monorepo`, é `private` e serve só para manutenção do repositório (prettier) (`package.json`).
- **Versão**: `0.0.0-dev` no pacote npm (`codex-cli/package.json`) e no SDK TypeScript (`sdk/typescript/package.json`). A versão real é injetada no build/release [NÃO-VERIFICADO em detalhe].
- **Licença**: Apache-2.0 (`LICENSE`, campo `license` em `codex-cli/package.json`). `NOTICE` declara código derivado do Ratatui (MIT). O Bubblewrap vendorizado traz a própria licença (`codex-rs/vendor/bubblewrap/COPYING`, `LICENSE`). Contribuidores assinam CLA (`docs/CLA.md`, workflow `.github/workflows/cla.yml`).
- **Linguagens** (contagem por extensão em `git ls-files`): 6262 `.rs`, 1875 `.snap`, 832 `.ts`, 389 `.json`, 226 `.bazel`, 205 `.toml`, 205 `.py`, 174 `.md`, 81 `.sql`.
- **Tamanho**: 10669 arquivos versionados. O workspace Cargo lista 177 membros (`codex-rs/Cargo.toml`, bloco `members`). Toolchain Rust fixada em `1.99.1` (`codex-rs/rust-toolchain.toml`). Node fixado em `24.22.1` para o workspace (`.nvmrc`); o wrapper npm pede `node >=16` (`codex-cli/package.json`).
- **Organização**: OpenAI (`NOTICE`, `README.md`).

## 2. Propósito e público

- Agente de programação que roda localmente no computador do usuário (`README.md`, `codex-cli/package.json`).
- Público: desenvolvedores. Autenticação por plano ChatGPT (Plus, Pro, Business, Edu, Enterprise) ou por chave de API (`README.md`; subcomandos `Login`/`Logout` em `codex-rs/cli/src/main.rs`).
- Requisitos declarados: macOS 12+, Ubuntu 20.04+/Debian 10+ ou "Windows 11 via WSL2", 4 GB de RAM mínimo, 8 GB recomendado (`docs/install.md`). Esta afirmação do doc está desatualizada em relação ao resto do repositório: o README oferece instalador PowerShell nativo (`README.md`), o wrapper npm mapeia pacotes `@openai/codex-win32-x64`/`-arm64` (`codex-cli/bin/codex.js`) e há sandbox nativo para Windows (`codex-rs/windows-sandbox-rs/`, `codex-rs/sandboxing/src/windows.rs`).
- Superfícies fora deste repositório, citadas no README: extensão de IDE (VS Code, Cursor, Windsurf), app desktop e "Codex Web" em chatgpt.com/codex (`README.md`) (só doc). O fundo para open source está descrito em `docs/open-source-fund.md` (só doc).

## 3. Arquitetura e stack

### 3.1 Entradas (superfícies)

- **CLI multitool `codex`**: binário do crate `codex-cli` (`codex-rs/cli/Cargo.toml`, `[[bin]] name = "codex"`). Subcomandos na enum de `codex-rs/cli/src/main.rs`: `agents`, `exec` (alias `e`), `review`, `login`, `logout`, `mcp`, `plugin`, `app-server`, `remote-control`, `app`, `completion`, `update`, `doctor`, `sandbox`, `debug`, `apply` (alias `a`), `resume`, `queue`, `archive`, `delete`, `unarchive`, `fork`, `migrate-rollouts`, `migrate-nfs-db`, `cloud` (alias `cloud-tasks`), `exec-server`, `features`. Ocultos: `tcp-tunnel`, `git-credential`, `execpolicy`, `responses-api-proxy`.
- **TUI**: crate `codex-rs/tui/` (2968 arquivos versionados), sobre `ratatui` 0.30 e `crossterm` (`codex-rs/tui/Cargo.toml`). O `crossterm` usado é um fork da OpenAI (`[patch]` em `codex-rs/Cargo.toml`, `openai-oss-forks/crossterm`).
- **Execução não interativa**: `codex exec` (`codex-rs/exec/`). O SDK TypeScript dirige o CLI com `exec --experimental-json` e lê JSONL por stdio (`sdk/typescript/src/exec.ts`).
- **App server**: binários `codex-app-server` e `exec-server` no crate `codex-rs/app-server/` (`codex-rs/app-server/Cargo.toml`). Protocolo JSON-RPC tipado em `codex-rs/app-server-protocol/` (o mecanismo exato de geração de schemas TS/JSON é [NÃO-VERIFICADO]). Transportes: stdio, socket de controle local (UDS), WebSocket com compressão zstd opcional, e "remote control" (`codex-rs/app-server-transport/src/lib.rs`, `codex-rs/app-server-transport/src/transport/`). O SDK Python fala com `codex app-server --listen stdio://` via JSON-RPC (`sdk/python/src/openai_codex/client.py`).
- **Daemon do app-server**: ciclo de vida gerenciado e serializado entre invocações do CLI e o atualizador (`codex-rs/app-server-daemon/src/lib.rs`).
- **Desktop**: `codex app` só abre ou instala o app desktop, que é distribuído fora do repositório (DMG em `persistent.oaistatic.com` e Microsoft Store) (`codex-rs/cli/src/desktop_app/mac.rs`, `codex-rs/cli/src/desktop_app/windows.rs`). Não há código de app desktop nem de extensão de IDE no clone (nenhum arquivo `electron` em `git ls-files`).

### 3.2 Núcleo (`codex-rs/`)

- `core/` (1281 arquivos): sessão, turnos, ferramentas, agentes, guardian, contexto (`codex-rs/core/src/`).
- `protocol/`: tipos centrais, incluindo `AskForApproval` (`codex-rs/protocol/src/protocol.rs`) e `SandboxMode` (`codex-rs/protocol/src/config_types.rs`).
- `arg0/`: despacho por `argv[0]`/`argv[1]` para helpers embutidos no mesmo executável. Cobre `codex-linux-sandbox`, `apply_patch`/`applypatch` e helpers por `argv[1]` (exec helper, fs helper, sandbox Windows, MXC Windows, apply-patch do core) (`codex-rs/arg0/src/lib.rs`, linhas 21-94).
- `apply-patch/`: formato próprio de patch (`*** Begin Patch` ... `*** End Patch`, gramática Lark no cabeçalho de `codex-rs/apply-patch/src/parser.rs`). Gera diff unificado para exibição (`unified_diff_from_chunks` em `codex-rs/apply-patch/src/lib.rs`). O `tree-sitter-bash` serve para reconhecer invocações de `apply_patch` dentro de comandos shell (`codex-rs/apply-patch/src/invocation.rs`), não para aplicar o patch.
- `shell-command/`: análise de comandos com `tree-sitter-bash` e `tree-sitter-powershell` (`codex-rs/shell-command/Cargo.toml`).
- `execpolicy/`: motor de regras em sintaxe Starlark (`prefix_rule`, `host_executable`; decisões `allow`/`prompt`/`forbidden`) (`codex-rs/execpolicy/README.md`, dependência `starlark` em `codex-rs/execpolicy/Cargo.toml`).
- **Code mode**: runtime JavaScript sobre V8 com `v8_enable_sandbox` (`codex-rs/code-mode-runtime/Cargo.toml`). Roda num processo separado, `codex-code-mode-host`, que expõe gRPC (tonic) sobre stdio ou TCP (`codex-rs/code-mode-host/Cargo.toml`, `codex-rs/code-mode-host/src/lib.rs`, `codex-rs/code-mode-host/src/grpc_stdio.rs`). O core o consome via `GrpcCodeModeSessionProvider` (`codex-rs/code-mode/src/lib.rs`). O `v8` é fork da OpenAI (`openai-oss-forks/rusty_v8`, `codex-rs/Cargo.toml`).
- **Plugin host**: processo V8 dedicado para plugins, com IPC limitado (`codex-rs/plugin-host/src/lib.rs`).
- `ext/`: extensões internas compiladas no binário: agent-message-board, connectors, extension-api, git-attribution, goal, guardian-reviewer, guardian-v2, guardian-v3, history-notes, image-generation, items, mcp, memories, multi-env-copy-file, queue, skills, web-search (`codex-rs/ext/`).
- Persistência: `state/` (SQLite via `sqlx`, `codex-rs/state/Cargo.toml`), `rollout/`, `thread-store/` (89 arquivos), `memories/`.
- Rede/remoto: `network-proxy/`, `tcp-tunnel/`, `app-server-remote-client/`, `cloud-client/` (gRPC tonic/prost, `codex-rs/cloud-client/Cargo.toml`), `cloud-tasks/`.
- Voz/tempo real: `voice-host/` (captura e saída de áudio, ALSA no Linux, `codex-rs/voice-host/src/lib.rs`), `realtime-webrtc/` [NÃO-VERIFICADO o fluxo].

### 3.3 Fora do núcleo

- `codex-cli/`: wrapper npm que resolve o binário nativo em pacotes opcionais por plataforma (`codex-cli/bin/codex.js`).
- `sdk/typescript`, `sdk/python`, `sdk/python-runtime` (seção 5).
- Build: Cargo + Bazel (`MODULE.bazel`, `BUILD.bazel`, `rbe.bzl`), `justfile`, Nix (`flake.nix`).

### 3.4 Dependências notáveis

`rmcp` 3.6.0 fixado por commit git (`codex-rs/Cargo.toml`, linha 498). Forks próprios via `[patch]` para `crossterm`, `tokio-tungstenite`, `tungstenite` e `v8`; `sqlx` de fork `transact-rs` (`codex-rs/Cargo.toml`, linhas 707-720). `openssl-sys` com `vendored` (`codex-rs/app-server-transport/Cargo.toml`). `mxc-sdk` da Microsoft por git (`codex-rs/Cargo.toml`, linha 463).

## 4. Funcionalidades principais

- **Sessões interativas e não interativas**: TUI, `exec`, `review`, retomar/forkar/arquivar/apagar sessões, enfileirar mensagem numa sessão existente (`codex-rs/cli/src/main.rs`).
- **Edição de arquivos** pela ferramenta apply_patch (seção 3.2) e aplicação local do último diff via `codex apply` (`codex-rs/cli/src/main.rs`).
- **Execução de comandos** sob sandbox e política de aprovação (seção 7), com `unified_exec` como ferramenta de execução (`codex-rs/core/src/tools/handlers/unified_exec.rs`).
- **Ferramentas embutidas** (handlers em `codex-rs/core/src/tools/handlers/`): apply_patch, plano, request_user_input, request_permissions, view_image, tool_search, MCP (tools e resources), multiagentes, sugestão de instalação de plugin, sleep, hora atual, janela de contexto.
- **Busca web e geração de imagem** como extensões (`codex-rs/ext/web-search/`, `codex-rs/ext/image-generation/`).
- **/goal** como extensão (`codex-rs/ext/goal/src/lib.rs`) e **fila durável de mensagens** do usuário, despachada quando a sessão fica ociosa (`codex-rs/ext/queue/src/lib.rs`).
- **AGENTS.md**: carregado pelo core (`codex-rs/core/src/agents_md.rs`, `codex-rs/codex-home/src/instructions/mod.rs`). A documentação é só um link externo (`docs/agents_md.md`).
- **Tarefas na nuvem**: `codex cloud` navega tarefas do Codex Cloud e aplica mudanças localmente (experimental) (`codex-rs/cli/src/main.rs`, `codex-rs/cloud-tasks/`).
- **Diagnóstico**: `codex doctor` e `codex debug` (catálogo de modelos, prompt input, replay de trace) (`codex-rs/cli/src/main.rs`).

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP (cliente)**: gestão de servidores MCP externos por `codex mcp list|get|add|remove|login|logout` (`codex-rs/cli/src/mcp_cmd.rs`). Cliente em `codex-rs/rmcp-client/` e `codex-rs/codex-mcp/`, com elicitation (`codex-rs/codex-mcp/src/elicitation.rs`). Há suíte de conformidade de **cliente** MCP contra a suíte oficial fixada em commit, cobrindo os protocolos legado, `2025-11-25` e `2026-07-28` (`scripts/mcp_conformance/README.md`) (só doc quanto à cobertura).
- **MCP (servidor)**: existe o binário `codex-message-board-mcp` com transporte streamable HTTP (`codex-rs/message-board-mcp/Cargo.toml`). Não encontrei subcomando `mcp-server` na enum de `codex-rs/cli/src/main.rs` neste commit.
- **ACP / A2A**: nenhuma ocorrência de "Agent Client Protocol", "agent-client-protocol", "A2A" ou "agent2agent" em `.rs`/`.toml`/`.md` (grep em todo o clone).
- **App-server JSON-RPC** como API para clientes (SDK Python, apps remotos) (seção 3.1). Há modo `experimentalApi` e checkpoints de aprovação humana obrigatória (`codex-rs/app-server/README.md`) (só doc).
- **SDKs**: TypeScript `@openai/codex-sdk`, que embrulha o CLI via `exec --experimental-json` (`sdk/typescript/src/exec.ts`); Python `openai-codex`, cliente JSON-RPC do app-server por stdio (`sdk/python/src/openai_codex/client.py`).
- **Plugins**: pacotes com manifesto `.codex-plugin/plugin.json` (`codex-rs/plugin/src/provider_tests.rs`), instalados de marketplaces configurados ou remotos via `codex plugin add|list|marketplace` (`codex-rs/cli/src/plugin_cmd.rs`). Os arquivos baixados são verificados por SHA-256 e assinatura RSA PKCS#1 SHA-256 com `aws-lc-rs` (`codex-rs/plugin-archive-verification/src/archive_verification.rs`). O código de plugin roda num processo V8 dedicado (`codex-rs/plugin-host/src/lib.rs`).
- **Skills**: formato `SKILL.md`. Skills de exemplo embutidas no binário: `create-statusline`, `imagegen`, `openai-docs`, `review-agent`, `skill-creator`, `skill-installer` (`codex-rs/skills/src/assets/samples/`). Há suporte a skills da nuvem por snapshot JSON (flag "Load frozen cloud skills" em `codex-rs/cli/src/main.rs`). A documentação é só um link (`docs/skills.md`).
- **Hooks**: eventos `PreModelRequest`, `PostModelRequest`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `SessionStart`, `SessionEnd`, `UserPromptSubmit`, `SubagentStart`, `SubagentStop`, `Stop`, `Interrupt`; tipos de handler `Command`, `McpTool`, `Prompt`, `Agent`; modo `Sync`/`Async` (`codex-rs/app-server-protocol/src/protocol/v2/hook.rs`, `codex-rs/hooks/src/schema.rs`). Administradores podem impor `allow_managed_hooks_only` em `requirements.toml` (`docs/config.md`) (só doc).
- **API de extensões interna**: traits Rust (`ToolContributor`, `McpServerContributor`, `ContextContributor`, `ThreadLifecycleContributor`, `TurnLifecycleContributor`, `TurnInputContributor`, `ConfigContributor`, `TokenUsageContributor`, `SkillInvocationContributor`) implementadas pelos crates de `ext/` e compiladas no binário (`codex-rs/ext/extension-api/src/contributors.rs`). Não é carregamento dinâmico de terceiros.
- **Provedores de modelo**: IDs embutidos `openai`, `amazon-bedrock`, `amazon-bedrock-runtime`, `gcp`, `ollama`, `lmstudio` e `ollama-chat` (legado) (`codex-rs/model-provider-info/src/lib.rs`). A única `WireApi` é a Responses API (`/v1/responses`) (`codex-rs/model-provider-info/src/lib.rs`, linhas 120-124). Autenticação AWS em `codex-rs/aws-auth/`.

## 6. Estado, persistência e memória

- **SQLite** via `sqlx` (`codex-rs/state/Cargo.toml`). Migrações: `migrations/` (64), `thread_history_migrations/` (9) e 2 em cada um de `goals_migrations/`, `logs_migrations/`, `memory_migrations/`, `queue_migrations/` (`codex-rs/state/`). Métricas de corrupção e fallback do banco (`codex-rs/state/src/lib.rs`, linhas 158-176). Subcomando experimental para migrar bancos para o modo DELETE (NFS) (`codex-rs/cli/src/main.rs`).
- **Rollouts de sessão**: arquivos `.jsonl` ou `.jsonl.zst` (`codex-rs/rollout/src/compression.rs`). `migrate-rollouts` converte sessões legadas para histórico paginado de threads (`codex-rs/cli/src/main.rs`). A persistência de thread é abstraída ("storage-neutral") em `codex-rs/thread-store/src/lib.rs`.
- **Memória de longo prazo** (pipeline em duas fases): a fase 1 extrai uma memória estruturada de cada rollout elegível (com redação de segredos) e grava no banco; a fase 2 consolida em arquivos (`raw_memories.md`, `rollout_summaries/`) sob `~/.codex/memories`, versionados num `.git` próprio, e roda um subagente de consolidação (`codex-rs/memories/README.md`) (só doc no geral). Conferido no código: `phase1.rs` e `phase2.rs` existem em `codex-rs/memories/write/src/`, e o agente de consolidação roda com `AskForApproval::Never` e com a feature `Collab` desligada (`codex-rs/memories/write/src/phase2.rs`, linhas 330-343). O README aponta a orquestração para `codex-rs/core/src/memories/`, diretório que não existe neste commit (doc desatualizado). As ferramentas de memória para o modelo (listar, ler, buscar, nota ad hoc) ficam em `codex-rs/ext/memories/src/tools/`; leitura/injeção e citações em `codex-rs/memories/read/src/lib.rs`.
- **Identidade de agente**: chave Ed25519 (`ed25519-dalek`), derivação para Curve25519 (`crypto_box`), JWT validado por JWKS (`jsonwebtoken`) (`codex-rs/agent-identity/src/lib.rs`, `codex-rs/agent-identity/Cargo.toml`).
- **Credenciais**: o modo padrão é o arquivo `CODEX_HOME/auth.json`; as alternativas são `keyring`, `auto` e `ephemeral` (`codex-rs/config/src/types.rs`, linhas 153-163). Keyring nativo por plataforma (`codex-rs/keyring-store/Cargo.toml`).
- **Anexos**: interface de persistência de anexos (`codex-rs/attachment-store/`) [NÃO-VERIFICADO além do nome e do docstring].

## 7. Segurança, isolamento e supply-chain (fatos observados)

### 7.1 Sandbox e aprovação

- **Modos de sandbox**: `read-only` (padrão), `workspace-write`, `danger-full-access` (`codex-rs/protocol/src/config_types.rs`, linhas 116-126).
- **Política de aprovação** `AskForApproval`: `untrusted`, `on-request` (padrão), `granular` (por categoria) e `never` (`codex-rs/protocol/src/protocol.rs`, linhas 1181-1204).
- **Revisor de aprovações**: `user` (padrão) ou `auto_review` (alias `guardian_subagent`) (`codex-rs/protocol/src/config_types.rs`, linhas 195-202). O "Guardian" é esse revisor automático. Código em `codex-rs/core/src/guardian/`; em `codex-rs/ext/guardian-reviewer/src/lib.rs` (política de revisão síncrona, e "o host aplica a decisão sobre a ação"); em `codex-rs/ext/guardian-v2/src/lib.rs` (pontuador assíncrono mais revisor síncrono); e em `codex-rs/ext/guardian-v3/src/lib.rs` (quadro de evidências, revisores com caixa de entrada própria).
- **macOS**: Seatbelt com perfis `.sbpl` (base, rede, preferências, padrões read-only) (`codex-rs/sandboxing/src/seatbelt*.sbpl`, `codex-rs/sandboxing/src/seatbelt.rs`).
- **Linux**: helper `codex-linux-sandbox` com bubblewrap para isolar filesystem e namespaces e seccomp para filtrar syscalls, com `PR_SET_NO_NEW_PRIVS`; mantém uma implementação legada com Landlock (`codex-rs/linux-sandbox/README.md`, `codex-rs/linux-sandbox/src/seccomp.rs`). O bubblewrap é compilado a partir do fonte vendorizado em `codex-rs/vendor/bubblewrap/` quando o alvo é Linux, exige cabeçalhos `libcap` via pkg-config e pode ser pulado com `CODEX_SKIP_BWRAP_BUILD` (`codex-rs/bwrap/build.rs`, `codex-rs/bwrap/src/main.rs`). O modo "transparent TCP" exige o `bwrap` da distribuição no PATH (`codex-rs/linux-sandbox/README.md`). Há suporte a WSLg (`codex-rs/linux-sandbox/src/wslg.rs`).
- **Windows**: crate próprio com 127 arquivos (ACLs, deny-read, usuário/identidade de sandbox, desktop, DPAPI, runner elevado por pipe, ConPTY) (`codex-rs/windows-sandbox-rs/src/`), mais um serviço (`codex-rs/windows-sandbox-service/`) e integração com o MXC da Microsoft (`codex-rs/mxc-sandbox/`, `codex-rs/sandboxing/src/windows_mxc.rs`).
- **ExecPolicy**: regras Starlark com `allow`/`prompt`/`forbidden` e exemplos validados no carregamento (`codex-rs/execpolicy/README.md`). O `requirements.toml` gerenciado aceita `decision = "prompt-user"`, que exige decisão humana nova mesmo com revisão automática ligada (`codex-rs/app-server/README.md`) (só doc).
- **Endurecimento de processo**: `PR_SET_DUMPABLE=0`, `RLIMIT_CORE=0`, `PT_DENY_ATTACH` no macOS, remoção de `LD_PRELOAD`/`DYLD_*` (`codex-rs/process-hardening/src/lib.rs`).

### 7.2 Rede

- Proxy local de política de rede: HTTP (`127.0.0.1:3128`) e SOCKS5 (`127.0.0.1:8081`), com allow/deny e um modo "limited" (`codex-rs/network-proxy/README.md`) (só doc quanto às portas). É configurado por perfil de permissões no `config.toml` (mesmo arquivo).
- Linux: pilha TCP transparente dentro do namespace, com stub DNS privado que usa endereços sintéticos em `198.18.0.0/15` (`codex-rs/linux-sandbox/README.md`, `codex-rs/linux-sandbox/src/managed_tcp*.rs`).
- O app-server escuta por stdio, UDS e WebSocket (seção 3.1); a autenticação de conexão fica em `codex-rs/app-server-transport/src/connection_auth.rs`.

### 7.3 Egress por padrão

- O exportador padrão de métricas OTel é `Statsig` (`codex-rs/config/src/types.rs`, `impl Default for OtelConfig`, `metrics_exporter: OtelExporterKind::Statsig`). Em builds de release isso vira OTLP HTTP para `https://ab.chatgpt.com/otlp/v1/metrics`, com uma chave de cliente Statsig embutida no código; em builds debug fica desligado (`codex-rs/otel/src/config.rs`, linhas 10-37). Logs e traces OTel têm exportador `None` por padrão, e prompts e respostas não são logados por padrão (`log_user_prompt: false`, `log_agent_responses: false`) (`codex-rs/config/src/types.rs`).
- `analytics.enabled = false` desliga os analytics da OpenAI; `feedback.enabled = false` desliga o envio de feedback e a retenção de revisões do Guardian (`codex-rs/config/src/types.rs`, linhas 265-275).
- Avaliações Statsig por conta (`codex-rs/statsig/src/lib.rs`).

### 7.4 Supply-chain (lente REPO_ANALYSIS_PROTOCOL)

- `cargo-deny` na CI (`.github/workflows/cargo-deny.yml`) com `unknown-registry = "deny"`, `unknown-git = "deny"` e lista `allow-git` (`codex-rs/deny.toml`, linhas 339-349).
- 11 dependências por git no `Cargo.toml` do workspace, todas fixadas por `rev` (`codex-rs/Cargo.toml`).
- As actions de terceiros nos workflows estão fixadas por SHA de 40 caracteres (ex.: `actions/checkout@de0fac2e...`); as referências sem SHA são actions locais `./.github/actions/*` (`.github/workflows/*.yml`).
- `resolutions` no `package.json` da raiz fixam versões de dependências JS transitivas (`package.json`).
- O wrapper npm não tem `postinstall`: publica só `bin/codex.js` e resolve o binário em pacotes por plataforma (`codex-cli/package.json`, `codex-cli/bin/codex.js`).
- O instalador recomendado é um script baixado de chatgpt.com/codex (`install.sh` no Mac/Linux, `install.ps1` no Windows) e executado direto pelo shell (`README.md`).
- Assinatura de código macOS/Windows/Linux por actions locais (`.github/actions/linux-code-sign`, `.github/actions/setup-akv-pkcs11-codesigning`).
- Divulgação de vulnerabilidades via Bugcrowd (`SECURITY.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: OpenTelemetry (`codex-rs/otel/`, `codex-rs/otel-trace-websocket/`). Analytics com redutor de eventos, incluindo as ferramentas de colaboração (`codex-rs/analytics/src/reducer.rs`). `RUST_LOG` e `log_dir` para log em texto da TUI (`docs/install.md`). Traces de rollout com replay (`codex debug trace-reduce`, `codex-rs/cli/src/main.rs`).
- **Testes**: 1875 snapshots `.snap` (insta) e 1599 arquivos sob diretórios `test/`/`tests/` em `codex-rs/`. Muitos módulos têm arquivo `*_tests.rs` irmão (ex.: `codex-rs/linux-sandbox/src/*_tests.rs`). `cargo-nextest` via `just test` (`docs/install.md`). Testes de integração do app-server em `codex-rs/app-server/tests/suite/v2/`. Conformidade MCP em Python (`scripts/mcp_conformance/`). Benchmarks e2e do CLI (`codex-rs/cli/e2e_benches/`).
- **CI**: 28 workflows `.yml` em `.github/workflows/` (o diretório tem 31 entradas contando `Dockerfile.bazel`, `README.md` e `zstd/`); 129 arquivos em `.github/`. Cobre Bazel, rust-ci (rápido e completo, nextest por plataforma), release Rust (macOS provisionado, Windows), release do rusty_v8 e canário V8, SDKs Python/TS, codespell, blob-size-policy e CLA. Também fecha automaticamente PRs de contribuidores externos (`close-stale-contributor-prs.yml`) e faz triagem de issues por bot (`issue-deduplicator.yml`, `issue-labeler.yml`, `issue-translator.yml`).
- **Maturidade**: código grande e ativo. Não aceita PRs externos, só issues (`docs/contributing.md`). Vários recursos estão marcados como `[experimental]`/`EXPERIMENTAL` na CLI (app-server, remote-control, cloud, exec-server, migrate-nfs-db) (`codex-rs/cli/src/main.rs`).

## 9. Limitações e lacunas observadas

- **Documentação no repositório é rasa**: `docs/sandbox.md`, `docs/execpolicy.md`, `docs/skills.md`, `docs/agents_md.md` e a maior parte de `docs/config.md` são só links para developers.openai.com. O `SECURITY.md` remete os limites de segurança ao site.
- **Docs desatualizados em relação ao código**: o requisito "Windows 11 via WSL2" (`docs/install.md`) contradiz o suporte nativo a Windows no código e no README; `codex-rs/memories/README.md` aponta `codex-rs/core/src/memories/`, que não existe.
- **Partes fechadas**: app desktop, extensão de IDE e Codex Web não estão no repositório (seção 3.1). O controle remoto e os apps móveis dependem do backend do ChatGPT (seção 10).
- **Telemetria de métricas ligada por padrão** em release, com destino na infraestrutura da OpenAI (seção 7.3).
- **Contribuição externa de código bloqueada** (`docs/contributing.md`, `.github/workflows/close-stale-contributor-prs.yml`).
- **Build pesado**: Rust 1.99.1, just, dotslash e cargo-nextest (`docs/install.md`), Node 24.22.1 (`.nvmrc`), OpenSSL vendorizado (`codex-rs/app-server-transport/Cargo.toml`) e V8 por fork (`codex-rs/Cargo.toml`). Se o build local compila o V8 do fonte ou baixa um arquivo pré-compilado é [NÃO-VERIFICADO]; o fluxo `V8_FROM_SOURCE` aparece no workflow de release do rusty_v8 (`.github/workflows/rusty-v8-release.yml`).
- **Bubblewrap**: só Linux. Sem `libcap` via pkg-config, o build do crate `bwrap` falha (`codex-rs/bwrap/build.rs`); o modo transparent TCP depende do `bwrap` da distro (`codex-rs/linux-sandbox/README.md`).
- **Provedores**: a única API de fio suportada é a Responses API (`codex-rs/model-provider-info/src/lib.rs`).

## 10. Lentes executadas e skips

### Multiagente e subagentes (tema exigido)

- Ferramentas de colaboração expostas ao modelo: `spawn_agent`, `send_input`, `send_message`, `followup_task`, `resume_agent`, `wait_agent`, `close_agent` (`codex-rs/core/src/tools/handlers/multi_agents_spec.rs`) e `list_agents` (`codex-rs/analytics/src/reducer.rs`). Há duas gerações: namespace `multi_agent_v1` (`codex-rs/core/src/tools/handlers/multi_agents_spec.rs`, linha 14) e v2 com namespace `collaboration` (`codex-rs/core/src/tools/handlers/multi_agents_v2.rs`; constante nos testes em `codex-rs/core/tests/suite/agent_execution.rs`).
- Controle de agentes em `codex-rs/core/src/agent/control/` (spawn, budget, mailbox, delivery, interrupt, resume, root_handoff, user_authorization, watch) e `codex-rs/core/src/agent/host/`.
- Topologia pai/filho armazenável (`codex-rs/agent-graph-store/src/lib.rs`); papéis de agente configuráveis, com descoberta e carregamento (`codex-rs/agent-roles/src/`); quadro de mensagens com backends local, em memória e remoto (`codex-rs/message-board/src/lib.rs`, `codex-rs/agent-message-board-host/src/lib.rs`). `codex agents` abre uma central de comando de sessões (`codex-rs/cli/src/main.rs`).

### Celular e acesso remoto (tema exigido)

- `codex remote-control` gerencia o daemon do app-server com controle remoto ligado (`codex-rs/cli/src/main.rs`). O transporte faz enrollment, refresh e pareamento num relay em `chatgpt.com/backend-api/wham/remote/control/server` por WebSocket (`codex-rs/app-server-transport/src/transport/remote_control/protocol.rs`, linhas 228-253, e o teste na linha 314). O enrollment é persistido em SQLite (`codex-rs/app-server-transport/src/transport/remote_control/persistence.rs`).
- Clientes móveis: o app-server reconhece os nomes de cliente `codex_chatgpt_android_remote` e `codex_chatgpt_ios_remote` e reduz para eles os payloads grandes de `thread/resume` (`codex-rs/app-server/src/request_processors/thread_resume_redaction.rs`). O app móvel em si não está no repositório.
- Túnel SSH/TCP autenticado para um gateway "Cloud Portals" via HTTP/3 CONNECT (`codex-rs/tcp-tunnel/src/lib.rs`, subcomando oculto `tcp-tunnel` em `codex-rs/cli/src/main.rs`). Cliente remoto do app-server por WebSocket (`codex-rs/app-server-remote-client/Cargo.toml`).

### Lentes e método

- **Lente de repositório (REPO_ANALYSIS_PROTOCOL)**: executada por leitura estática (Read/Grep/Glob, `git ls-files`, `git log`, `head`/`sed`/`wc`). Nenhum código do alvo foi executado; nada de cargo/npm/pip/make.
- **Lente REA (binário/runtime)**: skip. Não há binário compilado no clone e a tarefa proíbe executar o alvo.
- **Lente mimic (API dinâmica/tráfego)**: skip. Exigiria rodar o CLI ou o app-server e observar o tráfego.
- **Delegação**: a leitura foi feita diretamente, sem subagentes, porque a conferência era pontual (um arquivo por afirmação do rascunho) e cabia numa única linha de trabalho. Um caminho foi bloqueado pela denylist local do harness (o crate de segredos do Codex): o conteúdo dele não foi lido e não há afirmação sobre ele.
- **Ponto de partida**: o rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/codex.md` (no zylos-next), que não tinha sido conferido. Cerca de 40 afirmações foram checadas no código. **14 foram corrigidas ou removidas**, e o item "[NÃO CONSTA NO RESUMO]" (celular) foi preenchido. Exemplos:
  1. "aplica patches usando tree-sitter e diffs unificados": errado. O formato é próprio (`*** Begin Patch`, `codex-rs/apply-patch/src/parser.rs`); o tree-sitter-bash só reconhece invocações de apply_patch em comandos shell (`codex-rs/apply-patch/src/invocation.rs`).
  2. "Code Mode ... dentro do próprio processo Rust, via gRPC/WebSockets": errado. Roda num processo separado, `codex-code-mode-host`, com gRPC sobre stdio ou TCP (`codex-rs/code-mode-host/src/lib.rs`).
  3. "Armazenamento seguro via keyring": incompleto. O padrão é o arquivo `auth.json`; o keyring é opcional (`codex-rs/config/src/types.rs`, linhas 153-163).
  4. "31 workflows": são 28 `.yml`. As 31 entradas incluem Dockerfile, README e um diretório (`.github/workflows/`).
  5. "O mesmo binário atua como CLI, servidor, aplicador de patches ou sandbox conforme argv[0]": exagerado. O despacho por argv cobre helpers (sandbox Linux/Windows/MXC, apply_patch, exec/fs helpers), não o modo servidor (`codex-rs/arg0/src/lib.rs`).

  Demais correções:
  - A citação de ratatui/crossterm apontava para `ansi-escape`/`cli`; o certo é `codex-rs/tui/Cargo.toml` (e o crossterm é fork).
  - "Mais de 100 crates" passou a 177 membros.
  - O "exige WSL2" foi reclassificado como doc desatualizado.
  - "Bwrap estático, idêntico em qualquer distro" foi matizado: o transparent TCP usa o bwrap da distro.
  - Node >=24.22.1 vem de `.nvmrc`, não de `package.json`.
  - "Compilar V8 do zero" passou a [NÃO-VERIFICADO].
  - O Guardian foi redefinido como revisor automático de aprovações (`auto_review`).
  - "cloud-tasks usando gRPC" foi restrito a `cloud-client`.

  Fatos que o rascunho omitia e foram acrescentados: métricas Statsig ligadas por padrão, provedores `gcp`/Bedrock, ausência de ACP/A2A, lista de hooks e o desvio do README de memórias.

## Funcionalidades marcantes

- **Sandbox nativo nas três plataformas, mantido no mesmo repositório**: perfis Seatbelt `.sbpl` (`codex-rs/sandboxing/src/seatbelt_base_policy.sbpl`); bubblewrap vendorizado, seccomp e pilha TCP transparente com DNS sintético no Linux (`codex-rs/vendor/bubblewrap/`, `codex-rs/linux-sandbox/src/managed_tcp_stack.rs`); sandbox Windows próprio com ACLs, DPAPI e runner elevado (`codex-rs/windows-sandbox-rs/src/`).
- **ExecPolicy em Starlark com exemplos que funcionam como testes no carregamento** (`match`/`not_match`), mais um checkpoint gerenciado `prompt-user` que nenhuma aprovação persistente satisfaz (`codex-rs/execpolicy/README.md`, `codex-rs/app-server/README.md`).
- **Revisor automático de aprovações (Guardian) em três gerações**, com quadro de evidências e revisores com inbox na v3 (`codex-rs/ext/guardian-v3/src/lib.rs`, `codex-rs/protocol/src/config_types.rs`).
- **Memória em duas fases com workspace versionado em git** e subagente de consolidação sem rede e sem aprovações (`codex-rs/memories/write/src/phase2.rs`, `codex-rs/memories/README.md`).
- **Code mode e plugins em V8 com sandbox, em processos dedicados**, via gRPC ou IPC limitado (`codex-rs/code-mode-runtime/Cargo.toml`, `codex-rs/code-mode-host/src/grpc_stdio.rs`, `codex-rs/plugin-host/src/lib.rs`).
- **Controle remoto pelo relay do ChatGPT com pareamento**, que já reconhece clientes Android/iOS (`codex-rs/app-server-transport/src/transport/remote_control/protocol.rs`, `codex-rs/app-server/src/request_processors/thread_resume_redaction.rs`).
- **Arquivos de plugin verificados por assinatura RSA-SHA256** antes da instalação (`codex-rs/plugin-archive-verification/src/archive_verification.rs`).
- **Conformidade de cliente MCP testada contra a suíte oficial fixada em commit** (`scripts/mcp_conformance/README.md`).
