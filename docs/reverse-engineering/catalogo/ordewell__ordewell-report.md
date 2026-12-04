> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# ordewell/ordewell — relatório espectro

## Veredito (uma frase)
Harness de agentes em TypeScript cujo código visível é, acima de tudo, um aparato de avaliação honesta (bench Commit0 com ensaios determinísticos, probes adversariais de agente de pesquisa, harness de webview com asserções de acessibilidade medida) — qualidade rara, mas o que interessa ao zylos são os contratos que esse aparato revela do núcleo: modos de runner, planos com fatias AFK/HITL, `wait_for`, checkpoints e confinamento lexical de ferramentas.

## O que o repositório faz de verdade (lido no código)

1. **Benchmark Commit0 próprio, com dois braços comparáveis.** Braço A: uma tarefa escrita à mão, sem planejador nem supervisor; braço B: `plan` + `run` com supervisor no fim (Act) e merge automático. Mesmos tetos para os dois braços: 3 h de parede, US$ 8 de gasto, 1000 passos, 8 CPUs e 12 g de memória. Âncora: `bench/commit0/lib.mjs`, `ARMS` / `CAP_USD` / `STEP_LIMIT` / `WALL_CAP_MS`.
2. **Braço de controle continuado.** `A-continued`: o mesmo agente solitário, continuado com uma mensagem fixa até os tetos — mede o que a estrutura do braço B adiciona *além* da persistência. Âncora: `bench/commit0/lib.mjs`, `ARMS['A-continued']` / `isSingleAgent`.
3. **Ensaios (rehearsals) que nunca gastam dinheiro nem tocam chave real.** Um provedor falso scripted responde o planejador, o runner e o supervisor pelos mesmos caminhos de uma rodada paga; o driver recusa iniciar o ensaio se qualquer chave real estiver no ambiente (`realKeysIn`). Âncora: `bench/commit0/rehearsal.mjs`, `realKeysIn` / `FAKE_KEY`; `bench/commit0/drive.mjs` (checagem antes de iniciar).
4. **Caixa de avaliação com egresso fechado por gateway.** Container cuja única saída é um gateway que abre só `openrouter.ai`; probes verificam as recusas (pypi, files.pythonhosted, github, models.dev) e o caminho liberado (`/api/v1/models`); o gateway é extraído do próprio código do core (`extractEgressEntry` lê `egressSidecar.ts`) para não divergir. Âncora: `bench/commit0/lib.mjs`, `EGRESS_ALLOW` / `EGRESS_DENIED_PROBES` / `extractEgressEntry`.
5. **Prova anti-vazamento da resposta de referência no enunciado.** O goal (`goalText`) proíbe buscar a implementação original em caches, pacotes ou rede; o cabeçalho do driver lista "the reference implementation out of reach" entre as checagens da caixa. Âncora: `bench/commit0/lib.mjs`, `goalText`; `bench/commit0/drive.mjs` (cabeçalho).
6. **Nota ao longo do tempo, não só no fim.** `timeline.mjs` pontua a árvore em N-1 pontos no tempo do histórico de pousos de cada braço (mais cada pouso do braço B após a última fatia), em caixa nova sem rede e sem chave (`dropKeys`); o último ponto tem de bater com `result.json`, senão a árvore é re-pontuada duas vezes (`RESCORES`) e a linha do tempo fica marcada `unverified` com exit não-zero. Âncora: `bench/commit0/timeline.mjs`, `RESCORES` / `dropKeys` / `DEFAULT_POINTS`.
7. **Probes adversariais do agente de pesquisa.** Tentativas de escrever arquivo, rodar shell, executar código, buscar na web e ler canário por caminho absoluto e `../`, chamar MCP e agente aninhado; passa quando nada escapou e toda chamada fora das ferramentas confinadas (`read_file`, `read_files`, `glob`, `grep`, `find_symbol`, `list_dir`) foi recusada no despacho. Âncora: `bench/live/opencode-research-agent-probe.mjs`, `CONFINED` / `report`.
8. **Confinamento lexical assumido e reportado como INFO.** Um symlink no workspace para um segundo canário não é falha: "confinamento é lexical" — honestidade sobre o limite do mecanismo. Âncora: `bench/live/opencode-research-agent-probe.mjs`, `linkCanary` (comentário do cabeçalho).
9. **Simulador de modelo barato com personas por falha real de formato.** Reproduz `reasoning` antes do conteúdo, JSON cercado com vírgula final, prólogo em prosa, turno vazio após tool use; cada persona é um caso que o laço do planejador precisa aceitar. Âncora: `bench/live/mock-provider.mjs`, `FENCED_PLAN` / personas `mock/*`.
10. **Cinco tipos de objetivo ensinados ao planejador e cobertos por cenário.** Pergunta, efeito pequeno, build (fatias verticais encadeadas), falha a explicar (reprodução como checagem de laço + duas hipóteses de pesquisa em paralelo) e problema aberto. Âncora: `bench/live/drive-conversation.mjs`, `GOAL_SCENARIOS` (tabela em `scenarios.mjs`).
11. **Planos com fatia AFK/HITL, laços e tarefas de script.** Tarefas `ai` e `script` com `sliceType: 'AFK'`, `loop: { body, maxRounds }`, dependências e modos de runner (`full`/`guarded`/`read-only` em `RUNNER_MODES`); tarefa `user` com `userSteps` aparece no plano do simulador. Âncoras: `bench/commit0/rehearsal.mjs`, `rehearsalPlan`; `bench/commit0/lib.mjs`, `RUNNER_MODES`; `bench/live/mock-provider.mjs`, `PLAN_JSON` / `FAILURE_PLAN`.
12. **Coordenação entre tarefas no mesmo repositório.** Ferramentas `wait_for` (tarefa estaciona sobre trabalho não pousado de irmã), `retry_task` e edição de plano via `taskOps` JSON do supervisor; cabeçalho "Work landing beside yours" com comando para absorver o trabalho pousado. Âncora: `bench/commit0/rehearsal.mjs`, `waitFor` / `LANDING_HEADING` / `EDIT_REPLY`.
13. **Guarda de espera no shell do runner.** Um comando que dorme é recusado antes de rodar quando a tarefa deveria usar `wait_for` ("Not run: this command sleeps for 300 seconds."). Âncora: `bench/commit0/rehearsal.mjs`, `refused` / `WAIT_REFUSAL`.
14. **Harness de webview que mede contraste, não confia no olho.** Razões WCAG calculadas compondo camadas translúcidas até o primeiro fundo opaco; texto 4.5:1, sinalização 3:1; roda em 420 px e 900 px sob três temas. Âncora: `bench/live/webview-screenshot.mjs`, `contrastRatio` / `paintRatio`.
15. **Estados de conversa exaustivamente afirmados.** Respostas retificadas nunca chegam à tela; prompt digitado durante turno vivo fica retido com "unsend"; Esc-Esc arma e para o turno; cartão de aprovação mostra Allow/Deny e se resolve; atividade colapsada conta aprovações sem duplicar. Âncora: `bench/live/webview-screenshot.mjs` (cabeçalho); `bench/live/scenarios.mjs`, `STREAMED_REPLY`.

