# goose / oi-kit: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/block/goose` (o `Cargo.toml` declara `repository = "https://github.com/aaif-goose/goose"`) @ `8c075f52d5142f95a274ff8e737705682dd3a7dc` (commit de 2026-12-01 11:21:55 +0000).
> Clone lido: `C:/Users/<usuario>/espectro-repos/goose` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/blog/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | "Open Intelligence Kit (oi-kit) and goose": oi-kit é o conjunto de crates Rust reutilizáveis, goose é o agente completo construído com ele | `README.md` |
| Versão | workspace 1.61.0; app desktop `goose-app` 1.61.0; crates oi-kit em `0.1.0-alpha.16` | `Cargo.toml` (`[workspace.package]`), `ui/desktop/package.json`, `crates/oi-kit-local-inference/Cargo.toml` |
| Licença | Apache-2.0 | `LICENSE`, `Cargo.toml` (`license = "Apache-2.0"`) |
| Autoria / governança | `authors = ["AAIF <ai-oss-tools@block.xyz>"]`; projeto da Agentic AI Foundation (AAIF) na Linux Foundation (só doc) | `Cargo.toml`, `README.md`, `GOVERNANCE.md` |
| Resíduo do nome Block | o diretório de config/dados ainda usa `top_level_domain`/`author` = "Block" "por compatibilidade com instalações existentes" | `crates/goose-mcp/src/lib.rs` (`APP_STRATEGY`) |
| Linguagens | Rust (núcleo; toolchain mínima 1.95.0), TypeScript/TSX (desktop Electron, cliente ACP, docs), JavaScript (automação `buzz/`), Python e Kotlin só como bindings/exemplos de `oi-kit-bindings` | `Cargo.toml`, `rust-toolchain.toml`, `ui/desktop/package.json`, `crates/oi-kit-bindings/` |
| Tamanho | 2628 arquivos versionados: 643 `.rs`, 365 `.md`, 347 `.tsx`, 272 `.ts`, 284 `.png`. Por diretório: documentation 867, crates 862, ui 662, .github 52 | `git ls-files` (medido) |
| LOC Rust por crate | goose ≈189,5 mil; oi-kit-provider-types ≈35,2 mil; goose-cli ≈25,8 mil; oi-kit-agent ≈18,8 mil; oi-kit-providers ≈18,7 mil; oi-kit-local-inference ≈10,4 mil; goose-mcp ≈6,3 mil; goose-acp-types ≈3,5 mil; oi-kit-bindings ≈3,0 mil; goose-roaming ≈2,7 mil; demais < 1,2 mil | `git ls-files crates/<x> \| grep .rs \| xargs cat \| wc -l` (medido) |
| Histórico | clone raso (1 commit); cadência não medível pelo git | `git log` |

## 2. Propósito e público

- goose: "general-purpose agent for coding, research, writing, automation, and data analysis", com app desktop (macOS, Linux, Windows) e CLI, ferramentas e dados via MCP (só doc: `README.md`, seção "Use goose").
- oi-kit: componentes Rust para compor um agente a partir de "state machine, operations, tools, model providers, and context management"; a aplicação hospedeira é dona da interface, das políticas e do armazenamento. Declarado como alpha (só doc: `README.md`, seção "Build with oi-kit"). Também pode ser usado como backend de agente para outra aplicação via ACP (`README.md`).
- Público: desenvolvedores (uso do agente e construção de agentes com oi-kit). O fluxo de contribuição exige issue "Ready" no board antes de PR externo (`AGENTS.md`, "Contribution Workflow").
- Só `goose`/`goose-cli` não têm API pública estável; os crates oi-kit publicados são os marcados `version_group = "oi-kit"` em `release-plz.toml` (`AGENTS.md`).

## 3. Arquitetura e stack

