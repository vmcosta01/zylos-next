# Relatório de engenharia reversa por leitura: mvschwarz/openrig
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repositório | `mvschwarz/openrig` |
| Commit e data | `8f49dfd2735ed64549ce10766d746d3bb7c7ad6e` (2026-12-02T02:15:44-08:00) |
| Licença | Apache License 2.0 (`LICENSE:1`) |
| Linguagens | TypeScript (3991), Markdown (458), TSX (362), JSON (160), YAML (154), mjs (149) |
| Arquivos versionados | 5447 |
| Trivialidade | Não trivial. Monorepo massivo com 5012 arquivos em `packages/`, 192 em `docs/`, 97 em `scripts/`. |

## 2. Propósito e público
O README diz que é "open-source software for building and running your own network of agents" que transforma "AI coding agents from a pile of terminal sessions into a persistent, organized team" (`README.md:7`). O público é desenvolvedores que usam CLIs de codificação (Claude Code, Codex, OMP) e querem orquestrá-las como uma equipe coesa com um "lead agent" e TUI. O código faz um orquestrador de *harnesses* de terminal: ele não executa modelos diretamente, mas spawn, monitora e injeta contexto em processos nativos de terceiros via tmux.

## 3. Arquitetura e stack
*   **Runtime**: Node.js 22 ou 24 (`package.json:33`), TypeScript estrito.
*   **Persistência**: SQLite via `better-sqlite3` com WAL, foreign keys e temp store em memória (`packages/daemon/src/db/connection.ts:1`).
*   **Controle de Terminal**: tmux em modo controle (`tmux -C`) para evitar fork de clientes a cada comando (`packages/daemon/src/adapters/tmux-control.ts:9`).
*   **Estrutura**: npm workspaces com `packages/daemon` (núcleo, adapters, DB), `packages/cli` (comandos `rig`), `packages/ui` e `packages/tui`.
*   **Arquitetura de Adapters**: Interface `RuntimeAdapter` implementada por `ClaudeCodeAdapter` (`packages/daemon/src/adapters/claude-code-adapter.ts:143`), `CodexRuntimeAdapter` (`packages/daemon/src/adapters/codex-runtime-adapter.ts:165`) e `OmpRuntimeAdapter` (`packages/daemon/src/adapters/omp-runtime-adapter.ts:7`). Cada adapter sabe projetar skills, injetar guidance blocks e ler telemetria nativa.
*   **Barramento**: `EventBus` síncrono com envelope de notificação, suporte a eventos transientes e replay paginado (`packages/daemon/src/domain/event-bus.ts:36`).

## 4. Funcionalidades principais

*   **Bootstrap e Orquestração de Rigs**: O `BootstrapOrchestrator` (`packages/daemon/src/domain/bootstrap-orchestrator.ts:113`) resolve specs YAML, valida schemas, extrai bundles `.rigbundle`, roteia conteúdos (skills, plugins) e instancia nós. Suporta "pods" (topologia multi-rig) e validação de `cwd` de projetos.
*   **Projeção de Assentos (Seats)**: O adapter do Claude Code projeta fragments JSON (MCP, settings) e faz merge guiado em `CLAUDE.md`/`AGENTS.md` (`packages/daemon/src/adapters/claude-code-adapter.ts:310`). O adapter do Codex gerencia `config.toml`, activity hooks e trust de plugins (`packages/daemon/src/adapters/codex-runtime-adapter.ts:383`).
*   **Resolução de Agente e Imports**: `resolveAgentRef` carrega `agent.yaml`, valida imports locais (`local:`, `path:`), detecta ciclos e colisões de recursos (`packages/daemon/src/domain/agent-resolver.ts:64`).
*   **Migrações com Drift Detection**: O sistema de migrações hash-eia o SQL aplicado; se o arquivo mudar depois de aplicado, emite warning de drift em vez de falhar ou re-executar (`packages/daemon/src/db/migrate.ts:17`).
*   **Monitoramento de Contexto e Compaction**: `ContextMonitor` poll-a sidecars de telemetria nativa (Claude collector, Codex thread logs) a cada 30s (`packages/daemon/src/domain/context-monitor.ts:2`) e dispara auto-compaction via `ClaudeCompactionEnforcer` quando o uso de contexto atinge limites (`packages/daemon/src/domain/context-monitor.ts:172`).
*   **Aprovação de Comandos e Permissões**: Reconhece diálogos nativos de aprovação do Codex via regex no painel tmux (`packages/daemon/src/domain/codex-command-approval.ts:10`). Políticas de permissão são refs (`builtin:locked`, `custom`, `none`) resolvidas em launch postures (`packages/cli/src/lib/permission-policy/policy-ref.ts:23`).

