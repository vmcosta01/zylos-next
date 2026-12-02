# Relatório de engenharia reversa por leitura: 1jehuang/jcode

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/1jehuang/jcode (`README.md:19` badge URL) |
| Commit | `d5ae18f2839052df73e23fcd4d53b51a40998d0f`, de 01/12/2026. Clone raso: true, 1 commit visível |
| Versão | Não há string de versão única nos arquivos lidos; `crates/jcode-command-risk/Cargo.toml:3` tem `version = "0.1.0"` |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Rust (núcleo, crates, CLI, TUI), Python (benchmarks, scripts Desktop), TypeScript/JavaScript (SDK npm), Shell (scripts), SQL (migrations telemetry-worker), TOML (Cargo manifests), Markdown |
| Arquivos versionados | 3428 |

Medição de tamanho (do cabeçalho fornecido):

| Ext. | Arquivos |
|---|---|
| .rs | 2463 |
| .md | 217 |
| .py | 189 |
| .json | 148 |
| .toml | 99 |
| .sh | 95 |
| .sql | 48 |
| .mjs | 30 |
| .ts | 25 |
| .yml | 22 |
| .txt | 17 |
| .mp4 | 13 |
| .png | 11 |
| outros | 61 |

Distribuição de diretórios (contagem do cabeçalho): `crates/jcode-tui` 679, `crates/jcode-app-core` 496, `crates/jcode-base` 417, `src/cli` 108, `vendor/ratatui-jcode` 98, `crates/jcode-provider-openai-runtime` 48, `sdk/typescript` 46, `crates/jcode-sdk` 43, `telemetry-worker/migrations` 33, e dezenas de outros crates menores. O crate `crates/jcode-command-risk` tem 9 arquivos.

## 2. Propósito e público

- **O código faz:** é um terminal de agentes de codificação em Rust, otimizado para rodar dezenas de agentes em paralelo com baixo consumo de RAM. O README diz "Run dozens of agents in parallel without melting your machine" (`README.md:16`). O núcleo executa chamadas de ferramentas de modelos LLM, gerencia sessões persistentes, coordena múltiplos agentes num mesmo repositório (swarm) e possui infraestrutura para o agente editar, compilar e recarregar seu próprio binário (self-dev).
- **Público:** desenvolvedores que usam agentes de IA no terminal para escrever código. Y Combinator S26 (`README.md:24`). Agentes de IA são usuários diretos: o sistema de swarm permite que agentes spawnem outros agentes (`README.md:117`).

## 3. Arquitetura e stack

Workspace Cargo multi-crate. A arquitetura central divide-se em:

| Camada | Crate / Módulo | Peças-chave (âncora) |
|---|---|---|
| Classificação de risco de comandos | `crates/jcode-command-risk` | `assess` em `crates/jcode-command-risk/src/lib.rs:205`; gate em `crates/jcode-command-risk/src/gate.rs:78`; paths em `crates/jcode-command-risk/src/paths.rs` [NÃO-VERIFICADO: linha não confirmada] |
| Servidor e coordenação de swarm | `crates/jcode-app-core/src/server` | `swarm.rs`, `swarm_persistence.rs`, `swarm_watchdog.rs`, `swarm_channels.rs`, `swarm_mutation_state.rs`, `file_activity.rs`, `idle_hibernation.rs` |
| Agente e sessão | `crates/jcode-app-core/src/agent` | `idle_hibernation.rs` [NÃO-VERIFICADO: linha não confirmada] `hibernate_idle_caches`; `crates/jcode-app-core/src/agent/session_memory_extraction.rs:8` `extract_session_memories` |
| Ferramenta self-dev | `crates/jcode-app-core/src/tool/selfdev` | `mod.rs` [NÃO-VERIFICADO: linha não confirmada] `SelfDevTool`; `reload.rs` [NÃO-VERIFICADO: linha não confirmada] `do_reload`; `crates/jcode-app-core/src/tool/selfdev/build_queue.rs:383` `do_build` |
| Tipos de memória | `crates/jcode-memory-types` | `MemoryEntry` em `crates/jcode-memory-types/src/lib.rs:233`; `MemoryStore` em `:535` |
| Tipos de sessão | `crates/jcode-session-types` | `SessionStatus` em `crates/jcode-session-types/src/lib.rs:157`; `EnvSnapshot` em `:227` |
| Desktop self-dev | `crates/jcode-app-core/src/tool/desktop_selfdev.rs` | `DesktopSelfDevTool` em `:12` |

Stack inferida dos fontes: Rust edition 2024 (`crates/jcode-command-risk/Cargo.toml:4`), tokio (async runtime, `RwLock`, `mpsc`, `broadcast` em múltiplos arquivos), serde/serde_json (serialização universal), chrono (timestamps), anyhow (erros), async-trait.

