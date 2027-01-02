# Runbook — o zylos cuidando dos próprios PRs (fila de merge)

## Visão Geral

Este runbook explica como o zylos abre, acompanha e faz o merge dos próprios PRs no GitHub, sem equipe de plantão: uma pessoa (o Victor) que não programa decide só os "sim" e olha os relatórios. A fila de merge vive no crate `crates/zylos-prs` e a CLI no `apps/zylos-cli/src/prs.rs`. Uma rodada da fila: confere o master, vigia o CI, separa quem pode entrar (sim ou regra aprovada), testa em lotes, faz o merge na ordem e avisa o que ficou para trás. Tudo em um clone dedicado em `<dados>/prs/repo`, nunca na pasta de trabalho da pessoa.

- Entrada: PRs abertos pelo próprio zylos ou pelo Victor (nunca de fork), contra o master.
- Saída: merges no master, relatório da rodada, avisos (Telegram ou cockpit) e PR de carimbo com CHANGELOG/TRACKRECORD.
- Configuração: `<dados>/prs/config.json` (veja `docs/fila-de-prs.md` para o modelo). Estado: `<dados>/prs/estado.json`. Token: `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`).

**Componentes**: `crates/zylos-prs/src/ciclo.rs` (rodada completa), `crates/zylos-prs/src/fila.rs` (lotes com divisão ao meio), `crates/zylos-prs/src/ci.rs` (vigia de CI), `crates/zylos-prs/src/estado.rs` (sims e gasto do dia), `crates/zylos-prs/src/git.rs` (clone e worktree da fila), `crates/zylos-prs/src/carimbo.rs` (PR de carimbo), `crates/zylos-prs/src/conflitos.rs` (conflitos simples), `apps/zylos-cli/src/prs.rs` (subcomandos `zylos prs`).

## Nível Senior

Decisões de arquitetura e por quê:

- **Trem de lotes**: o lote inteiro (padrão: 5 PRs) é testado em cima do master. Verde: todos entram na ordem. Vermelho: o lote é dividido ao meio até achar o PR culpado, que volta para o autor com o motivo; os outros seguem.
- **Carimbo separado**: os PRs não mexem em `CHANGELOG.md` nem em `docs/TRACKRECORD.md`; cada PR escreve `docs/trackrecord.d/<número>.md` e a fila abre UM PR de carimbo depois de cada lote, que junta os registros e acrescenta linhas na seção `## [Não lançado]` do CHANGELOG. Isso evita que dois PRs briguem pelo fim do mesmo arquivo.
- **Regra da árvore (54.11)**: commit novo que só mexe em arquivos de carimbo reaproveita o verde do commit anterior, sem esperar CI novo.
- **Congelamento (54.14)**: se o master fica vermelho por falha real (não passageira nem da máquina do CI), a fila congela e abre a reversão (que também precisa do sim). Quando o master volta ao verde, a fila destrava.
- **Falha de CI**: passageira (rede, runner perdido) roda de novo UMA vez; real vai para o investigador de CI vermelho (34.5); problema da máquina do CI não é culpa do código. Verde com zero testes rodados é falha ZERO-RUN (54.13).
- **Testes instáveis (54.12)**: um lote vermelho ganha exatamente uma nova tentativa só dos testes que falharam; passou, eram instáveis. Falhou de novo, os mesmos testes rodam em cada prefixo do lote e o primeiro prefixo vermelho aponta o culpado.
- **Prova do teste (85.7)**: num PR de conserto do próprio zylos (`fix/...` ou título de conserto), a fila roda só os testes novos duas vezes na pasta dela: com o conserto têm de passar; com o código de antes e os testes do PR, têm de falhar. Teste que passa sem o conserto, ou conserto sem teste novo, é recusado. Prova que não rodou (não compilou, estourou o tempo, comando ausente) conta como configuração errada e também barra. A pasta da fila volta ao commit do PR no fim, mesmo quando o teste é interrompido. A decisão fica em `crates/zylos-prs/src/prova_do_teste.rs`.
- **Conflitos**: arquivo-lista em que cada PR só acrescenta linhas (CHANGELOG, trackrecord, índices) é resolvido sozinho juntando as linhas; conflito de código ou de lógica vai para revisão/comentário, nunca é resolvido sem pessoa.
- **Sim preso ao commit**: o "sim" do Victor vale só para o commit que ele viu; push novo de outra pessoa invalida o sim. Se o próprio zylos atualiza o ramo (merge do master e conflito simples), o sim é transferido para o commit novo.
- **Custo**: investigador e revisor de conflito gastam de um teto por dia (padrão: US$ 2) registrado no estado.
- **Segurança**: só PRs do zylos ou do Victor no mesmo repositório (nunca fork); o teste do lote roda com pasta pessoal isolada e sem segredos no ambiente; todo texto que sai é mascarado (`seguranca::mascarar`); nada força push.
- Alternativa rejeitada: merge um a um sem lote — gastaria uma rodada de CI por PR; o lote com divisão ao meio acha o culpado com poucos testes.

