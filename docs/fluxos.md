# Fluxos visuais (F8)

Um fluxo é um desenho de blocos ligados por setas. O gateway grava cada fluxo com
versões, valida, executa pelo orquestrador e mostra o estado de cada bloco ao vivo.
Ele também pode rodar por agenda (cron) ou por webhook. No cockpit, a aba **Fluxos**
é o editor.

## Blocos

| Tipo | O que faz | Config principal |
|---|---|---|
| `entrada` | Entrega os valores da execução (`{{entrada.x}}`). | `padrao` |
| `agente` | Um bot faz uma tarefa com as ferramentas dele. | `bot`, `tarefa`, `limites` |
| `ferramenta` | Chama direto uma ferramenta que não pede aprovação. | `ferramenta`, `argumentos` |
| `condicao` | Escolhe o ramo `verdadeiro` ou `falso`. | `valor` + `igual`, `diferente`, `contem`, `maior`, `menor` ou `existe` |
| `laco` | Repete um bloco para cada item de uma lista (até 200, até 8 em paralelo). | `lista`, `fazer {tipo, config}`, `paralelo` |
| `juntar` | Junta as saídas anteriores ou preenche um modelo de texto. | `modelo` |
| `humano` | Abre um pedido na caixa de aprovações e espera a decisão. | `mensagem`, `espera_segundos` |
| `saida` | O resultado do fluxo. | `valor` |
| `chamar` | Roda outro fluxo com as entradas dadas; a saída são os blocos `saida` dele. | `fluxo`, `entradas` |
| `encaixe` | Lugar onde um fluxo derivado põe passos. Vazio, só repassa o que chegou. | `nome` |

Nos textos, `{{bloco.campo}}` lê a saída de outro bloco, `{{entrada.x}}` lê as entradas
e, dentro de um laço, `{{item}}` e `{{indice}}` leem o item atual. Os ids `entrada`,
`item` e `indice` são reservados.

## Formato

Os fluxos são texto: JSON pela API e TOML para revisar em PR (`GET .../exportar`).

```toml
id = "resumo-diario"
nome = "Resumo diário"
agenda = "0 8 * * 1-5"          # minuto hora dia mês dia-da-semana, no fuso do servidor
webhook = true

[entradas_agenda]
sites = ["https://exemplo.com/blog"]

[[nos]]
id = "inicio"
tipo = "entrada"

[[nos]]
id = "ler"
tipo = "laco"
[nos.config]
lista = "{{entrada.sites}}"
[nos.config.fazer]
tipo = "ferramenta"
[nos.config.fazer.config]
ferramenta = "web.rastrear"
[nos.config.fazer.config.argumentos]
url = "{{item}}"
max_paginas = 5

[[nos]]
id = "resumir"
tipo = "agente"
[nos.config]
bot = "redator"
tarefa = "Resuma em 5 tópicos: {{ler.resultados}}"

[[nos]]
id = "fim"
tipo = "saida"
[nos.config]
valor = "{{resumir.resposta}}"

[[arestas]]
de = "inicio"
para = "ler"

[[arestas]]
de = "ler"
para = "resumir"

[[arestas]]
de = "resumir"
para = "fim"
```

Saindo de uma condição, a aresta leva `porta = "verdadeiro"` ou `porta = "falso"`.
Os blocos do ramo que não foi escolhido ficam como `pulado`.

## API

Tudo fica em `ZYLOS_FLUXOS_DIR` (padrão `~/.zylos/fluxos`). Cada gravação cria
`<id>/vN.json`. Apagar move a pasta para `.apagados/`.

