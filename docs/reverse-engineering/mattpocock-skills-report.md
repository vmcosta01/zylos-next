# mattpocock/skills: relatório factual de engenharia reversa
> Alvo: `github.com/mattpocock/skills` @ `793bb19` (2026-12-03). Clone raso, só leitura, nada executado. `[NÃO-VERIFICADO]` = não conferido no código; `[SÓ-DOC]` = só a documentação afirma.
> Escopo: todas as skills EXCETO grill-me/grilling, já analisadas na seção 4.9 de `pacote-metodo-report.md` (commit fe3b143d). Aqui elas só aparecem como dependência de outras.

## 1. Identificação

| Item | Valor |
|---|---|
| Repo | `github.com/mattpocock/skills` |
| Commit analisado | `793bb19` (2026-12-03) |
| Licença | MIT (`package.json:10`) [SÓ-DOC] |
| Nome/versão | `mattpocock-skills` v1.3.2, privado (`package.json:2-4`) [SÓ-DOC] |
| Distribuição | Plugin Claude Code (só buckets promovidos; exige entrada no `plugin.json` e README, `CLAUDE.md:9`) e instalação direta por `npx skills@latest add mattpocock/skills --skill=<name>` para buckets beta (`skills/in-progress/README.md:8`) [SÓ-DOC] |
| Buckets | `skills/engineering/`, `skills/productivity/` (promovidos); `skills/in-progress/`, `skills/misc/` (beta/raro uso, fora do plugin); `deprecated/` citado (`CLAUDE.md:3-9`) [SÓ-DOC] |
| Nº de skills | engineering: 20 listadas no README (11 user-invoked, 9 model-invoked; `skills/engineering/README.md:9-34`); productivity: 5 (handoff, teach, to-questionnaire, wait-what, writing-for-agents); in-progress: 9; misc: 4 (`skills/misc/README.md:5-8`) [SÓ-DOC nas contagens do README] |

Nenhum número de versão aparece nos arquivos das skills; só no `package.json` [SÓ-DOC].

## 2. Propósito e público

O README raiz declara quatro falhas que o pacote corrige: desalinhamento entre humano e agente (corrigido por grilling), verbosidade/linguagem vaga (glossário e linguagem partilhada), código quebrado (feedback loops e TDD) e bola de luma arquitetural (design diário de módulos) (`README.md:109-203`) [SÓ-DOC]. O público é developers usando agentes de código (Claude Code, Codex, Copilot, Gemini) com instalação em 30 segundos e depois um setup por repositório (`README.md:29-106`). Duas camadas de design: skills que o usuário dispara como comandos de fluxo de trabalho (`disable-model-invocation: true`) e skills que o modelo invoca sozinho por frases-gatilho ricas na descrição. O `SCOPE.md` define barreira de aceitação: falha observada numa sessão real mais alinhamento com a filosofia; tamanho irrelevante; skills novas e contribuições externas encerradas (`SCOPE.md:7-18`) [SÓ-DOC].

## 3. Arquitetura do pacote

**Formato de skill.** Cada skill vive em `skills/<bucket>/<nome>/` com `SKILL.md` (frontmatter `name`, `description`, opcional `argument-hint`, `disable-model-invocation: true`), subdocs de referência e um `agents/openai.yaml` uniforme com `interface.display_name`, `short_description` e, para skills de comando, `policy.allow_implicit_invocation: false`. Sem versões nem dependências nos YAML.

**Model vs user-invoked.** User-invoked (engineering): ask-matt, grill-with-docs, triage, improve-codebase-architecture, setup-matt-pocock-skills, to-spec, to-tickets, implement, implement-spec, wayfinder, retro. Model-invoked: prototype, diagnosing-bugs, research, tdd, domain-modeling, codebase-design, code-review, pr, wizard (`skills/engineering/README.md:9-34`). A divisão é um design explícito de carga cognitiva: `writing-for-agents` teoriza que material só alcançado por "context pointers" escapa da carga de contexto, e que a escolha model/user-invoked é mecânica documentada (`SKILL-MECHANICS.md:7-21`) [SÓ-DOC].

**Roteador.** `ask-matt` (frontmatter `description`, SKILL.md:3: "A router over the skills in this repo"; `disable-model-invocation: true` linha 4) roteia sobre as skills do repo; manda ler o SKILL.md da skill antes de recomendar, pois os resumos são só orientação (SKILL.md:11).