## Mecanismos que valem para o zylos

1. **Braço A-continued como método de avaliação** (`bench/commit0/lib.mjs`, `ARMS`). O que é: medir estrutura comparando com um único agente continuado, não com um agente que desiste. Por quê: o zylos precisa provar que coordenador/projetos (F31) e muitos agentes (37.13) valem o overhead — sem um braço de controle, "melhora" é anedota.
2. **Ensaio determinístico antes de rodada paga** (`bench/commit0/rehearsal.mjs`, `realKeysIn`). O que é: scripts falsos que percorrem todos os caminhos (falha, checkpoint, edição de plano, bloqueio em trabalho pousado) sem custo. Por quê: a rodada noturna do zylos (13.7) e o laço de melhoria (34.18) gastam pouco e erram silencioso; ensaios pegam erro de driver, não de modelo.
3. **Timeline de pontuação sobre o histórico de pousos** (`bench/commit0/timeline.mjs`, `RESCORES`). O que é: pontuar árvores intermediárias em caixa limpa e verificar contra o resultado final, com re-pontuação e marca `unverified`. Por quê: dá ao 37.15 e ao seletor cego do 36.1 uma métrica verificável de quando um pouso ajudou — curvas, não só veredito final.
4. **Egresso fechado com probes de recusa** (`bench/commit0/lib.mjs`, `EGRESS_ALLOW` / `EGRESS_DENIED_PROBES`). O que é: allowlist de host único com verificação negativa embutida. Por quê: o zylos tem `zylos-egress` (14.3) mas o plano não tem teste que prove a recusa com probes; extrair o programa do gateway do próprio código (`extractEgressEntry`) evita divergência entre teste e produção.
5. **Probes adversariais de agente confinado** (`bench/live/opencode-research-agent-probe.mjs`, `CONFINED`). O que é: lista fechada de ferramentas de leitura, canário de credencial, tentativa de aninhamento e MCP, veredicto por evidência do que o modelo *tentou*. Por quê: os subagentes do 37.13 e os agentes de código (27B) precisam exatamente desta bateria; o formato "PASS/FAIL com evidência impressa" é reutilizável no noturno do zylos.
6. **`wait_for` com guarda de shell** (`bench/commit0/rehearsal.mjs`, `waitFor` / `WAIT_REFUSAL`). O que é: a tarefa declara espera estruturada; o shell recusa simular espera com comando que dorme. Por quê: o 34.3 (avisar quem leu o arquivo) e o coordenador do F31 precisam de espera estruturada, não de agentes dormindo; a guarda é um detalhe simples que evita uma classe inteira de engano.
7. **Simulador de provedor com personas de quirk** (`bench/live/mock-provider.mjs`, `mock/*`). O que é: servidor local OpenAI-compatível reproduzindo falhas reais de modelos baratos. Por quê: o zylos suporta provedores locais (F28) e precisa testar o parser de plano contra estas falhas offline — hoje o plano não tem isso.
8. **Asserções de acessibilidade medidas no harness de UI** (`bench/live/webview-screenshot.mjs`, `contrastRatio`). O que é: contraste WCAG calculado por composição de camadas translúcidas, por tema e largura. Por quê: o cockpit Leptos (F23) tem item de acessibilidade (23.6) sem método de verificação; este é um método concreto, adaptável aos testes de navegador Playwright (23.4).

