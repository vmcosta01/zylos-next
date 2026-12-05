# Catálogo — lote 070

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** descartar 49 · indisponível 1 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [zoom/api](https://github.com/zoom/api) | descartar | É apenas o site de documentação da API do Zoom em Slate/Middleman (Markdown, ERB, JS de template), sem código de agente, gateway ou CLI reaproveitável. |
| 2 | [zoom/appssdk](https://github.com/zoom/appssdk) | descartar | Sem código-fonte real: apenas artefatos empacotados (dist/) e docs, com 0 bytes de código e nenhum símbolo inspecionável; nada mecanicamente aproveitável para o zylos. |
| 3 | [zoom/catbot](https://github.com/zoom/catbot) | descartar | Amostra oficial da Zoom em JavaScript para chatbot de fotos de gatos e votação; nada de agentes, gateway ou mecanismo reaproveitável ao zylos. |
| 4 | [zoom/chatbot-nodejs-quickstart](https://github.com/zoom/chatbot-nodejs-quickstart) | descartar | Quickstart tutorial em Node.js/Express para bot do Zoom Team Chat; nada do mecanismo é novo nem reaproveitável ao plano Rust do zylos |
| 5 | [zoom/cobrowsesdk-auth-endpoint-sample](https://github.com/zoom/cobrowsesdk-auth-endpoint-sample) | descartar | Sample minúsculo em JavaScript que só assina um JWT (HS256) para autenticação do Zoom Cobrowse SDK; nada reaproveitável para o ecossistema Rust do zylos. |
| 6 | [zoom/isv-rivet-starter](https://github.com/zoom/isv-rivet-starter) | descartar | Starter em TypeScript de integração com Zoom (reuniões/usuários/webhooks via SDK Rivet) sem relação com agentes de IA em Rust do zylos |
| 7 | [zoom/meetingsdk-angular-sample](https://github.com/zoom/meetingsdk-angular-sample) | descartar | Exemplo oficial de SDK de reuniões Zoom em Angular, sem qualquer mecanismo relevante a agentes de IA ou Rust; licença ausente. |
| 8 | [zoom/meetingsdk-auth-endpoint-sample](https://github.com/zoom/meetingsdk-auth-endpoint-sample) | descartar | Amostra tutorial em Node.js que só assina JWT HS256 para o SDK de reuniões da Zoom; sem relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 9 | [zoom/meetingsdk-headless-linux-sample](https://github.com/zoom/meetingsdk-headless-linux-sample) | descartar | Amostra oficial em C++ do Zoom Meeting SDK para entrar em reuniões e gravar áudio/vídeo bruto no Linux; não há nenhum mecanismo reaproveitável para agentes de IA em Rust no zylos. |
| 10 | [zoom/meetingsdk-javascript-sample](https://github.com/zoom/meetingsdk-javascript-sample) | descartar | Amostra de tutorial do Zoom Meeting SDK em JavaScript (8 arquivos, ~3 KB) sem qualquer mecanismo reaproveitável para agentes de IA, sem licença e sem código além de chamar o SDK do Zoom. |
| 11 | [zoom/meetingsdk-linux-raw-recording-sample](https://github.com/zoom/meetingsdk-linux-raw-recording-sample) | descartar | Amostra oficial do SDK do Zoom em C++ para gravação bruta de reuniões, sem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 12 | [zoom/meetingsdk-react-sample](https://github.com/zoom/meetingsdk-react-sample) | descartar | Sample/tutorial oficial do Zoom Meeting SDK em React, sem qualquer mecanismo relacionado a agentes de IA ou ao zylos. |
| 13 | [zoom/meetingsdk-reactnative-quickstart](https://github.com/zoom/meetingsdk-reactnative-quickstart) | descartar | Quickstart tutorial do Zoom Meeting SDK em React Native, sem qualquer mecanismo reaproveitável para o zylos. |
| 14 | [zoom/meetingsdk-sample-signature-node.js](https://github.com/zoom/meetingsdk-sample-signature-node.js) | descartar | Amostra oficial do Zoom que só assina JWT HS256 para o Meeting SDK em um endpoint Express; nada reaproveitável para um projeto Rust de agentes de IA. |
| 15 | [zoom/meetingsdk-vuejs-sample](https://github.com/zoom/meetingsdk-vuejs-sample) | descartar | Exemplo oficial de tutorial do Zoom Meeting SDK em Vue.js, sem qualquer relação com agentes de IA, Rust ou mecanismos reaproveitáveis ao zylos. |
| 16 | [zoom/meetingsdk-web](https://github.com/zoom/meetingsdk-web) | descartar | É um pacote de distribuição do Zoom Meeting SDK (bundles minificados, WASMs e assets), sem código-fonte real, com licença por Termos de Uso que proíbe bots/IA — nada aproveitável ao zylos. |
| 17 | [zoom/meetingsdk-web-sample](https://github.com/zoom/meetingsdk-web-sample) | descartar | Amostra oficial do Zoom Meeting SDK (joinar reunião em página web via CDN/Vite/React) sem nenhum mecanismo reaproveitável para agentes de IA; o próprio postinstall avisa que bots não são suportados no SDK. |
| 18 | [zoom/node.js-chatbot](https://github.com/zoom/node.js-chatbot) | descartar | SDK Node.js para bots de chat da Zoom (OAuth, webhook, comandos de chat); nada reaproveitável para o stack Rust do zylos e o plano já cobre canais e OAuth de forma própria. |
| 19 | [zoom/rivet-javascript](https://github.com/zoom/rivet-javascript) | descartar | SDK oficial do Zoom em JavaScript (clients de API, OAuth e receivers de webhook); sem relação com agentes de IA em Rust e licença proprietária restritiva. |
| 20 | [zoom/rivet-javascript-sample](https://github.com/zoom/rivet-javascript-sample) | descartar | Exemplo tutorial em JavaScript de bot de standup para Zoom Team Chat via SDK Rivet; sem relação com agentes de IA Rust e sem licença definida. |
| 21 | [zoom/rivet-server-sample](https://github.com/zoom/rivet-server-sample) | descartar | Exemplo didático de servidores Express para o SDK Rivet da Zoom; código TypeScript trivial e repetitivo sem nenhum mecanismo reaproveitável para o zylos. |
| 22 | [zoom/rtms](https://github.com/zoom/rtms) | descartar | SDK Node/Python/C++ para entrar em reuniões Zoom e capturar mídia (áudio, vídeo, transcrição, chat) — nada relacionado a agentes de IA em Rust, e o plano não cobre nem pede integração com Zoom/RTMS. |
| 23 | [zoom/rtms-developer-preview-js](https://github.com/zoom/rtms-developer-preview-js) | descartar | Exemplo mínimo em JavaScript de ingestão de áudio/vídeo/transcrição de reunião Zoom via RTMS, sem relação com agentes de IA nem mecanismo reaproveitável ao plano do zylos. |
| 24 | [zoom/rtms-quickstart-js](https://github.com/zoom/rtms-quickstart-js) | descartar | Tutorial mínimo de quickstart da Zoom (1133 bytes) para transcrição de reuniões via RTMS, sem qualquer mecanismo reutilizável para o zylos. |
| 25 | [zoom/rtms-quickstart-py](https://github.com/zoom/rtms-quickstart-py) | descartar | Tutorial mínimo de quickstart da RTMS do Zoom (71 linhas de Python) sem nada reaproveitável para o zylos. |
| 26 | [zoom/rtms-samples](https://github.com/zoom/rtms-samples) | descartar | Amostras oficiais do Zoom RTMS (JS/Python/Java/Go/C++) para encaminhar áudio/vídeo de reuniões a serviços de transcrição; nada de agentes Rust, gateway, MCP, sandbox ou coordenação, sem sobreposição com o plano. |
| 27 | [zoom/server-to-server-oauth-token](https://github.com/zoom/server-to-server-oauth-token) | descartar | CLI de 1 arquivo JS só para pegar token OAuth Server-to-Server do Zoom e copiar para a área de transferência; sem mecanismo reaproveitável para o zylos. |
| 28 | [zoom/task-manager-sample](https://github.com/zoom/task-manager-sample) | descartar | App Next.js/Supabase de exemplo da Zoom para gerenciar tarefas com chatbot e cartões interativos; TypeScript/React, sem Rust e sem nada relacionado a agentes de IA, gateway de modelos ou qualquer subsistema do zylos. |
| 29 | [zoom/unsplash-chatbot](https://github.com/zoom/unsplash-chatbot) | descartar | Bot de exemplo da Zoom para buscar fotos do Unsplash em Node.js/Express; nada relacionado a agentes de IA, Rust ou aos mecanismos do zylos. |
| 30 | [zoom/user-level-oauth-starter](https://github.com/zoom/user-level-oauth-starter) | descartar | Starter Node/Express específico de Zoom (OAuth por usuário, tokens em MySQL) sem relação com o stack Rust e sem mecanismo que o plano não cubra. |
| 31 | [zoom/videosdk-auth-endpoint-sample](https://github.com/zoom/videosdk-auth-endpoint-sample) | descartar | Pequeno exemplo oficial da Zoom em Node.js que só assina JWT HS256 para o Video SDK; nada de agentes, gateways ou mecanismos reaproveitáveis ao zylos. |
| 32 | [zoom/videosdk-electron-sample](https://github.com/zoom/videosdk-electron-sample) | descartar | Amostra Electron/Vue do Zoom Video SDK (vídeo/áudio/whiteboard em meetings), sem relação com agentes de IA do zylos e sem arquivo de licença. |
| 33 | [zoom/videosdk-flutter-quickstart](https://github.com/zoom/videosdk-flutter-quickstart) | descartar | Quickstart em Flutter/Dart do Zoom Video SDK (vídeo/áudio em sessão), sem qualquer relação com agentes de IA, gateway, MCP, sandbox ou Rust; nada reaproveitável ao zylos. |
| 34 | [zoom/videosdk-nextjs-quickstart](https://github.com/zoom/videosdk-nextjs-quickstart) | descartar | Tutorial Next.js mínimo de vídeo com o SDK proprietário da Zoom (React hooks de UI de chamada e geração de JWT HS256); nada de agentes, gateway, MCP, sandbox ou mecanismo reaproveitável ao zylos. |
| 35 | [zoom/videosdk-react](https://github.com/zoom/videosdk-react) | descartar | SDK React de videoconferência do Zoom, sem qualquer relação com agentes de IA, Rust ou os domínios do zylos |
| 36 | [zoom/videosdk-reactnative-quickstart](https://github.com/zoom/videosdk-reactnative-quickstart) | descartar | Quickstart oficial do Zoom Video SDK para React Native (vídeo/áudio em sessão + gerador de JWT); nada relacionado a agentes, gateway, MCP ou qualquer parte do zylos. |
| 37 | [zoom/videosdk-vue-nuxt-quickstart](https://github.com/zoom/videosdk-vue-nuxt-quickstart) | descartar | Quickstart tutorial de videochamada Zoom VideoSDK em Vue/Nuxt, sem relação com agentes de IA, gateway, CLI, cockpit, MCP ou qualquer mecanismo do zylos. |
| 38 | [zoom/videosdk-web-helloworld](https://github.com/zoom/videosdk-web-helloworld) | descartar | Tutorial oficial hello world do Zoom Video SDK (TypeScript/Vite): só entra em sessão de vídeo e gera token JWT, sem relação com agentes de IA ou Rust. |
| 39 | [zoom/vote-chatbot](https://github.com/zoom/vote-chatbot) | descartar | Bot de votação em chat do Zoom (JavaScript/Express, ~5 KB), sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos. |
| 40 | [zoom/webhook-sample](https://github.com/zoom/webhook-sample) | descartar | Tutorial mínimo em Node.js/Express (um arquivo de ~2 KB) validando assinatura HMAC de webhook do Zoom; nada reaproveitável para o zylos em Rust. |
| 41 | [zoom/webhook-sample-node.js](https://github.com/zoom/webhook-sample-node.js) | descartar | Exemplo tutorial oficial do Zoom (um único index.js de ~2 KB com validação de HMAC de webhook), sem mecanismo reaproveitável para o zylos. |
| 42 | [zoom/webhook-to-postgres](https://github.com/zoom/webhook-to-postgres) | descartar | App mínimo de exemplo da Zoom em Node/Express que só valida HMAC de webhook e grava eventos no Postgres; JavaScript pequeno, sem licença e sem nada que o plano Rust do zylos não cubra melhor. |
| 43 | [zoom/websocket-js-sample](https://github.com/zoom/websocket-js-sample) | descartar | Exemplo tutorial em JavaScript do WebSocket da Zoom (OAuth client credentials + heartbeat), sem relação com agentes de IA em Rust nem mecanismo reaproveitável que o plano não cubra. |
| 44 | [zoom/websocket-redis-example](https://github.com/zoom/websocket-redis-example) | descartar | Exemplo tutorial de JavaScript (~2 KB, 2 arquivos) que conecta ao WebSocket de eventos do Zoom e grava eventos brutos no Redis; sem licença, sem mecanismo reutilizável para o zylos. |
| 45 | [zoom/zcc-javascript-quickstart](https://github.com/zoom/zcc-javascript-quickstart) | descartar | Quickstart de app Zoom em JavaScript (OAuth + deeplink), sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos |
| 46 | [zoom/zcc-nextjs-sample](https://github.com/zoom/zcc-nextjs-sample) | descartar | Exemplo oficial Zoom Contact Center em Next.js/TypeScript com boilerplate shadcn e um TODO no hero; nada relacionado a agentes de IA, Rust ou qualquer mecânica do zylos. |
| 47 | [zoom/zoom_rtms_langchain_sample](https://github.com/zoom/zoom_rtms_langchain_sample) | descartar | Exemplo tutorial em Python do Zoom RTMS que extrai itens de ação de transcrições com LangChain/Claude, sem relação com os domínios do zylos (Rust, gateway, MCP, sandbox, agentes) e sem licença. |
| 48 | [zoom/zoom-erp-chatbot-sample](https://github.com/zoom/zoom-erp-chatbot-sample) | descartar | Chatbot de integração Zoom↔Oracle ERP em JavaScript Express, sem relação com agentes de IA, gateway de modelos ou qualquer mecanismo do zylos. |
| 49 | [zoom/zoom-plugin](https://github.com/zoom/zoom-plugin) | descartar | Repositório sem nenhum código real: só arquivos de documentação/skills em Markdown, com zero bytes de código. |
| 50 | [zoom/crm-sample](https://github.com/zoom/crm-sample) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### zoom/api — descartar

- Código: 208 arquivos, 33 KB; linguagens: js 11 arq., rb 2 arq., sh 1 arq., php 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerador de documentação Middleman que apenas configura diretórios de assets e engine Markdown — `config.rb` · `config`
✓ Extensão Ruby que divide nomes de linguagem de bloco de código para abas de destaque — `lib/multilang.rb` · `Multilang`
✓ Classe PHP que converte uma especificação OpenAPI v2 em páginas Markdown para o Slate, sem lógica de API em si — `openapi2slate.php` · `OpenAPI2Slate`
✓ Script de deploy do site gerado para branch gh-pages do git — `deploy.sh` · `incremental_deploy`
✓ Busca client-side com lunr.js sobre títulos h1/h2 do site de docs — `source/javascripts/app/_search.js` · `search`
✓ Alternância de abas de linguagem nos exemplos da documentação — `source/javascripts/app/_lang.js` · `setupLanguages`
✗ Docs de endpoints REST do Zoom (reuniões, webinars, relatórios etc.), só referência de API — `source/includes/meetings/post_userId_meetings.md.erb` · `post_userId_meetings`

### zoom/appssdk — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo-fonte; só distribuição empacotada e documentação — `package.json` · `não há símbolos — nenhum trecho de código foi fornecido`
✗ Arquivos de declaração de tipos de um SDK JavaScript empacotado, não código Rust — `dist/sdk.d.ts` · `não há símbolos — nenhum trecho de código foi fornecido`
✗ Bundle ESM do SDK, artefato de build sem fonte associada no repositório — `dist/sdk.es.js` · `não há símbolos — nenhum trecho de código foi fornecido`
✗ Bundle de módulo do SDK, sem código-fonte original (0 KB de código) — `dist/sdk.module.js` · `não há símbolos — nenhum trecho de código foi fornecido`
✗ Apenas licença e README além dos artefatos de dist; nenhuma implementação analisável — `README.md` · `não há símbolos — nenhum trecho de código foi fornecido`

### zoom/catbot — descartar

- Código: 29 arquivos, 9 KB; linguagens: js 12 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html). (modelo: Licença proprietária da Zoom (Terms of Use da Zoom API), não é open source permissiva)
- Serve ao zylos: nada
- Já no plano: não

✓ Monta um servidor Express e delega o roteamento do bot ao middleware oficial da Zoom via botservice(expressApp, botConfig) — `app.js` · `botservice`
✓ Busca foto aleatória na API thecatapi com chave de ambiente e envia mensagem interativa no Zoom Chat — `src/catPicture.js` · `zoomApp.sendMessage`
✓ Registra voto (up/down) enviando POST para a API de votos do thecatapi com o valor do botão clicado — `src/catVote.js` · `payload.actionItem.value`
✓ Handler de autenticação OAuth que está quase todo comentado e apenas renderiza a página index — `src/auth.js` · `res.render`
✓ Handler do comando slash que apenas responde com uma lista fixa de três botões (apple, banana, durian) — `src/vote.js` · `zoomWebhook`
✓ Handler para comandos desconhecidos que responde com mensagem de ajuda estática — `src/noCommand.js` · `zoomError`
✗ Handler de ações de mensagem interativa que só confirma a escolha do usuário — `src/interactive_message_actions.js` · `zoomWebhook.payload`

### zoom/chatbot-nodejs-quickstart — descartar

- Código: 20 arquivos, 29 KB; linguagens: js 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com Helmet/CORS, rotas de webhook, OAuth, mensagens e assinatura, mais health check — `server.js` · `app.listen`
✓ Handler de webhook do Zoom que verifica assinatura HMAC v0 e despacha eventos (bot_notification, interactive_message_actions, endpoint.url_validation) — `routes/zoom-webhookHandler.js` · `handleZoomWebhook`
✓ Verificação de assinatura de webhook via HMAC-SHA256 com x-zm-signature e timestamp — `utils/validation.js` · `verifyZoomWebhookSignature`
✓ Cliente Anthropic com streaming SSE (parser de frames event:/data:, content_block_delta) e histórico de conversa em Map por JID — `utils/anthropic.js` · `callAnthropicAPI`
✓ Envio de mensagem rich content ao Zoom com token de chatbot e reply_to opcional — `utils/zoom-api.js` · `sendChatMessage`
✓ Fluxo OAuth com state anti-CSRF em sessão e troca de código por token — `routes/oauth-routes.js` · `exchangeCodeForAccessToken`
✓ Rota que assina cartões interativos com HMAC v0 usando o client secret — `routes/signature-routes.js` · `router.post`
✓ Middleware de validação/sanitização de payloads (limite de 4096 chars, remoção de caracteres de controle) — `utils/validation.js` · `sanitizeMessage`

### zoom/cobrowsesdk-auth-endpoint-sample — descartar

- Código: 14 arquivos, 4 KB; linguagens: js 3 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/). (modelo: Termos de Uso do Video SDK da Zoom (não é licença open source livre))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com uma única rota POST que assina um JWT HS256 com a chave e segredo do Zoom SDK — `src/index.js` · `app.post`
✓ Payload do token inclui app_key, role_type, user_id, user_name, iat e exp com expiração padrão de 2 horas — `src/index.js` · `oPayload`
✓ Assinatura do token feita com KJUR.jws.JWS.sign usando o segredo do ambiente — `src/index.js` · `KJUR`
✓ Validadores curried que checam tipo, faixa e tamanho máximo de campos do corpo da requisição — `src/validations.js` · `isBetween`
✓ Executor de validação que coleta erros por propriedade e retorna objeto {property, reason} — `src/validations.js` · `validateRequest`
✓ Funções utilitárias genéricas de checagem (string definida, array de strings, erro de validação) — `src/utils.js` · `isValidationError`
✓ Coerção de campos string para inteiros em role e expirationSeconds antes de validar — `src/index.js` · `coerceRequestBody`
✓ Licença não é open source livre: uso sujeito aos Termos de Uso do Video SDK da Zoom — `LICENSE.md` · `Use of this sample app is subject to our`

### zoom/isv-rivet-starter — descartar

- Código: 14 arquivos, 14 KB; linguagens: ts 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que inicia clientes S2S OAuth do SDK @zoom/rivet para usuários e reuniões — `src/modules.ts` · `UsersS2SAuthClient`
✓ CRUD de reuniões delegando ao cliente Zoom e persistindo em JSON via lowdb — `src/endpoints/meetings.ts` · `startMeetingsEndpoints`
✓ Criação de usuários Zoom com e-mail no domínio isv. e mapeamento de zoomId em db.json — `src/endpoints/users.ts` · `startUserEndpoints`
✓ Rota utilitária que gera assinatura JWT HS256 para SDK de reunião — `src/endpoints/utils.ts` · `startUtils`
✓ Consumo de webhooks de reuniões apenas logando o payload — `src/events/meetings_events.ts` · `startMeetingsEvents`
✓ Consumo de webhooks de usuários apenas logando o payload — `src/events/user_events.ts` · `startUserEvents`
✓ Bootstrap do servidor em porta de 1024-65535 via argv/env — `src/index.ts` · `startServer`

### zoom/meetingsdk-angular-sample — descartar

- Código: 24 arquivos, 5 KB; linguagens: ts 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Bootstrap de aplicativo Angular que inicializa o SDK embutido do Zoom para entrar em reuniões — `src/app/app-new.component.ts` · `ZoomMtgEmbedded.createClient`
✓ Componente que chama o ZoomMtg (SDK não embutido) com preLoadWasm e prepareWebSDK — `src/app/app.component.ts` · `ZoomMtg.preLoadWasm`
✓ Pega assinatura de reunião via POST HTTP a um endpoint de auth configurado manualmente — `src/app/app.component.ts` · `getSignature`
✓ Junta-se à reunião com meetingNumber, senha e tokens zak fora do NgZone — `src/app/app-new.component.ts` · `startMeeting`
✓ Módulo Angular trivial com BrowserModule e HttpClient — `src/app/app.module.ts` · `AppModule`
✓ Flags para desabilitar patch do zone em requestAnimationFrame e evento message — `src/zone-flags.ts` · `__Zone_disable_requestAnimationFrame`
✓ Nada de agente, gateway, ferramentas ou protocolos de IA em todo o trecho — `src/main.ts` · `platformBrowserDynamic`

### zoom/meetingsdk-auth-endpoint-sample — descartar

- Código: 13 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/). (modelo: Zoom API License and Terms of Use (LICENSE.md), não é licença de código aberto padrão)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que assina um JWT HS256 com KJUR/jsrsasign contendo appKey, meetingNumber, role e exp, e devolve a assinatura — `src/index.js` · `KJUR`
✓ Rota POST '/' que valida o corpo, gera iat/exp e retorna { signature, sdkKey } — `src/index.js` · `app.post`
✓ Coerção de campos string para número no corpo da requisição (role, expirationSeconds, videoWebRtcMode) — `src/index.js` · `coerceRequestBody`
✓ Validadores curried de propriedades com retorno de erro { property, reason } — `src/validations.js` · `inNumberArray`
✓ Validador de faixa numérica para expirationSeconds (1800 a 172800) — `src/validations.js` · `isBetween`
✓ Validador de esquema que exige todos ou nenhum dos campos obrigatórios (meetingNumber, role) — `src/validations.js` · `isRequiredAllOrNone`
✓ Executor de validações que concatena erros de esquema e de propriedades e filtra pelos que são erro — `src/validations.js` · `validateRequest`

### zoom/meetingsdk-headless-linux-sample — descartar

- Código: 35 arquivos, 23 KB; linguagens: h 13 arq., cpp 11 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Inicializa o SDK do Zoom, autentica com JWT gerado de clientId/clientSecret e entra ou inicia reunião via linha de comando — `src/Zoom.cpp` · `Zoom::auth`
✓ Gera token JWT HS256 com iat/exp de 24 horas para autenticar no SDK — `src/Zoom.cpp` · `Zoom::generateJWT`
✓ Entra na reunião sem login com meetingNumber, senha e tokens opcionais ZAK/app privilege/on-behalf — `src/Zoom.cpp` · `Zoom::join`
✓ Inicia gravação bruta assinando como delegate de áudio e vídeo com resolução 720p — `src/Zoom.cpp` · `Zoom::startRawRecording`
✓ Analisa URL de convite do Zoom extraindo meetingId e pwd da query — `src/Config.cpp` · `Config::parseUrl`
✓ Interface de CLI com CLI11 com subcomandos RawAudio (PCM, áudio separado por participante, transcrição) e RawVideo (YUV) — `src/Config.cpp` · `Config::Config`
✓ Callback de autenticação que falha com abort() em caso de erro do SDK — `src/events/AuthServiceEvent.cpp` · `AuthServiceEvent::onAuthenticationReturn`
✓ Processo roda como singleton com GMainLoop do glib e tratamento de SIGINT/SIGTERM — `src/main.cpp` · `run`

### zoom/meetingsdk-javascript-sample — descartar

- Código: 8 arquivos, 3 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pré-carrega o WASM do SDK do Zoom e inicializa o SDK web antes de entrar na reunião — `client-view.js` · `ZoomMtg.preLoadWasm`
✓ Busca a assinatura de autenticação via fetch POST para um endpoint externo e inicia a reunião com o resultado — `client-view.js` · `getSignature`
✓ Inicializa o ZoomMtg com leaveUrl, patchJsMedia e leaveOnPageUnload e chama ZoomMtg.join com número de reunião, senha e tokens — `client-view.js` · `startMeeting`
✓ Visão em componente cria um cliente embutido do SDK do Zoom — `component-view.js` · `ZoomMtgEmbedded.createClient`
✓ Mesma lógica de assinatura via fetch POST duplicada na visão de componente — `component-view.js` · `getSignature`
✓ Cliente embutido é inicializado num elemento DOM (zoomAppRoot) e então entra na reunião com assinatura e tokens — `component-view.js` · `startMeeting`
✗ Arquivo central é apenas marcação HTML de página de exemplo, com gif de demonstração em images/ — `index.html` · `favicon.ico`

### zoom/meetingsdk-linux-raw-recording-sample — descartar

- Código: 34 arquivos, 23 KB; linguagens: cpp 11 arq., h 10 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa callbacks de autenticação do SDK do Zoom com ponteiro de função para sucesso e tratamento de JWT inválido — `demo/AuthServiceEventListener.cpp` · `onAuthenticationReturn`
✓ Trata expiração de identidade e reautenticação do Zoom como callbacks vazios que só imprimem mensagens — `demo/AuthServiceEventListener.cpp` · `onZoomAuthIdentityExpired`
✓ Recebe eventos de participantes e dispara callbacks apenas para mudança de host e co-host, deixando os demais vazios — `demo/MeetingParticipantsCtrlEventListener.cpp` · `onHostChangeNotification`
✓ Reage à concessão de privilégio de gravação disparando o callback onIsGivenRecordingPermission — `demo/MeetingRecordingCtrlEventListener.cpp` · `onRecordPrivilegeChanged`
✓ Aceita automaticamente diálogos de lembrete do SDK sem lógica além de impressão no stderr — `demo/MeetingReminderEventListener.cpp` · `onReminderNotify`
✓ Declara interfaces do SDK de gravação/local/cloud recording puramente como overrides de documentação — `demo/MeetingRecordingCtrlEventListener.h` · `MeetingRecordingCtrlEventListener`
✗ Projeto de exemplo do SDK com Dockerfiles para várias distribuições e script de PulseAudio, sem testes nem lógica de produto — `demo/CMakeLists.txt` · `CMakeLists.txt`

### zoom/meetingsdk-react-sample — descartar

- Código: 23 arquivos, 5 KB; linguagens: js 3 arq., tsx 3 arq., ts 1 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html). (modelo: Zoom Terms of Use (Zoom API License and Terms of Use), sem licença de código aberto)
- Serve ao zylos: nada
- Já no plano: não

✓ Inicia o SDK do Zoom com pré-carregamento de WASM e preparação do Web SDK — `src/App.tsx` · `ZoomMtg.preLoadWasm`
✓ Busca assinatura de reunião em endpoint de autenticação via POST — `src/App.tsx` · `getSignature`
✓ Inicializa e entra em reunião com ZoomMtg.init/ZoomMtg.join — `src/App.tsx` · `startMeeting`
✓ Variante de visualização em componente embutido do SDK — `src/App-New.tsx` · `ZoomMtgEmbedded.createClient`
✓ Inicializa o cliente embutido com zoomAppRoot e idioma — `src/App-New.tsx` · `client.init`
✓ Renderiza o app React na raiz do documento — `src/main.tsx` · `createRoot`
✓ Reporta métricas web-vitals (CLS, FID, FCP, LCP, TTFB) — `src/reportWebVitals.js` · `reportWebVitals`

### zoom/meetingsdk-reactnative-quickstart — descartar

- Código: 58 arquivos, 7 KB; linguagens: js 6 arq., kt 2 arq., swift 1 arq., tsx 1 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera JWT HS256 com credenciais do Zoom no cliente para autenticar o SDK — `src/JWT.ts` · `generateJwt`
✓ Componente React que envolve o app no provedor do SDK do Zoom com jwtToken e domínio — `src/App.tsx` · `ZoomSDKProvider`
✓ Entra em reunião do Zoom com meetingNumber, usuário e senha fixados em config — `src/App.tsx` · `joinMeeting`
✓ Hook que expõe a instância do SDK do Zoom para o componente — `src/App.tsx` · `useZoom`
✓ Boilerplate padrão de Activity React Native com delegado do New Architecture — `android/app/src/main/java/com/rnmeetingsdkquickstart/MainActivity.kt` · `createReactActivityDelegate`
✓ Boilerplate padrão de AppDelegate iOS React Native com bridge — `ios/RNMeetingSDKQuickstart/AppDelegate.swift` · `RCTAppDelegate`
✓ Aplicação Android padrão com lista de pacotes autolinkados, sem lógica própria — `android/app/src/main/java/com/rnmeetingsdkquickstart/MainApplication.kt` · `MainApplication`

### zoom/meetingsdk-sample-signature-node.js — descartar

- Código: 13 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/). (modelo: Zoom API License and Terms of Use (uso restrito da API/SDK da Zoom, não é licença open source permissiva))
- Serve ao zylos: nada
- Já no plano: não

✓ Endpoint Express que assina um JWT HS256 com appKey/secret do Zoom Meeting SDK e devolve {signature, sdkKey} — `src/index.js` · `KJUR.jws.JWS.sign`
✓ Validação de corpo por validadores curried: role só 0 ou 1, expirationSeconds entre 1800 e 172800 — `src/validations.js` · `inNumberArray`
✓ Regra de esquema que exige todos ou nenhum dos campos obrigatórios (meetingNumber/role) — `src/validations.js` · `isRequiredAllOrNone`
✓ Executor genérico de validação que concatena erros de esquema e de propriedade — `src/validations.js` · `validateRequest`
✓ Coerção de campos numéricos que vêm como string no corpo da requisição — `src/index.js` · `coerceRequestBody`
✓ Expiração do token padrão de 2 horas quando expirationSeconds não é enviado — `src/index.js` · `oPayload`
✓ Projeto é amostra de 13 arquivos, ~4 KB, Node/Express com deploy no Render; sem qualquer relação com agentes, MCP ou gateway de modelos — `package.json` · `index.js`

### zoom/meetingsdk-vuejs-sample — descartar

- Código: 19 arquivos, 4 KB; linguagens: vue 3 arq., js 2 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html). (modelo: Zoom API License and Terms of Use (zoom.us/docs/en-us/zoom_api_license_and_tou.html), licença proprietária não permissiva)
- Serve ao zylos: nada
- Já no plano: não

✓ Componente que carrega o SDK do Zoom e junta-se a uma reunião com assinatura buscada de um endpoint vazio (authEndpoint='') — `src/components/HelloWorld.vue` · `getSignature`
✓ Inicializa e entra na reunião via ZoomMtg.init/ZoomMtg.join com valores de exemplo fixos — `src/components/HelloWorld.vue` · `startMeeting`
✓ Versão de cliente embutido do SDK (ZoomMtgEmbedded.createClient) que renderiza em um div do DOM — `src/components/HelloWorldNew.vue` · `ZoomMtgEmbedded`
✓ Credenciais e número de reunião hardcoded com placeholders ('123456789', senha vazia) — `src/components/HelloWorld.vue` · `meetingNumber`
✓ Configuração padrão de Vite com plugin Vue e alias '@' — nada específico do projeto — `vite.config.js` · `defineConfig`
✓ Componente boilerplate de scaffold do Vue (HelloWorld) sem lógica própria — `src/components/HelloWorld.vue` · `ZoomMtg`

### zoom/meetingsdk-web — descartar

- Código: 207 arquivos, 5 KB; linguagens: js 4 arq.; licença detectada: LICENSE.md: Use of this SDK is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html) (modelo: Zoom Terms of Use (zoom.us/docs/en-us/zoom_api_license_and_tou.html), restritiva: SDK reservado para uso humano, proíbe explicitamente bots e AI notetakers)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que lê os bundles dist e extrai versões dos módulos WASM de áudio e vídeo de MediaStream (js_media) — só verificação de artefatos publicados, não lógica reaproveitável — `check.js` · `getWasmVersion`
✓ Função que extrai a versão do js_media procurando a âncora 'Web-Media-' no minificado — `check.js` · `getJsMediaVersion`
✓ Verificação que detecta se os bundles apontam para source.zoomgov.com/.mil e falha o processo se não houver source.zoom.us — gate de CI do próprio Zoom — `check.js` · `checkSourceUrl`
✓ Bundle UMD minificado do client view — artefato publicado, não código legível — `dist/client-view.umd.min.js` · `client-view`
✓ Bundle minificado do SDK de reunião (v6.10.5), distribuição compilada sem fonte — `dist/zoom-meeting-6.10.5.min.js` · `zoom-meeting`
✓ Pacote de mídia AV minificado com WASMs de vídeo/áudio compartilhado — binários do webclient do Zoom — `dist/lib/av/js_media.min.js` · `js_media`
✗ Postinstall que apenas imprime aviso de que o SDK é para uso humano e não suporta bots/IA, apontando para @zoom/rtms — `postinstall.js` · `postinstall`
✗ Duplicação do bundle ESM em duas variantes (dist/esm e dist/ui) — só redistribuição de build, sem lógica nova — `dist/ui/zoomus-websdk.esm.js` · `zoomus-websdk.esm.js`

### zoom/meetingsdk-web-sample — descartar

- Código: 69 arquivos, 17 KB; linguagens: js 10 arq., mjs 2 arq., cjs 2 arq., ts 2 arq., tsx 1 arq.; licença detectada: LICENSE.md: Use of this SDK is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/) (modelo: Zoom API License and Terms of Use (LICENSE.md; não é licença open source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Página de exemplo que pede assinatura a um endpoint de auth em localhost e abre meeting.html para entrar em reunião — `CDN/js/index.js` · `getSignature`
✓ App React que usa o SDK embutido para criar cliente ZoomMtgEmbedded e fazer init/join — `Components/src/index.tsx` · `zmClient`
✓ Variante local com import ESM do @zoom/meetingsdk (ZoomMtg) para join de reunião — `Local/js/index.js` · `ZoomMtg`
✓ Servidor Node de dev que sobe dois Vite com cabeçalhos de isolamento COOP/COEP e proxy para meeting.html — `CDN/corp.js` · `startServers`
✓ Config Vite multi-página (mpa) que emite scripts estáticos e HTML de 4 páginas — `CDN/vite.config.mjs` · `defineConfig`
✓ Configuração de commitlint com regra custom de referência Jira no assunto do commit — `Components/commitlint.config.cjs` · `configBase`
✓ Script postinstall apenas informativo, dizendo que o SDK não suporta bots ou AI notetakers e apontando para @zoom/rtms — `Components/postinstall.js` · `console.log`

### zoom/node.js-chatbot — descartar

- Código: 65 arquivos, 34 KB; linguagens: js 53 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. É um SDK JavaScript específico para a plataforma de chat da Zoom, sem mecanismos genéricos que o plano do zylos não cubra melhor (canais próprios no F15.8, OAuth no F16.6, MCP no F27).
- Já no plano: não

✓ Cliente de chat que registra comandos e faz roteamento de mensagens recebidas por webhook, com respostas automáticas de ajuda — `src/client/index.js` · `Client`
✓ Validação/roteamento de payloads de webhook usando appKey e verification_token antes de despachar eventos — `src/client/index.js` · `route`
✓ Fluxo OAuth2 com conexões de usuário por código de autorização, refresh token ou tokens prontos — `src/oauth2/index.js` · `Oauth2`
✓ Envio de mensagens de chat para um destinatário via ClientApp autenticado — `src/client/index.js` · `_autoBackMsg`
✓ Gatilho de eventos por emissão própria (padrão emitter) para comandos, ações e mensagens — `src/utils/index.js` · `Event`
✓ Camada de requisição HTTP e transformação de payloads dos plugins — `src/utils/request.js` · `request`
✓ Pacote exportado com oauth2, client, setting e log como API pública da biblioteca — `src/index.js` · `setting`
✗ Apenas um teste unitário em todo o repositório, sobre a configuração — `tests/units/config.test.js` · `config.test.js`

### zoom/rivet-javascript — descartar

- Código: 33 arquivos, 258 KB; linguagens: cjs 10 arq., mjs 10 arq.; licença detectada: LICENSE.md: Use of this SDK is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/).  (modelo: Proprietária (Zoom API License and Terms of Use, conforme LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote que exporta apenas clients por produto do Zoom (Chatbot, Commerce, Users, Marketplace, Phone, Accounts, Meetings, VideoSdk) — `index.cjs` · `VideoSdk`
✓ SDK JavaScript/Node que consome APIs via axios e valida assinatura HMAC-SHA256 de webhooks do Zoom — `accounts/accounts.cjs` · `CommonHttpRequest`
✓ Verificação de eventos do Zoom pela assinatura v0 do webhook antes de processar o payload — `chatbot/chatbot.mjs` · `isEventVerified`
✓ Resposta ao desafio de validação de URL do endpoint com HMAC do plainToken — `accounts/accounts.mjs` · `hashUrlValidationEvent`
✓ Receiver de webhooks embutido em AWS Lambda que emite eventos para listeners registrados — `commerce/commerce.cjs` · `AwsLambdaReceiver`
✓ Barramento de eventos local com listeners por nome de evento e predicados de filtro — `chatbot/chatbot.cjs` · `EventManager`
✓ Fluxo OAuth com verificação de state e erros tipados (token inexistente, refresh falho, state inválido) — `accounts/accounts.cjs` · `OAuthStateVerificationFailedError`
✓ Logger simples com níveis e severidades numéricas — `accounts/accounts.cjs` · `ConsoleLogger`

### zoom/rivet-javascript-sample — descartar

- Código: 8 arquivos, 5 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra comandos de barra (/help, /start) num chatbot do Zoom através de webEventConsumer.onSlashCommand — `index.js` · `onSlashCommand`
✓ Cria cliente de chatbot com clientId/clientSecret/secretToken de webhook vindos de variáveis de ambiente — `index.js` · `ChatbotClient`
✓ Cria cliente de Team Chat com opções de instalador (redirectUri, stateStore) para OAuth — `index.js` · `TeamChatClient`
✓ Lista canais do usuário via endpoints de canais de chat e procura o canal pelo nome — `index.js` · `listUsersChannels`
✓ Lista membros de um canal de chat e formata nomes (primeiro/último) — `index.js` · `listChannelMembers`
✓ Trata edição de campos interativos num app card e atualiza a mensagem do chatbot — `index.js` · `createUpdatedAppCard`
✓ Edita mensagem do chatbot chamando endpoint editChatbotMessage com robot_jid e conteúdo do card — `index.js` · `editChatbotMessage`
✓ Projeto de 8 arquivos com um único arquivo JS (~4,7 KB), README, package.json e capturas de tela; sem licença — `package.json` · `index.js`

### zoom/rivet-server-sample — descartar

- Código: 17 arquivos, 39 KB; linguagens: ts 10 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de execução que escolhe OAuth (UserOAuth/S2SOAuth) e módulo (users, meetings, accounts, teamchat, phone, videosdk_api) e roda com npx tsx na porta informada — `run.sh` · `help`
✓ Servidor Express que instancia o cliente S2S do SDK Rivet de contas e consome eventos de webhook (account.settings_updated) além de expor endpoints CRUD — `rivet-modules/S2SOAuth/accounts.ts` · `AccountsS2SAuthClient`
✓ Servidor Express com cliente S2S de reuniões, registrando eventos meeting.created/deleted/updated e endpoints getmeeting/createmeeting/deletemeeting/updatemeeting — `rivet-modules/S2SOAuth/meetings.ts` · `MeetingsS2SAuthClient`
✓ Servidor Express de telefone com dezenas de eventos registrados (phone.sms_sent, caller_ringing etc.) e endpoints de call logs, números e planos — `rivet-modules/S2SOAuth/phone.ts` · `PhoneS2SAuthClient`
✓ Servidor Express de Team Chat com eventos de canais e mensagens e endpoints como sendchatmessage e retrieveThread — `rivet-modules/S2SOAuth/teamchat.ts` · `TeamChatS2SAuthClient`
✓ Servidor Express de usuários com OAuth de instalador (redirectUri, stateStore) além do CRUD padrão — `rivet-modules/UserOAuth/accounts.ts` · `installerOptions`
✓ Credenciais lidas de variáveis de ambiente via dotenv (CLIENT_ID, CLIENT_SECRET, WEBHOOK_SECRET_TOKEN) sem cofre nem rotação — `rivet-modules/S2SOAuth/users.ts` · `startServer`

### zoom/rtms — descartar

- Código: 101 arquivos, 339 KB; linguagens: js 6 arq., cpp 4 arq., h 2 arq., ts 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente nativo Node.js que envolve o SDK C++ do Zoom RTMS via N-API, com join/poll/release e callbacks de áudio, vídeo, transcrição e chat — `src/node.cpp` · `NodeClient`
✓ Binding Python com pybind11 que gerencia GIL e mutex para evitar deadlock entre poll() e release() — `src/python.cpp` · `PyClient`
✓ Camada C++ que lê defensivamente memória do SDK (cópia fault-safe via process_vm_readv no Linux) — `src/rtms.cpp` · `safeCopyCString`
✓ Modela metadados da reunião, incluindo intérprete de IA com idiomas-alvo e consentimento de clonagem de voz — `src/rtms.h` · `AiInterpreter`
✓ Validação de parâmetros de áudio: codec OPUS exige 48kHz e frameSize coerente com sampleRate/duração — `src/rtms.cpp` · `AudioParams::validate`
✓ Logger estruturado com sink customizável (pino/OTel), formato JSON/progressive e escape de caracteres de controle contra injeção em logs — `index.ts` · `Logger`
✓ Suíte e2e extensa de bots de reunião com proxy, webhooks e vetores de teste — `tests/e2e/run.js` · `run`
✓ Enums de protocolo (tipos de mídia, estados de sessão/eventos) como fonte única de verdade para os bindings — `src/rtms.h` · `MEDIA_DATA_TYPE`

### zoom/rtms-developer-preview-js — descartar

- Código: 6 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Recebe eventos de webhook do Zoom e filtra apenas o evento meeting.rtms_started — `index.js` · `rtms.onWebhookEvent`
✓ Cria um cliente RTMS por reunião a partir do payload do webhook — `index.js` · `rtms.Client`
✓ Configura parâmetros de vídeo H.264/720p/30fps para o cliente da reunião — `index.js` · `setVideoParameters`
✓ Registra handler que recebe fluxo de vídeo bruto com nome do participante nos metadados — `index.js` · `onVideoData`
✓ Registra handler que recebe fluxo de áudio da reunião — `index.js` · `onAudioData`
✓ Registra handler que imprime a transcrição da reunião com nome do falante — `index.js` · `onTranscriptData`
✓ Entra na reunião usando o payload do webhook diretamente — `index.js` · `client.join`
✓ Projeto é um único arquivo de ~1,4 KB com dependência no SDK @zoom/rtms — `package.json` · `@zoom/rtms`

### zoom/rtms-quickstart-js — descartar

- Código: 6 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Recebe eventos de webhook do Zoom e diferencia meeting.rtms_started de meeting.rtms_stopped — `index.js` · `onWebhookEvent`
✓ Mantém um Map de clientes RTMS por stream_id para acompanhamento de sessões ativas — `index.js` · `clients`
✓ Registra callback de transcrição que imprime nome do participante e texto com timestamp no console — `index.js` · `onTranscriptData`
✓ Cria um cliente RTMS e entra na reunião usando o payload do webhook diretamente — `index.js` · `rtms.Client`
✓ Remove o cliente e chama leave() quando a reunião para — `index.js` · `leave`
✓ Depende unicamente do pacote @zoom/rtms sem lógica própria além de ~30 linhas de colagem — `package.json` · `dependencies`

### zoom/rtms-quickstart-py — descartar

- Código: 6 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Recebe webhooks do Zoom e filtra os eventos meeting.rtms_started e meeting.rtms_stopped — `main.py` · `handle_webhook`
✓ Cria um cliente RTMS por stream e guarda em um dicionário em memória indexado por stream_id — `main.py` · `clients`
✓ Assina dados de transcrição da reunião e imprime texto com timestamp e nome do usuário — `main.py` · `on_transcript_data`
✓ Entra na reunião com o payload do webhook — `main.py` · `client.join`
✓ Sai e remove o cliente ao parar a transmissão — `main.py` · `client.leave`
✗ Projeto de um único arquivo (1 KB de código), sem testes, sem módulos e sem arquivo de licença — `pyproject.toml` · `main.py`

### zoom/rtms-samples — descartar

- Código: 1008 arquivos, 32 KB; linguagens: js 287 arq., py 27 arq., java 22 arq., ts 11 arq., jsx 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço Node/Express que recebe webhooks do Zoom (meeting.rtms_started/stopped), inicializa o RTMSManager e encaminha chunks de áudio L16 16 kHz mono ao AssemblyAI — `audio/send_audio_to_assemblyai_transcribe_service_js/index.js` · `RTMSManager`
✓ Gerenciador central de conexão RTMS com init/start/stop, manipulação de eventos de webhook/websocket e ofuscação de segredos na configuração — `audio/send_audio_to_aws_transcribe_service_js/index.js` · `redactSecrets`
✓ Cliente do SDK @zoom/rtms que configura parâmetros de áudio/vídeo (H264 HD, L16 mono) e lida com onAudioData/onTranscriptData por reunião, mantendo clientes em um Set/Map — `audio/send_audio_to_aws_transcribe_service_sdk/index.js` · `setAudioParamsCompat`
✓ Ponte de áudio da reunião para a OpenAI Realtime API com taxa de amostragem configurável mapeada para constantes do RTMS (8k/16k/32k/48k) — `audio/send_audio_to_openai_realtime_api/index.js` · `rtmsAudioSampleRateParam`
✓ Helper compartilhado de desligamento controlado que fecha o servidor HTTP e para o RTMSManager via sinais — `library/javascript/commonHelpers/gracefulShutdown.js` · `installGracefulShutdown`
✗ Coleção de helpers reutilizáveis de mídia: preenchimento de lacunas de áudio/vídeo, buffer de jitter, analisador de fluxo H264 — `library/javascript/commonHelpers/gapfiller/VideoJitterBuffer.js` · `AudioGapFiller`
✗ Pipeline de migração bot→RTMS com clientes REST com retentativa, assinatura de webhook, controlador de tenant e loja de transcrições, com testes — `bot-to-rtms-migration/50-start-and-approval/src/retryingRestClient.js` · `tenantGate`
✗ Projeto boilerplate Java Spring com controlador de webhook, modelos de mensagens/estados RTMS e serviço de conexão — `boilerplate/working_java/src/main/java/com/zoom/rtms/workingjava/controller/WebhookController.java` · `RtmsConnection`

### zoom/server-to-server-oauth-token — descartar

- Código: 6 arquivos, 4 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Obtém token OAuth do Zoom via POST com grant_type 'account_credentials' e Basic auth — `s2s.js` · `getToken`
✓ Copia o access_token para a área de transferência e imprime os escopos no console — `s2s.js` · `copyToken`
✓ Verifica se o .env contém as credenciais exigidas do Zoom lendo e parseando o arquivo manualmente — `s2s.js` · `environmentSet`
✓ Gera o arquivo .env perguntando as credenciais ao usuário via prompt — `s2s.js` · `generateEnvironment`
✓ Lista fixa de credenciais obrigatórias: ZOOM_ACCOUNT_ID, ZOOM_CLIENT_ID, ZOOM_CLIENT_SECRET — `s2s.js` · `ZOOM_REQUIRED_CREDENTIALS`
✗ Projeto minúsculo: 6 arquivos, ~4 KB, um único módulo JavaScript, sem testes — `package.json` · `IS_PROD`

### zoom/task-manager-sample — descartar

- Código: 107 arquivos, 23 KB; linguagens: tsx 61 arq., ts 23 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Supabase criado no servidor com cookies do Next.js para autenticação OAuth do Zoom — `utils/supabase/server.ts` · `createServerClient`
✓ Server Actions fazem login via OAuth com provider 'zoom' e sign-out pelo Supabase — `app/actions.ts` · `signInWithZoom`
✓ Chatbot da Zoom obtém token client_credentials e envia mensagens/cartões para o Team Chat via API v2 — `app/lib/chatbot.ts` · `buildMessagePayload`
✓ Funções utilitárias chamam endpoints da API da Zoom para contatos, canais e mensagens de chat — `app/lib/teamchat.ts` · `sendZoomIMMessage`
✓ App é um gerenciador de tarefas com dashboard e views de tarefas por projeto renderizados no cliente — `app/dashboard/page.tsx` · `ProjectsContainer`
✓ Esquema do banco define apenas tabelas de projects e tasks com relacionamento e campos como stage, priority e sub_tasks — `lib/types.ts` · `Database`
✓ Renderiza condicionalmente o SDK de Zoom App embutido quando a requisição vem do cliente Zoom — `app/page.tsx` · `ZoomApp`

### zoom/unsplash-chatbot — descartar

- Código: 7 arquivos, 9 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rota POST /unsplash que recebe webhooks da Zoom (endpoint.url_validation, bot_notification, bot_installed, app_deauthorized) — `index.js` · `verifyWebhook`
✓ Verificação de assinatura HMAC-SHA256 do webhook da Zoom usando ZOOM_WEBHOOK_SECRET_TOKEN — `index.js` · `verifyWebhook`
✓ Resposta ao desafio de validação do webhook calculando encryptedToken a partir do plainToken — `index.js` · `validateWebhook`
✓ Busca do token OAuth da Zoom via client_credentials e persistência criptografada com pgcrypto do token e expiração por conta — `index.js` · `getAccessToken`
✓ Consulta de foto aleatória na API do Unsplash com base no comando do usuário e envio de mensagem formatada ao Zoom Team Chat — `index.js` · `getPhoto`
✓ Envio de mensagens do bot via API do Zoom com robot_jid, to_jid e account_id — `index.js` · `sendChat`
✓ Criação/extensão do schema inicial com pgcrypto e tabela users no PostgreSQL — `seed.js` · `Client`

### zoom/user-level-oauth-starter — descartar

- Código: 21 arquivos, 10 KB; linguagens: js 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App Express com rotas de OAuth do Zoom e REST, conexão a MySQL e shutdown gracioso — `index.js` · `cleanup`
✓ Criptografia AES-256-CTR com IV aleatório para guardar tokens no banco — `crypto.js` · `encrypt`
✓ CRUD de usuários OAuth com tokens cifrados, refresh e revogação — `dbQuery.js` · `updateCurrentUserToken`
✓ Refresh e revogação de token contra as URLs de OAuth do Zoom com Basic Auth — `zoomUtils.js` · `refreshOauthToken`
✓ Middleware de usuário corrente para identificar o dono do token — `middlewares/withCurrentUser.js` · `withCurrentUser`
✓ Handler de erro HTTP que mapeia mensagens para status 404/400/500 — `httpErrorHandler.js` · `httpErrorHandler`
✓ Tabela e chave de criptografia vindas de variáveis de ambiente (MYSQL_TABLE, MYSQL_CIPHER_KEY) — `constants.js` · `ZOOM_OAUTH_TOKEN_URL`

### zoom/videosdk-auth-endpoint-sample — descartar

- Código: 16 arquivos, 6 KB; linguagens: js 3 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/). (modelo: LICENSE.md: sample sujeito aos Terms of Use do Zoom Video SDK (não é licença de código aberto))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com uma única rota POST que gera e devolve um JWT HS256 assinado com o segredo do Zoom Video SDK — `src/index.js` · `KJUR.jws.JWS.sign`
✓ Validação declarativa do corpo da requisição com validadores curried (role, sessionName, expirationSeconds etc.) — `src/validations.js` · `validateRequest`
✓ Validadores reutilizáveis por tipo: número em lista, intervalo, tamanho máximo de string, obrigatório e lista de strings — `src/validations.js` · `inNumberArray`
✓ Coerção de campos numéricos que chegam como string antes da validação — `src/index.js` · `coerceRequestBody`
✓ Payload JWT específico do Zoom (app_key, role_type, tpc, geo_regions, cloud_recording_option) — `src/index.js` · `oPayload`
✓ Utilitários para normalizar strings e listas (remover espaços, filtrar vazios) — `src/utils.js` · `toStringArray`
✗ Deploy pronto para Render e Docker, sem lógica além da assinatura — `render.yaml` · `N/A`

### zoom/videosdk-electron-sample — descartar

- Código: 3679 arquivos, 1480 KB; linguagens: h 1258 arq., vue 53 arq., cpp 50 arq., js 42 arq., cc 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper singleton do SDK nativo do Zoom que expõe initialize/joinSession via addon Node com protobuf — `lib/zoom_video_sdk.js` · `joinSession`
✓ App Vue que carrega binários .node específicos por plataforma (win32/mac/linux) e inicia o addon de renderização — `src/App.vue` · `renderAddon`
✓ Controle de anotação em compartilhamento de tela (canDoAnnotation, setToolType, setToolColor, undo/redo) — `lib/zoom_video_sdk_annotation.js` · `startAnnotation`
✓ Roteamento de janelas Electron (mini-window vs meeting-window) conforme a rota — `src/router/index.js` · `ipcRenderer`
✓ Store Vuex com estado de toolbar de áudio/vídeo, mapa de reações e mão levantada do meeting — `src/store/index.js` · `setToolbarStatus`
✓ Node add-on C++ com servidor IPC libuv para raw data de vídeo/áudio — `lib/node_add_on/raw_data_uv_ipc_server.cpp` · `raw_data_uv_ipc_server`
✗ Binários e bibliotecas proprietárias do SDK embutidos no repositório (libvideosdk.so, frameworks Qt, protobuf) — `sdk/linux/libvideosdk.so` · `zoomvideosdk_napi_util.node`

### zoom/videosdk-flutter-quickstart — descartar

- Código: 140 arquivos, 25 KB; linguagens: h 9 arq., swift 6 arq., dart 4 arq., cc 4 arq., cpp 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App Flutter que inicializa o Zoom Video SDK e abre sessão de vídeo — `lib/main.dart` · `ZoomVideoSdkProvider`
✓ Tela de chat de vídeo com joinSession, grid de participantes e barra de controles de áudio/vídeo — `lib/videochat.dart` · `_VideochatState`
✓ Gera JWT HS256 com SDK_KEY/SDK_SECRET para autenticar sessão do Video SDK — `scripts/generate_token.dart` · `generateSignature`
✓ Renderiza vídeo remoto via plataforma nativa do plugin (View com creationParams) — `lib/videochat.dart` · `_VideoTile`
✓ Cliente Dart usa o pacote flutter_zoom_videosdk, não é código Rust nem agente — `lib/main.dart` · `ZoomVideoSdk`
✓ Boilerplate padrão de runner Flutter para Windows, sem lógica própria — `windows/runner/main.cpp` · `wWinMain`
✓ Boilerplate de runner GTK Linux gerado pelo Flutter, sem lógica própria — `linux/runner/my_application.cc` · `my_application_activate`
✓ JWT de sessão hardcoded no código do exemplo (token exposto) — `lib/videochat.dart` · `startSession`

### zoom/videosdk-nextjs-quickstart — descartar

- Código: 26 arquivos, 9 KB; linguagens: tsx 7 arq., mjs 3 arq., ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera JWT HS256 de assinatura do VideoSDK usando ZOOM_SDK_KEY/SECRET com iat/exp de 2 horas — `src/data/getToken.ts` · `generateSignature`
✓ Componente de chamada usa hooks proprietários do @zoom/videosdk-react para sessão, participantes e controles de áudio/vídeo — `src/components/Videochat.tsx` · `useSessionUsers`
✓ Importa dinamicamente o componente de vídeo com ssr:false porque o SDK exige navegador — `src/components/VideochatClientWrapper.tsx` · `VideochatClientWrapper`
✓ Página inicial é só um formulário que navega para /call/[slug] — `src/app/page.tsx` · `Home`
✓ Layout carrega um coi-serviceworker e metadados padrão do Next.js — `src/app/layout.tsx` · `RootLayout`
✓ Componentes de UI são boilerplate shadcn/Radix (button e input), sem lógica de negócio — `src/components/ui/button.tsx` · `buttonVariants`

### zoom/videosdk-react — descartar

- Código: 907 arquivos, 13 KB; linguagens: tsx 19 arq., ts 13 arq.; licença detectada: LICENSE: Use of this SDK is subject to our [Terms of Use](https://www.zoom.com/en/trust/video-sdk-terms/). (modelo: Termos de Uso do Zoom Video SDK (não é licença open source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de hooks React para sessões de vídeo do Zoom (entrar em sessão, listar participantes) — `src/hooks/index.ts` · `useSession`
✓ Componentes de player de vídeo e compartilhamento de tela voltados a React DOM — `src/components/index.ts` · `VideoPlayerComponent`
✓ Controle de compartilhamento de tela local via cliente do Zoom Video SDK (@zoom/videosdk), não código autônomo — `src/components/LocalScreenShareComponent/LocalScreenShareComponent.tsx` · `LocalScreenShareComponent`
✓ Hook de utilidade genérica de comparação profunda copiado de bibliotecas de terceiros (use-deep-compare-effect, dequal) — `src/utils.ts` · `useDeepCompareEffect`
✓ Playground de demonstração de videochat com JWT gerado localmente, sem agente, gateway ou execução de ferramentas — `playground/src/App.tsx` · `Videochat`
✓ Contexto React apenas para passar referência de container DOM de compartilhamento de tela — `src/components/ScreenShareContainerComponent/ScreenShareContainerComponent.tsx` · `ScreenSharePlayerContext`
✓ A maior parte do repositório é documentação gerada (TypeDoc), não código funcional — `docs/index.html` · `docs`
✗ Licença não é open source padrão: uso sujeito aos Termos de Uso do Zoom Video SDK — `LICENSE` · `LICENSE`

### zoom/videosdk-reactnative-quickstart — descartar

- Código: 27 arquivos, 14 KB; linguagens: tsx 3 arq., ts 3 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App Expo que envolve a UI com ZoomVideoSdkProvider e junta-se a sessões de vídeo do Zoom — `app/index.tsx` · `ZoomVideoSdkProvider`
✓ Componente Call inscreve listeners de eventos de sessão (entrada, saída, áudio, vídeo) e alterna entre lista de usuários e tela de token — `app/index.tsx` · `join`
✓ Hook utilitário que pede permissões de câmera e microfone no Android antes de montar a UI — `utils/lib.tsx` · `usePermission`
✓ Declaração de tipos do módulo do SDK tipando os eventos customizados do useZoom — `utils/lib.tsx` · `CustomEvents`
✓ Configuração fixa da sessão (nome, senha, displayName, timeout) para o exemplo — `config.ts` · `config`
✓ Script CLI standalone que gera o JWT do VideoSDK com jsrsasign a partir de SDK_KEY/SDK_SECRET — `generateToken.ts` · `generateSignature`
✓ Estilos de UI do exemplo via StyleSheet do React Native — `utils/styles.ts` · `styles`

### zoom/videosdk-vue-nuxt-quickstart — descartar

- Código: 15 arquivos, 7 KB; linguagens: vue 3 arq., ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera JWT HS256 para sessões do Zoom VideoSDK com sdkKey/sdkSecret do runtimeConfig — `server/api/token.ts` · `generateSignature`
✓ Componente de videochamada que inicializa, entra na sessão e liga/desliga áudio e vídeo — `components/Videocall.vue` · `startCall`
✓ Anexa/desanexa vídeo de participantes via mediaStream do SDK — `components/Videocall.vue` · `renderVideo`
✓ Página inicial só cria um slug de sessão e navega para /call/:slug — `pages/index.vue` · `create`
✓ Página de chamada busca o token via useFetch e renderiza o componente ClientOnly — `pages/call/[slug].vue` · `JWT`
✓ Configuração Nuxt apenas com Tailwind, devtools e custom element do player — `nuxt.config.ts` · `defineNuxtConfig`

### zoom/videosdk-web-helloworld — descartar

- Código: 18 arquivos, 8 KB; linguagens: ts 3 arq., js 1 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/) (modelo: Zoom Video SDK Terms of Use (LICENSE.md, licença proprietária de exemplo))
- Serve ao zylos: nada
- Já no plano: não

✓ Cria cliente ZoomVideo e entra numa sessão de vídeo com token, iniciando áudio e vídeo — `src/main.ts` · `startCall`
✓ Anexa e desanexa elementos de vídeo no DOM conforme eventos de pares — `src/main.ts` · `renderVideo`
✓ Funções para sair da sessão e alternar captura de vídeo via mediaStream — `src/main.ts` · `leaveCall`
✓ Gera JWT HS256 assinado com SDK_SECRET para autenticar na sessão do Video SDK — `generateToken.ts` · `generateSignature`
✓ CLI em Node com commander para gerar token com papel e expiração, copiando para a área de transferência — `generateToken.ts` · `validateEnvironment`
✓ App é uma página estática servida pelo Vite, sem backend nem agente — `index.html` · `video-player-container`
✓ Serviceworker apenas para COOP/COEP exigidos pelo SDK do Zoom — `public/coi-serviceworker.js` · `coi-serviceworker`

### zoom/vote-chatbot — descartar

- Código: 6 arquivos, 5 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria um chatbot do Zoom com comando slash e OAuth2 usando o SDK oficial @zoomus/chatbot — `index.js` · `oauth2Client`
✓ Servidor Express recebe slash commands e ações em uma única rota POST e delega ao handler do chatbot — `index.js` · `chatbot.handle`
✓ Responde ao comando com mensagem contendo botões de voto (Up Vote / Down Vote) — `index.js` · `app.sendMessage`
✓ Trata ações do usuário nos botões e ecoa quem votou — `index.js` · `chatbot.on`
✓ Rotas obrigatórias do Zoom Marketplace: suporte, privacidade, verificação de domínio e desautorização com compliance — `index.js` · `deauthorize`
✗ Projeto Node.js trivial, sem testes nem estrutura de crates — `package.json` · `package-lock.json`

### zoom/webhook-sample — descartar

- Código: 10 arquivos, 2 KB; linguagens: js 1 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/)  (modelo: Zoom API License and Terms of Use (não é licença de código aberto padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express único que escuta POST /webhook e responde JSON — `index.js` · `app.post`
✓ Valida assinatura HMAC-SHA256 do Zoom sobre 'v0:timestamp:body' comparando com o cabeçalho x-zm-signature — `index.js` · `createHmac`
✓ Trata o desafio de validação de endpoint endpoint.url_validation devolvendo plainToken/encryptedToken — `index.js` · `endpoint.url_validation`
✓ Segredo do webhook lido de variável de ambiente ZOOM_WEBHOOK_SECRET_TOKEN — `index.js` · `process.env.ZOOM_WEBHOOK_SECRET_TOKEN`
✓ Rejeita pedidos sem assinatura válida com 401 — `index.js` · `Unauthorized request to Zoom Webhook sample`
✓ Projeto é de exemplo oficial, com termos de uso próprios da Zoom — `LICENSE.md` · `Terms of Use`
✗ Deploy pronto para Render via blueprint — `render.yaml` · `render.yaml`

### zoom/webhook-sample-node.js — descartar

- Código: 10 arquivos, 2 KB; linguagens: js 1 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/legal/zoom-api-license-and-tou/)  (modelo: Zoom API License and Terms of Use (não é licença OS livre; uso restrito))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com uma rota GET de health e uma rota POST /webhook, escutando em PORT ou 4000 — `index.js` · `app.listen`
✓ Validação de assinatura de webhook do Zoom comparando HMAC-SHA256 do cabeçalho x-zm-signature com `v0=` + hash de `v0:timestamp:corpo` — `index.js` · `hashForVerify`
✓ Responde ao desafio de validação de endpoint do Zoom (endpoint.url_validation) devolvendo plainToken e encryptedToken — `index.js` · `endpoint.url_validation`
✓ Corpo do handler é só log e um comentário 'business logic here' — não há lógica de negócio real — `index.js` · `console.log`
✓ Rejeita requisições sem assinatura válida com status 401 — `index.js` · `Unauthorized request to Zoom Webhook sample.`
✓ Configuração por variável de ambiente via dotenv, com example.env e deploy no Render — `example.env` · `ZOOM_WEBHOOK_SECRET_TOKEN`
✗ Projeto é sample oficial com licença condicionada aos Terms of Use do Zoom, não licença de código aberto livre — `LICENSE.md` · `LICENSE.md`

### zoom/webhook-to-postgres — descartar

- Código: 8 arquivos, 5 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (validação de webhook e persistência já cobertas por F21.2 e F18)

✓ Valida assinatura de webhook do Zoom com HMAC-SHA256 comparando o cabeçalho x-zm-signature — `index.js` · `hashForVerify`
✓ Responde ao handshake endpoint.url_validation devolvendo plainToken e encryptedToken — `index.js` · `endpoint.url_validation`
✓ Grava eventos de reunião (nome, accountId, meetingId) em tabela events via INSERT parametrizado — `queries.js` · `postEvents`
✓ Expõe listagem dos eventos por SELECT simples — `queries.js` · `getEvents`
✓ Usa pool de conexões Postgres com credenciais vindas de variáveis de ambiente — `queries.js` · `Pool`
✓ Logger com winston gravando arquivos de erro e debug por data — `logger.js` · `Logger`
✓ Aplicação Express com rotas /webhook e /events — `index.js` · `app`

### zoom/websocket-js-sample — descartar

- Código: 7 arquivos, 4 KB; linguagens: js 1 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html) (modelo: Termos de Uso da API da Zoom (zoom.us/docs/en-us/zoom_api_license_and_tou.html), não é licença de código aberto)
- Serve ao zylos: nada
- Já no plano: não

✓ Obtém token OAuth via client_credentials com Basic Auth e lança erro se variáveis de ambiente obrigatórias faltarem — `connect_websocket.js` · `getAccessToken`
✓ Cria conexão WebSocket com token de acesso na URL e até 5 tentativas com espera de 3 segundos — `connect_websocket.js` · `createWebSocket`
✓ Registra listeners de open/message/close/error que apenas logam as mensagens recebidas — `connect_websocket.js` · `addWebSocketListeners`
✓ Mecanismo de heartbeat que envia JSON {"module":"heartbeat"} a cada 30 segundos e para ao fechar — `connect_websocket.js` · `startHeartbeat`
✓ Conecta usando subscriptionId como parâmetro de query na URL do WebSocket — `connect_websocket.js` · `connectWebSocket`
✓ Exporta única função e roda exemplo se executado como módulo principal — `connect_websocket.js` · `module.exports`
✗ Licença é apenas referência aos Termos de Uso da API da Zoom, não licença de código aberto — `LICENSE.md` · `LICENSE.md`

### zoom/websocket-redis-example — descartar

- Código: 2 arquivos, 2 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Obtém token OAuth do Zoom via client credentials (account_credentials) antes de abrir o WebSocket — `index.js` · `authString`
✓ Conecta ao WebSocket do Zoom usando subscriptionId e access_token do ambiente — `index.js` · `zoomWebSocket`
✓ Envia heartbeat {module: "heartbeat"} a cada 55 segundos após atraso inicial de 55s — `index.js` · `heartbeatMessage`
✓ Recebe mensagens, converte Buffer em string e faz parse JSON — `index.js` · `dataString`
✓ Armazena cada evento no Redis com chave sequencial zoom_event_N e contador incrementado — `index.js` · `eventCounter`
✓ Usa cliente Redis apontando para 127.0.0.1:6379 — `index.js` · `redis`

### zoom/zcc-javascript-quickstart — descartar

- Código: 13 arquivos, 6 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Fluxo OAuth com estado anti-CSRF gerado por crypto.randomBytes e salvo na sessão — `server.js` · `oauthState`
✓ Callback que troca código por token e depois cria deeplink para abrir o app no cliente Zoom — `server.js` · `createZoomDeeplink`
✓ Helper que monta cabeçalho HTTP Basic com clientId/clientSecret — `lib/zoom-api.js` · `buildBasicAuth`
✓ Função que troca código de autorização por access_token via POST no endpoint OAuth do Zoom — `lib/zoom-api.js` · `exchangeCodeForAccessToken`
✓ Função que chama a API de deeplink e extrai a URL de data.deeplink/link/url — `lib/zoom-api.js` · `createZoomDeeplink`
✓ Helmet com CSP restritiva e frameAncestors permitindo domínios zoom.us — `server.js` · `helmet`
✓ Projeto é tutorial de quickstart: sem testes, sem licença, 13 arquivos, ~6 KB — `package.json` · `express`
✗ Servidor Express que roteia por User-Agent entre a página do cliente Zoom e fallback de navegador — `server.js` · `app.get('/')`

### zoom/zcc-nextjs-sample — descartar

- Código: 36 arquivos, 13 KB; linguagens: tsx 16 arq., ts 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Landing page que detecta se roda dentro do app Zoom pelo cabeçalho e carrega dinamicamente o SDK do Zoom — `app/page.tsx` · `loadZoomApp`
✓ Projeto gerado por create-next-app com metadados padrão e nenhuma lógica de domínio — `app/layout.tsx` · `RootLayout`
✓ Hero do site é literalmente um placeholder '// TODO' — `components/hero.tsx` · `Header`
✓ Componentes de UI genéricos de biblioteca (shadcn/Radix), sem lógica própria — `components/ui/button.tsx` · `buttonVariants`
✓ Configuração apenas de CSP, imagens remotas do Zoom e origens de dev — `next.config.ts` · `nextConfig`
✓ Alternador de tema claro/escuro, utilitário de template — `components/layout/theme-switcher.tsx` · `ThemeSwitcher`

### zoom/zoom_rtms_langchain_sample — descartar

- Código: 6 arquivos, 15 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cadeia LCEL que envia trechos de transcrição ao Claude 3.7 Sonnet para extrair itens de ação de reunião — `langchain_processor.py` · `action_item_chain`
✓ Janela rolante dos últimos 10 trechos de transcrição para contexto, deduplicando itens de ação — `langchain_processor.py` · `TranscriptProcessor`
✓ Webhook FastAPI que responde ao desafio endpoint.url_validation com HMAC-SHA256 do plainToken — `print_transcripts.py` · `webhook`
✓ Gera assinatura HMAC-SHA256 no formato client_id,meeting_uuid,rtms_stream_id exigido pelo Zoom — `print_transcripts.py` · `generate_signature`
✓ Conexão de sinalização RTMS por WebSocket com handshake SIGNALING_HAND_SHAKE_REQ e resposta a KEEP_ALIVE — `print_transcripts.py` · `handle_signaling_connection`
✓ Conexão de mídia que recebe MEDIA_DATA_TRANSCRIPT (msg_type 17) e alimenta o TranscriptProcessor — `print_transcripts.py` · `handle_media_connection`
✗ Script de setup que cria venv com Python 3.11+ e instala requirements.txt — `setup_env.sh` · `setup_env.sh`

### zoom/zoom-erp-chatbot-sample — descartar

- Código: 20 arquivos, 76 KB; linguagens: js 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express recebe webhooks do Zoom com verificação de assinatura HMAC-SHA256 e despacha eventos de bot — `ERPChatBotApp.js` · `handleBotNotification`
✓ Gera JWT RS256 assinado com chave privada para autenticação no Oracle IDCS (jwt-bearer grant) — `OracleBotToken.js` · `generateJWT`
✓ Consulta APIs REST do Oracle Financials (requisições, linhas, POs, aprovadores) com token Bearer — `OracleRestApi.js` · `getReqheaderDataApi`
✓ Envia mensagens e formulários interativos (com progress bar e campos plain_text_input) ao chat do Zoom — `sendChat.js` · `sendFormChatMessage`
✓ Posta alertas em webhooks de entrada do Zoom com payloads formatados por equipe — `ZoomBotConvo.js` · `executeZoomWebhook`
✓ Agenda renovação de token via node-cron com expressão cron calculada a partir da data atual — `BotHelperFunction.js` · `getDynamicCronExpression`
✓ Obtém token de chatbot do Zoom via OAuth client_credentials — `chatbotToken.js` · `getChatbotToken`

### zoom/zoom-plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório não contém nenhum arquivo de código executável; 0 bytes de código em qualquer linguagem — `README.md` · `README`
✓ Unicos conteudos sao skills em Markdown para planejar/integrar com o Zoom, sem implementacao — `skills/plan-zoom-integration/SKILL.md` · `SKILL`
✓ Plugin declarado apenas via manifesto JSON do Claude, sem codigo associado — `.claude-plugin/plugin.json` · `plugin`
✓ Configuracao de servidores MCP apontando para servicos externos, nao implementada no repositorio — `.mcp.json` · `mcp`
✗ Licenca MIT presente apenas como arquivo de texto — `LICENSE` · `LICENSE`

### zoom/crm-sample — indisponível

repositório inexistente ou privado