**Setup por repo.** `setup-matt-pocock-skills` configura tracker (GitHub padrão se o remote aponta para GitHub, GitLab, `.scratch/` local), gravado em `docs/agents/issue-tracker.md`; Section C cria `GLOSSARY.md` + `docs/adr/` na raiz por padrão, multi-contexto (`GLOSSARY-MAP.md`) só com sinais de monorepo (SKILL.md:61-63); edita CLAUDE.md ou AGENTS.md (nunca ambos) atualizando um bloco `## Agent skills` in-place (SKILL.md:76-108). Os docs em `docs/agents/*.md` funcionam como "contrato" lido pelas demais skills.

**Regras de manutenção** [SÓ-DOC]: toda skill promovida precisa de entrada no README e `plugin.json`, docs humanas em `docs/<bucket>/<skill>.md` com quatro secções (`CLAUDE.md:17`), `ask-matt` mantido atualizado (`CLAUDE.md:21`), sem em-dashes na prosa (`CLAUDE.md:25`), subagentes com janela de contexto nova (`CLAUDE.md:27`), symlinks via `scripts/link-skills.sh` (`CLAUDE.md:23`). Verificação de frontmatter via scripts de changeset (`package.json:11-15`).

**GLOSSARY raiz** [SÓ-DOC]: termos **Issue tracker**, **Issue**, **Decision ticket**, **Triage role** com alias a evitar (`GLOSSARY.md:7-29`). Vocabulário interno de `codebase-design` (module, interface, depth, seam, adapter, leverage, locality) é obrigatório e "component/service/API/boundary" é proibido em relatórios e revisões (SKILL.md:12-28; adapter/leverage/locality são definidos nas linhas 24-28, fora do intervalo 12-22 citado no rascunho).

## 4. Skills de engenharia

### ask-matt
Router de fluxo: `/grill-with-docs` → (protótipo via `/handoff` ida e volta se precisar de resposta executável) → `/to-spec` + `/to-tickets` → `/implement` por ticket com `/clear` entre cada, ou `/implement-spec` num branch de integração; TDD e `/code-review` fecham (SKILL.md:19-30). Passos 1–3 numa janela de contexto única sem compactar antes de `/to-tickets`; "smart zone" ~150k tokens, `/compact` na fronteira se degradar (SKILL.md:38-40). On-ramps: `/triage` para bugs/acúmulos (não triar tickets já agent-ready, linha 48), `/diagnosing-bugs` + `/retro` para algo quebrado (linha 50), `/wayfinder` para esforço enorme/nebuloso, que faz handoff para `/to-spec`, nunca direto ao `/implement` (SKILL.md:52-54). Reaproveitável: a árvore de gestão de contexto de `PHASE-BOUNDARIES.md` — Continue primeiro, `/clear`, `/handoff`, subagente, `/compact` por último, com custo "primary → secondary source" (PHASE-BOUNDARIES.md:21-51).

### grill-with-docs
Composição mínima: uma regra só — chamar a Skill tool duas vezes, para `grilling` e `domain-modeling` (SKILL.md:7), criando ADRs e glossário ao longo da entrevista. Nota de bug conhecido: `grill-with-docs` não carregar `grilling` está registrado em docs/productivity/grilling.md:72-73 [SÓ-DOC]. Reaproveitável: compor primitivas em vez de duplicar lógica.

### to-spec / to-tickets
`to-spec` é síntese pura, sem entrevista (SKILL.md:7); exige tracker configurado (SKILL.md:9); esboça seams de teste preferindo seams existentes e o mais alto possível, idealmente um (SKILL.md:15-17); publica com template (Problem Statement, Solution, lista longa de user stories, Implementation/Testing Decisions, Out of Scope) e label `ready-for-agent` (SKILL.md:19-74); **proíbe caminhos de arquivo e snippets**, com exceção de snippet de protótipo que codifique decisão melhor que prosa (SKILL.md:55-57). `to-tickets` quebra em fatias verticais tracer-bullet — cada uma atravessa todas as camadas, demoável sozinha, cabe numa janela de contexto (SKILL.md:25-36) — com arestas de bloqueio declaradas (SKILL.md:38); prefactoring primeiro ("tornar a mudança fácil, depois fazer a mudança fácil", SKILL.md:19-23); refactor largo usa sequência expand–contract com CI verde (SKILL.md:40); quiz ao usuário sobre granularidade antes de publicar (SKILL.md:42-66). Reaproveitável: expand–contract para refactors de blast radius largo.

