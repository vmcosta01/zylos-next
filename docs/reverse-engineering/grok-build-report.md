# grok-build: descrição factual

**Alvo:** github.com/xai-org/grok-build, commit `2bdd1d6`.
**Clone lido (somente leitura):** `C:/Users/<usuario>/AppData/Local/Temp/claude/47e879206b499f3c/56bef4a6-839e-4b4f-b263-f6670fb1e8f7/scratchpad/repos/xai-org__grok-build`
**Data:** 2026-11-29.

Todos os caminhos são relativos à raiz desse clone. Nenhum código do repositório foi executado.

---

## 1. Identificação

- **Repositório e commit:** `xai-org/grok-build` @ `2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8` (2026-09-29, mensagem "Synced from monorepo").
  - O histórico público tem **1 commit**, ou seja, é um export achatado.
  - O rev do monorepo interno fica em `SOURCE_REV`, e o mecanismo é descrito em `README.md:31-35`.
- **Licença:** Apache-2.0 para o código próprio (`LICENSE`, `README.md:127-140`).
  - O código de terceiros mantém a licença original e está listado em `THIRD-PARTY-NOTICES`, com 18.925 linhas.
  - Há ports de openai/codex (Apache-2.0) e de sst/opencode (MIT), atribuídos em `crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md`.
- **Linguagem:** Rust, toolchain `1.94.0` fixada em `rust-toolchain.toml`.
  - Há também `.proto` em `crates/codegen/xai-grok-tools-api/proto/grok-tools.proto`.
  - Há JS do pacote npm (`crates/codegen/xai-grok-pager/npm/grok/`) e scripts `.sh`, `.ps1` e `.py` auxiliares.
- **Tamanho** (medido com `git ls-files`):

  | métrica | valor |
  |---|---|
  | arquivos versionados | 4.487 |
  | arquivos `.rs` | 3.689 |
  | linhas de Rust | cerca de 2,0 milhões |
  | crates em `crates/codegen/` | 89 |
  | crates em `crates/common/` | 12 |
  | crates em `crates/build/` | 1 |
  | crates em `prod/mc/` | 1 |
  | crates vendorizados em `third_party/` | 4 |
  | pacotes no `Cargo.lock` | 1.357 |

- **Versões declaradas:** `xai-grok-pager-bin` está em `1.0.45` (`crates/codegen/xai-grok-pager-bin/Cargo.toml:3`) e o pacote npm `@xai-official/grok` em `0.1.220-alpha.4` (`crates/codegen/xai-grok-pager/npm/grok/package.json:3`).

## 2. Propósito e público

- **O que é:** um agente de código com IA para terminal, uma TUI em tela cheia. Ele entende o codebase, edita arquivos, executa shell, busca na web e gerencia tarefas longas. Funciona de três modos: interativo, headless (scripts e CI) ou embutido em editor via Agent Client Protocol (ACP) (`README.md:13-17`).
- **Para quem:** desenvolvedores que usam o CLI `grok` com modelos da xAI. O endpoint padrão é `https://api.x.ai/v1` (`crates/codegen/xai-grok-config/src/endpoints.rs:270`).
- **Recortes enterprise e de frota:** `requirements.toml` com allowlist de modelos e pins de política (`crates/codegen/xai-grok-config/src/config_requirements.rs`), instalador `install-enterprise.{sh,ps1}` em `crates/codegen/xai-grok-pager/scripts/`, e times ZDR [ver §7].
- **Natureza do repositório:** espelho de transparência de fonte. Contribuições externas não são aceitas (`CONTRIBUTING.md`, `README.md:122-125`).

## 3. Arquitetura e stack

### Camadas (de cima para baixo)

1. **Composition root e binário:** `crates/codegen/xai-grok-pager-bin/src/main.rs`, mais `agent_command.rs`.
   - Gera o binário `xai-grok-pager`, que a distribuição oficial chama de `grok` (`README.md:81`).
   - Usa jemalloc em unix (`main.rs`, bloco `jemalloc_malloc_conf`).
   - Despacha para a TUI ou para o runtime: `run_headless` e `run_leader` de `xai_grok_shell::agent::app`.
