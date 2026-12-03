# harness2 — relatório de engenharia reversa

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/google-research/harness2 (`README.md:1-11`) |
| HEAD | `6868817` (Apache-2.0, `LICENSE` implícito em todos os cabeçalhos, p.ex. `harness2/core/context.py:1-13`) |
| Licença | Apache-2.0 (`pyproject.toml:10`; `README.md:201`) |
| Linguagem | Python ≥3.12, <3.14 (`pyproject.toml:11`) |
| Tamanho | ~140 arquivos versionados (`pyproject.toml:36` inclui `harness2*`; `third_party/` soma ~40 arquivos vistos) |
| Data | 2026-12-02 |
| Método | digest por arquivo em modelo barato + leitura dos arquivos-chave + verificação de cada âncora pelo espectro |

## 1. O que é

Harness² é um framework de **adaptação recursiva do harness** — o sistema ao redor de um modelo (prompts, tools, memória, skills, plugins) — mantendo os pesos do modelo congelados (`README.md:19-21`). Opera em duas recursões acopladas: no **nível de tarefa**, um ciclo Propose–Probe–Compose contrasta execuções de candidatos editados contra um harness base, destilando um refinamento a partir de diferenças comportamentais sem ground truth (`README.md:27-30`). No **nível de harnessing**, uma biblioteca persistente por domínio guarda o harness adotado e uma lição transferível para a próxima tarefa (`README.md:31-33`). Expõe oito componentes editáveis (c1..c8) parametrizados por uma `SurfaceSpec` (`harness2/core/tree.py:40-60`) e roda sobre dois substrates — OpenCode (`harness2/substrate/opencode.py:173-182`) e Codex (`harness2/substrate/codex.py:109-118`) — contra três benchmarks profissionais: JobBench, LAB e WorkBuddy-Bench (`README.md:129-133`).

## 2. Arquitetura real pelo código

### 2.1 Visão do fluxo

```mermaid
flowchart LR
  T[tarefa + base_harness] --> P[propose INV/DOM]
  P --> Pr[probe: adapter.execute]
  Pr --> C[compose aggregate|compose_round]
  C --> Ex[execução dos k finais]
  Ex --> S[seleção cega anônima]
  S --> R[reflect_adoption]
  R --> L[library.add → biblioteca por domínio]
  L -. próxima tarefa .-> P
Cadeia real: `schedule.run_task` (`harness2/core/schedule.py:619-734`) → `recursion.run_mode` (`harness2/core/recursion.py:580-589`) → `_run_stage` (`harness2/core/recursion.py:141-262`) monta evidência via `context.build` + `context.mission` (`harness2/core/context.py:105-188`, `harness2/core/context.py:521-546`) → `Proposer.call` (`harness2/core/proposer.py:117-199`) → `_roll` materializa via `adapter.execute` (`harness2/core/recursion.py:271-311`) → `selection.run_selection` com IDs anônimos (`harness2/core/selection.py:268-357`) → `reflect_adoption` → `library.add` (`harness2/core/library.py:106-152`).

### 2.2 Executor (substrate)

Para o Codex falar com modelos que não são da OpenAI, `harness2/cli/bridge.py:15` sobe um endpoint no formato Responses-API sobre o Vertex AI; por isso `HARNESS2_BRIDGE_KEY` está na lista de variáveis apagadas do ambiente do executor (`harness2/config.py:196`). `Substrate` é Protocol em `harness2/substrate/base.py:47-80` com `surface()`, `materialise()`, `execute()`, `read_trajectory()` e `preflight()`. O launcher body **é fornecido pelo adapter do benchmark**, não pelo substrate (`harness2/substrate/base.py:44`, `harness2/substrate/opencode.py:178-179`, `harness2/substrate/codex.py:114-115`). Timeouts vêm de `ChannelSpec.timeout` default 3600 (`harness2/core/spec.py:44`) e do `RunRequest.timeout` passado ao launcher (`harness2/substrate/base.py:35-42`). Isolamento em OpenCode via `OPENCODE_PERMISSION` JSON deny/allow (`harness2/substrate/opencode.py:280-286`) e `XDG_DATA_HOME`/`XDG_STATE_HOME` apontados para diretórios da sessão (`harness2/core/proposer.py:264-265`). Codex usa flags `--dangerously-bypass-approvals-and-sandbox` e `--ephemeral` (`harness2/substrate/codex.py:166-168`). Todo subprocesso roda sob `config.scrub_env()` (`harness2/config.py:220-226`) que remove `SCRUB_ENV` (chaves de Anthropic, OpenAI, AWS, GitHub, bridge, judge, etc., `harness2/config.py:193-217`) e preserva apenas a chave do provider do modelo via `provider_keys` (`harness2/config.py:232-247`).

### 2.3 Harness editor / proposer

`Proposer.call` (`harness2/core/proposer.py:117-199`) é a única porta de entrada: cache por fingerprint de (label, mission, system, context_dir+conteúdo) (`harness2/core/proposer.py:500-527`), loop de `attempts` com backoff `10*(n-1)` s (`harness2/core/proposer.py:146-147`), despacho para `_claude_cli` (`harness2/core/proposer.py:201-242`) ou `_opencode` (`harness2/core/proposer.py:244-304`). Formato da proposta: **os edits em disco SÃO a proposta** — o modelo edita `context/harness/` e responde com um único bloco `<notes>` explicando cada mudança (`harness2/core/prompts.py:179-193` para OpenCode, `harness2/core/prompts.py:278-292` para Codex). `_run_stage` lê a árvore de volta com `tree.read_tree` e valida via `tree.validate` + `adapter.validate_tree` (`harness2/core/recursion.py:127-138`); proposta inválida ganha um retry injetando `# YOUR PREVIOUS ATTEMPT WAS REJECTED` com o erro verbatim (`harness2/core/recursion.py:191-196`). Prompt de estágio nunca menciona rubric/score/judge (`harness2/core/prompts.py:15-20`).