### implement / implement-spec
`implement`: buscar ticket no tracker e declarar o título antes de começar (SKILL.md:9); chamar `tdd` em seams pré-acordadas (SKILL.md:11); cadência de verificação — typecheck regular, testes por ficheiro regularmente, suite completa uma única vez no fim (SKILL.md:13); termina com commit + `code-review` (SKILL.md:15-17). `implement-spec`: lê spec+tickets como **grafo de tarefas** com "frontier" de tickets desbloqueados (SKILL.md:13-23); sub-agentes com contexto fresco comunicando por context pointers, sem duplicar informação (SKILL.md:17-19); branch de integração com um worktree por implementador, cada um roda `/tdd` e mergeia o tip antes de reportar (SKILL.md:27-33); cada mudança de frontier dispara novos implementadores em paralelo (SKILL.md:35-36). Reaproveitável: orquestração por frontier de grafo de tickets.

### tdd
Testes verificam comportamento por interfaces públicas, nunca detalhes de implementação (SKILL.md:12-14); testar só em seams pré-acordadas com o usuário, anotando o que cada seam pega/deixa passar (SKILL.md:20-24); anti-padrões: mocks de colaboradores internos, métodos privados, testes tautológicos, slicing horizontal (SKILL.md:24-32); vermelho antes do verde, refactoring fora do loop (SKILL.md:34-37). `mocking.md` propõe interfaces estilo SDK (uma função por operação em vez de fetcher genérico) para tornar mocks triviais. Reaproveitável: SDK-interface por endpoint.

### diagnosing-bugs
Gate rígido: construir um loop de feedback "red-capable, determinístico, rápido, agent-runnable" antes de qualquer hipótese, com 10 formas de o construir (SKILL.md:20-66); depois reproduzir e **minimizar** cortando um elemento de cada vez (SKILL.md:68-86); 3–5 hipóteses falsificáveis rankeadas antes de testar (SKILL.md:88-98); instrumentar uma variável de cada vez com logs `[DEBUG-xxxx]` (SKILL.md:100-112); teste de regressão só se existir "seam correto" — a ausência dele é o achado (SKILL.md:114-138); redigir segredos `<REDACTED>` antes de qualquer output (SKILL.md:14-16). Reaproveitável: critérios de completude do loop de feedback como gate.

### domain-modeling
Desafia termos que conflituam com o glossário imediatamente (SKILL.md:46); propõe termos canónicos para linguagem overloaded (SKILL.md:50); stress-testa relações com edge cases concretos (SKILL.md:54); cruza afirmações do usuário com o código (SKILL.md:58); atualiza GLOSSARY.md inline sem batching (SKILL.md:62-64). ADR só se três condições forem todas verdadeiras: difícil de reverter, surpreendente sem contexto, resultado de trade-off real (SKILL.md:68-72) — teste reaproveitável por excelência.

### codebase-design
Vocabulário de módulos profundos com perguntas de profundidade (menos métodos? parâmetros mais simples?, SKILL.md:54-58) e deletion test (SKILL.md:63); disciplina de seams: "um adapter = seam hipotético; dois = real" (SKILL.md:65). `DEEPENING.md` categoriza dependências em 4 tipos e propõe "replace, don't layer" para testes (DEEPENING.md:9-36). `DESIGN-IT-TWICE.md` define o padrão homónimo: 3+ sub-agentes paralelos com constrangimentos de desenho diferentes e comparação com recomendação opinada (DESIGN-IT-TWICE.md:19-43) — o padrão paralelo mais reaproveitável do pacote.

### code-review
Revisão de diff em dois eixos independentes (Standards + Spec) com sub-agentes paralelos de contexto fresco e limite de 400 palavras (SKILL.md:11,58-74); baseline fixo de 12 smells de Fowler com regra de sobreposição: standard documentado do repo vence o smell, e smells são sempre judgement calls (SKILL.md:38-41); agregação sem fundir relatórios, totais por eixo, nunca "vencedor" global (SKILL.md:78-80).