| Método e caminho | O que faz |
|---|---|
| `GET /api/v1/fluxos` | Lista os fluxos (última versão de cada um). |
| `POST /api/v1/fluxos` | Cria (versão 1). `409` se o id já existe; `422` com `problemas` se for inválido. |
| `GET /api/v1/fluxos/:id[?versao=N]` | Lê o fluxo. Traz `webhook_caminho` quando o webhook está ligado. |
| `PUT /api/v1/fluxos/:id` | Grava uma nova versão. |
| `DELETE /api/v1/fluxos/:id` | Tira da lista. |
| `GET /api/v1/fluxos/:id/versoes` | As versões guardadas. |
| `POST /api/v1/fluxos/validar` | `{valido, problemas, dag}` sem gravar. |
| `GET /api/v1/fluxos/esquemas` | JSON Schema da config de cada bloco. |
| `GET /api/v1/fluxos/ferramentas` | Cada ferramenta do registro como um bloco `ferramenta` pronto, com descrição e esquema dos argumentos. |
| `POST /api/v1/fluxos/:id/executar` | `{entradas, esperar, versao, passo_a_passo}`. Responde `202 {execucao_id}`, ou `200` com o registro se `esperar`. |
| `POST /api/v1/fluxos/:id/execucoes/:eid/continuar` | Passo a passo: libera o próximo bloco (`{"nos": N}` libera N). `409` se a execução não é passo a passo ou já terminou. |
| `GET /api/v1/fluxos/:id/api[?formato=html]` | O fluxo como API: entradas, saídas e exemplos em curl (com token e, se houver, pelo webhook). |
| `GET /api/v1/fluxos/:id/execucoes[/:eid]` | Histórico (as 200 mais novas ficam) e o registro de uma execução. |
| `GET /api/v1/fluxos/:id/execucoes/:eid/eventos` | SSE: `estado`, `inicio`, `no` (`{no, estado, ms, saida, erro}`) e `fim`. |
| `POST /api/v1/fluxos/:id/execucoes/:eid/cancelar` | Cancela a execução. |
| `GET /api/v1/fluxos/:id/exportar?formato=toml\|json` | Exporta. |
| `POST /api/v1/fluxos/importar` | `{conteudo, formato?, id?, gravar?}`. Aceita TOML, JSON do zylos ou um fluxo do langflow. |
| `POST /api/v1/fluxos/:id/gatilho/:segredo[?esperar=true]` | Webhook: o corpo vira as entradas. |

O registro de uma execução traz `situacao` (`rodando`, `ok`, `falhou` ou `cancelado`),
`origem` (`manual`, `agenda` ou `webhook`), `nos` (o estado final de cada bloco),
`saidas` (os blocos `saida` que rodaram) e `resultados` (a saída de cada bloco).

## Fluxos que chamam fluxos, encaixes e condições explicadas (F60.11)

**Chamar.** O bloco `chamar` roda outro fluxo do mesmo dono:
`{"fluxo": "resumir", "entradas": {"texto": "{{ler.resposta}}"}}`. As entradas aceitam
`{{bloco.campo}}`; o resultado é `{<id da saída>: valor}` do fluxo chamado (leia com
`{{bloco.<saida>}}`). O contrato do fluxo chamado é o que ele usa: ids dos blocos de
entrada, propriedades de `entradas_schema` e os `entrada.<nome>` que os blocos leem; as
obrigatórias são o `required` de `entradas_schema`. Ao gravar e ao rodar, o zylos recusa
entrada que o outro fluxo não usa, obrigatória faltando, fluxo que não existe, ciclo
(a chama b chama a) e mais de 4 níveis de chamada.

**Encaixes.** Um fluxo pronto marca com blocos `encaixe` onde outros podem acrescentar
passos. Um fluxo derivado não copia a base: diz só `base` e o que vai em cada encaixe.

```json
{"id": "revisar-meu", "nome": "Revisar (meu projeto)", "base": "revisar",
 "encaixes": {"antes_de_revisar": {
   "nos": [{"id": "lint", "tipo": "ferramenta", "config": {"ferramenta": "testes.rodar"}}],
   "arestas": []}}}
```

