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

## Webhook (Feishu, Slack e afins)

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

## Discord (nativo)

O gateway é o "Interactions Endpoint URL" do app do Discord. Crie o app no portal de
desenvolvedores, registre um comando de barra com uma opção de texto (por exemplo `/zylos
texto:`) e ponha no ambiente:

```bash
ZYLOS_DISCORD_CHAVE_PUBLICA=<a "Public Key" do app, em hexadecimal>
ZYLOS_DISCORD_APP_ID=<o "Application ID">
ZYLOS_DISCORD_BOT=assistente          # o bot do zylos que responde
ZYLOS_DISCORD_USUARIOS=111,222        # ids de usuário do Discord, ou * para todos
```

O endereço é `https://<seu-túnel>/api/v1/canais/discord`. Cada pedido vem assinado com
Ed25519 e o zylos confere a assinatura e a hora (5 minutos de folga); sem isso, 401. O
comando responde "pensando" na hora e a resposta do agente edita a mensagem quando ele
termina. Aprovação chega com os botões **Aprovar** e **Recusar**; pergunta do agente, com
um botão por opção (até 5). Quem não está em `ZYLOS_DISCORD_USUARIOS` recebe um aviso que só
ele vê.

## WhatsApp Business (nativo)

O gateway é o webhook da Cloud API da Meta:

```bash
ZYLOS_WHATSAPP_TOKEN=<token de acesso do app>
ZYLOS_WHATSAPP_SEGREDO_APP=<o "App Secret">
ZYLOS_WHATSAPP_VERIFICAR=<uma frase sua; a mesma vai no campo "Verify token" da Meta>
ZYLOS_WHATSAPP_BOT=assistente
ZYLOS_WHATSAPP_NUMEROS=5581999999999  # números que podem conversar, ou *
```

O endereço é `https://<seu-túnel>/api/v1/canais/whatsapp`. O `GET` de verificação devolve o
`hub.challenge` quando o token confere. Cada `POST` vem com `X-Hub-Signature-256` (HMAC-SHA256
do corpo com o segredo do app); sem assinatura certa, 401. A resposta sai por
`/{phone_number_id}/messages`. Aprovação e perguntas com até 3 opções viram botões de
resposta; a Meta reenvia mensagens quando demora, e o zylos trata cada uma só uma vez.

### Túnel

O Discord e a Meta precisam de HTTPS público. Use um túnel (Cloudflare Tunnel, ngrok,
Tailscale Funnel) apontando para o gateway. Essas duas rotas são as únicas que aceitam um
`Host` de fora e ficam fora do login, porque a assinatura é a autenticação delas; o resto da
API continua só desta máquina. `ZYLOS_DISCORD_API` e `ZYLOS_WHATSAPP_API` trocam o endereço
das APIs (os testes usam servidores falsos).

## Segurança

- Ferramentas com efeito externo continuam pedindo aprovação, agora pelo próprio canal.
  Quem aprova fica registrado como `telegram:<id>` ou `<canal>:<quem>`.
- O token do Telegram não aparece em logs nem em mensagens de erro.
- Limite as ferramentas do bot do canal em `[ferramentas]` do `bot.toml`.
