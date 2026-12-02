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

4. Vincule a sua conta do Telegram a você no zylos (uma vez por conta): no cockpit ou no app
   desktop, aba **Tokens**, toque em **Vincular Telegram** (ou rode `zylos canais vincular`) e
   mande no chat do bot a linha que aparece, `/vincular CÓDIGO`. O código tem 8 letras e vale
   10 minutos.

O gateway busca as mensagens por *long polling*, então não precisa de endereço público nem
de HTTPS. Sem `ZYLOS_TELEGRAM_CHATS` o Telegram não liga: um bot com ferramentas aberto a
qualquer pessoa precisa de `*` explícito. Mensagens de outros chats são ignoradas.

Só uma conta vinculada começa tarefas, aprova ou responde (F15 15.8). Ela age como quem pediu
o código: o mesmo tenant, o mesmo `dono` e os papéis que a pessoa tinha naquela hora (aprovar
pede operador, aprovador ou admin; começar tarefa pede operador ou admin). Num grupo, cada
pessoa vincula a própria conta, e o botão vale para quem aperta. `zylos canais vinculos` lista
as contas e `zylos canais desvincular telegram <id>` desfaz.

- Quando o agente pede aprovação, a mensagem lista as chamadas e traz os botões **Aprovar** e
  **Recusar**. Responder "sim" ou "não" por texto também vale. O botão de uma mensagem antiga
  não decide a aprovação que estiver pendente agora.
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

No webhook, a conta é o par `canal` + `quem` (ou `conversa`, sem `quem`): vincule mandando
`/vincular CÓDIGO` como `texto`.

## Link assinado (e-mail)

Para decidir uma aprovação sem cockpit nem Telegram, gere um link de uso único:

```bash
zylos canais link <id-da-aprovação>
# ou: POST /api/v1/aprovacoes/<id>/link  → {"url", "caminho", "expira_em", "decide_como"}
```

O link vale até a aprovação vencer (no máximo 24 horas) e decide em nome de quem o gerou.
Abrir o link só mostra o pedido; a decisão é o botão **Aprovar** ou **Negar** da página, porque
leitores de e-mail e antivírus abrem links sozinhos. Depois da decisão, o mesmo link só mostra
que já foi decidido. Configure `ZYLOS_URL_PUBLICA` (ex.: `https://zylos.minhaempresa.com`) para
o link sair com o endereço completo. A assinatura usa `ZYLOS_LINKS_SEGREDO` (32 caracteres ou
mais) ou, sem ela, uma chave aleatória criada em `~/.zylos/links.chave`.

## Segurança

- Ferramentas com efeito externo continuam pedindo aprovação, agora pelo próprio canal.
  Quem aprova fica registrado como o `dono` da conta vinculada (`tenant:pessoa`).
- O código de vínculo só existe no banco como SHA-256 (`ZYLOS_VINCULOS_DB`, senão
  `~/.zylos/vinculos.db`); o token do link não vai para a auditoria nem para os logs.
- O token do Telegram não aparece em logs nem em mensagens de erro.
- Limite as ferramentas do bot do canal em `[ferramentas]` do `bot.toml`.