### 2.4 Probes

Cada rollout é materializado por `_roll` (`harness2/core/recursion.py:271-311`) que escreve a árvore via `tree.write_tree` e chama `adapter.execute`. Orçamento fixo: `expected_rollouts(k)=4k` (k base + 2k candidatos + k finais, `harness2/core/ledger.py:26-28`) e `expected_sessions(k)=3k` (k INV + k DOM + k composições, `harness2/core/ledger.py:31-33`). No modo parallel, 2k candidatos iid são sondados em `ThreadPoolExecutor` limitado por `PHASE_WIDTH=2` (`harness2/core/recursion.py:339-347`, `harness2/config.py:177`); no sequencial, cada rodada `t` sonda `inv{t}` e `dom{t}` mais o checkpoint `c{t}` (`harness2/core/recursion.py:489-570`). Rollout morto é registrado, nunca levantado (`harness2/core/recursion.py:282`).

### 2.5 Composer / seleção

`aggregate` (`harness2/core/prompts.py:893-961`) compõe UM final a partir de toda a evidência base + 2k candidatos; `compose_round` (`harness2/core/prompts.py:964-1008`) faz o mesmo para o checkpoint `c_t` do modo sequencial. Seleção cega em `selection.run_selection` (`harness2/core/selection.py:268-357`): `selection_pool` retorna exatamente os k finais por modo (`agg1..aggk` ou `c1..ck`, `harness2/core/selection.py:93-111`) com `base` deliberadamente excluído (`harness2/core/selection.py:102-105`); `assign_ids` anonimiza com shuffle semeado por SHA-1 de `task_id|k|mode` (`harness2/core/selection.py:71-76`); `_render_pool` descarta não-respostas gravando causa em `dropped` (`harness2/core/selection.py:114-153`); prompt `prompts.select` ordena critérios (DELIVERY, CONFORMANCE, FIDELITY vs `context/source/`, consistência, fitness operacional, finish; `harness2/core/prompts.py:1064-1091`). Falha do selector cai em `_fallback` neutro (base entregue ou primeiro final) e nunca levanta (`harness2/core/selection.py:237-252`). `trivial_selection` entrega o único k=1 sem sessão (`harness2/core/selection.py:360-399`).

### 2.6 Experience reflector e improvement harness persistente

