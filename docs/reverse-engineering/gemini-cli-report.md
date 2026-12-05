# Gemini CLI: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/google-gemini/gemini-cli` @ `e98c23e8a77afc4fea24b014a37a8d38d4483169` (commit de 2026-12-01 19:07:46 +0000).
> Clone lido: `C:/Users/<usuario>/espectro-repos/gemini-cli` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/docs/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome / versão | `@google/gemini-cli` `0.73.0-nightly.20261123.gaafdfdfb5` (monorepo `private`, NPM workspaces `packages/*`) | `package.json` |
| Licença | Apache License 2.0; cabeçalhos `SPDX-License-Identifier: Apache-2.0`, "Copyright 2025/2026 Google LLC" nos fontes | `LICENSE`, p.ex. `packages/core/src/services/sandboxManagerFactory.ts` |
| Mantenedor | organização `google-gemini` no GitHub; reporte de vulnerabilidade via `g.co/vulnz` (Google Security Team) | `package.json` (`repository`), `SECURITY.md` |
| Runtime | Node.js `>=20.0.0`, ESM | `package.json` (`engines`, `type`) |
| Linguagens | TypeScript (1805 `.ts`) e TSX (425 `.tsx`); ainda 58 `.js`, 49 `.py` (ferramentas internas), 1 C# (`GeminiSandbox.cs`), TOML de política | `git ls-files` (medido), `packages/core/src/sandbox/windows/GeminiSandbox.cs` |
| Tamanho | 3075 arquivos versionados. LOC TS/TSX não-teste: `packages/core/src` ≈149,3 mil; `packages/cli/src` ≈132,2 mil; `packages/a2a-server/src` ≈6,4 mil; `packages/devtools` ≈2,5 mil; `packages/vscode-ide-companion/src` ≈1,6 mil; `packages/sdk/src` ≈1,1 mil. Arquivos de teste (1013 `*.test.ts(x)`) somam ≈442,4 mil linhas | `git ls-files` + `wc -l` (medido) |
| Arquivos por diretório | `packages/cli` 1311, `packages/core` 952, `tools/caretaker-agent` 96, `.github/workflows` 47, `packages/a2a-server` 46, `docs/cli` 39, `.gemini/skills` 32, `packages/sdk` 32, `packages/vscode-ide-companion` 29 | `git ls-files` (medido) |
| Histórico | clone raso (1 commit), cadência não medível pelo git | `git log` |

## 2. Propósito e público

- Declarado: "open-source terminal agent maintained for enterprise Gemini Code Assist workflows on Google Cloud" (só doc: `README.md`).
- Público declarado: organizações com licenças **Gemini Code Assist Standard / Enterprise** ou **Code Assist for GitHub**, mais "legacy paid API / Vertex keys". O acesso gratuito individual e os planos Google AI Pro/Ultra foram movidos para o "Antigravity CLI" em 18/06/2026 (só doc: `README.md`, bloco `[!IMPORTANT]`).
- O README declara que o harness não é ajustado para a série Gemini 4 e não deve ser usado para benchmark de modelos (só doc: `README.md`).
- Distribuição declarada: `npx`, `npm -g`, Homebrew, MacPorts, conda; canais nightly / preview (terças 23:59 UTC) / stable (só doc: `README.md`, `docs/releases.md`).

## 3. Arquitetura e stack

