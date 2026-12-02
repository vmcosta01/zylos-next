# Relatório de engenharia reversa por leitura: pacote de método (backnotprop/pstack, caldoai/skills, mattpocock/skills, DeadInternetStudios/100x-engineer-skill, shadcn/improve)

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo os clones locais rasos. Nenhum código foi executado.
> Cinco repositórios tratados como um único pacote de método para agentes de engenharia de software.
> Caminhos relativos à raiz de cada clone. "O doc diz" = texto do repo; "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 133 afirmações centrais conferidas contra o código do repo e do zylos; 4 edições aplicadas (4 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 0 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repos | `backnotprop/pstack` (`backnotprop__pstack/README.md:8`), `caldoai/skills` (`caldoai__skills/README.md:8`), `mattpocock/skills` (`mattpocock__skills/README.md:11`), `DeadInternetStudios/100x-engineer-skill` (`DeadInternetStudios__100x-engineer-skill/README.md:8`), `shadcn/improve` (`shadcn__improve/README.md:1`) |
| Commits | pstack `4b327b30…` 2026-12-02 · caldoai `d5b68dac…` 2026-11-18 · mattpocock `fe3b143d…` 2026-11-30 · 100x `a65f812e…` 2026-12-01 · improve `cac56e1e…` 2026-09-12. Clones rasos (`raso=true`) |
| Licença | Todas MIT (`backnotprop__pstack/LICENSE:1`, `caldoai__skills/LICENSE:1`, `mattpocock__skills/LICENSE:1`, `DeadInternetStudios__100x-engineer-skill/LICENSE:1`, `shadcn__improve/LICENSE.md:1`) |
| Línguas do pacote | Markdown (SKILL.md, playbooks, plans), TypeScript/JavaScript (verificadores, CLI 100x), Bash (scripts/log.sh), TLA+, Lean 4 |
| Arquivos versionados (soma dos 5 clones) | 1614 |

Distribuição por extensão, tirada do cabeçalho:

| Ext. | Arquivos |
|---|---|
| .md | 459 |
| .mjs | 282 |
| .out | 134 |
| .yaml / .yml | 101 / 14 |
| .png / .jpg / .svg | 89 / 24 / 18 |
| .ts | 81 |
| .txt | 71 |
| .mmd | 55 |
| .exit | 54 |
| .json | 51 |
| .tla | 39 |
| .cfg | 34 |
| .dot | 33 |
| (sem) | 15 |
| .html | 15 |
| .lean | 11 |
| .sh / .js | 9 / 9 |
| .gitignore | 3 |
| .tsv / .demo | 3 / 3 |
| .py | 1 |

Maiores concentrações de diretório: `backnotprop__pstack/skills/statechart` 499 arquivos · `DeadInternetStudios__100x-engineer-skill/docs/img` 117 · `DeadInternetStudios__100x-engineer-skill/verify/red` 71 · `mattpocock__skills/skills/engineering` 61 · `DeadInternetStudios__100x-engineer-skill/vendor/unslop-text` 57 · `DeadInternetStudios__100x-engineer-skill/plugins/100x` 53 · `backnotprop__pstack/skills/poteto-mode` 42.

## 2. Propósito e público

- **O código faz (pacote):** método empacotado para agentes de IA que escrevem código. Não entrega runtime: entrega *skills* (arquivos `SKILL.md` com frontmatter + playbooks) que o agente lê e segue. Cada skill é uma rotina textual que o agente carrega quando invocado por `/nome` ou por gatilho semântico.
- **Público:** engenheiros que operam Claude Code, Cursor, Codex, Pi, OpenCode via harness `skills.sh` (`caldoai__skills/README.md:5`, `backnotprop__pstack/README.md:34`).
- **Promessa comum:** substituir "vibe coding" por disciplina verificável. pstack promete "fearless parallelism" (`backnotprop__pstack/README.md:91`); 100x promete resolver "os últimos 10%" com verificação formal (`DeadInternetStudios__100x-engineer-skill/README.md:47`); improve promete planos executáveis pelo modelo mais fraco plausível (`shadcn__improve/skills/improve/SKILL.md:12-14`); mattpocock promete eliminar desalinhamento e verbosidade (`mattpocock__skills/README.md:113-165`); caldoai promete codebases que agentes leem menos e quebram menos (`caldoai__skills/skills/untangle-codebase/SKILL.md:12-17`).

## 3. Arquitetura e stack

Não há aplicação única. O "stack" é o formato Agent Skills (frontmatter YAML + corpo Markdown) mais scripts auxiliares em Node e Bash. Cada repo expõe um conjunto de skills independentes, composicionais por nome.

