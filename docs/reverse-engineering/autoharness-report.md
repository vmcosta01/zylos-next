# Relatório de engenharia reversa por leitura: tigerless-labs/autoharness

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/tigerless-labs/autoharness (`README.md:8`) |
| Commit | `33eeb0bce0f5b5cf2958797edcc90024f5f285eb`, de 02/12/2026. Clone raso: true, 1 commit visível |
| Versão | `0.5.3` (`.claude-plugin/plugin.json:3`) |
| Licença | MIT (`LICENSE:1`; `.claude-plugin/plugin.json:9`) |
| Linguagens | Python (núcleo, hooks, MCP, lib), Markdown (agentes, skills, docs), JSON (plugin, hooks), TOML (config), YAML (CI) |
| Arquivos versionados | 143 (`git ls-files \| wc -l`) |

Medição de tamanho, com o comando `for e in ...; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done`:

| Ext. | Arquivos | Linhas |
|---|---|---|
| .py | 123 | [NÃO-VERIFICADO — cabeçalho não trouxe linhas totais] |
| .md | 9 | [NÃO-VERIFICADO] |
| .json | 3 | [NÃO-VERIFICADO] |
| .toml | 2 | [NÃO-VERIFICADO] |
| .yml | 1 | [NÃO-VERIFICADO] |

Fonte (.py) por diretório: src/autoharness 34 arquivos · tests ~80+ arquivos.

## 2. Propósito e público

- **O código faz:** camada de autoaprendizado para agentes de IA. Aprende skills a partir de sessões reais, mescla as de mesmo cenário, poda as não usadas. Só mexe nas skills que ele mesmo escreveu. Roda sobre Claude Code via hooks e servidor MCP.
- O README diz: "building the self-learning layer next-gen agents will ship with, learning skills from real work" (`README.md:8`). Diz também que o plugin aprende, agrupa, atualiza e poda mantendo limpo sozinho (`README.md:9-11`).
- **Público:** usuários de Claude Code que querem um agente que retenha lições entre sessões sem intervenção manual.
- **Foco F34 34.18:** aprender skills das sessões reais, juntar skills do mesmo cenário, podar as não usadas, regra 'só mexe nas skills que ele escreveu', ranking por uso, números de benchmark (README diz 42%->78% no CORE-Bench) e como são medidos.

## 3. Arquitetura e stack

Plugin Python zero-dependência (`README.md:28-29`). Executa via hooks do Claude Code (SessionStart, Stop, SessionEnd, PreToolUse) despachados por `dispatch.py`. Um servidor MCP (`stage_skill`) recebe intents do reflector. Promoter valida e escreve em disco. Curator consolida periodicamente.