2. **TUI:** `crates/codegen/xai-grok-pager` (scrollback, prompt, modais), com renderização em `xai-grok-pager-render`, variante `xai-grok-pager-minimal` e widgets `xai-ratatui-textarea` e `xai-ratatui-inline`. A stack é ratatui, pelo nome dos crates [NÃO-VERIFICADO na versão].
3. **Runtime do agente:** `crates/codegen/xai-grok-shell`, com `src/agent/`, `src/session/`, `src/leader/`, `src/relay/`, `src/remote/`, `src/sampling/`, `src/plugin/`, `src/upload/` e outros.
   - **Leader/follower:** um leader por máquina mantém o estado do agente (`MvpAgent`) e persiste em `~/.grok/`. Os clientes (TUI, IDE, headless) falam com ele via ACP sobre IPC (`xai-grok-shell/src/leader/mod.rs`, docs do topo).
   - **Transporte do leader:** Unix domain socket em unix e named pipe no Windows (`xai-grok-shell/src/leader/transport.rs:3-8,46-47`).
   - **Modos de entrada:** `stdio`, `serve` (WebSocket com `--bind` e `--secret`), `headless` (com relay `--grok-ws-url`) e `leader` (`crates/codegen/xai-grok-pager/docs/user-guide/15-agent-mode.md`).
4. **Agente e prompts:** `crates/codegen/xai-grok-agent`. O builder resolve a base `https://api.x.ai/v1` (`src/builder.rs:3019,3137`). Os templates de prompt são ofuscados por XOR (`scripts/encrypt_templates.py`, que gera `src/prompt/prompt_encrypted.rs`).
5. **Chamada ao modelo:** `crates/codegen/xai-grok-sampler`.
   - Módulos: `client.rs`, `stream/`, `retry.rs`, `request_compression.rs`, `prewarm.rs`, `doom_loop.rs` e `doom_loop_recovery.rs` (detecção e recuperação de loop), `sampling_log.rs`, `metrics.rs`.
   - Tipos ficam em `xai-grok-sampling-types`.
   - O cliente HTTP usa um fork de `async-openai` via `[patch.crates-io]` (`Cargo.toml:3-4`), o que indica wire format compatível com OpenAI [inferência pela dependência].
   - Modelos customizados entram em `[model.<name>]` no `config.toml` (`docs/user-guide/11-custom-models.md`).
6. **Ferramentas:** `crates/codegen/xai-grok-tools`, com `src/implementations/*` e `src/bridge.rs`.
   - A API gRPC fica em `xai-grok-tools-api/proto/grok-tools.proto`, serviço `GrokToolsService`: `ExecuteTool`, `ExecuteToolStream`, `ListTools`, `GetToolInfo`, `Enable/DisableTool`, `Set/Get/ResetToolOptions`, `SetToolOverride`, `Set/GetSystemReminders`, `Set/GetTruncationConfig`, `GetSystemPrompt`, `GetAgentInfo` e outros.
   - Base comum em `crates/common/xai-tool-protocol`, `xai-tool-runtime` e `xai-tool-types`.
7. **Workspace do host:** `crates/codegen/xai-grok-workspace`. O cabeçalho de `src/lib.rs` diz "FS, VCS, permissions, tool config, and subsystem wiring".
   - Módulos: `file_system/`, `git_odb.rs`, `session/` (checkpoints, git), `permission/`, `sandbox/`, `folder_trust.rs`, `hub*.rs` (servidor de hub), `mcp.rs`, `plugins.rs`, `upload/`, `export_github.rs`.
   - Tipos em `xai-grok-workspace-types`.
8. **Transversais:**
   - config: `xai-grok-config` e `xai-grok-config-types`
   - sandbox: `xai-grok-sandbox`
   - permissões: `xai-grok-permission-rules`
   - hooks: `xai-grok-hooks`
   - MCP: `xai-grok-mcp`
   - ACP: `xai-acp-lib`
   - telemetria: `xai-grok-telemetry` e `xai-grok-otel`
   - auth: `xai-grok-auth` e `xai-grok-login`
   - update: `xai-grok-update`
   - crash: `xai-crash-handler`