### prototype
Código descartável que responde a uma pergunta de desenho; duas formas: LOGIC.md (HTML único, reducer puro portátil sem DOM, walkthroughs guiados por tabs dos casos espinhosos, LOGIC.md:18-48) e UI.md (variantes `?variant=` na rota existente com barra flutuante inferior (navegação também por teclado), oculta em produção, máx. 5 variantes, UI.md:14-109). Sem persistência, sem testes, sem polimento (SKILL.md:23-24); expor o estado completo após cada ação (SKILL.md:25); ao final, validar a decisão no código real e capturar num branch descartável com veredicto registrado (SKILL.md:26).

### research
Rodar em agente de fundo com janela nova (SKILL.md:6); investigar contra fontes primárias, rastreando cada afirmação até a fonte que a possui (SKILL.md:10); um único Markdown citando fonte por afirmação (SKILL.md:11).

### triage
Máquina de estados com 2 papéis de categoria (bug/enhancement) e 5 de estado (needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix) (SKILL.md:26-41); todo comentário AI leva disclaimer (SKILL.md:13-17); verificação empírica da afirmação (reproduzir bug / conferir diff) antes de aplicar resultado (SKILL.md:70-86); wontfix distingue "já implementado" vs "rejeitado", e rejeições de enhancement gravam-se em `.out-of-scope/` como memória institucional com dedupe (SKILL.md:82-85, OUT-OF-SCOPE.md).

### wayfinder
Planeja trabalho grande como mapa de tickets de decisão: um issue com label `wayfinder:map` é índice (Destination, Notes, Decisions so far, Not yet specified, Out of scope); decisões vivem em child tickets de ~100K tokens (SKILL.md:19-65); fog of war — só ticketear o que se sabe formular com precisão agora (SKILL.md:82-101); tipos research (AFK, subagente), prototype/grilling (HITL), task (o único que executa); HITL nunca é resolvido pelo agente no lugar do humano (SKILL.md:75-80); frontier = filhos abertos, desbloqueados e sem claim (SKILL.md:69). Reaproveitável: teste "fog ou ticket?".

### improve-codebase-architecture
Scan por oportunidades de deepening com subagente de contexto fresco, relatório HTML auto-contido no temp do OS com cards e diagramas antes/depois e badge Strong/Worth exploring/Speculative (SKILL.md:27,39-56); não propõe interfaces — pergunta qual candidata explorar e despacha para grilling + domain-modeling (SKILL.md:60-71). Reaproveitável: relatório HTML com Mermaid via CDN (HTML-REPORT.md).

### pr
Corpo em `## Summary` (visual) / `## Evidence` (before/after; screenshots tier-S, execução tier-A) / `## Merge Danger` (porta one-way/two-way + blast radius) (SKILL.md:12-33, 160-170); menu do "menor visual que clarifica" (SKILL.md:41-143). Créditos a Dex Horthy/Humanlayer (`CREDITS.md:1-3`).

### wizard (misc/in-progress relevantes)
`wizard`: passos só-humanos viram script bash cuja UX é resolvida por `template.sh` fixa acima do marcador `STAGES` — o agente só escreve estágios (SKILL.md:8-10); verificação estática (`bash -n`, shellcheck), nunca rodar end-to-end (SKILL.md:39-43). Outras misc: `git-guardrails-claude-code` (hook PreToolUse com exit code 2, script:3-23), `migrate-to-shoehorn` (`as` → `fromPartial()`, `as unknown as` → `fromAny()`, só em testes, SKILL.md:12, 65-95), `setup-pre-commit` (o commit final serve de smoke test dos hooks, SKILL.md:81-85), `scaffold-exercises` (linter como fonte de verdade da estrutura, SKILL.md:48-50).

## 5. Skills de produtividade (exceto grill-me/grilling)

O bucket `skills/productivity/` mistura skills só de usuário e model-invoked, sinalizado no README (`skills/productivity/README.md:5,15`).

**handoff** — "Compactar a conversa atual num documento de handoff" (`skills/productivity/handoff/SKILL.md:3`). Escreve resumo no diretório temporário do SO (`$TMPDIR`, senão `/tmp`; `%TEMP%` no Windows), nunca no workspace (`SKILL.md:8`); inclui secção "suggested skills" com as skills que o próximo agente deve invocar (`SKILL.md:10`); não duplica conteúdo já capturado noutros artefatos, referenciando por caminho/URL (`SKILL.md:12`); redige segredos/PII (`SKILL.md:14`); argumentos definem o foco da próxima sessão (`SKILL.md:16`). `agents/openai.yaml` com `allow_implicit_invocation: false` (`agents/openai.yaml:5`).