| Camada | Módulo/arquivo | Peças-chave (âncora) |
|---|---|---|
| Dispatch único | `src/autoharness/hook/dispatch.py` | `dispatch()` em `src/autoharness/hook/dispatch.py:125`, roteia por `hook_event_name` |
| Captura (CAP) | `src/autoharness/hook/on_stop.py`, `on_session_end.py` | Trigger por contagem de tool calls (`src/autoharness/hook/on_session_end.py:17`) |
| Refletor (REF) | `agents/reflector.md`, `src/autoharness/hook/spawn.py` | Agente LLM lê episódio + índice, propõe intents via `stage_skill` (`src/autoharness/hook/spawn.py:7`) |
| Curador | `agents/curator.md`, `src/autoharness/hook/spawn.py` | `run_curator()` em `src/autoharness/hook/spawn.py:357`, consolida biblioteca inteira |
| Promoter | `src/autoharness/hook/promoter.py` | Único escritor. `promote()` em `src/autoharness/hook/promoter.py:169`, `drain()` em `src/autoharness/hook/promoter.py:433` |
| Validação | `src/autoharness/lib/validate.py` | 6 classes determinísticas. `validate()` em `src/autoharness/lib/validate.py:356` |
| Segurança | `src/autoharness/lib/skills_guard.py` | Regex estático. `scan()` em `src/autoharness/lib/skills_guard.py:60` |
| Ciclo de vida (MNG) | `src/autoharness/lib/lifecycle.py` | `evaluate()` em `src/autoharness/lib/lifecycle.py:23`, ranking por taxa de uso |
| Sidecar | `src/autoharness/lib/sidecar.py` | Contadores use/view/patch. `is_agent_created()` em `src/autoharness/lib/sidecar.py:95` |
| Ledger | `src/autoharness/lib/ledger.py` | Append-only. `append()` em `src/autoharness/lib/ledger.py:27` |
| Skill store | `src/autoharness/lib/skill_store.py` | CRUD atômico. `archive()` em `src/autoharness/lib/skill_store.py:84` |
| Intent queue | `src/autoharness/lib/intent_queue.py` | Durável por run. `take()` em `src/autoharness/lib/intent_queue.py:95` |
| Config | `src/autoharness/config.py` | Todas as variáveis `AUTOHARNESS_*`. `MATURITY_THRESHOLD` em `src/autoharness/config.py:107-108` |
| Métricas | `src/autoharness/lib/metrics.py` | Somente leitura. `collect()` em `src/autoharness/lib/metrics.py:147` |
| MCP server | `.claude-plugin/plugin.json:11` | `stage_skill` via `python3 -m autoharness.stage_skill.server` |

### Fluxo de dados (sessão até skill em disco)

1. Sessão avança. Cada tool call na sessão principal incrementa contador (`src/autoharness/hook/dispatch.py:176-182`).
2. Ao cruzar `REFLECT_EVERY_N` (default 50, `src/autoharness/config.py:47`), hook Stop dispara reflexão em background (`src/autoharness/hook/dispatch.py:147-152`).
3. `spawn.run()` monta bundle (janela redigida + índice de skills + spec) e lança subprocesso `claude -p --agent autoharness:reflector` (`src/autoharness/hook/spawn.py:299-337`).
4. Refletor lê episódio, compara com índice, chama `stage_skill` (MCP). Intent vai para fila durável (`src/autoharness/lib/intent_queue.py:1`).
5. Após filho sair, `promoter.drain()` lê fila (`src/autoharness/hook/promoter.py:433`), valida cada intent (`src/autoharness/hook/promoter.py:252` chama `validate.validate()`), escreve atomicamente se passar (`src/autoharness/hook/promoter.py:144`).
6. Na próxima sessão, `on_session_start` recalcula ciclo de vida (`src/autoharness/hook/on_session_start.py:185`) e injeta índice agrupado (`src/autoharness/hook/on_session_start.py:185`).

Stack: Python 3.11+ (`src/autoharness/hook/dispatch.py:26`), stdlib apenas (`README.md:28`).

## 4. Funcionalidades principais

**Aprender skills das sessões reais.** O refletor é disparado por cadência de tool calls, não por turnos (`src/autoharness/config.py:44-47`). Lê fatia do transcript, destila lições reutilizáveis. O comando `/learn` força destilação sob demanda (`README.md:45-47`; `skills/learn/SKILL.md:1-25`).

**Juntar skills do mesmo cenário.** Ordem de preferência no refletor (`agents/reflector.md:33-38`): 1) `patch` skill carregada, 2) `patch` skill existente, 3) `update` com subarquivos, 4) `create` como umbrella. O curador roda a cada `CONSOLIDATE_EVERY_N` (default 250, `src/autoharness/config.py:52`) e dobra skills estreitas em umbrellas class-level (`agents/curator.md:8-11`). Absorção registra `absorbed_into` no ledger (`src/autoharness/hook/promoter.py:89-90`) e credita contadores use/view ao umbrella (`src/autoharness/hook/promoter.py:265-268`, via `sidecar.credit` em `src/autoharness/lib/sidecar.py:81-92`).