## 4. Funcionalidades principais

### 4.1 Classificador de risco de comando (F34.1)

O crate `jcode-command-risk` implementa um filtro determinístico de dois estágios para comandos shell invocados pelo agente. O doc diz que existe porque "A model that decides to run `rm -rf ~` is obeyed immediately. That is issue #604" (`crates/jcode-command-risk/src/lib.rs:7-8`).

**Níveis de risco:** o enum `RiskLevel` em `crates/jcode-command-risk/src/lib.rs:45-57` define quatro níveis:
- `Safe`: sem potencial destrutivo. Execução imediata.
- `Low`: destrutivo mas contido (dentro do working directory, recuperável via git, ou em temp dir). Executa, mas registra.
- `Confirm`: alvo destrutivo indeterminável estaticamente. Exige que o modelo se rejustifique.
- `Catastrophic`: destruiria home, root ou credenciais. Nunca executa. Negação absoluta.

**Classificação por raio de explosão, não por nome:** o doc diz "A denylist of `rm -rf` misses `find -delete`, `shred`, `truncate`, `dd`, and `>file`. We ask 'what would this destroy'" (`crates/jcode-command-risk/src/lib.rs:20-22`). A lista `DESTRUCTIVE_COMMANDS` em `crates/jcode-command-risk/src/lib.rs:155-157` inclui `rm`, `rmdir`, `shred`, `unlink`, `truncate`, `dd`, `mkfs`, `fdisk`, `parted`, `wipefs`, `srm`.

**Desembrulho de wrappers:** `sudo rm -rf ~` não escapa. A constante `WRAPPER_COMMANDS` em `crates/jcode-command-risk/src/lib.rs:162-165` lista `sudo`, `doas`, `env`, `nice`, `ionice`, `time`, `timeout`, `nohup`, `xargs`, `command`, `builtin`, `exec`, `setsid`, `stdbuf`, `chroot`, `su`, `watch`, `eval`. A função `assess_segment` em `crates/jcode-command-risk/src/lib.rs:238-442` descasca wrappers recursivamente, consumindo flags específicas de cada wrapper via `wrapper_flag_takes_value` (`:174-191`).

**Negação catastrófica por caminho:** a função `is_catastrophic_target` em `crates/jcode-command-risk/src/paths.rs:153-190` compara caminhos normalizados contra listas absolutas. `PROTECTED_SYSTEM_PATHS` (`:31-52`) inclui `/`, `/bin`, `/boot`, `/etc`, `/usr`, `/System`, `/Library`, `/Users`, `/home`. `SYSTEM_PATHS_PROTECTED_RECURSIVELY` (`:56-59`) protege também subdiretórios de `/etc`, `/usr`, etc. Credenciais em `PROTECTED_CREDENTIAL_SUBPATHS` (`:15`): `.ssh`, `.gnupg`, `.aws`, `.kube`, `.docker`. Home subpaths exatos em `PROTECTED_HOME_SUBPATHS` (`:20-28`): `.config`, `.jcode`, `.claude`, `.local`, `Documents`, `Desktop`.

**Normalização léxica:** `normalize` em `crates/jcode-command-risk/src/paths.rs:132-147` remove `.` e `..` sem tocar o filesystem. `expand` (`:83-98`) resolve `~`, `$HOME`, `${HOME}` e caminhos relativos ao working directory.

**Tokenizador:** `tokenize` em `crates/jcode-command-risk/src/tokenize.rs:95-218` parseia aspas, escapes, redirecionamentos truncantes (`>` marca `is_truncating_redirect_target`), pipes e operadores. `split_segments` (`:63-87`) divide por `&&`, `||`, `;`, `|`, `\n`. `embedded_substitutions` (`:266-302`) extrai corpos de `$(...)` e backticks para avaliação recursiva. Heredocs são tratados por `without_heredoc_bodies` (`:227-256`) e `heredoc_delimiters` (`:397-497`).

**Gate de reflexão (estágio 2):** `gate` em `crates/jcode-command-risk/src/gate.rs:78-99` retorna `GateOutcome::Allow`, `Reflect { prompt }` ou `Deny { reason }`. Catastrophic sempre retorna `Deny` (`:81-88`). Confirm exige justificação substancial: `Justification::is_substantive` (`:47-71`) rejeita textos com menos de 25 caracteres (`MIN_JUSTIFICATION_LEN` em `:75`) e afirmações vazias como "yes", "ok", "proceed" (`EMPTY_AFFIRMATIONS` em `:55-67`). O prompt de reflexão (`reflection_prompt` em `:107-122`) força o modelo a comparar o comando com o pedido real do usuário.