**teach** — workspace de ensino com estado: `MISSION.md`, `./reference/*.html`, `RESOURCES.md`, `./learning-records/`, `./lessons/`, `./assets/`, `NOTES.md` (`SKILL.md:12-21`). Filosofia tripartida: conhecimento (fontes de alta confiança), skills (lições interativas), sabedoria (comunidades); nunca confiar no conhecimento paramétrico antes de povoar `RESOURCES.md` (`SKILL.md:24-31`). Lições: um HTML autocontido por conceito, estilo Tufte, numerado `0001-<slug>.html`, ancorado na zona de desenvolvimento proximal (`SKILL.md:49-61`). Separa fluência vs. força de armazenamento: recuperação esforçada, espaçamento e intercalação (`SKILL.md:36-45`). Componentes reutilizados vivem em `./assets/` (`SKILL.md:65-69`). Missão vazia/vaga → interrogar antes; mudança de missão gera learning record (`SKILL.md:71-79`). Apoio: `MISSION-FORMAT.md` (uma missão por workspace, concreto sobre abstrato, `MISSION-FORMAT.md:25-31`), `GLOSSARY-FORMAT.md` (termo só entra quando o usuário o domina, `GLOSSARY-FORMAT.md:29-34`), `LEARNING-RECORD-FORMAT.md` (registos tipo ADR `0001-slug.md` com supersessão, `LEARNING-RECORD-FORMAT.md:3,5,30-36,44`), `RESOURCES-FORMAT.md` (Knowledge/Wisdom anotados, secção `## Gaps`, `RESOURCES-FORMAT.md:27-31`).

**to-questionnaire** — transforma uma decisão não respondível sozinha num questionário para outro preencher (`SKILL.md:3`). Princípio central: "grill the send, not the subject" — entrevista só sobre o envio (`SKILL.md:9`). Passo 1 num único intercâmbio: papel, expertise e relação do destinatário (`SKILL.md:12`); passo 2: decisões/fatos concretos a obter (`SKILL.md:14`); passo 3: escrever `to-questionnaire-<slug>.md` (`SKILL.md:16`). Estrutura com propósito, From/To, "como responder", secções temáticas de uma ideia por pergunta com stub de resposta e catch-all (`SKILL.md:22-53`). Perguntas mais importantes primeiro, porque assíncrono dá só uma passagem (`SKILL.md:20`).

**wait-what** — comando mínimo de reapresentação de mensagem incompreendida, em ASD-STE100 Simplified Technical English, usando a linguagem ubíqua de `GLOSSARY.md`/`GLOSSARY-MAP.md` (`SKILL.md:7`).

**writing-for-agents** — model-invocável (`SKILL.md:3`); é a meta-skill de redação de skills/AGENTS.md/CLAUDE.md. Conceitos: toda referência externa é um "context pointer" cujo texto declara o que é e lista as branches de disparo (`SKILL.md:12-14`); dois orçamentos — carga de contexto (material sempre carregado) e carga cognitiva (quando usar cada documento); material alcançado só via ponteiro escapa do primeiro (`SKILL.md:20-27`); hierarquia de informação e progressive disclosure contra "sprawl" (`SKILL.md:31-43`); cada passo termina num critério de conclusão exigente (`SKILL.md:47-52`); "leading words" ancoram comportamento com poucos tokens; pedir comportamento positivo, não negações (`SKILL.md:63-74`); poda: fonte única de verdade, caçar no-ops (`SKILL.md:78-81`). `SKILL-MECHANICS.md` documenta a escolha model- vs user-invoked e router skills (`SKILL-MECHANICS.md:7-12,20-21`).

## 6. Skills in-progress e misc

`skills/in-progress/` é o bucket beta: públicas de propósito, excluídas do plugin e do README raiz, podem mudar ou sumir; instalação via `npx skills@latest add mattpocock/skills --skill=<name>` (`in-progress/README.md:3,8`). `skills/misc/` agrupa "ferramentas que guardo mas raramente uso, não promovidas no plugin" (`misc/README.md:3,5-8`).

**loop-me** — grilling sobre specs de workflows com lente de "loops" (padrões recorrentes da vida do usuário); workflows em `workflows/*.md`; nunca mandar estrutura por checklist; preferir gatilhos de evento a agendamento e "push right" de checkpoints, com brief curto; spec pronta quando um implementador construiria sem perguntas (`SKILL.md:4-27`).