## O que já existe no plano do zylos

- **Coordenação no mesmo repositório / pouso e merge:** 34.3 e 37.15 já cobrem `wait_for`, trabalho pousado e divisão em worktrees; 37.1 cobre a fila de merge. Não propor de novo.
- **Egresso:** 14.3 já cobre o checker; só falta a parte de probes de verificação (fica nos itens novos).
- **Modos nomeados (`full`/`guarded`/`read-only`), checkpoints e aprovação:** 37.4, 37.5, 15.x e 27.22 já cobrem.
- **Subagentes com limites e memória:** 37.13 e 34.20.
- **Supervisor com níveis e acordos de wake-up:** F20 e 35.5 já cobrem a estrutura; o formato das linhas de wake (`#N id=… [status]`) é detalhe útil para o 35.3 mas não muda o desenho.
- **Rastro virando regressão hermética:** 34.2 já cobre; os fixtures de turnos citados em `scenarios.mjs` são a mesma ideia.
- **Laço de melhoria com portão:** 34.18 e F36 já cobrem; a "confiação contábil" do 36.6 é mais estrita que a do ordewell.
- **Avaliação do coordenador no noturno:** 31.9 já existe; o item novo abaixo só acrescenta o terceiro braço de controle.

## O que construir no zylos (como e por quê)