**Reatribuição de variáveis:** `assess` em `crates/jcode-command-risk/src/lib.rs:209-215` detecta `HOME=` ou `JCODE_SCRATCH_DIR=` no comando e emite `Confirm` imediato, impedindo bypass por redefinição de contexto.

### 4.2 Swarm e coordenação multiagente (F34.3)

O README diz: "Spawn two or more agents in the same repo... When agent A edits a file that agent B has read (code shifting under its feet), the server notifies agent B" (`README.md:115-116`). E "Agents are also able to spawn their own swarms autonomously" (`README.md:117`).

**Ancestralidade e árvore de spawn:** `swarm_ancestors` em `crates/jcode-app-core/src/server/swarm.rs:37-56` reconstrói a cadeia de pais seguindo `report_back_to_session_id`. `swarm_is_self_or_ancestor` (`:72-81`) determina propriedade da subárvore para operações de stop/control.

**Notificação de atividade de arquivo:** quando um agente edita um arquivo que outro leu, o módulo `file_activity.rs` gera avisos. `FileActivityEntry` em `crates/jcode-app-core/src/server/file_activity.rs:105-120` carrega agente, operação, caminho, linhas adicionadas/removidas, sobreposição de linhas (`overlap`) e intenção. `merge_file_activity_entry` (`:124-148`) colapsa edições repetidas do mesmo agente no mesmo arquivo numa única entrada. `deliver_file_activity_notice` (`:226-289`) enfileira uma interrupção suave (`SoftInterruptSource::FileActivity`) na sessão do destinatário, substituindo avisos pendentes anteriores para evitar spam. O formato final é gerado por `format_file_activity_notice` (`:199-202`).

**Canais de mensagens:** `swarm_channels.rs` implementa pub/sub entre agentes. `subscribe_session_to_channel` em `crates/jcode-app-core/src/server/swarm_channels.rs:37-49` e `unsubscribe_session_from_channel` (`:52-64`) operam sobre um `ChannelIndex` bidirecional protegido por `RwLock`.

**Mutações atômicas:** `swarm_mutation_state.rs` previne execução dupla de operações como spawn/assign. `begin_or_replay` em `crates/jcode-app-core/src/server/swarm_mutation_state.rs:154-172` usa um lock único (`SwarmMutationSync` em `:88-92`) que combina verificação de estado persistido, registro de waiters e claim ativo num passo atômico, evitando TOCTOU (`:79-87`).

**Watchdog de stall:** `swarm_watchdog.rs` detecta workers travados. `evaluate_stall` em `crates/jcode-app-core/src/server/swarm_watchdog.rs:85-96` verifica se um membro está em status `running`, sem atividade por `stall_after` segundos e sem ferramenta em execução. `sweep_stalled_workers` (`:205-263`) notifica o coordenador uma vez por episódio e opcionalmente injeta um nudge via `queue_soft_interrupt_for_session` (`:252-260`).

**Salvamento de tarefas de membros mortos:** `salvage_plan_assignments_of` em `crates/jcode-app-core/src/server/swarm.rs:350-396` reenfileira tarefas de workers que crasharam, respeitando um limite de reclaim por nó (`crate::plan::MAX_DEAD_ASSIGNEE_RECLAIMS`, usado em `:368`; a constante é definida no módulo `plan`, não em `swarm.rs`); ao atingir o limite a tarefa é marcada `failed` (`:368-384`).

**Persistência de swarm:** `swarm_persistence.rs` salva snapshots JSON em `~/.jcode/state/swarm/` (`SWARM_STATE_DIR` em `crates/jcode-app-core/src/server/swarm_persistence.rs:12`). `load_runtime_state` (`:500-667`) carrega, deduplica membros por timestamp mais recente (`:577-591`), poda planos dormentes expirados (retenção default 7 dias, `:18`) e recupera status de membros após restart (`recover_member_status` em `:379-428`).

### 4.3 Memória por sessão e hibernação (F34.13)

**Memória por sessão:** `extract_session_memories` em `crates/jcode-app-core/src/agent/session_memory_extraction.rs:8-113` constrói um transcript da conversa, invoca um sidecar LLM (`sidecar.extract_memories` em `:75`) e armazena entradas via `MemoryManager::remember_project` (`:96`). Requer mínimo de 4 mensagens (`:14`).

**Tipos de memória:** `MemoryEntry` em `crates/jcode-memory-types/src/lib.rs:233-274` possui id, categoria (`Fact`, `Preference`, `Entity`, `Correction`, `Custom`), tags, embedding vetorial (384 dimensões MiniLM, `:262`), confiança com decay exponencial por meia-vida (`effective_confidence` em `:352-368`), nível de trust (`High`/`Medium`/`Low`), strength e reforços. `MemoryStore` (`:535-600`) oferece busca lexical e ranking por score (`memory_score` em `:602-625`).