**claude-handoff** — variante específica de Claude Code: salva o handoff no temp e lança agente em background com `claude --bg --name "<nome>" -- "$(cat <arquivo>)"`, passando por arquivo para evitar expansão de shell (`SKILL.md:8-10`).

**chief-of-staff** — delegação a subagentes com contexto fresco, briefs por context pointers, wiki interligada (index.md, ingest/query/lint), regra "data + commit, nunca 'atualmente'" (`SKILL.md:11-47`), retro em ~1 de cada 5 sessões de subagentes (`SKILL.md:23`).

**perfect-docs** — três seções (Learn, Guides, Reference), um fato em exatamente um "home" com links cruzados rígidos, quick start por modo, learning graph sem ciclos (forward mention = ciclo), cinco checks de CI, Reference escrita à mão, nunca gerada (`SKILL.md:31-64`, `learn.md:9`, `reference.md:3`).

**setup-ts-deep-modules** — wire de dependency-cruiser: superfície pública = arquivos-raiz do pacote, quatro regras `error` (entry points, liberdade intra-pacote, testes só via entry points, sem ciclos), config em `.cjs` para repos `"type": "module"`; conclusão provada observando pass → fail → pass num deep import (`SKILL.md:26-31,79-87,102`).

**software-factory** — vocabulário canônico com lista _Avoid_ (task, trigger, run, runner, ticket tracker, ticket source, git host, orchestrator, observability platform); "buy services, build tasks"; três freios (checks determinísticos, review automatizado, review humano) e um trigger por vez, throttled (`SKILL.md:11-62,84`); surveys por slot datados "Surveyed 2026-10" com aviso de desatualização.

**writing-beats / writing-fragments / writing-shape** — pipeline de escrita em três fases: explore (fragmentos, proibir outline, leading word, append silencioso, `writing-fragments/SKILL.md:9-77`), estrutura (beats com grounding como máquina de estados de conceitos, um beat por vez, nunca escrever adiante, `writing-beats/SKILL.md:15-65`) e exploit (shape, pilha read-only, argumentar formatos em voz alta, `writing-shape/SKILL.md:9-77`).

**misc**: `git-guardrails-claude-code` (hook PreToolUse com exit 2 bloqueando `git push`, `reset --hard`, `clean -f`, `branch -D`, `checkout .`/`restore .`; script `scripts/block-dangerous-git.sh:3-23`; verificação com payload de teste, `SKILL.md:89-95`); `migrate-to-shoehorn` (`as Type` → `fromPartial()`, `as unknown as Type` → `fromAny()`, só em código de teste; grep → substituição → typecheck, `SKILL.md:12-118`); `scaffold-exercises` (nomenclatura `XX.YY-nome/`, linter como fonte de verdade, `pnpm ai-hero-cli internal lint`, `git mv`, `SKILL.md:10-69`); `setup-pre-commit` (detectar package manager, `.husky/pre-commit` sem shebang v9+, commit final como smoke test, `SKILL.md:17-85`).

## 7. Fluxo de ponta a ponta

O fluxo canônico é descrito pelo router ask-matt: `/grill-with-docs` → (protótipo via `/handoff` ida e volta, se precisar de resposta executável) → `/to-spec` + `/to-tickets` → `/implement` por ticket com `/clear` entre cada, ou `/implement-spec` num branch de integração; TDD e `/code-review` fecham (`ask-matt/SKILL.md:19-30`).