### 3.1 Pacotes do monorepo
| pacote | papel (verificado por estrutura/código) |
|---|---|
| `packages/cli` | entrada `gemini`; TUI React/Ink (`src/gemini.tsx`, `src/interactiveCli.tsx`, `src/ui/`), modo não interativo (`src/nonInteractiveCli.ts`), modo ACP (`src/acp/`), configuração/settings (`src/config/settingsSchema.ts`), sistema de extensões (`src/config/extensions/`), sandbox de processo inteiro (`src/utils/sandbox.ts`) |
| `packages/core` | loop do agente e serviços: `agent/`, `agents/` (subagentes locais e remotos), `tools/`, `policy/`, `safety/`, `sandbox/` (linux/macos/windows), `hooks/`, `skills/`, `mcp/`, `routing/`, `fallback/`, `telemetry/`, `voice/`, `context/`, `services/`, `code_assist/`, `billing/`, `ide/`, `confirmation-bus/`, `scheduler/` (`ls packages/core/src`) |
| `packages/a2a-server` | `@google/gemini-cli-a2a-server`: servidor HTTP Express + `@a2a-js/sdk` (`package.json`, `src/http/app.ts`) |
| `packages/sdk` | `@google/gemini-cli-sdk`; exporta `agent`, `session`, `tool`, `skills`, `types` (`packages/sdk/package.json`, `packages/sdk/src/index.ts`) |
| `packages/devtools` | `@google/gemini-cli-devtools`: servidor `node:http` + `ws` (WebSocket) servindo um cliente web embutido (`packages/devtools/src/index.ts`, `packages/devtools/client/`) |
| `packages/vscode-ide-companion` | extensão VS Code (`engines.vscode ^1.99.0`) que sobe um servidor MCP Streamable HTTP em `127.0.0.1` porta aleatória; comandos `gemini.diff.accept`, `gemini.diff.cancel`, `gemini-cli.runGeminiCLI` (`packages/vscode-ide-companion/package.json`, `src/ide-server.ts`) |
| `packages/test-utils` | utilitários de teste |
| `sea/` | lançador de Single Executable Application (`sea/sea-launch.cjs`); há workflow `build-unsigned-mac-binaries.yml` |
| `third_party/get-ripgrep` | obtenção do binário ripgrep |
| `tools/caretaker-agent`, `tools/gemini-cli-bot` | automação do próprio repositório (seção 8) |

### 3.2 Dependências notáveis
- CLI: `ink` como **fork** `npm:@jrichman/ink@6.6.9`, `react 19.2.4`, `@agentclientprotocol/sdk 0.16.1`, `@modelcontextprotocol/sdk 1.32.2`, `@google/genai 1.30.0`, `simple-git`, `zod` (`packages/cli/package.json`).
- Core: `@a2a-js/sdk 0.3.11`, `@grpc/grpc-js`, `@opentelemetry/sdk-node` e exportadores OTLP gRPC, `puppeteer-core 24.0.0`, `chrome-devtools-mcp 0.19.0`, `web-tree-sitter` + `tree-sitter-bash`, `re2js`; opcionais `@github/keytar`, `node-pty` / `@lydell/node-pty-*` (`packages/core/package.json`, `packages/core/src/policy/safe-regex.ts`).

### 3.3 Fluxo principal (reconstruído)
`gemini.tsx` decide entre relançar dentro do sandbox de processo (`start_sandbox`, `packages/cli/src/gemini.tsx` linha ~770), TUI interativa, modo não interativo ou ACP. As chamadas de ferramenta passam pelo `PolicyEngine` (`packages/core/src/policy/policy-engine.ts`), por checadores de segurança opcionais (`packages/core/src/safety/`), pelo barramento de confirmação (`packages/core/src/confirmation-bus/`) e, quando habilitado, pelo `SandboxManager` da plataforma (`packages/core/src/services/sandboxManagerFactory.ts`).

## 4. Funcionalidades principais