**Hibernação de caches ociosos:** `hibernate_idle_caches` em `crates/jcode-app-core/src/agent/idle_hibernation.rs:17-56` libera o cache de mensagens do provider e índices de tool calls/results. Só executa se não houver turn ativo, migration lease, alertas pendentes, soft interrupts enfileirados, compaction em andamento ou ferramentas in-flight (`:18-42`). O transcript canônico permanece intacto na memória; acordar é reconstrução lazy de cache.

**Monitor de hibernação no servidor:** `spawn` em `crates/jcode-app-core/src/server/idle_hibernation.rs:53-65` cria um loop tokio que varre sessões a cada 10 segundos (`CHECK_INTERVAL` em `:11`). `reclaim_idle_caches` (`:67-169`) verifica o threshold configurado (`session.hibernation_idle_secs` em `:61`), ignora sessões running ou com turns ativos, tenta adquirir o lock do agente e chama `hibernate_idle_caches`. Após liberar todos os caches, faz um purge global do allocator (`release_retained_heap` em `:138`).

### 4.4 Modo self-dev (F34.14)

O README diz: "Tell your jcode agent to enter self dev mode, and it will start modifying its own source code" (`README.md:126`).

**Ferramenta SelfDevTool:** `SelfDevTool` em `crates/jcode-app-core/src/tool/selfdev/mod.rs:548` implementa a trait `Tool`. Fora de modo self-dev, expõe ações de on-ramp: `enter`, `setup`, `reload`, `status`, `find-config` (`:664-686`). Dentro de uma sessão canary (self-dev), expõe `build-reload`, `build`, `reload`, `cancel-build`, `reload-bridge`, `screenshot`, `before-after`, `logs` (`:578-590`).

**Build em background com fila:** `do_build` em `crates/jcode-app-core/src/tool/selfdev/build_queue.rs:383-631` cria um `BuildRequest` persistido em JSON, verifica duplicatas por fingerprint (`find_duplicate_pending` em `:410`), anexa watchers a builds existentes (`follow_existing_build` em `:178-260`) ou spawna nova task. `wait_for_turn` (`:10-67`) implementa fila baseada em lock file por worktree scope. O build roda via `stream_build_command` (`:69-151`) usando `scripts/dev_cargo.sh`.

**Build-reload atômico:** `do_build_reload` em `crates/jcode-app-core/src/tool/selfdev/build_queue.rs:637-812` encadeia `do_build` → espera inline pela conclusão → `do_reload`. Timeout de espera default 1800s (`build_reload_wait_secs` em `crates/jcode-app-core/src/tool/selfdev/mod.rs:885-891`).

**Reload mantendo sessões:** `do_reload` em `crates/jcode-app-core/src/tool/selfdev/reload.rs:282-474` resolve o binário dev, publica metadados de build, salva um `ReloadContext` JSON (`:373-379` contendo task_context, versions, session_id), envia sinal de reload ao servidor via canal in-process (`send_reload_signal` em `:395`), aguarda ack (`wait_for_reload_ack` em `:403`) e handoff do socket. O processo reinicia, mas o `ReloadContext` persistido permite que a sessão seja restaurada com uma mensagem de continuação (`continuation_message` em `:98-118`) que instrui o agente a retomar a tarefa sem perguntar o que fazer.

**Recuperação pós-reload:** `persisted_background_tasks_note` em `crates/jcode-app-core/src/tool/selfdev/reload.rs:184-248` varre tarefas desanexadas e awaits bloqueantes persistidos, informando ao agente quais continuam rodando para evitar duplicação.

**Desktop self-dev:** `DesktopSelfDevTool` em `crates/jcode-app-core/src/tool/desktop_selfdev.rs:12` opera sobre checkouts do Jcode Desktop via sockets Unix autenticados por peer credentials (`connect_host` em `:286-314`), verificando UID e tipo de socket. Suporta `build`, `test`, `reload` (protocolo `C` com fallback `R` legado, `:406-454`), `screenshot` (Xvfb privado) e `inspect`.

## 5. Modelo de extensão / integrações / APIs expostas