Ao rodar, o que chegava no encaixe chega nos primeiros passos do trecho e o que saía dele
sai dos últimos. Mudou a base, o derivado acompanha. Encaixe que a base não tem, id que já
existe na base, ou entrada, saída e encaixe dentro do trecho são recusados.

**Condições explicadas.** `POST /api/v1/fluxos/validar` devolve também `avisos`: condições
que valem mas podem não dizer o que parecem. Cada aviso diz o que vai acontecer de verdade
e mostra como o zylos lê, com parênteses (`!a == b` é lido como `!(a == b)`; `a || b && c`
como `a || (b && c)`; comparação de dois valores fixos é sempre igual; campo sozinho vale
pela "verdade" do valor). O texto sugerido é a própria leitura do zylos: trocar por ele
nunca muda nem inverte o resultado.

## Passo a passo

Com `passo_a_passo: true`, cada bloco para antes de rodar. O evento `no` chega com
`estado: "esperando"` e a `entrada` já preenchida (os `{{no.campo}}` trocados pelos
valores). `continuar` libera o bloco; cancelar também encerra a espera. Enquanto a
execução roda, `GET .../execucoes/:eid` traz o estado de cada bloco até ali.

O bloco `humano` tem um estado próprio, `esperando_pessoa`, com ou sem passo a passo: o
fluxo fica parado até alguém decidir em Aprovações. A tela avisa e leva até lá.

## O fluxo como API

`GET /api/v1/fluxos/:id/api` descreve como chamar o fluxo de fora: as entradas (com o
padrão de cada uma), as saídas, o corpo de exemplo e o curl pronto. Com `?formato=html`,
vira uma página para abrir no navegador. Se o webhook estiver ligado, a página também
mostra a chamada sem token, em que o segredo do caminho é a chave.

## Agenda, webhook e gatilhos por evento

- **Agenda.** O gateway olha os fluxos a cada 20 segundos e dispara uma vez por minuto
  os que têm `agenda` casando com a hora local. As entradas vêm de `entradas_agenda`.
- **Webhook.** Com `webhook = true`, o gateway cria um segredo na primeira gravação
  (`<id>/segredo`). O endereço completo aparece em `webhook_caminho`. Um segredo errado
  recebe `404`.
- **Gatilho por evento.** Com `gatilho_evento`, o fluxo dispara automaticamente quando
  um evento interno do barramento (`ZylosEvent`) casa com o filtro. O campo é opcional;
  sem ele, o fluxo só roda por agenda, webhook ou chamada manual.

```toml
[gatilho_evento]
evento = "TaskCompleted"   # nome da variante do ZylosEvent
bot = "redator"            # opcional: filtra pelo bot/agente de origem
max_por_minuto = 5         # opcional: limite de disparos por minuto (0 = sem limite)
```

Os eventos publicados hoje no barramento pelo gateway são:

- **`TaskCompleted`** — publicado ao fim de toda execução de bot (manual, agenda,
  webhook ou disparada por evento). Carrega `task_id`, `agent_id` (o bot),
  `outcome` (`ok`, `falhou`, `cancelado` ou `orcamento_atingido` quando o erro
  menciona cota/limite/teto), `duration_ms` e `profundidade` (nível da cadeia de
  gatilhos; 0 para execuções iniciadas por pessoa/agenda/webhook). Tópico:
  `<tenant>.execucao.fim`.
- **`AgentStateChanged`** — mudança de estado do bot durante a execução.
- **`ApprovalRequested`** — pedido de aprovação humana.
- **`Custom`** — eventos dos subsistemas (`ApprovalResolved`, `ApprovalAutoResolved`,
  `SentinelAlert`, etc.). O nome do filtro é o campo `name` do evento, não a
  string `"Custom"`.

Variantes como `MemoryUpdated`, `DagProgressChanged` e `SkillInvoked` existem no
tipo `ZylosEvent` mas **não são publicadas pelo gateway atualmente**; filtros por
elas nunca casarão até que um publicador seja adicionado. O filtro por `bot` usa o
`agent_id` do evento quando disponível (`AgentStateChanged`, `TaskCompleted` e
`SkillInvoked`).