- **Ferramentas nativas** (`packages/core/src/tools/`): `read-file`, `read-many-files`, `write-file`, `edit`, `ls`, `glob`, `grep`/`ripGrep`, `shell` (+ `shellBackgroundTools`), `web-fetch`, `web-search`, `write-todos`, `trackerTools`, `memoryTool`, `activate-skill`, `ask-user`, `enter-plan-mode`/`exit-plan-mode`, `complete-task`, `jit-context`, `get-internal-docs`, `topicTool`, MCP (`mcp-tool`, `list-mcp-resources`, `read-mcp-resource`).
- **Shell via PTY**: `node-pty` opcional, `shellExecutionService.ts` com testes de integração PTY e Windows (`packages/core/src/services/shellExecutionService*.ts`); parsing de shell com tree-sitter-bash (`packages/core/package.json`).
- **Headless**: `--output-format` com `text`, `json`, `stream-json` (`packages/cli/src/config/config.ts`, linhas 274 e 481).
- **Plan mode**: modo de aprovação `plan` com política própria `policies/plan.toml` e ferramentas `enter-plan-mode`/`exit-plan-mode` (`packages/core/src/policy/types.ts`, `packages/core/src/policy/policies/plan.toml`).
- **Rewind**: comando `/rewind` com opções de só reverter arquivos ou rebobinar+reverter (`RewindOutcome.RevertOnly`, `RewindAndRevert`, `revertFileChanges`) (`packages/cli/src/ui/commands/rewindCommand.tsx`). Não desfaz edições manuais nem efeitos do shell (só doc: `docs/cli/rewind.md`).
- **Checkpointing**: repositório git "sombra" dedicado, com gitconfig isolado, para snapshots de arquivos (`packages/core/src/services/gitService.ts`).
- **Tarefas**: `write_todos` e tracker em grafo (`tracker_create_task`, `tracker_update_task`, `tracker_get_task`, `tracker_list_tasks`, `tracker_add_dependency`, `tracker_visualize`) (`packages/core/src/tools/tool-names.ts`, linhas 184–189); marcado experimental (só doc: `docs/tools/tracker.md`).
- **Roteamento de modelo**: estratégias `approvalMode`, `classifier`, `composite`, `default`, `fallback`, `gemmaClassifier`, `numericalClassifier`, `override` (`packages/core/src/routing/strategies/`); o `FallbackStrategy` troca de modelo quando o pedido está indisponível (`fallbackStrategy.ts`). Roteamento com Gemma local via runtime LiteRT-LM é experimental e manual (só doc: `docs/core/local-model-routing.md`).
- **Voz** (experimental, `general.voiceMode`): transcrição por Gemini Live ou whisper.cpp; modelos `ggml-*` baixados de `huggingface.co/ggerganov/whisper.cpp` para `~/.gemini/whisper_models` (`packages/core/src/voice/whisperModelManager.ts`, `packages/cli/src/config/settingsSchema.ts` ~linha 2118).
- **Git worktrees**: flag `--worktree`/`-w` e `worktreeService.ts` (`packages/cli/src/config/config.ts` linha 144, `packages/core/src/services/worktreeService.ts`).
- **Detecção de loop**: `loopDetectionService.ts`; **compressão de contexto**: `chatCompressionService.ts`, `contextCompressionService.ts` (`packages/core/src/services/`, `packages/core/src/context/`).
- **Slash commands** (diretório `packages/cli/src/ui/commands/`): about, agents, auth, bug, chat, clear, commands, compress, copy, directory, docs, editor, exportSession, extensions, footer, gemmaStatus, help, hooks, ide, init, mcp, memory, model, permissions, plan, policies, privacy, profile, quit, restore, resume, rewind, settings, setupGithub, shortcuts, skills, stats, tasks, terminalSetup, theme, tools, upgrade, vim, voice, entre outros. Comandos customizados em TOML (só doc: `docs/cli/custom-commands.md`).
- **Interfaces**: TUI no terminal; modo ACP para editores; extensão VS Code; detecção de vários IDEs inclusive Android Studio (`packages/core/src/ide/detect-ide.ts`); UI web apenas no `devtools`. Não há app desktop nem web de usuário final no repositório.

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP (cliente)**: `mcp-client.ts`, `mcp-client-manager.ts`, `mcp-compliance-transport.ts`, recursos MCP como ferramentas (`packages/core/src/tools/`); tokens OAuth de MCP em caminho próprio (`Storage.getMcpOAuthTokensPath`, `packages/core/src/config/storage.ts`).
- **MCP (servidor, lado IDE)**: a extensão VS Code expõe um servidor MCP Streamable HTTP local (`packages/vscode-ide-companion/src/ide-server.ts`, linhas 15 e 446).
- **ACP**: flags `--acp` e `--experimental-acp` (`packages/cli/src/config/config.ts`, linhas 373/377); transporte stdio, dispatcher JSON-RPC, gerenciador de sessões, resume e sistema de arquivos delegado ao cliente (`packages/cli/src/acp/acpStdioTransport.ts`, `acpRpcDispatcher.ts`, `acpSessionManager.ts`, `acpResume.test.ts`, `acpFileSystemService.ts`).
- **A2A, servidor**: Express em `localhost` (porta `CODER_AGENT_PORT` ou 0), agent card em `/.well-known/agent-card.json`; validação de Host/Origin loopback, bearer token opcional (`GEMINI_IPC_SECRET` ou `CODER_AGENT_AUTH_TOKEN`) comparado com `timingSafeEqual`, rate limit de 100 req/60 s para requisições sem token (`packages/a2a-server/src/http/app.ts` linhas 405–422, `src/http/auth.ts`). Persistência opcional em Google Cloud Storage (`packages/a2a-server/src/persistence/gcs.ts`). Há teste chamado `rce_vulnerability.test.ts` (`packages/a2a-server/src/config/`).
- **A2A, cliente (subagentes remotos)**: `a2a-client-manager.ts`, `remote-invocation.ts`, `remote-session-invocation.ts`, `remote-subagent-protocol.ts` (`packages/core/src/agents/`); definição `kind: remote` com `agent_card_url` ou `agent_card_json`, suporte a proxy (só doc: `docs/core/remote-agents.md`).
- **Hooks**: eventos `BeforeTool`, `AfterTool`, `BeforeAgent`, `AfterAgent`, `Notification`, `SessionStart`, `SessionEnd`, `PreCompress`, `BeforeModel`, `AfterModel`, `BeforeToolSelection`; dois tipos: `command` (processo externo) e `runtime` (função em processo, `HookAction`) (`packages/core/src/hooks/types.ts`, linhas 43–76). Hooks de projeto passam por lista de confiança por `name:command` (`packages/core/src/hooks/trustedHooks.ts`).
- **Agent Skills**: descoberta por precedência: built-in → extensões → usuário (`~/.gemini/skills`, alias `~/.agents/skills`) → workspace (só se a pasta for confiável; também alias `.agents/skills`) (`packages/core/src/skills/skillManager.ts`, linhas 61–99). Built-ins: `skill-creator`, `antigravity-support` (`packages/core/src/skills/builtin/`). Ativar skill não built-in pede confirmação ao usuário (`packages/core/src/tools/activate-skill.ts`, linhas 72–108).
- **Extensões**: manifesto `gemini-extension.json`, podem trazer comandos, hooks, skills, subagentes, política TOML (camada própria de prioridade) e temas (só doc: `docs/extensions/reference.md`). Instalação/atualização exige consentimento, re-pedido quando muda o "consent string" ou o resumo de conteúdo (`maybeRequestConsentOrFail`, `packages/cli/src/config/extensions/consent.ts` linha 1140); o resumo de conteúdo usa assinatura SHA-256 por arquivo com marcadores para links fora da pasta, pendentes, ilegíveis etc. (`packages/cli/src/config/extensions/contentSignature.ts`). Instalação de GitHub (`github.ts`, `github_fetch.ts`).
- **SDK**: `@google/gemini-cli-sdk` (`packages/sdk/src/index.ts`).
- **Subagentes customizados**: arquivos de definição em `~/.gemini/agents` (`Storage.getUserAgentsDir`, `packages/core/src/config/storage.ts`), formato Markdown com frontmatter (só doc: `docs/core/subagents.md`).