### 3.1 Workspace Rust (`crates/*`)
| crate | papel (conferido no código) |
|---|---|
| `goose` | agente completo: módulos `acp`, `agents`, `config`, `context_mgmt`, `dictation`, `gateway`, `goose_apps`, `hooks`, `permission`, `plugins`, `recipe`, `scheduler`, `security`, `session`, `skills`, `slash_commands`, `tool_inspection` etc. (`crates/goose/src/lib.rs`) |
| `goose-cli` | binário `goose` (`crates/goose-cli/src/main.rs`, subcomandos em `crates/goose-cli/src/cli.rs`) |
| `goose-mcp` | servidores MCP embutidos: autovisualiser, computer-controller (com peekaboo no macOS), memory, tutorial (`crates/goose-mcp/src/lib.rs`, `Cargo.toml` feature `bundled-mcp`) |
| `goose-roaming` | transporte P2P sobre iroh (ver §5) (`crates/goose-roaming/src/lib.rs`) |
| `goose-acp-types`, `goose-acp-macros` | tipos e macros das requisições/notificações ACP customizadas (`crates/goose/src/lib.rs` reexporta `custom_notifications`, `custom_requests`) |
| `oi-kit-agent` | máquina de estados e operações: `machine`, `operation`, `tool_approval`, `action_required_manager`, `compaction`, `subagent`, `steer`, `max_turns`, `final_output`, `skills`, `slash_command`, `bang_command`, `mcp`, `tool_visibility` (`crates/oi-kit-agent/src/lib.rs`) |
| `oi-kit-providers`, `oi-kit-provider-types` | provedores de modelo (Anthropic, OpenAI, Google, Databricks, Snowflake, OpenRouter, Ollama, Azure Foundry, local_inference, live/voz) + provedores declarativos em JSON (`crates/oi-kit-providers/src/`, 57 arquivos em `src/declarative/definitions/`) |
| `oi-kit-context-management` | compactação de conversa: `summarize` e `compact` (`crates/oi-kit-context-management/src/lib.rs`) |
| `oi-kit-local-inference` | inferência local in-process: backends llama.cpp (`llama-cpp-2`, features `cuda`/`vulkan`) e MLX (`safemlx`), download do Hugging Face (`hf-hub`), parsing/emulação de tool calls (`crates/oi-kit-local-inference/Cargo.toml`, `src/lib.rs`) |
| `oi-kit-download-manager`, `oi-kit-bindings` | download de modelos; bindings UniFFI (`cdylib`/`staticlib`) para Python e Kotlin (`crates/oi-kit-bindings/Cargo.toml`, `python/`, `maven/`) |
| `goose-test`, `goose-test-support` | apoio a testes |

- Loop do agente: entrada `crates/goose/src/agents/services.rs` (`reply`); a ordem das operações fica em `crates/goose/src/agents/state_machine_builder.rs` e é executada por `crates/goose/src/agents/state_machine/` (`AGENTS.md`, "Entry Points"). As operações são arquivos `ops_*.rs`: llm, toolcalling, tool_pair_compaction, retry, thinking_recovery, skills, subagent, stop_hook, recipe, subdirectory_hints, context_relevance, auto_effort, doctor, final_output etc. (`crates/goose/src/agents/state_machine/`).
- oi-kit-agent compila para `wasm32` (dependências condicionais `cfg(target_arch = "wasm32")` em `crates/oi-kit-agent/Cargo.toml`); o README fala em rodar "in WebAssembly hosts" (`README.md`).
- Stack Rust relevante: tokio, axum, rmcp 3.9 (MCP), `agent-client-protocol` 2.2 (+ `-http`), iroh 1.2, sqlx/SQLite, reqwest, rustls (aws_lc_rs) ou native-tls (mutuamente exclusivos por `compile_error!`), keyring (`Cargo.toml`, `crates/goose/src/lib.rs`, `crates/goose/Cargo.toml`).
- Features de compilação do crate `goose`: `telemetry`, `otel`, `code-mode` (motor JS `boa_engine`), `tree-sitter` (10 linguagens), `live-voice`, `local-inference` (Candle + tokenizers + symphonia, usado para ditado Whisper em `crates/goose/src/dictation/whisper.rs`), `aws-providers` (Bedrock, SageMaker), `cuda`/`vulkan`/`mlx`, `system-keyring`, `scheduler` (tokio-cron-scheduler), `platform-apps`, `chat-recall`, `acp-http` (`crates/goose/Cargo.toml`, `[features]`).

