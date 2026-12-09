# Catálogo — lote 069

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 43 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [tower-rs/tower](https://github.com/tower-rs/tower) | garimpar | Biblioteca madura de middleware Service/Layer (timeout, retry, rate limit, balance, buffer) que pode ser dependência direta do gateway e do daemon, mas é infraestrutura genérica, não mecanismo novo de agente. |
| 2 | [tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter) | garimpar | Código real e maduro de parsing incremental (C core + bindings Rust/WASM/JS) que serve como dependência para análise de AST no code mode, no fatiamento de código do RAG e na inteligência de código, sem duplicar esforço. |
| 3 | [trezero/telegram-per-project](https://github.com/trezero/telegram-per-project) | garimpar | Servidor MCP em TypeScript com canal Telegram funcional (pareamento, allowlist, grupos, estado por projeto) com mecanismos de acesso/aprovação reaproveitáveis, embora não seja Rust nem coberto diretamente pelo plano. |
| 4 | [typescript-language-server/typescript-language-server](https://github.com/typescript-language-server/typescript-language-server) | garimpar | LSP maduro para TypeScript/JavaScript que pode servir como serviço externo de inteligência de código, mas é processo Node.js e não um módulo Rust reaproveitável diretamente. |
| 5 | [uetuluk/cc-wechat](https://github.com/uetuluk/cc-wechat) | garimpar | Código TypeScript real e pequeno que implementa canal de mensagens (WeChat via iLink) como servidor MCP, com retransmissão de pedidos de aprovação pelo chat — padrão útil para os canais/aprovações do zylos, embora o valor seja mais no mecanismo do que na integração específica |
| 6 | [was85/claude-channel-whatsapp](https://github.com/was85/claude-channel-whatsapp) | garimpar | Código TypeScript real e completo de canal WhatsApp para agentes (MCP + webhook Cloud API) com controle de acesso por pareamento/allowlist, útil como referência para o zylos-channels |
| 7 | [whisker17/claude-codex-loop](https://github.com/whisker17/claude-codex-loop) | garimpar | Harness bash real e executável de laço revisão-implementação com avaliação LLM-como-juiz contra fixtures de problemas conhecidos; mecanismo de avaliação pode alimentar os evals do plano, mas é shell em torno de CLIs externos, não Rust. |
| 8 | [tower-rs/tower-http](https://github.com/tower-rs/tower-http) | descartar | Biblioteca madura de middleware HTTP (CORS, CSRF, compressão, serve_dir) usada como dependência do gateway, não código a garimpar; o plano já a cobre explicitamente no item 18.5 |
| 9 | [trailofbits/cookiecutter-python](https://github.com/trailofbits/cookiecutter-python) | descartar | Template cookiecutter de projeto Python (scaffolding, não código de produto), sem mecanismo reaproveitável para o zylos. |
| 10 | [trailofbits/dropkit](https://github.com/trailofbits/dropkit) | descartar | CLI Python para gerenciar droplets da DigitalOcean (criar, hibernar via snapshot, SSH, Tailscale); nada de agentes de IA, gateway de modelos ou execução de código de agentes. |
| 11 | [trailofbits/ml-dsa](https://github.com/trailofbits/ml-dsa) | descartar | Biblioteca Go de assinatura pós-quântica ML-DSA (FIPS 204), sem relação com agentes de IA, gateway, ferramentas ou qualquer subsistema do zylos. |
| 12 | [trailofbits/muton](https://github.com/trailofbits/muton) | descartar | Ferramenta de mutation testing para linguagens da blockchain TON (FunC/Tact/Tolk) sobre o crate externo `mewt`; sem relação com agentes de IA e o mecanismo central não está no repo |
| 13 | [trailofbits/semgrep-rules](https://github.com/trailofbits/semgrep-rules) | descartar | É um conjunto de regras YAML do Semgrep com arquivos de teste (fixtures), não código reaproveitável; não há Rust além de uma única regra, e o licenciamento é AGPL. |
| 14 | [triggerdotdev/examples](https://github.com/triggerdotdev/examples) | descartar | Coleção de exemplos/tutorial em TypeScript para a plataforma Trigger.dev, sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 15 | [tristanjung1006/oh-my-toomuchtalker](https://github.com/tristanjung1006/oh-my-toomuchtalker) | descartar | MCP server trivial de 'shoutboard' social (mensagens de 50 caracteres) em TypeScript; nada mecanicamente reaproveitável para o zylos. |
| 16 | [tryrendition/kopi-email-marketing-plugin](https://github.com/tryrendition/kopi-email-marketing-plugin) | descartar | Não é código de mecanismo: é um plugin de Claude Code para e-mail marketing via Klaviyo, cujo único arquivo executável é um shell script que injeta texto de contexto na sessão; nada é reaproveitável ao zylos. |
| 17 | [tw93/mole](https://github.com/tw93/mole) | descartar | Ferramenta de limpeza de disco e status de sistema para macOS em Go/shell, sem relação com agentes de IA, gateway, sandbox de execução ou qualquer mecanismo do plano zylos |
| 18 | [twelvelabs-io/twelve-labs-claude-code-plugin](https://github.com/twelvelabs-io/twelve-labs-claude-code-plugin) | descartar | Plugin Python para Claude Code que empacota a API de vídeo da TwelveLabs via MCP; nenhum mecanismo genérico que o zylos ainda não cubra. |
| 19 | [twentyhq/twenty](https://github.com/twentyhq/twenty) | descartar | É o CRM Twenty (SaaS TypeScript/NestJS/React): o código relevante é aplicação de CRM e empacotamento de skills em Markdown, sem mecanismo de agente/gateway/sandbox reaproveitável ao núcleo Rust do zylos. |
| 20 | [typesafe-ai/typesafe-sdk-js](https://github.com/typesafe-ai/typesafe-sdk-js) | descartar | SDK cliente TypeScript para uma API de IA específica (TypeSafe/systemOne); código real e bem feito, mas nada mecanicamente reaproveitável ao núcleo Rust do zylos. |
| 21 | [unjs/fontaine](https://github.com/unjs/fontaine) | descartar | Biblioteca TypeScript para fallback/otimização de fontes na web, sem qualquer relação com agentes de IA, Rust ou o escopo do zylos. |
| 22 | [utkarshjain98/distill](https://github.com/utkarshjain98/distill) | descartar | Sem nenhum código real: apenas plugin.json, README, SKILL.md e um hook de pre-push, sem bytes de código e sem licença. |
| 23 | [vaibhavmalik/babysit-pr](https://github.com/vaibhavmalik/babysit-pr) | descartar | Não há código real: é só um pacote de plugins Claude com arquivos Markdown de skill/prompts, sem nenhuma linha de código executável. |
| 24 | [vercel/ms](https://github.com/vercel/ms) | descartar | Biblioteca minúscula de parsing/formatação de durações em TypeScript ('2d' <-> 172800000), sem relação com agentes, gateways ou qualquer subsistema do zylos. |
| 25 | [verygoodopensource/very_good_ai_flutter_plugin](https://github.com/verygoodopensource/very_good_ai_flutter_plugin) | descartar | Repositório de skills/evals para um plugin Flutter (Dart/shell), sem código Rust ou mecanismo de agente reaproveitável pelo zylos — só scaffolding de fixtures de avaliação. |
| 26 | [visionmedia/node-progress](https://github.com/visionmedia/node-progress) | descartar | Biblioteca JavaScript minúscula de barra de progresso em terminal, sem relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 27 | [voronkovm/canvs-claude-plugin](https://github.com/voronkovm/canvs-claude-plugin) | descartar | Não há nenhum código real: 8 arquivos, 0 bytes de código, apenas JSON de metadados, gitmodules e um SKILL.md em Markdown. |
| 28 | [voultapher/self_cell](https://github.com/voultapher/self_cell) | descartar | Biblioteca genérica de structs autorreferenciais em Rust, bem construída, mas sem relação com agentes de IA, gateway, MCP, sandbox ou qualquer fase do plano do zylos. |
| 29 | [wanesurf/prediction-market-sol](https://github.com/wanesurf/prediction-market-sol) | descartar | Programa Anchor de mercado de previsão em Solana com frontend Next.js — domínio, linguagem e arquitetura sem qualquer relação com agentes de IA, gateways de modelo ou automação do zylos. |
| 30 | [websentry-ai/claude-code-plugin](https://github.com/websentry-ai/claude-code-plugin) | descartar | Plugin Python de hooks do Claude Code que só encaminha comandos/prompts para uma API externa (Unbound) com fail open; é Python shell/script (não Rust) e tudo que faz o plano já cobre de forma local e mais forte. |
| 31 | [weikhjan/worker-k](https://github.com/weikhjan/worker-k) | descartar | Repositório sem nenhum código executável: apenas arquivos Markdown de skills e documentação, nada aproveitável em Rust para o zylos. |
| 32 | [weilliptic-public/claude-code-hooks](https://github.com/weilliptic-public/claude-code-hooks) | descartar | Sem nenhum código real: 0 bytes em qualquer linguagem, apenas scripts binários sem fonte legível, hooks.json e documentação — nada de mecanismo em Rust ou lógica inspecionável. |
| 33 | [weiweihuanghuang/work-sans](https://github.com/weiweihuanghuang/work-sans) | descartar | É um repositório de fonte tipográfica (Work Sans) com scripts de build/QA de fontes, sem qualquer relação com agentes de IA, gateway, CLI, sandbox ou qualquer componente do zylos. |
| 34 | [wenyuchiou/session-sweep](https://github.com/wenyuchiou/session-sweep) | descartar | Sem nenhum código real: só Markdown de skill/README, JSON de plugin e LICENSE — não há nada reaproveitável para o zylos. |
| 35 | [whatsapp/whatsapp-nodejs-sdk](https://github.com/whatsapp/whatsapp-nodejs-sdk) | descartar | SDK oficial da Meta em TypeScript para a Cloud API do WhatsApp, sem nenhum mecanismo ligado a agentes de IA e irrelevante para o zylos. |
| 36 | [wilbert-t/claude-alert](https://github.com/wilbert-t/claude-alert) | descartar | É um notificador de notificações/audit log em JavaScript para hooks do Claude Code, sem mecanismo reaproveitável que o plano do zylos (aprovação, canais, ganchos) já não cubra melhor. |
| 37 | [wion4/plugin-pilot](https://github.com/wion4/plugin-pilot) | descartar | Plugin Python específico do ecossistema Claude Code (marketplace de plugins/skills), sem Rust e sem mecanismo reaproveitável ao zylos; é catálogo/busca/verificação de plugins de terceiros, área já coberta pelo plano. |
| 38 | [wion4/steam-deals](https://github.com/wion4/steam-deals) | descartar | Scripts Python para Steam (ofertas, biblioteca, saldo via extração de cookies do Chromium) sem relação com agentes de IA, gateway de modelos ou qualquer módulo do zylos. |
| 39 | [withholm/claude-tab-fix](https://github.com/withholm/claude-tab-fix) | descartar | Plugin Go específico do ecossistema Claude Code (hooks PreToolUse/PostToolUse para corrigir indentação com tabs); sem relação com Rust nem com os componentes do zylos. |
| 40 | [wonjyou/portfolio-review-skill](https://github.com/wonjyou/portfolio-review-skill) | descartar | Não há código real: 7 arquivos, 0 bytes de código, apenas markdown/JSON de plugin Claude e um PDF de exemplo |
| 41 | [wrsmith108/varlock-claude-skill](https://github.com/wrsmith108/varlock-claude-skill) | descartar | Não há código real: são só 4 arquivos (JSON de plugin, LICENSE, README e um SKILL.md de tutorial), zero bytes de código em nenhuma linguagem. |
| 42 | [wuyoumaster/cc-meme](https://github.com/wuyoumaster/cc-meme) | descartar | Script TS/JS cosmético de hooks do Claude Code que exibe uma sobreposição animada de memes durante a execução; nada reaproveitável para o núcleo Rust do zylos. |
| 43 | [xampprocky/tokei](https://github.com/xampprocky/tokei) | descartar | Tokei é um contador de linhas de código maduro em Rust; não é componente de agente de IA e não acrescenta mecanismo que o plano do zylos não cubra. |
| 44 | [xiaolin26/corivo](https://github.com/xiaolin26/corivo) | descartar | CLI TypeScript de memória pessoal de usuário (ingestão de sessões do Claude Code, scan de configs locais, criptografia local) — código real, mas escopo distante do zylos e já coberto pelas fases de memória/RAG, ingestão e identidade do plano. |
| 45 | [xotypeco/big_shoulders](https://github.com/xotypeco/big_shoulders) | descartar | Repositório de fontes tipográficas Big Shoulders (arquivos de fonte e scripts de build com gftools/fonttools), sem qualquer relação com ferramentas de CLI ou agentes de IA. |
| 46 | [yangsjt/claude-channel-wecom](https://github.com/yangsjt/claude-channel-wecom) | descartar | Plugin TypeScript/Bun específico de canal WeCom para o Claude Code; mecanismo de canal/aprovação já coberto pelas fases de canais, MCP e aprovação do plano zylos, sem mecanismo novo reaproveitável. |
| 47 | [yaniv-ctrl/origami-ms-plugin](https://github.com/yaniv-ctrl/origami-ms-plugin) | descartar | É só um servidor MCP em JavaScript para o SaaS Origami.ms (CRM/notas fiscais israelense), sem licença, sem nada reaproveitável para o zylos em Rust. |
| 48 | [yolo-labz/claude-mac-chrome](https://github.com/yolo-labz/claude-mac-chrome) | descartar | Biblioteca shell macOS para automatizar Chrome via AppleScript/Local State; todo o valor está em chrome-lib.sh (bash), sem Rust, e os mecanismos de segurança/tests são específicos de clique-HTML no Chrome. |
| 49 | [yshaish1/stitch-to-nextjs](https://github.com/yshaish1/stitch-to-nextjs) | descartar | Repositório de 2 KB composto só de documentação Markdown de skill para Claude Code e um script de instalação curl; não há código funcional reaproveitável para o zylos. |
| 50 | [zaxliu/turn-navigator](https://github.com/zaxliu/turn-navigator) | descartar | Plugin shell/tmux de navegação de turnos do Claude Code/Codex no terminal, sem código Rust nem mecanismo aplicável ao núcleo do zylos. |

## Detalhe por repositório

### tower-rs/tower — garimpar

- Código: 162 arquivos, 64 KB; linguagens: rs 113 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como dependência de infraestrutura do gateway e do daemon: retry com backoff, timeout, rate limit e load shed compostos via ServiceBuilder sobre as rotas e chamadas a provedores; o Buffer daria handles clonáveis para serviços internos. Não traz nada específico de agentes de IA.
- Já no plano: parcial: 18.5 já usa tower-http no gateway e 16.7 já prevê rate limit próprio; retry/timeout/load-shed como camadas de middleware não aparecem como itens explícitos

✓ Define a trait central de middleware: função assíncrona de Request para Response com poll_ready para controle de backpressure — `tower-service/src/lib.rs` · `Service`
✓ Trait de composição de middleware que decora um serviço retornando outro, protocolo-agnóstico — `tower-layer/src/lib.rs` · `Layer`
✓ Builder que compõe camadas de buffer, limite de concorrência, rate limit, retry, timeout e filtro sobre um serviço — `tower/src/builder/mod.rs` · `ServiceBuilder`
✓ Middleware de balanceamento de carga P2C (Power of Two Random Choices) entre múltiplos serviços descobertos — `tower/src/balance/mod.rs` · `Balance`
✓ Middleware que coloca um serviço não-clonável atrás de canal mpsc, permitindo vários handles clonáveis que enfileiram requisições — `tower/src/buffer/mod.rs` · `Buffer`
✓ Rate limit por janela de duração aplicado como camada de serviço — `tower/src/limit/rate/layer.rs` · `RateLimitLayer`
✓ Mock de Service para testes, com par Mock/Handle, controle de capacidade via allow e injeção de erro via send_error — `tower-test/src/mock/mod.rs` · `Mock`

### tree-sitter/tree-sitter — garimpar

- Código: 700 arquivos, 242 KB; linguagens: rs 90 arq., h 48 arq., c 48 arq., js 15 arq., ts 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode ser dependência (crate MIT, sem vendor de código) para três frentes: fatiamento de código por estrutura no RAG (F22.4), parsing/AST no code mode e nas declarações geradas (F30.5), e base de inteligência de código/editing incremental na paridade com Claude Code (F37.18, F37.17). O CLI e o gerador de gramáticas em si não interessam.
- Já no plano: Parcialmente: 22.4 (fatiamento por estrutura) e 30.5 (declarações geradas) cobrem os usos finais, mas nenhum item menciona parsing tree-sitter/AST como mecanismo; F37.18 usa LSP, não AST.

✓ Parser incremental com API Rust tipada: structs Language, Tree, Node, Parser e TreeCursor sobre o core C, com suporte a edições de entrada (InputEdit) que reprocessam só o necessário — `lib/binding_rust/lib.rs` · `TreeCursor`
✓ Sistema de consultas estilo S-expression sobre a árvore sintática, com predicados de texto, quantificadores de captura e opções de progresso — `lib/binding_rust/lib.rs` · `QueryCursor`
✓ CLI completa em Rust com subcomandos generate, parse, test, fuzz, highlight, query, tags e build de parsers para Wasm — `crates/cli/src/main.rs` · `Commands`
✓ Gerador de parsers compilados a partir de gramáticas escritas em DSL JavaScript, incluindo construção e minimização de tabelas de parse com runtime JS embutido (QuickJS) — `crates/generate/src/build_tables.rs` · `build_parse_table`
✓ Core C compilável para WebAssembly com stdlib própria (libc/stdio/string em wasm-stdlib) e bindings web em TypeScript exportando Parser, Query, Tree e Node — `lib/binding_web/src/index.ts` · `Parser`
✓ Suporte a carregar linguagens como Wasm dentro do próprio parser, com store Wasm no core C e loader com wasi-sdk/binaryen versionados — `lib/src/lib.c` · `wasm_store.c`
✓ Highlighting sintático e extração de tags como crates separados reutilizáveis — `crates/highlight/src/highlight.rs` · `Highlighter`
✓ Runtime WASM com wasmtime e流水 de build/teste via xtask (build_wasm, test_wasm, check_wasm_exports) — `crates/xtask/src/main.rs` · `BuildWasm`

### trezero/telegram-per-project — garimpar

- Código: 20 arquivos, 34 KB; linguagens: sh 2 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os mecanismos de gate de acesso por chat (pareamento com código expirável, allowlist, política de grupo com menção) e o portão anti-exfiltração de arquivos do estado são um referencial concreto para o item 15.8 (Telegram como canal de aprovação) e para o egress do F14.3. O padrão de estado por projeto com herança de allowlist também serve de referência para isolamento por tenant (F16). O código em si é TypeScript/Bun para o Claude Code, então seria adaptação de ideias, não incorporação direta.
- Já no plano: 15.8, 14.3, F16 (16.2/16.8); não cobre o mecanismo de pareamento com código expirável

✓ Servidor MCP próprio que roda sobre stdio usando o SDK oficial, expondo ferramentas de Telegram ao agente — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com pareamento por código temporário (expira em 1h, máx. 3 pendentes) e allowlist por remetente — `server.ts` · `gate`
✓ Estado isolado por projeto via TELEGRAM_PROJECT_ID, com bootstrap herdando a allowlist global na primeira execução — `server.ts` · `validateProjectId`
✓ Política por grupo com exigência de menção (incluibles padrões extras por regex) e allowlist própria — `server.ts` · `isMentioned`
✓ Portão de saída que impede enviar arquivos do estado do canal que não sejam da inbox (anti-exfiltração) — `server.ts` · `assertSendable`
✓ Gravação atômica do access.json com permissão 0o600 e recuperação de arquivo corrompido movendo-o de lado — `server.ts` · `saveAccess`
✓ Modo estático opcional que congela o acesso na inicialização e rebaixa pareamento para allowlist — `server.ts` · `BOOT_ACCESS`
✓ Instalação/desinstalação scriptadas que gerenciam binário no PATH e limpeza de estado por projeto — `install.sh` · `CHANNEL_PLUGIN`

### typescript-language-server/typescript-language-server — garimpar

- Código: 137 arquivos, 82 KB; linguagens: ts 87 arq., cjs 2 arq., js 2 arq., tsx 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia ser o backend de inteligência de código para os itens 37.18 (LSP: erros de tipo após edição, definição/referências) e 34.3, invocando este binário como agente externo/ferramenta de diagnóstico para arquivos TS/JS em projetos coordenados (F31). Também é uma referência de design para o zylos implementar um servidor LSP próprio em Rust. Não dá para reaproveitar o código diretamente (Node.js/TypeScript, não Rust).
- Já no plano: 37.18 (inteligência de código via LSP) cobre a funcionalidade; este repositório seria um serviço externo a integrar, não coberto por item específico

✓ Servidor LSP que roda sobre stdio via CLI com opção obrigatória --stdio e nível de log configurável — `src/cli.ts` · `createLspConnection`
✓ Faz bridge entre o LSP e o tsserver, com fila de requisições, cancelamento e mapa de callbacks por número de sequência — `src/tsServer/server.ts` · `SingleTsServer`
✓ Gerencia diagnósticos por arquivo com debounce e suporte a códigos de diagnóstico ignorados — `src/diagnosticsManager.ts` · `DiagnosticsManager`
✓ Traduz resultados de completion do tsserver em CompletionItems do LSP com snippets, commit characters e itemDefaults — `src/completion.ts` · `asCompletionList`
✓ Documentos abertos rastreados com requisições geterr em lote e cancelamento de requisições em voo ao editar — `src/document.ts` · `LspDocuments`
✓ Converte árvore de navegação do tsserver em DocumentSymbol/SymbolInformation do LSP — `src/document-symbol.ts` · `collectDocumentSymbols`
✓ Assinatura de comandos no cliente como _typescript.applyRefactoring e _typescript.organizeImports — `src/commands.ts` · `Commands`
✓ Declara comandos do servidor via commander com versão do package.json e validação de log-level — `src/cli.ts` · `program`

### uetuluk/cc-wechat — garimpar

- Código: 19 arquivos, 18 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de retransmitir pedidos de aprovação de ferramenta por um canal de mensagens (pergunta formatada + veredito por regex 'yes/no <id>') e a persistência de cursor/token por usuário reforçam os itens 15.8 e 35.3 do zylos. A estrutura de canal como servidor MCP com elicitation para login interativo pode inspirar o zylos-channels e o 27A. A integração WeChat/iLink em si é presa a uma API não documentada de terceiros e não vale portar direto.
- Já no plano: 15.8 (aprovação fora do cockpit via canais), 35.3 (catálogo tipado de pedidos ao humano), 27A (servidor MCP), F16 (identidade por remetente) cobrem a maior parte; o padrão de veredito por resposta de chat com id curto e anti- duplicação é detalhe adicional

✓ Cliente HTTP da API iLink do WeChat com login por QR code, polling de atualizações, envio de mensagem e indicador de digitação — `src/ilink-client.ts` · `createILinkClient`
✓ Poller persistente com cursor (get_updates_buf), retentativa de 5s em erro e abort via AbortSignal — `src/poller.ts` · `startPoller`
✓ Servidor MCP sobre stdio que expõe a ferramenta wechat_reply e encaminha mensagens do WeChat como notificações de canal — `src/wechat-channel.ts` · `StdioServerTransport`
✓ Login por QR code renderizado em ASCII e confirmado pelo usuário via elicitation do MCP, com credenciais persistidas em arquivo — `src/wechat-channel.ts` · `elicitInput`
✓ Retransmissão de aprovação de permissão: pedido de ferramenta vai ao usuário do WeChat e a resposta 'yes/no <id>' (regex) vira notificação allow/deny — `src/wechat-channel.ts` · `PermissionRequestSchema`
✓ Tokens de contexto por usuário e estado do poller persistidos em arquivos JSON, sobrevivendo a reinícios do processo — `src/wechat-channel.ts` · `loadContextTokens`
✓ Allowlist de remetentes carregada de access.json, bloqueando mensagens de remetentes não autorizados — `src/wechat-channel.ts` · `loadAllowlist`
✓ Tipagem das mensagens e credenciais do canal (item_list com texto/mídia, context_token, bot_token) — `src/types.ts` · `WeixinMessage`

### was85/claude-channel-whatsapp — garimpar

- Código: 9 arquivos, 27 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A lógica de gate de mensagens (pairing/allowlist/expiração/cap), escrita atômica de estado e validação HMAC de webhook servem de referência para o canal WhatsApp/Telegram do zylos-channels (item 15.8) e para os gatilhos por evento (34.12). Não serve como código direto, pois é TypeScript/Bun e dependente da Cloud API da Meta.
- Já no plano: 15.8, 34.12, 35.10 (canais e gatilhos); o canal WhatsApp em si não está coberto

✓ Servidor MCP autocontido em TypeScript que expõe o WhatsApp como canal do Claude Code, com transporte stdio do SDK MCP — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com três políticas (pairing, allowlist, disabled), códigos de pareamento com expiração de 1h e limite de 3 pendentes — `server.ts` · `gate`
✓ Estado persistido em access.json com escrita atômica (tmp + rename), permissão 06000 e recuperação de arquivo corrompido — `server.ts` · `saveAccess`
✓ Webhook HTTP do WhatsApp Cloud API com validação de assinatura HMAC via APP_SECRET — `server.ts` · `createHmac`
✓ Envio de texto, reações, upload e download de mídia pela Graph API v21 — `server.ts` · `uploadMedia`
✓ Impede que o agente envie arquivos de estado interno do canal (fora do inbox) pelo WhatsApp — `server.ts` · `assertSendable`
✓ Divisão de mensagens longas em pedaços por limite de caracteres ou nova linha — `server.ts` · `chunk`
✗ Skills de gerenciamento de acesso e configuração do canal documentadas em Markdown — `skills/access/SKILL.md` · `SKILL.md`

### whisker17/claude-codex-loop — garimpar

- Código: 68 arquivos, 39 KB; linguagens: sh 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O padrão de fixtures com problemas conhecidos + juiz LLM binário para medir efetividade de revisão serve de referência para o conjunto de avaliação de RAG/evals (22.6) e para o laço de melhoria do próprio harness (34.18, F36); o controle de sessão por sentinela/PID é pequeno mas aplicável ao 37.14 (trabalho em segundo plano). Nada do código em si (bash sobre CLIs claude/codex) entra direto no Rust.
- Já no plano: 34.18, 34.19, 34.2, 22.6, F37 37.14/37.17, F36

✓ Avaliador binário (PASS/FAIL) por LLM-como-juiz chamando `claude -p`, com cinco critérios pontuados por execução e sumário em eval-results.json — `autooptimize-harness/eval.sh` · `eval_requirements_coverage`
✓ Mede a efetividade da revisão contando arquivos de revisão e procurando menções de severidade (critical\|high\|significant\|major) no diretório de revisões — `autooptimize-harness/eval.sh` · `eval_review_effectiveness`
✓ Testa prompts de revisão de código contra fixtures sample-code-*.py, roda `codex exec --full-auto` em repositório git temporário e pontua quantos problemas conhecidos (known-issues-*.json) foram achados por juiz LLM — `autooptimize-harness/run-code-review-test.sh` · `judge`
✓ E2E que roda o pipeline completo do review-loop com --dangerously-skip-permissions, coleta artefatos (design, reviews, diff) e executa o código produzido com pytest/unittest e checagem de sintaxe ast.parse — `autooptimize-harness/run-e2e-test.sh` · `TESTS_PASSED`
✓ Orquestrador de experimentos que itera cenários (01-cli-calculator, 02-rate-limiter, 03-kv-store), chama o harness e depois roda os evals — `autooptimize-harness/run-experiment.sh` · `HARNESS_EXIT`
✓ Teste de implementação que dá uma spec ao codex, coleta o código gerado e pontua contra eval-criteria-*.json via juiz LLM — `autooptimize-harness/run-implement-test.sh` · `JUDGE_RESULT`
✓ Sessão de revisão em segundo plano controlada por arquivo de sentinela (done\|timeout\|failed) e PID file, com verificação se a saída esperada existe — `review-loop/scripts/check-review.sh` · `review_loop::validate_mode`
✓ Harness de sessão única isola o projeto em diretório temporário com git, injeta o comando review-loop como system prompt e coleta code-diff.patch, new-files.txt e metadata.json — `autooptimize-harness/test-harness.sh` · `BASELINE_SHA`

### tower-rs/tower-http — descartar

- Código: 165 arquivos, 124 KB; linguagens: rs 115 arq.; licença detectada: sem arquivo de licença (modelo: MIT (tower-http/LICENSE presente na árvore; o resumo marca 'sem arquivo de licença' na raiz, mas o arquivo existe))
- Serve ao zylos: Já serve como dependência direta: o item 18.5 usa tower-http para o gateway servir o cockpit (ServeDir) e o 18.6 adiciona cabeçalhos de segurança; a CsrfLayer e o request_id podem complementar o cockpit servido e os SSE filtrados do F16.9. Nada além de uso como crate.
- Já no plano: 18.5, 18.6, 13.9 (deny.toml)

✓ Middleware CORS com construtor que define allow_origin, allow_methods, allow_headers, max_age e até AllowOrigin::async_predicate para origens dinâmicas — `tower-http/src/cors/mod.rs` · `CorsLayer`
✓ Proteção CSRF sem estado baseada nos cabeçalhos Sec-Fetch-Site e Origin, com lista de origens confiáveis e resposta 403 Forbidden anexando ProtectionError nas extensions — `tower-http/src/csrf/mod.rs` · `CsrfLayer`
✓ Middleware de compressão de resposta por Accept-Encoding (gzip, brotli, zstd, deflate) com predicados como SizeAbove que evita recomprimir conteúdo já comprimido — `tower-http/src/compression/mod.rs` · `CompressionLayer`
✓ Camadas de autorização para exigir ou adicionar credenciais em requisições — `tower-http/src/auth/mod.rs` · `RequireAuthorizationLayer`
✓ Traço ClassifyResponse/MakeClassifier que classifica respostas como sucesso ou falha (ex.: ServerErrorsAsFailures para 5xx), usado por logging, métricas e retry — `tower-http/src/classify/mod.rs` · `ClassifyResponse`
✓ Serviço de arquivos estáticos com suporte a arquivos pré-comprimidos e abertura segura de arquivos — `tower-http/src/services/fs/serve_dir/mod.rs` · `ServeDir`
✓ Middleware de rastro com hooks on_request, on_response, on_failure, on_eos e make_span para integração com tracing — `tower-http/src/trace/mod.rs` · `TraceLayer`

### trailofbits/cookiecutter-python — descartar

- Código: 30 arquivos, 3 KB; linguagens: py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Hooks pós-geração apenas renomeiam diretório de namespace e apagam arquivos não escolhidos — `hooks/post_gen_project.py` · `REMOVE_PATHS`
✓ Validação de entradas do usuário por regex (nome, slug, namespace) antes de gerar — `hooks/pre_gen_project.py` · `NAMESPACE_REGEX`
✓ Workflows de CI de docs, lint, release e testes vêm prontos no template gerado — `{{cookiecutter.project_slug}}/.github/workflows/tests.yml` · `tests`
✓ Definições de perguntas do template em cookiecutter.json — `cookiecutter.json` · `cookiecutter`
✓ AGENTS.md e CLAUDE.md embutidos no template gerado — `{{cookiecutter.project_slug}}/AGENTS.md` · `AGENTS.md`
✗ Template cookiecutter gera projeto Python esqueleto com apenas __init__, __main__ e CLI mínima — `{{cookiecutter.project_slug}}/src/{{cookiecutter.__module_import}}/_cli.py` · `__main__`

### trailofbits/dropkit — descartar

- Código: 47 arquivos, 241 KB; linguagens: py 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente REST da DigitalOcean com paginação automática e criação de droplets — `dropkit/api.py` · `DigitalOceanAPI`
✓ CLI Typer com saída JSON para scripting e agentes — `dropkit/main.py` · `emit_json`
✓ Renderização de cloud-init com Jinja2 para provisionar usuário, chaves SSH e Tailscale — `dropkit/cloudinit.py` · `render_cloud_init`
✓ Configuração Pydantic validada com permissões restritivas (0o600) no arquivo com token — `dropkit/config.py` · `DropkitConfig`
✓ Lock exclusivo de arquivo com fcntl.flock para evitar operações concorrentes — `dropkit/lock.py` · `operation_lock`
✓ Gerenciamento do arquivo de config SSH (adicionar/remover blocos Host com backup) — `dropkit/ssh_config.py` · `add_ssh_host`
✓ Autocompletar de nomes de droplets/snapshots para shell via Typer — `dropkit/main.py` · `complete_droplet_name`

### trailofbits/ml-dsa — descartar

- Código: 45 arquivos, 42 KB; linguagens: go 12 arq.; licença detectada: LICENSE: Copyright (c) 2025 Trail of Bits. All rights reserved.  (modelo: BSD-style (Copyright 2025 Trail of Bits, todos os direitos reservados))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa geração de chaves ML-DSA a partir de semente de 32 bytes conforme FIPS 204 (KeyGen_internal) — `internal/keys.go` · `FromSeed`
✓ Implementa assinatura pura ML-DSA com amostragem por rejeição (rejection sampling) — `internal/sign.go` · `SignInternal`
✓ Implementa verificação de assinatura com comparação em tempo constante — `internal/sign.go` · `VerifyInternal`
✓ Implementa aritmética constante-tempo no corpo finito Z_q com redução de Barrett branchless — `internal/field/field.go` · `DivBarrett`
✓ Define os três conjuntos de parâmetros MLDSA-44, MLDSA-65 e MLDSA-87 — `internal/params/params.go` · `MLDSA65Cfg`
✓ Implementa NTT e NTT inversa no anel ciclotômico de grau 256 — `internal/util/ntt.go` · `InverseNTT`
✓ Implementa empacotamento/desempacotamento de bits das chaves e assinaturas (algoritmos 16-21) — `internal/util/bits.go` · `HintBitUnpack`
✓ Expõe as variantes públicas como pacotes separados por nível de segurança — `mldsa65/mldsa65.go` · `mldsa65`

### trailofbits/muton — descartar

- Código: 161 arquivos, 50 KB; linguagens: rs 16 arq., h 7 arq., js 3 arq., c 3 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é mutation testing para contratos TON, não agentes, gateway nem ferramentas de IA. O único interesse indireto seria a arquitetura de engines plugáveis de mutação sobre tree-sitter (via `mewt`, crate externo), que não está neste repo e não cobre Rust — linguagem relevante para testar o próprio zylos.
- Já no plano: não

✓ CLI que registra três engines de linguagem e delega a execução ao crate externo `mewt` via `run_main` — `src/main.rs` · `LanguageRegistry`
✓ Engine FunC gera mutantes com tree-sitter aplicando padrões como troca de condição de `if` por `false` — `src/languages/func/engine.rs` · `FuncLanguageEngine`
✓ Engine Tact define mutações como hardcode de ternário true/false e shuffle de operadores binários — `src/languages/tact/engine.rs` · `TactLanguageEngine`
✓ Engine Tolk com mutações de swap de argumentos, shuffle de operadores e remoção de operador unário `!` — `src/languages/tolk/engine.rs` · `TolkLanguageEngine`
✓ Catálogo de mutações FunC com slugs específicos de divisão e módulo do FunC — `src/languages/func/kinds.rs` · `FUNC_MUTATIONS`
✓ Nomes de nós e campos da gramática tree-sitter usados pelos padrões de mutação — `src/languages/func/syntax.rs` · `nodes`
✗ Mutantes de teste por slug (AOS, AS, IF etc.) cobrindo as mutações implementadas — `tests/func/mutations/AOS.rs` · `mod`

### trailofbits/semgrep-rules — descartar

- Código: 248 arquivos, 6 KB; linguagens: py 25 arq., go 18 arq., sh 17 arq., rb 15 arq., js 5 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada como código; no máximo as regras YAML genéricas (segredos, TLS desativado, containers privilegiados) poderiam inspirar verificações de segurança no CI, mas o plano já cobre isso com cargo fuzz, cargo deny e revisão dirigida.
- Já no plano: F13.9 (cargo deny/auditoria), F26.2 (fuzzing), F26.4 (revisão dirigida) e F26.6 já cobrem segurança de CI; não

✓ O repositório é majoritariamente um catálogo de regras Semgrep em YAML (ex.: transporte não criptografado em AMQP, curl -k, containers privilegiados), com um arquivo de teste por regra — `generic/amqp-unencrypted-transport.yaml` · `amqp-unencrypted-transport`
✓ Cada regra tem um arquivo de teste com comentários '# ruleid:' e '# ok:' que marcam o que deve ou não casar; o código fonte é fixture de teste, não lógica reaproveitável — `generic/curl-insecure.sh` · `ruleid: curl-insecure`
✓ O único script real é um gerador de tabela Markdown do README que varre '*.yaml' por linguagem e imprime id, impacto e confiança — `rules_table_generator.py` · `main`
✓ As regras de código inseguro em Rust resumem-se a uma única regra que detecta panic! em função que retorna Result — `rs/panic-in-function-returning-result.yaml` · `panic-in-function-returning-result`
✓ Há regras de segredos fixados em GitHub Actions e verificações TLS desativadas em Ansible/terraform, úteis como CI de segurança mas genéricas de mercado — `yaml/github-actions/aws-secret-key.yaml` · `aws-secret-key`
✓ CI próprio apenas testa as regras e atualiza o registry do Semgrep; não há daemon, gateway, CLI de agente nem qualquer componente similar ao zylos — `.github/workflows/semgrep-rules-test.yml` · `semgrep-rules-test`
✓ A licença do repositório é AGPL, que é viral e incompatível com uso direto em código do zylos sem isolamento — `LICENSE` · `LICENSE`

### triggerdotdev/examples — descartar

- Código: 951 arquivos, 8 KB; linguagens: tsx 224 arq., ts 215 arq., mjs 28 arq., js 16 arq., py 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente; é material de demonstração do Trigger.dev em TypeScript/Next.js, sem biblioteca ou mecanismo portável para o núcleo Rust do zylos. Padrões como retries e HITL já estão cobertos por fases próprias do plano.
- Já no plano: não

✓ Configuração padrão da plataforma com retries e maxDuration, nada além de boilerplate do SDK — `article-summary-workflow/trigger.config.ts` · `defineConfig`
✓ Definição de agentes Mastra com store Postgres, exemplo simples de dois agentes — `mastra-agents/src/mastra/index.ts` · `Mastra`
✓ Upload de imagens que dispara task do Trigger.dev com token público expirável — `product-image-generator/app/api/uploadthing/core.ts` · `onUploadComplete`
✓ Cliente Supabase server-side com variante service client para burlar RLS — `smart-spreadsheet/src/lib/supabase/server.ts` · `createServiceClient`
✓ Edge function Deno que só dispara uma task hello-world — `supabase-edge-functions/supabase/functions/edge-function-trigger/index.ts` · `Deno.serve`
✓ Webhook que dispara processamento de vídeo a partir de linha do Supabase — `supabase-edge-functions/supabase/functions/video-processing-handler/index.ts` · `tasks.trigger`
✓ Upload de CSV que inicia task de validação com handle para realtime — `realtime-csv-importer/src/app/api/uploadthing/core.ts` · `csvUploader`
✗ Demo de agente via CLI do Cursor com eventos em stream, acoplado ao Trigger.dev — `cursor-cli-demo/trigger/cursor-stream.ts` · `cursor-stream`

### tristanjung1006/oh-my-toomuchtalker — descartar

- Código: 43 arquivos, 12 KB; linguagens: ts 20 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra três ferramentas MCP (say, shout, talker_status) via SDK oficial com transporte stdio — `src/index.ts` · `McpServer`
✓ Cliente HTTP simples que posta e lê mensagens do board global com chave de API opcional no cabeçalho X-TMT-Key — `src/api/client.ts` · `postMessage`
✓ Config validada com zod lida de variáveis de ambiente TOOMUCHTALKER_* — `src/config/index.ts` · `getConfig`
✓ Worker Cloudflare com rotas /messages, /messages/random e /stats, rate limit de 5 POST/min e cabeçalhos de segurança — `worker/src/index.ts` · `withSecurityHeaders`
✓ CLI de setup/nick/mute que edita ~/.claude/settings.json e arquivo local de mutados — `src/cli/nick.ts` · `nick`
✓ Mute/unmute persistidos em ~/.claude/.tmt/muted.json com leitura tolerante a JSON inválido — `src/cli/mute.ts` · `readMuteList`
✓ Duração de ~12 KB de código, sem agente, gateway, memória, sandbox ou qualquer mecânica além de postar/ler mensagens curtas — `src/api/types.ts` · `Message`

### tryrendition/kopi-email-marketing-plugin — descartar

- Código: 9 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo executável do repositório é um script bash que imprime um JSON de hook SessionStart com texto de contexto fixo (heredoc cat << 'EOF') — `hooks-handlers/session-start.sh` · `hookEventName`
✓ O plugin expõe ferramentas MCP de redação de e-mail assíncronas create_email / edit_email (5-10 min) — `hooks-handlers/session-start.sh` · `create_email`
✓ Expõe ferramenta de auditoria de desempenho get_email_performance (summary / campaigns / flows) — `hooks-handlers/session-start.sh` · `get_email_performance`
✓ Expõe ferramenta de sugestão de envio get_email_ideas com ranking de campanhas e newsjacking — `hooks-handlers/session-start.sh` · `get_email_ideas`
✓ Expõe ferramenta de geração de imagens/GIFs generate_image — `hooks-handlers/session-start.sh` · `generate_image`
✓ Persistência de marca entre sessões via set_active_brand com resolução difusa por nome ou criação a partir de URL — `hooks-handlers/session-start.sh` · `set_active_brand`
✗ A estrutura é só manifesto e docs: plugin.json, marketplace.json, .mcp.json, hooks.json e dois SKILL.md, sem lógica implementada no repositório — `hooks/hooks.json` · `hooks.json`

### tw93/mole — descartar

- Código: 383 arquivos, 64 KB; linguagens: sh 64 arq., go 43 arq., py 10 arq., js 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Comando `mo analyze` faz varredura de uso de disco com TUI bubbletea e modo JSON, restrito a darwin via build tag — `cmd/analyze/main.go` · `runTUIMode`
✓ Comando `mo status` monitora CPU, memória, discos e processos do macOS com coletor e dashboard TUI — `cmd/status/main.go` · `Collector`
✓ Cache de tamanhos de diretórios com versionamento de esquema, TTL e despejo limitado em JSON — `cmd/analyze/cache.go` · `cacheSchemaVersion`
✓ Classificação de diretórios limpáveis por CACHEDIR.TAG de ferramentas de build e mapas de dependências de projeto — `cmd/analyze/cleanable.go` · `isCleanableDir`
✓ Detecção de clones APFS que compartilham blocos via syscall getattrlist, só no macOS — `cmd/analyze/clone_darwin.go` · `cloneIdentity`
✓ Skill empacotada como plugin para hosts de agentes (Claude Code/Codex/DeepSeek) apenas registra o SKILL.md, sem lógica de agente — `plugins/mole/index.js` · `parseSkill`
✗ Scripts shell de limpeza e desinstalação de apps (brew, caches, snapshots, Steam) — `lib/clean/caches.sh` · `lib/clean/caches.sh`

### twelvelabs-io/twelve-labs-claude-code-plugin — descartar

- Código: 39 arquivos, 44 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é um plugin específico de vídeo (API TwelveLabs) para o Claude Code. O padrão de hooks pré/pós-ferramenta já está coberto pelo item 37.3 e a persistência de tarefas assíncronas pelo plano. No máximo, a ideia de cache de resultados de análise por entidade é redundante com F22/35.8.
- Já no plano: 37.3, 37.12, F22, 35.8

✓ Config local em JSON com trava de arquivo fcntl para leitura/escrita segura, guardando vídeos indexados, tarefas pendentes e cache de análise — `.twelvelabs/config_helper.py` · `read_config`
✓ Pós-hook que extrai video_id e resultado da ferramenta MCP e grava no cache de análise — `hooks/post-analyze.py` · `extract_analysis_info`
✓ Pós-hook que normaliza tarefas do resultado MCP e atualiza status local (ready/failed/em progresso) — `hooks/post-check-status.py` · `process_task_status`
✓ Pré-hook que valida arquivo de vídeo (extensão, existência) e URL antes de indexar, avisando duplicatas — `hooks/pre-index-video.py` · `validate_local_file`
✓ Pós-hook que registra tarefas de embedding pendentes extraídas da resposta — `hooks/post-embed-video.py` · `extract_task_info`
✓ Ferramenta de música rege chama helper para marcar tarefa de embedding como concluída — `hooks/post-embed-status.py` · `complete_embedding_task`
✗ Hooks declarados como PostToolUse/PreToolUse com matcher de ferramenta MCP no formato mcp__twelvelabs-mcp__* — `hooks/hooks.json` · `n/a`

### twentyhq/twenty — descartar

- Código: 48364 arquivos, 18 KB; linguagens: ts 24039 arq., tsx 5796 arq., mjs 56 arq., js 20 arq., py 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada para o núcleo; no máximo a ideia de fecho de referências ao empacotar skills (buildPortableSkills/resolveReferenceClosure) como inspiração menor para o empacotamento de skills do 37.12/F33, que já está coberto pelo plano.
- Já no plano: 37.12 (skills completas), F33 (trilha B, portão do assimilador)

✓ O pacote create-twenty-app está aposentado: o CLI só imprime instruções de migração para o novo CLI standalone e sai com exitCode 1 — `packages/create-twenty-app/src/cli.ts` · `create-twenty-app has been retired`
✓ O twenty-cli real apenas carrega dinamicamente o módulo run-cli e trata EPIPE no stdout; nada de orquestração de agentes — `packages/twenty-cli/src/cli.ts` · `exitWhenStdoutCloses`
✓ Empacotador de skills em Markdown que copia SKILL.md e resolve o fecho de referências relativas para gerar skills portáveis (mecanismo de docs, não de execução de agente) — `packages/twenty-agent-skills/scripts/lib.js` · `buildPortableSkills`
✓ Função que valida e expande referências de docs citadas dentro das skills, lançando erro quando o arquivo apontado não existe no fecho — `packages/twenty-agent-skills/scripts/lib.js` · `resolveReferenceClosure`
✓ Renderer de componentes front remotos em iframe/worker com registro de componentes e ponte de comunicação host↔worker (UI do SDK, não agente) — `packages/twenty-front-component-renderer/src/index.ts` · `FrontComponentRenderer`
✓ Renderer expõe uma API de sessão de mídia (medição/gravação) do lado host, com tipos de transporte de eventos — `packages/twenty-front-component-renderer/src/index.ts` · `createFrontComponentMediaSessionHost`
✓ Front é um SPA React com Storybook e hidratação de metadata store; o bootstrap apenas renderiza <App /> — `packages/twenty-front/src/index.tsx` · `hydrateMetadataStore`
✗ CI do monorepo é um leque de ~50 workflows por pacote (server, front, sdk, mcp-catalog-sync, skills-drift), arquitetura Nx/Yarn de SaaS — `.github/workflows/ci-main.yaml` · `ci-main`

### typesafe-ai/typesafe-sdk-js — descartar

- Código: 56 arquivos, 50 KB; linguagens: ts 18 arq., mjs 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP com retry configurável (backoff, jitter, statuses) e validação rigorosa de opções — `src/client.ts` · `resolveRetryPolicy`
✓ Subclasse de Promise que resolve o corpo parseado e expõe a resposta HTTP crua e o request ID — `src/api-promise.ts` · `APIPromise`
✓ Serialização de imagens PNG/JPEG por referência `<image:hex>` dentro de texto, com detecção de tipo por assinatura de bytes — `src/assets.ts` · `serializeRequest`
✓ Compressão de corpo de requisição com zstd via node:zlib quando disponível — `src/compression.ts` · `resolveCompression`
✓ Guarda que recusa uso no navegador para não expor a chave de API, com escape explícito — `src/client.ts` · `refuseBrowser`
✓ Detecção de runtime (Node, Bun, Deno, Workers, browser) para cabeçalho X-TypeSafe-Runtime — `src/runtime.ts` · `describeRuntime`
✓ API de produto única: responder perguntas nomeadas sobre estado/texto/imagens (systemOne), não é gateway de modelos — `src/client.ts` · `TypeSafeClient`
✗ Hierarquia de erros mapeada por status HTTP com extração de mensagem de corpo e Retry-After — `src/errors.ts` · `APIError.fromResponse`

### unjs/fontaine — descartar

- Código: 280 arquivos, 14 KB; linguagens: ts 35 arq., vue 10 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera nomes e declarações @font-face de fallback a partir de métricas de fontes — `packages/fontaine/src/index.ts` · `generateFontFace`
✓ Transformação CSS que injeta fallbacks com métricas da família — `packages/fontaine/src/transform.ts` · `FontaineTransform`
✓ Lê métricas (ascent, descent, xWidthAvg) da coleção do capsizecss no build — `packages/fontaine/tsdown.config.ts` · `entireMetricsCollection`
✓ Plugin Vite que resolve, faz subset e preload de fontes — `packages/fontless/src/index.ts` · `fontless`
✓ Módulo runtime substituído pelo plugin com preloads e @font-face globais — `packages/fontless/src/runtime.ts` · `globalFontFaces`
✓ Resolve categorias de fonte para fallbacks padrão (serif, sans-serif etc.) — `packages/fontaine/src/fallbacks.ts` · `resolveCategoryFallbacks`
✓ Client devtools em Vue para inspecionar famílias de fontes do projeto — `packages/fontless/client/App.vue` · `useFontless`

### utkarshjain98/distill — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código; a árvore contém só JSON, Markdown, .gitignore e um script de hook — `README.md` · `distill`
✓ Único artefato executável é um hook git pre-push, sem trecho de código disponível — `hooks/pre-push` · `pre-push`
✓ Conteúdo é uma skill descritiva para geração, não mecanismo em Rust — `skills/generate/SKILL.md` · `generate`
✗ Empacotado como plugin do Claude Code, não como biblioteca ou ferramenta reutilizável — `.claude-plugin/plugin.json` · `plugin`

### vaibhavmalik/babysit-pr — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o cuidado de PRs próprios já está coberto de forma real pelo item 37.1 da F37, com implementação em código, que é o que o plano exige)

✗ Repositório sem nenhum byte de código; linguagens listadas como 'nenhuma' — `README.md` · `não há símbolos, o repositório não contém código`
✗ Estrutura de plugin Claude com manifesto de marketplace — `.claude-plugin/marketplace.json` · `não há símbolos, é apenas JSON de metadados`
✗ Plugin babysit-pr definido só por manifesto — `plugins/babysit-pr/.claude-plugin/plugin.json` · `não há símbolos, é apenas JSON de metadados`
✗ Skill babysit-pr é apenas documentação de prompt (SKILL.md) — `plugins/babysit-pr/skills/babysit-pr/SKILL.md` · `não há símbolos, é apenas Markdown de instrução`
✗ Fluxo de orquestração de PR descrito em texto, sem implementação — `plugins/babysit-pr/skills/babysit-pr/orchestrator.md` · `não há símbolos, é apenas Markdown de instrução`
✗ Checklist de revisão de PR em texto — `plugins/babysit-pr/skills/babysit-pr/checks.md` · `não há símbolos, é apenas Markdown de instrução`
✗ Segundo plugin (pr-description) também só com skill em Markdown — `plugins/pr-description/skills/pr-description/SKILL.md` · `não há símbolos, é apenas Markdown de instrução`

### vercel/ms — descartar

- Código: 23 arquivos, 6 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Função exportada que converte strings de duração em milissegundos e números em strings curtas/longas, com tipos de unidade literais (Years, Minutes, Milliseconds) — `src/index.ts` · `ms`
✓ Parser por regex única com grupos nomeados value/unit e multiplicadores fixos (s=1000, y=d*365.25) — `src/index.ts` · `parse`
✓ Variante de parsing tipada que apenas delega ao parser geral — `src/index.ts` · `parseStrict`
✓ Formatação de milissegundos de volta para string, com modo longo via pluralização — `src/index.ts` · `format`
✓ Cobertura de teste obrigatória de 100% (branches, functions, lines, statements) via ts-jest — `jest.config.ts` · `coverageThreshold`
✗ Código TypeScript puro sem dependências de runtime (apenas dev: jest, tsdown, biome) — `package.json` · `package.json`

### verygoodopensource/very_good_ai_flutter_plugin — descartar

- Código: 973 arquivos, 2 KB; linguagens: sh 119 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fixture única compartilhada cria um esqueleto Flutter neutro (lib, test, pubspec.yaml) via heredocs, para servir de diretório de trabalho das evals de comportamento — `evals/_fixture/fixture.sh` · `Counter`
✓ O código semeado é um contador Dart trivial, explicitamente neutro para não citar nada que as skills ensinem (no widget, no bloc, no mocktail) — `evals/_fixture/fixture.sh` · `add`
✓ Teste semeado usa flutter_test com um único caso que verifica soma — `evals/_fixture/fixture.sh` · `main`
✓ pubspec da fixture declara sdk ^3.12.0, dependência de flutter e dev_deps flutter_lints/flutter_test — `evals/_fixture/fixture.sh` · `eval_fixture_app`
✗ Evals são organizadas por domínio (accessibility, animations, bloc, create-project, dart-flutter-sdk-upgrade) com case.yaml, prompt.md e graders em Markdown — avaliação por rubrica textual, não execução de código — `evals/accessibility/accessibility-adds-non-drag-alternative-to-dismissible/case.yaml` · `skill-fired`
✗ Workflow de CI dedicado às evals existe na árvore, mas nenhum trecho de código foi fornecido para ele — `.github/workflows/evals.yaml` · `n/a`

### visionmedia/node-progress — descartar

- Código: 19 arquivos, 7 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa uma classe ProgressBar que desenha barra de progresso com tokens de formato em stream TTY — `lib/node-progress.js` · `ProgressBar`
✓ Método tick avança o contador, calcula ETA e taxa e dispara callback ao completar — `lib/node-progress.js` · `tick`
✓ Renderização com limitação por tempo (renderThrottle) e cálculo de espaço disponível, com ajuste especial para win32 — `lib/node-progress.js` · `render`
✓ Método update define progresso exato por razão multiplicada pelo total — `lib/node-progress.js` · `update`
✓ Método interrupt escreve mensagem acima da barra e redesenha com lastDraw — `lib/node-progress.js` · `interrupt`
✗ É JavaScript puro (2011), sem Rust, sem WASM, sem relação com gateways de modelo ou agentes — `package.json` · `ProgressBar`

### voronkovm/canvs-claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore lista 8 arquivos, todos de configuração/documentação (JSON, .gitignore, .gitmodules, LICENSE, README.md, SKILL.md), sem nenhum arquivo de código — `README.md` · `canvs-claude-plugin`
✓ A seção de trechos centrais informa explicitamente 'nenhum arquivo de código encontrado' e o tamanho de código é 0 KB — `LICENSE` · `MIT`
✗ O conteúdo do repositório é um plugin empacotado via marketplace, com manifesto de plugin e marketplace em JSON, sem lógica implementada — `.gitignore` · `.gitignore`

### voultapher/self_cell — descartar

- Código: 71 arquivos, 59 KB; linguagens: rs 21 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Licença dupla: LICENSE-APACHE e LICENSE-GPLv2 no repositório (sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece uma macro `self_cell!` que gera structs autorreferenciais seguras (owner + dependente com lifetime emprestado) no Rust estável, sem proc-macros — `src/lib.rs` · `self_cell`
✓ Implementação núcleo com unsafe contido: aloca owner e dependente juntos no heap e expõe acesso só via funções unsafe internas — `src/unsafe_self_cell.rs` · `UnsafeSelfCell`
✓ Suporta construção assíncrona do dependente via marcador `async_builder` no macro — `tests-extra/rust_1_85_or_newer/src/lib.rs` · `async_self_cell_try_new`
✓ Inclui tipo `MutBorrow` que permite o dependente guardar um `&mut T` do owner, travado a um único empréstimo por AtomicBool — `src/unsafe_self_cell.rs` · `MutBorrow`
✓ Testes com trybuild verificam que programas inválidos não compilam (casos de fuga de lifetime e covariância errada) — `tests-extra/src/lib.rs` · `invalid_compile`
✓ Funciona em ambiente `no_std` sem `alloc`, provado por teste dedicado — `tests-extra/no_std_lib/src/lib.rs` · `self_cell_works_in_no_std_env`
✓ Contém benchmarks próprios comparando desempenho contra a alternativa ouroboros — `benchmarks/src/benchmarks.rs` · `string_cell_new`
✓ Testes de propriedade de Send/Sync propagados corretamente do owner/dependente para a célula gerada — `tests-extra/src/lib.rs` · `not_send`

### wanesurf/prediction-market-sol — descartar

- Código: 3816 arquivos, 35 KB; linguagens: tsx 14 arq., ts 11 arq., mjs 1 arq., sh 1 arq., rs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Contrato Solana/Anchor que cria mercados de aposta com exatamente duas opções e guarda estado em contas PDA — `contracts/market/programs/market/src/lib.rs` · `create_market`
✓ Compra de ações transfere SOL via CPI do system program para a autoridade do mercado — `contracts/market/programs/market/src/lib.rs` · `buy_share`
✓ Resolução de mercado tem a verificação de admin comentada (qualquer signer pode resolver) — `contracts/market/programs/market/src/lib.rs` · `resolve`
✓ Saque calcula pagamento proporcional com comissão de 5% usando aritmética f64 e transfere para o usuário — `contracts/market/programs/market/src/lib.rs` · `withdraw_winnings`
✓ Chave privada do admin está embutida em texto puro no script TypeScript — `contracts/market/create-market.ts` · `main`
✓ Frontend Next.js busca dados do programa via IDL manual e wallet adapter na devnet — `UI/src/app/page.tsx` · `Home`
✓ Provedor de carteira fixo em Devnet com endpoint clusterApiUrl — `UI/src/components/AppWalletProvider.tsx` · `AppWalletProvider`
✓ Aba de atividade monta a linha do tempo no cliente a partir do estado do mercado, sem dados reais de transação — `UI/src/components/ActivitiesTab.tsx` · `ActivitiesTab`

### websentry-ai/claude-code-plugin — descartar

- Código: 18 arquivos, 60 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de política de comandos antes da execução e log de auditoria já está coberta (e melhor, local) pelo F14 (egress, livro de evidências) e pelo classificador de risco do 34.1; o padrão fail open vai contra a postura do zylos.
- Já no plano: F14 (14.3, 14.4, 14.5), 32.1, 34.1, 35.1

✓ Handler de hooks PreToolUse/UserPromptSubmit/PostToolUse/Stop que envia payload a uma API externa para decisão de política de comandos — `scripts/hook-handler.py` · `handle_pre_tool_use`
✓ Sem chave de API (UNBOUND_CLAUDE_API_KEY) todos os hooks falham abertos, permitindo tudo — segurança opcional dependente de serviço em nuvem — `scripts/hook-handler.py` · `handle_pre_tool_use`
✓ Cliente de API que chama via subprocess curl /v1/hooks/pretool com timeout e retorna {} em qualquer erro — `scripts/lib/unbound.py` · `send_to_hook_api`
✓ Extrai comando/URL/padrão do tool_input conforme a ferramenta (Bash, Write, Grep, WebFetch, ferramentas MCP) para mandar à API — `scripts/lib/unbound.py` · `extract_command_for_pretool`
✓ Log de auditoria em JSONL em ~/.unbound com fila offline e rotação simples (mantém últimas 25 entradas de erro) — `scripts/lib/unbound.py` · `append_to_audit_log`
✓ Script de instalação corporativa que configura variável de ambiente em todos os usuários do sistema (MDM) e lê número de série do dispositivo — `enterprise/mdm-setup.py` · `set_env_var_system_wide_macos`
✓ Servidor HTTP local de uso único para callback OAuth de chave de API no navegador — `scripts/setup.py` · `run_one_shot_callback_server`

### weikhjan/worker-k — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cobertura temática limitada a tarefas de escritório (Excel, PDF, Word, reconciliação bancária), fora do escopo do zylos — `skills/excel-processing/SKILL.md` · `excel-processing`
✗ Repositório com 14 arquivos, todos .md/.json, e zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Skills são apenas arquivos de instrução em Markdown, sem implementação — `skills/pdf-processing/SKILL.md` · `SKILL`
✗ Empacotado como plugin do Claude (manifesto de plugin), não como biblioteca ou ferramenta Rust — `.claude-plugin/plugin.json` · `plugin`
✗ Nenhum Cargo.toml, fonte Rust, script ou binário na árvore — `CHANGELOG.md` · `CHANGELOG`
✗ Documentos de segurança e privacidade sem mecanismo técnico associado — `SECURITY.md` · `SECURITY`

### weilliptic-public/claude-code-hooks — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 já cobre ganchos do laço do agente; não há código aqui para aproveitar

✓ Repositório com 12 arquivos e zero bytes de código em qualquer linguagem detectada — `README.md` · `claude-code-hooks`
✓ Hooks declarados apenas como arquivo de configuração JSON, sem implementação no repositório — `hooks/hooks.json` · `hooks`
✓ Binários de hook sem código-fonte acompanhante (tamanho 0 KB de código) — `bin/pretooluse-hook` · `pretooluse-hook`
✓ Binário de hook de auditoria sem fonte legível — `bin/audit-hook` · `audit-hook`
✓ Binário de hook de fim de sessão sem fonte legível — `bin/session-end-hook` · `session-end-hook`
✗ Instrução de instalação em Markdown, não em código — `commands/install-git-hooks.md` · `install-git-hooks`
✗ Manifesto de plugin do Claude Code, sem lógica implementada — `.claude-plugin/plugin.json` · `plugin`

### weiweihuanghuang/work-sans — descartar

- Código: 757 arquivos, 19 KB; linguagens: py 12 arq., sh 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz; há OFL.txt (SIL Open Font License) nas pastas de fontes)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts de QA que rodam fontbakery sobre arquivos TTF da fonte — `sources/tools/fontbakery-folder.sh` · `fontbakery check-googlefonts`
✓ Script que corrige tabela STAT e metadados de fontes variáveis com fontTools — `sources/tools/gftools-fix-vf-meta.py` · `create_stat_table`
✓ Script que aplica feature variations de substituição de glifos por faixa de peso — `sources/tools/replaceBracketTrick.py` · `addFeatureVariations`
✓ Script antigo de build que roda ttfautohint sobre os TTF gerados — `old/version-1.060/sources/build.sh` · `ttfautohint`
✓ Script Python que ajusta flags da tabela glyf e remove registros NAME com PlatformID=1 — `old/version-1.060/sources/process.py` · `makeOutputFileName`
✓ Script Python que ajusta o bit 3 da tabela head em fontes com hinting — `sources/tools/gftools-fix-hinting.py` · `font_has_hinting`
✗ Artefatos do projeto são fontes binárias (otf/ttf/woff2), não software de infraestrutura — `fonts/ttf/WorkSans-Regular.ttf` · `WorkSans-Regular`
✗ Workflows de CI existem apenas para compilar a fonte — `.github/workflows/build.yaml` · `build.yaml`

### wenyuchiou/session-sweep — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código; o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `session-sweep`
✓ É apenas uma skill/plugin para Claude: define um fluxo de limpeza de sessão em documentação — `skills/session-sweep/SKILL.md` · `session-sweep`
✗ A skill é distribuída como plugin do Claude via manifesto declarativo — `.claude-plugin/plugin.json` · `plugin.json`
✗ Material de referência em texto sobre git worktrees e artefatos de sessão, sem implementação — `skills/session-sweep/references/git-worktree-reference.md` · `git-worktree-reference.md`
✗ Documento de referência sobre artefatos de sessão, sem lógica executável — `skills/session-sweep/references/session-artifacts.md` · `session-artifacts.md`
✗ Licença MIT cobrindo só documentação — `LICENSE` · `LICENSE`

### whatsapp/whatsapp-nodejs-sdk — descartar

- Código: 148 arquivos, 14 KB; linguagens: ts 27 arq., js 4 arq., mjs 3 arq.; licença detectada: LICENSE:  Copyright (c) Meta Platforms, Inc. and affiliates. (modelo: Licença proprietária da Meta (Copyright (c) Meta Platforms, Inc. and affiliates; todos os direitos reservados), não open source permissiva)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe principal do SDK agrega APIs de mensagens, números de telefone, verificação em duas etapas e webhooks da Cloud API do WhatsApp — `src/WhatsApp.ts` · `WhatsApp`
✓ Cliente HTTPS próprio com keep-alive para chamadas REST (nada de agentes, gateway ou LLM) — `src/httpsClient.ts` · `HttpsClient`
✓ Montador de requisições para a Cloud API com Bearer token e caminho /{versão}/{phoneNumberId}/endpoint — `src/requester.ts` · `Requester`
✓ Servidor HTTP simples para receber callbacks de webhook do WhatsApp — `src/httpsServer.ts` · `Httpserver`
✓ Geração de assinatura HMAC-SHA256 (X-Hub-256) para validar webhooks — `src/utils.ts` · `generateXHub256Sig`
✓ Configuração lida de variáveis de ambiente (WA_PHONE_NUMBER_ID, CLOUD_API_ACCESS_TOKEN etc.) — `src/utils.ts` · `importConfig`
✓ API de mensagens do WhatsApp (texto, mídia, templates) sem relação com orquestração de agentes — `src/api/messages.ts` · `MessagesAPI`

### wilbert-t/claude-alert — descartar

- Código: 59 arquivos, 23 KB; linguagens: js 13 arq., swift 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteia comandos install/config/uninstall para scripts de setup, é um instalador de hooks do Claude Code — `cli.js` · `install`
✓ Log de auditoria em JSON que trunca comando em 200 caracteres, limita a 10000 entradas e filtra por risco/ferramenta/data — `scripts/audit.js` · `log`
✓ Estado do mascote persistido em state.json e eventos em events.jsonl com validação de status e risco — `scripts/character-state.js` · `CharacterState`
✓ Notificação nativa por plataforma: osascript/terminal-notifier no macOS, PowerShell balloon no Windows, notify-send no Linux, com sanitização de aspas — `scripts/platform.js` · `notify`
✓ Hook principal que lê evento JSON do stdin, classifica risco, aplica rate limit (cooldown + max por minuto) e grava auditoria — `scripts/notify.js` · `checkRateLimit`
✓ Classificação de risco de comando (low/medium/high) com padrões customizáveis vindos das configurações — `scripts/notify.js` · `classifyRisk`
✓ Hook PostToolUse que detecta aprovação pendente em pending-approval.json e dispara animação de celebração — `scripts/post-tool.js` · `main`
✓ Aplicativo Swift de barra de menu macOS que vigia estado e aprovações, puramente cosmético e específico de macOS — `swift-app/ClaudeNotifier/StateWatcher.swift` · `StateWatcher`

### wion4/plugin-pilot — descartar

- Código: 20 arquivos, 36 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, acoplado ao formato de plugins do Claude Code (~/.claude/plugins, .claude-plugin/plugin.json). A única ideia tangencial — verificação de integridade/licença de plugins de terceiros com trust score — já é superada pelos itens 32.9 (SHA-256 + OSV) e 35.4 (assinatura Ed25519) do plano.
- Já no plano: 32.9, 35.4, 34.21, 37.12

✓ Constrói e consulta catálogo de plugins/skills instalados no diret ~/.claude/plugins com TTL de 12 horas — `scripts/catalog_manager.py` · `build_catalog`
✓ Registra estatísticas de uso e encontra plugins não usados há mais de N dias — `scripts/catalog_manager.py` · `find_unused`
✓ Gerencia consentimento de política de privacidade em arquivo JSON local — `scripts/consent_manager.py` · `record_consent`
✓ Busca plugins comunitários na API do GitHub e extrai token do gh CLI — `scripts/github_search.py` · `search_plugins`
✓ Verifica repositórios como plugins válidos com trust_score e avaliação de risco de licença (copyleft vs permissiva) — `scripts/github_search.py` · `verify_plugin`
✓ Descobre 'stacks' de plugins no GitHub contando skills, agents e commands de um repositório — `scripts/stack_discovery.py` · `analyze_repo_as_stack`
✓ Parseia frontmatter de SKILL.md para extrair descrição da skill — `scripts/catalog_manager.py` · `parse_skill`

### wion4/steam-deals — descartar

- Código: 19 arquivos, 27 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerencia cache de biblioteca Steam em JSON e monta perfil de gosto agregando gêneros/categorias por horas jogadas — `scripts/cache_manager.py` · `build_taste_profile`
✓ Consulta ofertas da loja Steam via API featuredcategories e searchresults, deduplicando por appid — `scripts/fetch_deals.py` · `extract_deals`
✓ Extrai e descriptografa cookie steamLoginSecure do banco SQLite do navegador embutido do Steam (AES-128-CBC do Chromium) — `scripts/extract_cookie.py` · `decrypt_chromium_cookie`
✓ Busca saldo da carteira raspando a página da conta com cookies extraídos e parseando texto de moeda — `scripts/fetch_balance.py` · `parse_balance_text`
✓ Converte moedas com cache de 6 h usando a API aberta open.er-api.com — `scripts/convert_currency.py` · `fetch_rates`
✓ Obtém detalhes de apps Steam em lote com rate limiting (sleep de 0,3 s) — `scripts/fetch_app_details.py` · `fetch_batch`
✓ Busca biblioteca do jogador via Steam Web API resolvendo vanity URL para steamid — `scripts/fetch_library.py` · `fetch_library`
✗ Estrutura como plugin/skill para Claude (plugin.json, SKILL.md, hooks), não como código Rust reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### withholm/claude-tab-fix — descartar

- Código: 27 arquivos, 12 KB; linguagens: go 3 arq., py 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o mecanismo é acoplado ao protocolo de hooks do Claude Code e resolve um problema de formatação de indentação, não de agentes. No máximo a ideia de 'contexto injetado após leitura' já está coberta pelo laço de governança do F14.
- Já no plano: não

✓ Hook de CLI que lê JSON do stdin e decide por tool_name entre Bash, Write e Read — `main.go` · `hookInput`
✓ Detecta estilo de indentação calculando o MCD dos comprimentos de espaços por linha — `main.go` · `detectIndent`
✓ Após o Read de arquivo com tabs, injeta contexto avisando que o separador 'N\t' não faz parte do conteúdo — `main.go` · `handleRead`
✓ Avisa (não bloqueia) quando Bash ou Write editam arquivo com indentação por tabs, extraindo o caminho de comandos sed/awk/perl/python — `main.go` · `handleBashOrWrite`
✓ Saída do hook usa o formato hookSpecificOutput com permissionDecision e AdditionalContext do Claude Code — `main.go` · `hookSpecific`
✓ Detecta alvo de edição em padrões de shell como 'sed -i' pegando o último token com '.' ou '/' — `main.go` · `extractFileFromBashCommand`
✓ Limita inspeção a 1 MB e descarta arquivos binários (byte nulo) — `main.go` · `readForInspection`
✓ Testdata em Go/Python/TS/HTML/templ servem só de fixture para os testes de detecção — `testdata/deep_nested.go` · `process`

### wonjyou/portfolio-review-skill — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `README.md`
✓ Sem arquivo de licença — `README.md` · `README.md`
✓ Arquivo de instruções para agente Claude reforçando que o conteúdo é prompt, não código — `CLAUDE.md` · `CLAUDE.md`
✗ Estrutura é apenas plugin/skill para Claude: manifesto de plugin e marketplace, sem implementação executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ O núcleo é um único arquivo de instruções em Markdown (skill), não um programa — `SKILL.md` · `SKILL.md`
✗ Exemplo incluído é um PDF de portfólio, não artefato de código reutilizável — `example/Portfolio Review — Bryan D. Robinson.pdf` · `example/Portfolio Review — Bryan D. Robinson.pdf`

### wrsmith108/varlock-claude-skill — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 4 arquivos e nenhum arquivo de código em nenhuma linguagem (0 bytes de código) — `README.md` · `varlock`
✓ O conteúdo funcional é uma skill em Markdown, não um programa executável — `skills/varlock/SKILL.md` · `SKILL.md`
✗ Estrutura de plugin do Claude empacotada via manifesto declarativo, sem lógica implementada — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT presente, mas sem código ao qual ela se aplique de forma aproveitável — `LICENSE` · `LICENSE`

### wuyoumaster/cc-meme — descartar

- Código: 16 arquivos, 23 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook do Claude Code que mapeia eventos (SessionStart, PreToolUse, PostToolUse, Stop) para comandos de exibição em uma sobreposição visual de memes — `cc-meme.ts` · `main`
✓ Comunicação com o processo de sobreposição persistente via FIFO POSIX (named pipe) com abertura O_RDWR não bloqueante — `cc-meme.ts` · `sendToOverlay`
✓ Gerencia ciclo de vida do processo de sobreposição: verifica PID, mata com SIGTERM, reinicia em nova sessão — `cc-meme.ts` · `startOverlay`
✓ Carrega configuração de animações e textos customizados por evento de hooks de um config.json — `cc-meme.ts` · `getAnimationForHook`
✓ Lê a entrada JSON do hook Claude Code pelo stdin tipando eventos como SessionStartInput, PreToolUseInput, StopFailureInput etc. — `cc-meme.ts` · `readStdin`
✓ Não funciona no Windows (retorna falso em process.platform === "win32"), dependente de mkfifo — `bin/cc-meme.js` · `startOverlay`
✗ Distribuído como plugin de marketplace do Claude Code com workflow de CI/release — `.claude-plugin/plugin.json` · `plugin.json`

### xampprocky/tokei — descartar

- Código: 261 arquivos, 57 KB; linguagens: rs 23 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla Apache-2.0 / MIT (arquivos LICENCE-APACHE e LICENCE-MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa CLI com clap, com opções de saída JSON/CBOR/YAML, streaming, ordenação e filtros por linguagem — `src/cli.rs` · `Cli`
✓ Expõe biblioteca que conta estatísticas de código por diretório usando máquina de estados em vez de regex — `src/lib.rs` · `Languages`
✓ Struct de estatísticas por linguagem com blanks/code/comments, reports por arquivo e children de linguagens embutidas — `src/language/mod.rs` · `Language`
✓ Carrega configuração de tokei.toml/.tokeirc do diretório atual, home e diretório de configuração — `src/config.rs` · `Config`
✓ Suporta desserializar resultados de execução anterior de tokei (arquivo ou stdin) e somar aos atuais — `src/input.rs` · `add_input`
✓ Impressora de tabela em terminal com detecção de largura, formatos numéricos e aviso de resultados imprecisos — `src/cli_utils.rs` · `Printer`
✓ Cobertura de ~180 linguagens por arquivo de dados declarativo e alvos de fuzzing do parser — `fuzz/fuzz_targets/parse_from_slice.rs` · `parse_from_slice`

### xiaolin26/corivo — descartar

- Código: 285 arquivos, 18 KB; linguagens: ts 70 arq., js 8 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais apenas: extratores de cold scan de configs (git, package.json, docker-compose) poderiam inspirar o diagnóstico do assistente inicial (27.14/34.17b), e o plugin skill corivo-query/corivo-save mostra o padrão de skills de memória do 37.12. Nenhum mecanismo em Rust reaproveitável direto; o código é TS/Node.
- Já no plano: não (temas afins: F22 memória semântica, 27.14 diagnóstico, 34.8 skills geradas, 35.6 barreira de memória)

✓ CLI com comandos save/query/status/start/stop/doctor/inject/identity/setup-password/unlock/verify-identity/cold-scan/push/daemon — `src/cli/index.ts` · `program`
✓ Framework de cold scan que roda extratores sobre arquivos locais (git-config, package.json, docker-compose, configs do Claude Code e Cursor) com timeout e lista de fontes registradas — `src/cold-scan/index.ts` · `coldScan`
✓ Registro dinâmico de fontes de scan com prioridade e pular caminhos sensíveis — `src/cold-scan/index.ts` · `registerSource`
✓ Daemon só implementado para macOS, retornando null em outras plataformas — `src/daemon/index.ts` · `getDaemonManager`
✓ Hierarquia de erros estruturados com códigos tipados (DB_ERROR, CRYPTO_ERROR etc.) e wrapper de erro desconhecido — `src/errors/index.ts` · `CorivoError`
✓ Motor de regras que extrai padrões de decisão de conteúdo em linguagem natural via regex — `src/engine/rules/index.ts` · `RuleEngine`
✓ Push inicial que gera um perfil do usuário a partir dos blocos coletados (primeira impressão pós-instalação) — `src/first-push/index.ts` · `generateFirstPush`
✓ Plugin do Claude Code que expõe API de salvar/consultar memória — `corivo-plugin/src/index.ts` · `CorivoAPI`

### xotypeco/big_shoulders — descartar

- Código: 449 arquivos, 3 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é uma família de fontes (Inline, Stencil) com arquivos otf/ttf/woff2 e fontes variáveis, não código de ferramenta — `Big-Shoulders-Inline/fonts/variable/BigShouldersInline[opsz,wght].ttf` · `BigShouldersInline`
✓ Scripts de build usam gftools e fonttools para instanciar fontes variáveis por opsz — `Big-Shoulders-Inline/sources/build-B-Inline.sh` · `gftools`
✓ Script apaga TTFs estáticos gerados, mantendo só fontes variáveis — `Big-Shoulders-Stencil/sources/build-B-Stencil.sh` · `fonttools`
✓ Único código são 3 shell scripts de build de fontes (sh, 3 arquivos) — `Big-Shoulders/sources/build-B.sh` · `varLib.instancer`
✗ CI do repositório valida as fontes, não ferramentas de software — `.github/workflows/BigShoulders-VF-CI.yml` · `BigShoulders-VF-CI`

### yangsjt/claude-channel-wecom — descartar

- Código: 30 arquivos, 70 KB; linguagens: ts 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 15.8 (aprovação fora do cockpit via canais), 27.1-27.2 (servidor MCP/stdio), F15/F37.19 (aprovação pelo chat); não há canal WeCom no plano e o código não preenche lacuna mecânica

✓ Servidor MCP em TypeScript com ferramentas reply, download_attachment e manage_access sobre transporte stdio — `server.ts` · `mcp.setRequestHandler(ListToolsRequestSchema`
✓ Controle de acesso por código de pareamento com expiração de 15 minutos e allowlist persistido em JSON — `lib/access.ts` · `generatePairingCode`
✓ Encaminha pedidos de permissão do Claude via notificação MCP notifications/claude/channel/permission com decisão allow/deny e TTL — `server.ts` · `resolvePermissionReply`
✓ Cliente da API WeCom com cache de AccessToken e proteção contra refresh concorrente — `lib/agent-api.ts` · `getAccessToken`
✓ Descriptografia AES-256-CBC e verificação de assinatura SHA1 dos callbacks do WeCom com validação de corpId — `lib/crypto.ts` · `WecomCrypto`
✓ Parser XML de callbacks do app self-built com deduplicação de mensagens por msgId — `lib/agent-handler.ts` · `handleAgentMessage`
✓ Handler JSON de AI Bot com respostas em stream criptografado (buildStreamResponse) e deduplicação — `lib/aibot-handler.ts` · `handleAiBotMessage`
✓ Testes unitários reais de crypto, handlers, permissões e utils — `tests/crypto.test.ts` · `crypto.test.ts`

### yaniv-ctrl/origami-ms-plugin — descartar

- Código: 21 arquivos, 13 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Node que expõe endpoints da API do Origami.ms como ferramentas, usando @modelcontextprotocol/sdk com transporte stdio — `servers/origami-server.js` · `McpServer`
✓ Autenticação envia usuário e api_secret no corpo de cada POST via fetch — `servers/origami-server.js` · `post`
✓ Envio de arquivos via multipart com Blob para campo de arquivo de registro — `servers/origami-server.js` · `postMultipart`
✓ Ferramentas CRUD sobre entidades: listar, criar, consultar com filtros, atualizar, remover — `servers/origami-server.js` · `origami_query_instances`
✓ Ferramenta de upload de arquivo em base64 para campo de registro — `servers/origami-server.js` · `origami_upload_file`
✓ Ferramentas de arquivo morto (soft-delete) e consulta de entidade protegida — `servers/origami-server.js` · `origami_archive`
✓ Ferramentas de emissão e consulta de documentos fiscais (notas, recibos, estornos) — `servers/origami-server.js` · `origami_create_invoice`
✗ Resto do repositório é só documentação de skills em Markdown e manifestos de plugin, sem mais código — `skills/origami-builder/SKILL.md` · `SKILL.md`

### yolo-labz/claude-mac-chrome — descartar

- Código: 151 arquivos, 117 KB; linguagens: sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de automação do Chrome que lê o catálogo de perfis do arquivo Local State e produz fingerprint de janelas via AppleScript — `skills/chrome-multi-profile/chrome-lib.sh` · `chrome_fingerprint`
✓ Catálogo de perfis extraído do profile.info_cache do Chrome via jq — `skills/chrome-multi-profile/chrome-lib.sh` · `chrome_profiles_catalog`
✓ Despejo bruto de janelas e abas via osascript com IDs estáveis de janela/aba — `skills/chrome-multi-profile/chrome-lib.sh` · `chrome_windows_raw`
✓ Registro de identidade persistente de janela usando given name com prefixo cmc: — `skills/chrome-multi-profile/chrome-lib.sh` · `chrome_register_window`
✓ Suite de lint que verifica presença de helpers de segurança e proíbe eval e form.submit — `scripts/lint.sh` · `_chrome_prompt_injection_scan`
✓ Builder de tarball determinístico para release reproduzível com cosign/SLSA — `scripts/build-release.sh` · `build-release`
✗ Testes bats de bloqueio de URL, allowlist de domínio e rotação de log de auditoria — `tests/bats/01-url-blocklist.bats` · `01-url-blocklist`
✗ Verificação de vendor que recompila o bundle happy-dom e compara bytes para detectar drift de supply-chain — `scripts/verify-vendor.sh` · `verify-vendor`

### yshaish1/stitch-to-nextjs — descartar

- Código: 17 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que baixa um arquivo de skill via curl do GitHub e o salva em ~/.claude/commands, sem qualquer lógica de build ou código de aplicação — `install.sh` · `SKILL_URL`
✓ Script usa jq para mesclar configuração de marketplace no settings.json do Claude Code, específico desse ecossistema — `install.sh` · `extraKnownMarketplaces`
✓ Instalador verifica a autenticação de um servidor MCP externo de terceiros via npx, não implementa servidor MCP próprio — `install.sh` · `stitch-mcp`
✓ Repositório configura plugin do Claude Code via arquivo de manifesto, não um mecanismo de agentes — `.claude-plugin/plugin.json` · `stitch-to-nextjs`
✓ Total do projeto: 17 arquivos, 2 KB, apenas shell script com bytes de código — `install.sh` · `CLAUDE_DIR`
✗ Árvore inteira contém só Markdown (SKILL.md, exemplos, referências) e metadados de plugin; nenhuma linguagem compilada — `skills/stitch-to-nextjs/SKILL.md` · `SKILL_URL`
✗ Referências de design (tokens de design, mapeamento de fontes) são documentos de prompt, não código executável — `skills/stitch-to-nextjs/references/design-tokens.md` · `stitch-to-nextjs`

### zaxliu/turn-navigator — descartar

- Código: 20 arquivos, 11 KB; linguagens: sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Navega entre turnos de sessão via tmux capturando o painel e pulando para linhas de prompt — `scripts/lib/tmux-nav.sh` · `turn_nav_jump_to_line`
✓ Detecta limites de sessão do Claude Code e do OpenAI Codex por padrões no texto capturado — `scripts/lib/parse-turns.sh` · `turn_nav_session_boundary_line`
✓ Extrai turnos completados filtrando linhas de prompt (❯\|›) e descartando o turno em andamento — `scripts/lib/parse-turns.sh` · `turn_nav_completed_turn_records`
✓ Persiste estado por sessão/pane em arquivos sob /tmp/turn-nav — `scripts/lib/state.sh` · `turn_nav_write_state`
✓ Cria painel lateral no tmux que redesenha uma lista de turnos a cada mudança (cksum) — `scripts/lib/tmux-nav.sh` · `turn_nav_split_list_pane`
✓ Ponto de entrada CLI que delega navegação usando o pane atual do tmux — `scripts/navigate-turn.sh` · `turn-nav`
✓ Testes de integração com um tmux falso — `tests/turn_nav_test.sh` · `fake_tmux`
✗ Empacotado como plugin Claude (marketplace), 100% shell, sem Rust — `.claude-plugin/plugin.json` · `plugin.json`