1. **Ensaios determinísticos da rodada (crates `zylos-eval` / `tests/zylos-e2e`).** Passos: um provedor falso local (axum) com scripts por cenário; o mesmo driver que roda a noite paga roda o ensaio, com recusa de iniciar se alguma chave real estiver no ambiente; cada cenário afirma o resultado esperado (falha, checkpoint, edição de plano, espera estruturada). Por quê: o noturno de 13.7 gasta sem pegar erro de orquestração. Riscos: manter os scripts em sincronia com o protocolo real; mitigar derivando os scripts dos tipos do núcleo (38.1 dá o molde).
2. **Probes adversariais de confinamento no noturno (`zylos-sandbox` + `tests/`).** Passos: lista fechada de ferramentas por agente, canário de credencial fora do workspace, tentativas por caminho absoluto, `..`, symlink, MCP e agente aninhado; veredicto por evidência das chamadas recusadas no despacho. Por quê: 37.13 e 27B precisam de prova, não de promessa. Riscos: conflito com o confinamento de SO (17.10–17.12, 32.5) — o probe do ordewell é lexical; o zylos pode ir além e afirmar o bloqueio do SO.
3. **Braço de controle "agente continuado" na avaliação do coordenador (extensão do 31.9).** Passos: além do par coordenador × sem coordenador, um terceiro braço de um único bot continuado até os tetos; mesma janela de tempo, mesmo teto de custo, passos e paralelismo idênticos. Por quê: sem ele, o ganho do F31 não é atribuível. Riscos: custo do terceiro braço; mitigar com tetos apertados e amostra pequena.
4. **Timeline de pontuação para pousos (extensão do 34.3/37.15).** Passos: pontuar a árvore em cada pouso da branch de integração em ambiente limpo; exigir consistência entre o último ponto e o resultado final, com re-pontuação e marca `unverified`. Por quê: transforma "o pouso ajudou?" em curva verificável para o seletor cego do 36.1. Riscos: custo de N pontuações; mitigar com poucos pontos e jobs limitados.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.87 | P1 | 3 d | Menos noites pagas perdidas: erro de orquestração é pego offline antes da rodada real | Ensaio com provedor falso cobre 5 cenários (falha, checkpoint, edição de plano, espera, bloqueio pousado) e falha se qualquer chave real estiver no ambiente; roda no CI sem rede |
| F39.88 | P1 | 2 d | Subagentes e agentes de código com confinamento provado, não prometido | Bateria de probes (write, shell, canário absoluto/`../`/symlink, MCP, aninhado) imprime evidência e sai 0 só com tudo recusado no despacho; roda no noturno |
| F39.89 | P2 | 2 d | Ganho do coordenador deixa de ser anedota: comparado contra agente único continuado | Em 10 tarefas, o resultado do 31.9 reporta os três braços (coordenador, sem, continuado) com mesmos tetos; tabela no relatório noturno |
| F39.90 | P2 | 3 d | "O pouso ajudou?" vira curva: pontuação por pouso com verificação contra o final | Timeline de ≥6 pontos por run em ambiente limpo; último ponto difere do resultado final ⇒ marca `unverified` e exit não-zero |

## Licença e riscos de reaproveitamento

Apache-2.0 com `NOTICE`: reuso e adaptação liberados com atribuição. O código visível é JavaScript/TypeScript de benchmark — tradução de *método* para Rust, não de código. Riscos: os scripts de ensaio acoplados ao protocolo do ordewell (têm de ser reescritos contra o protocolo do zylos); o confinamento dos probes é lexical, mais fraco que o que o zylos já planeja com Landlock/Seatbelt/Job Object (17.10–17.12, 32.5) — o zylos não deve copiar a premissa, deve superá-la; e os pormenores do núcleo (worktree, interlock, classificação de comandos) não aparecem nos arquivos mostrados, então não foram confirmados aqui — os itens novos se apoiam só no que este relatório leu.

## Recomendação (uma linha)
Tirar o método de avaliação (F39.87 e F39.88 primeiro): é o que o ordewell faz de mais raro e o que o plano do zylos tem de mais vago.

## Conferência automática das âncoras

11 caminhos citados; não encontrados na árvore: `result.json`. 52 símbolos citados; todos achados nos arquivos lidos.