### 3.2 Interfaces
- **CLI** `goose` com subcomandos: `session` (com resume/fork/editar em `$EDITOR`), `run` (arquivo de instrução ou recipe, saída text/json/stream-json), `acp`, `serve` (ACP sobre HTTP e WebSocket, padrão `127.0.0.1:3284`), `roam`, `recipe`, `skills`, `plugin`, `schedule`, `gateway`, `term`, `local-models` (busca/baixa/lista/apaga GGUF do Hugging Face), `configure`, `info`, `doctor`, `mcp`, `update`, `completion` (`crates/goose-cli/src/cli.rs`, `crates/goose-cli/src/commands/`).
- **Desktop**: Electron 45.4.1 + React (`ui/desktop/package.json`; entrada `ui/desktop/src/main.ts`). Usa tipos do SDK ACP; é proibido recriar o cliente OpenAPI `ui/desktop/src/api` (`AGENTS.md`, "Never").
- **TUI**: `ui/text/` está deprecated; o código foi removido e só resta o README (1 arquivo versionado) (`ui/text/README.md`).
- **Pacotes TS**: `ui/goose-acp` e `ui/goose-acp-client` (cliente ACP), `ui/goose-binary` (pacotes npm por plataforma com o binário) (`ui/`).
- **Web/IDE**: não há UI web própria nem extensão de IDE no repo; qualquer cliente ACP pode dirigir o goose via `goose acp`/`goose serve` (`ui/text/README.md` aponta clientes ACP de terceiros).

## 4. Funcionalidades principais