### Fluxo de um turno

O encadeamento abaixo foi montado a partir de nomes de módulo e docs. **[NÃO-VERIFICADO linha a linha]**

1. O prompt entra pela TUI ou pelo cliente ACP.
2. Passa pela sessão ACP (`xai-grok-shell/src/session/acp_session.rs`) e pelo hook `UserPromptSubmit` (`xai-grok-hooks/src/event.rs:84`).
3. O sampler faz o streaming até o endpoint.
4. A resposta traz uma tool call, que dispara o hook `PreToolUse`. Esse hook pode reescrever o input (`updatedInput`).
5. As regras de permissão decidem (`xai-grok-permission-rules`, com modos e `--allow`/`--deny` em `docs/user-guide/14-headless-mode.md`).
6. A ferramenta roda (`xai-grok-tools`), com sandbox por subprocesso quando ativo.
7. Dispara `PostToolUse` ou `PostToolUseFailure`.
8. O resultado volta ao modelo. A persistência é incremental em `updates.jsonl` e `chat_history.jsonl` (`acp_session.rs:1429`; `acp_session_impl/interjection.rs:224`).

## 4. Funcionalidades principais

- **Ferramentas próprias** (`crates/codegen/xai-grok-tools/src/implementations/grok_build/`):
  - `bash`, `read_file`, `list_dir`, `grep`, `search_replace`, `todo`
  - `task`, `task_output`, `kill_task`, `monitor`, `scheduler`, `workflow`
  - `web_fetch`, `web_search`, `lsp`
  - `ask_user_question`, `enter_plan_mode`, `exit_plan_mode`, `update_goal`, `send_subagent_message`, `send_feedback`
  - `image_gen`, `image_edit`, `video_gen`
  - stubs `deploy_app`, `app_builder` e `init_or_update_app`, ativos só sob a feature `app-builder` (`deploy_app_stub.rs:1-3`)
- **Variantes de toolset:** `grok_build_concise/` e `grok_build_hashline/`; ports `codex/` (`apply_patch`, `grep_files`, `list_dir`, `read_file`) e `opencode/` (`bash`, `edit`, `glob`, `grep`, `read`, `skill`, `todowrite`, `write`). Tudo em `xai-grok-tools/src/implementations/`.
- **Modo headless e scripting:** `-p`, `--output-format` (plain, json, streaming-json, streaming-messages-json), `--tools`, `--disallowed-tools`, `--max-turns`, `--effort`, `--permission-mode`, `--resume`, `--continue`, `--fork-session` (`docs/user-guide/14-headless-mode.md`).
- **Agente ACP e IDE:** subcomandos `grok agent` stdio, serve, headless e leader (`docs/user-guide/15-agent-mode.md`). Biblioteca em `crates/codegen/xai-acp-lib`, dependência `agent-client-protocol 0.10.4` com feature `unstable` (`Cargo.toml:123`).
- **Subagentes e personas:** agentes em `.grok/agents/*.md` e personas `.toml`, com modo de isolamento por worktree (`docs/user-guide/16-subagents.md`). Resolução em `xai-grok-subagent-resolution`, código em `xai-grok-shell/src/agent/subagent/`.
- **Sessões:** em `~/.grok/sessions/<encoded-cwd>/<session-id>/`, com id UUIDv7. Suportam resume, fork (opcionalmente em worktree), rename com auto-título e `/rewind` (`docs/user-guide/17-sessions.md`). A busca de sessões fica em `xai-grok-session-search`.
- **Checkpoints e rewind:** `xai-grok-workspace/src/session/checkpoint.rs` e `checkpoint_store.rs`. O espelho em disco fica em `<cwd>/.grok/rewind-checkpoints/<session_id>/checkpoint-<n>.json`, atrás da flag `workspace_rewind_durable`. O rewind acontece em processo (`checkpoint_store.rs`, docs do topo).
- **Compactação de contexto:** `xai-grok-shell/src/session/compaction*.rs` e `crates/common/xai-grok-compaction`, com hooks `PreCompact` e `PostCompact`.
- **Memória entre sessões:** ver §6.
- **Grafo de código:** `xai-codebase-graph`, que faz definições e referências via tree-sitter, indexação incremental, rayon e mmap (`src/lib.rs`, docs do topo).
- **Worktree rápida:** `xai-fast-worktree`, worktree git por clonagem CoW (`src/lib.rs`, docs do topo).
- **`grok clone` e daemon "grove":** clone raso, atrás das flags `GROK_GROVE` e `[clone] enabled` (`docs/user-guide/27-grok-clone.md`).
- **Workflows:** `xai-workflow` (`engine.rs`, `journal.rs`, `run.rs`, `validate.rs`), com descoberta em `.grok/workflows/` e `~/.grok/workflows/` (`docs/user-guide/09-plugins.md`).
- **Voz:** `xai-grok-voice`, só ditado. É um cliente STT em streaming da xAI, com captura de microfone em subprocesso no macOS e no Linux (`src/lib.rs`, docs do topo).
- **Mermaid para SVG:** `xai-grok-mermaid` mais o vendorizado `third_party/mermaid-to-svg`, `dagre_rust` e `graphlib_rust`.
- **Outros recursos:**
  - dashboard: `xai-grok-dashboard-store`, `docs/user-guide/23-dashboard.md`
  - status line: `xai-grok-status-line`
  - modo plano: `docs/user-guide/19-plan-mode.md`
  - tarefas em background: `20-background-tasks.md`
  - temas: `06-theming.md`
  - feedback: `xai-grok-feedback`
  - anúncios: `xai-grok-announcements`