## 5. Modelo de extensão / integrações / APIs expostas
*   **Skills e Plugins**: O sistema projeta skills para `.claude/skills` ou `.agents/skills` e registra plugins nativos (ex: `openrig-core` para Codex) (`packages/daemon/src/adapters/codex-runtime-adapter.ts:415`).
*   **Bundles**: Arquivos `.rigbundle` com manifesto YAML, proveniência e integridade SHA-256 de todos os arquivos de conteúdo (`packages/daemon/src/domain/bundle-integrity.ts:63`).
*   **Restore Packets**: Schema JSON estrito (`RESTORE_SUMMARY_SCHEMA` em `packages/cli/src/restore-packet/schema-validator.ts:42`) para handover cross-runtime, exigindo `bounded_latest_transcript`, `durable_pointers` e `authority_boundaries`.
*   **API REST do Daemon**: O CLI (`packages/cli/src/index.ts:173`) expõe dezenas de comandos (`rig up`, `rig seat`, `rig restore`, `rig bundle`) que falam com o daemon via HTTP local (`DaemonClient`).

## 6. Estado, persistência, memória
*   **Schema Core**: Tabelas `rigs`, `nodes` (identidade lógica + runtime + model), `edges` (topologia) e `events` (log append-only) (`packages/daemon/src/db/migrations/001_core_schema.ts:3`). Triggers garantem integridade de arestas no mesmo rig.
*   **Checkpoints**: `CheckpointStore` persiste resumos de tarefas, próximos passos e artefatos chave por nó (`packages/daemon/src/domain/checkpoint-store.ts:17`).
*   **Ciclo de Vida do Daemon**: Singleton `daemon_lifecycle` registra boot epoch, heartbeat e stopped_at terminal (`packages/daemon/src/domain/daemon-lifecycle-store.ts:20`).
*   **Snapshots**: `currentRestoreSnapshot` verifica compatibilidade estrutural e de ocupantes antes de restaurar um rig (`packages/daemon/src/domain/current-restore-snapshot.ts:9`).

## 7. Segurança
*   **Filtragem de Bundles**: Recusa empacotar paths sensíveis (`.env`, `.pem`, `credentials.`, `.git/`, `node_modules/`) e arquivos de login de harness (`.claude/.credentials.json`) a menos que explicitamente incluídos (`packages/daemon/src/domain/bundle-integrity.ts:22`).
*   **Validação de Caminhos**: `validateSafePath` impede traversal e caminhos absolutos em refs de recursos [NÃO-VERIFICADO].
*   **Isolamento de Sandbox**: `SandboxProxyError` e `SandboxProxyAgent` interceptam requests HTTP do daemon quando `SANDBOX_RUNTIME=1` está ativo, forçando proxy e recusando CONNECT não-200 (`packages/cli/src/daemon-transport.ts:14`).
*   **Permission Policies**: Superfícies `flag` (launch_posture: `floor` | `full_bypass`) e `config` permitem controle granular de bypass de aprovação nativa (`packages/cli/src/lib/permission-policy/policy-ref.ts:165`).

## 8. Build, testes, CI
*   **Scripts**: `npm run test` roda testes de repo (build do daemon, `node --test` em scripts mjs, gates de substância e docs) e workspaces (`package.json:15`).
*   **Gates**: `gate:substance` recusa artefatos públicos que contenham paths internos (`substrate/shared-docs/`) ou taxonomia `lore` (`packages/daemon/src/domain/agent-resolver.ts:101`).
*   **Typecheck**: `tsc --noEmit` em todos os workspaces (`package.json:20`).

## 9. Pontos de atenção e riscos
*   **Licença**: Apache 2.0. Permite uso, modificação e distribuição comercial, exigindo apenas preservação de avisos e isenção de garantia. Não é AGPL, não há risco de contaminação viral de código, mas ideias de arquitetura (como o schema de Restore Packets) podem ser adotadas livremente.
*   **Fragilidade de Scraping**: O sistema depende pesadamente de regex para ler painéis tmux e detectar prompts nativos de aprovação ou recusas de sideload (`packages/daemon/src/adapters/claude-code-adapter.ts:98`). Qualquer mudança na UI do Claude Code ou Codex quebra o orquestrador.
*   **Complexidade de Estado**: A reconciliação de tokens de sessão, rotações de resume e handover entre ocupantes (`packages/cli/src/commands/seat.ts:131`) é extremamente densa e propensa a race conditions se o tmux ou o processo nativo travar.
*   **Acoplamento a CLIs**: O OpenRig não é um framework de agentes autônomos; é um "wrapper" para CLIs de codificação. Se a Anthropic ou OpenAI lançarem orquestradores nativos de times, o OpenRig perde a razão de existir.