- **Sessões** interativas e headless com resume, fork e histórico (`crates/goose-cli/src/cli.rs`; `crates/goose/src/session/session_manager.rs`). Export para HTML e Markdown, import de outros formatos (`crates/goose/src/session/export_html`, `export_markdown.rs`, `import_formats`).
- **Recipes**: arquivos de tarefa reutilizáveis com parâmetros, sub-recipes, validação, deeplink e abertura no desktop (`crates/goose/src/recipe/`, `crates/goose-cli/src/cli.rs` `Recipe`). Pasta de exemplos `workflow_recipes/`.
- **Agendamento** de recipes por cron (`crates/goose/src/scheduler/`, feature `scheduler`; CLI `goose schedule`).
- **Extensões de plataforma** (em processo): Developer (arquivo + shell, padrão ligada), Analyze (tree-sitter, padrão ligada), Apps (padrão ligada), Extension Manager (ligada), Scheduler (ligada), Summon (subagentes, ligada), Top Of Mind (ligada), Todo, Chat Recall, Summarize e Code Mode (desligadas por padrão) (`crates/goose/src/agents/platform_extensions/mod.rs`, campos `default_enabled`).
- **Code Mode**: o modelo faz chamadas de extensões por execução de código "saving tokens"; usa grafo de chamadas com dependências entre nós (`crates/goose/src/agents/platform_extensions/code_execution.rs`, feature `code-mode` com `boa_engine`).
- **Goose Apps / MCP Apps**: apps HTML/CSS/JS criados por chat que "run in sandboxed windows"; recursos de UI de MCP com permissões de sandbox declaradas (`crates/goose/src/agents/platform_extensions/mod.rs`, `crates/goose/src/goose_apps/resource.rs`).
- **Provedores de modelo**: além dos de API, há provedores que encapsulam CLIs de agentes de terceiros, inclusive via ACP (`claude_acp.rs`, `codex_acp.rs`, `copilot_acp.rs`, `amp_acp.rs`, `pi_acp.rs`, `cursor_agent.rs`, `gemini_cli.rs`, `claude_code.rs`, `codex.rs` em `crates/goose/src/providers/`). O README fala em "over 85 providers" (só doc; no código há ~45 arquivos de provedor em `crates/goose/src/providers/` mais 57 definições declarativas JSON).
- **Inferência local** sem servidor separado (llama.cpp/MLX), com gerência de modelos HF na CLI (`crates/oi-kit-local-inference/`, `goose local-models`).
- **Ditado e voz ao vivo**: `dictation` (Whisper via Candle) e `live_voice` (WebSocket) (`crates/goose/src/dictation/`, `crates/goose/src/live_voice/`, feature `live-voice`).
- **Slash commands, bang commands, steer e hints de subdiretório** (`crates/oi-kit-agent/src/slash_command.rs`, `bang_command.rs`, `steer.rs`; `crates/goose/src/hints/`).

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP (cliente)**: extensões externas por transporte `stdio` ou `streamable_http`, mais tipos `builtin` (servidores de `goose-mcp`) e `platform` (em processo) (`crates/oi-kit-agent/src/extension.rs`, `crates/goose/src/agents/extension_config.rs`). Suporte a elicitation e OAuth (`crates/goose/src/elicitation.rs`, `crates/goose/src/oauth/`). CLI importa `server.json` do MCP Registry oficial (`crates/goose-cli/src/cli.rs`, `ImportServer`); o diretório próprio `documentation/static/servers.json` está sendo aposentado e não aceita novas entradas (`AGENTS.md`, "MCP Server Directory").
- **Allowlist de extensões**: variável `GOOSE_ALLOWLIST` aponta para uma URL de política que restringe quais extensões podem ser instaladas (`crates/goose/src/config/extension_install.rs`).
- **ACP (servidor)**: `goose acp` (stdio) e `goose serve` (HTTP + WebSocket, feature `acp-http`). O servidor implementa sessões novas/carregar/listar/forkar, providers, extensions, recipes, schedule, dictation, live voice, local inference, slash commands, elicitation, apps (`crates/goose/src/acp/server/`). Autenticação por token (header ou query `token`) e política de Origin com loopback para WebSocket; TLS opcional (`crates/goose/src/acp/transport/auth.rs`, `mod.rs`, `tls.rs`).
- **A2A**: não encontrado. `grep -i "a2a|agent2agent|agent-to-agent"` em `.rs/.ts/.tsx/.toml` não retornou nada (medido).
- **Plugins**: instalação a partir de URL git, atualização automática a cada 24 h, formatos "gemini" e "open-plugins", escopo global ou de projeto (`<projeto>/.agents/plugins`); plugins podem trazer servidores MCP (`crates/goose/src/plugins/mod.rs`, `formats/gemini.rs`, `formats/open_plugins.rs`, `mcp_servers.rs`). Exemplos em `examples/plugins`.
- **Hooks**: modelados na especificação Open Plugins; vivem em `<plugin-root>/hooks/hooks.json`; só ação `type: "command"`, payload JSON no stdin, timeout padrão 30 s. Eventos: PreToolUse, PreToolUseResult, PostToolUse, PostToolUseFailure, SessionStart, SessionEnd, UserPromptSubmit, BeforeReadFile, AfterFileEdit, BeforeShellExecution, AfterShellExecution, Stop (`crates/goose/src/hooks/mod.rs`; operações `ops_stop_hook.rs`, `tool_hooks.rs` em `crates/goose/src/agents/state_machine/`).
- **Skills**: descoberta de `SKILL.md` em `~/.agents/skills` (local canônico gravável), `~/.claude/skills` e diretórios de projeto `.goose`, `.claude`, `.agents`; skills embutidas `goose_doc_guide` e `web_search` (`crates/goose/src/skills/mod.rs`, `crates/goose/src/skills/builtins/`).
- **Provedores declarativos**: provedores OpenAI-compatíveis descritos em JSON, embutidos e definidos pelo usuário (`crates/oi-kit-providers/src/declarative.rs`, `crates/goose/src/config/declarative_providers.rs`).
- **Bindings**: UniFFI para Python e Kotlin cobrindo provedores, streaming e compactação (`crates/oi-kit-bindings/`; escopo declarado em `README.md`). Workflows `python-sdk-wheels.yml` e `maven-sdk.yml` publicam os pacotes (`.github/workflows/`).
- **Gateway de mensageria**: só Telegram implementado, com fluxo de pareamento por código com expiração e allowlist opcional de IDs de usuário (`crates/goose/src/gateway/telegram.rs`, `pairing.rs`, `handler.rs`; CLI `goose gateway`).

## 6. Estado, persistência e memória

