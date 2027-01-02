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

**Avisos só quando você não está no cockpit (F56.10).** Os avisos do gateway (resumo do laço
de evolução, fila de PRs, resumo de quem está fora) não vão ao Telegram enquanto você usa o
cockpit ou o app desktop: a aba visível e com foco manda `POST /api/v1/presenca`
(`{"presente": true}`) a cada 30 s e `false` assim que você sai. Os avisos ficam guardados (até
200) e vão todos de uma vez em até 10 s depois que você sai; sem sinal há mais de 90 s (aba
fechada, PC dormindo) também conta como fora. As respostas a conversas no Telegram não
esperam. `ZYLOS_AVISOS_PRESENCA=desligado` manda tudo na hora, como antes.

**Resposta não lida (F61.3).** O resultado final de cada execução de primeiro nível (concluída
ou com falha) fica marcado como não lido até você abrir: no cockpit ou no celular, ao abrir a
execução (`GET /api/v1/execucoes/:id`) ou com `POST /api/v1/nao_lidas/:id/lida`; no Telegram,
pelo botão **✓ Lida** que vem na resposta final (só vale para quem está vinculado à dona da
execução). `GET /api/v1/nao_lidas` lista o que falta ler, mais novo primeiro: quem ficou
desligado vê tudo ao voltar. No Telegram, a resposta que não chegou (rede ou Telegram fora) e a
que passou do tempo de espera ("ainda estou trabalhando") são mandadas de novo como
"Resultado pronto (…)": a cada minuto o gateway confere, com intervalo crescente entre as
tentativas (1, 2, 4… minutos, no máximo uma hora), por até um dia. O registro fica em
`nao_lidas.json` na pasta de dados (até 500 itens). O app do celular mostra o mesmo selo de
não lidas na aba Atividade, porque usa o mesmo painel do cockpit.

O reenvio também vale para o Discord e para os webhooks, com o mesmo ritmo:

- **Discord:** com `ZYLOS_DISCORD_TOKEN=<token do bot do app>`, o que não chegou é mandado
  como mensagem nova no canal da conversa (`POST /channels/:id/messages`). O token do
  comando vale só 15 minutos, por isso o reenvio precisa do token do bot. Sem ele, nada é
  anotado para reenvio.
- **Webhook (Feishu, Slack e afins):** com `ZYLOS_CANAIS_WEBHOOK_SAIDA=https://...` (e o
  `ZYLOS_CANAIS_SEGREDO` de pelo menos 16 caracteres), o gateway faz
  `POST {"tipo":"resultado","canal","conversa","execucao","tarefa","estado","texto"}` nesse
  endereço, assinado no cabeçalho `x-zylos-assinatura: sha256=<HMAC-SHA256 do corpo com o
  segredo>`. Resposta 2xx conta como entregue.

O WhatsApp ainda não reenvia (fica para depois do celular, F29): o que não chegou por ele
aparece no cockpit.

**Acordar o PC de casa (F61.15).** Num zylos que fica ligado na mesma rede do PC (outro
computador, um Raspberry Pi, um celular velho), defina `ZYLOS_ACORDAR` com os computadores que
podem ser acordados, no formato `nome=MAC[@broadcast[:porta]]` separado por `;` (exemplo:
`pc=AA:BB:CC:DD:EE:FF@192.168.0.255`). Aí, do celular, mande `/acordar pc` para o bot do
Telegram desse zylos: ele manda o "pacote mágico" pela rede e o PC liga em 10 a 60 segundos.
`/acordar` sozinho lista os nomes. Só quem administra a instalação usa o comando, e só os
nomes da lista são aceitos. A mesma coisa pela API: `GET /api/v1/acordar` (nomes) e
`POST /api/v1/acordar {"alvo": "pc"}` (admin); e pelo terminal, de qualquer máquina da rede:
`zylos acordar pc` (ou `zylos acordar AA:BB:CC:DD:EE:FF`).

Para o PC aceitar o pacote, uma vez só: na BIOS/UEFI, ligue "Wake on LAN" (às vezes "Power
On By PCI-E"); no Windows, Gerenciador de Dispositivos → placa de rede → Propriedades →
Gerenciamento de Energia, marque "Permitir que este dispositivo ative o computador" e "Somente
permitir um pacote mágico"; em Avançado, "Wake on Magic Packet" = Ativado. Desligue a
"Inicialização rápida" (Opções de Energia) se o PC não acordar depois de desligado. Funciona
pelo cabo de rede; por Wi-Fi depende da placa. O MAC aparece em `ipconfig /all` ("Endereço
Físico") e o broadcast é o IP da rede com o último número trocado por 255.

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
- **Sem prévia de link** (106.2): toda mensagem do Telegram sai com a prévia desligada, porque o Telegram visita o endereço sozinho para montá-la. No WhatsApp também é assim.