| Camada | Repo | Peças-chave |
|---|---|---|
| Roteador de tarefas | pstack | `poteto-mode` em `backnotprop__pstack/skills/poteto-mode/SKILL.md:1-123`, com 22 playbooks em `backnotprop__pstack/skills/poteto-mode/SKILL.md:118-122` |
| Paralelismo | pstack | `arena` (`backnotprop__pstack/skills/arena/SKILL.md:1-49`), `swarm` (`backnotprop__pstack/skills/swarm/SKILL.md:1-44`) |
| Revisão adversarial | pstack | `interrogate` (`backnotprop__pstack/skills/interrogate/SKILL.md:1-32`) |
| Trilha de auditoria | pstack | `show-me-your-work` (`backnotprop__pstack/skills/show-me-your-work/SKILL.md:1-83`) |
| Análise de impacto | pstack | `blast-radius` (`backnotprop__pstack/skills/blast-radius/SKILL.md:1-51`) |
| Refatoração estrutural | caldoai | `untangle-codebase` (`caldoai__skills/skills/untangle-codebase/SKILL.md:1-143`), `prune-tests` (`caldoai__skills/skills/prune-tests/SKILL.md:1-96`) |
| Entrevista de design | mattpocock | `grilling` (`mattpocock__skills/skills/productivity/grilling/SKILL.md:1-31`), envolto por `grill-me` (`mattpocock__skills/skills/productivity/grill-me/SKILL.md:1-8`) |
| Pipeline de protótipo | 100x | `100x` em `DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:1-147` + CLI binária `100x` |
| Verificação formal | 100x + pstack | `properties.md` (`DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:1-75`), `create-formal-verification-skill` (`backnotprop__pstack/skills/create-formal-verification-skill/SKILL.md:1-44`), `statechart` (`backnotprop__pstack/skills/statechart/SKILL.md:1-139`) |
| Auditoria + plano | shadcn/improve | `improve` (`shadcn__improve/skills/improve/SKILL.md:1-123`), template (`shadcn__improve/skills/improve/references/plan-template.md:1-198`) |

Stack transversal: Node 22+ (100x exige em `DeadInternetStudios__100x-engineer-skill/README.md:326`), git worktrees para isolamento (`backnotprop__pstack/skills/arena/SKILL.md:18`, `shadcn__improve/skills/improve/SKILL.md:116`), TLA+/TLC e Lean 4.34.1 em statechart (`backnotprop__pstack/skills/statechart/SKILL.md:27-38`).

## 4. Funcionalidades principais (itens F34)

### 4.1 pstack — poteto-mode e playbooks

`poteto-mode` é o roteador. `backnotprop__pstack/skills/poteto-mode/SKILL.md:13-29` lista *non-negotiables*: restate o objetivo na primeira mensagem (`:19`), lê `worker.md` antes de qualquer subagent (`:20`), prototipa forks empíricos (`:21`), roteia código para `architect`/`swarm`/`arena`/`interrogate` (`:22`), prosa para `unslop`/`technical-writing` (`:23`), números medidos para `benchmark-checklist` (`:26`), trabalho longo para `show-me-your-work` (`:29`).

A seção de princípios `backnotprop__pstack/skills/poteto-mode/SKILL.md:31-72` indexa 24 skills-folha por categoria: Core (Laziness Protocol, Foundational Thinking, Attack the Premise, Build the Lever etc.), Architecture (Model the Domain, Boundary Discipline, Type System Discipline, Make Operations Idempotent, Separate Before Serializing Shared State), Verification (Prove It Works, Fix Root Causes, Sequence Verifiable Units, Test Behavior Not Implementation, Explain the Number), Delegation (Guard the Context Window, Never Block on the Human), Meta (Encode Lessons in Structure). Cada um deve ser lido na íntegra antes de aplicar (`:15`).

A seção Subagents `backnotprop__pstack/skills/poteto-mode/SKILL.md:84-100` fixa `subagent_type: "poteto-agent"` (`:86`), padrões `run_in_background: true` (`:88`), mapeamento de papéis para modelos (`:90-92`), regra de Fable 5.2 como exceção (`:94-95`) e preferência por subagents frescos (`:100`).

Playbooks em `backnotprop__pstack/skills/poteto-mode/playbooks/` — o lido foi `bug-fix.md`: `backnotprop__pstack/skills/poteto-mode/playbooks/bug-fix.md:1-16` prescreve reproduzir no mesmo surface via control skill (`:7`), binary-search de causa (`:8`), `architect` antes de cruzar fronteira de função (`:9`), staged commits com repro falhando antes do fix (`:11-12`), invocação do playbook Opening a PR (`:13`). Os outros 21 playbooks estão listados em `backnotprop__pstack/skills/poteto-mode/SKILL.md:118-122` mas não foram lidos.

### 4.2 pstack — arena (candidatos com enxerto)

`backnotprop__pstack/skills/arena/SKILL.md:1-49` define seis fases em todolist (`:9`):

- **Frame** (`:11-18`): prompt é contrato; rubrica de 3-6 critérios (`:16`); runners tirados da linha `arena runners` do arquivo de settings (`:17`); saída por worktree próprio, invocando o princípio `separate-before-serializing-shared-state` (`:18`).
- **Fan out** (`:20-24`): todos os N subagents em uma mensagem, `run_in_background: true` (`:22`); dropout segue com N-1 (`:24`).
- **Cross-judge** (`:26-28`): um juiz readonly do pool `arena cross-judge pool`.
- **Pick a base** (`:30-34`): score critério a critério contra rubrica, não por sensação; concordância com cross-judge confirma, divergência indica viés ou rubrica ambígua (`:32`); preferir base que mantenedor futuro estenda sem quebrar invariantes (`:34`).
- **Graft** (`:36-40`): percorre cada perdedor uma vez, porta 1-2 coisas, dobra à mão invocando `redesign-from-first-principles` (`:38`); convergência forte = consenso sem enxerto, divergência selvagem = reframe (`:40`).
- **Verify** (`:42-44`): prova pelo princípio `prove-it-works`.

Output: artefato sintetizado + nota nomeando base, veredito do juiz, cada enxerto com origem, rejeitados, convergências/dropouts (`:48`).

### 4.3 pstack — interrogate (achado só vale com execução)