- **Sessões**: SQLite `sessions.db` via sqlx, com tabelas `schema_version`, `sessions`, `messages`, `usage_ledger`, `threads`, `thread_messages` e migrações versionadas (`crates/goose/src/session/session_manager.rs`, `DB_NAME` e blocos `CREATE TABLE`).
- **Retomada por estado**: a máquina de estados decide o próximo passo a partir da conversa persistida, e o armazenamento é do hospedeiro no caso do oi-kit (só doc: `README.md`; módulo `crates/oi-kit-agent/src/machine.rs` [NÃO-VERIFICADO] em detalhe).
- **Compactação de contexto**: `oi-kit-context-management` (summarize/compact) e `crates/oi-kit-agent/src/compaction/`; operação de compactação de pares tool call/resultado (`ops_tool_pair_compaction.rs`). Isso é gestão de janela, não persistência.
- **Memória de longo prazo**: (a) servidor MCP `memory` grava memórias por categoria e tags em arquivos, local por projeto em `.goose/memory/` ou global no diretório de config (`crates/goose-mcp/src/memory/mod.rs`); (b) extensão Chat Recall busca conversas passadas e carrega resumos de sessão (`crates/goose/src/agents/platform_extensions/chatrecall.rs`, `crates/goose/src/session/chat_history_search.rs`, feature `chat-recall`); (c) Top Of Mind injeta texto fixo de `GOOSE_MOIM_MESSAGE_TEXT` ou de arquivo `GOOSE_MOIM_MESSAGE_FILE` (até 64 KiB) em cada turno (`crates/goose/src/agents/platform_extensions/tom.rs`).
- **Segredos**: keyring do sistema (feature `system-keyring`); `GOOSE_DISABLE_KEYRING=1` usado nos testes (`crates/goose/Cargo.toml`, `AGENTS.md`). Pareamentos do gateway guardam códigos pendentes como segredo (`crates/goose/src/gateway/pairing.rs`).

## 7. Segurança, isolamento e supply-chain

- **Sem sandbox de SO**. O blog da v1.25.0 registra que o sandbox seatbelt do macOS (`GOOSE_SANDBOX=true`) "was experimental and has been removed" e que o processo que executa tools "is not sandboxed at the OS level" (só doc: `documentation/blog/2026-02-23-goose-v1-25-0/index.md`). No código, a única menção a sandbox no shell é a detecção de Flatpak para executar no host (`crates/goose/src/agents/platform_extensions/developer/shell.rs`). `SECURITY.md` recomenda VM ou container com privilégios limitados e revisar extensões MCP.
- **Modos de aprovação** (`GooseMode`): `auto` (padrão; aprova tudo), `approve` (pergunta antes de toda tool; aceita o antigo `chat`), `smart_approve` (pergunta só para chamadas sensíveis) (`crates/oi-kit-provider-types/src/goose_mode.rs`).
- **smart_approve**: um "juiz" LLM classifica quais tool requests são somente leitura; o prompt mantém instruções das requisições fora do system prompt (`crates/goose/src/permission/permission_judge.rs`, testes no mesmo arquivo). Permissões por tool persistidas (`permission_store.rs`); aprovação e confirmação coordenadas por `crates/oi-kit-agent/src/tool_approval.rs`, `action_required_manager.rs` e `crates/goose/src/agents/tool_confirmation_coordinator.rs`.
- **Inspetores de tool call** (`crates/goose/src/security/`):
  - `adversary_inspector.rs`: ativado por `~/.config/goose/adversary.md`; revisa (padrão: só `shell`) contra regras BLOCK/ALLOW definidas pelo usuário, com regras padrão contra exfiltração, destruição fora do escopo, malware, escalonamento e download+execução.
  - `egress_inspector.rs`: classifica direção de tráfego (outbound/inbound) em comandos.
  - `scanner.rs` + `patterns.rs`: scanner de prompt injection com 37 padrões regex de comando e detecção ML opcional por endpoint de classificação (`classification_client.rs`). Tudo desligado por padrão (`SECURITY_PROMPT_ENABLED`, `SECURITY_PROMPT_CLASSIFIER_ENABLED`, `SECURITY_COMMAND_CLASSIFIER_ENABLED` com default `false` em `security/mod.rs`).
