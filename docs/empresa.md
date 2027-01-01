# Empresa de agentes (F9)

Vários bots trabalham como uma equipe. Cada cargo tem um bot e um chefe. O chefe
quebra metas em tarefas, os cargos fazem as tarefas na ordem certa e cada execução
desconta do orçamento do mês. O que sai da empresa espera aprovação humana. No
cockpit, a aba **Projetos** mostra cada empresa como projeto: o chat com o coordenador,
a barra de conversas com o estado de cada uma (precisa de você, pronta para revisão,
trabalhando, falhou, parada, concluída) e o checklist, os cartões de decisão com a opção
recomendada marcada com ★ e o resumo do que aconteceu enquanto você estava fora. Logo
abaixo, em "Empresas", ficam o organograma, o quadro e o orçamento.

## Organograma

`~/.zylos/empresas/<nome>/empresa.toml` (ou `ZYLOS_EMPRESAS_DIR`). Há um exemplo em
`docs/exemplos/empresas/redacao/empresa.toml`.

| Campo | O que é |
|---|---|
| `nome` | Id da empresa (`a-z`, `0-9`, `-`, `_`). |
| `missao` | Vai no pedido de cada bot. |
| `orcamento_mensal_usd` | Teto do mês para a empresa inteira. |
| `cargos[].id`, `titulo`, `bot` | O cargo e o bot que o ocupa. |
| `cargos[].chefe` | A quem responde. Exatamente um cargo não tem chefe: o topo. |
| `cargos[].descricao` | O que o cargo faz (o chefe usa para distribuir as tarefas). |
| `cargos[].pulso` | Cron de 5 campos: quando o cargo acorda e pega a próxima tarefa pronta. |
| `cargos[].orcamento_mensal_usd` | Teto do mês para o cargo. |

A validação recusa:

- chefes que não existem;
- ciclos na cadeia de chefes;
- mais de um topo;
- cron inválido;
- orçamento negativo.

Os bots que ainda não existem aparecem em `bots_faltando`. Isso é só um aviso.

## Do objetivo à entrega

1. `POST /api/v1/empresas/:nome/metas {"texto": "..."}`: o bot do topo recebe a meta e a
   lista de cargos e responde com um array JSON de tarefas. Cada tarefa tem `titulo`,
   `descricao`, `cargo`, `precisa_aprovacao` e `depende_de` (posições no array). As
   tarefas entram no quadro.
2. `POST /api/v1/empresas/:nome/pulso {"ate_acabar": true}`: cada cargo com uma tarefa pronta
   (as dependências estão feitas) trabalha nela. Os cargos rodam em paralelo, até não
   sobrar tarefa pronta. Sem `ate_acabar`, roda uma rodada só. O pulso agendado
   (`cargos[].pulso`) faz o mesmo para o cargo no horário marcado.
3. Cada tarefa vira uma execução de verdade do bot do cargo. O pedido traz a meta e os
   resultados das tarefas de que ela depende. O limite `max_custo_usd` é o que resta do
   orçamento.
4. Uma tarefa com `precisa_aprovacao` vai para `aguardando`. Ela só conta como feita depois
   de `POST .../tarefas/:id/decidir {"aprovar": true}`.

As situações de uma tarefa são `aberta`, `fazendo`, `aguardando`, `feita`, `falhou` e
`recusada`. Uma tarefa que falhou pode ser trabalhada de novo.

## Orçamento

Cada execução lança o custo em `gastos.json`, no mês corrente (UTC) e no cargo. Antes de
trabalhar, o gateway confere o teto da empresa e o do cargo. Quando um deles acabou,
responde `402 orcamento-esgotado` e anota o motivo na tarefa.

## API