## 10. Escopo da leitura
*   **Lido**: `README.md`, `LICENSE`, `package.json`, `connection.ts`, `migrate.ts`, `001_core_schema.ts`, `event-bus.ts`, `claude-code-adapter.ts`, `codex-runtime-adapter.ts`, `tmux-control.ts`, `omp-runtime-adapter.ts`, `bootstrap-orchestrator.ts`, `agent-resolver.ts`, `agent-manifest.ts`, `bundle-assembler.ts`, `bundle-integrity.ts`, `claude-permission-rules.ts`, `codex-command-approval.ts`, `context-monitor.ts`, `checkpoint-store.ts`, `current-restore-snapshot.ts`, `daemon-lifecycle-store.ts`, `cli/index.ts`, `commands/rig.ts`, `commands/seat.ts`, `commands/up.ts`, `commands/restore.ts`, `daemon-lifecycle.ts`, `daemon-transport.ts`, `policy-ref.ts`, `schema-validator.ts`, `rig-handle.ts`.
*   **Não lido**: `packages/ui`, `packages/tui`, `docs/`, `scripts/`, `skills/`, `test/`, adapters de Pi e OMP (apenas trechos), lógica interna de compaction e proof.

## 11. Para o zylos-next (F34)

**O que a rodada esperava**: Time de agentes em YAML (Claude Code e Codex), agente líder, TUI; rodada disse já coberto.
**O que o código faz**: Confirma a expectativa. É um orquestrador de times de *coding agents* via YAML, tmux e injeção de contexto em CLIs de terceiros.

**O que construir, como e por quê**:
*   **Nada do núcleo deve ser construído**. O zylos é um framework de agentes autônomos nativos (via MCP, ADK, APIs), não um encapsulador de CLIs de terminal via tmux. A arquitetura de "harness wrapping" do OpenRig é um anti-padrão para o zylos, que busca soberania e execução determinística em sandbox (WASM/Docker), não scraping de UI de terminal.
*   **Ideia aproveitável (34.10 resiliência de turno / 34.9 pacote de método)**: O conceito de **Restore Packets** (`packages/cli/src/restore-packet/schema-validator.ts:59`), um pacote JSON validado por schema estrito contendo `bounded_latest_transcript`, `durable_pointers` e `authority_boundaries` para handover cross-runtime, é superior ao checkpointing bruto. Estender `zylos-memory-sync` (crates/zylos-memory-sync/src/lib.rs:25) para adotar um "Handover Packet" padronizado e transferir estado entre agentes de frameworks diferentes (ex: de um agente CrewAI para um agente ADK) sem acoplamento de banco de dados. [corrigido 02/12]
*   **Ideia aproveitável (34.1 risco de comando / 34.4 portão diferencial)**: A taxonomia de **Permission Policies** declarativas (`custom`) em `packages/cli/src/lib/permission-policy/policy-ref.ts:23` é uma boa abstração para estender `zylos-approval` (crates/zylos-approval/src/politica.rs:91). Em vez de configurar HITL por ferramenta, o zylos poderia ter "Policy Profiles" que o `zylos-router` aplica ao `zylos-agente` no boot. [corrigido 02/12]

**O que o zylos já tem na área**:
*   **Coordenação multiagente (34.3)**: `zylos-swarm-orchestrator` (decomposição de tarefas, DAG topológico) e `zylos-empresa` (hierarquia de cargos, chefe, quadro de tarefas) já cobrem a orquestração de times de forma nativa e assíncrona, sem depender de tmux.
*   **Persistência e Memória (34.20)**: `zylos-memory-system` (grafo de contexto SQLite WAL) e `zylos-cerebelo` (shadow-git, checkpoint/rollback) superam o `CheckpointStore` do OpenRig.
*   **Segurança e Portões (34.4)**: `zylos-approval` e `zylos-agent-shield` já fornecem HITL e filtragem de PII/egress.

**Veredito final**: **JÁ COBERTO / FORA DO ESCOPO**. A orquestração de times já é coberta por `zylos-empresa` e `zylos-swarm-orchestrator`. O mecanismo de "harness wrapping" via tmux é incompatível com a arquitetura de agentes nativos do zylos. A única extração válida é a adoção do formato de **Restore Packets** (schema JSON de handover) para interoperabilidade cross-framework no `zylos-memory-sync` (item 34.10), mas como protocolo de dados, não como mecanismo de execução.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 36 |
| Corretas de primeira | 35 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
