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

## 6. Comparação com o zylos

| Mecanismo do harness2 | O que o zylos já tem | Lacuna real |
|---|---|---|
| **Propose–Probe–Compose por tarefa** — ciclo `_run_stage` → `_roll` → `aggregate/compose_round` com múltiplos candidatos por tarefa (`harness2/core/recursion.py:141-262`) | Laço de melhoria da F33 trilha A (`zylos-evolucao::portao`, 33.4 = 34.18) avalia **um** candidato por rodada contra base + `heldout`; não há fase de sondagem de vários candidatos concorrentes numa mesma tarefa | Falta a composição de um pool de candidatos iid (inv/dom) e a agregação final; hoje o portão decide 1 × 1 |
| **Probes baratas antes de gastar** — orçamento fixo `R=4k` rollouts, `P=3k` sessões de melhoria (`harness2/core/ledger.py:26-33`) | `zylos-regressao` (34.2) roda casos gravados a custo zero; o portão tem `critico` textual e `teto_tokens`/`teto_de_edicoes` cosseno por candidato (`zylos-evolucao::portao::Regras`, `crates/zylos-evolucao/src/portao.rs:109-111 (PR #105), 151-179`) | Falta uma fase de *probe* executiva curta após o crítico textual e antes de gastar a composição cara; hoje o candidato passa pelo crítico mas vai direto ao placar k-pass |
| **Composição/seleção cega** — `selection.run_selection` com IDs anônimos por SHA-1 de `task_id\|k\|mode`, pool "finals only" excluindo a base (`harness2/core/selection.py:71-111`) | Não existe seletor cego no `zylos-evolucao::portao`; o juiz (`Avaliador`) sabe qual candidato está rodando | Falta anonymização e pool convencionado — o proponente/juiz podem reconhecer a origem |
| **Improvement harness persistente entre tarefas** — `Library.add` grava o harness inteiro + `EXPERIENCE.md` por domínio (`harness2/core/library.py:106-181`) | Repositório `~/.zylos/conhecimento/` versionado em git, camadas `bruto/wiki/memoria/skills/arquivo` (33.1, 34.20); curador ocioso (33.3) | Falta uma lição estruturada e transferível (cue/lesson/evidence/confidence) por domínio, legível pelo próximo `propose` |
| **Experience reflector** — `reflect_adoption` + `prompts.experience` extrai `<edits>` help/hurt/no-effect/confounded por componente (`harness2/core/selection.py:402-451`) | `revisor` pós-conversa grava memórias/skills (33.2); não há reflexão específica após **adoção** de uma mudança do portão | Falta um passo pós-aceite que classifique cada componente editado e devolva `<experience>` estruturado |
| **Avaliação sem ground truth (juiz fail-open)** — `judge_one`: exceção vira `error`, `None` é excluído do denominador; rubricas nunca entram no prompt de estágio (`harness2/core/judge.py:15-19`, `harness2/core/prompts.py:15-20`) | `zylos-independent-verifier`, `zylos-verification::judge`, `zylos-agente::avaliacao::JuizModelo` (32.3). Mas o trait `portao::Avaliador::rodar` retorna `Result<Rodagem, String>` (`crates/zylos-evolucao/src/portao.rs:86-91 (PR #105)`), onde falha vira erro, não exclusão | Falta regra fail-open explícita no protocolo do `Avaliador` do portão: falha ≠ zero; e separação de rubrica do prompt de proposta |
| **Harness em arquivos com `SurfaceSpec`** — árvore c1..c8 parametrizada por substrate, validação central (`tree.validate`, `harness2/core/tree.py:40-60, 336-390`) | Bots em `ALMA.md`, skills em `SKILL.md` com frontmatter (`zylos-pensar::bots::ConfigAgente`), superfícies fixas no portão (`Skill/Contexto/Instrucao/Ferramentas/Verificacao`) | Falta um `SurfaceSpec` declarativo unificado com cap, schema e validação centralizada por tipo de artefato |
| **Modos paralelo vs sequencial** — `run_parallel` (agg, 2k candidatos iid + k composições) e `run_sequential` (k rodadas aninhadas), mesmo orçamento (`harness2/core/recursion.py:354-577`) | Portão roda uma rodada por vez; não há demux de modo | Falta escolher agg vs seq no laço 34.18 e compartilhar a base entre os k finais |
| **Teto de custo** — `ChannelSpec.timeout`, `STAGE_ATTEMPTS=2`, preço somado em USD com 6 casas (`harness2/core/ledger.py:76`) | `zylos-evolucao::orcamento` com teto diário US$ 0,30 por reserva (33.8); `CerebroComReserva` no `zylos-agente::cerebro` | Falta teto **por laço/tarefa** específico (não só diário) e contabilidade em USD do próprio portão |
| **Ledger com identidade contábil** — `assert_identity` exige R=4k, P=3k e labels únicos ao fim do modo (`harness2/core/ledger.py:89-113`) | `zylos-evidence-ledger` com cadeia Merkle assinada (Ed25519/HMAC); `RegistroEvolucao` por commit | Falta contrato de identidade do laço: quantos candidatos/composições deviam rodar e se houve label duplicado |
| **Retomada** — resume atômico com `flock`, invalidação por fingerprint de inputs (`harness2/core/schedule.py:306-358`, `harness2/core/runmark.py:42-90`) | `zylos-agente::duravel` com checkpoint por passo (`salvar(&self, e: &Execucao)`, `crates/zylos-agente/src/duravel.rs:139`), `Retomada`, `preparar_retomada`; `zylos-evolucao::arquivo::gravar_json` atômico | O `duravel` retoma *execuções de agente*, não o estado interno do `Laco` (rodada, placares, recusados, `crates/zylos-evolucao/src/portao.rs:364-370 (PR #105)`). Falta checkpoint específico do **laço de melhoria** para continuar após queda |
| **Tripwires e scrub de ambiente** — `assert_no_grader_verdicts` bloqueia vereditos/rubricas no contexto (`harness2/core/context.py:419-427`); `scrub_env()` limpa chaves AWS/Anthropic/bridge do subprocesso (`harness2/config.py:193-247`) | O `critico` do portão barra marcas literais de caso (`crates/zylos-evolucao/src/portao.rs:151-179 (PR #105)`), mas não há tripwire estrutural contra inferência de gabarito nem limpeza de variáveis de ambiente antes de rodar código proposto | Falta isolamento ativo contra vazamento de `heldout` via edição maliciosa e herança de segredos pelo executor |

