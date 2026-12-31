# Modelo e raciocínio no chat (F37.23 e F37.24)

Como no app do Claude, dá para trocar o modelo e o quanto ele pensa no meio da conversa, sem
mexer no `bot.toml`.

## No chat do cockpit

Acima da caixa de mensagem há dois seletores:

- **Modelo**: "Do bot" (o do `bot.toml`) ou qualquer modelo de qualquer provedor configurado
  com chave, numa lista só, separada por provedor. Quando o operador tem a tabela de preços
  (`ZYLOS_PRECOS_FILE`), o preço por milhão de tokens aparece ao lado.
- **Raciocínio**: "Padrão do bot", baixo, médio, alto, muito alto ou máximo.

Embaixo aparece um aviso quando vale a pena: o modelo escolhido custa mais (ou menos) que o do
bot, o zylos não sabe o preço dele, trocar de modelo perde o cache do provedor, ou o raciocínio
muito alto ou máximo vai gastar bem mais.

A escolha vale por bot e fica guardada no navegador. Cada resposta mostra o nome do modelo que
a deu e, quando o modelo mostra o raciocínio, um bloco "Raciocínio do modelo" fechado, que abre
com um clique.

### Comandos

| Comando | O que faz |
|---|---|
| `/modelo` | Mostra o modelo atual e a lista de modelos |
| `/modelo opus` | Troca para o modelo que tem "opus" no nome (se só um tiver); aceita o nome inteiro `provedor/modelo` |
| `/modelo padrao` | Volta ao modelo do bot |
| `/esforco` (ou `/raciocinio`) | Mostra o nível atual e os níveis |
| `/esforco alto` | Troca o nível (`baixo`, `médio`, `alto`, `muito alto`, `máximo`) |
| `/esforco padrao` | Volta ao nível do bot |

Esses comandos não vão para o bot. `/plano` e `/modo` são os modos de permissão (F37.4).

> Nas conversas de projeto (F31), o "esforço" da conversa é outra coisa: quantas voltas e
> quanto tempo ela pode trabalhar por execução.

## No bot

```toml bot
[modelos]
raciocinio = "alto"   # padrão do bot; o chat pode trocar por mensagem
permitidos = ["ghostcli/claude-sonnet-5-5"]   # o que outros tenants podem escolher (nomes: zylos-cli provedores modelos ghostcli)
```

Quem roda a instalação escolhe qualquer modelo configurado. Os outros tenants só escolhem o
modelo do bot, as reservas, os ajudantes e os `permitidos`: assim ninguém gasta a chave da
instalação num modelo caro que não foi liberado. Quando a execução tem teto de gasto (cota do
tenant ou `max_custo_usd`), o modelo escolhido precisa estar na tabela de preços, senão o
pedido volta com `422 modelo-sem-preco`.

Se um modelo recusar o nível de raciocínio (erro 400 que fala de `reasoning`, `thinking` ou
`effort`), o zylos repete o pedido sem o nível e lembra disso até reiniciar. Depois que o
contexto é podado ou compactado, o raciocínio guardado das respostas antigas sai da conversa,
porque a Anthropic recusa raciocínio assinado de um histórico que mudou.

## Na API

`POST /api/v1/bots/:nome/executar` aceita dois campos a mais:

```json
{ "tarefa": "…", "modelo": "anthropic/claude-opus-5-5", "raciocinio": "alto" }
```

- `modelo`: `"provedor/modelo"` ou só `"provedor"` (com o modelo padrão dele). Provedor que
  não existe, sem chave ou fora da lista do tenant dá `422 modelo-indisponivel`; nome com espaço ou `..` dá
  `422 escolha-invalida`.
- `raciocinio`: `baixo`, `medio`, `alto`, `muito_alto` ou `maximo` (também aceita `low`,
  `medium`, `high`, `xhigh`, `max`). Outro valor dá `422 escolha-invalida`.

No AG-UI (`POST /api/v1/agui/:bot/run` e `/api/v1/agui/run`), os mesmos campos vão em `forwardedProps`.

A escolha fica guardada na execução (`escolha`), então ela volta igual depois de reiniciar o
gateway e numa bifurcação. As reservas do bot continuam valendo se o modelo escolhido cair.

