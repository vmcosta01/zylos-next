# Catálogo — lote 065

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 47 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [mgiovani/claude-whatsapp-channel](https://github.com/mgiovani/claude-whatsapp-channel) | garimpar | Código TypeScript real e bem testado de canal WhatsApp (via Baileys) sobre MCP, com gate de acesso, pareamento por código e retransmissão de aprovações por chat — mecanismos concretos que o plano cobre só parcialmente para Telegram. |
| 2 | [moksa1123/claude-channel-line](https://github.com/moksa1123/claude-channel-line) | garimpar | Canal LINE funcional para Claude Code (MCP + webhook + aprovação remota via celular) com mecanismo de pareamento e allowlist que pode inspirar os canais/aprovação do zylos, apesar de ser TypeScript pequeno e cobrir ideia já prevista no plano. |
| 3 | [morcoss/clean-architecture-plugin](https://github.com/morcoss/clean-architecture-plugin) | garimpar | Servidor MCP real e enxuto em JS puro com varredura de regra de dependência por camada, métricas de acoplamento (fan-in/fan-out/instabilidade) e detecção de ciclos — mecanismos simples, mas reaproveitáveis como linter no laço do agente e como skill de revisão arquitetural. |
| 4 | [michaelslain/touchdesigner-cli](https://github.com/michaelslain/touchdesigner-cli) | descartar | CLI em TypeScript/Bun específica para controlar o TouchDesigner via TCP local; nada do mecanismo é novo ou reaproveitável pelo plano do zylos, que já cobre CLI, execução de código e MCP. |
| 5 | [michaelslain/touchdesigner-mcp](https://github.com/michaelslain/touchdesigner-mcp) | descartar | MCP para TouchDesigner específico de macOS, que delega tudo a uma CLI externa injetada via osascript; nada reaproveitável ao zylos. |
| 6 | [microsoft/playwright](https://github.com/microsoft/playwright) | descartar | Projeto TS de automação/testes de navegador, não Rust; nada no código é reaproveitável como módulo do zylos e o trecho central disponível é só barrel de exports e bootstrap de CLI. |
| 7 | [mikaelfangel/claude-elixir-ls-lsp](https://github.com/mikaelfangel/claude-elixir-ls-lsp) | descartar | Não há código: apenas plugin.json, .lsp.json, LICENSE e README, sem nenhum byte de código em nenhuma linguagem. |
| 8 | [mindedsecurity/semgrep-rules-android-security](https://github.com/mindedsecurity/semgrep-rules-android-security) | descartar | É um banco de regras Semgrep para Android (MSTG) com fixtures Java/XML e um script de renomeação; nada de Rust/agentes/IA, sem mecanismo reaproveitável ao zylos. |
| 9 | [mintlify/mintlify-claude-plugin](https://github.com/mintlify/mintlify-claude-plugin) | descartar | Não há código real: só Markdown de skills e JSON de manifesto, sem nenhuma linha de código executável. |
| 10 | [mividtim/claude-code-el-coderabbit](https://github.com/mividtim/claude-code-el-coderabbit) | descartar | Python/Bash pequenos que só monitoram o bot CodeRabbit via gh CLI; nada reaproveitável além do que o plano já cobre |
| 11 | [mividtim/claude-code-el-sendgrid](https://github.com/mividtim/claude-code-el-sendgrid) | descartar | Python/shell mínimos de ~4 KB: um listener HTTP de webhook SendGrid de uso único, sem mecanismo reutilizável para um projeto Rust como o zylos |
| 12 | [mividtim/claude-code-el-slack](https://github.com/mividtim/claude-code-el-slack) | descartar | Plugin Python de ingestão de Slack para o Claude Code; código real, mas domínio (canal Slack via sidecar Python) não é Rust nem mecanismo ausente no plano do zylos. |
| 13 | [mktoronto/python-clean-architecture](https://github.com/mktoronto/python-clean-architecture) | descartar | Pack de skills/docs para arquitetura Python (Claude Code marketplace) com exemplos FastAPI didáticos; nada reaproveitável em Rust para o zylos. |
| 14 | [mo-inkhan/rubber-duck](https://github.com/mo-inkhan/rubber-duck) | descartar | Plugin de prompts/skills em Markdown para Claude Code com um hook JS de estatística de sessão; sem código Rust, sem mecanismo reaproveitável ao zylos. |
| 15 | [mohitgoel188/standup-logger](https://github.com/mohitgoel188/standup-logger) | descartar | Projeto minúsculo (9 arquivos, ~1 KB) com um único script shell real de hook SessionEnd para registrar standups do Claude Code, sem licença e sem mecanismo reaproveitável para o zylos. |
| 16 | [mohitkale/docker-kubernetes](https://github.com/mohitkale/docker-kubernetes) | descartar | É um plugin Claude Code em JavaScript/Markdown para diagnóstico de Docker/Kubernetes, sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 17 | [mohitkale/shopify-devkit](https://github.com/mohitkale/shopify-devkit) | descartar | Plugin Claude Code específico de Shopify: só docs/skills em Markdown e dois hooks JS triviais, nada reaproveitável para o zylos. |
| 18 | [mohitkale/wordpress-devkit](https://github.com/mohitkale/wordpress-devkit) | descartar | Plugin do Claude Code para WordPress: quase tudo é Markdown (skills/comandos/agentes) e só há ~5 KB de JS/sh de hooks contextuais, sem mecanismo reaproveitável para o zylos. |
| 19 | [montgomerybohde/pylipidparse](https://github.com/montgomerybohde/pylipidparse) | descartar | Biblioteca Python de química de lipídios (conversão notação→SMILES/InChI) com domínio e linguagem alheios ao zylos; nada reaproveitável que o plano não cubra melhor. |
| 20 | [moremas/build-with-claude](https://github.com/moremas/build-with-claude) | descartar | Firmware MicroPython para hardware M5Stack Cardputer ( BLE, LCD, NVS ), sem qualquer relação com agentes de IA, gateway de modelos ou harness em Rust do zylos |
| 21 | [mslugga35/claude-plugin-cf-crawl](https://github.com/mslugga35/claude-plugin-cf-crawl) | descartar | CLI Node.js fina que só empacota a API de crawl do Cloudflare Browser Rendering; mecânica trivial de HTTP/polling que o plano já cobre com o rastreador próprio. |
| 22 | [mukiwu/hyday-channel](https://github.com/mukiwu/hyday-channel) | descartar | Pequeno servidor TypeScript que ponteia eventos de um app de notas para o Claude Code via MCP/experimental channel — mecanismo específico de terceiro, sem relação com as necessidades do zylos |
| 23 | [mulhamna/jira-commands](https://github.com/mulhamna/jira-commands) | descartar | CLI/MCP/TUI completo para Jira, mas é uma integração específica de ferramenta externa, sem mecanismo genérico que o plano não cubra |
| 24 | [musheer360/swiftslate](https://github.com/musheer360/swiftslate) | descartar | App Android em Kotlin (Compose) de transformação de texto via serviço de acessibilidade com clientes Gemini/OpenAI-compatível; sem relação com o stack Rust do zylos e mecanismos já cobertos pelo plano. |
| 25 | [mutale/session-normalizer](https://github.com/mutale/session-normalizer) | descartar | Não há código real: 0 bytes de código, apenas arquivos Markdown de comandos/skills e scripts de hook sem trechos; nada reaproveitável para o zylos. |
| 26 | [myshell-ai/openvoice](https://github.com/myshell-ai/openvoice) | descartar | TTS/clonagem de voz em Python/PyTorch, sem relação com agentes de IA, gateway de modelos, CLI, cockpit ou qualquer área do plano do zylos. |
| 27 | [n-filatov/ws](https://github.com/n-filatov/ws) | descartar | CLI Go pequena para gerenciar listas de arquivos por branch (working sets) com TUI; sem licença, não é Rust e não traz mecanismo que o plano do zylos não cubra. |
| 28 | [naga-k/chub-claude-plugin](https://github.com/naga-k/chub-claude-plugin) | descartar | Não há código real: apenas manifests de plugin Claude, hooks.json e um SKILL.md em markdown; bytes de código: nenhum. |
| 29 | [nakzyu/sprite-gen](https://github.com/nakzyu/sprite-gen) | descartar | Conjunto de scripts Python/Bash de domínio específico (geração de sprites de pixel art com a API de imagens do Gemini) sem qualquer mecanismo de agente, gateway, ferramenta ou infraestrutura reaproveitável ao zylos. |
| 30 | [namht1st/prepkit-product](https://github.com/namht1st/prepkit-product) | descartar | Repositório só de documentação Markdown para o Claude Code (skills/prompts de gestão de produto), sem nenhuma linha de código executável; não há mecanismo reaproveitável para um projeto Rust de agentes. |
| 31 | [nancy-chauhan/preflight](https://github.com/nancy-chauhan/preflight) | descartar | Repositório sem nenhum código real: só documentação/markdown de um skill do Claude (SKILL.md e exemplos), nada executável em Rust nem mecanismo reaproveitável. |
| 32 | [narrateai-app/demomaker-plugin](https://github.com/narrateai-app/demomaker-plugin) | descartar | Não há código real: apenas arquivos de configuração, documentação e skills em Markdown, sem nenhuma linha de código executável. |
| 33 | [necromunger/qkconvert-plugin](https://github.com/necromunger/qkconvert-plugin) | descartar | Sem código real: só Markdown, JSON de configuração e metadados de plugin Claude (13 arquivos, 0 bytes de código), nada reaproveitável para o zylos. |
| 34 | [nentrapper-g-rod/claude-quick-question](https://github.com/nentrapper-g-rod/claude-quick-question) | descartar | Sem nenhum código real: 4 arquivos, zero bytes de código, só um plugin markdown de comando para o Claude Code. |
| 35 | [neo23x0/signature-base](https://github.com/neo23x0/signature-base) | descartar | Base de assinaturas YARA/IOC com dois scripts utilitários em Python/Bash; nada reaproveitável para o núcleo Rust do zylos. |
| 36 | [newbieappbuilder/cpa-practice-toolkit](https://github.com/newbieappbuilder/cpa-practice-toolkit) | descartar | Pacote de prompts/skills em Markdown para contabilidade (CPA), sem mecanismo de código reaproveitável; o único JS é um script de renderização de imagem de marketing. |
| 37 | [newrelic/claude-code-plugin](https://github.com/newrelic/claude-code-plugin) | descartar | Não há código real: só Markdown de skills e JSON de configuração/prompts para o ecossistema Claude/New Relic, sem licença e sem mecanismo reaproveitável em Rust. |
| 38 | [noahirzinger/backpack-ontology-plugin](https://github.com/noahirzinger/backpack-ontology-plugin) | descartar | Não há código algum: é só um pacote de skills em Markdown para Claude (plugin de marketplace), sem licença e sem mecanismo reaproveitável. |
| 39 | [noemuch/bridge](https://github.com/noemuch/bridge) | descartar | CLI TypeScript para sistema de design via Figma (compilador de scene graph, linter Spectral de cspecs, sincronização de registries) — domínio totalmente alheio ao zylos e nada reaproveitável. |
| 40 | [noibu/ai-plugin](https://github.com/noibu/ai-plugin) | descartar | Plugin Claude Desktop com skills em Markdown e scripts JS/Python específicos do produto Noibu (e-commerce); nada reaproveitável para o zylos. |
| 41 | [norman-finance/norman-mcp-server](https://github.com/norman-finance/norman-mcp-server) | descartar | Sem nenhum código real: são 66 arquivos de documentação, skills em Markdown e metadados de plugin para um MCP server externo de contabilidade, nada reaproveitável para o zylos. |
| 42 | [norsninja/handoffkit-plugin](https://github.com/norsninja/handoffkit-plugin) | descartar | Não há código real: só 4 arquivos de manifesto/docs (marketplace.json, plugin.json, SKILL.md, README), zero bytes de código e sem licença. |
| 43 | [npm/wrappy](https://github.com/npm/wrappy) | descartar | Utilitário JS de ~800 bytes que só copia propriedades para um wrapper de callback; nada aproveitável para um projeto Rust de agentes. |
| 44 | [nsyamala1/claude-dev-standards](https://github.com/nsyamala1/claude-dev-standards) | descartar | Repositório sem nenhum código: apenas LICENSE, README.md e SKILL.md, com zero bytes de código em qualquer linguagem. |
| 45 | [ntgussoni/app-store-play-store-screenshots-skill](https://github.com/ntgussoni/app-store-play-store-screenshots-skill) | descartar | Skill pontual de Python/shell para compor imagens de screenshots de App Store/Play Store (Pillow + simuladores iOS/Android), sem relação com agentes de IA, gateway, sandbox, RAG ou qualquer tema do zylos. |
| 46 | [nushell/nu-ansi-term](https://github.com/nushell/nu-ansi-term) | descartar | Biblioteca madura de cores/estilos ANSI para terminal, sem relação com agentes de IA; o plano já não tem lacuna que isso cubra e é dependência trivial, não algo a garimpar. |
| 47 | [obra/superpowers-developing-for-claude-code](https://github.com/obra/superpowers-developing-for-claude-code) | descartar | Repositório essencialmente de documentação/skills em Markdown para desenvolvimento de plugins do Claude Code, com um único script JS utilitário de sincronização de docs — não há mecanismo executável reaproveitável para o zylos. |
| 48 | [octopusreview/claude-plugin](https://github.com/octopusreview/claude-plugin) | descartar | Não há nenhum código real: apenas arquivos Markdown (prompts/skills) e JSON de manifesto, sem nenhuma linha de código executável. |
| 49 | [off-world-live/obs-spout2-plugin](https://github.com/off-world-live/obs-spout2-plugin) | descartar | Plugin C++ de captura/compartilhamento de vídeo Spout2 para OBS Studio no Windows — código real e competente, mas sem qualquer relação com agentes de IA, gateway, sandbox, MCP, RAG ou coordenação de agentes do zylos. |
| 50 | [offchainlabs/nitro](https://github.com/offchainlabs/nitro) | descartar | Nitro é a cadeia de nós do Arbitrum (Go/Rust, BUSL), infraestrutura de blockchain sem relação com agentes de IA, gateway de modelos ou qualquer fase do plano do zylos. |

## Detalhe por repositório

### mgiovani/claude-whatsapp-channel — garimpar

- Código: 45 arquivos, 49 KB; linguagens: ts 19 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de gate de acesso (pareamento por código expirável, allowlist, grupos com menção) e a retransmissão de aprovações pelo canal (veredito por emoji/código) são diretamente reaproveitáveis no zylos-channels/canais_api (15.8), que hoje menciona só Telegram. O padrão de canal MCP com detecção de capacidades e fatiamento/conversão de formato também serve às fases de canais e MCP.
- Já no plano: 15.8 (aprovação fora do cockpit via canais) cobre parte; o gate de acesso/pareamento por canal e o modo canal MCP não aparecem no índice (novo: candidato F39)

✓ Servidor MCP via stdio que registra ferramentas e detecta 'modo canal' pelas capacidades experimentais do cliente na fase de inicialização — `server.ts` · `registerTools`
✓ Controle de acesso com políticas de DM (pairing/allowlist/disabled), códigos de pareamento expiráveis e regras por grupo com exigência de menção — `src/access.ts` · `gate`
✓ Conexão WhatsApp via Baileys com reconexão exponencial, cache LID→telefone e lock de instância única — `src/connection.ts` · `connectWhatsApp`
✓ Pipeline de mensagens recebidas com download de mídia, transcrição de áudio (Groq/OpenAI whisper) e detecção de menção — `src/inbound.ts` · `handleInbound`
✓ Retransmissão de permissões: vereditos por emoji ou texto 'yes/no <código>' viram notificação MCP de permissão — `src/constants.ts` · `PERMISSION_REPLY_RE`
✓ Gravação atômica de estado (tmp + rename) com permissões 0600 e quarentena de access.json corrompido — `src/access.ts` · `saveAccess`
✓ Conversão de Markdown para formatação nativa do WhatsApp e fatiamento de mensagens longas — `src/format.ts` · `toWhatsAppFormat`
✓ Defesa explícita contra injeção de prompt: instruções recusam aprovar pareamento solicitado por mensagem do canal — `server.ts` · `instructions`

### moksa1123/claude-channel-line — garimpar

- Código: 19 arquivos, 38 KB; linguagens: ts 3 arq., sh 2 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência concreta para o F15.8 (aprovação fora do cockpit via canal de mensagens: cartão com Allow/Allow Always/Deny, expiração e pattern de liberação permanente) e para o pareamento/allowlist de dispositivos em canais (zylos-channels, 35.5). O fluxo webhook→fila→leitura também ilustra o 21.2 (webhook ligado ao executor).
- Já no plano: F15.8 (aprovação por canal), 15.6 (expiração), 15.5 (regras lembradas), 21.2 (webhook)

✓ Servidor MCP em TypeScript que expõe ferramentas reply/reply_image/reply_flex/reply_mixed para enviar mensagens LINE (reply token ou push) — `server.ts` · `linePush`
✓ Webhook HTTP em Bun que valida assinatura HMAC-SHA256 do LINE e grava mensagens de usuários permitidos como JSON na fila ~/.claude/channels/line/messages — `webhook-service.ts` · `verifySignature`
✓ Controle de acesso por pareamento com código expirável (10 min) e allowlist, com política pairing/allowlist/open — `server.ts` · `loadAccess`
✓ Hook PreToolUse que bloqueia comandos Bash não seguros e pede aprovação via cartão Flex no LINE, esperando por polling do arquivo de aprovação até 30 minutos — `approve-hook.ts` · `waitForApproval`
✓ Padrão 'Allow Always' que extrai os dois primeiros tokens do comando e persiste em allow-always.json para liberação futura automática — `approve-hook.ts` · `isAllowedAlways`
✓ Serviço webhook com instalação autostart em systemd (Linux), launchd (macOS) e pasta Startup com VBScript (Windows) — `autostart/linux/install.sh` · `SERVICE_FILE`
✓ Tratamento de encerramento gracioso com watchdog de 2 s e detecção de stdin fechado (bug do StdioServerTransport) para não virar processo zumbi — `server.ts` · `shutdown`
✓ Instância única garantida por arquivo PID: mata processo antigo via SIGTERM antes de iniciar — `server.ts` · `killOldInstance`

### morcoss/clean-architecture-plugin — garimpar

- Código: 24 arquivos, 22 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (risco para reuso direto))
- Serve ao zylos: A ideia do hook de checagem automática após cada edição de arquivo se encaixa no item 37.3 (ganchos do laço do agente) e a varredura de violações de camada/ciclos pode virar skill ou ferramenta de revisão arquitetural (37.17). As métricas de instabilidade são um diferencial barato para o rastro de qualidade. O código em si é JS e a lógica é regex simples — valer reimplementar em Rust, não portar.
- Já no plano: parcialmente: 37.3 (ganchos antes/depois de ferramenta), 37.17 (revisão de código) e 37.18 (inteligência via LSP); a checagem de regra de dependência por camada e as métricas de acoplamento não são cobertas

✓ Servidor MCP completo sobre JSON-RPC em stdio, sem dependências externas, com cinco ferramentas (ca_scan, ca_metrics, ca_scaffold, ca_layer_of, ca_cycles) — `src/server.js` · `handleMessage`
✓ Verifica a regra de dependência da Clean Architecture por camada (entities/usecases/adapters/frameworks/main) e reporta violações com severidade CRITICAL/HIGH/MEDIUM e pontuação de saúde — `src/server.js` · `toolScan`
✓ Calcula métricas de estabilidade: fan-in, fan-out, instabilidade, abstração e distância da sequência principal, marcando Zone of Pain e Zone of Uselessness — `src/server.js` · `toolMetrics`
✓ Detecta dependências cíclicas entre componentes (princípio ADP) no grafo de dependências do projeto — `src/server.js` · `LAYER_PATTERNS`
✓ Gera scaffold de Clean Architecture para seis linguagens (typescript, javascript, python, java, go, csharp) com pastas entities/usecases/ports/adapters/frameworks — `src/server.js` · `toolScaffold`
✓ Hook PostToolUse do Claude Code que analisa o arquivo recém-editado e avisa violações da regra de dependência no stderr sem bloquear o agente — `src/hooks/dependency-check.js` · `extractImports`
✓ Segurança de caminho confinada ao diretório de trabalho e não segue links simbólicos na varredura — `src/server.js` · `safePath`

### michaelslain/touchdesigner-cli — descartar

- Código: 18 arquivos, 17 KB; linguagens: ts 9 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos setup, info, project, node, param e exec que despacham para módulos próprios — `src/index.ts` · `commandArgs`
✓ Cliente TCP JSON por linha (requisição com id UUID, ação e params) contra porta 9005 com timeout de 5 s — `src/client/tcp-client.ts` · `createRequest`
✓ Ferramenta de execução remota de Python dentro do TouchDesigner via ação exec — `src/commands/exec.ts` · `exec`
✓ Comandos de grafo do TouchDesigner: listar, criar, apagar, conectar e desconectar nós — `src/commands/node.ts` · `nodeCreate`
✓ Leitura e escrita tipada de parâmetros de nós, com conversão numérica e booleana — `src/commands/param.ts` · `paramSet`
✓ Instalação que injeta um servidor Python no template .toe via toeexpand/toecollapse e cabeçalho binário próprio — `src/commands/setup.ts` · `buildTextFileContent`
✓ Tipos do protocolo cliente-servidor (Request/Response/Action) — `src/protocol/types.ts` · `Request`
✗ Servidor Python que roda dentro do TouchDesigner executando as ações recebidas — `server/td-server.py` · `td-server.py`

### michaelslain/touchdesigner-mcp — descartar

- Código: 569 arquivos, 37 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP mínimo em Bun que registra ferramentas e usa transporte stdio — `src/index.ts` · `McpServer`
✓ Todas as ferramentas executam comandos de uma CLI externa 'td' via execFile — `src/cli.ts` · `runCli`
✓ Resolve/instala a CLI baixando de github:michaelslain/touchdesigner-cli com bun install — `src/cli.ts` · `ensureCli`
✓ Injeta script Python no TouchDesigner em execução via osascript/AppleScript simulando teclado no textport — `src/cli.ts` · `injectServer`
✓ Ferramentas registram operações do TouchDesigner (abrir, salvar, criar nó, importar .tox) com esquemas zod — `src/tools.ts` · `registerTools`
✓ Repete chamada com backoff quando a conexão com o TouchDesigner falha, tentando setup automático — `src/tools.ts` · `withAutoSetup`
✗ Maior parte dos 569 arquivos é documentação de operadores do TouchDesigner (CHOP/DAT/COMP/MAT), não código — `docs/CHOP/Beat_CHOP.md` · `docs`

### microsoft/playwright — descartar

- Código: 3162 arquivos, 6 KB; linguagens: ts 606 arq., tsx 109 arq., js 75 arq., sh 34 arq., mjs 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada como código: é automação de navegador em TypeScript, não mecanismo de agente em Rust. No máximo serve de referência conceitual para a ferramenta de navegador (34.24) e como ferramenta de teste E2E do cockpit (23.4 já prevê Playwright).
- Já no plano: 34.24 (página como árvore de acessibilidade) e 23.4 (testes de navegador do cockpit já usam Playwright)

✓ Barrel isomórfico que reexporta renderização de snapshots ARIA e utilidades de protocolo, parsers de seletor/CSS e modelo de trace — `packages/isomorphic/index.ts` · `ariaSnapshotRenderer`
✓ Contém carga de trace com servidor de snapshots e modelo de trace reexportados pelo pacote isomórfico — `packages/isomorphic/index.ts` · `snapshotServer`
✓ Inclui runner de timeout e semáforo como utilidades internas compartilhadas entre node e navegador — `packages/isomorphic/index.ts` · `timeoutRunner`
✓ Expõe parser de seletores e parser de locators como módulos internos do pacote — `packages/isomorphic/index.ts` · `selectorParser`
✓ CLI do pacote chromium só faz bootstrap: carrega o bundle do núcleo, decora o programa de comandos e chama parse — `packages/playwright-chromium/cli.js` · `decorateProgram`
✓ A CLI depende de código empacotado dentro de playwright-core (lib/bootstrap e coreBundle), não de lógica visível no arquivo — `packages/playwright-chromium/cli.js` · `libCli`
✗ Os pacotes de navegador (chromium/firefox/webkit) são arquivos de entrada quase vazios, só licença — `packages/playwright-browser-chromium/index.js` · `playwright-core`

### mikaelfangel/claude-elixir-ls-lsp — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o item 37.18 já cobre LSP próprio via intelligence de código)

✗ Repositório com apenas 4 arquivos, sem nenhum byte de código em nenhuma linguagem detectada — `README.md` · `README`
✗ Manifesto de plugin do Claude (configuração JSON, não código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de configuração LSP (JSON de dados, não implementação) — `.lsp.json` · `.lsp.json`
✗ Apenas licença MIT, sem fonte executável — `LICENSE` · `LICENSE`
✗ Trechos de código central inexistentes: a seção de trechos indica 'nenhum arquivo de código encontrado' — `README.md` · `README`

### mindedsecurity/semgrep-rules-android-security — descartar

- Código: 121 arquivos, 14 KB; linguagens: java 37 arq., py 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Fixtures Java com anotações de teste Semgrep marcando código vulnerável e correto — `rules/auth/mstg-auth-8.java` · `test_vulnBiometricPrompt`
✓ Regra que detecta biometria sem CryptoObject (onAuthenticationSucceeded sem uso de result.getCryptoObject) — `rules/auth/mstg-auth-8.java` · `onAuthenticationSucceeded`
✓ Regra que detecta leaks de BroadcastReceiver registrados sem unregister no onStop — `rules/code/mstg-code-8_1.java` · `registerBroadCastReceiver`
✓ Regra que detecta referências estáticas a TextView/Activity (vazamento de contexto) — `rules/code/mstg-code-8_2.java` · `StaticReferenceLeakActivity`
✓ Script utilitário Python que renomeia arquivos e substitui IDs MSTG pontuados por versão com underscore — `rules/rename.py` · `replace_dotted_ids_in_file`
✓ Regra de detecção de StrictMode com penaltyLog em código de produção — `rules/code/mstg-code-4.java` · `onCreate`
✗ Regras Semgrep organizadas por categoria MSTG (arquitetura, autenticação, cripto, rede, plataforma, armazenamento) como pares YAML + arquivos de teste — `rules/crypto/mstg-crypto-1.yaml` · `mstg-crypto-1.yaml`

### mintlify/mintlify-claude-plugin — descartar

- Código: 28 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um pacote de skills em Markdown para escrever documentação Mintlify dentro do Claude Code, sem código reaproveitável. No máximo serviria de exemplo de formato de skill se o item 37.12 precisasse de referência, mas isso já está coberto pelo plano.
- Já no plano: 37.12 (skills completas) já cobre o formato; nada deste repo é necessário

✗ Arquivo de manifesto de plugin do Claude, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto de marketplace, só metadados de publicação — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Skill documental de referência ao Mintlify (docs, sem código) — `skills/mintlify/SKILL.md` · `SKILL.md`
✗ Referência textual da CLI do Mintlify, não implementação — `skills/mintlify/reference/cli.md` · `cli.md`
✗ Referência de componentes para escrever docs, não biblioteca — `skills/mintlify/reference/components.md` · `components.md`
✗ Configuração de servidor MCP declarada, sem implementação — `.mcp.json` · `.mcp.json`
✗ Contexto de agente em JSON estático para geração de docs — `.mintlify-agent-context.json` · `.mintlify-agent-context.json`

### mividtim/claude-code-el-coderabbit — descartar

- Código: 7 arquivos, 35 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.1 (zylos cuida dos próprios PRs), 37.17 (revisão de código sob pedido) e 34.5 (investigador de CI vermelho com modo GitHub) já cobrem o espaço; o mecanismo de eventos de PR externos é caso específico de F37

✓ Plugin sidecar que faz polling da API do GitHub via CLI `gh` (subprocess) para acompanhar revisões do bot CodeRabbit em PRs — `sidecar/plugin.py` · `_gh_api`
✓ Conta threads de revisão não resolvidas via GraphQL e mapeia IDs de comentário para node IDs de thread — `sidecar/plugin.py` · `_get_thread_info`
✓ Detecta conclusão do check-run do CodeRabbit e emite evento review_complete apenas na transição para completed — `sidecar/plugin.py` · `_check_coderabbit_check_run`
✓ Resolve threads de revisão via mutação GraphQL resolveReviewThread exposta em endpoint HTTP interno — `sidecar/plugin.py` · `_resolve_thread`
✓ Sinal composto all_clear combinando CI verde + revisão APPROVED + zero threads não resolvidas + não-estaleza — `sidecar/plugin.py` · `_get_pr_composite_state`
✓ Fonte de eventos em Bash que faz polling e emite eventos de review/comment/thread_reply num protocolo textual ---EVENT--- com catch-up por timestamp — `sources.d/coderabbit.sh` · `get_effective_interval`
✓ Backoff adaptativo de polling após push (intervalo 2x nos primeiros 180s) e detecção de estaleza comparando data da revisão com o head commit — `sources.d/coderabbit.sh` · `get_head_sha_and_date`

### mividtim/claude-code-el-sendgrid — descartar

- Código: 6 arquivos, 4 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o zylos já cobre webhooks de entrada no SOAR (21.2) e gatilhos por evento (34.12), em Rust e com dedupe/auditoria reais; o dedupe aqui nem lê a marca d'água e o listener escuta em 0.0.0.0 sem autenticação
- Já no plano: 21.2 (webhook SOAR), 34.12 (gatilhos por evento), 35.1/35.2 (recibos e ações idempotentes cobrem o que o watermark tentaria)

✓ Listener HTTP que bloqueia até chegar um e-mail do SendGrid Inbound Parse e imprime JSON no stdout antes de encerrar com os._exit(0) — `sources.d/sendgrid-listener.py` · `HTTPServer`
✓ Parser multipart/form-data implementado via email.message_from_string sobre o Content-Type bruto — `sources.d/sendgrid-listener.py` · `parse_multipart`
✓ Handler BaseHTTPRequestHandler que responde 200 imediatamente e extrai campos from/to/subject/text/html — `sources.d/sendgrid-listener.py` · `Handler`
✓ Dedupe trivial por marca d'água: grava o último message_id/subject num arquivo em /tmp, sem leitura ou verificação real — `sources.d/sendgrid-listener.py` · `WATERMARK_FILE`
✓ Script shell que só encaminha para o Python, exigindo python3 e ngrok rodando separadamente — `sources.d/sendgrid.sh` · `SCRIPT_DIR`
✗ Metadados de plugin do marketplace do Claude Code, sem código adicional — `.claude-plugin/plugin.json` · `plugin.json`

### mividtim/claude-code-el-slack — descartar

- Código: 9 arquivos, 32 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o zylos já tem canais (Telegram etc.) e aprovação fora do cockpit (15.8); a lógica de webhook/dedup/watermark de Slack é trivial e não cobre lacuna do plano.
- Já no plano: F15 item 15.8 (canais/aprovação fora do cockpit) e canais no F20; nada específico de Slack

✓ Processa webhooks do Slack com verificação de assinatura HMAC-SHA256 v0 e janela de timestamp de 5 minutos — `sources.d/slack-processor.py` · `_verify_signature`
✓ Deduplica mensagens por client_msg_id com lista de até 50 IDs em arquivo — `sources.d/slack-processor.py` · `_check_and_add_seen_id`
✓ Usa marca d'água (watermark) por timestamp para não reprocessar eventos antigos — `sources.d/slack-processor.py` · `_advance_watermark`
✓ Filtra eventos do próprio bot, edições e exclusões de mensagem, e entrega JSONL limpo no stdout — `sources.d/slack-processor.py` · `_filter_event`
✓ Plugin registrado no sidecar faz polling de conversations.history e conversations.replies com marca d'água por thread e expiração após 24 h — `sidecar/plugin.py` · `poll_conversations`
✓ Responde ao handshake de verificação de URL do Slack e confirma com 200 dentro do prazo de 3 s antes de processar — `sources.d/slack-listener.py` · `do_POST`
✓ Insere eventos filtrados no banco do sidecar e notifica expectantes via interface register(sidecar) — `sidecar/plugin.py` · `handle_webhook`

### mktoronto/python-clean-architecture — descartar

- Código: 98 arquivos, 10 KB; linguagens: py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O código real é só uma API FastAPI de exemplo de livraria, com routers que chamam serviços — `testing/main.py` · `app`
✓ Camada de DB com SQLAlchemy e modelos BookModel/OrderModel — `testing/db/database.py` · `BookModel`
✓ Modelos Pydantic de entrada/saída — `testing/models/book.py` · `BookCreate`
✓ Serviço de pedidos que faz descontos, e-mail e 'refunds' — código didático com stubs vazios — `testing/services/order_service.py` · `OrderService`
✓ Router com acesso direto ao banco, violando a própria arquitetura que ensina — `testing/routers/orders.py` · `read_order`
✓ Corpo do repositório é documentação markdown de padrões e comandos, não código — `skills/clean-architecture/references/patterns/repository.md` · `repository`
✗ Empacotado como plugin do Claude Code (commands/*.md, marketplace.json), sem biblioteca — `.claude-plugin/marketplace.json` · `marketplace`

### mo-inkhan/rubber-duck — descartar

- Código: 19 arquivos, 12 KB; linguagens: js 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador copia arquivos de comandos, agente e skill para ~/.claude e registra um hook SessionEnd no settings.json — `install.sh` · `HOOK_CMD`
✓ CLI Node com subcomandos install/uninstall que copia e remove arquivos do plugin em ~/.claude — `bin/rubber-duck.js` · `uninstall`
✓ Hook de fim de sessão grava log JSON em ~/.rubber-duck/sessions e atualiza stats.json com streak de sessões sem usar /duck:reveal — `hooks/session-logger.js` · `run`
✓ Estatísticas rastreiam totalSessions, solvedWithoutPeeking, streak e lastSessionDate; caminho do projeto é substituído por hash SHA-256 de 8 caracteres — `hooks/session-logger.js` · `projectHash`
✓ Conteúdo funcional principal são skills e agente em Markdown (rubber duck debugging com modos design/reveal/sessions/status), não lógica programática — `agents/rubber-duck.md` · `rubber-duck`
✗ Empacotado como plugin de marketplace do Claude Code (.claude-plugin), não como crate ou binário Rust — `.claude-plugin/plugin.json` · `plugin`

### mohitgoel188/standup-logger — descartar

- Código: 9 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: a ideia de um gancho de fim de sessão que registra um resumo já está coberta pelos ganchos do laço do agente (37.3). A extração de ID de tarefa da branch git é trivial e não justifica assimilação.
- Já no plano: 37.3 (ganchos do laço do agente)

✓ Script de hook SessionEnd que verifica se o standup do dia já foi registrado pelo nome do projeto antes de agir — `hooks/standup-check.sh` · `STANDUP_FILE`
✓ Guarda os registros em um diretório fixo ~/.claude/standup, criado com mkdir -p se não existir — `hooks/standup-check.sh` · `STANDUP_DIR`
✓ Usa o nome do diretório atual como chave do projeto no arquivo de standup — `hooks/standup-check.sh` · `PROJECT_NAME`
✓ Extrai um ID de tarefa Jira da branch git atual com grep sobre o nome da branch — `hooks/standup-check.sh` · `JIRA_ID`
✓ Detecta se está dentro de um repositório git antes de tentar extrair a branch — `hooks/standup-check.sh` · `git rev-parse --is-inside-work-tree`
✓ Monta e anexa uma entrada de lembrete com data e hora quando a sessão terminou sem registro — `hooks/standup-check.sh` · `ENTRY`
✓ Evita duplicidade consultando o arquivo do dia com grep antes de append — `hooks/standup-check.sh` · `grep`
✓ Estrutura de plugin do Claude Code apenas como configuração (marketplace/plugin.json e comandos em Markdown), sem código executável além do hook — `hooks/standup-check.sh` · `TODAY`

### mohitkale/docker-kubernetes — descartar

- Código: 34 arquivos, 30 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Verifica ferramentas de container no host e dentro de distros WSL, com detecção de daemon e Docker Desktop Kubernetes — `bin/runtime-check.js` · `inspectWsl`
✓ Roda smoke test de build/inspect/remove de imagem, Compose config e Helm lint/template com alvo automático host ou WSL — `bin/smoke-test.js` · `pickTarget`
✓ Hook pós-ferramenta que injeta contexto quando comandos kubectl/docker/helm falham — `hooks/post-tool-use.js` · `notes`
✓ Hook de início de sessão que detecta Dockerfile, compose, manifests k8s e charts Helm no diretório — `hooks/session-start.js` · `findings`
✓ Suporte a fixtures JSON para rodar as verificações offline em testes — `bin/runtime-check.js` · `loadFixture`
✓ Detecção de ferramenta por caminho usando where.exe no Windows e command -v no Unix — `bin/runtime-check.js` · `existsOnHost`
✗ Skills são apenas documentos Markdown de revisão/depuração, sem código executável — `skills/k8s-debug/SKILL.md` · `SKILL`

### mohitkale/shopify-devkit — descartar

- Código: 28 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook pós-ferramenta que inspeciona comandos Bash de shopify/cargo e injeta notas de contexto via PostToolUse — `hooks/post-tool-use.js` · `PostToolUse`
✓ Hook de início de sessão que detecta projeto Shopify checando existência de arquivos como shopify.app.toml — `hooks/session-start.js` · `SessionStart`
✓ Script de teste que valida detecção de contexto contra fixtures — `tests/run.js` · `expected-context`
✗ Skills são apenas arquivos Markdown de instruções (admin-api, liquid, theme-audit etc.), sem código executável — `skills/admin-api-query/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude Code, sem biblioteca nem serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks em JavaScript puro lendo stdin e escrevendo JSON; projeto não é Rust e não tem gateway/daemon/agente — `hooks/hooks.json` · `hooks.json`

### mohitkale/wordpress-devkit — descartar

- Código: 39 arquivos, 5 KB; linguagens: js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 já cobre ganchos do laço do agente no zylos; o restante (skills de WordPress, empacotamento de plugin) não aparece no plano

✓ Hook PostToolUse em JavaScript lê JSON do stdin, filtra comandos Bash do wp-cli e injeta contexto de volta no agente via hookSpecificOutput (ex.: exige --dry-run em wp search-replace) — `hooks/post-tool-use.js` · `process`
✓ As notas do pós-hook cobrem wp search-replace, wp plugin activate/deactivate/update, wp core update e composer em projetos Bedrock/WordPress — `hooks/post-tool-use.js` · `notes`
✓ Hook SessionStart detecta raiz WordPress (wp-config.php, cabeçalho Plugin Name/Theme Name, dependências composer) e emite contexto sugerindo os comandos do plugin — `hooks/session-start.js` · `has`
✓ A detecção distingue diretórios (wp-content) de arquivos e lê composer.json para achar dependências wordpress/wp-cli/bedrock — `hooks/session-start.js` · `isDir`
✓ Script POSIX empacota o plugin em zip dentro de dist/, lendo a versão de .claude-plugin/plugin.json — `scripts/package-plugin.sh` · `printf`

### montgomerybohde/pylipidparse — descartar

- Código: 55 arquivos, 39 KB; linguagens: py 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o zylos já tem MCP servidor/cliente em F27A/37.16 e code mode em F30; o padrão de erros tipados do MCP não acrescenta mecanismo novo)

✓ Classe pública LipidConverter converte notação abreviada de lipídios em SMILES, InChI, InChIKey, MOL e SDF, com cache LRU manual e despacho por classe de lipídio — `src/pylipidparse/converter.py` · `LipidConverter`
✓ Servidor MCP real sobre stdio usando FastMCP expõe ferramentas de conversão, incluindo conversão em lote que não aborta em erro individual — `src/pylipidparse/mcp_server.py` · `batch_convert_lipids`
✓ Pacote de erros tipados que o servidor MCP traduz em respostas estruturadas com dica por tipo de erro — `src/pylipidparse/exceptions.py` · `InsufficientStructuralDetailError`
✓ Builder abstrato com métodos auxiliares para parsear SMILES e sanitizar/atribuir estereoquímica antes de retornar a molécula — `src/pylipidparse/builders/base.py` · `AbstractLipidBuilder`
✓ Builder de ácidos graxos extrai posições de dupla ligação e modificações (OH, oxo, Me) e falha com InsufficientStructuralDetailError quando não há posição informada — `src/pylipidparse/builders/fatty_acid.py` · `FattyAcidBuilder`
✓ Builder de glicerolipídios mapeia cadeias FA para posições sn-1/2/3 e monta SMILES a partir de scaffold com substituição de fragmentos — `src/pylipidparse/builders/glycerolipid.py` · `GlycerolipidBuilder`
✓ Módulo de compatibilidade isola mudanças de API do RDKit entre versões para MolToInchi/InchiToInchiKey — `src/pylipidparse/_compat.py` · `mol_to_inchikey`

### moremas/build-with-claude — descartar

- Código: 73 arquivos, 91 KB; linguagens: py 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher próprio que pula o UIFlow 2.0 para contornar erro -519 do NimBLE e apresenta menu de apps no Cardputer — `buddy/device/main.py` · `_init_ble`
✓ Periférico BLE Nordic UART não autenticado, com singleton de stack GATT e sequência de init empírica documentada — `buddy/device/buddy_ble.py` · `_ensure_stack`
✓ Receptor de arquivos via BLE desabilitado por segurança (link não autenticado), com validação de caminho e renomeação atômica de .part — `buddy/device/buddy_chars.py` · `CharReceiver`
✓ Dispatcher de protocolo JSON linha-a-linha por BLE, com confirmação local para comando destrutivo unpair — `buddy/device/buddy_protocol.py` · `BuddyProtocol`
✓ Estado persistente em NVS do ESP32 com contadores de aprovações/negações e métrica de nível tipo tamagotchi — `buddy/device/buddy_state.py` · `BuddyState`
✓ Renderização de UI no LCD 240x135 com layout por estado e faixa de dicas de teclado — `buddy/device/buddy_ui_cp.py` · `BuddyUI`
✓ Skill de onboarding Claude Code com scripts Python de detecção, flash e smoke test de hardware — `.claude/skills/m5-onboard/scripts/onboard.py` · `detect`

### mslugga35/claude-plugin-cf-crawl — descartar

- Código: 8 arquivos, 14 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um wrapper Node de um serviço pago do Cloudflare, enquanto o plano já prevê rastreamento e leitura de sites no zylos-rastreador (34.6) com execução local. A única ideia marginal é o padrão cliente assíncrono (job + polling com cursor), já coberto por padrões de SOAR/task durability.
- Já no plano: 34.6 (operações de leitura aprendidas no zylos-rastreador)

✓ CLI que inicia job de crawl via endpoint browser-rendering/crawl da API do Cloudflare, com flags de limite, profundidade, formato (markdown/html/json) e padrões include/exclude — `scripts/cf-crawl.mjs` · `safeFetch`
✓ Polling do job com timeout e tratamento de atraso de registro do job no Cloudflare (retry em 404 e código de erro 1001) — `scripts/cf-crawl.mjs` · `fetchAllRecords`
✓ Cliente reutilizável exportando crawl, getStatus, getResults, cancelCrawl e crawlAndWait com paginação por cursor — `scripts/lib/cf-crawl-client.mjs` · `crawlAndWait`
✓ Autenticação por token e account id vindos de variáveis de ambiente (CF_API_TOKEN, CF_ACCOUNT_ID), sem storage local — `scripts/lib/cf-crawl-client.mjs` · `getHeaders`
✓ Recusa recursos pesados (imagem, mídia, fonte) no corpo da requisição de crawl — `scripts/cf-crawl.mjs` · `validateUrl`
✓ Empacotamento como plugin/skill do Claude (comando crawl.md e SKILL.md), não biblioteca Rust nem componente integrável — `skills/cf-crawl/SKILL.md` · `crawl`

### mukiwu/hyday-channel — descartar

- Código: 6 arquivos, 9 KB; linguagens: ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript que usa StdioServerTransport e declara a capability experimental 'claude/channel', dependente de um recurso não padrão do Claude Code — `hyday-channel.ts` · `StdioServerTransport`
✓ Expõe uma única ferramenta 'reply' que devolve texto ao app Hyday via broadcast SSE — `hyday-channel.ts` · `ListToolsRequestSchema`
✓ Recebe eventos HTTP POST em localhost:8789 e os repassa como notificação MCP 'notifications/claude/channel' — `hyday-channel.ts` · `Bun.serve`
✓ Gera automaticamente um CLAUDE.md descrevendo a estrutura do diretório de notas (anos de journal, arquivos .md) — `hyday-channel.ts` · `generateClaudeMd`
✓ Listener SSE em /events que acumula emitentes em um Set e remove por abort da requisição — `hyday-channel.ts` · `sseListeners`
✗ Depende do runtime Bun (Bun.serve) e do SDK @modelcontextprotocol/sdk; não é Rust — `package.json` · `Server`

### mulhamna/jira-commands — descartar

- Código: 242 arquivos, 199 KB; linguagens: rs 91 arq., js 4 arq., py 3 arq., sh 2 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT (com dupla Apache/MIT no packaging))
- Serve ao zylos: Como integração Jira específica, nada essencial: o zylos já cobre servidores MCP (27A), CLI (27.2) e ferramentas HTTP/OpenAPI (28.7-28.9). O padrão de truncar respostas grandes de ferramenta para o stdio do MCP (bound_response) é um detalhe defensivo pequeno, citável como referência, não algo a assimilar como fase.
- Já no plano: não (Jira não aparece no índice; infra equivalente coberta por 27.1-27.5, 28.7-28.9)

✓ Servidor MCP de Jira com transporte stdio e Streamable HTTP via rmcp — `crates/jira-mcp/src/server.rs` · `JiraMcpServer`
✓ Ferramentas MCP jira_* geradas por macro com router de ferramentas — `crates/jira-mcp/src/server.rs` · `tool_router`
✓ Truncamento defensivo de resposta MCP para caber no limite de linha do stdio (48 KB) — `crates/jira-mcp/src/server.rs` · `bound_response`
✓ Cliente Jira core com cache de campos, JQL, ADF e texto rico — `crates/jira-core/src/lib.rs` · `JiraClient`
✓ CLI com subcomandos issue/auth/api/plan/mcp/board e modo não interativo para scripts e agentes — `crates/jira/src/main.rs` · `build_client_from_config`
✓ TUI ratatui extensa com pickers, modais, ações e cache de sprints/boards — `crates/jira/src/tui/app.rs` · `AppAction`
✗ Fuzz target para markdown/ADF — `fuzz/fuzz_targets/markdown_adf.rs` · `markdown_adf`

### musheer360/swiftslate — descartar

- Código: 174 arquivos, 89 KB; linguagens: kt 37 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código Kotlin/Android, não Rust. As únicas ideias genéricas (sondar múltiplos caminhos de /models em servidores locais e cerca anti-injeção <input>) já aparecem no plano em 28.5, 32.1 e 35.7.
- Já no plano: 28.5 (descoberta automática de servidores locais), 32.1/35.7 (cerca e filtro anti-injeção); o restante não se aplica

✓ App Android com navegação em abas (Dashboard, Keys, Commands, Settings) em Jetpack Compose — `app/src/main/java/com/musheer360/swiftslate/MainActivity.kt` · `SwiftSlateMainScreen`
✓ Cliente Gemini que valida chave e lista modelos paginando v1beta/models — `app/src/main/java/com/musheer360/swiftslate/api/GeminiClient.kt` · `fetchModels`
✓ Cliente OpenAI-compatível que sonda múltiplos caminhos de modelos (/v1/models, /models, /api/tags, /api/models) em servidores locais como Ollama e LM Studio — `app/src/main/java/com/musheer360/swiftslate/api/OpenAICompatibleClient.kt` · `fetchModels`
✓ Utilitário de API com detecção de recusas do modelo por assinaturas textuais e cerca anti-injeção <input>...</input> — `app/src/main/java/com/musheer360/swiftslate/api/ApiClientUtils.kt` · `wrapUserText`
✓ Gerenciador de comandos por gatilho (prefixo como '?') com cache TTL e validação de limites — `app/src/main/java/com/musheer360/swiftslate/manager/CommandManager.kt` · `isValidCommand`
✓ Criptografia de chave de API com AES-256-GCM no AndroidKeyStore, separada do KeyManager para testabilidade — `app/src/main/java/com/musheer360/swiftslate/manager/KeyCipher.kt` · `AndroidKeystoreCipher`
✓ Testes unitários com Robolectric cobrem parser de modelos, comandos e chaves — `app/src/test/java/com/musheer360/swiftslate/api/GeminiModelsListParserTest.kt` · `GeminiModelsListParserTest`
✗ Serviço de acessibilidade Android para capturar/editar texto em apps de terceiros — `app/src/main/res/xml/accessibility_service_config.xml` · `accessibility_service_config`

### mutale/session-normalizer — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código no repositório; bytes de código reportados como 'nenhuma' — `README.md` · `session-normalizer`
✓ Comandos são apenas Markdown de prompt, não implementação — `commands/normalize-sessions.md` · `normalize-sessions`
✓ Skill declarada só como SKILL.md, sem lógica — `skills/session-manager/SKILL.md` · `SKILL`
✓ Hooks registrados via configuração JSON, não código compilável — `hooks/hooks.json` · `hooks`
✓ Script de migração de versão sem código exibido — `hooks/migrate-v3_1` · `migrate-v3_1`
✗ Hook de início de sessão é script sem trecho de código disponível — `hooks/session-start` · `session-start`
✗ Metadados de plugin do Claude, não do zylos — `.claude-plugin/plugin.json` · `plugin`

### myshell-ai/openvoice — descartar

- Código: 37 arquivos, 82 KB; linguagens: py 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ TTS de falante base e conversor de timbre que carregam checkpoints PyTorch e inferem via modelo SynthesizerTrn — `openvoice/api.py` · `BaseSpeakerTTS`
✓ Marca d'água acústica em áudio usando o modelo wavmark, com inserção de bits de mensagem em blocos de 16000 amostras — `openvoice/api.py` · `add_watermark`
✓ Arquitetura VITS: codificador de texto com embeddings e atenção multi-cabeça para síntese — `openvoice/models.py` · `TextEncoder`
✓ Codificador de referência que reduz mel-espectrograma via convoluções 2D e GRU para vetor de falante — `openvoice/models.py` · `ReferenceEncoder`
✓ Blocos residenciais conv1d com weight norm usados no gerador de áudio — `openvoice/modules.py` · `ResBlock1`
✓ Cálculo de espectrograma via STFT do torch com janela de Hann cacheada por dispositivo — `openvoice/mel_processing.py` · `spectrogram_torch`
✓ App demo Gradio que detecta idioma com langid e aplica estilos de voz apenas em inglês e chinês — `openvoice/openvoice_app.py` · `predict`
✗ Extração de embedding de falante de áudio de referência via ref_enc e conversão de voz com voice_conversion — `openvoice/api.py` · `ToneColorConverter.extract_se`

### n-filatov/ws — descartar

- Código: 51 arquivos, 41 KB; linguagens: go 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Bubbletea com comandos open/config/version/add/rm/list/clear que guarda por branch do git — `main.go` · `initWorkspace`
✓ Working set salvo fora do repositório, em diretório de dados XDG com slug SHA-1 do caminho do repo — `internal/store/store.go` · `WorkingSetPath`
✓ Rastreia automaticamente arquivos modificados via git status --porcelain e adiciona ao working set — `internal/tui/model.go` · `doRefresh`
✓ Captura status de arquivos (M/A/?) por git status e permite reverter com git checkout — `internal/git/git.go` · `ModifiedFiles`
✓ Detecção de working sets parados há N dias com limpeza sugerida na inicialização — `internal/store/store.go` · `StaleCandidates`
✓ Árvore de arquivos renderizada com lipgloss/tree, colapso de diretórios e busca fuzzy — `internal/tui/tree.go` · `BuildFileTree`
✗ Tenta instalar-se como plugin/skill do Claude (marketplace.json, SKILL.md), ou seja, é marketing de ecossistema Claude, não código de agente — `skills/install/SKILL.md` · `SKILL`

### naga-k/chub-claude-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um pacote de plugin do Claude Code (marketplace + plugin manifest), sem código compilável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Registro de marketplace do plugin, arquivo de metadados, não executa nada — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Hooks declarados em JSON para o Claude Code, não implementação em Rust — `hooks/hooks.json` · `hooks.json`
✗ Único 'skill' é um documento markdown de busca de documentação de API — `skills/get-api-docs/SKILL.md` · `SKILL.md`
✗ Resumo indica 6 arquivos, 0 KB e nenhuma linguagem com bytes de código — `README.md` · `README.md`
✗ Licença MIT presente, mas sem mecanismo aproveitável — `LICENSE` · `LICENSE`

### nakzyu/sprite-gen — descartar

- Código: 31 arquivos, 23 KB; linguagens: py 19 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline em lote que lê jobs.json, gera imagens via Gemini com retry, roda QC e recorte de personagem, e escreve results.tsv com retomada — `skills/gemini-pixel-sprite-gen/scripts/batch_gen.sh` · `batch_gen`
✓ Script de retry que matar processo travado após TIMEOUT_S e detecta a mensagem de limite de imagens do Gemini (LIMIT, exit 3) — `skills/gemini-pixel-sprite-gen/scripts/gen_retry.sh` · `gen_retry`
✓ Preenchimento de buracos transparentes internos em sprites com flood fill a partir dos cantos e dilatação iterativa da cor dos vizinhos — `skills/gemini-pixel-sprite-gen/scripts/fill_holes.py` · `fill`
✓ Troca de cabeça entre sprites localizando a face por pixels de cor de pele e alinhando por centro da face + linha do queixo — `skills/gemini-pixel-sprite-gen/scripts/head_swap.py` · `swap`
✓ Localização da face por heurística de tons de pele com janela proporcional à altura da figura — `skills/gemini-pixel-sprite-gen/scripts/head_swap.py` · `head_info`
✓ Comparação visual lado a lado de frame novo contra o idle travado, com linhas-guia para checagem humana de consistência — `skills/gemini-pixel-sprite-gen/scripts/compare_frames.py` · `bbox_crop`
✓ Cópia de bloco de pixels (olhos/sobrancelhas) entre sprites com remapeamento opcional de cores por hex — `skills/gemini-pixel-sprite-gen/scripts/eye_transplant.py` · `transplant`

### namht1st/prepkit-product — descartar

- Código: 63 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Um agente definido só como prompt em Markdown, sem qualquer implementação — `agents/product-strategy-reviewer.md` · `product-strategy-reviewer`
✗ A árvore contém apenas arquivos .md, .json e LICENSE; a contagem de bytes de código por linguagem é 'nenhuma' e não há trechos de código — `.build-manifest.json` · `build-manifest`
✗ É um pacote de plugin do Claude Code, com manifesto de plugin e comandos/skills em Markdown — `.claude-plugin/plugin.json` · `plugin`
✗ Skills documentais de método de produto (descoberta, PRD, métricas AARRR, priorização Kano/RICE), sem lógica implementada — `skills/product-metrics-analysis/SKILL.md` · `SKILL`
✗ Referências em texto puro de frameworks (checklist de estrutura de PRD, métricas piratas), sem parser, schema ou código — `skills/product-prd-authoring/references/prd-structure-checklist.md` · `checklist`

### nancy-chauhan/preflight — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 11 arquivos, todos .md/.json/.png; não há nenhum arquivo de código e os bytes de código reportados são 'nenhuma' — `README.md` · `preflight`
✓ Não há Cargo.toml, src/, testes ou qualquer artefato compilável em Rust no repositório — `CHANGELOG.md` · `preflight`
✓ Não há implementação de gateway, sandbox, memória/RAG, MCP, ACP, CLI, daemon ou coordenador de agentes — `CLAUDE.md` · `preflight`
✗ O conteúdo principal é um SKILL.md dentro de um pacote de plugin do Claude (.claude-plugin/plugin.json), ou seja, instruções em prosa, não código — `skills/preflight/SKILL.md` · `SKILL`

### narrateai-app/demomaker-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório tem 14 arquivos, todos documentação/configuração (Markdown, JSON, PNG), com zero bytes de código em qualquer linguagem — `README.md` · `narrateai-demomaker`
✗ Definição de plugin Claude no formato de manifest, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP por referência externa, sem implementação — `.mcp.json` · `mcp.json`
✗ Skill do Claude em Markdown com referências de plano em texto, sem lógica programática — `skills/narrateai-demomaker/SKILL.md` · `SKILL.md`
✗ Esquema de plano documentado apenas como texto de referência — `skills/narrateai-demomaker/references/plan-schema.md` · `plan-schema.md`
✗ Arquivo de política de privacidade, conteúdo não-executável — `PRIVACY.md` · `PRIVACY.md`

### necromunger/qkconvert-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas .json/.md de plugin Claude, sem nenhum arquivo de código; bytes de código: nenhuma — `README.md` · `qkconvert-plugin`
✗ Manifesto de plugin do Claude (metadados, não código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Lista de skills em Markdown, não implementação — `skills/convert-image/SKILL.md` · `SKILL.md`
✗ Skill de hash de arquivo em Markdown, só instrução textual — `skills/hash-file/SKILL.md` · `SKILL.md`
✗ Skill de conversão de dados em Markdown, sem lógica — `skills/convert-data/SKILL.md` · `SKILL.md`
✗ Skill de processamento de documento em Markdown — `skills/process-document/SKILL.md` · `SKILL.md`
✗ Configuração MCP declarativa em JSON, sem servidor implementado — `settings.json` · `settings.json`

### nentrapper-g-rod/claude-quick-question — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Documento de desenvolvimento sem código associado — `DEVELOPMENT.md` · `DEVELOPMENT.md`
✗ Repositório com apenas 4 arquivos e nenhuma linguagem de código (0 bytes de código) — `README.md` · `README`
✗ Estrutura de plugin do Claude Code com manifesto em JSON, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Definição de comando em markdown, não em código executável — `commands/q.md` · `q.md`

### neo23x0/signature-base — descartar

- Código: 780 arquivos, 11 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Compila todas as regras YARA do diretório ./yara com yara-python, usando variáveis externas (filename, filepath, extension, filetype, md5) — `build-rules.py` · `initialize_yara_rules`
✓ Analisa arquivos de IOC de nome de arquivo, compilando regex com score, descrição e regex de falso positivo — `build-rules.py` · `initialize_filename_iocs`
✓ Substitui variáveis de ambiente e caminhos típicos do Windows (SystemRoot, system32) nos regex de IOC — `build-rules.py` · `replaceEnvVars`
✓ Transforma separadores de caminho e remove prefixo C: para regras usadas fora do Windows — `build-rules.py` · `transformOS`
✓ Script de CI que valida a sintaxe de todas as regras .yar/.yara com yarac, com lista de exceções para regras com variáveis externas — `scripts/check-yara-syntax.sh` · `is_external_var_rule`
✓ Conjunto é catálogo de centenas de regras YARA de APT/malware (dados, não código) — `yara/apt_cobaltstrike.yar` · `rule`
✓ IOCs de C2, hashes e palavras-chave são arquivos de texto simples formatados com ';' — `iocs/c2-iocs.txt` · `-`
✓ Verificador de IDs duplicados das assinaturas — `tests/ids/check_ids.py` · `-`

### newbieappbuilder/cpa-practice-toolkit — descartar

- Código: 20 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: LICENSE: © 2026 Aakash Shah, CPA  (modelo: LICENSE: © 2026 Aakash Shah, CPA (todos os direitos reservados, sem licença aberta))
- Serve ao zylos: nada
- Já no plano: não

✓ Configura MCP externo no projeto, sem código de servidor/cliente próprio — `.mcp.json` · `mcpServers`
✓ Único código executável é um script Playwright que renderiza HTML em PNG para post de Instagram — `marketing/instagram/render.js` · `chromium`
✓ O script tira screenshot do elemento .post com deviceScaleFactor 1 e espera fontes carregarem — `marketing/instagram/render.js` · `document.fonts.ready`
✗ Repositório é um plugin Claude com apenas comandos em Markdown e skills, sem lógica de aplicação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos são templates de texto para tarefas contábeis (carta de engajamento, follow-up de documentos) — `commands/tax-engagement-letter.md` · `tax-engagement-letter`
✗ Skills são arquivos SKILL.md de instruções, não implementações executáveis — `skills/engagement-letter/SKILL.md` · `SKILL.md`

### newrelic/claude-code-plugin — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de servidor MCP por JSON, sem implementação do servidor — `.mcp.json` · `mcpServers`
✗ Repositório só com arquivos .md, .json e NOTICE; nenhum byte de código em nenhuma linguagem — `readme.md` · `claude-code-plugin`
✗ Plugin registrado via metadados, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill de APM como texto de instruções (prompt), sem lógica — `skills/apm/SKILL.md` · `SKILL.md`
✗ Skill NRQL só com padrões de consulta em Markdown — `skills/newrelic-mcp/references/nrql-patterns.md` · `nrql-patterns.md`
✗ Avaliações como JSON de dados, não testes executáveis — `skills/kubernetes/evals/evals.json` · `evals.json`
✗ Sem arquivo de licença, apenas NOTICE — `NOTICE` · `NOTICE`

### noahirzinger/backpack-ontology-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; 12 arquivos, todos documentação/config JSON — `README.md` · `backpack`
✓ Manifesto de marketplace do Claude, sem código executável — `.claude-plugin/marketplace.json` · `marketplace`
✓ Configuração de servidor MCP por arquivo, apontando para serviço externo — `.mcp.json` · `mcpServers`
✓ Skills definidas apenas como instruções em Markdown (extração, mineração, refinamento, base de conhecimento) — `skills/backpack-extract/SKILL.md` · `backpack-extract`
✓ Skill-guia sem implementação — `skills/backpack-guide/SKILL.md` · `backpack-guide`
✓ Skill de base de conhecimento sem implementação — `skills/backpack-kb/SKILL.md` · `backpack-kb`
✗ É um plugin do Claude marketplace (manifesto de plugin, não biblioteca Rust) — `.claude-plugin/plugin.json` · `plugin`
✗ Sem arquivo de licença em todo o repositório — `CHANGELOG.md` · `CHANGELOG`

### noemuch/bridge — descartar

- Código: 220 arquivos, 25 KB; linguagens: ts 41 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos setup, compile, doctor, extract, migrate, cron e lint, expondo só extração headless do Figma — `lib/cli/main.ts` · `main`
✓ Compilador que lê scene graph JSON com knowledge base e gera chunks de código JavaScript mais plan.json — `lib/compiler/cli.ts` · `runCompileCli`
✓ Cron que sincroniza registries (components.json, variables.json, text-styles.json) do Figma REST para a knowledge base — `lib/cron/orchestrator.ts` · `runCron`
✓ Motor de lint baseado em Spectral que roda cada regra em instância isolada para conter crash de JSONPath — `lib/lint/engine.ts` · `runRulesAgainstDocument`
✓ Extração headless que grava registries de variáveis, componentes e estilos de texto a partir de FIGMA_TOKEN — `lib/cli/extract.ts` · `extractHeadless`
✓ Diagnóstico de ambiente que checa repositório git, config, registries e workflow de cron — `lib/cli/doctor.ts` · `doctor`
✓ Comando lint que percorre arquivos *.cspec.yaml e falha conforme severidade configurada — `lib/cli/lint.ts` · `lintCommand`

### noibu/ai-plugin — descartar

- Código: 121 arquivos, 91 KB; linguagens: js 23 arq., py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Claude Desktop que sincroniza skills para o diretório de suporte do app no macOS via rsync — `sync-skills.sh` · `sync_skill`
✓ Gerador que monta scripts JS autocontidos para o javascript_tool do Claude in Chrome, envolvendo código em await/try e retornando JSON — `src/skills/ab-testing/scripts/walkthrough/build.py` · `build`
✓ Script de walkthrough que lê superfícies de carrinho de e-commerce e detecta plataforma (Shopify, BigCommerce, Magento, WooCommerce) — `src/skills/ab-testing/scripts/walkthrough/read_cart.js` · `cartDrawer`
✓ Gerador de páginas de relatório HTML com botões que chamam conector MCP do claude.ai via window.claude.use — `src/skills/ab-testing/scripts/build_page.py` · `CSS`
✓ Script que remove itens do carrinho usando endpoints Shopify /cart/clear.js e /cart.js — `src/skills/ab-testing/scripts/walkthrough/clear_cart.js` · `shopifyCart`
✓ Script que fecha banners de consentimento e popups clicando apenas em botões de decline/close — `src/skills/ab-testing/scripts/walkthrough/dismiss_consent.js` · `dismissOverlays`
✓ Maioria do repositório é documentação de skills em Markdown (SKILL.md e referências), não código de runtime — `src/skills/tech-diagnosis/SKILL.md` · `SKILL.md`
✗ Manifestos de plugin/marketplace do Claude Code, sem lógica própria de agente — `src/.claude-plugin/plugin.json` · `plugin.json`

### norman-finance/norman-mcp-server — descartar

- Código: 66 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skills são arquivos Markdown de instrução, não código executável — `docs/tools.md` · `tools`
✓ Documentação de workflows de ferramentas para contabilidade polonesa/alemã, domínio de negócio sem relação com agentes de IA — `docs/tool-workflows.md` · `workflow`
✓ Sem Cargo.toml, src/ ou qualquer fonte Rust/TypeScript na árvore de 66 arquivos — `server.json` · `server`
✗ O repositório não contém arquivos de código em nenhuma linguagem (bytes de código: nenhuma) e nenhum arquivo central com trecho de código — `README.md` · `mcpbeat-verification`
✗ Apenas metadados de integração de plugins/agentes externos (Claude plugin, Cursor, Gemini, Glama), sem implementação — `.claude-plugin/marketplace.json` · `mcpServers`

### norsninja/handoffkit-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 4 arquivos e nenhuma linguagem de código (0 bytes de código) — `README.md` · `handoffkit`
✓ Sem trechos de código central — o resumo declara 'nenhum arquivo de código encontrado' — `README.md` · `handoffkit`
✓ Estrutura de plugin do Claude Code (marketplace + plugin.json + skill), não uma ferramenta executável — `plugins/handoffkit/.claude-plugin/plugin.json` · `handoffkit`
✓ Conteúdo é uma skill de instrução (SKILL.md), não lógica implementada — `plugins/handoffkit/skills/setup/SKILL.md` · `handoffkit`
✓ Sem arquivo de licença, impossível reaproveitar legalmente — `README.md` · `handoffkit`

### npm/wrappy — descartar

- Código: 8 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: LICENSE: The ISC License  (modelo: ISC)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta uma única função que embrulha uma função e preserva suas próprias propriedades no wrapper — `wrappy.js` · `wrappy`
✓ Copia as chaves da função original para a função wrapper via Object.keys/forEach — `wrappy.js` · `wrapper`
✓ Se o retorno da função original for outra função (diferente do callback), copia as propriedades do callback para o retorno — `wrappy.js` · `wrapper`
✓ Valida a entrada e lança TypeError se o argumento não for função — `wrappy.js` · `TypeError`
✓ Suporta chamada com dois argumentos delegando para a forma de um argumento — `wrappy.js` · `wrappy`
✓ Tem apenas um arquivo de teste cobrindo o comportamento básico — `test/basic.js` · `basic`
✗ Projeto mínimo com CI legado (Travis) e configuração do GitHub; nada de agentes, gateway ou execução de código — `.travis.yml` · `.travis.yml`

### nsyamala1/claude-dev-standards — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém somente 3 arquivos de documentação/licença, sem diretórios de código, tests ou manifests — `README.md` · `SKILL.md`
✗ Nenhum trecho de código foi encontrado nos arquivos centrais (seção 'trechos dos arquivos centrais' vazia) — `SKILL.md` · `LICENSE`
✗ O relatório de linguagens indica 'nenhuma' em bytes de código, confirmando ausência total de implementação — `LICENSE` · `README.md`

### ntgussoni/app-store-play-store-screenshots-skill — descartar

- Código: 9 arquivos, 11 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É uma ferramenta de marketing/arte para lojas de apps, dominínio completamente alheio ao zylos; nada do código é reaproveitável para agentes, execução, memória ou cockpit.
- Já no plano: não

✓ Script CLI que compõe um screenshot de dispositivo sobre um canvas com gradiente e texto de marketing usando Pillow — `scripts/compose.py` · `compose`
✓ Cria gradiente vertical pixel a pixel no canvas em RGB — `scripts/compose.py` · `create_gradient`
✓ Carrega fonte TTF do usuário ou fontes de sistema com fallback para a fonte padrão do PIL — `scripts/compose.py` · `load_font`
✓ Quebra o texto do headline em linhas conforme a largura da área de texto — `scripts/compose.py` · `wrap_text`
✓ Redimensiona a imagem do dispositivo com LANCZOS e cola com margem inferior — `scripts/compose.py` · `compose`
✓ Script bash que inicializa o simulador iOS via xcrun simctl buscando iPhone 16 Pro Max com fallback para outros iPhones — `scripts/launch_simulators.sh` · `IOS_UDID`
✓ Script bash que inicia o emulador Android com AVD e espera o boot via adb sys.boot_completed — `scripts/launch_simulators.sh` · `ANDROID_AVD`
✗ Empacotado como plugin do Claude (marketplace.json) com skill markdown, não biblioteca Rust — `skills/appstore-screenshots/SKILL.md` · `SKILL.md`

### nushell/nu-ansi-term — descartar

- Código: 26 arquivos, 86 KB; linguagens: rs 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: No máximo serviria como dependência para colorir a saída da CLI do zylos, o que não justifica garimpo nem fase no plano; não toca em agentes, gateway, sandbox, memória ou coordenação.
- Já no plano: não

✓ Biblioteca para cores e formatação em terminal ANSI, com tipos Style, Color e AnsiString e método paint — `src/lib.rs` · `AnsiString`
✓ Gera códigos de escape ANSI escrevendo prefixo e sufixo de estilo no writer — `src/ansi.rs` · `write_prefix`
✓ Otimiza saída calculando a diferença entre estilos consecutivos para minimizar códigos de reset — `src/difference.rs` · `Difference::between`
✓ Suporta cores estendidas RGB (24 bits) e sequências OSC de hyperlink e título de terminal — `src/display.rs` · `hyperlink`
✓ Gradiente linear de cores aplicado caractere por caractere em texto — `src/gradient.rs` · `Gradient`
✓ Suporte opcional a Windows para cores de console — `src/windows.rs` · `windows`
✓ Crate no_std opcional (feature std) e opção de serialização serde de estilos — `src/style.rs` · `Style`

### obra/superpowers-developing-for-claude-code — descartar

- Código: 67 arquivos, 3 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — o valor do repositório é documentação de referência do Claude Code, que o zylos já cobre via F37 (paridade com o Claude Code); o único script é um sincronizador de docs sem relação com os mecanismos do plano.
- Já no plano: F37 (37.1–37.22, paridade com o Claude Code, hooks, skills e subagentes) e F27 (MCP) já cobrem os temas; mecanismo novo: não

✓ O único código real do repositório é um script Node que baixa a documentação do Claude Code a partir de llms.txt e grava os arquivos .md em references/ — `skills/working-with-claude-code/scripts/update_docs.js` · `fetchAndSaveDoc`
✓ A descoberta das páginas de documentação é feita por regex sobre o conteúdo de https://docs.claude.com/llms.txt, filtrando URLs de .md — `skills/working-with-claude-code/scripts/update_docs.js` · `CLAUDE_CODE_PATTERN`
✓ O script usa apenas o módulo https nativo do Node, com promessa manual e atraso de 100 ms entre requisições para não sobrecarregar o servidor — `skills/working-with-claude-code/scripts/update_docs.js` · `fetchUrl`
✓ Há apenas 1 arquivo JavaScript em todo o repositório (67 arquivos, 3 KB de código); o restante são Markdown de skills e referências — `skills/working-with-claude-code/scripts/update_docs.js` · `main`
✓ O conteúdo é material de referência sobre Claude Code (hooks, plugins, MCP, subagentes, slash commands), não implementação — `skills/working-with-claude-code/scripts/update_docs.js` · `getClaudeCodeUrls`
✓ Não há arquivo de licença no repositório, o que impede reaproveitamento de código com segurança jurídica — `skills/working-with-claude-code/scripts/update_docs.js` · `module.exports`

### octopusreview/claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem apenas 8 arquivos, todos Markdown/JSON, e nenhuma linguagem de programação (bytes de código: nenhuma) — `README.md` · `code-reviewer`
✓ Define um agente de revisão de código como prompt em Markdown, não como código — `agents/code-reviewer.md` · `code-reviewer`
✓ Comando slash de revisão definido só como instrução textual — `commands/review.md` · `review`
✓ Skill 'code-review' empacotada como SKILL.md textual para o Claude — `skills/code-review/SKILL.md` · `code-review`
✓ Skill 'autofix' também é apenas documentação de prompt — `skills/autofix/SKILL.md` · `autofix`
✓ Manifesto de plugin declarando os componentes acima, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Manifesto de marketplace de plugin Claude, sem lógica própria — `.claude-plugin/marketplace.json` · `marketplace`

### off-world-live/obs-spout2-plugin — descartar

- Código: 135 arquivos, 57 KB; linguagens: ps1 12 arq., cpp 6 arq., h 3 arq.; licença detectada: LGPL (modelo: LGPL (cabeçalhos dos arquivos declaram GPL v2))
- Serve ao zylos: nada
- Já no plano: não

✓ Registra uma fonte OBS que recebe texturas de um sender Spout via spoutDX no dispositivo D3D11 do OBS, copiando por ReceiveTexture sob sincronização para evitar leitura de frames pela metade — `source/win-spout-source.cpp` · `win_spout_source_receive`
✓ Registra um filtro OBS que renderiza a fonte alvo em texrenders BGRA e envia a textura compartilhada com SendTexture, com double-buffering para evitar flush — `source/win-spout-filter.cpp` · `win_spout_offscreen_render`
✓ Implementa uma saída OBS que envia frames BGRA crus via SendImage com recriação do dispositivo D3D11 quando ele é perdido (GetDeviceRemovedReason) — `source/win-spout-output.cpp` · `ensure_device`
✓ Gerencia configuração do plugin como singleton persistido no user config do OBS (auto_start, nome do sender, broadcast contínuo, hotkeys em JSON) — `source/win-spout-config.cpp` · `win_spout_config::get`
✓ Módulo principal registra source, filtro e output, conecta eventos do frontend (troca de perfil reinicia o output) e hotkeys de início/parada — `source/win-spout.cpp` · `obs_module_load`
✓ Pipeline de CI Windows em PowerShell que compila via preset CMake e copia as DLLs Spout (Spout.dll, SpoutDX.dll) para o pacote — `.github/scripts/Build-Windows.ps1` · `Build`
✗ Suíte de testes GPU end-to-end em Python contra OBS portátil com fixtures de cenas e golden files, mais um tool C++ de teste Spout — `tests/harness/obs_client.py` · `obs_client`

### offchainlabs/nitro — descartar

- Código: 2844 arquivos, 61 KB; linguagens: go 639 arq., rs 500 arq., sh 28 arq., c 3 arq., py 2 arq.; licença detectada: BUSL (modelo: BUSL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de disponibilidade de dados AnyTrust com RPC e REST, componentes criados por CreateDAComponentsForAnyTrustServer — `cmd/anytrustserver/main.go` · `AnyTrustServerConfig`
✓ CLI anytrusttool com subcomandos client/keygen/generatehash/dumpkeyset para armazenar dados e gerar chaves BLS/ECDSA — `cmd/anytrusttool/main.go` · `startClientStore`
✓ Leiloeiro autônomo de express lane (Timeboost) rodando AuctioneerServer ou BidValidator — `cmd/autonomous-auctioneer/main.go` · `NewAuctioneerServer`
✓ Proxy de exemplo da Express Lane do Timeboost que intercepta eth_sendRawTransaction e assina submissões — `cmd/el-proxy/main.go` · `ExpressLaneProxy`
✓ Conversor/compactador/verificador de bancos de dados de nó com progresso periódico — `cmd/dbconv/main.go` · `DBConverter`
✓ Serviço de relatório de transações filtradas com fila SQS e assinatura — `cmd/filtering-report/main.go` · `FilteringReportConfig`
✓ Cliente de leiloeiro que faz depósito ou lance no leilão Timeboost — `cmd/bidder-client/main.go` · `BidderClient`
✗ Máquina de estados do processador de blocos da camada ArbOS do Arbitrum — `arbos/engine.go` · `engine`