| Método e caminho | O que faz |
|---|---|
| `GET/POST /api/v1/empresas` | Lista e cria (corpo JSON ou `{"toml": "..."}`). |
| `GET/PUT/DELETE /api/v1/empresas/:nome` | Lê (inclui o TOML), grava, apaga. Apagar move a pasta para `.apagadas/`. |
| `GET /api/v1/empresas/:nome/quadro` | Organograma, cargos com o gasto do mês, metas, tarefas e contagem. |
| `POST /api/v1/empresas/:nome/metas` | O chefe planeja a meta. |
| `POST /api/v1/empresas/:nome/tarefas` | Tarefa avulsa `{titulo, descricao, cargo, precisa_aprovacao, depende_de}`. |
| `POST /api/v1/empresas/:nome/tarefas/:id/trabalhar` | Faz a tarefa agora (`{"esperar": false}` responde `202` e roda em segundo plano). |
| `POST /api/v1/empresas/:nome/tarefas/:id/decidir` | `{aprovar, motivo}` para uma tarefa em `aguardando`. |
| `POST /api/v1/empresas/:nome/pulso` | `{ate_acabar, cargo}`. |
| `POST /api/v1/empresas/:nome/contratar` | Contratar num clique: `{persona, cargo?, titulo?, chefe?, pulso?, orcamento_mensal_usd?, bot?, provedor?, modelo?}`. Cria o bot da persona se ainda não existe (padrão: `provedor = "padrao"`, o modelo padrão da instalação; criar bot pede quem administra a instalação) e o cargo abaixo do chefe geral. Cargo repetido ganha sufixo (`pesquisador-2`). |
| `GET /api/v1/empresas/:nome/relatorio[?ate=RFC3339]` | Relatório dos 7 dias até `ate` (padrão: agora): feitas, esperando aprovação, falhas, gasto da semana por cargo contra o orçamento, avanço de cada meta e o `markdown` pronto. |
| `GET /api/v1/empresas/:nome/relatorios` | Os relatórios semanais gravados. Toda segunda, a partir das 8h, o gateway grava o da semana que passou em `relatorios/AAAA-Wss.md`. |

## Catálogo de personas

Há 50 perfis prontos em `crates/zylos-empresa/src/personas.rs`, de pesquisa, escrita,
marketing, engenharia, dados, finanças, gestão, atendimento, pessoas, jurídico, design,
educação e operações. Todos os textos foram escritos para o zylos (nenhum foi copiado de
outro catálogo) e valem sob a licença do projeto; cada item da lista traz `origem` e
`licenca`. No cockpit, com uma empresa aberta, o botão "Contratar" de cada persona cria o bot
e o cargo de uma vez. Cada perfil tem:

- o `ALMA.md`;
- as ferramentas sugeridas;
- um dataset mínimo de avaliação, no formato do F5.

| Método e caminho | O que faz |
|---|---|
| `GET /api/v1/personas` | O catálogo. |
| `GET /api/v1/personas/:id` | A alma e o dataset de avaliação. |
| `POST /api/v1/personas/:id/instalar` | `{nome?, provedor, modelo}` cria o bot em `~/.zylos/bots/<nome>/`. Não sobrescreve um bot que já existe. A resposta traz o dataset, para avaliar o bot em `/api/v1/avaliacoes` antes de colocá-lo num cargo. |

Persona instalada, contratada ou criada com o projeto entra "em prova" (C13): a tela Avatares mostra o nome dela com "em prova, 0 de 3 aprovações" e a marca some no terceiro 👍 dado a uma resposta dela no chat. É só um aviso para a pessoa acompanhar o bot novo: nada é bloqueado. Quem já existia antes, e bot criado à mão, não entra em prova. `GET /api/v1/bots` traz o andamento em `em_prova`.

## Enxame

| Método e caminho | O que faz |
|---|---|
| `POST /api/v1/enxame/votacao` | `{bots, pergunta, juiz?}`: de 1 a 9 bots respondem em paralelo. Sem juiz, vence a resposta mais repetida (comparada sem diferença de maiúsculas, espaços e pontuação nas pontas). Com juiz, ele escolhe pelo número e explica. |
| `POST /api/v1/enxame/debate` | `{tema, a: {bot, lado}, b: {bot, lado}, juiz, rodadas}`: os dois lados se respondem por 1 a 4 rodadas e o juiz conclui. |

As duas respostas trazem o custo total.

## Projeto: a empresa com chat (F31, em construção)

Desde a F31 toda empresa também é um projeto, no jeito dos projetos do Claude Code. O chefe
geral é o **coordenador**: conversa com você no chat do projeto, responde sozinho o que é
rápido e abre **conversas** (tarefas do quadro, cada uma com sua execução) para o que dá
trabalho. Cada conversa mostra um estado: na fila (só está no plano), trabalhando, precisa de você, pronta para revisão,
concluída, falhou, parada ou arquivada. Arquivar (31.12) só tira da vista a conversa que já
parou; desarquivar devolve o estado que ela tinha.