`reflect_adoption` (`harness2/core/selection.py:402-451`) monta árvore de reflexão (pool + harness escolhido + `base_harness` copiado + `adoption.json`) e chama `prompts.experience` (`harness2/core/prompts.py:1105-1163`) para extrair `<edits>` (uma linha por componente com veredito `helped|hurt|no observed effect|confounded`) e um único `<experience>` (cue/lesson/evidence/confidence). `Library.add` (`harness2/core/library.py:106-152`) grava o harness inteiro + `EXPERIENCE.md` sob `<root>/<benchmark>/k<k>-<variant>/<mode>/<domain>/harnesses/<task>/` (`harness2/core/library.py:17-19`, `harness2/core/library.py:215-222`; o `<mode>` (`agg`/`seq`) entra em `harness2/core/schedule.py:755`) e regenera `INDEX.md` (`harness2/core/library.py:154-181`). Recuperar por construção: o diretório do domínio só contém entradas do mesmo domínio (`harness2/core/library.py:50-54`). Tripwires `context.assert_no_grader_verdicts` e `assert_tree_has_no_grader_verdicts` recusam árvores que contenham marcadores como `"pass_rate"` ou `"test_pass_rate"` (`harness2/core/context.py:419-427`, `harness2/core/context.py:493-518`). Experiência insuficiente (`cue`/`lesson`/`evidence` vazios) é descartada silenciosamente (`harness2/core/library.py:43-47`, `harness2/core/library.py:120-121`).

### 2.7 Modos paralelo e sequencial

`run_parallel` (`harness2/core/recursion.py:354-460`) — modo "agg": 2k candidatos iid (inv1..invk, dom1..domk) com evidência base compartilhada, depois k composições independentes `agg1..aggk` usando o pool completo e as decisions dos candidatos. `run_sequential` (`harness2/core/recursion.py:463-577`) — k passadas aninhadas; em cada rodada `t` roda `inv{t}`, `dom{t}` e compõe `c{t}` via `compose_round` (ou `aggregate` se k=1), acumulando `history` como pool da próxima rodada (`harness2/core/recursion.py:541-572`). `run_mode` despacha pelo token on-disk (`harness2/core/recursion.py:580-589`). Ambos invocam `ledger.assert_identity()` ao final, exigindo R=4k e P=3k exatos e labels não-duplicados (`harness2/core/ledger.py:89-113`).

### 2.8 Avaliação sem ground truth

Em uso real, o julgamento e o relatório rodam pelos comandos `harness2/cli/judge.py:158` (chama `judge_selections` em `harness2/cli/judge.py:196`) e `harness2/cli/report.py:58` (chama `summarise` em `harness2/cli/report.py:102`). Nenhum módulo do método importa `judge` (`harness2/core/judge.py:15-19`). `judge_one` chama `adapter.score(run_dir, task_id)` e extrai `n_passed`/`n_criteria`/`all_pass` (`harness2/core/judge.py:67-100`); exceção ou retorno vazio viram `error`, **não zero**, e `None` é excluído do denominador via `has_grade` (`harness2/core/judge.py:32-34`). `judge_selections` julga em paralelo com `ThreadPoolExecutor(max_workers=8)` (`harness2/core/judge.py:103-104`). Rubricas nunca entram em prompts de estágio (`harness2/core/prompts.py:15-20`) e são explicitamente proibidas em `BenchPrompts` (`harness2/core/spec.py:111-126`). O selector é cego quanto ao harness de origem (`harness2/core/prompts.py:66-83`).

### 2.9 Representação do harness em arquivo