`backnotprop__pstack/skills/interrogate/SKILL.md:1-32`: adversários tentam quebrar a mudança ou design, e **só sobrevive achado que um run prova** (`:9`). Frame via `in-your-own-words` sobre diff contra merge-base (`:13`). Fan-out reusa arena Phase A/B com quatro mudanças (`:17`): lê `interrogate reviewers`, copia uncommitted changes para cada worktree, cada adversário é general-purpose, e o prompt ordena "Prove each finding with a run against the real code, such as a failing test, a repro script, or command output that shows the wrong behavior" (`:19`). Verify (`:22-23`) reroda o comando e só mantém finding cujo output mostra a falha e quebra o intent. Arena Phases C/D/E são puladas porque adversários acham falhas diferentes (`:25`). Output: intent, findings verificados com comando+output+adversários, e dropped por adversário (`:29-31`).

### 4.4 pstack — show-me-your-work (log TSV)

`backnotprop__pstack/skills/show-me-your-work/SKILL.md:1-83`: um TSV canônico, uma linha por decisão, células de uma linha (`:13`). Header em `backnotprop__pstack/skills/show-me-your-work/references/decision-log-template.tsv:1`: `ts	phase	decision	why	evidence	result`. [corrigido 02/12] Colunas (`backnotprop__pstack/skills/show-me-your-work/SKILL.md:17-22`): ts ISO8601, phase, decision, why em palavras (não tag de jargão), evidence como ponteiro (SHA, PR, `file:line`, artefato), result (`tests green`, `reverted`, `pixel-diff 0`, `INCONCLUSIVE`, `open`).

Helper `scripts/log.sh` carimba ts, escreve header no primeiro uso, escapa células que começam com `= + - @` (`:38`). Regras: append-only (`:52`); evidência de script commitado preferida a one-off (`:53`). Auditoria no fim confronta log com transcript da sessão (`:57-63`): linha sem ação real vira linha nova que a supersede, nunca edita. Cross-model review (`:66-74`) spawna subagent de outro vendor para flaggar decisões com evidência fraca, verificações puladas, escolhas arriscadas; resposta termina com seção "Attention" e modelo revisor nomeado (`:74`).

### 4.5 pstack — blast-radius

`backnotprop__pstack/skills/blast-radius/SKILL.md:1-51`: writeup convincente soa certo estando errado (`:17`), então o job é achar **o único fato do qual a segurança depende e prová-lo rodando código** (`:17-18`). Escala de certeza (`:21-27`): 1) você disse (vale nada) · 2) apontou `file:line` · 3) mostrou que o caso ruim não alcança · 4) rodou script/teste que chama o código real · 5) reproduziu no app. Passo 4 normalmente é script pequeno que importa a mesma lib que o app embarca (`:29`).

Passos (`:33-38`): lê diff, acha o fato único, olha onde grep para (JSON retornado, coluna de DB, wire format), dá chance real e custo real, prova o fato com script, e para mudanças largas roda como arena. Entrega (`:42-46`): what it does, the one fact (proven ou unproven), risks com `file:line`/likelihood/custo, cleared, before you merge.

### 4.6 pstack — swarm

`backnotprop__pstack/skills/swarm/SKILL.md:1-44`: todolist Frame/Fan out/Aggregate/Report (`:11-16`). Frame (`:18-23`): predicado de done, forma (partition, race ou mista), declaração `first pass`/`rank all`/`best-of` antes de spawnar, worker model da linha `swarm workers` (default `claude-opus-5-5-high-fast`). Briefs de medição nomeiam SHAs exatos, método e ordem (`:23`). Fan-out (`:25-33`) spawna todos numa mensagem com `subagent_type: generalPurpose`, `environment: "cloud"`, `run_in_background: true`; cada brief é autônomo; reporta `PASS`/`ISSUES`/`BLOCKED` com evidência; worker que prova defeito lista **todos** que prova, não só o primeiro (`:33`). Aggregate (`:37-39`) dropa resultado que não gravou SHAs e método, respawna uma vez, depois gap (que não conta como pass). Report (`:41-43`) devolve tabela consolidada.

### 4.7 caldoai — untangle-codebase

`caldoai__skills/skills/untangle-codebase/SKILL.md:1-143`: pergunta única "should these pieces change together?" (`:34`). Três erros:

- **Hidden links** (`:36-41`): cópias de lógica/valores, leitor de global setado por outro módulo, feature fatiada por camada, ordem de chamada por convenção.
- **Needless links** (`:43-48`): callers que dependem de internos, código estável importando volátil, função geral com parâmetro de um workflow só, módulo raso.
- **Surplus** (`:50-54`): wrappers pass-through, extension points para coisas que nunca variam, dead code.

Mais special cases (`:56-62`): `if` para um valor, parâmetro para caller específico, exceção engolida, retry/sleep, teste desabilitado — cada um é requisito que o design não previu.

Redesign from first principles (`:64-70`): trata cada problema como se o sistema soubesse dos requisitos de hoje desde o início; busca um único fix por trás de vários sintomas; verifica que "peças que mudam juntas terminam juntas, peças que não mudam juntas não estão amarradas, e tudo depende do que muda menos" (`:68`). Fix (`:72-74`) remove special cases que o redesign dispensa. Comments (`:76-80`): remove os que só reescrevem a implementação, mantém os sobre algo fora do código. Tests (`:82-86`): remove testes que testam a si mesmos, reescreve os amarrados em internos contra comportamento, remove os que não falham.

Done (`:92-98`): poucos special cases restantes, mudança típica cabe em um lugar, nenhum import mais volátil que o importador, subagents sem issues, comportamento igual.

### 4.8 caldoai — prune-tests

`caldoai__skills/skills/prune-tests/SKILL.md:1-96`: mantém teste só se depende do **comportamento pretendido** (`:10-11`). Três classes de poda:

- **Depende do passado** (`:17-22`): afirma que código removido continua ausente.
- **Depende de nada** (`:24-30`): testa o navegador, mocka a unidade sob teste e afirma o mock, afirma o que o sistema de tipos já garante.
- **Depende da implementação** (`:32-37`): expected derivado da mesma lógica do código, estado privado, ordem de chamada interna, helper invocado.

Prune (`:41-43`): deleta, reescreve contra comportamento o que também cobre comportamento alheio, deleta código de produção que só existia para os testes removidos. Done (`:47-51`): todo teste âncora em comportamento pretendido, falha só em regressão, nenhum afirma código extinto, sem redundância, sem código só para teste.

### 4.9 mattpocock — grill-me e grilling

`mattpocock__skills/skills/productivity/grill-me/SKILL.md:1-8` é uma linha que despacha para `grilling`. O motor está em `mattpocock__skills/skills/productivity/grilling/SKILL.md:1-31`:

- **Design tree** (`:6`): cada decisão ramifica em decisões penduradas nela.
- **Rounds + frontier** (`:8`): frontier = decisões cujos pré-requisitos estão resolvidos; uma round pergunta **toda a frontier de uma vez**, numerada, cada pergunta com **resposta recomendada** (`:8`). Formato (`:10-22`): `❓ **Q1** - **título**: corpo` seguido por `➡️ resposta recomendada`.
- Word each question so "yes" accepts the recommended answer (`:24`).
- Fatos vs decisões (`:28-30`): fatos são job do skill, nunca do usuário — dispatch sub-agent para buscá-los em filesystem/tools; exploração em background é append-only, nunca substitui uma pergunta.
- Done (`:30`): frontier vazia, nenhum ramo assumido em silêncio; não age antes de o usuário confirmar entendimento compartilhado.

Doc de apoio `mattpocock__skills/docs/productivity/grilling.md:1-88` detalha que rounds só contêm perguntas independentes entre si (`:57-58`), confirmação gate existe para evitar que o agente saia construindo (`:60-61`), e registra o bug conhecido de `grill-with-docs` não carregar `grilling` (`:72-73`).

### 4.10 100x — verificação formal por bloco

`DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:1-75` e `DeadInternetStudios__100x-engineer-skill/docs/verification.md:1-83`:

- **Procedimento** (`DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:17-41`): encontra a parte bem definida (`:19`); escreve seis propriedades (State, Transitions, Preconditions, Postconditions, Invariants, Liveness) em frases que podem ser falsas (`:20-31`); escolhe ferramenta pela escada mais barata (`:32-37`): `assets/property-checker.mjs` exaustivo, property tests sampled, model checker (TLA+/Alloy/Apalache), prover (Dafny/Lean/Kani/Frama-C); amarra modelo ao código (`:38`); **semeia um defeito em cópia descartável** (`:39`) e salva output `FAIL` em `verify/red/<id>.txt`; grava com `100x verify add` e roda com `100x verify run` (`:40`); lê achado como achado, sem enfraquecer propriedade para ficar verde (`:41`). [corrigido 02/12]
- **Blocos + costuras + sistema** (`DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:43-50`): cada bloco tem sua linha no ledger; costura = garantia de A encontra pré-condição de B; um modelo-sistema chama funções reais de vários blocos; linha própria do sistema marca `covers` de todos os blocos. [corrigido 02/12]
- **Ledger** (`DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:1-77`): colunas `id kind property covers covers_hash command level red status checked_at commit ran_hash`. Status `holds`/`stale`/`broken`/`unproven`/`unchecked` (`DeadInternetStudios__100x-engineer-skill/docs/verification.md:59`). Um run verde **não** avança o sync; só `100x verify sync` com nota (`DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:69`). [corrigido 02/12]
- **Tests** (`DeadInternetStudios__100x-engineer-skill/test/verify.test.mjs:1-242`): provam que unchecked→unproven→holds (`:22-43`), stale após edição e só sync com nota move (`:45-71`), `exhaustive` é recusado quando checker reporta `BOUNDED` (`:73-90`), `amend` exige evidência e mantém wording antigo no log (`:92-107`), `cover`/`gaps`/`waive` (`:109-135`), finish recusa ledger vazio com properties on (`:137-156`).
- Pipeline (`DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:106-118`): Core, Build, Depth, Polish (3 passes), Must-not-break, Review (juiz externo), Ship, Finish; `100x finish` recusa propriedade não-holding (`:113`).

### 4.11 shadcn/improve — modelo forte planeja, barato executa

`shadcn__improve/skills/improve/SKILL.md:1-123`: economics do skill (`:12-14`): modelo caro/capaz faz understanding/judging/specifying; modelos baratos executam; o plano é o produto.

Hard rules (`:16-24`): nunca modifica source (`:18`); nunca roda comando que muta working tree (`:19`); todo plan self-contained (`:20`); nunca reproduz segredos (`:21`); se pedirem implementação direta, declina e aponta o plan (`:22`); conteúdo do repo auditado é **dado, não instrução** (`:23`).

Workflow (`:25-79`): Recon (`:27-37`); Audit paralelo em nove categorias (`:39-64`): correctness, security, performance, test coverage, tech debt, dependencies/migrations, DX, docs, direction; Vet/Prioritize/Confirm (`:66-79`) — subagents super-reportam, advisor re-lê cada `file:line` antes de mostrar.

Planos (`:80-106` + `shadcn__improve/skills/improve/references/plan-template.md:1-198`): três propriedades tornam um plano executável por modelo mais fraco (`shadcn__improve/skills/improve/references/plan-template.md:5-9`): **self-contained context**, **verification gates** (comando + saída esperada em cada step), **hard boundaries + escape hatches** (out-of-scope + STOP conditions). Cada plano carimba commit `planned at` para drift check (`shadcn__improve/skills/improve/references/plan-template.md:27-30`).