## Nível Pleno

Subcomandos do `zylos prs` (todos existentes em `apps/zylos-cli/src/prs.rs`):

| Subcomando | O que faz |
|---|---|
| `zylos prs preparar --url https://...` | Clona o repositório na pasta da fila (uma vez), em `<dados>/prs/repo`. |
| `zylos prs rodar` | Uma rodada da fila: CI, sim/regras, lotes, merge e conferência do master. |
| `zylos prs rodar --simular` | Só mostra o que faria: sem merge, push, comentário nem rerun. |
| `zylos prs sim <numero>` | Dá o sim do Victor para o PR entrar no master, preso ao commit atual dele. |
| `zylos prs nao <numero>` | Retira o sim de um PR. |
| `zylos prs estado` | Mostra sims, merges conferidos e gasto do dia. |
| `zylos prs pre-push <remoto> <url>` | Gancho pre-push (F54.2): recusa push com caminho pessoal, id interno ou segredo. |
| `zylos prs instalar-guarda` | Instala o gancho pre-push da F54.2 no repositório da pasta atual. |

Variáveis de ambiente:

| Variável | Papel |
|---|---|
| `ZYLOS_GITHUB_TOKEN` | Token do GitHub da fila (aceita `GITHUB_TOKEN` como alternativa). |
| `ZYLOS_PRS_INTERVALO_MIN` | Intervalo entre rodadas automáticas da fila. |
| `ZYLOS_PRS_BASE` | Configuração base da fila. |
| `ZYLOS_PRS_SEGREDO_JANELA` | Segredo da janela de "sim automático" dos PRs. |
| `ZYLOS_PR_INTERVALO_MIN` | Intervalo do cuidador de PRs. |

Rotas do gateway para acompanhar de fora:

- `POST /prs/rodar` — dispara uma rodada.
- `GET /prs/estado` — estado atual da fila.
- `POST /prs/:numero/pedir` — pedir o sim para um PR.
- `POST /prs/:numero/sim-janela` — aprovar pela janela de sim.
- `POST /prs/:numero/nao` — negar um PR.

Configuração mínima do `<dados>/prs/config.json`: `repositorio` (`dono/nome`), `comando_teste` (ex.: `["cargo", "test", "--workspace"]`), `login_zylos` e `logins_victor`. Opcionais: `api`, `tempo_limite_min`, os campos da fila (`principal`, regras de merge aprovadas, limite de PRs abertos, teto de gasto, `higiene_aceitos`, `exigir_prova_do_teste`, que já vem ligado).

Solução de problemas:

| Sintoma | O que olhar |
|---|---|
| "sem configuração em...prs/config.json" | Faltou criar o arquivo; veja `docs/fila-de-prs.md`. |
| "repositorio deve ser dono/nome" | `repositorio` mal escrito no `config.json`. |
| Fila congelada no relatório | Master vermelho por falha real; a fila abre a reversão e espera o verde. |
| Sim não vale mais | Chegou push novo de outra pessoa; dar o sim de novo para o commit atual. |
| "os testes novos passam mesmo sem o conserto" (85.7) | O teste não pega o defeito. Mude o teste até ele falhar no código de antes e envie um commit novo. |
| "sem o conserto, os testes não chegaram a rodar" (85.7) | O teste usa algo que só existe no conserto, então não compila no código de antes. Escreva-o pela porta que já existia. A fila tenta de novo no dia seguinte ou no próximo commit. |
| PR barrado por higiene do diff | O PR mexe em `rust-toolchain.toml`, `.cargo/` ou cria `build.rs` fora dos caminhos em `higiene_aceitos`. |

## Nível Júnior

