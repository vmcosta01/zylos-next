# Empresa de agentes (F9)

Vários bots trabalham como uma equipe. Cada cargo tem um bot e um chefe. O chefe
quebra metas em tarefas, os cargos fazem as tarefas na ordem certa e cada execução
desconta do orçamento do mês. O que sai da empresa espera aprovação humana. No
cockpit, a aba **Empresas** mostra o organograma, o quadro e o orçamento.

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
trabalho. Cada conversa mostra um estado: trabalhando, precisa de você, pronta para revisão,
concluída, falhou ou parada.

Arquivos novos na pasta da empresa (o núcleo já está em `zylos-empresa::projeto`; a API, as
ferramentas do coordenador e a aba Projetos chegam nos próximos lotes):

| Arquivo | O que guarda |
|---|---|
| `empresa.toml` | Ganha `instrucoes` (valem para toda conversa) e `pastas` (pastas e repositórios ligados) |
| `chat.jsonl` | O chat do projeto e de cada conversa, uma mensagem por linha |
| `cartoes.json` | Cartões de decisão: pergunta, 2 a 4 opções, uma recomendada; só a pessoa escolhe |
| `avisos.json` | Avisos que esperam enquanto você está fora; viram um só resumo quando você volta |
| `memoria/<assunto>.md` | Memória do projeto, um arquivo por assunto, até 4 KB cada |

Empresas criadas antes da F31 abrem sem mudança: os campos novos são opcionais.

### API dos projetos

| Rota | O que faz |
|---|---|
| `GET /api/v1/projetos` | Os projetos, com as conversas contadas por estado e os cartões abertos |
| `GET /api/v1/projetos/:nome` | O projeto, as conversas (estado e checklist), os cartões abertos e o índice da memória |
| `GET/POST /api/v1/projetos/:nome/chat` | Mensagens; `?conversa=principal` (padrão), `todas` ou o número da conversa |
| `GET/POST /api/v1/projetos/:nome/cartoes` | Cartões; `?abertos=true`; abrir pede papel que executa |
| `POST /api/v1/projetos/:nome/cartoes/:id/escolher` | `{opcao}`; só a pessoa, com papel que aprova, e uma vez só |
| `POST /api/v1/projetos/:nome/cartoes/:id/fechar` | Retira o cartão, ou registra `{opcao}` dita em palavras |
| `POST /api/v1/projetos/:nome/conversas/:id/parar` | `{lembrar_em?}` (RFC 3339): a conversa volta sozinha na hora marcada |
| `POST /api/v1/projetos/:nome/conversas/:id/retomar` | Volta a conversa parada |
| `GET /api/v1/projetos/:nome/memoria`, `GET/PUT/DELETE .../memoria/:assunto` | Memória do projeto, um arquivo por assunto |
| `POST /api/v1/projetos/:nome/presenca` | Marca que você está olhando; se estava fora há 30 minutos ou mais, devolve o resumo dos avisos |