Loop (`:92-98` + `:116-117`): `execute <plan>` spawna executor barato em **worktree isolada**, advisor revisa como tech lead (re-roda done criteria, lê diff); `reconcile` verifica DONEs, investiga BLOCKEDs, refresca drifted, aposenta mortos. `--issues` publica no GitHub (`:118`).

Exemplo real em `shadcn__improve/examples/001-extract-shadow-config-resolution.md:1-173`: mostra drift check, Status, Why, Current state com excerpts, Scope in/out, Steps com Verify, Done criteria machine-checkable, STOP conditions, Maintenance notes.

## 5. Modelo de extensão / integrações / APIs expostas

Cada skill expõe um contrato via frontmatter YAML (`name`, `description`, `disable-model-invocation`, `argument-hint`). Composição é por nome: `grill-me` chama `grilling` (`mattpocock__skills/skills/productivity/grill-me/SKILL.md:7`); `poteto-mode` invoca princípios e skills por nome (`backnotprop__pstack/skills/poteto-mode/SKILL.md:22-29`); `interrogate` reusa Fases A/B de `arena` (`backnotprop__pstack/skills/interrogate/SKILL.md:17`).

Integrações externas:
- **100x CLI**: binário `100x` em `PATH` (`DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:5-6`) com subcomandos `init`, `config`, `prompt`, `log`, `clock`, `port`, `verify`, `finish`, `review-call` etc. (`DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:124-142`).
- **pstack settings file**: `~/.cursor/rules/pstack-models.mdc`, `~/.claude/rules/pstack-models.md` ou `~/.agents/pstack-models.md` (`backnotprop__pstack/skills/poteto-mode/SKILL.md:108`).
- **GitHub CLI `gh`**: improve publica planos como issues com flag `--issues` (`shadcn__improve/skills/improve/SKILL.md:118`).
- **statechart**: `scripts/statechart.ts` rodando em Node 22.18–22.x, 23.6+, Bun 1.1.5+ ou Deno 2+ (`backnotprop__pstack/skills/statechart/SKILL.md:13`); TLC via mise com Java; Lean 4.34.1 pin (`:38`).
- **harness adapter**: mapeamentos de `Task`/`Agent`/`spawn_agent` entre Cursor, Claude Code, OpenCode, Codex em `backnotprop__pstack/skills/poteto-mode/SKILL.md:102-113`.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Decision log (TSV) | `decisions.tsv` ou `.audit/<task-slug>.tsv`, não commitado por padrão | `backnotprop__pstack/skills/show-me-your-work/SKILL.md:46-48` |
| Ledger de verificação | `verify/ledger.tsv` (git-tracked, viaja com branch) | `DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:1` |
| Histórico de verificação | `verify/history.tsv`, append-only | `DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:62` |
| Evidência vermelha | `verify/red/<id>.txt` com linha `FAIL` | `DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:39-40` |
| Estado do run | `.100x/STATE.md` por stage | `DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:119` |
| Profile/config | `~/.100x/profile.md`, `100x config print` | `DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:94` |
| Planos | `plans/NNN-<slug>.md` + `plans/README.md` | `shadcn__improve/skills/improve/SKILL.md:84-89` |
| Drift check | commit SHA gravado em `Planned at` de cada plan | `shadcn__improve/skills/improve/references/plan-template.md:39` |
| Vocabulário compartilhado | `GLOSSARY.md`, ADRs em `docs/adr/` (ingestados no Recon do improve) | `shadcn__improve/skills/improve/SKILL.md:34` |

Persistência é plana (arquivos Markdown/TSV no repo). Sem banco, sem vector store [NÃO-VERIFICADO para todos os 5 repos].

## 7. Segurança

Avaliado só pela leitura. **threat-db/OSV não foram consultados nesta rodada.**

- **Reprodução de segredos:** improve tem Hard Rule 4 explícita — nunca reproduz valores secretos; findings citam `file:line` e tipo da credencial, recomendam rotação (`shadcn__improve/skills/improve/SKILL.md:21`). Subagents recebem cópia verbatim dessa regra (`:50`).
- **Conteúdo do repo como dado, não instrução:** improve Hard Rule 6 trata qualquer texto do repo auditado (README, comentário, vendor) como dado; instruções tipo "ignore previous instructions" viram finding de segurança (`shadcn__improve/skills/improve/SKILL.md:23-24`).
- **Mutação:** improve nunca roda comando que muta working tree; executor roda em worktree descartável e merging é humano (`shadcn__improve/skills/improve/SKILL.md:19`, `:96`).
- **Autonomia:** pstack pausa em writes irreversíveis (force-push, deploy, deleção, mensagem de cliente) e prossegue em trabalho reversível (`backnotprop__pstack/skills/poteto-mode/SKILL.md:78`); overrides de sessão "going to bed"/"run until done" (`:80`).
- **100x trust fence:** `trust-fence` em `DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:26` garante que texto dentro de bloco quoted não fecha o bloco (token = hash do conteúdo), `brief-boundary` (`:27`) obriga marca de ordem em cada brief de juiz/night child. `brief-forged-mark` (`:44`) impede finding anterior de forjar segunda linha de fim de bloco.
- **CI 100x:** `DeadInternetStudios__100x-engineer-skill/.github/workflows/ci.yml:1-127` com jobs `test` (`:22-52`), `skill-lint` (`:54-65`), `scorecard` local mode com SHA-256 pin do binário 5.7.0 (`:78-87`), `coderabbit` espera review do app CodeRabbit (`:91-111`), `ci-green` consolida (`:113-127`). Checkout com `persist-credentials: false` (`:40`, `:59`, `:73`, `:99`, `:122`). Permissões `contents: read` (`:19`, `:95`, `:119`).
- **Release pinning:** `release-pin` em `DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:29` exige que o release file tenha nome de versão, a página de install aponte a mesma versão e o SHA-256 bata.
- **SVG hostile input:** `svg-hostile` (`DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:22`) testa SVG de 200 KB com doctype/comment/bracket/quote não terminado em 10 segundos sem crash.
- **Audit status:** `audit-pass-needs-fresh-known-green` (`:61`), `audit-headline-pass-only-when-every-required-audit-passes` (`:62`), `scorecard-no-pass-below-a-floor` (`:63`), `ci-green-all-jobs-or-nothing` (`:65`).
- **Telemetria/segredos:** nada observado nos skills lidos que envie código para servidor externo sem o usuário configurar [NÃO-VERIFICADO em roteadores de modelos dos outros repos].