A superfície é dada por `SurfaceSpec` (`harness2/core/tree.py:40-60`). OpenCode (`harness2/substrate/opencode.py:42-88`) tem quatro always-on (`systemprompt.md`, `guardrails.md`, `LongTermMEMORY.md`, `tool_descriptions/tool_guidance.md`), cap 24.000 chars, `skills/<name>/SKILL.md` com frontmatter `name:`+`description:`, `sub_agents/<name>/AGENT.md` com `mode: subagent`, `scripts/<name>.py` e `plugin/<name>.ts`. Codex (`harness2/substrate/codex.py:39-103`) tem UM único always-on (`AGENTS.md`, cap 8.000 por causa do truncamento silencioso do CLI em 32.768 bytes — `harness2/substrate/codex.py:42-46`), `.agents/skills/`, `.codex/hooks.json` (schema Claude-Code) e `sub_agents/`. Manifesto `harness.yaml` visto em `third_party/jb_runner/harness_baseline_oc/harness.yaml:7-25` lista componentes c1–c8 e `compose_order`. Validação (`tree.validate`, `harness2/core/tree.py:336-390`) checa cap de always-on, frontmatter de skills/subagents, compilação de scripts Python, schema de hooks e referências de script invocadas mas não embarcadas.

### 2.10 Custos e limites

| Constante | Valor | Âncora |
| R rollouts por tarefa | `4*k` | `harness2/core/ledger.py:26-28` |
| P sessões de melhoria por tarefa | `3*k` | `harness2/core/ledger.py:31-33` |
| `STAGE_ATTEMPTS` | 2 | `harness2/core/recursion.py:36` |
| `TRANSPORT_ATTEMPTS` / `PHASE_WIDTH` / `PROPOSER_CONCURRENCY` | 2 / 2 / 2 | `harness2/config.py:177-179` |
| `ChannelSpec.timeout` default | 3600 s | `harness2/core/spec.py:44` |
| `ChannelSpec.steps` default | 120 | `harness2/core/spec.py:43` |
| `SYSTEM_ARG_MAX` (claude CLI) | 120.000 | `harness2/core/proposer.py:38` |
| `obs_trunc` default / mínimo | 50.000 / 10.000 | `harness2/core/spec.py:148`, `harness2/core/spec.py:163-167` |
| `always_on_max` OpenCode / Codex | 24.000 / 8.000 | `harness2/substrate/opencode.py:50`, `harness2/substrate/codex.py:41` |
| `LAB_DELIV_CAP` | 60.000 | `harness2/config.py:137` |
| `OUTPUT_TOKEN_MAX` (OpenCode) | 64.000 | `harness2/substrate/opencode.py:91` |
| JobBench `_DEFAULT_TIMEOUT` oc / cx | 2400 / 3600 | `harness2/benchmarks/jobbench.py:499` |
| JobBench extrator timeout | 900 s | `harness2/benchmarks/jobbench.py:905` |

Paralelismo de rollouts limitado por `ROLLOUT_PARALLEL=PHASE_WIDTH` (`harness2/core/schedule.py:45`). Preço é somado por `Ledger` em USD com 6 casas (`harness2/core/ledger.py:76`).

### 2.11 Robustez e testes

Cobertura vista em `tests/` (digest): `test_workflow.py` valida budget `R=4k,P=3k`, resume, evidência completa e prefixo de biblioteca, retry com feedback e custo acumulado, seleção falha nunca julgada; `test_proposer_failures.py` cobre outage total/parcial e fallback; `test_proposer_session_errors.py` rejeita output parcial em erro de sessão preservando custo; `test_stage_retry.py` garante que retry carrega edits da tentativa anterior; `test_subprocess_env.py` valida scrub de segredos em todos os launchers; `test_task_input_identity.py` invalida caches quando prompt ou arquivos-fonte mudam; `test_runner_seed.py` propaga `--seed` por todos os estágios; `test_baseline_judge.py` garante ungraded em critérios ausentes; `test_lab_judge_patch.py` reproduce offline o fluxo de julgamento e recusa vereditos ambíguos; `test_lab_nested_deliverables.py` garante que bytes de deliverables aninhados chegam ao juiz; `test_jobbench_worker_failure.py` põe falhas em quarentena `.judge_failed`; `test_jobbench_killed_rollout.py` registra timeout/sinal/crash na trajetória. Foco claro em **identidade de rollout, fail-open do juiz e isolamento de segredos**.

## 3. Promessas do README vs. realidade do código