- **Providers LLM:** a estrutura de crates (`jcode-provider-openai-runtime`, `jcode-provider-anthropic-runtime`, `jcode-provider-gemini-runtime`, `jcode-provider-openrouter-runtime`, `jcode-provider-bedrock`, etc.) indica suporte a múltiplos backends. O README menciona "Claude OAuth and OpenAI Codex OAuth" (`README.md:122`). A interface `Provider` é usada nos testes de hibernação (`crates/jcode-app-core/src/agent/idle_hibernation.rs:83-98`).
- **Protocolo interno do servidor:** eventos tipados `ServerEvent` (SwarmStatus, SwarmPlan, Notification, Done, Error, ToolStart, TokenUsage, etc.) trafegam por canais `mpsc::UnboundedSender` (`crates/jcode-app-core/src/server/swarm.rs:791-796`).
- **Sidecar de memória:** extração delegada a `crate::sidecar::Sidecar::for_session` (`crates/jcode-app-core/src/agent/session_memory_extraction.rs:74`), que não é processo separado: é um cliente leve de chamadas a modelo barato (OpenAI/Claude ou o provider ativo), `crates/jcode-base/src/sidecar.rs:1-8`, `:131-150`.
- **CLI e instalação:** script curl pipe bash (`README.md:51`), canais stable/prerelease (`README.md:57-60`).
- **Telemetria:** existe o diretório `telemetry-worker/` com migrations SQL e scripts, mas nenhum arquivo desse worker foi lido [NÃO-VERIFICADO].

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Estado durável de swarm | `~/.jcode/state/swarm/<sanitized_swarm_id>.json` | `crates/jcode-app-core/src/server/swarm_persistence.rs:12`, `:149`, `:219-231` |
| Mutações de swarm em voo | `<durable_state>/jcode-swarm-mutations/` | `crates/jcode-app-core/src/server/swarm_mutation_state.rs:11` |
| Contexto de reload self-dev | `~/.jcode/reload-context-<session_id>.json` | `crates/jcode-app-core/src/tool/selfdev/reload.rs:18-21` |
| Fila de builds self-dev | `~/.jcode/selfdev-build-requests/*.json` | `crates/jcode-app-core/src/tool/selfdev/mod.rs:207-209` |
| Memória de projeto/global | Gerenciada por `MemoryManager` (caminho exato não lido) | `crates/jcode-app-core/src/agent/session_memory_extraction.rs:78-80` |
| Transcripts de sessão | Carregados por `Session::load(session_id)` | `crates/jcode-app-core/src/tool/selfdev/mod.rs:894` |
| Cache hibernado | Liberado da RAM, não persistido em disco; transcript original fica residente | `crates/jcode-app-core/src/agent/idle_hibernation.rs:3-5`, `:240-255` |
| Estado legado de swarm | Migrado de `<runtime_dir>/jcode-swarm-state/` para o durable | `crates/jcode-app-core/src/server/swarm_persistence.rs:14`, `:176-217` |

Não foi visto banco de dados relacional no app-core; telemetria usa PostgreSQL (migrations em `telemetry-worker/migrations/`). Persistência principal é JSON em disco.

## 7. Segurança

Avaliação apenas por leitura. Nenhum código executado. Bases threat-db/OSV não foram consultadas nesta rodada.

- **Classificação de risco de comandos:** defesa em profundidade robusta. O parser de risk cobre wrappers aninhados, substituições de shell, heredocs, pipes e reatribuição de variáveis de contexto. Testes extensos cobrem 330 combinações de verbos/flags/caminhos (`crates/jcode-command-risk/src/assess_tests.rs:221-256`). Limitação declarada: "A determined or unlucky `sh -c "$(printf ...)"` can defeat any static parser" (`crates/jcode-command-risk/src/lib.rs:29-31`).
- **Segredos:** tokens OAuth mencionados no README (`README.md:122`). Paths de credenciais (`.ssh`, `.gnupg`, `.aws`, `.kube`, `.docker`) são protegidos contra deleção recursiva (`crates/jcode-command-risk/src/paths.rs:15`).
- **Rede:** o servidor de swarm opera via sockets Unix locais e canais in-process. Desktop self-dev rejeita sockets que não sejam do próprio UID, com permissões abertas (`mode & 0o077`) ou que não sejam socket (`crates/jcode-app-core/src/tool/desktop_selfdev.rs:291-296`), confere o UID do peer via `peer_cred` (`:302-304`) e obtém o PID do peer (`/proc/<pid>/exe` no Linux, `LOCAL_PEERPID` no macOS, `:317-350`) para casar o executável com o checkout.
- **CI:** workflows GitHub Actions presentes (`.github/workflows` com 21 arquivos), conteúdo não lido.
- **Binários versionados:** self-dev publica builds locais com fingerprint de source state e smoke test antes de ativação (`crates/jcode-app-core/src/tool/selfdev/build_queue.rs:312-324`).
- **Telemetria:** worker dedicado com migrations SQL. Escopo e destino não verificados no código lido.
- **Instalação:** curl pipe bash (`README.md:51`), padrão da indústria mas inerentemente arriscado.

## 8. Desempenho