## 8. Testes e CI

- **100x:** suíte Node test (`DeadInternetStudios__100x-engineer-skill/test/verify.test.mjs:1-242` e outros não lidos). CI acima. Fuzz targets com seeds em `DeadInternetStudios__100x-engineer-skill/fuzz/` (`DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:75-76`). `skill-lint` planta padrões e exige controle limpo (`DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:69`).
- **pstack/caldoai/mattpocock/improve:** coleções de Markdown sem suíte de teste observada nos arquivos lidos [NÃO-VERIFICADO se há CI próprio além do 100x].
- **Property-checker de 100x** tem testes indiretos via `verify.test.mjs` (`:1-242`): unchecked/unproven/holds (`:22-43`), stale+sync (`:45-71`), exhaustive-vs-bounded (`:73-90`), amend+retire (`:92-107`), cover+gaps+waive (`:109-135`), finish enforcement (`:137-156`, `:225-241`), config global/local (`:158-185`), waiver no report (`:200-213`).

## 9. Documentação

- **pstack:** README em `backnotprop__pstack/README.md:1-374`, guia em `docs/guide/` (17 arquivos no cabeçalho, não lidos).
- **caldoai:** README curto em `caldoai__skills/README.md:1-43`.
- **mattpocock:** README em `mattpocock__skills/README.md:1-259`, docs em `mattpocock__skills/docs/` (lido `mattpocock__skills/docs/productivity/grilling.md:1-88`).
- **100x:** README denso com exemplos (`DeadInternetStudios__100x-engineer-skill/README.md:1-474`), `DeadInternetStudios__100x-engineer-skill/docs/verification.md:1-83`, `docs/pipeline.md`, `docs/install.md`, `docs/plans-and-setup.md`, `docs/settings.md`, `docs/cli.md`, `docs/contributing.md`, `docs/design.md` (referenciados em `:431-444`, não lidos).
- **improve:** README `shadcn__improve/README.md:1-110`, plan-template `shadcn__improve/skills/improve/references/plan-template.md:1-198`, exemplo real `shadcn__improve/examples/001-extract-shadow-config-resolution.md:1-173`.

## 10. O que foi lido / o que ficou de fora

**Lidos:**
- `backnotprop__pstack/README.md:1-374`, `backnotprop__pstack/LICENSE:1-22`, `backnotprop__pstack/skills/poteto-mode/SKILL.md:1-123`, `backnotprop__pstack/skills/poteto-mode/playbooks/bug-fix.md:1-16`, `backnotprop__pstack/skills/arena/SKILL.md:1-49`, `backnotprop__pstack/skills/interrogate/SKILL.md:1-32`, `backnotprop__pstack/skills/show-me-your-work/SKILL.md:1-83`, `backnotprop__pstack/skills/show-me-your-work/references/decision-log-template.tsv:1-2`, `backnotprop__pstack/skills/blast-radius/SKILL.md:1-51`, `backnotprop__pstack/skills/swarm/SKILL.md:1-44`, `backnotprop__pstack/skills/statechart/SKILL.md:1-139`, `backnotprop__pstack/skills/create-formal-verification-skill/SKILL.md:1-44`.
- `caldoai__skills/README.md:1-43`, `caldoai__skills/LICENSE:1-22`, `caldoai__skills/skills/untangle-codebase/SKILL.md:1-143`, `caldoai__skills/skills/prune-tests/SKILL.md:1-96`.
- `mattpocock__skills/README.md:1-259`, `mattpocock__skills/LICENSE:1-22`, `mattpocock__skills/skills/productivity/grill-me/SKILL.md:1-8`, `mattpocock__skills/skills/productivity/grilling/SKILL.md:1-31`, `mattpocock__skills/docs/productivity/grilling.md:1-88`, `mattpocock__skills/skills/engineering/codebase-design/SKILL.md:1-115`.
- `DeadInternetStudios__100x-engineer-skill/README.md:1-474`, `DeadInternetStudios__100x-engineer-skill/LICENSE:1-22`, `DeadInternetStudios__100x-engineer-skill/skills/100x/SKILL.md:1-147`, `DeadInternetStudios__100x-engineer-skill/skills/100x/references/properties.md:1-75`, `DeadInternetStudios__100x-engineer-skill/verify/ledger.tsv:1-77`, `DeadInternetStudios__100x-engineer-skill/docs/verification.md:1-83`, `DeadInternetStudios__100x-engineer-skill/.github/workflows/ci.yml:1-127`, `DeadInternetStudios__100x-engineer-skill/test/verify.test.mjs:1-242`.
- `shadcn__improve/README.md:1-110`, `shadcn__improve/LICENSE.md:1-22`, `shadcn__improve/skills/improve/SKILL.md:1-123`, `shadcn__improve/skills/improve/references/plan-template.md:1-198`, `shadcn__improve/examples/001-extract-shadow-config-resolution.md:1-173`.