## 7. O que construir no zylos

Itens marcados com "PR #N" dependem de PR ainda aberto.

### Descartadas (já existem)

| Ideia considerada | Onde já existe no zylos |
| Laço de melhoria com portão | F33 trilha A — `zylos-evolucao::portao` (33.4 = 34.18), PR #105 |
| Orçamento diário por reserva | `zylos-evolucao::orcamento` (33.8), US$ 0,30/dia, PR #105 |
| Juiz independente | `zylos-independent-verifier` + `zylos-agente::avaliacao::JuizModelo` (32.3, PR #94). Nota: o fail-open do 36.5 é ortogonal — muda o protocolo do `portao::Avaliador`, não substitui o crate existente |
| Memória em três camadas | `zylos-evolucao::conhecimento` (bruto/wiki/memoria/skills/arquivo) — 33.1, 34.20, PR #105 |
| Casos de regressão herméticos | `zylos-regressao` + `zylos-cli portao` (34.2), PR #109 |
| Curador ocioso de skills | `zylos-evolucao::curador` com contadores `usos/vistas` (33.3), PR #105 |
| Retratação (`git revert`) | `Conhecimento::desfazer` e `desfazer_automaticas` (33.1), PR #105 |
| Livros de evidência | `zylos-evidence-ledger` com cadeia Merkle assinada (master) |
| Classificador de falha harness vs modelo | `zylos-evolucao::portao::classificar_falha` (34.18), PR #105 |
| Crítico textual pré-placar | `zylos-evolucao::portao::critico` recusa candidatos que citam casos antes de rodar o placar caro (`crates/zylos-evolucao/src/portao.rs:151-179 (PR #105)`) |

### Itens da F36

### 36.1 — Seletor cego de candidatos (P0) — NOVO

**O quê.** Quando o portão da 34.18 avalia vários candidatos numa rodada, o avaliador não pode saber qual é qual: cada candidato recebe um ID anônimo derivado de SHA-256 do escopo (tarefa + rodada + superfície), o juiz roda os k casos contra o pool embaralhado e só depois o vencedor é revelado. A base (`harness` atual) fica deliberadamente fora do pool.

**Como.** Novo módulo `crates/zylos-evolucao/src/portao/seletor.rs` reusando `portao::Candidato`, `portao::Avaliador` e `portao::Placar`. Função pura `anonimizar(candidatos, semente) -> Vec<(IdAnonimo, Candidato)>` com semente = SHA-256 de `tarefa_id|rodada|superficie`. Integra em `portao::avaliar` quando `candidatos.len() > 1`. O `Avaliador` recebe só `IdAnonimo`; o mapeamento é reaberto depois de `decidir`. Reusa `zylos-evidence-ledger::LedgerEntry::compute_entry_hash` para a semente estável.

**Por quê.** O harness2 mostra que seleção cega elimina viés do juiz em relação ao proponente (`harness2/core/selection.py:71-111`, §5 "Pontos fortes": *Seleção cega com IDs estáveis*). Hoje o `Avaliador` do portão recebe o `Candidato` com `proponente` e `texto`, então um juiz por modelo pode favorecer o candidato que "parece" melhor escrito. Com IDs anônimos, o ganho medido no `decidir` passa a ser confiável. Sem anonimização, o laço de melhoria otimiza para o viés do juiz, não para a qualidade real.

**Aceite mensurável.** Teste unitário em `portao::seletor::testes`: (a) dois candidatos com textos diferentes produzem IDs anônimos diferentes e estáveis entre chamadas com a mesma semente; (b) rodar o seletor 100 vezes com a mesma semente devolve a mesma ordem; (c) a base nunca entra no pool. Teste de integração com mock de `Avaliador`: um avaliador simulado que sempre prefere textos idênticos à base aceita a cópia com ruído em ≥ 80% das vezes no modo aberto, e em ≤ 20% no modo cego (viés eliminado deterministicamente via mock, sem flakiness estocástica).

### 36.2 — Fail-open do juiz no portão (P0) — DOBRA em 34.18 / 32.3

**O quê.** O trait `portao::Avaliador::rodar` passa a devolver `Result<Option<Rodagem>, AvaliadorIndisponivel>` em vez de `Result<Rodagem, String>`. Quando o avaliador falha (timeout, modelo fora, sandbox quebrado), o caso devolve `None` e é **excluído** do denominador do placar em vez de contar como falha. Um laço onde mais de 50% dos casos falham no avaliador é marcado `Indecisivo` e não conta para `paciencia`.

**Como.** Muda `portao::Rodagem` para `Option<Rodagem>` e `placar` para pular casos com `None`. Novo enum variante `Decisao::Indecisivo { razao: String, casos_afetados: usize }` retornado quando `passou.len() < casos.len() * 0.5`. Reusa `zylos-agente::cerebro::Repeticao` e `passageiro()` para classificar erros do modelo como indisponibilidade. Isso altera o protocolo de avaliação do portão, sendo ortogonal à existência do `JuizModelo` no crate `zylos-independent-verifier`.

**Por quê.** O harness2 trata falha de juiz como `None`, nunca zero (`harness2/core/judge.py:15-19`, §4 "Fail-open do juiz") — isso evita que um sandbox quebrado ou modelo fora do ar apareça como "regressão" e faça o portão recusar uma boa proposta. Hoje o portão conta erro do avaliador como falha do candidato (`Result<Rodagem, String>` em `crates/zylos-evolucao/src/portao.rs:86-91 (PR #105)`), gerando falsos `motivo: "regrediu N casos"`. Se infraestrutura quebrada conta como regressão, o laço descarta melhorias reais.

**Aceite mensurável.** Teste em `portao::testes::fail_open`: (a) um `Avaliador` que sempre falha com `AvaliadorIndisponivel` produz laço `Indecisivo`, não `Recusado`; (b) um `Avaliador` que falha em 1 de 10 casos exclui esse caso do denominador — se os 9 restantes passam, o laço é `Aceito`; (c) um `Avaliador` que devolve `Some(Rodagem { passou: false })` de verdade continua contando como falha. Acrescenta ao aceite da 34.18: "falha de infraestrutura nunca é confundida com regressão do candidato".

### 36.3 — Tripwires de isolamento de gabarito e avaliador só pelo sandbox (P0) — NOVO (a limpeza de ambiente reusa o `zylos-sandbox`)

**O quê.** Antes de qualquer rollout de candidato, o sistema aplica duas barreiras: (1) um tripwire estrutural que escaneia o texto proposto buscando marcadores de veredito/rubrica do `heldout` (ex.: `"pass_rate"`, `"test_pass_rate"`, padrões de saída do avaliador) e recusa a proposta se encontrar; (2) a garantia de que o código proposto pelo laço de melhoria só roda pelo executor do `zylos-sandbox`, que já limpa o ambiente (chaves de API e credenciais não chegam ao processo).

**Como.** Novo módulo `crates/zylos-evolucao/src/portao/isolamento.rs` (arquivo novo). Função `tripwire_gabarito(texto: &str, marcadores: &[&str]) -> Result<(), String>` chamada dentro de `portao::critico` antes do placar. Para o ambiente, não criar lista nova de chaves: o zylos já roda código com ambiente limpo no `zylos-sandbox` (`crates/zylos-sandbox/src/executor_nativo.rs:440`, `env_clear` e só o mínimo de volta). O item exige que toda implementação de `portao::Avaliador` que execute código do candidato passe por esse executor, e o teste prova isso.

**Por quê.** O harness2 bloqueia ativamente que o proponente veja as rubricas do juiz (`assert_no_grader_verdicts`, `harness2/core/context.py:419-427`) e limpa variáveis de ambiente de chaves antes de rodar o subprocesso (`scrub_env`, `harness2/config.py:193-247`). Hoje o `critico` do zylos só busca marcas literais de ID de caso (`crates/zylos-evolucao/src/portao.rs:151-179 (PR #105)`), mas não impede que o modelo infira o gabarito por padrão de rubrica, nem protege chaves herdadas pelo executor. Sem isso, o laço de melhoria pode vazar o `heldout` ou exfiltrar chaves de API através de edições alucinadas ou maliciosas no harness.

**Aceite mensurável.** Teste em `isolamento::testes`: (a) um candidato cujo texto contém `"pass_rate: 0.9"` ou `"test_pass_rate"` é recusado pelo tripwire antes de chegar ao placar; (b) um candidato limpo passa no tripwire; (c) após `limpar_ambiente()`, variáveis como `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` e `ZYLOS_AUTH_SECRET` não estão presentes no mapa resultante, enquanto variáveis neutras (`PATH`, `HOME`) permanecem; (d) o `critico` integrado recusa propostas que embutem marcadores de veredito.

### 36.4 — Refletor de adoção com lição estruturada (P1) — NOVO

**O quê.** Após o portão aceitar uma mudança (`Decisao::Aceito`), roda um passo extra que compara a execução do caso `heldout` antes e depois, e grava em `wiki/experiencia/<dominio>.md` uma lição no formato `cue / lesson / evidence / confidence`, com um veredito por componente editado (`helped | hurt | no observed effect | confounded`). O `pesquisador` e o próximo `propor` leem essa wiki antes de propor.

**Como.** Novo `crates/zylos-evolucao/src/refletor.rs` (arquivo novo) com `Refletor::refletir(aceito: &Candidato, base: &Placar, novo: &Placar, casos: &[CasoAval]) -> Licao`. Integra em `portao::Laco::registrar` quando a decisão é `Aceito`. Grava via `Conhecimento::gravar` usando o caminho `wiki/experiencia/<dominio>.md` — aproveitando a camada `wiki` que já existe e é validada corretamente pela função `validar` (`crates/zylos-evolucao/src/conhecimento.rs:519-523 (PR #105)`), sem alterar a constante `CAMADAS` (`crates/zylos-evolucao/src/conhecimento.rs:31 (PR #105)`). Reusa `zylos-evolucao::pesquisador::envolver_externo` para o prompt do modelo-refletor e o `revisor` para a chamada única ao cérebro. O executor não lê essa camada (só o proponente), preservando o refinamento §4.12 dos artigos.

**Por quê.** O harness2 mostra que a biblioteca por domínio com lição estruturada é o que torna a melhoria **transferível** entre tarefas (`harness2/core/library.py:106-181`, §5 "Per-domain experience library"). Hoje o `portao` aceita a mudança e pronto — a próxima rodada começa do zero. Com `EXPERIENCE.md` o proponente evita reeditar o que já se provou `hurt` e replica o que foi `helped` em domínios vizinhos.

**Aceite mensurável.** Execução de 5 laços seguidos no mesmo domínio: (a) a partir do 3º laço, o proponente não reproposta edições marcadas `hurt` nos anteriores (auditoria `wiki/skill-impact.md` mostra 0 reincidências); (b) uma lição com `confidence < 0.3` é descartada silenciosamente (espelho do `harness2/core/library.py:43-47`). Teste unitário: `refletor::testes` confere que vereditos por componente somam exatamente o número de casos avaliados e que `confounded` só aparece quando base e novo erram os mesmos casos.

### 36.5 — Teto de custo por laço (P1) — DOBRA em 33.8

**O quê.** Além do teto diário de US$ 0,30, cada laço de melhoria (34.18) recebe um sub-teto em USD (ex.: US$ 0,05). Se o laço estourar o sub-teto, ele para com `Decisao::Recusado { motivo: "laço esgotou sub-teto" }` e o gasto confirmado volta para o orçamento diário.

**Como.** Novo struct wrapper `OrcamentoLaco` em `crates/zylos-evolucao/src/orcamento.rs` que consome uma `Reserva` única do `OrcamentoDiario` no início do laço e gerencia o sub-teto internamente, sem poluir o `EstadoDia` global (`crates/zylos-evolucao/src/orcamento.rs:24-35 (PR #105)`). O `portao::Laco` carrega um `orcamento_laco: Option<OrcamentoLaco>`; cada `placar` chama `confirmar_parcial` com o `tokens * tarifa` acumulado. Reusa `Tarifa` do `revisor`.

**Por quê.** O harness2 soma preço em USD com 6 casas por rollout (`harness2/core/ledger.py:76`) e tem `ChannelSpec.timeout=3600` (`harness2/core/spec.py:44`) — custos fora de controle por laço são a principal causa de "a evolução gastou o dia numa skill só". Hoje o teto é diário: um laço mal-configurado pode consumir US$ 0,28 e deixar os outros componentes sem saldo.

**Aceite mensurável.** Teste em `orcamento::testes::laco`: laço com sub-teto US$ 0,05 rodando candidatos de US$ 0,02 cada — o 3º candidato é recusado com `OrcamentoEsgotado` específico de laço, o diário continua com US$ 0,25 disponível. Acrescenta ao aceite da 33.8: "o gasto de um laço nunca passa do sub-teto configurado, mesmo que o diário tenha sobra".

### 36.6 — Assert de identidade contábil do laço (P1) — NOVO

**O quê.** Ao final de cada laço da 34.18, o sistema confere que foram produzidos exatamente os candidatos e composições esperados (ex.: `k` candidatos + 1 composição agregada ou `k` composições sequenciais), sem labels duplicados e com o fingerprint do `heldout` estável. Se algo faltar, o laço é marcado `incompleto` e não conta para a `paciencia`.

**Como.** Novo método `Laco::assert_identidade(esperado: &EsperadoLaco) -> Result<()>` em `portao.rs`. `EsperadoLaco { candidatos: u32, composicoes: u32, heldout_hash: String }`. Integra após `portao::avaliar` e antes de `registrar`. O hash do `heldout` é calculado aplicando `Sha256` diretamente sobre o JSON canônico dos casos, sem passar pela função `zylos-regressao::mascarar` (que substitui `\d+` por `<n>` e colidiria casos distintos que diferem apenas por números, conforme `crates/zylos-regressao/src/lib.rs:37-63 (PR #109)`).

**Por quê.** O harness2 usa `Ledger.assert_identity()` para garantir R=4k, P=3k e labels únicos (`harness2/core/ledger.py:89-113`) — sem isso, um bug que pule um candidato passa despercebido e o `ganho` medido fica inflado. Hoje o portão não verifica se todos os candidatos programados foram de fato avaliados.

**Aceite mensurável.** Teste em `portao::testes::identidade`: (a) laço que roda só 2 de 3 candidatos programados falha em `assert_identidade` e não decrementa `sem_ganho`; (b) laço com label duplicado (`c1` duas vezes) falha; (c) mudança em um caso do `heldout` entre rodadas é detectada pelo hash e recusa o laço.

### 36.7 — Superfície editável declarativa (P2) — DOBRA em 34.18

**O quê.** Substituir o enum fixo `portao::Superficie` por um `SurfaceSpec` declarativo em TOML (`~/.zylos/evolucao/superficie.toml`) que lista, por tipo de bot/substrato, quais componentes são editáveis, o cap de cada um, e a ordem de composição. Cada componente carrega um validador (schema/frontmatter/teto de chars) executado antes do rollout.

**Como.** Estende `crates/zylos-evolucao/src/portao.rs` (arquivo existente): novo struct `SurfaceSpec { componentes: Vec<ComponenteSpec> }` com `ComponenteSpec { id, caminho, cap_chars, schema_frontmatter, validador: fn(&str) -> Result<()> }`. O `Candidato::superficie` passa a ser `String` (id do componente no spec). Validação em `portao::avaliar` antes de `placar`. Reusa `zylos-pensar::bots::ConfigAgente::carregar` para ler `ALMA.md`/`SKILL.md` e `zylos-skills::contract::SkillContract::validate` para o schema. Arquivo novo: `~/.zylos/evolucao/superficie.toml` (não em código).

**Por quê.** O harness2 parametriza 8 componentes por substrate (`harness2/core/tree.py:40-60`) e valida cap de 24.000 chars em always-on (`harness2/substrate/opencode.py:50`) — sem isso o proponente estoura o prompt do executor silenciosamente. O portão do zylos já possui `Regras::teto_tokens` e `Regras::teto_de_edicoes` (`crates/zylos-evolucao/src/portao.rs:109-111 (PR #105)`) que limitam o candidato globalmente, mas falta o limite por *componente específico* e a validação de schema via TOML. Uma proposta que edite `ALMA.md` com 30.000 chars passa no teto global e quebra o bot seguinte.

**Aceite mensurável.** Teste em `portao::testes`: (a) um `Candidato` que ultrapassa o `cap_chars` do componente é recusado em `critico` antes de rodar o avaliador; (b) uma skill proposta sem `name:` no frontmatter é recusada; (c) um componente novo adicionado no TOML (ex.: `gatilhos.toml`) passa a ser editável sem recompilar. Acrescenta ao aceite da 34.18: "nenhuma proposta que estoure o cap do componente entra no placar".

### 36.8 — Modos paralelo e sequencial do portão (P2) — DOBRA em 34.18

**O quê.** O laço da 34.18 passa a aceitar um `modo: agg | seq` por tarefa. `agg` gera `k` candidatos iid contra a base compartilhada e compõe um único agregado; `seq` faz `k` rodadas aninhadas onde a composição `c_t` vira base da próxima. Ambos compartilham o mesmo orçamento do 36.5.

**Como.** Novo enum `ModoLaco { Agg, Seq }` em `portao.rs`. `Laco::rodar(modo)` despacha para `rodar_agg` (paralelo em `tokio::spawn` com `Semaphore`) ou `rodar_seq` (loop com `history` acumulado). Reusa `OrcamentoLaco` (36.5) para o orçamento comum e `portao::seletor` (36.1) em ambos.

**Por quê.** O harness2 mostra que os dois modos têm perfis diferentes — `agg` é mais barato em tempo e melhor quando o sinal é forte; `seq` é mais estável quando o espaço é rugoso (`harness2/core/recursion.py:354-577`, §2.7). Hoje o portão só tem uma estratégia; tarefas difíceis travam na `paciencia=3`.

**Aceite mensurável.** Benchmark em `docs/benchmarks/zylos-evolucao`: num conjunto de 20 skills propostas, `seq` resolve ≥ 5 que `agg` recusa por ruído; `agg` termina ≥ 40% mais rápido nos 15 que ambos resolvem. Acrescenta ao aceite da 34.18: "o modo é escolhido por domínio e o orçamento total é idêntico entre modos".

### 36.9 — Retomada do laço de melhoria (P2) — DOBRA em 34.18

**O quê.** O estado do laço (rodada atual, placar da base, placar do último candidato, conjunto `recusados`, `heldout_hash`) é gravado em `~/.zylos/evolucao/laco/<id>.json` após cada rodada. Se o gateway cair no meio, o próximo ciclo retoma exatamente de onde parou, com a mesma semente de IDs anônimos (36.1).

**Como.** Novo `portao::Checkpoint` serializado via `zylos-evolucao::arquivo::gravar_json` (atômico, já existe em `crates/zylos-evolucao/src/arquivo.rs:22-30 (PR #105)`). `Laco::salvar(caminho)` e `Laco::retomar(caminho) -> Option<Laco>`. Integra no `agendador` da F33 (curador ocioso, 33.3) para retomar laços pausados. Cria um serializador específico para o struct `Laco` (`crates/zylos-evolucao/src/portao.rs:364-370 (PR #105)`), pois o `Banco` do `zylos-agente::duravel` salva apenas `Execucao` (`crates/zylos-agente/src/duravel.rs:139`), não o estado interno do portão.

**Por quê.** O harness2 tem resume por summary atômico com flock (`harness2/core/schedule.py:306-358`). Hoje, se o gateway cair na rodada 4 de 10 do portão, as 3 rodadas já feitas são perdidas e o `sem_ganho` reseta — gastando novamente os tokens já consumidos.

**Aceite mensurável.** Teste em `portao::testes::retomada`: (a) laço interrompido com `Ctrl+C` simulado na rodada 4 retoma na rodada 4 com o mesmo `recusados` e placar; (b) mudar um caso do `heldout` entre gravação e retomada invalida o checkpoint (hash diverge) e recomeça do zero; (c) `zylos-cli evolucao lacos` lista laços pausados e `--retomar <id>` continua.

### Achados da revisão não aplicados e por quê

Todos os achados ALTO e MÉDIO do revisor (`revisao-opus.md`) foram aplicados ou integrados nesta versão. Nenhum achado sustentado nos anexos foi descartado.

## 8. Em linguagem simples

- **36.1** — Quando o sistema testa várias ideias ao mesmo tempo, ele esconde de si mesmo qual é qual antes de escolher a vencedora, para não se favorecer.
- **36.2** — Se o juiz do teste quebrar no meio da rodada, o sistema não trata isso como erro da ideia; trata como "não deu para julgar" e ignora esse caso na nota final, suspendendo a rodada se muitos casos quebrarem.
- **36.3** — O sistema ganha duas travas de segurança: uma que impede que a ideia proposta contenha pistas do gabarito de teste, e outra que esconde senhas e chaves de API do programa antes de rodar o código sugerido.
- **36.4** — Depois de aceitar uma mudança, o sistema anota num caderno por domínio o que ajudou, o que atrapalhou e o que não deu para saber, e consulta esse caderno antes de tentar de novo.
- **36.5** — Cada rodada de aprendizado ganha seu próprio teto de gastos, separado do teto do dia, para um laço ambicioso não engolir o dinheiro das outras tarefas.
- **36.6** — No fim de cada rodada o sistema confere se todos os testes que deviam rodar de fato rodaram e se nada foi repetido, para o resultado não ficar maquiado.
- **36.7** — Cada parte que o sistema pode mexer sozinho ganha um limite claro de tamanho e formato, escrito num arquivo, para a ideia nova não estourar o espaço do robô.
- **36.8** — O laço de aprendizado passa a ter dois jeitos de rodar — um mais rápido para problemas fáceis e outro mais cuidadoso para problemas difíceis — escolhidos conforme o assunto.
- **36.9** — Se o computador cair no meio de uma rodada de aprendizado, o sistema continua de onde parou quando voltar, sem gastar de novo o que já tinha gasto.
---

_Processo: digest por arquivo (GLM-5.3-Flash), relatório e itens escritos por GPTAstra, verificação das âncoras e afirmações pelo espectro, revisão por Opus 5.5 e auditoria isolada por Fable 5.2 (via GhostCLI); correções conferidas no código do harness2 e do zylos. Itens marcados "PR #N" dependem de PR ainda aberto._