Arquivos novos na pasta da empresa (o núcleo está em `zylos-empresa::projeto`, a API em
`/api/v1/projetos` e o coordenador em `zylos-gateway::coordenador`; a aba Projetos chega
num próximo lote):

| Arquivo | O que guarda |
|---|---|
| `empresa.toml` | Ganha `instrucoes` (valem para toda conversa), `pastas` (pastas e repositórios ligados) e `sem_worktree` (desliga a cópia git por conversa) |
| `worktrees/<id>/` | A cópia git (worktree) de cada conversa, quando uma das `pastas` é um repositório |
| `chat.jsonl` | O chat do projeto e de cada conversa, uma mensagem por linha |
| `cartoes.json` | Cartões de decisão: pergunta, 2 a 4 opções, uma recomendada; só a pessoa escolhe |
| `avisos.json` | Avisos que esperam enquanto você está fora; viram um só resumo quando você volta |
| `agenda.json` | Quando o coordenador marcou para voltar (`projeto.acordar_em`), com tentativas e último erro |
| `memoria/<assunto>.md` | Memória do projeto, um arquivo por assunto, até 4 KB cada |

Empresas criadas antes da F31 abrem sem mudança: os campos novos são opcionais.

### API dos projetos

| Rota | O que faz |
|---|---|
| `GET /api/v1/projetos` | Os projetos, com as conversas contadas por estado e os cartões abertos |
| `POST /api/v1/projetos` | O formulário (31.13): `{titulo, objetivo, coordenador?, equipe, orcamento_mensal_usd?, instrucoes?, pastas?, fuso?}`. Instala os bots que faltam e devolve `{nome, bots_criados}` (409 se o projeto existe, 422 com os problemas) |
| `GET /api/v1/projetos/:nome` | O projeto, as conversas (estado e checklist), os cartões abertos e o índice da memória; `?estado=`, `?concluidas=false` e `?arquivadas=false` filtram as conversas |
| `GET /api/v1/projetos/:nome/biblioteca` | Os arquivos do projeto, com a mensagem e a conversa de onde cada um veio (31.10) |
| `GET /api/v1/projetos/:nome/agenda` | O que está agendado (31.11): retornos do coordenador, lembretes das conversas, pulso dos cargos, fluxos com agenda e gatilhos das pastas do projeto (estes só para quem administra) |
| `DELETE /api/v1/projetos/:nome/agenda/:id` | Cancela um retorno do coordenador |
| `GET/POST /api/v1/projetos/:nome/chat` | Mensagens; `?conversa=principal` (padrão), `todas` ou o número da conversa |
| `GET/POST /api/v1/projetos/:nome/cartoes` | Cartões; `?abertos=true`; abrir pede papel que executa |
| `POST /api/v1/projetos/:nome/cartoes/:id/escolher` | `{opcao}`; só a pessoa, com papel que aprova, e uma vez só |
| `POST /api/v1/projetos/:nome/cartoes/:id/fechar` | Retira o cartão, ou registra `{opcao}` dita em palavras |
| `POST /api/v1/projetos/:nome/conversas/:id/parar` | `{lembrar_em?}` (RFC 3339): a conversa volta sozinha na hora marcada |
| `POST /api/v1/projetos/:nome/conversas/:id/retomar` | Volta a conversa parada |
| `POST /api/v1/projetos/:nome/conversas/:id/renomear` | `{titulo}` (1 a 80 caracteres) |
| `POST /api/v1/projetos/:nome/conversas/:id/concluir` | Resolve a conversa que já parou (409 se ainda trabalha); a cópia git sem mudança é apagada com o ramo |
| `POST /api/v1/projetos/:nome/conversas/:id/arquivar`, `.../desarquivar` | Tira da vista a conversa que já parou (409 se ainda trabalha ou espera você) e a devolve como estava |
| `POST /api/v1/projetos/:nome/conversas/:id/ajustar` | `{modelo?, esforco?}`: modelo e esforço (`baixo`: 8 voltas e 3 min; `medio`: 15 voltas; `alto`: os limites do bot) da próxima execução; texto vazio volta ao do bot (422 se inválido) |
| `POST /api/v1/projetos/:nome/conversas/:id/voltar` | `{passo, mensagem?}`: a conversa volta ao checkpoint daquele passo (o mais próximo abaixo) e continua dali numa execução nova, com a mensagem nova se houver (409 se ainda trabalha). Os arquivos não voltam |
| `GET/PUT /api/v1/projetos/:nome/ordens` | As ordens permanentes (`manter`, `resumo`, `limite_usd`, `pausada`); PUT muda só o que veio |
| `GET /api/v1/projetos/:nome/memoria`, `GET/PUT/DELETE .../memoria/:assunto` | Memória do projeto, um arquivo por assunto |
| `POST /api/v1/projetos/:nome/presenca` | Marca que você está olhando; se estava fora há 30 minutos ou mais, devolve o resumo dos avisos |
| `GET /api/v1/projetos/:nome/eventos` | SSE: `mensagem`, `cartao`, `conversa`, `aviso` e `memoria` assim que mudam |