## 6. Estado, persistência e memória

- **Diretório global**: `~/.gemini` (`GEMINI_DIR = '.gemini'`, `packages/core/src/utils/paths.ts`); ali `settings.json`, `commands/`, `skills/`, `policies/`, `agents/`, `keybindings.json`, `tmp/` (`packages/core/src/config/storage.ts`).
- **Memória em Markdown**: arquivo de contexto `GEMINI.md` (nome configurável) e índice de memória de projeto `MEMORY.md` (`packages/core/src/tools/memoryTool.ts`, linhas 11–12, 90–97). O agente grava editando os arquivos com `write_file`/`replace`; níveis: `GEMINI.md` do repositório, pasta privada por projeto e `~/.gemini/GEMINI.md` (só doc: `docs/tools/memory.md`). Contexto JIT por diretório: `packages/core/src/tools/jit-context.ts`.
- **Auto Memory (experimental)**: `memoryService.ts` minera transcrições passadas com lock de arquivo e estado de extração (`tryAcquireLock`, `readExtractionState`, `validatePatches`, `startMemoryService`) e usa o subagente local `confucius` ("Skill Extractor") para propor patches de memória e `SKILL.md` numa caixa de entrada que o usuário aprova (`packages/core/src/services/memoryService.ts`, `packages/core/src/agents/skill-extraction-agent.ts` linha 392; fluxo de aprovação: só doc `docs/cli/auto-memory.md`).
- **Sessões**: transcrições em `.jsonl` num diretório `chats/` (com subpasta por sessão-pai para subagentes) (`packages/core/src/services/chatRecordingService.ts`, linhas 749–837); `/resume`, `/chat`, `/exportSession` (`packages/cli/src/ui/commands/`).
- **Tracker**: um JSON por tarefa em `~/.gemini/tmp/<id-do-projeto>/<sessionId>/tracker/` (`Storage.getProjectTempTrackerDir`, `packages/core/src/config/storage.ts` linhas 379–384; `packages/core/src/services/trackerService.ts`). Planos em `.../<sessionId>/plans` (mesmo arquivo).
- **Checkpoints**: repositório git sombra (`packages/core/src/services/gitService.ts`).
- **Segredos**: `KeychainService` usa `@github/keytar` e cai para `FileKeychain` criptografado quando o nativo falha (`packages/core/src/services/keychainService.ts`, linhas 25–176).