| Promessa | Onde no README | O que o código faz | Âncora | Veredito |
|---|---|---|---|---|
| "Recursive Agent Harnessing for an Open World" | `README.md:3, 15` | Dois níveis de recursão implementados (task + harnessing) | `harness2/core/recursion.py:15-19`, `harness2/core/library.py:15-24` | entregue |
| "Propose–Probe–Compose without ground-truth feedback" | `README.md:27-30` | `_run_stage` → `_roll` → `aggregate`/`compose_round`, sem score no método | `harness2/core/recursion.py:141-262`, `harness2/core/prompts.py:893-1008` | entregue |
| "Parallel and sequential recursion" | `README.md:47, 142-152` | `run_parallel` e `run_sequential` com budgets idênticos R=4k/P=3k | `harness2/core/recursion.py:354-577` | entregue |
| "Eight editable components" | `README.md:70-73` | `SurfaceSpec` parametriza c1..c8 por substrate | `harness2/core/tree.py:40-60` | entregue |
| "OpenCode and Codex executors" | `README.md:47-48` | Dois substrates + install modes distintos | `harness2/substrate/opencode.py:42-88`, `harness2/substrate/codex.py:39-103` | entregue |
| "Up to 11.5 pts WorkBuddy, 4.5 JobBench, 11.8 LAB" | `README.md:41-45` | Relatório deriva de `judged.json` em cache; números dependem do adapter | `harness2/core/report.py:80-111` | NÃO-CONFERÍVEL |
| "Executor network access is unrestricted" | `README.md:166-168` | Codex roda com sandbox desativado (`--dangerously-bypass-approvals-and-sandbox`); restrições são responsabilidade do deploy | `harness2/substrate/codex.py:166`, `docs/EXPERIMENTS.md:106-109` | entregue |
| "Local demo requires no credentials" | `README.md:93-94` | `DemoAdapter` + `DemoProposer` em `harness2/demo.py`, executável via `harness2-demo` | `harness2/demo.py:42-165`, `harness2/cli/demo.py:27-54` | entregue |
| "Per-domain experience library" | `README.md:31-33` | `Library` escopada por (run, domínio) com `INDEX.md` regenerado | `harness2/core/library.py:57-181` | entregue |
| "No model weights are changed" | implícito `README.md:25-26` | Método chama modelos via `Proposer`/adapter; nada treina | `harness2/core/proposer.py:117-199` | entregue |

## 4. Pontos fortes e fracos

**Fortes**
- **Evidência sem truncamento em prompt**: `context.build` serve arquivos em disco e o prompt é só um ponteiro (`harness2/core/context.py:15-27`, `harness2/core/context.py:521-546`).
- **Tripwires contra leak de gabarito/veredito**: `assert_no_leak_paths` + `assert_no_grader_verdicts` + `assert_tree_has_no_grader_verdicts` (`harness2/core/context.py:399-518`).
- **Fail-open do juiz**: falha = `None`, nunca zero; excluído do denominador (`harness2/core/judge.py:15-19`, `harness2/core/judge.py:32-34`).
- **Identidade de inputs**: `runmark.inputs_fingerprint` invalida rollout quando prompt ou arquivos mudam (`harness2/core/runmark.py:65-90`).
- **Ledger com identidade contábil**: `assert_identity` exige R=4k/P=3k e labels únicos (`harness2/core/ledger.py:89-113`).
- **Retry de stage com feedback preservado**: edits da tentativa anterior permanecem em `context/harness/` para o retry (`harness2/core/recursion.py:224-238`).
- **Seleção cega com IDs estáveis**: SHA-1 de `task_id|k|mode` garante reprodutibilidade (`harness2/core/selection.py:71-76`).
- **Stream order determinística**: seed + domínio + conjunto, nunca ordem de dict (`harness2/core/schedule.py:130-163`).
- **Scrub de segredos em todos os launchers**: `scrub_env` + `provider_keys` (`harness2/config.py:193-247`).