- **Interop com outros agentes:**
  - listagem somente leitura, só de metadados, de sessões de outros agentes de código (`xai-grok-foreign-sessions/src/lib.rs`)
  - migração de agente externo (`xai-grok-external-agent-migration`)
  - importação de configuração Claude (`xai-grok-shell/src/claude_import.rs`)
  - leitura de `.claude/settings.json` nas permissões (`xai-grok-permission-rules/src/claude_settings.rs`)

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP (cliente):** `crates/codegen/xai-grok-mcp`, com `rmcp = "3.4"` (`Cargo.toml:10`).
  - Transportes: stdio (`TokioChildProcess`) e streamable HTTP/SSE (`src/lib.rs`, docs do topo; `docs/user-guide/07-mcp-servers.md`).
  - OAuth via navegador (`oauth.rs`), credenciais em `$GROK_HOME/mcp_credentials.json` (`credentials.rs`) e elicitation (`elicitation.rs`).
  - CLI `grok mcp` com list, add e remove.
  - Há um transporte MCP sobre ACP (`acp_transport.rs`).
  - Divergência observada: o comentário de `src/lib.rs` fala em "rmcp 2.1", mas o `Cargo.toml` declara 3.4.
  - Não encontrei o grok atuando como **servidor** MCP [NÃO-VERIFICADO]. Existe o crate `crates/common/xai-computer-hub-mcp-adapter`, cujo papel não conferi [NÃO-VERIFICADO].
- **ACP (servidor):** `grok agent stdio` e `grok agent serve` expõem o agente via Agent Client Protocol, por stdio ou WebSocket com segredo (`docs/user-guide/15-agent-mode.md`; `xai-acp-lib`).
- **gRPC de ferramentas:** `GrokToolsService` (`xai-grok-tools-api/proto/grok-tools.proto`).
- **Skills:** `SKILL.md` em `.grok/skills/`, `.agents/skills/` e `~/.grok/skills/`. Também lê diretórios `.claude/` e `.cursor/` por padrão, o que se desliga por `[compat.<vendor>]`. Tem `/create-skill` (`docs/user-guide/08-skills.md`).
- **Plugins e marketplace:** `grok plugin install <source> [--trust]`, `list` e `uninstall`.
  - Um plugin pode trazer hooks, servidores MCP, skills, servidores LSP e agentes.
  - Agentes de plugin não podem declarar `mcpServers`, hooks nem `bypassPermissions` (`docs/user-guide/09-plugins.md`).
  - Código em `xai-grok-plugin-marketplace` e `xai-grok-shell/src/plugin/`.