1. **Afiar**: `/grill-with-docs` chama a Skill tool duas vezes — "grilling" + "domain-modeling" (`grill-with-docs/SKILL.md:7`); grilling é dependência externa ao escopo deste relatório, já analisada em `pacote-metodo-report.md` §4.9. Domain-modeling atualiza GLOSSARY.md inline e aplica o teste de três condições para ADR (`domain-modeling/SKILL.md:46-72`).
2. **Especificar**: `/to-spec` não entrevista, só sintetiza; exige tracker configurado (senão manda rodar `/setup-matt-pocock-skills`); esboça seams de teste e publica com label `ready-for-agent`; sem caminhos de arquivo nem snippets, salvo snippet de protótipo que codifique decisão (`to-spec/SKILL.md:7-57`).
3. **Quebrar**: `/to-tickets` produz fatias verticais demoáveis que cabem numa janela de contexto, com arestas de bloqueio explícitas, quiz sobre granularidade antes de publicar; refactor largo usa expand–contract (`to-tickets/SKILL.md:25-66`).
4. **Implementar**: `/implement` roda "tdd" em seams pré-acordadas, com cadência de verificação (typecheck frequente, suite completa uma única vez no fim) e `code-review` ao terminar (`implement/SKILL.md:11-17`). TDD exige vermelho antes do verde, testes por interfaces públicas e refactoring fora do loop (`tdd/SKILL.md:12-37`). Para trabalho paralelizável, `/implement-spec` lê spec+tickets como grafo com "frontier", usa implementadores em worktrees sobre um branch de integração, comunicação por context pointers, e fecha com `/code-review` + PR (`implement-spec/SKILL.md:13-43`).
5. **Oncalls**: bugs/acúmulos → `/triage` (máquina de estados com 5 labels, disclaimer obrigatório em postagens, `.out-of-scope/` como memória institucional — `triage/SKILL.md:13-85`); algo quebrado → `/diagnosing-bugs` + `/retro` (`ask-matt/SKILL.md:50`). Diagnosing-bugs exige loop de feedback "red-capable, determinístico, rápido, agent-runnable" antes de qualquer hipótese, depois minimização, 3–5 hipóteses falsificáveis rankeadas e instrumentação uma variável por vez (`diagnosing-bugs/SKILL.md:20-112`). Retro classifica violações como mecânicas (viram check automático) vs. julgamento (viram regra escrita) (`retro/SKILL.md:15-23`).
6. **Esforço grande/nebuloso**: `/wayfinder` planeja sem executar, como mapa único com label `wayfinder:map`, tickets de decisão por tipo (research/prototype/grilling/task), fog of war com teste "fog ou ticket?", ≤1 ticket por sessão em "work through" (`wayfinder/SKILL.md:11-128`). Nunca faz handoff direto ao `/implement` (`ask-matt/SKILL.md:52-54`).

Restrições transversais: passos 1–3 numa janela de contexto única, sem compactar antes de `/to-tickets`, respeitando a "smart zone" (~150k) (`ask-matt/SKILL.md:38-40`); fronteira de fases usa a árvore de 5 opções "Continue primeiro, /compact por último" (`PHASE-BOUNDARIES.md:21-51`); pré-condição `/setup-matt-pocock-skills` (`ask-matt/SKILL.md:97`).

## 8. Mecanismos reaproveitáveis

1. Fronteira de fases com árvore de decisão ordenada para gerir contexto — Continue → /clear → /handoff → subagente → /compact, com /compact por último (`PHASE-BOUNDARIES.md:21-51`).
2. "Design It Twice": 3+ sub-agentes paralelos com constrangimentos de desenho diferentes e comparação opinada (`DESIGN-IT-TWICE.md:19-43`).
3. Deletion test: apagar o módulo — a complexidade concentra-se ou desaparece? (`codebase-design/SKILL.md:63`).
4. Critério de loop de feedback red-capable/determinístico/rápido/agent-runnable como gate antes de teorizar em debug (`diagnosing-bugs/SKILL.md:20-66`).
5. Teste de três condições para ADR (difícil de reverter + surpreendente + trade-off real) (`domain-modeling/SKILL.md:68-72`).
6. Spec sem caminhos de arquivo/snippets — envelhecem rápido; exceção para protótipos (`to-spec/SKILL.md:55-57`).
7. Expand–contract para refactors que não cabem numa fatia vertical (`to-tickets/SKILL.md:40`).
8. `.out-of-scope/` como memória institucional com dedupe de rejeições (`OUT-OF-SCOPE.md`, `triage/SKILL.md:82-85`).
9. Classificação mecânico vs. julgamento: violação mecânica vira check determinístico; julgamento vira regra escrita (`retro/SKILL.md:15-23`).
10. Context pointers com dois orçamentos (contexto/cognitivo): material alcançado só via ponteiro escapa da carga de contexto (`writing-for-agents/SKILL.md:20-27`).
11. **Frontier de grafo** em três camadas: tickets (`to-tickets`), implementadores (`implement-spec`), decisões (`wayfinder`).

Menções honrosas: exit code 2 em hooks como gate genérico (`scripts/block-dangerous-git.sh:3-23`); "quebre de propósito e observe falhar" como critério de setup de linter (`setup-ts-deep-modules/SKILL.md:79-87`); groundings como máquina de estados de conceitos em escrita (`writing-beats/SKILL.md:27-31`).