**Fracos**
- **Sem telemetria/métricas estruturadas**: logs em `print(..., flush=True)` (`harness2/core/schedule.py:800`), sem OTLP/metrics.
- **Paralelismo conservador**: `PHASE_WIDTH=2` e `PROPOSER_CONCURRENCY=2` hardcoded por default (`harness2/config.py:177-179`).
- **Dependência de patches upstream**: 4 diffs em `third_party/patches/` aplicados via `install.patch` (`harness2/install.py:30-35`, `harness2/install.py:106-122`) — quebra silenciosa se upstream divergir.
- **Sandbox de rede é responsabilidade do deploy**: executor "unrestricted" por design, exige firewall externo (`docs/EXPERIMENTS.md:100-109`).
- **Instaladores monolíticos por bench**: `harness2/cli/setup.py` faz clone+patch+overlay+pip para cada bench, difícil de estender (`harness2/cli/setup.py:26-110`).
- **Sem observabilidade de custo em tempo real**: `Ledger` só é conferido ao final do modo (`harness2/core/ledger.py:89-113`).
- **Cache por fingerprint de contexto** pode superestimar identidade (caminho absoluto entra na chave, `harness2/core/proposer.py:500-527`).

## 5. Ideias aproveitáveis (mecanismos neutros, sem mapear ao zylos)

- **Árvore c1..c8 parametrizada por `SurfaceSpec`** — separar a lógica de validação/leitura/escrita da superfície específica do substrate (`harness2/core/tree.py:40-60`).
- **Ledger com identidade contábil assertiva** (R=4k, P=3k, labels únicos) como contrato de orçamento (`harness2/core/ledger.py:89-113`).
- **Tripwires de leak por nome e por conteúdo** (`GRADER_VERDICT_MARKERS` + scan de sufixos) aplicados em toda fronteira de leitura (`harness2/core/context.py:419-490`).
- **Seleção cega com IDs anônimos estáveis** por SHA-1 do escopo (`harness2/core/selection.py:71-76`).
- **Fail-open do juiz** como regra de medição: falha ≠ zero (`harness2/core/judge.py:15-19`).
- **Identidade de rollout por (harness fingerprint + inputs fingerprint)** em `.adapt_complete` (`harness2/core/runmark.py:42-90`).
- **Stream order determinística por `(seed, domínio, conjunto)`** independente de ordem de dict/`PYTHONHASHSEED` (`harness2/core/schedule.py:130-163`).
- **Retry de estágio com feedback injetado no próximo mission** e edits preservados (`harness2/core/recursion.py:187-238`).
- **Biblioteca de experiência por domínio com índice regenerado** (`INDEX.md`) e lição estruturada (cue/lesson/evidence/confidence) (`harness2/core/library.py:106-181`).
- **Contrato "omitido é herdado"** para edição: proposta emite só diffs; `tree.write_tree` apaga arquivos editáveis e repõe a árvore exata (`harness2/core/tree.py:156-185`).
- **Modo "names only"** para benchmarks onde o deliverable mora no mesmo diretório do verificador, com `_WITHHELD_NOTE` explícita (`harness2/core/context.py:351-369`).
- **Scrub de ambiente por provider**: só as chaves do provider do modelo sobrevivem ao subprocesso do agente (`harness2/config.py:232-247`).
- **Pool de seleção "finals only"** construído como convenção, nunca contaminado por base (`harness2/core/selection.py:93-111`).
- **Namespace `<bench>-<substrate>-<mode><k>[-s<seed>][-<tag>]`** com validação de colisão seed/tag (`harness2/core/schedule.py:58-127`).
- **Resume por summary atômico com flock** e invalidação por mudança de inputs (`harness2/core/schedule.py:306-358`).
- **Demux de recursão (parallel vs sequential)** sobre a mesma base compartilhada, com `MODES=("agg","seq")` (`harness2/core/schedule.py:41-43`).
- **Cache de proposer por fingerprint de contexto + label** com workspace colhido antes do tmp ser destruído (`harness2/core/proposer.py:306-318`).
- **Trivial selection em k=1** que entrega sem sessão de selector (`harness2/core/selection.py:360-399`).
- **Validação de proposta antes do rollout** com três regras duras: trigger line de skill, sem Jinja braces em always-on, scripts invocados precisam existir (`harness2/core/prompts.py:148-167`, `harness2/core/prompts.py:257-266`).
- **Renderização de trajetória por substrate** em gramática compartilhada `[ACTION]/[OBSERVATION]/[ASSISTANT]/[ERROR]` (`harness2/substrate/opencode.py:336-397`, `harness2/substrate/codex.py:407-457`).