- **Hooks:** do tipo comando ou HTTP, em `~/.grok/hooks/*.json`, `<projeto>/.grok/hooks/*.json` (exige trust) e no `config.toml`. Há "enforced hooks" por política (`docs/user-guide/10-hooks.md`).
  - Eventos, por `xai-grok-hooks/src/event.rs:79-175`: `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PermissionDenied`, `Stop`, `StopFailure`, `StopCancelled`, `Notification`, `SubagentStart`, `SubagentStop`, `SubagentEnd`, `PreCompact`, `PostCompact`, `SessionEnd`.
  - Compatibilidade com hooks do Cursor (doc citada).
- **Regras de projeto e instruções:** `docs/user-guide/12-project-rules.md` [conteúdo NÃO-VERIFICADO no código].
- **LSP:** a ferramenta `lsp` em `implementations/grok_build/lsp` e `implementations/lsp`.
- **Backends de modelo:** customizáveis por `[model.<name>]`, com headers, query params e resolução de credencial (`docs/user-guide/11-custom-models.md`). A base é sobrescrevível por `GROK_XAI_API_BASE_URL` e `GROK_CLI_CHAT_PROXY_BASE_URL` (`xai-grok-config/src/endpoints.rs:271-275`).

## 6. Estado, persistência e memória

- **Raiz de estado:** `~/.grok/`, sobrescrevível por `GROK_HOME` (`docs/user-guide/17-sessions.md`).
- **Configuração:** `~/.grok/config.toml` (usuário), `.grok/config.toml` (repositório, na cadeia de cwd até a raiz git), `requirements.toml` (política, com maior precedência), `~/.grok/pager.toml` (UI) e `~/.grok/settings.json`. A precedência documentada é requirements, depois env, depois repo, depois usuário (`docs/user-guide/07-mcp-servers.md`, `05-configuration.md`, `26-config-reference.md`).
- **Sessões:** `~/.grok/sessions/<encoded-cwd>/<session-id>/`, com `updates.jsonl` (replay para resume e rewind) e `chat_history.jsonl` (`xai-grok-shell/src/session/acp_session.rs:1429`). Há um journal SQLite compartilhado em `xai-sqlite-journal` [uso exato NÃO-VERIFICADO].
- **Memória, com dois pipelines isolados** (`crates/codegen/xai-grok-memory/src/lib.rs`, docs do topo):
  - **Legado:** `~/.grok/memory/MEMORY.md` global e `~/.grok/memory/<blake3(cwd)[..16]>/MEMORY.md`, mais `sessions/YYYY-MM-DD-<slug>-<sid8>.md`.
  - **v2:** `~/.grok/memory-v2/` com `topics/` (notas curadas), `observations/_inbox/` (fatos novos) e um `MEMORY.md` gerado (`v2.rs`, `v2_capture.rs`, `v2_consolidation.rs`).
  - **Busca:** SQLite com FTS5 (`rusqlite 0.37` bundled) e vetores via `sqlite-vec` `=0.1.7-alpha.2` (`xai-grok-memory/Cargo.toml:29-34`). Módulos de embedding com retry e backoff (`embedding.rs`), MMR (`mmr.rs`), expansão de consulta (`query_expansion.rs`), chunker e watcher de arquivo para reindexação.
  - **Consolidação "Dream":** `dream.rs`, `batch_dream*.rs` e `/dream`. Também há `/flush`, `/remember` (grava após confirmação no painel) e forget best-effort (`docs/user-guide/13-memory.md`).
  - **Default:** `[memory] enabled` e `[memory_v2] enabled` vêm **desligados**. O force-disable é `--no-memory` ou `GROK_MEMORY=0` (`docs/user-guide/13-memory.md`).