### O coordenador

O coordenador é o bot do cargo no topo. Ele não fica rodando: acorda quando você escreve no
chat principal, quando uma conversa muda de estado (precisa de você, terminou, falhou) e
quando você responde um cartão. O que chega enquanto ele trabalha entra junto na volta
seguinte; nunca há dois coordenadores do mesmo projeto ao mesmo tempo. A resposta final de
cada volta aparece no chat (se ele responder só `(sem resposta)`, nada aparece).

A cada volta ele recebe as instruções do projeto, a memória, a lista de conversas com o
estado, o fim do chat e o que aconteceu. Só ele tem estas ferramentas:

| Ferramenta | O que faz |
|---|---|
| `projeto.abrir_conversa` | Cria a conversa (tarefa do quadro) com um cargo e põe para rodar, sem esperar |
| `projeto.planejar` | Põe tarefas no plano sem abrir nenhuma; as ordens permanentes abrem as próximas |
| `projeto.ordens` | Mostra ou muda as ordens permanentes |
| `projeto.mandar_recado` | Pede para mandar um texto a outro projeto seu; só chega com o seu sim no cartão |
| `projeto.mensagem_conversa` | Manda mensagem a uma conversa que já parou; ela volta com o histórico |
| `projeto.listar_conversas`, `projeto.ler_conversa` | Estado, checklist, resultado e últimas mensagens |
| `projeto.decidir` | Abre um cartão: 2 a 4 opções, uma recomendada; só você escolhe |
| `projeto.memoria.ler`, `projeto.memoria.gravar` | Memória do projeto, um arquivo por assunto |
| `projeto.lembrete` | Põe a conversa de lado até uma data |
| `projeto.acordar_em` | Marca quando o coordenador volta a olhar o projeto, com o motivo |
| `projeto.concluir` | Marca a conversa como concluída |
| `projeto.renomear_conversa` | Troca o título quando o objetivo da conversa mudou |
| `projeto.ajustar_conversa` | Troca o modelo (do mesmo provedor do bot) ou o esforço de uma conversa; vale na próxima execução dela |
| `projeto.propor_licao` | Propõe uma lição da construção para o caderno (90.3); só entra se você aprovar na tela da Evolução |
| `projeto.propor_memoria` | Propõe o texto novo de um assunto da memória num cartão com a diferença; só muda se você aplicar |
| `projeto.perfil` | Grava fatos fixos seus (fuso, idioma, linguagem, editor, formato de resposta) no perfil do projeto, com a execução de origem; valor com cara de senha é recusado |
| `projeto.aparelhos` | Lista os Android ligados (USB ou adb por Wi-Fi); o serial vai em `projeto.abrir_conversa {aparelho}` |
| `projeto.conectores` | Diz quais conectores (Slack, Notion, Linear, GitHub) estão ligados |
| `projeto.sugerir_conector` | Abre um cartão pedindo para você ligar um conector que falta (um por conector) |

As conversas têm poucas ferramentas do projeto: `projeto.listar_conversas`,
`projeto.falar_com_coordenador` (a mensagem aparece no chat principal e acorda o
coordenador), `projeto.falar_com_conversa` (para outra conversa: se ela trabalha, entra no
próximo passo dela; se parou, fica no chat dela e o coordenador decide se ela volta),
`projeto.acompanhar_pr`, `projeto.conectores` e `projeto.sugerir_conector`. Elas não abrem
conversas, não decidem pelo projeto e não mexem na memória.