Passo a passo para o Victor (ou para o próprio agente zylos executando o procedimento). Cada passo diz entrada, comando e saída esperada.

**Gate 0 — primeira configuração (uma vez):**

1. Guarde o token do GitHub na variável `ZYLOS_GITHUB_TOKEN` (entrada: token pessoal; saída: variável no ambiente).
2. Crie `<dados>/prs/config.json` com `repositorio`, `comando_teste`, `login_zylos`, `logins_victor` (entrada: os dados; saída: arquivo criado).
3. Clone o repositório na fila:
`zylos prs preparar --url https://github.com/dono/nome`
Espera-se: mensagem de clone concluído e pasta `<dados>/prs/repo` criada.
4. No clone de trabalho, instale o gancho pre-push:
`zylos prs instalar-guarda`
Espera-se: mensagem de instalação; a partir daí `zylos prs pre-push` roda sozinho a cada push e recusa caminho pessoal, id interno ou segredo.

**Gate 1 — rodada manual (quando quiser ver a fila trabalhar):**

5. Rode sem efeito primeiro:
`zylos prs rodar --simular`
Espera-se: relatório em português dizendo o que a fila faria (merges, avisos, carimbo), sem mudar nada.
6. Se o relatório está de acordo, rode de verdade:
`zylos prs rodar`
Espera-se: relatório com os merges feitos (ou o motivo de cada PR ter ficado de fora) e o número do PR de carimbo, se aberto.

**Gate 2 — dar ou tirar o sim (decisão humana):**

7. Veja quem está esperando:
`zylos prs estado`
Espera-se: lista de sims dados, merges conferidos e o gasto do dia em dólares.
8. Para liberar um PR verde (o argumento é o número do PR):
`zylos prs sim <numero>`
Espera-se: confirmação de que o sim ficou preso ao commit atual do PR.
9. Para recusar (o argumento também é o número do PR):
`zylos prs nao <numero>`
Espera-se: sim retirado; o PR não entra até um novo `zylos prs sim <numero>`.

**Gate 3 — o que a fila faz sozinha (não mexer):**

10. A fila congelou? O relatório diz "congelada" porque o master ficou vermelho de verdade. Espera: a fila já abriu a reversão, que precisa do seu sim; quando o master volta ao verde, o relatório avisa que destravou.
11. Trem vermelho? A fila divide o lote ao meio, roda uma nova tentativa dos testes falhos e aponta o PR culpado; o culpado volta para o autor com o motivo e os outros entram.
12. Conflito de lista (CHANGELOG, trackrecord)? Resolvido sozinho juntando as linhas. Conflito de código? Ninguém resolve sem pessoa: o PR recebe comentário explicando (nunca resolve nem envia nada).
13. Falha passageira de CI? Roda de novo uma vez sozinha. Segunda falha: vai para o investigador e é avisada.
14. Cada lote que entra gera um PR de carimbo (junta `docs/trackrecord.d/<n>.md` no TRACKRECORD e as linhas no CHANGELOG). Esse PR é como os outros: precisa do verde e do sim/regra para o merge. Se ele não sair, o relatório diz de quais PRs, e a rodada seguinte tenta de novo.

**Escalonamento**: qualquer coisa que o relatório não explica, rode `zylos prs rodar --simular` de novo e leia o motivo citado; persistindo, veja o estado do CI no PR no GitHub. Não existe comando de depuração além destes ainda.

## Referências Cruzadas

- Código: `crates/zylos-prs/src/ciclo.rs`, `crates/zylos-prs/src/fila.rs`, `crates/zylos-prs/src/ci.rs`, `crates/zylos-prs/src/estado.rs`, `crates/zylos-prs/src/git.rs`, `crates/zylos-prs/src/carimbo.rs`, `crates/zylos-prs/src/conflitos.rs`, `crates/zylos-prs/src/seguranca.rs`, `apps/zylos-cli/src/prs.rs`.
- Modelo de configuração: `docs/fila-de-prs.md`.
- Índice geral: `docs/INDICE.md` (atualizar com `cargo xtask indice`).
- Não existe playbook pai nem workflow SOAR correspondente a este runbook ainda; quando existirem, ligue-os aqui e no `runbooks/README.md`.

## Complemento de 2026-12-25: fila de PRs, trem de merge, revisão de PR

### Como usar (passo a passo simples)