- **RAM por sessão:** o README diz "~3.3 MB" adicionais por sessão headless, vs 169.3 MB do Claude Code (`README.md:70-76`).
- **Time to first input:** 19.1 ms segundo benchmarks do README (`README.md:86`).
- **Hibernação:** liberação agressiva de caches derivados de sessões ociosas reduz RSS sem descartar histórico. O purge do allocator ocorre uma vez por ciclo de sweep, não por sessão (`crates/jcode-app-core/src/server/idle_hibernation.rs:136-138`).
- **Fanout de swarm:** otimização de envio de eventos evita clones desnecessários; benchmark ignorado por padrão mede throughput com 64 sessões (`crates/jcode-app-core/src/server/swarm_tests.rs:178-243`). Debounce configurável de broadcasts de status para swarms grandes (`crates/jcode-app-core/src/server/swarm.rs:131-157`).
- **Busca de sessão:** `contains_case_insensitive_bytes` usa `memchr` SIMD para scan rápido em arquivos de sessão de múltiplos megabytes (`crates/jcode-session-types/src/lib.rs:608-643`).

## 9. Testes

Testes unitários e de integração embutidos via `#[cfg(test)]` e `#[path = "..."]`:
- `jcode-command-risk`: `assess_tests.rs` (726 linhas, varreduras combinatórias, casos de bypass, heredocs, substituições), `gate_tests.rs` (125 linhas, propriedades de reflexão e negação), `tokenize_tests.rs` (não lido, referenciado em `crates/jcode-command-risk/src/tokenize.rs:500`), `paths_tests.rs` (referenciado em `crates/jcode-command-risk/src/paths.rs:320`).
- `swarm.rs`: `swarm_tests.rs` (1166 linhas mostradas parcialmente, testes de fanout, ancestralidade, broadcast ordering, stale participants, reap de workers).
- `idle_hibernation`: testes em `crates/jcode-app-core/src/agent/idle_hibernation.rs:59-381` e `crates/jcode-app-core/src/server/idle_hibernation.rs:171-304` validam liberação de cache, reconstrução exata de histórico, recusa sob condições inválidas e medição de RSS.
- `swarm_mutation_state`: testes referenciados em `crates/jcode-app-core/src/server/swarm_mutation_state.rs:280`.
- `desktop_selfdev`: testes referenciados em `crates/jcode-app-core/src/tool/desktop_selfdev.rs:538`.
- `session-types`: tokenização pré-lowercase testada em módulo referenciado (`crates/jcode-session-types/src/lib.rs:549`).

## 10. O que foi lido e o que ficou de fora

**Lidos (22 arquivos):**
`README.md`, `LICENSE`, `crates/jcode-command-risk/Cargo.toml`, `crates/jcode-command-risk/src/lib.rs`, `crates/jcode-command-risk/src/gate.rs`, `crates/jcode-command-risk/src/paths.rs`, `crates/jcode-command-risk/src/tokenize.rs`, `crates/jcode-command-risk/src/gate_tests.rs`, `crates/jcode-command-risk/src/assess_tests.rs`, `crates/jcode-app-core/src/server/swarm.rs` (1-900), `crates/jcode-app-core/src/server/swarm_channels.rs`, `crates/jcode-app-core/src/server/swarm_mutation_state.rs`, `crates/jcode-app-core/src/server/swarm_watchdog.rs`, `crates/jcode-app-core/src/server/swarm_persistence.rs`, `crates/jcode-app-core/src/server/file_activity.rs`, `crates/jcode-app-core/src/server/swarm_tests.rs` (1-900), `crates/jcode-app-core/src/agent/idle_hibernation.rs`, `crates/jcode-app-core/src/server/idle_hibernation.rs`, `crates/jcode-app-core/src/agent/session_memory_extraction.rs`, `crates/jcode-app-core/src/server/client_memory_extraction.rs`, `crates/jcode-memory-types/src/lib.rs` (1-900), `crates/jcode-session-types/src/lib.rs` (1-900), `crates/jcode-app-core/src/tool/selfdev/mod.rs` (1-900), `crates/jcode-app-core/src/tool/selfdev/reload.rs`, `crates/jcode-app-core/src/tool/selfdev/build_queue.rs`, `crates/jcode-app-core/src/tool/desktop_selfdev.rs`.

**De fora (amostra significativa):**
- Todo o código da TUI (`crates/jcode-tui`, 679 arquivos).
- Implementações de providers (OpenAI, Anthropic, Gemini, Bedrock, etc.).
- Crate base (`crates/jcode-base`, 417 arquivos).
- Protocolo de comunicação (`crates/jcode-protocol`).
- SDK TypeScript e npm (`sdk/typescript`, `sdk/npm`).
- Worker de telemetria (`telemetry-worker/`).
- Módulos internos do self-dev não lidos (`launch.rs`, `logs.rs`, `setup.rs`, `status.rs`, `ui_diff.rs`).
- Grafos de memória (`crates/jcode-memory-types/src/graph.rs`).
- Binários CLI (`src/cli/`, `src/bin/`).
- Scripts de benchmark e phone-server.

