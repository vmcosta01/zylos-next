# android_world — ponte de avaliação

Roda as 116 tarefas do [android_world](https://github.com/google-research/android_world)
(Apache-2.0) com o agente do zylos e grava uma linha JSONL por tarefa.

## Como rodar

```sh
cargo run -p zylos-ferramentas --example android_world -- --url http://127.0.0.1:5000 --saida resultados.jsonl
```

Opções: `--limite N` (só os primeiros N nomes), `--indices N` (índices
`0..N` de cada tarefa; padrão 1, só o 0), `--prazo-segundos N` (padrão 600),
`--binario` (padrão `zylos`), `--bot` (o bot que cumpre as tarefas), `--aparelho` (texto do aparelho no prompt).
As tarefas saem espalhadas entre os apps (de 7 em 7 na lista deles), para um placar parcial valer.
A URL só pode ser loopback: o servidor fala com o emulador local.

O servidor deles é HTTP: `GET /health`, `POST /reset?go_home=true`,
`GET /suite/task_list?max_index=-1`, `GET /suite/task_length?task_type=X`,
`POST /task/initialize?task_type=X&task_idx=N`, `GET /task/goal?task_type&task_idx`,
`GET /task/score?task_type&task_idx`, `POST /task/tear_down?task_type&task_idx`.

## Formato do JSONL

Uma linha por tarefa, gravada na hora (retomar pula o que já tem linha com
estado `ok` ou `falhou` e repete a `invalida`):

```json
{"tarefa":"...","indice":0,"nota":1.0,"segundos":12.3,"custo_usd":0.25,"estado":"ok"}
```

- `nota`: número ou `null` (sem nota = inválida).
- `estado`: `"ok"` (nota >= 1), `"falhou"` (nota < 1) ou `"invalida"`
 (a preparação ou o agente quebrou, e não houve nota). Prazo estourado não é inválida: a nota sai do
 jeito que o aparelho ficou.
- `custo_usd`: `null` quando o modelo não tem preço conhecido ou o prazo estourou.
- `erro`: presente quando algo falhou.

O resumo em Markdown vai para stdout: total, taxa de acerto sobre as
válidas, inválidas à parte, custo total e a lista das que falharam.

## Formas das respostas

Conferidas no servidor deles (commit `55ddaf5e`): `{"task_list":[...]}`, `{"length":2}`,
`{"goal":"..."}` e `{"score":1.0}`. A leitura fica em três funções puras do exemplo
(`nomes_de`, `objetivo_de` e `nota_de`); forma desconhecida é erro claro.

25 das 116 tarefas são perguntas. Antes da nota, a ponte entrega a resposta final do agente por
`POST /execute_action` com `{"action_type":"answer","text":"..."}`; sem isso, a nota delas é 0. Nas outras
tarefas, a resposta só aparece como aviso na tela e não entra na nota.

## Placar de 28/12/2026

Medido entre 26 e 28/12, num Android simulado do próprio android_world (commit `55ddaf5e`) no Windows, com a
versão do zylos anterior ao toque longo. Modelo `claude-sonnet-5-5` pela GhostCLI, até 60 passos, 1500 s por
tarefa e 300 s por pedido ao modelo, com o classificador de injeção ligado. O bot só recebeu a mesma linha de
personalidade em todas, sem nenhuma dica sobre os apps.

| Conta | Certas | Tarefas | Taxa |
| --- | --- | --- | --- |
| Principal: a repetição entra no lugar da nota inválida | 68 | 108 | 63,0% |
| Principal, sem as 9 tarefas que dependem do leitor de tela do teste | 68 | 107 | 63,6% |
| Primeira nota de cada tarefa, com os defeitos do teste | 69 | 116 | 59,5% |

O placar principal é parcial: 8 das 116 tarefas ainda esperam repetição, todas das que dependem do leitor de
tela do teste. A segunda linha tira só uma tarefa das 108, porque só uma dessas nove já foi repetida.

**O que foi repetido, e por quê.** Erro do zylos não se repete. Só voltaram três grupos, cada um por um critério
igual para todas as tarefas, tenham tirado 0 ou 1: as que ficaram sem nota por falha do servidor ou da memória; as que bateram
no prazo com média acima de 20 s por pedido ao modelo (uma); e as que tiram a nota da tela pelo
leitor de acessibilidade do teste (nove). O critério do segundo e o do terceiro grupo foram escritos durante a
medição, depois de ver as notas. Por isso a terceira linha da tabela mostra a conta sem repetição nenhuma.

**Defeitos do teste corrigidos durante a medição**, no servidor de fora do repositório deles, sem mudar a regra da nota:

- a resposta com aspas ou `<` derrubava o aviso na tela, e o servidor devolvia erro 500;
- o zylos lê a tela com o `uiautomator`, e o Android desliga os outros serviços de acessibilidade enquanto isso.
  O leitor que o teste usa para dar nota não voltava sozinho e ficava com uma tela velha. Agora ele é religado
  antes de preparar a tarefa e antes da nota.

Uma nota continua duvidosa: em `ClockStopWatchPausedVerify`, o zylos pausou o cronômetro, e o teste não achou o
cronômetro na leitura dele. Ela conta como erro no placar e fica fora da contagem de causas.

**Causas de 39 dos 40 erros** (todos menos a nota duvidosa), uma por tarefa:

| Causa | Erros |
| --- | --- |
| Chegou ao limite de 60 passos sem se perder | 9 |
| Faltava o toque longo | 8 |
| Rolagem ou lista | 8 |
| Entendeu errado o pedido | 4 |
| Disse que terminou sem conferir | 4 |
| Tela em movimento, sem leitura | 1 |
| Outra | 5 |

27 desses 39 erros gastaram 59 ou 60 passos: a primeira linha conta só os que não tinham outra causa. O classificador de injeção não barrou nenhuma tarefa.

**Por app** (certas / com nota, pelo app principal da tarefa): Simple Calendar 13/17, Configurações 11/14, Broccoli
7/13, Markor 4/13, Pro Expense 5/9, OpenTracks 2/6, Tasks 3/6, Joplin 4/4, Retro Music 3/4, SMS 4/4, OsmAnd 2/3,
Audio Recorder 1/2, Câmera 2/2, Arquivos 2/2, Galeria 2/2, VLC 0/2, Contatos 1/1, Relógio 0/1, Simple Draw 1/1,
Clipper 0/1, abrir app 1/1. O Chrome ficou sem nota (3 tarefas).

**Médias por tarefa com nota:** 32,3 passos e 358 s. As certas levaram 23,1 passos e 253 s; as erradas, 48,0 passos
e 536 s.

## Prova curta do toque longo, 29/12/2026

Mesmas configurações do placar, uma tentativa por tarefa, só com tarefas que tinham falhado: as 8 em que faltava o
toque longo e as 8 de rolagem ou lista. **Não é um placar e não se soma aos 63,0%**, porque a escolha já deixa de
fora tudo o que dava certo. O programa era uma junção de teste do lote 78 com os PRs #640, #642, #644, #645, #652 e
#653; a prova mostra que as tarefas passam, não qual mudança resolveu cada uma.

| Grupo | Certas | Com nota válida |
| --- | --- | --- |
| Faltava o toque longo | 7 | 8 |
| Rolagem ou lista | 2 | 5 |

Nas 8 do toque longo, o bot usou `segurar: true`. O deslize a partir de um item apareceu em 5 das 14 tarefas
rodadas, somando os dois grupos. Os quatro erros:

- `MarkorAddNoteHeader`: segurou e renomeou certo; a causa provável é ter redigitado a nota sem a quebra de linha
  final que a nota exige.
- `ExpenseAddMultipleFromGallery`: bateu nos 1500 s na última de 3 despesas, com média de 19 s por pedido ao modelo.
  Foi contada como erro, sem repetir.
- `ExpenseAddMultipleFromMarkor`: copiou a observação inteira do arquivo, e o teste esperava só a primeira frase.
- `RecipeAddMultipleRecipesFromMarkor`: 60 passos com 2 de 3 receitas salvas; o teclado cobria os campos de baixo.

Ficaram sem nota: `RecipeDeleteMultipleRecipesWithConstraint` (a rede do PC caiu no meio; a ponte gravou 0, e a
linha não conta), `RecipeAddMultipleRecipesFromMarkor2` e `TasksHighPriorityTasks` (não couberam no horário). Uma
rodada de outros testes, sem compilar, ocupava o PC ao fundo e pode ter mexido nos tempos.

## Emulador

Baixar o emulador deles (vários GB) só com a autorização do dono do PC.

## Licença

O android_world é Apache-2.0. Este exemplo é do zylos-next.