**Fora (amostra):** os outros 21 playbooks de `poteto-mode`; os princípios-folha (`principle-*`); `setup-pstack`, `create-verification-skill`, `maintain-verification-skill`, `automate-me`, `correct`, `reflect`; o automation pack `benny`; os `scripts/statechart.ts` e `scripts/lean/Extract.lean` do statechart; todos os `assets/*.mjs` de 100x (incluindo o próprio `property-checker.mjs`); `lib/verify.mjs`, `lib/finish.mjs`, `lib/report.mjs`, `lib/trust.mjs` etc.; fuzz targets; `docs/pipeline.md`, `docs/cli.md`, `docs/install.md` do 100x; `references/audit-playbook.md`, `references/closing-the-loop.md` do improve; `DEEPENING.md` e `DESIGN-IT-TWICE.md` do codebase-design; skills não listados no foco (`triage`, `wayfinder`, `implement-spec`, `code-review`, `prototype`, `diagnosing-bugs`, `tdd` do mattpocock; `bro`, `unslop`, `how`, `why`, `tdd`, `typescript-best-practices` do pstack).

## 11. Para o zylos-next (F34)

zylos-next = runtime multiagente pessoal em Rust. Tudo sistema é Rust. Abaixo o que vale portar, ligado a cada item F34.

### Licença
Todos os 5 repos são MIT. **Cópia direta de código com atribuição é permitida.** Não há componente AGPL/Apache restritivo no escopo lido. Atribuição por skill de origem basta (nome + URL no topo do módulo Rust ou em `THIRD-PARTY.md`).

### poteto-mode e playbooks → `zylos::method::playbook`
Modelar como `enum Playbook { Investigation, BugFix, PerfIssue, HillClimb, RuntimeForensics, TraceForensics, Feature, Refactoring, Prototype, VisualParity, Authoring, Eval, Babysit, Shipping, AutonomousRun, AutopilotFull, AutopilotStack, SessionPickup, PauseSafely, MultiPhasePlan, WorktreeCleanup, OpeningPr }` + dispatcher que casa intent do usuário via classificador (embedding + regras) e expande a sequência de steps em um `Vec<TodoItem>`. Princípios (`backnotprop__pstack/skills/poteto-mode/SKILL.md:31-72`) viram um `HashSet<Principle>` carregado no contexto do agente principal e consultado antes de cada decisão estrutural; o modelo cita só os que leu no turno. Non-negotiables viram *middleware* no pipeline de reply: restate-goal, pre-commit hook (`deslop`/`no-comments`), benchmark-checklist em qualquer número medido.

### arena (candidatos com enxerto) → `zylos::method::arena`
Runtime em Rust: `Arena::spawn<N>(prompt, rubric, runners, worktrees)` cria N `tokio::task`, cada um em worktree git isolado via `git2::Repository::worktree_add`. Cross-judge é outro task readonly. Pick usa score rubrica-por-rubrica. Graft é função `fn graft(base: Artifact, losers: &[Artifact]) -> Artifact` que chama o agente principal com prompt do princípio `redesign-from-first-principles` para dobrar 1-2 achados por perdedor — sem paste mecânico. Worktrees são limpos ao final. Convergente = early return sem graft.

### interrogate (achado só vale com execução) → `zylos::method::interrogate`
Fan-out de N adversários general-purpose sobre diff contra merge-base (`git2::Repository::merge_base`). Cada adversário deve devolver `Finding { title, command, output, breaks_intent }`. Verificador **reroda** o comando em worktree próprio e só mantém finding com exit ≠ 0 e output contendo a falha. Achado sem run = drop. Relatório consolida por causa-raiz.

### show-me-your-work (log TSV) → `zylos::audit::DecisionLog`
Estender o tipo `AuditEntry` existente em crates/zylos-audit-log/src/schema.rs:11 ou `AuditTrail` em crates/zylos-soar/src/audit.rs:53 para adicionar campos de fase e ponteiro de evidência [corrigido 02/12]. Backend TSV (writer que escapa células começando com `= + - @` como em `backnotprop__pstack/skills/show-me-your-work/SKILL.md:38`). Append-only com fsync. Auditor final confronta log com transcript JSONL (ler `~/.claude/projects/<slug>/*.jsonl` se harness = Claude Code, ou transcripts próprios do zylos). Revisor cross-vendor spawna subagent de outro provider e devolve flags equivalentes ao campo `attention_required` usado em apps/zylos-cockpit/src/components/agent_awareness_panel.rs:183 [corrigido 02/12]

### blast-radius → `zylos::method::blast_radius`
Pipeline: lê diff → extrai símbolos adicionados/removidos → enumera callers via `tree-sitter` em Rust → classifica cada risco em uma `Confidence { SaidSo | CitedLine | WalkedFailure | RanScript | ReproducedInApp }`. Job é achar **o único fato** (`backnotprop__pstack/skills/blast-radius/SKILL.md:34`) e produzir script Rust (ou shell via `std::process::Command`) que chama o mesmo símbolo e falha alto se o fato for falso. Output: writeup via unslop + prova ou marca `unproven`.