`GET /api/v1/modelos?bot=nome` devolve a lista única: `modelos` (cada um com `alvo`,
`provedor`, `modelo`, preço quando há, `do_bot` e `reserva`), `niveis`, o modelo e o nível do
bot, e `falhas` (provedor que não respondeu em 8 segundos; o modelo padrão dele entra mesmo
assim). A lista de cada provedor fica guardada por 10 minutos.

## Como o nível vira o pedido de cada provedor

| Provedor | O que vai no pedido |
|---|---|
| Anthropic, modelos 4.6 em diante (família 5, Fable) | `thinking: {type: "adaptive", display: "summarized"}` e `output_config.effort` (`low`, `medium`, `high`, `xhigh`, `max`; nos 4.6 o muito alto vira `max`). A temperatura sai do pedido (esses modelos recusam). `max_tokens` padrão sobe para 16 000. |
| Anthropic, modelos antigos (Haiku 4.5, Sonnet e Opus 4.5 e anteriores) | `thinking: {type: "enabled", budget_tokens}` de 2 048 (baixo) a 27 000 (máximo), com `max_tokens` acima do orçamento. |
| OpenAI e compatíveis (OpenRouter, DeepSeek, vLLM, Ollama, GhostCLI) | `reasoning_effort`: `low`, `medium` ou `high` (muito alto e máximo viram `high`, o maior que todos aceitam). |

Sem nível escolhido nada muda no pedido: vale o padrão do provedor.

## O raciocínio que volta

- Anthropic: os blocos `thinking` (com a assinatura) e `redacted_thinking` ficam na conversa e
  voltam ao provedor como vieram, que é o que a API exige quando o modelo pensa e usa
  ferramentas na mesma resposta. Bloco de outro modelo a API descarta sem cobrar.
- OpenAI e compatíveis: o texto de `reasoning_content`, de `reasoning` ou entre `<think>` e
  `</think>` no começo da resposta. Ele não volta ao provedor (alguns recusam o campo).

O raciocínio não entra no texto da resposta: vai para o chat pelos eventos `REASONING_*` do
AG-UI e aparece dobrado.

Resumo, juiz de objetivo e revisor de aprovações seguem sem raciocínio extra: são chamadas
pequenas e baratas.

## Editar, refazer e conversa temporária (F37.26)

- **O chat lembra da conversa**: cada mensagem vai ao bot com as anteriores (`historico`), até 100
  turnos e 400 000 caracteres. Conversa maior que isso continua: vão as mensagens mais recentes
  que cabem.
- **Editar**: passe o mouse numa mensagem sua e clique em "Editar". Ao salvar, a mensagem e tudo
  depois dela saem da tela e da conversa guardada, e o bot responde de novo.
- **Refazer**: a última resposta tem o botão "Refazer". A resposta nova usa o modelo e o raciocínio
  escolhidos agora (dá para refazer com outro modelo) e vira uma versão da mesma mensagem, com
  setas "‹ 1/2 ›" para comparar. As versões ficam só na tela: ao recarregar, fica a última.
  Os arquivos anexados não vão de novo no Refazer.
- **Temporária**: o botão no topo do chat abre uma conversa que não fica guardada, não lê nem grava
  a memória do bot e não ensina nada à evolução. Desligar volta para a conversa guardada.

Na API: `POST /api/v1/bots/:nome/executar` aceita `historico` (`[{"papel": "usuario" | "assistente",
"texto": "…"}]`) e `temporaria: true`. `POST /api/v1/threads/:id/messages/cortar {"manter": n}`
deixa só as `n` primeiras mensagens do usuário e do assistente.

## Padrão por canal, por projeto e geral (F39.39, F39.40)

O que ninguém escolheu na conversa vem do padrão salvo, nesta ordem: conversa do canal
(`telegram:123`), canal (`telegram`), projeto, bot e geral. O geral só vale para o bot que não diz
o próprio modelo.

- `zylos config padrao --canal telegram --modelo ... --raciocinio ...` grava; `--projeto` grava o do
  projeto; sem os dois, o geral. Sem modelo nem raciocínio, o padrão sai. Só o administrador grava.
- `zylos config show --canal telegram:123` mostra o que vale ali e de onde veio cada valor.
- Não é salvo o que conflita: modelo que não existe ou está sem chave, modelo que os bots não
  aceitam, ou o mesmo modelo que revisa o trabalho do projeto.

Na API: `GET` e `PUT /api/v1/configuracao`.