1. Veja o que cada PR aberto precisa agora, em ordem de prioridade:
`zylos-cli prs triagem`
Espera-se: a lista dos PRs abertos, cada um com o que precisa (por exemplo, CI vermelho).

2. Revise o diff da pasta atual pelos dois modelos, sem gravar estado:
`zylos-cli prs revisar`
Espera-se: os achados com gravidade. Sai com código 2 quando o portão barra.

3. Veja as medidas da fila de revisão (tempo até o 1º comentário, tempo na fila e rodadas):
`zylos-cli prs metricas`
Espera-se: as medianas da fila, por risco.

4. Responda a um achado aberto da revisão. Escolha uma das quatro respostas:
consertar, contestar, escalar ou recusar. Exemplo:
`zylos-cli prs triar <PR> <ID> <DECISAO> --motivo "o trecho citado não existe no arquivo"`
Espera-se: a resposta registrada. Contestação aceita vira lição e o achado não volta igual.

5. Se quiser que a fila só publique em certos ramos e por um tempo (46.9):
`zylos-cli prs conceder zylos/ --horas 24`
Espera-se: o id da permissão e até quando vale. `zylos-cli prs concessoes` mostra a situação,
`zylos-cli prs revogar <ID>` fecha na hora e `zylos-cli prs concessoes --desligar` volta ao jeito
de fábrica. Os detalhes estão em `docs/fila-de-prs.md`.

5. Rejeite um achado aberto que não vale. Exemplo:
`zylos-cli prs rejeitar --motivo "não é um problema real" <PR> <ID>`
Espera-se: o achado rejeitado vira lição e não volta igual.

6. Confirme a revisão de um PR pelo marcador, sem rede:
`zylos-revisao conferir --sha SHA`
Espera-se: diz se o marcador mais novo prova revisão do commit atual por 2 modelos diferentes.
Sai com 1 quando não prova.

7. Gere o comentário com o marcador de revisão:
`zylos-revisao gerar --sha SHA --revisor MODELO=VEREDITO --arquivos ARQUIVO`
Espera-se: o comentário com o marcador, pronto para o PR.

8. Confere o bloco "o que o Victor precisa olhar" no corpo de um PR:
`cargo xtask olhar`
Espera-se: todo arquivo de superfície no bloco, com explicação em linguagem simples.

9. Confere o bug em duas fases (trava e raiz) no código e no corpo do PR:
`cargo xtask travas --corpo ARQ`
Espera-se: as marcas de trava e de raiz conferidas contra o que o PR diz mitigar ou corrigir.

10. Confere o manifesto de arquivos críticos e de ações presas por SHA:
`cargo xtask manifesto`
Espera-se: arquivo crítico mudado sem o manifesto mudar junto deixa o CI vermelho.

### Comandos, variáveis e falhas

| Comando | O que faz | Quando usar |
|---|---|---|
| `zylos-cli prs triagem` | Mostra o que cada PR aberto precisa agora, por prioridade | Antes de escolher o próximo PR |
| `zylos-cli prs revisar` | Revisão local do diff `base...HEAD` pelos dois modelos; sai 2 se o portão barrar | Antes de abrir ou enviar um PR |
| `zylos-cli prs metricas` | Medianas da fila de revisão, por risco | Para ver se a fila está lenta |
| `zylos-cli prs triar <PR> <ID> <DECISAO>` | Responde a um achado: consertar, contestar, escalar ou recusar | Depois de uma revisão com achados |
| `zylos-cli prs rejeitar --motivo <MOTIVO> <PR> <ID>` | Rejeita um achado aberto; vira lição | Quando o achado não é um problema real |
| `zylos-revisao conferir --sha SHA` | Diz se o marcador prova revisão do commit atual por 2 modelos | Para conferir um PR já revisado |
| `zylos-revisao gerar --sha SHA --revisor MODELO=VEREDITO --arquivos ARQUIVO` | Escreve o comentário com o marcador de revisão | Para registrar uma revisão |
| `zylos-revisao portao --resposta ARQUIVO` | Mostra os achados de um revisor; sai 2 quando o portão barra | Para ler a resposta de um revisor |
| `cargo xtask olhar` | Confere o bloco "o que o Victor precisa olhar" no corpo do PR | Antes de pedir o sim de um PR |
| `cargo xtask travas --corpo ARQ` | Confere as fases de bug (trava e raiz) no código e no corpo | Para um PR que corrige um bug |
| `cargo xtask manifesto` | Confere arquivos críticos e ações presas por SHA | Para um PR que mexe em arquivos críticos |