## 7. Segurança, isolamento e supply-chain (fatos observados)

### 7.1 Sandbox
- **Sandbox de processo inteiro** (o CLI é relançado dentro dele): comandos `docker`, `podman`, `sandbox-exec` (Seatbelt), `runsc` (gVisor, só Linux, exige Docker) e `lxc` (não autodetectado) (`packages/cli/src/config/sandboxConfig.ts`, linhas 27–31, 73–123). Perfis Seatbelt **só macOS**: `permissive|restrictive|strict` × `open|proxied`, padrão `permissive-open`, nome validado contra a lista embutida (`packages/cli/src/utils/sandbox-macos-*.sb`, `packages/cli/src/utils/sandbox.ts` linhas 204–227). Padrão de `tools.sandbox`: `undefined` (desligado) (`packages/cli/src/config/settingsSchema.ts` ~linha 1580). Imagem de container publicada em `us-docker.pkg.dev/gemini-code-dev/gemini-cli/sandbox` (`package.json`, `config.sandboxImageUri`; `Dockerfile`).
- **Sandbox por ferramenta** (`security.toolSandboxing`, **padrão `false`**, `packages/cli/src/config/settingsSchema.ts` ~linha 1853): Linux com bubblewrap (`packages/core/src/sandbox/linux/bwrapArgsBuilder.ts`), macOS com Seatbelt (`packages/core/src/sandbox/macos/seatbeltArgsBuilder.ts`), Windows com helper nativo C# que usa Restricted Tokens, nível de integridade e Job Objects (kill-on-close, limite de processos, controle de taxa de rede) (`packages/core/src/sandbox/windows/GeminiSandbox.cs`); seleção em `packages/core/src/services/sandboxManagerFactory.ts`. "Sandbox expansion": pedido de permissão extra quando um comando é negado ou previsto como necessitando (só doc: `docs/cli/sandbox.md`; código relacionado em `packages/core/src/sandbox/utils/proactivePermissions.ts`, `sandboxDenialUtils.ts`).