**Ordens permanentes (F79.10).** Diga ao coordenador, por exemplo, "mantenha 3 conversas
abertas e me avise só no fim". Quando uma conversa acaba, a próxima do plano começa sozinha, e
sai um resumo só quando todas acabam. "Pare de abrir" pausa, e um limite de gasto também para.
Se uma conversa não consegue começar, as ordens pausam e o chat diz por quê.

**Modelo por papel (F79.11).** No `empresa.toml`, cada papel tem os modelos em ordem de
preferência; se o primeiro cai, vale o seguinte. Quem escreveu na conversa nunca a revisa.

```toml
[modelos]
escrever = ["modelo-a", "outro-provedor/modelo-b"]
revisar = ["modelo-c", "modelo-d"]
auditar = ["modelo-e"]
simples = ["modelo-f"]
```

**Antes de desistir (F79.12).** A conversa que falha ou diz que não conseguiu procura nos
relatórios da biblioteca, na memória e no registro do projeto. Se acha algo parecido, tenta mais
uma vez, só uma, e cita a fonte. Cancelamento, falta de orçamento e provedor fora do ar não
contam.

**Recado entre projetos (F79.13).** Só o texto do cartão atravessa, e ele chega marcado como
informação de fora. Os dois projetos são da mesma pessoa, então um sim vale para mandar e receber.

**Regra de silêncio.** Quem volta ao projeto lê por cima, então cada mensagem do
coordenador precisa valer a atenção. Depois de 2 mensagens dele no chat principal sem a
pessoa responder, ele só fala de novo com um resultado, um bloqueio ou uma pergunta (senão
responde "(sem resposta)", que não vai para o chat). Se a pessoa escreveu há mais de 30
minutos, as respostas ficam em até 80 palavras.

**Curador de memória (volta noturna).** Uma vez por dia, a partir de
`ZYLOS_CURADOR_HORA` (padrão 3 h, no fuso da máquina), cada projeto que teve novidade no
chat acorda o coordenador para revisar a memória. Ele propõe cada mudança com
`projeto.propor_memoria`: um cartão mostra a diferença (`-` sai, `+` entra) e nada muda até
você aplicar. Aplicar guarda a versão anterior em `memoria/.historico/`; nada é apagado.
Fatos fixos seus (fuso, idioma, linguagem preferida) vão para o perfil do projeto
(`perfil.db` na pasta dele) com `projeto.perfil`, cada um com a execução de onde veio, e
entram no pedido do coordenador como o bloco "## Perfil" (F39.16).

**Aparelho por conversa.** Aberta com `aparelho` (um serial do `adb`), a conversa usa as
ferramentas `mobile.*` naquele Android (`adb -s <serial>`), e outra conversa pode usar
outro aparelho ao mesmo tempo. Só vale se o bot da conversa já pode usar `mobile.*`.

**Depois de reiniciar o zylos**, as conversas que estavam trabalhando ou esperando você
voltam com as ferramentas do projeto, a cópia git e o aparelho delas, e o coordenador
volta a ser acordado quando elas terminam.

Cada conversa tem um vigia: ele copia o plano da execução para o checklist e, no fim, o
resultado, o custo e a situação para a tarefa. Se você está fora, o aviso espera para o
resumo. Escrever numa conversa que já parou faz ela voltar a trabalhar; escrever numa
conversa que ainda trabalha entra como orientação no próximo passo dela, sem parar
(`POST /api/v1/execucoes/:id/orientar` faz o mesmo para qualquer execução).

Quando o agente de uma conversa pergunta com `humano.perguntar` dando opções
`{rotulo, consequencia}` e uma `recomendada`, a pergunta vira cartão no projeto e ele segue
na recomendada; se você escolher outra, a escolha chega a ele no próximo passo. Com
`sem_volta`, ele espera: o cartão sai marcado e a sua escolha responde a pergunta. Os gastos do
coordenador e das conversas entram no orçamento do cargo de cada um.

### O relógio dos projetos

A cada 20 segundos o gateway confere os projetos:

- **Despertares** (`projeto.acordar_em`): quando a hora chega, o coordenador acorda com o
  motivo que deixou. A marca fica em `agenda.json`, então vale depois de reiniciar. Se ele
  não puder trabalhar (provedor fora, sem bot, orçamento), tenta de novo com recuo de 1, 2,
  4... minutos, até 4 h entre tentativas, e desiste depois de 10. Na primeira falha e quando
  desiste, o chat recebe um aviso.