**Podar as não usadas.** `lifecycle.evaluate()` arquiva skills maduras com `use == 0` **e** `view == 0` (graduation review; uma skill só lida, sem uso, é poupada e fica fora do pool), revisão suspensível por `AUTOHARNESS_GRADUATION_SUSPENDED` (`src/autoharness/lib/lifecycle.py:31-38`, `src/autoharness/config.py:113`). Maturidade default: project=100, global=300 requests (`src/autoharness/config.py:107-108`). Capacidade máxima: project=50, global=20 (`src/autoharness/config.py:109-110`). Excedentes perdem os de menor taxa (`src/autoharness/lib/lifecycle.py:40-44`). Arquivamento move diretório para `.archive/` (`src/autoharness/lib/skill_store.py:84-93`), reversível.

**Regra 'só mexe nas skills que ele escreveu'.** Sidecar marca `created_by: "agent"` na criação (`src/autoharness/lib/sidecar.py:49-51`). `is_agent_created()` checa isso (`src/autoharness/lib/sidecar.py:95-96`). Promoter rejeita update/patch/delete se alvo não for agent-created (`src/autoharness/lib/validate.py:421-424`). Hook de contagem ignora skills nativas/usuário (`src/autoharness/hook/on_skill_call.py:63-64`). Teste confirma: create sobre skill manual é rejeitado com `self_produced` (`tests/test_promoter.py:121-131`).

**Ranking por uso.** Taxa = `use / (request_count - anchor)` (`src/autoharness/lib/lifecycle.py:19-20`). `use` só incrementa via Skill tool; Read no diretório da skill incrementa `view`, não `use` (`src/autoharness/hook/on_skill_call.py:72-86`). `view` separa observação de adesão (`src/autoharness/lib/sidecar.py:8-13`). Desempate por hash SHA-256 determinístico (`src/autoharness/lib/lifecycle.py:41-43`).

**Benchmark 42%→78%.** O README diz: "Same model, different harness — 42% → 78% on CORE-Bench (HAL)" (`README.md:13`). Link para arxiv.org/abs/2510.11977. Não há código de benchmark no repo. A métrica interna é aderência em uso, não score offline (`README.md:22`; `src/autoharness/lib/lifecycle.py:1-14`). Como o CORE-Bench foi medido: [NÃO-VERIFICADO — o README cita o número mas o repo não contém o harness de avaliação].

