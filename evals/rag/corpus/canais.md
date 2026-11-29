# Canais: o bot responde fora do cockpit

Um bot pode conversar no Telegram, ou em qualquer serviço ligado por webhook, usando o
mesmo motor do agente: as mesmas ferramentas, os mesmos limites e a mesma aprovação humana.

## Telegram

1. Crie o bot com o @BotFather e copie o token.
2. Descubra o id do seu chat (mande uma mensagem ao bot e veja `chat.id` em
   `https://api.telegram.org/bot<TOKEN>/getUpdates`).
3. Configure o gateway e reinicie:

```bash
ZYLOS_TELEGRAM_TOKEN=123456:ABC...
ZYLOS_TELEGRAM_BOT=assistente        # a pasta do bot em ~/.zylos/bots
ZYLOS_TELEGRAM_CHATS=111111,222222   # quem pode falar com o bot; * libera todos
```

O gateway busca as mensagens por *long polling*, então não precisa de endereço público nem
de HTTPS. Sem `ZYLOS_TELEGRAM_CHATS` o Telegram não liga: um bot com ferramentas aberto a
qualquer pessoa precisa de `*` explícito. Mensagens de outros chats são ignoradas.

- Quando o agente pede aprovação, a mensagem lista as chamadas e traz os botões **Aprovar** e
  **Recusar**. Responder "sim" ou "não" por texto também vale.
- Quando o agente pergunta (`humano.perguntar`), as opções aparecem como teclado; a próxima
  mensagem é a resposta.
- Cada chat guarda as últimas 20 mensagens como histórico. `/esquecer` limpa a conversa.

## Webhook (WhatsApp, Discord, Feishu e afins)

Para ligar outro serviço, uma ponte pequena repassa as mensagens:

```bash
ZYLOS_CANAIS_SEGREDO=uma-frase-longa-e-aleatoria   # 16 caracteres ou mais

curl -X POST localhost:3000/api/v1/canais/webhook/assistente \
  -H 'x-zylos-segredo: uma-frase-longa-e-aleatoria' -H 'content-type: application/json' \
  -d '{"conversa": "whatsapp:5581999999999", "texto": "qual o status do pedido 42?", "canal": "whatsapp"}'
```

A resposta vem na hora: `{"respostas": [{"tipo": "texto", "texto": "..."}]}`. `tipo` pode
ser `texto`, `aprovacao` (mostre "sim/não" e mande a escolha como próxima mensagem) ou
`pergunta` (com `opcoes`). Sem `ZYLOS_CANAIS_SEGREDO`, a rota responde 404.

## Segurança

- Ferramentas com efeito externo continuam pedindo aprovação, agora pelo próprio canal.
  Quem aprova fica registrado como `telegram:<id>` ou `<canal>:<quem>`.
- O token do Telegram não aparece em logs nem em mensagens de erro.
- Limite as ferramentas do bot do canal em `[ferramentas]` do `bot.toml`.