- **Lembretes das conversas** (`projeto.lembrete`): a conversa volta para a lista na hora e o
  coordenador fica sabendo.
- **Conversas travadas**: uma conversa em andamento cuja execução sumiu (o zylos reiniciou)
  ou que está sem novidade há 30 minutos (`ZYLOS_CONVERSA_TRAVADA_MIN`) acorda o
  coordenador, uma vez por travamento, para ele destravar (mensagem, cartão ou concluir).
  Esperar uma pessoa não conta como travada.
- **PRs das conversas**: quando uma conversa abre um PR (`github.abrir_pr`) ou liga um com
  `projeto.acompanhar_pr {url}`, o relógio olha o PR no GitHub a cada 5 minutos
  (`ZYLOS_PR_INTERVALO_MIN`; token em `ZYLOS_GITHUB_TOKEN` ou `GITHUB_TOKEN`). CI que
  falhou, CI que voltou a passar, mudanças pedidas, aprovação, fundido e fechado viram uma
  linha no chat da conversa e acordam o coordenador, que manda consertar ou conclui. A
  conversa mostra o selo do PR na aba Projetos.
- **Check-ins**: o coordenador manda um check-in curto no chat principal sem gastar modelo. Ele segue a tabela de `zylos_empresa::checkins` (F35.5). Nunca saem dois em menos de 20 horas. Sai imediato quando há falha nova desde o último ou um pedido esperando a pessoa há mais de 4 horas. Fica em silêncio em projeto sem tarefa aberta e parado há 7 dias. É diário nos 3 primeiros dias. Passa a ser semanal depois disso. O primeiro sai 20 horas depois de o projeto nascer. Com o Telegram ligado e a pessoa fora do projeto, o check-in vai também para o Telegram. O estado fica em `checkins.json`. Desliga tudo com `ZYLOS_CHECKINS=0`.
- **Resumo de quem está fora**: com o Telegram ligado (`ZYLOS_TELEGRAM_CHATS` listando os
  chats), os avisos que esperam viram um resumo no Telegram depois de 10 minutos sem aviso
  novo (`ZYLOS_RESUMO_QUIETO_MIN`). Cada aviso vai uma vez; quando você volta ao projeto, o
  resumo completo continua em `POST /presenca`.
  Os avisos de todas as conversas (bots) do projeto saem juntos num aviso só. Lote só com
  coisas simples (concluído, pronto para revisão) sai pronto, sem modelo; com algo que
  precisa de você ou falhou, o modelo barato do coordenador (`[modelos] resumo` do bot do
  chefe) reescreve o resumo em até 3 linhas, começando pelo que precisa de você, sem
  acrescentar fato (F61.8). Sem esse modelo, com erro, demora de 30 s ou resposta longa, vai
  o resumo pronto.

**Cópia git por conversa.** Quando uma das `pastas` do projeto é um repositório git, cada
conversa ganha na primeira execução uma cópia própria (`git worktree`) em
`worktrees/<id>`, no ramo `zylos/<projeto>/conversa-<id>`. As ferramentas de arquivo e de
shell da conversa ficam presas nessa cópia, e escrever nela não pede aprovação (é
descartável). O repositório original não muda até alguém juntar o ramo. Ao concluir, a
cópia sem nenhuma mudança some com o ramo; com mudança, fica para a pessoa revisar.

No **desktop**, o ícone da bandeja acende quando algum projeto espera você (conversas que
precisam de você mais cartões abertos), o menu ganha "Projetos esperando você" e chega uma
notificação quando esse número cresce. Tudo abre o projeto na aba Projetos, assim como o
link `zylos://projeto/<nome>`.

Todo cartão aberto também vai para a **caixa única de aprovações** (ferramenta
`projeto.cartao`, "bot" `projeto <nome>`). Lá, aprovar escolhe a opção recomendada, ou a de
`{"decisao": "aprovar", "opcao": N}` em `POST /api/v1/aprovacoes/:id/decidir`, e negar retira
o cartão. Se o Telegram estiver ligado com `ZYLOS_TELEGRAM_CHATS` listando os chats, o cartão
chega lá com um botão por opção (a recomendada com ★), e tocar num botão responde o cartão.
Respondido num lugar, o pedido sai da caixa. O Telegram só recebe cartões da instalação
(tenant local), e com `*` não manda cartão a ninguém.
