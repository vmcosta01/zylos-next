# A2A no zylos (Agent2Agent 1.0)

Agentes conversam pela rede usando o [A2A](https://a2a-protocol.org), versão 1.0, pela ligação JSON-RPC 2.0 sobre HTTP com SSE.

O zylos funciona nos dois papéis: expõe bots como agentes A2A e usa agentes A2A de outros sistemas (inclusive outro zylos). Para agentes de código na mesma máquina, veja [acp.md](acp.md).

## Bots do zylos como agentes A2A

Só ficam expostos os bots listados em `ZYLOS_A2A_BOTS`. Sem essa variável, o A2A fica desligado.

```sh
ZYLOS_A2A_BOTS=assistente,pesquisador
# Endereço público usado no cartão (atrás de proxy). Sem ele, vale o Host do pedido.
ZYLOS_A2A_URL_PUBLICA=https://zylos.minha-casa.dev
```

### Rotas

| Rota | O que é |
| --- | --- |
| `GET /.well-known/agent-card.json` | cartão do primeiro bot da lista |
| `GET /api/v1/a2a/<bot>/.well-known/agent-card.json` | cartão de cada bot (público) |
| `POST /api/v1/a2a/<bot>` | JSON-RPC, com o login de sempre: o token pessoal do zylos como `Authorization: Bearer` |

O cartão declara esse token como esquema `bearer` e nunca mostra a ALMA do bot.

Sem `ZYLOS_A2A_URL_PUBLICA`, o endereço do cartão vem do cabeçalho `Host` do pedido. Atrás de proxy, defina a variável.

No modo local sem `ZYLOS_AUTH_SECRET`, o gateway não pede login, e o `POST` do A2A também não. Só exponha bots pela rede com o login ligado.

O cabeçalho `A2A-Version` é opcional. Quando vem com outra versão que não a 1.0, o pedido é recusado com o erro `-32009`.

### Métodos

| Método | Situação |
| --- | --- |
| `SendMessage` | funciona; espera até 10 min, ou devolve na hora com `returnImmediately` |
| `SendStreamingMessage` | funciona |
| `GetTask` | funciona |
| `ListTasks` | funciona; só a primeira página, até 100 tarefas |
| `CancelTask` | funciona |
| `SubscribeToTask` | funciona |
| Notificações push | não suportadas (erro `-32003`) |
| Cartão estendido | não suportado (erro `-32007`) |
| Nomes da 0.3 (`message/send`, `tasks/get`) | recusados (erro `-32601`) |

Cada tarefa A2A é uma execução normal do zylos, com rastro, caixa de aprovações e cockpit.

### Estados

| Execução do zylos | Tarefa A2A |
| --- | --- |
| pendente | `TASK_STATE_SUBMITTED` |
| rodando | `TASK_STATE_WORKING` |
| aguardando resposta (`humano.perguntar`) | `TASK_STATE_INPUT_REQUIRED`: a próxima mensagem com o mesmo `taskId` é a resposta |
| aguardando aprovação | `TASK_STATE_AUTH_REQUIRED` (seção 7.6 da especificação): quem decide é a pessoa, na caixa de aprovações do zylos, nunca o agente remoto; depois a tarefa segue sozinha |
| concluída / falhou / cancelada | `TASK_STATE_COMPLETED` / `FAILED` / `CANCELED` |

### O fluxo SSE

1. Primeiro chega a tarefa.
2. Depois chega um `statusUpdate` com a mensagem "Usou <ferramenta>" para cada ferramenta que o bot usa.
3. No fim chegam o artefato `resposta` e o `statusUpdate` final.

O fluxo fecha num estado terminal ou interrompido.

## Bots usando agentes A2A

| Ferramenta | O que faz | Aprovação |
| --- | --- | --- |
| `agente.a2a` | qualquer agente pela URL (base ou o próprio `agent-card.json`), sem credencial | sempre |
| `agente.a2a.<nome>` | um agente de `~/.zylos/agentes_a2a.toml` (ou `ZYLOS_AGENTES_A2A`) | sim, a menos que a ficha esteja na lista de confiança (`confiavel = true`) |

```toml
[[agente]]
nome = "pesquisa"
url = "https://outro-zylos.dev/api/v1/a2a/pesquisador"
token_env = "A2A_PESQUISA_TOKEN"   # o token fica numa variável, nunca no arquivo
confiavel = true                   # lista de confiança: chama sem pedir aprovação
descricao = "pesquisa na web com fontes"
```

As duas ferramentas mandam a tarefa para fora da máquina, e o egress varre o campo `tarefa`.

O token é protegido de quatro formas:
- o cliente não segue redirecionamentos;
- a interface JSON-RPC do cartão precisa ter a mesma origem (esquema, host e porta) do cartão, senão a chamada é recusada;
- o token só viaja por `https`, ou por `http` em `localhost`;
- um evento SSE maior que 4 MiB derruba a chamada.

A URL de `agente.a2a` vem do modelo. Por isso, como em `web.ler`, endereços privados, de loopback e de metadados de nuvem são barrados, a não ser com `ZYLOS_WEB_PERMITIR_PRIVADOS=1`. A conferência é feita na resolução do nome, antes de ler o cartão, e não cobre um DNS que muda de endereço entre a conferência e a conexão. As fichas de `agentes_a2a.toml` foram escritas pela pessoa e podem apontar para a rede local.

Só a conexão tem tempo limite (60 s). Cada pedido comum também tem 60 s, mas o fluxo SSE pode durar até os `minutos` da chamada.

Quando o agente remoto fala SSE, cada mudança de estado aparece ao vivo no chat como progresso da chamada (`CUSTOM zylos.progresso` no AG-UI).

Quando o agente pede mais informação, o modelo recebe o `tarefa_id` e chama de novo com a resposta.

## Testes

- `cargo test -p zylos-a2a`: lê os exemplos da especificação 1.0 e um fluxo SSE quebrado em pedaços.
- `cargo test -p zylos-gateway --test a2a`: zylos → zylos numa porta de verdade. Cobre:
  - o cartão;
  - envio bloqueante e em fluxo;
  - `INPUT_REQUIRED` e `AUTH_REQUIRED`;
  - cancelamento e erros;
  - a ferramenta `agente.a2a` com progresso ao vivo.

Ainda falta testar contra uma implementação A2A de terceiros (por exemplo, o SDK oficial em Python ou JS). Isso fica para o teste manual no PC de uso.