- **Superfície de rede**: `goose serve` escuta em `127.0.0.1` por padrão e exige token (`crates/goose-cli/src/cli.rs`, `crates/goose/src/acp/transport/auth.rs`). Roaming: identidade ed25519 persistida, `TrustBook` como allowlist mútua; "an accepted peer gets goose's full ACP surface" (`crates/goose-roaming/src/lib.rs`).
- **Telemetria**: PostHog atrás da feature `telemetry` (ligada no default da CLI) mas exige opt-in explícito; `GOOSE_TELEMETRY_OFF` desliga (`crates/goose/src/posthog.rs`, `crates/goose-cli/Cargo.toml`).
- **Supply-chain**: `deny.toml` + workflow `cargo-deny.yml`, `cargo-machete.yml` (deps não usadas), `scorecard.yml` (OpenSSF), dependabot com auto-merge (`dependabot-auto-merge.yml`), SLSA build provenance citado no blog v1.25.0 (só doc). `oidc-proxy/` é um Cloudflare Worker que troca o token OIDC do GitHub Actions por uma API key injetada, para a CI não guardar segredo de longa duração (`oidc-proxy/README.md`); não é autenticação do agente.

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: `tracing` com contadores (`monotonic_counter.goose.*` em `crates/goose/src/security/mod.rs`), OpenTelemetry OTLP (feature `otel`, `crates/goose/src/otel/`), telemetria gen-AI (`crates/goose/src/agents/gen_ai_telemetry.rs`), `goose doctor` e diagnósticos de sessão (`crates/goose/src/doctor.rs`, `session/diagnostics.rs`).
- **Testes**: 4324 anotações `#[test]`/`#[tokio::test]` em `crates/` (medido por grep); 136 arquivos sob diretórios `test(s)/`. Gravação/replay de testes MCP (`just record-mcp-tests`, `AGENTS.md`); `ui/desktop` com `pnpm test` e typecheck (`AGENTS.md`). Nenhum teste foi executado nesta análise.
- **CI** (37 workflows em `.github/workflows/`): `ci.yml` (inclui alvo wasm), `mcp-conformance.yml`, `model-toolcall-conformance.yml`, `new-model-check.yml`, `pr-smoke-test.yml`, `quarantine.yml`, builds/bundles (Linux, macOS, Windows, ACP), releases canary/minor/patch, `release-plz.toml` para oi-kit, `publish-docker.yml`, `publish-npm.yml`.
- **Distribuição**: scripts `download_cli.sh`/`download_cli.ps1`, `Dockerfile`, `flake.nix`, Hermit (`bin/activate-hermit`), RISC-V (`RISCV_SETUP.md`), `CUSTOM_DISTROS.md`.
- **Maturidade**: versão 1.61.0 do agente; oi-kit em alpha. A página de docs exibe "55k+" e "600+" (só doc: `documentation/src/pages/index.tsx`, números de marketing não conferidos).
- **Comunidade**: bot Discord de suporte que busca docs, código e releases (`services/ask-ai-bot/README.md`); automação "Goose Buzz" que espelha issues numa comunidade Nostr (`buzz/README.md`).

## 9. Limitações e lacunas observadas