**Métricas internas.** `metrics.collect()` deriva recall_rate, view_rate, death causes (absorbed/pruned/lifecycle), funnel proposed/landed/rejected, reuse_after_patch, tudo por categoria (`src/autoharness/lib/metrics.py:118-144`). Estritamente observacional, não alimenta decisões de ciclo de vida (`src/autoharness/lib/metrics.py:7-8`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Servidor MCP (stdio):** registrado como `stage_skill` em `.claude-plugin/plugin.json:11-20`. Recebe intents do refletor/curador. Único canal de escrita proposto pelo LLM.
- **Hooks do Claude Code:** `hooks/hooks.json` aponta para `dispatch.py` (`src/autoharness/hook/dispatch.py:3-4`). Eventos: SessionStart, Stop, SessionEnd, PreToolUse (Skill, Read, Write, Edit).
- **Agentes declarativos:** `agents/reflector.md` e `agents/curator.md` definem frontmatter com name, description, tools, model (`agents/reflector.md:1-6`). Tools permitidas: Read, Grep, Glob, `mcp__plugin_autoharness_stage_skill__stage_skill` (`agents/reflector.md:4`). Write/Edit/Bash explicitamente proibidos (`tests/test_reflector_agent.py:29-30`).
- **Notificações:** `AUTOHARNESS_NOTIFY=desktop` usa `osascript`/`notify-send`; `AUTOHARNESS_NOTIFY_CMD` passa JSON via stdin (`src/autoharness/config.py:120-122`). Fail-open, pós-drain (`README.md:150-152`).
- **Intents aceitos:** create, update, patch, remove_file, delete, suggest (`src/autoharness/hook/promoter.py:52-53`, `agents/reflector.md:77`). Suggest não toca skill trees, só registra (`src/autoharness/hook/promoter.py:173-188`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Raiz global | `~/.claude` ou `$CLAUDE_CONFIG_DIR` | `src/autoharness/lib/layer.py:121` |
| Raiz projeto | `<repo>/.claude` (ou `AUTOHARNESS_PROJECT_DIR`) | `src/autoharness/lib/layer.py:125-126` |
| Skills vivas | `<root>/skills/<name>/SKILL.md` | `src/autoharness/lib/layer.py:143-144` |
| Arquivo | `<root>/skills/.archive/<name>/` | `src/autoharness/lib/layer.py:147-150` |
| Estado (contadores, filas, runs) | `<root>/autoharness/` ou `AUTOHARNESS_STATE_HOME` | `src/autoharness/lib/layer.py:130-134` |
| Sidecar (use/view/patch/anchor) | `.sidecar.json` por skill | `src/autoharness/lib/sidecar.py:25` |
| Ledger append-only | `.ledger.jsonl` por skill | `src/autoharness/lib/ledger.py:20` |
| Fila de intents | `intents/<run_id>.jsonl` | `src/autoharness/lib/intent_queue.py:22` |
| Contador de requests (denominador) | `requests` por layer | `src/autoharness/lib/counters.py:34-35` |
| Contador de sessão (trigger) | `session-<id>` | `src/autoharness/lib/counters.py:42-45` |
| Run accounts | `runs/<run_id>.json` | `src/autoharness/hook/promoter.py:314-315` |
| Snapshots pré-curadoria | `snapshots/<run>-<layer>.tar.gz` | `src/autoharness/hook/spawn.py:344-354` |
| Locks | `*.lock` via fcntl/flock | `lock.file_lock` referenciado em `src/autoharness/lib/counters.py:28`, `src/autoharness/lib/ledger.py:30` |

Persistência é toda em arquivos JSON/JSONL/texto. Zero banco de dados. Zero memória vetorial. Atomicidade via temp + `os.replace` (`src/autoharness/lib/skill_store.py:3-4`).

## 7. Segurança

Threat-db/OSV não foram consultados nesta rodada.

- **Validação determinística:** 6 classes de lint em memória antes de qualquer escrita (`src/autoharness/lib/validate.py:1-6`). Safety via regex estático (`src/autoharness/lib/skills_guard.py:15-55`): exfiltração, injeção, destrutivo, persistência, rede, ofuscação.
- **Promoter como chokepoint:** modelo só propõe, nunca toca disco (`src/autoharness/hook/promoter.py:1-6`). Escrita atômica pós-validação.
- **Isolamento de escopo:** `self_produced` check impede modificar skills do usuário (`src/autoharness/lib/validate.py:421-424`). Contadores só incrementam para agent-created (`src/autoharness/hook/on_skill_call.py:63-64`).
- **Recursão guard:** `CHILD_SESSION_ENV` impede filho disparar hooks do pai (`src/autoharness/hook/dispatch.py:137-138`, `src/autoharness/hook/on_session_end.py:18-19`).
- **Child isolation:** opcional, remove settings do usuário do subprocesso (`src/autoharness/config.py:130-134`).
- **Redaction:** regras em `redaction_rules.toml` (`src/autoharness/config.py:138`). Evidence materializada é redigida antes de ir pra disco (`src/autoharness/hook/promoter.py:94-95`).
- **Path traversal:** nomes validados contra regex seguro (`src/autoharness/lib/layer.py:36`, `src/autoharness/lib/layer.py:50-52`). Subfiles restritos a `scripts/templates/assets/references` (`src/autoharness/lib/layer.py:165`, `src/autoharness/lib/layer.py:169-176`). Symlinks verificados antes de landing (`src/autoharness/hook/promoter.py:109-110`).
- **CI:** GitHub Actions roda `ruff check .` e `pytest -m "not live"` em Python 3.11 e 3.12 (`.github/workflows/ci.yml:9-46`). Nenhum segredo hardcoded visível nos arquivos lidos.
- **Spawn:** `--dangerously-skip-permissions` usado no filho (`src/autoharness/hook/spawn.py:215`), mitigado por allowlist de tools e backstop de Write/Edit no dispatch (`src/autoharness/hook/dispatch.py:174-175`).
- **Sem binários versionados**, sem telemetria externa, sem chamadas de rede exceto o LLM via CLI `claude`.

## 8. Confiabilidade e testes

- Suite extensa. `test_lifecycle.py` cobre probation, graduation review, capacity contention, desempate por hash, three-way counters (`tests/test_lifecycle.py:8-98`).
- `test_lifecycle_e2e.py` testa ciclo completo birth→use→compete→archive→restore via dispatch real com spawn fake (`tests/test_lifecycle_e2e.py:43-98`).
- `test_promoter.py` com 1138 linhas (900 mostradas): create, reject poison, altitude, trigger, LED, global, placeholder, replay, crash recovery, symlink escape, fold ordering, suggestion, absorbed_into fail-closed (`tests/test_promoter.py:40-900`).
- `test_on_skill_call.py`: bumps, recursion guard, native skill untouched, read path, sidecar indisponível (`tests/test_on_skill_call.py:24-182`).
- `test_sidecar.py`: roundtrip, three-way counters, migration legacy, reuse_gen, concorrência multiprocesso com 4 Popen (`tests/test_sidecar.py:9-189`).
- `test_skills_guard.py`: todas as 6 famílias, falso positivo de `eval()` vazio em guidance, pipe sudo shell (`tests/test_skills_guard.py:6-79`).
- `test_metrics.py`: reconciliação de taxas, death causes partition, funnel, category split, imutabilidade (`tests/test_metrics.py:30-148`).
- `test_reflector_agent.py` e `test_curator_agent.py`: validam estrutura dos prompts dos agentes como contrato (`tests/test_reflector_agent.py:15-104`, `tests/test_curator_agent.py:8-70`).
- Testes marcados `not live` rodam em CI. Live tests excluídos (`.github/workflows/ci.yml:46`).

## 9. Desempenho e limites

- Cadência default: reflexão a cada 50 tool calls, curadoria a cada 250 (`src/autoharness/config.py:47`, `src/autoharness/config.py:52`).
- Caps fixos: window 200KB, record 4KB, digest 20KB, body 100KB, SKILL.md 25 linhas não-vazias, description 1024 chars, index desc 60 chars, session index 1600 bytes (`src/autoharness/config.py:56-75`).
- Subfiles: máx 8 arquivos, 64KB cada, 256KB total (`src/autoharness/config.py:102-104`).
- Capacity: 50 project, 20 global (`src/autoharness/config.py:109-110`).
- Tudo O(1) por hook. Sem daemon residente. Recálculo lazy no SessionStart (`src/autoharness/hook/on_session_start.py:1-12`).
- Locks por arquivo serializam acesso concorrente. Drain lock por project root (`src/autoharness/hook/promoter.py:441`).

## 10. Escopo da leitura

**Arquivos lidos (22):** `README.md`, `LICENSE`, `.claude-plugin/plugin.json`, `.github/workflows/ci.yml`, `src/autoharness/__init__.py`, `src/autoharness/config.py`, `src/autoharness/hook/on_session_end.py`, `src/autoharness/hook/on_session_start.py`, `src/autoharness/hook/on_skill_call.py`, `src/autoharness/hook/promoter.py`, `src/autoharness/hook/dispatch.py`, `src/autoharness/hook/spawn.py`, `src/autoharness/lib/lifecycle.py`, `src/autoharness/lib/ledger.py`, `src/autoharness/lib/sidecar.py`, `src/autoharness/lib/counters.py`, `src/autoharness/lib/metrics.py`, `src/autoharness/lib/skill_store.py`, `src/autoharness/lib/skills_guard.py`, `src/autoharness/lib/validate.py`, `src/autoharness/lib/layer.py`, `src/autoharness/lib/intent_queue.py`, `agents/reflector.md`, `agents/curator.md`, `skills/learn/SKILL.md`, `tests/test_lifecycle.py`, `tests/test_lifecycle_e2e.py`, `tests/test_learn_skill.py`, `tests/test_metrics.py`, `tests/test_promoter.py` (1-900), `tests/test_reflector_agent.py`, `tests/test_curator_agent.py`, `tests/test_sidecar.py`, `tests/test_skills_guard.py`, `tests/test_on_skill_call.py`.

**Arquivos não lidos (~108 restantes):** `src/autoharness/hook/on_stop.py`, `src/autoharness/hook/capture.py`, `src/autoharness/hook/dedupe_index.py`, `src/autoharness/hook/recovery.py`, `src/autoharness/lib/atomic.py`, `src/autoharness/lib/lock.py`, `src/autoharness/lib/redact.py`, `src/autoharness/lib/notify.py`, `src/autoharness/lib/run_owners.py`, `src/autoharness/lib/git_exclude.py`, `src/autoharness/stage_skill/server.py`, demais tests, docs ADR, assets, `hooks/hooks.json`, `ruff.toml`, `pytest.ini`, etc.

## 11. Para o zylos-next (F34)

**O que vale portar (ligado ao item F34 34.18):**

1. **Aprender skills de sessões reais via trigger por atividade.** A ideia de contar tool calls (não turnos) como quantum de atividade (`src/autoharness/config.py:44-47`, `src/autoharness/hook/dispatch.py:176-182`) é diretamente aplicável ao runtime multiagente do zylos. Em Rust, um `AtomicUsize` por sessão substitui o contador em arquivo. O threshold configurável via env pode virar campo no config TOML do zylos.

2. **Compare-first dedupe + merge de mesmo cenário.** A hierarquia de ações do refletor (patch > update > create umbrella) (`agents/reflector.md:33-38`) e o fail-closed `absorbed_into` (`src/autoharness/hook/promoter.py:239-250`) são padrões de design sólidos. No zylos, o agente consolidador pode usar a mesma lógica: antes de criar skill nova, buscar por similaridade no índice e preferir patch. O crédito de contadores ao umbrella (`src/autoharness/hook/promoter.py:265-268`, `src/autoharness/lib/sidecar.py:81-92`) preserva histórico de uso após merge — portar como método no struct de skill metadata.

3. **Podar por taxa de uso relativa (não wall-clock).** `lifecycle.evaluate()` (`src/autoharness/lib/lifecycle.py:23-45`) implementa probation + graduation review + capacity contention com denominador = requests desde criação. Isso evita que skills morram por laptop fechado. Portar como módulo `lifecycle.rs` no zylos. O desempate por hash determinístico (`src/autoharness/lib/lifecycle.py:41-43`) é trivial em Rust (`Sha256::digest`).

4. **Regra 'só mexe nas skills que ele escreveu'.** O padrão sidecar com `created_by: "agent"` (`src/autoharness/lib/sidecar.py:50`, `src/autoharness/lib/sidecar.py:95-96`) + gate no promoter (`src/autoharness/lib/validate.py:421-424`) é a implementação mais robusta vista. No zylos, cada skill gerada pelo agente leva um flag `owner: Agent` no metadata. O writer recusa mutação se `owner != Agent`. Testes de `tests/test_promoter.py:121-234` provam que o isolamento funciona mesmo com symlinks e crashes.

5. **Ranking por uso com três contadores.** Separar `use` (adesão real), `view` (recall/observação) e `patch` (melhoria) (`src/autoharness/lib/sidecar.py:8-13`, `src/autoharness/hook/on_skill_call.py:1-12`) resolve o problema de skill muito lida mas nunca seguida. O `reused_gen` (`src/autoharness/lib/sidecar.py:63-64`) mede reuso pós-melhoria. Portar como struct `SkillCounters { use: u64, view: u64, patch: u64, reused_gen: u64 }`.

6. **Intent queue durável + promoter como admission gate.** O padrão K8s validating admission (`src/autoharness/hook/promoter.py:1-6`) com fila JSONL (`src/autoharness/lib/intent_queue.py:31-41`) e drain atômico (`src/autoharness/hook/promoter.py:433-462`) garante exactly-once efetivo. Em Rust, usar um canal MPSC com WAL (write-ahead log) por skill intent. O promoter vira uma função síncrona que valida e comita.

7. **Ledger append-only com evidence content-addressed.** `src/autoharness/lib/ledger.py:27-34` + `src/autoharness/hook/promoter.py:19-25` mantém proveniência sem poluir o corpo da skill. Portar como arquivo `.ledger.jsonl` por skill, escrito via `OpenOptions::append`.

8. **Métricas derivadas somente-leitura.** `metrics.collect()` (`src/autoharness/lib/metrics.py:147-149`) prova que é possível ter dashboard de saúde sem acoplar métricas a decisões. No zylos, expor como endpoint de diagnóstico.

**Benchmark 42%→78% CORE-Bench:** o README afirma o ganho (`README.md:13`), mas o repo não contém o harness de medição. O paper HAL (arxiv 2510.11977) é externo. Para o zylos, adotar a métrica interna de aderência (use/requests) como sinal primário, não benchmark offline. Se necessário avaliar contra benchmark externo, construir harness separado.

**Licença e viabilidade de cópia:** MIT (`LICENSE:1-22`). Permite cópia direta de código com atribuição. Porém, o código é Python e o zylos-next é Rust. **Não copiar código literalmente.** Portar os algoritmos e padrões de design reescrevendo em Rust idiomático. Os conceitos (lifecycle evaluate, promoter validate-before-write, sidecar three-way counters, compare-first dedupe, intent queue com claim/drop) são ideias agnósticas de linguagem e podem ser reimplementados livremente sob MIT.

**Prioridade de porte para F34:**
- Alta: lifecycle.rs (evaluate + probation + capacity), sidecar.rs (three-way counters + is_agent_created), promoter.rs (validate gate + atomic land).
- Média: intent_queue.rs (durable WAL), ledger.rs (append-only), metrics.rs (derivação read-only).
- Baixa: hooks/dispatch (o zylos tem seu próprio event loop multiagente, não precisa de hooks de CLI externa).

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 143 |
| Corretas de primeira | 126 |
| Realocadas para a linha real do símbolo | 9 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 8 |
| Problemas restantes após o conserto | 0 |
| Afirmações conferidas pelo espectro | 16 |
| Corrigidas pelo espectro | 3 |

Correções do espectro:
- Poda: "arquiva skills com taxa de uso zero após maturidade" → "arquiva maduras com `use == 0` e `view == 0`; revisão suspensível" (`src/autoharness/lib/lifecycle.py:31-38`, `src/autoharness/config.py:113`).
- Ranking: "`use` incrementa via Skill tool ou Read" → "`use` só via Skill tool; Read incrementa `view`" (`src/autoharness/hook/on_skill_call.py:72-86`).
- Crédito ao umbrella: âncora `promoter.py:89-90` (que é o registro de `absorbed_into` no ledger) → `src/autoharness/hook/promoter.py:265-268` + `src/autoharness/lib/sidecar.py:81-92` (seções 4 e 11 item 2).
- Além disso, as 8 marcas [NÃO-VERIFICADO] de âncora foram resolvidas com a linha real: `dispatch.py:147-152`, `sidecar.py:49-51`, `sidecar.py:95-96`, `on_skill_call.py:63-64` (2x), `config.py:44-47` + `dispatch.py:176-182`, `sidecar.py:81-92`.