- **Credenciais:** `~/.grok/auth.json` em texto puro com `0o600` em unix (`xai-grok-login/src/storage.rs:240,294`; `device_code.rs:177`) e `$GROK_HOME/mcp_credentials.json` para MCP.
- **Trust:** `~/.grok/trusted_folders.toml`, um store unificado que cobre MCP, LSP, hooks, instruções e skills de projeto (`docs/user-guide/10-hooks.md`; `xai-grok-workspace/src/folder_trust.rs`).
- **Controle de concorrência:** `xai-grok-file-lock` e `dream_lock.rs`. O rastreio de hunks editados fica em `xai-hunk-tracker`. A escrita atômica fica em `xai-grok-config/src/fs_atomic.rs`.

## 7. Segurança, isolamento e supply-chain

Achados da lente REPO_ANALYSIS_PROTOCOL, executada por `agente-avaliador-repo` e conferida por amostragem em §10.

**Isolamento**

- **Sandbox:** `xai-grok-sandbox` usa o crate `nono` (Landlock no Linux, Seatbelt no macOS) mais seccomp por subprocesso.
  - A rede do processo pai fica aberta por design: o agente precisa da API.
  - Os perfis `.sbpl` foram copiados verbatim do Codex CLI (`base.sbpl:15-16`, com `(deny default)` na linha 25).
  - **Sem sandbox de kernel no Windows** (`xai-grok-sandbox/Cargo.toml:52-58`; `command/detect.rs:171-218`).
  - O pin exato `nono = "=0.53.0"` (`xai-grok-sandbox/Cargo.toml:44`) tem comentário sobre um bypass histórico ligado à ordem de regras do nono (mover um arquivo e depois lê-lo), cujo e2e "self-skips in CI" (`Cargo.toml:34-37`).
- **Egress proxy:** `xai-grok-egress-proxy/src/lib.rs:3-4` diz textualmente que o proxy **não confina** a rede dos filhos sozinho.
- **Permissões:** `xai-grok-permission-rules` divide comandos bash e avalia risco (`bash_command_splitting.rs`, `exec_risk.rs`, `env_risk.rs`), além de `managed_policy/` e `folder_trust`. Lê `.claude/settings.json` (`claude_settings.rs`).
- **Hooks:** são fail-open por padrão (`xai-grok-hooks/src/lib.rs`, docs do topo). Hooks de projeto só rodam com folder-trust (`trust.rs`).

**Auth, TLS e telemetria**

- **Auth:** OAuth 2.1 com PKCE (`xai-grok-auth/src/config.rs:109`), device code, API key em `XAI_API_KEY` e modo `--legacy`. A credencial fica em texto puro e não há dependência de keyring.
- **TLS:** `xai-grok-extra-ca` combina raízes do SO, raízes Mozilla e o opcional `GROK_EXTRA_CA_BUNDLE`. O `clippy.toml` proíbe `reqwest::Client::new` cru para forçar essa política.
- **Telemetria:** Mixpanel, Sentry, OTel e upload de trace de sessão para GCS (`xai-grok-shell/src/upload/gcs.rs:94`).
  - No build a partir do fonte, os endpoints vêm vazios (`xai-grok-telemetry/src/config.rs:175-177`).
  - A resolução do modo inclui `remote_settings`, ou seja, o servidor pode ligar quando nada local fixa o modo. O default é `Disabled` e o opt-out é `DISABLE_TELEMETRY=1` (`xai-grok-shell/src/agent/config.rs:1855-1880`).

**Supply-chain**

- **Auto-update e instalador:** não há checksum nem assinatura do binário.
  - O próprio código diz: "downloads are verified by a smoke test, not a checksum" (`xai-grok-update/src/version.rs:27-28`, conferido pelo coordenador).
  - O smoke test executa o binário baixado (`auto_update.rs:1501,1590`, segundo a lente; não reconferido).
  - `install.sh` não verifica hash. `install.ps1` verifica só o MinGit, por sidecar `.sha256` da mesma origem.