- Sem isolamento de SO para tools; o sandbox macOS foi removido (§7). O modo padrão é `auto` (aprova tudo) (`goose_mode.rs`).
- Scanner de prompt injection e classificadores desligados por padrão (`crates/goose/src/security/mod.rs`).
- oi-kit em alpha; bindings Python/Kotlin cobrem só provedores, streaming e compactação (`README.md`).
- TUI removida (`ui/text/README.md`); diretório próprio de servidores MCP em aposentadoria (`AGENTS.md`).
- Menus nativos do Electron traduzidos só para chinês simplificado; outros locales caem para inglês (`ui/desktop/src/main.ts`, comentário antes de `MENU_TRANSLATIONS_ZH_CN`).
- Gateway de mensageria só com Telegram (`crates/goose/src/gateway/`).
- Celular: só posts de blog (`documentation/blog/2025-12-19-goose-mobile-terminal/`, `documentation/blog/2026-01-20-goose-mobile-apps/`); não há app móvel no repositório (nenhum `.swift`/Android; Kotlin só em `oi-kit-bindings`). O acesso remoto existente é roaming P2P e ACP HTTP.
- Sem A2A (§5).
- `crates/goose/src/providers/utils-to-move.md` indica refatoração pendente de utilitários [NÃO-VERIFICADO] quanto ao conteúdo.

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`wc`/`sed`/`head`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: a leitura foi feita diretamente pelo coordenador, sem subagentes (escopo pequeno o bastante; evita custo de handoff).
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/goose.md` (zylos-next), não conferido. Das ~45 afirmações dele, **13 foram corrigidas ou removidas** e as lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas. Exemplos:
  1. "Inferência local via Candle, llama.cpp ou MLX": Candle não é backend de LLM; é usado para ditado Whisper (`crates/goose/src/dictation/whisper.rs`). LLM local = llama.cpp e MLX (`crates/oi-kit-local-inference/Cargo.toml`).
  2. "`oidc-proxy` para fluxos de autenticação" do agente: é um Cloudflare Worker de CI para GitHub Actions (`oidc-proxy/README.md`). Movido para supply-chain.
  3. "Aprovação em `crates/oi-kit-provider-types/src/lib.rs`": os módulos ficam em `crates/oi-kit-agent/src/tool_approval.rs` e `action_required_manager.rs`; `oi-kit-provider-types` só define `GooseMode`.
  4. "Persistência: compactação": compactação é gestão de janela; a persistência real é SQLite `sessions.db` (`session_manager.rs`).
  5. Sandbox: o rascunho só citava a recomendação de VM do `SECURITY.md`; faltava que o sandbox seatbelt foi removido e que não há isolamento de SO. Também removidas citações a fontes inexistentes ("`Extensões`", "`Árvore`", "`RESUMO DO REPOSITÓRIO`"), marcados como (só doc) os números "55k+/600+" e "85 providers", e "A2A" resolvido como ausente por grep.
- Outros itens acrescentados que o rascunho não tinha: hooks com 12 eventos, plugins via git, skills multi-diretório, gateway Telegram com pareamento, inspetores adversary/egress/scanner, modos `GooseMode`, `GOOSE_ALLOWLIST`, telemetria opt-in, Code Mode, provedores que encapsulam outros agentes via ACP.

## Funcionalidades marcantes

- **Roaming P2P sem portas abertas**: agente exposto via iroh com ALPN `goose-acp/1`, identidade ed25519 auto-certificada no handshake QUIC-TLS, cartão de conexão não secreto e allowlist mútua sem bearer token (`crates/goose-roaming/src/lib.rs`, `trust.rs`, `card.rs`; `goose serve` pode expor também via roam em `crates/goose-cli/src/cli.rs`).
- **Agente como backend ACP e como cliente ACP**: serve ACP por stdio/HTTP/WebSocket (`crates/goose/src/acp/`) e consome outros agentes como "provedores" via ACP (`crates/goose/src/providers/claude_acp.rs`, `codex_acp.rs`, `copilot_acp.rs`, `amp_acp.rs`, `pi_acp.rs`).
- **Núcleo de agente como máquina de estados de operações compostas, compilável para wasm32**, com bindings UniFFI Python/Kotlin (`crates/goose/src/agents/state_machine/ops_*.rs`, `crates/oi-kit-agent/Cargo.toml`, `crates/oi-kit-bindings/Cargo.toml`).
- **Inferência local in-process** com llama.cpp (CUDA/Vulkan) e MLX, busca/download HF e emulação de tool calling para modelos sem suporte nativo (`crates/oi-kit-local-inference/src/tool_emulation.rs`, `llamacpp/inference_emulated_tools.rs`).
- **Revisor adversarial configurável por arquivo** (`adversary.md`) e juiz LLM de somente-leitura para `smart_approve` (`crates/goose/src/security/adversary_inspector.rs`, `crates/goose/src/permission/permission_judge.rs`).
- **Code Mode**: chamadas de ferramentas orquestradas por código JS embutido (boa) com grafo de dependências, para economizar tokens (`crates/goose/src/agents/platform_extensions/code_execution.rs`).
- **Subagentes via Summon** (`load`/`delegate`) com recipes e sub-recipes como definição de tarefa e `max_turns` por delegado (`crates/goose/src/agents/platform_extensions/summon.rs`).
