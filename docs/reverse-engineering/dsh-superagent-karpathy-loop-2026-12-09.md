# dsh-superagent (DeepSeek) e "Karpathy loop": o que o zylos deve construir

Data: 09/12/2026. Código lido de verdade: dsh-superagent-prototype (~1 MB de TypeScript, 4 leituras com GPTAstra e GLM-5.3 via GhostCLI) e karpathy/autoresearch (program.md e train.py). Comparação feita contra o código do zylos no master de hoje (800fd47, mais novo que o d8f3a46 do balanço). Revisão independente: Opus 5.5 via GhostCLI. Nenhum dos dois repositórios tinha sido analisado antes.

---

## Parte 1. O que é o dsh-superagent

Protótipo de pesquisa da DeepSeek (licença MIT, TypeScript), publicado junto do artigo "Exploring Super-agent Design". É um agente de código que **fica escutando** um repositório do GitHub (e o chat Feishu). Quando uma pessoa autorizada pede algo numa issue ou num comentário, ele abre uma tarefa, trabalha numa sessão e numa pasta só dela, e responde **na mesma conversa onde o pedido foi feito**, normalmente com um PR. Um painel mostra só o que precisa de uma pessoa.

A ideia central dele é a mesma que você já pediu na F42: **gastar o mínimo de atenção humana e entregar o máximo de valor**. Ele só age quando alguém autorizado pede (ou quando uma regra escrita pela equipe permite), e só fala quando alguém precisa agir ou pode usar um resultado.

### O que o zylos já tem igual ou melhor

| Mecanismo do dsh | Equivalente no zylos |
|---|---|
| Fila durável de ações, gravada antes de executar (app/effects.ts) | Livro de efeitos idempotente da F32.4 (zylos-agente/src/efeitos.rs), mais rigoroso: trata o caso "não se sabe se aconteceu" |
| Recuperação após queda (executor/dsh.ts resume) | Execuções duráveis com checkpoint (zylos-agente/src/duravel.rs, F4) |
| Fecha PR e tarefa juntos; auto-merge só aprovado e com menos de 200 linhas | zylos-prs (F37.1) com regras de auto-merge por caminhos e linhas aprovadas por você, mais completo |
| Marcador escondido no comentário para não postar duas vezes | Já usado no reparo de CI (gateway/src/ci_repair.rs), num caso só |
| Rótulo de quem falou; nada de fora vale como aprovação | Item 42.3 da F42 (código no master, falta teste com modelo real) |
| Regras de "calar sem novidade, começar pelo resultado" | Item 42.1 da F42 (código no master, falta teste com modelo real) |
| Detectar "@zylos" num comentário do GitHub | Item 34.5 (gateway/src/ci_api.rs): só o detector existe; ninguém escuta o GitHub nem responde lá |

### O que falta no zylos: proposta F43, parte A (13 itens)

Hoje o zylos trabalha "de dentro para fora": você pede no cockpit ou no Telegram e ele faz. O que o dsh tem e o zylos não tem é o caminho "de fora para dentro": um pedido que aparece numa issue ou num comentário do GitHub vira trabalho, com controle rígido de quem pode pedir.

