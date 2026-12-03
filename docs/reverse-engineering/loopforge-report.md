# Relatório de engenharia reversa por leitura: Tencent/LoopForge

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 42 afirmações centrais conferidas contra o código do repo e do zylos; 5 edições aplicadas (3 correções de conteúdo, 2 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/Tencent/LoopForge (`README.md:76` `git clone`) |
| Commit | `7bf32f0b352aabedb26a6589676c6055b3ac87ee`, de 02/12/2026 (cabeçalho medido). Clone raso: `raso=true` |
| Versão | `ghcr.io/tencent/loopforge:0.4.3` (`compose.yaml:43`, `compose.yaml:85`); CHANGELOG.md existe no cabeçalho mas não foi lido |
| Licença | MIT (`LICENSE:5`, `LICENSE:9-15`); terceiro-parties mantêm licenças próprias (`LICENSE:18-25`) |
| Linguagens | Go (núcleo da plataforma, engine, runner, httpapi), TypeScript/JSX/TSX (web, chatbot, e2e, monaco, vscode-web), Python (scripts de instalação e teste), SQL (migrations), YAML (CI/CD), Shell (scripts de start) |
| Arquivos versionados | 4056 (cabeçalho medido) |

Medição de tamanho, pelo cabeçalho (contagem de arquivos por extensão; linhas não foram medidas aqui, só arquivos):

| Ext. | Arquivos |
|---|---|
| .go | 1843 |
| .js | 391 |
| .json | 379 |
| .md | 291 |
| .mjs | 199 |
| .py | 163 |
| .svg | 115 |
| .ts | 113 |
| .css | 93 |
| .jsx | 71 |
| .sql | 65 |
| .png | 57 |
| .sh | 50 |
| (sem ext.) | 32 |
| .mdc | 28 |
| .html | 27 |
| .mp3 | 23 |
| .woff2 | 20 |
| .txt | 14 |
| .yml / .yaml | 12 / 11 |
| .toml | 10 |
| .gitignore | 6 |
| .tsx | 5 |
| .gitkeep | 4 |

Distribuição por diretório (cabeçalho): web/vscode-web 722 · internal/httpapi 570 · internal/repo 268 · internal/runtime 248 · internal/engine 175 · web/monaco 153 · chatbot/src 150 · internal/domain 127 · webtest/tests 96 · local/skills 92 · web/app 87 · local/.codebuddy 86 · local/.claude 81 · local/.cursor 81 · internal/runner 75 · chatbot/tests 66 · local/tools 65 · internal/gitwork 43 · local/.codex 42 · internal/knowledge 37 · internal/botinteraction 36 · internal/tracker 34 · internal/managedcli 31.

## 2. Propósito e público

- **O código faz:** workspace self-hosted onde times entregam software com coding agents. O usuário conversa com o **Main Bot** em chat; ele abre um workspace Docker, clona repositórios, delega a papéis do projeto (subagentes) e abre o PR (`README.md:37-39`). Quando um jeito de trabalhar se prova, vira um **LOOP** (`README.md:37`).
- **O doc diz** que LoopForge orquestra CLIs de agent (CodeBuddy, Codex, Claude Code, OpenCode, Cursor CLI, Antigravity, Kimi Code, Pi, DeepSeek Harness, ZCode) e adiciona "roles, sandboxes, checkpoints and history around them" (`README.md:39`).
- **Público:** times de engenharia em infraestrutura própria (`README.md:11`, `README.md:136`). Há modo single-user e multi-projeto; signup controlado por `AGENTFLOW_ALLOW_SIGNUP` (`compose.yaml:54`).

## 3. Arquitetura e stack

Monolito em Go com dois binários (`cmd/agentflow/main.go:78`, `cmd/agentflow-runner/main.go:23`). Front-end embutido em `chatbot/` e `web/`. Banco MySQL único (`compose.yaml:3-19`, `cmd/agentflow/main.go:93`).

| Camada | Pacote | Peças-chave (âncora) |
|---|---|---|
| Entrada | `cmd/agentflow` | `main` (`cmd/agentflow/main.go:78`); flags de role/api/worker/tls/MySQL (`:85-99`); `.env` loader (`:37-76`) |
| Runner CLI | `cmd/agentflow-runner` | daemon que conecta ao plano de controle por HTTPS (`cmd/agentflow-runner/main.go:19-22`, `:23-85`) |
| API HTTP | `internal/httpapi` | 570 arquivos; handlers por domínio (`AGENTS.md:64-78`) |
| Engine | `internal/engine` | orquestração de LOOPs (`internal/engine/engine.go:20-105`); nós (`internal/engine/node_execute.go:462`); sub-LOOP (`internal/engine/sop_node.go:18`); roteamento (`internal/engine/workflow_routing.go:186`) |
| Domínio | `internal/domain` | tipos `Run`, `NodeRun`, `WorkflowDefinition`, `WorkflowNode`, `Runner` (`internal/domain/run.go:10-56`, `internal/domain/workflow.go:39-82`, `internal/domain/runner.go:300-330`) |
| Repo | `internal/repo` | um `XxxRepo` por domínio (`AGENTS.md:12-29`); Store só compõe e gerencia conexão (`AGENTS.md:33-46`) |
| Runtime | `internal/runtime` | sandboxes Docker/bwrap/seatbelt (`internal/runtime/sandbox_docker.go:22-44`); browser; git credential helpers |
| Runner daemon | `internal/runner` | workspaces, sandboxes compartilhados por run (`internal/runner/run_sandbox.go:27-108`) |
| Persistência | MySQL + GORM + volumes Docker | `compose.yaml:3-19`, `compose.yaml:115-117` |

Stack principal lida nos arquivos: Go (1.26.11+ em `README.md:138`), MySQL 8.4 (`compose.yaml:4`), Gin (`cmd/agentflow/main.go` [NÃO-VERIFICADO: linha não confirmada]), GORM (referenciado em `AGENTS.md:44`), Docker via CLI `docker` (`internal/runtime/sandbox_docker.go:108-113`), Node.js 22 (`.github/workflows/platform.yml:21`), Playwright para e2e (`:100`).

## 4. Funcionalidades principais

**LOOPs — tipos de nó** (`internal/domain/workflow.go:39-82`):
- `agent` (`:54`, `AgentID` em `:58`) — papel com prompt, executor, modelo, regras, skills e MCP tools.
- `script` (`:54`, `Script` em `:65`, `ScriptLanguage` em `:64`) — passo determinístico (build/test/lint).
- `approval` (`:54`, chamado de "human gate" no doc) — pausa até aprovação humana; `TaskPrompt` em `:44` descreve o que o aprovador confere.
- `sop` (`:54`, `SOPWorkflowID` em `:61`) — sub-LOOP.
- Preview build é nó implícito `af-preview-build` (`internal/httpapi/assistant_sop_designer.go:67`).

**Devolução de trabalho (rework):** cada nó tem `RejectTo` (`internal/domain/workflow.go:74`) e `OnFailure` (`:75`). O agent pode submeter decisão `rework` via MCP `submit_gate_result` (`internal/engine/gate_submit.go:60-73`); `applyGateResult` mapeia `rework` para `reject` desde que exista `rejectTarget` (`internal/engine/gate_submit.go:89-108`). Teste e2e valida rework real no mesmo workspace (`e2e/api/30-runs.test.mjs:58-67`).

**Sub-LOOP:** `executeSOPNode` (`internal/engine/sop_node.go:18-169`) instancia run filho que compartilha o checkout do pai (`:84-86`); proteção contra ciclos e limite de 6 níveis em `guardSOPCycle` (`internal/engine/sop_node.go:38`, `:171-201`); handoff de artefatos em `importChildArtifacts` (`:274-325`).

**Seleção de sandbox:** `selectSOPSandbox` (`internal/engine/sop_sandbox.go:41-87`) escolhe entre Docker nativo, sandboxes de projeto e preferências de repositório; usa `SelectSOPSandbox` callback para LLM decidir quando há múltiplas candidatas (`:122-126`).

**Sandbox Docker:** `dockerSandbox` (`internal/runtime/sandbox_docker.go:22-44`) com `Exec`, `Recreate`, `BindWorkspace` (`:147-186`, `:513-531`); imagens cacheadas por SHA-256 do Dockerfile (`:819-840`); limites de CPU/memória/storage (`compose.yaml:81-84`).

**Roles (papéis):** `AgentDefinition` em `internal/domain`; catálogos de `agents`, `rules`, `skills`, `mcp_servers`, `executors`, `sandboxes` (`AGENTS.md:16`). Designer de LOOP usa AI orchestrator próprio (`internal/httpapi/assistant_sop_designer.go:37`, `:49-70`) e só aceita um draft por turno (`:316-329`).

**Main Bot + Conversation Workspaces:** `RunKindWorkspace = "workspace"` (`internal/domain/run.go:58`); workspaces Docker on-demand com checkout dos repositórios do projeto (`internal/engine/conversation_workspace.go:149-201`); idle TTL de 1h (`:18`, `:20-25`); checkpoints salvam/restauram o workspace (`:238-260`).

**Executors/CLIs suportados** (catálogo): CodeBuddy, Codex, Claude Code, OpenCode, Kimi Code, Pi, DeepSeek Harness, Cursor CLI, Antigravity, ZCode (`README.md:120-130`). Provedores têm `ProviderRequirements` e `CLIStateRequirement` (`internal/runner/run_sandbox.go:213-237`).

## 5. Modelo de extensão / integrações / APIs expostas

- **HTTP API:** handler por domínio em `internal/httpapi/server.go` (`AGENTS.md:64-78`); endpoints de run control (`internal/httpapi/run_control.go:23-57`) expõem `runs_approve`, `runs_reject`, `runs_resume` (`:46-54`).
- **MCP da plataforma:** `AGENTFLOW_PLATFORM_MCP_URL` (`compose.yaml:79`); `ConfigurePlatformMCP` em `internal/engine/engine.go:182-187` registra o endpoint `/mcp` para papéis que habilitam `PlatformMCP`.
- **Runner CLI (agentflow-runner):** daemon outbound HTTPS (`cmd/agentflow-runner/main.go:50-53`); registra-se por `BootstrapToken` (`:31`); recebe `RunnerTask` (`internal/domain/runner.go:520-585`) com `Invocation`, `Sandbox`, `Action` (cleanup_run, archive_preview, pull/push_work_branch, integrate, align_baseline — `:559-571`).
- **MCP tools para agents:** `submit_gate_result` (`internal/engine/gate_submit.go:110-131`) é obrigatório ao fim de cada nó agent; decisões `pass`/`rework`/`fail`/`human` (`:60-73`).
- **Git/GitHub/GitLab:** OAuth app próprio para GitHub (`README.md:134`); SSH known hosts via `AGENTFLOW_GIT_SSH_KNOWN_HOSTS` (`compose.yaml:60`); credenciais HTTP por usuário (`internal/domain/runner.go` [NÃO-VERIFICADO: linha não confirmada]).
- **WeCom notifications:** `wecom-cli` na imagem (`README.md:132`).
- **Composição:** LOOPs genéricos read-only viram templates (`README.md:198`); cópia por projeto; `workflows_clone`/`workflows_save` como ferramentas MCP do designer (`internal/httpapi/assistant_sop_designer.go:60`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Banco principal | MySQL 8.4 (`loopforge`) | `compose.yaml:3-19` |
| Store | `repo.Open(dsn)` + gorm AutoMigrate incremental | `cmd/agentflow/main.go:141-144`, `AGENTS.md:50-60` |
| Migrations | SQL manual em `migrations/` (não automáticas) | `AGENTS.md:48-57`, `compose.yaml:20-38` |
| Credenciais de Bot | criptografadas por `credcrypt.FromEnv()` (keyring) | `cmd/agentflow/main.go:145-149` |
| Session secret | `AGENTFLOW_SESSION_SECRET` (obrigatório) | `cmd/agentflow/main.go:112-114`, `compose.yaml:51` |
| Workspaces | `${LOOPFORGE_DATA_DIR}/workspaces` | `compose.yaml:96`, `compose.yaml:96` |
| Checkpoints | snapshots tar+sha256 de workspace idle | `internal/engine/conversation_workspace.go:461-489` |
| Artefatos | blobs em `run_artifacts` (tamanho médio via migration 042 — `compose.yaml:26`) | `compose.yaml:20-38` |
| Sandboxes | container Docker por run/compartilhado por definição (`runSandboxKey` em `internal/runner/run_sandbox.go:168-184`) | `:27-108` |
| Run lease | TTL 30s por padrão (`AGENTFLOW_RUN_LEASE_TTL`) | `cmd/agentflow/main.go:168-175` |
| Runner state | `~/.agentflow-runner/state.json` | `cmd/agentflow-runner/main.go:33` |
| Retenção | `AGENTFLOW_BOT_BODY_RETENTION_DAYS=90`, `AGENTFLOW_BOT_RECORD_RETENTION_DAYS=180` | `compose.yaml:67-68` |

Persistência é relacional (MySQL) + arquivos no volume `platform-data`. Nenhuma memória vetorial foi identificada [NÃO-VERIFICADO].

## 7. Segurança

- **Scan de secrets:** gitleaks com allowlist para upstream editor distributions (`.gitleaks.toml:1-11`); job dedicado em `.github/workflows/platform.yml:66-68` e `.github/workflows/validate.yml:72-81`.
- **Vuln check Go:** `govulncheck v1.9.0` em `.github/workflows/platform.yml:61`. **threat-db/OSV não foram consultados nesta rodada.**
- **Credenciais:** `AGENTFLOW_PROJECT_CREDENTIAL_KEY` (`compose.yaml:52`); keyring de bots em `internal/credcrypt`; tokens de API com `AGENTFLOW_MCP_TOKEN` (`compose.yaml:59`); tokens de runner nunca expostos em management responses (`internal/domain/runner.go`) [NÃO-VERIFICADO].
- **Cookies:** `AGENTFLOW_SECURE_COOKIES` default `false` (`compose.yaml:55`) — adequado só em rede confiável; README alerta "Is it safe to expose on the internet?" (`README.md:230-231`).
- **Auth:** `AGENTFLOW_AUTH_REQUIRED=true` por padrão (`cmd/agentflow/main.go:115-117`); signup controlado (`compose.yaml:54`).
- **Sandbox:** Docker com `--cap-drop=ALL --security-opt no-new-privileges` em comandos de gate isolados (`internal/runtime/sandbox_docker.go:342-376`); privileged Docker só se runner permitir (`RunnerVersionPrivilegedSandbox="0.13.2"` em `internal/domain/runner.go:206-222`).
- **Rede:** bind `0.0.0.0:8090` (`compose.yaml:45`); `AGENTFLOW_APPROVAL_EGRESS_ALLOW_CIDRS` (`compose.yaml:76`) controla egress em approvals.
- **Telemetria:** eventos de run em `internal/domain/run.go:271-296`; nenhum endpoint de telemetria externa foi visto [NÃO-VERIFICADO se há PostHog/Sentry no runtime].
- **Política de disclosure:** `SECURITY.md:1-22` — report privado via GitHub Security Advisory.

## 8. CI/CD

- **GitHub Actions:** 3 workflows principais em `.github/workflows/`.
  - `platform.yml` (`.github/workflows/platform.yml:1-278`): jobs `core` (Go tests com skip de browser + cobertura), `webtest` (UI sem browser), `browser` (Playwright com Docker, conta e2e provisionada em `:120-147`), `first-run` (instala GHCR pin ou build local se schema mudou — `:222-238`); gate `platform-required` (`:259-278`).
  - `e2e.yml` (`.github/workflows/e2e.yml:1-90`): matrix Python 3.8/3.12 × Node 20/22 em Ubuntu 24.04/latest e macOS; `e2e-browser` renderiza dashboard em Chromium.
  - `validate.yml` (`.github/workflows/validate.yml:1-81`): `validate`, `tcmcp`, `curl-install`, `secrets`.
- **Cobertura:** script `scripts/coverage-go.sh` com mínimo em `scripts/coverage-go.min` (`.github/workflows/platform.yml:49-53`).
- **Release:** imagem GHCR pin em `compose.yaml:43`; `start.sh` faz pull e aplica migrations (`README.md:81-83`).

## 9. Pontos fortes e fracos

**Fortes:**
- Orquestração de LOOPs bem modelada: nós tipados, gates estruturados, rework com `RejectTo`, sub-LOOP com proteção anti-ciclo (`internal/engine/sop_node.go:38`) [corrigido 02/12].
- Sandbox Docker por run com isolamento real (`--cap-drop=ALL`, `--network none` em gates) e cache de imagem por hash.
- Runner daemon outbound-only: plano de controle nunca abre porta inbound (`cmd/agentflow-runner/main.go:19-22`).
- Testes e2e cobrem rework, pause/resume, cancel, retry, child LOOP, parallel branches (`e2e/api/30-runs.test.mjs:25-251`).
- Designer de LOOP com AI orchestrator próprio que só aceita drafts válidos (`internal/httpapi/assistant_sop_designer.go:316-329`).

**Fracos / observações:**
- Frontend chat ainda em chinês (`README.md:192`); UI de gestão em inglês/chinês.
- Monolito Go: `internal/httpapi` tem 570 arquivos — acoplamento alto entre handlers, mitigado por regras em `AGENTS.md:62-78`.
- `LoopForge Local` deprecated (`README.md:200-211`): dois runtimes convivem (plataforma + local), sobrecarga de manutenção.
- Sem memória vetorial ou RAG próprio visível; knowledge em `internal/knowledge` existe [NÃO-VERIFICADO escopo].
- Docker obrigatório para o modo plataforma completo; native bwrap/seatbelt existe mas limitado.

## 10. O que foi lido e o que ficou de fora

**Lidos (com numeração):** `README.md`, `LICENSE`, `AGENTS.md`, `compose.yaml`, `.gitleaks.toml`, `SECURITY.md`, `.github/workflows/platform.yml`, `.github/workflows/e2e.yml`, `.github/workflows/validate.yml`, `cmd/agentflow/main.go`, `cmd/agentflow-runner/main.go`, `internal/engine/engine.go`, `internal/engine/sop_node.go`, `internal/engine/sop_sandbox.go`, `internal/engine/run_control.go`, `internal/engine/gate_submit.go`, `internal/engine/workflow_routing.go`, `internal/engine/node_execute.go` (parcial), `internal/engine/conversation_workspace.go`, `internal/engine/workspace_preparation.go`, `internal/runtime/sandbox_docker.go` (parcial), `internal/runtime/conversation_sandbox.go`, `internal/runtime/runner.go`, `internal/domain/run.go`, `internal/domain/workflow.go`, `internal/domain/runner.go` (parcial), `internal/domain/approval_reason.go`, `internal/httpapi/run_control.go`, `internal/httpapi/assistant_sop_designer.go`, `internal/httpapi/assistant_approval.go`, `internal/runner/run_sandbox.go`, `internal/runner/workspace.go` (parcial), `e2e/api/45-delivery-model.test.mjs`, `e2e/api/30-runs.test.mjs`.

**Não lidos** (cobertura parcial do repo de 4056 arquivos): maior parte de `internal/repo/*` (268 arquivos), `internal/httpapi/*` (570 arquivos, exceto os três lidos), `web/vscode-web/*` (722), `web/monaco/*` (153), `chatbot/src/*` (150), `local/*` (deprecated), `internal/knowledge`, `internal/managedcli`, `internal/gitwork`, `internal/botinteraction`, `internal/tracker`, `internal/preview`, `internal/evolution`, `internal/mcpserver`, `internal/mcpclient`, `internal/gatemcp`, `internal/credcrypt`, `internal/cronexpr`, `internal/gitegress`, `internal/procwatch`, `internal/observability`, `internal/auth`, `internal/config`, `internal/schedule`, `internal/runeval`, `internal/gongfeng`, `internal/notification`, `migrations/*`, `scripts/*`, `docs/*`, `web/app/*`, `webtest/*`, `e2e/*` além dos dois testes citados. Nada do código TypeScript/JSX do frontend foi aberto.

## 11. Para o zylos-next (F34)

Licença MIT (`LICENSE:9-15`) → código pode ser copiado e adaptado para o zylos-next (Rust, runtime multiagente pessoal) com atribuição do copyright da Tencent. Não há cláusula AGPL nem copyleft.

O que vale portar, ligado aos itens F34:

- **Modelo de LOOP como DAG de nós tipados.** Copiar o schema de `WorkflowNode`/`WorkflowEdge` (`internal/domain/workflow.go:39-120`) quase 1:1 em Rust (serde). Tipos `agent`/`script`/`approval`/`sop` cobrem o foco. Regra `JoinRule` (`none_failed_min_one_success`/`all_success`) e `DefaultTarget` são bons defaults.
- **Gate estruturado `submit_gate_result`.** Decisões `pass`/`rework`/`fail`/`human` com `reason` obrigatório e `actionRequired` para `human` (`internal/engine/gate_submit.go:40-83`). Em Rust, estender `GateDecision` (crates/zylos-personalities/src/plan_first_gate.rs:29) + validação no MCP tool server. [corrigido 02/12] A instrução de prompt que força o agent a chamar o tool (`internal/engine/gate_submit.go:110-131`) é portável direto para os system prompts do zylos.
- **Devolução de trabalho (`RejectTo`).** Campo por nó (`internal/domain/workflow.go:74`) + lógica de `applyGateResult` (`internal/engine/gate_submit.go:89-108`) que degrada `rework` sem target para `fail`. Fácil de reimplementar sobre o engine de tasks do zylos.
- **Sub-LOOP com proteção anti-ciclo.** `guardSOPCycle` com limite `maxSOPNesting=6` (`internal/engine/sop_node.go:38`, `:171-201`) e handoff de artefatos por `ArtifactContract` (`:274-325`). Portar a semântica de "filho compartilha checkout do pai" para o modelo de workspaces do zylos.
- **Seleção de sandbox por projeto/repo.** `selectSOPSandbox` (`internal/engine/sop_sandbox.go:41-87`) com preferência por repositório, fallback para sandbox default e escolha assistida por LLM quando há múltiplas candidatas [corrigido 02/12]. No zylos, substituir Docker por sandbox do runtime Rust (processos isolados/namespaces) e manter a mesma API de seleção.
- **Runner/worker outbound-only.** O modelo de `agentflow-runner` (`cmd/agentflow-runner/main.go:19-22`) [corrigido 02/12] — daemon que só faz HTTPS de saída, recebe `RunnerTask` e mantém credenciais locais — é um bom molde para um "zylos-runner" que executa nodes em máquinas pessoais sem abrir porta. A ideia é reimplementável; o código Go em si não compila em Rust, mas os contratos (`RunnerTask`, `RunnerInvocation`, `RunnerSandboxSpec` em `internal/domain/runner.go:520-640`) viram specs JSON idênticas.
- **Human gate com reason contextual.** `ApprovalWaitReason` (`internal/domain/approval_reason.go:11-45`) assembles the phrase "LOOP X has set a manual gate at this step: Y is completed, and an authorized member needs to inspect the result and confirm; if rejected, it can be sent back to Z to redo". Adaptar para PT-BR no zylos é trivial e dá UX muito melhor que um "aguardando aprovação" genérico.
- **Conversation workspace idle + checkpoint.** TTL de 1h (`internal/engine/conversation_workspace.go`) e ciclo begin→save→restore→cleanup (`:52-71`, `:128-139`, `:419-529`) são um blueprint para o "bot principal com sandbox e repositórios" do F34 [NÃO-VERIFICADO]. Em Rust, usar `tokio::time::sleep` + tar+zstd para snapshots.

O que **não** portar (deixar como ideia):

- `internal/repo` e `internal/httpapi` — acoplados a GORM/MySQL e Gin; o zylos-next usa stack Rust diferente (ex.: SQLx/axum ou sled).
- Frontend chinês em `chatbot/` — o zylos tem sua própria UI; reusar só o layout do LOOP designer (canvas com nós e edges condicionais).
- Catálogo de 10 CLIs de agent — o zylos-next é runtime pessoal; plugar só os providers que fizerem sentido (ex.: Claude Code, Codex) como adapters do runtime multiagente.
- `LoopForge Local` deprecated — não copiar essa bifurcação.

Atribuição obrigatória ao portar: manter o aviso `Copyright (C) 2026 Tencent` e o texto MIT nos arquivos derivados, conforme `LICENSE:20`. Arquivos de terceiros listados em `LICENSE:18-25` (superpowers MIT, etc.) mantêm licenças próprias — conferir um a um se forem efetivamente copiados.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 123 |
| Corretas de primeira | 113 |
| Realocadas para a linha real do símbolo | 4 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 6 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 125 |
| Corretas (arquivo, linha e símbolo) | 123 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
