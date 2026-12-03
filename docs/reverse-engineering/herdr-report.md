# herdr: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/ogulcancelik/herdr` @ `e8d7d9705a7a2c89cef4dd42079379f05685af87` (commit de 2026-11-20 01:15 +0300).
> Clone lido: `C:/Users/<usuario>/espectro-repos/herdr` (git --depth 1, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/MDX/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome / versão | `herdr` 0.9.5, descrição "terminal workspace manager for AI coding agents" | `Cargo.toml` (`[package]`) |
| Licença | Apache-2.0 | `LICENSE`, `Cargo.toml` (`license`) |
| Repositório | `Cargo.toml` declara `repository = "https://github.com/herdrdev/herdr"`. O clone veio de `github.com/ogulcancelik/herdr` (`git remote -v`). O `AGENTS.md` chama `herdrdev/herdr` de repositório canônico. Mantenedores listados: `ogulcancelik`, `kangal-bot`, `JJLiebig` | `Cargo.toml`, `AGENTS.md`, `.github/MAINTAINERS` |
| Linguagens | Rust (459 `.rs`: binário + crate `crates/ghostty-vt`). Zig (757 `.zig`) e headers C (65 `.h`) ficam quase todos na biblioteca vendorizada `vendor/libghostty-vt`. Python (35 `.py`) aparece em `scripts/` e embutido nos hooks de integração. TypeScript na integração Pi e em `.pi/extensions`. Nix (`flake.nix`, `nix/`) | `git ls-files` (medido por extensão) |
| Tamanho | 3113 arquivos versionados: `vendor/` 1367, `docs/` 1080 (1060 `.mdx`, documentação versionada + traduções ja/zh-cn), `src/` 462, `scripts/` 56, `tests/` 47. LOC: `src/` ≈299 mil (≈250 mil excluindo arquivos com "test" no nome), `tests/` ≈23 mil | `git ls-files` + `wc -l` (medido) |
| Workspace Cargo | pacote raiz `herdr` + membro `crates/ghostty-vt`. `portable-pty` é substituído por `vendor/portable-pty` via `[patch.crates-io]` | `Cargo.toml` |
| Histórico | clone raso (1 commit visível); não dá para medir cadência pelo git. Há documentação congelada por versão em `docs/versions/` (de 0.5.11 em diante) | `git log`, `docs/versions/` |

## 2. Propósito e público

- Propósito declarado: "the runtime your coding agents live on". Mantém terminais vivos num servidor em background quando o cliente fecha ou o SSH cai, marca cada pane como working/blocked/idle, junta máquinas SSH numa janela e deixa agentes se controlarem pela CLI e pela socket API. Não embrulha nem substitui os agentes: "it owns their terminals" (só doc: `README.md`).
- O `AGENTS.md` resume como "Terminal based agent runtime for coding agents" (`AGENTS.md`).
- Público: desenvolvedores que rodam agentes de código em terminal (Claude Code, Codex, Cursor, OpenCode, Grok e outros, `README.md`), e autores de agentes que queiram reportar estado ao herdr (`docs/next/website/src/content/docs/add-herdr-support.mdx`, só doc).
- Material em inglês, chinês (`README.zh-CN.md`, `docs/next/README.zh-CN.md`) e japonês/chinês nas docs do site (`docs/next/website/src/content/docs/ja/`, `.../zh-cn/`).

## 3. Arquitetura e stack

### 3.1 Stack
- Rust 2021: `tokio` (rt-multi-thread, process, signal), `ratatui` 0.30, `crossterm` 0.29, `clap` 4.5, `interprocess` 2.4 (socket local), `bincode` 2 + `serde_json`, `schemars` (schema JSON da API), `tracing`/`tracing-subscriber`, `portable-pty` =0.9.0 (vendorizado e com patches) (`Cargo.toml`).
- Parser de terminal: crate `crates/ghostty-vt` com bindings para `libghostty-vt` vendorizada (commit de origem `44f2a44df7e8...`, `vendor/libghostty-vt.vendor.json`). O `build.rs` da crate compila a lib com Zig (`crates/ghostty-vt/build.rs`, variáveis `ZIG`, `LIBGHOSTTY_VT_ZIG_SYSTEM_DIR`).
- Sem dependência HTTP em Rust: update e catálogo de manifests chamam `curl` como subprocesso (`src/update.rs`, docstring linha 6; `src/detect/manifest_update.rs`).
- Específico de plataforma: Linux usa `zbus` para o "delay inhibitor" do logind (salvar antes do desligamento); Windows usa `windows`/`windows-sys`/`wmi` (ConPTY, Job Objects, notificações nativas) (`Cargo.toml`, comentários em `[target...]`). Código de SO isolado em `src/platform/<os>.rs` (`src/platform/`, regra em `AGENTS.md`).

### 3.2 Componentes e como se ligam
- **Servidor** (`src/server/`): dono dos PTYs e do estado; modo headless (`src/server/headless.rs`), aceite de clientes (`src/server/client_accept.rs`), stream de render para clientes (`src/server/render_stream.rs`), handoff ao vivo (`src/server/handoff.rs`), desligamento (`src/server/shutdown.rs`).
- **Cliente TUI** (`src/client/`, 99 arquivos): conecta ao servidor por endpoint, faz handshake (`src/client/handshake.rs`), recebe frames (`src/client/frame_output.rs`) e gerencia um catálogo de endpoints Local/SSH (`src/client/endpoint/`).
- **Estado e app** (`src/app/`): `AppState` como dados puros separados de `PaneRuntime`; render puro (`compute_view()` muta, `render()` só desenha) (regras em `AGENTS.md`; módulos `src/app/`, `src/pane/`, `src/ui/`).
- **Socket API JSON** (`src/api/`): servidor, cliente, hub de eventos, subscriptions, `wait` (`src/api/event_hub.rs`, `src/api/subscriptions.rs`, `src/api/wait.rs`); schema gerado em `docs/next/api/herdr-api.schema.json` (≈272 KB).
- **IPC local**: `interprocess::local_socket` (Unix domain socket em Unix, named pipe em Windows) (`src/ipc.rs`). Socket da API criado com modo `0o600` (`src/api/server.rs:29`); em Windows, descritores SDDL `D:P(A;;GA;;;SY)(A;;GA;;;OW)` (só SYSTEM e dono) (`src/platform/windows.rs:42`).
- **Protocolo cliente↔servidor**: "endpoint generation 1" é o piso de compatibilidade para Local, SSH e Cloud; codecs nomeados são imutáveis e há fixtures congeladas (`src/protocol/endpoint.rs:5`, `tests/fixtures/endpoint-method-shapes-v1.json`, `AGENTS.md` seção "Stable client endpoint contract"). "Cloud" aparece só nesse comentário; não achei implementação de conexão Cloud no `src/` `[NÃO-VERIFICADO além do grep]`.
- **Detecção de agentes** (`src/detect/`): manifests TOML por agente com regras regex por região da tela (`src/detect/manifests/*.toml`, `src/detect/manifest.rs`).
- **Integrações** (`src/integration/`), **plugins** (`src/cli/plugin.rs`, `src/plugin_*.rs`, `src/app/api/plugins/`), **remoto** (`src/remote/`), **persistência** (`src/persist/`), **worktrees git** (`src/worktree.rs`), **update** (`src/update.rs`).

### 3.3 Interface
- **TUI** em terminal, "mouse-first" com prefixo estilo tmux (`ctrl+b`) (`AGENTS.md` "Herdr is a mouse-first TUI"; `README.md`). Gráficos Kitty (`src/kitty_graphics.rs`, `src/kitty_graphics/`).
- **CLI** com grupos `agent`, `pane`, `workspace`, `tab`, `worktree`, `terminal`, `notification`, `integration`, `session`, `machine`, `plugin`, `server` (`skills/herdr/SKILL.md`; implementação em `src/cli/`).
- **Socket API JSON** (seção 5).
- Não há app web, desktop ou extensão de IDE no repositório: nenhum diretório/pacote correspondente em `git ls-files`; o README diz "one rust binary, no electron". (`.zed/settings.json` é só configuração do editor para o próprio repo.)

## 4. Funcionalidades principais

- **Servidor persistente e detach/reattach**: fechar o cliente não mata os panes; `herdr` reanexa (`README.md`; testes `tests/detach_reattach.rs`, `tests/multi_client.rs`, `tests/server_headless.rs`).
- **Organização workspace → tab → pane**, com split, zoom, swap, move, resize, layout export/apply (métodos `pane.split`, `pane.zoom`, `layout.apply`, `layout.export` em `docs/next/api/herdr-api.schema.json`).
- **Estados de agente**: o detector produz `Idle`, `Working`, `Blocked`, `Unknown` (`src/detect/mod.rs:11`); a API expõe também `Done` (`src/api/schema/common.rs:247`), que segundo o skill é derivado do "seen state" do servidor (só doc: `skills/herdr/SKILL.md`).
- **Detecção por tela orientada a evidência**: 22 manifests embutidos (amp, antigravity, claude, cline, codex, cursor, devin, droid, gemini, github-copilot, grok, hermes, kilo, kimi, kiro, letta, maki, muse, opencode, pi, qodercli, qwen) com regras de prioridade, região (`osc_title`, `bottom_non_empty_lines(12)`, `last_non_empty_above_prompt_box`), portas `any`/`not` e regex (`src/detect/manifests/claude.toml`). Também identifica agentes pelo processo em primeiro plano (testes com `foreground_process` em `src/detect/mod.rs`).
- **Catálogo remoto de manifests**: baixa `https://herdr.dev/agent-detection/index.toml` (sobrescrevível por `HERDR_AGENT_DETECTION_MANIFEST_CATALOG_URL`), limite de 256 KiB por fetch, controlado por `config.update.manifest_check` (`src/detect/manifest_update.rs:16-18`, `src/app/mod.rs:600-618`). A cópia publicada vive em `distribution/agent-detection/`.
- **Restauração após restart**: `session.json` com layout/cwd; até 48 snapshots em `session-snapshots/` (`src/persist/writer.rs:79-82`, `src/persist/io.rs:12`); retomada de sessão de agentes via referências reportadas pela integração (`src/agent_resume.rs`).
- **Live handoff** em update/attach remoto: transfere panes vivos para o novo servidor (método `server.live_handoff` no schema; `src/server/handoff.rs`, `src/handoff_runtime.rs`; teste `tests/live_handoff.rs`).
- **Várias máquinas numa janela** via SSH, com catálogo de perfis (`herdr machine add`) e reconexões independentes (`src/client/endpoint/catalog.rs`, `src/remote/`; testes `tests/remote_attach.rs`, `tests/machine_api.rs`).
- **Worktrees git**: `worktree.create/list/open/remove`, com nomes gerados tipo `worktree/calm-cloud-0009` (`src/worktree.rs`, schema).
- **Notificações e som**: `notification.show`, sons `assets/sounds/done.mp3` e `request.mp3` (`src/sound.rs`, `src/terminal_notify.rs`, schema).
- **Auto-update do binário** com SHA-256 obrigatório no manifesto (`src/update.rs:411-417`, verificação em `src/update.rs:704-711`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Socket API JSON**: 128 nomes de métodos/eventos no schema, por exemplo `agent.list/get/start/prompt/wait/read/send_keys/focus/explain`, `pane.split/read/send_text/send_keys/wait_for_output/report_agent/report_agent_session/report_metadata`, `workspace.*`, `tab.*`, `worktree.*`, `plugin.*`, `integration.install/list/uninstall`, `events.subscribe/wait`, `server.reload_config`, `server.live_handoff`, `server.ssh_agent.register`, `session.snapshot` (`docs/next/api/herdr-api.schema.json`; tipos em `src/api/schema/*.rs`).
- **Integrações com agentes** (`herdr integration install <alvo>`): 17 alvos — pi, omp, claude, codex, copilot, devin, droid, kimi, opencode, kilo, hermes, qodercli, qwen, cursor, mastracode, antigravity-cli, grok; subconjunto suportado em Windows (`src/integration/registry.rs`). Os assets são hooks shell/PowerShell/TS/Python que falam com o socket (`src/integration/assets/`). Para Claude, edita o `settings.json` do agente registrando hooks `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `Stop` (`src/integration/claude_settings.rs:44-56`); o script `herdr-agent-state.sh` sai sem fazer nada se `HERDR_ENV`, `HERDR_SOCKET_PATH` ou `HERDR_PANE_ID` faltarem (`src/integration/assets/claude/herdr-agent-state.sh:20-23`).
- **Plugins**: manifesto `herdr-plugin.toml` com ações, comandos de startup, eventos, panes, link handlers e comandos de build; instalação a partir de `https://github.com/<owner>/<repo>.git` (com `--ref` e subdiretório) ou link local (`src/cli/plugin.rs:516`, `src/cli/plugin.rs:954-1010`). O processo do plugin recebe `HERDR_ENV=1` (`src/app/api/plugins/runtime.rs:45`). Marketplace citado em `README.md` e `docs/next/website/src/content/docs/marketplace.mdx` (só doc).
- **Agent skill**: `skills/herdr/SKILL.md` (empacotado no crate via `Cargo.toml` `include`) ensina um agente a usar a CLI, a checar `HERDR_ENV=1` antes de qualquer comando e a não rodar `herdr` sem argumentos.
- **Suporte para autores de agentes**: guia `distribution/agent-guide.md` e `add-herdr-support.mdx` (só doc); métodos `pane.report_agent*` no schema.
- **MCP, ACP, A2A**: não implementados. O `grep` por esses termos em `src/` só encontra regex de detecção ("MCP tasks still running" no manifest do Claude, `src/detect/manifests/claude.toml`), fixtures de teste com `codex mcp-server` (`src/platform/windows.rs:5304`) e a string `"acp"` no plugin de integração Hermes, que é uma plataforma do próprio Hermes (`src/integration/assets/hermes/__init__.py:14`).
- **Provedores de modelo**: nenhum; o herdr não chama LLM (nenhuma dependência ou URL de provedor em `Cargo.toml`/`src/`).
- **Ferramental interno (não é extensão do produto)**: `.pi/extensions/github-issues-autocomplete/` é uma extensão para o agente Pi usado pelos mantenedores (autocomplete de `@issue`/`@pr` via `gh`, `index.ts`); `.agents/skills/` e `.pi/prompts/` são skills/prompts de manutenção (pre-release audit, triage, repro).

## 6. Estado, persistência e memória

- **Sessão principal**: `session.json` no diretório de dados (`src/persist/io.rs:12`); sessões nomeadas via `--session <name>` (`docs/next/website/src/content/docs/windows-beta.mdx:61`, só doc; `src/session.rs`).
- **Snapshots de layout**: até 48 em `session-snapshots/` (`src/persist/writer.rs:79`), no máximo um a cada 15 minutos e sem restauração automática (só doc: `docs/next/website/src/content/docs/session-state.mdx:47-56`).
- **Cópias de recuperação** de `session.json` ilegível em `session-backups/`, retendo 3 (só doc: `session-state.mdx:39-41`).
- **Histórico de tela dos panes**: experimental e desligado por padrão (`[experimental] pane_history`), gravado em `session-history.json`; só reaplicado se o layout bater (`src/config/model.rs:1083`, teste `pane_history_persistence_is_opt_in` em `src/config/model.rs:2031`; `src/persist/io.rs:16`; `session-state.mdx:58-70`).
- **Retomada de agentes**: `AgentSessionRef` (id ou path, com limites de 512/4096 bytes e até 64 argumentos) para relançar a sessão do agente no pane restaurado (`src/agent_resume.rs:5-30`).
- **Processos** não sobrevivem a restart do servidor; só sobrevivem via live handoff (`README.md`; `session-state.mdx:13-15`).
- **Memória de longo prazo / memória de agente**: não existe. O herdr guarda layout, metadados e referências de sessão, não conteúdo semântico (nenhum módulo de memória em `src/`).
- **Logs**: `herdr.log` no diretório de dados (`src/logging.rs:37`).

## 7. Segurança, isolamento e supply-chain

- **Sandbox**: nenhum. Panes rodam como processos do usuário em PTY/ConPTY. Plugins "run as your user, inherit your environment, and can call the full Herdr CLI"; o herdr "does not review or sandbox plugin code" (`docs/next/website/src/content/docs/plugins.mdx:35-52`; `grep sandbox` em `src/` sem ocorrências).
- **Instalação de plugin**: imprime preview com id, nome, versão, origem `owner/repo`, ref, commit resolvido e a lista de comandos (build, startup, actions, events, panes), e pede confirmação salvo `--yes` (`src/cli/plugin.rs:298-304`, `954-1010`). Não mostra o código-fonte. Aborta se o build alterar o `herdr-plugin.toml` depois do preview (`src/cli/plugin.rs:1050`). Comandos de build rodam com variáveis de runtime do herdr removidas (`scrub_herdr_runtime_env`, `src/cli/plugin.rs:1259-1275`).
- **Socket local**: permissão `0o600` em Unix (`src/api/server.rs:29`); SDDL restrito a SYSTEM + dono em Windows (`src/platform/windows.rs:42`, `277-281`, `902`).
- **Windows elevado**: servidor elevado exige cliente administrador; `allow_unelevated_clients` (default `false`) ou `herdr server --allow-unelevated-clients` libera (`src/config/model.rs:1044`, `1318`; `src/cli/server.rs:8`; `src/platform/windows.rs:162`). Teste `tests/windows_server_security.rs`.
- **SSH**: autenticação fica com o OpenSSH (`Command::new("ssh")` em `src/remote/attach.rs:797` e outros). O catálogo rejeita alvo SSH com senha embutida (`src/client/endpoint/catalog.rs:67`, teste em `:428`); arquivo de metadados SSH gravado `0o600` (`src/client/endpoint/ssh_metadata.rs:176`).
- **`HERDR_ENV=1`** é injetado nos panes/plugins (`src/app/api/plugins/panes.rs:268`) e checado pelo skill e pelos hooks. É uma convenção de "estou dentro do herdr", não um controle de acesso: quem tem acesso ao socket pode chamar a API.
- **Aprovação de comandos de agentes**: o herdr não intercepta nem aprova comandos; só detecta quando o agente mostra UI de aprovação (`Blocked`) (`src/detect/mod.rs:11-19`).
- **Supply-chain**:
  - Binário: auto-update exige SHA-256 no manifesto (`src/update.rs:411-417`, `704-711`). Não achei verificação de assinatura `[NÃO-VERIFICADO além do grep]`.
  - Catálogo de manifests de detecção: baixado por HTTPS via `curl`, sem checksum ou assinatura no código (`grep -i sha256|signature` em `src/detect/manifest_update.rs` sem ocorrências); o conteúdo são regras regex (dados), não código executável.
  - Instaladores oficiais baixam um script remoto e o executam direto no shell (Unix: script `install.sh` passado ao `sh`; Windows: `install.ps1` via `irm` passado ao `iex`) (`README.md` linhas 45 e 48, `distribution/install.sh`, `distribution/install.ps1`).
  - Dependências vendorizadas com patches documentados (`vendor/portable-pty.patches.md`, `vendor/libghostty-vt.patches.md`, `vendor/patches/`); `dependabot.yml` presente (`.github/dependabot.yml`).
- **Política de PR**: PRs de implementação não solicitados são fechados automaticamente por workflow, exceto de mantenedores e dos nomes em `.github/APPROVED_CONTRIBUTORS` (arquivo de 76 linhas) (`CONTRIBUTING.md`; `.github/workflows/pr-gate.yml:77-183`).

## 8. Observabilidade, testes, CI e maturidade

- **Logs**: `tracing` + `tracing-subscriber` com env-filter, arquivo `herdr.log` (`Cargo.toml`, `src/logging.rs`). Há profiler de render (`src/render_prof.rs`) e benchmark de escala no servidor (`src/server/render_scale_benchmark.rs`).
- **Testes**: 4072 ocorrências de `#[test]` e 264 de `#[tokio::test` em `src/`, `tests/`, `crates/` (contagem por `git grep -c`, não execução). Testes de integração em `tests/` (ex.: `session_restore.rs`, `live_handoff.rs`, `remote_attach.rs`, `windows_server_security.rs`, `host_shutdown.rs`). Teste TS dos hooks: `src/integration/assets/herdr-agent-state.test.ts`.
- **Receitas `just`**: `test`, `lint`, `ci`, `check`, `windows-lint`, `docs-contract-test`, `integration-assets-test`, `ui-hot-path-architecture-test`, e benchmarks `bench-render-scale`, `bench-release-smoke`, `bench-api-fairness`, `bench-process-inspection` etc. (`justfile`).
- **CI**: 11 workflows (`.github/workflows/`): `ci.yml` (matriz ubuntu/macos/windows-2022, `cargo nextest`, lint, checagem de Conventional Commits via `scripts/conventional_commits.py`), `release.yml`, `preview.yml`, `distribution.yml`, `nix.yml`, `windows-arm64.yml`, `pr-gate.yml`, `stale-close.yml`, `label-next-release-issues.yml`, `website-deploy.yml`, `build-artifacts-manual.yml`. Hooks git locais em `.githooks/`.
- **Maturidade**: versão 0.9.x, canais stable/preview (`distribution/latest.json`, `distribution/preview.json`), changelog (`CHANGELOG.md`, `docs/next/CHANGELOG.md`), docs versionadas, contrato de compatibilidade de protocolo congelado com fixtures (`AGENTS.md`), distribuição por Homebrew/mise/Nix (`README.md`, `flake.nix`). Suporte Windows marcado como beta (`docs/next/website/src/content/docs/windows-beta.mdx`).

## 9. Limitações e lacunas observadas

- Processos dos panes morrem num restart do servidor; só layout, histórico opcional e sessões de agentes com integração voltam (`session-state.mdx:13-15`, `README.md`).
- Detecção por tela depende de regex sobre a UI de cada agente e precisa de manifests atualizados quando o agente muda a interface (`src/detect/manifests/*.toml` com `version` datada; catálogo remoto em `src/detect/manifest_update.rs`). Agente sem manifest/integração fica `Unknown` (`src/detect/mod.rs:18`).
- O skill avisa que `idle`/`done` não garantem que um diálogo de aprovação desconhecido foi reconhecido, e que Antigravity/Grok podem ficar idle com subagentes ainda rodando (`skills/herdr/SKILL.md`).
- Windows: ConPTY em vez de PTY Unix; plugins em "preview"; cursor nativo pode piscar; gráficos Kitty não verificados em todas as combinações (`windows-beta.mdx:8`, `46`, `69`, `98`, `104`). Nem todas as integrações rodam em Windows (`src/integration/registry.rs`, `integration_target_supported`).
- Sem sandbox para plugins nem para panes (seção 7).
- Catálogo de manifests sem verificação criptográfica (seção 7).
- Não aceita PRs de terceiros não aprovados (`CONTRIBUTING.md`).
- Não há app móvel nem web: o uso em celular é via cliente SSH; a afirmação de que a TUI se adapta a telas estreitas é (só doc: `docs/next/website/src/content/docs/how-to-work.mdx:45-66`).

## 10. Lentes executadas e skips

### Multiagente, celular/remoto e superfícies (temas exigidos)
- **Multiagente**: o herdr não orquestra agentes por conta própria. Ele dá primitivas para que um agente controle outros: `agent.start`, `agent.prompt`, `agent.wait`, `agent.read`, `pane.wait_for_output`, `events.subscribe` (`docs/next/api/herdr-api.schema.json`; `skills/herdr/SKILL.md`). Nomes de agente únicos `[a-z][a-z0-9_-]{0,31}` (só doc: `SKILL.md`).
- **Remoto**: `herdr --remote <host>` (validado em `src/remote/args.rs:59-66`) anexa UI local a uma sessão remota; `herdr machine add` salva perfis; registro de ssh-agent (`server.ssh_agent.register`, `src/remote/ssh_agent.rs`, `src/platform/ssh_agent.rs`).
- **Celular**: sem app; via cliente SSH no celular (só doc: `how-to-work.mdx:47-58`, cita moshi no iPhone).

### Lentes
- **Lente de repositório (REPO_ANALYSIS)**: executada, só leitura, com Read/Grep/Bash inofensivo (`git ls-files`, `git grep`, `wc`, `sed -n`, `head`).
- **REA (binário/runtime)**: não executada. Não foi construído nem rodado nenhum binário do alvo, por instrução.
- **mimic (API dinâmica/tráfego)**: não executada. Nada foi rodado, então não há tráfego observado; a API foi descrita pelo schema e pelo código.
- **Delegação**: não deleguei a subagentes. A leitura foi feita diretamente por este agente, só leitura. Por isso o relatório não tem auditoria isolada (juiz≠gerador) e precisa de uma antes de ser usado como base de decisão.
- **Não executado**: nenhum `cargo`, `just`, `npm`, `python` ou script do alvo. A contagem de testes é por `grep`, não por execução.

### Ponto de partida e correções ao rascunho
O ponto de partida foi o rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/herdr.md` (não conferido). De cerca de 40 afirmações, corrigi 9 e removi 1; preenchi os 3 `[NÃO CONSTA NO RESUMO]`. Exemplos:
1. **Histórico de tela**: o rascunho citava `windows-beta.mdx` como se fosse um recurso normal. No código, é experimental e desligado por padrão (`[experimental] pane_history`, `src/config/model.rs:1083` e teste em `:2031`), gravado em `session-history.json`.
2. **Preview de plugin**: o rascunho dizia que `plugin install` mostra "preview do código". O preview mostra metadados e comandos, não o código (`src/cli/plugin.rs:954-1010`).
3. **Extensões Pi**: o rascunho tratava `.pi/extensions/` como modelo de extensão do produto. É ferramental dos mantenedores para o agente Pi (autocomplete de issues/PRs), e foi movido para "ferramental interno".
4. **Organização/linguagens**: "organização `herdrdev`" ganhou a ressalva de que o clone vem de `ogulcancelik/herdr` (mantenedor listado em `.github/MAINTAINERS`). A lista de linguagens agora diz que Zig/C são da lib vendorizada.
5. **Segurança do skill**: o rascunho apresentava `HERDR_ENV=1` como barreira de segurança. É uma convenção checada pelo skill/hooks, não um controle de acesso; o controle real é a permissão do socket (`0o600` / SDDL).
Outras correções: estados de agente (o detector só tem Idle/Working/Blocked/Unknown; `Done` vem da API), número de integrações (17 alvos, não "Claude, Codex, Pi, Cursor etc."), e o "Cloud" do protocolo, que só aparece em comentário. Removido: a afirmação de que o skill "evita que agentes fora do herdr controlem a sessão" como mecanismo de segurança.

## Funcionalidades marcantes

- **Motor de detecção declarativo por manifest TOML**, com regiões da tela, prioridades, portas `any`/`not`, versão de engine e catálogo remoto atualizável sem novo release (`src/detect/manifests/claude.toml`, `src/detect/manifest_update.rs`, `distribution/agent-detection/index.toml`).
- **Live handoff**: troca o processo servidor (update/attach remoto) mantendo os processos dos panes vivos (`src/server/handoff.rs`, `src/handoff_runtime.rs`, `tests/live_handoff.rs`).
- **Parser de terminal libghostty-vt (Zig) vendorizado** com bindings Rust próprios, mais `portable-pty` com patches para ConPTY (`crates/ghostty-vt/`, `vendor/libghostty-vt.vendor.json`, `vendor/portable-pty.patches.md`).
- **Contrato de compatibilidade de protocolo congelado**: codecs imutáveis, digests bincode e fixtures de forma de método que a CI protege (`src/protocol/endpoint.rs`, `tests/fixtures/endpoint-method-shapes-v1.json`, `AGENTS.md`).
- **Hooks de integração para 17 agentes**, que reportam estado e referência de sessão pelo socket, com edição de config que preserva o arquivo do usuário (CST JSONC) (`src/integration/registry.rs`, `src/integration/claude_settings.rs`, `src/integration/assets/`).
- **Socket API com schema JSON gerado** (≈128 métodos/eventos) que serve tanto a CLI quanto agentes e plugins (`docs/next/api/herdr-api.schema.json`, `src/api/schema/`).
- **Persistência defensiva**: 48 snapshots com limite de 15 minutos, cópias de recuperação e inibidor de desligamento do logind no Linux (`src/persist/writer.rs`, `Cargo.toml` `zbus`, `tests/host_shutdown.rs`).