| Item | O que muda para você | Como (Rust, onde) | Inspirado em (dsh) | Prioridade | Esforço |
|---|---|---|---|---|---|
| **43.1** Pedidos vindos do GitHub viram trabalho | Você comenta "@zylos corrija isto" numa issue e ele faz e responde ali mesmo com o PR, sem abrir o cockpit | Completa o modo GitHub da 34.5 (que hoje só reconhece "@zylos"): módulo no gateway que consulta issues e comentários do repositório de tempos em tempos, dá a cada evento uma identificação única para nunca responder duas vezes, cria tarefa no coordenador e responde pelo zylos-prs | sources/github*.ts, poll.ts | P0 | 6-10 dias |
| **43.2** Lista de quem pode pedir, com 3 níveis por lugar | Só quem você listou gera trabalho; o resto só fica registrado. Robôs e CI nunca autorizam nada | Tabela "explícito / inferido / ignorar" por lugar (repositório, chat do Telegram, mensagem direta) | admission.ts, policy.ts machineGate | P0 | 3-4 dias |
| **43.3** Texto citado não vale como pedido | Ninguém consegue "pedir em seu nome" colando uma frase sua numa issue | A triagem só considera o texto escrito pela própria pessoa; citação e encaminhamento entram como contexto | prompts/cli.md, feishu-trigger.ts | P0 | 2 dias |
| **43.4** Credenciais isoladas para o agente | Um agente enganado por uma issue maliciosa não consegue usar seu token fora daquele repositório | Junto com o 43.1 (só faz sentido quando houver pedido de fora). Comandos gh/git do agente passam por um invólucro que só aceita caminhos do repositório da tarefa, limpa GH_TOKEN e a sua identidade, e recusa repositório com credencial própria no .git/config | infra/commands.ts, infra/environment.ts | P0 | 3 dias |
| **43.5** Modo "observar" para trabalho proativo | Antes de ligar de vez, o zylos só anota "eu aceitaria fazer isto", e você confere | Chave desligado / observar / automático, começando em observar (hoje só existe na autoevolução) | Accept mode | P1 | 2 dias |
| **43.6** Permissão reavaliada quando a regra muda | Se você tirar alguém da lista, o trabalho que essa pessoa pediu não continua sozinho | Cada tarefa guarda a regra que a autorizou; ao mudar a regra, ela é conferida de novo antes de retomar | policy.ts revalidate (mandato) | P1 | 3 dias |
| **43.7** Uma vaga sempre livre para você | Mesmo com todos os agentes ocupados, uma mensagem sua nunca fica na fila | Limite de agentes em paralelo +1 vaga só para mensagem de pessoa | executor/dsh.ts WorkerSlots | P0 | 1-2 dias |
| **43.8** Aviso de "confira antes de repetir" ao retomar | Depois de uma queda, o agente olha o que já fez (git, PR) antes de agir, e não faz nada duas vezes | Nota fixa injetada na retomada de duravel.rs | RECOVERY_NOTE | P1 | 1 dia |
| **43.9** Pedido nunca se perde em silêncio | Se a triagem de um pedido travar, ele volta para a fila até 2 vezes e depois aparece como "não atendido" | Prazo na triagem + contador | core/evals.ts expire | P1 | 2 dias |
| **43.10** Motivo da parada de cada tarefa | Você vê de relance se a tarefa espera resposta sua, revisão, está bloqueada ou falhou | Estágios por tarefa no cockpit (complementa 42.15) | app/cards.ts | P1 | 3 dias |
| **43.11** Uma tela só com "o que precisa de você" | Uma lista única: respostas pendentes, PRs para revisar, falhas, pedidos sem dono | Visão nova no cockpit que junta 43.9 e 43.10 com a caixa de aprovações (fazer depois deles) | views/overview.ts | P1 | 2-3 dias |
| **43.12** Avisos agrupados | Em vez de um aviso por evento, um aviso que substitui o anterior ainda não lido; e "PR aberto" deixa de ser motivo de aviso | Agrupar por assunto em zylos-prs/aviso.rs e nas notificações do desktop (complementa 42.1) | app/notices.ts, prompts/team/communication.md | P1 | 2 dias |
| **43.13** Detector de "sem orçamento" | Quando um modelo para por falta de saldo, o cartão diz "esperando saldo desde 10h" em vez de ficar mudo | Observa os erros de orçamento do provedor (sem confundir com 401/429) | app/retry-health.ts | P2 | 1-2 dias |

### O que não vale copiar do dsh
- **A base em TypeScript e a dependência do DeepSeek Harness**: o zylos é Rust e já tem execução durável própria.
- **Feishu**: chat chinês que você não usa.
- **O mecanismo completo de "Eval" com política versionada**: a ideia está nos itens 43.2 e 43.6; o resto duplicaria a caixa de aprovações.
- **Pasta por tarefa com comando "prepare"**: o zylos-prs já cria uma cópia separada do repositório para cada tarefa (worktree).
- **Coisas que o próprio dsh diz não ter feito**: limpeza de registros antigos e quais campos de um evento são confiáveis.

---

## Parte 2. O "Karpathy loop" (autoresearch) com o Opus 5.5

### O que é
Em março de 2026, Andrej Karpathy publicou o autoresearch (github.com/karpathy/autoresearch): um agente de código fica **a noite inteira** fazendo experimentos sozinho. São três peças:
1. **Um único arquivo que o agente pode mudar** (train.py). O arquivo que mede o resultado é proibido de mexer.
2. **Uma única nota objetiva** (val_bpb: quanto menor, melhor).
3. **Tempo fixo por experimento** (5 minutos; passou de 10, é falha).