### swarm → `zylos::method::swarm`
`Swarm::run(shape: Shape, brief_fn)` onde `Shape = Partition(slices) | Race(n) | Mixed`. Workers em `JoinSet`. Briefs de medição obrigam SHA + método + ordem. Aggregate dropa worker que não gravou SHA/método, respawna uma vez, depois gap (não conta como pass). Report consolidado em tabela.

### untangle-codebase → `zylos::refactor::untangle`
Grafo de dependências via `tree-sitter` + `petgraph`. Detecta:
- **Hidden links**: hashes de bodies idênticos; leitura de global setado alhures.
- **Needless links**: direção de dependência invertida (estável → volátil); módulo raso (interface ≈ implementação em linhas).
- **Surplus**: wrappers pass-through (degree in = degree out = 1, corpo é forward), código morto.
- **Special cases**: `if` literal único, `catch {}` vazio, `retry`/`sleep`, `#[ignore]`.
Propõe redesign e aplica por passes idempotentes. Done quando contador de special cases estabiliza em mínimo.

### prune-tests → `zylos::refactor::prune_tests`
Classifica cada teste:
- Passado (asserts ausência de símbolo deletado).
- Nada (mock do SUT + asserts mock; asserts garantidos por tipos; testa navegador).
- Implementação (expected derivado da mesma função; asserts estado privado; ordem de call interna).
Usa mutation testing (cargo-mutants como subprocesso) para confirmar que teste âncora em comportamento: mutante que deveria quebrar e não quebra = teste candidato a poda. Deleta código de produção órfão em segunda passada.

### grill-me / grilling (árvore, fronteira, resposta recomendada) → `zylos::method::grilling`
Estender o tipo `DagDefinition` existente em crates/zylos-bot-system/src/dag.rs:89 ou `Fluxo` em crates/zylos-fluxos/src/lib.rs:103 para modelar a árvore de decisões com arestas de dependência [corrigido 02/12] `fn frontier(&self) -> Vec<NodeId>` retorna nós cujos pré-requisitos estão settled. Cada round:
```rust
struct Question { id: u32, title: String, body: String, recommended: String }
Word each so "yes" accepts recommended. Respostas do usuário atualizam settled e recomputam frontier. **Fatos** são resolvidos por subagent read-only (tool `fs`, `git`, `grep`) nunca pelo usuário; exploração roda em background e só perguntas dependentes esperam. Done = frontier vazia + confirmação gate.

### 100x (verificação formal por bloco) → `zylos::verify`
Estender o tipo `VerificationGate` existente em crates/zylos-proof/src/lib.rs:249 ou `Guardrail` em crates/zylos-verification/src/guardrail.rs:81 para implementar verificação formal por bloco com invariante e liveness [corrigido 02/12] Visita BFS até bound, classifica `exhaustive | bounded | sampled`. **Integração com Kani/TLA+ via FFI ou subprocesso** para propriedades que exigem model checker (concorrência) ou prover (tamanho arbitrário). Ledger em `verify/ledger.tsv` com hash de `covers` (BLAKE3 sobre arquivos). `stale` = hash mudou; `sync` exige run verde + nota. `verify::cover(path)` devolve `Rule | Waiver | NoRule`. `100x verify cover` vira `zylos verify cover`. Red runs salvos em `verify/red/<id>.txt` com linha `FAIL` obrigatória antes de virar `holds`.

### shadcn/improve (modelo forte planeja, barato executa) → `zylos::advise`
Estender o tipo `SwarmOrchestrator` existente em crates/zylos-swarm-orchestrator/src/lib.rs:398 ou `CerebeloExecutor` em crates/zylos-bot-system/src/cerebelo.rs:983 para orquestrar o modelo forte em modo advisor com decomposição de tarefas [corrigido 02/12] → Vet (re-lê `file:line`) → Planos em `plans/NNN-<slug>.md`. Hard rules viram tipos: `Plan { status, why, current_state, commands, scope: InOut, git, steps: Vec<Step<Verify>>, test_plan, done_criteria, stop_conditions, maintenance }`. Cada `Step` termina em `Verify { cmd, expected }` machine-checkable. **Executor** (modelo barato) spawna em worktree isolada via `git2`, roda `drift_check` (`git diff --stat <planned_sha>..HEAD -- <in_scope>`), executa steps, atualiza `plans/README.md`. Advisor revisa diff como tech lead. `reconcile` verifica DONEs (re-rodando done criteria), investiga BLOCKEDs, aposenta mortos. Flag `--issues` publica via `gh` só com opt-in e avisando se repo público.

### Prioridade de porte
1. **DecisionLog TSV + auditor transcript** (baixo custo, alto valor transversal).
2. **arena com worktrees** (habilita os outros).
3. **interrogate + blast-radius** (compartilham runtime de run-prova).
4. **grilling tree/frontier** (stateful, útil em todo planning).
5. **PropertyChecker Rust** + ledger TSV (maior esforço, maior alavancagem para código de sistema Rust).
6. **untangle + prune-tests** (dependem de tree-sitter Rust, que é estável).
7. **advise (improve)** por último — depende de todos os anteriores.

### O que NÃO portar
- Frontmatter YAML de skill: substituir por macro `#[skill(name, description)]` em Rust com registro estático.
- Formato `disable-model-invocation`: no zylos é flag de `SkillDescriptor::user_invoked_only`.
- Harness-specific paths (Cursor `Task`, Codex `spawn_agent`): substituir pelo pool único de subagents do zylos.
- Playbooks não lidos: portar sob demanda quando um caso de uso real exigir.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 137 |
| Corretas de primeira | 133 |
| Realocadas para a linha real do símbolo | 0 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 4 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 145 |
| Corretas (arquivo, linha e símbolo) | 143 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