### 7.2 Permissões e política
- Modos de aprovação: enum `default`, `autoEdit`, `yolo`, `plan` (`packages/core/src/policy/types.ts`, linhas 49–54); no settings o valor exposto é `auto_edit`, e YOLO só via linha de comando (`packages/cli/src/config/settingsSchema.ts` ~linha 240–247; `docs/cli/settings.md`).
- Policy Engine em TOML com faixas de prioridade Default(1) < Extension(2) < Workspace(3) < User(4) < Admin(5); `ask_user` exige interação mesmo em YOLO (`packages/core/src/policy/policies/yolo.toml`). Políticas embutidas: `agents`, `conseca`, `discovered`, `non-interactive`, `plan`, `read-only`, `sandbox-default`, `write`, `yolo` (`packages/core/src/policy/policies/`). Regex de política compilada com RE2 (`re2js`) para tempo linear (`packages/core/src/policy/safe-regex.ts`). Verificação de integridade de política (`packages/core/src/policy/integrity.ts`). Testes específicos de segurança de shell: `shell-safety*.test.ts`, `shell-substitution.test.ts`, `shell-argument-expansion.test.ts`.
- **Conseca** (desligado por padrão, `enableConseca ?? false`): checador em processo que usa um LLM para gerar, a partir do prompt do usuário, uma política allow/deny/ask_user por ferramenta e depois aplicá-la (`packages/core/src/safety/conseca/conseca.ts`, `policy-generator.ts`, `policy-enforcer.ts`; `packages/core/src/config/config.ts` linha 1334; `packages/core/src/policy/policies/conseca.toml`).
- **Trusted folders**: workspace não confiável não carrega skills de workspace (`skillManager.ts`); diálogo e fase de descoberta (`packages/core/src/services/FolderTrustDiscoveryService.ts`; só doc `docs/cli/trusted-folders.md`).
- **Sanitização de ambiente**: variáveis com `TOKEN`, `SECRET`, `KEY` etc. no nome ou valores com chave privada PEM são removidas (`packages/core/src/services/environmentSanitization.ts`, linhas 52–189).
- **Enterprise**: `system-defaults.json` e settings de sistema (`packages/cli/src/config/settings.ts`, linhas 109–128); docs dizem que não é barreira contra admin local malicioso (só doc: `docs/cli/enterprise.md`).
- **Subagentes**: um subagente não recebe ferramentas do tipo agente, mesmo com `*` (`packages/core/src/agents/local-executor.ts`, linhas 206–210).

### 7.3 Egress por padrão
- `privacy.usageStatisticsEnabled` padrão `true` (`packages/cli/src/config/settingsSchema.ts` ~linha 979); eventos enviados ao Clearcut `https://play.googleapis.com/log` (`packages/core/src/telemetry/clearcut-logger/clearcut-logger.ts` linha 244).
- Download sob demanda de modelos whisper do Hugging Face (seção 4).

### 7.4 Supply-chain (lente REPO_ANALYSIS_PROTOCOL, parcial)
- Scripts de ciclo de vida: raiz `prepare: husky && npm run bundle`; `vscode-ide-companion` `prepare: npm run generate:notices`; nenhum `preinstall`/`postinstall` nos `package.json` dos pacotes (`package.json`, `packages/*/package.json`).
- GitHub Actions: 213 referências `uses:` externas, 179 fixadas por SHA de 40 caracteres (medido por grep em `.github/workflows/`).
- `package-lock.json` versionado. Dependência de fork de terceiro para Ink (`@jrichman/ink`).
- Não consultada threat-db; `npm audit` não executado (proibido rodar ferramenta sobre o alvo).

## 8. Observabilidade, testes, CI e maturidade