O ciclo: muda o código, faz commit, roda, lê a nota. **Melhorou, fica; piorou, desfaz (git reset)**. Anota tudo numa tabela (commit, nota, memória, mantido/descartado/quebrou, descrição). Regra explícita de **simplicidade**: ganho minúsculo que adiciona código feio não vale; apagar código e manter a nota é vitória. E "**nunca pare**": não pergunte se deve continuar, a pessoa está dormindo.

Resultados divulgados pelos próprios autores (Fortune, 17/03/2026): Karpathy, 700 experimentos em 2 dias e 11% mais rápido no treino; Shopify, 37 experimentos numa noite e 19% de ganho; no motor Liquid da Shopify, 34% menos tempo. "Karpathy loop + Opus 5.5" é usar o Opus 5.5 como o agente que propõe as mudanças nesse ciclo. Variações que surgiram: aplicar a prompts, a agentes, a texto; e o "Bilevel Autoresearch", um **segundo laço por fora** que percebe quando o primeiro está andando em círculos (voltando sempre às mesmas ideias) e força direções novas, o que, segundo o artigo "Loop engineering" no dev.to, deu ganho 5 vezes maior com o mesmo modelo (número dos autores, não conferido). Um caso de alerta (XGBoost de tênis) mostrou o agente "trapaceando" a nota.

### Comparação com o que o zylos já tem (F33 e F36)
O laço do zylos (zylos-evolucao/src/laco.rs, F33 + F36) é **mais rigoroso** que o do Karpathy em segurança: escolha cega entre candidatos (36.1), falha do juiz não conta contra o candidato (36.2), conjunto de teste selado contra trapaça (36.3 e selo O6 da trilha D), teto de custo por laço (36.5), conferência contábil (36.6), retomada após queda (36.9) e memória de ideias vetadas (38.7 e o refletor 36.4).

Mas o laço do zylos melhora **textos** (skills, prompts) julgados por um modelo contra casos de teste. **Ele não tem** o que faz o autoresearch funcionar tão bem:

| Item | O que muda para você | Como | Prioridade | Esforço |
|---|---|---|---|---|
| **43.14** Laço de experimentos noturno sobre código com nota medida | Você escolhe um alvo ("deixe a busca do RAG mais rápida", "diminua o tamanho do instalador") e acorda com uma tabela do que foi tentado e um PR com o que melhorou | Generaliza o laço da 34.18 (que hoje só melhora o harness e as skills) para qualquer alvo medido por um número. Novo modo em zylos-evolucao: ramo próprio, um commit por tentativa, roda um comando com tempo fixo, lê um número da saída, mantém ou desfaz; tabela de resultados; PR pelo zylos-prs. Roda no runner do PC com GhostCLI (Opus 5.5 propõe, GLM revisa) | P0 | 4-5 dias |
| **43.15** Arquivos que o agente pode e não pode mexer | O agente nunca altera o teste ou a medição para "ganhar" | Reaproveita a superfície editável (36.7) e o selo O6: só os arquivos declarados podem mudar; o comando que mede fica selado | P0 (junto do 43.14) | 1 dia |
| **43.16** Regra de simplicidade na decisão | O laço prefere apagar código a empilhar remendos | O portão pesa linhas adicionadas contra o ganho; mesma nota com menos código conta como vitória | P1 | 1 dia |
| **43.17** Laço de fora que percebe quando o de dentro empacou | Quando o laço fica tentando as mesmas coisas sem ganho, ele muda de estratégia sozinho em vez de só parar | Hoje o laço para por "paciência". Novo: detectar repetição de ideias e rodadas sem ganho, então pedir ao propositor direções novas (ou trazer ideias do pesquisador proativo 33.6) | P1 | 2-3 dias |

Primeiros alvos bons para o 43.14 no próprio zylos: a lentidão do e5 no RAG (22.9), o tempo de compilação e o tamanho do instalador do desktop.

---

## Recomendação
Aprovar primeiro **43.1 a 43.4 e 43.7** (porta do GitHub aberta com segurança, cerca de 2 semanas) e **43.14 e 43.15** (laço noturno de experimentos, cerca de 1 semana). O resto entra depois, em lotes pequenos, nesta ordem: 43.8 e 43.9, depois 43.10 e 43.11, depois 43.5, 43.6, 43.12, 43.13, 43.16 e 43.17.

Fontes: github.com/deepseek-ai/dsh-superagent-prototype; github.com/karpathy/autoresearch; Fortune 17/03/2026 ("The Karpathy loop"); dev.to "The autoresearch ecosystem" e "Loop engineering".