## 11. Para o zylos-next (F34)

Licença MIT (`LICENSE:1-22`). Permite cópia direta de código com atribuição. Tudo abaixo é código Rust portável para o runtime multiagente pessoal do zylos.

### F34.1 — Classificador de risco por raio de explosão

**Portar diretamente:** o crate `jcode-command-risk` inteiro. É zero-dependency (só `tempfile` em dev, `crates/jcode-command-risk/Cargo.toml:10`), Rust puro, sem I/O, sem rede. Copiar `lib.rs`, `gate.rs`, `paths.rs`, `tokenize.rs` e os testes. Atribuir copyright Jeremy Huang.

**Valor para o zylos:** proteção determinística contra agentes que tentam `rm -rf ~` ou `dd if=/dev/zero of=/dev/sda`. O design de classificar por alvo (não por verbo) e o gate de reflexão que exige justificação substantiva (não apenas "yes") são superiores a qualquer allowlist ingênua. A negação catastrófica absoluta por caminho normalizado (`is_catastrophic_target` em `crates/jcode-command-risk/src/paths.rs:153`) é o mecanismo de segurança mais importante: nenhum modelo pode destravar.

**Adaptações necessárias:** adicionar caminhos específicos do zylos às listas `PROTECTED_HOME_SUBPATHS` e `PROTECTED_SYSTEM_PATHS`. Considerar expandir `WRAPPER_COMMANDS` se o zylos usar wrappers customizados.

### F34.3 — Coordenação multiagente (swarm)

**Ideias e estruturas a portar (copiar código selecionado com atribuição):**

- **Notificação de file activity:** o padrão de `FileActivityEntry` + `merge_file_activity_entry` + `deliver_file_activity_notice` (`crates/jcode-app-core/src/server/file_activity.rs:105-289`) é exatamente o que o zylos precisa para avisar o agente B quando o agente A edita um arquivo que B leu. Portar a lógica de merge e formatação. Substituir `queue_soft_interrupt_for_session` pelo mecanismo de interrupção do zylos.
- **Canais pub/sub entre agentes:** `swarm_channels.rs` (`crates/jcode-app-core/src/server/swarm_channels.rs:1-89`) é só uma casca async (`RwLock` + `std::mem::take`) sobre o `ChannelIndex` bidirecional, que vive em outro crate (`crates/jcode-swarm-core/src/lib.rs:224`; uso em `swarm_channels.rs:1`, `:8-22`). Para portar é preciso levar também o `ChannelIndex` de `jcode-swarm-core`.
- **Mutações atômicas anti-TOCTOU:** o padrão `SwarmMutationSync` de lock único cobrindo check-persisted + register-waiter + claim-active (`crates/jcode-app-core/src/server/swarm_mutation_state.rs:79-92`) resolve um bug real de double-spawn. Copiar a estrutura.
- **Watchdog de stall:** `evaluate_stall` (`crates/jcode-app-core/src/server/swarm_watchdog.rs:85-96`) é função pura testável; `update_stalls` (`:111-176`) não é pura: muta o registro global `static STALLED` (`:45-46`, `:133-149`), lê o relógio (`last_status_change.elapsed()`, `Instant::now()`) e consulta `crate::wait_registry` (`:126`). Portar a lógica de detecção; adaptar a entrega de nudges para o runtime do zylos.
- **Salvamento de tarefas órfãs:** `salvage_plan_assignments_of` (`crates/jcode-app-core/src/server/swarm.rs:350-396`) com cap de reclaim é essencial para resiliência quando um worker morre.

**Não portar diretamente:** a camada de persistência JSON em `~/.jcode/state/swarm/` e o fanout via `mpsc::UnboundedSender` acoplado ao servidor jcode. O zylos deve usar seu próprio store de estado e canais.

### F34.13 — Memória por sessão e hibernação

**Memória por sessão:** o pipeline de extração pós-sessão (`extract_session_memories` em `crates/jcode-app-core/src/agent/session_memory_extraction.rs:8-113`) depende do `Sidecar`, cliente leve de chamada a modelo barato (`crates/jcode-base/src/sidecar.rs:1-8`), não de um processo externo. Para o zylos, portar a ideia de extração deferred, mas implementar o judge internamente ou via provider do zylos. Os tipos `MemoryEntry`, `MemoryCategory`, `TrustLevel`, `effective_confidence` com decay exponencial (`crates/jcode-memory-types/src/lib.rs:233-368`) são copiáveis (MIT), mas o crate depende de `chrono`, `serde`, `serde_json` e `rand` (`crates/jcode-memory-types/Cargo.toml:7-11`). O scoring `memory_score` (`:602-625`) não é puro: lê o relógio (`Utc::now()` em `:608`, também em `effective_confidence` `:353`). A normalização de busca (`:744-843`) não usa `chrono`/`serde`/`rand` no trecho.