- **Telemetria**: OpenTelemetry SDK com exportadores OTLP gRPC, exportadores GCP e de arquivo, monitores de memória/event loop, heap snapshot, startup profiler (`packages/core/src/telemetry/`). Destinos Jaeger/Genkit/Google Cloud: só doc (`docs/cli/telemetry.md`).
- **Testes**: 1013 arquivos `*.test.ts(x)`, 121 snapshots; diretórios `integration-tests/`, `memory-tests/`, `perf-tests/`, `evals/` (47 arquivos, p.ex. `answer-vs-act.eval.ts`, `auto_memory_contract.eval.ts`) (`git ls-files`). Scripts de integração com sandbox `none`/`docker` e `deflake` (`package.json`).
- **CI**: 47 workflows, incluindo `ci.yml`, `chained_e2e.yml`, `evals-nightly.yml`, `memory-nightly.yml`, `perf-nightly.yml`, `smoke-test.yml`, `verify-release.yml`, cadeia `release-*` (nightly, promote, rollback, patch em 4 etapas), e triagem automatizada com Gemini (`gemini-automated-issue-triage.yml`, `gemini-scheduled-pr-triage.yml`, `gemini-automated-issue-dedup.yml`) (`ls .github/workflows`).
- **Bot do repositório**: `tools/gemini-cli-bot` descrito como "Cognitive Repository" em duas camadas: "Pulse" (cron de 30 min, `gemini-cli-bot-pulse.yml`) e "Brain" (`gemini-cli-bot-brain.yml`) (só doc: `tools/gemini-cli-bot/README.md`). `tools/caretaker-agent` tem `Dockerfile` e `cloudrun/`.
- **Maturidade**: versão 0.x nightly; ciclo nightly → preview semanal → stable (só doc: `docs/releases.md`). Vários recursos marcados experimentais (Auto Memory, tracker, voz, LXC, roteamento local).

## 9. Limitações e lacunas observadas

- Restrito a licenças Code Assist pagas ou chaves pagas de API/Vertex; sem camada gratuita (só doc: `README.md`).
- Não ajustado para Gemini 4+ (só doc: `README.md`).
- Rewind não desfaz edições manuais nem efeitos do shell (só doc: `docs/cli/rewind.md`).
- Ambos os sandboxes vêm desligados por padrão (`tools.sandbox` `undefined`, `security.toolSandboxing` `false`), e o Conseca também (seção 7).
- Estatísticas de uso ligadas por padrão (seção 7.3).
- Subagentes não chamam outros subagentes (sem recursão) (`local-executor.ts`).
- Nada de app móvel, bot de mensagem ou acesso remoto por celular: buscas por telegram/whatsapp/mobile/android/iOS só acham detecção do IDE Android Studio, um caso `process.platform === 'android'` em `packages/cli/index.ts` e uma imagem de documentação. O único acesso "remoto" é o servidor A2A preso a `localhost`.
- Tracker marcado experimental (só doc: `docs/tools/tracker.md`).
- `[NÃO-VERIFICADO]`: a ausência de contagem de tokens em cache para usuários OAuth (citada em `docs/resources/faq.md`); detalhes do teste de crescimento de heap em `memory-tests/`.

## 10. Lentes executadas e skips

| lente | status | justificativa |
|---|---|---|
| **REPO_ANALYSIS_PROTOCOL** (código-fonte + supply-chain) | **executada, de forma parcial, direto pelo coordenador** | Por instrução da tarefa (rascunho como mapa, conferir no código) e com outros 6 agentes da sessão já ativos, a leitura foi feita **diretamente, só leitura** (Read/Grep/Glob, `git ls-files`, `wc`, `sed`, `grep`), sem delegar a `agente-avaliador-repo` e sem executar nada do alvo. Ficaram de fora: threat-db, `npm audit`, leitura linha a linha de `packages/cli/src/utils/sandbox.ts` e dos perfis `.sb`. **Este relatório não passou por auditoria isolada (juiz≠gerador)**: precisa de `agente-auditar` antes de alimentar decisões. |
| **REA** (binário/runtime) | SKIP | Alvo é código-fonte. O único binário relevante (helper `GeminiSandbox.cs`) vem como fonte; nenhum binário SEA ou imagem de sandbox foi baixado. |
| **mimic** (API dinâmica/tráfego real) | SKIP | Exigiria instalar e rodar o CLI/servidor A2A (fora do escopo). Superfícies descritas estaticamente (A2A `app.ts`/`auth.ts`, ACP `acp/`, IDE `ide-server.ts`). Gatilho para depois: rodar em ambiente descartável e capturar o egress padrão (Clearcut, Code Assist). |

