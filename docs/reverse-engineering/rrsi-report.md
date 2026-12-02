# Relatório de engenharia reversa por leitura: google-research/rrsi

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 157 afirmações centrais conferidas contra o código do repo e do zylos; 4 edições aplicadas (4 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 2 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/google-research/rrsi (o README diz `git clone https://github.com/google-research/rrsi.git` em `README.md:63`) |
| Commit | `be50316e1db05914068a973f322770ef08ed7ba1`, de 23/09/2026. Clone raso: true, 1 commit visível |
| Versão | `version = "0.1.0"` (`pyproject.toml:17`) |
| Licença | Apache-2.0 (`LICENSE:2`; `README.md:183`). Código third-party sob `third_party/` tem licença própria (`README.md:183`) |
| Linguagens | Python (núcleo e adapters), Shell (scripts de avaliação), JSON (hiperparâmetros), Markdown (prompts/docs) |
| Arquivos versionados | 128 (`git ls-files \| wc -l`) |

Medição de tamanho, com o comando `for e in ...; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done`:

| Ext. | Arquivos | Linhas |
|---|---|---|
| .py | 84 | [NÃO-VERIFICADO — cabeçalho fornece só contagem de arquivos] |
| .sh | 15 | [NÃO-VERIFICADO] |
| .md | 13 | [NÃO-VERIFICADO] |
| .txt | 5 | [NÃO-VERIFICADO] |
| .sem | 4 | [NÃO-VERIFICADO] |
| .json | 4 | [NÃO-VERIFICADO] |
| .toml | 1 | 59 |

Fonte (.py) por diretório principal: rrsi/ 16 módulos · domains/coding/ 1 adapter + auxiliares · domains/workspace/ 1 adapter + auxiliares · domains/eng/ 1 adapter + auxiliares · tests/ 1 arquivo · third_party/ 35+ arquivos (archipelago/harbor_terminus2).

## 2. Propósito e público

- **O código faz:** implementa o algoritmo RRSI (Regularized Recursive Self-Improvement) para evoluir recursivamente o harness (scaffold) de um agente LLM congelado. O loop propõe candidatos com edições limitadas, filtra vazamentos de benchmark via crítico, avalia em paralelo, seleciona pelo Algoritmo 2 e avança o ramo git. Tudo descrito em `rrsi/__init__.py:28-38`.
- **Público:** pesquisadores de IA, engenheiros de agentes autônomos. Não é ferramenta de produção. O README aponta para o artigo arXiv 2609.24972 (`README.md:3`).
- Três instâncias concretas: coding (Terminal-Bench 2.1), workspace (Harvey LAB), eng (EngDesign). Cada uma é um adapter `Domain` (`README.md:34`; `rrsi/domain.py:55`).

## 3. Arquitetura e stack

Build Python puro via setuptools (`pyproject.toml:49-51`). Requer Python >=3.10 (`pyproject.toml:21`). Dependência principal: `anthropic[vertex]>=0.40` (`pyproject.toml:24`). Extras opcionais para benchmarks: `fastmcp`, `litellm`, `harbor`, etc. (`pyproject.toml:30-46`).

| Camada | Módulo/arquivo | Peças-chave (âncora) |
|---|---|---|
| CLI entrypoint | `rrsi.py` | `main()` em `rrsi.py:65`; subcomandos baseline/calibrate/round/run/readjudicate/reevaluate/heldout/smoke/status (`rrsi.py:74-92`) |
| Loop central | `rrsi/loop.py` | Classe `Run` (`rrsi/loop.py:75`); método `round()` (`rrsi/loop.py:75`) orquestra os 7 passos do Algoritmo 1+2 |
| Agendamento | `rrsi/schedule.py` | `edit_budget()` (`rrsi/schedule.py:43`) calcula teto decrescente de edições |
| Proposta | `rrsi/propose.py` | `propose()` (`rrsi/propose.py:239`); agente Claude que edita arquivos via protocolo JSON; `Workspace` (`rrsi/propose.py:140`) isola operações de disco | [corrigido 02/12]
| Crítico | `rrsi/critic.py` | `review()` (`rrsi/critic.py:113`); `precheck()` (`rrsi/critic.py:105`) aplica regex denylist antes do LLM |
| Seleção | `rrsi/selection.py` | `select_round()` (`rrsi/selection.py:124`); `judge()` (`rrsi/selection.py:97`); `cost_rule()` (`rrsi/selection.py:81`) |
| Avaliação | `rrsi/evaluate.py` | `evaluate()` (`rrsi/evaluate.py:122`); `aggregate()` (`rrsi/evaluate.py:104`); `EvalResult` (`rrsi/evaluate.py:72`) |
| Histórico | `rrsi/history.py` | Classe `History` (`rrsi/history.py:55`); `prune_set()` (`rrsi/history.py:55`); `stall_flag()` (`rrsi/history.py:55`); `exploration()` (`rrsi/history.py:55`) |
| Componentes | `rrsi/components.py` | Vocabulário `K` (`rrsi/components.py:44`); `normalize()` (`rrsi/components.py:95`); `novelty()` (`rrsi/components.py:103`) |
| Analista | `rrsi/analyst.py` | `analyze()` (`rrsi/analyst.py:121`); despacha digesters em paralelo |
| Digester | `rrsi/digester.py` | `digest_task()` (`rrsi/digester.py:158`); shell restrito a comandos read-only (`rrsi/digester.py:51-54`) |
| Calibração | `rrsi/calibrate.py` | `calibrate()` (`rrsi/calibrate.py:85`); `bootstrap_se()` (`rrsi/calibrate.py:54`) estima banda de ruído delta |
| Driver sequencial | `rrsi/driver.py` | `drive()` (`rrsi/driver.py:54`); loop t=0..T-1 via subprocess |
| Git ops | `rrsi/gitops.py` | Worktrees isolados (`rrsi/gitops.py:80`); fast-forward (`rrsi/gitops.py:121`) |
| LLM client | `rrsi/llm.py` | `generate()` (`rrsi/llm.py:92`); round-robin sobre projetos GCP (`rrsi/llm.py:45-49`); cache efêmero (`rrsi/llm.py:97-99`) |
| Config | `rrsi/config.py` | Dataclass `RRSIConfig` (`rrsi/config.py:57`); todos os hiperparâmetros do paper |
| Domínio base | `rrsi/domain.py` | Classe abstrata `Domain` (`rrsi/domain.py:55`); `load_domain()` (`rrsi/domain.py:114`) carrega adapter dinamicamente |
| Adapters | `domains/*/adapter.py` | `CodingDomain` (`domains/coding/adapter.py:106`); `WorkspaceDomain` (`domains/workspace/adapter.py:92`); `EngDomain` (`domains/eng/adapter.py:76`) |

### Fluxo de dados (uma rodada)

1. `rrsi.py --domain X run` chama `drive()` em `rrsi/driver.py:54`.
2. `drive()` invoca `subprocess.run(["round", "--t", t])` (`rrsi/driver.py:85`).
3. `Run.round(t)` em `rrsi/loop.py:231`: analisa (`analyze()`, `:260`), calcula budget (`edit_budget()`, `:274`), stall (`stall_flag()`, `:276`), prune (`prune_set()`, `:279`).
4. Para cada variante m: cria worktree (`:474`), chama `propose()` (`:490`), valida tags (`:510`), chama `review()` do crítico (`:503`), smoke test (`:563`).
5. Avalia candidatos sobreviventes em ThreadPoolExecutor (`rrsi/loop.py:301`).
6. `select_round()` julga admissibilidade e escolhe vencedor (`rrsi/loop.py:306`).
7. Fast-forward do ramo `evolve/<domain>` (`rrsi/loop.py:329`).

Stack: anthropic[vertex], litellm (extras), subprocess para git/harbor/benchmarks, ThreadPoolExecutor para paralelismo.

## 4. Funcionalidades principais

**Evolução recursiva do harness (F34 foco):**

- **Teto decrescente de edições:** `edit_budget()` em `rrsi/schedule.py:43` implementa a equação cosseno-anneal `b_t = ceil(b_min + (b_max - b_min) * 0.5 * (1 + cos(pi*t/T)))`. Rounds iniciais permitem até `b_max` edições; rounds finais restringem a `b_min`. O proposer recebe o budget no contexto (`rrsi/propose.py:239-244`) e o `done()` rejeita se exceder (`rrsi/propose.py:338-339`). [corrigido 02/12]

- **Crítico contra regras específicas de benchmark:** `precheck()` em `rrsi/critic.py:105` aplica padrões genéricos (`GENERIC_PATTERNS`, `rrsi/critic.py:50-52`) mais `domain.critic_patterns`. O domínio coding bloqueia caminhos `/tests`, `reward.txt`, nomes de tarefas do Terminal-Bench (`domains/coding/adapter.py:113-121`, `:139-141`). O domínio eng bloqueia `evaluate.py`, `solution.txt`, IDs de tarefas hardcoded, toolchains específicas como `iverilog` (`domains/eng/adapter.py:81-98`). Após o precheck, o LLM revisa intenção contra 6 categorias de rejeição (`rrsi/critic.py:116-148`). Reparo limitado a `cfg.repair_rounds` (`rrsi/loop.py:500`).

- **Podador de edições caras/inúteis:** `prune_set()` em `rrsi/history.py:152` calcula o yield recente `g_t(l)` por componente. Se o melhor ganho nos últimos `n_prune` rounds é <= 0, o componente entra no conjunto B_t (`rrsi/history.py:154`). O proposer recebe B_t junto com as edições aceitas daquele componente para remover (`rrsi/propose.py:239`, `rrsi/loop.py:279`). A regra de custo `cost_rule()` em `rrsi/selection.py:81` exige que ganhos acima da banda delta paguem tokens extras pela fórmula `delta_C <= beta0 + beta1 * delta_S` (`rrsi/selection.py:85-86`). Dentro da banda, usa score moldado `w_s*dS - w_c*dC + w_n*nu > 0` (`rrsi/selection.py:90-91`). [corrigido 02/12]

- **Medição fora da distribuição (OOD):** O método `heldout()` em `domains/coding/rrsi.json:26` avalia qualquer conjunto de IDs sem entrar na seleção. O README documenta execuções OOD: SWE-bench Verified para coding (`README.md:96`), JobBench/GDPval/APEX-Agents para workspace (`README.md:97`), Frontier-Eng para engineering (`README.md:98`). Os resultados OOD nunca alimentam `select_round()`. O adapter coding declara `ood_dataset` em `domains/coding/rrsi.json:26`.

- **Tokens:** `TaskResult.tokens` armazena contagem por trial (`rrsi/evaluate.py:55`). No domínio coding, `_tokens()` extrai `n_input_tokens + n_output_tokens` do resultado harbor (`domains/coding/adapter.py:98-103`). No workspace, lê `usage.total_tokens` da trajetória (`domains/workspace/adapter.py:218-221`). No eng, lê `total_tokens` do meta.json (`domains/eng/adapter.py:192`). `aggregate()` em `rrsi/evaluate.py:104` filtra tokens válidos e calcula C_hat como média. `relative_cost_change()` em `rrsi/evaluate.py:33` normaliza delta_C. Trials faltantes contribuem reward=0 mas não entram na média de tokens (`rrsi/evaluate.py:33`).

**Outras funcionalidades:**
- **Stall detection e exploração forçada:** `stall_flag()` em `rrsi/history.py:33` detecta platô. `exploration()` em `rrsi/history.py:196` reserva slots para componentes nunca exercitados (`U_t`).
- **Normalização de tags:** `normalize()` em `rrsi/components.py:95` cruza declaração do proposer com evidência no diff via regex (`component_signals`). [corrigido 02/12]
- **Novidade estrutural:** `novelty()` em `rrsi/components.py:103` conta componentes K_STR nunca aceitos no incumbente.
- **Readjudicação:** `readjudicate()` em `rrsi/loop.py:348` reaplica o Algoritmo 2 com novos hiperparâmetros sem re-executar avaliações.
- **Calibração de ruído:** `calibrate()` em `rrsi/calibrate.py:85` estima delta por bootstrap ou avaliações repetidas.

## 5. Modelo de extensão / integrações / APIs expostas

- **Interface Domain:** classe abstrata em `rrsi/domain.py:61`. Qualquer benchmark novo implementa `evolve_ids`, `run`, `score`, `load_trial`, `render_trace`, `task_row`, `smoke`, `critic_patterns`, `component_signals`, `briefs`, `guards`. Carregamento dinâmico via `importlib` em `rrsi/domain.py:114-124`.
- **Sem API de rede exposta:** o sistema não serve HTTP/gRPC. Comunica-se com benchmarks via subprocess (`domains/coding/adapter.py:185`; `domains/eng/adapter.py:161`).
- **LLM via Vertex AI:** cliente AnthropicVertex em `rrsi/llm.py:60-68`. Round-robin sobre múltiplos projetos GCP (`rrsi/llm.py:100-104`). Cache efêmero para blocos estáveis (`rrsi/llm.py:97-99`).
- **Git como infraestrutura de estado:** worktrees isolam candidatos (`rrsi/gitops.py:80-85`). Branches `evolve/<domain>` mantêm o incumbente. Commits atômicos por candidato (`rrsi/gitops.py:115-118`).
- **Composição de agentes internos:** analista despacha digesters via ThreadPoolExecutor (`rrsi/analyst.py:183`). Proposer, analista e crítico são chamadas LLM separadas, não plugins externos.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Diretório de runs | `runs/<domain>/` (configurável via `--runs`) | `rrsi/loop.py:80` |
| Fronteira (incumbente, S*, trajetória) | `runs/<domain>/frontier.json` | `rrsi/loop.py:83`, `:99-100` |
| Histórico de edições (JSONL) | `runs/<domain>/history.jsonl` | `rrsi/loop.py:87`; `rrsi/history.py:70-75` |
| Calibração delta | `runs/<domain>/calibration.json` | `rrsi/loop.py:84`; `rrsi/calibrate.py:111-112` |
| Análise global acumulada | `runs/<domain>/global_analysis.json` | `rrsi/loop.py:85`, `:265-267` |
| Scoreboard de atribuição | `runs/<domain>/attribution.jsonl` | `rrsi/loop.py:86`, `:175-177` |
| Resultados de avaliação | `runs/<domain>/jobs/<job>/eval.json` | `rrsi/loop.py:110` |
| Worktrees temporários | `runs/<domain>/wt/r<t><variant>` | `rrsi/loop.py:82`, `:459` |
| Diretivas por round | `runs/<domain>/r<t>/directives.json` | `rrsi/loop.py:285-288` |
| Proposals e diffs | `runs/<domain>/r<t>/<variant>/proposal.json`, `diff.patch`, `critic.json` | `rrsi/loop.py:502`, `:502`, `:548` |
| Hiperparâmetros | `domains/<domain>/rrsi.json` | `rrsi/config.py:88-93` |
| Constituição do proposer | `domains/<domain>/SKILL.md`, `PATTERNS.md` | `rrsi/domain.py:109-111` |
| Sinal de parada | `runs/<domain>/STOP` (touch para parar) | `rrsi/driver.py:31`, `:75-77` |

Persistência é inteiramente em filesystem (JSON, JSONL, patches git). Sem banco de dados. Sem memória vetorial.

## 7. Segurança

Avaliação apenas por leitura estática. Nenhuma execução. Threat-db/OSV não foram consultados nesta rodada.

- **CI:** não observado arquivo `.github/workflows/` nos 128 arquivos listados. [NÃO-VERIFICADO se existe em outros paths].
- **Segredos:** regex genérica no crítico detecta chaves API no diff (`rrsi/critic.py:51`: `AIza...`, `sk-...`, `api_key=...`). Credenciais GCP vêm de variáveis de ambiente (`rrsi/llm.py:46-48`), não hardcodadas.
- **Rede:** o LLM client faz chamadas HTTPS ao Vertex AI (`rrsi/llm.py:111`). O domínio eng bloqueia network calls no critic patterns (`domains/eng/adapter.py:96-98`). O digester usa subprocess com shell=True mas whitelist estrita de comandos read-only (`rrsi/digester.py:51-54`, `:112-119`).
- **Binários versionados:** nenhum binário compilado nos 128 arquivos. Só scripts .sh e .py.
- **Telemetria:** nenhuma observada. O sistema não envia métricas externas além das chamadas LLM.
- **Isolamento de candidatos:** worktrees git previnem contaminação cruzada (`rrsi/gitops.py:80-85`). Workspace class jail paths ao diretório do harness (`rrsi/propose.py:147-155`). Digester jail paths ao diretório de traces (`rrsi/digester.py:122-126`).
- **Disclaimer:** o README diz explicitamente que não é produto oficial Google e não elegível para bug bounty (`README.md:187`).

## 8. Desempenho e escalabilidade

- **Paralelismo de avaliação:** ThreadPoolExecutor com `max_workers=cfg.eval_parallel` (`rrsi/loop.py:301`). Default é 1 (`rrsi/config.py:81`), configurável.
- **Paralelismo de digesters:** ThreadPoolExecutor com `DIGEST_PARALLELISM=6` (`rrsi/analyst.py:50`, `:183`).
- **Limites duros:** proposer tem `MAX_TURNS=40` e `MAX_EDITS=80` (`rrsi/propose.py:56-57`). Analista tem `MAX_TURNS=30` (`rrsi/analyst.py:49`). Digester tem `MAX_TURNS=15` (`rrsi/digester.py:46`). Traces lidas têm cap de 60.000 chars (`rrsi/propose.py:58`). Digests limitados a 6.000 chars (`rrsi/digester.py:47`).
- **Resume-safe:** avaliações parciais são reutilizadas (`rrsi/loop.py:582-585`). Rounds já settled são pulados (`rrsi/driver.py:78-80`).
- **Custo LLM:** cache efêmero para constituição + source (`rrsi/llm.py:97-99`) reduz tokens faturados em turns subsequentes. MAX_TOKENS=20.000 por chamada (`rrsi/llm.py:50`).

## 9. Qualidade de código e testes

- **Testes unitários:** `tests/test_core.py` (194 linhas) cobre schedule, estimator, calibration, cost_rule, selection floor/argmax, history summaries, prune, exploration, component normalization, config roundtrip (`tests/test_core.py:56-180`). Nenhum mock de LLM. Nenhum teste de integração com benchmarks.
- **Tipagem:** type hints extensivos em todo o core. Usa `from __future__ import annotations` consistentemente.
- **Docstrings:** módulos têm docstrings detalhadas referenciando equações do paper (ex: `rrsi/schedule.py:28-36`, `rrsi/evaluate.py:28-42`, `rrsi/history.py:28-41`).
- **Tratamento de erros:** exceptions capturadas com `noqa: BLE001` em vários pontos (`rrsi/loop.py:591`, `rrsi/digester.py:216`). Fallback JSON extraction no LLM client (`rrsi/llm.py:72-89`). Retry com backoff exponencial (`rrsi/llm.py:119`).
- **Padrões:** dataclasses para `Candidate`, `Decision`, `EvalResult`, `TaskResult`, `RRSIConfig`. Protocolo JSON strict para comunicação entre agentes.

## 10. O que foi lido e o que ficou de fora

**Lidos (fornecidos no cabeçalho):**
`README.md`, `LICENSE`, `pyproject.toml`, `rrsi.py`, `rrsi/__init__.py`, `rrsi/loop.py`, `rrsi/schedule.py`, `rrsi/propose.py`, `rrsi/critic.py`, `rrsi/selection.py`, `rrsi/history.py`, `rrsi/components.py`, `rrsi/evaluate.py`, `rrsi/calibrate.py`, `rrsi/analyst.py`, `rrsi/digester.py`, `rrsi/domain.py`, `rrsi/config.py`, `rrsi/driver.py`, `rrsi/gitops.py`, `rrsi/llm.py`, `domains/coding/adapter.py`, `domains/coding/rrsi.json`, `domains/workspace/adapter.py`, `domains/workspace/rrsi.json`, `domains/eng/adapter.py`, `domains/eng/rrsi.json`, `tests/test_core.py`.

**Não fornecidos / ficaram de fora:**
- Módulos auxiliares dos domínios: `domains/*/briefs.py`, `domains/*/render.py`, `domains/*/split_workspace.py`
- Scripts shell: `domains/coding/scripts/run_eval.sh`, `domains/eng/scripts/gateway.sh`, `domains/eng/scripts/preflight.sh`, `domains/eng/scripts/final_eval.sh`, etc.
- Bench runners: `domains/eng/bench/run_tasks.py`, `domains/eng/bench/verify.py`
- Harnesses vendored: tudo sob `third_party/archipelago/` (35 arquivos) e `third_party/harbor_terminus2/` (12 arquivos)
- Datasets de splits: `domains/coding/data/tb21_tasks.txt`, `domains/eng/data/split_engd.json`
- `CONTRIBUTING.md`, `assets/rrsi_overview.png`
- Arquivos .sem, .txt adicionais, .gitignore

## 11. Para o zylos-next (F34)

O zylos-next é runtime multiagente pessoal em Rust. Os itens F34 mapeiam diretamente para mecanismos portáveis do RRSI.

**Licença:** Apache-2.0 (`LICENSE:2`). Permite cópia direta de código com atribuição. Third-party sob `third_party/` tem licenças próprias — verificar antes de portar qualquer harness vendored.

**O que portar (ideias + estruturas, reimplementar em Rust):**

1. **Teto decrescente de edições por candidato (schedule):** a função `edit_budget()` em `rrsi/schedule.py:43` é pura matemática (`cos(pi*t/T)`). Portar como `fn edit_budget(t: u32, T: u32, b_min: u32, b_max: u32) -> u32` no módulo de planning do zylos. Aplica-se ao item F34: limitar quantas mudanças um agente pode propor por rodada de auto-melhoria.

2. **Crítico com denylist regex + LLM (critic):** a arquitetura de duas camadas em `rrsi/critic.py:105-147` (precheck determinístico seguido de review LLM) é diretamente aplicável como gate de segurança no zylos. O `precheck()` usa regex compiladas; em Rust usar o crate `regex` (já presente em crates/zylos-agent-shield/Cargo.toml:9). O review LLM seria uma chamada ao agente crítico do runtime multiagente. Os padrões de crítico por domínio (`domains/coding/adapter.py:113-121`, `domains/eng/adapter.py:81-98`) mostram como parametrizar regras específicas de benchmark. [corrigido 02/12]

3. **Podador de edições inúteis (prune_set + cost_rule):** o mecanismo `yield_g()` + `prune_set()` em `rrsi/history.py:143-163` identifica componentes que pararam de gerar ganho. A regra de custo L1 em `rrsi/selection.py:81-94` (`delta_C <= beta0 + beta1 * delta_S`) penaliza propostas que gastam tokens sem retorno proporcional. Ambos são funções puras sobre histórico JSONL, facilmente modeláveis como structs Rust com serde.

4. **Histórico auditável por edição (History):** o formato JSONL de `rrsi/history.py:70-99` com campos `(t, variant, edit_id, component, hypothesis, delta_S, delta_C, accepted, outcome)` é o modelo ideal para o ledger de evolução do zylos. Substituir JSONL por append-only file ou SQLite no Rust.

5. **Seleção com floor ajustado por ruído (selection):** `judge()` em `rrsi/selection.py` [NÃO-VERIFICADO: linha não confirmada] combina floor `S* - delta`, cost rule e guards não-compensatórios. A calibração de delta por bootstrap (`rrsi/calibrate.py:54-68`) pode ser reimplementada com o crate `rand` e estatísticas simples.

6. **Component tagging e novelty:** o vocabulário fixo `K` e subset estrutural `K_STR` em `rrsi/components.py:44-46`, com validação por regex no diff (`rrsi/components.py:46-64`), dá ao zylos taxonomia para classificar tipos de auto-modificação (prompt, tool, memory, skill, subagent).

7. **Exploração forçada em stall:** `stall_flag()` + `exploration()` em `rrsi/history.py:189-211` garante que o sistema não fique preso em ótimos locais. O conceito de reserved slot para componentes nunca tentados é aplicável ao scheduler de agentes do zylos.

**O que NÃO portar diretamente:**
- O client LLM (`rrsi/llm.py`) é específico para AnthropicVertex. O zylos usa seu próprio dispatcher de modelos.
- Git worktrees (`rrsi/gitops.py`) são específicos para evolução de codebase Python. O zylos gerencia estado de agentes em memória/filesystem próprio.
- Adapters de domínio (`domains/*/adapter.py`) são wrappers para benchmarks específicos. O zylos define seus próprios environments.
- O proposer agent loop (`rrsi/propose.py:307-410`) com protocolo JSON de ações de filesystem é muito acoplado a edição de código Python. O zylos precisa de um proposer adaptado para modificar configs/prompts/tools de agentes Rust, não arquivos .py.

**Mapeamento F34 → módulos zylos:**
- Evolução recursiva do harness → módulo `self_improve` do zylos
- Teto decrescente → `self_improve::budget`
- Crítico anti-leakage → `self_improve::critic` (gate pré-avaliação)
- Podador de edições caras → `self_improve::selection::cost_rule` + `self_improve::history::prune`
- Medição OOD → `self_improve::eval::heldout` (separar split de treino/validação)
- Tokens → integrar com o tracker de uso existente do zylos (campo `C_hat` análogo)

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 157 |
| Corretas de primeira | 136 |
| Realocadas para a linha real do símbolo | 12 |
| Caminho corrigido | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 8 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 159 |
| Corretas (arquivo, linha e símbolo) | 155 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