**Hibernação:** `hibernate_idle_caches` (`crates/jcode-app-core/src/agent/idle_hibernation.rs:17-56`) demonstra o padrão correto: liberar apenas caches derivados (provider messages cache, tool indexes) mantendo o transcript canônico residente. As guardas (verificar turns ativos, compaction, tools in-flight, pending alerts) são lições de engenharia defensiva. O monitor de servidor (`crates/jcode-app-core/src/server/idle_hibernation.rs:67-169`) com sweep periódico e purge global do allocator é o modelo para o runtime multiagente do zylos manter RAM baixa com dezenas de sessões. Portar a lógica de guards e o padrão de lazy rebuild.

### F34.14 — Modo self-dev

**Portar a arquitetura, não o código literal:** o self-dev do jcode é altamente específico ao seu próprio build system (`scripts/dev_cargo.sh`, manifestos canary, symlinks de server compartilhado). Mas o design é valioso:

- **Build em background com fila e dedup:** `BuildRequest` persistido + `wait_for_turn` com lock file por scope (`crates/jcode-app-core/src/tool/selfdev/build_queue.rs:10-67`, `:383-631`) é um padrão reutilizável para o zylos compilar a si mesmo sem bloquear o agente.
- **Reload mantendo sessões:** o fluxo save-context → signal → ack → restart → load-context → continuation-message (`crates/jcode-app-core/src/tool/selfdev/reload.rs:282-474`, `:98-118`) é o blueprint. O zylos deve serializar seu estado de sessão, executar o novo binário e injetar uma mensagem de retomada que instrui o modelo a continuar sem repetir trabalho.
- **Verificação de segurança no Desktop self-dev:** autenticação de socket Unix por peer credentials e rejeição de symlinks (`crates/jcode-app-core/src/tool/desktop_selfdev.rs:286-314`, `:201-215`) são práticas obrigatórias se o zylos expor interfaces IPC para self-modificação.

**Para o zylos:** implementar uma ferramenta `zylos_selfdev` que rode `cargo build`, salve o estado das sessões ativas, faça exec do novo binário e restaure as sessões com mensagens de continuação. Usar o padrão de fila do jcode para evitar builds concorrentes.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 96 |
| Corretas de primeira | 91 |
| Realocadas para a linha real do símbolo | 1 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 4 |
| Problemas restantes após o conserto | 0 |
| Afirmações conferidas pelo espectro | 20 |
| Corrigidas pelo espectro | 6 |

Correções do espectro:
- §4.2 salvage: "`MAX_DEAD_ASSIGNEE_RECLAIMS` em `:368`" (dava a entender definição local) → constante `crate::plan::MAX_DEAD_ASSIGNEE_RECLAIMS`, só usada em `swarm.rs:368`; no teto a tarefa vira `failed` (`swarm.rs:368-384`).
- §5 sidecar: "processo externo" → cliente leve de chamada a modelo barato, sem processo separado (`crates/jcode-base/src/sidecar.rs:1-8`, `:131-150`).
- §7 rede: "UID via `SO_PEERCRED`/`LOCAL_PEERPID`… (`desktop_selfdev.rs:345-350`)" → checa tipo/dono/modo `0o077` em `:291-296`, UID do peer via `peer_cred` em `:302-304`; `LOCAL_PEERPID` (`:345`) só pega o PID no macOS.
- §11 F34.3 canais: "índice bidirecional simples, portável diretamente" → casca async sobre `ChannelIndex` de outro crate (`crates/jcode-swarm-core/src/lib.rs:224`; `swarm_channels.rs:1`, `:8-22`); portar exige levar esse crate também.
- §11 F34.3 watchdog: "`evaluate_stall` e `update_stalls` são funções puras" → só `evaluate_stall` (`swarm_watchdog.rs:85-96`) é pura; `update_stalls` muta `static STALLED` (`:45`, `:133-149`), lê relógio e `wait_registry` (`:126`).
- §11 F34.13 memória: "sidecar LLM externo" e "`memory_score`/normalização: código puro sem dependências externas" → Sidecar é cliente de modelo (`sidecar.rs:1-8`); o crate depende de chrono/serde/serde_json/rand (`crates/jcode-memory-types/Cargo.toml:7-11`); `memory_score` e `effective_confidence` leem `Utc::now()` (`lib.rs:608`, `:353`), não são puros.