**Ponto de partida: rascunho GhostCLI** (`docs/reverse-engineering/rascunhos-ghost/gemini-cli.md`, gerado por outro modelo, não conferido). Conferi as ~45 afirmações dele. Contagens e versões batem (3075 arquivos, 1805 `.ts`, 425 `.tsx`, 47 workflows, versão, Apache-2.0, `^1.99.0`). **Corrigi 8 afirmações, removi 3 e preenchi 2 lacunas**, além de acrescentar o que faltava (Conseca, sandbox por ferramenta, sandbox nativo Windows, Auto Memory/`confucius`, `browser_agent`, voz, worktrees, egress de telemetria, supply-chain). Exemplos:
1. **Hooks** "estritamente via JSON em stdin/stdout": errado. Existe também `HookType.Runtime`, uma função que roda dentro do processo (`packages/core/src/hooks/types.ts`).
2. **Tracker** em `.gemini/tmp/tracker/<session-id>`: caminho errado. O real é `~/.gemini/tmp/<id-do-projeto>/<sessionId>/tracker/<id>.json` (`storage.ts`).
3. **Checkpointing** como "salvamento e retomada de conversas": confunde duas coisas. Checkpoint é snapshot de arquivos num git sombra (`gitService.ts`); retomada de sessão é a gravação `.jsonl` + `/resume`.
4. **Sandbox**: o rascunho listava só Seatbelt/Docker/Podman/runsc/lxc e punha os perfis `permissive-open…strict-proxied` como gerais. Os perfis são só do macOS. Faltavam o sandbox por ferramenta (bwrap / Seatbelt / C# com Restricted Token + Job Object) e o fato de tudo vir desligado por padrão.
5. **Removidos** os juízos comparativos ("capacidade rara", "sem necessidade de adaptadores proprietários", "Framework robusto"), que o código não sustenta e esta lente não admite. Também corrigi `auto_edit` (no enum é `autoEdit`) e completei a lista de subagentes embutidos (faltavam `browser_agent` e `confucius`). O "[NÃO CONSTA NO RESUMO]" sobre celular e o "conteúdo não consta" sobre agentes remotos foram resolvidos lendo código e docs.

## Funcionalidades marcantes

- **Sandbox nativo do Windows por ferramenta**: helper C# com Restricted Tokens, nível de integridade e Job Objects (kill-on-close, limite de processos, taxa de rede) (`packages/core/src/sandbox/windows/GeminiSandbox.cs`), ao lado de bwrap no Linux e Seatbelt no macOS (`packages/core/src/services/sandboxManagerFactory.ts`).
- **Conseca**: política de segurança gerada por LLM a cada prompt (allow/deny/ask_user com restrições por ferramenta) e aplicada como checador em processo (`packages/core/src/safety/conseca/`).
- **Policy Engine TOML em 5 camadas com regex RE2 de tempo linear** e verificação de integridade (`packages/core/src/policy/policies/yolo.toml`, `safe-regex.ts`, `integrity.ts`).
- **Consentimento de extensão ligado ao conteúdo**: assinatura SHA-256 por arquivo com marcadores de link externo/pendente, que força novo consentimento quando o conteúdo muda (`packages/cli/src/config/extensions/contentSignature.ts`, `consent.ts`).
- **Auto Memory com subagente extrator**: o `confucius` minera sessões passadas e propõe patches de memória e skills numa caixa de entrada para aprovação (`packages/core/src/agents/skill-extraction-agent.ts`, `packages/core/src/services/memoryService.ts`).
- **Três protocolos de agente no mesmo código**: ACP stdio (`packages/cli/src/acp/`), servidor A2A local com token e checagem de Host/Origin (`packages/a2a-server/src/http/auth.ts`), cliente A2A para subagentes remotos (`packages/core/src/agents/remote-invocation.ts`), mais MCP como cliente e, na extensão VS Code, como servidor (`packages/vscode-ide-companion/src/ide-server.ts`).
- **Roteamento de modelo componível** com classificadores (inclusive Gemma local) e fallback (`packages/core/src/routing/strategies/`).