- **Instalação oficial por pipe:** o script remoto vai direto para o shell, `install.sh` encadeado no bash e `install.ps1` no iex (`README.md:46-47`). O `postinstall` do npm executa node (`npm/grok/package.json`, `bin/postinstall.js`).
- **Build com rede:**
  - O release de `xai-grok-shell/build.rs:94-118` baixa o ripgrep 15.0.0 **sem verificação de hash** e o embute. A base é sobrescrevível por `GROK_SHELL_RG_DOWNLOAD_BASE` (conferido em `build.rs:92-95`).
  - `xai-grok-tools/build.rs:116-150` baixa o `fd` **com** sha256 fixado.
  - `bin/protoc` (DotSlash) fixa sha256 para macOS-arm64 e Linux, sem entrada para Windows.
- **Dependências:**
  - 1.357 pacotes no lock: 1.246 do crates.io, 4 de git e cerca de 107 do workspace [NÃO-VERIFICADO um a um].
  - `[patch.crates-io] async-openai` aponta para `github.com/our-forks/async-openai` no rev `95b52ebd…` (`Cargo.toml:3-4`, conferido). O dono da org e o diff contra o upstream ficaram [NÃO-VERIFICADO].
  - Também vem de git `helix-editor/nucleo`.
- **Export incompleto:** `.cargo/config.toml` e `clippy.toml` citam Bazel (`MODULE.bazel`, `bazel/lint/linters.bzl`) e `third_party/ffmpeg`, que não estão no clone. `third_party/README.md` lista `nfsserve` e `fuser`, ausentes.
- **Divulgação de vulnerabilidade:** HackerOne (`SECURITY.md`).

**Severidades atribuídas pela lente**

| severidade | risco |
|---|---|
| ALTA | update e instalador sem verificação de integridade |
| ALTA | instalação por pipe |
| ALTA | sem sandbox de kernel no Windows |
| MÉDIA | credencial em texto puro |
| MÉDIA | ripgrep sem hash no build |
| MÉDIA | telemetria ligável remotamente |
| MÉDIA | hooks fail-open e config vinda do repo |
| MÉDIA | export não reproduzível |
| BAIXA-MÉDIA | fork git de `async-openai` |
| INFO | prompts ofuscados por XOR |

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade:**
  - `xai-grok-otel`: OTLP com headers por `OTEL_EXPORTER_OTLP_HEADERS` e `GROK_INTERNAL_OTLP_HEADERS` (`xai-grok-config/src/endpoints.rs:260-268`).
  - `xai-grok-telemetry`: `events/` cobre prompt, tool, git, mcp, permission, memory e outros.
  - `xai-tracing`, mais `sampling_log.rs` e `span_timing.rs` no sampler e `waterfall.rs` no shell.
  - `xai-crash-handler`, que grava `last-crash.bin` localmente.
  - Perfil de heap via jemalloc (`xai-grok-shell/src/heap_profile`).
- **Testes** (contagem da lente, por grep):

  | métrica | valor |
  |---|---|
  | atributos `#[test]` / `#[tokio::test]` | cerca de 35.768 |
  | arquivos `.rs` em `*/tests/` | 472 |
  | `.snap` | 12 |
  | arquivos em `benches/` | 15 |
  | `proptest` | 0 |

  - Há e2e por PTY com cenários YAML (`crates/codegen/xai-grok-pager-pty-harness`, 335 arquivos) e helpers de ACP (`xai-grok-test-support`).
- **CI:** não há CI pública (sem `.github/` nem equivalente). Os comentários citam CI, merge queue e Bazel internos. O README diz que o Windows é "best-effort and not currently tested from this tree" (`README.md:72-73`).
- **Lints:** o `clippy.toml` proíbe `reqwest` cru, `canonicalize` cru, `home_dir` e `Command::spawn` cru (este último obriga `ProcessScope::enroll`). O próprio arquivo admite que essas proibições valem só para `cargo clippy`.
- **`unsafe`:** cerca de 1.118 ocorrências, das quais cerca de 508 são `env::set_var` (exigência da edition 2024), com 342 comentários `// SAFETY`.
- **Maturidade:** produto interno grande (89 crates em codegen), com `xai-grok-shell/CHANGELOG.md` de mais de 2.274 linhas e versão de binário `1.0.45`, publicado como espelho somente leitura.

