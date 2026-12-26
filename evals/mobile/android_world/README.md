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

## Emulador

Baixar o emulador deles (vários GB) só com a autorização do dono do PC.

## Licença

O android_world é Apache-2.0. Este exemplo é do zylos-next.