### Proteções

- **Isolamento por tenant.** Evento de um inquilino nunca dispara fluxo de outro.
- **Sem laço infinito.** Cada disparo carrega a profundidade da cadeia; acima de 3
  níveis o gatilho é ignorado. Um bot não é redisparado pelo evento da própria execução.
- **Limite de frequência.** `max_por_minuto` descarta excessos com aviso nos logs.
- **Chave global.** `ZYLOS_GATILHOS_EVENTO=0` desliga todos os gatilhos por evento.
- **Resiliência.** Erro ao disparar não derruba o barramento nem o gateway.

As entradas do fluxo disparado por evento trazem `evento` (nome), `topico`, `dados`
(payload do evento) e `profundidade` (nível da cadeia).

## Importar do langflow

`POST /api/v1/fluxos/importar` com o JSON exportado do langflow converte o que tem
equivalente:

- `ChatInput`, `TextInput`, `File` e `Webhook` viram `entrada`.
- `ChatOutput` vira `saida`.
- `Prompt` e os blocos de formatar texto viram `juntar`. Cada `{var}` vira a saída do
  bloco ligado no campo `var` (ou `{{entrada.var}}` se nada estiver ligado).
- `Agent`, `LanguageModelComponent`, os blocos de modelo e `StructuredOutput` viram
  `agente`. A tarefa vem do que está ligado em `input_value`; as instruções do sistema
  (ou um `Prompt` fixo ligado nelas) viram a ALMA do bot.
- Busca na web vira `web.buscar`, `URL` vira `web.ler`, `Calculator` vira
  `matematica.calcular`, `CurrentDate` vira `relogio.agora` e `Knowledge` vira
  `documentos.buscar`. Ligados no campo `tools` de um agente, viram ferramentas
  permitidas do bot dele (os atalhos `add_calculator_tool` e `add_current_date_tool`
  também contam).

Quando quem importa administra a instalação e o fluxo é gravado, o gateway cria um bot
para cada agente (`lf-<fluxo>-<bloco>`) com `provedor = "padrao"`, ou seja, o modelo
padrão da instalação (`padrao = "prov/modelo"` no `provedores.toml`). Um bot que já existe
fica como está. A resposta lista `bots` e `bots_criados`.

Os 27 projetos de exemplo do langflow 1.13.5 estão em `evals/langflow`. O teste
`langflow_exemplos` importa todos sem nenhum ajuste e roda cada um com um modelo falso: os
10 da galeria de começo rodam, e 23 dos 27. Os outros 4 precisam de busca na web ou de
documentos indexados.

O resto sai do fluxo com um aviso em `avisos`. Com `gravar: false`, a resposta só mostra
a conversão. É assim que o editor faz: abre o resultado para você revisar e salvar.

## Editor no cockpit

- **Paleta.** Cada botão `+ Tipo` adiciona um bloco.
- **Mover e ligar.** Arraste o bloco para mover. Para ligar, clique na bolinha da direita
  e depois no bloco de destino. A condição tem duas bolinhas, `verdadeiro` e `falso`. `Esc`
  cancela. O editor recusa ciclos, ligações repetidas e setas que entram num bloco de
  entrada.
- **Propriedades.** O painel da direita edita o rótulo, os campos principais e a config
  em JSON.
- **Executar.** Rode com as entradas em JSON. Os blocos mudam de cor ao vivo: amarelo
  tracejado está rodando, verde terminou bem, vermelho falhou e apagado foi pulado.
- **Passo a passo.** Marque "Passo a passo" antes de executar. A execução para antes de
  cada bloco (azul pontilhado) e "Próximo passo" libera um por vez.
- **Histórico.** Clique numa execução do histórico para ver o estado final dela, e numa
  versão para abrir aquele desenho.