| Variável | Papel |
|---|---|
| `ZYLOS_GITHUB_TOKEN` | Token do GitHub da fila (aceita `GITHUB_TOKEN` como alternativa) | 
| `ZYLOS_PRS_INTERVALO_MIN` | Intervalo entre rodadas automáticas da fila (mínimo 5; sem a variável, não roda sozinha) |
| `ZYLOS_PRS_SEGREDO_JANELA` | Segredo da janela de "sim" dos PRs, só do app de desktop |
| `ZYLOS_TELEGRAM_CHATS` | Chats que recebem o pedido de sim, com os botões |
| `ZYLOS_REVISAO_OBRIGATORIA` | Com `sim`, o check de revisão passa a ser obrigatório |
| `ZYLOS_SKILLS_DIR` | Pasta das skills, onde o assimilador grava o candidato |
| `ZYLOS_PROVA_VERIFICAR` | Marca o teste auxiliar da prova de pronto do 37.1 |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli prs revisar` sai com código 2 | O portão barrou: achado no limiar, ou não revisado com limiar | Corrija o achado ou revise de novo; não revisado nunca passa no portão |
| `zylos-revisao conferir` sai com 1 | O marcador mais novo não prova revisão do commit atual por 2 modelos | Gere um comentário novo com `zylos-revisao gerar` para o commit atual |
| Fila congelada no relatório | O master ficou vermelho de verdade | A fila abre a reversão, que precisa do sim; quando o master volta ao verde, a fila destrava |
| Sim não vale mais | Chegou push novo de outra pessoa | Dê o sim de novo para o commit atual |
| CI passa de 120 minutos na fila sem começar | Nenhuma máquina pegou o check | O check é cancelado e rodado de novo uma vez; se vencer outra vez, vira aviso e nada entra |
| Verde com zero testes rodados | O CI passou sem rodar teste nenhum | É falha ZERO-RUN: bloqueia o merge |
| Lote vermelho | Um PR do lote quebra o teste | A fila divide o lote ao meio até achar o culpado; os outros seguem |
| Teste que falhou passa na segunda tentativa | Falha passageira ou teste instável | O lote entra e o teste vai para o registro de instáveis |
| Teste que falhou falha de novo | O culpado é um PR do lote | Os testes rodam em cada prefixo do lote e o primeiro prefixo vermelho aponta o culpado |
| Bloqueador sem `caminho:linha` que confere | O revisor afirmou sem evidência | O Bloqueador vira Maior, marcado `rebaixado`; continua impedindo a aprovação |
| Revisão com a árvore errada | O revisor colou um `HEAD^{tree}` diferente do atual | A revisão é inválida e é refeita |
| Teste existente editado num PR | A mudança altera ou apaga um teste que já existia | O PR vai para revisão à parte, nunca em lote |
| `zylos-cli prs triar` não aceita a resposta | O autor tentou rebaixar a gravidade do revisor | O autor não rebaixa a gravidade; escolha consertar, contestar, escalar ou recusar |
| Laço de revisão não para | Cinco rodadas sem duas limpas seguidas | O laço pergunta ao Victor; não gira para sempre nem desfaz trabalho sozinho |
| PR de bot que afrouxa teste pede o sim | O PR afrouxa um teste | O sim é exigido antes do merge |
| PR de bot que acrescenta exceção de segurança pede o sim (90.2) | O PR pôs linha numa das listas de `crates/zylos-prs/src/excecoes.rs` | O pedido mostra a linha e o motivo escrito nela; tirar linha não pede |
| `zylos-cli prs metricas` não mostra nada | Fila desligada ou sem permissão | A seção não aparece; ligue a fila e confira a permissão |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Isso vale para os itens desta seção.
- A promoção ao núcleo por PR não tem código próprio: o cartão de aprovação e a instalação ficam no painel do cockpit e na API do gateway.
- O sim por HTTP só existe em `sim-janela`, com o segredo do cabeçalho `x-zylos-janela`. Sem ele, um agente com acesso ao gateway poderia aprovar o próprio PR.
- O sim fica preso ao commit: push novo de outra pessoa invalida o sim.
- O lote inteiro é testado em cima do master. Verde: todos entram, na ordem. Vermelho: divisão ao meio até achar o culpado.
- O trem de merge divide 1 rodada de CI pesado no topo, com `--match-head-commit`. Até 5 PRs dividem 1 rodada.
- O verde de CI vale só do commit exato: rodada mais nova vermelha veta; tentativa herdada só quando o commit novo só mexe em arquivos de carimbo.
- A fila congela quando o master fica vermelho e avisa uma vez por commit e outro na volta.
- A revisão é às cegas: o revisor só vê o diff, sem a conversa do autor. Só o revisor fecha um achado aberto.
- A segunda leitura de achados fica desligada: ela derrubou o mesmo defeito real, então fica desligada.
- As exclusões fixas por tipo de arquivo ficam ligadas; o descartado volta à parte, com o motivo.
- O revisor não usa bajulação: começa pelo erro; elogios e desculpas são proibidos.
- O laço de revisão para com 2 rodadas limpas seguidas; na 5ª rodada sem isso, pergunta ao Victor.
- A permissão de publicar vale só em prefixos de ramo, com prazo e revogação. Ramo fora dos prefixos, concessão vencida ou revogada é recusado.
- O código não oferece um comando para ligar `GitLocal.concessoes` a um chamador.
- O código não oferece um comando para medir quantos achados caem com o Bloqueador só com evidência literal.
- O código não oferece um comando para ver a fila de revisão no GitHub real.
- O código não oferece um comando para rodar a revisão conjunta do lote antes do CI.
- O código não oferece um comando para cancelar o CI parado na fila.
- O código não oferece um comando para a promoção ao núcleo por PR.
- O código não oferece um comando para a revisão com modelo real.
- O código não oferece um comando para a rodada automática no gateway.
- O código não oferece um comando para a triagem do autor na fila do PC.
- O código não oferece um comando para o laço de revisão na fila do PC.
- O código não oferece um comando para a prova de isolamento do revisor.
- O código não oferece um comando para o revisor sem bajulação.
- O código não oferece um comando para o cartão de valor de cada teste gerado.
- O código não oferece um comando para o PR auditável na fila do PC.
- O código não oferece um comando para o bloco "o que o Victor precisa olhar" no topo de cada PR.
- O código não oferece um comando para a revisão cega e evidência com identidade completa.
- O código não oferece um comando para o bug em duas fases.
- O código não oferece um comando para a severidade só pela evidência.
- O código não oferece um comando para a revisão conjunta do lote.
- O código não oferece um comando para o prazo de CI que não começa.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.9 | Revisão dupla (autor e auditor) das mudanças do próprio zylos; a discordância bloqueia | `crates/zylos-prs/src/revisao.rs` |
| F39.10 | Revisor de código com dois modelos diferentes, que recebem só o diff | `crates/zylos-prs/src/revisor_codigo.rs` |
| 33.12 | Cartão de aprovação e promoção ao núcleo por PR; painel no cockpit; instalação só com o pedido aprovado na caixa única | `apps/zylos-gateway/tests/assimilador_api.rs`, `apps/zylos-gateway/src/assimilador_api.rs`, `apps/zylos-cockpit/src/components/assimilador_panel.rs` |
| D.1 | Teste existente editado num PR vai para revisão à parte, nunca em lote | `crates/zylos-evolucao/src/trilha_d.rs` |
| 37.1 | O zylos cuida dos próprios PRs: fila em lotes com divisão ao meio, conflito de lista resolvido sozinho, vigia de CI com 1 rerun de falha passageira, merge só com o sim preso ao commit ou por regra que confere o diff, só PRs do zylos/Victor e nunca fork, reversão quando o master fica vermelho | `crates/zylos-prs/src/lib.rs`, `crates/zylos-prs/src/fila.rs`, `crates/zylos-prs/src/git.rs`, `apps/zylos-cli/src/prs.rs`, `apps/zylos-gateway/src/prs_api.rs` |
| 46.9 | Permissão de publicar só em prefixos de ramo, com prazo e revogação | `crates/zylos-prs/src/concessao.rs` |
| 48.3 | Portão de gravidade na CLI: revisão local com saída NDJSON para agentes | `crates/zylos-prs/src/portao.rs`, `crates/zylos-prs/src/bin/zylos-revisao.rs` |
| 48.5 | Triagem: lista dos PRs abertos ordenada pelo que cada um precisa | `crates/zylos-prs/src/triagem.rs` |
| 50.1 | Gravidade em cada achado (Bloqueador/Maior/Detalhe) no veredito | `crates/zylos-prs/src/achados.rs` |
| 50.2 | Sintetizador: junta achados de vários revisores, tira repetidos, padroniza | `crates/zylos-prs/src/achados.rs` |
| 50.3 | Triagem do autor por achado: consertar / contestar / escalar / recusar | `crates/zylos-prs/src/triagem_autor.rs` |
| 50.4 | Laço de revisão com parada: 2 rodadas limpas seguidas | `crates/zylos-prs/src/laco.rs` |
| 50.5 | Lentes de revisão com instruções próprias | `crates/zylos-prs/src/lentes.rs`, `crates/zylos-prs/lentes/*.md` |
| 50.7 | Duas cópias independentes do mesmo revisor, achados unidos pela 50.2 | `crates/zylos-prs/src/revisao.rs` |
| 50.9 | Prova de isolamento do revisor por marcador aleatório plantado na conversa do autor | `crates/zylos-prs/tests/prova_pronto.rs` |
| 50.10 | Revisor sem bajulação: começa pelo erro; elogios e desculpas proibidos | `crates/zylos-prs/src/achados.rs` |
| 51.6 | PR aberto pelo zylos leva no corpo o plano, o hash da evidência e o risco | `crates/zylos-prs/src/auditavel.rs`, `apps/zylos-cockpit/src/components/fila_revisao.rs` |
| 54.7 | Bloqueador de revisão só com evidência literal: `caminho:linha` conferido no arquivo | `crates/zylos-prs/src/achados.rs` |
| 54.8 | Revisor cola `HEAD^{tree}` na 1ª linha; árvore diferente = revisão inválida e refeita | `crates/zylos-prs/src/revisao.rs` |
| 54.10 | Cartão de valor de cada teste gerado | `crates/zylos-regressao/src/cartao.rs`, `crates/zylos-evolucao/tests/minerador.rs` |
| 54.11 | Trem de merge: até 5 PRs dividem 1 rodada de CI pesado no topo | `crates/zylos-prs/src/carimbo.rs`, `crates/zylos-prs/src/fila.rs` |
| 54.12 | Trem vermelho: testes que falharam rodados por prefixo para apontar o culpado | `crates/zylos-prs/src/fila.rs` |
| 54.13 | Verde de CI só do commit exato: rodada mais nova vermelha veta | `crates/zylos-prs/src/ci.rs` |
| 54.14 | Fila congela quando o master fica vermelho e avisa | `crates/zylos-prs/src/ciclo.rs` |
| 56.6 | Revisão com prova no PR: marcador oculto (veredito, revisores, commit) + check | `crates/zylos-prs/src/marcador.rs`, `crates/zylos-prs/src/bin/zylos-revisao.rs` |
| 58.3 | Bloco "o que o Victor precisa olhar" no topo de cada PR aberto pelo zylos | `crates/zylos-prs/src/olhar.rs`, `xtask/src/olhar.rs` |
| 58.9 | Revisão cega e evidência com identidade completa | `crates/zylos-prs/src/revisao.rs` |
| 58.10 | Bug em duas fases: fase 0 trava que fecha a falha + teste; fase 1 raiz | `xtask/src/travas.rs` |
| 58.13 | Severidade só pela evidência | `crates/zylos-prs/src/achados.rs` |
| 78.8 | Revisor com menos alarme falso em `crates/zylos-prs`: exclusões fixas por tipo de arquivo | `crates/zylos-prs/src/exclusoes.rs`, `crates/zylos-prs/src/releitura.rs` |
| 79.1 | Revisão conjunta do lote em `crates/zylos-prs`: antes do CI, junta os arquivos tocados por 2 ou mais PRs | `crates/zylos-prs/src/revisao_lote.rs` |
| 79.2 | Prazo para CI que não começa, em `crates/zylos-prs`: CI falso que nunca inicia é cancelado, tentado uma vez e vira aviso, sem merge | `crates/zylos-prs/src/ci_parado.rs` |

## Ver também

- [Playbook: o que entra no lote, quando congelar](../playbooks/pb-fila-de-merge.md)
- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
- [Runbook: Autoaprendizado e Evolução do zylos](rb-zylos-evolucao.md)
