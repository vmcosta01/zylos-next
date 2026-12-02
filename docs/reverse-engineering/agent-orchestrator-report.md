# Relatório de engenharia reversa por leitura: OrchestratorInc/agent-orchestrator

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 48 afirmações centrais conferidas contra o código do repo e do zylos; 3 edições aplicadas (2 correções de conteúdo, 1 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 0 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/OrchestratorInc/agent-orchestrator (`README.md:13`) [NÃO-VERIFICADO] |
| Commit | `4b82f7e5b020e7fd5207ea3e9b21302722d61c99`, de 02/12/2026. Clone raso: true |
| Versão | [NÃO-VERIFICADO] |
| Licença | Apache-2.0 (`LICENSE:1`; `README.md:250`) |
| Linguagens | Go (daemon/backend), TS/TSX (frontend/mobile), Swift, Kotlin, SQL, Shell |
| Arquivos versionados | 9115 |

Medição de tamanho (apenas contagem de arquivos por extensão do cabeçalho):

| Ext. | Arquivos |
|---|---|
| .go | 3640 |
| .ts | 2366 |
| .tsx | 1485 |
| .png | 399 |
| .sql | 334 |
| .md | 164 |
| .json | 137 |
| .xml | 84 |
| .svg | 78 |
| .mjs | 71 |
| .mdx | 59 |
| .txt | 36 |
| .yml | 30 |
| .swift | 23 |
| .js | 21 |
| .sh | 20 |
| .html | 20 |
| .py | 19 |
| .po | 17 |
| .css | 14 |
| .kt | 8 |
| Outros | 86 |

Fonte por diretório principal: backend/internal 3990 arquivos · frontend/src 2484 · packages/mobile 1896 · frontend/e2e 106 · packages/product-ui 46.

## 2. Propósito e público

- **O código faz:** é um daemon Go de longa duração que supervisiona frotas paralelas de agentes de codificação IA. O sistema isola cada tarefa em seu próprio worktree Git, gerencia o ciclo de vida do terminal/chat, observa PRs/CI e injeta feedback (nudges) automaticamente no agente trabalhador.
- O README diz: "Run a fleet of coding agents while keeping branches, reviews, and CI failures manageable" (`README.md:10`).
- **Público:** engenheiros e QA coordenando múltiplos repositórios e agentes simultâneos, usando desktop (Electron), mobile (Expo) ou CLI.

## 3. Arquitetura e stack

O daemon segue um pipeline de três estágios: OBSERVE (fatos externos) -> UPDATE (fatos duráveis) -> DERIVE (status de tela) (`docs/architecture.md:42-46`). O doc diz: "Display status is never stored. It is computed at read time from durable facts" (`docs/architecture.md:49`).

| Camada | Pacote / Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI / Entry | backend/cmd/ao | `main` em `backend/cmd/ao/main.go:10` |
| Domínio | backend/internal/domain | `KanbanColumn` em `backend/internal/domain/kanban.go:8`; `Review` em `backend/internal/domain/review.go:19` |
| Lifecycle | backend/internal/lifecycle | `Manager` em `backend/internal/lifecycle/manager.go:248` (reduz hooks e observações) |
| Workspace | backend/internal/adapters/workspace | `Workspace` em `backend/internal/adapters/workspace/gitworktree/workspace.go:125`; `Router` em `backend/internal/adapters/workspace/router/router.go:33` |
| Review / Auto | backend/internal/review, autoreview | `Coordinator` em `backend/internal/autoreview/coordinator.go:49`; `Launcher` em `backend/internal/review/launcher.go:59` |
| SCM / Browser | backend/internal/adapters | `Provider` (GitHub) em `backend/internal/adapters/scm/github/provider.go:47`; `Broker` em `backend/internal/browserruntime/broker.go:153` |
| Persistência | backend/internal/storage | SQLite + CDC Poller (`docs/architecture.md:308`) |

Stack observada: Go 1.27+ (`.github/workflows/go.yml:194`), SQLite (modernc.org), Cobra, Electron/React (frontend), Expo (mobile).

## 4. Funcionalidades principais (Foco F34.3 e F34.5)

**F34.3: Agente principal, worktrees e raias por estado**
- **Worktrees isolados:** O `Workspace` cria worktrees Git sob um root gerenciado (`backend/internal/adapters/workspace/gitworktree/workspace.go:309`). Suporta projetos multi-repo com `CreateWorkspaceProject` (`backend/internal/adapters/workspace/gitworktree/workspace.go:455`), criando branches coordenadas e fazendo rollback transacional (`rollbackWorkspaceProjectPreparation` em `backend/internal/adapters/workspace/gitworktree/workspace.go:646`) se qualquer repo falhar.
- **Raias (Kanban):** O estado não é persistido. `KanbanColumn` (`backend/internal/domain/kanban.go:8`) define as raias (building, validating, needs_review, ready, archive). O `Service` deriva a colocação na raia lendo `activity_state`, fatos de PR e CI do SQLite (`docs/architecture.md:252-258`).
- **Roteamento de Workspace:** O `Workspace` (`backend/internal/adapters/workspace/router/router.go:33`) decide entre o adaptador Git (para projetos com repo) e o adaptador Scratch (diretórios planos para agentes standalone). [corrigido 02/12]

**F34.5: Retorno automático, revisor e navegador**
- **Feedback automático (CI/Conflito/Review):** O `SCM Observer` lê a API do GitHub/GitLab. O `Manager` (`backend/internal/lifecycle/manager.go:248`) detecta feedback acionável e dispara "nudges" (mensagens injetadas) para o TUI ou Chat do agente dono do branch (`docs/architecture.md:729-758`).
- **Agente Revisor:** O `Coordinator` (`backend/internal/autoreview/coordinator.go:49`) varre sessões ociosas e avalia elegibilidade (`EvaluateSession` em `backend/internal/autoreview/coordinator.go:86`). Se elegível, chama o `Trigger` que usa o `Launcher` (`backend/internal/review/launcher.go:59`) para spawnar um painel de revisor (TUI ou Chat) no worktree do trabalhador.
- **Navegador por trabalhador:** O `Broker` (`backend/internal/browserruntime/broker.go:153`) atua como ponte entre o daemon e o Electron/Chrome. Comandos de browser são correlacionados por `SessionID` (`backend/internal/browserruntime/broker.go:104`), permitindo que cada agente tenha seu próprio target de WebContents ou use a extensão Chrome (`backend/internal/browserchrome/chrome.go:7`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Adapters de Agentes e Revisores:** O registro de revisores (`Constructors` em `backend/internal/adapters/reviewer/registry.go:43`) lista 20+ adapters (claudecode, cursor, aider, codex, etc). Cada adapter implementa a interface `ports.Reviewer`.
- **SCM Multi-Provider:** O `scm_wiring.go` (`backend/internal/daemon/scm_wiring.go:25`) inicializa providers GitHub e GitLab em paralelo. Falhas de credencial em um não bloqueiam o outro.
- **Browser Bridge:** Integração com Chrome via Native Messaging (`backend/internal/browserchrome/chrome.go:7`), usando um manifesto que aponta para um socket local do daemon. [corrigido 02/12]
- **Chat / TUI Handoff:** O sistema suporta transições duráveis entre modos de interface (`docs/architecture.md:491`), preservando o ID da conversa nativa e o histórico.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Fatos duráveis | SQLite (sessions, pr, pr_checks, change_log) | `docs/architecture.md:796-872` |
| CDC / Eventos | Poller na tabela `change_log` -> SSE | `docs/architecture.md:308-318` |
| Estado de voo (memória) | `flights`, `steps`, `pendingLaunches` | `backend/internal/lifecycle/manager.go:284-295` |
| Worktrees | Sistema de arquivos Git (`.git/worktrees`) | `backend/internal/adapters/workspace/gitworktree/workspace.go:42-51` |
| Snapshots de rollback | Refs Git ocultas (`refs/ao/snapshots/`) | `backend/internal/adapters/workspace/gitworktree/workspace_integration_test.go:678` |
| Prompt de Review | Arquivos imutáveis em `dataDir/prompts/` | `backend/internal/review/launcher.go:419-427` |

O estado de exibição (Working, Needs you, CI failed) é estritamente derivado. O doc diz: "Display status like working, needs_input, ci_failed, mergeable are computed at read time" (`docs/architecture.md:65`).

## 7. Segurança

- **Browser Runtime Token:** O daemon gera um token criptográfico (`NewToken` em `backend/internal/browserruntime/broker.go:218`) e o passa via stdin privado (`AO_BROWSER_RUNTIME_TOKEN_STDIN` em `backend/internal/browserruntime/broker.go:36`). O `helloRejection` (`backend/internal/browserruntime/broker.go:529`) valida o token e a versão do protocolo antes de aceitar a conexão.
- **Path Traversal:** O adaptador de worktree valida caminhos para evitar fugas do root gerenciado, retornando `ErrUnsafePath` (`backend/internal/adapters/workspace/gitworktree/workspace.go:35-40`).
- **Segredos SCM:** Tokens são resolvidos via variáveis de ambiente (`AO_GITHUB_TOKEN`) ou shell-out (`gh auth token`), com preflight opcional para não bloquear o startup (`backend/internal/daemon/scm_wiring.go:54-58`).
- **Redação de Logs:** O provedor GitHub trunca e sanitiza logs de falha de CI antes de exibi-los (`backend/internal/adapters/scm/github/provider.go:23-26`).
- **Aviso explícito:** threat-db/OSV não foram consultados nesta rodada. A análise de segurança baseou-se apenas na leitura estática dos fluxos de autenticação e E/S.

## 8. Testes e CI

- **Sharding e Paralelismo:** O CI divide testes Go em shards (`.github/workflows/go.yml:28`) e usa scripts personalizados para testes de storage que rodam serialmente por minutos (`.github/workflows/go.yml:75`).
- **Testes de Integração Git:** `workspace_integration_test.go` (`backend/internal/adapters/workspace/gitworktree/workspace_integration_test.go:17`) testa cenários reais de `git worktree`, incluindo rollback de branches preparadas canceladas (`backend/internal/adapters/workspace/gitworktree/workspace_integration_test.go:162`) e recuperação de registros órfãos (`backend/internal/adapters/workspace/gitworktree/workspace_integration_test.go:733`).
- **Drift de Codegen:** O CI valida se queries `sqlc` e schemas TypeScript gerados estão sincronizados com o código (`.github/workflows/go.yml:217-234`).
- **E2E Gate:** Contratos de veredito E2E são testados com o test runner nativo do Node (`.github/workflows/e2e-gate-tests.yml:1-10`).

## 9. Documentação e DX

- **Design System:** O `DESIGN.md` (`DESIGN.md:6`) é rigoroso, definindo tokens de superfície, tipografia e regras anti-padrão para a UI Electron/React. Exige que "borders are exceptional structure, never default decoration" (`DESIGN.md:245`).
- **Arquitetura:** O `docs/architecture.md` documenta extensivamente o modelo mental de "fatos vs status", handoffs de interface e o contrato de hibernação de Chat (`docs/architecture.md:67-79`).
- **Error IDs:** Existe um gerador e registro imutável de IDs de erro (`.github/workflows/go.yml:240-251`), garantindo que telemetria e logs mantenham vocabulário estável.

## 10. O que foi lido e o que ficou de fora

**Lido:** `README.md`, `LICENSE`, `DESIGN.md`, `docs/architecture.md`, `backend/main.go`, `backend/cmd/ao/main.go`, `backend/internal/cli/orchestrator.go`, `backend/internal/domain/` (kanban, session_fork, pull_request_feedback, review), `backend/internal/adapters/workspace/` (gitworktree, router), `backend/internal/lifecycle/` (manager, steps), `backend/internal/autoreview/coordinator.go`, `backend/internal/review/` (planner, launcher), `backend/internal/adapters/reviewer/registry.go`, `backend/internal/adapters/scm/github/` (head_checks, pr_comment, provider), `backend/internal/browserchrome/chrome.go`, `backend/internal/browserruntime/broker.go`, `backend/internal/daemon/` (session_fork_wiring, scm_wiring, preview_wiring), `.github/workflows/` (ci, go, e2e-gate-tests), `backend/internal/adapters/workspace/gitworktree/workspace_integration_test.go`.

**Ficou de fora:** Código fonte do frontend (`frontend/src`), app mobile (`packages/mobile`), implementação detalhada dos adapters de agentes trabalhadores (ex: `backend/internal/adapters/agent/`), controllers HTTP, queries SQL geradas (`backend/internal/storage/sqlite/gen`), e scripts de build/Electron.

## 11. Para o zylos-next (F34)

O repositório usa licença Apache-2.0 (`LICENSE:1`), o que permite copiar e adaptar o código para o zylos-next (Rust, runtime multiagente pessoal) mediante atribuição.

- **F34.3 (Agente principal, worktrees e raias):**
  - **Worktrees:** A lógica de isolamento e rollback transacional de multi-repo (`rollbackWorkspaceProjectPreparation` em `backend/internal/adapters/workspace/gitworktree/workspace.go:646`) é altamente portável. No zylos-next, estender `zylos-cerebelo` (crates/zylos-cerebelo/src/lib.rs:214) que já fornece shadow-git e rollback, sem usar `git2-rs` pois essa crate não consta no workspace [corrigido 02/12]
  - **Raias por estado:** O padrão de "fatos duráveis no SQLite + status derivado em memória" (`docs/architecture.md:49`) é perfeito para um runtime Rust. O zylos-next deve persistir apenas `activity_state` e eventos SCM, derivando a raia do Kanban via `select` reativo (ex: usando `tracing` e streams `tokio::sync::watch`).

- **F34.5 (Retorno automático, revisor e navegador):**
  - **Feedback SCM:** O loop de observação que injeta "nudges" no TUI/Chat (`docs/architecture.md:729-758`) deve ser portado estendendo o `LifecycleManager` (crates/zylos-bot-system/src/lifecycle.rs:86) ou o `SentinelRuntime` (apps/zylos-gateway/src/sentinel_runtime.rs:304) no zylos-next, pois `BackgroundWorker` não existe no workspace [corrigido 02/12]
  - **Agente Revisor:** Os padrões externos `Coordinator` e `Launcher` não existem no zylos (trechos confirmam ausência). O zylos-next pode replicar isso estendendo o `SwarmOrchestrator` (crates/zylos-swarm-orchestrator/src/lib.rs:398) com isolamento via `DockerSandbox` (crates/zylos-sandbox/src/docker_sandbox.rs:205) [corrigido 02/12]
  - **Navegador por trabalhador:** O padrão externo `Broker` não existe no zylos e `SessionID` não existe no workspace. O zylos-next deve expor uma API de browser isolada estendendo `BrowserContext` (crates/zylos-browser/src/context.rs:59) ou `BrowserSessionManager` (crates/zylos-browser-persistent/src/lib.rs:145), que já fornecem isolamento de cookies e sessões persistentes [corrigido 02/12]

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 66 |
| Corretas de primeira | 63 |
| Realocadas para a linha real do símbolo | 2 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 1 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 64 |
| Corretas (arquivo, linha e símbolo) | 63 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