## 9. Limitações e lacunas

- **Quase tudo é prompt sem enforcement**: as regras (sem snippets em specs, "push right", vocabulário de codebase-design, disclaimers de triagem) dependem de o modelo obedecer ao SKILL.md; os poucos enforcements mecanizados são os checks de CI do perfect-docs (`perfect-docs/SKILL.md:56-64`), dependency-cruiser (`setup-ts-deep-modules/SKILL.md:26-31`) e o hook de git (`scripts/block-dangerous-git.sh`).
- **Dependência de infra de tracker**: to-spec, to-tickets, triage e wayfinder assumem tracker + labels configurados por `/setup-matt-pocock-skills`; sem isso, degradam ou mandam rodar o setup (`to-spec/SKILL.md:9`, `triage/SKILL.md:43`).
- **Skills ausentes do anexo (nota do rascunho, não confirmada)**: o rascunho original registrava UI.md e template.sh (wizard) como ausentes dos anexos de geração. A conferência no clone mostra que ambos existem (`skills/engineering/prototype/UI.md`, 112 linhas; `skills/engineering/wizard/template.sh`, executável) e já são citados com linha nas seções 4 e 66 deste relatório — a lacuna não se confirma. grilling, grill-me e grill-with-docs permanecem fora do escopo deste relatório (cobertos em `pacote-metodo-report.md`).
- **Bug registrado**: grill-with-docs não carrega grilling (`docs/productivity/grilling.md:72-73`).
- **Surveys datados**: software-factory cita "Surveyed 2026-10" com aviso de desatualização, sem versão nos arquivos.
- **Subjetividade residual**: smells do code-review são "judgement calls" por design (`code-review/SKILL.md:38-41`), e a agregação proíbe vencedor global — qualidade depende do prompt dos sub-agentes (limite de 400 palavras, `code-review/SKILL.md:58-74`).

## 10. O que é só documentação

Grande parte do repositório é documentação de referência, não lógica executável: os subdocs de apoio (`PHASE-BOUNDARIES.md`, `DEEPENING.md`, `DESIGN-IT-TWICE.md`, `ADR-FORMAT.md`, `GLOSSARY-FORMAT.md`, `HTML-REPORT.md`, `LOGIC.md`, `UI.md`, `tests.md`, `mocking.md`, `AGENT-BRIEF.md`, `OUT-OF-SCOPE.md`, `SKILL-MECHANICS.md`, templates de tracker, surveys de software-factory) são prosa normativa lida no momento do uso; os `agents/openai.yaml` são só metadados de interface. Na raiz, o valor documental é alto: README raiz com instalação e os quatro problemas que as skills corrigem (`README.md:109-203`), `GLOSSARY.md` com termos canônicos e alias a evitar (`GLOSSARY.md:7-29`), `SCOPE.md` como barreira de aceitação (falha observada em sessão real + alinhamento filosófico; contribuições encerradas, `SCOPE.md:7-18`) e `CLAUDE.md` com regras de manutenção do próprio repo (README/plugin/docs/ask-matt, sem em-dashes, subagentes com contexto novo — `CLAUDE.md:9-27`). Versão declarada apenas em `package.json`: `mattpocock-skills` v1.3.2 (`package.json:2-4`).

## 11. Método e conferência

Rascunho inicial gerado por GhostCLI a partir de resumos ancorados do repositório (não da leitura direta de cada arquivo linha a linha). Conferência pelo espectro: releitura de cada âncora `arquivo:linha` contra um clone raso (`git clone --depth 1`) de `github.com/mattpocock/skills` @ `793bb19`, com `grep -n`/`sed -n` para confirmar texto e número de linha, e correção in-loco de citações erradas, contagens e uma seção duplicada (fusão das partes A+B). Nada do código ou dos scripts do repositório foi executado; dependency-cruiser, husky, shellcheck etc. permanecem [SÓ-DOC]. Onde a conferência não teve como resolver a afirmação contra o código (ex.: alegações sobre comportamento em runtime, cobertura de uso real), ela já estava marcada `[SÓ-DOC]` ou `[NÃO-VERIFICADO]` no rascunho e foi mantida.

Revisão de segunda lente (contexto limpo): 32 afirmações reconferidas, 2 correções.