## 9. Limitações e lacunas observadas

- **Não reproduzível a partir do clone:** o pipeline de release faltante (Bazel, ffmpeg, nfsserve, fuser; ver §7) e o build exige DotSlash (`README.md:60-67`).
- **Windows:** sem sandbox de kernel, `bin/protoc` sem entrada para Windows, build "não testado" e `0o600` sem efeito equivalente. Não encontrei código de ACL [NÃO-VERIFICADO].
- **Recursos atrás de flag ou stub:** app-builder e deploy (`*_stub.rs`), memória (default off), rewind durável (`workspace_rewind_durable`) e grove/clone.
- **Recurso incompleto:** "Re-seeding the live trackers from the cache is not yet wired" (`xai-grok-workspace/src/session/checkpoint_store.rs`, docs do topo).
- **Dívida declarada:**
  - 128 marcadores `TODO` em `.rs`.
  - Ocorrências de `todo!`/`unimplemented!` concentradas em `xai-grok-tools/src/implementations/grok_build/task_output/mod.rs` (12) e `xai-grok-tools/src/bridge.rs` (4), entre outros. Não separei teste de produção [NÃO-VERIFICADO].
  - `--at <turn>` em `/fork` "not supported in this version" (`docs/user-guide/17-sessions.md`).
- **Doc desatualizada em relação ao código:** `xai-grok-mcp/src/lib.rs` cita rmcp 2.1, mas o `Cargo.toml` usa 3.4. `third_party/README.md` lista crates ausentes.
- **Prompts de sistema:** só ofuscados (XOR) e não legíveis diretamente, o que limita a auditoria do comportamento do agente sem rodar o script.
- **Sem conteúdo mapeado:** 12 crates em `crates/common/` (computer-hub, interjection, message-delivery e outros) e partes de `xai-grok-workspace` (hub server, publish, upload) foram só listados, sem análise de conteúdo [NÃO-VERIFICADO].

## 10. Lentes executadas e skips

| lente | status | justificativa e artefato |
|---|---|---|
| **REPO_ANALYSIS_PROTOCOL** (`agente-avaliador-repo`) | **EXECUTADA** | Análise só por leitura (Read, grep, git) de supply-chain, segurança, testes e CI. Consultou o threat-db (`~/.claude/threat-db.yaml`, 0 ocorrências de grok/xai-org/grok-build). As alegações dela foram conferidas por amostragem: `version.rs:27-28`, `xai-grok-shell/build.rs:92-95`, `Cargo.toml:1-4`, `egress-proxy/src/lib.rs:1-7`, todas batendo. O resto de §7 e §8 vem da lente sem reconferência linha a linha. |
| **Mapa de arquitetura e funcionalidades** | **EXECUTADO PELO COORDENADOR (desvio)** | O subagente Explore delegado falhou com "Concurrent subagent limit reached". As §3-§6 e §9 foram mapeadas diretamente pelo coordenador, lendo `README.md`, `docs/user-guide/*.md` e cabeçalhos e módulos dos crates. Parte das afirmações vem da documentação do usuário, que descreve o comportamento mas não é código; onde não houve âncora em código, está marcado. |
| **REA** (reverse-engineer-anything) | **SKIP** | Nenhum binário distribuído foi baixado nem analisado. O alvo é código-fonte, e baixar e executar o binário contrariaria a restrição de não executar código do alvo. |
| **mimic** (API dinâmica e tráfego) | **SKIP** | Não há API viva a capturar sem instalar, autenticar e rodar o CLI contra `api.x.ai`, o que está fora do escopo e da restrição. |
| **Auditoria isolada deste relatório** | **NÃO EXECUTADA** | juiz≠gerador: este documento não passou por auditor contexto-zero. Recomenda-se rodá-lo antes de usar como base do plano. |
